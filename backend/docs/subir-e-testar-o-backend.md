# Subir o backend e testar os endpoints

Tutorial para rodar a API do MedSafari na sua máquina e exercitar o fluxo de cadastro, login e progresso. Tudo aqui foi executado de verdade; as respostas são as que a API devolveu (só os tokens mudam a cada execução).

Todos os comandos rodam a partir de `backend/`.

## 1. O que você precisa

| Ferramenta | Para quê |
|---|---|
| Rust estável recente (edição 2024) | compilar e rodar a API |
| Podman (ou outro runtime compatível) | Postgres local e testes de integração |
| `curl` e `jq` | chamar os endpoints e ler o JSON |
| `cargo-nextest` | rodar a suíte de testes (opcional para só subir a API) |

## 2. Subir o Postgres

```bash
dev/db.sh up
```

Cria (ou inicia) o container `medsafari-pg` com a imagem oficial `postgres:17`, em `127.0.0.1:5432`, e espera ficar pronto. As tabelas não vêm da imagem: a API as cria sozinha ao subir (passo 4).

Outros comandos do script:

| Comando | O que faz |
|---|---|
| `dev/db.sh status` | mostra o container |
| `dev/db.sh down` | remove o container e **mantém** os dados |
| `dev/db.sh purge` | remove o container e **apaga** os dados |

A porta 5432 já está em uso? Suba em outra: `MEDSAFARI_PG_PORT=55432 dev/db.sh up` e ajuste o `DATABASE_URL` no `.env` (passo 3).

## 3. Criar o `.env`

```bash
dev/init-env.sh
```

Cria `backend/.env` a partir de `.env.example`, com um `AUTH_SECRET` aleatório e permissão 600. Se o `.env` já existir, não mexe. O arquivo está no `.gitignore`: **nunca versione segredos**.

Variáveis (a API lê o `.env` e o ambiente; **variável de ambiente de verdade vence o arquivo**):

| Variável | Obrigatória | Padrão | Para quê |
|---|---|---|---|
| `DATABASE_URL` | sim | `postgres://postgres:postgres@127.0.0.1:5432/postgres` | banco |
| `AUTH_SECRET` | sim | gerado pelo script | segredo do HMAC de token, código e sessão (mínimo 32 caracteres) |
| `TERMS_VERSION` / `PRIVACY_VERSION` | sim | `1` / `1` | versões vigentes dos Termos e da Política |
| `APP_ENV` | sim | `dev` | `dev` manda o e-mail de acesso para o **log da API**; `prod` ainda não tem provedor de e-mail e recusa subir |
| `LISTEN_ADDR` | não | `127.0.0.1:3000` | onde a API escuta (em contêiner, `0.0.0.0:3000`) |
| `APP_BASE_URL` | não | `http://localhost:4200` | origem do frontend, usada no link do e-mail |
| `TRUSTED_IP_HEADER` | não | vazio | cabeçalho de proxy confiável com o IP do cliente (limites por IP) |

## 4. Subir a API

```bash
cargo run -p bootstrap --bin backend
```

O `--bin backend` é necessário porque o pacote tem dois binários (`backend` e `migrate`). Na primeira vez a compilação demora. Quando subir, você vê:

```text
Backend rodando em http://127.0.0.1:3000
```

Ao subir, a API **aplica as migrações** sozinha. Para aplicá-las sem subir a API: `cargo run -p bootstrap --bin migrate` (lista `0001 auth` e `0002 attempts`; pode rodar quantas vezes quiser).

Em outro terminal, confira:

```bash
curl -s http://127.0.0.1:3000/api/health
# {"status":"ok","version":"0.1.0"}
```

Com algo errado na configuração, a API encerra com uma mensagem clara, por exemplo:

| Mensagem | Causa |
|---|---|
| `invalid configuration: Missing("AUTH_SECRET")` | variável obrigatória ausente ou em branco |
| `invalid configuration: SecretTooShort` | `AUTH_SECRET` com menos de 32 caracteres (o `change-me` do `.env.example` cai aqui) |
| `invalid configuration: InvalidListenAddr("...")` | `LISTEN_ADDR` não é um endereço `ip:porta` |
| `invalid configuration: DotEnv("...")` | linha inválida no `.env` |
| `failed to connect to the database` | Postgres fora do ar ou `DATABASE_URL` errado |

