CREATE TABLE node (
    singleton INTEGER PRIMARY KEY NOT NULL CHECK (singleton = 1),
    owner_id BLOB NOT NULL REFERENCES users (id)
) STRICT;
