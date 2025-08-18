#[post("/users/register")]
pub fn register_user() -> &'static str {
    "User registered"
}

#[post("/users/login")]
pub fn login_user() -> &'static str {
    "User logged in"
}

#[get("/users/<id>")]
pub fn get_user(id: u64) -> String {
    format!("User {id} details")
}

#[put("/users/<id>")]
pub fn update_user(id: u64) -> String {
    format!("User {id} updated")
}

#[delete("/users/<id>")]
pub fn delete_user(id: u64) -> String {
    format!("User {id} deleted")
}

pub fn routes() -> Vec<rocket::Route> {
    routes![register_user, login_user, get_user, update_user, delete_user]
}