## 5. Testar o fluxo com `curl`

O fluxo é: **pedir acesso → confirmar → (se for novo) aceitar os termos → usar a sessão**. Não há senha: o usuário recebe um link e um código de 6 dígitos por e-mail.

Dicas: use `-c`/`-b` com um arquivo de cookies (`jar.txt`) para guardar a sessão. O cookie é `Secure`, mas o `curl` o reenvia normalmente para `127.0.0.1`.

### 5.1 Pedir acesso

```bash
curl -s -X POST http://127.0.0.1:3000/api/auth/access-requests \
  -H 'content-type: application/json' \
  -d '{"email":"ana@exemplo.com"}'
```

```json
{"message":"Se este e-mail puder ser usado, enviamos um link e um código. Confira também o spam."}
```

A resposta é **sempre a mesma** (HTTP 202), exista a conta ou não, e também quando um limite barra o envio.

Em `APP_ENV=dev` o e-mail não é enviado: **o link e o código aparecem no log da API** (o terminal do passo 4):

```text
INFO bootstrap::log_email_sender: dev email: access link and code to="ana@exemplo.com" link="http://localhost:4200/entrar/confirmar?token=bBMoGKzM...EE" code="007251" valid_minutes=15
```

Link e código valem **15 minutos** e **uma única vez**. Usar um invalida o outro.

### 5.2 Confirmar o acesso

Pelo código de 6 dígitos (e-mail + código):

```bash
curl -s -X POST http://127.0.0.1:3000/api/auth/verify \
  -H 'content-type: application/json' \
  -d '{"email":"ana@exemplo.com","code":"007251"}'
```

Ou pelo token do link (o valor depois de `token=`):

```bash
curl -s -X POST http://127.0.0.1:3000/api/auth/verify \
  -H 'content-type: application/json' \
  -d '{"token":"bBMoGKzM...EE"}'
```

Dois resultados possíveis (HTTP 200):

- **E-mail novo** (sem conta ainda): pede o aceite dos termos.
  ```json
  {"status":"terms_required","signup_token":"wdFxwUcp...Z7nE","expires_at":"2026-11-19T19:28:30.425382499Z","terms":{"termos":"1","privacidade":"1"}}
  ```
  Nada foi criado ainda. O `signup_token` vale 15 minutos.
- **E-mail com conta**: a sessão já foi criada (cabeçalho `Set-Cookie`) e o corpo é `{"status":"authenticated"}`. Pule o 5.3.

### 5.3 Concluir o cadastro (só e-mail novo)

Envie as versões **vigentes** dos termos (as que vieram em `terms`):

```bash
curl -s -i -c jar.txt -X POST http://127.0.0.1:3000/api/auth/signup \
  -H 'content-type: application/json' \
  -d '{"signup_token":"wdFxwUcp...Z7nE","accepted":{"termos":"1","privacidade":"1"},"display_name":"Ana"}'
```

```text
HTTP/1.1 201 Created
set-cookie: session=<TOKEN>; HttpOnly; Secure; SameSite=Lax; Path=/; Expires=Sat, 19 Dec 2026 19:13:30 GMT

{"status":"authenticated"}
```

A conta só passa a existir aqui. O `display_name` é opcional (até 80 caracteres). A sessão vale 30 dias, renovados a cada uso, com limite absoluto de 90 dias.

### 5.4 Usar a sessão

Daqui em diante todas as chamadas levam `-b jar.txt`.

```bash
curl -s -b jar.txt http://127.0.0.1:3000/api/auth/session
```

```json
{"email":"ana@exemplo.com","display_name":"Ana","terms_pending":false,"current_terms":{"termos":"1","privacidade":"1"}}
```

O identificador interno do usuário nunca aparece.

**Sincronizar o progresso** (envia as tentativas do navegador e recebe o progresso completo da conta; repetir não duplica):

```bash
curl -s -b jar.txt -X POST http://127.0.0.1:3000/api/progress/sync \
  -H 'content-type: application/json' \
  -d '{"schema_version":1,"device_id":"8f1d2c3e-0000-4000-8000-000000000001","attempts":[
        {"attempt_id":"11111111-1111-4111-8111-111111111111","question_id":"q-1","selected_option":"C","is_correct":true,"answered_at":"2026-11-15T12:34:56Z"},
        {"attempt_id":"22222222-2222-4222-8222-222222222222","question_id":"q-2","selected_option":"A","is_correct":false,"answered_at":"2026-11-15T12:40:00Z"}]}' | jq
```

