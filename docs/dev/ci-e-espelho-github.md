# CI e espelho no GitHub

Contrato permanente de como a CI do papeli se divide entre as duas forjas.
Parte da migração de CI externa (onda 2, ticket #33), no desenho fechado
da fábrica: checks fora de casa, publicação em casa.

## Canônica

A forja canônica é a Gambi (`gambi.2lp.in/lumen/papeli`): tickets, PRs,
ciclo cccp e releases nascem e fecham lá. O GitHub
(`github.com/lumenpink/papeli`) é espelho público (vitrine) e runner
externo de checks, alimentado por push mirror da Gambi (conferido
sincronizado na main `079e49f` em 2026-12-16).

Issues e PRs vivem na Gambi; merge é ato exclusivo da forja.

## Workflows

- `.forgejo/workflows/ci.yml` — workflow canônico da Gambi, com três jobs
  na imagem hermética `gost-ci-cross`:
  - `test` — os checks: `cargo test --all-features`,
    `cargo clippy --all-features -- -D warnings`, `cargo fmt -- --check`
    e `cargo build --release`.
  - `deploy-site` — CD do site de documentação (Cloudflare), só em push
    pra main ou tag, com segredos da fábrica. Exclusivo deste arquivo.
  - `deploy-banca` — CD de pacotes pra Banca/R2, só em push pra main ou
    tag, com segredos da fábrica. Exclusivo deste arquivo.
- `.github/workflows/ci.yml` — espelho de checks pro GitHub Actions.
  Contém **somente** os passos de verificação do job `test` canônico, na
  mesma ordem e com os mesmos comandos, rodando no contêiner
  `ghcr.io/lumenpink/gost-ci-cross:latest` (a mesma imagem hermética,
  publicada no GHCR pela família gost-ci), sem segredos e sem nenhum
  passo de publicação ou deploy. O job tem a guarda
  `if: github.server_url == 'https://github.com'`: se a Forgejo ler este
  arquivo pelo fallback, o job é pulado sem custo. Logo após o checkout,
  o passo `git config --global --add safe.directory "$GITHUB_WORKSPACE"`
  registra o workspace pro git do contêiner (sem isso ele recusa o
  diretório por *dubious ownership*).

A imagem do workflow canônico também passa a ser lida do GHCR
(`ghcr.io/lumenpink/gost-ci-cross:latest`, mesma tag `latest`): o host
muda, a imagem é a mesma, e o publish continua em casa.

## Env e o par no_proxy/NO_PROXY

O workflow canônico mantém o par `no_proxy`/`NO_PROXY` no `env` global
(a Forgejo aceita). No espelho do GitHub fica **só** o `no_proxy`
minúsculo: o compilador de workflows do GitHub trata chaves de `env`
sem distinguir maiúsculas de minúsculas e rejeita o arquivo inteiro
quando os dois aparecem no mesmo mapa.

## Dependências

O papeli não tem dependências internas da fábrica: todas as crates vêm
do crates.io público, então o runner do GitHub resolve tudo sem
credencial. Nenhum segredo é declarado no workflow do espelho.

## Actions no espelho

O Actions do espelho precisa estar habilitado no GitHub (repo criado
por push mirror nasce com Actions desabilitado; habilitado via API em
2026-12-16, no ticket #33).

## Contrato travado em teste

`tests/github_workflow_test.rs` trava a equivalência entre o canônico e
o espelho: mesma imagem hermética vinda do GHCR nos dois, guarda de
`server_url` no espelho, `safe.directory` após o checkout, espelho só
com os checks do job `test`, sem segredos, sem passos de publicação e
sem o par `no_proxy`/`NO_PROXY` junto.
