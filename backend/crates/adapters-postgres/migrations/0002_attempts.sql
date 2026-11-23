-- question_id fica sem chave estrangeira: a tabela de questões ainda não existe.
CREATE TABLE attempts (
    attempt_id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    question_id text NOT NULL,
    selected_option text NOT NULL,
    is_correct boolean NOT NULL,
    answered_at timestamptz NOT NULL,
    device_id uuid,
    synced_at timestamptz NOT NULL
);
CREATE INDEX attempts_user_answered_idx ON attempts (user_id, answered_at);
