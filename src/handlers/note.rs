use axum::{extract::State, http::StatusCode, Json};
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use crate::models::note::{self, CreateNote, Entity as Note};

//Get /notes
pub async fn get_notes(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<note::Model>>, StatusCode> {
    let notes = Note::find()
        .all(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(notes))
}

// Post /notes
pub async fn create_note(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateNote>,
) -> Result<(StatusCode, Json<note::Model>), StatusCode> {
    let new_note = note::ActiveModel {
        title: Set(payload.title),
         body: Set(payload.body),
        ..Default::default()
    };

    let inserted_note = new_note
        .insert(&db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(inserted_note)))
}

