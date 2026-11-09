# Arquitetura e Especificação Técnica do Papéli

## 🎯 Visão Geral e Propósito

Nas empresas, manter a identidade visual e assinaturas padronizadas em e-mails sempre foi um desafio: cada usuário utiliza um cliente diferente (Outlook, Apple Mail, Thunderbird, webmail), gerando assinaturas desatualizadas, desalinhadas ou com imagens corrompidas.

O **Papéli** centraliza o papel de carta e as assinaturas diretamente no servidor de e-mail (**Postfix**):
1. O usuário escreve seu e-mail normalmente em qualquer cliente de sua preferência.
2. Ao enviar via `submission` (portas 587/465), o **Papéli** intercepta a mensagem como um **Milter** (Mail Filter).
3. O e-mail é cirurgicamente higienizado (removendo tags proprietárias e lixo HTML de clientes).
4. O conteúdo limpo é envelopado em um **papel de carta responsivo pré-configurado** em **MJML** compilado nativamente em Rust.
5. Se houver histórico de respostas, assinaturas corporativas antigas são **automaticamente compactadas** para economizar bytes.
6. A mensagem reformulada é entregue ao Postfix — que em seguida aplica a assinatura **DKIM** (OpenDKIM/Rspamd) sem quebrar autenticação — e segue para o destinatário.

---

## 🏗️ Diagrama de Arquitetura

```text
[Cliente de E-mail] (Thunderbird, iPhone, Outlook, Webmail)
        │
        │ SMTP Submission (Porta 587 / 465)
        ▼
   ┌─────────┐
   │ Postfix │
   └────┬────┘
        │
        │ Protocolo Milter (UNIX Socket ou TCP inet)
        ▼
 ┌─────────────────────────────────────────────────────────────┐
 │                      PAPÉLI MILTER                          │
 │                                                             │
 │  1. MAIL FROM / From:                                       │
 │     └─ Valida se remetente pertence a domínio gerenciado    │
 │  2. MIME Parser (mail-parser)                               │
 │     └─ Isola nós de texto/html sem tocar nos anexos/CIDs    │
 │  3. Sanitizer (ammonia / scraper)                           │
 │     └─ Elimina cascas <html>, estilos MSO e lixo de cliente │
 │  4. Signature Engine (DOM & ASCII markers)                  │
 │     ├─ Injeta Assinatura Longa na mensagem atual            │
 │     └─ Compacta assinaturas antigas no histórico de resposta │
 │  5. Template Engine (mrml + MiniJinja)                      │
 │     ├─ HTML: Renderiza MJML -> HTML responsivo final        │
 │     └─ TXT: Renderiza versão estruturada em texto (.txt.j2) │
 │  6. Milter Replbody & Chgheader / Addheader                 │
 │     └─ Substitui corpo, atualiza Content-Type e cabeçalhos  │
 └──────────────────────────────┬──────────────────────────────┘
                                │ Mensagem envelopada & formatada
                                ▼
                       ┌─────────────────┐
                       │ OpenDKIM/Rspamd │ (Assina o e-mail pós-modificação)
                       └────────┬────────┘
                                │
                                ▼
                       [Internet / Destino]
```

---

## ✨ Principais Diferenciais

1. **MJML Nativo em Rust (`mrml`):** Compilação de alta performance sem depender de runtime Node.js.
2. **Sistema de Dupla Assinatura Inteligente:** Assinatura longa na mensagem ativa e compactação automática de assinaturas anteriores em citações (`blockquote`).
3. **Preservação Cirúrgica de Anexos:** Mantém arquivos e imagens inline (`cid:`) intactos.
4. **Conexão Flexível:** Suporte a UNIX socket local e TCP inet.
5. **Configuração Hierárquica com Hot-Reload:** `papeli.toml` reativo a alterações no sistema de arquivos.
