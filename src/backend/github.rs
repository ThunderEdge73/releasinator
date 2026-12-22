use std::fs;
use std::io::ErrorKind::Other;
use std::io::{Error as IOError, Result as IOResult};
use std::path::PathBuf;

use http::header::ACCEPT;
use octocrab::{
    auth::{DeviceCodes, OAuth},
    instance, params, Octocrab, Result as OctoResult,
};
use secrecy::SecretString;

/// The application's client ID - kept private and untracked by Git to prevent impersonation.
const CLIENT_ID: &'static str = include_str!("../../secret.env");

pub const AUTH_URL: &'static str = "https://github.com/login/device";

/// Initializes a Github API client to start authenticating a user.
pub fn init_auth_octocrab() -> OctoResult<Octocrab> {
    Octocrab::builder()
        .base_uri("https://github.com")?
        .add_header(ACCEPT, "application/json".to_string())
        .build()
}

/// Given a Github client, produces the codes necessary to start authenticating the user.
pub async fn get_device_codes(octo: &Octocrab) -> OctoResult<DeviceCodes> {
    octo.authenticate_as_device(&SecretString::from(CLIENT_ID), ["repo", "user"])
        .await
}

/// Given a Github client and the codes it has generated, polls Github until the user has
/// authorized the OAuth app.
pub async fn get_auth_codes(octo: &Octocrab, device_code: &DeviceCodes) -> OctoResult<OAuth> {
    device_code
        .poll_until_available(octo, &SecretString::from(CLIENT_ID))
        .await
}

pub async fn html_from_github_markdown(md: &String, repo: Option<RepoInfo>) -> Option<String> {
    match repo {
        Some(info) => {
            instance()
                .markdown()
                .render(md)
                .mode(params::markdown::Mode::Gfm)
                .context(&info.to_string())
                .send()
                .await
                .ok()
        },
        None => {
            instance()
                .markdown()
                .render(md)
                .mode(params::markdown::Mode::Markdown)
                .send()
                .await
                .ok()
        }
    }
    
}

/// Initalizes a Github API client endowed with a user's access token so that it can take
/// actions on behalf of a user.
pub fn init_user_octocrab(token: &String) -> OctoResult<AuthenticatedOctocrab> {
    let res = Octocrab::builder()
        .personal_token(SecretString::from(token.clone()))
        .build();
    match res {
        Ok(verified) => Ok(AuthenticatedOctocrab(verified)),
        Err(e) => Err(e)
    }
}

/// A wrapper struct to indicate that an Octocrab instance has been authenticated
/// with a user token.
pub struct AuthenticatedOctocrab(Octocrab);

impl Into<Octocrab> for AuthenticatedOctocrab {
    fn into(self) -> Octocrab {
        self.0
    }
}

/// Checks if path is an absolute path that points to a Git repository.
pub fn is_git_repository(path: &PathBuf) -> bool {
    let git = path.join(".git");
    return path.is_absolute() && path.is_dir() && git.is_dir();
}

/// The owner and name of a repository.
#[derive(Debug)]
pub struct RepoInfo {
    owner: String,
    repo_name: String,
}

impl RepoInfo {
    /// Returns a string formatted as "owner/repo_name".
    fn to_string(&self) -> String {
        let owner = &self.owner;
        let name = &self.repo_name;
        format!("{owner}/{name}")
    }
}

/// Extracts the repository name and the owner of the repository from a folder
/// that is a Git repository.
pub fn read_repo_info(path: &PathBuf) -> IOResult<RepoInfo> {
    if !is_git_repository(path) {
        return Err(IOError::new(
            Other,
            "path does not point to a Git repository",
        ));
    }
    let git_cfg = fs::read_to_string(path.join(".git/config"))?;
    let url_anchor = "url = ";
    let git_anchor = ".git";
    let start_index = git_cfg.find(url_anchor);
    let end_index = git_cfg.find(git_anchor);
    let url;
    match (start_index, end_index) {
        (Some(start), Some(end)) => {
            let url_start_index = start + url_anchor.len();
            url = git_cfg[url_start_index..end].to_string();
        }
        _ => {
            return Err(IOError::new(Other, "git config file lacks a valid url"));
        }
    };
    let chunks = url.rsplit("/").take(2).collect::<Vec<_>>();
    Ok(RepoInfo {
        owner: chunks[1].to_string(),
        repo_name: chunks[0].to_string(),
    })
}
