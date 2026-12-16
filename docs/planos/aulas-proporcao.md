# Plano: aulas-proporcao

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 14** "Proporção e dados" (`aulas-proporcao`): tópicos
`razao-e-proporcao` (2 aulas), `tabelas-graficos-e-media` (1 aula) e `soma-e-razao` (1 aula). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-07

**Procedimento comum:** `docs/planos/aulas-lotes.md`, com a estrutura da aula, as falas, os números, as referências, o
aceite padrão e a seção final "Lições dos críticos", que vale inteira aqui. **Modelos de forma:**
`docs/planos/aulas-fracoes.md` e `docs/planos/aulas-geometria-3.md`. **API de teste:**
`crates/olimpic-core/tests/comum/aulas.rs` (inclusive `Fr`, que já está no `main`) e `aulas/LEIA-ME.md`. Os moldes são
`crates/olimpic-core/tests/aulas_problemas_tipo_1/` (problema-tipo com barras) e `crates/olimpic-core/tests/aulas_fracoes/`
(casos com `V = Fr`). **Depende de:** blocos 1 a 13 mergeados no `main` (44 aulas). Os blocos 12 e 13 estão em
execução e entram antes deste (passo 0). **Roda em paralelo com** `aulas-problemas-tipo-2` (bloco 15,
`docs/planos/aulas-problemas-tipo-2.md`), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco. Todo gabarito é conferido por força bruta e por contas exatas (`Fr`) no teste do bloco:
- `razao-e-regra-de-tres`: proporção direta pelo valor de um, pela tabela e pela regra de três; razão "2 para 3"; uma
  situação que parece proporcional e não é;
- `escala-e-velocidade`: distância, tempo e velocidade com horas e minutos; velocidade média; escala de mapa;
- `tabelas-e-media`: média como soma ÷ quantidade e como "igualar"; quanto falta para uma média; média de grupos de
  tamanhos diferentes; leitura de tabela descrita em palavras;
- `soma-e-razao`: soma e razão, diferença e razão e razão "a para b", pelo desenho de partes iguais.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md` e as pastas de teste
  de outros blocos. Por rodar em paralelo, o bloco **não** mexe em `tests/comum/`.
- **Gráficos desenhados.** O app não desenha gráficos. Toda tabela ou gráfico é descrito em palavras no enunciado
  ("30 litros na segunda, 45 na terça...") e, na exposição, escrito no quadro em linha. Nada de "veja o gráfico".
- Grandezas inversamente proporcionais como tópico (só aparecem em `p-volta`, que se resolve pela distância), juros,
  porcentagem (bloco 13), moda e mediana, probabilidade e chance (a OPM 2022 Q2 não é citada: é sobre apostas).
- Encontro e perseguição, pista circular e idades (bloco 15). A aula `escala-e-velocidade` trata **um** móvel por vez.
- Frações por extenso geradas por função. `por_extenso` existe só em `tests/aulas_fracoes/main.rs` (bloco 13) e
  **não** é copiada nem usada (decisão 4).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, o executor troca o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Fração exata `Fr` (`de`, `novo`, `ler`, `inteiro`, `decimal`, `+ − × ÷`, `Ord`, `impl Valor`) | `crates/olimpic-core/tests/comum/aulas.rs` (já no `main`, feature `aulas-infra-fracoes`) | Preços com vírgula (aula 1), horas como fração (aula 2), médias com vírgula (aula 3). Tabelas `Linha<E, Fr>` onde há valor não inteiro |
| Tabela de casos e erros | `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos`, `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `casos()` e `erros_do_proprio` de cada módulo, como nos blocos anteriores |
| Problema sem solução | `ItemSemSolucao`, `confere_sem_solucao`, `erros_dos_itens_sem_solucao` | `v-50-balas` (aula 4) |
| Alternativas de texto | `confere_formulas`, `confere_gabarito(p, None)`, `confere_gabarito_texto` | as 4 `v-regra` |
| Força bruta | `so_um`, `tuplas`, `mmc` | soluções únicas, as notas de 0 a 10 de `v-menor-nota` (`tuplas(&[11; 4])`), razões encadeadas de `p-clube` |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao`, `confere_enunciado`, `com_milhar`, `confere_pecas_da_revisao`, `confere_explicacao` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`. `com_milhar(500000)` monta "500.000" |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs` | Mesmo molde: `tests/aulas_proporcao/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Soma e diferença (barras) | aula `soma-e-diferenca` (bloco 3) | Pré-requisito citado no `plano` da aula 4. `par` e `igualar` de `soma_e_diferenca.rs` **não** são usadas: `par` busca pela diferença, e não pela razão; `igualar(a, b)` diz quanto passar entre **dois** valores, e `reparte_igual` (aula 3) dá o valor comum de **n** valores. As várias `pares` de `aulas_contagem_1/` e `aulas_numeros/` contam outra coisa (algarismos), e por isso a função da aula 4 tem outro nome, `pares_na_razao` |
| Dinheiro e horas | aula `medidas-tempo-e-dinheiro` (bloco 6) | Pré-requisito citado no `plano` das aulas 1 e 2. Os auxiliares `minutos`/`horario` de `medidas_tempo_e_dinheiro.rs` **não** são usados: aqui o tempo é contado em minutos inteiros e a hora é `Fr::novo(m, 60)` |
| Frações e decimais | aulas `fracao-de-quantidade` e `numeros-decimais` (bloco 13) | Pré-requisito citado no `plano` das aulas 1 e 3 |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 12 referências, todas lidas pelo planejador. Nenhuma é citada por outra aula do `main`, dos branches `feat/aulas-geometria-3` e `feat/aulas-fracoes`, dos planos dos blocos 12 e 13 ou do plano do bloco 15 |

## Decisões
1. **Ids.** `razao-e-regra-de-tres` e `escala-e-velocidade` (tópico `razao-e-proporcao`, nessa ordem); `tabelas-e-media`
   (tópico `tabelas-graficos-e-media`); `soma-e-razao` (tópico `soma-e-razao`; o id pode repetir o do tópico, como
   `soma-e-diferenca`).
2. **Sem feature de infraestrutura.** `Fr` já está em `comum/`. Tudo o que é novo é de uma aula só e fica no módulo dela
   (nomes na seção de cada aula). Se, ao escrever, uma função aparecer em dois módulos do bloco, ela vai para o
   `main.rs` do bloco (lição dos blocos 6 e 7). O bloco 15, que roda junto, usa outras funções: ele simula **dois**
   móveis e varre anos, e não importa nada daqui. Se um bloco futuro precisar de uma função daqui, a extração para
   `comum/` é uma feature sozinha antes dele.
3. **A OBMEP 2025 Q12 não é citada.** Ela é da amostra de `razao-e-proporcao`, mas o bloco 13 já a usa em
   `numeros-decimais` (decisão 7 de `docs/planos/aulas-fracoes.md`). As referências daqui estão conferidas contra o
   `main`, os dois branches em execução e os dois planos.
4. **Razões e frações faladas.** A razão é falada "2 para 3" ("para cada 2 meninos há 3 meninas"), e no quadro pode
   aparecer "2 : 3". Frações só como palavras fixas ("meia hora", "um terço de hora"), escritas à mão no JSON. Os trechos
   conferidos pelo teste são as **contas** ("60 ÷ 3 = 20"), montadas com `format!`. Assim nenhuma função de fração por
   extenso é necessária.
5. **Unidades.** Nos textos falados (falas, enunciados, alternativas, explicações e reações): "quilômetros por hora",
   "metros por minuto", "gramas", "litros", "reais". Abreviações ("km/h", "m/min", "km", "cm", "h", "min") só no quadro,
   que não é falado. O teste genérico já acusa o "/" cru na voz.
6. **Contas exatas.** Tudo em `Fr` ou `i64`, sem `f64`. As forças brutas trabalham com **contagens**: centavos ou
   centésimos varridos, quilômetros somados minuto a minuto, pedaços de 1/n passados de um valor a outro e partes
   varridas uma a uma. O método da aula é a conta com `Fr`.
