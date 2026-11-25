# Roteiros de requisição da API

Um arquivo `.http` por fluxo, para a extensão REST Client do VS Code (`humao.rest-client`). Suba o Postgres e a API como em `../subir-e-testar-o-backend.md`, com `APP_ENV=dev`, e clique em "Send Request" de cima para baixo.

| Arquivo | Fluxo | Entrar com | Pré-requisito |
|---|---|---|---|
| `01-acesso-e-sessao.http` | pedir acesso, confirmar, cadastro, sessão, progresso, termos novos, sair, erros | e-mail novo | nenhum |
| `02-perfil.http` | perfil, listas de referência, CRMs, residências, pós-graduações | e-mail novo | nenhum |
| `03-verificacao.http` | enviar a carteira do CRM, status dos itens, matrícula pelo e-mail institucional | e-mail novo | nenhum (usa `exemplos/carteira.pdf`) |
| `04-selos-e-privacidade.http` | selos, prévia, modo público ou oculto, página pública | e-mail novo | selos vêm das aprovações do `06` |
| `05-conta.http` | avisos, exportação dos dados, desativar e reativar, excluir | e-mail novo | nenhum |
| `06-equipe.http` | fila, revisão, aprovar, recusar, revogar, fraude, pedidos de domínio | conta de equipe | `dev/create-staff.sh equipe@exemplo.com` |
| **`07-fluxo-completo-selo.http`** | **do cadastro até o usuário aparecer com o selo**: perfil e CRM, envio da carteira, aprovação pela equipe, selos e página pública | e-mail novo **e** conta de equipe | `dev/create-staff.sh admin@admin.com` (ou outro e-mail, ajustando `@staffEmail`) |

## Ver o fluxo inteiro, com o selo

Abra o **`07-fluxo-completo-selo.http`**: ele reúne as duas contas num arquivo só (o usuário e a equipe) e vai de A a E, de cima para baixo. Cada login pede um código de 6 dígitos no popup (copie do log da API). No fim, `GET /api/badges` mostra Médico e Especialista · Cardiologia, e a página pública mostra o nome com os selos.

Para repetir, troque o `@userEmail` por outro e-mail novo. Os arquivos `03`, `06` e `04` cobrem as mesmas etapas uma a uma, com mais casos de erro.

## Convenções

- **Cada arquivo é autocontido.** O REST Client não compartilha variáveis nem respostas entre arquivos, então cada um começa com o mesmo bloco de entrar (pedir acesso, confirmar o código, cadastro). Troque o `@email` no topo para usar outra conta.
- **O que se encadeia sozinho:** o `signup_token`, o cookie da sessão, o id do CRM recém-criado, o primeiro item da fila da equipe, o id da exportação e o `public_id` da página pública. Isso vale dentro do arquivo.
- **O que não se encadeia:** o código de 6 dígitos e o token do link, porque em dev o "e-mail" vai só para o log da API. O arquivo os pede num popup (`# @prompt`).
- **Cookie enviado "na mão".** O cookie `session` é `Secure` e o REST Client não o reenvia por `http`, nem para `localhost`. Por isso cada chamada leva `Cookie: {{sessionCookie}}`, lido do `Set-Cookie` da resposta. Se a conta já existia (o passo 2 respondeu `authenticated`), aponte `@sessionCookie` para `{{cookieLogin}}`.
- Se uma variável aparecer literalmente como `{{...}}`, a chamada que a produz ainda não foi enviada. Passe o mouse sobre ela para ver o motivo.
- `exemplos/carteira.pdf` é um PDF mínimo, só para o envio da carteira: a API confere o tipo pelos primeiros bytes e o tamanho (até 5 MB), não o conteúdo.
- O contrato completo da API está em `GET /api-docs/openapi.json`.
