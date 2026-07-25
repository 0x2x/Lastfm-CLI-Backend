use axum::Router;
use crate::api::users;
use crate::api::lastfm;


// This file will help redirect pathways
pub fn app_router() -> Router {
    Router::new()
        .nest("/v1/users", users::mods::router()) // /v1/users
        .nest("/v1/lastfm/commands", lastfm::commands::mods::router())
}