use std::time::Duration;

use rocket::tokio::time::sleep;

#[macro_use] extern crate rocket;

#[get("/")]
fn index() -> &'static str {
    "Welcome to Rocket"
}


#[get("/delay/<seconds>")]
async fn delay(seconds: u64) -> String {
    sleep(Duration::from_secs(seconds)).await;
    format!("Waited for {seconds} seconds")
}

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    let config = rocket::Config {
        port: 8001,
        ..Default::default()
    };

    let _rocket = rocket::build()
        .configure(config)
        .mount("/", routes![index, delay])
        .launch()
        .await;

    Ok(())
}
