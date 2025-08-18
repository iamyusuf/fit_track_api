/*
Workout Routines (Shows complex data modeling: routines have exercises as children):

POST /routines: Create a routine (name, description, exercises array).
GET /routines: List routines with pagination, filtering (e.g., by muscle group), and sorting.
GET /routines/{id}: Fetch details, including computed difficulty level (using goroutines for parallel calc).
PUT /routines/{id}: Update routine.
DELETE /routines/{id}: Delete (owner or admin only).
POST /routines/{id}/share: Generate a shareable link (short URL with custom logic).
*/

#[post("/routines")]
pub fn create_routine() -> &'static str {
    "Routine created"
}

#[get("/routines")]
pub fn list_routines() -> &'static str {
    "List of routines"
}

#[get("/routines/<id>")]
pub fn get_routine(id: u64) -> String {
    format!("Details of routine {id}")
}

#[put("/routines/<id>")]
pub fn update_routine(id: u64) -> String {
    format!("Routine {id} updated")
}

#[delete("/routines/<id>")]
pub fn delete_routine(id: u64) -> String {
    format!("Routine {id} deleted")
}

#[post("/routines/<id>/share")]
pub fn share_routine(id: u64) -> String {
    format!("Shareable link for routine {id}")
}

pub fn routes() -> Vec<rocket::Route> {
    routes![
        create_routine,
        list_routines,
        get_routine,
        update_routine,
        delete_routine,
        share_routine
    ]
}
