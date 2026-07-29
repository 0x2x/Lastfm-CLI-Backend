use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateUserDTO {
    pub id: String,
    pub username: String,
    pub token: String
}

#[derive(Deserialize)]
pub struct SigninDTO {
    pub username: String,
    pub token: String
}
