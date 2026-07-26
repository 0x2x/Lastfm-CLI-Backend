use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct UserInfo {
    pub user: Get_Info_Api,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Get_Info_Api {
    pub name: String,
    pub age: String,
    pub subscriber: String,
    pub realname: String,
    pub bootstrap: String,
    pub playcount: String,
    pub artist_count: String,
    pub playlists: String,
    pub track_count: String,
    pub album_count: String,
    pub image: Vec<Image>,
    pub registered: Registered,
    pub country: String,
    pub gender: String,
    pub url: String,
    #[serde(rename="type")]
    pub user_type: String
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Image {
    pub size: String,

    #[serde(rename = "#text")]
    pub url: String
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Registered {
    pub unixtime: String,

    #[serde(rename = "#text")]
    pub timestamp: i64
}
#[derive(Debug, Deserialize, Serialize)]
pub struct User {
    pub name: String,
    pub playcount: String,
    pub artist_count: String,
    pub album_count: String,
    pub track_count: String
}

