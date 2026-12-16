# Plano: aulas-geometria-1

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 10** "Geometria I" (`aulas-geometria-1`): tópicos
`figuras-e-angulos` (2 aulas) e `perimetro-e-area` (1 aula). São 3 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão e a
seção final "Lições dos críticos", que vale inteira aqui). **Modelo de forma:** `docs/planos/aulas-contagem-2.md`.
**API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`, `aulas/LEIA-ME.md` e os moldes
`crates/olimpic-core/tests/aulas_numeros/` e `crates/olimpic-core/tests/aulas_logica/`. **Depende de:** blocos 1 a 9
mergeados no `main` (e da feature sozinha `aulas-infra-contagem`, do passo 0 de `docs/planos/aulas-contagem-2.md`).
**Roda em paralelo com** `aulas-geometria-2` (bloco 11, `docs/planos/aulas-geometria-2.md`), com arquivos disjuntos
(seção "Paralelismo").

## Objetivo
Escrever as 3 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `angulos-numa-volta`: medir ângulos pela volta inteira (360 graus), pela meia-volta e pelo ângulo reto, no relógio, em
  rodas com pontos igualmente espaçados e em giros de um quarto de volta;
- `angulos-dos-poligonos`: somar ângulos de triângulos e polígonos (cortar em triângulos, somar as viradas, ligar ao
  centro) e usar o triângulo isósceles;
- `perimetro-e-area`: perímetro e área de figuras feitas de quadradinhos e de retângulos (contar a borda, tirar 2 por
  lado colado, empurrar os degraus) e quando cada jeito falha.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- **Figuras desenhadas.** O app não desenha figuras: toda figura das aulas é descrita em palavras ("três lado a lado e,
  em cima do do meio, mais dois") ou por relógio, roda e quadriculado. Nada de "veja a figura".
- Transferidor, construções com régua e compasso, retas paralelas e ângulos alternos, congruência formal (casos LAL,
  ALA), teorema de Pitágoras, áreas de triângulos e de figuras recortadas (esta última é do bloco 12,
  `areas-por-decomposicao`).
- Relógio com o ponteiro das horas entre dois números (horas quebradas): todas as horas da aula 1 são horas em ponto.
- Reflexão, rotação de figuras e dobraduras (bloco 11, `simetria-e-transformacoes`); a aula 1 só usa o giro como
  "virar à direita ou à esquerda um quarto de volta".
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula e tabela de casos | `comum::aulas`: `aula_do_curso`, `perguntas_por_id`, `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos` | `casos()` de cada módulo; os numéricos comuns são `Conta`/`Num`/`Alts`, o resto `Proprio(E)` |
| Alternativas de texto e numéricas | `confere_formulas` (texto, dado, erro), `confere_alternativas_por`, `confere_gabarito(p, None)` | `v-regra` das 3 aulas, `v-robo`, `v-quarenta-e-cinco`, `p-giros`, `p-disco` (aula 1), `v-isosceles-40`, `v-dois-retos`, `ex-soma` (aula 2) |
| Erros | `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `erros_do_proprio` de cada módulo; nada de mapear erros à mão |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao`, `com_milhar` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `tests/aulas_geometria_1/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Ângulos de uma volta e giros | aula `angulos-numa-volta` (este bloco) | Pré-requisito citado no `plano` da aula 2 (as viradas somam uma volta) e da aula `girar-e-espelhar` (bloco 11) |
| Pontos e pirâmides de quadradinhos | aula `listagem-organizada` (bloco 7) | Pré-requisito da aula 3 (listar figuras de N quadradinhos) |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 9 referências, todas lidas pelo planejador; nenhuma citada por outro plano `docs/planos/aulas-*.md` |

## Decisões
1. **Ids.** `angulos-numa-volta` e `angulos-dos-poligonos` (tópico `figuras-e-angulos`, nessa ordem) e
   `perimetro-e-area` (tópico `perimetro-e-area`; o id pode repetir o do tópico, como `casa-dos-pombos` no bloco 8).
2. **Sem feature de infraestrutura.** Nenhum auxiliar deste bloco é usado pelo bloco 11, que roda em paralelo (lá as
   peças são conjuntos de casas e matrizes de números, sem ângulos nem perímetro). As funções usadas pelas **duas** aulas
   de ângulos (`ponto_da_volta` e `angulo`) ficam no `main.rs` do bloco; o resto fica no módulo de cada aula. Se o bloco
   12 (`areas-por-decomposicao`) precisar de `perimetro`/`casas` da aula 3, a extração para `comum/` é uma feature
   sozinha antes dele (regra "segunda vez → extrair"). O bloco usa de `comum/` só o que já existe.
3. **Ângulos medidos por coordenadas.** A força bruta das aulas 1 e 2 **não** usa a regra da aula: põe os pontos no
   plano (`ponto_da_volta(graus) = (cos, sen)` em `f64`) e mede o ângulo com `atan2`. O valor medido vira inteiro só
   se estiver a menos de 1e-9 de um inteiro (`assert`), senão o teste falha. O segundo caminho é a conta da aula
   (espaços × 30, `(N − 2) × 180 ÷ N`, `180 − virada`).
4. **Figuras de quadradinhos como desenho de texto, só no teste.** Na aula 3, cada figura é um `&[&str]` com `#`
   (quadradinho) e `.` (vazio), lido por `casas(desenho)`; o perímetro conta, casa por casa, os lados sem vizinha
   (`perimetro`), e o segundo caminho é `4 × Q − 2 × C` com `C = colados(..)`. Figuras com quadrados deslocados meio
   lado (`p-deslocados`) usam casas de meio lado. Os poliominós de até 7 casas são gerados por crescimento (todas as
   figuras de N casas, normalizadas): é a força bruta do menor e do maior perímetro e de `v-regra`.
5. **Graus por extenso na voz.** Falas, enunciados, alternativas e explicações dizem "graus"; o símbolo `°` só aparece
   no quadro (Latin-1, coberto pela Ubuntu-Light; `fontes_tem_glifo_de_todo_texto_das_aulas` confere). Unidades de
   área por extenso ("centímetros quadrados", "metros quadrados"), nunca `cm²`.
6. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 180 (`v-seis-horas`); a soma dos ângulos do
   decágono (1.440) vai em múltipla escolha com o ponto do milhar (`ex-soma`). O enunciado de `v-onze-lados` cita
   "1.620" (a voz lê o milhar com ponto).

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-geometria-1` e de
   `scripts/wt.sh new aulas-geometria-2`).** No `main`, depois dos merges dos blocos 1 a 9:
   ```
   grep -c '"aulas": \[' curriculo/mapa-curricular.json   # 20 tópicos com aulas (os dos blocos 1 a 9)
   ls aulas/*.json | wc -l                               # 30
   grep -rnE "fn (angulo|ponto_da_volta|perimetro|casas|colados)\b" crates/olimpic-core/tests/
   ```
   O último `grep` não acha nada (nenhuma cópia a reaproveitar nem a duplicar). Se achar uma destas funções em `comum/`,
   este bloco a usa no lugar da sua; se achar na pasta de outro bloco, o orquestrador extrai antes, numa feature sozinha.
   — arquivos: nenhum neste bloco — teste: os comandos.

1. **Aula `angulos-numa-volta`** (seção "Aula 1"). Escrever `aulas/angulos-numa-volta.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `figuras-e-angulos`, trocar `"aulas_previstas": 2` por
   `"aulas_previstas": 2,` seguido de `"aulas": [`, `"angulos-numa-volta"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `soma-e-diferenca` (a lista ganha `"angulos-dos-poligonos"` no passo 2). Criar
   `crates/olimpic-core/tests/aulas_geometria_1/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod comum;`,
   `mod angulos_numa_volta;` e as duas funções da decisão 3: `pub fn ponto_da_volta(graus: f64) -> (f64, f64)` e
   `pub fn angulo(p: (f64, f64), vertice: (f64, f64), q: (f64, f64)) -> i64`, o menor ângulo em graus, inteiro pela
   decisão 3, com um teste próprio: ângulo reto, raso e de 60 graus) e
   `crates/olimpic-core/tests/aulas_geometria_1/angulos_numa_volta.rs` com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e `questoes_reais`.
   — arquivos: `aulas/angulos-numa-volta.json`, `curriculo/mapa-curricular.json`, `.../aulas_geometria_1/main.rs`,
   `.../aulas_geometria_1/angulos_numa_volta.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_1 angulos_numa_volta`. Se o gabarito de `ex-cabine-8`
   for 144 (contando as 8 cabines em vez dos 7 espaços), o ângulo medido entre os pontos 1 e 8 da roda de 20 dá 126 e o
   teste falha. `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `angulos-dos-poligonos`** (seção "Aula 2"). Escrever `aulas/angulos-dos-poligonos.json`; acrescentar
   `"angulos-dos-poligonos"` à lista `aulas` de `figuras-e-angulos`, depois de `"angulos-numa-volta"`. Acrescentar
   `mod angulos_dos_poligonos;` ao `main.rs` e criar `.../angulos_dos_poligonos.rs` com os 6 testes.
   — arquivos: `aulas/angulos-dos-poligonos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../angulos_dos_poligonos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_1 angulos_dos_poligonos`. Se o gabarito de
   `ex-base-centro` for 144 (180 − 36 sem dividir pelos dois ângulos da base), o ângulo medido em `regular(10)` entre o
   centro e dois vértices vizinhos dá 72 e o teste falha.

3. **Aula `perimetro-e-area`** (seção "Aula 3"). Escrever `aulas/perimetro-e-area.json`. No objeto `perimetro-e-area`
   do mapa, a mesma troca de `"aulas_previstas": 1` (sem vírgula hoje), com `"perimetro-e-area"`. Acrescentar
   `mod perimetro_e_area;` ao `main.rs` e criar `.../perimetro_e_area.rs` com os 6 testes.
   — arquivos: `aulas/perimetro-e-area.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../perimetro_e_area.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_1 perimetro_e_area`. Se o gabarito de `v-u` for 12
   (empurrando os degraus da figura em U), `perimetro(casas(U))` dá 16 e o teste falha.

4. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 7 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-geometria-1`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre as
   33 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md`: até 100 caracteres, falando com "você", nomes de pessoas (nunca letras como nomes), "graus" por
extenso, contagens narradas sem ambiguidade ("a oitava cabine", "depois de 5 espaços"). Letras que valem números só nas
`v-regra`, consoantes separadas por espaço. Fala de transição não entrega a resposta do item seguinte. **Os números
abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e justifica no commit.

### Aula 1 — `angulos-numa-volta`: "Ângulos numa volta: relógio, rodas e giros"
- **topico:** "Figuras planas e ângulos: a volta inteira, a meia-volta e o ângulo reto".
- **plano:** central: uma volta inteira tem 360 graus; dividida em N partes iguais, cada parte tem 360 ÷ N; meia-volta
  é 180 e um quarto de volta (ângulo reto) é 90. No relógio, de um número ao seguinte são 360 ÷ 12 = 30 graus.
  Difícil: contar as marcas (números, cabines) em vez dos espaços entre elas; responder o ângulo do lado maior; tomar
  180 como a volta inteira; trocar direita e esquerda nos giros. Chave: contar os **espaços**; olhar os dois lados da
  volta e ficar com o que não passa de 180; virar à direita é ir no sentido dos ponteiros. Pré-requisito: multiplicar e
  dividir por 30, 60 e 90 de cabeça (bloco 1).
- **Revisão:** `r-360-por-12` "Quanto é 360 ÷ 12?" → 30; `r-8-vezes-30` → 240; `r-360-por-24` → 15. Fala final: "Essas
  contas aparecem já, já, num relógio e numa roda-gigante."
- **Âncora:** às 4 horas em ponto, qual é o menor ângulo entre o ponteiro das horas e o dos minutos? (Escreve no quadro;
  diz que vai resolver de três jeitos e que você responde depois.)
- **Exposição (no problema-âncora):** (1) **Espaços de 30 graus:** de um número ao seguinte, 360 ÷ 12 = 30; do 12 ao 4
  são 4 espaços: 4 × 30 = 120. (2) **Pelo outro lado:** do 4 até o 12, seguindo o relógio, são 8 espaços: 8 × 30 =
  240; a volta tem 360, e 360 − 240 = 120; o menor dos dois é 120. (3) **Pelo ângulo reto:** do 12 ao 3 é um quarto de
  volta, 90 graus; do 3 ao 4, mais um espaço: 90 + 30 = 120. **Cuidado:** do 12 ao 4 aparecem 5 números (12, 1, 2, 3 e
  4), mas só 4 espaços. **Incógnita variada (o caminho inverso):** que hora em ponto dá 150 graus? 150 ÷ 30 = 5 espaços:
  5 horas, ou 7 horas pelo outro lado. **Segundo exemplo (roda e giro):** uma roda-gigante de 24 cabines igualmente
  espaçadas: entre vizinhas, 360 ÷ 24 = 15 graus; da 1ª cabine até a que está 6 espaços adiante, 6 × 15 = 90 graus, um
  quarto de volta. Virar à direita é girar um quarto de volta no sentido dos ponteiros; 4 viradas iguais dão a volta.
- **Exploração (problema novo: uma roda-gigante de 20 cabines igualmente espaçadas, numeradas de 1 a 20 em ordem):**
  `ex-entre-vizinhas` (numérica) "Qual é o ângulo, no centro da roda, entre duas cabines vizinhas?" → 18 (método 1);
  `ex-cabine-8` (numérica) "E entre a cabine 1 e a cabine 8?" → 126 (método 1, contando espaços); `ex-cabine-15`
  (numérica) "Qual é o menor ângulo entre a cabine 1 e a cabine 15?" → 108 (método 2); `ex-angulo-reto` (numérica)
  "Saindo da cabine 1, depois de quantos espaços entre cabines você completa um ângulo reto?" → 5 (método 3, caminho
  inverso).
- **Variação:**
  - `v-duas-horas` (numérica): às 2 horas em ponto, qual é o menor ângulo entre os ponteiros? → 60 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-robo` (múltipla escolha): um robô está virado para o norte e vira à direita 3 vezes, um quarto de volta de cada
    vez. Para que lado ele fica virado? → "Para o oeste" (alternativas "Para o oeste", "Para o leste", "Para o sul",
    "Para o norte", "Para o nordeste") [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-quarenta-e-cinco` (múltipla escolha): em que hora em ponto os ponteiros formam um ângulo de 45 graus? →
    "Nenhuma: em hora em ponto o ângulo é múltiplo de 30" (alternativas a correta, "1 hora", "2 horas", "3 horas",
    "9 horas") [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-seis-horas` (numérica): às 6 horas em ponto, qual é o ângulo entre os ponteiros? → 180 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-dez-cabines` (numérica): numa roda com cabines igualmente espaçadas, o ângulo entre vizinhas é 36 graus. Quantas
    cabines tem a roda? → 10 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa roda com N cabines igualmente espaçadas, o ângulo entre duas cabines separadas
    por K espaços, com K até a metade de N, é" → "360 ÷ N × K" (alternativas a correta, "360 ÷ N × (K + 1)",
    "360 − 360 ÷ N × K", "180 ÷ N × K", "360 × K") [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "volta 360°; N partes iguais: 360 ÷ N cada" e "conte espaços, não marcas; fique com o lado até
  180°". `sv-onze-horas` (numérica) "Às 11 horas em ponto, qual é o menor ângulo entre os ponteiros?" → 30.
- **Saída:** `s-nove-horas` (numérica) "Às 9 horas em ponto, qual é o menor ângulo entre os ponteiros?" → 90;
  `s-carrossel` (numérica) "Um carrossel tem 36 cavalinhos igualmente espaçados em volta do centro. Qual é o ângulo
  entre dois cavalinhos vizinhos?" → 10; `s-cavalinho-30` (numérica) "Os cavalinhos são numerados de 1 a 36, em ordem.
  Qual é o menor ângulo entre o cavalinho 1 e o cavalinho 30?" → 70.
- **Prática:**
  - `p-raios` (base, numérica): uma roda de bicicleta tem raios igualmente espaçados. Um adesivo cobre a roda, menos um
    pedaço de 120 graus a partir do centro. Nesse pedaço aparecem 5 raios, um em cada ponta. Quantos raios tem a roda?
    → 12;
  - `p-giros` (variação, múltipla escolha): a Lia está virada para o leste e segue 7 ordens, nesta ordem: direita,
    esquerda, esquerda, direita, esquerda, esquerda, esquerda; cada ordem é virar um quarto de volta para aquele lado.
    Para que lado ela fica virada? → "Para o sul" (alternativas "Para o sul", "Para o norte", "Para o oeste", "Para o
    mesmo lado do começo", "Para o nordeste");
  - `p-disco` (extensão, múltipla escolha): um disco de papelão com dois furos cobre um relógio; pelos furos aparecem o
    2 e o 9. Você gira o disco em volta do centro. Qual destes pares pode aparecer nos furos? → "4 e 11" (alternativas
    "4 e 11", "3 e 11", "5 e 11", "6 e 12", "1 e 9").
- **Erros previstos:** `e-conta-marcas` (conceito: conta as marcas em vez dos espaços: 8 × 18 = 144 em vez de 7 × 18 =
  126; reação "Conte os espaços entre as marcas, e não as marcas: são sempre um a menos."); `e-lado-maior` (leitura:
  responde o ângulo do lado maior: 252 em vez de 108; reação "Há dois ângulos, um de cada lado. O menor é o que não
  passa de 180 graus."); `e-volta-de-180` (conceito: toma 180 como a volta inteira: 180 ÷ 20 = 9 em vez de 18; reação
  "Uma volta inteira tem 360 graus; 180 é só meia-volta."); `e-sentido-trocado` (execução: troca direita e esquerda nos
  giros: "Para o leste" em vez de "Para o oeste"; reação "Direita é o sentido dos ponteiros do relógio; esquerda, o
  contrário.").
- **Referências** (lidas pelo planejador; a 1ª é da amostra de `figuras-e-angulos`, as outras duas da amostra de
  `simetria-e-transformacoes`):
  - `ref-obmep-2024-n1-q5` (OBMEP, Nível 1, 2024, fase 1, Q5; "Só a estrutura: de uma janela se vê um quarto de uma
    roda-gigante com cabines igualmente espaçadas, uma em cada ponta desse quarto; contam-se os espaços do quarto e
    multiplica-se por 4") → `p-raios`. Na questão, roda-gigante, um quarto de volta e 7 cabines (resposta 24); na aula,
    roda de bicicleta, um pedaço de 120 graus e 5 raios.
  - `ref-obmep-2019-n1-q3` (OBMEP, Nível 1, 2019, fase 1, Q3; "Só a estrutura: quem anda começa num sentido e encontra
    placas que mandam virar 90 graus à esquerda ou à direita; acha-se o sentido depois da última placa") → `p-giros`. Na
    questão, uma formiga indo para o norte e 8 placas; na aula, a Lia virada para o leste e 7 ordens, com alternativas
    próprias.
  - `ref-canguru-2023-e-q3` (Canguru de Matemática Brasil, Nível E, 2023, Q3; "Só a estrutura: um disco escuro com dois
    furos cobre o mostrador de um relógio e é girado em volta do centro; os furos continuam separados pelo mesmo número
    de espaços, e acha-se o par que pode aparecer") → `p-disco`. Na questão, furos no 1 e no 5 (4 espaços); na aula, no
    2 e no 9 (7 espaços de um lado e 5 do outro).
- **Quadro:** "Problema" (`q-ancora-1` "4 horas: menor ângulo dos ponteiros?", `q-ancora-2` "120°", `q-inverso` "150°:
  150 ÷ 30 = 5 espaços → 5 h ou 7 h", `q-exemplo-2` "24 cabines: 360 ÷ 24 = 15°; 6 × 15 = 90°"); "Três jeitos"
  (`q-espacos` "360 ÷ 12 = 30; 4 espaços: 4 × 30 = 120", `q-outro-lado` "8 × 30 = 240; 360 − 240 = 120", `q-reto` "12 a
  3: 90°; 90 + 30 = 120", `q-cuidado` "5 números, mas 4 espaços"); "Variações" (`q-var-robo` "3 viradas à direita = 1 à
  esquerda", `q-var-45` "hora em ponto: múltiplo de 30; 45 não dá"); "Síntese" (`q-sint-1`, `q-sint-2`).

No `main.rs`: `ponto_da_volta` e `angulo` (decisão 3). No módulo da aula: `relogio(h) -> i64` põe o ponteiro dos
minutos em `ponto_da_volta(90)` (o 12 em cima) e o das horas em `ponto_da_volta(90 − 30 × h)` e mede com `angulo`
(força bruta); o segundo caminho é `min(30 × h, 360 − 30 × h)` com `h` de 1 a 12. `roda(n, i, j) -> i64` mede o
ângulo entre as cabines `i` e `j` de `n` pontos igualmente espaçados; o segundo caminho é `min(k, n − k) × 360 ÷ n`.
`virar(inicio, ordens) -> usize` gira o vetor (norte = (0, 1)) com (x, y) → (y, −x) para a direita e (−y, x) para a
esquerda e devolve o índice em `["norte", "leste", "sul", "oeste"]`; o segundo caminho conta (direitas − esquerdas)
módulo 4. `disco(a, b) -> BTreeSet<(i64, i64)>` gira os dois furos de 0 a 11 posições (o 12 é a posição 12, não 0).
`janela(n, abertura, raios)` diz se alguma janela de `abertura` graus, começando num raio, mostra exatamente `raios`
raios com um em cada ponta.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-360-por-12 / r-8-vezes-30 / r-360-por-24 | num | — | 30 / 240 / 15 | `Conta`; as três aparecem nas falas | — |
| ex-entre-vizinhas | num | 20 cabines | 18 | `roda(20, 1, 2)`; método 360 ÷ 20 | 9 = 180 ÷ 20 (e-volta-de-180) |
| ex-cabine-8 | num | 20; cabines 1 e 8 | 126 | `roda(20, 1, 8)`; método 7 × 18 | 144 = 8 × 18, as cabines de 1 a 8 (e-conta-marcas) |
| ex-cabine-15 | num | 20; cabines 1 e 15 | 108 | `roda(20, 1, 15)`; método 360 − 14 × 18 | 252 = 14 × 18 (e-lado-maior); 126 = 7 × 18, as cabines de 15 a 20 e a 1 (e-conta-marcas) |
| ex-angulo-reto | num | 20 cabines | 5 | os k de 1 a 19 com `roda(20, 1, 1 + k) == 90`: só [5]; método 90 ÷ 18 | 6 = as cabines de 1 a 6 (e-conta-marcas) |
| v-duas-horas | num | 2 horas | 60 | `relogio(2)`; método 2 × 30 | 90 = 3 números × 30 (e-conta-marcas); 300 = 10 × 30 (e-lado-maior) |
| v-robo | ME | norte; 3 à direita | "Para o oeste" | `virar(norte, [D, D, D])`; cada alternativa vira um índice; só a correta bate (`confere_formulas`) | "Para o leste" = `virar(norte, [E, E, E])` (e-sentido-trocado); "Para o sul", "Para o norte", "Para o nordeste" (sem erro) |
| v-quarenta-e-cinco | ME | 45 graus | "Nenhuma: em hora em ponto o ângulo é múltiplo de 30" | nenhum h de 1 a 12 com `relogio(h) == 45` → `confere_gabarito(p, None)`; `confere_formulas` com dado `Option<h>` (a correta é `None`) | "1 hora", "2 horas", "3 horas", "9 horas" (sem erro) |
| v-seis-horas | num | 6 horas | 180 | `relogio(6)` (os dois lados iguais) | 210 = 7 números × 30 (e-conta-marcas) |
| v-dez-cabines | num | 36 graus entre vizinhas | 10 | os n de 3 a 100 com `roda(n, 1, 2) == 36`: só [10]; método 360 ÷ 36 | 5 = 180 ÷ 36 (e-volta-de-180) |
| v-regra | ME | N, K | "360 ÷ N × K" | closures `fn(n, k) -> f64` contra `roda(n, 1, 1 + k)` para n de 3 a 12 e k de 1 a n ÷ 2; só a correta acerta todos (`confere_formulas`) | "360 ÷ N × (K + 1)" (e-conta-marcas); "360 − 360 ÷ N × K" (e-lado-maior); "180 ÷ N × K" (e-volta-de-180); "360 × K" (sem erro) |
| sv-onze-horas | num | 11 horas | 30 | `relogio(11)`; método 360 − 11 × 30 | 60 = 2 números × 30 (e-conta-marcas); 330 (e-lado-maior) |
| s-nove-horas | num | 9 horas | 90 | `relogio(9)` | 120 = 4 números × 30 (e-conta-marcas); 270 (e-lado-maior) |
| s-carrossel | num | 36 cavalinhos | 10 | `roda(36, 1, 2)` | 5 = 180 ÷ 36 (e-volta-de-180) |
| s-cavalinho-30 | num | 36; 1 e 30 | 70 | `roda(36, 1, 30)`; método 7 × 10 | 290 = 29 × 10 (e-lado-maior); 80 = 8 cavalinhos × 10, do 30 ao 36 e o 1 (e-conta-marcas) |
| p-raios | num | 120 graus; 5 raios | 12 | os n de 3 a 100 com `janela(n, 120, 5)`: só [12]; método 4 espaços de 30 | 15 = 5 × 3 (e-conta-marcas) |
| p-giros | ME | leste; D E E D E E E | "Para o sul" | `virar(leste, ordens)`; só a correta bate (`confere_formulas`) | "Para o norte" = `virar` com D e E trocados (e-sentido-trocado); "Para o oeste", "Para o mesmo lado do começo", "Para o nordeste" (sem erro) |
| p-disco | ME | furos no 2 e no 9 | "4 e 11" | cada alternativa é um par; serve se está em `disco(2, 9)`; só a correta (`confere_formulas`) | "3 e 11" (8 espaços: os 8 números de 2 a 9) (e-conta-marcas); "5 e 11", "6 e 12", "1 e 9" (sem erro) |

Erros: 4 previstos e **23** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 23)`).
Contas da exposição conferidas (montadas com `format!` a partir de `relogio`, `roda` e dos dados): "360 ÷ 12 = 30",
"4 × 30 = 120", "8 × 30 = 240", "360 − 240 = 120", "90 + 30 = 120" (com `relogio(3) == 90`), "150 ÷ 30 = 5" (com os h
de `relogio(h) == 150` iguais a [5, 7]), "360 ÷ 24 = 15" e "6 × 15 = 90" (= `roda(24, 1, 7)`). `questoes_reais`:
`janela(24, 90, 7)` vale e nenhum outro n de 3 a 100 (OBMEP 2024 Q5) e o par (5, 9) está em `disco(1, 5)` (Canguru 2023
Q3), sem citar nada disso na aula.

### Aula 2 — `angulos-dos-poligonos`: "Ângulos de triângulos e polígonos"
- **topico:** "Figuras planas e ângulos: soma dos ângulos de triângulos e polígonos".
- **plano:** central: os três ângulos de um triângulo somam 180 graus; de um vértice, as diagonais cortam um polígono de
  N lados em N − 2 triângulos, e os ângulos dele somam (N − 2) × 180; no polígono regular, os N ângulos são iguais.
  Difícil: cortar em N triângulos em vez de N − 2; trocar o ângulo de dentro pela virada de fora; no isósceles, não
  dividir o que sobra entre os dois ângulos iguais; somar 360 num triângulo. Chave: cortar a partir de um vértice;
  andar em volta do polígono: as viradas somam uma volta, 360, e cada ângulo de dentro é 180 menos a virada.
  Pré-requisito: aula `angulos-numa-volta` (volta 360, meia-volta 180, quarto de volta 90).
- **Revisão:** `r-4-vezes-180` → 720; `r-360-por-6` → 60; `r-108-menos-90` → 18. Fala final: "Essas contas aparecem num
  hexágono e num pentágono."
- **Âncora:** um hexágono regular tem 6 lados iguais e 6 ângulos iguais. Quanto mede cada ângulo interno?
- **Exposição (no problema-âncora):** (1) **Triângulos de um vértice:** as diagonais de um vértice cortam o hexágono em
  6 − 2 = 4 triângulos; 4 × 180 = 720; 720 ÷ 6 = 120. (2) **Viradas:** andando pelos lados, em cada canto você vira o
  mesmo tanto, e as 6 viradas dão uma volta: 360 ÷ 6 = 60; o ângulo de dentro é 180 − 60 = 120. (3) **Pelo centro:**
  ligando o centro aos 6 vértices, o ângulo de cada triângulo no centro é 360 ÷ 6 = 60; os dois lados que saem do centro
  são iguais, então os ângulos da base medem (180 − 60) ÷ 2 = 60; cada ângulo do hexágono junta dois deles: 60 + 60 =
  120. **Cuidado:** cortar em 6 triângulos daria 6 × 180 = 1.080, e 1.080 ÷ 6 = 180, um ângulo raso, que não é canto.
  **Incógnita variada (o caminho inverso):** um polígono regular tem ângulos de 140 graus; a virada é 180 − 140 = 40, e
  360 ÷ 40 = 9 lados. **Segundo exemplo (isósceles):** no pentágono regular, cada ângulo mede 3 × 180 = 540 e 540 ÷ 5 =
  108. Desenhe dentro dele um quadrado sobre um lado: no vértice desse lado, entre o lado do quadrado e o lado vizinho do
  pentágono, sobram 108 − 90 = 18. Esses dois lados têm o mesmo tamanho; ligando as pontas sai um triângulo isósceles
  com ângulos da base (180 − 18) ÷ 2 = 81.
- **Exploração (problema novo: um decágono regular, polígono de 10 lados iguais e ângulos iguais):** `ex-soma` (múltipla
  escolha) "Quanto dá a soma dos 10 ângulos internos?" → "1.440" (alternativas "1.440", "1.800", "2.880", "360",
  "1.260") (método 1); `ex-virada` (numérica) "Andando em volta dele, quanto você vira em cada canto?" → 36 (método 2);
  `ex-base-centro` (numérica) "Ligando o centro aos 10 vértices, saem triângulos com dois lados iguais. Quanto mede
  cada ângulo da base deles?" → 72 (método 3); `ex-lados` (numérica) "Outro polígono regular tem ângulos internos de 156
  graus. Quantos lados ele tem?" → 15 (caminho inverso).
- **Variação:**
  - `v-doze-lados` (numérica): quanto mede cada ângulo interno de um polígono regular de 12 lados? → 150 [padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-isosceles-40` (múltipla escolha): um triângulo isósceles tem um ângulo de 40 graus. Quanto pode medir o maior
    ângulo dele? → "Pode ser 70 ou 100 graus" (alternativas a correta, "Só 70 graus", "Só 100 graus", "Só 140 graus",
    "Só 160 graus") [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-dois-retos` (múltipla escolha): um triângulo tem dois ângulos retos. Quanto mede o terceiro ângulo? → "Nenhum
    valor: 90 + 90 já dá 180" (alternativas a correta, "30", "45", "90", "180") [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-equilatero` (numérica): no triângulo equilátero, os três ângulos são iguais. Quanto mede cada um? → 60
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-onze-lados` (numérica): os ângulos internos de um polígono somam 1.620 graus. Quantos lados ele tem? → 11
    [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Num polígono regular de N lados, cada ângulo interno mede" → "(N − 2) × 180 ÷ N"
    (alternativas a correta, "360 ÷ N", "(N − 2) × 360 ÷ N", "N × 180 ÷ N", "(N − 2) × 180") [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "triângulo: 180°; N lados: N − 2 triângulos, (N − 2) × 180" e "viradas somam 360°; dentro = 180 −
  virada". `sv-vinte-lados` (numérica) "Quanto mede cada ângulo interno de um polígono regular de 20 lados?" → 162.
- **Saída:** `s-isosceles-50` (numérica) "Num triângulo isósceles, o ângulo entre os dois lados iguais mede 50 graus.
  Quanto mede cada um dos outros dois?" → 65; `s-vinte-e-quatro` (numérica) "Quanto mede cada ângulo interno de um
  polígono regular de 24 lados?" → 165; `s-terceiro` (numérica) "Um triângulo tem ângulos de 35 graus e 85 graus.
  Quanto mede o terceiro?" → 60.
- **Prática:**
  - `p-decagono-e-quadrado` (base, numérica): dentro de um decágono regular desenha-se um quadrado sobre um dos lados. Num
    vértice desse lado, quanto mede o ângulo entre o lado do quadrado e o outro lado do decágono? → 54;
  - `p-quatro-vertices` (variação, numérica): num polígono regular de 12 lados, ligue um vértice ao terceiro vértice
    depois dele: sai um quadrilátero com esses 4 vértices seguidos do polígono. Quanto mede o ângulo desse quadrilátero
    no vértice de onde você saiu? → 30;
  - `p-casinha` (extensão, numérica): sobre o lado de cima de um quadrado desenha-se, para fora, um triângulo
    equilátero do mesmo lado. Ligue a ponta do triângulo ao vértice de baixo, à esquerda, do quadrado. Quanto mede o
    ângulo entre essa linha e o lado de baixo do quadrado? → 75.
- **Erros previstos:** `e-n-triangulos` (conceito: corta em N triângulos em vez de N − 2: 10 × 180 = 1.800 em vez de
  1.440; reação "De um vértice, os triângulos são sempre 2 a menos que os lados."); `e-virada-e-angulo` (leitura: troca
  o ângulo de dentro pela virada de fora: 144 em vez de 36; reação "Você usou a virada, de fora. O ângulo de dentro é 180
  menos a virada."); `e-base-isosceles` (execução: não divide o que sobra entre os dois ângulos iguais: 144 em vez de 72;
  reação "O que sobra se divide igualmente entre os dois ângulos iguais: divida por 2."); `e-soma-360` (conceito: acha
  que os ângulos do triângulo somam 360: (360 − 36) ÷ 2 = 162 em vez de 72; reação "Os três ângulos de um triângulo somam
  180, meia-volta, e não 360.").
- **Referências** (lidas pelo planejador; as três da amostra de `figuras-e-angulos`):
  - `ref-obm-2023-n1-q3` (OBM, Nível 1, 2023, Q3; "Só a estrutura: dentro de um polígono regular constroem-se quadrados
    sobre os lados; os ângulos saem do ângulo interno menos 90 e de triângulos com dois lados iguais") →
    `p-decagono-e-quadrado`. Na questão, hexágono regular, dois quadrados e os ângulos de um triângulo; na aula,
    decágono, um quadrado e só o ângulo entre os lados.
  - `ref-obm-2022-n1-q3` (OBM, Nível 1, 2022, Q3; "Só a estrutura: o ângulo interno do polígono regular é (n − 2) × 180
    ÷ n; num octógono regular recortado, acham-se os ângulos do trapézio formado por quatro vértices seguidos") →
    `p-quatro-vertices`. Na questão, octógono e as peças remontadas; na aula, polígono de 12 lados e só o ângulo da
    ponta.
  - `ref-opm-2020-q2` (OPM, Categoria do 6º ano, 2020, Q2; "Só a estrutura: numa figura de retângulos iguais aparece um
    triângulo equilátero; com o ângulo reto, os 60 graus do equilátero e a soma 180 do triângulo, acha-se o ângulo
    marcado") → `p-casinha`. Na questão, três retângulos iguais e as diagonais; na aula, um quadrado e um equilátero
    sobre ele.
- **Quadro:** "Problema" (`q-ancora-1` "hexágono regular: cada ângulo?", `q-ancora-2` "120°", `q-inverso` "140° → virada
  40°; 360 ÷ 40 = 9 lados", `q-exemplo-2` "pentágono 108°; 108 − 90 = 18; (180 − 18) ÷ 2 = 81"); "Três jeitos"
  (`q-triangulos` "6 − 2 = 4 triângulos; 4 × 180 = 720; 720 ÷ 6 = 120", `q-viradas` "360 ÷ 6 = 60; 180 − 60 = 120",
  `q-centro` "(180 − 60) ÷ 2 = 60; 60 + 60 = 120", `q-cuidado` "6 triângulos? 1.080 ÷ 6 = 180: não"); "Variações"
  (`q-var-isosceles` "40° no topo ou na base: 70 ou 100", `q-var-retos` "90 + 90 = 180: não sobra ângulo"); "Síntese"
  (`q-sint-1`, `q-sint-2`).

No módulo da aula: `regular(n) -> Vec<(f64, f64)>` (os vértices em `ponto_da_volta(360 × k ÷ n)`), `interno(n) -> i64`
(`angulo` medido entre três vértices seguidos), `soma_medida(n)` (soma dos `interno` medidos em cada vértice) e
`leque(n) -> usize` (os triângulos (0, k, k + 1) de `regular(n)`, conferindo que a soma dos ângulos medidos deles é
`soma_medida(n)`). `quadrado_dentro(n) -> i64` constrói o quadrado sobre o lado (0, 1), para o lado do centro, e mede o
ângulo no vértice 0 entre o lado do quadrado e o lado (0, n − 1). `triangulos() -> Vec<[i64; 3]>` lista os triângulos
de ângulos inteiros positivos (a ≤ b ≤ c, a + b + c = 180): é a força bruta de `v-isosceles-40`, `v-dois-retos`,
`v-equilatero`, `s-isosceles-50` e `s-terceiro`. `casinha()` constrói o quadrado (0, 0)–(1, 1) e a ponta (1/2, 1 +
√3/2) e mede o ângulo. Os erros são regras: `e-n-triangulos` usa `n` triângulos, `e-virada-e-angulo` dá `180 − x`,
`e-base-isosceles` não divide por 2, `e-soma-360` troca 180 por 360.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-4-vezes-180 / r-360-por-6 / r-108-menos-90 | num | — | 720 / 60 / 18 | `Conta`; aparecem nas falas | — |
| ex-soma | ME | decágono | "1.440" | `soma_medida(10)`; método (10 − 2) × 180 (`Alts`, alternativas com `com_milhar`) | "1.800" = 10 × 180 (e-n-triangulos); "2.880" = 8 × 360 (e-soma-360); "360" = soma das viradas (e-virada-e-angulo); "1.260" (sem erro) |
| ex-virada | num | decágono | 36 | 180 − `interno(10)`; método 360 ÷ 10 | 144 = `interno(10)` (e-virada-e-angulo) |
| ex-base-centro | num | decágono, centro | 72 | `angulo(centro, v0, v1)` em `regular(10)`; método (180 − 36) ÷ 2 | 144 = 180 − 36 (e-base-isosceles); 162 = (360 − 36) ÷ 2 (e-soma-360) |
| ex-lados | num | 156 graus | 15 | os n de 3 a 60 com `interno(n) == 156`: só [15]; método 360 ÷ (180 − 156) | — |
| v-doze-lados | num | 12 lados | 150 | `interno(12)`; método 10 × 180 ÷ 12 | 30 (e-virada-e-angulo); 180 = 12 × 180 ÷ 12 (e-n-triangulos) |
| v-isosceles-40 | ME | isósceles, um ângulo 40 | "Pode ser 70 ou 100 graus" | o conjunto dos maiores ângulos dos isósceles de `triangulos()` com um 40: {70, 100}; cada alternativa é um conjunto; só a correta bate (`confere_formulas`) | "Só 140 graus" = 180 − 40 sem dividir (e-base-isosceles); "Só 160 graus" = (360 − 40) ÷ 2 (e-soma-360); "Só 70 graus", "Só 100 graus" (sem erro) |
| v-dois-retos | ME | dois ângulos de 90 | "Nenhum valor: 90 + 90 já dá 180" | nenhum triângulo de `triangulos()` com dois 90 → `confere_gabarito(p, None)`; `confere_distratores` | "180" = 360 − 90 − 90 (e-soma-360); "30", "45", "90" (sem erro) |
| v-equilatero | num | três iguais | 60 | o único de `triangulos()` com a = b = c; método 180 ÷ 3 | 120 = 360 ÷ 3 (e-soma-360) |
| v-onze-lados | num | soma 1.620 | 11 | os n de 3 a 30 com `soma_medida(n) == 1620`: só [11]; método 1.620 ÷ 180 + 2 | 9 = 1.620 ÷ 180 (e-n-triangulos) |
| v-regra | ME | N | "(N − 2) × 180 ÷ N" | closures `fn(n) -> f64` contra `interno(n)` para n de 3 a 12; só a correta acerta todos (`confere_formulas`) | "360 ÷ N" (e-virada-e-angulo); "(N − 2) × 360 ÷ N" (e-soma-360); "N × 180 ÷ N" (e-n-triangulos); "(N − 2) × 180" (sem erro) |
| sv-vinte-lados | num | 20 lados | 162 | `interno(20)`; método 180 − 360 ÷ 20 | 18 (e-virada-e-angulo) |
| s-isosceles-50 | num | 50 entre os lados iguais | 65 | o isósceles de `triangulos()` com 50 entre os iguais (o diferente é 50); método (180 − 50) ÷ 2 | 130 (e-base-isosceles); 155 = (360 − 50) ÷ 2 (e-soma-360) |
| s-vinte-e-quatro | num | 24 lados | 165 | `interno(24)` | 15 (e-virada-e-angulo); 180 (e-n-triangulos) |
| s-terceiro | num | 35 e 85 | 60 | o único c de `triangulos()` com {35, 85, c}; método 180 − 35 − 85 | 240 = 360 − 35 − 85 (e-soma-360) |
| p-decagono-e-quadrado | num | decágono e quadrado | 54 | `quadrado_dentro(10)`; método 144 − 90 | 90 = 180 − 90 (e-n-triangulos: ângulo de 180) |
| p-quatro-vertices | num | 12 lados; vértices 1 a 4 | 30 | `angulo(v3, v0, v1)` em `regular(12)`; método (360 − 2 × 150) ÷ 2 | 60 = 360 − 300 sem dividir (e-base-isosceles) |
| p-casinha | num | quadrado e equilátero | 75 | `casinha()`; método 90 − (180 − 150) ÷ 2 | 60 = 90 − 30 sem dividir (e-base-isosceles) |

Erros: 4 previstos e **25** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 25)`).
Contas da exposição conferidas: "6 − 2 = 4", "4 × 180 = 720", "720 ÷ 6 = 120" (= `soma_medida(6)` e `interno(6)`),
"360 ÷ 6 = 60", "180 − 60 = 120", "(180 − 60) ÷ 2 = 60", "60 + 60 = 120", "6 × 180 = 1.080", "1.080 ÷ 6 = 180",
"180 − 140 = 40", "360 ÷ 40 = 9" (= os n com `interno(n) == 140`), "3 × 180 = 540", "540 ÷ 5 = 108" (= `interno(5)`),
"108 − 90 = 18" (= `quadrado_dentro(5)`) e "(180 − 18) ÷ 2 = 81" (medido no triângulo do pentágono). `questoes_reais`:
no octógono regular, os ângulos do quadrilátero de 4 vértices seguidos medem 135, 135, 45 e 45 (OBM 2022 Q3) e, no
hexágono com um quadrado dentro, `quadrado_dentro(6) == 30` (OBM 2023 Q3), sem citar nada disso na aula.

### Aula 3 — `perimetro-e-area`: "Perímetro e área: contar lados e quadradinhos"
- **topico:** "Perímetro e área: figuras de quadradinhos e retângulos".
- **plano:** central: área é quanto cabe dentro (conte os quadradinhos; no retângulo, comprimento × largura) e
  perímetro é o comprimento da volta (some os lados da borda). Quando duas peças se encostam, o lado colado fica dentro:
  some 4 lados por quadradinho e tire 2 por colagem. Difícil: tirar o lado colado só uma vez; confundir área e
  perímetro; empurrar os degraus de uma figura com reentrância ou buraco; achar que a área de um quadradinho é o lado.
  Chave: perímetro = 4 × quadradinhos − 2 × colagens; empurrar os degraus para fora só quando a borda não volta para
  dentro. Pré-requisito: tabuada e contas de cabeça (bloco 1).
- **Revisão:** `r-5-vezes-4` → 20; `r-20-menos-8` → 12; `r-7-mais-3` → 10. Fala final: "Essas contas aparecem já, já, na
  borda de uma figura."
- **Âncora:** cinco quadradinhos de 3 centímetros de lado formam uma figura: três lado a lado numa fileira e, em cima do
  quadradinho do meio, mais dois, um sobre o outro. Qual é o perímetro da figura?
- **Exposição (no problema-âncora):** (1) **Andar na borda:** dando a volta, contam-se 12 lados de quadradinho:
  12 × 3 = 36 centímetros. (2) **Peças menos colagens:** 5 quadradinhos têm 5 × 4 = 20 lados; há 4 colagens, e cada uma
  esconde 2 lados: 4 × 2 = 8; 20 − 8 = 12 lados; 12 × 3 = 36. (3) **Empurrar os degraus:** empurrando para fora os
  degraus da borda, ela vira a de um quadrado de 3 por 3 quadradinhos: 2 × (3 + 3) = 12 lados. Vale porque a borda
  dessa figura não volta para dentro. **Cuidado:** área não é perímetro: cada quadradinho tem 3 × 3 = 9 centímetros
  quadrados, e a figura, 5 × 9 = 45 centímetros quadrados. **Incógnita variada (o outro extremo):** com os mesmos 5
  quadradinhos, o menor perímetro é com eles juntos num bloco de 2 por 3 sem um canto: 10 lados, 10 × 3 = 30
  centímetros; a figura da âncora já tem o maior, 12 lados. **Segundo exemplo (retângulo):** um retângulo de 7 por 3
  metros tem área 7 × 3 = 21 metros quadrados e perímetro 2 × (7 + 3) = 20 metros.
- **Exploração (problema novo: 7 quadradinhos de 2 centímetros: uma fileira de 4 e, em cima dela, encostada à esquerda,
  uma fileira de 3):** `ex-area` (numérica) "Qual é a área da figura, em centímetros quadrados?" → 28; `ex-perimetro`
  (numérica) "Qual é o perímetro, em centímetros?" → 24 (métodos 1 e 2); `ex-escada` (numérica) "Uma escada de 10
  quadradinhos de 1 metro tem 4 na fileira de baixo e, em cima, 3, depois 2 e depois 1, todas encostadas à esquerda.
  Qual é o perímetro, em metros?" → 16 (método 3); `ex-menor-seis` (numérica) "Juntando 6 quadradinhos de 1 metro, lado
  com lado, qual é o menor perímetro possível?" → 10 (o outro extremo).
- **Variação:**
  - `v-ele` (numérica): 4 quadradinhos de 5 centímetros formam um L: três empilhados e um ao lado do de baixo. Qual é o
    perímetro? → 50 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-anel` (numérica): 8 quadradinhos de 2 metros formam um quadrado de 3 por 3 sem o do meio, que fica vazio. Qual é
    o perímetro, contando a borda de fora e a de dentro? → 32 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-u` (numérica): 7 quadradinhos de 1 metro formam um U: uma fileira de 3 e, em cima de cada ponta, uma coluna de
    2. Qual é o perímetro? → 16 [contraexemplo; contraste; um_problema_muitas_variacoes];
  - `v-fila-dez` (numérica): 10 quadradinhos de 1 metro numa fileira só. Qual é o perímetro? → 22 [caso_limite;
    contraste; um_problema_muitas_variacoes];
  - `v-lado-maior` (numérica): um retângulo tem área de 36 metros quadrados e perímetro de 26 metros, com lados inteiros.
    Quanto mede o lado maior? → 9 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Uma figura de Q quadradinhos de lado 1, com C colagens de lado inteiro entre eles,
    tem perímetro" → "4 × Q − 2 × C" (alternativas a correta, "4 × Q − C", "4 × Q", "Q + C", "2 × Q + 2")
    [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "área: conte quadradinhos; retângulo: lado × lado" e "perímetro = 4 × peças − 2 × colagens;
  empurrar só sem reentrância". `sv-oito-por-seis` (numérica) "Qual é o perímetro de um retângulo de 8 por 6 metros?"
  → 28.
- **Saída:** `s-area` (numérica) "Qual é a área de um retângulo de 8 por 5 centímetros, em centímetros quadrados?" →
  40; `s-cruz` (numérica) "Cinco quadradinhos de 5 centímetros formam uma cruz: um no meio e um encostado em cada lado
  dele. Qual é o perímetro?" → 60; `s-doze` (numérica) "Com 12 quadradinhos de 1 metro você monta um retângulo. Qual é
  o maior perímetro possível?" → 26.
- **Prática:**
  - `p-deslocados` (base, numérica): três quadrados de 4 centímetros de lado estão lado a lado, encostados. Um quarto
    quadrado igual fica em cima, encostado, com metade sobre o quadrado do meio e metade sobre o da direita. Qual é o
    perímetro da figura? → 40;
  - `p-guardanapo` (variação, numérica): um guardanapo retangular tem perímetro de 44 centímetros. Dobrado ao meio de um
    dos jeitos, o retângulo dobrado tem perímetro de 32 centímetros. Qual é a área do guardanapo aberto, em centímetros
    quadrados? → 120;
  - `p-faixas` (extensão, numérica): um retângulo de 24 por 9 centímetros é dividido em 4 retângulos de mesma área:
    primeiro, uma faixa em pé, encostada à esquerda, de toda a altura; no que sobra, uma faixa deitada, encostada em
    cima, de toda a largura que sobrou; o resto é cortado em dois por um corte em pé. Qual é o perímetro de cada um dos
    dois últimos? → 30.
- **Erros previstos:** `e-area-e-perimetro` (leitura: responde a área quando a pergunta é o perímetro, ou o contrário:
  28 em vez de 24; reação "Perímetro é a volta, em lados; área é o que cabe dentro, em quadradinhos.");
  `e-sem-tirar-colados` (conceito: soma os lados de todas as peças sem tirar os colados: 7 × 4 × 2 = 56 em vez de 24;
  reação "Lado colado fica dentro da figura: ele não é borda e sai da conta."); `e-tira-uma-vez` (execução: tira cada
  colagem uma vez só: (28 − 8) × 2 = 40 em vez de 24; reação "Cada colagem esconde dois lados, um de cada peça: tire 2
  por colagem."); `e-empurra-reentrancia` (conceito: empurra os degraus numa figura com reentrância ou buraco: 12 em vez
  de 16; reação "Empurrar os degraus só vale sem reentrância nem buraco: conte cada lado da borda.");
  `e-area-com-lado` (execução: usa o lado do quadradinho como a área dele: 7 × 2 = 14 em vez de 28; reação "A área de
  cada quadradinho é lado vezes lado, e não o lado.").
- **Referências** (lidas pelo planejador; as três da amostra de `perimetro-e-area`):
  - `ref-obmep-2024-n1-q16` (OBMEP, Nível 1, 2024, fase 1, Q16; "Só a estrutura: figura de quatro quadrados iguais
    encostados, alguns deslocados; o perímetro é a soma dos perímetros menos duas vezes os trechos encostados") →
    `p-deslocados`. Na questão, quadrados de 3 centímetros em três andares (resposta 30); na aula, quadrados de 4, três
    numa fileira e um em cima, deslocado meio lado.
  - `ref-obmep-2025-n1-q9` (OBMEP, Nível 1, 2025, fase 1, Q9; "Só a estrutura: folha retangular de perímetro conhecido
    dobrada ao meio de dois jeitos; o perímetro de um dobrado dá os lados") → `p-guardanapo`. Na questão, 50 e 35
    centímetros e pede-se o outro perímetro (40); na aula, 44 e 32 e pede-se a área.
  - `ref-obm-2026-n1-q1` (OBM, Nível 1, 2026, Q1; "Só a estrutura: retângulo dividido em retângulos de mesma área por
    cortes que alternam em pé e deitados; as medidas saem da área de cada parte, e pede-se o perímetro de uma delas") →
    `p-faixas`. Na questão, 48 por 15 e 6 partes (resposta 46); na aula, 24 por 9 e 4 partes.
- **Quadro:** "Problema" (`q-ancora-1` "5 quadradinhos de 3 cm: 3 na fileira, 2 em cima do meio", `q-ancora-2`
  "perímetro 36 cm", `q-extremos` "menor: bloco 2 × 3 sem canto, 10 × 3 = 30", `q-exemplo-2` "7 × 3: área 21; 2 × (7 +
  3) = 20"); "Três jeitos" (`q-borda` "12 lados × 3 = 36", `q-pecas` "5 × 4 = 20; 20 − 8 = 12", `q-degraus` "quadrado 3
  por 3: 2 × (3 + 3) = 12", `q-cuidado` "área: 5 × 9 = 45 cm quadrados"); "Variações" (`q-var-anel` "buraco: borda de
  fora 12 + de dentro 4", `q-var-u` "U: empurrar daria 12, mas são 16"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `casas(desenho: &[&str]) -> BTreeSet<(i32, i32)>` (decisão 4), `perimetro(&casas) -> i64` (lados sem
vizinha, força bruta), `colados(&casas) -> i64` (pares vizinhos), `area(&casas, lado) = casas.len() × lado × lado` e
`poliominos(n) -> BTreeSet<BTreeSet<(i32, i32)>>` (crescimento a partir de uma casa, normalizado). `retangulos(area)`
lista os pares (a, b) inteiros com a × b = área. Em `p-deslocados`, cada quadrado de 4 centímetros vira um bloco 2 por
2 de casas de 2 centímetros (o de cima começa uma casa à direita do do meio), e o perímetro é `perimetro × 2`. Em
`p-guardanapo`, a força bruta varre os lados inteiros (a, b) com 2 × (a + b) = 44 e algum dobrado (a ÷ 2, b) ou (a, b ÷
2) de perímetro 32; todas as soluções dão a mesma área. Em `p-faixas`, varre as posições inteiras dos cortes (x1 de 1 a
23, y de 1 a 8, x2) com as 4 áreas iguais: uma só solução.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-5-vezes-4 / r-20-menos-8 / r-7-mais-3 | num | — | 20 / 12 / 10 | `Conta`; aparecem nas falas | — |
| ex-area | num | 7 de 2 cm | 28 | `area(casas(fileiras 4 e 3), 2)`; método 7 × 2 × 2 | 14 = 7 × 2 (e-area-com-lado); 24 = o perímetro (e-area-e-perimetro) |
| ex-perimetro | num | idem | 24 | `perimetro × 2`; método (4 × 7 − 2 × 8) × 2 | 56 = 4 × 7 × 2 (e-sem-tirar-colados); 40 = (28 − 8) × 2 (e-tira-uma-vez); 28 = a área (e-area-e-perimetro) |
| ex-escada | num | escada 4, 3, 2, 1 de 1 m | 16 | `perimetro(escada)`; método 2 × (4 + 4) | 40 = 10 × 4 (e-sem-tirar-colados); 28 = 40 − 12 (e-tira-uma-vez); 10 = a área (e-area-e-perimetro) |
| ex-menor-seis | num | 6 de 1 m | 10 | menor `perimetro` em `poliominos(6)` | 24 = 6 × 4 (e-sem-tirar-colados) |
| v-ele | num | L de 4, 5 cm | 50 | `perimetro × 5`; método (16 − 2 × 3) × 5 | 80 (e-sem-tirar-colados); 65 = (16 − 3) × 5 (e-tira-uma-vez); 100 = a área (e-area-e-perimetro) |
| v-anel | num | 3 por 3 sem o meio, 2 m | 32 | `perimetro × 2` (conta a borda do buraco); método (12 + 4) × 2 | 24 = só a borda de fora, 12 × 2 (e-empurra-reentrancia); 64 = 8 × 4 × 2 (e-sem-tirar-colados) |
| v-u | num | U de 7, 1 m | 16 | `perimetro(U)`; método 28 − 2 × 6 | 12 = 2 × (3 + 3), empurrando (e-empurra-reentrancia); 28 (e-sem-tirar-colados); 22 = 28 − 6 (e-tira-uma-vez) |
| v-fila-dez | num | 10 em fila, 1 m | 22 | `perimetro`; método 2 × (10 + 1) | 40 (e-sem-tirar-colados); 31 = 40 − 9 (e-tira-uma-vez); 10 = a área (e-area-e-perimetro) |
| v-lado-maior | num | área 36, perímetro 26 | 9 | os pares de `retangulos(36)` com 2 × (a + b) = 26: só (4, 9); o maior | — |
| v-regra | ME | Q, C | "4 × Q − 2 × C" | closures `fn(q, c) -> i64` contra `perimetro` de todo poliominó de 1 a 6 casas; só a correta acerta todos (`confere_formulas`) | "4 × Q − C" (e-tira-uma-vez); "4 × Q" (e-sem-tirar-colados); "Q + C", "2 × Q + 2" (sem erro; o 2 por 2 os derruba) |
| sv-oito-por-seis | num | 8 por 6 m | 28 | `perimetro` do retângulo de casas 8 por 6; método 2 × (8 + 6) | 48 = a área (e-area-e-perimetro) |
| s-area | num | 8 por 5 cm | 40 | `area` do retângulo de casas 8 por 5; método 8 × 5 | 26 = o perímetro (e-area-e-perimetro) |
| s-cruz | num | cruz de 5, 5 cm | 60 | `perimetro × 5`; método (20 − 8) × 5 | 100 = 20 × 5 (e-sem-tirar-colados); 80 = 16 × 5 (e-tira-uma-vez); 125 = a área (e-area-e-perimetro) |
| s-doze | num | 12 de 1 m, retângulo | 26 | maior `perimetro` entre os retângulos de `retangulos(12)` montados em casas | 48 = 12 × 4 (e-sem-tirar-colados) |
| p-deslocados | num | 3 + 1 quadrados de 4 cm | 40 | `perimetro × 2` nas casas de meio lado; método 4 × 16 − 2 × 12 | 64 = 4 × 16 (e-sem-tirar-colados); 52 = 64 − 12 (e-tira-uma-vez) |
| p-guardanapo | num | perímetros 44 e 32 | 120 | a varredura dá (12, 10) e (10, 12), área 120 nas duas; método lados 22 − 10 e 10 | 34 = o perímetro do outro dobrado (e-area-e-perimetro) |
| p-faixas | num | 24 por 9; 4 partes | 30 | a varredura dá (6, 3, 9): os dois últimos são 9 por 6; método área 54, 54 ÷ 9 = 6, 54 ÷ 18 = 3 | 54 = a área de cada parte (e-area-e-perimetro) |

Erros: 5 previstos e **32** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 32)`).
Contas da exposição conferidas (montadas com `format!` a partir de `casas` da âncora): "12 × 3 = 36", "5 × 4 = 20",
"4 × 2 = 8" (com `colados == 4`), "20 − 8 = 12" (= `perimetro`), "2 × (3 + 3) = 12", "3 × 3 = 9", "5 × 9 = 45",
"10 × 3 = 30" (com o menor `perimetro` de `poliominos(5)` igual a 10 e o maior igual a 12), "7 × 3 = 21" e
"2 × (7 + 3) = 20". `questoes_reais`: a varredura de `p-guardanapo` com 50 e 35 dá o outro perímetro 40 (OBMEP 2025 Q9)
e a de `p-faixas` com 48 por 15 e 6 partes alternadas dá o último perímetro 46 (OBM 2026 Q1), sem citar nada disso na
aula.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBMEP 2019 F1 Q3; 2024 F1 Q5 e Q16; 2025 F1 Q9 | `onde` das fontes `obmep-2019-f1`, `obmep-2024-f1` e `obmep-2025-f1` em `curriculo/mapa-curricular.json` (Drive: `curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`). Q5 e Q16 de 2024 são figuras: ler como imagem (páginas 2 e 3) |
| OBM 2022 Q3; OBM 2023 Q3; OBM 2026 Q1 | `onde` das fontes `obm-2022`, `obm-2023` e `obm-2026` (a Q1 de 2026 é figura: página 1) |
| OPM 2020 Q2 | `onde` da fonte `opm-2020`, só o bloco "Nível α" (figura na página 1) |
| Canguru 2023 Q3 | `/mnt/c/Olimpic/provas/Prova+Nível+E+2023.pdf`, página 1 (figura: ler como imagem) |

## Paralelismo
Este bloco roda **em paralelo com o bloco 11** (`aulas-geometria-2`), cada um no seu worktree. Nenhuma feature de
infraestrutura antes (decisão 2).

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-geometria-1` / `feat/aulas-geometria-1` | `aulas/angulos-numa-volta.json`, `aulas/angulos-dos-poligonos.json`, `aulas/perimetro-e-area.json`, `curriculo/mapa-curricular.json` (só os objetos `figuras-e-angulos` e `perimetro-e-area`), `crates/olimpic-core/tests/aulas_geometria_1/main.rs`, `.../angulos_numa_volta.rs`, `.../angulos_dos_poligonos.rs`, `.../perimetro_e_area.rs` |
| `../Olimpic-wt/aulas-geometria-2` / `feat/aulas-geometria-2` | `aulas/cobrir-tabuleiros.json`, `aulas/pilhas-e-camadas.json`, `aulas/girar-e-espelhar.json`, `curriculo/mapa-curricular.json` (só os objetos `quebra-cabecas-visuais` e `simetria-e-transformacoes`), `crates/olimpic-core/tests/aulas_geometria_2/main.rs`, `.../cobrir_tabuleiros.rs`, `.../pilhas_e_camadas.rs`, `.../girar_e_espelhar.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha
`"aulas_previstas"` de dois objetos (e acrescenta 4 linhas abaixo de `figuras-e-angulos` e 3 abaixo de
`perimetro-e-area`); o bloco 11, a dos dois objetos seguintes. Entre a última linha que este bloco toca (no fim do objeto
`perimetro-e-area`) e a primeira do bloco 11 (`"aulas_previstas": 2` de `quebra-cabecas-visuais`) ficam 9 linhas
intactas (`},`, `{`, `id`, `nome`, `area`, `descricao` e os 3 de `pre_requisitos`). O planejador simulou as duas edições
num clone e `git merge-tree --write-tree` saiu 0, sem conflito, com o JSON válido e as 4 listas `aulas` no lugar.
Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 a 3 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-estrategias (já mergeados) → **feat/aulas-geometria-1** → feat/aulas-geometria-2

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: `grep -rnE "fn (angulo|ponto_da_volta|perimetro|casas|colados)\b" crates/olimpic-core/tests/` → só
      `aulas_geometria_1/` (no fim do bloco).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 33 linhas `ok:` (as 30 do `main` depois do bloco 9 e
      as 3 do bloco), as 3 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_geometria_1` → 19 testes passam (6 por aula e o de `angulo` no `main.rs`).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 33 aulas (inclui
      `referencias_de_toda_aula_reais_e_da_amostra`: OBMEP 2024 F1 Q5 para `angulos-numa-volta`).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos (inclusive `°`) percorrem as 33 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 10. Geometria I (\`aulas-geometria-1\`) | 3 | 3 | \`angulos-numa-volta\`, \`angulos-dos-poligonos\`, \`perimetro-e-area\` |`
      e `| **Total** | 50 | 33 | |`.
- [ ] `git diff --stat main...feat/aulas-geometria-1` → só os 8 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-geometria-1 -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `figuras-e-angulos` (5) e `perimetro-e-area` (4).
- [ ] Nenhum `°`, `cm²` ou `m²` fora do quadro: `grep -c "°" aulas/angulos-*.json` só conta entradas de `quadro`, e
      `grep -E "cm²|m²" aulas/perimetro-e-area.json` não acha nada.
- [ ] Depois do merge deste bloco, no repositório principal: `git merge-tree --write-tree main feat/aulas-geometria-2`
      → saída 0. Depois dos dois merges, `validar-aula -- aulas` no `main` → 36 linhas `ok:` e `--progresso` →
      `| **Total** | 50 | 36 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 3 tabelas de contas; abre as 9 questões citadas (OBMEP 2024 Q5 e
      Q16, OBM 2026 Q1, OPM 2020 Q2 e Canguru 2023 Q3 são figuras: ler como imagem) e confirma a estrutura das
      `observacao`; compara `p-raios` com a OBMEP 2024 Q5, `p-giros` com a OBMEP 2019 Q3, `p-guardanapo` com a OBMEP 2025
      Q9 e `p-faixas` com a OBM 2026 Q1 (contexto, disposição e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Figura mal entendida só pela fala | média | Toda figura em palavras curtas e no quadro; só formas fáceis de dizer (fileiras, colunas, relógio, roda); nada de "veja a figura"; o crítico lê cada enunciado sem desenho |
| Ângulo medido em `f64` com erro de arredondamento | baixa | Decisão 3: só vira inteiro a menos de 1e-9; o teste de `angulo` no `main.rs` cobre 90, 180 e 60 |
| A voz ler `°` ou `cm²` mal | média | Decisão 5: "graus" e "centímetros quadrados" por extenso fora do quadro; o aceite tem o `grep` |
| Resposta de ângulo copiada de um dado | baixa | Lição "gabarito diferente dos dados" conferida em cada linha das tabelas (ex.: `v-seis-horas` 180 ≠ 6) |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas, escritas para todas as perguntas ligadas; antes do commit, o executor lê cada reação contra cada pergunta (lição do bloco 5) |
| Enunciado parecido demais com a questão real | baixa | Contexto e disposição trocados (OBMEP 2024 Q5: roda-gigante, quarto, 7 cabines → bicicleta, 120 graus, 5 raios; OBMEP 2019 Q3: formiga, norte, 8 placas → a Lia, leste, 7 ordens; Canguru 2023 Q3: furos no 1 e no 5 → no 2 e no 9; OBM 2023 Q3: hexágono e dois quadrados → decágono e um quadrado; OBM 2022 Q3: octógono e trapézio → 12 lados e um ângulo; OPM 2020 Q2: três retângulos → quadrado e equilátero; OBMEP 2024 Q16: três andares → fileira e um deslocado; OBMEP 2025 Q9: pede o outro perímetro → pede a área; OBM 2026 Q1: 48 por 15, 6 partes → 24 por 9, 4 partes); o crítico compara |
| Conflito no JSON do mapa com o bloco 11 | baixa | 9 linhas intactas entre as edições; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("a oitava cabine", "depois de 5 espaços"). `fala-fluida` D7 (letra solta) e D8 (`-x²`) são contornadas:
as letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente (área por extenso).
