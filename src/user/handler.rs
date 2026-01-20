use std::sync::Arc;

use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use crate::{
    AppState,
    user::{
        model::{UserModel, UserModelResponse},
        schema::RegisterUserSchema,
    },
};

fn hash_password(password: &[u8]) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password, &salt).unwrap().to_string();
    password_hash
}

fn to_user_response(user: &UserModel) -> UserModelResponse {
    UserModelResponse {
        id: user.id.to_owned(),
        username: user.username.to_owned(),
        email: user.email.to_owned(),
    }
}

pub async fn register_user_handler(
    State(data): State<Arc<AppState>>,
    Json(body): Json<RegisterUserSchema>,
) -> Result<Json<UserModelResponse>, StatusCode> {
    let hashed_password = hash_password(&body.password.as_bytes());
    let id = Uuid::new_v4();

    let query_result = sqlx::query_as!(
        UserModel,
        r#"INSERT INTO users (id, username, email, hashed_password)
            VALUES ($1, $2, $3, $4) RETURNING id, username, email, hashed_password
         "#,
        id,
        body.username,
        body.email,
        hashed_password
    )
    .fetch_one(&data.db)
    .await;

    match query_result {
        Ok(res) => Ok(Json(to_user_response(&res))),
        Err(sqlx::Error::Database(db_err)) 
            if db_err.constraint() == Some("users_email_key") => Err(StatusCode::CONFLICT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR) 
    }
}


