-- Add migration script here

CREATE TABLE users (
    id BIGSERIAL PRIMARY KEY,
    tg_id TEXT
);

CREATE TABLE purchases (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT REFERENCES Users(id) ON DELETE CASCADE,
    name TEXT,
    cost TEXT,
    status TEXT
);

ALTER TABLE users
ADD CONSTRAINT user_th_id_key UNIQUE (tg_id);

ALTER TABLE purchases
ADD COLUMN created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
ADD COLUMN reminded BOOLEAN DEFAULT FALSE;
