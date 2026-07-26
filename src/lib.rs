pub mod models { // Models for backend
    pub mod lastfm;
    pub mod lastfm_api;
    pub mod user;
}

pub mod db { // Database use
    pub mod db;
}

pub mod api {
    pub mod mods; // Direct pathways
    pub mod lastfm {
        pub mod lastfm; // Does all LastFM APIS
        pub mod commands {
            pub mod handlers;
            pub mod models;
            pub mod mods;
        }
    }
    pub mod users { // Dedicated folder for actions
        pub mod handlers;
        pub mod models;
        pub mod mods;
    }
}