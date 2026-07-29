use axum::{routing::post, Json, Router};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use argon2:: {
    password_hash:: {
        rand_core::OsRng,
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString
    },
    Argon2
};
use std::env;
// use rand::{
//     rngs::OsRng,
//     RngCore,
// };

use crate::api::users::models::{CreateUserDTO, SigninDTO};
use crate::models::user::{User};

pub fn generate_token() -> String {
    // let mut bytes = [0u8; 32];
    // OsRng.fill_bytes(&mut bytes);

    // hex::encode(bytes)
    String::new()
}

pub fn login(Json(payload): Json<SigninDTO>) -> Json<SigninDTO> {
    let response = SigninDTO {
        token: String::new(),
        username: String::new()
    };
    Json(response)
}

pub fn register(Json(payload): Json<CreateUserDTO>) -> Json<CreateUserDTO> {
    let response = CreateUserDTO { 
        token: String::new(),
        id: String::new(),
        username: String::new()
    };
    Json(response)
}

pub fn init_user(username: &str) {
    // Functions will run this function such as get_user, register, login to help with initalizing the user
    let api_key = std::env::var("LASTFM_API_KEY")
        .expect("LASTFM_API_KEY must be set");

    let lastfm = LastFm::new(api_key);

    let user = lastfm
        .user_info(&username)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    Ok(Json(user))
}

pub fn get_user(Json(payload): Json<User>) -> Json<User> {
    let response = User {
        lastfm_username: String::new(),
        bio: String::new(),
        top_artist: String::new(),
        top_album: String::new(),
        top_track: String::new(),
        id: 3, // TODO: Get actual data
        top_artist_playcount: 4,
        top_album_playcount: 5,
        top_track_playcount: 6
    };
    Json(response)
}