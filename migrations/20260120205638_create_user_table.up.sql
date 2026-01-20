-- Add up migration script here
CREATE TABLE IF NOT EXISTS users(
    id UUID PRIMARY KEY NOT NULL,
    username VARCHAR(100) NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    hashed_password VARCHAR(300) NOT NULL
);