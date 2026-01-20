use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Default)]
pub struct FilterOptions{
    pub page: Option<usize>,
    pub limit: Option<usize>
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CreateBookSchema{
    pub title: String,
    pub author: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateBookSchema{
    pub title: Option<String>,
    pub author: Option<String>
}