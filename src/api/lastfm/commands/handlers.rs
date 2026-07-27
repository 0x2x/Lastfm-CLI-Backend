use axum::{Json, extract::Path, http::StatusCode};
use crate::api::lastfm;
use crate::api::lastfm::lastfm::{ LastFm };
use crate::models::lastfm_api;

// TODO: Fix
// pub async fn taste(Path((username, username_two)): Path<String>) -> Result<Json<lastfm_api::TasteResponse>, StatusCode> {
//     let api_key = std::env::var("LASTFM_API_KEY")
//         .expect("LASTFM_API_KEY must be set");

//     let lastfm = LastFm::new(api_key);

//     let user_one = lastfm
//         .recent_tracks(&username)
//         .await
//         .map_err(|_| StatusCode::BAD_GATEWAY)?;

//     let user_two = lastfm
//         .recent_tracks(&username_two)
//         .await
//         .map_err(|_| StatusCode::BAD_GATEWAY)?;

//     // TODO: Compare
//     let shared_artists = compare_artist(
//         &user_one,
//         &user_two
//     );
//     Ok(Json(user_one))
// }

// fn compare_artist(user_one: &lastfm_api::recentTracksUser, user_two: &lastfm_api::recentTracksUser) -> Vec<String>{
//     let artists_one: Vec<String> = user_one
//         .recenttracks
//         .iter()
//         .map(|track| track.artist.clone())
//         .clone();

//     let artists_one: Vec<String> = user_one
//         .tracks
//         .iter()
//         .map(|track| track.artist.clone())
//         .clone();

    
//     artists_one
//         .into_iter()
//         .filter(|artist| artists_one.contains(artist))
//         .collect()
// }

fn caclulate_score(shared: &Vec<String>) -> f32 {
    let max_score = 100.0;
    let score = shared.len() as f32 * 5.0;
    score.min(max_score)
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

pub async fn nowplaying(Path(username): Path<String>) -> Result<Json<lastfm_api::nowplaying>, StatusCode> {
    let api_key = std::env::var("LASTFM_API_KEY")
        .expect("LASTFM_API_KEY must be set");

    let lastfm = LastFm::new(api_key);
    let user = lastfm
        .nowplaying(&username)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(user))
}