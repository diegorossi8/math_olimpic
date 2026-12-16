# Plano: banco-infra-lotes-2

**Item do roadmap:** 12 — Banco de problemas e simulados: infraestrutura de teste antes da 2ª rodada de simulados
(`docs/planos/banco-lotes-2.md`). As conferências gerais de um lote (simulado oficial, cobertura em ordem, tópicos,
referências, ordem de dificuldade, letras, glifos, reações, banco com o mapa) passam a morar num lugar só, e a
referência inédita passa a valer também entre as listas do banco.
**Tipo de entrega:** codigo (só código de teste)   **Data:** 2026-12-08

**Quando começar:** depois do merge de `feat/banco-opm-1` (onda 6) no `main`: esta feature edita
`crates/olimpic-core/tests/banco_opm_1/main.rs` e lê o que aquele lote deixou em `tests/comum/banco.rs`. **Não**
depende de `caderno-provas` nem de `simulados-e-historico` (arquivos disjuntos), então pode começar assim que houver vaga
de agente pesado (junto com o fim de `caderno-provas`, ou junto com `simulados-e-historico`). Antes de começar, o
executor lê `tests/comum/banco.rs` e os cinco `tests/banco_*_1/main.rs` do `main`; se um nome diferir deste plano, usa o
real e registra no commit.

## Objetivo
Cada lote do banco (os 5 de hoje e os 5 da rodada 2) declara só os seus **dados** — id, estilo, tabela de tópicos,
letras ou itens — e ganha as conferências gerais de uma vez, sem copiar corpo de teste de outro lote; e nenhum lote novo
consegue citar a mesma questão oficial que um lote já mergeado cita.

## Fora do escopo
- Qualquer `banco/*.json`, `crates/olimpic-core/src/`, `crates/olimpic-app/`, `curriculo/`, `aulas/`.
- Os testes **por questão** dos lotes (`parteN.rs`, `faixaN.rs`): só mudam as linhas `use` se um auxiliar sair do
  `main.rs` para `comum` (nenhuma asserção muda).
- Mudar regra de conteúdo (o que o teste exige). A única regra nova é "referência inédita também no banco", que os 5
  lotes de hoje já cumprem (conferido em 2026-12-08: as 62 referências são distintas entre si e das 152 das aulas).
- `tests/comum/{aulas.rs,fixtures.rs}`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `lista_do_banco`, `texto_do_banco`, `id_da_questao`, `confere_cobertura_do_banco`, `confere_topicos`, `confere_referencias`, `confere_ineditas`, `referencias_das_aulas`, `confere_glifos`, `confere_reacoes`, `confere_reacoes_sem_numero`, `confere_dificuldade_crescente`, `confere_simulado_discursivo`, `confere_solucao_por_item`, `confere_letras_equilibradas` | `crates/olimpic-core/tests/comum/banco.rs` | Ficam e são chamadas pelas conferências gerais; `confere_letras_equilibradas` vira `confere_letras` |
| `letra_da_correta` e `ids_do_simulado` (iguais em `banco_obmep_f1_1/main.rs:39-48` e `banco_canguru_1/main.rs:211-220`) | dois `main.rs` | **Extraídos** para `comum::banco` (2ª cópia) |
| Corpo de `cobre_as_N_questoes` (5 cópias), `lista_e_simulado_oficial` objetivo (2 cópias), `banco_confere_com_o_mapa` (3 formas) | `tests/banco_*_1/main.rs` | **Extraídos** para `comum::banco` (`confere_cobertura_em_ordem`, `confere_simulado_objetivo`, `confere_banco_inteiro`) |
| `faixa_da_referencia_e_a_da_posicao` e `letras_quase_equilibradas` | `tests/banco_canguru_1/main.rs:304-336` | **Extraídos** (o `canguru-2` seria a 2ª cópia): a faixa sai de `Estilo::Canguru.formato().valores` (`Valores::PorFaixa`), sem o 8 digitado |
| `Pos`, `figura_da`, `grade`, `casas_cheias`, `normaliza`, `orientacoes`, `colocacoes`, `pecas_cobrem` | `tests/banco_canguru_1/main.rs:31-147` | **Movidos** para `tests/comum/figuras.rs` (novo): os lotes da onda 8 (`obmep-f1-2` com 3 quebra-cabeças, `canguru-2` com 5) não podem tocar `tests/comum`, e estas peças leem e encaixam figuras de grade em qualquer estilo |
| `listas_da_pasta`, `catalogo::PASTA_BANCO`, `conferir_banco` | `src/banco/`, `src/catalogo.rs` | Referências de todas as listas; banco inteiro com o mapa |
| `comum::fixtures::{lista, objetiva}` | `tests/comum/fixtures.rs` (só leitura) | Teste da regra nova com duas listas que dividem uma referência |

