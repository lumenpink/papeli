# Spec 31 — Tema formal com perfil lumen.pink

- **Ticket:** `#31`

## Contexto

O papel padrão de `hi@lumen.pink` é o `hackawaii.mjml` (fofo), e a Lumen
quer continuar usando, mas precisa enviar do mesmo remetente com papel
sério quando o assunto pede. O `lumenlohn.mjml` é do perfil de perita
(marca e disclaimer de sigilo) e não serve como sério geral (decisão dela
em 2026-12-13).

A seleção por mensagem já existia: tag `[tema:X]` no assunto ou cabeçalho
`X-Papeli-Theme`. O buraco era que os aliases canônicos só conheciam os
temas anos 80 e `default`, então `[tema:serio]` caía no default em
silêncio.

## Desenho

- Novo template embutido `templates/formal.mjml`: papel sério com a
  identidade lumen.pink (título pelo `header_title` do perfil, acento
  rosa discreto, sem marca de perícia e sem disclaimer próprio; o
  disclaimer continua vindo da config do domínio/remetente).
- Aliases canônicos novos:
  - `serio`, `formal` → `formal`
  - `fofo`, `kawaii`, `hackawaii` → `hackawaii` (arquivo da stack)
  - `lumenlohn` → `lumenlohn` (arquivo da stack, perfil de perita)
- `formal` entra nos templates embutidos (`get_builtin_template`), mas
  não no pool aleatório anos 80 (`ALL_BUILTIN_THEMES`): formal é escolha
  deliberada, não sorteio.
- Escolha simples para a usuária: sem tag vale o padrão do domínio;
  `[tema:serio]` para sério; `[tema:fofo]` para voltar ao fofo;
  `X-Papeli-Theme` como caminho programático (seletor do composer,
  lumen/lauda#185).

## Testes

- Tag `[tema:serio]` e `[tema:formal]` resolvem para `formal` e saem do
  assunto; `[tema:fofo]` resolve para `hackawaii`.
- O template formal renderiza com título do perfil, conteúdo e
  assinatura, sem texto de perícia/sigilo.
- Suíte existente verde.
