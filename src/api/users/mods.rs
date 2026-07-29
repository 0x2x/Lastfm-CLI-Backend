use  crate::api::users::handlers;

use axum::{routing::{get, post }, Router};

pub fn router() -> Router {
    Router::new()
        .route("/", get(handlers::generate_token())) // Get Req
        // .route("/user/{}", get(handlers::get_user()))
        .route("/", post(handlers::generate_token())) // Post Req
        // .route("/set", post(handlers::set_user())) TODO: Configure probably with JSON body
        // .route("/create_account", post(handlers::create_account())
}