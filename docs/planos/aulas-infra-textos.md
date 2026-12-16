# Plano — aulas-infra-textos (auxiliares de texto dos testes num lugar só)

Escrito pelo orquestrador. Resolve a ressalva D2 de `aulas-restos-e-medidas` e de `aulas-contagem-1` (cópias dos
auxiliares do bloco 5). Roda **sozinha**, depois de `aulas-ressalvas-1` e antes dos blocos 8 e 9. Tipo: `codigo`
(só testes).

## Passos

1. Mover para `crates/olimpic-core/tests/comum/aulas.rs`, `pub`, com doc-comentário, uma única versão de cada:
   - `juntar(textos: &[String], conjuncao: &str) -> String`, `lista(numeros: &[i64], conjuncao: &str) -> String`,
     `unidos<T: ToString>(itens: &[T], separador: &str) -> String`, `virgulas<T: ToString>(itens: &[T]) -> String`;
   - `falas_da_revisao(aula: &Aula) -> Vec<&str>` e `confere_pecas_da_revisao(aula: &Aula, pecas: &str)`;
     `confere_fala_da_revisao` (bloco 6) é a mesma função com outro nome: sai, e os usos passam a `confere_pecas_da_revisao`;
   - `confere_explicacao(aula: &Aula, id: &str, trecho: impl AsRef<str>)` (hoje nos blocos 6 e 7);
   - `algarismos(n: i64) -> Vec<i64>` (bloco 7); `soma_dos_algarismos` passa a usá-la.
   Se as versões dos blocos divergirem em detalhe (ex.: `juntar` com 0/1/2 itens), escolher a que satisfaz todos os
   usos atuais sem mudar nenhuma asserção; registrar a escolha no commit.
2. Apagar as cópias de `tests/aulas_divisibilidade/main.rs`, `tests/aulas_restos_e_medidas/main.rs` e
   `tests/aulas_contagem_1/main.rs`, e ajustar os `use` dos módulos. `conta` e `capitalizada` (só bloco 6) ficam.
3. Teste novo em `crates/olimpic-core/tests/aulas_do_curso.rs`: `auxiliares_de_texto` — `juntar` com 1, 2 e 3 itens,
   `lista`, `virgulas`, `unidos`, `algarismos(0)`, `algarismos(907)` e `soma_dos_algarismos` coerente com `algarismos`.
   Os testes `auxiliares_do_bloco` dos `main.rs` que testavam essas funções saem ou ficam só com o que é do bloco.

## Arquivos

`tests/comum/aulas.rs`, `tests/aulas_do_curso.rs`, `tests/aulas_{divisibilidade,restos_e_medidas,contagem_1}/*.rs`.
Nada em `aulas/`, `curriculo/` ou `src/`.

## Aceite

- `grep -rnE "fn (juntar|lista|unidos|virgulas|falas_da_revisao|confere_pecas_da_revisao|confere_fala_da_revisao|confere_explicacao|algarismos)\b" crates/olimpic-core/tests/`
  lista só `comum/aulas.rs`.
- Nenhuma asserção de aula removida (contagem de `#[test]` dos três blocos igual, salvo os `auxiliares_do_bloco`
  migrados, que o commit lista).
- `cargo test --workspace` e `bash scripts/check.sh --quick` passam sem aviso.

## Item extra (nit de aulas-ressalvas-1, D4)

Em `tests/aulas_restos_e_medidas/voltas_e_ultimo_algarismo.rs` (~l. 694), trocar `ida_e_volta(&(1..=7)...)` por
`(1..=PORTOS.0)`.

## Itens extras (ressalvas de aulas-infra-auxiliares)

- D2: em `tuplas_e_combinacoes_contam_certo` (`tests/aulas_do_curso.rs`), acrescentar `combinacoes(&[1, 2], 3)` vazio,
  `combinacoes::<i32>(&[], 0) == [[]]` e, para n de 0 a 7 e k de 0 a n, `combinacoes(0..n, k).len()` igual ao número de
  `tuplas(&[2; n])` com soma k.
- D3: `unica` (`tests/aulas_numeros/contas_armadas.rs`), `unico` e `unica_diferenca`
  (`tests/aulas_problemas_tipo_1/soma_e_diferenca.rs`) passam a usar `comum::aulas::so_um` (ou somem, chamando `so_um`
  direto). Arquivos acrescentados à lista: esses dois módulos.
