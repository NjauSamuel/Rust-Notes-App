use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

// Maps to the "notes" table & serializes to JSON
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Deserialize, Serialize)]
#[sea_orm(table_name = "notes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: String,
    pub body: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

// Incomming JSON payload (FormRequest equivalent)
#[derive(Deserialize)]
pub struct CreateNote {
    pub title: String,
    pub body: String,
}