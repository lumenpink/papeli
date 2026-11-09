# Especificação Técnica: Injeção de Cabeçalhos Milter e Saneamento do Template Lumenlohn

- **Ticket**: #26
- **Escopo**: Prevenção de duplo encapsulamento via envio do comando Milter `SMFIR_ADDHEADER` no Postfix, salvaguarda semântica no corpo da mensagem e saneamento da largura e quebra de linha da pílula institucional no template `lumenlohn.mjml`.

## 1. Contexto e Motivação
Em testes práticos de envio de mensagens originadas do cliente Lauda através do Postfix com o Milter Papéli ativado, verificou-se que mensagens foram submetidas a duplo encapsulamento (dois cartões de papel de carta aninhados).
A investigação identificou que:
1. O filtro Milter (`src/milter.rs`) reconstruía os bytes MIME com os cabeçalhos de controle `X-Papeli-Processed` e `X-Papeli-Wrapped-By`, porém, no protocolo Milter, novos cabeçalhos não são aplicados ao substituir o corpo (`SMFIR_REPLBODY`), exigindo a emissão explícita do pacote de ação `SMFIR_ADDHEADER` (`b'h'`). Como esse comando nunca era enviado para o MTA, o Postfix descartava esses cabeçalhos ao gravar a mensagem, impedindo que requisições subsequentes reconhecessem o envelopamento prévio.
2. Não havia salvaguarda estrutural no corpo HTML/texto para detectar cartões já renderizados (`.paper-card`, comentários de assinatura demarcada `<!--papeli:sig:`), permitindo que um e-mail com cabeçalhos removidos fosse reprocessado.
3. No template `templates/lumenlohn.mjml`, a coluna da pílula do site no cabeçalho institucional possuía largura restrita a 25% (148px úteis) sem declaração de `white-space: nowrap;`, provocando quebra indesejada de linha entre o domínio `lumenlohn.com.br` e o glifo/emoji `↗`.

## 2. Requisitos Técnicos

1. **Protocolo Milter (`src/milter.rs`)**:
   - Implementar a função `send_add_header<W: Write>(writer: &mut W, name: &str, value: &str)` empacotando o código `SMFIR_ADDHEADER` (`b'h'`), seguido pelo nome do cabeçalho, byte nulo `\0`, valor do cabeçalho e byte nulo `\0`.
   - No tratamento de `SMFIC_BODYEOB`, após a modificação bem-sucedida da mensagem, enviar:
     - `send_add_header(&mut stream, "X-Papeli-Processed", "true")`
     - `send_add_header(&mut stream, "X-Papeli-Wrapped-By", &server_cfg.node_id)`

2. **Detecção Semântica de Duplo Envelopamento (`src/milter.rs` / `src/sanitizer.rs`)**:
   - Em `process_email`, antes de submeter a mensagem ao template engine, verificar se o corpo HTML ou texto já apresenta sinais inequívocos de encapsulamento anterior pelo Papéli:
     - Presença da classe `paper-card` ou `papeli-sheet` no HTML.
     - Presença de tags de assinatura `<!--papeli:sig:start:`.
   - Se qualquer um desses critérios for satisfeito, considerar o e-mail já envelopado e retornar `None` (bypass imediato).

3. **Saneamento de Layout do Template (`templates/lumenlohn.mjml`)**:
   - Ajustar as larguras das colunas do cabeçalho institucional de 75%/25% para 70%/30%.
   - Adicionar `white-space: nowrap;` na classe `.site-pill` (bloco `<mj-style>`) e no atributo de estilo inline da tag `<a>`.

4. **Testes Automatizados**:
   - Teste unitário e de integração em `tests/milter_test.rs` validando o empacotamento de `SMFIR_ADDHEADER` no stream do Milter.
   - Teste validando bypass imediato para mensagens contendo marcadores de papel de carta no corpo.
   - Teste de compilação em `tests/templates_test.rs` garantindo conformidade de `nowrap` e largura 30% em `lumenlohn.mjml`.
