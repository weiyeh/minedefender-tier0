-- I1 OreCart Tier 0 data-schema (C01; TOPOLOGY I1, kind data-schema).
-- R4: no TLS interception; R21: Tier 0 collects connection metadata only
-- (host, port, bytes, timing, class) -- never a path, query, header or body.
-- R41 / R48: a row is written only when the class's `capture` switch is on.
-- Migrations are additive-only: a later migration may add a table, an index or
-- a column (with a default); it may never drop, rename or alter one.
-- md-core splits this file on `-- migration: <n>` markers and applies each
-- block once, recording it in the `migrations` table.

-- migration: 1
CREATE TABLE IF NOT EXISTS connection_metadata (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    ts_start        TEXT    NOT NULL,
    ts_end          TEXT    NOT NULL,
    dst_host        TEXT    NOT NULL,
    dst_port        INTEGER NOT NULL CHECK (dst_port BETWEEN 0 AND 65535),
    bytes_up        INTEGER NOT NULL CHECK (bytes_up >= 0),
    bytes_down      INTEGER NOT NULL CHECK (bytes_down >= 0),
    protocol        TEXT    NOT NULL CHECK (protocol IN ('connect', 'http')),
    class           TEXT    NOT NULL,
    schema_version  INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_connection_metadata_class ON connection_metadata (class);
CREATE INDEX IF NOT EXISTS idx_connection_metadata_ts_start ON connection_metadata (ts_start);
CREATE TABLE IF NOT EXISTS miner_manifest (
    miner_type      TEXT    PRIMARY KEY,
    miner_version   TEXT    NOT NULL,
    schema_version  INTEGER NOT NULL,
    products_json   TEXT    NOT NULL
);
