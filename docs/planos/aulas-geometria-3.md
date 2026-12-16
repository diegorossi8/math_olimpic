# Plano: aulas-geometria-3

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 12** "Geometria III" (`aulas-geometria-3`): tópicos
`areas-por-decomposicao` (2 aulas) e `visao-espacial` (2 aulas). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-07

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão e a
seção final "Lições dos críticos", que vale inteira aqui). **Modelo de forma:** `docs/planos/aulas-geometria-1.md`.
**API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`, `aulas/LEIA-ME.md` e os moldes
`crates/olimpic-core/tests/aulas_geometria_1/` e `crates/olimpic-core/tests/aulas_geometria_2/`. **Depende de:** blocos
1 a 11 mergeados no `main` (já estão: 36 aulas). **Roda em paralelo com** `aulas-fracoes` (bloco 13,
`docs/planos/aulas-fracoes.md`), com arquivos disjuntos (seção "Paralelismo"). Este bloco **não** depende da feature
`aulas-infra-fracoes` (passo 0 do plano do bloco 13) e não toca nos arquivos dela.

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `area-do-triangulo`: a área do triângulo como metade do retângulo (cortar pela altura, completar o retângulo, a
  fórmula base × altura ÷ 2), inclusive com a altura caindo fora do triângulo;
- `cortar-e-completar`: áreas de figuras difíceis pelo retângulo em volta menos o que sobra, por pedaços e com
  sobreposição contada uma vez;
- `pilhas-de-cubos`: contar cubos por colunas, por camadas e pelo bloco menos o que falta; vistas de frente e de lado;
- `planificacoes-e-dados`: faces opostas em planificações do cubo, dados comuns (opostas somam 7) e somas de faces.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md` e as pastas de teste
  de outros blocos.
- **Figuras desenhadas.** O app não desenha: toda figura é descrita em palavras curtas e no quadro (base, altura, "a
  ponta fica 6 acima do ponto a 3 da ponta esquerda"; "fileira de trás 3, 2, 1"; "fileira 1, 2, 6, 5 com o 3 em cima
  do 2"). Nada de "veja a figura".
- Teorema de Pitágoras (o lado inclinado nunca é calculado; `p-tapetes` dá o vão do meio), área do círculo, volume
  com fórmula de prisma além de L × C × H, perspectiva/isometria, planificações de outros sólidos (só o cubo).
- Ângulos e perímetro (bloco 10), cobrir tabuleiros, girar e espelhar, "quem cobre quem" (bloco 11: `pilhas-e-camadas`
  é sobre camadas de papéis, **não** sobre cubos; não confundir os títulos).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula e tabela de casos | `comum::aulas`: `aula_do_curso`, `perguntas_por_id`, `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos` | `casos()` de cada módulo; numéricos comuns em `Conta`/`Num`/`Alts`, o resto em `Proprio(E)` |
| Alternativas de texto e numéricas | `confere_formulas`, `confere_alternativas_por`, `confere_gabarito(p, None)` | as 4 `v-regra`, `p-tabua`, `v-vistas-nao-bastam`, `p-fotos` |
| Erros | `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `erros_do_proprio` de cada módulo; nada de mapear erros à mão |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Força bruta | `comum::aulas::tuplas`, `permutacoes`, `so_um` | pilhas com vistas dadas (`tuplas`), cores do cubo (`permutacoes`), soluções únicas (`so_um`) |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_geometria_1/main.rs` | Mesmo molde: `tests/aulas_geometria_3/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Perímetro e área de quadradinhos | aula `perimetro-e-area` (bloco 10) | Pré-requisito citado no `plano` das aulas 1 e 3 |
| Giros | aula `girar-e-espelhar` (bloco 11) | Pré-requisito citado no `plano` da aula 4 |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 12 referências, todas lidas pelo planejador; nenhuma citada por outra aula nem por outro plano |

**O que não se reaproveita, e por quê.** `casas`, `perimetro`, `colados` e `area` de
`tests/aulas_geometria_1/perimetro_e_area.rs` trabalham com figuras de **quadradinhos**; aqui as figuras têm lados
inclinados (triângulos, quadrado girado), e a área sai de **polígonos com vértices inteiros** (decisão 3). `casas(l, c)`
e `dobrar` de `tests/aulas_geometria_2/` contam casas de tabuleiro e dobram papel; a montagem do cubo daqui
(`montar_cubo`) rola um cubo em 3D, outra operação. Nenhuma função é copiada; o passo 0 confere com `grep`.

## Decisões
1. **Ids.** `area-do-triangulo` e `cortar-e-completar` (tópico `areas-por-decomposicao`, nessa ordem);
   `pilhas-de-cubos` e `planificacoes-e-dados` (tópico `visao-espacial`, nessa ordem).
2. **Sem feature de infraestrutura.** O bloco 13, que roda em paralelo, não usa nada daqui (lá são frações). As funções
   usadas pelas **duas** aulas de área (`area_dobrada`, `area_por_pontos`, `area_do_poligono`) ficam no `main.rs` do
   bloco, com um teste próprio; o resto fica no módulo de cada aula. Se um bloco futuro precisar delas, a extração para
   `comum/` é uma feature sozinha antes dele (regra "segunda vez → extrair").
3. **Área por dois caminhos independentes.** Todo polígono é uma lista de vértices inteiros `type Ponto = (i64, i64)`.
   A força bruta é a **contagem de pontos**: `area_por_pontos(v)` varre a caixa em volta, conta os pontos de borda `B`
   (colineares a um lado e entre as pontas, em inteiros) e os de dentro `I` (cruzamento de raio com comparação por
   produto cruzado, sem `f64`), e devolve `2 × I + B − 2` (o dobro da área). O outro caminho é `area_dobrada(v)` (fórmula
   do cadarço). `area_do_poligono(v) -> i64` exige as duas iguais e pares (`assert`) e devolve a metade. O **método da
   aula** (cortar, completar, base × altura ÷ 2) é o segundo caminho da tabela de casos.
4. **Cubos como conjuntos.** Nas aulas 3 e 4, `type Cubo = (i64, i64, i64)` (coluna, fileira, andar). Uma pilha é o
   conjunto dos cubos de um mapa de alturas; vistas são **projeções** do conjunto (o conjunto de pares (coluna, andar)
   ou (fileira, andar)), nunca a fórmula "máximo da coluna", que é o segundo caminho.
5. **Montar a planificação rolando o cubo.** `montar_cubo(casas: &[((i64, i64), i64)]) -> Option<BTreeMap<i64, i64>>`
   (rótulo → rótulo oposto): parte da primeira casa com o cubo apoiado nela e, em busca em profundidade, a cada casa
   vizinha (norte, sul, leste, oeste) rola o cubo um quarto de volta naquele sentido; a face que fica embaixo recebe o
   rótulo da casa. Devolve `None` se duas casas caem na mesma face (não fecha um cubo). As faces opostas saem da
   orientação final, não da regra "pular uma", que é o segundo caminho.
6. **Unidades por extenso.** "centímetros quadrados", "metros quadrados"; nunca `cm²`/`m²` (nem no quadro). Nada de
   "kg"/"cm" abreviados fora do quadro.
7. **Nenhuma resposta numérica acima de 1000.** A maior é 420 (`p-janela`).

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-geometria-3`).** No `main`:
   ```
   grep -c '"aulas": \[' curriculo/mapa-curricular.json   # 26 tópicos com aulas (blocos 1 a 11)
   ls aulas/*.json | wc -l                               # 36
   grep -rnE "fn (area_dobrada|area_por_pontos|area_do_poligono|montar_cubo|cubos)\b|type Cubo\b" crates/olimpic-core/tests/
   ```
   O último `grep` não acha nada. Se achar uma destas funções em `comum/`, este bloco a usa; se achar na pasta de
   outro bloco, o orquestrador extrai antes, numa feature sozinha.
   — arquivos: nenhum — teste: os comandos.

