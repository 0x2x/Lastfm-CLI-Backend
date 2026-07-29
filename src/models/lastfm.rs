use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lastfm {
    pub user_id: u32, // Connects to lastfm-backend/src/models/user.rs
    pub username: String,
    pub total_scrobbles: u32,
    pub top_artist: Artist,
    pub top_album: Album,
    pub top_track: Track,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Artist {
    artist_name: String,
    artist_scrobbles: u32,
    album_scrobbles: u32,
    track_scrobbles: u32,
    spotify_artist_url: String,
    lastfm_artist_url: String
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct Album {
    artist_name: String,
    artist_scrobbles: u32,
    album_name: String,
    album_scrobbles: u32,
    spotify_album_url: String,
    lastfm_album_url: String
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct Track {
    artist_name: String,
    artist_scrobbles: u32,
    album_name: String,
    album_scrobbles: u32,
    track_name: String,
    track_scrobbles: u32,
    spotify_track_url: String,
    lastfm_track_url: String
}