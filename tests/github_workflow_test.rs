//! Contrato do espelho de checks no GitHub (ticket #33, onda 2 da CI
//! externa) — ver `docs/dev/ci-e-espelho-github.md`.
//!
//! Trava a equivalência entre o workflow canônico
//! (`.forgejo/workflows/ci.yml`) e o espelho
//! (`.github/workflows/ci.yml`): o espelho contém só os checks do job
//! `test`, na imagem hermética vinda do GHCR, com a guarda de
//! `server_url`, sem segredos e sem nenhum passo de publicação.

use std::fs;

fn canonico() -> String {
    fs::read_to_string(".forgejo/workflows/ci.yml")
        .expect(".forgejo/workflows/ci.yml deve existir")
}

fn espelho() -> String {
    fs::read_to_string(".github/workflows/ci.yml")
        .expect(".github/workflows/ci.yml deve existir (espelho de checks do ticket #33)")
}

#[test]
fn espelho_usa_imagem_hermetica_do_ghcr() {
    let espelho = espelho();
    assert!(
        espelho.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
        "espelho deve usar a imagem gost-ci-cross do GHCR"
    );
    assert!(
        !espelho.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "espelho não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn canonico_usa_imagem_hermetica_do_ghcr() {
    let canonico = canonico();
    assert!(
        canonico.contains("ghcr.io/lumenpink/gost-ci-cross:latest"),
        "workflow canônico deve ler a imagem gost-ci-cross do GHCR"
    );
    assert!(
        !canonico.contains("gambi.2lp.in/lumen/gost-ci-cross"),
        "workflow canônico não deve apontar pro registro local da Gambi"
    );
}

#[test]
fn espelho_tem_guarda_de_server_url() {
    assert!(
        espelho().contains("if: github.server_url == 'https://github.com'"),
        "job do espelho precisa da guarda contra o fallback da Forgejo"
    );
}

#[test]
fn espelho_registra_safe_directory_pro_git_do_conteiner() {
    assert!(
        espelho().contains("git config --global --add safe.directory \"$GITHUB_WORKSPACE\""),
        "job em contêiner precisa registrar o safe.directory após o checkout"
    );
}

#[test]
fn espelho_contem_so_os_checks_do_canonico() {
    let espelho = espelho();
    for comando in [
        "cargo test --all-features -- --test-threads=4",
        "cargo clippy --all-features -- -D warnings",
        "cargo fmt -- --check",
        "cargo build --release",
    ] {
        assert!(espelho.contains(comando), "espelho sem o check: {comando}");
    }
}

#[test]
fn espelho_nao_publica_nem_usa_segredos() {
    let espelho = espelho();
    for proibido in [
        "secrets.",
        "deploy-site",
        "deploy-banca",
        "wrangler",
        "CLOUDFLARE",
        "banca.git",
    ] {
        assert!(
            !espelho.contains(proibido),
            "espelho não deve conter publicação/segredo: {proibido}"
        );
    }
}

#[test]
fn espelho_nao_junta_no_proxy_e_no_proxy_maiusculo() {
    let espelho = espelho();
    assert!(
        espelho.contains("no_proxy:"),
        "espelho deve manter o no_proxy minúsculo"
    );
    assert!(
        !espelho.contains("NO_PROXY:"),
        "GitHub rejeita o workflow com no_proxy e NO_PROXY no mesmo mapa env"
    );
}
