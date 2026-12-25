-- Version 1. Never edit this file after the first public server ran it:
-- add another file to MIGRATIONS in db.rs instead.

CREATE TABLE players (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    -- SHA-256 of the secret, so a stolen database opens no account.
    token_hash  BLOB    NOT NULL UNIQUE,
    friend_code TEXT    NOT NULL UNIQUE,
    name        TEXT    NOT NULL DEFAULT '',
    -- `Identity::encode`, and the name again for sorting. Empty at first.
    identity    TEXT    NOT NULL DEFAULT '',
    -- `Standing::encode`.
    standing    TEXT    NOT NULL,
    -- Always the sum of the player's ledger.
    crowns      INTEGER NOT NULL DEFAULT 0 CHECK (crowns BETWEEN 0 AND 4294967295),
    created     INTEGER NOT NULL,
    seen        INTEGER NOT NULL
) STRICT;

CREATE TABLE owned (
    player INTEGER NOT NULL REFERENCES players,
    item   TEXT    NOT NULL,
    bought INTEGER NOT NULL,
    PRIMARY KEY (player, item)
) STRICT, WITHOUT ROWID;

-- Every friendship is here twice, once from each side.
CREATE TABLE friends (
    player INTEGER NOT NULL REFERENCES players,
    friend INTEGER NOT NULL REFERENCES players,
    since  INTEGER NOT NULL,
    PRIMARY KEY (player, friend)
) STRICT, WITHOUT ROWID;

CREATE TABLE friend_requests (
    sender   INTEGER NOT NULL REFERENCES players,
    receiver INTEGER NOT NULL REFERENCES players,
    asked    INTEGER NOT NULL,
    PRIMARY KEY (sender, receiver)
) STRICT, WITHOUT ROWID;
CREATE INDEX friend_requests_receiver ON friend_requests (receiver);

CREATE TABLE matches (
    id           INTEGER PRIMARY KEY,
    white        INTEGER NOT NULL REFERENCES players,
    black        INTEGER NOT NULL REFERENCES players,
    minutes      INTEGER NOT NULL,
    rated        INTEGER NOT NULL,
    -- UCI moves with spaces between them.
    moves        TEXT    NOT NULL,
    -- 'white', 'black' or NULL for a draw.
    winner       TEXT,
    reason       TEXT    NOT NULL,
    white_before INTEGER,
    white_after  INTEGER,
    black_before INTEGER,
    black_after  INTEGER,
    started      INTEGER NOT NULL,
    ended        INTEGER NOT NULL
) STRICT;
CREATE INDEX matches_white ON matches (white, ended);
CREATE INDEX matches_black ON matches (black, ended);

-- Every change of a balance. Rows are only ever added.
CREATE TABLE ledger (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    player    INTEGER NOT NULL REFERENCES players,
    amount    INTEGER NOT NULL,
    reason    TEXT    NOT NULL,
    -- What the change is for. Being unique, nothing can be paid twice.
    reference TEXT    NOT NULL UNIQUE,
    at        INTEGER NOT NULL
) STRICT;
CREATE INDEX ledger_player ON ledger (player, reason, at);
