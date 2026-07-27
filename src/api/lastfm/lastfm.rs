use reqwest::Client;
use crate::models::lastfm_api;

pub struct LastFm {
    client: Client,
    api_key: String,
}

impl LastFm {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key
        }
    }

    pub async fn user_info(&self, username: &str) -> Result<lastfm_api::UserInfo, reqwest::Error> {
        self.client
            .get(format!("https://ws.audioscrobbler.com/2.0/?method=user.getinfo&user={}&api_key={}&format=json", username, &self.api_key))
            .send()
            .await?
            .json::<lastfm_api::UserInfo>()
            .await
    }

    pub async fn recent_tracks(&self, username: &str) -> Result<lastfm_api::recentTracksUser, reqwest::Error> {
        self.client
            .get(format!("https://ws.audioscrobbler.com/2.0/?method=user.getrecenttracks&user={}&api_key={}&format=json&limit=1&extended=1", username, &self.api_key))
            .send()
            .await?
            .json::<lastfm_api::recentTracksUser>()
            .await
    }

    pub async fn nowplaying(&self, username: &str) -> Result<lastfm_api::nowplaying, reqwest::Error> {
        self.client
            .get(format!("https://ws.audioscrobbler.com/2.0/?method=user.getrecenttracks&user={}&api_key={}&format=json&limit=1&extended=1", username, &self.api_key))
            .send()
            .await?
            .json::<lastfm_api::nowplaying>()
            .await
    }
}