1. **Aula `area-do-triangulo`** (seção "Aula 1"). Escrever `aulas/area-do-triangulo.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `areas-por-decomposicao`, trocar `"aulas_previstas": 2` (sem
   vírgula hoje) por `"aulas_previstas": 2,` seguido de `"aulas": [`, `"area-do-triangulo"` e `]`, em linhas separadas,
   à mão e com a indentação do objeto `perimetro-e-area` (a lista ganha `"cortar-e-completar"` no passo 2). Criar
   `crates/olimpic-core/tests/aulas_geometria_3/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod comum;`,
   `mod area_do_triangulo;`, `pub type Ponto`, as três funções da decisão 3 e o teste `area_por_dois_caminhos`: o
   triângulo (0,0), (8,0), (3,6) dá 24; o L (0,0), (8,0), (8,4), (5,4), (5,6), (0,6) dá 42; o quadrado inclinado
   (3,0), (7,3), (4,7), (0,4) dá 25; um triângulo de área ímpar em dobro, (0,0), (1,0), (0,1), faz `area_do_poligono`
   entrar em pânico: teste à parte `area_impar_nao_passa`, com `#[should_panic]`) e `crates/olimpic-core/tests/aulas_geometria_3/area_do_triangulo.rs` com os
   testes `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e
   `questoes_reais`.
   — arquivos: `aulas/area-do-triangulo.json`, `curriculo/mapa-curricular.json`, `.../aulas_geometria_3/main.rs`,
   `.../aulas_geometria_3/area_do_triangulo.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_3 area_do_triangulo`. Se o gabarito de `ex-area` for 40
   (base × altura sem dividir), `area_do_poligono([(0,0), (10,0), (7,4)])` dá 20 e o teste falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `cortar-e-completar`** (seção "Aula 2"). Escrever `aulas/cortar-e-completar.json`; acrescentar
   `"cortar-e-completar"` à lista `aulas` de `areas-por-decomposicao`, depois de `"area-do-triangulo"`. Acrescentar
   `mod cortar_e_completar;` ao `main.rs` e criar `.../cortar_e_completar.rs` com os 6 testes.
   — arquivos: `aulas/cortar-e-completar.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../cortar_e_completar.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_3 cortar_e_completar`. Se o gabarito de `ex-inclinado`
   for 64 (o lado inclinado tomado como 10 − 2), `area_do_poligono(inclinado(10, 2))` dá 68 e o teste falha.

3. **Aula `pilhas-de-cubos`** (seção "Aula 3"). Escrever `aulas/pilhas-de-cubos.json`. No objeto `visao-espacial` do
   mapa, a mesma troca de `"aulas_previstas": 2` (sem vírgula hoje), com `"pilhas-de-cubos"`. Acrescentar
   `mod pilhas_de_cubos;` ao `main.rs` e criar `.../pilhas_de_cubos.rs` com os 6 testes.
   — arquivos: `aulas/pilhas-de-cubos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../pilhas_de_cubos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_3 pilhas_de_cubos`. Se o gabarito de
   `ex-vista-de-frente` for 11 (somando as colunas), a projeção de `cubos(&[&[4, 3, 1], &[2, 0, 1]])` tem 8 quadradinhos
   e o teste falha.

4. **Aula `planificacoes-e-dados`** (seção "Aula 4"). Escrever `aulas/planificacoes-e-dados.json`; acrescentar
   `"planificacoes-e-dados"` à lista `aulas` de `visao-espacial`, depois de `"pilhas-de-cubos"`. Acrescentar
   `mod planificacoes_e_dados;` ao `main.rs` e criar `.../planificacoes_e_dados.rs` com os 6 testes e mais o teste
   `montar_cubo_fecha_so_planificacoes_de_cubo` (a cruz da âncora dá os pares (1, 6), (2, 5), (3, 4); a escada 2-2-2
   fecha; cinco casas em fila com uma aba devolvem `None`).
   — arquivos: `aulas/planificacoes-e-dados.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../planificacoes_e_dados.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_3 planificacoes_e_dados`. Se o gabarito de `v-pontas` for
   2 (as pontas da fileira tomadas como opostas), `montar_cubo` da planificação põe o 4 oposto ao 3 e o teste falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-geometria-3`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre as
   40 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md`: até 100 caracteres, falando com "você", nomes de pessoas (nunca letras como nomes), unidades por
extenso. **Toda palavra técnica usada numa pergunta é definida numa fala antes dela** (lição do bloco 10): "altura"
(segmento em pé, em ângulo reto com a base, da ponta até a reta da base), "losango", "diagonal", "planificação",
"faces opostas", "vista de frente", "andar"/"camada". **Toda pergunta se entende sozinha** (lição do bloco 11): repete
os dados da figura em vez de "a figura acima". Letras que valem números só nas `v-regra`, consoantes separadas por
espaço. Fala de transição não entrega a resposta do item seguinte. **Os números abaixo não mudam.** Quem mudar um
número atualiza a tabela de casos e lista a mudança no commit.

Variação de toda aula, nesta ordem: padrao [separacao], nao_padrao [contraste], contraexemplo [contraste], caso_limite
[contraste], inversao [separacao] — todas `um_problema_muitas_variacoes` — e por último `v-regra` [generalizacao;
generalizacao; muitos_problemas_uma_solucao].

### Aula 1 — `area-do-triangulo`: "Área do triângulo: a metade de um retângulo"
- **topico:** "Áreas por decomposição: a área do triângulo como metade de um retângulo".
- **plano:** central: todo triângulo é a metade de um retângulo de mesma base e mesma altura: área = base × altura ÷ 2;
  a altura vai da ponta até a reta da base, em ângulo reto, e pode cair fora do triângulo. Difícil: esquecer de dividir
  por 2; usar o lado inclinado como altura; no triângulo com a altura de fora, usar como base o segmento até o pé da
  altura; no caminho inverso, dividir a área pela base sem dobrar. Chave: desenhar o retângulo em volta; cortar pela
  altura ou completar e tirar o que sobra. Pré-requisito: aula `perimetro-e-area` (bloco 10).
- **Revisão:** `r-3-vezes-6` → 18; `r-5-vezes-6` → 30; `r-30-por-2` → 15. Fala final: "Essas contas aparecem já, já,
  dentro de um triângulo."
- **Âncora:** um triângulo tem base de 8 centímetros; a ponta de cima fica 6 centímetros acima da base, bem em cima do
  ponto da base que está a 3 centímetros da ponta esquerda. Qual é a área dele?
- **Exposição:** (1) **Cortar pela altura:** a altura de 6 corta o triângulo em dois triângulos retângulos; o da
  esquerda é metade de um retângulo 3 × 6 = 18, isto é 18 ÷ 2 = 9; o da direita, metade de 5 × 6 = 30, isto é
  30 ÷ 2 = 15; 9 + 15 = 24. (2) **Completar o retângulo:** em volta, o retângulo 8 × 6 = 48; sobram fora dois triângulos,
  de 9 e de 15: 48 − 9 − 15 = 24, exatamente a metade. (3) **A fórmula:** 8 × 6 ÷ 2 = 24 centímetros quadrados.
  **Cuidado:** o lado inclinado não é a altura; a altura fica em pé, em ângulo reto com a base. **Incógnita variada (o
  caminho inverso):** um triângulo de 24 centímetros quadrados tem base 12; dobrando, 24 × 2 = 48 e 48 ÷ 12 = 4 de
  altura. **Segundo exemplo (altura de fora):** base de 4 e a ponta 6 acima de um ponto 3 à direita do fim da base: o
  retângulo 7 × 6 = 42, o triângulo grande 42 ÷ 2 = 21, menos o de fora 3 × 6 ÷ 2 = 9: 21 − 9 = 12, que é 4 × 6 ÷ 2.
- **Exploração (problema novo: um terreno triangular de base 10 metros; a ponta fica 4 metros acima do ponto da base a 7
  metros da ponta esquerda):** `ex-esquerda` "A altura corta o terreno em dois. Qual é a área do pedaço da esquerda?" →
  14 (método 1); `ex-fora-direita` "No retângulo de 10 por 4 em volta, qual é a área do pedaço de fora, à direita?" → 6
  (método 2); `ex-area` "Qual é a área do terreno?" → 20 (método 3); `ex-altura` "Outro terreno triangular, com a
  mesma base de 10 metros, tem 80 metros quadrados. Qual é a altura dele?" → 16 (caminho inverso).
- **Variação:** `v-base-9` (base 9, altura 6) → 27; `v-deitado` (um lado fica em pé, com 8 metros; a ponta oposta fica
  7 metros à direita dele) → 28; `v-lado-inclinado` (base 6, os outros dois lados com 5 cada, altura 4; a pergunta cita
  os três números) → 12; `v-quina` (base 12, altura 5, com a ponta bem em cima do fim da base: um canto reto) → 30;
  `v-base` (área 44, altura 4; qual é a base?) → 22; `v-regra` (múltipla escolha) "Num triângulo de base B e altura H,
  a área é" → "B × H ÷ 2" (alternativas a correta, "B × H", "B + H", "B × H ÷ 4", "2 × (B + H)").
- **Síntese:** quadro "triângulo = metade do retângulo: B × H ÷ 2" e "altura: em pé, da ponta à reta da base".
  `sv-base-14` (numérica) "Base 14 e altura 9: qual é a área?" → 63.
- **Saída:** `s-base-6` (base 6, altura 7) → 21; `s-obtuso` (base 6; a ponta 5 acima de um ponto 4 à direita do fim da
  base) → 15; `s-altura` (área 35, base 7; qual é a altura?) → 10.
- **Prática:**
  - `p-janela` (base, numérica): uma janela tem 6 vidros quadrados iguais, em 2 fileiras de 3. Um adesivo cobre metade de
    cada vidro de cima (um triângulo, cortado pela diagonal) e o vidro do meio de baixo inteiro. O adesivo tem 300
    centímetros quadrados. Quantos centímetros quadrados de vidro ficam sem adesivo? → 420;
  - `p-ladrilho` (variação, numérica): um ladrilho tem forma de losango; as duas diagonais, que se cruzam no meio em
    ângulo reto, medem 12 e 8 centímetros. Qual é a área do ladrilho? → 48;
  - `p-terreno` (extensão, numérica): um terreno retangular de 12 por 8 metros é dividido por duas cercas retas que saem
    do canto de baixo, à esquerda: uma vai até o lado direito, num ponto 3 metros acima do canto; a outra vai até um
    ponto do lado de cima. O pedaço junto ao lado esquerdo tem 6 metros quadrados a mais que o pedaço junto ao lado de
    baixo. Qual é a área do pedaço do meio? → 54.
- **Erros previstos:** `e-sem-metade` (conceito: base × altura sem dividir por 2; reação "O triângulo é metade do
  retângulo em volta: divida por 2."); `e-lado-inclinado` (leitura: usa o lado inclinado como altura; reação "A altura
  fica em pé, em ângulo reto com a base; o lado inclinado é mais comprido."); `e-base-com-a-parte-de-fora` (execução:
  usa como base o segmento até o pé da altura; reação "A base é só o lado do triângulo; o pedaço até o pé da altura fica
  de fora."); `e-inverso-sem-dobro` (execução: no caminho inverso, divide a área sem dobrar; reação "Para voltar da
  área, dobre antes: base vezes altura é o dobro da área.").
- **Referências** (lidas pelo planejador; as três da amostra de `areas-por-decomposicao`):
  - `ref-obmep-2019-n1-q4` (OBMEP, Nível 1, 2019, fase 1, Q4; "Só a estrutura: uma figura de quadrados iguais tem uma
    parte pintada feita de quadrados inteiros e de metades de quadrado; da área da parte pintada acha-se a de cada
    quadrado e a da outra parte") → `p-janela`. Na questão, um quadrado de 3 por 3 com o centro e quatro meios-cantos
    pintados; na aula, uma janela de 2 fileiras de 3, três metades em cima e um inteiro embaixo, e pede-se o que fica
    sem adesivo.
  - `ref-obm-2025-n1-q2` (OBM, Nível 1, 2025, Q2; "Só a estrutura: a área de um quadrilátero sai dos quatro triângulos
    que as diagonais formam") → `p-ladrilho`. Na questão, um quadrado de diagonal dada e uma equação para o lado; na
    aula, um losango de diagonais 12 e 8 e só a área.
  - `ref-obmep-2019-n1-q11` (OBMEP, Nível 1, 2019, fase 1, Q11; "Só a estrutura: um retângulo é dividido em dois
    triângulos e um quadrilátero por segmentos de um vértice; uma relação entre as áreas dos triângulos dá o que falta")
    → `p-terreno`. Na questão, um quadrado e "o dobro da área"; na aula, um terreno de 12 por 8 e "6 a mais".
- **Quadro:** "Problema" (`q-ancora-1` "base 8, altura 6 (pé a 3 da ponta)", `q-ancora-2` "24 centímetros quadrados",
  `q-inverso` "24 × 2 = 48; 48 ÷ 12 = 4", `q-exemplo-2` "7 × 6 ÷ 2 = 21; 21 − 9 = 12");
  "Três jeitos" (`q-cortar` "3 × 6 ÷ 2 = 9; 5 × 6 ÷ 2 = 15; 9 + 15 = 24", `q-completar` "8 × 6 = 48; 48 − 9 − 15 = 24",
  `q-formula` "8 × 6 ÷ 2 = 24", `q-cuidado` "lado inclinado não é altura"); "Variações" (`q-var-inclinado` "base 6,
  lados 5, altura 4: 6 × 4 ÷ 2", `q-var-quina` "canto reto: a altura é um lado"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `triangulo(base, pe, altura) -> [Ponto; 3]` = (0, 0), (base, 0), (pe, altura) (o `pe` pode passar de
`base`: altura de fora). Força bruta: `area_do_poligono` (decisão 3). Segundo caminho: o método da linha. Os erros são
regras: `e-sem-metade` não divide por 2; `e-lado-inclinado` usa o lado dado no lugar da altura; `e-base-com-a-parte-de-
fora` usa `pe` como base; `e-inverso-sem-dobro` faz área ÷ base. `janela(adesivo, metades, inteiros)` acha o vidro
por varredura de 1 a 1000 (o `v` com `metades × v ÷ 2 + inteiros × v == adesivo`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-3-vezes-6 / r-5-vezes-6 / r-30-por-2 | num | — | 18 / 30 / 15 | `Conta`; as três aparecem nas falas | — |
| ex-esquerda | num | base 10, pé 7, altura 4 | 14 | `area_do_poligono([(0,0), (7,0), (7,4)])`; método 7 × 4 ÷ 2 | 28 = 7 × 4 (e-sem-metade) |
| ex-fora-direita | num | idem | 6 | `area_do_poligono([(7,4), (10,4), (10,0)])`; método 3 × 4 ÷ 2 | 12 (e-sem-metade) |
| ex-area | num | idem | 20 | `area_do_poligono(triangulo(10, 7, 4))`; método 10 × 4 ÷ 2 | 40 (e-sem-metade) |
| ex-altura | num | base 10, área 80 | 16 | os h de 1 a 100 com `area_do_poligono(triangulo(10, 3, h)) == 80`: só [16]; método 80 × 2 ÷ 10 | 8 = 80 ÷ 10 (e-inverso-sem-dobro) |
| v-base-9 | num | 9, 6 | 27 | `triangulo(9, 4, 6)`; método 9 × 6 ÷ 2 | 54 (e-sem-metade) |
| v-deitado | num | lado em pé 8; ponta a 7 | 28 | `area_do_poligono([(0,0), (0,8), (7,3)])`; método 8 × 7 ÷ 2 | 56 (e-sem-metade) |
| v-lado-inclinado | num | base 6, lados 5 e 5, altura 4 | 12 | `triangulo(6, 3, 4)`, conferindo que os lados medem 5 (3² + 4² = 5², em inteiros); método 6 × 4 ÷ 2 | 15 = 6 × 5 ÷ 2 (e-lado-inclinado) |
| v-quina | num | 12, 5, canto reto | 30 | `triangulo(12, 12, 5)`; método 12 × 5 ÷ 2 | 60 (e-sem-metade) |
| v-base | num | área 44, altura 4 | 22 | os b de 1 a 100 com `area_do_poligono(triangulo(b, 1, 4)) == 44`: só [22]; método 44 × 2 ÷ 4 | 11 = 44 ÷ 4 (e-inverso-sem-dobro) |
| v-regra | ME | B, H | "B × H ÷ 2" | closures `fn(b, h) -> Numero` contra `area_do_poligono(triangulo(b, p, h))` para b, h de 1 a 12 e p de 0 a 15 (quando a área em dobro é par); só a correta acerta todas (`confere_formulas`) | "B × H" (e-sem-metade); "B + H", "B × H ÷ 4", "2 × (B + H)" (sem erro) |
| sv-base-14 | num | 14, 9 | 63 | `triangulo(14, 5, 9)`; método 14 × 9 ÷ 2 | 126 (e-sem-metade) |
| s-base-6 | num | 6, 7 | 21 | `triangulo(6, 2, 7)` | 42 (e-sem-metade) |
| s-obtuso | num | base 6; pé 4 além do fim; altura 5 | 15 | `triangulo(6, 10, 5)`; método 10 × 5 ÷ 2 − 4 × 5 ÷ 2 (o grande menos o de fora) | 25 = 10 × 5 ÷ 2 (e-base-com-a-parte-de-fora) |
| s-altura | num | área 35, base 7 | 10 | varredura como `ex-altura`: só [10]; método 35 × 2 ÷ 7 | 5 (e-inverso-sem-dobro) |
| p-janela | num | 2 × 3 vidros; 3 metades e 1 inteiro; 300 | 420 | `janela(300, 3, 1)` acha o vidro 120 por varredura; 6 × 120 − 300; método: 3 metades e 1 inteiro são 2,5 vidros, 300 × 2 ÷ 5 = 120 | 150 = 6 × 75 − 300, contando cada metade como vidro inteiro (e-sem-metade) |
| p-ladrilho | num | diagonais 12 e 8 | 48 | `area_do_poligono([(6,0), (12,4), (6,8), (0,4)])`; método 12 × 8 ÷ 2 | 96 (e-sem-metade) |
| p-terreno | num | 12 por 8; 3 acima; 6 a mais | 54 | os x de 1 a 12 com área de cima = área de baixo + 6, sendo baixo `area_do_poligono([(0,0), (12,0), (12,3)])` e cima `[(0,0), (0,8), (x,8)]`: só [6]; o meio é `area_do_poligono([(0,0), (12,3), (12,8), (6,8)])`; método 96 − 18 − 24 | 18 = 96 − 36 − 42, sem dividir os triângulos (e-sem-metade) |

Erros: 4 previstos e **17** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 17)`).
Contas da exposição conferidas (montadas com `format!` a partir de `area_do_poligono` e dos dados): "3 × 6 = 18",
"18 ÷ 2 = 9", "5 × 6 = 30", "30 ÷ 2 = 15", "9 + 15 = 24" (= a área da âncora), "8 × 6 = 48", "48 − 9 − 15 = 24",
"8 × 6 ÷ 2 = 24", "24 × 2 = 48", "48 ÷ 12 = 4" (= os h com área 24 e base 12), "7 × 6 = 42", "42 ÷ 2 = 21",
"3 × 6 ÷ 2 = 9", "21 − 9 = 12" (= `area_do_poligono(triangulo(4, 7, 6))`) e "4 × 6 ÷ 2 = 12". `questoes_reais`: o
quadrado de diagonal 2 da OBM 2025 Q2, com vértices (1,0), (2,1), (1,2), (0,1), tem `area_dobrada` 4 (área 2, e o lado
ao quadrado é 2), e os quatro triângulos das diagonais têm área 1/2 cada (dobro 1), sem citar nada disso na aula.