## Arquivos (lista fechada)
- `crates/olimpic-core/tests/comum/banco.rs` (funções extraídas, `confere_ineditas` mais forte, a macro do passo 4).
- `crates/olimpic-core/tests/comum/figuras.rs` (novo) e `crates/olimpic-core/tests/comum/mod.rs` (só `pub mod figuras;`).
- `crates/olimpic-core/tests/banco.rs` (só o teste da regra nova).
- `crates/olimpic-core/tests/banco_obmep_f1_1/main.rs`, `banco_canguru_1/main.rs`, `banco_obmep_f2_1/main.rs`,
  `banco_obm_1/main.rs`, `banco_opm_1/main.rs`.
- Condicional: `crates/olimpic-core/tests/banco_canguru_1/faixa{3,4,5}.rs` e `banco_*_1/parteN.rs` (só linhas `use`).

## Passos

1. **Referência inédita também no banco** — arquivos: `tests/comum/banco.rs`, `tests/banco.rs`.
   - `pub fn referencias_repetidas<'a>(listas: impl IntoIterator<Item = &'a Lista>) -> Vec<String>`: uma mensagem por
     `(prova, ano, fase, questão)` citada por duas questões (na mesma lista ou em listas diferentes), com os ids das duas
     questões. `confere_ineditas(lista)` passa a conferir as aulas (como hoje) **e** `referencias_repetidas` sobre a
     lista e todas as outras de `listas_da_pasta(PASTA_BANCO)` (sem contar a própria duas vezes). Doc: "o banco treina
     com questões que o aluno ainda não viu, nem em aula nem em outro simulado".
   - O trecho "nenhuma questão da mesma prova citada duas vezes" de `banco_canguru_1/main.rs:288-301` sai (agora é de
     `confere_ineditas`); a restrição de anos do Canguru (2022, 2023, 2024 e 2026) **fica** no lote (é dado dele).
   - Teste em `tests/banco.rs`: `referencia_repetida_entre_listas_e_acusada` (duas listas de fixture com a mesma
     referência → 1 mensagem com os dois ids; com referências diferentes → vazio). Sem o passo, não compila.

2. **Letras, simulado objetivo, cobertura e banco inteiro** — arquivo: `tests/comum/banco.rs`.
   - `pub fn letra_da_correta(q: &Questao) -> usize`; `pub fn confere_letras(lista: &Lista, esperado: [usize; 5])`
     (contagem por letra igual a `esperado` **e** nenhuma letra três vezes seguidas); `confere_letras_equilibradas` sai
     (os chamadores passam `[4; 5]`).
   - `pub fn confere_simulado_objetivo(lista: &Lista, estilo: Estilo)` (o par de `confere_simulado_discursivo`: estilo,
     número de questões e valores de `estilo.formato()`, todas objetivas do estilo).
   - `pub fn ids_do_simulado(lista: &str, n: usize) -> Vec<String>` (o formato de id de cada estilo: `q01` nas listas
     objetivas, `q1` nas discursivas, como os lotes já usam — a regra sai do tipo do estilo, não de um parâmetro novo) e
     `pub fn confere_cobertura_em_ordem(lista: &Lista)` (todas as questões, na ordem, com esses ids).
   - `pub fn confere_banco_inteiro(id: &str)` (todas as listas da pasta: a do lote está entre elas e `conferir_banco`
     não acusa nada — o corpo de `banco_obm_1/main.rs:131-140`).
   - `pub fn confere_ordem_de_dificuldade(lista: &Lista)`: com `Valores::PorFaixa` no formato, a referência da posição
     *i* está na faixa de *i* (faixas lidas do formato); senão, `confere_dificuldade_crescente`.

3. **Figuras de grade em comum** — arquivos: `tests/comum/figuras.rs`, `tests/comum/mod.rs`,
   `tests/banco_canguru_1/{main.rs,faixa*.rs}`.
   - Move `Pos`, `figura_da`, `grade`, `casas_cheias`, `normaliza`, `orientacoes`, `colocacoes`, `pecas_cobrem` (com o
     doc) para `figuras.rs`; `completa` e o que for só de uma questão do Canguru ficam no lote. Os dois testes das
     peças (`colocacoes_acham_peca_com_a_quina_da_caixa_vazia`, `bloco_que_so_a_busca_antiga_perdia_se_monta_girando`)
     **ficam** em `banco_canguru_1/main.rs` (um `#[test]` em `comum` rodaria em todo binário que inclui `comum`).
   - Teste: `cargo test -p olimpic-core --test banco_canguru_1` → o mesmo número de antes.

