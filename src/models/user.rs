use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub lastfm_username: String,
    pub id: u32,
    pub bio: String,
    pub top_artist: String,
    pub top_album: String,
    pub top_track: String,
    pub top_artist_playcount: u32,
    pub top_album_playcount: u32,
    pub top_track_playcount: u32,
    
}
