-- Estado da conta e papel de equipe. O aceite do termo de exibição pública entra em
-- `terms_acceptances`, e o aceite deixa de depender da pessoa: ao excluir a conta ele fica
-- sem `user_id`, como pede a retenção dos termos.
ALTER TABLE users
    ADD COLUMN status text NOT NULL DEFAULT 'ativa'
        CHECK (status IN ('ativa', 'desativada', 'exclusao_agendada', 'suspensa')),
    ADD COLUMN deletion_due_at timestamptz,
    ADD COLUMN is_staff boolean NOT NULL DEFAULT false;
CREATE INDEX users_deletion_due_idx ON users (deletion_due_at) WHERE status = 'exclusao_agendada';

ALTER TABLE terms_acceptances DROP CONSTRAINT terms_acceptances_document_check;
ALTER TABLE terms_acceptances ADD CONSTRAINT terms_acceptances_document_check
    CHECK (document IN ('termos', 'privacidade', 'exibicao_publica'));

ALTER TABLE terms_acceptances DROP CONSTRAINT terms_acceptances_user_id_fkey;
ALTER TABLE terms_acceptances ALTER COLUMN user_id DROP NOT NULL;
ALTER TABLE terms_acceptances ADD CONSTRAINT terms_acceptances_user_id_fkey
    FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE SET NULL;
