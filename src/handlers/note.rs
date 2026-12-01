use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use crate::{
    middleware::auth::AuthUser,
    models::note::{self, CreateNote, Entity as Note},
    AppState,
};

// GET /notes (Authorized: only returns notes owned by the authenticated user)
pub async fn get_notes(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<note::Model>>, StatusCode> {
    let notes = Note::find()
        .filter(note::Column::UserId.eq(auth.user_id))
        .all(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(notes))
}

// POST /notes (Authorized: assigns note to authenticated user + auto-populates timestamps)
pub async fn create_note(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateNote>,
) -> Result<(StatusCode, Json<note::Model>), StatusCode> {
    let new_note = note::ActiveModel {
        user_id: Set(auth.user_id),
        title: Set(payload.title),
        body: Set(payload.body),
        ..Default::default()
    };

    let inserted_note = new_note
        .insert(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(inserted_note)))
}
