-- Add up migration script here
CREATE TABLE IF NOT EXISTS books(
    id UUID PRIMARY KEY NOT NULL,
    title VARCHAR(200) NOT NULL,
    author VARCHAR(100) NOT NULL
);