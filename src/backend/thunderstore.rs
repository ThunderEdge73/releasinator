use std::{
    collections::HashMap,
    ffi::OsString,
    fs::{self, File},
    io::{self, Error as IOError, Read, Result as IOResult},
    path::PathBuf,
};

use http::HeaderName;
use reqwest::{Client, Error as RequestError, Result as RequestResult};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use crate::backend::{config::ModPublishConfig, thunderstore::ThunderstoreAPIRequest::{
    AbortUpload, FinishUpload, GetCategories, InitUpload, RenderMarkdown, SubmitPackage,
}};

const THUNDERSTORE_URL: &'static str = "https://thunderstore.io/";
const EXPERIMENTAL_API: &'static str = "api/experimental/";

pub enum ThunderstoreAPIRequest {
    InitUpload,
    AbortUpload(String),
    FinishUpload(String),
    RenderMarkdown,
    GetCategories,
    SubmitPackage,
}

pub fn get_thunderstore_request_url(req_type: ThunderstoreAPIRequest) -> String {
    match req_type {
        InitUpload => {
            THUNDERSTORE_URL.to_string() + EXPERIMENTAL_API + "usermedia/initiate-upload/"
        }
        AbortUpload(uuid) => {
            THUNDERSTORE_URL.to_string()
                + EXPERIMENTAL_API
                + "usermedia/"
                + &uuid
                + "/abort-upload/"
        }
        FinishUpload(uuid) => {
            THUNDERSTORE_URL.to_string()
                + EXPERIMENTAL_API
                + "usermedia/"
                + &uuid
                + "/finish-upload/"
        }
        RenderMarkdown => {
            THUNDERSTORE_URL.to_string() + EXPERIMENTAL_API + "frontend/render-markdown/"
        }
        GetCategories => {
            THUNDERSTORE_URL.to_string() + EXPERIMENTAL_API + "community/balatro/category/"
        }
        SubmitPackage => THUNDERSTORE_URL.to_string() + EXPERIMENTAL_API + "submission/submit",
    }
}

#[derive(Debug, Deserialize)]
pub struct ThunderstoreMarkdownResponse {
    html: String,
}

pub async fn html_from_thunderstore_markdown(md: &String) -> RequestResult<String> {
    let client = Client::new();
    let mut params = HashMap::new();
    params.insert("markdown", md);
    let html = client
        .post(get_thunderstore_request_url(RenderMarkdown))
        .json(&params)
        .send()
        .await?;
    let json = html.json::<ThunderstoreMarkdownResponse>().await?;
    Ok(json.html)
}

#[derive(Debug, Serialize)]
pub struct PackageData {
    filename: OsString,
    file_size_bytes: usize,
}

