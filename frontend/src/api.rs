use gloo_net::http::Request;
use serde::{de::DeserializeOwned, Serialize};

const BASE_URL: &str = match option_env!("API_BASE_URL") {
    Some(url) => url,
    None => "http://localhost:3000",
};

pub fn base_url() -> &'static str {
    BASE_URL
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ApiError {
    pub error: String,
}

pub async fn post_json<T: Serialize, R: DeserializeOwned>(
    path: &str,
    body: &T,
) -> Result<R, String> {
    let url = format!("{BASE_URL}{path}");
    let resp = Request::post(&url)
        .header("Content-Type", "application/json")
        .credentials(web_sys::RequestCredentials::Include)
        .json(body)
        .map_err(|e| format!("Request build error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if resp.ok() {
        resp.json::<R>()
            .await
            .map_err(|e| format!("Parse error: {e}"))
    } else {
        let err = resp
            .json::<ApiError>()
            .await
            .map(|e| e.error)
            .unwrap_or_else(|_| "Unknown error".to_string());
        Err(err)
    }
}

pub async fn get_json<R: DeserializeOwned>(path: &str) -> Result<R, String> {
    let url = format!("{BASE_URL}{path}");
    let resp = Request::get(&url)
        .credentials(web_sys::RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if resp.ok() {
        resp.json::<R>()
            .await
            .map_err(|e| format!("Parse error: {e}"))
    } else {
        let err = resp
            .json::<ApiError>()
            .await
            .map(|e| e.error)
            .unwrap_or_else(|_| "Unknown error".to_string());
        Err(err)
    }
}

pub async fn post_empty(path: &str) -> Result<(), String> {
    let url = format!("{BASE_URL}{path}");
    let resp = Request::post(&url)
        .credentials(web_sys::RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if resp.ok() {
        Ok(())
    } else {
        let err = resp
            .json::<ApiError>()
            .await
            .map(|e| e.error)
            .unwrap_or_else(|_| "Unknown error".to_string());
        Err(err)
    }
}

pub async fn post_refresh<R: DeserializeOwned>(path: &str) -> Result<R, String> {
    let url = format!("{BASE_URL}{path}");
    let resp = Request::post(&url)
        .credentials(web_sys::RequestCredentials::Include)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if resp.ok() {
        resp.json::<R>()
            .await
            .map_err(|e| format!("Parse error: {e}"))
    } else {
        let err = resp
            .json::<ApiError>()
            .await
            .map(|e| e.error)
            .unwrap_or_else(|_| "Unknown error".to_string());
        Err(err)
    }
}
