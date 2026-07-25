use axum::{Json, extract::Path, http::StatusCode};

pub async fn taste(Path((username, username_two)): Path<(String, String)>) -> String {
    format!("Comparing taste between {} and {}", username, username_two)
}

pub async fn userinformation(Path(username): Path<String>) -> String {
    format!("Fetching info for user: {}", username)
}