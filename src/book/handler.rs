
use std::sync::Arc;

use axum::{Json, extract::{Path, Query, State}, http::StatusCode,};
use uuid::Uuid;

use crate::{AppState, book::{model::{BookModel, BookModelResponse}, schema::{CreateBookSchema, FilterOptions, UpdateBookSchema}}};

fn to_book_response(book: &BookModel) -> BookModelResponse {
    BookModelResponse {
        id: book.id.to_owned(),
        title: book.title.to_owned(),
        author: book.author.to_owned(),
    }
}

pub async fn book_list_handler(
    Query(opts): Query<FilterOptions>,
    State(data): State<Arc<AppState>>
) -> Result<Json<Vec<BookModelResponse>>,StatusCode>{
    
    let limit = opts.limit.unwrap_or(10);
    let offset = (opts.page.unwrap_or(1) - 1) * limit;

    let books = sqlx::query_as!(
        BookModel,
        r#"SELECT * FROM books ORDER by id LIMIT $1 OFFSET $2"#,
        limit as i64,
        offset as i64
    )
    .fetch_all(&data.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    let book_responses = books
        .iter()
        .map(to_book_response)
        .collect::<Vec<BookModelResponse>>();

    Ok(Json(book_responses))
}

pub async fn book_create_handler(
    State(data): State<Arc<AppState>>,
    Json(body): Json<CreateBookSchema>
) -> Result<Json<BookModelResponse>, StatusCode>{
    let id = uuid::Uuid::new_v4();

    let book = sqlx::query_as!(
        BookModel,
        r#"INSERT INTO books (id, title, author) VALUES ($1, $2, $3)
        RETURNING id, title, author"#,
        id, body.title, body.author
    )
    .fetch_one(&data.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response = to_book_response(&book);

    Ok(Json(response))
}

pub async fn book_delete_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<StatusCode, StatusCode>{

    let query_result = sqlx::query!(
        r#"DELETE FROM books WHERE id = $1"#,
        id
    ).execute(&data.db)
    .await;

    match query_result {
        Ok(res) if res.rows_affected() == 1 => Ok(StatusCode::NO_CONTENT),
        Ok(_) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn book_update_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateBookSchema>
) -> Result<Json<BookModelResponse>, StatusCode>{

    let updated_book = sqlx::query_as!(
        BookModel,
        r#"UPDATE books SET title = $1, author = $2 WHERE id = $3 RETURNING id, title, author"#,
        body.title, body.author, id
    )
    .fetch_one(&data.db)
    .await;

    match updated_book {
        Ok(book) => Ok(Json(to_book_response(&book))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

pub async fn book_get_handler(
    State(data): State<Arc<AppState>>,
    Path(id): Path<Uuid>
) -> Result<Json<BookModelResponse>, StatusCode>{

    let query_result = sqlx::query_as!(
        BookModel,
        r#"SELECT * FROM books WHERE id = $1"#,
        id
    )
    .fetch_one(&data.db)
    .await;

    match query_result{
        Ok(book) => Ok(Json(to_book_response(&book))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
}