#!/usr/bin/env bash
# Cria (ou promove) a conta de equipe do piloto no Postgres de desenvolvimento (dev/db.sh).
# A conta de equipe é um usuário comum com `is_staff = true`; ela entra pelo login normal
# (link ou código por e-mail) e só então enxerga as rotas `/api/staff/*`.
#
#   dev/create-staff.sh <email>
#
# É idempotente: rodar de novo com o mesmo e-mail não duplica nem apaga nada.
set -euo pipefail

NAME="${MEDSAFARI_PG_NAME:-medsafari-pg}"

usage() {
  echo "uso: dev/create-staff.sh <email>" >&2
  exit 2
}

[ $# -eq 1 ] || usage
email=$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')
# Formato simples e sem aspas, barras, ponto e vírgula nem espaços; o valor ainda segue
# para o psql como variável (:'email'), nunca colado no texto do SQL.
pattern="^[^@'\"\\\;[:space:]]+@[^@'\"\\\;[:space:]]+\\.[^@'\"\\\;[:space:]]+$"
[[ "$email" =~ $pattern ]] || {
  echo "e-mail inválido: $1" >&2
  usage
}

if ! podman container exists "$NAME"; then
  echo "O container ${NAME} não existe. Rode dev/db.sh up e aplique as migrações antes." >&2
  exit 1
fi

has_column=$(podman exec -i "$NAME" psql -U postgres -tA -v ON_ERROR_STOP=1 -c \
  "SELECT count(*) FROM information_schema.columns WHERE table_name = 'users' AND column_name = 'is_staff'" 2>/dev/null || echo 0)
if [ "${has_column:-0}" != "1" ]; then
  echo "O banco ainda não tem a coluna users.is_staff: as migrações novas não foram aplicadas." >&2
  echo "Aplique com: cargo run -p bootstrap --bin migrate (ou suba a API, que migra sozinha)." >&2
  exit 1
fi

podman exec -i "$NAME" psql -U postgres -v ON_ERROR_STOP=1 -v "email=${email}" <<'SQL'
INSERT INTO users (id, email, email_verified_at, created_at, is_staff)
VALUES (gen_random_uuid(), :'email', now(), now(), true)
ON CONFLICT (email) DO UPDATE SET is_staff = true
RETURNING email, is_staff;
SQL
