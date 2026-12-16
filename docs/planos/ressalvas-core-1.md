# Plano — ressalvas-core-1 (ressalvas de código do core: voz e caderno)

Escrito pelo orquestrador a partir dos vereditos. Trata a ressalva `major` fala-fluida D7 e as menores ligadas. Roda em
paralelo com `aulas-infra-textos` (arquivos disjuntos: este só mexe em `crates/olimpic-core/src/`). Tipo: `codigo`.

## Itens

1. **fala-fluida D7 (major)** — `out/critic/fala-fluida-2.json`: o predicado "letra solta" aparece em três variantes em
   `crates/olimpic-core/src/voz.rs`. Extrair uma função única (`letra_solta_em` ou nome equivalente) usada pelos três
   lugares, e corrigir o caso citado: `2f(x)` não pode ser lido "2fx". Teste: `2f(x)` e os casos já cobertos das três
   variantes dão o mesmo resultado de antes (salvo o bug corrigido).
2. **fala-fluida D8** — `"-x²"` deve ser lido como "menos x ao quadrado" (ou o equivalente correto já usado para `x²`):
   `²` não pode contar como alfanumérico na decisão de letra solta/sinal. Teste com `-x²`, `x²`, `2x²`.
3. **interacao-aluno D9 (nit)** — `out/critic/interacao-aluno-2.json`: o predicado de vencimento está duplicado em
   `vencida` e `vencidas` (`crates/olimpic-core/src/caderno.rs`). `vencidas` passa a usar o mesmo predicado de
   `vencida` (função privada única). Testes existentes continuam passando.

## Arquivos

`crates/olimpic-core/src/voz.rs`, `crates/olimpic-core/src/caderno.rs` (e os testes `#[cfg(test)]` deles). Nada em
`tests/`, `aulas/` ou no app.

## Aceite

- Uma única definição do predicado de letra solta em `voz.rs` (o crítico confere por leitura e por grep).
- Testes novos para `2f(x)` e `-x²` falhariam antes da mudança.
- `cargo test --workspace` e `bash scripts/check.sh --quick` passam.
