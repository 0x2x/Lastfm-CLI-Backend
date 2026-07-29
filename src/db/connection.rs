use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

pub struct Database {
    pub pool: SqlitePool,
}

impl Database { 
    pub async fn connect(url: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(url)
            .await?;

        Ok (Self {
            pool
        })
    }

    pub fn users(&self) -> Result<Self, sqlx::Error>
    {
        
    }
}