# Plano: aulas-padroes-e-equacoes

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 4** "Padrões e equações" (`aulas-padroes-e-equacoes`):
tópicos `padroes-e-sequencias` (1 aula), `equacoes-e-balancas` (2 aulas) e `de-tras-para-frente` (1 aula). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-logica.md` e `docs/planos/aulas-problemas-tipo-1.md`. **Depende de:**
`feat/aulas-numeros`, `feat/aulas-logica` e `feat/aulas-problemas-tipo-1` mergeados no `main` (auxiliares
`crates/olimpic-core/tests/comum/aulas.rs`, inclusive `permutacoes`; teste genérico `tests/aulas_do_curso.rs`; testes
de tela de todas as aulas; `doc-mapa-curricular --progresso`). **Roda em paralelo com** `aulas-divisibilidade`
(bloco 5), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `padroes-e-sequencias`: achar a regra de uma sequência e pular para um termo distante;
- `balancas-e-comparacao`: tirar o que é igual dos dois lados e comparar diferenças;
- `somas-e-sistemas`: somar todas as equações e tirar o par que falta;
- `de-tras-para-frente`: desfazer cada passo, do último para o primeiro, com a operação contrária.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- Ciclos e restos, como "que dia da semana" ou "qual cor na posição 2026". Isso é `divisao-e-restos`, do bloco 6. Aqui
  as sequências **crescem** (somam sempre o mesmo número). O bloco que se repete entra só em `v-pulos`, sem resto.
- Letras como incógnita no estilo de álgebra ("x"). As incógnitas são objetos (maçã, bola, caixa) ou números escondidos.
  Letras só aparecem nas perguntas `v-regra`, como em `aulas-logica` e `aulas-problemas-tipo-1`.
- Figuras desenhadas no quadro. As figuras de palitos e de bolinhas são descritas em palavras e pelas primeiras contagens.
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de um glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas, gabaritos, distratores, erros, cobertura, quadro, falas, variação e contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `inteiro`, `razao`, `numero_do_texto`, `com_milhar`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula |
| Permutações | `comum::aulas::permutacoes` (bloco 1, com o teste `permutacoes_enumera_todas_sem_repetir`) | `p-ultrapassagens` (as 120 ordens dos cinco corredores) |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `crates/olimpic-core/tests/aulas_padroes_e_equacoes/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um módulo por aula |
| Alternativas que são contas ou regras (closures) | `aulas-problemas-tipo-1` (`ex-conta-das-meninas`, `v-regra`) | Os `v-regra` das 4 aulas e `ex-conta`: cada alternativa vira uma closure, testada contra a força bruta numa faixa |
| Moeda e milhar na voz | `voz::texto_falado` | Preços como `R$ 11,00`; `1.800 gramas` lido por extenso |
| Referências e amostra | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive (`onde` em `curriculo/mapa-curricular.json`); Canguru em `/mnt/c/Olimpic/provas/` | 12 referências, todas lidas pelo planejador; ao menos uma por aula está na amostra do tópico |

## Decisões
1. **Ids iguais aos dos tópicos quando o tópico tem 1 aula** (`padroes-e-sequencias`, `de-tras-para-frente`), como
   `galinhas-e-coelhos` e `plantio-de-arvores`. As duas aulas de `equacoes-e-balancas` têm ids próprios
   (`balancas-e-comparacao`, `somas-e-sistemas`).
2. **Figuras de palitos contadas por segmentos.** No teste de `padroes-e-sequencias`, a fila de quadrados e o
   quadriculado são conjuntos de segmentos unitários (`BTreeSet<((i32, i32), (i32, i32))>`). A cruz de bolinhas é um
   conjunto de pontos `(x, y)`. Filas de triângulos, casinhas e hexágonos usam `lados × n − (n − 1)` (cada figura nova
   divide 1 palito com a anterior). Assim a regra "3 × n + 1" é conferida contra uma contagem, e não contra ela mesma.
3. **Operações como dados.** No teste de `de-tras-para-frente`, cada história é uma lista `&[(Op, i64)]`, com
   `enum Op { Soma, Tira, Vezes, Divide }`. Ela tem `aplica` (indo para a frente, com `Numero`), `desfaz` (do último
   passo para o primeiro, com a operação contrária) e as duas regras de erro: `desfaz_na_ordem_de_frente` e
   `repete_as_operacoes`. A força bruta busca o número de partida de 0 a 500 com `aplica`, e o resultado tem de bater
   com `desfaz`.
4. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 997 (`v-ultimo-antes-de-mil`). Os
   decimais aparecem só como valores de erro (`25,5`, `30,4`, `38,5`).

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-padroes-e-equacoes`).** No `main`, depois dos merges
   dos blocos 1 a 3: `grep -n "pub fn permutacoes" crates/olimpic-core/tests/comum/aulas.rs` deve achar a função. Se
   não achar, o bloco não começa e o orquestrador decide (não criar cópia local). Se o passo 0 de
   `docs/planos/aulas-divisibilidade.md` pedir a feature `aulas-infra-algarismos`, ela é mergeada **antes** de criar os
   dois worktrees (4 e 5).
   — arquivos: nenhum neste bloco — teste: o `grep`.

1. **Aula `padroes-e-sequencias`** (seção "Aula 1"). Escrever `aulas/padroes-e-sequencias.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `padroes-e-sequencias`, trocar `"aulas_previstas": 1` por
   `"aulas_previstas": 1,` seguido de `"aulas": [`, `"padroes-e-sequencias"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_padroes_e_equacoes/main.rs`
   (`#[path = "../comum/mod.rs"] mod comum;` e `mod padroes_e_sequencias;`) e
   `crates/olimpic-core/tests/aulas_padroes_e_equacoes/padroes_e_sequencias.rs`, com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/padroes-e-sequencias.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_padroes_e_equacoes/main.rs`,
   `crates/olimpic-core/tests/aulas_padroes_e_equacoes/padroes_e_sequencias.rs`
   — teste: `cargo test -p olimpic-core --test aulas_padroes_e_equacoes padroes_e_sequencias`. Se o gabarito de
   `ex-triangulos-15` virar 33 (diferença vezes 15, mais o primeiro termo), a contagem de palitos dá 31 e o teste falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `balancas-e-comparacao`** (seção "Aula 2"). Escrever `aulas/balancas-e-comparacao.json`. No objeto
   `equacoes-e-balancas`, a mesma troca, com `"aulas": [ "balancas-e-comparacao" ]` (um id por linha). Acrescentar
   `mod balancas_e_comparacao;` ao `main.rs` e criar `.../aulas_padroes_e_equacoes/balancas_e_comparacao.rs` com os
   mesmos 5 testes.
   — arquivos: `aulas/balancas-e-comparacao.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../balancas_e_comparacao.rs`
   — teste: `cargo test -p olimpic-core --test aulas_padroes_e_equacoes balancas_e_comparacao`. Se a correta de
   `ex-tirar-bolas` for trocada por "3 bolas = 300 gramas", a equação dela dá 100 e não 80, e `gabaritos_recalculados`
   falha.

3. **Aula `somas-e-sistemas`** (seção "Aula 3"). Escrever `aulas/somas-e-sistemas.json`. No objeto
   `equacoes-e-balancas`, a lista vira `"balancas-e-comparacao"`, `"somas-e-sistemas"` (nessa ordem, um por linha).
   Acrescentar `mod somas_e_sistemas;` e criar `.../somas_e_sistemas.rs` com os 5 testes.
   — arquivos: `aulas/somas-e-sistemas.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../somas_e_sistemas.rs`
   — teste: `cargo test -p olimpic-core --test aulas_padroes_e_equacoes somas_e_sistemas`. Se o gabarito de `ex-bia`
   for 11 (tirar do total o par que tem a Bia), a busca dá Bia 7 e o teste falha.

4. **Aula `de-tras-para-frente`** (seção "Aula 4"). Escrever `aulas/de-tras-para-frente.json`. No objeto
   `de-tras-para-frente`, a troca com `"aulas": [ "de-tras-para-frente" ]`. Acrescentar `mod de_tras_para_frente;` e
   criar `.../de_tras_para_frente.rs` com os 5 testes.
   — arquivos: `aulas/de-tras-para-frente.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../de_tras_para_frente.rs`
   — teste: `cargo test -p olimpic-core --test aulas_padroes_e_equacoes de_tras_para_frente`. Se o gabarito de
   `ex-numero` for 38,5 (desfazer na ordem de frente), `aplica(21)` dá 25 e o de 38,5 não dá, e o teste falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-padroes-e-equacoes`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre
   as 13 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Unidades por extenso ("gramas", "quilos",
"palitos"); preços com `R$`. Ordinais por extenso ou como "posição 40" (sem `º` nem `ª`). Nomes de pessoas, e não
letras. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `padroes-e-sequencias`: "Padrões: achar a regra e pular para longe"
- **topico:** "Padrões e sequências".
- **plano:** central: numa sequência que cresce sempre o mesmo tanto, o termo da posição n é o primeiro mais (n − 1)
  vezes a diferença; nas figuras, separe a peça que aparece uma vez só das peças que se repetem. Difícil: somar a
  diferença n vezes em vez de n − 1; esquecer a peça inicial; achar que dobrar a figura dobra os palitos. Chave: montar a
  tabela das 3 primeiras figuras, ver quanto cresce e conferir a regra na figura 1 e na 2. Pré-requisito: tabuada;
  somar e multiplicar números até 100; ler uma tabela.