4. **Conferências gerais por macro** — arquivos: `tests/comum/banco.rs` e os cinco `tests/banco_*_1/main.rs`.
   - `macro_rules! testes_gerais_do_lote` (exportada para os binários que incluem `comum`), com dois braços:
     `objetivo: ID, Estilo, TOPICOS, letras = [..; 5]` e `discursivo: ID, Estilo, TOPICOS, itens = <n ou o que o
     opm-1 usa para itens variáveis>`. Gera os `#[test]` de sempre: `lista_e_simulado_oficial`,
     `cobre_as_questoes_em_ordem`, `topicos_seguem_a_tabela`, `referencias_da_amostra_e_ineditas`,
     `ordem_de_dificuldade`, `glifos_das_aulas`, `reacoes_curtas` (na discursiva também `confere_reacoes_sem_numero`),
     `banco_confere_com_o_mapa`, e mais `letras_do_gabarito` (objetivo) ou `solucao_por_item` (discursivo). Cada teste
     é uma linha que chama a função de `comum::banco`.
   - Cada `main.rs` dos lotes 1 passa a ter só: o doc, `ID`, a tabela `TOPICOS` (com o comentário da distribuição), a
     chamada da macro e o que é **dado** do lote (ex.: `REFERENCIAS` do `obm-1`, a restrição de anos do Canguru, a
     `rubrica_do_lote` das discursivas, os testes das figuras no Canguru). Os testes por questão não mudam.
   - Os nomes de teste podem mudar (`cobre_as_20_questoes` → `cobre_as_questoes_em_ordem`); o **número** de testes de
     cada binário não muda (anotar antes e depois no corpo do commit, com `cargo test -p olimpic-core --test <bin> 2>&1
     | grep "test result"` no `main` e no branch).
   - Se a macro esbarrar em algo que um lote faz de um jeito só dele (ex.: itens variáveis da OPM), esse teste fica
     local naquele lote e o commit diz por quê.

## Paralelismo
Uma feature só, sequencial por dentro. Pode rodar em paralelo com `caderno-provas` (onda 6, depois do merge de
`banco-opm-1`) ou com `simulados-e-historico` (onda 7): nenhuma das duas toca `crates/olimpic-core/tests/comum/`,
`tests/banco.rs` ou `tests/banco_*/`; esta não toca `src/` nem o app. Nenhum lote de conteúdo roda junto com ela.

## Ordem de merge
feat/banco-infra-lotes-2 → feat/simulados-e-historico (ou → o que estiver em paralelo; os lotes da onda 8 só começam
depois deste merge).

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f1_1 --test banco_canguru_1 --test banco_obmep_f2_1 --test
      banco_obm_1 --test banco_opm_1` → cada binário com o **mesmo número** de testes passados que no `main` antes da
      feature (hoje: 29, 33 ou o atual, 16, 15, 18), 0 failed.
- [ ] `cargo test -p olimpic-core --test banco` → passa, com `referencia_repetida_entre_listas_e_acusada`.
- [ ] `cargo test -p olimpic-core` → passa inteiro (os binários de aula, que também incluem `comum`, sem aviso novo).
- [ ] `grep -rnE "fn (letra_da_correta|ids_do_simulado|lista_e_simulado_oficial|banco_confere_com_o_mapa|glifos_das_aulas)"
      crates/olimpic-core/tests/banco_*` → nada.
- [ ] `grep -rn "fn colocacoes\|fn casas_cheias" crates/olimpic-core/tests` → só `tests/comum/figuras.rs`.
- [ ] `grep -rn "confere_letras_equilibradas" crates/olimpic-core/tests` → nada.
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `banco/`, `src/`, `crates/olimpic-app/`.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Macro esconder qual teste falhou | média | Cada teste gerado tem nome fixo e chama uma função com mensagem que cita o id da questão |
| `#[test]` em `comum` rodar em todos os binários | média | Nenhum `#[test]` em `comum`; os testes das peças ficam no Canguru 1 |
| Aviso de código morto nos binários de aula que incluem `comum` | média | `comum/mod.rs` já tem `#![allow(dead_code)]`; `figuras.rs` herda; clippy roda no portão |
| A regra nova acusar um lote de hoje | baixa | Conferido em 2026-12-08 (62 referências distintas); se acusar, o executor para e devolve (é conteúdo, não infra) |
| `opm-1` mergeado com nomes diferentes dos do plano dele | média | Executor lê o `main`; registra no commit |

## Ressalvas pendentes afetadas
Nenhuma (as ressalvas abertas de testes são de `tests/comum/aulas.rs` e das pastas `aulas_*`, que esta feature não toca).
