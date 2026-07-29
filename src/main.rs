use tokio;
use std::env;
use lastfm_backend::api;
use std::net::SocketAddr;
// use crate::db::DB;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    // Load ENV
    dotenvy::dotenv().ok();
    let LASTFM_API_KEY = env::var("LASTFM_API_KEY")
        .expect("LASTFM_API_KEY must be set in your environment");
    let host_str = std::env::var("HOST_ADDRESS").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port_str = std::env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let host: std::net::IpAddr = host_str
        .parse()
        .expect("HOST_ADDRESS must be a valid ip address");
    let port: u16 = port_str
        .parse()
        .expect("SERVER_PORT must be a valid 16-bit number");
    let addr = SocketAddr::from((host, port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap();

    // Connect to database
    let users_path = "Users/ray/Documents/Projects/lastfm-project/lastfm-backend/src/databases/users.db";
    let db_path = format!("sqlite:///{}", users_path);
    // let app = DB::new(db_path).await?;
    tracing::info!("==> database connected to {}", users_path);

    // Launch web Server
    tracing::info!("==> Server running on http://{}", addr);
    axum::serve(listener, api::mods::app_router()).await.unwrap();
}
