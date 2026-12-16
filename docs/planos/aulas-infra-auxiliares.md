# Plano — aulas-infra-auxiliares (infra comum antes dos blocos 6 a 9)

Feature pequena, escrita pelo orquestrador a partir do passo 0 de `aulas-restos-e-medidas.md` e do ajuste no fim de
`aulas-contagem-1.md`. Roda **sozinha** (nenhum worktree de bloco aberto). Tipo de entrega: `codigo` (só testes).

## Objetivo

Pôr num lugar único (`crates/olimpic-core/tests/comum/aulas.rs`) as funções auxiliares que já existem em pastas de bloco
ou que os blocos 6–9 vão usar, e apagar as cópias locais. Os blocos seguintes só as importam de `comum::aulas`.

## Passos

1. Mover para `comum/aulas.rs`, todas `pub`, com doc-comentário curto, mantendo o tipo `i64` já usado no bloco 5:
   - `divisores(n: i64) -> Vec<i64>` (busca de 1 a n) e `fatoracao(n: i64) -> Vec<i64>` (primos em ordem, com
     repetição), hoje em `tests/aulas_divisibilidade/main.rs`;
   - `mdc(a: i64, b: i64) -> i64` (Euclides), hoje privado em `tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs`;
   - `mmc(a: i64, b: i64) -> i64` (`a / mdc(a, b) * b`), nova;
   - `so_um<T: Debug>(achados: Vec<T>) -> T`, hoje em `tests/aulas_padroes_e_equacoes/main.rs` (a busca deve achar
     exatamente um).
2. Criar em `comum/aulas.rs`:
   - `tuplas(tamanhos: &[usize]) -> Vec<Vec<usize>>`: produto cartesiano; cada tupla tem `t[i] < tamanhos[i]`, em ordem
     lexicográfica; `tuplas(&[])` = `vec![vec![]]`;
   - `combinacoes<T: Clone>(itens: &[T], k: usize) -> Vec<Vec<T>>`: subconjuntos de k itens, na ordem de `itens`, sem
     repetir.
3. Apagar as cópias locais e trocar os usos nos blocos 4 e 5 para `comum::aulas::…`. Os nomes locais que só
   reexportam também saem. Não mudar nenhuma aula (`aulas/*.json`) nem nenhuma conta dos testes.
4. Testes novos em `crates/olimpic-core/tests/aulas_do_curso.rs`, ao lado de `permutacoes_enumera_todas_sem_repetir`:
   - `divisores_mdc_e_mmc_conferem_com_a_busca`: para a, b de 1 a 60, `mdc` = maior d que divide os dois, `mmc` = menor
     t ≥ 1 múltiplo dos dois, `divisores(n)` = filtro de 1..=n, `fatoracao(n)` (n ≥ 2) tem produto n e só primos em
     ordem crescente;
   - `tuplas_e_combinacoes_contam_certo`: `tuplas(&[5, 3, 2]).len() == 30`, todas distintas e dentro dos limites;
     `tuplas(&[])` tem uma tupla vazia; `combinacoes(&[1..=6], k).len()` = C(6, k) para k de 0 a 6, sem repetição e cada
     uma em ordem crescente;
   - `so_um` devolve o único elemento e entra em pânico com 0 ou 2 (`#[should_panic]`).

## Arquivos

`crates/olimpic-core/tests/comum/aulas.rs`, `crates/olimpic-core/tests/aulas_do_curso.rs`,
`crates/olimpic-core/tests/aulas_divisibilidade/*.rs`, `crates/olimpic-core/tests/aulas_padroes_e_equacoes/*.rs`.
Nada fora de `crates/olimpic-core/tests/`.

## Aceite (verificável)

- `grep -rnE "fn (divisores|fatoracao|mdc|mmc|so_um|tuplas|combinacoes)\b" crates/olimpic-core/tests/` lista só
  `comum/aulas.rs`.
- `git diff --stat main` não toca `aulas/`, `curriculo/` nem `crates/*/src/`.
- `cargo test -p olimpic-core` passa com os 3 testes novos (mesma contagem de testes dos blocos 4 e 5 de antes) e
  `bash scripts/check.sh --quick` passa sem aviso (inclusive `dead_code`: em binários de teste que não usam uma função
  de `comum`, seguir o padrão já usado em `comum/` para silenciar).

## Riscos

- `dead_code` nos binários de teste que incluem `comum/` sem usar as funções novas: seguir o atributo já usado no
  `comum/mod.rs`/`aulas.rs`.
- Funções locais com o mesmo nome de outro escopo (`divisores_de`, `divisores_pela_fatoracao`) **não** são cópias: ficam.
