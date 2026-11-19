#!/usr/bin/env bash
# Postgres local para desenvolvimento, via Podman, com a imagem oficial.
# As tabelas vêm das migrações do sqlx (binário `migrate` ou subida da API), não da imagem.
#
#   dev/db.sh up       cria ou inicia o container e espera ficar pronto
#   dev/db.sh down     remove o container e mantém o volume
#   dev/db.sh purge    remove o container e apaga o volume (perde os dados)
#   dev/db.sh status   mostra o estado do container
set -euo pipefail

NAME="${MEDSAFARI_PG_NAME:-medsafari-pg}"
PORT="${MEDSAFARI_PG_PORT:-5432}"
IMAGE="docker.io/library/postgres:17"
VOLUME="${NAME}-data"
DATABASE_URL="postgres://postgres:postgres@127.0.0.1:${PORT}/postgres"

exists() { podman container exists "$NAME"; }
running() { [ "$(podman inspect -f '{{.State.Running}}' "$NAME" 2>/dev/null || echo false)" = "true" ]; }

wait_ready() {
  for _ in $(seq 1 60); do
    if podman exec "$NAME" pg_isready -U postgres -q >/dev/null 2>&1; then
      return 0
    fi
    sleep 1
  done
  echo "Postgres não ficou pronto em 60s" >&2
  return 1
}

print_env() {
  cat <<ENV
Pronto. Exporte antes de rodar a API ou o migrate:
  export DATABASE_URL=${DATABASE_URL}
  export AUTH_SECRET=\$(head -c 48 /dev/urandom | base64 | tr -d '\n=' | head -c 40)
  export TERMS_VERSION=1 PRIVACY_VERSION=1 APP_ENV=dev
ENV
}

case "${1:-}" in
  up)
    if exists; then
      running || podman start "$NAME" >/dev/null
    else
      podman run -d --name "$NAME" \
        -e POSTGRES_PASSWORD=postgres \
        -p "127.0.0.1:${PORT}:5432" \
        -v "${VOLUME}:/var/lib/postgresql/data" \
        "$IMAGE" >/dev/null
    fi
    wait_ready
    print_env
    ;;
  down)
    exists && podman rm -f "$NAME" >/dev/null
    echo "Container ${NAME} removido (volume ${VOLUME} mantido)."
    ;;
  purge)
    exists && podman rm -f "$NAME" >/dev/null
    podman volume exists "$VOLUME" && podman volume rm "$VOLUME" >/dev/null
    echo "Container ${NAME} e volume ${VOLUME} removidos."
    ;;
  status)
    podman ps -a --filter "name=^${NAME}$" --format 'table {{.Names}}\t{{.Status}}\t{{.Ports}}'
    ;;
  *)
    echo "uso: dev/db.sh {up|down|purge|status}" >&2
    exit 2
    ;;
esac
