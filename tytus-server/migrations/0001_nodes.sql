CREATE TABLE nodes (
    id                 blob PRIMARY KEY NOT NULL,
    name               text             NOT NULL UNIQUE,
    salt               blob             NOT NULL,
    nonce              blob             NOT NULL,
    wrapped_master_key blob             NOT NULL
) STRICT;
