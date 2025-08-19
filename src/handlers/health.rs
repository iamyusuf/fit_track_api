use rocket::State;
use rocket::serde::json::Json;
use sea_orm::DatabaseConnection;

#[get("/health/liveness")]
pub fn liveness() -> Json<&'static str> {
    Json("alive")
}

#[get("/health/readiness")]
pub async fn readiness(db: &State<DatabaseConnection>) -> Json<&'static str> {
    // Try a simple query to check DB connection
    if db.ping().await.is_ok() {
        Json("ready")
    } else {
        Json("not ready")
    }
}

pub fn routes() -> Vec<rocket::Route> {
    routes![liveness, readiness]
}
