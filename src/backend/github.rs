use octocrab::{Octocrab, Result, auth::{DeviceCodes, OAuth}, instance, params};
use http::header::ACCEPT;
use secrecy::SecretString;

/// The application's client ID - kept private and untracked by Git to prevent impersonation.
const CLIENT_ID: &'static str = include_str!("../../secret.env");

/// Initializes a Github API client to start authenticating a user.
pub fn init_auth_octocrab() -> Result<Octocrab> {
    Octocrab::builder()
        .base_uri("https://github.com")?
        .add_header(ACCEPT, "application/json".to_string())
        .build()
}

/// Given a Github client, produces the codes necessary to start authenticating the user.
pub async fn get_device_codes(octo: &Octocrab) -> Result<DeviceCodes> {
    octo.authenticate_as_device(&SecretString::from(CLIENT_ID), vec!["repo", "user"]).await
}

/// Given a Github client and the codes it has generated, polls Github until the user has
/// authorized the OAuth app.
pub async fn get_auth_codes(octo: &Octocrab, device_code: &DeviceCodes) -> Result<OAuth> {
    device_code.poll_until_available(octo, &SecretString::from(CLIENT_ID)).await
}

pub async fn html_from_github_markdown(md: &String) -> Option<String> {
    instance().markdown()
        .render(md)
        .mode(params::markdown::Mode::Gfm)
        .context("owner/repo")
        .send()
        .await.ok()
}

/// Initalizes a Github API client endowed with a user's access token so that it can take
/// actions on behalf of a user.
pub fn init_user_octocrab(token: String) -> Result<Octocrab>{
    Octocrab::builder()
        .personal_token(SecretString::from(token))
        .build()
}