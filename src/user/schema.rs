use serde::{Deserialize, Serialize};


#[derive(Deserialize, Serialize, Debug)]
pub struct RegisterUserSchema{
    pub username: String,
    pub email: String,
    pub password: String
}

#[derive(Deserialize, Serialize, Debug)]
pub struct LoginUserSchema{
    pub email: String,
    pub password: String
}