use std::time::Duration;
use rocket::tokio::time::sleep;

#[get("/")]
pub fn index() -> &'static str {
	"Welcome to Rocket"
}

#[get("/delay/<seconds>")]
pub async fn delay(seconds: u64) -> String {
    sleep(Duration::from_secs(seconds)).await;
    format!("Waited for {seconds} seconds")
}
