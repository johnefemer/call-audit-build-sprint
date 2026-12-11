CREATE TABLE roles (
    name TEXT PRIMARY KEY
);

CREATE TABLE role_permissions (
    role TEXT NOT NULL REFERENCES roles (name),
    permission TEXT NOT NULL,
    PRIMARY KEY (role, permission)
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL REFERENCES roles (name),
    agent_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO roles (name) VALUES ('supervisor'), ('agent');

INSERT INTO role_permissions (role, permission) VALUES
    ('supervisor', 'calls.read_all'),
    ('supervisor', 'calls.upload'),
    ('supervisor', 'stats.read'),
    ('supervisor', 'metrics.read'),
    ('agent', 'calls.read_own'),
    ('agent', 'calls.upload'),
    ('agent', 'stats.read'),
    ('agent', 'metrics.read');
