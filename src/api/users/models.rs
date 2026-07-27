use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateUserDTO {
    pub id: u32,
    pub email: String,
    pub username: String,
    pub password: String
}