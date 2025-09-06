use sea_orm::{Database, DatabaseConnection};
use std::env;

pub async fn get_database_connection() -> DatabaseConnection {
    // .env -> DATABASE_URL
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    // Connection
    Database::connect(&database_url)
        .await
        .expect("Failed to connect to database")
}
