use sqlx;
// TODO: Work Db.rs

fn init() {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect("/Users/ray/Documents/Projects/lastfm-project/lastfm-backend/src/databases/users.db");
}
