use  crate::api::users::handlers;

use axum::{routing::{get, post }, Router};

pub fn router() -> Router {
    Router::new()
        .route("/", get(handlers::test())) // Get Req
        .route("/", post(handlers::test())) // Post Req
        // .route("/set", post(handlers::set_user())) TODO: Configure probably with JSON body
}