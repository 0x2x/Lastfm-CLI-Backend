use serde::{Deserialize, Serialize};

// Custom Models : Purposely made

#[derive(Debug, Deserialize, Serialize)]
pub struct UserInfo {
    pub user: GetInfoAPI,
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct nowplaying {
    pub recenttracks: recentTracks,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TasteResponse {
    pub user_one: String,
    pub user_two: String,
    pub shared_artists: Vec<String>,
    pub compatibility_score: f32
}

#[derive(Debug, Deserialize)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct recentTracksUser {
    pub recenttracks: RecentTracks,
}

#[derive(Debug, Deserialize)]
pub struct RecentTracks {
    pub track: Vec<Track>
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct recentTracks {
    pub track: Vec<Track>,
    #[serde(rename="@attr")]
    pub attr: Attr
}

#[derive(Debug, Deserialize, Serialize)] // TODO: ignore snake_case
pub struct Track {
    pub artist: artist,
    pub date: date,
    pub mbid: String,
    pub name: String,
    pub image: Vec<Image>,
    pub url: String,
    pub streamable: String,
    pub album: Album
}

#[derive(Debug, Deserialize, Serialize)] // TODO: ignore snake_case
#[allow(non_camel_case_types, non_snake_case)]
pub struct Attr {
    user: String,
    totalPages: String,
    page: String,
    perPage: String,
    total: String

}

#[derive(Debug, Deserialize, Serialize)]
pub struct GetInfoAPI {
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
pub struct User {
    pub name: String,
    pub playcount: String,
    pub artist_count: String,
    pub album_count: String,
    pub track_count: String
}


// Common Models : From LAST.FM

#[derive(Debug, Deserialize, Serialize)]
pub struct Image {
    pub size: String,

    #[serde(rename = "#text")]
    pub url: String

    /*
        Represents
    "image": [
						{
							"size": "small",
							"#text": "https://lastfm.freetls.fastly.net/i/u/34s/2a96cbd8b46e442fc41c2b86b821562f.png"
						},
						{
							"size": "medium",
							"#text": "https://lastfm.freetls.fastly.net/i/u/64s/2a96cbd8b46e442fc41c2b86b821562f.png"
						},
						{
							"size": "large",
							"#text": "https://lastfm.freetls.fastly.net/i/u/174s/2a96cbd8b46e442fc41c2b86b821562f.png"
						},
						{
							"size": "extralarge",
							"#text": "https://lastfm.freetls.fastly.net/i/u/300x300/2a96cbd8b46e442fc41c2b86b821562f.png"
						}
					],
     */
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_camel_case_types)]
pub struct artist {
    url: String,
    name: String,
    image: Vec<Image>,
    mbid: String
}


#[derive(Debug, Deserialize, Serialize)]
pub struct Registered {
    pub unixtime: String,
    #[serde(rename = "#text")]
    pub timestamp: i64
}



#[derive(Debug, Deserialize, Serialize)]
#[allow(non_camel_case_types)]
pub struct date {
    pub uts: String,
    #[serde(rename = "#text")]
    pub timestamp: String
}


#[derive(Debug, Deserialize, Serialize)]
#[allow(non_camel_case_types)]
pub struct Album {
    pub mbid: String,
    #[serde(rename = "#text")]
    pub text: String
}