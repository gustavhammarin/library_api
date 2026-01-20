use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Debug, sqlx::FromRow)]
#[allow(non_snake_case)]
pub struct UserModel{
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub hashed_password: String
}

#[derive(Deserialize,Serialize, Debug)]
#[allow(non_snake_case)]
pub struct UserModelResponse{
    pub id: Uuid,
    pub username: String,
    pub email: String
}