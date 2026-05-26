CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE lobbies (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code          VARCHAR(6) NOT NULL UNIQUE,
    game_type     TEXT NOT NULL,
    host_nickname TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'waiting',
    max_players   SMALLINT NOT NULL DEFAULT 10 CHECK (max_players BETWEEN 2 AND 10),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX lobbies_status_created_idx ON lobbies (status, created_at);

CREATE TABLE lobby_players (
    lobby_id  UUID NOT NULL REFERENCES lobbies(id) ON DELETE CASCADE,
    nickname  TEXT NOT NULL,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (lobby_id, nickname)
);
