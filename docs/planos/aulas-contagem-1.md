# Plano: aulas-contagem-1

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 7** "Contagem I" (`aulas-contagem-1`): tópicos
`contagem-por-listagem` (2 aulas) e `principio-multiplicativo` (2 aulas). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-padroes-e-equacoes.md` e `docs/planos/aulas-divisibilidade.md`. **Depende de:**
blocos 1 a 5 mergeados no `main` (auxiliares `crates/olimpic-core/tests/comum/aulas.rs`, inclusive `permutacoes`; teste
genérico `tests/aulas_do_curso.rs`; testes de tela de todas as aulas; `doc-mapa-curricular --progresso`) e o passo 0 de
`docs/planos/aulas-restos-e-medidas.md` resolvido (feature `aulas-infra-mdc`, se ele a pedir). **Roda em paralelo com**
`aulas-restos-e-medidas` (bloco 6), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `listagem-organizada`: listar em ordem fixa, sem repetir nem esquecer, decidindo antes se a ordem importa e se o zero
  pode vir na frente;
- `arvores-e-caminhos`: contar escolhas em etapas que dependem umas das outras com a árvore, e caminhos num quadriculado
  somando os números dos pontos;
- `escolhas-em-etapas`: multiplicar as opções de etapas independentes (princípio multiplicativo), com "nenhum" como
  opção quando cabe;
- `restricoes-primeiro`: começar pela casa que tem regra, separar em casos quando a regra depende de outra casa, e contar
  vizinhos de cores diferentes.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- Fórmulas de combinação e de arranjo com nome e notação (C(n, k), n!, "fatorial"). O aluno do 6º ano conta por lista,
  árvore, tabela e casas; o número de combinações aparece só como resultado de uma lista.
- Contagem pelo complementar como método principal, diagramas de conjuntos e casos com sobreposição
  (`contagem-por-casos-e-conjuntos`, bloco 8). Aqui, "todos menos os ímpares" aparece só como conferência (aula 4,
  método 2).
- Torneios e casa dos pombos (bloco 8), probabilidade.
- Letras como nomes de pontos ("ponto A") ou vogais como código. Pontos são descritos em palavras ("o canto de baixo à
  esquerda"); os códigos de caminho usam só as consoantes D (direita), C (cima) e B (baixo), separadas por espaço nas
  falas ("D D C").
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de um glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas, gabaritos, distratores, erros, cobertura, quadro, falas, variação e contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `inteiro`, `numero_do_texto`, `com_milhar`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula |
| Permutações | `comum::aulas::permutacoes` (bloco 1) | Aula 2: ordens de entrada (Bia, Caio, Davi) e `p-cadeiras`; aula 4: filas (`v-bia-no-meio`, `s-davi-na-ponta`), pilhas e arrumações com peças iguais (`p-pilha`, `p-xadrez`, com repetição eliminada por `BTreeSet`) |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `crates/olimpic-core/tests/aulas_contagem_1/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um módulo por aula |
| Alternativas que são regras (closures) | `aulas-problemas-tipo-1` e `aulas-padroes-e-equacoes` (`v-regra`) | Os `v-regra` das 4 aulas |
| Soma dos algarismos | `comum::aulas::soma_dos_algarismos`, se o bloco 1 ou a feature `aulas-infra-algarismos` a tiver criado (ver o passo 0 do bloco 5) | Aula 1: os números de três algarismos com soma dada (`(100..=999).filter(...)`). Se não houver função comum, a conta fica na closure do filtro, sem criar função nova |
| Listagem de números de três algarismos | aula `contas-armadas`/`soma-dos-algarismos` (bloco 1) | Pré-requisito citado no `plano` da aula 1 |
| Referências e amostra | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive, OBM e OPM (só o Nível α) em `onde` do JSON; Canguru em `/mnt/c/Olimpic/provas/` | 12 referências, todas lidas pelo planejador e todas na amostra de um tópico deste bloco |

## Decisões
1. **Ids.** As aulas de `contagem-por-listagem` são `listagem-organizada` e `arvores-e-caminhos`; as de
   `principio-multiplicativo` são `escolhas-em-etapas` e `restricoes-primeiro`.
