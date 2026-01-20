use std::sync::Arc;

use axum::{Json, Router, response::IntoResponse, routing::{delete, get, post}};
use dotenvy::dotenv;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::net::TcpListener;

use crate::{book::handler::{book_create_handler, book_delete_handler, book_get_handler, book_list_handler, book_update_handler}, user::handler::register_user_handler};

mod book;
mod user;
pub struct AppState {
    db: PgPool,
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
    {
        Ok(pool) => pool,
        Err(_) => std::process::exit(1),
    };

    let app = Router::new()
        .route("/api/v1/healthcheck", get(health_check_handler))
        .route("/book", get(book_list_handler).post(book_create_handler))
        .route("/book/{id}", delete(book_delete_handler).patch(book_update_handler).get(book_get_handler))
        .route("/register", post(register_user_handler))
        .with_state(Arc::new(AppState { db: pool.clone() }));

    println!("Server started successfully at 0.0.0.0:8080");

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

pub async fn health_check_handler() -> impl IntoResponse {
    const MESSAGE: &str = "API Services";

    let json_response = serde_json::json!({
        "status": "ok",
        "message": MESSAGE
    });

    Json(json_response)
}
