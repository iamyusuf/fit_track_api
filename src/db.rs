use sea_orm::{Database, DatabaseConnection};
use dotenvy::dotenv;
use std::env;
use rocket::fairing::{AdHoc};

pub async fn establish_connection() -> DatabaseConnection {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");
    Database::connect(&database_url)
        .await
        .expect("Failed to connect to the database")
}

pub fn stage() -> AdHoc {
    AdHoc::try_on_ignite("Database Pool", |rocket| async move {
        match establish_connection().await {
            conn => Ok(rocket.manage(conn)),
        }
    })
}
