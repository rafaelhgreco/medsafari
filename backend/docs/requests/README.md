# Roteiros de requisição da API

Um arquivo `.http` por fluxo, para a extensão REST Client do VS Code (`humao.rest-client`). Suba o Postgres e a API como em `../subir-e-testar-o-backend.md`, com `APP_ENV=dev`, e clique em "Send Request" de cima para baixo.

| Arquivo | Fluxo | Entrar com | Pré-requisito |
|---|---|---|---|
| `01-acesso-e-sessao.http` | pedir acesso, confirmar, cadastro, sessão, progresso, termos novos, sair, erros | e-mail novo | nenhum |
| `02-perfil.http` | perfil, listas de referência, CRMs, residências, pós-graduações | e-mail novo | nenhum |
| `03-verificacao.http` | enviar a carteira do CRM, status dos itens, matrícula pelo e-mail institucional | e-mail novo | arquivo `carteira.pdf` ao lado do `.http` |
| `04-selos-e-privacidade.http` | selos, prévia, modo público ou oculto, página pública | e-mail novo | selos vêm das aprovações do `06` |
| `05-conta.http` | avisos, exportação dos dados, desativar e reativar, excluir | e-mail novo | nenhum |
| `06-equipe.http` | fila, revisão, aprovar, recusar, revogar, fraude, pedidos de domínio | conta de equipe | `dev/create-staff.sh equipe@exemplo.com` |

## Ordem sugerida para ver o fluxo inteiro

1. `03` com uma conta (envia o CRM).
2. `06` com a conta de equipe (aprova o pedido da fila).
3. `04` com a mesma conta do passo 1 (selos e página pública). Para isso, use o mesmo `@email` nos arquivos `03` e `04`.

## Convenções

- **Cada arquivo é autocontido.** O REST Client não compartilha variáveis nem respostas entre arquivos, então cada um começa com o mesmo bloco de entrar (pedir acesso, confirmar o código, cadastro). Troque o `@email` no topo para usar outra conta.
- **O que se encadeia sozinho:** o `signup_token`, o cookie da sessão, o id do CRM recém-criado, o primeiro item da fila da equipe, o id da exportação e o `public_id` da página pública. Isso vale dentro do arquivo.
- **O que não se encadeia:** o código de 6 dígitos e o token do link, porque em dev o "e-mail" vai só para o log da API. O arquivo os pede num popup (`# @prompt`).
- **Cookie enviado "na mão".** O cookie `session` é `Secure` e o REST Client não o reenvia por `http`, nem para `localhost`. Por isso cada chamada leva `Cookie: {{sessionCookie}}`, lido do `Set-Cookie` da resposta. Se a conta já existia (o passo 2 respondeu `authenticated`), aponte `@sessionCookie` para `{{cookieLogin}}`.
- Se uma variável aparecer literalmente como `{{...}}`, a chamada que a produz ainda não foi enviada. Passe o mouse sobre ela para ver o motivo.
- O contrato completo da API está em `GET /api-docs/openapi.json`.
