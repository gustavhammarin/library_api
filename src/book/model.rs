use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
#[allow(non_snake_case)]
pub struct BookModel {
    pub id: String,
    pub title: String,
    pub author: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[allow(non_snake_case)]
pub struct BookModelResponse{
    pub id: String,
    pub title: String,
    pub author: String
}