- **Revisão:** `r-19-vezes-3` 19 × 3 = 57; `r-4-mais-57` 4 + 57 = 61; `r-90-por-3` 90 ÷ 3 = 30.
- **Âncora:** com palitos, a Lia monta uma fila de quadrados lado a lado. 1 quadrado usa 4 palitos, 2 quadrados usam 7
  e 3 quadrados usam 10. Quantos palitos são precisos para 20 quadrados?
- **Exposição (no problema-âncora):** (1) **Tabela e diferença:** 4, 7, 10: cada quadrado novo põe 3 palitos. Do
  quadrado 1 ao 20 são 19 passos: 4 + 19 × 3 = 61. (2) **Separar a peça inicial:** 1 palito em pé no começo e 3
  palitos por quadrado: 1 + 3 × 20 = 61. (3) **Contar por direção:** deitados, 2 × 20 = 40; em pé, 21 (um a mais que os
  quadrados); 40 + 21 = 61. **Cuidado:** 10 quadrados usam 31 palitos, e 2 × 31 = 62 não é a resposta de 20 (dobrar a
  figura não dobra os palitos). **Incógnita variada (caminho inverso):** com 91 palitos, quantos quadrados?
  (91 − 1) ÷ 3 = 30. **Segundo exemplo (só números):** na sequência 7, 12, 17, 22, …, o termo da posição 40 é
  7 + 39 × 5 = 202.
- **Exploração (problema novo: fila de triângulos de palitos; 1 triângulo usa 3 palitos, 2 usam 5, 3 usam 7):**
  `ex-diferenca` (numérica) "A cada triângulo novo, quantos palitos a mais?" → 2 (método 1);
  `ex-triangulos-15` (numérica) "Quantos palitos para 15 triângulos?" → 31 (método 2); `ex-conta` (múltipla escolha)
  "Qual conta dá os palitos de n triângulos?" → "2 × n + 1"; `ex-inversa` (numérica) "Com 51 palitos, quantos
  triângulos?" → 25 (incógnita variada).
