-- Never reuse an account ID targeted by a stale settings page.
CREATE TABLE managed_users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL COLLATE NOCASE UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('admin', 'member')),
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    session_version INTEGER NOT NULL DEFAULT 0
);

INSERT INTO managed_users (id, username, password_hash, role)
SELECT id, username, password_hash, role FROM users;

-- Rebuild the dependent table before dropping users to preserve active sessions.
CREATE TABLE managed_sessions (
    token_hash TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES managed_users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);
INSERT INTO managed_sessions SELECT token_hash, user_id, expires_at FROM sessions;
DROP TABLE sessions;
DROP TABLE users;
ALTER TABLE managed_users RENAME TO users;
ALTER TABLE managed_sessions RENAME TO sessions;
CREATE INDEX idx_sessions_expiry ON sessions(expires_at);
CREATE INDEX idx_sessions_user ON sessions(user_id);
