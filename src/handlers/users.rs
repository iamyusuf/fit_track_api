/***
* User Management (Demonstrates auth, hashing with bcrypt, and role-based access):
* POST /users/register: Create a new user (email, password, username).
* POST /users/login: Authenticate and return JWT.
* GET /users/{id}: Get user profile (with caching).
* PUT /users/{id}: Update profile (e.g., upload avatar).
* DELETE /users/{id}: Soft delete (admin only).
*/

use rocket::serde::json::Json;


#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct NewUserRequest {
    email: String,
    password: String,
    username: String,
}

#[post("/users/register", data = "<new_user>")]
pub fn register_user(new_user: Json<NewUserRequest>) -> &'static str {
    println!("New user registration: {:?}", new_user);
    println!("Email: {}, Username: {}", new_user.email, new_user.username);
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