use derive_more::{Display, From};
use serde_json::json;
use std::env;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, From, Display)]
pub enum Error {
    BadCredentials,
    #[from]
    String(String),
    #[from]
    Reqwest(reqwest::Error),
    #[from]
    Env(env::VarError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::BadCredentials | Self::String(_) => None,
            Self::Reqwest(e) => Some(e),
            Self::Env(e) => Some(e),
        }
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Self::String(s.to_string())
    }
}

pub async fn authenticate(
    http: &reqwest::Client,
    username: &mut Option<String>,
    action: &str,
    (smithy_url, smithy_token): (&str, &str),
) -> Result<Option<mancer_common::player::Id>> {
    if username.is_none() {
        *username = Some(action.to_string());
        return Ok(None);
    }

    let url = format!("{smithy_url}/api/login");
    let response = http
        .post(&url)
        .header("Authorization", format!("Bearer {smithy_token}"))
        .header("Accept", "application/json")
        .json(&json!({ "username": username, "passphrase": action }))
        .send()
        .await?;

    let player = handle_auth_response(response).await?;
    Ok(Some(player))
}

async fn handle_auth_response(response: reqwest::Response) -> Result<mancer_common::player::Id> {
    let status = response.status();
    if !status.is_success() {
        return Err(Error::BadCredentials);
    }

    authenticated_player(response).await
}

async fn authenticated_player(response: reqwest::Response) -> Result<mancer_common::player::Id> {
    let body = response.json::<serde_json::Value>().await?;
    let Some(rem_id) = body.get("rem_id").and_then(serde_json::Value::as_str) else {
        return Err(Error::from("Failed to get rem_id from response"));
    };
    mancer_common::player::Id::try_from(rem_id).map_err(|err| Error::from(err.to_string()))
}
