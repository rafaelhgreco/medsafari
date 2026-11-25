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
| `PUBLIC_DISPLAY_TERMS_VERSION` | sim | `1` | versão vigente do termo de exibição pública (modo público do autor) |
| `APP_ENV` | sim | `dev` | `dev` manda o e-mail de acesso para o **log da API**; `prod` ainda não tem provedor de e-mail e recusa subir |
| `LISTEN_ADDR` | não | `127.0.0.1:3000` | onde a API escuta (em contêiner, `0.0.0.0:3000`) |
| `APP_BASE_URL` | não | `http://localhost:4200` | origem do frontend, usada no link do e-mail |
| `STORAGE_DIR` | não | `./storage` | pasta privada dos comprovantes e das exportações de dados (permissão 700, fora do git) |
| `TRUSTED_IP_HEADER` | não | vazio | cabeçalho de proxy confiável com o IP do cliente (limites por IP) |

## 4. Subir a API

```bash
cargo run -p bootstrap --bin backend
```

O `--bin backend` é necessário porque o pacote tem três binários (`backend`, `migrate` e `jobs`). Na primeira vez a compilação demora. Quando subir, você vê:

```text
Backend rodando em http://127.0.0.1:3000
```

Ao subir, a API **aplica as migrações** sozinha. Para aplicá-las sem subir a API: `cargo run -p bootstrap --bin migrate` (lista `0001 auth` até `0007 notifications and exports`; pode rodar quantas vezes quiser).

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

## 9. Usar os roteiros em `docs/requests/`

A pasta tem um arquivo `.http` por fluxo (acesso e sessão, perfil, verificação, selos e privacidade, conta, equipe), para a extensão REST Client do VS Code (`humao.rest-client`). Você clica em "Send Request" de cima para baixo e cada chamada guarda o que as próximas precisam. A tabela de arquivos, a ordem sugerida e as convenções estão em [`docs/requests/README.md`](requests/README.md).

Pontos que valem aqui:

| O que | Como o arquivo resolve |
|---|---|
| E-mail, nome, versões dos termos | variáveis no topo de **cada** arquivo (`@email`, `@termos`, ...): o REST Client não compartilha variáveis entre arquivos |
| `signup_token`, ids recém-criados, `public_id`, primeiro item da fila da equipe | `# @name` e `{{nome.response.body.$...}}`: vão sozinhos para as chamadas seguintes do mesmo arquivo |
| Cookie da sessão | `Cookie: {{sessionCookie}}`, lido do `Set-Cookie` da resposta do cadastro ou do login |
| Código de 6 dígitos e token do link | `# @prompt`: um popup pede o valor. Em `APP_ENV=dev` eles só existem no **log da API**, então não dá para encadear |

**Por que o cookie é enviado "na mão".** O cookie `session` é `Secure`, e o REST Client (0.25.1, que usa `tough-cookie` 3.x) não reenvia cookie `Secure` por `http`, nem para `localhost` ou `127.0.0.1`: o cookie "guardado" por ele nunca chegaria à API e todas as rotas autenticadas dariam 401. Os arquivos leem o `Set-Cookie` da resposta e o devolvem no cabeçalho `Cookie`; a API ignora os atributos extras (`HttpOnly`, `Expires`, ...) e usa só o par `session=...`. (Isto vale só para o REST Client; o `curl` reenvia o cookie normalmente, como no passo 5.)

Se uma variável aparecer literalmente como `{{...}}` na chamada enviada, a chamada que a produz ainda não foi enviada; passe o mouse sobre ela para ver o motivo. O cliente HTTP do JetBrains lê o mesmo formato de requisição, mas usa outra sintaxe para encadear (scripts de resposta), então os roteiros valem para o REST Client.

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

## 13. Perfil, selos e conta (módulo 02)

Depois do login, a área da conta tem estas rotas (todas com sessão, exceto a página pública). Conta **desativada** só consulta `GET /api/auth/session`, sai e reativa; o resto devolve 403 `Account Not Active`. A resposta de `GET /api/auth/session` traz `account_status` e `is_staff`.

