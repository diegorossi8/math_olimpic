# Plano: aulas-contagem-2

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 8** "Contagem II" (`aulas-contagem-2`): tópicos
`contagem-por-casos-e-conjuntos` (1 aula), `torneios-e-pontuacao` (1 aula) e `casa-dos-pombos` (1 aula). São 3 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-contagem-1.md`. **API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`,
`aulas/LEIA-ME.md` e o molde `crates/olimpic-core/tests/aulas_numeros/` (bloco 1, já no `main`). **Depende de:** blocos
1 a 7 mergeados no `main` e da feature sozinha `aulas-infra-contagem` (passo 0). **Roda em paralelo com**
`aulas-estrategias` (bloco 9, `docs/planos/aulas-estrategias.md`), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 3 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `casos-e-conjuntos`: contar dois grupos que se cruzam sem contar ninguém duas vezes (diagrama, "soma e tira o que se
  repete", tabela de casos) e achar quem não está em nenhum pelo complementar;
- `torneios-e-pontos`: contar as partidas de um torneio em que todos jogam contra todos e usar "cada partida dá 3 ou 2
  pontos" para descobrir empates, vitórias e pontuações possíveis;
- `casa-dos-pombos`: decidir quantos itens tirar para ter **certeza** de um resultado, pensando no pior caso (o azar) e
  nas gavetas.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/` (só o passo 0, numa feature à parte, mexe nele),
  `tests/aulas_do_curso.rs`, `src/**`, `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`,
  `ROADMAP.md` e `FEITO.md`.
- Frações e porcentagens (bloco 13): a OBMEP 2025 F2 Q2 usa frações, e a aula 3 só aproveita a estrutura com números
  inteiros.
- Fórmula de inclusão e exclusão com nome e notação de conjuntos (∪, ∩, n(A)); três conjuntos só na prática de extensão,
  resolvidos pelas regiões do diagrama.
- Probabilidade ("chance de sair"): a aula 3 fala só de certeza.
- Fórmula de combinação C(n, 2) com nome: o número de partidas sai da tabela, da lista e de "cada time joga N − 1 e cada
  partida tem 2 times".
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula e tabela de casos | `comum::aulas`: `aula_do_curso`, `perguntas_por_id`, `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos` | `casos()` de cada módulo; os numéricos comuns são `Conta`/`Num`/`Alts`, o resto `Proprio(E)` |
| Alternativas de texto e alternativas numéricas | `confere_formulas` (texto, dado, erro) e `confere_alternativas_por` | `v-regra` das 3 aulas, `p-tabela` (aula 2), `p-afirmacao` (aula 3) |
| Problema sem solução | `confere_gabarito(p, None)` e `confere_distratores` | `v-impossivel` (aula 1), `v-pontos-demais` (aula 2), `v-quatro-vermelhas` (aula 3) |
| Erros | `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `erros_do_proprio` de cada módulo; nada de mapear erros à mão |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Produto cartesiano | `comum::aulas::tuplas` (movida do bloco 7 no passo 0) | Aula 2: todos os resultados de um torneio, `tuplas(&[3; partidas])`; aula 3: todas as retiradas possíveis de uma caixa, `tuplas(&[c1 + 1, c2 + 1, …])` |
| Subconjuntos de k itens | `comum::aulas::combinacoes` (criada no passo 0) | Aula 2: as partidas são `combinacoes(&times, 2)` |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `tests/aulas_contagem_2/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Pior caso e quadriculado | aula `arvores-e-caminhos` e `restricoes-primeiro` (bloco 7) | Pré-requisitos citados no `plano` das aulas 2 e 3 |
| Referências | tabela (e) de `docs/mapa-curricular.md`; evidência de `casa-dos-pombos` em `curriculo/mapa-curricular.json`; PDFs (seção "Referências lidas") | 9 referências, todas lidas pelo planejador; nenhuma citada por outro plano `docs/planos/aulas-*.md` |

## Decisões
1. **Ids.** `casos-e-conjuntos` (tópico `contagem-por-casos-e-conjuntos`), `torneios-e-pontos` (`torneios-e-pontuacao`)
   e `casa-dos-pombos` (`casa-dos-pombos`).
2. **Auxiliares genéricos vão para `comum/` antes do bloco (regra "segunda vez → extrair").** O bloco 7 criou
   `tuplas` no `main.rs` dele; este bloco é o **2º uso**. E `combinacoes` é usada por este bloco e pelo bloco 9, que roda
   em paralelo. Como nenhum bloco paralelo pode mexer em `tests/comum/`, quem cria as duas em `comum/aulas.rs` é a
   **feature sozinha `aulas-infra-contagem`** (passo 0), antes dos worktrees 8 e 9. `numeros` (bloco 7) **não** muda: só o
   bloco 7 a usa.
3. **O que fica no módulo de cada aula** (usado por uma aula só): `turma(total, a, b, ambos)` (aula 1), `pontos(n,
   resultados)` (aula 2), `garante(caixa, ok)` e `melhor_caso(cores, ok)` (aula 3). Nenhuma função nova no `main.rs`.
4. **Torneios por enumeração só até 5 times.** `tuplas(&[3; 10])` tem 59.049 resultados; com 6 times seriam 14 milhões.
   O teste enumera de 3 a 5 times e prova ali que "soma dos pontos = 3 × partidas − empates" e que a soma vai de
   2 × partidas a 3 × partidas; para 6 e 8 times usa essa regra e **constrói** um torneio de exemplo (vetor de resultados
   montado à mão no teste) cuja soma, calculada por `pontos`, dá o valor da aula.
5. **Caixas com só o necessário.** Em `garante`, "muitas bolas de cada cor" vira K por cor (com K ou mais numa cor, o
   pedido "K iguais" já acontece). Assim o maior produto é `tuplas(&[3; 12])` = 531.441 retiradas (meses do segundo
   exemplo), e os dias da semana (`v-dias-da-semana`) usam `tuplas(&[4; 7])` = 16.384.
6. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 84 (`ex-maximo-de-pontos`); o maior valor
   de erro é 168 (o mesmo item, sem dividir por 2). Nenhuma múltipla escolha precisa do ponto do milhar.

## Passos

0. **Pré-condição: feature sozinha `aulas-infra-contagem` (orquestrador, antes de `scripts/wt.sh new aulas-contagem-2`
   e de `scripts/wt.sh new aulas-estrategias`).** No `main`, depois do merge do bloco 7:
   ```
   grep -rnE "fn (tuplas|combinacoes)\b" crates/olimpic-core/tests/
   ```
   Se só `comum/aulas.rs` aparecer com as duas, pule este passo. Senão, o orquestrador roda a feature
   `aulas-infra-contagem` sozinha (nenhum worktree de bloco aberto), pelo fluxo normal (executor + crítico `codigo`):
   - mover `pub fn tuplas(tamanhos: &[usize]) -> Vec<Vec<usize>>` de `crates/olimpic-core/tests/aulas_contagem_1/main.rs`
     para `crates/olimpic-core/tests/comum/aulas.rs`, seção "Força bruta", com a mesma assinatura e o mesmo doc; apagar a
     cópia do bloco 7 e qualquer `use crate::tuplas`/`super::tuplas` dos módulos dele (eles já importam
     `crate::comum::aulas::*`);
   - criar em `comum/aulas.rs`, ao lado de `permutacoes`, `pub fn combinacoes<T: Clone>(itens: &[T], k: usize) ->
     Vec<Vec<T>>` (todos os subconjuntos de k itens, na ordem dos índices; `k = 0` dá `[[]]`; `k > n` dá vazio);
   - teste novo em `crates/olimpic-core/tests/aulas_do_curso.rs`, ao lado de `permutacoes_enumera_todas_sem_repetir`:
     `tuplas_e_combinacoes_enumeram_tudo` (`tuplas(&[2, 3])` tem 6 listas distintas, cada uma com a 1ª casa < 2 e a 2ª
     < 3; `combinacoes(&[1, 2, 3, 4, 5], 2)` tem 10 listas distintas e crescentes; `combinacoes(&[1, 2, 3], 0) == [[]]`;
     `combinacoes(&[1, 2], 3)` vazia; para n de 0 a 7 e k de 0 a n, `combinacoes` tem tantas listas quantos subconjuntos
     de tamanho k achados filtrando as `tuplas(&[2; n])`);
   - arquivos da feature: `crates/olimpic-core/tests/comum/aulas.rs`, `crates/olimpic-core/tests/aulas_do_curso.rs`,
     `crates/olimpic-core/tests/aulas_contagem_1/main.rs` (e os módulos do bloco 7 que importem `tuplas` por caminho);
   - aceite: `grep -rnE "fn (tuplas|combinacoes)\b" crates/olimpic-core/tests/` lista só `comum/aulas.rs`;
     `cargo test -p olimpic-core --test aulas_contagem_1` e `--test aulas_do_curso` passam; `bash scripts/check.sh`.
   — arquivos: nenhum neste bloco — teste: o `grep`. Sem isso, este bloco teria uma 2ª cópia de `tuplas` (o crítico
   cobra `engines`) e o bloco 9 uma cópia de `combinacoes`.

1. **Aula `casos-e-conjuntos`** (seção "Aula 1"). Escrever `aulas/casos-e-conjuntos.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `contagem-por-casos-e-conjuntos`, trocar `"aulas_previstas": 1`
   por `"aulas_previstas": 1,` seguido de `"aulas": [`, `"casos-e-conjuntos"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_contagem_2/main.rs` (doc do bloco,
   `#[path = "../comum/mod.rs"] mod comum;` e `mod casos_e_conjuntos;`) e
   `crates/olimpic-core/tests/aulas_contagem_2/casos_e_conjuntos.rs` com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e `questoes_reais`.
   — arquivos: `aulas/casos-e-conjuntos.json`, `curriculo/mapa-curricular.json`, `.../aulas_contagem_2/main.rs`,
   `.../aulas_contagem_2/casos_e_conjuntos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_2 casos_e_conjuntos`. Se o gabarito de `ex-pelo-menos-um`
   for 39 (sem tirar os 9 que fazem os dois), a contagem na turma montada por `turma(40, 22, 17, 9)` dá 30 e o teste falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `torneios-e-pontos`** (seção "Aula 2"). Escrever `aulas/torneios-e-pontos.json`. No objeto
   `torneios-e-pontuacao`, a mesma troca, com `"torneios-e-pontos"`. Acrescentar `mod torneios_e_pontos;` ao `main.rs` e
   criar `.../torneios_e_pontos.rs` com os 6 testes.
   — arquivos: `aulas/torneios-e-pontos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../torneios_e_pontos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_2 torneios_e_pontos`. Se o gabarito de `ex-partidas` for 56
   (8 × 7 sem dividir por 2), `combinacoes(&times, 2).len()` dá 28 e o teste falha.

3. **Aula `casa-dos-pombos`** (seção "Aula 3"). Escrever `aulas/casa-dos-pombos.json`. No objeto `casa-dos-pombos`, a
   linha `"aulas_previstas": 1,` **já tem vírgula** (vem `evidencias` depois): acrescentar logo abaixo dela `"aulas": [`,
   `"casa-dos-pombos"` e `],` (com vírgula), sem tocar em `evidencias`. Acrescentar `mod casa_dos_pombos;` ao `main.rs` e
   criar `.../casa_dos_pombos.rs` com os 6 testes.
   — arquivos: `aulas/casa-dos-pombos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../casa_dos_pombos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_2 casa_dos_pombos`. Se o gabarito de `ex-tres-iguais` for 9
   (2 × 4 + 1, sem ver que só há 1 bola azul), `garante(&[7, 5, 3, 1], |r| max(r) >= 3)` dá 8 e o teste falha.

4. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 8 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-contagem-2`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre as
   28 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md`: até 100 caracteres, falando com "você", nomes de pessoas (nunca letras como nomes), contagens narradas
sem ambiguidade ("a quarta meia", e não "na linha 4"). Letras que valem números só nas `v-regra`, consoantes separadas
por espaço. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e justifica no commit.

### Aula 1 — `casos-e-conjuntos`: "Grupos que se cruzam: contar sem repetir"
- **topico:** "Contagem por casos e conjuntos: grupos que se cruzam e complementar".
- **plano:** central: quando dois grupos se cruzam, quem está nos dois foi contado duas vezes na soma; tire-o uma vez, e
  quem não está em nenhum é o total menos os que estão em pelo menos um. Difícil: somar os grupos sem tirar os que estão
  nos dois; tirar os do meio duas vezes; confundir "faz inglês" com "só inglês" e "pelo menos um" com "nenhum".
  Chave: começar o diagrama pelo meio (os que estão nos dois) e separar a turma em 4 casos sem sobra: só um, só o outro,
  os dois, nenhum. Pré-requisito: princípio multiplicativo e listagem (bloco 7); contas de cabeça com dezenas.
- **Revisão:** `r-18-mais-15` "Quanto é 18 + 15?" → 33; `r-33-menos-7` → 26; `r-15-menos-7` → 8. Fala final: "Essas
  contas aparecem já, já, num problema de esportes."
- **Âncora:** numa turma de 30 alunos, 18 jogam futebol, 15 jogam vôlei e 7 jogam os dois. Quantos não jogam nenhum dos
  dois? (Escreve no quadro; diz que vai resolver de três jeitos.)
- **Exposição (no problema-âncora):** (1) **Diagrama pelo meio:** os 7 dos dois no meio; só futebol 18 − 7 = 11; só vôlei
  15 − 7 = 8; em pelo menos um: 11 + 7 + 8 = 26; nenhum: 30 − 26 = 4. (2) **Soma e tira o que se repete:** 18 + 15 conta
  os 7 duas vezes; 18 + 15 − 7 = 26; 30 − 26 = 4. (3) **Tabela de casos (2 por 2):** linhas "joga futebol: sim, não",
  colunas "joga vôlei: sim, não"; casas 7, 11, 8 e a que falta; a coluna "vôlei: não" tem 30 − 15 = 15 = 11 + 4, então a
  casa "nenhum" é 4. **Cuidado:** 18 + 15 = 33 passa de 30 porque os 7 foram contados duas vezes. **Incógnita variada (o
  caminho inverso):** se 4 não jogam nenhum, os que jogam os dois são 18 + 15 − 26 = 7. **Segundo exemplo (pelo
  complementar):** de 1 a 30, os múltiplos de 2 ou de 3 são 15 + 10 − 5 = 20 (os múltiplos de 6 estão nos dois); os que
  não são múltiplos nem de 2 nem de 3: 30 − 20 = 10.
- **Exploração (problema novo: numa escola, 40 alunos; 22 fazem inglês, 17 fazem espanhol e 9 fazem os dois):**
  `ex-so-ingles` (numérica) "Quantos fazem só inglês?" → 13 (método 1); `ex-pelo-menos-um` (numérica) "Quantos fazem
  pelo menos uma das duas línguas?" → 30 (método 2); `ex-nenhum` (numérica) "Quantos não fazem nenhuma das duas?" → 10
  (método 3); `ex-os-dois` (numérica) "Em outra turma de 40, 22 fazem inglês, 17 fazem espanhol e 6 não fazem nenhuma.
  Quantos fazem as duas?" → 5 (incógnita variada).
- **Variação:**
  - `v-multiplos-2-ou-5` (numérica): quantos números de 1 a 50 são múltiplos de 2 ou de 5? → 30 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-dentro` (numérica): numa turma de 30, 18 jogam futebol e 12 jogam vôlei, e todo mundo que joga vôlei também joga
    futebol. Quantos não jogam nenhum dos dois? → 12 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-impossivel` (múltipla escolha): numa turma de 25, 18 leem gibi, 14 leem livro e 5 leem os dois. Quantos não leem
    nenhum dos dois? → "Nenhum valor: 18 + 14 − 5 = 27 passa dos 25 alunos" (alternativas 0, 2, 5, 7 e a correta)
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-todos-jogam` (numérica): os 30 alunos jogam pelo menos um dos dois: 18 futebol e 15 vôlei. Quantos jogam os dois?
    → 3 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-total` (numérica): numa turma, 14 fazem natação, 11 fazem judô, 4 fazem os dois e 6 não fazem nenhum. Quantos
    alunos tem a turma? → 27 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa turma de T alunos, F estão num grupo, V no outro e D nos dois. Os que não estão em
    nenhum são" → "T − (F + V − D)" (alternativas "T − F − V", "T − (F + V − 2 × D)", "F + V − D", "T − D" e a correta)
    [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "comece pelo meio: quem está nos dois entra uma vez só" e "nenhum = total − pelo menos um".
  `sv-2-ou-3-ate-20` (numérica) "Quantos números de 1 a 20 são múltiplos de 2 ou de 3?" → 13.
- **Saída:** `s-nenhum` (numérica) "Numa turma de 32, 20 gostam de pizza, 15 de lasanha e 8 das duas. Quantos não gostam
  de nenhuma?" → 5; `s-so-um` (numérica) "Nessa turma, quantos gostam de só uma das duas?" → 19; `s-multiplos-3-ou-4`
  (numérica) "Quantos números de 1 a 48 são múltiplos de 3 ou de 4?" → 24.
- **Prática:**
  - `p-norte-sul` (base, numérica): um rio corta a cidade de leste a oeste e uma avenida a corta de norte a sul. Há 9
    escolas ao norte do rio, 6 ao sul do rio e 10 a leste da avenida; nenhuma fica no rio nem na avenida. Quantas ficam a
    oeste da avenida? → 5;
  - `p-quadriculado` (variação, numérica): um quadriculado tem 5 linhas e 8 colunas. A Sol pinta 2 linhas inteiras e 3
    colunas inteiras. Quantos quadradinhos ficam sem pintar? → 15;
  - `p-gincanas` (extensão, numérica): três gincanas, de manhã, de tarde e de noite, têm 15 tarefas cada. 2 tarefas
    aparecem nas três; 3 aparecem só na da manhã e na da tarde; 1 aparece só na da tarde e na da noite; as outras aparecem
    numa gincana só. Quantas tarefas diferentes há? → 37.
- **Erros previstos:** `e-conta-duas-vezes` (conceito: soma os grupos sem tirar quem está nos dois: 22 + 17 = 39 em vez
  de 30; nos três grupos, não tira o que se repete: 45 em vez de 37); `e-tira-duas-vezes` (execução: tira os do meio duas
  vezes: 22 + 17 − 18 = 21); `e-so-e-todos` (leitura: confunde "faz inglês" com "só inglês", ou "só uma" com "pelo menos
  uma": 22 em vez de 13); `e-esquece-o-complementar` (leitura: responde os que estão em pelo menos um quando a pergunta
  é "nenhum": 30 em vez de 10).
- **Referências** (todas da amostra de `contagem-por-casos-e-conjuntos`; lidas pelo planejador):
  - `ref-canguru-2023-e-q12` (Canguru de Matemática Brasil, Nível E, 2023, Q12; "Só a estrutura: o mesmo grupo de casas é
    dividido de dois jeitos por duas estradas que se cruzam; o total sai de uma divisão e a parte que falta da outra") →
    `p-norte-sul`. Na questão, casas, rodovias e 7, 5 e 8 (resposta 4); na aula, escolas, rio e avenida, 9, 6 e 10.
  - `ref-canguru-2024-e-q3` (Canguru de Matemática Brasil, Nível E, 2024, Q3; "Só a estrutura: num quadriculado, pintam-se
    linhas e colunas inteiras e contam-se os quadradinhos sem tinta, sem contar duas vezes os cruzamentos") →
    `p-quadriculado`. Na questão, 4 por 7, 2 linhas e 1 coluna (resposta 12); na aula, 5 por 8, 2 linhas e 3 colunas.
  - `ref-obmep-2022-n1-q6` (OBMEP, Nível 1, 2022, fase 1, Q6; "Só a estrutura: três listas do mesmo tamanho com itens
    comuns às três e itens comuns a só duas; contar os itens diferentes sem repetir os comuns") → `p-gincanas`. Na
    questão, três provas de 20 questões com 3, 2 e 2 comuns (resposta 50); na aula, gincanas de 15 tarefas com 2, 3 e 1.
- **Quadro:** "Problema" (`q-ancora-1` "30 alunos: 18 futebol, 15 vôlei, 7 os dois", `q-ancora-2` "nenhum dos dois: 4",
  `q-inverso` "4 em nenhum → os dois: 18 + 15 − 26 = 7", `q-exemplo-2` "1 a 30, múltiplos de 2 ou de 3: 15 + 10 − 5 =
  20"); "Três jeitos" (`q-diagrama` "só futebol 11 | os dois 7 | só vôlei 8 → 26", `q-soma` "18 + 15 − 7 = 26; 30 − 26
  = 4", `q-tabela` "vôlei não: 30 − 15 = 15 = 11 + 4", `q-cuidado` "18 + 15 = 33 conta os 7 duas vezes"); "Variações"
  (`q-var-dentro` "vôlei dentro do futebol: 30 − 18 = 12", `q-var-impossivel` "18 + 14 − 5 = 27 > 25: impossível");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `turma(total, a, b, ambos) -> Option<Vec<(bool, bool)>>` monta a turma aluno por aluno (`ambos` com
(sim, sim), `a − ambos` só no 1º grupo, `b − ambos` só no 2º, o resto em nenhum) e devolve `None` se alguma parte der
negativa; as perguntas contam com `filter` nessa lista (a força bruta), e o segundo caminho é a conta da aula
(`a + b − ambos`). `multiplos(n, p, q)` conta de 1 a n com `filter` (e confere com `n / p + n / q − n / (p × q)`).
`sem_tinta(linhas, colunas, pintadas_l, pintadas_c)` percorre as casas; `tarefas(...)` monta os três conjuntos com
`BTreeSet` e conta a união.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-18-mais-15 / r-33-menos-7 / r-15-menos-7 | num | — | 33 / 26 / 8 | `Conta`; as três aparecem nas falas | — |
| ex-so-ingles | num | 40; 22, 17, 9 | 13 | `turma(40, 22, 17, 9)` contando (sim, não); método 22 − 9 | 22 = todos do inglês (e-so-e-todos) |
| ex-pelo-menos-um | num | idem | 30 | contando quem tem algum "sim"; método 22 + 17 − 9 | 39 = 22 + 17 (e-conta-duas-vezes); 21 = 22 + 17 − 2 × 9 (e-tira-duas-vezes) |
| ex-nenhum | num | idem | 10 | contando (não, não); método 40 − 30 | 30 = pelo menos um (e-esquece-o-complementar); 1 = 40 − 39 (e-conta-duas-vezes); 19 = 40 − 21 (e-tira-duas-vezes) |
| ex-os-dois | num | 40; 22, 17; nenhum 6 | 5 | os `d` de 0 a 17 com `turma(40, 22, 17, d)` tendo 6 em nenhum: só [5]; método 22 + 17 − 34 | — |
| v-multiplos-2-ou-5 | num | 1 a 50 | 30 | `multiplos(50, 2, 5)`; método 25 + 10 − 5 | 35 = 25 + 10 (e-conta-duas-vezes) |
| v-dentro | num | 30; 18, 12, vôlei dentro | 12 | `turma(30, 18, 12, 12)` contando (não, não); método 30 − 18 | 0 = 30 − 18 − 12 (e-conta-duas-vezes) |
| v-impossivel | ME | 25; 18, 14, 5 | "Nenhum valor: 18 + 14 − 5 = 27 passa dos 25 alunos" | `turma(25, 18, 14, 5)` é `None` → `confere_gabarito(p, None)` | "0", "2", "5", "7" (sem erro) |
| v-todos-jogam | num | 30; 18, 15; nenhum 0 | 3 | os `d` com `turma(30, 18, 15, d)` sem ninguém em nenhum: só [3]; método 18 + 15 − 30 | 33 = 18 + 15 (e-conta-duas-vezes) |
| v-total | num | 14, 11, 4; nenhum 6 | 27 | os `t` de 10 a 60 com `turma(t, 14, 11, 4)` tendo 6 em nenhum: só [27]; método 14 + 11 − 4 + 6 | 31 = 14 + 11 + 6 (e-conta-duas-vezes); 23 = 14 + 11 − 8 + 6 (e-tira-duas-vezes) |
| v-regra | ME | T, F, V, D | "T − (F + V − D)" | closures `fn(t, f, v, d) -> i64` contra `turma` para todo t ≤ 12 e f, v, d possíveis; só a correta acerta todos (`confere_formulas`) | "T − F − V" (e-conta-duas-vezes); "T − (F + V − 2 × D)" (e-tira-duas-vezes); "F + V − D" (e-esquece-o-complementar); "T − D" (sem erro) |
| sv-2-ou-3-ate-20 | num | 1 a 20 | 13 | `multiplos(20, 2, 3)`; método 10 + 6 − 3 | 16 = 10 + 6 (e-conta-duas-vezes) |
| s-nenhum | num | 32; 20, 15, 8 | 5 | `turma(32, 20, 15, 8)`; método 32 − 27 | 13 = 32 − 19 (e-tira-duas-vezes); 27 = pelo menos uma (e-esquece-o-complementar) |
| s-so-um | num | idem | 19 | contando quem tem exatamente um "sim"; método 12 + 7 | 27 = pelo menos uma (e-so-e-todos) |
| s-multiplos-3-ou-4 | num | 1 a 48 | 24 | `multiplos(48, 3, 4)`; método 16 + 12 − 4 | 28 = 16 + 12 (e-conta-duas-vezes) |
| p-norte-sul | num | 9, 6; 10 a leste | 5 | para toda divisão possível das 10 do leste entre norte e sul (de 4 a 9 no norte), a conta do oeste dá sempre 5 (`BTreeSet` com um só valor); método 9 + 6 − 10 | — |
| p-quadriculado | num | 5 × 8; 2 linhas, 3 colunas | 15 | `sem_tinta(5, 8, {0, 1}, {0, 1, 2})`; método (5 − 2) × (8 − 3) | 9 = 40 − 16 − 15 (e-conta-duas-vezes) |
| p-gincanas | num | 15 cada; 2 nas três, 3 manhã e tarde, 1 tarde e noite | 37 | `tarefas(15, 2, 3, 1)` conta a união; método por regiões 10 + 9 + 12 + 2 + 3 + 1 | 45 = 3 × 15 (e-conta-duas-vezes); 39 = 45 − 2 − 3 − 1, tirando os das três só uma vez (e-conta-duas-vezes) |

Erros: 4 previstos e **22** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 22)`).
Contas da exposição conferidas (montadas com `format!` a partir de `turma(30, 18, 15, 7)` e procuradas nas falas e no
quadro): "18 − 7 = 11", "15 − 7 = 8", "11 + 7 + 8 = 26", "30 − 26 = 4", "18 + 15 − 7 = 26", "30 − 15 = 15", "11 + 4 =
15", "18 + 15 = 33", "18 + 15 − 26 = 7" e, do segundo exemplo, "15 + 10 − 5 = 20" (= `multiplos(30, 2, 3)`) e
"30 − 20 = 10". `questoes_reais`: a mesma força bruta dá 4 (Canguru 2023 Q12: 7, 5 e 8), 12 (Canguru 2024 Q3: 4 por 7,
2 linhas e 1 coluna) e 50 (OBMEP 2022 Q6: 20 cada, 3 comuns às três, 2 e 2 comuns a duas), sem citar nada disso na aula.

### Aula 2 — `torneios-e-pontos`: "Torneios: partidas e pontos"
- **topico:** "Torneios e pontuação: partidas e pontos por partida".
- **plano:** central: num torneio em que todos jogam contra todos uma vez, cada time joga N − 1 partidas e cada partida
  tem 2 times, então há N × (N − 1) ÷ 2 partidas; cada partida dá 3 pontos ao todo (vitória) ou 2 (empate), então a soma
  dos pontos é 3 × partidas − empates. Difícil: esquecer de dividir por 2; contar o time contra ele mesmo; achar que o
  empate tira 2 pontos da soma; confundir empates com vitórias na resposta. Chave: a tabela de times por times (a
  diagonal fica vazia e cada partida aparece duas vezes) e olhar os pontos **por partida**, e não por time.
  Pré-requisito: aula `listagem-organizada` (lista em ordem) e `escolhas-em-etapas` (bloco 7).
- **Revisão:** `r-6-vezes-5` → 30; `r-15-vezes-3` → 45; `r-45-menos-41` → 4.
- **Âncora:** num campeonato com 6 times, cada time joga uma vez contra cada um dos outros. Vitória vale 3 pontos,
  empate vale 1 ponto para cada time e derrota vale 0. Quantas partidas há?
- **Exposição (no problema-âncora):** (1) **Tabela:** 6 linhas por 6 colunas: 6 × 6 = 36 casas; sem a diagonal (o time
  contra ele mesmo), 36 − 6 = 30; cada partida aparece duas vezes: 30 ÷ 2 = 15. (2) **Lista em ordem:** o 1º time joga
  com 5 novos, o 2º com mais 4 novos, … : 5 + 4 + 3 + 2 + 1 = 15. (3) **Pontas das partidas:** cada time joga 5: 6 × 5 =
  30 pontas; cada partida tem 2 pontas: 30 ÷ 2 = 15. **Cuidado:** 6 × 5 = 30 conta cada partida duas vezes; 6 × 6 = 36
  inclui o time contra ele mesmo. **Incógnita variada (o outro extremo, nos pontos):** cada partida dá 3 pontos ao todo
  se tem vencedor e 1 + 1 = 2 se empata, então a soma dos pontos dos 6 times vai de 15 × 2 = 30 (todas empatadas) a
  15 × 3 = 45 (nenhum empate). **Segundo exemplo:** se a soma dos pontos foi 41, cada empate tirou 1 ponto dos 45: houve
  45 − 41 = 4 empates.
- **Exploração (problema novo: 8 times, todos contra todos, mesmas regras de pontos):** `ex-cada-time` (numérica)
  "Quantas partidas cada time joga?" → 7 (método 1: a linha da tabela); `ex-partidas` (numérica) "Quantas partidas há ao
  todo?" → 28 (métodos 2 e 3); `ex-maximo-de-pontos` (numérica) "Qual é a maior soma possível dos pontos de todos os
  times juntos?" → 84 (incógnita variada); `ex-empates` (numérica) "Se a soma dos pontos de todos foi 78, quantas
  partidas terminaram empatadas?" → 6 (segundo exemplo).
- **Variação:**
  - `v-dez-times` (numérica): quantas partidas num torneio de 10 times, todos contra todos? → 45 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-ida-e-volta` (numérica): 5 times, e cada um joga **duas** vezes contra cada outro (ida e volta). Quantas partidas?
    → 20 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-pontos-demais` (múltipla escolha): num torneio de 4 times, todos contra todos, a soma dos pontos de todos foi 20.
    Quantas partidas empataram? → "Nenhum valor: 6 partidas dão no máximo 6 × 3 = 18 pontos" (alternativas 1, 2, 4, 6 e a
    correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-tudo-empate` (numérica): no campeonato de 6 times, todas as partidas empataram. Quantos pontos fez cada time? → 5
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-quantos-times` (numérica): um torneio, todos contra todos, teve 36 partidas. Quantos times jogaram? → 9 [inversao;
    separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Com N times, cada um jogando uma vez contra cada outro, o número de partidas é" →
    "N × (N − 1) ÷ 2" (alternativas "N × (N − 1)", "N × N ÷ 2", "N × 3", "N + N − 1" e a correta) [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "partidas: N × (N − 1) ÷ 2" e "soma dos pontos = 3 × partidas − empates". `sv-doze-times`
  (numérica) "Quantas partidas num torneio de 12 times, todos contra todos?" → 66.
- **Saída:** `s-sete-times` (numérica) "Quantas partidas num torneio de 7 times, todos contra todos?" → 21;
  `s-soma-com-empates` (numérica) "Num torneio de 5 times, todos contra todos, houve 3 empates. Qual é a soma dos pontos
  de todos?" → 27; `s-vitorias` (numérica) "Num torneio de 6 times, todos contra todos, a soma dos pontos foi 39. Quantas
  partidas tiveram vencedor?" → 9.
- **Prática:**
  - `p-tabela` (base, múltipla escolha): num torneio de 4 times, todos contra todos, com as mesmas regras de pontos, a
    Aurora fez 7 pontos, a Brisa 5, o Cometa 4 e o Delta 0. Com qual time o Cometa empatou? → "Com a Brisa" (alternativas
    "Com a Aurora", "Com o Delta", "Com nenhum time", "Com a Aurora e com a Brisa" e a correta);
  - `p-mesma-pontuacao` (variação, numérica): num torneio de 5 times, todos contra todos, os 5 terminaram com a mesma
    pontuação. Qual é a maior pontuação possível de cada um? → 6;
  - `p-campeao` (extensão, numérica): num torneio de 5 times, todos contra todos, os 5 terminaram com pontuações
    diferentes. Qual é a menor pontuação possível do campeão (o que fez mais pontos)? → 7.
- **Erros previstos:** `e-nao-divide` (conceito: multiplica N × (N − 1) e não divide por 2: 8 × 7 = 56 em vez de 28);
  `e-conta-a-si-mesmo` (execução: conta o time contra ele mesmo: 8 × 8 ÷ 2 = 32, ou 8 partidas por time);
  `e-empate-tira-2` (conceito: acha que cada empate tira 2 pontos da soma, como se valesse 1 ao todo: (84 − 78) ÷ 2 = 3
  empates em vez de 6); `e-ignora-a-regra` (leitura: ignora uma condição do enunciado, como "ida e volta", ou responde
  os empates quando a pergunta é das vitórias: 10 em vez de 20; 6 em vez de 9).
- **Referências** (lidas pelo planejador; duas da amostra de `torneios-e-pontuacao`):
  - `ref-obmep-2014-n1-q17` (OBMEP, Nível 1, 2014, fase 1, Q17; "Só a estrutura: a tabela final de um torneio todos contra
    todos dá os pontos de cada time; deduzir quantos empates cada um teve e com quem empatou") → `p-tabela`. Na questão,
    6 seleções com vitórias e pontos na tabela; na aula, 4 times com só os pontos.
  - `ref-obm-2026-n1-q3` (OBM, Nível 1, 2026, Q3; "Só a estrutura: torneio todos contra todos em que todos os times
    terminam com a mesma pontuação; achar a menor e a maior pontuação possível, com a soma dos pontos e um exemplo") →
    `p-mesma-pontuacao`. Na questão, 2026 times e as duas pontuações extremas; na aula, 5 times e só a maior.
  - `ref-obm-2024-n1-q5` (OBM, Nível 1, 2024, Q5; "Só a estrutura: torneio todos contra todos em que todos terminam com
    pontuações diferentes; achar a menor pontuação possível do primeiro colocado, com um limite pela soma e um
    exemplo") → `p-campeao`. Na questão, 6 times; na aula, 5 times.
- **Quadro:** "Problema" (`q-ancora-1` "6 times, todos contra todos: quantas partidas?", `q-ancora-2` "15 partidas",
  `q-pontos` "soma dos pontos: de 15 × 2 = 30 a 15 × 3 = 45", `q-exemplo-2` "soma 41 → 45 − 41 = 4 empates"); "Três
  jeitos" (`q-tabela` "6 × 6 = 36; sem a diagonal, 30; 30 ÷ 2 = 15", `q-lista` "5 + 4 + 3 + 2 + 1 = 15", `q-pontas` "cada
  time joga 5: 6 × 5 = 30 pontas; 30 ÷ 2 = 15", `q-cuidado` "vitória: 3 pontos na partida; empate: 1 + 1 = 2");
  "Variações" (`q-var-ida-e-volta` "ida e volta: 5 × 4 = 20", `q-var-pontos-demais` "4 times: 6 partidas, no máximo 18
  pontos"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `partidas(n) = combinacoes(&(0..n).collect::<Vec<_>>(), 2)`; `pontos(n, resultados: &[usize]) ->
Vec<i64>` (resultado 0 = o 1º do par vence, 1 = empate, 2 = o 2º vence); `torneios(n) = tuplas(&[3; partidas(n).len()])`
(só n ≤ 5, decisão 4). `pontos_iguais(n)` e `campeao_minimo(n)` filtram `torneios(n)`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-6-vezes-5 / r-15-vezes-3 / r-45-menos-41 | num | — | 30 / 45 / 4 | `Conta`; aparecem nas falas | — |
| ex-cada-time | num | 8 times | 7 | pares de `partidas(8)` que contêm o time 0; método 8 − 1 | 8 = conta o time contra ele mesmo (e-conta-a-si-mesmo) |
| ex-partidas | num | 8 times | 28 | `partidas(8).len()`; método 7 + 6 + … + 1 | 56 = 8 × 7 (e-nao-divide); 32 = 8 × 8 ÷ 2 (e-conta-a-si-mesmo) |
| ex-maximo-de-pontos | num | 8 times | 84 | regra da decisão 4 (provada até 5 times) e torneio de exemplo sem empates, somado por `pontos`; método 28 × 3 | 168 = 8 × 7 × 3 (e-nao-divide) |
| ex-empates | num | 8 times; soma 78 | 6 | os E de 0 a 28 com 84 − E = 78: só [6]; torneio de exemplo com 6 empates somado por `pontos` dá 78 | 3 = (84 − 78) ÷ 2 (e-empate-tira-2) |
| v-dez-times | num | 10 | 45 | `partidas(10).len()`; método 10 × 9 ÷ 2 | 90 (e-nao-divide); 50 = 10 × 10 ÷ 2 (e-conta-a-si-mesmo) |
| v-ida-e-volta | num | 5, ida e volta | 20 | pares ordenados (i, j) com i ≠ j de 5 times; método 2 × `partidas(5).len()` | 10 = turno único (e-ignora-a-regra) |
| v-pontos-demais | ME | 4 times; soma 20 | "Nenhum valor: 6 partidas dão no máximo 6 × 3 = 18 pontos" | nenhum dos 729 `torneios(4)` soma 20 → `confere_gabarito(p, None)`; cada alternativa E falha (nenhum torneio com E empates soma 20) | "1", "2", "4", "6" (sem erro) |
| v-tudo-empate | num | 6, todas empatadas | 5 | `pontos(6, &[1; 15])` dá 5 para todos; método 6 − 1 | 6 = partidas por time contando ele mesmo (e-conta-a-si-mesmo) |
| v-quantos-times | num | 36 partidas | 9 | os n de 2 a 30 com `partidas(n).len() == 36`: só [9] | — |
| v-regra | ME | N | "N × (N − 1) ÷ 2" | closures contra `partidas(n).len()` para n de 2 a 12 (com N × N ÷ 2 comparado como 2 × partidas = N × N); só a correta acerta todos | "N × (N − 1)" (e-nao-divide); "N × N ÷ 2" (e-conta-a-si-mesmo); "N × 3", "N + N − 1" (sem erro) |
| sv-doze-times | num | 12 | 66 | `partidas(12).len()` | 132 (e-nao-divide) |
| s-sete-times | num | 7 | 21 | `partidas(7).len()` | 42 (e-nao-divide) |
| s-soma-com-empates | num | 5 times, 3 empates | 27 | todos os `torneios(5)` com 3 empates somam 27 (um só valor) | 24 = 30 − 2 × 3 (e-empate-tira-2) |
| s-vitorias | num | 6 times; soma 39 | 9 | E = 45 − 39 = 6 pela regra; torneio de exemplo com 6 empates somado por `pontos` dá 39; vitórias = 15 − 6 | 12 = 15 − 3 (e-empate-tira-2); 6 = os empates (e-ignora-a-regra) |
| p-tabela | ME | 7, 5, 4, 0 | "Com a Brisa" | `torneios(4)` com `pontos == [7, 5, 4, 0]`: um só (empates Aurora × Brisa e Brisa × Cometa); cada alternativa vira a lista de times com quem o Cometa empata; só a correta bate (`confere_formulas`) | "Com a Aurora", "Com o Delta", "Com nenhum time", "Com a Aurora e com a Brisa" (sem erro) |
| p-mesma-pontuacao | num | 5 times, todos iguais | 6 | as pontuações P com algum `torneios(5)` dando P a todos são [4, 5, 6]; a maior | — |
| p-campeao | num | 5 times, todos diferentes | 7 | menor máximo entre os `torneios(5)` com 5 pontuações diferentes (há 480 com campeão 7) | — |

Erros: 4 previstos e **16** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 16)`).
Contas da exposição conferidas: "6 × 6 = 36", "36 − 6 = 30", "30 ÷ 2 = 15" (com `partidas(6).len() == 15`),
"5 + 4 + 3 + 2 + 1 = 15" (as parcelas são os novos adversários de cada time na lista), "6 × 5 = 30", "15 × 2 = 30",
"15 × 3 = 45" (os extremos, conferidos pela regra provada até 5 times e por dois torneios de exemplo de 6 times: todos
empates e nenhum empate) e "45 − 41 = 4" (torneio de exemplo de 6 times com 4 empates somado por `pontos`). As
explicações de `p-mesma-pontuacao` e `p-campeao` citam um exemplo (cada time vence os 2 seguintes numa roda, 6 para todos;
pontuações 7, 6, 5, 4 e 3) que o teste confere em `pontos`. `questoes_reais`: só as contas baratas: no torneio de 6 times
da OBMEP 2014 Q17, a soma dada pela tabela (10 + 8 + 7 + 6 + 4 + 4 = 39) e 45 − 39 = 6 empates batem com a regra; os
torneios de 6 e de 2026 times da OBM não são enumerados.

### Aula 3 — `casa-dos-pombos`: "Casa dos pombos: pensar no pior caso"
- **topico:** "Casa dos pombos: certeza no pior caso".
- **plano:** central: para ter **certeza**, imagine o azar: o maior número de itens que você pode tirar **sem** conseguir
  o que quer; a resposta é esse número mais 1. Com C cores e muitos itens de cada, K da mesma cor exigem (K − 1) × C + 1.
  Difícil: esquecer o "mais 1"; pensar na sorte e não no azar; usar a regra sem ver que uma cor tem poucos itens;
  esquecer uma cor no pior caso. Chave: escrever o "azar" item por item (uma de cada cor, ou todas as outras cores) e só
  depois somar 1; conferir que com um a menos ainda dá errado. Pré-requisito: listagem e restrições (bloco 7).
- **Revisão:** `r-5-mais-4` → 9; `r-9-mais-2` → 11; `r-12-mais-1` → 13.
- **Âncora:** numa gaveta escura há 6 meias azuis, 5 pretas e 4 brancas. Quantas meias você precisa tirar, sem olhar,
  para ter certeza de ter duas da mesma cor?
- **Exposição (no problema-âncora):** (1) **Pior caso:** o azar é sair uma azul, uma preta e uma branca: 3 meias sem par;
  a 4ª tem a cor de uma delas: 3 + 1 = 4. (2) **Gavetas:** as 3 cores são 3 gavetas; 4 meias em 3 gavetas deixam uma
  gaveta com 2. (3) **Um a menos não basta:** com 3 meias pode sair uma de cada cor, sem par; então 4 é o menor número.
  **Cuidado:** com sorte, 2 meias bastam, mas "certeza" pede o azar. **Incógnita variada (outro pedido):** para ter certeza
  de 2 **azuis**, o azar é sair todas as outras antes: 5 + 4 = 9 meias sem azul, mais 2: 5 + 4 + 2 = 11. **Segundo
  exemplo:** quantas pessoas garantem duas que fazem aniversário no mesmo mês? 12 meses são 12 gavetas: 12 + 1 = 13.
- **Exploração (problema novo: uma caixa tem 7 bolas vermelhas, 5 verdes, 3 amarelas e 1 azul):** `ex-duas-iguais`
  (numérica) "Quantas bolas tirar para ter certeza de duas da mesma cor?" → 5 (métodos 1 e 2); `ex-tres-iguais`
  (numérica) "E para ter certeza de três da mesma cor?" → 8 (método 1: o azar tem 2, 2, 2 e só 1 azul);
  `ex-duas-verdes` (numérica) "E para ter certeza de duas verdes?" → 13 (incógnita variada); `ex-uma-de-cada`
  (numérica) "E para ter certeza de uma bola de cada cor?" → 16 (método 3: com 15 podem faltar as azuis).
- **Variação:**
  - `v-luvas` (numérica): uma caixa tem 10 luvas vermelhas, 8 azuis, 6 pretas, 4 brancas e 2 verdes. Quantas tirar para
    ter certeza de duas da mesma cor? → 6 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-dias-da-semana` (numérica): quantas pessoas garantem três nascidas no mesmo dia da semana? → 15 [nao_padrao;
    contraste; um_problema_muitas_variacoes];
  - `v-quatro-vermelhas` (múltipla escolha): uma caixa tem 3 bolas vermelhas e 3 azuis. Quantas tirar para ter certeza de
    4 vermelhas? → "Nenhum número: só há 3 vermelhas" (alternativas 4, 5, 6, 7 e a correta) [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-uma-cor` (numérica): numa gaveta só há 20 meias pretas. Quantas tirar para ter certeza de duas da mesma cor? → 2
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-quantas-cores` (numérica): uma caixa tem bolas de várias cores, muitas de cada. Com 9 bolas você tem certeza de
    duas da mesma cor; com 8, não. Quantas cores há? → 8 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Com C cores e muitas bolas de cada, para ter certeza de K bolas da mesma cor é preciso
    tirar" → "(K − 1) × C + 1" (alternativas "(K − 1) × C", "K × C", "K + C", "K × C + 1" e a correta) [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "pense no azar: o maior grupo sem o que você quer, mais 1" e "K iguais com C cores: (K − 1) × C + 1,
  se toda cor tiver pelo menos K − 1". `sv-dez-cores` (numérica) "Há lápis de 10 cores, muitos de cada. Quantos tirar
  para ter certeza de dois da mesma cor?" → 11.
- **Saída:** `s-meias` (numérica) "Uma gaveta tem 8 meias brancas, 6 cinza e 4 pretas. Quantas tirar para ter certeza de
  um par da mesma cor?" → 4; `s-duas-pretas` (numérica) "Na mesma gaveta, quantas tirar para ter certeza de duas
  pretas?" → 16; `s-tres-iguais` (numérica) "Uma caixa tem 5 bolas vermelhas, 5 azuis e 1 verde. Quantas tirar para ter
  certeza de três da mesma cor?" → 6.
- **Prática:**
  - `p-afirmacao` (base, múltipla escolha): num saquinho há 4 balas de coco, 3 de leite e 2 de café. A Nina tira 6 balas
    sem olhar. Qual afirmação é certa? → "Pelo menos uma é de coco" (alternativas "Pelo menos uma é de leite", "Pelo menos
    uma é de café", "No máximo duas são de coco", "Pelo menos duas são de coco" e a correta);
  - `p-cachorro-e-gato` (variação, numérica): numa turma de 28 alunos, 17 têm cachorro e 15 têm gato. No mínimo, quantos
    alunos têm cachorro e gato? → 4;
  - `p-tres-sabores` (extensão, numérica): um saco tem 8 balas de morango, 8 de uva, 8 de limão e 8 de menta. Quantas
    tirar, sem olhar, para ter certeza de 2 balas de um sabor, 2 de outro e 2 de um terceiro? → 19.
- **Erros previstos:** `e-sem-o-mais-um` (conceito: para no azar e esquece o 1 a mais: 4 em vez de 5); `e-melhor-caso`
  (estratégia: pensa na sorte, no menor número com que o pedido **pode** acontecer: 2 em vez de 5);
  `e-ignora-o-limite` (execução: usa (K − 1) × C + 1 sem ver que uma cor tem poucas bolas: 2 × 4 + 1 = 9 em vez de 8);
  `e-esquece-uma-cor` (execução: monta o azar sem uma das cores: 8 + 2 = 10 em vez de 16, sem as 6 cinza).
- **Referências** (lidas pelo planejador; a 1ª é a evidência do tópico no mapa):
  - `ref-obmep-2015-n1-q12` (OBMEP, Nível 1, 2015, fase 1, Q12; "Só a estrutura: tiram-se algumas bolas de uma caixa com
    quantidades conhecidas por cor; decidir qual afirmação sobre as bolas tiradas é certa, olhando quantas não são de
    cada cor") → `p-afirmacao`. Na questão, 6 bolas de 3 cores e 4 tiradas; na aula, 9 balas e 6 tiradas.
  - `ref-obmep-2025-n1-f2-q2` (OBMEP, Nível 1, 2025, fase 2, Q2; "Só a estrutura: dois grupos dentro do mesmo total que,
    somados, passam do total; por isso há quem esteja nos dois, e a sobra mínima é a soma menos o total") →
    `p-cachorro-e-gato`. Na questão, atletas, bicicleta e esteira, com frações do total; na aula, só números inteiros.
  - `ref-obmep-2017-n1-q20` (OBMEP, Nível 1, 2017, fase 1, Q20; "Só a estrutura: retirar bolas sem olhar, com quantidades
    iguais por cor, até ter certeza de um grupo com várias cores em quantidades dadas, no pior caso") → `p-tres-sabores`.
    É a evidência `ev-obmep-2017-f1-q20` do tópico (mesma prova, ano, fase e questão; o teste genérico aceita). Na
    questão, 4 cores de 10 e o grupo 3, 2 e 2 (resposta 23); na aula, 4 sabores de 8 e o grupo 2, 2 e 2.
- **Quadro:** "Problema" (`q-ancora-1` "6 azuis, 5 pretas, 4 brancas: certeza de 2 iguais?", `q-ancora-2` "4 meias",
  `q-duas-azuis` "certeza de 2 azuis: 5 + 4 + 2 = 11", `q-exemplo-2` "12 meses: 12 + 1 = 13 pessoas"); "Três jeitos"
  (`q-pior-caso` "azar: azul, preta, branca; a 4ª faz par: 3 + 1 = 4", `q-gavetas` "3 cores = 3 gavetas; 4 meias → uma
  gaveta com 2", `q-um-a-menos` "com 3 pode sair uma de cada: 3 não garante", `q-cuidado` "certeza = azar; com sorte, 2
  bastam"); "Variações" (`q-var-limite` "4 vermelhas, mas só há 3: impossível", `q-var-uma-cor` "uma cor só: 1 + 1 = 2");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `garante(caixa: &[usize], ok: impl Fn(&[usize]) -> bool) -> Option<usize>` (o menor n tal que **toda**
retirada `r ≤ caixa` com soma n passa em `ok`; as retiradas são `tuplas(&caixa.map(|c| c + 1))`; `None` se nenhum n
serve); `azar(caixa, ok)` = a maior retirada que falha (o segundo caminho: `garante = azar + 1`);
`melhor_caso(cores, ok)` = o menor n com **alguma** retirada de uma caixa sem limite (n por cor) passando em `ok` (a
regra de `e-melhor-caso`). `e-ignora-o-limite` = `garante` na caixa com toda cor elevada a K; `e-esquece-uma-cor` =
`garante` na caixa sem a cor indicada na tabela; `e-sem-o-mais-um` = `azar`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-5-mais-4 / r-9-mais-2 / r-12-mais-1 | num | — | 9 / 11 / 13 | `Conta`; aparecem nas falas | — |
| ex-duas-iguais | num | 7, 5, 3, 1 | 5 | `garante(&[7, 5, 3, 1], max ≥ 2)`; método 4 + 1 | 4 = `azar` (e-sem-o-mais-um); 2 = `melhor_caso` (e-melhor-caso) |
| ex-tres-iguais | num | idem | 8 | `garante(.., max ≥ 3)`; método 2 + 2 + 2 + 1 + 1 | 9 = caixa [7, 5, 3, 3] (e-ignora-o-limite) |
| ex-duas-verdes | num | idem | 13 | `garante(.., verdes ≥ 2)`; método 7 + 3 + 1 + 2 | 12 = `azar` (e-sem-o-mais-um); 2 = `melhor_caso` (e-melhor-caso) |
| ex-uma-de-cada | num | idem | 16 | `garante(.., todas ≥ 1)`; método 7 + 5 + 3 + 1 | 15 = `azar` (e-sem-o-mais-um); 13 = caixa sem as amarelas, [7, 5, 1] (e-esquece-uma-cor); 4 = `melhor_caso` (e-melhor-caso) |
| v-luvas | num | 10, 8, 6, 4, 2 | 6 | `garante(&[10, 8, 6, 4, 2], max ≥ 2)`; método 5 + 1 | 5 (e-sem-o-mais-um); 2 (e-melhor-caso) |
| v-dias-da-semana | num | 7 dias, 3 iguais | 15 | `garante(&[3; 7], max ≥ 3)` (decisão 5); método 2 × 7 + 1 | 14 (e-sem-o-mais-um) |
| v-quatro-vermelhas | ME | 3 vermelhas, 3 azuis | "Nenhum número: só há 3 vermelhas" | `garante(&[3, 3], vermelhas ≥ 4)` é `None` → `confere_gabarito(p, None)` | "4" = `melhor_caso` (e-melhor-caso); "7" = `garante(&[4, 3], ..)` (e-ignora-o-limite); "5", "6" (sem erro) |
| v-uma-cor | num | 20 pretas | 2 | `garante(&[20], max ≥ 2)`; método 1 + 1 | 1 = `azar` (e-sem-o-mais-um) |
| v-quantas-cores | num | 9 sim, 8 não | 8 | os C de 1 a 10 com `garante(&[2; C], max ≥ 2) == 9`: só [8] | 9 = responde as bolas, sem tirar o 1 (e-sem-o-mais-um) |
| v-regra | ME | K, C | "(K − 1) × C + 1" | closures contra `garante(&[K; C], max ≥ K)` para K de 1 a 3 e C de 1 a 4; só a correta acerta todos | "(K − 1) × C" (e-sem-o-mais-um); "K × C", "K + C", "K × C + 1" (sem erro) |
| sv-dez-cores | num | 10 cores | 11 | `garante(&[2; 10], max ≥ 2)` | 10 (e-sem-o-mais-um) |
| s-meias | num | 8, 6, 4 | 4 | `garante(&[8, 6, 4], max ≥ 2)` | 3 (e-sem-o-mais-um); 2 (e-melhor-caso) |
| s-duas-pretas | num | idem | 16 | `garante(.., pretas ≥ 2)`; método 8 + 6 + 2 | 15 (e-sem-o-mais-um); 10 = caixa sem as cinza, [8, 4] (e-esquece-uma-cor) |
| s-tres-iguais | num | 5, 5, 1 | 6 | `garante(&[5, 5, 1], max ≥ 3)`; método 2 + 2 + 1 + 1 | 7 = caixa [5, 5, 3] (e-ignora-o-limite) |
| p-afirmacao | ME | 4, 3, 2; tira 6 | "Pelo menos uma é de coco" | cada alternativa é um predicado sobre as retiradas de soma 6 de [4, 3, 2]; só a correta vale em todas (`confere_formulas`) | "Pelo menos uma é de leite" (e-melhor-caso); "Pelo menos uma é de café", "No máximo duas são de coco", "Pelo menos duas são de coco" (sem erro) |
| p-cachorro-e-gato | num | 28; 17 e 15 | 4 | os k de 0 a 15 que cabem (17 + 15 − k ≤ 28): o menor; método 17 + 15 − 28 | 0 = sem olhar o total (e-melhor-caso) |
| p-tres-sabores | num | 8, 8, 8, 8; grupo 2, 2, 2 | 19 | `garante(&[8; 4], ao menos 3 sabores com 2)`; método 8 + 8 + 1 + 1 + 1 | 18 (e-sem-o-mais-um); 6 = 2 + 2 + 2 (e-melhor-caso) |

Erros: 4 previstos e **26** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 26)`).
Contas da exposição conferidas: "3 + 1 = 4" (= `garante(&[6, 5, 4], max ≥ 2)`, e o `azar` 3 é a retirada [1, 1, 1]),
"5 + 4 = 9", "5 + 4 + 2 = 11" (= `garante(.., azuis ≥ 2)`), "12 + 1 = 13" (= `garante(&[2; 12], max ≥ 2)`, decisão 5) e,
no quadro, "1 + 1 = 2". `questoes_reais`: `garante(&[10; 4], grupo 3, 2, 2)` dá 23 (OBMEP 2017 Q20) e, na caixa
[3, 2, 1] com 4 tiradas, só "pelo menos uma vermelha" vale sempre (OBMEP 2015 Q12), sem citar nada disso na aula.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBMEP 2022 F1 Q6; OBMEP 2025 F2 Q2 | `onde` das fontes `obmep-2022-f1` e `obmep-2025-f2` em `curriculo/mapa-curricular.json` (Drive) |
| OBMEP 2014 F1 Q17; 2015 F1 Q12; 2017 F1 Q20 | páginas `https://www.obmep.org.br/provas-2014.htm`, `provas-2015.htm` e `provas-2017.htm`, 1º link da 1ª fase (Nível 1); ids do Drive: 2014 `1SK-1rqx7M6MZ6wWSROJZtYSpqyFUlogV`, 2015 `188rcPvCr4oKQOY4PSnBP5AUeT5ZU6myY`, 2017 `1FLmHogjZxSMKA9HrQBHgPh7mUVGaeMVb` (`curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`) |
| OBM 2024 Q5; OBM 2026 Q3 | `onde` das fontes `obm-2024` e `obm-2026` |
| Canguru 2023 Q12 (figura: ler como imagem, página 3); Canguru 2024 Q3 (figura: página 1) | `/mnt/c/Olimpic/provas/Prova+Nível+E+2023.pdf` e `/mnt/c/Olimpic/provas/ProvaE_PT.pdf` |

## Paralelismo
Antes de tudo, **sequencial e sozinha**, a feature `aulas-infra-contagem` do passo 0 (mexe em `tests/comum/` e na pasta
do bloco 7, que nenhum bloco paralelo pode tocar). Depois do merge dela, este bloco roda **em paralelo com o bloco 9**
(`aulas-estrategias`), cada um no seu worktree:

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-contagem-2` / `feat/aulas-contagem-2` | `aulas/casos-e-conjuntos.json`, `aulas/torneios-e-pontos.json`, `aulas/casa-dos-pombos.json`, `curriculo/mapa-curricular.json` (só os objetos `contagem-por-casos-e-conjuntos`, `torneios-e-pontuacao` e `casa-dos-pombos`), `crates/olimpic-core/tests/aulas_contagem_2/main.rs`, `.../casos_e_conjuntos.rs`, `.../torneios_e_pontos.rs`, `.../casa_dos_pombos.rs` |
| `../Olimpic-wt/aulas-estrategias` / `feat/aulas-estrategias` | `aulas/jogos-de-estrategia.json`, `aulas/maior-e-menor-possivel.json`, `curriculo/mapa-curricular.json` (só os objetos `jogos-e-estrategias` e `maximos-e-minimos`), `crates/olimpic-core/tests/aulas_estrategias/main.rs`, `.../jogos_de_estrategia.rs`, `.../maior_e_menor_possivel.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha `"aulas_previstas"`
de três objetos (e acrescenta 3 ou 4 linhas abaixo de cada); o bloco 9, a de dois. Entre a última linha que este bloco
toca (no objeto `casa-dos-pombos`) e a primeira do bloco 9 (no objeto `jogos-e-estrategias`) ficam intactas as
`evidencias` de `casa-dos-pombos` e o objeto `logica-e-deducao` inteiro (mais de 20 linhas). O planejador simulou as
duas edições num clone e `git merge-tree --write-tree` saiu 0, sem conflito, com o JSON válido. Ninguém reformata o
arquivo.

Dentro do bloco, os passos 1 a 3 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-contagem-1 (já mergeados) → **feat/aulas-infra-contagem** (passo 0, sozinha) →
**feat/aulas-contagem-2** → feat/aulas-estrategias

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: `grep -rnE "fn (tuplas|combinacoes)\b" crates/olimpic-core/tests/` → só `comum/aulas.rs`;
      `grep -rnE "fn (tuplas|combinacoes|permutacoes)\b" crates/olimpic-core/tests/aulas_contagem_2/` → nada.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 28 linhas `ok:` (as 25 do `main` depois do bloco 7 e
      as 3 do bloco), as 3 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_contagem_2` → 18 testes passam (6 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 28 aulas (inclui
      `referencias_de_toda_aula_reais_e_da_amostra`: `casa-dos-pombos` passa pela evidência OBMEP 2017 F1 Q20).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos percorrem as 28 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 8. Contagem II (\`aulas-contagem-2\`) | 3 | 3 | \`casos-e-conjuntos\`, \`torneios-e-pontos\`, \`casa-dos-pombos\` |`
      e `| **Total** | 50 | 28 | |`.
- [ ] `git diff --stat main...feat/aulas-contagem-2` → só os 8 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-contagem-2 -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `contagem-por-casos-e-conjuntos` (4), `torneios-e-pontuacao` (4) e `casa-dos-pombos` (3); `evidencias` intacta.
- [ ] Depois do merge deste bloco, no repositório principal: `git merge-tree --write-tree main feat/aulas-estrategias`
      → saída 0. Depois dos dois merges, `validar-aula -- aulas` no `main` → 30 linhas `ok:` e `--progresso` →
      `| **Total** | 50 | 30 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 3 tabelas de contas; abre as 9 questões citadas (Canguru 2023 Q12 e
      2024 Q3 são figuras: ler como imagem) e confirma a estrutura das `observacao`; compara `p-quadriculado` com a
      Canguru 2024 Q3, `p-gincanas` com a OBMEP 2022 Q6 e `p-tres-sabores` com a OBMEP 2017 Q20 (contexto e números
      trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `tuplas` duplicada com o bloco 7, ou `combinacoes` duplicada com o bloco 9 | alta sem o passo 0 | Passo 0: feature sozinha antes dos dois worktrees; o aceite tem o `grep` |
| Enumerar torneios de 6 ou 8 times estoura tempo ou memória | média | Decisão 4: enumeração só até 5 times; 6 e 8 pela regra provada e por torneios de exemplo |
| Caixa grande demais em `garante` (meses) | baixa | Decisão 5: capacidade K por cor; o maior caso tem 531.441 retiradas |
| "Certeza" lida como "chance" pelo aluno | média | Erro `e-melhor-caso` com reação; `q-cuidado` no quadro; enunciados sempre com "ter certeza" |
| `v-regra` com letras lidas como palavras | baixa | Só consoantes (T, F, V, D, N, K, C), separadas por espaço; o teste genérico acusa vogal e letra colada |
| Enunciado parecido demais com a questão real | baixa | Contexto e números trocados (Canguru 2023 Q12: casas e rodovias, 7, 5, 8 → escolas, rio e avenida, 9, 6, 10; Canguru 2024 Q3: 4 por 7 → 5 por 8; OBMEP 2022 Q6: 3 provas de 20 → gincanas de 15; OBMEP 2014 Q17: 6 seleções com vitórias e pontos → 4 times só com pontos; OBM 2026 Q3: 2026 times → 5; OBM 2024 Q5: 6 times → 5; OBMEP 2015 Q12: bolas 3, 2, 1 → balas 4, 3, 2; OBMEP 2025 F2 Q2: frações → inteiros; OBMEP 2017 Q20: bolas 10 e grupo 3, 2, 2 → balas 8 e grupo 2, 2, 2); o crítico compara |
| Conflito no JSON do mapa com o bloco 9 | baixa | Objetos distantes; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("a quarta meia", "o primeiro time"). `fala-fluida` D7 (letra solta) e D8 (`-x²`) são contornadas: as
letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente nem sinal de menos antes de letra.

## Ajuste do orquestrador (antes da execução)

- Já estão em `comum::aulas` (não recriar no bloco): `tuplas`, `combinacoes`, `permutacoes`, `divisores`, `fatoracao`,
  `mdc`, `mmc`, `so_um`, `juntar`, `lista`, `unidos`, `virgulas`, `algarismos`, `soma_dos_algarismos`,
  `falas_da_revisao`, `confere_pecas_da_revisao` e `confere_explicacao`. Se o plano manda criar alguma delas no passo 0
  ou no `main.rs` do bloco, pular e importar de `comum::aulas`. Não alterar `tests/comum/`.
- Quadro 4,4,2,2 em todas as aulas.
- Seguir todas as "Lições dos críticos" de `docs/planos/aulas-lotes.md`, em especial: contexto **e** disposição
  originais (nada de questão oficial com outros números), reação contra cada pergunta ligada, gabarito diferente dos
  dados, mudanças em relação ao plano listadas no commit.
