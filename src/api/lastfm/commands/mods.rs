use  crate::api::lastfm::commands::handlers;

use axum::{routing::{get }, Router};

pub fn router() -> Router {
    Router::new()
        // .route("/taste/{username}/{username_two}", get(handlers::taste)) // TODO: Learn how to do params for paths
        .route("/userinfo/{username}", get(handlers::userinformation))
        .route("/nowplaying/{username}", get(handlers::nowplaying))
}