| Rota | Sucesso | Erros principais |
|---|---|---|
| `GET` / `PUT /api/profile` | 200 | 409 nome travado, 422 dado inválido |
| `POST /api/profile/crm-registrations`, `DELETE .../{id}` | 201 / 204 | 409 CRM repetido, 422, 404 |
| `POST /api/profile/residencies`, `DELETE .../{id}` | 201 / 204 | 422, 404 |
| `POST /api/profile/postgraduates`, `DELETE .../{id}` | 201 / 204 | 422, 404 |
| `GET /api/reference/universities?q=&limit=`, `GET /api/reference/specialties` | 200 | |
| `GET /api/verifications` | 200, um status por item | |
| `POST /api/verifications` (multipart: `item_type`, `item_id`, `file`, `issued_at?`) | 201 | 404, 409 já pendente, 413 acima de 5 MB, 415, 422 |
| `POST /api/verifications/institutional-email` `{email}` | 202 | 409 domínio fora da lista, 422 |
| `POST /api/verifications/institutional-email/confirm` `{email,code}` | 200 | 410, 422 com `attempts_remaining`, 429 |
| `GET /api/badges` | 200, selos e selo principal | |
| `GET /api/privacy/preview`, `PUT /api/privacy/display-mode` | 200 / 204 | 422 sem aceite da versão vigente |
| `GET /api/authors/{public_id}` (**sem sessão**) | 200 | 404 oculto, desativado ou excluído |
| `POST /api/account/deactivate`, `POST /api/account/reactivate` | 204 | 403, 409 |
| `POST /api/account/deletion` `{email_confirmation}`, `GET /api/account/deletion-options` | 202 / 200 | 422 e-mail diferente |
| `POST /api/account/exports`, `GET /api/account/exports/{id}/download` | 202 / 200 | 429 (1 por 24 h), 404 expirado ou de outra conta |
| `GET /api/notifications?limit=`, `POST /api/notifications/{id}/read` | 200 / 204 | 404 |

Exemplo de envio de comprovante (CRM):

```bash
curl -s -b jar.txt -X POST http://127.0.0.1:3000/api/verifications \
  -F item_type=crm -F item_id=<id do CRM> -F 'file=@carteira.pdf;type=application/pdf'
```

Em `APP_ENV=dev` os e-mails da conta (código do e-mail institucional, decisões, exclusão, exportação) vão para o **log da API**, como o e-mail de acesso.

## 14. Conta de equipe e fila de verificação

No piloto há **uma conta de equipe**, um usuário comum com `is_staff = true`. Crie-a no Postgres de desenvolvimento (a conta entra depois pelo login normal, com link ou código):

```bash
dev/create-staff.sh equipe@exemplo.com
```

O script é idempotente. Ele fala com o container de `dev/db.sh` (use `MEDSAFARI_PG_NAME` se o seu tiver outro nome).

Rotas da equipe (`403 Staff Only` para quem não é equipe):

| Rota | O que faz |
|---|---|
| `GET /api/staff/verifications` | fila por ordem de chegada, com `overdue` (mais de 7 dias úteis) e `crm_conflict` |
| `GET /api/staff/verifications/{id}` | pedido, perfil e CRM lado a lado (inclui `user_id`, usado na fraude) |
| `GET /api/staff/verifications/{id}/file` | comprovante, com `Cache-Control: private, no-store` |
| `POST .../approve` | aprova e concede os selos; corpo com o que a curadoria conferiu |
| `POST .../reject` `{reason}` | recusa com motivo da lista: `ilegivel`, `documento_vencido`, `nome_diferente`, `documento_nao_aceito`, `outro` |
| `POST .../revoke` `{reason, observed_status?}` | revoga a verificação e os selos dela |
| `POST /api/staff/users/{user_id}/fraud` `{note}` | revoga todos os selos e suspende a conta |
| `GET /api/staff/domain-requests` | domínios de e-mail institucional que usuários pediram e ainda não estão na lista |

Aprovar um CRM exige o resultado da consulta no portal do CFM: `registry_name`, `observed_status` e, se houver, `rqe_specialties`. Sem o resultado, a API responde 409 `Source Unavailable` e o pedido continua pendente.

## 15. Rotinas agendadas

O binário `jobs` roda uma rotina e termina; agende cada uma no cron ou no systemd. Todas são idempotentes e imprimem quantos itens trataram.

```bash
cargo run -p bootstrap --bin jobs -- <rotina>
```

| Rotina | O que faz | Frequência sugerida |
|---|---|---|
| `purge-evidence` | apaga os comprovantes 90 dias depois da decisão, mantendo o registro | diária |
| `execute-deletions` | executa as exclusões de conta cuja carência de 30 dias acabou | diária |
| `expire-badges` | revoga os selos de Estudante vencidos | diária |
| `warn-badges` | avisa quem tem o selo de Estudante a 30 dias de vencer | diária |
| `purge-exports` | apaga as exportações de dados cujo link de 7 dias venceu | diária |

Exemplo de linha de cron (todo dia às 03:00), com as variáveis do `.env` já exportadas:

```cron
0 3 * * * cd /caminho/backend && cargo run -q -p bootstrap --bin jobs -- execute-deletions
```
