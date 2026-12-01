pub mod handlers;
pub mod models;
pub mod routes;
pub mod middleware;

use dotenvy::dotenv;
use sea_orm::{Database, DatabaseConnection}; 
use std::env;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}


#[tokio::main]
async fn main() {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = Database::connect(&database_url)
        .await
        .expect("Failed to connect to the database");

    let state = AppState { db };
    let app = routes::create_router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}