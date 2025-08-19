use rocket::State;
use rocket::serde::json::Json;
use sea_orm::DatabaseConnection;

#[get("/health/liveness")]
pub fn liveness() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "alive"}))
}

#[get("/health/readiness")]
pub async fn readiness(db: &State<DatabaseConnection>) -> Json<serde_json::Value> {
    // Try a simple query to check DB connection
    if db.ping().await.is_ok() {
        Json(serde_json::json!({"status": "ready"}))
    } else {
        Json(serde_json::json!({"status": "not ready"}))
    }
}

pub fn routes() -> Vec<rocket::Route> {
    routes![liveness, readiness]
}
