use axum::{routing::get, Router};
use sea_orm::DatabaseConnection;
use crate::handlers::note::{create_note, get_notes};

pub fn create_router(db: DatabaseConnection) -> Router {
    Router::new()
        .route("/notes", get(get_notes).post(create_note))
        .with_state(db)
}
