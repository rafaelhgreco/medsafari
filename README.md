# MedSafari

Base de uma plataforma de questões médicas com **autores verificados**. O problema que o projeto resolve é confiança: qualquer pessoa pode afirmar que é médica, então a API só concede o selo depois de conferir CRM, residência, pós-graduação ou e-mail institucional. O comprovante fica armazenado, a decisão da curadoria fica registrada e a verificação pode ser revogada. O mesmo backend cobre o ciclo da conta (termos, privacidade, exportação e exclusão) e a sincronização idempotente do progresso de estudo por dispositivo.

## Tecnologias

| Parte | Stack |
|---|---|
| Backend | Rust (edição 2024) com Axum 0.8 e Tokio; sqlx 0.9 para Postgres; OpenAPI gerado com utoipa; HMAC-SHA-2 para tokens; `tracing` para logs |
| Banco | PostgreSQL 17, com migrações SQL aplicadas pela API |
| Frontend | Angular 22 com TypeScript 6 e RxJS; Vitest para testes; Biome para lint e formatação; proxy local para a API |
| Desenvolvimento | Podman para o Postgres e testes de integração; cargo-nextest, cargo fmt e clippy; lefthook para hooks de pre-commit |

## Passo a passo

Todos os comandos de backend rodam a partir de `backend/`.

### 1. Pré-requisitos

- Rust estável recente (edição 2024)
- Podman (ou runtime compatível com Docker) para o Postgres local e os testes de integração
- `curl` e `jq`
- Node.js e npm compatíveis com Angular 22 (somente para o frontend)
- `cargo-nextest` (opcional para subir a API; necessário para a suíte de testes)

### 2. Subir o Postgres

```bash
dev/db.sh up
```

Sobe o container `medsafari-pg` com `postgres:17` em `127.0.0.1:5432`. As tabelas são criadas pelas migrações da API, não pela imagem. Para encerrar sem perder dados: `dev/db.sh down`. Para apagar tudo: `dev/db.sh purge`.

### 3. Criar o `.env`

```bash
dev/init-env.sh
```

Gera `backend/.env` a partir de `.env.example`, com `AUTH_SECRET` aleatório e permissão 600. O arquivo é ignorado pelo git. As variáveis obrigatórias são `DATABASE_URL`, `AUTH_SECRET`, `TERMS_VERSION`, `PRIVACY_VERSION`, `PUBLIC_DISPLAY_TERMS_VERSION` e `APP_ENV`.

### 4. Subir a API

```bash
cargo run -p bootstrap --bin backend
```

O `--bin backend` é obrigatório porque o pacote tem três binários (`backend`, `migrate`, `jobs`). Na primeira subida, a API aplica as migrações `0001` a `0007` automaticamente. Confira:

```bash
curl -s http://127.0.0.1:3000/api/health
# {"status":"ok","version":"0.1.0"}
```

### 5. Subir o frontend

Em outro terminal:

```bash
cd frontend
npm ci
npm start
```

A aplicação fica em `http://localhost:4200` e o `proxy.conf.json` encaminha `/api` para `127.0.0.1:3000`.

### 6. Exercitar o fluxo da API

O fluxo é sem senha: **pedir acesso → confirmar com link ou código → aceitar os termos (se for conta nova) → usar a sessão**. Em `APP_ENV=dev`, o link e o código de 6 dígitos aparecem no log da API.

O roteiro completo, com respostas reais e todos os casos de erro, está em [`backend/docs/subir-e-testar-o-backend.md`](backend/docs/subir-e-testar-o-backend.md). Para testes manuais no VS Code, use os arquivos `.http` em [`backend/docs/requests/`](backend/docs/requests/README.md).

### 7. Rodar os testes

```bash
# Unitários, sem banco
cargo nextest run --workspace --profile unit

# Qualidade
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```

Os testes de integração sobem um Postgres descartável. Com Podman, ative o socket uma vez e aponte o `DOCKER_HOST`:

```bash
systemctl --user enable --now podman.socket
export DOCKER_HOST=unix://$XDG_RUNTIME_DIR/podman/podman.sock
cargo nextest run --workspace --profile integration
```

### 8. Rotinas agendadas

O binário `jobs` executa uma rotina e termina; agende cada uma no cron ou no systemd. Todas são idempotentes.

```bash
cargo run -p bootstrap --bin jobs -- <rotina>
```

Rotinas disponíveis: `purge-evidence`, `execute-deletions`, `expire-badges`, `warn-badges`, `purge-exports`.

## Estrutura do repositório

```text
backend/
  crates/domain/            Entidades, value objects e erros; sem framework ou runtime
  crates/application/       Casos de uso e portas (interfaces)
  crates/adapters-http/     Axum, DTOs, middlewares, Problem Details e OpenAPI
  crates/adapters-postgres/ Repositórios sqlx e migrações
  crates/bootstrap/         Composição, configuração e binários backend/migrate/jobs
  dev/                      Scripts de banco, .env e conta de equipe
  docs/                     Tutorial de execução e roteiros .http
frontend/                   Aplicação Angular 22
```

A regra arquitetural é hexagonal: as dependências apontam para dentro e `domain` não conhece framework nem banco. Isso é verificado por `crates/bootstrap/tests/architecture.rs`, não apenas por convenção.

## Documentação da API

- Tutorial executável, com configuração, fluxo de acesso, erros e limites: [`backend/docs/subir-e-testar-o-backend.md`](backend/docs/subir-e-testar-o-backend.md)
- Roteiros REST Client por fluxo (acesso, perfil, verificação, selos, conta, equipe, fluxo completo): [`backend/docs/requests/README.md`](backend/docs/requests/README.md)
- Contrato gerado do código (fonte da verdade): `GET /api-docs/openapi.json`
- Erros seguem `application/problem+json`

| Área | Rotas principais |
|---|---|
| Saúde e contrato | `GET /api/health`, `GET /api-docs/openapi.json` |
| Acesso | `POST /api/auth/access-requests`, `POST /api/auth/verify`, `POST /api/auth/signup` |
| Sessão | `GET /api/auth/session`, `POST /api/auth/terms`, `POST /api/auth/logout`, `POST /api/auth/logout-all` |
| Progresso | `POST /api/progress/sync`, `POST /api/progress/attempts` |
| Perfil | `GET/PUT /api/profile`, `POST/DELETE /api/profile/crm-registrations`, `/residencies`, `/postgraduates` |
| Referência | `GET /api/reference/universities?q=&limit=`, `GET /api/reference/specialties` |
| Verificação | `GET/POST /api/verifications`, `POST /api/verifications/institutional-email`, `POST /api/verifications/institutional-email/confirm` |
| Selos e privacidade | `GET /api/badges`, `GET /api/privacy/preview`, `PUT /api/privacy/display-mode`, `GET /api/authors/{public_id}` (pública) |
| Conta | `POST /api/account/deactivate`, `/reactivate`, `/deletion`, `/exports`, `GET /api/account/deletion-options`, `GET /api/account/exports/{id}/download` |
| Notificações | `GET /api/notifications?limit=`, `POST /api/notifications/{id}/read` |
| Equipe | `GET /api/staff/verifications`, `GET /api/staff/verifications/{id}`, `GET .../{id}/file`, `POST .../{id}/approve`, `/reject`, `/revoke`, `POST /api/staff/users/{user_id}/fraud`, `GET /api/staff/domain-requests` |

Detalhes de limites, códigos de erro e simulação de termos novos estão no tutorial. Os roteiros `.http` são a forma mais rápida de percorrer o fluxo completo, inclusive o caminho de cadastro até o selo aprovado.