- **Variação:**
  - `v-casinhas` (numérica): fila de casinhas de palitos (quadrado com telhado); 1 casinha usa 6 palitos, 2 usam 11,
    3 usam 16. Quantos palitos para 10 casinhas? → 51 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-pulos` (numérica): um sapo começa no 0 da reta e pula sempre 3 casas, depois 1 casa, depois 1 casa, e repete.
    Com quantos pulos ele chega ao 25? → 15 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-50-palitos` (múltipla escolha): na fila de quadrados da âncora, quantos quadrados se formam com exatamente 50
    palitos, sem sobrar nenhum? → "Nenhum: 50 − 1 = 49 não é múltiplo de 3" [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-ultimo-antes-de-mil` (numérica): na sequência 7, 12, 17, 22, …, qual é o maior termo menor que 1000? → 997
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-posicao-do-152` (numérica): na mesma sequência, em que posição aparece o 152? → 30 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Uma sequência começa em P e cresce D a cada termo. O termo da posição n é" →
    "P + (n − 1) × D" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "termo = primeiro + (posição − 1) × diferença" e "confira a regra nas primeiras figuras; dobrar
  a figura não dobra os palitos". `sv-posicao-10` (numérica) "Na sequência 4, 11, 18, 25, …, qual é o termo da posição
  10?" → 67.
- **Saída:** `s-hexagonos` (numérica) "Uma fila de hexágonos de palitos, lado a lado: 1 hexágono usa 6 palitos, 2 usam
  11. Quantos palitos para 14 hexágonos?" → 71; `s-posicao-25` (numérica) "Na sequência 9, 13, 17, …, qual é o termo
  da posição 25?" → 105; `s-com-76` (numérica) "Na fila de quadrados da âncora, quantos quadrados se formam com 76
  palitos?" → 25.
- **Prática:**
  - `p-cruz` (base, numérica): figuras de bolinhas em forma de cruz: uma bolinha no meio e quatro braços iguais. A
    figura 1 tem braços de 1 bolinha (5 bolinhas), a figura 2 tem braços de 2 (9 bolinhas), a figura 3 tem braços de 3
    (13 bolinhas). Quantas bolinhas tem a figura 18? → 73;
  - `p-grade` (variação, numérica): com palitos, monta-se uma grade quadrada de quadradinhos: a de 1 × 1 usa 4
    palitos, a de 2 × 2 usa 12. Quantos palitos usa a grade de 7 × 7? → 112;
  - `p-impares-menos-pares` (extensão, numérica): "Qual é a soma dos ímpares de 1 a 301 menos a soma dos pares de 2 a
    300?" → 151.
- **Erros previstos:** `e-n-em-vez-de-n-menos-1` (execução: soma a diferença n vezes, e não n − 1: 4 + 20 × 3 = 64);
  `e-esquece-o-inicio` (conceito: usa só a diferença vezes n e esquece a peça que aparece uma vez, ou o número que
  sobra sem par: 3 × 20 = 60); `e-figuras-separadas` (estratégia: conta cada figura como se estivesse sozinha, sem os
  palitos em comum: 4 × 20 = 80); `e-proporcional` (conceito: acha que dobrar a figura dobra os palitos: 2 × 31 = 62);
  `e-inverso-sem-tirar` (estratégia: no caminho inverso, divide sem tirar a peça inicial: 51 ÷ 2 = 25,5).
- **Referências** (todas na amostra de `padroes-e-sequencias`; lidas pelo planejador):
  - `ref-obmep-2019-n1-q15` (OBMEP, Nível 1, 2019, fase 1, Q15; "Só a estrutura: figuras de bolinhas em forma de letra
    que crescem a mesma quantidade a cada figura; contar as bolinhas de uma figura distante pela regra") → `p-cruz`.
    Na questão, as figuras são em Y e crescem 3 por figura (figura 15 = 47); a aula usa uma cruz que cresce 4.
  - `ref-obmep-2022-n1-q2` (OBMEP, Nível 1, 2022, fase 1, Q2; "Só a estrutura: quadriculados n × n feitos de palitos;
    contar os palitos de um quadriculado maior pelas linhas deitadas e pelas em pé") → `p-grade`. Na questão, 5 × 5;
    na aula, 7 × 7.
  - `ref-obmep-2019-n1-q14` (OBMEP, Nível 1, 2019, fase 1, Q14; "Só a estrutura: diferença entre a soma dos ímpares e
    a dos pares de 1 até um número ímpar; agrupar vizinhos que diferem 1 e não esquecer o número que sobra") →
    `p-impares-menos-pares`. Na questão, até 2019; na aula, até 301.
- **Quadro:** "Problema" (`q-ancora-1` "quadrados de palitos: 1 → 4, 2 → 7, 3 → 10", `q-ancora-2` "20 quadrados: 61
  palitos", `q-inversa` "91 palitos: (91 − 1) ÷ 3 = 30 quadrados", `q-exemplo-2` "7, 12, 17, …: posição 40 → 7 + 39 × 5
  = 202"); "Três jeitos" (`q-tabela` "+3 a cada quadrado: 4 + 19 × 3 = 61", `q-separar` "1 palito + 3 por quadrado:
  1 + 3 × 20 = 61", `q-direcoes` "deitados 2 × 20 = 40; em pé 21; 40 + 21 = 61"); "Variações" (`q-var-pulos` "pulos 3,
  1, 1: cada bloco avança 5 → 25 em 15 pulos", `q-var-50` "50 − 1 = 49: não é múltiplo de 3"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula: `quadrados(n)` e `grade(n)` (conjuntos de segmentos), `fila(lados, n) = lados × n − (n − 1)`,
`cruz(n)` (conjunto de pontos), `termo(p, d, n)` e a busca `posicao(p, d, valor) -> Option<i64>`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-19-vezes-3 / r-4-mais-57 / r-90-por-3 | num | 19, 3, 4, 91 | 57 / 61 / 30 | conta; o teste confere que 57, 61 e 30 aparecem nas falas da exposição | — |
| ex-diferenca | num | fila de triângulos | 2 | `fila(3, 2) − fila(3, 1)` | 3 = palitos de um triângulo sozinho (e-figuras-separadas) |
| ex-triangulos-15 | num | 15 triângulos | 31 | `fila(3, 15)`; e 1 + 2 × 15 | 30 = 2 × 15 (e-esquece-o-inicio); 45 = 3 × 15 (e-figuras-separadas); 33 = 3 + 15 × 2 (e-n-em-vez-de-n-menos-1) |
| ex-conta | ME | n triângulos | "2 × n + 1" | closures para n de 1 a 30 contra `fila(3, n)`; só a correta acerta todas | "3 × n" (e-figuras-separadas); "2 × n" (e-esquece-o-inicio); "3 + 2 × n" (e-n-em-vez-de-n-menos-1); "n + 2" (sem erro) |
| ex-inversa | num | 51 palitos | 25 | busca n em 1..=100 com `fila(3, n) == 51`: único | 17 = 51 ÷ 3 (e-figuras-separadas); 25,5 = 51 ÷ 2 (e-inverso-sem-tirar) |
| v-casinhas | num | 10 casinhas | 51 | `fila(6, 10)` | 60 = 6 × 10 (e-figuras-separadas); 56 = 6 + 10 × 5 (e-n-em-vez-de-n-menos-1); 50 = 5 × 10 (e-esquece-o-inicio); 52 = 2 × `fila(6, 5)` (e-proporcional) |
| v-pulos | num | pulos 3, 1, 1; alvo 25 | 15 | simula os pulos a partir de 0 até a posição 25 e conta (passa por 25 exatamente) | 5 = blocos, e não pulos (sem erro) |
| v-50-palitos | ME | 50 palitos | "Nenhum: 50 − 1 = 49 não é múltiplo de 3" | nenhum n em 1..=100 tem `quadrados(n).len() == 50` (`confere_gabarito(p, None)`); e cada alternativa numérica k dá `quadrados(k).len() ≠ 50` | "17" ≈ 50 ÷ 3 (e-inverso-sem-tirar); "12" ≈ 50 ÷ 4 (e-figuras-separadas); "16", "49" (sem erro) |
| v-ultimo-antes-de-mil | num | 7, 12, 17, … | 997 | maior `termo(7, 5, n)` < 1000 para n até 300 | 995 = maior múltiplo de 5 abaixo de 1000 (e-esquece-o-inicio) |
| v-posicao-do-152 | num | 7, 12, 17, …; 152 | 30 | `posicao(7, 5, 152)` | 29 = (152 − 7) ÷ 5 (e-n-em-vez-de-n-menos-1); 30,4 = 152 ÷ 5 (e-inverso-sem-tirar) |
| v-regra | ME | P, D, n | "P + (n − 1) × D" | closures para P e D de 1 a 10 e n de 1 a 20 contra a sequência gerada somando D; cada errada falha em algum caso | "P + n × D" (e-n-em-vez-de-n-menos-1); "n × D" (e-esquece-o-inicio); "n × P" (e-figuras-separadas); "P × D × n" (sem erro) |
| sv-posicao-10 | num | 4, 11, 18, … | 67 | `termo(4, 7, 10)` e soma repetida | 74 = 4 + 10 × 7 (e-n-em-vez-de-n-menos-1); 70 = 10 × 7 (e-esquece-o-inicio) |
| s-hexagonos | num | 14 hexágonos | 71 | `fila(6, 14)` | 84 = 6 × 14 (e-figuras-separadas); 70 = 5 × 14 (e-esquece-o-inicio); 76 = 6 + 14 × 5 (e-n-em-vez-de-n-menos-1); 72 = 2 × `fila(6, 7)` (e-proporcional) |
| s-posicao-25 | num | 9, 13, 17, … | 105 | `termo(9, 4, 25)` | 109 = 9 + 25 × 4 (e-n-em-vez-de-n-menos-1); 100 = 25 × 4 (e-esquece-o-inicio) |
| s-com-76 | num | 76 palitos | 25 | busca n com `quadrados(n).len() == 76` | 19 = 76 ÷ 4 (e-figuras-separadas) |
| p-cruz | num | braços de 18 | 73 | `cruz(18).len()`; o teste também confere 5, 9 e 13 para as figuras 1 a 3 | 90 = 5 × 18 (e-figuras-separadas); 72 = 4 × 18 (e-esquece-o-inicio); 77 = 5 + 18 × 4 (e-n-em-vez-de-n-menos-1) |
| p-grade | num | 7 × 7 | 112 | `grade(7).len()`; o teste confere 4 e 12 para 1 × 1 e 2 × 2, e 60 para 5 × 5 (o caso da questão real, sem citá-lo na aula) | 196 = 4 × 49 (e-figuras-separadas) |
| p-impares-menos-pares | num | 1 a 301 | 151 | soma direta dos ímpares menos a dos pares | 150 = só os 150 pares de vizinhos, sem o 301 que sobra (e-esquece-o-inicio) |

Contas da exposição conferidas (montadas com `format!` dos dados e procuradas nas falas e no quadro):
"4 + 19 × 3 = 61", "1 + 3 × 20 = 61", "2 × 20 = 40", "40 + 21 = 61", "2 × 31 = 62" (com `quadrados(10).len() == 31`),
"(91 − 1) ÷ 3 = 30", "7 + 39 × 5 = 202" e a lista "4, 7, 10" (`quadrados(1..=3)`).

### Aula 2 — `balancas-e-comparacao`: "Balanças: tirar o que é igual dos dois lados"
- **topico:** "Equações e balanças: tirar o igual e comparar".
- **plano:** central: numa balança em equilíbrio, tirar a mesma coisa dos dois lados mantém o equilíbrio; o que
  sobra diz que a diferença de objetos pesa a diferença de gramas. Difícil: tirar dos **dois** lados (e não de um só);
  dividir pela diferença de objetos, e não pelo número de objetos de um lado; trocar um objeto pelo equivalente antes de
  contar. Chave: comparar os dois lados ("este lado tem 2 maçãs a mais; o outro tem 400 gramas a mais") e conferir
  pondo o valor de volta nos dois lados. Pré-requisito: somar, subtrair, multiplicar e dividir até 1000; dobro e
  triplo.
- **Revisão:** `r-400-por-2` 400 ÷ 2 = 200; `r-3-vezes-200-mais-100` 3 × 200 + 100 = 700; `r-500-menos-100` 500 − 100
  = 400.
- **Âncora:** numa balança equilibrada, de um lado há 3 maçãs e um peso de 100 gramas; do outro, 1 maçã e um peso de
  500 gramas. As maçãs pesam o mesmo. Quanto pesa uma maçã?
- **Exposição (no problema-âncora):** (1) **Tirar o igual dos dois lados:** tirando 1 maçã de cada lado, 2 maçãs e
  100 gramas equilibram 500 gramas; tirando 100 gramas de cada lado, 2 maçãs pesam 500 − 100 = 400 gramas; uma maçã,
  400 ÷ 2 = 200. (2) **Testar e ajustar:** com 100 gramas por maçã, 400 contra 600; com 150, 550 contra 650; com 200,
  700 contra 700. Cada 50 gramas a mais na maçã fecha 100 gramas da diferença. (3) **Comparar diferenças:** a
  esquerda tem 2 maçãs a mais; a direita tem 400 gramas a mais; então 2 maçãs pesam 400 gramas. Conferir: 3 × 200 + 100 =
  700 e 200 + 500 = 700. **Incógnita variada (a outra quantidade):** se do lado direito houvesse 2 maçãs, qual peso
  ficaria no lugar dos 500 gramas? 3 × 200 + 100 − 2 × 200 = 300 gramas. **Segundo exemplo (sem balança):** uma caneta e
  2 cadernos custam R$ 29,00; uma caneta e 3 cadernos, R$ 40,00. A parte igual é a caneta e 2 cadernos: o caderno
  custa 40 − 29 = 11 reais, e a caneta, 29 − 2 × 11 = 7 reais.
- **Exploração (problema novo: 5 bolas e 60 gramas equilibram 2 bolas e 300 gramas):** `ex-tirar-bolas` (múltipla
  escolha) "Tirando 2 bolas de cada lado, o que fica?" → "3 bolas e 60 gramas = 300 gramas" (método 1); `ex-testar`
  (numérica) "Se cada bola pesasse 50 gramas, quantos gramas o lado das 2 bolas teria a mais?" → 90 (método 2);
  `ex-peso-da-bola` (numérica) → 80 (método 3, ou qualquer um); `ex-outro-lado` (numérica) "Cada bola pesa 80 gramas.
  Se do lado direito houvesse 1 bola, quantos gramas pôr no lugar dos 300 para equilibrar?" → 380 (incógnita variada).
- **Variação:**
  - `v-potes` (numérica): 6 potes iguais equilibram 2 potes e 480 gramas. Quanto pesa um pote? → 120 [padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-troca` (numérica): numa balança, 1 abacaxi equilibra 4 laranjas iguais; noutra, 1 abacaxi e 2 laranjas pesam
    900 gramas. Quanto pesa uma laranja? → 150 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-sem-solucao` (múltipla escolha): 3 bolas e 100 gramas equilibram 3 bolas e 200 gramas. Quanto pesa uma bola? →
    "Nenhum: tirando as 3 bolas, sobra 100 = 200, o que é impossível" [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-quantas-cabem` (numérica): de um lado, 300 gramas; do outro, bolas de 80 gramas. Qual é o maior número de bolas
    que dá para pôr sem esse lado descer? → 3 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-qual-peso` (numérica): cada bola pesa 70 gramas. De um lado há 5 bolas; do outro, 2 bolas e um peso. Quanto
    deve pesar o peso para equilibrar? → 210 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "De um lado, M bolas e um peso P; do outro, N bolas e um peso Q, com M maior que N.
    Uma bola pesa" → "(Q − P) ÷ (M − N)" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "tire o que é igual dos dois lados: a balança continua equilibrada" e "diferença de objetos =
  diferença de gramas; confira nos dois lados". `sv-copos` (numérica) "7 copos e 40 gramas equilibram 3 copos e 200
  gramas. Quanto pesa um copo?" → 40.
- **Saída:** `s-bolinhas` (numérica) "8 bolinhas e 30 gramas equilibram 3 bolinhas e 130 gramas. Quanto pesa uma
  bolinha?" → 20; `s-regua` (numérica) "Uma régua e 2 lápis custam R$ 11,00; uma régua e 5 lápis, R$ 20,00. Quantos
  reais custa a régua?" → 5; `s-melao` (numérica) "Um melão pesa o mesmo que 4 maçãs. 2 melões e 1 maçã pesam 1.800
  gramas. Quanto pesa uma maçã?" → 200.
- **Prática:**
  - `p-fichas` (base, numérica): duas fichas viradas têm o mesmo número. 25 + 10 + ficha + ficha + 3 = 58. Que número
    está nas fichas? → 10;
  - `p-kits` (variação, numérica): o kit 1 tem caderno, lápis e borracha e custa R$ 25,00. O kit 2 tem caderno, lápis,
    borracha, cola e tesoura e custa R$ 40,00. O kit 3 tem cola, tesoura e régua e custa R$ 22,00. Quantos reais custa a
    régua? → 7;
  - `p-morangos` (extensão, múltipla escolha): cinco amigos colheram morangos. O Davi colheu 4 a mais que o Gil. O Rui
    colheu 6 a menos que o Davi. O Téo colheu 2 a mais que o Rui e 5 a menos que o Caio. Quais dois colheram a mesma
    quantidade? → "O Téo e o Gil".
- **Erros previstos:** `e-tira-de-um-lado-so` (execução: tira bolas ou gramas de um lado só: 3 bolas = 300 gramas);
  `e-soma-em-vez-de-tirar` (conceito: para "passar" um peso para o outro lado, soma em vez de tirar: 300 + 60 = 360);
  `e-divide-por-um-lado` (estratégia: divide pelo número de objetos de um lado, e não pela diferença: 240 ÷ 5 = 48);
  `e-esquece-a-troca` (leitura: na segunda balança, não troca o objeto pelo equivalente: conta 3 frutas iguais e faz
  900 ÷ 3 = 300); `e-responde-o-outro` (leitura: dá o valor do objeto que não foi pedido: o caderno no lugar da caneta).
- **Referências** (todas na amostra de `equacoes-e-balancas`; lidas pelo planejador):
  - `ref-canguru-2023-e-q2` (Canguru de Matemática Brasil, Nível E, 2023, Q2; "Só a estrutura: uma soma com duas
    parcelas escondidas iguais e o total conhecido; tirar as parcelas conhecidas e dividir por 2") → `p-fichas`. Na
    questão as parcelas são 20, 10, 10 e 1 e o total é 51; na aula, 25, 10 e 3, com total 58.
  - `ref-obmep-2025-n1-q3` (OBMEP, Nível 1, 2025, fase 1, Q3; "Só a estrutura: três totais de grupos de itens, em que um
    grupo é a junção de outros dois; tirando a parte comum, sobra o valor de um item") → `p-kits`. Na questão os grupos
    são letras de palavras; na aula, itens de kits escolares (sem letras na voz).
  - `ref-canguru-2022-e-q22` (Canguru de Matemática Brasil, Nível E, 2022, Q22; "Só a estrutura: cinco pessoas ligadas
    por 'a mais' e 'a menos' em cadeia; escrever todas em relação a uma delas e achar as duas iguais") → `p-morangos`.
    Na questão as diferenças são 2, 3, 1 e 3; na aula, 4, 6, 2 e 5.
- **Quadro:** "Problema" (`q-ancora-1` "3 maçãs + 100 gramas = 1 maçã + 500 gramas", `q-ancora-2` "uma maçã: 200
  gramas", `q-outro-lado` "2 maçãs à direita: 3 × 200 + 100 − 2 × 200 = 300 gramas", `q-exemplo-2` "caneta + 3 cadernos
  − (caneta + 2 cadernos): 40 − 29 = 11; caneta 7"); "Três jeitos" (`q-tirar` "tira 1 maçã e 100 gramas de cada lado: 2
  maçãs = 400 gramas", `q-testar` "100: 400 e 600; 150: 550 e 650; 200: 700 e 700", `q-diferenca` "2 maçãs a mais = 400
  gramas a mais → 400 ÷ 2 = 200"); "Variações" (`q-var-troca` "abacaxi = 4 laranjas → 6 laranjas = 900 gramas",
  `q-var-impossivel` "3 bolas + 100 = 3 bolas + 200: impossível"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `struct Balanca { esq: (i64, i64), dir: (i64, i64) }` (objetos e gramas de cada lado) com
`solucoes(&self, 0..=2000) -> Vec<i64>` (busca do peso que equilibra). As alternativas de `ex-tirar-bolas` são
`Balanca`s, e o texto de cada uma é gerado dela e conferido na alternativa.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-400-por-2 / r-3-vezes-200-mais-100 / r-500-menos-100 | num | âncora | 200 / 700 / 400 | conta; os três números aparecem nas falas da exposição | — |
| ex-tirar-bolas | ME | 5b + 60 = 2b + 300 | "3 bolas e 60 gramas = 300 gramas" | cada alternativa é uma `Balanca`; só a correta tem as mesmas soluções da original ([80]) | "3 bolas = 300 gramas" → [100] e "5 bolas e 60 gramas = 300 gramas" → [48] (e-tira-de-um-lado-so); "3 bolas e 60 gramas = 360 gramas" → [100] (e-soma-em-vez-de-tirar); "7 bolas e 60 gramas = 300 gramas" → [] (sem erro) |
| ex-testar | num | bola de 50 | 90 | (2 × 50 + 300) − (5 × 50 + 60) | — |
| ex-peso-da-bola | num | idem | 80 | `solucoes` = [80] | 48 = 240 ÷ 5 (e-divide-por-um-lado); 100 = 300 ÷ 3 (e-tira-de-um-lado-so); 120 = 360 ÷ 3 (e-soma-em-vez-de-tirar) |
| ex-outro-lado | num | bola 80; 1 bola à direita | 380 | busca g com 5 × 80 + 60 = 80 + g | 460 = sem a bola da direita (e-tira-de-um-lado-so); 540 = 460 + 80 (e-soma-em-vez-de-tirar) |
| v-potes | num | 6p = 2p + 480 | 120 | `solucoes` | 80 = 480 ÷ 6 (e-divide-por-um-lado); 60 = 480 ÷ 8 (e-soma-em-vez-de-tirar) |
| v-troca | num | abacaxi = 4 laranjas; abacaxi + 2 laranjas = 900 | 150 | busca (a, l) com a = 4l e a + 2l = 900: único | 300 = 900 ÷ 3 (e-esquece-a-troca); 600 = o abacaxi (e-responde-o-outro) |
| v-sem-solucao | ME | 3b + 100 = 3b + 200 | "Nenhum: …" | `solucoes` vazia (`confere_gabarito(p, None)`) | "100", "50", "33", "0" (sem erro) |
| v-quantas-cabem | num | 300 gramas; bolas de 80 | 3 | maior k com 80 × k ≤ 300 | 4 ≈ 300 ÷ 80 arredondado (sem erro) |
| v-qual-peso | num | 5 bolas = 2 bolas + peso; bola 70 | 210 | busca g com 5 × 70 = 2 × 70 + g | 350 = 5 × 70 (e-tira-de-um-lado-so); 490 = 7 × 70 (e-soma-em-vez-de-tirar) |
| v-regra | ME | M, P, N, Q | "(Q − P) ÷ (M − N)" | closures para M de 2 a 8, N < M, P e Q de 0 a 300, quando a divisão é exata, contra `solucoes`; cada errada falha em algum caso | "Q ÷ M" (e-tira-de-um-lado-so); "(Q − P) ÷ M" (e-divide-por-um-lado); "(Q + P) ÷ (M − N)" e "(Q − P) ÷ (M + N)" (e-soma-em-vez-de-tirar) |
| sv-copos | num | 7c + 40 = 3c + 200 | 40 | `solucoes` | 60 = 240 ÷ 4 (e-soma-em-vez-de-tirar) |
| s-bolinhas | num | 8b + 30 = 3b + 130 | 20 | `solucoes` | 32 = 160 ÷ 5 (e-soma-em-vez-de-tirar); 26 = 130 ÷ 5 (e-tira-de-um-lado-so) |
| s-regua | num | r + 2l = 11; r + 5l = 20 | 5 | busca (r, l): único (5, 3) | 3 = o lápis (e-responde-o-outro) |
| s-melao | num | melão = 4 maçãs; 2 melões + 1 maçã = 1800 | 200 | busca: único (800, 200) | 800 = o melão (e-responde-o-outro); 600 = 1800 ÷ 3 (e-esquece-a-troca) |
| p-fichas | num | 25 + 10 + 2f + 3 = 58 | 10 | busca f | 20 = sem dividir por 2 (sem erro) |
| p-kits | num | kits 25, 40, 22 | 7 | busca (k, y, z) de 0 a 60, com k = caderno + lápis + borracha, y = cola + tesoura e z = régua, tal que k = 25, k + y = 40 e y + z = 22: único (25, 15, 7) | 15 = cola + tesoura (e-responde-o-outro) |
| p-morangos | ME | Gil = g; Davi = g + 4; Rui = Davi − 6; Téo = Rui + 2; Caio = Téo + 5 | "O Téo e o Gil" | para g de 6 a 30, os pares iguais são só (Téo, Gil); o texto de cada alternativa é um par | "O Davi e o Caio", "O Rui e o Gil", "O Téo e o Davi", "O Caio e o Gil" (sem erro) |

Contas da exposição conferidas: "500 − 100 = 400", "400 ÷ 2 = 200", "3 × 200 + 100 = 700", "200 + 500 = 700", "550",
"650" (teste com 150), "3 × 200 + 100 − 2 × 200 = 300", "40 − 29 = 11", "29 − 2 × 11 = 7".

### Aula 3 — `somas-e-sistemas`: "Somas aos pares: juntar tudo e tirar o que falta"
- **topico:** "Equações e balanças: somas aos pares e sistemas pequenos".
- **plano:** central: quando se conhecem as somas de dois em dois, some todas: cada objeto entra o mesmo número de vezes,
  e dividindo acha-se o total; cada objeto é o total menos a soma em que ele não entra. Difícil: lembrar de dividir (cada
  um entrou duas vezes); tirar do total o par **sem** o objeto pedido; não achar que os dois do par pesam o mesmo.
  Chave: comparar duas somas que têm um objeto em comum (a diferença é a diferença dos outros dois) e conferir nas três
  somas. Pré-requisito: somar três números até 100; dividir por 2 e por 3; soma e diferença (bloco 3).
- **Revisão:** `r-13-17-16` 13 + 17 + 16 = 46; `r-46-por-2` 46 ÷ 2 = 23; `r-23-menos-17` 23 − 17 = 6.
- **Âncora:** três caixas, uma azul, uma verde e uma roxa, são pesadas duas a duas. Azul e verde: 13 quilos. Verde e
  roxa: 17 quilos. Azul e roxa: 16 quilos. Quanto pesa cada caixa?
- **Exposição (no problema-âncora):** (1) **Somar tudo:** 13 + 17 + 16 = 46; cada caixa entrou duas vezes, então as
  três juntas pesam 46 ÷ 2 = 23. A azul é o total menos o par sem ela: 23 − 17 = 6; a verde, 23 − 16 = 7; a roxa,
  23 − 13 = 10. (2) **Comparar duas pesagens:** verde e roxa menos azul e verde: 17 − 13 = 4, então a roxa pesa 4 a mais
  que a azul. Com azul e roxa = 16, é soma e diferença: (16 − 4) ÷ 2 = 6. (3) **Testar e ajustar:** com a azul em 5, a
  verde é 8 e a roxa 9, e azul e roxa dão 14 (faltam 2); cada 1 quilo a mais na azul dá 2 a mais nessa soma, então a
  azul é 6. Conferir: 6 + 7 = 13, 7 + 10 = 17, 6 + 10 = 16. **Incógnita variada (o total):** a pergunta "quanto pesam
  as três juntas" sai antes de cada uma: 23. **Segundo exemplo (figuras que valem números):** estrela + estrela + lua =
  22 e lua + lua + estrela = 26. Somando as linhas, 3 estrelas e 3 luas = 48, então estrela + lua = 48 ÷ 3 = 16; a
  estrela vale 22 − 16 = 6 e a lua, 10.
- **Exploração (problema novo: a Bia e o Caio têm juntos 21 figurinhas; o Caio e o Davi, 25; a Bia e o Davi, 18):**
  `ex-total` (numérica) "Quantas figurinhas os três têm juntos?" → 32 (método 1); `ex-diferenca` (numérica) "Quantas
  figurinhas o Davi tem a mais que a Bia?" → 4 (método 2); `ex-bia` (numérica) "Quantas tem a Bia?" → 7;
  `ex-testar` (múltipla escolha) "Se a Bia tivesse 5, o que daria errado?" → "A Bia e o Davi somariam 14, e não 18"
  (método 3).
- **Variação:**
  - `v-sacolas` (numérica): três sacolas pesadas duas a duas dão 9, 12 e 15 quilos. Quanto pesa a mais pesada? → 9
    [padrao; separacao; um_problema_muitas_variacoes];
  - `v-sol-e-nuvem` (numérica): sol + sol + nuvem = 19; nuvem + nuvem + sol = 23. Quanto vale a nuvem? → 9 [nao_padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-so-duas-pesagens` (múltipla escolha): só com azul + verde = 13 e verde + roxa = 17, quanto pesa a azul? → "Não dá
    para saber: faltam informações" [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-tres-iguais` (numérica): as três pesagens dão 14, 14 e 14 quilos. Quanto pesa cada caixa? → 7 [caso_limite;
    contraste; um_problema_muitas_variacoes];
  - `v-de-volta` (numérica): as caixas pesam 4, 9 e 11 quilos. Pesando duas a duas, quanto dá a soma das três pesagens?
    → 48 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "As pesagens duas a duas dão S, T e V, e S é a única sem a caixa azul. A azul pesa" →
    "(S + T + V) ÷ 2 − S" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "some todas as pesagens: cada caixa entra duas vezes; divida por 2" e "uma caixa = total menos a
  soma em que ela não entra". `sv-mais-leve` (numérica) "Três pacotes pesados dois a dois dão 10, 14 e 16 quilos. Quanto
  pesa o mais leve?" → 4.
- **Saída:** `s-tres-precos` (numérica) "Um suco e um pão custam R$ 9,00; um pão e um bolo, R$ 11,00; um suco e um bolo,
  R$ 12,00. Quantos reais custa o bolo?" → 7; `s-lua-e-sol` (numérica) "lua + lua + sol = 17; sol + sol + lua = 22.
  Quanto vale o sol?" → 9; `s-quatro-caixas` (numérica) "Quatro caixas são pesadas três a três: 15, 16, 18 e 20 quilos.
  Quanto pesam as quatro juntas?" → 23.
- **Prática:**
  - `p-brinquedos` (base, numérica): três brinquedos pesados dois a dois dão 350, 270 e 300 gramas. Quanto pesam os
    três juntos? → 460;
  - `p-tabuleiro` (variação, numérica): num quadriculado 3 × 3, figuras iguais escondem números iguais. Linha 1:
    círculo, quadrado, quadrado, soma 25. Linha 2: círculo, quadrado, estrela, soma 21. Linha 3: quadrado, círculo,
    círculo, soma 17. Qual número está escondido na estrela? → 7;
  - `p-cruz-de-somas` (extensão, numérica): numa cruz de 5 casas, a do meio tem 350. Nas outras quatro escrevem-se
    números de modo que a soma das quatro de fora, a soma da coluna do meio (3 casas) e a soma da linha do meio (3 casas)
    são iguais. Quanto é a soma das quatro de fora? → 700.
- **Erros previstos:** `e-esquece-de-dividir` (conceito: soma as pesagens e não divide pelo número de vezes que cada
  caixa entrou: 46 em vez de 23; ou divide por 2 quando cada caixa entrou 3 vezes); `e-tira-o-par-errado` (execução: tira do total o par que **tem** a caixa pedida: 23 − 13
  = 10 para a azul); `e-divide-o-par-ao-meio` (conceito: acha que as duas caixas de um par pesam o mesmo: 13 ÷ 2 = 6,5);
  `e-responde-o-total` (leitura: dá o total quando a pergunta era uma caixa, ou o contrário).
- **Referências** (todas na amostra de `equacoes-e-balancas`; lidas pelo planejador):
  - `ref-canguru-2024-e-q18` (Canguru de Matemática Brasil, Nível E, 2024, Q18; "Só a estrutura: três objetos pesados
    dois a dois; somar as três pesagens e dividir por 2 dá o peso dos três juntos") → `p-brinquedos`. Na questão, 200,
    100 e 240 gramas (total 270); na aula, 350, 270 e 300 (total 460).
  - `ref-canguru-2022-e-q24` (Canguru de Matemática Brasil, Nível E, 2022, Q24; "Só a estrutura: quadriculado 3 × 3 em
    que cores iguais escondem números iguais e a soma de cada linha é dada; somar duas linhas para achar a soma de dois
    valores e depois o valor pedido") → `p-tabuleiro`. Na questão as somas são 34, 32 e 26 (resposta 12); na aula, 25,
    21 e 17 (resposta 7).
  - `ref-obmep-2022-n1-q18` (OBMEP, Nível 1, 2022, fase 1, Q18; "Só a estrutura: um número no centro e quatro em volta;
    a soma dos quatro de fora é igual à da linha e à da coluna que passam pelo centro; a soma pedida é o dobro do
    centro") → `p-cruz-de-somas`. Na questão o centro é 2020; na aula, 350.
- **Quadro:** "Problema" (`q-ancora-1` "azul + verde = 13; verde + roxa = 17; azul + roxa = 16", `q-ancora-2` "azul 6,
  verde 7, roxa 10", `q-exemplo-2` "3 estrelas + 3 luas = 48 → estrela + lua = 16 → estrela 6, lua 10"); "Três jeitos"
  (`q-somar` "13 + 17 + 16 = 46; 46 ÷ 2 = 23", `q-tirar-o-par` "azul 23 − 17 = 6; verde 23 − 16 = 7; roxa 23 − 13 = 10",
  `q-comparar` "17 − 13 = 4; (16 − 4) ÷ 2 = 6", `q-testar` "azul 5 → verde 8 → roxa 9 → 14: faltam 2"); "Variações"
  (`q-var-duas` "só duas pesagens: muitas respostas", `q-var-iguais` "14, 14, 14 → cada uma 7"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula: `trios(s1, s2, s3) -> Vec<(i64, i64, i64)>` (busca (a, b, c) de 0 a 500 com a + b = s1, b + c = s2,
a + c = s3) e a busca genérica das figuras (`p-tabuleiro`, `v-sol-e-nuvem`, `s-lua-e-sol`) com valores de 0 a 50.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-13-17-16 / r-46-por-2 / r-23-menos-17 | num | âncora | 46 / 23 / 6 | conta; aparecem nas falas da exposição | — |
| ex-total | num | 21, 25, 18 | 32 | `trios(21, 25, 18)` = [(7, 14, 11)]; soma | 64 = 21 + 25 + 18 (e-esquece-de-dividir) |
| ex-diferenca | num | idem | 4 | Davi − Bia no trio; e 25 − 21 | — |
| ex-bia | num | idem | 7 | o trio | 11 = 32 − 21 (e-tira-o-par-errado); 10,5 = 21 ÷ 2 (e-divide-o-par-ao-meio); 32 (e-responde-o-total) |
| ex-testar | ME | Bia = 5 | "A Bia e o Davi somariam 14, e não 18" | com Bia 5: Caio = 21 − 5, Davi = 25 − Caio; só a soma Bia + Davi muda (14); cada alternativa é (par, valor) e só a correta bate | "Nada: daria certo" (sem erro); "O Caio e o Davi somariam 21, e não 25", "A Bia e o Caio somariam 19, e não 21", "A Bia e o Davi somariam 18" (sem erro) |
| v-sacolas | num | 9, 12, 15 | 9 | `trios(9, 12, 15)` = [(6, 3, 9)]; máximo | 15 = a maior pesagem (e-responde-o-total); 3 = 18 − 15 (e-tira-o-par-errado); 7,5 = 15 ÷ 2 (e-divide-o-par-ao-meio) |
| v-sol-e-nuvem | num | 2s + n = 19; 2n + s = 23 | 9 | busca: único (5, 9) | 5 = o sol (sem erro); 14 = sol + nuvem (e-responde-o-total) |
| v-so-duas-pesagens | ME | a + v = 13; v + r = 17 | "Não dá para saber: faltam informações" | soluções com pesos de 1 a 20: a azul tem 12 valores (1 a 12); nenhuma alternativa numérica é a única | "6" = a resposta da âncora (sem erro); "4" = 17 − 13 (sem erro); "15" = (13 + 17) ÷ 2 (sem erro); "Nenhum: as pesagens se contradizem" (sem erro) |
| v-tres-iguais | num | 14, 14, 14 | 7 | `trios(14, 14, 14)` = [(7, 7, 7)] | 21 = o total (e-responde-o-total); 42 (e-esquece-de-dividir) |
| v-de-volta | num | 4, 9, 11 | 48 | (4 + 9) + (9 + 11) + (4 + 11) | 24 = 4 + 9 + 11 (e-responde-o-total) |
| v-regra | ME | S, T, V | "(S + T + V) ÷ 2 − S" | para todo trio (a, v, r) de 1 a 20, closures com S = v + r, T = a + v, V = a + r; só a correta dá a sempre | "S + T + V − S" (e-esquece-de-dividir); "(S + T + V) ÷ 2 − T" (e-tira-o-par-errado); "S ÷ 2" (e-divide-o-par-ao-meio); "(S + T + V) ÷ 2" (e-responde-o-total) |
| sv-mais-leve | num | 10, 14, 16 | 4 | `trios(10, 16, 14)` = [(4, 6, 10)]; mínimo | 5 = 10 ÷ 2 (e-divide-o-par-ao-meio); 10 = 20 − 10 (e-tira-o-par-errado); 20 (e-responde-o-total) |
| s-tres-precos | num | 9, 11, 12 | 7 | busca (suco, pão, bolo): único (5, 4, 7) | 16 = o total (e-responde-o-total); 5 = 16 − 11 (e-tira-o-par-errado); 6 = 12 ÷ 2 (e-divide-o-par-ao-meio) |
| s-lua-e-sol | num | 2l + s = 17; 2s + l = 22 | 9 | busca: único (4, 9) | 13 = lua + sol (e-responde-o-total) |
| s-quatro-caixas | num | 15, 16, 18, 20 | 23 | busca (a, b, c, d) de 0 a 30 com as quatro somas de três: único (8, 7, 5, 3); total | 69 = a soma das pesagens (e-esquece-de-dividir); 34,5 = 69 ÷ 2 (e-esquece-de-dividir) |
| p-brinquedos | num | 350, 270, 300 | 460 | `trios(350, 270, 300)`; soma | 920 (e-esquece-de-dividir) |
| p-tabuleiro | num | c + 2q = 25; c + q + e = 21; q + 2c = 17 | 7 | busca (c, q, e) de 0 a 30: único (3, 11, 7); o teste também confere a questão real (34, 32, 26 → 12) sem citá-la na aula | 14 = c + q (e-responde-o-total) |
| p-cruz-de-somas | num | centro 350 | 700 | para a, b, c de 0 a 400 e d = 350 − c, todas as cruzes que cumprem as igualdades têm soma 700 | 350 = o centro (e-responde-o-total) |

Contas da exposição conferidas: "13 + 17 + 16 = 46", "46 ÷ 2 = 23", "23 − 17 = 6", "23 − 16 = 7", "23 − 13 = 10",
"17 − 13 = 4", "(16 − 4) ÷ 2 = 6", "6 + 7 = 13", "7 + 10 = 17", "6 + 10 = 16", "22 + 26 = 48", "48 ÷ 3 = 16", "22 − 16 = 6".

### Aula 4 — `de-tras-para-frente`: "De trás para frente: desfazer do último passo ao primeiro"
- **topico:** "De trás para frente".
- **plano:** central: quando se conhece o fim de uma história de contas, desfaça os passos do último para o primeiro,
  cada um com a operação contrária (somar desfaz-se tirando; multiplicar, dividindo). Difícil: começar pelo último passo,
  e não pelo primeiro; usar a operação contrária, e não a mesma; não pular passo. Chave: escrever a cadeia com setas e,
  embaixo, a cadeia de volta; no fim, conferir indo para a frente. Pré-requisito: as quatro operações; dobro e metade;
  operação inversa.
- **Revisão:** `r-18-mais-9` 18 + 9 = 27; `r-27-vezes-2` 27 × 2 = 54; `r-48-por-4` 48 ÷ 4 = 12.
- **Âncora:** a Bia pensou num número, multiplicou por 4, somou 6, dividiu por 2 e tirou 9. Deu 18. Em que número ela
  pensou?
- **Exposição (no problema-âncora):** (1) **Desfazer de trás para frente:** o último passo foi tirar 9, então soma 9:
  18 + 9 = 27; antes ela dividiu por 2, então multiplica: 27 × 2 = 54; antes somou 6, então tira: 54 − 6 = 48; antes
  multiplicou por 4, então divide: 48 ÷ 4 = 12. Conferir indo para a frente: 12 × 4 = 48, 48 + 6 = 54, 54 ÷ 2 = 27,
  27 − 9 = 18. (2) **Testar e ajustar:** com 10, 10 × 4 + 6 = 46, 46 ÷ 2 = 23, 23 − 9 = 14 (faltam 4); cada 1 a mais no
  número dá 2 a mais no fim, então 10 + 2 = 12. **Incógnita variada (indo para a frente):** se ela pensasse no 20:
  20 × 4 + 6 = 86, 86 ÷ 2 = 43, 43 − 9 = 34. **Segundo exemplo (dinheiro):** o Caio gastou metade do dinheiro num livro e
  depois R$ 5,00 num lanche. Sobraram R$ 15,00. De trás para frente: 15 + 5 = 20, 20 × 2 = 40. Desfazendo na ordem
  errada (15 × 2 + 5 = 35) dá outro número.
- **Exploração (problema novo: o Téo pensou num número, dividiu por 3, somou 8, multiplicou por 2 e tirou 5. Deu 25):**
  `ex-primeiro-passo` (múltipla escolha) "Qual é o primeiro passo para desfazer?" → "Somar 5 ao 25" (método 1);
  `ex-numero` (numérica) "Em que número o Téo pensou?" → 21; `ex-testar` (numérica) "Teste o 30: que resultado sai?" →
  31 (método 2); `ex-antes-de-dobrar` (numérica) "Que número o Téo tinha logo antes de multiplicar por 2?" → 15
  (incógnita variada).
- **Variação:**
  - `v-outra-conta` (numérica): pensou num número, somou 4, multiplicou por 5 e tirou 10. Deu 65. Em que número pensou?
    → 11 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-metade-e-mais` (numérica): a Lia gastou metade do dinheiro e mais R$ 2,00 num presente. Depois gastou metade do
    que sobrou e mais R$ 2,00 num lanche. Ficou com R$ 3,00. Quantos reais ela tinha? → 24 [nao_padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-nao-da` (múltipla escolha): pensou num número inteiro, multiplicou por 4 e somou 3. Deu 50. Em que número
    pensou? → "Nenhum: 50 − 3 = 47 não se divide por 4" [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-volta-igual` (numérica): pensou num número, somou 6, dividiu por 2 e tirou 3. Para que número pensado o
    resultado é o próprio número? → 0 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-por-quanto` (numérica): a Bia pensou no 7, multiplicou por um número, somou 5 e deu 40. Por quanto ela
    multiplicou? → 5 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Para desfazer 'multiplicar por K e depois somar M', faça" → "Tire M e depois divida
    por K" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "desfaça do último passo para o primeiro" e "use a operação contrária: somar desfaz-se tirando;
  multiplicar, dividindo; no fim, confira indo para a frente". `sv-tirou-e-triplicou` (numérica) "Pensou num número,
  tirou 4 e multiplicou por 3. Deu 30. Em que número pensou?" → 14.
- **Saída:** `s-pensou` (numérica) "Pensou num número, dividiu por 2, somou 9 e multiplicou por 3. Deu 60. Em que número
  pensou?" → 22; `s-gastou` (numérica) "Gastou R$ 8,00 e depois metade do que sobrou. Ficou com R$ 12,00. Quantos reais
  tinha?" → 32; `s-primeira-operacao` (múltipla escolha) "Alguém somou 3, dividiu por 5 e tirou 2. Para achar o número
  do começo, a primeira operação é" → "Somar 2".
- **Prática:**
  - `p-precos` (base, numérica): numa loja, o preço de sábado foi R$ 6,00 maior que o de sexta. O de domingo foi R$ 4,00
    menor que o de sexta. No sábado custou R$ 31,00. Quantos reais custou no domingo? → 21;
  - `p-botoes` (variação, numérica): uma máquina tem dois botões. O botão Dobra multiplica o número por 2. O botão
    Corta apaga o algarismo das unidades (num número de um algarismo, não faz nada). Apertando Dobra, Corta, Dobra e
    Corta, nessa ordem, apareceu 12. Quantos números de partida dão esse resultado? → 25;
  - `p-ultrapassagens` (extensão, múltipla escolha): cinco corredores numa pista. Houve três ultrapassagens, nesta ordem:
    o último passou os dois da frente dele; depois, o segundo passou o primeiro; por fim, o último passou o da frente.
    No fim, a ordem era Gil, Caio, Davi, Nina e Hugo, do primeiro ao último. Quem era o último no começo? → "O Davi".
- **Erros previstos:** `e-ordem-de-frente` (estratégia: desfaz os passos na mesma ordem em que foram feitos, começando
  pelo primeiro); `e-mesma-operacao` (conceito: repete a operação em vez de usar a contrária: tira 9 em vez de somar);
  `e-esquece-um-passo` (execução: pula um passo ao voltar, ou para um passo antes: 7 em vez de 21);
  `e-referencia-errada` (leitura: em "a mais que" e "a menos que", usa como base o dia ou a pessoa errada: 31 − 4 = 27).
- **Referências:**
  - `ref-obmep-2025-n1-q10` (OBMEP, Nível 1, 2025, fase 1, Q10; "Só a estrutura: dois valores dados em relação a um
    terceiro, com 'a mais' e 'a menos'; conhecido um deles, voltar ao valor de referência e depois ir ao pedido") →
    `p-precos`. Da amostra de `operacoes-e-calculo-esperto`. Na questão, temperaturas de três dias (25, 4 e 6); na aula,
    preços (31, 6 e 4).
  - `ref-obmep-2022-n1-q20` (OBMEP, Nível 1, 2022, fase 1, Q20; "Só a estrutura: uma calculadora com uma tecla que
    multiplica e outra que apaga o algarismo das unidades; dada a sequência de teclas e o resultado, contar os números de
    partida desfazendo de trás para frente, com várias possibilidades em cada passo") → `p-botoes`. **Na amostra de
    `de-tras-para-frente`** (é a única questão do tópico). Na questão a tecla triplica e o resultado é 78 (13 números);
    na aula, dobra e o resultado é 12 (25 números).
  - `ref-canguru-2022-e-q9` (Canguru de Matemática Brasil, Nível E, 2022, Q9; "Só a estrutura: carros numa fila e
    três ultrapassagens descritas em sequência; na aula o caminho é o inverso: dada a ordem final, desfazer as
    ultrapassagens da última para a primeira") → `p-ultrapassagens`. Da amostra de `logica-e-deducao`.
- **Quadro:** "Problema" (`q-ancora-1` "número → × 4 → + 6 → ÷ 2 → − 9 → 18", `q-ancora-2` "pensou no 12", `q-frente`
  "com 20: 20 × 4 + 6 = 86; 86 ÷ 2 = 43; 43 − 9 = 34", `q-exemplo-2` "metade e R$ 5,00; sobrou R$ 15,00 → (15 + 5) × 2 =
  40"); "Dois jeitos" (`q-desfazer` "18 + 9 = 27; 27 × 2 = 54; 54 − 6 = 48; 48 ÷ 4 = 12", `q-conferir` "12 × 4 = 48; 48
  + 6 = 54; 54 ÷ 2 = 27; 27 − 9 = 18", `q-testar` "10 dá 14; 1 a mais no número dá 2 a mais no fim → 12"); "Variações"
  (`q-var-metade` "R$ 3,00 → (3 + 2) × 2 = 10 → (10 + 2) × 2 = 24", `q-var-nao-da` "50 − 3 = 47 não se divide por 4");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 3): `Op`, `aplica`, `desfaz`, `desfaz_na_ordem_de_frente`, `repete_as_operacoes` e
`partidas(ops, fim, 0..=500)`. `p-botoes` usa `dobra` e `corta` e busca de 1 a 20.000. `p-ultrapassagens` usa
`permutacoes` (comum) e a função `passa(ordem, posicao, quantos)`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-18-mais-9 / r-27-vezes-2 / r-48-por-4 | num | âncora | 27 / 54 / 12 | conta; aparecem nas falas da exposição | — |
| ex-primeiro-passo | ME | ÷ 3, + 8, × 2, − 5; fim 25 | "Somar 5 ao 25" | cada alternativa é um par (`Op`, valor); a correta é a contrária do último passo | "Multiplicar 25 por 3" (e-ordem-de-frente); "Tirar 5 de 25" (e-mesma-operacao); "Dividir 25 por 2", "Somar 8 ao 25" (sem erro) |
| ex-numero | num | idem | 21 | `partidas` = [21] e `desfaz` = 21 | 38,5 = `desfaz_na_ordem_de_frente` (e-ordem-de-frente); 7 = desfaz sem o último passo de volta (e-esquece-um-passo) |
| ex-testar | num | partida 30 | 31 | `aplica(30)` | — |
| ex-antes-de-dobrar | num | idem | 15 | `aplica` dos dois primeiros passos em 21 | 30 = um passo depois (e-esquece-um-passo) |
| v-outra-conta | num | + 4, × 5, − 10; fim 65 | 11 | `partidas` = [11] | 15 = (65 + 10) ÷ 5 (e-esquece-um-passo); 279 = `repete_as_operacoes` (e-mesma-operacao) |
| v-metade-e-mais | num | dois gastos de metade e mais 2; fim 3 | 24 | busca de 0 a 500 com a história simulada: único | 18 = em cada passo multiplica antes de somar: (3 × 2 + 2) × 2 + 2 (e-ordem-de-frente) |
| v-nao-da | ME | × 4, + 3; fim 50 | "Nenhum: 50 − 3 = 47 não se divide por 4" | `partidas` inteiras vazia (`confere_gabarito(p, None)`) | "47" (e-esquece-um-passo); "12", "13", "11" (sem erro) |
| v-volta-igual | num | + 6, ÷ 2, − 3 | 0 | busca x de −50 a 50 com `aplica(x) == x`: único | 6 (sem erro) |
| v-por-quanto | num | 7 × k + 5 = 40 | 5 | busca k de 0 a 50 | 35 = 40 − 5, sem dividir (e-esquece-um-passo) |
| v-regra | ME | K, M | "Tire M e depois divida por K" | closures para K de 1 a 9, M de 0 a 20 e x de 0 a 50: só a correta devolve x a partir de K × x + M | "Divida por K e depois tire M" (e-ordem-de-frente); "Some M e depois multiplique por K" (e-mesma-operacao); "Tire M e depois multiplique por K", "Divida por M e depois tire K" (sem erro) |
| sv-tirou-e-triplicou | num | − 4, × 3; fim 30 | 14 | `partidas` = [14] | 10 = 30 ÷ 3, sem somar o 4 (e-esquece-um-passo) |
| s-pensou | num | ÷ 2, + 9, × 3; fim 60 | 22 | `partidas` = [22] | 37 = `desfaz_na_ordem_de_frente` (e-ordem-de-frente); 11 = sem o último passo de volta (e-esquece-um-passo) |
| s-gastou | num | − 8, metade; fim 12 | 32 | busca | 40 = (12 + 8) × 2 (e-ordem-de-frente) |
| s-primeira-operacao | ME | + 3, ÷ 5, − 2 | "Somar 2" | a contrária do último passo | "Tirar 3" (e-ordem-de-frente); "Tirar 2" (e-mesma-operacao); "Multiplicar por 5", "Dividir por 5" (sem erro) |
| p-precos | num | sábado = sexta + 6; domingo = sexta − 4; sábado 31 | 21 | busca sexta de 0 a 100: 25; domingo = 21 | 27 = 31 − 4, com o sábado como base (e-referencia-errada) |
| p-botoes | num | Dobra, Corta, Dobra, Corta; fim 12 | 25 | conta n de 1 a 20.000 com o resultado 12 (são 300 a 324); o teste também confere a questão real (triplica, fim 78 → 13) sem citá-la na aula | 1 = só um caminho de volta (sem erro) |
| p-ultrapassagens | ME | as três ultrapassagens; fim Gil, Caio, Davi, Nina, Hugo | "O Davi" | das 120 `permutacoes` dos cinco, só a ordem Caio, Gil, Hugo, Nina, Davi chega ao fim; o último dela é o Davi | "O Hugo" = o último quando se desfaz na ordem de frente (e-ordem-de-frente); "A Nina", "O Caio", "O Gil" (sem erro) |

Contas da exposição conferidas: "18 + 9 = 27", "27 × 2 = 54", "54 − 6 = 48", "48 ÷ 4 = 12", "12 × 4 = 48", "48 + 6 = 54",
"54 ÷ 2 = 27", "27 − 9 = 18", "10 × 4 + 6 = 46", "46 ÷ 2 = 23", "23 − 9 = 14", "20 × 4 + 6 = 86", "86 ÷ 2 = 43",
"43 − 9 = 34", "15 + 5 = 20", "20 × 2 = 40", "15 × 2 + 5 = 35".

## Paralelismo
Este bloco roda **em paralelo com o bloco 5** (`aulas-divisibilidade`), cada um no seu worktree, criados depois dos
merges dos blocos 1 a 3 (e da feature `aulas-infra-algarismos`, se o passo 0 do bloco 5 a pedir):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-padroes-e-equacoes` / `feat/aulas-padroes-e-equacoes` | `aulas/padroes-e-sequencias.json`, `aulas/balancas-e-comparacao.json`, `aulas/somas-e-sistemas.json`, `aulas/de-tras-para-frente.json`, `curriculo/mapa-curricular.json` (só os objetos `padroes-e-sequencias`, `equacoes-e-balancas` e `de-tras-para-frente`), `crates/olimpic-core/tests/aulas_padroes_e_equacoes/main.rs`, `.../padroes_e_sequencias.rs`, `.../balancas_e_comparacao.rs`, `.../somas_e_sistemas.rs`, `.../de_tras_para_frente.rs` |
| `../Olimpic-wt/aulas-divisibilidade` / `feat/aulas-divisibilidade` | `aulas/criterios-de-divisibilidade.json`, `aulas/divisores-e-multiplos.json`, `aulas/primos-e-fatoracao.json`, `aulas/paridade.json`, `curriculo/mapa-curricular.json` (só os objetos `multiplos-e-divisores`, `primos-e-fatoracao` e `paridade`), `crates/olimpic-core/tests/aulas_divisibilidade/main.rs`, `.../criterios_de_divisibilidade.rs`, `.../divisores_e_multiplos.rs`, `.../primos_e_fatoracao.rs`, `.../paridade.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Os dois blocos editam objetos diferentes,
mas o último deste bloco (`de-tras-para-frente`) é **vizinho** do primeiro do bloco 5 (`multiplos-e-divisores`). Entre a
linha `"aulas_previstas": 1` de `de-tras-para-frente` (a que este bloco muda, mais as 3 que ele acrescenta logo abaixo)
e a linha `"aulas_previstas": 2` de `multiplos-e-divisores` (a que o bloco 5 muda) há **10 linhas** que nenhum dos dois
toca (`},`, `{`, `id`, `nome`, `area`, `descricao`, `"pre_requisitos": [`, dois ids e `],`). É mais que as 6 linhas do
procedimento, e o git junta os dois lados sozinho. Ninguém reformata o arquivo nem mexe nessas 10 linhas.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → feat/aulas-logica → feat/aulas-problemas-tipo-1 (já mergeados) → [aulas-infra-algarismos, se o
passo 0 do bloco 5 pedir] → **feat/aulas-padroes-e-equacoes** → feat/aulas-divisibilidade

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 13 linhas `ok:` (as 9 do `main` e as 4 do bloco),
      as 4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_padroes_e_equacoes` → 20 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 13 aulas.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 13 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 4. Padrões e equações (\`aulas-padroes-e-equacoes\`) | 4 | 4 | \`padroes-e-sequencias\`, \`balancas-e-comparacao\`, \`somas-e-sistemas\`, \`de-tras-para-frente\` |`
      e `| **Total** | 50 | 13 | |`.
- [ ] `git diff --stat main...feat/aulas-padroes-e-equacoes` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-padroes-e-equacoes -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `padroes-e-sequencias` (4), `equacoes-e-balancas` (5) e `de-tras-para-frente` (4), cada um com a linha
      `"aulas_previstas"` ganhando vírgula e a lista `aulas` logo abaixo; nenhuma outra linha.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas (a OBMEP 2019 F1
      Q15 e a OBMEP 2022 F1 Q2 são figuras: ler como imagem) e confirma a estrutura das `observacao`; compara
      `p-botoes` com a OBMEP 2022 F1 Q20 e `p-kits` com a OBMEP 2025 F1 Q3 (contexto e números trocados, sem enunciado
      copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A figura de palitos descrita em palavras é lida de outro jeito (quadrados separados, e não lado a lado) | média | O enunciado dá as três primeiras contagens (4, 7, 10); o teste confere essas contagens no modelo de segmentos |
| Desfazer "metade e mais 2" na ordem errada dentro do próprio passo | média | A exposição faz o segundo exemplo com a armadilha (35 contra 40) antes; `v-metade-e-mais` tem o erro recalculado (18) |
| Voz lê mal "K" e "M" do `v-regra` | baixa | Consoantes separadas por espaço, como em `aulas-numeros`; o teste genérico acusa letra colada a dígito |
| "Dobra" e "Corta" lidos como verbos na fala | baixa | Os nomes dos botões vêm sempre depois de "botão" ("o botão Dobra"); o quadro mostra "Dobra, Corta, Dobra, Corta → 12" |
| Duas respostas no tabuleiro ou nas somas aos pares | baixa | Toda resposta sai de busca completa com `assert_eq!(solucoes.len(), 1)`; o planejador já conferiu cada uma por força bruta |
| Conflito no JSON do mapa com o bloco 5 (objetos vizinhos) | baixa | 10 linhas intactas entre os trechos; edição à mão; merge na ordem acima; o aceite do bloco 5 tem `git merge-tree` |
| Enunciado parecido demais com a questão real | baixa | Contextos e números trocados (Q15 2019: Y → cruz; Q2 2022: 5 × 5 → 7 × 7; Q20 2022: triplica e 78 → dobra e 12; Q18 Canguru 2024: 200, 100, 240 → 350, 270, 300); o crítico compara |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas: "depois de 19 passos", "com 15 pulos", e não "na linha 19".
