use octocrab::{auth::{DeviceCodes, OAuth}, *};
use http::header::ACCEPT;
use secrecy::SecretString;

/// Gets the client ID of the OAuth app. The file that stores the client ID
/// is intentionally not tracked by Git for security reasons.
pub fn get_client_id() -> SecretString {
    SecretString::from(include_str!("../../secret.env"))
}

/// Initializes a Github API client.
pub fn init_octocrab() -> Result<Octocrab> {
    Octocrab::builder()
        .base_uri("https://github.com")?
        .add_header(ACCEPT, "application/json".to_string())
        .build()
}

/// Given a Github client, produces the codes necessary to start authenticating the user.
pub async fn get_device_codes(octo: &Octocrab) -> Result<DeviceCodes> {
    octo.authenticate_as_device(&SecretString::from(get_client_id()), vec!["repo"]).await
}

/// Given a Github client and the codes it has generated, polls Github until the user has
/// authorized the OAuth app.
pub async fn get_auth_codes(octo: &Octocrab, device_code: &DeviceCodes) -> Result<OAuth> {
    device_code.poll_until_available(octo, &SecretString::from(get_client_id())).await
}