### Aula 2 — `cortar-e-completar`: "Cortar e completar: a área do que sobra"
- **topico:** "Áreas por decomposição: cortar, completar e tirar o que sobra".
- **plano:** central: a área de uma figura difícil é a de uma figura fácil em volta (retângulo, quadrado) menos os
  pedaços que sobram, ou a soma dos pedaços em que ela se corta; cada pedaço conta uma vez só. Difícil: esquecer a
  metade nos cantos triangulares; esquecer um canto; tomar o lado do quadrado inclinado como a diferença dos lados;
  contar duas vezes a parte sobreposta; achar que área igual é peça igual. Chave: desenhar o retângulo em volta,
  listar os pedaços de fora e conferir que cobrem tudo uma vez. Pré-requisito: aula `area-do-triangulo`.
- **Revisão:** `r-7-vezes-7` → 49; `r-3-vezes-4` → 12; `r-4-vezes-6` → 24. Fala final: "Essas contas aparecem num
  quadrado inclinado."
- **Âncora:** num quadrado de 7 por 7 centímetros, em cada lado marca-se um ponto a 3 centímetros de um canto, sempre
  girando no mesmo sentido; ligando os 4 pontos sai um quadrado inclinado. Qual é a área dele?
- **Exposição:** (1) **Completar e tirar:** o quadrado grande tem 7 × 7 = 49; cada canto de fora é um triângulo de lados
  3 e 4, com 3 × 4 ÷ 2 = 6; os quatro, 4 × 6 = 24; 49 − 24 = 25. (2) **Juntar os cantos:** dois cantos formam um
  retângulo 3 × 4 = 12; os dois retângulos, 2 × 12 = 24; 49 − 24 = 25. (3) **Por dentro:** o quadrado inclinado se corta
  em 4 triângulos iguais aos de fora (4 × 6 = 24) e um quadradinho no meio de lado 4 − 3 = 1; 24 + 1 = 25. **Cuidado:**
  o lado inclinado não é 7 − 3 = 4: se fosse, a área seria 4 × 4 = 16. **Incógnita variada (o caminho inverso):** se o
  quadrado inclinado tivesse 37, os cantos somariam 49 − 37 = 12, cada um 12 ÷ 4 = 3; o ponto estaria a 1 (ou a 6) do
  canto. **Segundo exemplo (figura em L):** um retângulo de 8 por 6 sem um canto de 3 por 2: 8 × 6 = 48, 3 × 2 = 6,
  48 − 6 = 42; cortando em dois, 8 × 4 = 32 e 5 × 2 = 10, 32 + 10 = 42.