2. **Auxiliar do bloco no `main.rs`.** `pub fn tuplas(tamanhos: &[usize]) -> Vec<Vec<usize>>` (todas as escolhas, uma
   por etapa: o produto cartesiano, gerado por laço, sem fórmula) e `pub fn numeros(algarismos: &[u8], casas: usize,
   repete: bool, zero_na_frente: bool) -> Vec<u64>` (monta os números a partir de `tuplas`; `zero_na_frente = true` é a
   regra do erro). As aulas 3 e 4 usam os dois. Eles ficam no `main.rs` porque só este bloco os usa (regra "segunda vez
   → extrair": se o bloco 8 precisar de `tuplas`, a extração para `comum/` é uma feature sozinha antes dele).
3. **Caminhos por busca no grafo, e não pela regra da aula.** `caminhos(largura, altura, bloqueados, passos)` faz busca
   em profundidade sobre os pontos do quadriculado e conta os caminhos que chegam ao fim. A regra "soma do de baixo com o
   da esquerda" (o método 2) é conferida contra essa busca. A faixa de `p-faixa` é um grafo de 2 × 7 pontos com passos
   para a direita, para cima e para baixo, sem repetir ponto; o código (cima ou baixo em cada quadradinho) é lido de cada
   caminho achado.
4. **Comprimentos exatos em `p-diagonais`.** Um caminho tem `r` passos retos e `d` diagonais; o mais curto é comparado
   pelo par (r, d) com r + d × √2 em `f64` e tolerância 1e-9, e o teste também confere a ideia da aula: cada diagonal troca
   2 passos retos (2 > √2), então o mais curto usa o máximo de diagonais.
5. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 625 (`p-codigos`); 67.600 (`v-placas`) vai em
   múltipla escolha com o ponto do milhar.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-contagem-1`).** No `main`, depois dos merges dos
   blocos 1 a 5 e do passo 0 de `docs/planos/aulas-restos-e-medidas.md`:
   - `grep -n "pub fn permutacoes" crates/olimpic-core/tests/comum/aulas.rs` deve achar a função;
   - `grep -rnE "fn (tuplas|produto_cartesiano|sequencias|escolhas)\b" crates/olimpic-core/tests/` não deve achar nada. Se
     achar em `comum/aulas.rs`, este bloco usa essa função no lugar de `tuplas`; se achar só na pasta de outro bloco, este
     bloco seria o 2º uso, e o orquestrador roda antes a extração dela para `comum/` numa feature sozinha (no mesmo
     momento da `aulas-infra-mdc`, antes dos dois worktrees 6 e 7).
   — arquivos: nenhum neste bloco — teste: os dois `grep`.

1. **Aula `listagem-organizada`** (seção "Aula 1"). Escrever `aulas/listagem-organizada.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `contagem-por-listagem`, trocar `"aulas_previstas": 2` por
   `"aulas_previstas": 2,` seguido de `"aulas": [`, `"listagem-organizada"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_contagem_1/main.rs`
   (`#[path = "../comum/mod.rs"] mod comum;` e `mod listagem_organizada;`) e
   `crates/olimpic-core/tests/aulas_contagem_1/listagem_organizada.rs`, com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/listagem-organizada.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_contagem_1/main.rs`, `crates/olimpic-core/tests/aulas_contagem_1/listagem_organizada.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_1 listagem_organizada`. Se o gabarito de `ex-total` virar
   15 (contando 004, 013, … com zero na frente), a busca de 100 a 999 dá 10 e o teste falha. `cargo test -p
   olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `arvores-e-caminhos`** (seção "Aula 2"). Escrever `aulas/arvores-e-caminhos.json`. No objeto
   `contagem-por-listagem`, a lista vira `"listagem-organizada"`, `"arvores-e-caminhos"` (nessa ordem, um por linha).
   Acrescentar `mod arvores_e_caminhos;` ao `main.rs` e criar `.../arvores_e_caminhos.rs` com os 5 testes.
   — arquivos: `aulas/arvores-e-caminhos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../arvores_e_caminhos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_1 arvores_e_caminhos`. Se o gabarito de `v-com-buraco` for
   20 (sem tirar os caminhos pelo ponto bloqueado), a busca com o ponto bloqueado dá 8 e o teste falha.

3. **Aula `escolhas-em-etapas`** (seção "Aula 3"). Escrever `aulas/escolhas-em-etapas.json`. No objeto
   `principio-multiplicativo`, a troca com `"aulas_previstas": 2,` e `"aulas": [ "escolhas-em-etapas" ]` (um id por
   linha). Acrescentar ao `main.rs` `tuplas`, `numeros` (decisão 2) e `mod escolhas_em_etapas;`, e criar
   `.../escolhas_em_etapas.rs` com os 5 testes.
   — arquivos: `aulas/escolhas-em-etapas.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../escolhas_em_etapas.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_1 escolhas_em_etapas`. Se o gabarito de `ex-bone-opcional`
   for 30 (sem a opção "sem boné"), `tuplas(&[5, 3, 3]).len()` dá 45 e o teste falha.

4. **Aula `restricoes-primeiro`** (seção "Aula 4"). Escrever `aulas/restricoes-primeiro.json`. No objeto
   `principio-multiplicativo`, a lista vira `"escolhas-em-etapas"`, `"restricoes-primeiro"`. Acrescentar
   `mod restricoes_primeiro;` e criar `.../restricoes_primeiro.rs` com os 5 testes.
   — arquivos: `aulas/restricoes-primeiro.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../restricoes_primeiro.rs`
   — teste: `cargo test -p olimpic-core --test aulas_contagem_1 restricoes_primeiro`. Se o gabarito de `ex-pares` for 60
   (com o 0 na frente), `numeros(&[0, 1, 2, 3, 4, 5], 3, false, false)` tem 52 pares e o teste falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-contagem-1`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre
   as 21 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Nomes de pessoas, e não letras. Códigos de
caminho com consoantes separadas nas falas ("D D C C"); no quadro vale "DDCC". Ordinais por extenso ou "número 3".
**Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `listagem-organizada`: "Listar em ordem: sem repetir e sem esquecer"
- **topico:** "Contagem por listagem: listagem organizada".
- **plano:** central: para contar poucas possibilidades, liste numa ordem fixa (fixe o primeiro, varie o resto, do
  menor para o maior) e pare quando a ordem acaba; antes de começar, decida se a ordem importa (1 + 2 + 9 e 2 + 1 + 9 são
  o mesmo jeito?) e se o zero pode vir na frente. Difícil: repetir casos trocando a ordem; contar "014" como número de
  três algarismos; esquecer o caso de borda (o 400, ou nenhuma nota de 20); parar antes do fim. Chave: uma tabela com
  uma coluna por escolha e linhas em ordem crescente; conferir pelo padrão da lista (5, 4, 3, 2, 1). Pré-requisito:
  valor posicional e soma dos algarismos (bloco 1).
- **Revisão:** `r-dois-soma-3` "Quantos números de dois algarismos têm algarismos que somam 3?" → 3;
  `r-pares-soma-4` "Quantos pares de algarismos, o primeiro podendo ser 0, somam 4 (como 0 e 4, ou 1 e 3)?" → 5;
  `r-soma-1-a-5` 1 + 2 + 3 + 4 + 5 = 15.
- **Âncora:** quantos números de três algarismos têm a soma dos algarismos igual a 5?
- **Exposição (no problema-âncora):** (1) **Fixar a centena e listar em ordem:** centena 1: os outros dois somam 4: 104,
  113, 122, 131, 140 (5 números); centena 2: 4; centena 3: 3; centena 4: 2; centena 5: só o 500. Total
  5 + 4 + 3 + 2 + 1 = 15. (2) **Por formato (quais algarismos aparecem):** 5, 0, 0: só o 500; 4, 1, 0: 410, 401, 140,
  104; 3, 2, 0: 4 números; 3, 1, 1: 311, 131, 113; 2, 2, 1: 221, 212, 122. Total 1 + 4 + 4 + 3 + 3 = 15. (3)
  **Conferir pelas bordas:** o menor é 104 e o maior é 500; a lista por centena cai de 1 em 1. **Cuidado:** aceitando
  zero na frente (005, 014, …), dariam 21, mas 014 não tem três algarismos. **Incógnita variada (o extremo):** o menor
  da lista é 104; o maior, 500. **Segundo exemplo (a ordem não importa):** de quantos jeitos escrever 12 como soma de três
  números inteiros positivos, sem importar a ordem? Liste com o primeiro ≤ o segundo ≤ o terceiro: 1 + 1 + 10,
  1 + 2 + 9, 1 + 3 + 8, 1 + 4 + 7, 1 + 5 + 6, 2 + 2 + 8, 2 + 3 + 7, 2 + 4 + 6, 2 + 5 + 5, 3 + 3 + 6, 3 + 4 + 5,
  4 + 4 + 4: 12 jeitos.
- **Exploração (problema novo: números de três algarismos com soma dos algarismos 4):** `ex-comeca-com-1` (numérica)
  "Quantos deles começam com 1?" → 4 (método 1); `ex-total` (numérica) "Quantos são ao todo?" → 10 (método 1);
  `ex-formato-211` (numérica) "Quantos usam os algarismos 2, 1 e 1?" → 3 (método 2); `ex-menor` (numérica) "Qual é o
  menor deles?" → 103 (método 3 e incógnita variada).
- **Variação:**
  - `v-soma-6` (numérica): quantos números de três algarismos têm soma dos algarismos 6? → 21 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-dez-em-tres` (numérica): de quantos jeitos escrever 10 como soma de três números inteiros positivos, sem importar a
    ordem? → 8 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-soma-28` (múltipla escolha): quantos números de três algarismos têm soma dos algarismos 28? → "Nenhum: a maior soma
    é 9 + 9 + 9 = 27" (alternativas 1, 3, 6, 10 e a correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-soma-1` (numérica): e com soma 1? → 1 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-menor-soma-com-10` (numérica): qual é a menor soma dos algarismos para a qual há exatamente 10 números de três
    algarismos? → 4 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Para uma soma S de 1 a 9, os números de três algarismos com soma dos algarismos S são"
    → "1 + 2 + … + S" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "fixe o primeiro, varie o resto, em ordem crescente; pare quando a ordem acaba" e "antes de contar:
  a ordem importa? o zero pode vir na frente? confira pelas bordas". `sv-dois-soma-7` (numérica) "Quantos números de dois
  algarismos têm soma dos algarismos 7?" → 7.
- **Saída:** `s-soma-3` (numérica) "Quantos números de três algarismos têm soma dos algarismos 3?" → 6; `s-nove-em-tres`
  (numérica) "De quantos jeitos escrever 9 como soma de três números inteiros positivos, sem importar a ordem?" → 7;
  `s-moedas` (numérica) "Com moedas de 10 e de 25 centavos, de quantos jeitos dá para formar exatamente 1 real?" → 3.
- **Prática:**
  - `p-notas` (base, numérica): o Gil tem muitas notas de 5 e de 20 reais. De quantos jeitos ele pode pagar exatamente
    85 reais, sem troco? → 5;
  - `p-tres-precos` (variação, numérica): a Sol pagou 12 reais por três brinquedos de preços diferentes, todos com um
    número inteiro de reais. Quantas listas de três preços são possíveis (sem importar a ordem)? → 7;
  - `p-zigue-zague` (extensão, numérica): um número é zigue-zague quando o primeiro algarismo é maior que o segundo, o
    segundo é menor que o terceiro, o terceiro é maior que o quarto, e assim por diante. Por exemplo, 7 0 5 2 é
    zigue-zague. Quantos números zigue-zague há de 7000 a 7200? → 89.
- **Erros previstos:** `e-repete-trocando-a-ordem` (conceito: conta 1 + 2 + 7 e 2 + 1 + 7 como jeitos diferentes quando
  a ordem não importa, ou trata os dois 1 de 2, 1, 1 como diferentes: 6 em vez de 3); `e-zero-na-frente` (conceito:
  aceita 014 como número de três algarismos: 21 em vez de 15); `e-esquece-a-borda` (execução: esquece o caso da ponta, o
  400 ou "nenhuma nota de 20": 9 em vez de 10); `e-para-cedo` (verificação: para a lista antes do fim: 20 em vez de 21;
  só os zigue-zague de 7000 a 7099); `e-ignora-uma-regra` (leitura: esquece uma condição do enunciado, como "preços
  diferentes": 12 em vez de 7).
- **Referências** (todas na amostra de `contagem-por-listagem`; lidas pelo planejador):
  - `ref-obmep-2025-n1-q1` (OBMEP, Nível 1, 2025, fase 1, Q1; "Só a estrutura: pagar um valor exato com notas de dois
    valores; listar pela quantidade das notas maiores, de zero até o máximo") → `p-notas`. Na questão, notas de 2 e de
    5 e 20 reais (3 jeitos); na aula, notas de 5 e de 20 e 85 reais.
  - `ref-canguru-2024-e-q6` (Canguru de Matemática Brasil, Nível E, 2024, Q6; "Só a estrutura: três preços inteiros e
    diferentes com soma dada; listar os trios em ordem crescente") → `p-tres-precos`. Na questão, soma 7 e um só trio
    (pede-se o mais caro); na aula, soma 12 e conta-se os trios.
  - `ref-obm-2023-n1-q4` (OBM, Nível 1, 2023, Q4; "Só a estrutura: números cujos algarismos alternam maior e menor;
    contar os de um intervalo de 100 fixando os primeiros algarismos e listando os seguintes") → `p-zigue-zague`. Na
    questão, de 2000 a 2100 (os números "vaivém"); na aula, de 7000 a 7200.
- **Quadro:** "Problema" (`q-ancora-1` "três algarismos, soma 5: quantos?", `q-ancora-2` "15 números", `q-extremos`
  "menor 104; maior 500", `q-exemplo-2` "12 = a + b + c, a ≤ b ≤ c: 12 jeitos"); "Três jeitos" (`q-centena` "centena 1,
  2, 3, 4, 5: 5 + 4 + 3 + 2 + 1 = 15", `q-formatos` "500 | 410 | 320 | 311 | 221: 1 + 4 + 4 + 3 + 3 = 15",
  `q-bordas` "sem 0 na frente: 014 não vale (com ele, 21)"); "Variações" (`q-var-ordem` "10 = 1 + 1 + 8 = 1 + 2 + 7 = …
  → 8 jeitos", `q-var-28` "maior soma 9 + 9 + 9 = 27 → soma 28: nenhum"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `tres_algarismos(s)` (busca de 100 a 999), `com_zero_na_frente(s)` (busca de 0 a 999 com três casas,
a regra do erro), `somas_sem_ordem(n, partes)` (listas com a ≤ b ≤ c por laços) e `somas_com_ordem(n, partes)` (a regra
de `e-repete-trocando-a-ordem`), `zigue_zague(n)`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-dois-soma-3 / r-pares-soma-4 / r-soma-1-a-5 | num | — | 3 / 5 / 15 | busca de 10 a 99; pares (a, b) de 0 a 9; conta; aparecem nas falas | — |
| ex-comeca-com-1 | num | soma 4, centena 1 | 4 | `tres_algarismos(4)` filtrado pela centena (103, 112, 121, 130) | 3 = sem o 130 (e-esquece-a-borda) |
| ex-total | num | soma 4 | 10 | `tres_algarismos(4).len()` | 15 = `com_zero_na_frente(4)` (e-zero-na-frente); 9 = sem o 400 (e-esquece-a-borda) |
| ex-formato-211 | num | 2, 1, 1 | 3 | números de `tres_algarismos(4)` com os algarismos {1, 1, 2} | 6 = ordens dos três algarismos como se fossem diferentes (e-repete-trocando-a-ordem) |
| ex-menor | num | soma 4 | 103 | mínimo de `tres_algarismos(4)` | 13 = 013 (e-zero-na-frente) |
| v-soma-6 | num | soma 6 | 21 | `tres_algarismos(6).len()` | 28 = `com_zero_na_frente(6)` (e-zero-na-frente); 20 = parando na centena 5 (e-para-cedo) |
| v-dez-em-tres | num | 10 em 3 partes | 8 | `somas_sem_ordem(10, 3).len()` | 36 = `somas_com_ordem(10, 3).len()` (e-repete-trocando-a-ordem) |
| v-soma-28 | ME | soma 28 | "Nenhum: a maior soma é 9 + 9 + 9 = 27" | `tres_algarismos(28)` vazia (`confere_gabarito(p, None)`) | "1", "3", "6", "10" (sem erro) |
| v-soma-1 | num | soma 1 | 1 | `tres_algarismos(1)` = [100] | 3 = 001, 010, 100 (e-zero-na-frente) |
| v-menor-soma-com-10 | num | 10 números | 4 | as somas s de 1 a 27 com `tres_algarismos(s).len() == 10` são [4, 24]; a menor | 24 = a maior (sem erro) |
| v-regra | ME | S de 1 a 9 | "1 + 2 + … + S" | closures contra `tres_algarismos(S).len()` para S de 1 a 9; só a correta acerta todas | "1 + 2 + … + (S + 1)" = `com_zero_na_frente(S)` (e-zero-na-frente); "S × S", "S + 1", "3 × S" (sem erro) |
| sv-dois-soma-7 | num | dois algarismos, soma 7 | 7 | busca de 10 a 99 | 8 = com 07 (e-zero-na-frente) |
| s-soma-3 | num | soma 3 | 6 | `tres_algarismos(3).len()` | 10 = `com_zero_na_frente(3)` (e-zero-na-frente) |
| s-nove-em-tres | num | 9 em 3 partes | 7 | `somas_sem_ordem(9, 3).len()` | 28 = `somas_com_ordem(9, 3).len()` (e-repete-trocando-a-ordem) |
| s-moedas | num | 10 e 25 centavos; 100 | 3 | pares (a, b) com 10a + 25b = 100 | 2 = sem o caso de zero moedas de 25 (e-esquece-a-borda) |
| p-notas | num | 5 e 20; 85 | 5 | pares (a, b) com 5a + 20b = 85; o teste também confere a questão real (2 e 5, 20 → 3) sem citá-la na aula | 4 = sem o caso de zero notas de 20 (e-esquece-a-borda) |
| p-tres-precos | num | 12, três diferentes | 7 | trios a < b < c de inteiros positivos com soma 12; o teste também confere a questão real (soma 7 → só 1, 2, 4) | 12 = `somas_sem_ordem(12, 3).len()`, aceitando preços iguais (e-ignora-uma-regra) |
| p-zigue-zague | num | 7000 a 7200 | 89 | conta n no intervalo com `zigue_zague(n)`; o teste também confere a questão real (2000 a 2100 → 45) | 45 = só de 7000 a 7099 (e-para-cedo) |

Contas da exposição conferidas (montadas com `format!` dos dados e procuradas nas falas e no quadro): a lista "104,
113, 122, 131, 140" (= `tres_algarismos(5)` com centena 1), "5 + 4 + 3 + 2 + 1 = 15" (as parcelas são as contagens por
centena), "1 + 4 + 4 + 3 + 3 = 15" (as parcelas são as contagens por formato), "104", "500", "21"
(= `com_zero_na_frente(5)`) e as 12 somas de `somas_sem_ordem(12, 3)`, na ordem da fala.

### Aula 2 — `arvores-e-caminhos`: "Árvores e caminhos: contar passo a passo"
- **topico:** "Contagem por listagem: árvores e caminhos".
- **plano:** central: quando a escolha acontece em etapas que dependem das anteriores, desenhe a árvore (cada galho é uma
  escolha) e conte as pontas; num quadriculado em que só se anda para a direita e para cima, escreva em cada ponto o
  número de caminhos até ele: é a soma do número do ponto de baixo com o do ponto da esquerda. Difícil: multiplicar no
  ponto em vez de somar; esquecer galhos que acabam cedo; contar quadradinhos ou passos no lugar de caminhos; não tirar
  os caminhos que passam por um ponto proibido. Chave: começar pelas bordas (todas com 1) e preencher os pontos de baixo
  para cima. Pré-requisito: aula `listagem-organizada`.
- **Revisão:** `r-3-mais-3` 3 + 3 = 6; `r-6-mais-4` 6 + 4 = 10; `r-10-mais-5` 10 + 5 = 15.
- **Âncora:** uma formiga anda pelas linhas de um quadriculado de 4 quadradinhos de largura por 2 de altura, só para a
  direita ou para cima, do canto de baixo à esquerda até o canto de cima à direita. Quantos caminhos diferentes ela pode
  fazer?
- **Exposição (no problema-âncora):** (1) **Código de letras:** cada caminho é uma fila com 4 letras D (direita) e 2
  letras C (cima); listando pela posição dos dois C, em ordem, há 15 códigos. (2) **Números nos pontos:** a linha de
  baixo e a coluna da esquerda têm 1 em todos os pontos; cada outro ponto é a soma do de baixo com o da esquerda:
  1, 2, 3, 4, 5 na linha do meio e 1, 3, 6, 10, 15 na de cima → 15. (3) **Árvore pelo primeiro passo:** começando com D,
  sobra um quadriculado de 3 por 2: 10 caminhos; começando com C, sobra um de 4 por 1: 5 caminhos; 10 + 5 = 15.
  **Cuidado:** 4 × 2 = 8 são os quadradinhos, e 4 + 2 = 6 são os passos de cada caminho, e não caminhos. **Incógnita
  variada (outro ponto):** até o ponto 2 à direita e 1 acima há 3 caminhos: D D C, D C D e C D D. **Segundo exemplo
  (árvore com regra):** a Bia, o Caio e o Davi entram numa sala, um de cada vez, e a Bia não pode ser a primeira. O
  primeiro é o Caio ou o Davi (2 galhos), e cada galho abre 2 ordens: 4 ordens.
- **Exploração (problema novo: quadriculado de 3 por 3):** `ex-ponto-2-1` (numérica) "Quantos caminhos chegam ao ponto 2
  à direita e 1 acima?" → 3 (método 2); `ex-total` (numérica) "Quantos caminhos vão de um canto ao canto oposto?" → 20
  (método 2); `ex-comeca-com-d` (numérica) "Quantos desses caminhos começam com um passo para a direita?" → 10 (método
  3); `ex-codigo` (múltipla escolha) "Qual destes códigos não é um caminho desse quadriculado?" → "D D C C D D"
  (alternativas "D C D C D C", "C C C D D D", "D D D C C C", "C D D C C D" e a correta) (método 1).
- **Variação:**
  - `v-5-por-2` (numérica): quantos caminhos num quadriculado de 5 por 2? → 21 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-com-buraco` (numérica): no quadriculado de 3 por 3, o ponto 1 à direita e 1 acima está bloqueado (a formiga não
    pode passar por ele). Quantos caminhos sobram? → 8 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-cinco-passos` (múltipla escolha): no quadriculado de 3 por 3, quantos caminhos de exatamente 5 passos vão de um
    canto ao oposto? → "Nenhum: todo caminho tem 6 passos, 3 para a direita e 3 para cima" (alternativas 5, 6, 10, 20 e
    a correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-faixa` (numérica): e num quadriculado de 5 por 1 (uma faixa)? → 6 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-qual-largura` (numérica): num quadriculado de N por 2 há 28 caminhos. Quanto é N? → 6 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Num quadriculado em que só se anda para a direita e para cima, o número de caminhos
    até um ponto fora das bordas é" → "A soma dos números do ponto de baixo e do ponto da esquerda" [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "árvore: um galho por escolha; conte as pontas, inclusive as que acabam cedo" e "quadriculado: bordas
  com 1; cada ponto é a soma do de baixo com o da esquerda". `sv-3-por-2` (numérica) "Quantos caminhos num quadriculado
  de 3 por 2?" → 10.
- **Saída:** `s-4-por-3` (numérica) "Quantos caminhos num quadriculado de 4 por 3?" → 35; `s-disputa` (numérica) "A Lia e
  o Téo jogam cara ou coroa, e vence quem ganhar 2 rodadas primeiro. De quantos jeitos diferentes a disputa pode
  acontecer (quem ganhou cada rodada, até acabar)?" → 6; `s-2-por-2-com-buraco` (numérica) "No quadriculado de 2 por 2,
  com o ponto do meio bloqueado, quantos caminhos?" → 2.
- **Prática:**
  - `p-diagonais` (base, numérica): num quadriculado de 3 quadradinhos de largura por 5 de altura, cada quadradinho tem
    uma diagonal do canto de cima à esquerda ao canto de baixo à direita. Uma formiga vai do canto de cima à esquerda até o
    canto de baixo à direita andando pelas linhas e diagonais, pelo caminho mais curto possível. Quantos caminhos mais
    curtos existem? → 10;
  - `p-faixa` (variação, numérica): uma faixa tem 6 quadradinhos lado a lado. Uma formiga vai do canto de baixo à
    esquerda ao canto de cima à direita andando pelos lados dos quadradinhos, só para a direita, para cima ou para baixo,
    sem passar duas vezes pelo mesmo ponto; assim, em cada quadradinho ela passa por cima ou por baixo. Quantos caminhos
    não passam por baixo de dois quadradinhos vizinhos? → 21;
  - `p-cadeiras` (extensão, numérica): quatro cadeiras estão numeradas de 1 a 4. A Bia não senta na 1, o Caio não senta
    na 2, o Davi não senta na 3 e o Gil não senta na 4. De quantos jeitos os quatro podem sentar, um em cada cadeira? → 9.
- **Erros previstos:** `e-multiplica-em-vez-de-somar` (conceito: no ponto, multiplica os vizinhos em vez de somar:
  10 × 10 = 100 no 3 por 3; 2 no ponto 2 e 1); `e-esquece-galho` (execução: trata todos os galhos como se fossem até o
  fim, ou esquece os que acabam cedo: 8 ou 4 disputas em vez de 6); `e-conta-caminho-bloqueado` (verificação: não tira os
  caminhos que passam pelo ponto proibido: 20 em vez de 8); `e-passos-errados` (leitura: conta quadradinhos ou passos no
  lugar de caminhos: 3 × 3 = 9, 5 × 2 = 10).
- **Referências** (todas na amostra de `contagem-por-listagem`; lidas pelo planejador):
  - `ref-obmep-2019-n1-q12` (OBMEP, Nível 1, 2019, fase 1, Q12; "Só a estrutura: quadriculado com uma diagonal em cada
    quadradinho; o caminho mais curto entre cantos opostos usa o maior número de diagonais; contar onde entram os passos
    retos que faltam") → `p-diagonais` (lida como imagem: na questão, 4 por 5 e resposta 5); na aula, 3 por 5.
  - `ref-obmep-2023-n1-f2-q5` (OBMEP, Nível 1, 2023, fase 2, Q5; "Só a estrutura: caminhos pelos lados de uma faixa de
    quadradinhos, andando para a direita, para cima ou para baixo sem repetir; cada caminho vira um código de passar por
    cima ou por baixo de cada quadradinho") → `p-faixa`. Na questão, 10 quadradinhos, desenhar um código, contar todos e
    os que passam por um ponto; na aula, 6 quadradinhos e a regra de não passar por baixo de dois vizinhos.
  - `ref-canguru-2023-e-q19` (Canguru de Matemática Brasil, Nível E, 2023, Q19; "Só a estrutura: pessoas entram ou se
    sentam em ordem, cada uma com uma posição proibida; contar as ordens possíveis pela árvore") → `p-cadeiras`. Na
    questão, 3 pessoas (resposta 2); na aula, 4 pessoas e 4 cadeiras.
- **Quadro:** "Problema" (`q-ancora-1` "quadriculado 4 por 2: só D e C", `q-ancora-2` "15 caminhos", `q-ponto` "até o
  ponto (2, 1): DDC, DCD, CDD → 3", `q-exemplo-2` "Bia não é a primeira: Caio → 2 ordens; Davi → 2 ordens → 4");
  "Três jeitos" (`q-codigo` "4 letras D e 2 letras C: DDDDCC, DDDCDC, …", `q-pontos` "1, 1, 1, 1, 1 / 1, 2, 3, 4, 5 /
  1, 3, 6, 10, 15", `q-arvore` "começa D: 3 por 2 = 10; começa C: 4 por 1 = 5; 10 + 5 = 15"); "Variações"
  (`q-var-buraco` "pelo ponto (1, 1): 2 × 6 = 12; 20 − 12 = 8", `q-var-passos` "3 por 3: todo caminho tem 6 passos");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 3): `caminhos(largura, altura, bloqueados)` (busca em profundidade), `numeros_nos_pontos`
(a tabela da regra da soma, conferida ponto a ponto contra `caminhos` até 6 por 6), `disputas()` (árvore das rodadas até
alguém ter 2 vitórias), `caminhos_mais_curtos(largura, altura)` (decisão 4) e `caminhos_da_faixa(n)` (busca no grafo
2 × (n + 1), devolvendo o código de cada caminho). `p-cadeiras` e o segundo exemplo usam `permutacoes`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-3-mais-3 / r-6-mais-4 / r-10-mais-5 | num | pontos do 4 por 2 | 6 / 10 / 15 | conta; aparecem nas falas | — |
| ex-ponto-2-1 | num | 3 por 3, ponto (2, 1) | 3 | `caminhos(2, 1, ∅)` | 2 = 2 × 1 (e-multiplica-em-vez-de-somar) |
| ex-total | num | 3 por 3 | 20 | `caminhos(3, 3, ∅)` | 100 = 10 × 10 (e-multiplica-em-vez-de-somar); 9 = quadradinhos (e-passos-errados) |
| ex-comeca-com-d | num | 3 por 3, primeiro passo D | 10 | `caminhos(2, 3, ∅)` (o que sobra depois do primeiro D) e contagem direta dos caminhos da busca que começam com D | — |
| ex-codigo | ME | 3 por 3 | "D D C C D D" | cada alternativa vira lista de passos; só a correta não chega ao canto oposto (4 D e 2 C) | as outras quatro são caminhos válidos (sem erro) |
| v-5-por-2 | num | 5 por 2 | 21 | `caminhos(5, 2, ∅)` | 10 = 5 × 2 (e-passos-errados); 7 = 5 + 2 (e-passos-errados) |
| v-com-buraco | num | 3 por 3 sem (1, 1) | 8 | `caminhos(3, 3, {(1, 1)})` | 20 = sem tirar (e-conta-caminho-bloqueado) |
| v-cinco-passos | ME | 3 por 3, 5 passos | "Nenhum: todo caminho tem 6 passos, 3 para a direita e 3 para cima" | todos os caminhos da busca têm 6 passos (`confere_gabarito(p, None)`) | "5", "6", "10", "20" (sem erro) |
| v-faixa | num | 5 por 1 | 6 | `caminhos(5, 1, ∅)` | 5 = 5 × 1 (e-passos-errados) |
| v-qual-largura | num | N por 2, 28 caminhos | 6 | N de 1 a 20 com `caminhos(N, 2, ∅) == 28`: só [6] | 14 = 28 ÷ 2 (sem erro) |
| v-regra | ME | pontos fora das bordas | "A soma dos números do ponto de baixo e do ponto da esquerda" | para todo ponto (x, y) com x, y de 1 a 6, closures sobre (baixo, esquerda, x + y) contra `caminhos(x, y, ∅)`; só a correta acerta todos | "O produto dos números do ponto de baixo e do ponto da esquerda" (e-multiplica-em-vez-de-somar); "O número de passos até ele" (e-passos-errados); "O número do ponto de baixo mais 1", "O dobro do número do ponto de baixo" (sem erro) |
| sv-3-por-2 | num | 3 por 2 | 10 | `caminhos(3, 2, ∅)` | 6 = 3 × 2 (e-passos-errados) |
| s-4-por-3 | num | 4 por 3 | 35 | `caminhos(4, 3, ∅)` | 12 = 4 × 3 (e-passos-errados) |
| s-disputa | num | melhor de 3 | 6 | `disputas().len()` (LL, TT, LTL, LTT, TLL, TLT) | 8 = sempre 3 rodadas (e-esquece-galho); 4 = só 2 rodadas (e-esquece-galho) |
| s-2-por-2-com-buraco | num | 2 por 2 sem (1, 1) | 2 | `caminhos(2, 2, {(1, 1)})` | 6 (e-conta-caminho-bloqueado) |
| p-diagonais | num | 3 por 5 com diagonais | 10 | `caminhos_mais_curtos(3, 5)`; o teste também confere a questão real (4 por 5 → 5) sem citá-la na aula | 56 = todos os caminhos sem diagonal (sem erro) |
| p-faixa | num | 6 quadradinhos | 21 | `caminhos_da_faixa(6)` tem 64 caminhos; os sem dois "baixo" vizinhos no código são 21; o teste também confere a questão real (10 quadradinhos → 1.024 caminhos) | 64 = sem a regra (sem erro) |
| p-cadeiras | num | 4 pessoas, 4 proibições | 9 | das 24 `permutacoes`, as sem ninguém na cadeira proibida; o teste também confere a questão real (3 pessoas → 2) | 24 = sem as proibições (sem erro) |

Contas da exposição conferidas: as linhas "1, 2, 3, 4, 5" e "1, 3, 6, 10, 15" (= `numeros_nos_pontos(4, 2)`),
"10 + 5 = 15" (com `caminhos(3, 2, ∅) == 10` e `caminhos(4, 1, ∅) == 5`), "4 × 2 = 8", "4 + 2 = 6", os três códigos "D D C",
"D C D", "C D D" (= caminhos da busca até (2, 1)), "4" ordens (= `permutacoes` de três nomes sem a Bia na frente) e
"2 × 6 = 12", "20 − 12 = 8" no quadro.

### Aula 3 — `escolhas-em-etapas`: "Princípio multiplicativo: escolhas em etapas"
- **topico:** "Princípio multiplicativo: escolhas em etapas".
- **plano:** central: se uma escolha se faz em etapas e cada etapa tem sempre o mesmo número de opções, não importa o
  que veio antes, o total é o produto das opções. Difícil: somar em vez de multiplicar; esquecer uma etapa; esquecer que
  "não levar" também é uma opção; repetir quando não pode. Chave: desenhar uma casa (um tracinho) para cada etapa e
  escrever nela o número de opções; conferir com uma árvore pequena. Pré-requisito: aulas `listagem-organizada` e
  `arvores-e-caminhos`.
- **Revisão:** `r-3-vezes-4` 3 × 4 = 12; `r-12-vezes-3` 12 × 3 = 36; `r-4-vezes-4-vezes-4` 4 × 4 × 4 = 64.
- **Âncora:** uma lanchonete monta lanches com 1 pão (3 tipos), 1 recheio (4 tipos) e 1 suco (2 sabores). Quantos lanches
  diferentes dá para montar?
- **Exposição (no problema-âncora):** (1) **Árvore:** 3 galhos para o pão; cada um abre 4 para o recheio: 12 pontas;
  cada ponta abre 2 para o suco: 24. (2) **Tabela:** pães nas linhas e recheios nas colunas: 3 × 4 = 12 casas; cada casa
  com 2 sucos: 12 × 2 = 24. (3) **Casas das etapas:** pão, recheio, suco: 3 × 4 × 2 = 24. **Cuidado:** 3 + 4 + 2 = 9 conta
  os itens do cardápio, e não os lanches. **Incógnita variada (a opção "nenhum"):** se o suco puder ficar de fora, a
  etapa do suco tem 3 opções (2 sabores ou sem suco): 3 × 4 × 3 = 36. **Segundo exemplo:** números de três algarismos
  feitos só com 1, 2, 3 e 4, podendo repetir: 4 × 4 × 4 = 64.
- **Exploração (problema novo: uma loja tem 5 camisetas, 3 bermudas e 2 bonés; um conjunto tem uma peça de cada):**
  `ex-camiseta-e-bermuda` (numérica) "Quantos pares de camiseta e bermuda?" → 15 (método 2); `ex-fixada` (numérica)
  "Escolhida a camiseta azul, quantos conjuntos têm essa camiseta?" → 6 (método 1: um galho da árvore); `ex-conjuntos`
  (numérica) "Quantos conjuntos ao todo?" → 30 (método 3); `ex-bone-opcional` (numérica) "E se o boné puder ficar de
  fora?" → 45 (incógnita variada).
- **Variação:**
  - `v-placas` (múltipla escolha): um código tem 2 letras (de 26) e depois 2 algarismos (de 0 a 9), podendo repetir.
    Quantos códigos existem? → "67.600" (alternativas 72, 676, 6.760, 45.000 e a correta) [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-sem-repetir` (numérica): quantos números de três algarismos dá para formar com 1, 2, 3 e 4, sem repetir
    algarismo? → 24 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-cinco-e-sete` (múltipla escolha): quantos números de três algarismos diferentes dá para formar só com os
    algarismos 5 e 7? → "Nenhum: com só 2 algarismos não dá para ter 3 diferentes" (alternativas 2, 4, 6, 8 e a correta)
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-um-pao` (numérica): se a lanchonete só tiver 1 tipo de pão, com os mesmos 4 recheios e 2 sucos, quantos lanches?
    → 8 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-quantos-recheios` (numérica): com 3 pães e 2 sucos, quantos recheios são precisos para haver 42 lanches? → 7
    [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Com P opções na primeira etapa, R na segunda e N na terceira, sempre as mesmas, o
    total de escolhas é" → "P × R × N" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "etapas independentes: multiplique as opções de cada etapa" e "'pode ficar de fora' é mais uma
  opção; sem repetir, cada etapa tem uma opção a menos". `sv-cardapio` (numérica) "4 entradas, 5 pratos e 3 sobremesas:
  quantas refeições com uma de cada?" → 60.
- **Saída:** `s-roupas` (numérica) "6 blusas, 2 calças e 3 pares de tênis: quantas combinações com uma peça de cada?" →
  36; `s-pares` (numérica) "Quantos números de dois algarismos têm os dois algarismos pares?" → 20; `s-sorvete`
  (numérica) "Um sorvete tem 1 sabor (5 sabores), cobertura (3 tipos, ou sem cobertura) e vem na casquinha ou no copinho.
  Quantos pedidos diferentes?" → 40.
- **Prática:**
  - `p-fileiras` (base, numérica): numa sala, todas as fileiras têm o mesmo número de carteiras, e todas estão ocupadas.
    A Lia tem 3 fileiras na frente dela e 2 atrás. Na fileira dela, há 2 alunos à esquerda e 4 à direita. Quantos alunos
    há na sala? → 42;
  - `p-sanduiche` (variação, numérica): um sanduíche pode levar ou não cada um de 6 itens: alface, tomate, queijo, ovo,
    milho e cebola. O Caio quer sempre queijo, nunca ovo, e pelo menos 3 itens no total. Quantos sanduíches diferentes
    ele pode pedir? → 11;
  - `p-codigos` (extensão, numérica): um código tem 2 letras escolhidas entre B, C, D, F e G (podem repetir) e depois 2
    algarismos. Quantos códigos têm os dois algarismos ímpares? → 625.
- **Erros previstos:** `e-soma-em-vez-de-multiplicar` (conceito: soma as opções das etapas: 3 + 4 + 2 = 9);
  `e-esquece-uma-etapa` (execução: deixa uma etapa de fora: 3 × 4 = 12, sem o suco; 676 sem os algarismos);
  `e-esquece-a-opcao-nenhum` (leitura: quando a etapa pode ficar de fora, não conta "nenhum": 30 em vez de 45);
  `e-repete-quando-nao-pode` (conceito: deixa repetir quando o enunciado proíbe: 4 × 4 × 4 = 64 em vez de 24);
  `e-zero-na-frente` (conceito: deixa o 0 na dezena: 5 × 5 = 25 em vez de 20).
- **Referências** (todas na amostra de `principio-multiplicativo`; lidas pelo planejador):
  - `ref-canguru-2022-e-q15` (Canguru de Matemática Brasil, Nível E, 2022, Q15; "Só a estrutura: uma pessoa numa sala de
    fileiras iguais; contar as fileiras pela frente e por trás dela e os lugares da fileira pela esquerda e pela direita,
    sem esquecer a própria pessoa, e multiplicar") → `p-fileiras`. Na questão, 2 fileiras na frente, 1 atrás, 3 à
    esquerda e 5 à direita; na aula, 3, 2, 2 e 4.
  - `ref-obmep-2025-n1-q13` (OBMEP, Nível 1, 2025, fase 1, Q13; "Só a estrutura: escolher ingredientes de uma lista, cada
    um entra ou não, com um ingrediente obrigatório, um proibido e um número mínimo de ingredientes") → `p-sanduiche`
    (lida como imagem: na questão, 5 ingredientes e mínimo de 3, resposta 4); na aula, 6 itens.
  - `ref-opm-2020-q3` (OPM, Categoria do 6º ano, 2020, Q3; "Só a estrutura: placas com letras e algarismos em posições
    fixas; contar multiplicando as opções de cada posição, também com restrições numa posição") → `p-codigos`. No PDF, só
    o bloco do Nível α (na questão, placas do padrão Mercosul e porcentagens); na aula, 2 consoantes e 2 algarismos
    ímpares.
- **Quadro:** "Problema" (`q-ancora-1` "3 pães, 4 recheios, 2 sucos: quantos lanches?", `q-ancora-2` "24 lanches",
  `q-opcional` "suco opcional: 3 × 4 × 3 = 36", `q-exemplo-2` "1, 2, 3, 4 podendo repetir: 4 × 4 × 4 = 64"); "Três
  jeitos" (`q-arvore` "3 galhos → 12 pontas → 24", `q-tabela` "3 linhas × 4 colunas = 12 casas; 12 × 2 = 24", `q-casas`
  "3 × 4 × 2 = 24 (e não 3 + 4 + 2 = 9)"); "Variações" (`q-var-sem-repetir` "sem repetir: 4 × 3 × 2 = 24",
  `q-var-5-e-7` "3 diferentes só com 5 e 7: nenhum"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: os lanches, conjuntos, refeições, sorvetes e sanduíches são `tuplas` (decisão 2) filtradas pela
regra do enunciado; os números vêm de `numeros`; `v-placas` enumera as 67.600 combinações por `tuplas(&[26, 26, 10, 10])`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-3-vezes-4 / r-12-vezes-3 / r-4-vezes-4-vezes-4 | num | — | 12 / 36 / 64 | conta; aparecem nas falas | — |
| ex-camiseta-e-bermuda | num | 5 e 3 | 15 | `tuplas(&[5, 3]).len()` | 8 = 5 + 3 (e-soma-em-vez-de-multiplicar) |
| ex-fixada | num | camiseta fixa; 3 e 2 | 6 | `tuplas(&[5, 3, 2])` filtrada pela camiseta 0 | 5 = 3 + 2 (e-soma-em-vez-de-multiplicar) |
| ex-conjuntos | num | 5, 3, 2 | 30 | `tuplas(&[5, 3, 2]).len()` | 10 (e-soma-em-vez-de-multiplicar); 15 = sem o boné (e-esquece-uma-etapa) |
| ex-bone-opcional | num | 5, 3, 2 + nenhum | 45 | `tuplas(&[5, 3, 3]).len()`, com a opção 2 do boné = "sem boné" | 30 (e-esquece-a-opcao-nenhum) |
| v-placas | ME | 26, 26, 10, 10 | "67.600" | `tuplas(&[26, 26, 10, 10]).len()`; o texto da correta é `com_milhar(67600)` | "72" (e-soma-em-vez-de-multiplicar); "676" e "6.760" (e-esquece-uma-etapa); "45.000" (sem erro) |
| v-sem-repetir | num | 1 a 4, 3 casas | 24 | `numeros(&[1, 2, 3, 4], 3, false, false).len()` | 64 = com repetição (e-repete-quando-nao-pode) |
| v-cinco-e-sete | ME | 5 e 7, 3 diferentes | "Nenhum: com só 2 algarismos não dá para ter 3 diferentes" | `numeros(&[5, 7], 3, false, false)` vazia (`confere_gabarito(p, None)`) | "8" = com repetição (e-repete-quando-nao-pode); "2", "4", "6" (sem erro) |
| v-um-pao | num | 1, 4, 2 | 8 | `tuplas(&[1, 4, 2]).len()` | 7 = 1 + 4 + 2 (e-soma-em-vez-de-multiplicar) |
| v-quantos-recheios | num | 3 e 2; 42 | 7 | R de 1 a 20 com `tuplas(&[3, R, 2]).len() == 42` | 37 = 42 − 3 − 2 (e-soma-em-vez-de-multiplicar); 14 = 42 ÷ 3 (e-esquece-uma-etapa) |
| v-regra | ME | P, R, N | "P × R × N" | closures para P, R, N de 1 a 5 contra `tuplas(&[P, R, N]).len()` | "P + R + N" e "P × R + N" (e-soma-em-vez-de-multiplicar); "P × R" (e-esquece-uma-etapa); "P × R × N − 1" (sem erro) |
| sv-cardapio | num | 4, 5, 3 | 60 | `tuplas(&[4, 5, 3]).len()` | 12 (e-soma-em-vez-de-multiplicar) |
| s-roupas | num | 6, 2, 3 | 36 | `tuplas(&[6, 2, 3]).len()` | 11 (e-soma-em-vez-de-multiplicar) |
| s-pares | num | dois algarismos pares | 20 | busca de 10 a 99 | 25 = com 0 na dezena (e-zero-na-frente) |
| s-sorvete | num | 5, 3 + nenhum, 2 | 40 | `tuplas(&[5, 4, 2]).len()` | 30 (e-esquece-a-opcao-nenhum) |
| p-fileiras | num | 3 na frente, 2 atrás, 2 à esquerda, 4 à direita | 42 | monta a sala: (3 + 1 + 2) fileiras de (2 + 1 + 4) lugares e conta as casas; o teste também confere a questão real (→ 36) | 35 = sem a fileira dela (sem erro); 36 = sem ela na fileira (sem erro) |
| p-sanduiche | num | 6 itens; queijo sim, ovo não, ao menos 3 | 11 | `tuplas(&[2; 6])` filtrada pelas três regras; o teste também confere a questão real (5 ingredientes, alho sim, salsinha não, ao menos 3 → 4) | 16 = sem o mínimo (sem erro); 64 = sem regra nenhuma (sem erro) |
| p-codigos | num | 5 letras, algarismos ímpares | 625 | `tuplas(&[5, 5, 10, 10])` filtrada pelos ímpares | 20 = 5 + 5 + 5 + 5 (e-soma-em-vez-de-multiplicar); 125 = sem uma letra (e-esquece-uma-etapa) |

Contas da exposição conferidas: "3 × 4 = 12", "12 × 2 = 24", "3 × 4 × 2 = 24" (= `tuplas(&[3, 4, 2]).len()`),
"3 + 4 + 2 = 9", "3 × 4 × 3 = 36", "4 × 4 × 4 = 64" (= `numeros(&[1, 2, 3, 4], 3, true, false).len()`) e, no quadro,
"4 × 3 × 2 = 24".

### Aula 4 — `restricoes-primeiro`: "Restrições primeiro: quem tem regra escolhe antes"
- **topico:** "Princípio multiplicativo: restrições primeiro".
- **plano:** central: quando uma casa tem regra (ser par, não começar com 0, ficar fora das pontas, cor diferente da
  vizinha), escolha essa casa primeiro e depois as livres; se a regra de uma casa depende de outra (o 0 na unidade libera
  a centena), separe em casos; vizinhos de cores diferentes: a primeira tem todas as cores e cada seguinte tem uma a menos.
  Difícil: escolher na ordem errada e não ver que o número de opções muda; deixar o 0 na frente; ignorar a regra;
  proibir cores demais. Chave: escrever as casas, preencher a casa com regra antes e, se o número de opções de outra casa
  mudar conforme o caso, abrir os casos. Pré-requisito: aula `escolhas-em-etapas`.
- **Revisão:** `r-4-vezes-3` 4 × 3 = 12; `r-4-vezes-4-vezes-3` 4 × 4 × 3 = 48; `r-3-vezes-2-vezes-2-vezes-2`
  3 × 2 × 2 × 2 = 24.
- **Âncora:** com os algarismos 0, 1, 2, 3 e 4, sem repetir, quantos números pares de três algarismos dá para formar?
- **Exposição (no problema-âncora):** (1) **A regra primeiro, em casos:** a unidade tem regra (0, 2 ou 4). Unidade 0: a
  centena tem 4 opções e a dezena 3: 4 × 3 = 12. Unidade 2: a centena não pode ser 0 nem 2 (3 opções) e a dezena tem 3:
  3 × 3 = 9; unidade 4: também 9. Total 12 + 9 + 9 = 30. (2) **Todos menos os ímpares:** números de três algarismos
  diferentes: 4 × 4 × 3 = 48 (a centena sem o 0); ímpares (unidade 1 ou 3): 3 × 3 = 9 cada, 18; 48 − 18 = 30. (3)
  **Conferir listando um caso:** os que terminam em 0 são 120, 130, 140, 210, 230, 240, 310, 320, 340, 410, 420 e 430: 12,
  como no caso do método 1. **Cuidado:** deixando o 0 na frente (como 024), dariam 36. **Incógnita variada (o outro
  lado):** os ímpares são 18. **Segundo exemplo (vizinhos):** uma bandeira de 4 listras em fila, com 3 cores, listras
  vizinhas de cores diferentes: a primeira tem 3 cores e cada seguinte tem 2: 3 × 2 × 2 × 2 = 24.
- **Exploração (problema novo: algarismos de 0 a 5, sem repetir, números de três algarismos):** `ex-terminam-em-0`
  (numérica) "Quantos terminam em 0?" → 20 (método 3); `ex-pares` (numérica) "Quantos são pares?" → 52 (método 1);
  `ex-impares` (numérica) "Quantos são ímpares?" → 48 (método 2: todos são 100); `ex-multiplos-de-5` (numérica)
  "Quantos são múltiplos de 5?" → 36 (incógnita variada: outra regra na unidade).
- **Variação:**
  - `v-bandeira-5` (numérica): uma bandeira de 5 listras em fila, com 4 cores, listras vizinhas de cores diferentes.
    Quantas bandeiras? → 324 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-bia-no-meio` (numérica): a Bia, o Caio, o Davi e o Gil fazem uma fila, e a Bia não pode ficar em nenhuma das
    pontas. Quantas filas? → 12 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-triangulo` (múltipla escolha): três círculos, cada um ligado aos outros dois, vão ser pintados com só 2 cores, e
    círculos ligados têm cores diferentes. De quantos jeitos? → "Nenhum: com 2 cores, dois dos três círculos ficam iguais,
    e eles estão ligados" (alternativas 2, 4, 6, 8 e a correta) [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-sem-zero` (numérica): com 1, 2, 3, 4 e 5, sem repetir, quantos números pares de três algarismos? → 24
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-quantas-cores` (numérica): uma bandeira de 3 listras em fila, vizinhas de cores diferentes, pode ser pintada de
    150 jeitos com as cores de uma caixa. Quantas cores tem a caixa? → 6 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa fila de listras pintadas com C cores, vizinhas de cores diferentes, cada listra
    depois da primeira tem" → "C − 1 opções" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "comece pela casa que tem regra; se o número de opções de outra casa mudar, abra casos" e
  "vizinhos diferentes: a primeira com todas as cores, cada seguinte com uma a menos". `sv-impares-1-a-4` (numérica)
  "Com 1, 2, 3 e 4, sem repetir, quantos números ímpares de três algarismos?" → 12.
- **Saída:** `s-pares-0-a-3` (numérica) "Com 0, 1, 2 e 3, sem repetir, quantos números pares de três algarismos?" → 10;
  `s-bandeira-4-cores` (numérica) "Uma bandeira de 4 listras, com 4 cores, vizinhas diferentes: quantas?" → 108;
  `s-davi-na-ponta` (numérica) "Cinco crianças fazem fila, e o Davi tem de ficar numa das pontas. Quantas filas?" → 48.
- **Prática:**
  - `p-pilha` (base, numérica): a Nina empilha 5 cubos: 2 vermelhos iguais, 2 azuis iguais e 1 branco. O branco não pode
    ficar embaixo nem em cima. Quantas pilhas diferentes ela pode fazer? → 18;
  - `p-circulos` (variação, numérica): cinco círculos: três formam um triângulo, cada um ligado aos outros dois; o quarto
    está ligado só a um dos três; o quinto está ligado só ao quarto. Com 3 cores, e círculos ligados de cores diferentes,
    de quantos jeitos dá para pintar? → 24;
  - `p-xadrez` (extensão, numérica): numa fila de 6 casas, põem-se um rei, uma dama, duas torres iguais e dois cavalos
    iguais, um em cada casa. O rei tem de ficar entre as duas torres (não precisa ser vizinho delas). Quantas arrumações
    existem? → 60.
- **Erros previstos:** `e-zero-na-frente` (conceito: deixa o 0 na centena: 36 em vez de 30); `e-sem-casos` (estratégia:
  escolhe a unidade primeiro e dá à centena sempre o mesmo número de opções, sem separar o caso do 0: 3 × 4 × 4 = 48 em
  vez de 52); `e-ignora-a-regra` (leitura: conta como se a regra não existisse: 4 × 4 × 4 × 4 = 256 bandeiras);
  `e-tira-demais` (conceito: proíbe as duas vizinhas de uma listra, como se a de depois já estivesse pintada: C − 2
  opções, 4 × 2 × 2 × 2 = 32).
- **Referências** (todas na amostra de `principio-multiplicativo`; lidas pelo planejador):
  - `ref-obmep-2024-n1-q14` (OBMEP, Nível 1, 2024, fase 1, Q14; "Só a estrutura: pilha de cubos com cores repetidas, em
    que uma cor não pode ficar na base nem no topo; escolher primeiro as posições dessa cor e depois as das outras") →
    `p-pilha` (lida como imagem: na questão, 6 cubos em três pares de cores, resposta 36); na aula, 5 cubos, um branco
    só.
  - `ref-obmep-2024-n1-q17` (OBMEP, Nível 1, 2024, fase 1, Q17; "Só a estrutura: círculos ligados por segmentos pintados
    com 3 cores, ligados de cores diferentes; pinta-se primeiro o núcleo mais ligado e cada círculo de fora tem as cores
    que sobram") → `p-circulos` (lida como imagem: na questão, um quadrado de 4 círculos com 4 círculos presos a pares
    vizinhos, resposta 18); na aula, um triângulo com uma cauda de dois círculos.
  - `ref-opm-2020-q5` (OPM, Categoria do 6º ano, 2020, Q5; "Só a estrutura: arrumar peças de xadrez numa fileira com
    regras, como o rei entre as torres; tratar a restrição primeiro e depois as peças livres") → `p-xadrez`. No PDF, só o
    bloco do Nível α (na questão, as 8 peças do Xadrez de Fischer com duas regras); na aula, 6 peças e só a regra do rei.
- **Quadro:** "Problema" (`q-ancora-1` "0, 1, 2, 3, 4 sem repetir: pares de 3 algarismos?", `q-ancora-2` "30 números",
  `q-impares` "ímpares: 48 − 30 = 18", `q-exemplo-2` "4 listras, 3 cores, vizinhas diferentes: 3 × 2 × 2 × 2 = 24");
  "Três jeitos" (`q-casos` "unidade 0: 4 × 3 = 12; unidade 2: 3 × 3 = 9; unidade 4: 9 → 30", `q-tirar` "todos: 4 × 4 ×
  3 = 48; ímpares: 9 + 9 = 18; 48 − 18 = 30", `q-lista` "terminam em 0: 120, 130, 140, 210, … → 12"); "Variações"
  (`q-var-triangulo` "triângulo com 2 cores: impossível", `q-var-sem-zero` "sem o 0: 2 × 4 × 3 = 24, sem casos");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `pinturas(n, cores, ligacoes)` (todas as `tuplas(&[cores; n])` com ligados diferentes) para as
bandeiras e os círculos, `arrumacoes(pecas)` (as `permutacoes` de uma lista com peças repetidas, sem repetição, via
`BTreeSet`) para filas, pilhas e o xadrez, e `numeros` (decisão 2) para os números.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-4-vezes-3 / r-4-vezes-4-vezes-3 / r-3-vezes-2-vezes-2-vezes-2 | num | — | 12 / 48 / 24 | conta; aparecem nas falas | — |
| ex-terminam-em-0 | num | 0 a 5 | 20 | `numeros(&[0..=5], 3, false, false)` terminados em 0 | 25 = 5 × 5 com repetição (e-ignora-a-regra) |
| ex-pares | num | 0 a 5 | 52 | idem, pares | 60 = com 0 na frente (`zero_na_frente = true`) (e-zero-na-frente); 48 = 3 × 4 × 4 (e-sem-casos) |
| ex-impares | num | 0 a 5 | 48 | idem, ímpares; e 100 − 52 | 60 = com 0 na frente (e-zero-na-frente) |
| ex-multiplos-de-5 | num | 0 a 5 | 36 | idem, terminados em 0 ou 5 | 32 = 2 × 4 × 4 (e-sem-casos); 40 = com 0 na frente (e-zero-na-frente) |
| v-bandeira-5 | num | 5 listras, 4 cores | 324 | `pinturas(5, 4, fila)` | 64 = 4 × 2 × 2 × 2 × 2 (e-tira-demais) |
| v-bia-no-meio | num | 4 pessoas | 12 | `arrumacoes` das 4 sem a Bia nas pontas | 24 = sem a regra (e-ignora-a-regra) |
| v-triangulo | ME | triângulo, 2 cores | "Nenhum: com 2 cores, dois dos três círculos ficam iguais, e eles estão ligados" | `pinturas(3, 2, triângulo)` vazia (`confere_gabarito(p, None)`) | "8" = 2 × 2 × 2 (e-ignora-a-regra); "2" = como uma fila, sem a terceira ligação (e-ignora-a-regra); "4", "6" (sem erro) |
| v-sem-zero | num | 1 a 5 | 24 | `numeros(&[1..=5], 3, false, false)` pares | 36 (sem erro) |
| v-quantas-cores | num | 3 listras, 150 | 6 | C de 2 a 20 com `pinturas(3, C, fila).len() == 150`: só [6] | 5 (sem erro) |
| v-regra | ME | C cores | "C − 1 opções" | para N de 2 a 5 e C de 2 a 4, `pinturas(N, C, fila).len()` contra C × (opções da closure)^(N − 1); só a correta acerta todas | "C opções" (e-ignora-a-regra); "C − 2 opções" (e-tira-demais); "C − N opções", "1 opção" (sem erro) |
| sv-impares-1-a-4 | num | 1 a 4 | 12 | `numeros(&[1, 2, 3, 4], 3, false, false)` ímpares | 32 = 2 × 4 × 4 com repetição (e-ignora-a-regra) |
| s-pares-0-a-3 | num | 0 a 3 | 10 | `numeros(&[0, 1, 2, 3], 3, false, false)` pares | 12 = com 0 na frente (e-zero-na-frente); 8 = 2 × 2 × 2 (e-sem-casos) |
| s-bandeira-4-cores | num | 4 listras, 4 cores | 108 | `pinturas(4, 4, fila)` | 256 (e-ignora-a-regra); 32 (e-tira-demais) |
| s-davi-na-ponta | num | 5 crianças | 48 | `arrumacoes` das 5 com o Davi na 1ª ou na última | 120 = sem a regra (e-ignora-a-regra); 24 = só uma ponta (sem erro) |
| p-pilha | num | V, V, A, A, B | 18 | `arrumacoes` sem o B embaixo nem em cima; o teste também confere a questão real (V, V, A, A, G, G, vermelhos fora das pontas → 36) | 30 = sem a regra (e-ignora-a-regra) |
| p-circulos | num | triângulo + cauda, 3 cores | 24 | `pinturas(5, 3, ligações)`; o teste também confere a questão real (quadrado de 4 com 4 círculos presos a pares vizinhos → 18) | 243 = 3 elevado a 5, sem a regra (e-ignora-a-regra) |
| p-xadrez | num | R, D, T, T, C, C | 60 | `arrumacoes` com o rei entre as torres | 180 = sem a regra (e-ignora-a-regra); 120 = torres tratadas como diferentes (sem erro) |

Contas da exposição conferidas: "4 × 3 = 12", "3 × 3 = 9", "12 + 9 + 9 = 30", "4 × 4 × 3 = 48", "48 − 18 = 30", a lista
dos 12 terminados em 0 (= `numeros` filtrado, na ordem crescente), "36" (= `numeros(…, zero_na_frente = true)` pares),
"18" (ímpares) e "3 × 2 × 2 × 2 = 24" (= `pinturas(4, 3, fila).len()`).

## Paralelismo
Este bloco roda **em paralelo com o bloco 6** (`aulas-restos-e-medidas`), cada um no seu worktree, criados depois dos
merges dos blocos 1 a 5 (e das features do passo 0 dos dois planos, se houver):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-restos-e-medidas` / `feat/aulas-restos-e-medidas` | `aulas/mmc-e-mdc.json`, `aulas/ciclos-e-calendario.json`, `aulas/voltas-e-ultimo-algarismo.json`, `aulas/medidas-tempo-e-dinheiro.json`, `curriculo/mapa-curricular.json` (só os objetos `medidas-tempo-e-dinheiro`, `mmc-e-mdc` e `divisao-e-restos`), `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs`, `.../mmc_e_mdc.rs`, `.../ciclos_e_calendario.rs`, `.../voltas_e_ultimo_algarismo.rs`, `.../medidas_tempo_e_dinheiro.rs` |
| `../Olimpic-wt/aulas-contagem-1` / `feat/aulas-contagem-1` | `aulas/listagem-organizada.json`, `aulas/arvores-e-caminhos.json`, `aulas/escolhas-em-etapas.json`, `aulas/restricoes-primeiro.json`, `curriculo/mapa-curricular.json` (só os objetos `contagem-por-listagem` e `principio-multiplicativo`), `crates/olimpic-core/tests/aulas_contagem_1/main.rs`, `.../listagem_organizada.rs`, `.../arvores_e_caminhos.rs`, `.../escolhas_em_etapas.rs`, `.../restricoes_primeiro.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Os dois blocos editam objetos diferentes,
mas o primeiro deste bloco (`contagem-por-listagem`) é **vizinho** do último do bloco 6 no arquivo (`divisao-e-restos`).
Entre a linha `"aulas_previstas": 2` de `divisao-e-restos` (que o bloco 6 muda, mais as 4 que acrescenta) e a linha
`"aulas_previstas": 2` de `contagem-por-listagem` (que este bloco muda, mais as 4 que acrescenta) há **6 linhas** que
nenhum dos dois toca (`},`, `{`, `id`, `nome`, `area`, `descricao`; este tópico não tem `pre_requisitos`), o mínimo do
procedimento. O planejador simulou as duas edições num clone e `git merge-tree --write-tree` saiu 0, sem conflito, com o
JSON válido depois do merge. Entre os dois objetos deste bloco há 7 linhas intactas. Ninguém reformata o arquivo nem
mexe nessas linhas.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-divisibilidade (já mergeados) → [aulas-infra-mdc e a extração do passo 0, se
houver] → feat/aulas-restos-e-medidas → **feat/aulas-contagem-1**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 21 linhas `ok:` (as 17 do `main` e as 4 do bloco),
      as 4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_contagem_1` → 20 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 21 aulas (inclui `letras_e_siglas_na_voz`:
      os códigos "D D C" falados com letras separadas).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 21 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 7. Contagem I (\`aulas-contagem-1\`) | 4 | 4 | \`listagem-organizada\`, \`arvores-e-caminhos\`, \`escolhas-em-etapas\`, \`restricoes-primeiro\` |`
      e `| **Total** | 50 | 21 | |`.
- [ ] `git diff --stat main...feat/aulas-contagem-1` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-contagem-1 -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `contagem-por-listagem` (5) e `principio-multiplicativo` (5); nenhuma outra linha.
- [ ] `grep -rnE "fn (permutacoes|divisores|fatoracao|mdc|mmc)\b" crates/olimpic-core/tests/aulas_contagem_1/` → nada.
- [ ] Depois do merge de `feat/aulas-restos-e-medidas`, no repositório principal:
      `git merge-tree --write-tree main feat/aulas-contagem-1` → saída 0, sem conflito. Depois deste merge,
      `validar-aula -- aulas` no `main` → 25 linhas `ok:` e `--progresso` → `| **Total** | 50 | 25 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas (OBMEP 2019 F1 Q12,
      OBMEP 2024 F1 Q14 e Q17 e OBMEP 2025 F1 Q1 e Q13 são figuras ou imagem: ler como imagem; da OPM, só o Nível α) e
      confirma a estrutura das `observacao`; compara `p-diagonais` com a OBMEP 2019 F1 Q12 e `p-pilha` com a OBMEP 2024
      F1 Q14 (contexto e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Voz lê os códigos "DDCC" como uma palavra | média | Consoantes separadas por espaço nas falas e enunciados ("D D C C"); forma compacta só no quadro; o teste genérico acusa sigla |
| A faixa de `p-faixa` é entendida de outro jeito (começa no meio, volta para trás) | média | O enunciado diz os passos permitidos e "sem passar duas vezes pelo mesmo ponto"; o teste conta por busca no grafo e confere 64 caminhos sem a regra (2 por quadradinho) |
| Caminho mais curto com diagonal decidido por `f64` | baixa | Decisão 4: tolerância 1e-9 e a conferência da ideia (máximo de diagonais) |
| Peças iguais contadas como diferentes no próprio teste | média | `arrumacoes` elimina repetição com `BTreeSet`; o erro "torres diferentes" (120) é recalculado à parte |
| `tuplas` virar duplicata quando o bloco 8 chegar | certa (no futuro) | Decisão 2: fica no `main.rs` deste bloco; o plano do bloco 8 manda extrair para `comum/` numa feature sozinha antes |
| Conflito no JSON do mapa com o bloco 6 (objetos vizinhos) | baixa | 6 linhas intactas; merge simulado pelo planejador sem conflito; edição à mão; merge na ordem acima; `git merge-tree` no aceite |
| Enunciado parecido demais com a questão real | baixa | Contextos e números trocados (OBMEP 2025 Q1: 2 e 5, 20 → 5 e 20, 85; Canguru 2024 Q6: soma 7, o mais caro → soma 12, quantos trios; OBM 2023 Q4: 2000 a 2100 → 7000 a 7200; OBMEP 2019 Q12: 4 por 5 → 3 por 5; Canguru 2022 Q15: 2, 1, 3, 5 → 3, 2, 2, 4; OBMEP 2024 Q14: 6 cubos → 5); o crítico compara |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas: "depois do primeiro passo", "a cadeira número 3", e não "na linha 3". `fala-fluida` D7 (letra solta) é
contornada pelos códigos com consoantes separadas.

## Ajustes do orquestrador (antes da execução)

- A infraestrutura atual (`confere_estrutura_padrao`) exige quadro com **4, 4, 2, 2** entradas: a região "Três jeitos"
  ganha uma 4ª entrada (ex.: conferência), como nos blocos 2 e 3.
- **Correção:** blocos paralelos não alteram `tests/comum/` (regra de `aulas-lotes.md`). Antes dos blocos 6 e 7, o
  orquestrador roda sozinha a feature `aulas-infra-auxiliares`, que cria em `tests/comum/aulas.rs` `tuplas` e
  `combinacoes` (usadas pelos blocos 7, 8 e 9) e move para lá `divisores`, `fatoracao`, `mdc` e `mmc` do bloco 5.
  Este bloco só os usa de `comum/`.
