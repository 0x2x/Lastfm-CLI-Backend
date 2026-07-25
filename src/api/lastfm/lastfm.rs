use reqwest::Client;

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

    pub async fn user_info(&self, username: &str) -> Result<String, reqwest::Error> {
        let response = self.client
            .get(format!("https://ws.audioscrobbler.com/2.0/?method=user.getinfo&user={}&api_key={}&format=json", username, &self.api_key))
            .send()
            .await?;
        response.text().await
    }

    pub async fn nowplaying(&self, username: &str) -> Result<String, reqwest::Error> {
        let response = self.client
            .get(format!("https://ws.audioscrobbler.com/2.0/?method=user.getinfo&user={}&api_key={}&format=json", username, &self.api_key))
            .send()
            .await?;
        response.text().await
    }
}