- **Exploração (problema novo: um quadrado de 10 por 10, com os pontos a 2 do canto):** `ex-um-canto` "Qual é a área de
  um dos cantos de fora?" → 8 (método 1); `ex-inclinado` "Qual é a área do quadrado inclinado?" → 68 (método 1);
  `ex-dois-cantos` "Dois cantos de fora juntos formam um retângulo. Qual é a área dele?" → 16 (método 2); `ex-meio`
  "Cortando o quadrado inclinado por dentro, qual é a área do quadrado do meio?" → 36 (método 3).
- **Variação:** `v-ele` (retângulo de 9 por 5 sem um canto de 3 por 2) → 39; `v-tri` (num retângulo de 6 por 4, com
  cantos em (0,0) e (6,4), um triângulo tem pontas no canto de baixo à esquerda, no lado direito a 2 do chão e no lado
  de cima a 2 da esquerda; a pergunta diz as três posições em palavras) → 10; `v-sobreposicao` (dois quadrados de 5 por
  5 colados em cima um do outro, sobrepostos num quadradinho de 2 por 2; área coberta) → 46; `v-meio` (quadrado de 8 por
  8 com os pontos no meio dos lados) → 32; `v-canto` (um quadrado de 9 por 9 perdeu um canto quadrado e ficou com 72;
  qual é o lado do canto?) → 3; `v-regra` (múltipla escolha) "Num quadrado de lado L, com os pontos a D do canto, a
  área do quadrado inclinado é" → "L × L − 2 × D × (L − D)" (alternativas a correta, "L × L − 4 × D × (L − D)",
  "L × L − 3 × D × (L − D) ÷ 2", "(L − D) × (L − D)", "L × L − 4 × D × D").
- **Síntese:** quadro "área = figura em volta − pedaços de fora" e "cada pedaço conta uma vez". `sv-ele` (numérica)
  "Um retângulo de 12 por 5 sem um canto de 2 por 2: qual é a área?" → 56.
- **Saída:** `s-inclinado` (quadrado de 6 por 6, pontos a 1 do canto) → 26; `s-ele` (retângulo de 10 por 7 sem um canto
  de 4 por 3) → 58; `s-sobrepostos` (dois retângulos de 6 por 4 sobrepostos num quadradinho de 2 por 2) → 44.
- **Prática:**
  - `p-tapetes` (base, numérica): num chão quadrado, quatro tapetes iguais em forma de triângulo com ângulo reto, de
    lados 5 e 12 metros junto ao ângulo reto, foram postos girando em volta do centro; cobrem tudo menos um quadrado de
    7 por 7 no meio. Qual é a área do chão? → 169;
  - `p-cortinas` (variação, numérica): a janela de uma casinha de bonecas tem 30 por 20 centímetros. Uma cortina de 8
    centímetros de largura cobre a faixa da esquerda, de cima a baixo; outra, de 7, a da direita; uma persiana cobre os 5
    centímetros de cima, de ponta a ponta. Quantos centímetros quadrados da janela ficam descobertos? → 225;
  - `p-tabua` (extensão, múltipla escolha): a Bia quer cobrir uma tábua quadrada de 7 por 7 com quatro placas
    retangulares, sem sobrar nem sobrepor. Ela já tem placas de 7 por 2, 6 por 3 e 5 por 1. Qual deve ser a quarta? →
    "6 por 2" (alternativas "6 por 2", "4 por 3", "12 por 1", "5 por 2", "7 por 1").