7. **Nenhuma resposta numérica a partir de 1000.** A maior é 540 (`v-tartaruga`). "500.000", "50.000" e "100.000" só
   aparecem em falas, enunciados e reações, nunca como resposta.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-proporcao`).** No `main`:
   ```
   git log --oneline main | grep -cE "merge: feat/aulas-(geometria-3|fracoes)$"   # 2
   ls aulas/*.json | wc -l                                                     # 44
   grep -c '"aulas": \[' curriculo/mapa-curricular.json                        # 31
   grep -rnE "fn (unidade|tabela|quantos_com|batidas|queima|km_andados|minutos_para|decimal_como_minutos|reparte_igual|chute|meta|pares_na_razao|diferenca_e_razao|por_partes|escala)\b" crates/olimpic-core/tests/
   ```
   O último `grep` não acha nada. Se achar uma dessas funções em `comum/`, o bloco a usa. Se achar na pasta de outro
   bloco, o orquestrador a extrai antes, numa feature sozinha.
   — arquivos: nenhum — teste: os comandos.

1. **Aula `razao-e-regra-de-tres`** (seção "Aula 1"). Escrever `aulas/razao-e-regra-de-tres.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `razao-e-proporcao`, trocar `"aulas_previstas": 2` (hoje sem
   vírgula) por `"aulas_previstas": 2,`, seguido de `"aulas": [`, `"razao-e-regra-de-tres"` e `]`, em linhas separadas.
   A edição é à mão, com a indentação do objeto `porcentagem`, e a lista ganha `"escala-e-velocidade"` no passo 2. Criar
   `crates/olimpic-core/tests/aulas_proporcao/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod comum;` e
   `mod razao_e_regra_de_tres;`) e `crates/olimpic-core/tests/aulas_proporcao/razao_e_regra_de_tres.rs` com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e
   `questoes_reais`.
   — arquivos: `aulas/razao-e-regra-de-tres.json`, `curriculo/mapa-curricular.json`, `.../aulas_proporcao/main.rs`,
   `.../aulas_proporcao/razao_e_regra_de_tres.rs`
   — teste: `cargo test -p olimpic-core --test aulas_proporcao razao_e_regra_de_tres`. Se o gabarito de `ex-quinze`
   fosse 63 (somando 9 ao preço), `tabela(6, 54, 15)` daria 135 e o teste falharia. `cargo test -p olimpic-core --test
   curriculo` falha se o id não entrar no mapa.

2. **Aula `escala-e-velocidade`** (seção "Aula 2"). Escrever `aulas/escala-e-velocidade.json`. Acrescentar
   `"escala-e-velocidade"` à lista `aulas` de `razao-e-proporcao`, depois de `"razao-e-regra-de-tres"`. Acrescentar
   `mod escala_e_velocidade;` ao `main.rs` e criar `.../escala_e_velocidade.rs` com os 6 testes.
   — arquivos: `aulas/escala-e-velocidade.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../escala_e_velocidade.rs`
   — teste: `cargo test -p olimpic-core --test aulas_proporcao escala_e_velocidade`. Se o gabarito de `v-padrao` fosse
   204 (3 h 40 min lido como 3,4 horas), `km_andados(60, 220)` daria 220 e o teste falharia.

3. **Aula `tabelas-e-media`** (seção "Aula 3"). Escrever `aulas/tabelas-e-media.json`. No objeto
   `tabelas-graficos-e-media` do mapa, fazer a mesma troca de `"aulas_previstas": 1` (hoje sem vírgula), com
   `"tabelas-e-media"`. Acrescentar `mod tabelas_e_media;` ao `main.rs` e criar `.../tabelas_e_media.rs` com os 6
   testes.
   — arquivos: `aulas/tabelas-e-media.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../tabelas_e_media.rs`
   — teste: `cargo test -p olimpic-core --test aulas_proporcao tabelas_e_media`. Se o gabarito de `ex-media` fosse 37,5
   (sem contar o zero da quarta), `reparte_igual(&[30, 45, 0, 35, 40])` daria 30 e o teste falharia.

4. **Aula `soma-e-razao`** (seção "Aula 4"). Escrever `aulas/soma-e-razao.json`. No objeto `soma-e-razao` do mapa,
   fazer a mesma troca de `"aulas_previstas": 1` (hoje sem vírgula), com `"soma-e-razao"`. Acrescentar
   `mod soma_e_razao;` ao `main.rs` e criar `.../soma_e_razao.rs` com os 6 testes.
   — arquivos: `aulas/soma-e-razao.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../soma_e_razao.rs`
   — teste: `cargo test -p olimpic-core --test aulas_proporcao soma_e_razao`. Se o gabarito de `ex-teatro` fosse 15
   (60 ÷ 4), `pares_na_razao(60, 4)` daria só (12, 48) e o teste falharia.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-proporcao`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão.

## As aulas do bloco

Valem para todas as aulas:
- 42 min (4, 3, 12, 12, 3, 8) e 20 perguntas: 8 de verificação, 6 de variação, 3 de saída e 3 de prática.
- Âncora sem pergunta. Exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta.
- Quadro com 4 regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`).

Os textos das falas são do executor, dentro das regras de `aulas-lotes.md` e das decisões 4 e 5. Outras regras:
- **Toda palavra técnica usada numa pergunta é definida numa fala antes dela** (lição do bloco 10): "razão", "proporção",
  "regra de três", "velocidade", "velocidade média", "escala", "média", "dobro", "triplo", "quádruplo", "parte".
- **Toda pergunta se entende sozinha** (lição do bloco 11): ela repete os dados.
- Letras que valem números só nas `v-regra`, consoantes separadas por espaço.
- Fala de transição não entrega a resposta do item seguinte.

**Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e lista a mudança no commit.

A variação de toda aula segue esta ordem, com todos os itens `um_problema_muitas_variacoes` menos o último: padrao
[separacao], nao_padrao [contraste], contraexemplo ou impossibilidade [contraste], caso_limite [contraste] e inversao
[separacao]. Por último vem `v-regra` [generalizacao; generalizacao; muitos_problemas_uma_solucao].

### Aula 1 — `razao-e-regra-de-tres`: "Razão e proporção: o valor de um e a regra de três"
- **topico:** "Razão e proporção: razão entre quantidades, proporção direta e regra de três".
- **plano:**
  - Central: duas quantidades são proporcionais quando crescem juntas, sempre na mesma razão. Se 3 ovos vão com 180
    gramas de farinha, cada ovo vai com 180 ÷ 3 = 60 gramas, e 5 ovos vão com 60 × 5 = 300. A razão "2 para 3" compara
    duas quantidades: para cada 2 de uma, há 3 da outra.
  - Difícil: somar a diferença em vez de multiplicar (180 + 2 = 182); trocar os pares na regra de três; parar no valor
    de um; usar proporção onde as coisas não crescem juntas.
  - Chave: achar o valor de 1; conferir com uma tabela (dobro, metade); perguntar "se um dobra, o outro dobra?".
  - Pré-requisito: divisão exata (bloco 1), a aula `medidas-tempo-e-dinheiro` (bloco 6) e as aulas
    `fracao-de-quantidade` e `numeros-decimais` (bloco 13).
- **Revisão:** `r-180-por-3` → 60; `r-180-vezes-2` → 360; `r-180-vezes-5` → 900. Fala final: "Essas contas aparecem já,
  já, numa receita de bolo."
- **Âncora:** uma receita de bolo usa 3 ovos para 180 gramas de farinha. Com 5 ovos, mantendo a receita, quantos gramas
  de farinha vão?
- **Exposição:**
  - (1) **Valor de um:** 180 ÷ 3 = 60 gramas por ovo; 60 × 5 = 300.
  - (2) **Tabela:** 3 ovos → 180; 6 ovos → 180 × 2 = 360; tirando 1 ovo, 360 − 60 = 300.
  - (3) **Regra de três:** "3 está para 180 assim como 5 está para o que procuro". Numa proporção, os produtos cruzados
    são iguais: 180 × 5 = 900 e 900 ÷ 3 = 300.
  - **Cuidado:** 2 ovos a mais não são 2 gramas a mais. 180 + 2 = 182 está errado.
  - **Incógnita variada (o caminho inverso):** com 420 gramas de farinha, são 420 ÷ 60 = 7 ovos.
  - **Segundo exemplo (razão):** numa sala, a razão entre meninos e meninas é 2 para 3, isto é, para cada 2 meninos há
    3 meninas. Com 12 meninas, são 12 ÷ 3 = 4 grupos, e 4 × 2 = 8 meninos.
- **Exploração (problema novo: numa papelaria, 6 cadernos iguais custam 54 reais):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-um` | "Quanto custa um caderno?" | 9 | 1 |
  | `ex-quinze` | "Quanto custam 15 desses cadernos?" | 135 | 2: 6 → 54, 12 → 108, 3 → 27 |
  | `ex-dez` | "Quanto custam 10 desses cadernos?" | 90 | 3 |
  | `ex-com-72` | "Quantos desses cadernos se compram com 72 reais?" | 8 | caminho inverso |

- **Variação:**
  - `v-oito-ovos` [padrao]: a receita usa 3 ovos para 180 gramas de farinha. Quantos gramas vão com 8 ovos? → 480.
  - `v-lapis` [nao_padrao]: 5 lápis iguais custam 7 reais. Quanto custam 15 desses lápis? → 21. O valor de um tem
    vírgula, e o fator 3 é o caminho curto.
  - `v-sino` [contraexemplo]: um sino bate 3 vezes em 6 segundos, contando da primeira batida até a última. No mesmo
    ritmo, em quantos segundos ele bate 7 vezes? → 18. São 2 intervalos de 3 segundos, e 7 batidas têm 6 intervalos.
  - `v-um-ovo` [caso_limite]: a receita usa 3 ovos para 180 gramas. Com 1 ovo só, quantos gramas vão? → 60.
  - `v-farinha-540` [inversao]: a receita usa 3 ovos para 180 gramas. Com 540 gramas de farinha, quantos ovos vão? → 9.
  - `v-regra` (múltipla escolha) [generalizacao]: "Se P ovos vão com F gramas de farinha, quantos gramas vão com N
    ovos?" → "F ÷ P × N". Alternativas: a correta, "F × P ÷ N", "F + N − P", "F ÷ P" e "P ÷ F × N".
- **Síntese:** quadro "ache o valor de 1 e multiplique" e "regra de três: os produtos cruzados são iguais".
  `sv-dez-bolos` (numérica) "Para 4 bolos vão 6 xícaras de açúcar. Quantas xícaras vão para 10 bolos?" → 15.
- **Saída:**
  - `s-garrafas`: 8 garrafas iguais de suco custam 36 reais. Quanto custam 6 dessas garrafas? → 27.
  - `s-impressora`: uma impressora imprime 45 páginas em 3 minutos, sempre no mesmo ritmo. Em quantos minutos ela
    imprime 120 páginas? → 8.
  - `s-razao`: numa turma, a razão entre meninos e meninas é 3 para 4. Se há 12 meninos, quantas meninas há? → 16.
- **Prática:**
  - `p-tinta` (base, numérica): para fazer uma cor de tinta, misturam-se azul, branco e amarelo em quantidades
    proporcionais a 7, 4 e 2. Num balde foram 12 litros de branco. Quantos litros de azul foram? → 21.
  - `p-clube` (variação, numérica): num clube, a razão entre meninos e meninas é 5 para 6, e a razão entre meninas e
    professores é 9 para 1. Se há 4 professores, quantas crianças há? → 66.
  - `p-vela` (extensão, numérica): uma vela de 30 centímetros queima sempre no mesmo ritmo. Depois de 20 minutos acesa,
    ela tinha 26 centímetros. Quanto tempo, em minutos, a vela leva para queimar inteira? → 150.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-aditivo` | conceito | soma a diferença em vez de multiplicar | "Numa proporção, as quantidades se multiplicam juntas: ache o valor de 1 e multiplique." |
  | `e-inverte-a-razao` | execução | troca os pares e divide pelo número errado | "Confira os pares: cada número anda com o da mesma grandeza. Monte a conta de novo." |
  | `e-para-na-unidade` | leitura | dá o valor de um só | "Esse é o valor de um só: termine a conta com a quantidade pedida." |
  | `e-proporcional-sem-ser` | conceito | usa proporção onde as coisas não crescem juntas | "Antes da conta, veja se as duas coisas crescem juntas, na mesma razão." |

- **Referências** (lidas pelo planejador; a primeira é da amostra de `razao-e-proporcao`):
  - `ref-opm-2024-q1` (OPM, Categoria do 6º ano, 2024, Q1) → `p-tinta`. Observação: "Só a estrutura: três valores
    diretamente proporcionais a três números dados; conhecido um deles, os outros saem pelo mesmo fator". Na questão,
    prêmios por medalha (a/65 = b/39 = c/23), num quadro com vários países. Na aula, uma tinta com 7, 4 e 2 e um só
    valor dado. Os números 7, 4 e 2 não são os da questão nem a forma reduzida deles.
  - `ref-obm-2007-n1-q9` (OBM, Nível 1, 2007, fase 1, Q9) → `p-clube`. Observação: "Só a estrutura: duas razões
    encadeadas por uma quantidade do meio se juntam numa razão só, pelo múltiplo comum". Na questão, homens, mulheres e
    crianças (2 para 3 e 8 para 1), e pede-se a razão entre adultos e crianças. Na aula, meninos, meninas e professores
    (5 para 6 e 9 para 1), e pede-se o número de crianças quando há 4 professores.
  - `ref-obm-2006-n1-q1` (OBM, Nível 1, 2006, fase 1, Q1) → `p-vela`. Observação: "Só a estrutura: uma quantidade
    diminui sempre no mesmo ritmo; o quanto ela diminuiu num tempo dado dá o tempo para outra quantidade". Na questão,
    bolinhas tiradas de um tanque, e pede-se o horário. Na aula, uma vela que queima, e pede-se o tempo total.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "3 ovos → 180 gramas; 5 ovos → ?", `q-ancora-2` "300 gramas", `q-inverso` "420 ÷ 60 = 7 ovos", `q-exemplo-2` "2 : 3; 12 meninas → 12 ÷ 3 × 2 = 8 meninos" |
  | "Três jeitos" | `q-um` "180 ÷ 3 = 60; 60 × 5 = 300", `q-tabela` "3 → 180; 6 → 360; 5 → 360 − 60 = 300", `q-regra` "180 × 5 = 900; 900 ÷ 3 = 300", `q-cuidado` "180 + 2 = 182: não" |
  | "Variações" | `q-var-sino` "3 batidas = 2 intervalos", `q-var-lapis` "5 → 7; 15 = 3 × 5 → 21" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `unidade(a, va) -> Fr`: varre os centésimos k de 1 a 100.000 com `a × k == va × 100` (`so_um`).
- `tabela(a, va, b) -> Fr`: soma `b` vezes a `unidade` (força bruta). O método é a regra de três,
  `Fr::de(va) * Fr::de(b) / Fr::de(a)`.
- `quantos_com(a, va, valor) -> i64`: varre n de 1 a 999 com `tabela(a, va, n) == valor` (`so_um`).
- `batidas(n, segundos, novas) -> Fr`: põe as batidas nos instantes 0, i, 2i... com i = segundos ÷ (n − 1) e devolve o
  instante da última das `novas`.
- `queima(total, minutos, resto) -> i64`: tira, minuto a minuto, a taxa (total − resto) ÷ minutos até zerar.
- As regras dos erros: `e-aditivo` = va + (b − a); `e-inverte-a-razao` = a conta com os pares trocados (va × a ÷ b, ou
  a × va ÷ valor no caminho inverso, ou dado × 3 ÷ 4 na razão); `e-para-na-unidade` = `unidade(a, va)`;
  `e-proporcional-sem-ser` = segundos ÷ n × novas.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-180-por-3 / r-180-vezes-2 / r-180-vezes-5 | num | — | 60 / 360 / 900 | `Conta`; aparecem nas falas | — |
| ex-um | num | 6 por 54 | 9 | `unidade(6, 54)`; método 54 ÷ 6 | — |
| ex-quinze | num | 6 por 54; 15 | 135 | `tabela(6, 54, 15)`; método 54 × 15 ÷ 6 | 63 = 54 + 9 (e-aditivo); 9 = `unidade` (e-para-na-unidade) |
| ex-dez | num | 6 por 54; 10 | 90 | `tabela(6, 54, 10)`; método 54 × 10 ÷ 6 | 58 = 54 + 4 (e-aditivo); 32,4 = 54 × 6 ÷ 10 (e-inverte-a-razao) |
| ex-com-72 | num | 6 por 54; 72 reais | 8 | `quantos_com(6, 54, 72)`; método 72 ÷ 9 | 4,5 = 6 × 54 ÷ 72 (e-inverte-a-razao) |
| v-oito-ovos | num | 3 por 180; 8 | 480 | `tabela(3, 180, 8)` | 185 (e-aditivo); 60 (e-para-na-unidade) |
| v-lapis | num | 5 por 7; 15 | 21 | `tabela(5, 7, 15)`; método 7 × 3 | 17 = 7 + 10 (e-aditivo) |
| v-sino | num | 3 batidas, 6 s; 7 | 18 | `batidas(3, 6, 7)`; método 6 ÷ 2 × 6 | 14 = 6 ÷ 3 × 7 (e-proporcional-sem-ser) |
| v-um-ovo | num | 3 por 180; 1 | 60 | `tabela(3, 180, 1)` | — |
| v-farinha-540 | num | 3 por 180; 540 gramas | 9 | `quantos_com(3, 180, 540)`; método 540 ÷ 60 | — |
| v-regra | ME | P, F, N | "F ÷ P × N" | closures `fn(p, f, n) -> Fr` contra `tabela(p, f, n)` para p de 1 a 12, f múltiplo de p até 240 e n de 1 a 20; só a correta acerta todas (`confere_formulas`) | "F × P ÷ N" (e-inverte-a-razao); "F + N − P" (e-aditivo); "F ÷ P" (e-para-na-unidade); "P ÷ F × N" (sem erro) |
| sv-dez-bolos | num | 4 por 6; 10 | 15 | `tabela(4, 6, 10)` | 12 = 6 + 6 (e-aditivo) |
| s-garrafas | num | 8 por 36; 6 | 27 | `tabela(8, 36, 6)` | 34 = 36 − 2 (e-aditivo); 4,5 (e-para-na-unidade) |
| s-impressora | num | 45 páginas em 3 min; 120 | 8 | os m de 1 a 999 com 45 × m == 120 × 3 (`so_um`); método 120 ÷ 15 | 15 = páginas por minuto (e-para-na-unidade) |
| s-razao | num | 3 para 4; 12 meninos | 16 | as meninas g de 0 a 199 com 12 × 4 == g × 3 (`so_um`) | 9 = 12 ÷ 4 × 3 (e-inverte-a-razao) |
| p-tinta | num | 7, 4, 2; branco 12 | 21 | os litros a de 0 a 499 com a × 4 == 12 × 7 (`so_um`); método 12 ÷ 4 × 7 | — |
| p-clube | num | 5 para 6; 9 para 1; 4 professores | 66 | as triplas (meninos, meninas) de 0 a 199 com 6 × meninos == 5 × meninas e meninas == 9 × 4 (`so_um`); método `mmc(6, 9)` = 18: 15, 18 e 2, vezes 2 | — |
| p-vela | num | 30 cm; 26 depois de 20 min | 150 | `queima(30, 20, 26)`; método 30 ÷ (4 ÷ 20) | — |

São 4 erros previstos e **17** valores conferidos
(`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 17)`). Contas da exposição conferidas, montadas com
`format!` a partir de `unidade`, `tabela` e dos dados: "180 ÷ 3 = 60", "60 × 5 = 300", "180 × 2 = 360",
"360 − 60 = 300", "180 × 5 = 900", "900 ÷ 3 = 300", "180 + 2 = 182", "420 ÷ 60 = 7" (= `quantos_com(3, 180, 420)`),
"12 ÷ 3 = 4" e "4 × 2 = 8".

`questoes_reais` confere as questões, sem citar nada disso na aula:
- OPM 2024 Q1: com a/65 = b/39, se a = 130, então b = 78 pela mesma `unidade` (o dobro, como nos esportes de 2 a 6
  atletas);
- OBM 2007 Q9: as razões 2 para 3 e 8 para 1 dão 40 adultos para 3 crianças (varredura com `mmc(3, 8)`);
- OBM 2006 Q1: de 4000 para 3520 em 6 horas são 80 bolinhas por hora, e tirar mais 2000 leva 25 horas: às 10 h, mais
  25 h, dá 11 h do dia seguinte.

### Aula 2 — `escala-e-velocidade`: "Escala e velocidade: razões com unidades"
- **topico:** "Razão e proporção: velocidade (distância, tempo e velocidade média) e escala de mapas".
- **plano:**
  - Central: velocidade é a razão entre distância e tempo. Ela diz quanto se anda em cada hora ou em cada minuto. A
    distância é velocidade × tempo, e o tempo é distância ÷ velocidade. Uma hora tem 60 minutos, então 60 quilômetros
    por hora é 1 quilômetro por minuto. Velocidade média é a distância toda ÷ o tempo todo. Na escala 1 para N, cada
    centímetro do mapa vale N centímetros de verdade.
  - Difícil: ler 2 h 20 min como 2,2 horas; multiplicar quando é para dividir (o tempo); fazer a média das velocidades;
    trocar de unidade com o fator errado na escala.
  - Chave: contar em pedaços de 10 minutos; passar tudo para minutos; somar distâncias e tempos antes de dividir.
  - Pré-requisito: a aula `razao-e-regra-de-tres` e a aula `medidas-tempo-e-dinheiro` (bloco 6).
- **Revisão:** `r-60-por-3` → 20; `r-60-vezes-2` → 120; `r-60-por-6` → 10. Fala final: "Essas contas aparecem numa
  viagem de ônibus."
- **Âncora:** um ônibus anda sempre a 60 quilômetros por hora. Quantos quilômetros ele anda em 2 horas e 20 minutos?
- **Exposição:**
  - (1) **Por minuto:** 60 quilômetros em 60 minutos são 60 ÷ 60 = 1 quilômetro por minuto. 2 horas e 20 minutos são
    2 × 60 + 20 = 140 minutos, então são 140 quilômetros.
  - (2) **Horas e pedaço:** em 2 horas, 60 × 2 = 120. 20 minutos são um terço de hora: 60 ÷ 3 = 20. Somando,
    120 + 20 = 140.
  - (3) **Pedaços de 10 minutos:** a cada 10 minutos, 60 ÷ 6 = 10 quilômetros. 2 horas e 20 minutos são 14 pedaços:
    14 × 10 = 140.
  - **Cuidado:** 2 horas e 20 minutos não são 2,2 horas. 60 × 2,2 = 132 está errado, porque uma hora tem 60 minutos, e
    não 100.
  - **Incógnita variada (o tempo):** para andar 150 quilômetros, são 150 ÷ 60 = 2,5 horas, isto é, 2 horas e 30
    minutos.
  - **Segundo exemplo (escala):** num mapa de escala 1 para 500.000, 1 centímetro do mapa vale 500.000 centímetros,
    que são 5 quilômetros. Duas cidades a 7 centímetros no mapa estão a 7 × 5 = 35 quilômetros.
- **Exploração (problema novo: uma ciclista pedala sempre a 18 quilômetros por hora):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-metros-por-minuto` | "Quantos metros ela anda em 1 minuto?" | 300 | 1 |
  | `ex-uma-hora-e-quarenta` | "Quantos quilômetros ela anda em 1 hora e 40 minutos?" | 30 | 2: 18 + 12 |
  | `ex-cinquenta-minutos` | "Quantos quilômetros ela anda em 50 minutos?" | 15 | 3: 3 por 10 minutos, vezes 5 |
  | `ex-tempo` | "Em quantos minutos ela anda 27 quilômetros?" | 90 | o tempo |

- **Variação:**
  - `v-padrao` [padrao]: a 60 quilômetros por hora, quantos quilômetros o ônibus anda em 3 horas e 40 minutos? → 220.
  - `v-tartaruga` [nao_padrao]: uma tartaruga anda sempre 6 metros por minuto. Quantos metros ela anda em 1 hora e meia?
    → 540.
  - `v-media` [contraexemplo]: um carro foi de uma cidade a outra, a 120 quilômetros, a 60 quilômetros por hora, e
    voltou pelo mesmo caminho a 40 quilômetros por hora. Qual foi a velocidade média na viagem toda, em quilômetros por
    hora? → 48. Não é 50: a volta demora mais.
  - `v-meio-minuto` [caso_limite]: a 60 quilômetros por hora, quantos quilômetros um ônibus anda em meio minuto? → 0,5.
  - `v-velocidade` [inversao]: uma viagem de 225 quilômetros durou 2 horas e 30 minutos. Qual foi a velocidade média,
    em quilômetros por hora? → 90.
  - `v-regra` (múltipla escolha) [generalizacao]: "Quem anda sempre V quilômetros por hora durante M minutos anda
    quantos quilômetros?" → "V × M ÷ 60". Alternativas: a correta, "V × M ÷ 100", "V × M", "V ÷ M × 60" e "M ÷ 60".
- **Síntese:** quadro "distância = velocidade × tempo; tempo = distância ÷ velocidade" e "1 hora = 60 minutos; escala 1
  para N: vezes N". `sv-uma-hora-e-vinte` (numérica) "A 45 quilômetros por hora, quantos quilômetros se andam em 1 hora
  e 20 minutos?" → 60.
- **Saída:**
  - `s-distancia`: a 72 quilômetros por hora, quantos quilômetros se andam em 25 minutos? → 30.
  - `s-tempo`: um carro anda sempre a 80 quilômetros por hora. Em quantos minutos ele anda 100 quilômetros? → 75.
  - `s-escala`: num mapa de escala 1 para 50.000, duas praças estão a 6 centímetros uma da outra. Quantos quilômetros as
    separam de verdade? → 3.
- **Prática:**
  - `p-trem` (base, numérica): um trem-bala anda a 300 quilômetros por hora. Em quantos minutos ele percorre 45
    quilômetros? → 9.
  - `p-ritmo` (variação, numérica): a Bia corre 1 quilômetro a cada 5 minutos, sempre no mesmo ritmo. Qual é a
    velocidade dela, em quilômetros por hora? → 12.
  - `p-volta` (extensão, numérica): o Caio foi de carro até a praia em 30 minutos, a 80 quilômetros por hora. Na volta,
    pelo mesmo caminho, levou 40 minutos. Qual foi a velocidade na volta, em quilômetros por hora? → 60.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-minuto-como-decimal` | execução | lê 2 h 20 min como 2,2 horas, ou 1,5 hora como 1 h 50 min | "Uma hora tem 60 minutos, não 100: conte os minutos como parte de 60." |
  | `e-media-das-velocidades` | conceito | faz a média das velocidades | "Velocidade média é a distância toda dividida pelo tempo todo." |
  | `e-multiplica-no-tempo` | conceito | multiplica a distância pela velocidade para achar o tempo | "Para achar o tempo, divida a distância pela velocidade." |
  | `e-unidade-errada` | execução | passa de centímetros a quilômetros dividindo por 1.000 | "Um quilômetro tem 100.000 centímetros: divida por 100.000." |

- **Referências** (lidas pelo planejador; as duas primeiras são da amostra de `razao-e-proporcao`):
  - `ref-opm-2020-q1` (OPM, Categoria do 6º ano, 2020, Q1) → `p-trem`. Observação: "Só a estrutura: uma velocidade em
    quilômetros por hora e um tempo em minutos; a hora vira 60 minutos". Na questão, um avião na pista (240 por hora,
    13 minutos), e pede-se o comprimento da pista. Na aula, um trem, e pede-se o tempo para uma distância dada.
  - `ref-opm-2021-q3` (OPM, Categoria do 6º ano, 2021, Q3) → `p-ritmo`. Observação: "Só a estrutura: um ritmo dado em
    minutos por quilômetro vira velocidade". Na questão, dois irmãos numa corrida de 10 quilômetros (1 quilômetro a cada
    6 minutos), com tempo total e metros por minuto. Na aula, uma corredora (1 a cada 5), e pede-se quilômetros por
    hora.
  - `ref-obm-2007-n1-q18` (OBM, Nível 1, 2007, fase 1, Q18) → `p-volta`. Observação: "Só a estrutura: a mesma
    distância feita em dois tempos; a distância sai de uma velocidade e de um tempo, e a outra velocidade sai da
    distância e do outro tempo". Na questão, uma motorista que previa 12 minutos e levou 15. Na aula, ida e volta de
    carro, com 30 e 40 minutos.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "60 km/h durante 2 h 20 min", `q-ancora-2` "140 km", `q-inverso` "150 ÷ 60 = 2,5 h = 2 h 30 min", `q-exemplo-2` "1 : 500.000 → 1 cm = 5 km; 7 × 5 = 35 km" |
  | "Três jeitos" | `q-minuto` "1 km por minuto; 140 min → 140 km", `q-partes` "60 × 2 = 120; 60 ÷ 3 = 20; 120 + 20 = 140", `q-pedacos` "10 min → 10 km; 14 × 10 = 140", `q-cuidado` "2 h 20 min ≠ 2,2 h" |
  | "Variações" | `q-var-media` "240 km em 2 h + 3 h: 240 ÷ 5 = 48", `q-var-meio` "meio minuto: 0,5 km" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `km_andados(km_por_hora, minutos) -> Fr`: soma, minuto a minuto, `Fr::novo(v, 60)` (força bruta). O método é
  `Fr::de(v) * Fr::novo(minutos, 60)`.
- `minutos_para(v, km) -> i64`: varre m de 1 a 1999 com `km_andados(v, m) == km` (`so_um`).
- `decimal_como_minutos(horas: Fr) -> i64`: a regra do erro, que lê a parte depois da vírgula como minutos (1,5 → 1 h
  50 min = 110).
- `escala(cm, n) -> Fr`: varre os quilômetros em centésimos com `k × 100.000 == cm × n × 100`.
- As regras dos erros: `e-minuto-como-decimal` = v × (horas + minutos ÷ 100), ou `decimal_como_minutos(km ÷ v)`;
  `e-media-das-velocidades` = (v1 + v2) ÷ 2; `e-multiplica-no-tempo` = km × v; `e-unidade-errada` = cm × n ÷ 1000.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-60-por-3 / r-60-vezes-2 / r-60-por-6 | num | — | 20 / 120 / 10 | `Conta`; aparecem nas falas | — |
| ex-metros-por-minuto | num | 18 por hora | 300 | `km_andados(18, 1)` × 1000; método 18.000 ÷ 60 | — |
| ex-uma-hora-e-quarenta | num | 18; 100 min | 30 | `km_andados(18, 100)`; método 18 + 18 ÷ 3 × 2 | 25,2 = 18 × 1,4 (e-minuto-como-decimal) |
| ex-cinquenta-minutos | num | 18; 50 min | 15 | `km_andados(18, 50)`; método 3 × 5 | 9 = 18 × 0,5 (e-minuto-como-decimal) |
| ex-tempo | num | 18; 27 km | 90 | `minutos_para(18, 27)`; método 27 ÷ 18 = 1,5 h | 110 = `decimal_como_minutos(1,5)` (e-minuto-como-decimal); 486 = 27 × 18 (e-multiplica-no-tempo) |
| v-padrao | num | 60; 220 min | 220 | `km_andados(60, 220)` | 204 = 60 × 3,4 (e-minuto-como-decimal) |
| v-tartaruga | num | 6 por minuto; 90 min | 540 | 6 somado 90 vezes; método 6 × 90 | — |
| v-media | num | 120 km; 60 e 40 | 48 | (120 + 120) ÷ (`minutos_para(60, 120)` + `minutos_para(40, 120)`) × 60; método 240 ÷ 5 | 50 = (60 + 40) ÷ 2 (e-media-das-velocidades) |
| v-meio-minuto | num | 60; 30 s | 0,5 | `km_andados(60, 1)` ÷ 2 | — |
| v-velocidade | num | 225 km; 150 min | 90 | as v de 1 a 499 com `km_andados(v, 150) == 225` (`so_um`); método 225 ÷ 2,5 | — |
| v-regra | ME | V, M | "V × M ÷ 60" | closures `fn(v, m) -> Fr` contra `km_andados(v, m)` para v de 1 a 120 e m de 1 a 180; só a correta acerta todas (`confere_formulas`) | "V × M ÷ 100" (e-minuto-como-decimal); "V × M", "V ÷ M × 60", "M ÷ 60" (sem erro) |
| sv-uma-hora-e-vinte | num | 45; 80 min | 60 | `km_andados(45, 80)` | 54 = 45 × 1,2 (e-minuto-como-decimal) |
| s-distancia | num | 72; 25 min | 30 | `km_andados(72, 25)` | 18 = 72 × 0,25 (e-minuto-como-decimal) |
| s-tempo | num | 80; 100 km | 75 | `minutos_para(80, 100)` | 85 = `decimal_como_minutos(1,25)` (e-minuto-como-decimal) |
| s-escala | num | 1 para 50.000; 6 cm | 3 | `escala(6, 50000)`; método 6 × 0,5 | 300 = 6 × 50.000 ÷ 1000 (e-unidade-errada) |
| p-trem | num | 300; 45 km | 9 | `minutos_para(300, 45)`; método 45 ÷ 5 | — |
| p-ritmo | num | 1 km em 5 min | 12 | as v de 1 a 99 com `km_andados(v, 5) == 1` (`so_um`); método 60 ÷ 5 | — |
| p-volta | num | 30 min a 80; volta 40 min | 60 | `km_andados(80, 30)` = 40, e as v com `km_andados(v, 40) == 40` (`so_um`); método 40 ÷ (40 ÷ 60) | — |

São 4 erros previstos e **11** valores conferidos
(`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 11)`). Contas da exposição conferidas: "60 ÷ 60 = 1",
"2 × 60 + 20 = 140", "60 × 2 = 120", "60 ÷ 3 = 20", "120 + 20 = 140" (= `km_andados(60, 140)`), "60 ÷ 6 = 10",
"14 × 10 = 140", "60 × 2,2 = 132" (com `Fr::decimal`), "150 ÷ 60 = 2,5" (= `minutos_para(60, 150)` ÷ 60), o
`com_milhar(500000)` e "7 × 5 = 35" (= `escala(7, 500000)`).

`questoes_reais` confere, sem citar nada disso na aula:
- OPM 2020 Q1: `km_andados(240, 13)` dá 52;
- OPM 2021 Q3: 1 quilômetro a cada 6 minutos dá 10 quilômetros em 60 minutos, e `km_andados(10, 6) == 1`;
- OBM 2007 Q18: `km_andados(80, 15)` dá 20, e a única v com `km_andados(v, 12) == 20` é 100.

### Aula 3 — `tabelas-e-media`: "Tabelas e média: dividir igualmente"
- **topico:** "Tabelas, gráficos e média: ler dados, calcular a média e igualar quantidades".
- **plano:**
  - Central: a média é a soma dividida pela quantidade. É o valor que cada um teria se tudo fosse juntado e dividido
    igualmente. Por isso a soma é média × quantidade. Numa tabela, primeiro se acha a linha e a coluna, depois se faz a
    conta.
  - Difícil: esquecer o zero na quantidade (50 ÷ 4); dar a soma em vez da média; fazer a média das médias de grupos de
    tamanhos diferentes; na meta, dar a soma inteira sem tirar o que já se tem.
  - Chave: igualar (tirar dos maiores e dar aos menores); chutar um valor e corrigir pelo que sobra ou falta; a soma é
    média × quantidade.
  - Pré-requisito: a aula `numeros-decimais` (bloco 13) e somar e dividir (bloco 1).
- **Revisão:** `r-12-mais-15` → 27; `r-9-mais-14` → 23; `r-15-menos-12` → 3. Fala final: "Essas contas aparecem num jogo
  de cinco rodadas."
- **Âncora:** num jogo de cinco rodadas, a Lia fez 12, 0, 15, 9 e 14 pontos. Qual foi a média de pontos por rodada?
- **Exposição:**
  - (1) **Soma ÷ quantidade:** 12 + 15 = 27 e 9 + 14 = 23; 27 + 23 = 50; o zero também é uma rodada: 50 ÷ 5 = 10.
  - (2) **Igualar:** acima de 10 sobram 2 + 5 + 4 = 11; abaixo, faltam 10 + 1 = 11. O que sobra cobre o que falta, e
    todos ficam com 10.
  - (3) **Chutar e corrigir:** chutando 12, sobram 3 + 2 = 5 e faltam 12 + 3 = 15. No total faltam 10, e
    10 ÷ 5 = 2; 12 − 2 = 10.
  - **Cuidado:** a rodada com zero conta. 50 ÷ 4 = 12,5 está errado.
  - **Incógnita variada (a meta):** para a média de 6 rodadas ser 11, a soma tem de ser 11 × 6 = 66, e a 6ª rodada
    precisa de 66 − 50 = 16.
  - **Segundo exemplo (grupos de tamanhos diferentes):** uma turma de 10 alunos teve média 7 e outra, de 30, média 9.
    Os pontos somam 10 × 7 = 70 e 30 × 9 = 270, e a média de todos é 340 ÷ 40 = 8,5, e não 8.
- **Exploração (problema novo: numa semana, uma família gastou na rega do jardim 30 litros na segunda, 45 na terça, 0
  na quarta, que choveu, 35 na quinta e 40 na sexta):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-media` | "Qual foi a média de litros por dia nesses cinco dias?" | 30 | 1 |
  | `ex-acima` | "Quantos litros a terça passou da média desses cinco dias?" | 15 | 2: igualar |
  | `ex-chute` | "Se fossem 35 litros em cada um dos cinco dias, quantos litros a mais que de verdade teriam sido gastos?" | 25 | 3: chute |
  | `ex-meta` | "Quantos litros a família pode gastar no sábado para a média dos seis dias ser 32?" | 42 | a meta |

- **Variação:**
  - `v-padrao` [padrao]: nas cinco rodadas, o Caio fez 8, 11, 5, 12 e 9 pontos. Qual foi a média por rodada? → 9.
  - `v-decimal` [nao_padrao]: em quatro rodadas, o Caio fez 7, 8, 8 e 10 pontos. Qual foi a média por rodada? → 8,25.
  - `v-grupos` [contraexemplo]: na turma A, os 10 alunos tiveram média 6 numa prova; na turma B, os 20 alunos tiveram
    média 9. Qual foi a média dos 30 alunos juntos? → 8.
  - `v-menor-nota` [caso_limite]: nas 4 provas do bimestre, com notas inteiras de 0 a 10, a Bia teve média 9. Qual é a
    menor nota que ela pode ter tirado? → 6.
  - `v-quinto` [inversao]: a média de cinco números é 12. Quatro deles são 10, 15, 8 e 14. Qual é o quinto? → 13.
  - `v-regra` (múltipla escolha) [generalizacao]: "Se N números têm média M, quanto é a soma deles?" → "N × M".
    Alternativas: a correta, "N + M", "M ÷ N", "M" e "N × M ÷ 2".
- **Síntese:** quadro "média = soma ÷ quantidade (o zero conta)" e "soma = média × quantidade". `sv-quatro-amigos`
  (numérica) "Quatro amigos fizeram 4, 0, 8 e 12 pontos. Qual foi a média de pontos?" → 6.
- **Saída:**
  - `s-gols`: em 5 jogos, um time fez 3, 1, 0, 4 e 2 gols. Qual foi a média de gols por jogo? → 2.
  - `s-meta`: nos 3 primeiros jogos, um time fez média de 7 pontos por jogo. Quantos pontos ele precisa fazer no 4º
    jogo para a média dos 4 jogos ser 8? → 11.
  - `s-grupos`: numa sala, os 6 meninos têm média de altura de 150 centímetros, e as 4 meninas, de 140. Qual é a média
    de altura da sala, em centímetros? → 146.
- **Prática:**
  - `p-cantinas` (base, numérica): na cantina Norte, o suco custa 6 reais e o lanche, 9. Na cantina Sul, o suco custa 5
    reais e o lanche, 11. O Davi comprou um suco e dois lanches, cada coisa na cantina onde ela é mais barata. Quanto ele
    gastou, em reais? → 23.
  - `p-figurinhas` (variação, numérica): quatro amigos juntaram as figurinhas e as repartiram igualmente, e cada um
    ficou com 10. Antes, três deles tinham 6, 13 e 7. Quantas figurinhas tinha o quarto? → 14.
  - `p-campeonato` (extensão, numérica): num campeonato, a vitória vale 3 pontos, o empate 1 e a derrota 0. Um time
    somou 22 pontos em 16 jogos e ainda tem 4 jogos. Para terminar os 20 jogos com média de pelo menos 1,5 ponto por
    jogo, de quantas vitórias, no mínimo, ele precisa? → 2.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-esquece-o-zero` | execução | não conta o zero na quantidade que divide | "O zero também é um resultado: conte-o na quantidade que divide a soma." |
  | `e-soma-sem-dividir` | execução | dá a soma em vez da média | "Essa é a soma; a média é a soma dividida pela quantidade." |
  | `e-media-das-medias` | conceito | faz a média das médias de grupos de tamanhos diferentes | "Grupos de tamanhos diferentes pesam diferente: some tudo e divida pelo total." |
  | `e-meta-sem-tirar` | conceito | dá a soma que a média pede, sem tirar o que já se tem | "Essa é a soma que a média pede: tire dela o que já se tem." |

- **Referências** (lidas pelo planejador; as três são da amostra de `tabelas-graficos-e-media`):
  - `ref-obmep-2023-n1-q2` (OBMEP, Nível 1, 2023, fase 1, Q2) → `p-cantinas`. Observação: "Só a estrutura: uma tabela de
    preços de produtos em lojas diferentes; acha-se o preço na linha e na coluna certas antes de somar". Na questão, duas
    pessoas compram calça e camisa em três lojas, e pede-se a diferença dos gastos. Na aula, duas cantinas, e uma pessoa
    escolhe a mais barata para cada item.
  - `ref-canguru-2025-e-q10` (Canguru de Matemática Brasil, Nível E, 2025, Q10) → `p-figurinhas`. Observação: "Só a
    estrutura: quantidades diferentes juntadas e repartidas igualmente; cada um fica com a média, o total dividido
    pelo número de pessoas". Na questão, biscoitos em três pratos e uma bandeja que sobra, e pede-se quanto um ganha. Na
    aula, quatro amigos, e pede-se o que um deles tinha antes (o caminho inverso).
  - `ref-opm-2022-q1` (OPM, Categoria do 6º ano, 2022, Q1) → `p-campeonato`. Observação: "Só a estrutura: média de
    pontos por jogo (pontos ÷ jogos) com jogos que ainda faltam; quantos pontos os jogos que faltam podem somar". Na
    questão, times de um campeonato, com a média de três temporadas e a maior e a menor média possíveis. Na aula, o
    menor número de vitórias para chegar a uma média.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "pontos: 12, 0, 15, 9, 14", `q-ancora-2` "média 10", `q-inverso` "média 11 em 6: 66 − 50 = 16", `q-exemplo-2` "10 com 7 e 30 com 9: 340 ÷ 40 = 8,5" |
  | "Três jeitos" | `q-soma` "27 + 23 = 50; 50 ÷ 5 = 10", `q-igualar` "sobram 2 + 5 + 4 = 11; faltam 10 + 1 = 11", `q-chute` "chute 12: faltam 10; 10 ÷ 5 = 2; 12 − 2 = 10", `q-cuidado` "o zero conta: 50 ÷ 4 não" |
  | "Variações" | `q-var-grupos` "média de grupos ≠ média das médias", `q-var-limite` "média 9 em 4 provas: a menor é 36 − 30 = 6" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `reparte_igual(valores: &[i64]) -> Fr`: a força bruta da média. Com n valores, multiplica cada um por n, passa uma unidade
  do maior para o menor até todos ficarem iguais e devolve o valor comum ÷ n. O método é `Fr::novo(soma, n)`.
- `chute(valores, c) -> Fr`: o método 3, c + (soma dos desvios) ÷ n.
- `meta(valores, nova_media, n) -> i64`: varre x de 0 a 999 com `reparte_igual(valores + [x]) == nova_media` (`so_um`).
- `v-menor-nota` varre `tuplas(&[11; 4])` com soma 36 e devolve o menor mínimo. `p-campeonato` varre os 3⁴ resultados
  (vitória, empate, derrota) dos 4 jogos.
- As regras dos erros: `e-esquece-o-zero` = soma ÷ (quantidade sem os zeros); `e-soma-sem-dividir` = soma;
  `e-media-das-medias` = média simples das médias; `e-meta-sem-tirar` = nova média × quantidade.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-12-mais-15 / r-9-mais-14 / r-15-menos-12 | num | — | 27 / 23 / 3 | `Conta`; aparecem nas falas | — |
| ex-media | num | 30, 45, 0, 35, 40 | 30 | `reparte_igual`; método 150 ÷ 5 | 37,5 = 150 ÷ 4 (e-esquece-o-zero); 150 (e-soma-sem-dividir) |
| ex-acima | num | idem | 15 | 45 − `reparte_igual`; método o que a terça passa a dar ao igualar | — |
| ex-chute | num | idem; 35 | 25 | 35 × 5 − 150, contando dia a dia; método (35 − `chute(.., 35)`) × 5 | — |
| ex-meta | num | idem; 32 em 6 dias | 42 | `meta(&[30, 45, 0, 35, 40], 32, 6)`; método 32 × 6 − 150 | 192 = 32 × 6 (e-meta-sem-tirar) |
| v-padrao | num | 8, 11, 5, 12, 9 | 9 | `reparte_igual` | 45 (e-soma-sem-dividir) |
| v-decimal | num | 7, 8, 8, 10 | 8,25 | `reparte_igual`; método 33 ÷ 4 | 33 (e-soma-sem-dividir) |
| v-grupos | num | 10 com 6; 20 com 9 | 8 | `reparte_igual` sobre a lista de 10 seis e 20 noves; método 240 ÷ 30 | 7,5 = (6 + 9) ÷ 2 (e-media-das-medias) |
| v-menor-nota | num | 4 provas, 0 a 10, média 9 | 6 | a varredura de `tuplas`; método 36 − 3 × 10 | — |
| v-quinto | num | média 12; 10, 15, 8, 14 | 13 | `meta(&[10, 15, 8, 14], 12, 5)` | 60 = 12 × 5 (e-meta-sem-tirar) |
| v-regra | ME | N, M | "N × M" | closures `fn(n, m) -> i64` contra a soma de listas de n números com `reparte_igual == m` (as listas com tudo igual a m e as de `tuplas` pequenas), para n de 2 a 6 e m de 1 a 10; só a correta acerta todas (`confere_formulas`) | as quatro erradas sem erro |
| sv-quatro-amigos | num | 4, 0, 8, 12 | 6 | `reparte_igual` | 8 = 24 ÷ 3 (e-esquece-o-zero) |
| s-gols | num | 3, 1, 0, 4, 2 | 2 | `reparte_igual` | 2,5 (e-esquece-o-zero); 10 (e-soma-sem-dividir) |
| s-meta | num | média 7 em 3; 8 em 4 | 11 | `meta(&[7, 7, 7], 8, 4)`, conferido para outras três notas com média 7 (o resultado não muda); método 32 − 21 | 32 (e-meta-sem-tirar) |
| s-grupos | num | 6 com 150; 4 com 140 | 146 | `reparte_igual` sobre a lista de alturas | 145 (e-media-das-medias) |
| p-cantinas | num | Norte 6 e 9; Sul 5 e 11 | 23 | o menor total entre as 2³ escolhas de cantina para cada item; método 5 + 2 × 9 | — |
| p-figurinhas | num | 10 cada; 6, 13, 7 | 14 | os x de 0 a 999 com `reparte_igual(&[6, 13, 7, x]) == 10` (`so_um`); método 40 − 26 | — |
| p-campeonato | num | 22 em 16; faltam 4; 1,5 | 2 | o menor número de vitórias entre os 3⁴ resultados com (22 + pontos) ÷ 20 ≥ 1,5; método 30 − 22 = 8 pontos, e 2 vitórias com 2 empates | — |

São 4 erros previstos e **12** valores conferidos
(`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 12)`). Contas da exposição conferidas: "12 + 15 = 27",
"9 + 14 = 23", "27 + 23 = 50", "50 ÷ 5 = 10" (= `reparte_igual`), "2 + 5 + 4 = 11", "10 + 1 = 11", "3 + 2 = 5",
"12 + 3 = 15", "10 ÷ 5 = 2", "12 − 2 = 10" (= `chute(.., 12)`), "50 ÷ 4 = 12,5", "11 × 6 = 66", "66 − 50 = 16",
"10 × 7 = 70", "30 × 9 = 270" e "340 ÷ 40 = 8,5".

`questoes_reais` confere, sem citar nada disso na aula:
- OBMEP 2023 Q2: José gasta 80 + 65 = 145, Luís 90 + 60 = 150, e a diferença é 5;
- Canguru 2025 Q10: os pratos 3, 4 e 5 com os 15 que sobraram dão `reparte_igual` = 9 para cada um, e a Ana ganha 6;
- OPM 2022 Q1: o Tigre tem 31 + 24 + 36 = 91 pontos em 82 jogos, e a média fica entre 1,1 e 1,11 (`Ord` de `Fr`).

### Aula 4 — `soma-e-razao`: "Soma e razão: contar partes iguais"
- **topico:** "Problemas-tipo: soma e razão, diferença e razão".
- **plano:**
  - Central: quando uma quantidade é N vezes a outra, desenha-se a menor como 1 parte e a maior como N partes iguais. A
    soma vale N + 1 partes, e a diferença vale N − 1 partes. Divide-se e acha-se uma parte. Com a razão "a para b", são
    a + b partes.
  - Difícil: dividir a soma por N, esquecendo a parte da menor (48 ÷ 3 = 16); usar as partes da soma na diferença, ou o
    contrário; responder a outra quantidade.
  - Chave: o desenho de barras (*xiànduàn tú*, metodologia 2.3), contar as partes antes de dividir e conferir somando.
  - Pré-requisito: a aula `soma-e-diferenca` (bloco 3) e a aula `razao-e-regra-de-tres`.
- **Revisão:** `r-10-vezes-4` → 40; `r-35-por-5` → 7; `r-7-vezes-3` → 21. Fala final: "Essas contas aparecem numa corda
  e num aquário."
- **Âncora:** uma corda de 48 metros foi cortada em dois pedaços, e o maior tem o triplo do tamanho do menor. Quanto
  mede cada pedaço?
- **Exposição:**
  - (1) **Barras:** o menor é 1 parte e o maior, 3 partes: 1 + 3 = 4 partes. 48 ÷ 4 = 12, e o maior tem 12 × 3 = 36.
  - (2) **Tentativas organizadas:** com o menor de 10, o maior tem 30, e 10 + 30 = 40: faltam 8. Com o menor de 12, o
    maior tem 36, e 12 + 36 = 48.
  - (3) **Proporção:** se o menor tivesse 1, o total seria 1 + 3 = 4. Como 48 é 12 vezes 4, os pedaços são 12 × 1 = 12
    e 12 × 3 = 36.
  - **Cuidado:** 48 ÷ 3 = 16 está errado. O 3 diz quantas partes tem o maior, e o total tem 4.
  - **Incógnita variada (diferença e razão):** se o maior passasse o menor em 24 metros, sendo o triplo, a diferença
    seria 3 − 1 = 2 partes: 24 ÷ 2 = 12.
  - **Segundo exemplo (razão "a para b"):** num aquário com 35 peixes, a razão entre vermelhos e amarelos é 2 para 3.
    São 2 + 3 = 5 partes; 35 ÷ 5 = 7; vermelhos 7 × 2 = 14 e amarelos 7 × 3 = 21.
- **Exploração (problema novo: numa escola, 60 alunos fazem teatro ou música, e ninguém faz os dois; os de música são o
  quádruplo dos de teatro):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-partes` | "Desenhando os de teatro como 1 parte, em quantas partes iguais fica o total?" | 5 | 1 |
  | `ex-teatro` | "Quantos alunos fazem teatro?" | 12 | 2 e 3 |
  | `ex-musica` | "Quantos alunos fazem música?" | 48 | — |
  | `ex-diferenca` | "Noutra escola, os de música passam os de teatro em 45 alunos e são o quádruplo deles. Quantos fazem teatro?" | 15 | diferença e razão |

- **Variação:**
  - `v-padrao` [padrao]: uma corda de 60 metros foi cortada em dois pedaços, e o maior tem o dobro do menor. Quanto mede
    o menor? → 20.
  - `v-tres-irmaos` [nao_padrao]: três irmãos têm juntos 72 figurinhas. O do meio tem o dobro do caçula, e o mais velho,
    o triplo do caçula. Quantas figurinhas tem o caçula? → 12.
  - `v-50-balas` (múltipla escolha) [impossibilidade]: duas crianças vão repartir 50 balas, sem partir nenhuma, e uma
    deve ficar com o triplo da outra. Com quantas balas fica a que recebe menos? → "Nenhum número: 50 não se divide em
    4 partes iguais". Alternativas: "12", "13", "25", "16" e a correta.
  - `v-iguais` [caso_limite]: uma corda de 48 metros foi cortada em dois pedaços do mesmo tamanho, isto é, o maior tem
    1 vez o menor. Quanto mede cada pedaço? → 24.
  - `v-total` [inversao]: uma caixa tem 9 bombons de morango, e os de chocolate são o quádruplo dos de morango. Quantos
    bombons há na caixa? → 45.
  - `v-regra` (múltipla escolha) [generalizacao]: "Se a soma de duas quantidades é S e a maior é N vezes a menor, a menor
    é" → "S ÷ (N + 1)". Alternativas: a correta, "S ÷ N", "S ÷ (N − 1)", "S × N ÷ (N + 1)" e "(S − N) ÷ 2".
- **Síntese:** quadro "soma: N + 1 partes; divida e ache 1 parte" e "diferença: N − 1 partes".
  `sv-diferenca-30` (numérica) "Dois números diferem em 30, e o maior é o quádruplo do menor. Qual é o menor?" → 10.
- **Saída:**
  - `s-dobro`: duas caixas têm juntas 72 lápis, e uma tem o dobro da outra. Quantos lápis tem a maior? → 48.
  - `s-turma`: uma turma tem 32 alunos, e a razão entre meninos e meninas é 3 para 5. Quantas meninas há? → 20.
  - `s-gato`: um cachorro pesa 5 vezes o peso de um gato, e pesa 24 quilos a mais que o gato. Quanto pesa o gato? → 6.
- **Prática:**
  - `p-folhas` (base, numérica): uma professora repartiu 84 folhas entre 4 grupos. O grupo maior recebeu o triplo de
    cada um dos outros três, que receberam quantidades iguais. Quantas folhas recebeu o grupo maior? → 42.
  - `p-sacolas` (variação, numérica): quatro sacolas têm 7, 9, 13 e 18 bolinhas, verdes e azuis misturadas. Depois que
    uma das sacolas foi dada, as bolinhas verdes que sobraram eram o triplo das azuis que sobraram. Quantas bolinhas
    azuis sobraram? → 10.
  - `p-macas` (extensão, numérica): a Sol tem 6 maçãs a mais que o Rui. Se o Rui der 3 maçãs para a Sol, ela fica com
    o triplo das dele. Quantas maçãs a Sol tem? → 15.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-esquece-a-parte-menor` | conceito | divide pelas partes da maior, sem contar a parte da menor | "Conte as partes do desenho: a menor quantidade também é uma parte." |
  | `e-partes-trocadas` | conceito | usa N + 1 partes na diferença, ou N − 1 na soma | "Na soma entram todas as partes; na diferença, só as partes a mais." |
  | `e-da-a-parte` | leitura | responde a outra quantidade | "Essa é a outra quantidade: confira qual a pergunta pede." |

- **Referências** (lidas pelo planejador; a primeira é a única da amostra de `soma-e-razao`):
  - `ref-canguru-2025-e-q13` (Canguru de Matemática Brasil, Nível E, 2025, Q13) → `p-folhas`. Observação: "Só a
    estrutura: um total repartido entre vários, em que um recebe um múltiplo do que recebe cada um dos outros; conta-se
    em partes iguais". Na questão, 6 ovelhas e a menor recebe o dobro, ao todo 7 partes. Na aula, 4 grupos e o maior
    recebe o triplo, ao todo 6 partes.
  - `ref-obmep-2012-n1-q17` (OBMEP, Nível 1, 2012, fase 1, Q17) → `p-sacolas`. Observação: "Só a estrutura: tira-se um
    entre vários grupos de tamanhos dados, e no que sobra uma cor é um múltiplo da outra; o total que sobra tem de ser
    múltiplo do número de partes". Na questão, 5 cestas, com limões o dobro das laranjas, e pede-se a cesta vendida.
    Na aula, 4 sacolas, verdes o triplo das azuis, e pede-se quantas azuis sobraram.
  - `ref-obmep-2009-n1-q7` (OBMEP, Nível 1, 2009, fase 1, Q7) → `p-macas`. Observação: "Só a estrutura: uma troca entre
    duas pessoas faz uma ficar com um múltiplo da outra, e outra informação dá a diferença; com diferença e razão, acham-se
    as quantidades". Na questão, peixes, duas falas condicionais com o dobro e pede-se o total. Na aula, a diferença
    dada direto, o triplo depois da troca, e pede-se o que a Sol tem.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "corda de 48 m; maior = 3 × menor", `q-ancora-2` "12 m e 36 m", `q-inverso` "diferença 24 = 2 partes → 12", `q-exemplo-2` "35 peixes, 2 : 3 → 35 ÷ 5 = 7; 14 e 21" |
  | "Três jeitos" | `q-barras` "1 + 3 = 4 partes; 48 ÷ 4 = 12; 12 × 3 = 36", `q-tentativas` "10 + 30 = 40; 12 + 36 = 48", `q-proporcao` "48 = 12 × 4 → 12 × 1 e 12 × 3", `q-cuidado` "48 ÷ 3 = 16: não" |
  | "Variações" | `q-var-balas` "50 ÷ 4 não é exato", `q-var-tres` "1 + 2 + 3 = 6 partes; 72 ÷ 6 = 12" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `pares_na_razao(total, n) -> Vec<(i64, i64)>`: varre o menor m de 0 a total, com o maior = total − m, e guarda os pares com
  maior == n × m (força bruta; vazio quando não há).
- `diferenca_e_razao(dif, n) -> Vec<i64>`: varre o menor m de 0 a 999 com n × m − m == dif.
- `por_partes(total, pesos: &[i64]) -> Option<Vec<i64>>`: o método da aula, total ÷ soma dos pesos (None se não for
  exato), vezes cada peso.
- `p-folhas` varre o tamanho da parte comum; `p-sacolas` varre a sacola dada e as azuis que sobram; `p-macas` varre
  (Rui, Sol) de 0 a 99.
- As regras dos erros: `e-esquece-a-parte-menor` = total ÷ (soma dos pesos sem o 1 da menor);
  `e-partes-trocadas` = total ÷ (n − 1) na soma, ou dif ÷ (n + 1) na diferença; `e-da-a-parte` = a outra quantidade de
  `pares_na_razao`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-10-vezes-4 / r-35-por-5 / r-7-vezes-3 | num | — | 40 / 7 / 21 | `Conta`; aparecem nas falas | — |
| ex-partes | num | 60; quádruplo | 5 | 1 + o n de `pares_na_razao(60, 4)`; método `por_partes` com [1, 4] | 4 (e-esquece-a-parte-menor) |
| ex-teatro | num | idem | 12 | `so_um(pares_na_razao(60, 4))`.0; método 60 ÷ 5 | 15 = 60 ÷ 4 (e-esquece-a-parte-menor) |
| ex-musica | num | idem | 48 | `so_um(pares_na_razao(60, 4))`.1 | 12 (e-da-a-parte) |
| ex-diferenca | num | 45; quádruplo | 15 | `so_um(diferenca_e_razao(45, 4))`; método 45 ÷ 3 | 9 = 45 ÷ 5 (e-partes-trocadas) |
| v-padrao | num | 60; dobro | 20 | `pares_na_razao(60, 2)` | 30 = 60 ÷ 2 (e-esquece-a-parte-menor) |
| v-tres-irmaos | num | 72; dobro e triplo | 12 | os caçulas c de 0 a 72 com c + 2c + 3c == 72 (`so_um`); método `por_partes(72, &[1, 2, 3])` | 14,4 = 72 ÷ 5 (e-esquece-a-parte-menor) |
| v-50-balas | ME sem solução | 50; triplo | "Nenhum número: …" | `pares_na_razao(50, 3)` vazio e `por_partes(50, &[1, 3]) == None`; `confere_sem_solucao` com `serve(k) = k + 3 × k == 50` | "12", "13", "25", "16" (sem erro) |
| v-iguais | num | 48; 1 vez | 24 | `pares_na_razao(48, 1)` | — |
| v-total | num | 9; quádruplo | 45 | os totais t de 0 a 999 com `pares_na_razao(t, 4)` contendo (9, 36) (`so_um`); método 9 × 5 | 36 = 9 × 4 (e-da-a-parte) |
| v-regra | ME | S, N | "S ÷ (N + 1)" | closures `fn(s, n) -> Fr` contra `pares_na_razao(s, n)` para n de 2 a 6 e s múltiplo de n + 1 até 120; só a correta acerta todas (`confere_formulas`) | "S ÷ N" (e-esquece-a-parte-menor); "S ÷ (N − 1)" (e-partes-trocadas); "S × N ÷ (N + 1)" (e-da-a-parte); "(S − N) ÷ 2" (sem erro) |
| sv-diferenca-30 | num | 30; quádruplo | 10 | `diferenca_e_razao(30, 4)` | 6 = 30 ÷ 5 (e-partes-trocadas) |
| s-dobro | num | 72; dobro | 48 | `pares_na_razao(72, 2)` | 36 = 72 ÷ 2 (e-esquece-a-parte-menor); 24 (e-da-a-parte) |
| s-turma | num | 32; 3 para 5 | 20 | os (meninos, meninas) com soma 32 e 5 × meninos == 3 × meninas (`so_um`); método `por_partes(32, &[3, 5])` | 12 (e-da-a-parte) |
| s-gato | num | 5 vezes; 24 a mais | 6 | `diferenca_e_razao(24, 5)` | 4 = 24 ÷ 6 (e-partes-trocadas) |
| p-folhas | num | 84; 4 grupos; triplo | 42 | as partes k de 0 a 84 com 3 × k + 3 × k == 84 (`so_um`); método `por_partes(84, &[1, 1, 1, 3])` | — |
| p-sacolas | num | 7, 9, 13, 18; triplo | 10 | as sacolas dadas cujo resto é múltiplo de 4 (`so_um`) e as azuis a com 3 × a + a == resto | — |
| p-macas | num | 6 a mais; dá 3; triplo | 15 | os (Rui, Sol) de 0 a 99 com Sol == Rui + 6 e Sol + 3 == 3 × (Rui − 3) (`so_um`); método 12 = 2 partes, 6 + 3 + 6 | — |

São 3 erros previstos e **15** valores conferidos
(`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 3, 15)`). Contas da exposição conferidas: "1 + 3 = 4",
"48 ÷ 4 = 12", "12 × 3 = 36" (= `pares_na_razao(48, 3)`), "10 + 30 = 40", "12 + 36 = 48", "48 ÷ 3 = 16", "3 − 1 = 2",
"24 ÷ 2 = 12" (= `diferenca_e_razao(24, 3)`), "2 + 3 = 5", "35 ÷ 5 = 7", "7 × 2 = 14" e "7 × 3 = 21".

`questoes_reais` confere, sem citar nada disso na aula:
- Canguru 2025 Q13: `por_partes(210, &[2, 1, 1, 1, 1, 1])` dá 60 para a ovelha menor;
- OBMEP 2012 Q17: das cestas 8, 11, 13, 18 e 23, só tirar a de 13 deixa um total múltiplo de 3;
- OBMEP 2009 Q7: a varredura dá 5 e 4 peixes, e 9 ao todo.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OPM 2020 Q1; OPM 2021 Q3; OPM 2022 Q1; OPM 2024 Q1 | `onde` das fontes `opm-2020`, `opm-2021`, `opm-2022` e `opm-2024` em `curriculo/mapa-curricular.json` (`http://opm.mat.br/static/archive/opm_AAAA_1.pdf`). Ler só o bloco do Nível α (6º e 7º anos), que vem primeiro. Na OPM 2024 Q1, a relação a/65 = b/39 = c/23 está na página 1 |
| OBMEP 2023 F1 Q2 | fonte `obmep-2023-f1` (Drive `1FmsUWfm05YtfrWLZIn0edsAArpXonxF0`). O PDF é imagem: ler a página 1 como imagem |
| OBMEP 2009 F1 Q7; OBMEP 2012 F1 Q17 | `https://www.obmep.org.br/provas-2009.htm` e `provas-2012.htm`, 1º link da 1ª fase (Nível 1). Ids do Drive: 2009 `1U1cej_UzczDgwTy40ANHj9f_7Rwl-bFW`, 2012 `1AxzfVbDtFxQq0xBBrr4Yye8Z8HxuEB0m` (`curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`) |
| OBM 2006 F1 Q1; OBM 2007 F1 Q9 e Q18 | `https://www.obm.org.br/content/uploads/2017/01/1Fase_Nivel1_2006.pdf` e `.../1Fase_Nivel1_2007.pdf` (página "Provas e gabaritos" da OBM); gabarito de 2006 em `.../gabarito_Nivel1_2006.pdf` |
| Canguru 2025 Q10 e Q13 | `/mnt/c/Olimpic/provas/02_Nivel_E_CANGURU2025_PROVA_PORT.pdf`, página 3. O texto está em curvas: ler como imagem (`pdftoppm -r 120 -png -f 3 -l 3`). Na Q10, os pratos têm 3, 4 e 5 biscoitos |

## Paralelismo
Este bloco roda **em paralelo com o bloco 15** (`aulas-problemas-tipo-2`), cada um no seu worktree (2 agentes pesados
no máximo). Os dois worktrees só abrem **depois** do merge dos blocos 12 e 13 (passo 0), para nascerem de um `main` com
44 aulas.

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-proporcao` / `feat/aulas-proporcao` | `aulas/razao-e-regra-de-tres.json`, `aulas/escala-e-velocidade.json`, `aulas/tabelas-e-media.json`, `aulas/soma-e-razao.json`, `curriculo/mapa-curricular.json` (só os objetos `razao-e-proporcao`, `tabelas-graficos-e-media` e `soma-e-razao`), `crates/olimpic-core/tests/aulas_proporcao/main.rs`, `.../razao_e_regra_de_tres.rs`, `.../escala_e_velocidade.rs`, `.../tabelas_e_media.rs`, `.../soma_e_razao.rs` |
| `../Olimpic-wt/aulas-problemas-tipo-2` / `feat/aulas-problemas-tipo-2` | ver `docs/planos/aulas-problemas-tipo-2.md` (objetos `idades` e `encontro-e-perseguicao` do mapa e `tests/aulas_problemas_tipo_2/`) |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Depois dos merges dos blocos 12 e 13,
este bloco muda a linha `"aulas_previstas"` de `razao-e-proporcao` (linha 444), `tabelas-graficos-e-media` (454) e
`soma-e-razao` (465). Abaixo de cada uma, acrescenta a lista. O bloco 15 só **insere** a lista depois de
`"aulas_previstas": 1,` (que já tem vírgula) de `idades` (475) e `encontro-e-perseguicao` (496). Os vizinhos ficam
intactos:
- entre o fim do objeto `porcentagem` (bloco 13, linha 434) e a linha 444 deste bloco ficam 9 linhas intactas;
- entre a linha 465 deste bloco e a 475 do bloco 15 ficam 9 linhas intactas: `},`, `{`, `id`, `nome`, `area`,
  `descricao` e os 3 de `pre_requisitos` de `idades`.

O planejador simulou as edições num clone, com o branch real `feat/aulas-geometria-3`, o branch real
`feat/aulas-fracoes` mais a lista de `porcentagem` do plano dele, e as edições planejadas dos blocos 14 e 15. O
`git merge-tree --write-tree` saiu 0 em todos estes casos:
- 14 × 15, abertos do `main` de hoje;
- (`main` + 12 + 13) × 14;
- (`main` + 12 + 13 + 14) × 15;
- os mesmos casos com 14 e 15 abertos de `main` + 12 + 13.

Depois dos quatro merges, o JSON é válido e tem os 36 tópicos com lista `aulas`, 50 aulas, e toda lista tem o tamanho de
`aulas_previstas`. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do
mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-geometria-2 → feat/aulas-infra-fracoes (já mergeados) → feat/aulas-geometria-3 →
feat/aulas-fracoes → **feat/aulas-proporcao** → feat/aulas-problemas-tipo-2

## Aceite verificável
Os comandos rodam no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: os quatro comandos dão 2, 44, 31 e nada.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 48 linhas `ok:` (as 44 do `main` e as 4 do bloco).
      As 4 novas mostram "(6 etapas, … passos, 20 perguntas)". Saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_proporcao` → 24 testes passam (6 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 48 aulas. Inclui
      `referencias_de_toda_aula_reais_e_da_amostra`: cada aula cita ao menos uma questão da amostra do seu tópico. Inclui
      também a voz sem símbolo cru, que acusaria "km/h" ou "m/min" fora do quadro.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa: legenda, quadro final e glifos percorrem as 48 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 14. Proporção e dados (\`aulas-proporcao\`) | 4 | 4 | \`razao-e-regra-de-tres\`, \`escala-e-velocidade\`, \`tabelas-e-media\`, \`soma-e-razao\` |`
      e `| **Total** | 50 | 48 | |`.
- [ ] `git diff --stat main...feat/aulas-proporcao` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-proporcao -- curriculo/mapa-curricular.json` → 16 linhas `+`/`-`, só nos objetos
      `razao-e-proporcao` (6), `tabelas-graficos-e-media` (5) e `soma-e-razao` (5).
- [ ] Nenhuma referência repetida no curso:
      `cat aulas/*.json | grep -o '"id": "ref-[^"]*"' | sort | uniq -d` → nada.
- [ ] `grep -rnE "struct Fr\b|fn por_extenso" crates/olimpic-core/tests/aulas_proporcao/` → nada (o bloco não copia).
- [ ] Depois do merge deste bloco, no repositório principal: `git merge-tree --write-tree main feat/aulas-problemas-tipo-2`
      → saída 0. Depois dos dois merges, `validar-aula -- aulas` no `main` → 50 linhas `ok:`, e `--progresso` →
      `| **Total** | 50 | 50 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas. Abre as 12 questões citadas e confirma a
      estrutura das `observacao`. Compara, quanto a contexto, disposição e números trocados e enunciado não copiado:
      `p-tinta` com a OPM 2024 Q1, `p-clube` com a OBM 2007 Q9, `p-vela` com a OBM 2006 Q1, `p-trem` com a OPM 2020 Q1,
      `p-volta` com a OBM 2007 Q18, `p-cantinas` com a OBMEP 2023 Q2, `p-figurinhas` com a Canguru 2025 Q10,
      `p-folhas` com a Canguru 2025 Q13, `p-sacolas` com a OBMEP 2012 Q17 e `p-macas` com a OBMEP 2009 Q7.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Unidade abreviada falada ("km/h" lido "ká eme barra agá") | média | Decisão 5: abreviação só no quadro; o teste genérico acusa o "/" cru na voz |
| "2 h 20 min" mal convertido numa conta da aula | média | `km_andados` soma minuto a minuto, sem converter; `e-minuto-como-decimal` está nas tabelas e na fala de cuidado |
| Termo usado sem definição ("razão", "escala", "velocidade média", "quádruplo") | média | Regra das falas desta seção (lição do bloco 10); o executor lista, no commit, a fala que define cada termo |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas. Antes do commit, o executor lê cada reação contra cada pergunta ligada (lição do bloco 5). Ex.: `e-para-na-unidade` em `s-impressora` (15 páginas por minuto) pede "termine a conta", e não "multiplique" |
| Enunciado parecido demais com a questão real | média | Contexto, disposição e pergunta trocados em toda prática. Ver "Referências" de cada aula: prêmios → tinta; adultos/crianças → crianças com 4 professores; bolinhas e horário → vela e tempo total; avião e distância → trem e tempo; ritmo e tempo de prova → ritmo e quilômetros por hora; previsão de tempo → ida e volta; duas compras → a mais barata; biscoitos que sobram → o que um tinha antes; ovelhas e dobro (7 partes) → grupos e triplo (6 partes); cesta vendida → azuis que sobram; duas falas → diferença dada. O crítico compara |
| Citar a OBMEP 2025 Q12 de novo | baixa | Decisão 3; o aceite procura ids `ref-` repetidos |
| Conflito no JSON do mapa com os blocos 13 e 15 | baixa | 9 linhas intactas entre as edições; merges simulados sem conflito; edição à mão; `git merge-tree` no aceite |
| Varreduras lentas (`unidade` até 100.000, `tuplas(&[11; 4])`) | baixa | São milhares de passos inteiros, em milissegundos; nada de `f64` |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("a 6ª rodada", "depois de 20 minutos acesa"). `fala-fluida` D7 (letra solta) e D8 (`-x²`) são
contornadas: as letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente. As ressalvas de
`aulas-infra-textos` (D1–D5) não mexem neste bloco. Mesmo assim, o executor usa `confere_explicacao` em vez de escrever
o `contains` à mão, e `juntar`/`virgulas` de `comum::aulas` em vez de refazê-los.
