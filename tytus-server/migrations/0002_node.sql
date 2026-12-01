CREATE TABLE node (
    singleton INTEGER PRIMARY KEY NOT NULL CHECK (singleton = 1),
    node_id BLOB NOT NULL REFERENCES nodes (id)
) STRICT;
