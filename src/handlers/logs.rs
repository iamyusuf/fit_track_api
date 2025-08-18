/*
Exercise Logging (Handles time-series data, transactions for atomic logs):
POST /logs: Log a session (routine ID, duration, sets/reps, notes).
GET /logs: User's log history with date filtering and aggregation (e.g., total sessions per week).
GET /logs/{id}: Detailed log view.
PUT /logs/{id}: Edit log.
DELETE /logs/{id}: Remove log.
*/

#[post("/logs")]
pub fn log_session() -> &'static str {
    "Session logged"
}

#[get("/logs")]
pub fn get_log_history() -> &'static str {
    "Log history"
}

#[get("/logs/<id>")]
pub fn get_log_details(id: u64) -> String {
    format!("Log details for {id}")
}

#[put("/logs/<id>")]
pub fn edit_log(id: u64) -> String {
    format!("Log {id} edited")
}

#[delete("/logs/<id>")]
pub fn remove_log(id: u64) -> String {
    format!("Log {id} removed")
}

pub fn routes() -> Vec<rocket::Route> {
    routes![
        log_session,
        get_log_history,
        get_log_details,
        edit_log,
        remove_log
    ]
}