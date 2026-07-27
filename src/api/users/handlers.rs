use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use crate::api::users::models::CreateUserDTO;

pub fn test() {
    "This is a test";
}

pub fn set_user(Json(payload): Json<CreateUserDTO>) -> Json<CreateUserDTO> {
    let response = CreateUserDTO {
        id: 1337, // TODO: Configured UUID to be generated and set
        username: payload.username,
        email: payload.email,
        password: payload.password
    };
    Json(response)
}