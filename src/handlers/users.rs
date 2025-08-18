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

#[derive(serde::Serialize)]
pub struct NewUserResponse {
    id: u64,
    message: String,
}

#[derive(serde::Serialize)]
pub struct LoginResponse {
    access_token: String,
    refresh_token: String,
}


#[post("/users/register", data = "<new_user>")]
pub fn register_user(new_user: Json<NewUserRequest>) -> Json<NewUserResponse> {
    println!("New user registration: {:?}", new_user);
    println!("Email: {}, Username: {}", new_user.email, new_user.username);
    Json(NewUserResponse {
        id: 1,
        message: "User registered".into(),
    })
}

#[post("/users/login")]
pub fn login_user() -> Json<LoginResponse> {
    Json(LoginResponse {
        access_token: "some_access_token".into(),
        refresh_token: "some_refresh_token".into(),
    })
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