Envie de novo a mesma lista e confira que `.attempts | length` continua `2`. O limite é de 1000 tentativas por chamada.

**Registrar uma tentativa avulsa** (201 na primeira vez, 200 se o `attempt_id` já existia):

```bash
curl -s -o /dev/null -w '%{http_code}\n' -b jar.txt -X POST http://127.0.0.1:3000/api/progress/attempts \
  -H 'content-type: application/json' \
  -d '{"attempt_id":"33333333-3333-4333-8333-333333333333","question_id":"q-3","selected_option":"B","is_correct":true,"answered_at":"2026-11-15T12:50:00Z"}'
```

### 5.5 Sair

```bash
# só deste dispositivo (204 e o cookie é apagado)
curl -s -i -b jar.txt -c jar.txt -X POST http://127.0.0.1:3000/api/auth/logout

# de todos os dispositivos (204)
curl -s -o /dev/null -w '%{http_code}\n' -b jar.txt -X POST http://127.0.0.1:3000/api/auth/logout-all
```

Depois do logout, `GET /api/auth/session` devolve 401. Para entrar de novo, repita 5.1 e 5.2: agora o e-mail tem conta e o `verify` já devolve `authenticated`.

## 6. Mapa dos endpoints

| Rota | Sessão | Sucesso | Erros |
|---|---|---|---|
| `GET /api/health` | não | 200 | |
| `POST /api/auth/access-requests` `{email}` | não | 202 (sempre igual) | 422 e-mail inválido |
| `POST /api/auth/verify` `{token}` ou `{email,code}` | não | 200 `authenticated` ou `terms_required` | 410 já usado/expirado, 422 código errado, 429 limite por IP |
| `POST /api/auth/signup` `{signup_token,accepted,display_name?}` | não | 201 + cookie | 410 prazo vencido, 422 versão diferente da vigente |
| `GET /api/auth/session` | sim | 200 | 401 |
| `POST /api/auth/terms` `{accepted}` | sim | 204 | 401, 422 |
| `POST /api/auth/logout` | sim | 204 | 401 |
| `POST /api/auth/logout-all` | sim | 204 | 401 |
| `POST /api/progress/sync` | sim | 200 | 401, 403 termos pendentes, 422 |
| `POST /api/progress/attempts` | sim | 201 / 200 | 401, 403, 422 |

Os erros vêm como `application/problem+json`. O contrato completo (gerado do código) está em `GET /api-docs/openapi.json`:

```bash
curl -s http://127.0.0.1:3000/api-docs/openapi.json | jq -c '[.paths | keys[]]'
```

## 7. Erros que vale provocar

| Situação | Como provocar | Resposta |
|---|---|---|
| E-mail inválido | `access-requests` com `{"email":"nao-e-email"}` | 422 `Invalid Email Format` |
| Código errado | `verify` com `{"email":"bia@exemplo.com","code":"000000"}` após pedir acesso | 422 `Invalid Code` com `"attempts_remaining":4`; o 5º erro invalida o pedido |
| Link usado duas vezes | repetir o mesmo `verify` com `token` | 410 `Access Expired Or Used` |
| Sem sessão | `GET /api/auth/session` sem cookie | 401 `Unauthenticated` |
| Corpo inválido | JSON malformado ou campo faltando | 400/422 `Invalid Request` |
| Limite de envios | 4 pedidos de acesso para o mesmo e-mail em 15 minutos | continua 202, mas **nenhum e-mail é enviado** (o log não mostra o `dev email`) |

Limites: 3 envios por 15 minutos e 10 por dia por e-mail; 20 envios por hora por IP; 30 tentativas de código por hora por IP. Para zerar tudo durante os testes: `dev/db.sh purge` e `dev/db.sh up`.

## 8. Simular termos novos

1. Cadastre uma conta com os termos `1`/`1` (passo 5).
2. Pare a API (Ctrl+C) e suba com versões novas, sem mexer no `.env` (o ambiente vence o arquivo):
   ```bash
   TERMS_VERSION=2 PRIVACY_VERSION=2 cargo run -p bootstrap --bin backend
   ```
