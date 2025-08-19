#[macro_use] extern crate rocket;

mod handlers;
use handlers::welcome::{index, delay};
mod middlewares;

mod db;
use db::stage as db_stage;

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    let config = rocket::Config {
        port: 8001,
        ..Default::default()
    };

    let _rocket = rocket::build()
        .configure(config)
        .attach(db_stage())
        .mount("/", routes![index, delay])
        .mount("/api", handlers::users::routes())
        .mount("/api", handlers::logs::routes())
        .mount("/api", handlers::routines::routes())
        .mount("/api", handlers::health::routes())
        .launch()
        .await;

    Ok(())
}
