# ✉️ Papéli

> **Filtro Milter Postfix em Rust para envelopar e-mails corporativos em papel de carta MJML responsivo com gestão inteligente de assinaturas.**

[![Codeberg](https://img.shields.io/badge/Codeberg-lumenpink%2Fpapeli-blue?logo=codeberg)](https://codeberg.org/lumenpink/papeli)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-green.svg)](LICENSE)

---

## 📦 Binários e Distribuição

O binário do daemon `papeli` para `linux-x86_64` é compilado automaticamente e disponibilizado sob a tag `latest` na Gambi:

```bash
curl -sSL -o /usr/local/bin/papeli https://gambi.2lp.in/lumen/papeli/releases/download/latest/papeli
chmod +x /usr/local/bin/papeli
```

---

## 📚 Documentação Canônica

A documentação completa, arquitetura e guias operacionais estão organizados em `docs/`:

- [Arquitetura do Sistema](docs/ARCHITECTURE.md)
- [Configuração Hierárquica (`papeli.toml`)](docs/CONFIG.md)
- [Integração com Postfix e DKIM](docs/POSTFIX.md)
- [Protocolo Milter e Sockets](docs/MILTER.md)
- [Higienização e Sanitização HTML](docs/SANITIZATION.md)
- [Gestão de Assinaturas Duplas](docs/SIGNATURES.md)
- [Templates MJML e Temas Anos 80](docs/TEMPLATES.md)
- [Catálogo de Fixtures e Testes](docs/FIXTURES.md)

---

## 📄 Licença

Este projeto é software livre licenciado sob a [GNU General Public License v3.0](LICENSE) (GPL-3.0-or-later).

---

Desenvolvido com autonomia tecnológica travesti por [lumen.pink](https://lumen.pink).
