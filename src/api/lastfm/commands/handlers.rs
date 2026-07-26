use axum::{Json, extract::Path, http::StatusCode};
use crate::api::lastfm::lastfm::{ LastFm };
use crate::models::lastfm_api;

pub async fn taste(Path((username, username_two)): Path<(String, String)>) -> String {
    format!("Comparing taste between {} and {}", username, username_two)
}

pub async fn userinformation(Path(username): Path<String>) -> Result<Json<lastfm_api::UserInfo>, StatusCode> {
    let api_key = std::env::var("LASTFM_API_KEY")
        .expect("LASTFM_API_KEY must be set");

    let lastfm = LastFm::new(api_key);

    let user = lastfm
        .user_info(&username)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(user))
}