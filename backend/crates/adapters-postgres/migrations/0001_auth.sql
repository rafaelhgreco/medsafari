CREATE TABLE users (
    id uuid PRIMARY KEY,
    email text NOT NULL UNIQUE,
    display_name text,
    email_verified_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL,
    deleted_at timestamptz
);

CREATE TABLE login_requests (
    id uuid PRIMARY KEY,
    email text NOT NULL,
    token_hash text NOT NULL UNIQUE,
    code_hash text NOT NULL,
    code_attempts integer NOT NULL DEFAULT 0,
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    invalidated_at timestamptz,
    requested_ip text NOT NULL,
    created_at timestamptz NOT NULL
);
CREATE INDEX login_requests_email_created_idx ON login_requests (email, created_at);
CREATE INDEX login_requests_ip_created_idx ON login_requests (requested_ip, created_at);

CREATE TABLE pending_signups (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email text NOT NULL,
    token_hash text NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE sessions (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash text NOT NULL UNIQUE,
    user_agent_label text NOT NULL,
    created_at timestamptz NOT NULL,
    last_used_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz
);
CREATE INDEX sessions_user_idx ON sessions (user_id);

CREATE TABLE terms_acceptances (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    document text NOT NULL CHECK (document IN ('termos', 'privacidade')),
    version text NOT NULL,
    accepted_at timestamptz NOT NULL,
    ip text NOT NULL
);
CREATE INDEX terms_acceptances_user_idx ON terms_acceptances (user_id, accepted_at);

CREATE TABLE code_attempt_log (
    id bigserial PRIMARY KEY,
    ip text NOT NULL,
    attempted_at timestamptz NOT NULL
);
CREATE INDEX code_attempt_log_ip_idx ON code_attempt_log (ip, attempted_at);
