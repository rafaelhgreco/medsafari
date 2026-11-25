CREATE TABLE universities (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL,
    uf text NOT NULL,
    emec_code text UNIQUE
);

CREATE TABLE university_email_domains (
    university_id uuid NOT NULL REFERENCES universities (id) ON DELETE CASCADE,
    domain text NOT NULL UNIQUE,
    PRIMARY KEY (university_id, domain)
);

CREATE TABLE medical_specialties (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL UNIQUE
);

-- `public_id` é o que aparece na página pública; `users.id` nunca sai da API.
CREATE TABLE profiles (
    user_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    public_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    full_name text,
    full_name_locked boolean NOT NULL DEFAULT false,
    bio text,
    lattes_url text,
    situation text CHECK (situation IN ('estudante', 'medico', 'residente', 'especialista')),
    preparing_residency boolean NOT NULL DEFAULT false,
    university_id uuid REFERENCES universities (id),
    foreign_university text,
    admission_year integer,
    graduation_year integer,
    display_mode text NOT NULL DEFAULT 'oculto' CHECK (display_mode IN ('publico', 'oculto')),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (university_id IS NULL OR foreign_university IS NULL)
);

CREATE TABLE crm_registrations (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    number text NOT NULL,
    uf text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, number, uf)
);

CREATE TABLE residencies (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    specialty_id uuid NOT NULL REFERENCES medical_specialties (id),
    institution text NOT NULL,
    start_year integer NOT NULL,
    end_year integer,
    status text NOT NULL CHECK (status IN ('em_curso', 'concluida')),
    CHECK (end_year IS NULL OR end_year >= start_year)
);
CREATE INDEX residencies_user_idx ON residencies (user_id);

CREATE TABLE postgraduates (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind text NOT NULL CHECK (kind IN ('mestrado', 'doutorado')),
    area text NOT NULL,
    institution text NOT NULL,
    year integer,
    status text NOT NULL CHECK (status IN ('em_curso', 'concluida'))
);
CREATE INDEX postgraduates_user_idx ON postgraduates (user_id);