- **Erros previstos:** `e-sem-metade` (conceito: canto triangular contado como retângulo; reação "Cada canto é um
  triângulo, metade de um retângulo: divida por 2."); `e-esquece-um-canto` (execução: tira só 3 cantos; reação "Conte
  os pedaços de fora um a um: há um em cada canto."); `e-lado-inclinado` (conceito: toma o lado inclinado como L − D;
  reação "O lado inclinado é maior que a diferença dos lados: ache a área por pedaços."); `e-conta-duas-vezes`
  (execução: soma a sobreposição duas vezes; reação "A parte de baixo de uma e de cima da outra foi contada duas vezes:
  tire uma."); `e-so-a-area` (conceito: escolhe a peça só pela área; reação "Área igual não basta: a peça tem de caber
  no buraco, com as medidas certas.").
- **Referências** (lidas pelo planejador; as três da amostra de `areas-por-decomposicao`):
  - `ref-obmep-2022-n1-f2-q4` (OBMEP, Nível 1, 2022, fase 2, Q4; "Só a estrutura: quatro triângulos retângulos iguais
    montam um quadrado com um buraco quadrado no meio; a área do quadrado é a dos triângulos mais a do buraco") →
    `p-tapetes`. Na questão, uma cartolina de 16 por 6 cortada em triângulos de lados 8 e 6, e pede-se o buraco e o lado;
    na aula, tapetes de lados 5 e 12 já no chão, o vão do meio dado, e pede-se a área do chão.
  - `ref-obmep-2022-n1-q13` (OBMEP, Nível 1, 2022, fase 1, Q13; "Só a estrutura: faixas que saem das bordas cobrem um
    retângulo e se sobrepõem nos cantos; a parte descoberta é o retângulo menos as faixas, sem contar duas vezes os
    cantos") → `p-cortinas`. Na questão, uma folha branca dobrada sobre uma cinzenta; na aula, cortinas e persiana numa
    janela, com as larguras dadas.
  - `ref-canguru-2025-e-q16` (Canguru de Matemática Brasil, Nível E, 2025, Q16; "Só a estrutura: três peças retangulares
    já usadas e um quadrado a montar; a quarta peça sai da área que falta e de onde ela cabe") → `p-tabua`. Na questão,
    um quadrado de 6 com peças de 2 por 4, 2 por 5 e 1 por 6 (desenhadas); na aula, um de 7 com 7 por 2, 6 por 3 e 5
    por 1, em palavras, e a resposta é outra (6 por 2).
- **Quadro:** "Problema" (`q-ancora-1` "quadrado 7 × 7, pontos a 3", `q-ancora-2` "25", `q-inverso` "49 − 37 = 12;
  12 ÷ 4 = 3 → a 1 do canto", `q-exemplo-2` "48 − 6 = 42; 32 + 10 = 42"); "Três jeitos" (`q-tirar` "3 × 4 ÷ 2 = 6;
  49 − 24 = 25", `q-juntar` "2 × 12 = 24; 49 − 24 = 25", `q-dentro` "4 × 6 + 1 = 25", `q-cuidado` "lado ≠ 7 − 3: 16 não");
  "Variações" (`q-var-sobre` "25 + 25 − 4 = 46", `q-var-meio` "pontos no meio: metade, 32"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula: `inclinado(l, d) -> [Ponto; 4]` = (d, 0), (l, d), (l − d, l), (0, l − d);
`ele(l, a, cl, ca) -> Vec<Ponto>` (retângulo `l` por `a` sem o canto de cima à direita, `cl` por `ca`);
`coberta(retangulos: &[(i64, i64, i64, i64)]) -> i64` conta as casas unitárias cobertas por ao menos um retângulo
(força bruta da sobreposição; o método é a soma menos a parte comum); `cobre(lado, pecas) -> bool` tenta, com retrocesso
na primeira casa vazia e as duas posições de cada peça, cobrir o quadrado sem sobrar nem sobrepor. Força bruta das áreas:
`area_do_poligono`. `e-esquece-um-canto` tira 3 cantos; `e-lado-inclinado` faz (l − d)².

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-7-vezes-7 / r-3-vezes-4 / r-4-vezes-6 | num | — | 49 / 12 / 24 | `Conta`; aparecem nas falas | — |
| ex-um-canto | num | 10, a 2 | 8 | `area_do_poligono([(0,0), (2,0), (0,8)])`; método 2 × 8 ÷ 2 | 16 (e-sem-metade) |
| ex-inclinado | num | 10, a 2 | 68 | `area_do_poligono(inclinado(10, 2))`; método 100 − 4 × 8 | 36 = 100 − 4 × 16 (e-sem-metade); 76 = 100 − 3 × 8 (e-esquece-um-canto); 64 = 8 × 8 (e-lado-inclinado) |
| ex-dois-cantos | num | 10, a 2 | 16 | dois cantos colados pela hipotenusa: `area_do_poligono` do retângulo 2 por 8 = 2 × `area` do canto; método 2 × 8 | — |
| ex-meio | num | 10, a 2 | 36 | `area_do_poligono(inclinado(10, 2))` − 4 × canto; método (8 − 2) × (8 − 2) | — |
| v-ele | num | 9 por 5 sem 3 por 2 | 39 | `area_do_poligono(ele(9, 5, 3, 2))`; método 45 − 6 | — |
| v-tri | num | 6 por 4; (0,0), (6,2), (2,4) | 10 | `area_do_poligono([(0,0), (6,2), (2,4)])`; método 24 − 6 − 4 − 4 | — |
| v-sobreposicao | num | dois 5 por 5; 2 por 2 | 46 | `coberta(&[(0,0,5,5), (3,3,8,8)])`; método 25 + 25 − 4 | 50 = 25 + 25 (e-conta-duas-vezes) |
| v-meio | num | 8, a 4 | 32 | `area_do_poligono(inclinado(8, 4))`; método 64 − 4 × 8 | 0 = 64 − 4 × 16 (e-sem-metade); 40 = 64 − 3 × 8 (e-esquece-um-canto); 16 = 4 × 4 (e-lado-inclinado) |
| v-canto | num | 9 por 9 → 72 | 3 | os c de 1 a 8 com `area_do_poligono(ele(9, 9, c, c)) == 72`: só [3]; método 81 − 72 = 9 = 3 × 3 | — |
| v-regra | ME | L, D | "L × L − 2 × D × (L − D)" | closures `fn(l, d) -> i64` contra `area_do_poligono(inclinado(l, d))` para l de 3 a 12 e d de 1 a l − 1; só a correta acerta todos (`confere_formulas`) | "L × L − 4 × D × (L − D)" (e-sem-metade); "L × L − 3 × D × (L − D) ÷ 2" (e-esquece-um-canto); "(L − D) × (L − D)" (e-lado-inclinado); "L × L − 4 × D × D" (sem erro) |
| sv-ele | num | 12 por 5 sem 2 por 2 | 56 | `area_do_poligono(ele(12, 5, 2, 2))`; método 60 − 4 | — |
| s-inclinado | num | 6, a 1 | 26 | `area_do_poligono(inclinado(6, 1))`; método 36 − 4 × 5 ÷ 2 | 16 = 36 − 4 × 5 (e-sem-metade); 25 = 5 × 5 (e-lado-inclinado) |
| s-ele | num | 10 por 7 sem 4 por 3 | 58 | `area_do_poligono(ele(10, 7, 4, 3))`; método 70 − 12 | — |
| s-sobrepostos | num | dois 6 por 4; 2 por 2 | 44 | `coberta(&[(0,0,6,4), (4,2,10,6)])`; método 24 + 24 − 4 | 48 (e-conta-duas-vezes) |
| p-tapetes | num | lados 5 e 12; vão 7 por 7 | 169 | `area_do_poligono([(0,−5), (12,0), (7,12), (−5,7)])`, conferindo que o vão [0, 7]² fica de fora; método 4 × 30 + 49 | 289 = 4 × 60 + 49 (e-sem-metade) |
| p-cortinas | num | 30 por 20; 8, 7 e 5 | 225 | 600 − `coberta(&[(0,0,8,20), (23,0,30,20), (0,15,30,20)])`; método 600 − 160 − 140 − 150 + 40 + 35 | 150 = 600 − 160 − 140 − 150 (e-conta-duas-vezes) |
| p-tabua | ME | 7 por 7; 7 por 2, 6 por 3, 5 por 1 | "6 por 2" | cada alternativa é um par; serve se `cobre(7, &[(7,2), (6,3), (5,1), par])`; só a correta (`confere_formulas`); a varredura de todas as peças de 1 a 7 dá só (6, 2) | "4 por 3" e "12 por 1", com a área 12 que falta (e-so-a-area); "5 por 2", "7 por 1" (sem erro) |

Erros: 5 previstos e **18** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 18)`).
Contas da exposição conferidas: "7 × 7 = 49", "3 × 4 ÷ 2 = 6", "4 × 6 = 24", "49 − 24 = 25" (= `area_do_poligono(
inclinado(7, 3))`), "3 × 4 = 12", "2 × 12 = 24", "4 − 3 = 1", "24 + 1 = 25", "7 − 3 = 4", "4 × 4 = 16",
"49 − 37 = 12", "12 ÷ 4 = 3" (com os d de `inclinado(7, d)` de área 37 iguais a [1, 6]), "8 × 6 = 48", "3 × 2 = 6",
"48 − 6 = 42" (= `area_do_poligono(ele(8, 6, 3, 2))`), "8 × 4 = 32", "5 × 2 = 10" e "32 + 10 = 42". `questoes_reais`:
na OBMEP 2022 F2 Q4, os triângulos de 8 por 6 montam o quadrado `[(0,−6), (8,0), (2,8), (−6,2)]` de área 100 (lado 10)
com o buraco de 4; na Canguru 2025 Q16, `cobre(6, &[(4,2), (5,2), (6,1), par])` só vale para (3, 4), sem citar nada
disso na aula.

### Aula 3 — `pilhas-de-cubos`: "Pilhas de cubos: colunas, camadas e o que falta"
- **topico:** "Visão espacial: pilhas de cubos, vistas e o que falta para um bloco".
- **plano:** central: os cubos de uma pilha se contam por colunas (soma das alturas), por camadas (andar por andar) ou
  pelo bloco em volta menos o que falta; a vista de frente mostra, em cada coluna, só a altura maior. Difícil: contar só
  os cubos que aparecem; tomar a vista como o total; somar a coluna na vista; responder o que falta em vez do total;
  achar que duas vistas decidem a pilha. Chave: escrever a altura de cada coluna no mapa visto de cima. Pré-requisito:
  aula `perimetro-e-area` (bloco 10). Não confundir com `pilhas-e-camadas` (bloco 11), que é sobre papéis sobrepostos.
- **Revisão:** `r-3-mais-2-mais-1` → 6; `r-2-mais-2-mais-1` → 5; `r-3-vezes-3-vezes-3` → 27. Fala final: "Essas contas
  aparecem numa pilha de cubos."
- **Âncora:** sobre um tabuleiro de 3 por 3 há pilhas de cubos iguais. Na fileira de trás, as alturas são 3, 2 e 1; na
  do meio, 2, 2 e 1; na da frente, 1, 1 e 0. Quantos cubos há?
- **Exposição:** (1) **Colunas:** fileira de trás 3 + 2 + 1 = 6; do meio 2 + 2 + 1 = 5; da frente 1 + 1 + 0 = 2;
  6 + 5 + 2 = 13. (2) **Camadas:** no 1º andar, 8 cubos (as casas ocupadas); no 2º, 4; no 3º, 1: 8 + 4 + 1 = 13. (3) **O
  bloco menos o que falta:** o bloco de 3 por 3 por 3 tem 3 × 3 × 3 = 27; faltam 14 cubos; 27 − 14 = 13. **Cuidado:** de
  fora você não vê todos; os escondidos também contam. **Incógnita variada (a vista):** de frente, em cada coluna aparece
  só a mais alta: 3, 2 e 1; a vista tem 3 + 2 + 1 = 6 quadradinhos, menos que os 13 cubos. **Segundo exemplo (escada):**
  quatro degraus de alturas 1, 2, 3 e 4, com 2 cubos de fundo: por camadas, 8 + 6 + 4 + 2 = 20.
- **Exploração (problema novo: pilhas sobre 2 fileiras de 3 casas; atrás, 4, 3 e 1; na frente, 2, 0 e 1):** `ex-total`
  "Quantos cubos há?" → 11 (método 1); `ex-terceiro-andar` "Quantos cubos estão no terceiro andar?" → 2 (método 2);
  `ex-faltam` "Quantos cubos faltam para completar um bloco de 2 por 3 por 4?" → 13 (método 3); `ex-vista-de-frente`
  "Quantos quadradinhos tem a vista de frente?" → 8 (a vista).
- **Variação:** `v-padrao` (2 por 2: atrás 5 e 3; na frente 2 e 6) → 16; `v-piramide` (uma camada de 3 por 3, em cima
  uma de 2 por 2 encostada num canto, e em cima um cubo) → 14; `v-vistas-nao-bastam` (múltipla escolha: sobre 2 por 2,
  a vista de frente mostra duas colunas de altura 2, e a de lado também; dá para saber quantos cubos há?) → "Não: pode
  ter de 4 a 8 cubos" (alternativas a correta, "Sim: 8 cubos", "Sim: 4 cubos", "Sim: 6 cubos", "Não: pode ter de 2 a 4
  cubos"); `v-cheio` (3 por 4, todas as colunas com 2) → 24; `v-altura` (2 por 3, todas as colunas iguais, 24 cubos; qual
  é a altura?) → 4; `v-regra` (múltipla escolha) "Uma pilha cabe num bloco de L por C por H, e faltam F cubos para
  completá-lo. Quantos cubos ela tem?" → "L × C × H − F" (alternativas a correta, "L × C × H + F", "L × C − F",
  "L × C × H", "(L + C) × H − F").
- **Síntese:** quadro "total = soma das alturas = soma das camadas" e "vista: a mais alta de cada coluna".
  `sv-bloco` (numérica) "De um bloco de 3 por 3 por 3 tiraram 4 cubos. Quantos sobraram?" → 23.
- **Saída:** `s-colunas` (atrás 1, 4 e 2; na frente 3, 0 e 5) → 15; `s-andares` (uma fileira de alturas 4, 2, 5 e 1;
  quantos cubos no segundo andar?) → 3; `s-vista` (atrás 1 e 4; na frente 3 e 2; quantos quadradinhos na vista de
  frente?) → 7.
- **Prática:**
  - `p-tres-vistas` (base, numérica): sobre 2 fileiras de 3 casas, todas ocupadas; de frente, as colunas têm alturas 2,
    3 e 1; de lado, a fileira da frente tem altura 1 e a de trás, 3. Quantos cubos há? → 9;
  - `p-maquete` (variação, numérica): uma maquete tem 3 fileiras de 4 prédios; da esquerda para a direita, as alturas
    são 2, 5, 3, 1; 4, 1, 6, 2; e 3, 6, 2, 5. Olhando pelo lado direito, um prédio fica escondido se algum prédio mais
    à direita na mesma fileira é tão alto quanto ele ou mais. Quantos ficam escondidos? → 5;
  - `p-sem-tinta` (extensão, numérica): um cubo de 5 por 5 por 5, montado com cubinhos, foi pintado por fora. Quantos
    cubinhos ficaram sem nenhuma face pintada? → 27.
- **Erros previstos:** `e-esquece-escondidos` (conceito: conta só o que se vê de cima, um por casa ocupada; reação "Há
  cubos escondidos embaixo dos de cima: some a altura de cada coluna."); `e-vista-e-total` (conceito: toma a vista de
  frente como o total; reação "A vista mostra só a coluna mais alta; atrás dela pode haver mais cubos.");
  `e-soma-a-coluna` (execução: na vista, soma as alturas da coluna; reação "Na vista, um cubo tampa o de trás: fica só
  a altura maior."); `e-falta-e-total` (leitura: responde o outro número, o que falta ou o total; reação "Leia de novo o
  que se pede: os cubos que há ou os que faltam?"); `e-vistas-decidem` (conceito: acha que as vistas decidem a pilha;
  reação "Vistas iguais podem vir de pilhas diferentes; teste mais de uma montagem.").
- **Referências** (lidas pelo planejador; as três da amostra de `visao-espacial`):
  - `ref-obmep-2024-n1-q20` (OBMEP, Nível 1, 2024, fase 1, Q20; "Só a estrutura: vistas de um sólido de cubos iguais
    dão a altura de cada coluna, e conta-se o total") → `p-tres-vistas`. Na questão, três vistas desenhadas; na aula,
    a vista de cima dita (tudo ocupado) e as alturas de frente e de lado em palavras.
  - `ref-canguru-2026-e-q17` (Canguru de Matemática Brasil, Nível E, 2026, Q17; "Só a estrutura: torres de alturas
    dadas num quadriculado; olhando de um lado, uma torre some atrás de outra maior") → `p-maquete`. Na questão, 4 por 4,
    olhando de frente, e contam-se as visíveis; na aula, 3 fileiras de 4 olhando pela direita, a regra do empate dita, e
    contam-se as escondidas.
  - `ref-opm-2021-q7` (OPM, Categoria do 6º ano, 2021, Q7; "Só a estrutura: num cubo de n por n por n feito de cubinhos,
    os de dentro, (n − 2) × (n − 2) × (n − 2), não aparecem") → `p-sem-tinta`. Na questão, cubinhos com faces de duas
    cores e a moldura do cubo maior; na aula, só os cubinhos sem tinta de um cubo de 5.
- **Quadro:** "Problema" (`q-ancora-1` "trás 3 2 1 / meio 2 2 1 / frente 1 1 0", `q-ancora-2` "13", `q-inverso` "vista:
  3 + 2 + 1 = 6", `q-exemplo-2` "escada: 8 + 6 + 4 + 2 = 20"); "Três jeitos" (`q-colunas` "6 + 5 + 2 = 13", `q-camadas`
  "8 + 4 + 1 = 13", `q-bloco` "27 − 14 = 13", `q-cuidado` "escondidos contam"); "Variações" (`q-var-vistas` "mesmas
  vistas: de 4 a 8", `q-var-cheio` "bloco cheio: 3 × 4 × 2"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `type Cubo = (i64, i64, i64)`; `cubos(alturas: &[&[i64]]) -> BTreeSet<Cubo>` (fileiras de trás para
a frente); `vista_de_frente(c) -> usize` = número de pares (coluna, andar) distintos; `vista_de_lado(c)` = pares
(fileira, andar); `camada(c, k)` = cubos com andar k; `de_cima(c)` = casas ocupadas. `com_vistas(fileiras, colunas,
max, frente, lado) -> BTreeSet<usize>` varre os mapas de alturas com `tuplas(&[max + 1; n])` e devolve os totais dos que
têm as vistas pedidas. `escondidos(fileiras)`: um prédio está escondido se **cada** cubo dele tem, na mesma fileira e
no mesmo andar, um cubo mais à direita (força bruta nos cubos; o método é "algum à direita ≥"). `sem_tinta(n)`: cubinhos
de n³ sem nenhuma coordenada 0 ou n − 1. Os erros são regras: `e-esquece-escondidos` = `de_cima`; `e-vista-e-total` =
`vista_de_frente`; `e-soma-a-coluna` = soma das alturas de cada coluna de frente; `e-falta-e-total` = o outro número.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-3-mais-2-mais-1 / r-2-mais-2-mais-1 / r-3-vezes-3-vezes-3 | num | — | 6 / 5 / 27 | `Conta`; aparecem nas falas | — |
| ex-total | num | 4 3 1 / 2 0 1 | 11 | `cubos(..).len()`; método soma das alturas | 5 = `de_cima` (e-esquece-escondidos); 8 = `vista_de_frente` (e-vista-e-total); 13 = 24 − 11 (e-falta-e-total) |
| ex-terceiro-andar | num | idem | 2 | `camada(c, 3)`; método colunas com altura ≥ 3 | — |
| ex-faltam | num | idem; bloco 2 × 3 × 4 | 13 | cubos do bloco fora de `c`; método 24 − 11 | 11 = o total (e-falta-e-total) |
| ex-vista-de-frente | num | idem | 8 | `vista_de_frente`; método 4 + 3 + 1 (as maiores) | 11 = 6 + 3 + 2 (e-soma-a-coluna) |
| v-padrao | num | 5 3 / 2 6 | 16 | `cubos(..).len()` | 4 (e-esquece-escondidos) |
| v-piramide | num | 3 × 3, 2 × 2, 1 | 14 | `cubos(&[&[3,2,1], &[2,2,1], &[1,1,1]]).len()`; método 9 + 4 + 1 | 9 (e-esquece-escondidos); 6 = `vista_de_frente` (e-vista-e-total) |
| v-vistas-nao-bastam | ME | 2 × 2; frente 2 2; lado 2 2 | "Não: pode ter de 4 a 8 cubos" | `com_vistas(2, 2, 2, [2,2], [2,2])` = {4, 5, 6, 7, 8}; cada alternativa é `Option<conjunto>`; só a correta bate (`confere_formulas`) | "Sim: 8 cubos" e "Sim: 4 cubos" (e-vistas-decidem); "Sim: 6 cubos", "Não: pode ter de 2 a 4 cubos" (sem erro) |
| v-cheio | num | 3 × 4, altura 2 | 24 | `cubos` de 3 fileiras de [2; 4]; método 3 × 4 × 2 | — |
| v-altura | num | 2 × 3; 24 | 4 | os h de 1 a 24 com `cubos` de [h; 3] em 2 fileiras com 24: só [4]; método 24 ÷ 6 | — |
| v-regra | ME | L, C, H, F | "L × C × H − F" | closures contra pilhas de `tuplas` (2 × 2, alturas até 3; o bloco e o F de cada uma); só a correta acerta todas (`confere_formulas`) | — (as quatro erradas sem erro) |
| sv-bloco | num | 3 × 3 × 3 − 4 | 23 | bloco de 27 menos 4 cubos de cima (um conjunto); método 27 − 4 | 4 (e-falta-e-total) |
| s-colunas | num | 1 4 2 / 3 0 5 | 15 | `cubos(..).len()` | 5 (e-esquece-escondidos); 12 = `vista_de_frente` (e-vista-e-total) |
| s-andares | num | 4 2 5 1 | 3 | `camada(c, 2)` | — |
| s-vista | num | 1 4 / 3 2 | 7 | `vista_de_frente`; método 3 + 4 | 10 = 4 + 6 (e-soma-a-coluna) |
| p-tres-vistas | num | 2 × 3 ocupado; frente 2 3 1; lado 1 e 3 | 9 | `so_um(com_vistas(..) com todas as casas ≥ 1)`; método frente toda 1, trás 2 3 1 | 6 (e-esquece-escondidos) |
| p-maquete | num | 2 5 3 1 / 4 1 6 2 / 3 6 2 5 | 5 | `escondidos`; método "algum à direita ≥" | — |
| p-sem-tinta | num | 5 × 5 × 5 | 27 | `sem_tinta(5)`; método 3 × 3 × 3 | — |

Erros: 5 previstos e **15** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 15)`).
Contas da exposição conferidas (a partir de `cubos` da âncora): "3 + 2 + 1 = 6", "2 + 2 + 1 = 5", "1 + 1 + 0 = 2",
"6 + 5 + 2 = 13" (= `len`), "8 + 4 + 1 = 13" (= as três `camada`), "3 × 3 × 3 = 27", "27 − 14 = 13" (14 = cubos do
bloco fora da pilha), a vista "3 + 2 + 1 = 6" (= `vista_de_frente`) e "8 + 6 + 4 + 2 = 20" (= `len` da escada).
`questoes_reais`: no cubo de 4 da OPM 2021 Q7, os cubinhos com 0, 1, 2 e 3 faces de fora são 8, 24, 24 e 8, e a moldura
(2 ou 3 faces de fora) tem 12 × 4 − 16 = 32, sem citar nada disso na aula.

### Aula 4 — `planificacoes-e-dados`: "Planificações e dados: faces opostas"
- **topico:** "Visão espacial: planificações do cubo e dados".
- **plano:** central: numa planificação com uma fileira de 4 casas, as faces opostas são as que pulam uma na fileira, e
  as duas abas (uma de cada lado da fileira) são opostas entre si; faces que se encostam na planificação nunca são
  opostas. No dado comum, as opostas somam 7 e as seis faces somam 21. Difícil: tomar faces lado a lado como opostas;
  achar que as pontas da fileira são opostas; esquecer a face de baixo; num canto, escolher duas faces opostas;
  responder a face oposta em vez da pedida. Chave: pular uma na fileira; montar o cubo na cabeça a partir de uma base;
  eliminar as 4 vizinhas. Pré-requisito: aula `pilhas-de-cubos` e `girar-e-espelhar` (bloco 11).
- **Revisão:** `r-soma-de-1-a-6` "Quanto é 1 + 2 + 3 + 4 + 5 + 6?" → 21; `r-21-menos-7` → 14; `r-7-menos-2` → 5. Fala
  final: "Essas contas aparecem num dado."
- **Âncora:** uma planificação de cubo tem uma fileira de 4 casas com 1, 2, 6 e 5; o 3 fica em cima do 2 e o 4 embaixo
  do 6. Montado o cubo, que número fica oposto ao 3?
- **Exposição:** (1) **Pular uma:** na fileira, o 1 é oposto ao 6 e o 2 ao 5; sobram o 3 e o 4, as duas abas, opostas
  entre si. (2) **Montar:** com o 2 como base, o 1 e o 6 sobem dos lados, o 5 dobra e vira o teto, e as abas fecham a
  frente e o fundo: o 4 fica de frente para o 3. (3) **Eliminar:** o 3 encosta no 2 e, ao fechar, no 1, no 6 e no 5; o
  único que não encosta é o 4. **Cuidado:** o 1 e o 5 estão nas pontas da fileira, mas se encostam ao fechar: não são
  opostos. **Incógnita variada:** as duas abas são opostas mesmo em colunas diferentes (o 3 está sobre o 2, o 4 sob o 6).
  **Segundo exemplo (dado comum):** opostas somam 7, e 1 + 2 + 3 + 4 + 5 + 6 = 21; com o 2 em cima, embaixo fica
  7 − 2 = 5, e os quatro lados somam 21 − 2 − 5 = 14.
- **Exploração (problema novo: planificação com a fileira 2, 6, 3, 1; o 4 em cima do 6 e o 5 embaixo do 6):**
  `ex-oposto-do-2` → 3 (método 1); `ex-oposto-do-4` → 5 (método 2); `ex-lados` "Montado, o cubo fica na mesa com o 2 em
  cima. Quanto somam as quatro faces dos lados?" → 16 (método 3 e a soma 21); `ex-canto` "Qual é a menor soma das três
  faces que se encontram num canto do cubo?" → 7.
- **Variação:** `v-cruz` (fileira 3, 5, 4, 2; o 1 em cima e o 6 embaixo do terceiro; oposto do 5) → 2; `v-escada`
  (planificação em escada: 1 e 2 lado a lado; embaixo do 2, o 3, e à direita do 3, o 4; embaixo do 4, o 5, e à direita
  do 5, o 6; oposto do 1) → 4; `v-pontas` (fileira 2, 4, 5, 3; o 1 em cima e o 6 embaixo do segundo; oposto do 3) → 4;
  `v-tampas-nas-pontas` (fileira 1, 2, 3, 4; o 5 em cima do primeiro e o 6 embaixo do quarto; oposto do 5) → 6;
  `v-mesa` (dado comum na mesa; as cinco faces à mostra somam 17; que número está embaixo?) → 4; `v-regra` (múltipla
  escolha) "Um dado comum está na mesa com o número N em cima. As quatro faces dos lados somam" → "Sempre 14"
  (alternativas a correta, "21 − N", "21 − 2 × N", "7 + N", "14 − N").
- **Síntese:** quadro "fileira de 4: pule uma; as duas abas são opostas" e "dado comum: opostas somam 7; tudo soma 21".
  `sv-cinco-a-mostra` (numérica) "Um dado comum está na mesa com o 5 em cima. Quanto somam as cinco faces à mostra?" →
  19.
- **Saída:** `s-oposto` (fileira 6, 2, 1, 5; o 3 em cima e o 4 embaixo do terceiro; oposto do 6) → 1; `s-mesa` (dado
  comum na mesa; as cinco à mostra somam 20; que número está em cima?) → 6; `s-canto` (um cubo com 1 oposto ao 2, 3 ao 4
  e 5 ao 6; menor soma das três faces de um canto) → 9.
- **Prática:**
  - `p-fotos` (base, múltipla escolha): um cubo tem cada face de uma cor: azul, verde, roxa, preta, branca e cinza. Numa
    foto, a face de cima é azul, a da frente é verde e a da direita é roxa. Noutra, a de cima é azul, a da frente é
    preta e a da direita é branca. Que cor fica oposta à verde? → "A preta" (alternativas "A preta", "A cinza", "A
    roxa", "A branca", "A azul");
  - `p-quatro-dados` (variação, numérica): quatro dados iguais foram montados com a planificação de fileira 1, 3, 2, 6,
    com o 4 em cima do 3 e o 5 embaixo do 2. Eles formam um bloco de 2 por 2 sobre a mesa. Qual é a menor soma possível
    das faces à mostra (as de cima e as dos lados de fora)? → 32;
  - `p-pilha-dados` (extensão, numérica): quatro dados comuns estão empilhados; cada par de faces encostadas soma 8. Na
    frente do terceiro dado, contando de baixo, aparece o 4. Que número está encostado na mesa? → 3.
- **Erros previstos:** `e-lado-a-lado` (conceito: toma faces que se encostam como opostas; reação "Faces que se
  encostam, na planificação ou na foto, não são opostas."); `e-pontas-opostas` (conceito: toma as pontas da fileira como
  opostas; reação "As pontas da fileira de 4 se encostam ao fechar; opostas são as que pulam uma."); `e-esquece-a-de-
  baixo` (execução: tira só a de cima do 21; reação "A face de baixo também sai da soma: é a oposta da de cima.");
  `e-ignora-opostas` (conceito: num canto, junta faces opostas; reação "Num canto se encontram três faces vizinhas; duas
  opostas nunca se encontram."); `e-oposta-em-vez-da-face` (leitura: responde a oposta da face pedida; reação "Confira
  qual face a pergunta pede: a que você achou ou a oposta a ela?").
- **Referências** (lidas pelo planejador; as três da amostra de `visao-espacial`):
  - `ref-obmep-2019-n1-q9` (OBMEP, Nível 1, 2019, fase 1, Q9; "Só a estrutura: duas vistas do mesmo cubo, com uma face
    em comum, mostram vizinhas de faces diferentes; acha-se a oposta de uma face") → `p-fotos`. Na questão, letras nas
    faces e duas vistas desenhadas; na aula, cores, duas fotos ditas em palavras e a pergunta sobre outra face.
  - `ref-obmep-2022-n1-q16` (OBMEP, Nível 1, 2022, fase 1, Q16; "Só a estrutura: dados iguais montados de uma
    planificação formam um bloco; para a menor soma à mostra, em cada dado aparecem três faces vizinhas, e opostas não
    se encontram") → `p-quatro-dados`. Na questão, oito dados num cubo de 2 por 2 por 2; na aula, quatro dados num bloco
    de 2 por 2 apoiado na mesa.
  - `ref-obmep-2024-n1-q18` (OBMEP, Nível 1, 2024, fase 1, Q18; "Só a estrutura: dados comuns empilhados com faces
    encostadas de soma fixa; um número visível na lateral decide a pilha") → `p-pilha-dados`. Na questão, três dados,
    soma 5, o 1 no dado de baixo e pede-se o topo; na aula, quatro dados, soma 8, o 4 no terceiro e pede-se a face na
    mesa.
- **Quadro:** "Problema" (`q-ancora-1` "fileira 1 2 6 5; 3 sobre o 2; 4 sob o 6", `q-ancora-2` "oposto do 3: 4",
  `q-inverso` "abas: sempre opostas", `q-exemplo-2` "2 em cima: 21 − 2 − 5 = 14"); "Três jeitos" (`q-pular` "1–6, 2–5,
  3–4", `q-montar` "base 2: teto 5; 3 e 4 frente e fundo", `q-eliminar` "vizinhas do 3: 2, 1, 6, 5", `q-cuidado` "pontas
  da fileira se encostam"); "Variações" (`q-var-pontas` "2 4 5 3: 2–5, 4–3", `q-var-mesa` "17 → embaixo 21 − 17 = 4");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `montar_cubo` (decisão 5); `fileira(numeros, aba_de_cima: (coluna, n), aba_de_baixo: (coluna, n))`
monta as casas; `oposto(m, n)`; `cantos(opostos) -> Vec<[i64; 3]>` (as trincas de faces duas a duas não opostas, isto é
que se encontram num canto, conferidas pela orientação de `montar_cubo`); `rotacoes() -> Vec<[usize; 6]>` (as 24
posições do cubo, geradas por quartos de volta em dois eixos); `cor_oposta(fotos)` varre as 720 maneiras (`permutacoes`
das 6 cores nas faces) e guarda as que mostram as duas fotos em alguma rotação (com a mão certa: frente, direita e cima
na ordem do relógio), e devolve as opostas da verde; `pilha(n, soma, (dado, visivel)) -> BTreeSet<i64>` varre a face de
baixo do 1º dado e devolve as faces da mesa possíveis. Os erros são regras: `e-lado-a-lado` = uma vizinha na
planificação ou na foto; `e-pontas-opostas` = a outra ponta da fileira; `e-esquece-a-de-baixo` = 21 − cima;
`e-ignora-opostas` = as três menores sem olhar opostas; `e-oposta-em-vez-da-face` = 7 − a resposta.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-soma-de-1-a-6 / r-21-menos-7 / r-7-menos-2 | num | — | 21 / 14 / 5 | `Conta`; aparecem nas falas | — |
| ex-oposto-do-2 | num | 2 6 3 1; 4 e 5 no 6 | 3 | `oposto(montar_cubo(..), 2)`; método pular uma | 6 (e-lado-a-lado) |
| ex-oposto-do-4 | num | idem | 5 | `oposto(.., 4)`; método as abas | 6 (e-lado-a-lado) |
| ex-lados | num | idem; 2 em cima | 16 | as 4 faces que não são o 2 nem `oposto(2)`, somadas; método 21 − 2 − 3 | 19 = 21 − 2 (e-esquece-a-de-baixo) |
| ex-canto | num | idem | 7 | mínimo de `cantos`; método 1 + 2 + 4 | 6 = 1 + 2 + 3 (e-ignora-opostas) |
| v-cruz | num | 3 5 4 2; 1 e 6 no 3º | 2 | `oposto(.., 5)` | — |
| v-escada | num | escada 2-2-2 | 4 | `oposto(montar_cubo(escada), 1)` | 2 (e-lado-a-lado) |
| v-pontas | num | 2 4 5 3; 1 e 6 no 2º | 4 | `oposto(.., 3)` | 2 = a outra ponta (e-pontas-opostas) |
| v-tampas-nas-pontas | num | 1 2 3 4; 5 no 1º, 6 no 4º | 6 | `oposto(.., 5)` | 1 = a casa onde o 5 encosta (e-lado-a-lado) |
| v-mesa | num | à mostra 17 | 4 | as faces de 1 a 6 com 21 − f = 17: só [4]; método 21 − 17 | 3 = 7 − 4 (e-oposta-em-vez-da-face) |
| v-regra | ME | N | "Sempre 14" | closures `fn(n) -> i64` contra a soma dos lados do dado comum para n de 1 a 6; só a correta acerta todas (`confere_formulas`) | "21 − N" (e-esquece-a-de-baixo); "21 − 2 × N", "7 + N", "14 − N" (sem erro) |
| sv-cinco-a-mostra | num | 5 em cima | 19 | 21 − `oposto` (dado comum); método 21 − 2 | — |
| s-oposto | num | 6 2 1 5; 3 e 4 no 3º | 1 | `oposto(.., 6)` | 2 (e-lado-a-lado) |
| s-mesa | num | à mostra 20 | 6 | a de baixo é 21 − 20 = 1 por varredura; a de cima, `oposto(1)` | 1 = a de baixo (e-oposta-em-vez-da-face) |
| s-canto | num | 1–2, 3–4, 5–6 | 9 | mínimo de `cantos`; método 1 + 3 + 5 | 6 = 1 + 2 + 3 (e-ignora-opostas) |
| p-fotos | ME | duas fotos | "A preta" | `cor_oposta` = {preta}; só a correta (`confere_formulas`) | "A roxa", vizinha na foto (e-lado-a-lado); "A cinza", "A branca", "A azul" (sem erro) |
| p-quatro-dados | num | 1 3 2 6; 4 no 3, 5 no 2; 2 × 2 na mesa | 32 | 4 × mínimo de `cantos(montar_cubo(..))`; o bloco põe em cada dado cima e dois lados de fora, vizinhos | 24 = 4 × (1 + 2 + 3) (e-ignora-opostas) |
| p-pilha-dados | num | 4 dados; soma 8; o 4 no 3º | 3 | `so_um(pilha(4, 8, (2, 4)))`; método bases 3, 4, 5, 6 | 4 = 7 − 3 (e-oposta-em-vez-da-face) |

Erros: 5 previstos e **15** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 15)`).
Contas da exposição conferidas: "1 + 2 + 3 + 4 + 5 + 6 = 21", "7 − 2 = 5", "21 − 2 − 5 = 14" (= a soma dos lados com
o 2 em cima) e os pares "1–6", "2–5", "3–4" (= `montar_cubo` da âncora). `questoes_reais`: com três dados, soma 5 e o 1
à mostra no dado de baixo, `pilha` dá o topo 6 (OBMEP 2024 Q18) e nenhuma outra face, sem citar nada disso na aula.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBMEP 2019 F1 Q4, Q9 e Q11; 2022 F1 Q13 e Q16; 2024 F1 Q18 e Q20 | `onde` das fontes `obmep-2019-f1`, `obmep-2022-f1` e `obmep-2024-f1` em `curriculo/mapa-curricular.json` (Drive: `curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`). Todas têm figura: ler como imagem |
| OBMEP 2022 F2 Q4 | fonte `obmep-2022-f2`, página 5 (figura) |
| OBM 2025 Q2 | fonte `obm-2025`, item (a) |
| OPM 2021 Q7 | fonte `opm-2021`, só o bloco do 6º e 7º anos |
| Canguru 2025 Q16; Canguru 2026 Q17 | `/mnt/c/Olimpic/provas/02_Nivel_E_CANGURU2025_PROVA_PORT.pdf` (página 4, figura) e `/mnt/c/Olimpic/provas/F_02_Nivel_E_CANGURU2026_PROVA_PORT.pdf` |

## Paralelismo
Este bloco roda **em paralelo com o bloco 13** (`aulas-fracoes`), cada um no seu worktree. A feature sozinha
`aulas-infra-fracoes` (passo 0 de `docs/planos/aulas-fracoes.md`) mexe só em `tests/comum/aulas.rs`,
`tests/aulas_do_curso.rs` e `tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs`, que este bloco não toca: ela pode
rodar **ao mesmo tempo** que este bloco (2 agentes pesados no máximo), e o bloco 13 só abre o worktree depois do merge
dela.

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-geometria-3` / `feat/aulas-geometria-3` | `aulas/area-do-triangulo.json`, `aulas/cortar-e-completar.json`, `aulas/pilhas-de-cubos.json`, `aulas/planificacoes-e-dados.json`, `curriculo/mapa-curricular.json` (só os objetos `areas-por-decomposicao` e `visao-espacial`), `crates/olimpic-core/tests/aulas_geometria_3/main.rs`, `.../area_do_triangulo.rs`, `.../cortar_e_completar.rs`, `.../pilhas_de_cubos.rs`, `.../planificacoes_e_dados.rs` |
| `../Olimpic-wt/aulas-fracoes` / `feat/aulas-fracoes` | ver `docs/planos/aulas-fracoes.md` (objetos `fracoes`, `decimais` e `porcentagem` do mapa e `tests/aulas_fracoes/`) |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha
`"aulas_previstas"` de `areas-por-decomposicao` (linha 374 hoje) e de `visao-espacial` (384), acrescentando 4 linhas
abaixo de cada uma; o bloco 13 muda as de `fracoes` (394), `decimais` (405) e `porcentagem` (416). Entre a última linha
que este bloco toca (o fim do objeto `visao-espacial`) e a primeira do bloco 13 ficam 9 linhas intactas (`},`, `{`,
`id`, `nome`, `area`, `descricao` e os 3 de `pre_requisitos` de `fracoes`). O planejador simulou as duas edições num
clone: `git merge-tree --write-tree` entre os dois branches saiu 0, e também entre o `main` com este bloco e o branch do
bloco 13; depois dos dois merges o JSON é válido e tem 31 tópicos com lista `aulas`. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do
mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-geometria-2 (já mergeados) → feat/aulas-infra-fracoes (sozinha; pode vir antes ou
depois deste, pois os arquivos são disjuntos) → **feat/aulas-geometria-3** → feat/aulas-fracoes

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: `grep -rnE "fn (area_dobrada|area_por_pontos|area_do_poligono|montar_cubo|cubos)\b|type Cubo\b"
      crates/olimpic-core/tests/` → só `aulas_geometria_3/` (no fim do bloco).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 40 linhas `ok:` (as 36 do `main` e as 4 do bloco), as
      4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_geometria_3` → 27 testes passam (6 por aula, `area_por_dois_caminhos` e
      `area_impar_nao_passa` no `main.rs` e `montar_cubo_fecha_so_planificacoes_de_cubo`).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 40 aulas (inclui
      `referencias_de_toda_aula_reais_e_da_amostra`).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos percorrem as 40 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 12. Geometria III (\`aulas-geometria-3\`) | 4 | 4 | \`area-do-triangulo\`, \`cortar-e-completar\`, \`pilhas-de-cubos\`, \`planificacoes-e-dados\` |`
      e `| **Total** | 50 | 40 | |`.
- [ ] `git diff --stat main...feat/aulas-geometria-3` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-geometria-3 -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `areas-por-decomposicao` (5) e `visao-espacial` (5).
- [ ] Nenhuma unidade abreviada: `grep -nE "cm²|m²|cm2|\bkg\b" aulas/area-do-triangulo.json aulas/cortar-e-completar.json`
      não acha nada.
- [ ] Depois do merge deste bloco, no repositório principal: `git merge-tree --write-tree main feat/aulas-fracoes` →
      saída 0. Depois dos dois merges, `validar-aula -- aulas` no `main` → 44 linhas `ok:` e `--progresso` →
      `| **Total** | 50 | 44 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas (quase todas são
      figuras: ler como imagem) e confirma a estrutura das `observacao`; compara `p-janela` com a OBMEP 2019 Q4,
      `p-tapetes` com a OBMEP 2022 F2 Q4, `p-cortinas` com a OBMEP 2022 Q13, `p-tabua` com a Canguru 2025 Q16,
      `p-maquete` com a Canguru 2026 Q17 e `p-fotos` com a OBMEP 2019 Q9 (contexto, disposição e números trocados, sem
      enunciado copiado); lê cada enunciado sem desenho e confere que se entende sozinho.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Figura mal entendida só pela fala | alta | Toda figura em frases curtas com posições ("a ponta fica 4 acima do ponto a 7 da esquerda"; "fileira de trás 4, 3, 1"); quadro com os números; o crítico lê cada enunciado sem desenho; montagem impossível é defeito (lição do bloco 11): `montar_cubo` e `area_do_poligono` recusam figuras que não fecham |
| Área por `f64` com arredondamento | baixa | Decisão 3: só inteiros (cadarço e contagem de pontos com produto cruzado); `assert` de dobro par |
| Planificação com a mão trocada (espelho) | média | Decisão 5: o cubo rola casa a casa; `p-fotos` confere a ordem frente-direita-cima na rotação; o teste próprio cobre a cruz, a escada e um caso que não fecha |
| Termo usado sem definição ("altura", "losango", "vista", "aba") | média | Regra das falas desta seção (lição do bloco 10); o executor lista, no commit, a fala que define cada termo |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas; antes do commit, o executor lê cada reação contra cada pergunta ligada (lição do bloco 5) |
| Enunciado parecido demais com a questão real | média | Contexto e disposição trocados em toda prática (ver "Referências" de cada aula: quadrado 3 por 3 → janela 2 por 3; cartolina → tapetes com o vão dado; folha dobrada → cortinas; 6 por 6 → 7 por 7 com outra resposta; 4 por 4 de frente → 3 por 4 pela direita, escondidas; letras → cores; três dados, soma 5 → quatro, soma 8); o crítico compara |
| Conflito no JSON do mapa com o bloco 13 | baixa | 9 linhas intactas entre as edições; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |
| Busca de `cobre` ou de `cor_oposta` lenta | baixa | 7 por 7 com 4 peças e 720 × 24 posições: milissegundos; nada de varrer além do necessário |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("o terceiro da fileira", "a 3 do canto"). `fala-fluida` D7 (letra solta) e D8 (`-x²`) são contornadas: as
letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente (unidades por extenso).