impl PackageData {
    pub fn new(path: &PathBuf) -> IOResult<PackageData> {
        if path.is_file() && path.extension().is_some_and(|ext| ext == "zip") {
            let num_bytes = fs::read(path)?.len();
            Ok(PackageData {
                filename: path.file_name().unwrap().to_os_string(),
                file_size_bytes: num_bytes,
            })
        } else {
            Err(IOError::new(
                io::ErrorKind::Other,
                "path does not point to a zip file",
            ))
        }
    }
    pub async fn start_upload(
        &self,
        thunderstore_token: &SecretString,
    ) -> RequestResult<InitUploadData> {
        let client = Client::new();
        let data = client
            .post(get_thunderstore_request_url(InitUpload))
            .bearer_auth(thunderstore_token.expose_secret())
            .json(self)
            .send()
            .await?;
        match data.error_for_status() {
            Ok(d) => {
                let init_upload_data = d.json::<InitUploadData>().await?;
                Ok(init_upload_data)
            }
            Err(e) => {
                let st = e.status();
                println!("{st:?}");
                Err(e)
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InitUploadData {
    user_media: UserMediaData,
    upload_urls: Vec<UploadPartData>,
}

impl InitUploadData {
    pub async fn abort_upload(
        &self,
        thunderstore_token: &SecretString,
        uuid: &String,
    ) -> RequestResult<()> {
        let client = Client::new();
        client
            .post(get_thunderstore_request_url(AbortUpload(uuid.clone())))
            .bearer_auth(thunderstore_token.expose_secret())
            .json(self)
            .send()
            .await?;
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserMediaData {
    uuid: String,
    filename: String,
    size: usize,
    datetime_created: serde_json::Value,
    expiry: serde_json::Value,
    status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UploadPartData {
    part_number: i32,
    url: String,
    offset: usize,
    length: usize,
}

impl UploadPartData {
    pub fn get_bytes(&self, file: &File) -> IOResult<Vec<u8>> {
        let bytes_unchecked = file.bytes().skip(self.offset).take(self.length);
        let mut bytes: Vec<u8> = vec![];
        for u_byte in bytes_unchecked {
            match u_byte {
                Err(e) => {
                    return Err(e);
                }
                Ok(byte) => bytes.push(byte),
            }
        }
        Ok(bytes)
    }
    pub async fn send_part(
        &self,
        bytes: Vec<u8>,
        thunderstore_token: SecretString,
    ) -> RequestResult<CompletedPartData> {
        let hash = md5::compute(&bytes);
        let hash_str = format!("{:x}", hash);
        let client = Client::new();
        let response = client
            .put(self.url.clone())
            .bearer_auth(thunderstore_token.expose_secret())
            .header(HeaderName::from_static("content-md5"), hash_str)
            .body(bytes)
            .send()
            .await?;
        let completed = response.json::<CompletedPartData>().await?;
        Ok(completed)
    }
}

#[expect(non_snake_case)]
#[derive(Debug, Deserialize, Serialize)]
pub struct CompletedPartData {
    ETag: String,
    PartNumber: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CompletedUpload {
    parts: Vec<CompletedPartData>,
}

impl CompletedUpload {
    pub async fn finish_upload(
        &self,
        uuid: &String,
        thunderstore_token: &SecretString,
    ) -> RequestResult<()> {
        let client = Client::new();
        client
            .post(get_thunderstore_request_url(FinishUpload(uuid.clone())))
            .bearer_auth(thunderstore_token.expose_secret())
            .json(self)
            .send()
            .await?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum UploadError {
    IO(IOError),
    Request(RequestError),
    Aborted,
}

impl From<IOError> for UploadError {
    fn from(e: IOError) -> Self {
        UploadError::IO(e)
    }
}

impl From<RequestError> for UploadError {
    fn from(e: RequestError) -> Self {
        UploadError::Request(e)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PackageSubmissionData {
    author_name: String,
    categories: Vec<String>,
    upload_uuid: String,
    has_nsfw_content: bool,
    communities: Vec<String>,
    community_categories: HashMap<String, Vec<String>>,
}

impl PackageSubmissionData {
    pub async fn submit_package(&self, thunderstore_token: &SecretString) -> RequestResult<()> {
        let client = Client::new();
        client
            .post(get_thunderstore_request_url(SubmitPackage))
            .bearer_auth(thunderstore_token.expose_secret())
            .json(self)
            .send()
            .await?;
        Ok(())
    }
    pub fn new(p_data: &ModPublishConfig, uuid: &String) -> Self {
        let communities = vec![String::from("balatro")];
        let mut comm_categories = HashMap::new();
        comm_categories.insert(String::from("balatro"), communities.clone());
        Self {
            author_name: p_data.author_name.clone(),
            categories: p_data.categories.clone(),
            upload_uuid: uuid.clone(),
            has_nsfw_content: p_data.has_nsfw_content,
            communities: communities,
            community_categories: comm_categories,
        }
    }
}

pub async fn upload_zip_to_thunderstore(
    path: &PathBuf,
    thunderstore_token: &SecretString,
    package_data: &ModPublishConfig,
) -> Result<(), UploadError> {
    let package = PackageData::new(path)?;
    let i_data = package.start_upload(thunderstore_token).await?;
    let uuid = i_data.user_media.uuid.clone();
    let file = File::open(path)?;
    let mut completed = vec![];
    for part in i_data.upload_urls.as_slice() {
        let bytes = part.get_bytes(&file)?;
        let c_part = part.send_part(bytes, thunderstore_token.clone()).await;
        match c_part {
            Ok(part) => completed.push(part),
            Err(_) => {
                i_data.abort_upload(thunderstore_token, &uuid).await?;
                return Err(UploadError::Aborted);
            }
        }
    }
    let all_completed = CompletedUpload { parts: completed };
    all_completed
        .finish_upload(&uuid, thunderstore_token)
        .await?;
    let submission = PackageSubmissionData::new(package_data, &uuid);
    submission.submit_package(thunderstore_token).await?;
    Ok(())
}
