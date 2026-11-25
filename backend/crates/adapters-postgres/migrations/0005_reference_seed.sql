-- Carga mínima de exemplo. A carga real (cursos do e-MEC, domínios por universidade e
-- especialidades reconhecidas) é uma pendência de dados e entra em outra migração.
WITH inserted AS (
    INSERT INTO universities (name, uf, emec_code) VALUES
        ('Universidade de São Paulo', 'SP', 'seed-usp'),
        ('Universidade Federal do Rio de Janeiro', 'RJ', 'seed-ufrj'),
        ('Universidade Federal de Minas Gerais', 'MG', 'seed-ufmg')
    RETURNING id, emec_code
)
INSERT INTO university_email_domains (university_id, domain)
SELECT id, CASE emec_code
    WHEN 'seed-usp' THEN 'usp.br'
    WHEN 'seed-ufrj' THEN 'ufrj.br'
    ELSE 'ufmg.br'
END
FROM inserted;

INSERT INTO medical_specialties (name) VALUES
    ('Cardiologia'),
    ('Clínica Médica'),
    ('Pediatria'),
    ('Cirurgia Geral'),
    ('Ginecologia e Obstetrícia');
