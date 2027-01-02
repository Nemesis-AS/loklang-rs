CREATE TABLE library_config (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    root TEXT NOT NULL,
    rescan_hours INTEGER NOT NULL CHECK (rescan_hours BETWEEN 1 AND 8760),
    retention_hours INTEGER NOT NULL CHECK (retention_hours BETWEEN 1 AND 8760),
    revision INTEGER NOT NULL CHECK (revision > 0),
    root_pending INTEGER NOT NULL DEFAULT 0 CHECK (root_pending IN (0, 1))
);
