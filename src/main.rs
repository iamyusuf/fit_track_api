#[macro_use] extern crate rocket;

mod handlers;
use handlers::welcome::{index, delay};
mod middlewares;

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    let config = rocket::Config {
        port: 8001,
        ..Default::default()
    };

    let _rocket = rocket::build()
        .configure(config)
        .mount("/", routes![index, delay])
        .mount("/api", handlers::users::routes())
        .mount("/api", handlers::logs::routes())
        .mount("/api", handlers::routines::routes())
        .launch()
        .await;

    Ok(())
}
