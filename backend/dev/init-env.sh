#!/usr/bin/env bash
# Cria o backend/.env a partir do .env.example, com um AUTH_SECRET aleatório.
# Não sobrescreve um .env que já exista. O .env é ignorado pelo git.
set -euo pipefail

cd "$(dirname "$0")/.."

if [ -f .env ]; then
  echo ".env já existe; nada a fazer."
  exit 0
fi

secret=$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')
sed "s|^AUTH_SECRET=.*|AUTH_SECRET=${secret}|" .env.example > .env
chmod 600 .env
echo ".env criado (permissão 600). Confira o DATABASE_URL e o LISTEN_ADDR antes de subir a API."
