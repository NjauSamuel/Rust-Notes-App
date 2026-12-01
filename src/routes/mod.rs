use axum::{routing::{get, post}, Router};
use crate::{
    handlers::{
        auth::{login, register},
        note::{create_note, get_notes},
    },
    AppState,
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/notes", get(get_notes).post(create_note))
        .with_state(state)
}
