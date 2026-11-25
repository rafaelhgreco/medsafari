-- `crm_number` e `crm_uf` só existem em verificações de CRM; o índice único parcial garante
-- que um CRM fique verificado em uma única conta, mesmo com duas aprovações simultâneas.
CREATE TABLE verifications (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    item_type text NOT NULL CHECK (item_type IN ('matricula', 'crm', 'especialista', 'residencia', 'pos')),
    item_id uuid NOT NULL,
    method text NOT NULL CHECK (method IN ('carteira_crm', 'email_institucional', 'comprovante')),
    status text NOT NULL CHECK (status IN ('pendente', 'aprovado', 'recusado', 'revogado')),
    reason text,
    rejection text CHECK (rejection IN ('ilegivel', 'documento_vencido', 'nome_diferente', 'documento_nao_aceito', 'outro')),
    submitted_at timestamptz NOT NULL,
    decided_by uuid REFERENCES users (id) ON DELETE SET NULL,
    decided_at timestamptz,
    crm_conflict boolean NOT NULL DEFAULT false,
    crm_number text,
    crm_uf text,
    observed_status text,
    observed_specialties text[] NOT NULL DEFAULT '{}',
    file_key text,
    file_delete_at timestamptz,
    issued_at timestamptz
);
CREATE INDEX verifications_user_idx ON verifications (user_id, submitted_at);
CREATE INDEX verifications_queue_idx ON verifications (submitted_at) WHERE status = 'pendente';
CREATE INDEX verifications_file_delete_idx ON verifications (file_delete_at) WHERE file_key IS NOT NULL;
CREATE UNIQUE INDEX verifications_crm_verified_idx ON verifications (crm_number, crm_uf)
    WHERE status = 'aprovado' AND item_type = 'crm';

CREATE TABLE institutional_email_challenges (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    email text NOT NULL,
    code_hash text NOT NULL,
    attempts smallint NOT NULL DEFAULT 0,
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    invalidated_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX institutional_email_challenges_user_idx ON institutional_email_challenges (user_id, email);

CREATE TABLE email_domain_requests (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    domain text NOT NULL,
    requested_at timestamptz NOT NULL
);

CREATE TABLE badges (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    type text NOT NULL CHECK (type IN ('estudante', 'medico', 'residente', 'especialista', 'mestre', 'doutor')),
    detail text,
    verification_id uuid NOT NULL REFERENCES verifications (id) ON DELETE CASCADE,
    valid_until timestamptz,
    revoked_at timestamptz,
    warned_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX badges_user_idx ON badges (user_id);
CREATE INDEX badges_verification_idx ON badges (verification_id);
