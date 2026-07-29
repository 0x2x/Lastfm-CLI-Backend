use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};


pub struct DB {
    pool: SqlitePool
}

impl DB {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }

    // pub async fn get_user(&self, username: &str) -> Result<Option<user::user>, sqlx::Error> { TODO: Generate functions
    //     let user = sqlx::query_as!(
    //         UserInfo,
    //         "SELECT id, username, lastfm_username FROM users WHERE username = ?",
    //         username
    //     );
        
    // }
    // pub async fn user_info(&self, username: &str) -> Result<String, sqlx::Error> {
    //     let result = sqlx::query!("SELECT username FROM users WHERE username = ?", username)
    //         .fetch_one(&self.pool)
    //         .await?;

    //     Ok(result.username)
    // }
}



#[cfg(test)]
fn test_db() {
    let db = DB::new("");
    
}