3. Entre de novo (5.1 e 5.2). `GET /api/auth/session` passa a mostrar `"terms_pending":true` e `"current_terms":{"termos":"2","privacidade":"2"}`.
4. `POST /api/progress/sync` agora responde **403** `Terms Pending`.
5. Aceite a versão vigente:
   ```bash
   curl -s -b jar.txt -X POST http://127.0.0.1:3000/api/auth/terms \
     -H 'content-type: application/json' \
     -d '{"accepted":{"termos":"2","privacidade":"2"}}'
   ```
   Resposta 204; o `sync` volta a funcionar. Enviar a versão errada dá 422 `Terms Version Mismatch`.

## 9. Usar o arquivo `docs/requests.http`

O arquivo é um roteiro **encadeado** para a extensão REST Client do VS Code (`humao.rest-client`): você clica em "Send Request" de cima para baixo e cada chamada guarda o que as próximas precisam.

| O que | Como o arquivo resolve |
|---|---|
| E-mail, nome, versões dos termos, ids de tentativa | variáveis no topo (`@email`, `@termos`, ...): edite lá uma vez |
| `signup_token` do `verify` | `# @name verifyCode` e `{{verifyCode.response.body.$.signup_token}}`: vai sozinho para o `signup` |
| Cookie da sessão | `# @name signup` e `Cookie: {{signup.response.headers.Set-Cookie}}`: vai sozinho para todas as chamadas autenticadas |
| Código de 6 dígitos e token do link | `# @prompt`: um popup pede o valor. Em `APP_ENV=dev` eles só existem no **log da API**, então não dá para encadear |

**Por que o cookie é enviado "na mão".** O cookie `session` é `Secure`, e o REST Client (0.25.1, que usa `tough-cookie` 3.x) não reenvia cookie `Secure` por `http`, nem para `localhost` ou `127.0.0.1`: o cookie "guardado" por ele nunca chegaria à API e todas as rotas autenticadas dariam 401. O arquivo lê o `Set-Cookie` da resposta e o devolve no cabeçalho `Cookie`; a API ignora os atributos extras (`HttpOnly`, `Expires`, ...) e usa só o par `session=...`. (Isto vale só para o REST Client; o `curl` reenvia o cookie normalmente, como no passo 5.)

Se uma variável aparecer literalmente como `{{...}}` na chamada enviada, a chamada que a produz ainda não foi enviada; passe o mouse sobre ela para ver o motivo. O cliente HTTP do JetBrains lê o mesmo formato de requisição, mas usa outra sintaxe para encadear (scripts de resposta), então o roteiro vale para o REST Client.

## 10. Rodar os testes

```bash
# unitários (não precisam de banco)
cargo nextest run --workspace --profile unit

# qualidade
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
```

Os testes de integração sobem um Postgres descartável (`postgres:17`) em container. Com **Podman**, ative o socket de API uma vez e aponte o `DOCKER_HOST`:

```bash
systemctl --user enable --now podman.socket
export DOCKER_HOST=unix://$XDG_RUNTIME_DIR/podman/podman.sock
cargo nextest run --workspace --profile integration
```

## 11. Encerrar

- API: `Ctrl+C` no terminal em que ela roda.
- Banco: `dev/db.sh down` (mantém os dados) ou `dev/db.sh purge` (apaga).

## 12. Problemas comuns

| Sintoma | O que fazer |
|---|---|
| `could not determine which binary to run` | use `cargo run -p bootstrap --bin backend` |
| `failed to connect to the database` | confira `dev/db.sh status` e o `DATABASE_URL` (porta!) |
| `address already in use` | outra coisa usa a porta 3000: troque o `LISTEN_ADDR` no `.env` (e o alvo do `proxy.conf.json` do frontend) |
| Pedi acesso e não recebi nada | em `APP_ENV=dev` o "e-mail" está no log da API; se o log não mostra, você bateu em algum limite (seção 7) |
| 410 logo depois do `verify` | o link/código vale uma vez e 15 minutos; peça outro acesso |
| 401 com o cookie certo | a sessão foi encerrada (logout) ou o `-b jar.txt` não está sendo enviado |
| Cookie não grava no navegador | o cookie é `Secure`; `localhost` é aceito, mas outros hosts em `http` não |
