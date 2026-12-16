# Mapa curricular olímpico do 6º ano

O mapa diz **o que o curso ensina, em que ordem e quanto cada assunto pesa nas provas-alvo** (OBMEP Nível 1, Canguru
Nível E, OBM Nível 1 e OPM do 6º ano). O dado mora em `curriculo/mapa-curricular.json`; o código que o lê, valida e
calcula os pesos mora em `crates/olimpic-core/src/curriculo/` (o formato está descrito em `curriculo/mod.rs`); este doc
explica o método e mostra as tabelas. **As tabelas são geradas pelo core e conferidas por teste**
(`doc_do_mapa_em_dia`): nenhum número de peso foi escrito à mão.

## Para que serve

- **Item 11 (aulas):** cada **bloco** do mapa é uma feature `aulas-…`. Os tópicos do bloco, na ordem em que aparecem, são
  as aulas a escrever, e `aulas_previstas` diz quantas aulas cada tópico pede. Toda aula nova entra em `topicos[].aulas`
  (o teste `aulas_do_repositorio_estao_no_mapa` confere).
- **Item 12 (problemas e simulados):** a seção "Questões da amostra por tópico" lista, tópico a tópico, as questões reais
  da amostra (prova, ano, fase e número) em que o tópico é a ideia decisiva, para o autor achar referências sem
  copiar enunciado.
- **Item 13 (trilha e painel):** o domínio do aluno é medido por tópico; a ordem de ensino é a ordem dos blocos.
- **Ordem de ensino:** é a dos blocos, e a dos tópicos dentro de cada bloco. Não existe outra lista de ordem. O validador
  recusa um tópico que vem antes de um pré-requisito e um grafo de pré-requisitos com ciclo.

## Como foi levantado

Levantamento de 2026-12-06. Foram lidas, **uma a uma**, as questões de 29 edições de prova, 5 de cada prova-alvo e 9 da
OBM (as duas fases da OBMEP contam como 5 edições cada), e cada questão recebeu **um tópico principal**. A OBM foi
ampliada em 2026-12-08 com 2018 a 2021, para o banco de simulados ter questões ainda não usadas em aulas; tópicos, blocos
e aulas previstas não mudaram, e os pesos da OBM, que são medidos, passaram a valer sobre 45 questões. O JSON guarda só
prova, ano, fase, número da questão e tópico. Quando um texto descreve uma questão (a `observacao` de uma evidência), ele
diz a **estrutura**, e não o enunciado.

| Prova | Edições da amostra | Onde | Questões por edição |
|---|---|---|---|
| OBMEP Nível 1, 1ª fase | 2019, 2022, 2023, 2024, 2025 | `https://www.obmep.org.br/provas-AAAA.htm` (PDF no Google Drive; o id está em `onde`) | 20 |
| OBMEP Nível 1, 2ª fase | 2021, 2022, 2023, 2024, 2025 | mesma página, bloco "2ª fase, provas, Nível 1" | 6 |
| OBM Nível 1 (fase única) | 2018 a 2026 (9 edições) | `https://www.obm.org.br/como-se-preparar/provas-e-gabaritos/` | 5 |
| OPM, bloco do 6º e 7º anos (fase única) | 2020, 2021, 2022, 2023, 2024 | `http://opm.mat.br/provas`, PDF em `http://opm.mat.br/static/archive/opm_AAAA_1.pdf` | 7 |
| Canguru de Matemática Brasil, Nível E | 2022, 2023, 2024, 2025, 2026 | **arquivos do usuário** em `provas/` (ver abaixo) | 24 |

Escolhas do levantamento:

- **OBMEP 1ª fase:** são as 5 edições mais recentes com a prova do Nível 1 publicada. A de 2020 foi cancelada e a página
  de 2021 só tem a 2ª fase. Em 2024 e 2025 a página lista **5 cadernos** do Nível 1 com questões diferentes entre si;
  a amostra usa sempre o **1º caderno**, e o id do Drive fica em `onde`.
- **OBMEP 2ª fase:** a questão discursiva com itens (a), (b), (c) conta **uma vez**, e uma questão da 2ª fase pesa na
  contagem o mesmo que uma da 1ª. Na coluna da OBMEP, portanto, a 2ª fase entra como 30 de cada 130 questões.
- **OBM:** a prova da fase única do Nível 1 tem 5 problemas discursivos. A OBM tem 45 questões na amostra (9 edições).
  Ficaram de fora 2017 e as anteriores: nelas a prova discursiva do Nível 1 era a 3ª fase (ou a 2ª) de uma olimpíada com
  várias fases, e não a prova de fase única de hoje. A de 2021 traz o cabeçalho "Primeiro dia", como o arquivo de 2024,
  mas é a única prova do Nível 1 daquele ano na página e tem os 5 problemas.
- **OPM:** o PDF traz os três níveis. Foi classificado **só** o bloco "Nível α (6º e 7º anos do Ensino Fundamental)", que
  tem 7 problemas (o aluno resolve 5). O rótulo da prova-alvo no código segue `"Categoria do 6º ano"`; o nome real do
  nível está na `observacao` de cada fonte. As provas da OPM têm itens (a), (b), (c) encadeados e um contexto longo, e a
  classificação segue a ideia decisiva do conjunto de itens.
- **Canguru:** os PDFs do Nível E são arquivos que o usuário guardou em `provas/`, **fora do git**. O original está atrás
  de um formulário em `cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores`. O arquivo `ProvaE_PT.pdf` é a
  prova de 2024 (o cabeçalho diz "Kangourou Sans Frontières 2024 – Nível E"). Cada prova tem 24 questões, 8 de cada
  faixa de 3, 4 e 5 pontos. O texto do PDF de 2025 é desenhado em curvas e foi lido página a página, como imagem.
  Muitas questões do Canguru dependem da figura, e quando o texto não bastou a página foi lida como imagem.
- **Por que os PDFs não são versionados:** as provas são dos organizadores. `provas/` está no `.gitignore` e nenhum `.pdf`
  entra no repositório; o JSON e este doc não copiam enunciados. Quem quiser conferir uma classificação baixa a prova
  pela página de `onde`.
- **Evidências fora da amostra:** três tópicos não têm nenhuma questão na amostra de 29 edições. Para eles o JSON traz
  uma `evidencias` com questões reais de edições mais antigas, conferidas no PDF oficial: OBMEP 2017 (1ª fase), OBM 2006
  e 2012 (1ª fase); elas aparecem na tabela (e), gerada abaixo. Os tópicos sem nenhuma questão real achada foram
  retirados (ver "Decisões sobre a taxonomia").

Nenhuma fonte ficou inacessível. A prova da OBMEP 2023 (1ª fase) é um PDF só de imagem, e as da OBMEP 2022 a 2025 e
a do Canguru 2025 têm questões desenhadas; todas foram lidas como imagem. O `https` da OPM falha por certificado, então
o JSON usa `http`.

## Critérios de classificação

1. **O tópico é o da ideia decisiva da solução, e não o do contexto.** Um relógio resolvido por resto vai para
   `divisao-e-restos`; dinheiro resolvido por suposição vai para `galinhas-e-coelhos`; uma tabela de medalhas em que o
   passo difícil é ponderar e dividir vai para `tabelas-graficos-e-media`.
2. **Se há duas ideias, vale a do passo que a maioria dos alunos erraria.**
3. **Uma questão com itens (a), (b), (c) conta uma vez**, pelo tópico que sustenta o conjunto.
4. **Os casos ambíguos entram na lista abaixo**, com a questão (prova, ano, fase, número), os tópicos candidatos e a
   escolha, sem enunciado.
5. Sem ideia mais específica, um problema de cálculo simples fica em `operacoes-e-calculo-esperto`, e um de
   puzzle sem método próprio (colorir, ordenar, eliminar casos) fica em `logica-e-deducao`. Esses dois tópicos recebem de
   propósito os problemas que não pedem um conteúdo novo.

### Casos ambíguos

| Questão | Candidatos | Escolha e motivo |
|---|---|---|
| OBM 2018, Q1 | `perimetro-e-area`, `areas-por-decomposicao` | `perimetro-e-area`: o perímetro do retângulo dá o lado do quadrado grande; a figura é de quatro retângulos, mas o cálculo é de perímetro |
| OBM 2018, Q3 | `maximos-e-minimos`, `sistema-decimal-e-algarismos` | `maximos-e-minimos`: pede o menor número de cortes, com construção e prova de que menos não basta |
| OBM 2018, Q4 | `principio-multiplicativo`, `contagem-por-casos-e-conjuntos` | `principio-multiplicativo`: a base é escolher o receptor em etapas; o item (c), de 10 passes, pede descontar, pelo complementar, as sequências em que Ana tem a bola no penúltimo passe |
| OBM 2018, Q5 | `visao-espacial`, `contagem-por-listagem`, `padroes-e-sequencias` | `visao-espacial`: o passo difícil é enxergar as camadas do cubo a partir do vértice; a contagem e o padrão saem da figura |
| OBM 2019, Q1 | `operacoes-e-calculo-esperto`, `logica-e-deducao` | `operacoes-e-calculo-esperto`: a soma de potências de 2 se resolve decompondo o total; os casos são de cálculo |
| OBM 2019, Q2 | `principio-multiplicativo`, `contagem-por-casos-e-conjuntos` | `principio-multiplicativo`: escolhas em etapas para as fichas, com e sem restrição de vizinhança |
| OBM 2019, Q5 | `perimetro-e-area`, `multiplos-e-divisores` | `perimetro-e-area`: os retângulos e quadrados da malha são medidos pelos pontos do interior, que se liga à área; a divisibilidade só ajuda nas contas |
| OBM 2020, Q3 | `divisao-e-restos`, `decimais` | `divisao-e-restos`: o passo difícil é o ciclo da dízima e quantos ciclos cabem no total; a representação decimal é só o contexto |
| OBM 2020, Q4 | `primos-e-fatoracao`, `logica-e-deducao` | `primos-e-fatoracao`: os pares de algarismos vizinhos têm de ser primos de dois algarismos; a lista de primos manda na resposta |
| OBM 2021, Q2 | `multiplos-e-divisores`, `contagem-por-listagem` | `multiplos-e-divisores`: cada número divide o seguinte, e a soma limitada só organiza a listagem |
| OBM 2021, Q3 | `areas-por-decomposicao`, `perimetro-e-area` | `areas-por-decomposicao`: o passo que a maioria erraria é o item (c), em que uma cerca oblíqua divide a região em partes de área conhecida para manter as áreas iguais; o perímetro é só o item (a) |
| OBM 2021, Q4 | `primos-e-fatoracao`, `paridade` | `primos-e-fatoracao`: o estado final de cada armário depende do expoente do 2 na sua fatoração; a paridade é só o efeito de abrir e fechar |
| OBM 2021, Q5 | `maximos-e-minimos`, `contagem-por-casos-e-conjuntos` | `maximos-e-minimos`: pede o menor número de teclas, com exemplo e prova de que menos não cobre todas as senhas |
| OBM 2022, Q3 | `figuras-e-angulos`, `areas-por-decomposicao` | `figuras-e-angulos`: a maioria dos itens pede ângulos e colinearidade; a área é só o 1º item |
| OBM 2023, Q1 | `galinhas-e-coelhos`, `equacoes-e-balancas` | `galinhas-e-coelhos`: duas jogadas com efeitos diferentes e dois totais; o item (c) é de divisibilidade |
| OBM 2023, Q2 | `quebra-cabecas-visuais`, `contagem-por-listagem` | `quebra-cabecas-visuais`: o passo difícil é a posição forçada das peças; a contagem vem depois |
| OBM 2023, Q5 | `maximos-e-minimos`, `logica-e-deducao` | `maximos-e-minimos`: para cada n, ou se constrói o conjunto ou se prova que não existe |
| OBM 2024, Q2 | `contagem-por-listagem`, `maximos-e-minimos`, `logica-e-deducao` | `contagem-por-listagem`: o item (b) conta configurações; o item (a) é um mínimo pequeno |
| OBM 2025, Q4 | `multiplos-e-divisores`, `sistema-decimal-e-algarismos` | `multiplos-e-divisores`: todo o enunciado gira em torno de múltiplos de 9 e de 2025 |
| OBM 2026, Q4 | `maximos-e-minimos`, `jogos-e-estrategias` | `maximos-e-minimos`: jogo de uma pessoa só, em que se busca a menor e a maior soma |
| OPM 2020, Q6 | `areas-por-decomposicao`, `equacoes-e-balancas` | `areas-por-decomposicao`: a desigualdade é provada comparando áreas de retângulos |
| OPM 2022, Q2 | `razao-e-proporcao`, `fracoes` | `razao-e-proporcao`: chance como razão e prêmio proporcional ao valor apostado |
| OPM 2022, Q6 | `quebra-cabecas-visuais`, `paridade` | `quebra-cabecas-visuais`: o argumento é de coloração do tabuleiro de dominós |
| OPM 2023, Q1 | `medidas-tempo-e-dinheiro`, `porcentagem` | `medidas-tempo-e-dinheiro`: a maior parte do trabalho é converter tempos |
| OPM 2023, Q5 | `porcentagem`, `padroes-e-sequencias` | `porcentagem`: despejar 10% do conteúdo a cada passo, com um valor que se repete |
| OBMEP 2022, 1ª fase, Q19 | `logica-e-deducao`, `equacoes-e-balancas` | `logica-e-deducao`: o passo difícil é descobrir, por casos, qual irmã é de qual irmão; as contas são curtas |
| OBMEP 2022, 2ª fase, Q3 | `maximos-e-minimos`, `operacoes-e-calculo-esperto` | `maximos-e-minimos`: o item (c) pede o ponto que minimiza a soma das distâncias |
| OBMEP 2023, 1ª fase, Q20 | `principio-multiplicativo`, `contagem-por-listagem` | `principio-multiplicativo`: caminhos somados por etapas num quadriculado, com pontos obrigatórios |
| OBMEP 2024, 1ª fase, Q2 | `divisao-e-restos`, `simetria-e-transformacoes` | `divisao-e-restos`: o passo difícil é o ciclo de giros, e não a rotação |
| OBMEP 2025, 1ª fase, Q6 | `fracoes`, `logica-e-deducao` | `fracoes`: pedaços que são metades de metades |
| Canguru 2022, Q5 | `padroes-e-sequencias`, `equacoes-e-balancas` | `padroes-e-sequencias`: três pulos formam um bloco que se repete |
| Canguru 2024, Q3 | `contagem-por-casos-e-conjuntos`, `principio-multiplicativo` | `contagem-por-casos-e-conjuntos`: o que sobra sem pintar sai por complementar, sem contar duas vezes a interseção |
| Canguru 2024, Q9 | `galinhas-e-coelhos`, `equacoes-e-balancas` | `galinhas-e-coelhos`: dois tipos de lance, com efeitos diferentes, e um total por jogador |
| Canguru 2025, Q10 | `tabelas-graficos-e-media`, `equacoes-e-balancas` | `tabelas-graficos-e-media`: igualar três quantidades é achar a média |

## Decisões sobre a taxonomia

O ponto de partida foram 36 tópicos em 8 áreas. A classificação das questões da amostra mudou isto:

- **Criados (3 ou mais questões sem lugar claro):**
  - `torneios-e-pontuacao`: campeonatos em que todos se enfrentam, com pontos por vitória e empate. Três problemas da OBM
    (2022, 2024 e 2026) caíam em tópicos que não os explicam.
  - `maximos-e-minimos`: achar o menor ou o maior valor possível, com construção e prova. Questões da OBM e da OBMEP
    pedem o extremo e nenhum outro tópico ensina a prová-lo.
- **Retirados por falta de evidência (nenhuma questão real achada nas provas-alvo):** `sobra-e-falta` e
  `trabalho-conjunto`. Os dois são tipos da metodologia 3.3. Se o curso quiser ensiná-los mesmo sem cobrança, basta
  readmiti-los com uma evidência real quando aparecer uma questão.
- **Mantidos só com evidência:** `casa-dos-pombos`, `encontro-e-perseguicao` e `idades` não têm questão na amostra.
  Cada um traz no JSON uma questão real de edição antiga. Para `idades` a primeira evidência escolhida (OBM 2013, 1ª fase,
  Q16) era um quebra-cabeça de ordem, e não um problema de idades; foi trocada pela OBM 2006, 1ª fase, Q17, conferida no
  PDF oficial.
- **Renomeado:** `figuras-e-angulos` passa a se chamar "Figuras planas, ângulos e congruência", porque as provas da OBM e da
  OPM cobram congruência de triângulos e comprimentos em figuras. O id não mudou.
- **Pré-requisito acrescentado:** `soma-e-razao` agora exige `razao-e-proporcao`, além de `soma-e-diferenca`.
- **Área renomeada:** a área de frações passa a ser `fracoes-e-proporcao`, porque `fracoes` já é um tópico e os ids
  de áreas, tópicos, blocos, fontes e evidências dividem um espaço só.
- **Blocos:** a lista e a ordem estão na tabela (d), gerada abaixo. `logica-e-deducao`, o primeiro da tabela (c) de
  pesos, ganhou um bloco logo no início; a contagem foi dividida em dois blocos e a geometria em três, para respeitar o
  limite de aulas por bloco do validador.
  `jogos-e-estrategias` e `maximos-e-minimos` ficam juntos mais adiante, porque o primeiro exige `paridade`.
- **Aulas previstas:** pedem 2 aulas os tópicos de maior peso na coluna geral ou de conteúdo mais extenso; os demais
  pedem 1. As aulas previstas de cada tópico estão na tabela (a). O que já está feito não aparece nas tabelas, para que uma aula
  nova não mude este arquivo: é derivado de `aulas` do JSON e sai de
  `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` (a piloto `galinhas-e-coelhos` já conta).
  O limite do validador é de 4 aulas previstas por bloco.
- **Peso baixo não é descarte:** `decimais`, `mmc-e-mdc`, `plantio-de-arvores` e outros caem pouco nas provas, mas são
  pré-requisito de tópicos mais pesados (por exemplo, `fracoes` exige `mmc-e-mdc`).

## Como ler os pesos

- A unidade muda de prova para prova: a OBMEP soma 20 questões de múltipla escolha por 1ª fase e 6 discursivas por 2ª fase;
  o Canguru tem 24 de múltipla escolha, muito visuais; a OBM tem 5 problemas discursivos; a OPM tem 7 com vários itens.
  Por isso o peso é sempre `questões do tópico / questões da amostra da prova`, medido dentro de cada prova.
- A **coluna geral é a média simples** dos percentuais das quatro provas: cada prova tem o mesmo voto. Isso evita que a
  OBMEP, que tem mais questões na amostra, decida sozinha.
- **A OBM tem poucas questões** (cada problema vale vários pontos percentuais da prova), então o peso dela é ruidoso; um
  tópico que aparece em duas questões da OBM já tem peso alto nela. Do mesmo modo, os tópicos cobrados quase só pelo Canguru
  (`quebra-cabecas-visuais`, `simetria-e-transformacoes`) pesam muito numa coluna e nada nas outras.
- Peso medido na amostra é um **guia de prioridade**, e não uma garantia do que cairá. Um tópico com peso 0 na amostra e
  com evidência antiga continua no curso.


## Tabelas geradas pelo core

<!-- início do bloco gerado por olimpic_core::curriculo::doc — não editar à mão -->

### (a) Tópicos por área

**Números e cálculo** (`numeros`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `operacoes-e-calculo-esperto` — Operações e cálculo esperto | Contas com os números naturais e inteiros, expressões, propriedades que encurtam o cálculo (distribuir, agrupar, compensar) e estimativa | — | 2 |
| `sistema-decimal-e-algarismos` — Sistema decimal e algarismos | Valor posicional, soma de algarismos, números formados por algarismos dados, contas armadas com letras e algarismos escondidos | `operacoes-e-calculo-esperto` | 2 |
| `medidas-tempo-e-dinheiro` — Medidas de tempo e dinheiro | Conversão entre horas, minutos e dias, troco, preços e valores por unidade | `operacoes-e-calculo-esperto` | 1 |

**Divisibilidade e restos** (`divisibilidade`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `multiplos-e-divisores` — Múltiplos e divisores | Critérios de divisibilidade, lista de divisores, múltiplos comuns e propriedades da soma e do produto | `operacoes-e-calculo-esperto`, `sistema-decimal-e-algarismos` | 2 |
| `primos-e-fatoracao` — Primos e fatoração | Números primos, decomposição em fatores primos e o que ela revela (quadrados perfeitos, número de divisores) | `multiplos-e-divisores` | 1 |
| `paridade` — Paridade | Pares e ímpares, invariantes que não mudam a cada passo e impossibilidade por paridade | `multiplos-e-divisores` | 1 |
| `mmc-e-mdc` — MMC e MDC | Eventos que se repetem em ciclos diferentes, agrupar sem sobra e quantas vezes algo coincide | `primos-e-fatoracao` | 1 |
| `divisao-e-restos` — Divisão e restos | Ciclos, calendário, voltas e último algarismo: o resto da divisão diz em que ponto do ciclo se está | `multiplos-e-divisores`, `padroes-e-sequencias` | 2 |

**Frações, proporção e dados** (`fracoes-e-proporcao`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `fracoes` — Frações | Fração de uma quantidade, comparação, soma e produto de frações, e a fração como parte de um todo | `mmc-e-mdc` | 2 |
| `decimais` — Números decimais | Comparação e operações com decimais, e a ligação entre decimais e frações | `fracoes`, `sistema-decimal-e-algarismos` | 1 |
| `porcentagem` — Porcentagem | Porcentagem como fração de 100, aumentos e descontos e fatores multiplicativos | `fracoes`, `decimais` | 1 |
| `razao-e-proporcao` — Razão e proporção | Regra de três, escala, velocidade média e grandezas diretamente proporcionais | `fracoes` | 2 |
| `tabelas-graficos-e-media` — Tabelas, gráficos e média | Ler tabelas e gráficos, calcular média e dividir igualmente uma quantidade total | `decimais` | 1 |

**Padrões e pensamento algébrico** (`algebra`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `padroes-e-sequencias` — Padrões e sequências | Achar a regra de uma sequência de números ou figuras e usá-la para prever termos distantes | `operacoes-e-calculo-esperto` | 1 |
| `equacoes-e-balancas` — Equações e balanças | Igualdades com valores desconhecidos: balanças, somas iguais em linhas e colunas, sistemas pequenos lidos de figuras | `operacoes-e-calculo-esperto` | 2 |
| `de-tras-para-frente` — De trás para frente | Raciocínio inverso: partir do resultado e desfazer cada operação na ordem contrária (metodologia 3.2) | `operacoes-e-calculo-esperto` | 1 |

**Problemas-tipo (metodologia 3.3)** (`problemas-tipo`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `soma-e-diferenca` — Soma e diferença | Conhecidas a soma e a diferença de duas quantidades: tirar a diferença, dividir o resto em duas partes iguais e somar de volta | `operacoes-e-calculo-esperto` | 1 |
| `galinhas-e-coelhos` — Galinhas e coelhos (dois tipos, dois totais) | Suposição: supor todos de um tipo e dividir a diferença pelo efeito de cada troca | `operacoes-e-calculo-esperto` | 1 |
| `plantio-de-arvores` — Plantio de árvores (intervalos e extremos) | Contar marcas e intervalos: n intervalos têm n + 1, n ou n − 1 pontos, em fila ou em círculo | `operacoes-e-calculo-esperto` | 1 |
| `soma-e-razao` — Soma e razão | Conhecida a soma (ou a diferença) e a razão entre duas quantidades: contar partes iguais e dividir o total | `soma-e-diferenca`, `razao-e-proporcao` | 1 |
| `idades` — Idades | A diferença entre as idades é constante no tempo: usar diferenças e comparações em vez de idades isoladas | `soma-e-razao` | 1 |
| `encontro-e-perseguicao` — Encontro e perseguição | Movimento relativo: velocidades que se somam (encontro) ou se subtraem (perseguição) e ciclos em pista circular | `razao-e-proporcao` | 1 |

**Contagem** (`contagem`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `contagem-por-listagem` — Contagem por listagem | Enumeração ordenada, árvore de possibilidades e contagem de caminhos sem repetir nem esquecer casos | — | 2 |
| `principio-multiplicativo` — Princípio multiplicativo | Escolhas em etapas independentes: multiplicar as possibilidades, com restrições tratadas primeiro | `contagem-por-listagem` | 2 |
| `contagem-por-casos-e-conjuntos` — Contagem por casos e conjuntos | Dividir em casos, contar pelo complementar e usar diagramas de conjuntos com sobreposição | `principio-multiplicativo` | 1 |
| `torneios-e-pontuacao` — Torneios e pontuação | Campeonatos em que todos se enfrentam: número de partidas, pontos por partida e quem pode ter feito quantos pontos | `contagem-por-listagem` | 1 |
| `casa-dos-pombos` — Casa dos pombos | Garantia de existência no pior caso: quantos itens é preciso tirar para ter certeza de uma configuração | `contagem-por-listagem` | 1 |

**Lógica e estratégia** (`logica`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `logica-e-deducao` — Lógica e dedução | Verdade e mentira, ordens e posições, tabelas de possibilidades, eliminação de casos e coloração mínima | — | 2 |
| `jogos-e-estrategias` — Jogos e estratégias | Jogos de dois jogadores: posições vencedoras e perdedoras, simetria e estratégia que garante a vitória | `paridade`, `logica-e-deducao` | 1 |
| `maximos-e-minimos` — Máximos e mínimos | Achar o menor ou o maior valor possível: mostrar uma construção que atinge o valor e explicar por que não há melhor | `logica-e-deducao`, `operacoes-e-calculo-esperto` | 1 |

**Geometria** (`geometria`)

| Tópico | Descrição | Pré-requisitos | Aulas previstas |
|---|---|---|---|
| `figuras-e-angulos` — Figuras planas, ângulos e congruência | Polígonos, ângulos internos, triângulos congruentes e cálculo de ângulos e comprimentos em figuras | — | 2 |
| `perimetro-e-area` — Perímetro e área | Perímetro de figuras compostas, área de retângulos e triângulos, e leitura de medidas em quadriculados | `operacoes-e-calculo-esperto` | 1 |
| `quebra-cabecas-visuais` — Quebra-cabeças visuais | Encaixe de peças, cobertura de tabuleiros, caminhos, labirintos e nós: raciocínio de posição sem cálculo | `figuras-e-angulos` | 2 |
| `simetria-e-transformacoes` — Simetria e transformações | Reflexão, rotação e dobraduras: o que se vê depois de girar, espelhar, dobrar e recortar | `figuras-e-angulos` | 1 |
| `areas-por-decomposicao` — Áreas por decomposição | Dividir ou recompor uma figura em partes de área conhecida para achar a área pedida | `perimetro-e-area`, `figuras-e-angulos` | 2 |
| `visao-espacial` — Visão espacial | Cubos, empilhamentos, vistas, planificações e dados: imaginar o sólido a partir de desenhos | `perimetro-e-area` | 2 |

### (b) Peso por prova

Cada célula é `questões do tópico / questões da amostra da prova (percentual)`.

| Tópico | OBMEP — Nível 1 | Canguru de Matemática Brasil — Nível E | OBM — Nível 1 | OPM — Categoria do 6º ano | Geral |
|---|---|---|---|---|---|
| `operacoes-e-calculo-esperto` | 5/130 (3,8%) | 3/120 (2,5%) | 1/45 (2,2%) | 0/35 (0,0%) | 2,1% |
| `sistema-decimal-e-algarismos` | 1/130 (0,8%) | 3/120 (2,5%) | 5/45 (11,1%) | 2/35 (5,7%) | 5,0% |
| `logica-e-deducao` | 18/130 (13,8%) | 23/120 (19,2%) | 0/45 (0,0%) | 1/35 (2,9%) | 9,0% |
| `soma-e-diferenca` | 1/130 (0,8%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,2% |
| `galinhas-e-coelhos` | 2/130 (1,5%) | 4/120 (3,3%) | 1/45 (2,2%) | 0/35 (0,0%) | 1,8% |
| `plantio-de-arvores` | 1/130 (0,8%) | 1/120 (0,8%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,4% |
| `padroes-e-sequencias` | 4/130 (3,1%) | 2/120 (1,7%) | 1/45 (2,2%) | 0/35 (0,0%) | 1,7% |
| `equacoes-e-balancas` | 14/130 (10,8%) | 18/120 (15,0%) | 1/45 (2,2%) | 1/35 (2,9%) | 7,7% |
| `de-tras-para-frente` | 1/130 (0,8%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,2% |
| `multiplos-e-divisores` | 4/130 (3,1%) | 0/120 (0,0%) | 3/45 (6,7%) | 3/35 (8,6%) | 4,6% |
| `primos-e-fatoracao` | 2/130 (1,5%) | 0/120 (0,0%) | 3/45 (6,7%) | 0/35 (0,0%) | 2,1% |
| `paridade` | 3/130 (2,3%) | 1/120 (0,8%) | 2/45 (4,4%) | 1/35 (2,9%) | 2,6% |
| `mmc-e-mdc` | 0/130 (0,0%) | 2/120 (1,7%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,4% |
| `divisao-e-restos` | 9/130 (6,9%) | 4/120 (3,3%) | 2/45 (4,4%) | 2/35 (5,7%) | 5,1% |
| `medidas-tempo-e-dinheiro` | 1/130 (0,8%) | 1/120 (0,8%) | 0/45 (0,0%) | 1/35 (2,9%) | 1,1% |
| `contagem-por-listagem` | 8/130 (6,2%) | 4/120 (3,3%) | 3/45 (6,7%) | 2/35 (5,7%) | 5,5% |
| `principio-multiplicativo` | 6/130 (4,6%) | 1/120 (0,8%) | 2/45 (4,4%) | 2/35 (5,7%) | 3,9% |
| `contagem-por-casos-e-conjuntos` | 2/130 (1,5%) | 3/120 (2,5%) | 0/45 (0,0%) | 0/35 (0,0%) | 1,0% |
| `torneios-e-pontuacao` | 0/130 (0,0%) | 0/120 (0,0%) | 3/45 (6,7%) | 0/35 (0,0%) | 1,7% |
| `casa-dos-pombos` | 0/130 (0,0%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,0% |
| `jogos-e-estrategias` | 0/130 (0,0%) | 0/120 (0,0%) | 1/45 (2,2%) | 0/35 (0,0%) | 0,6% |
| `maximos-e-minimos` | 1/130 (0,8%) | 0/120 (0,0%) | 4/45 (8,9%) | 0/35 (0,0%) | 2,4% |
| `figuras-e-angulos` | 1/130 (0,8%) | 0/120 (0,0%) | 3/45 (6,7%) | 5/35 (14,3%) | 5,4% |
| `perimetro-e-area` | 6/130 (4,6%) | 0/120 (0,0%) | 3/45 (6,7%) | 0/35 (0,0%) | 2,8% |
| `quebra-cabecas-visuais` | 7/130 (5,4%) | 24/120 (20,0%) | 1/45 (2,2%) | 2/35 (5,7%) | 8,3% |
| `simetria-e-transformacoes` | 4/130 (3,1%) | 10/120 (8,3%) | 0/45 (0,0%) | 0/35 (0,0%) | 2,9% |
| `areas-por-decomposicao` | 9/130 (6,9%) | 1/120 (0,8%) | 3/45 (6,7%) | 2/35 (5,7%) | 5,0% |
| `visao-espacial` | 7/130 (5,4%) | 11/120 (9,2%) | 3/45 (6,7%) | 1/35 (2,9%) | 6,0% |
| `fracoes` | 7/130 (5,4%) | 0/120 (0,0%) | 0/45 (0,0%) | 2/35 (5,7%) | 2,8% |
| `decimais` | 2/130 (1,5%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,4% |
| `porcentagem` | 1/130 (0,8%) | 0/120 (0,0%) | 0/45 (0,0%) | 2/35 (5,7%) | 1,6% |
| `razao-e-proporcao` | 1/130 (0,8%) | 0/120 (0,0%) | 0/45 (0,0%) | 4/35 (11,4%) | 3,0% |
| `tabelas-graficos-e-media` | 2/130 (1,5%) | 3/120 (2,5%) | 0/45 (0,0%) | 2/35 (5,7%) | 2,4% |
| `soma-e-razao` | 0/130 (0,0%) | 1/120 (0,8%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,2% |
| `idades` | 0/130 (0,0%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,0% |
| `encontro-e-perseguicao` | 0/130 (0,0%) | 0/120 (0,0%) | 0/45 (0,0%) | 0/35 (0,0%) | 0,0% |

### (c) Tópicos do maior para o menor peso geral

| # | Tópico | Peso geral | Questões da amostra |
|---|---|---|---|
| 1 | `logica-e-deducao` | 9,0% | 42 |
| 2 | `quebra-cabecas-visuais` | 8,3% | 34 |
| 3 | `equacoes-e-balancas` | 7,7% | 34 |
| 4 | `visao-espacial` | 6,0% | 22 |
| 5 | `contagem-por-listagem` | 5,5% | 17 |
| 6 | `figuras-e-angulos` | 5,4% | 9 |
| 7 | `divisao-e-restos` | 5,1% | 17 |
| 8 | `areas-por-decomposicao` | 5,0% | 15 |
| 9 | `sistema-decimal-e-algarismos` | 5,0% | 11 |
| 10 | `multiplos-e-divisores` | 4,6% | 10 |
| 11 | `principio-multiplicativo` | 3,9% | 11 |
| 12 | `razao-e-proporcao` | 3,0% | 5 |
| 13 | `simetria-e-transformacoes` | 2,9% | 14 |
| 14 | `fracoes` | 2,8% | 9 |
| 15 | `perimetro-e-area` | 2,8% | 9 |
| 16 | `paridade` | 2,6% | 7 |
| 17 | `maximos-e-minimos` | 2,4% | 5 |
| 18 | `tabelas-graficos-e-media` | 2,4% | 7 |
| 19 | `operacoes-e-calculo-esperto` | 2,1% | 9 |
| 20 | `primos-e-fatoracao` | 2,1% | 5 |
| 21 | `galinhas-e-coelhos` | 1,8% | 7 |
| 22 | `padroes-e-sequencias` | 1,7% | 7 |
| 23 | `torneios-e-pontuacao` | 1,7% | 3 |
| 24 | `porcentagem` | 1,6% | 3 |
| 25 | `medidas-tempo-e-dinheiro` | 1,1% | 3 |
| 26 | `contagem-por-casos-e-conjuntos` | 1,0% | 5 |
| 27 | `jogos-e-estrategias` | 0,6% | 1 |
| 28 | `decimais` | 0,4% | 2 |
| 29 | `mmc-e-mdc` | 0,4% | 2 |
| 30 | `plantio-de-arvores` | 0,4% | 2 |
| 31 | `de-tras-para-frente` | 0,2% | 1 |
| 32 | `soma-e-diferenca` | 0,2% | 1 |
| 33 | `soma-e-razao` | 0,2% | 1 |
| 34 | `casa-dos-pombos` | 0,0% | 0 |
| 35 | `encontro-e-perseguicao` | 0,0% | 0 |
| 36 | `idades` | 0,0% | 0 |

### (d) Ordem de ensino e blocos

| Bloco | Tópicos, em ordem de ensino | Aulas previstas |
|---|---|---|
| 1. Números e algarismos (`aulas-numeros`) | `operacoes-e-calculo-esperto`, `sistema-decimal-e-algarismos` | 4 |
| 2. Lógica e dedução (`aulas-logica`) | `logica-e-deducao` | 2 |
| 3. Problemas-tipo I (`aulas-problemas-tipo-1`) | `soma-e-diferenca`, `galinhas-e-coelhos`, `plantio-de-arvores` | 3 |
| 4. Padrões e equações (`aulas-padroes-e-equacoes`) | `padroes-e-sequencias`, `equacoes-e-balancas`, `de-tras-para-frente` | 4 |
| 5. Divisibilidade (`aulas-divisibilidade`) | `multiplos-e-divisores`, `primos-e-fatoracao`, `paridade` | 4 |
| 6. Restos e medidas (`aulas-restos-e-medidas`) | `mmc-e-mdc`, `divisao-e-restos`, `medidas-tempo-e-dinheiro` | 4 |
| 7. Contagem I (`aulas-contagem-1`) | `contagem-por-listagem`, `principio-multiplicativo` | 4 |
| 8. Contagem II (`aulas-contagem-2`) | `contagem-por-casos-e-conjuntos`, `torneios-e-pontuacao`, `casa-dos-pombos` | 3 |
| 9. Jogos, máximos e mínimos (`aulas-estrategias`) | `jogos-e-estrategias`, `maximos-e-minimos` | 2 |
| 10. Geometria I (`aulas-geometria-1`) | `figuras-e-angulos`, `perimetro-e-area` | 3 |
| 11. Geometria II (`aulas-geometria-2`) | `quebra-cabecas-visuais`, `simetria-e-transformacoes` | 3 |
| 12. Geometria III (`aulas-geometria-3`) | `areas-por-decomposicao`, `visao-espacial` | 4 |
| 13. Frações e decimais (`aulas-fracoes`) | `fracoes`, `decimais`, `porcentagem` | 4 |
| 14. Proporção e dados (`aulas-proporcao`) | `razao-e-proporcao`, `tabelas-graficos-e-media`, `soma-e-razao` | 4 |
| 15. Problemas-tipo II (`aulas-problemas-tipo-2`) | `idades`, `encontro-e-perseguicao` | 2 |
| **Total** | 36 tópicos | 50 |

### (e) Questões da amostra por tópico

| Tópico | Questões | Lista (prova ano fase questão) |
|---|---|---|
| `operacoes-e-calculo-esperto` | 9 | OBMEP 2022 F1 Q1, OBMEP 2023 F1 Q14, OBMEP 2024 F1 Q6, OBMEP 2024 F1 Q10, OBMEP 2025 F1 Q10, OBM 2019 Q1, Canguru 2022 Q10, Canguru 2025 Q2, Canguru 2026 Q2 |
| `sistema-decimal-e-algarismos` | 11 | OBMEP 2025 F1 Q14, OBM 2021 Q1, OBM 2022 Q2, OBM 2022 Q5, OBM 2024 Q1, OBM 2026 Q2, OPM 2022 Q7, OPM 2023 Q7, Canguru 2024 Q5, Canguru 2024 Q17, Canguru 2025 Q24 |
| `logica-e-deducao` | 42 | OBMEP 2019 F1 Q8, OBMEP 2019 F1 Q16, OBMEP 2019 F1 Q18, OBMEP 2022 F1 Q4, OBMEP 2022 F1 Q7, OBMEP 2022 F1 Q9, OBMEP 2022 F1 Q15, OBMEP 2022 F1 Q19, OBMEP 2023 F1 Q1, OBMEP 2023 F1 Q19, OBMEP 2024 F1 Q7, OBMEP 2024 F1 Q19, OBMEP 2025 F1 Q7, OBMEP 2025 F1 Q20, OBMEP 2022 F2 Q1, OBMEP 2024 F2 Q1, OBMEP 2025 F2 Q1, OBMEP 2025 F2 Q3, OPM 2020 Q7, Canguru 2022 Q3, Canguru 2022 Q9, Canguru 2022 Q11, Canguru 2023 Q11, Canguru 2023 Q15, Canguru 2023 Q17, Canguru 2023 Q20, Canguru 2023 Q24, Canguru 2024 Q10, Canguru 2024 Q11, Canguru 2024 Q21, Canguru 2024 Q22, Canguru 2024 Q23, Canguru 2026 Q5, Canguru 2026 Q7, Canguru 2026 Q9, Canguru 2026 Q13, Canguru 2026 Q15, Canguru 2026 Q16, Canguru 2026 Q19, Canguru 2026 Q20, Canguru 2026 Q23, Canguru 2026 Q24 |
| `soma-e-diferenca` | 1 | OBMEP 2023 F1 Q8 |
| `galinhas-e-coelhos` | 7 | OBMEP 2023 F1 Q13, OBMEP 2024 F1 Q4, OBM 2023 Q1, Canguru 2023 Q13, Canguru 2024 Q9, Canguru 2024 Q12, Canguru 2026 Q14 |
| `plantio-de-arvores` | 2 | OBMEP 2024 F1 Q11, Canguru 2022 Q13 |
| `padroes-e-sequencias` | 7 | OBMEP 2019 F1 Q14, OBMEP 2019 F1 Q15, OBMEP 2022 F1 Q2, OBMEP 2025 F1 Q5, OBM 2019 Q3, Canguru 2022 Q5, Canguru 2024 Q8 |
| `equacoes-e-balancas` | 34 | OBMEP 2019 F1 Q1, OBMEP 2019 F1 Q19, OBMEP 2022 F1 Q14, OBMEP 2022 F1 Q17, OBMEP 2022 F1 Q18, OBMEP 2024 F1 Q3, OBMEP 2024 F1 Q15, OBMEP 2025 F1 Q3, OBMEP 2025 F1 Q4, OBMEP 2025 F1 Q11, OBMEP 2025 F1 Q18, OBMEP 2021 F2 Q1, OBMEP 2022 F2 Q5, OBMEP 2025 F2 Q4, OBM 2019 Q4, OPM 2022 Q3, Canguru 2022 Q7, Canguru 2022 Q12, Canguru 2022 Q18, Canguru 2022 Q22, Canguru 2022 Q24, Canguru 2023 Q2, Canguru 2023 Q21, Canguru 2023 Q23, Canguru 2024 Q13, Canguru 2024 Q16, Canguru 2024 Q18, Canguru 2025 Q11, Canguru 2025 Q15, Canguru 2025 Q17, Canguru 2025 Q18, Canguru 2025 Q22, Canguru 2025 Q23, Canguru 2026 Q18 |
| `de-tras-para-frente` | 1 | OBMEP 2022 F1 Q20 |
| `multiplos-e-divisores` | 10 | OBMEP 2023 F2 Q3, OBMEP 2023 F2 Q4, OBMEP 2024 F2 Q4, OBMEP 2025 F2 Q6, OBM 2021 Q2, OBM 2025 Q1, OBM 2025 Q4, OPM 2022 Q4, OPM 2023 Q2, OPM 2024 Q3 |
| `primos-e-fatoracao` | 5 | OBMEP 2019 F1 Q7, OBMEP 2025 F1 Q16, OBM 2020 Q4, OBM 2021 Q4, OBM 2024 Q4 |
| `paridade` | 7 | OBMEP 2025 F1 Q19, OBMEP 2023 F2 Q6, OBMEP 2024 F2 Q2, OBM 2020 Q5, OBM 2026 Q5, OPM 2023 Q3, Canguru 2023 Q10 |
| `mmc-e-mdc` | 2 | Canguru 2022 Q21, Canguru 2024 Q19 |
| `divisao-e-restos` | 17 | OBMEP 2019 F1 Q10, OBMEP 2022 F1 Q10, OBMEP 2022 F1 Q11, OBMEP 2022 F1 Q12, OBMEP 2023 F1 Q12, OBMEP 2024 F1 Q2, OBMEP 2021 F2 Q2, OBMEP 2022 F2 Q2, OBMEP 2023 F2 Q1, OBM 2018 Q2, OBM 2020 Q3, OPM 2020 Q4, OPM 2024 Q7, Canguru 2023 Q14, Canguru 2024 Q4, Canguru 2025 Q20, Canguru 2026 Q21 |
| `medidas-tempo-e-dinheiro` | 3 | OBMEP 2023 F1 Q17, OPM 2023 Q1, Canguru 2025 Q9 |
| `contagem-por-listagem` | 17 | OBMEP 2019 F1 Q12, OBMEP 2024 F1 Q12, OBMEP 2025 F1 Q1, OBMEP 2021 F2 Q4, OBMEP 2021 F2 Q6, OBMEP 2022 F2 Q6, OBMEP 2023 F2 Q5, OBMEP 2024 F2 Q6, OBM 2023 Q4, OBM 2024 Q2, OBM 2025 Q5, OPM 2021 Q4, OPM 2023 Q6, Canguru 2023 Q7, Canguru 2023 Q19, Canguru 2024 Q6, Canguru 2024 Q14 |
| `principio-multiplicativo` | 11 | OBMEP 2023 F1 Q20, OBMEP 2024 F1 Q9, OBMEP 2024 F1 Q14, OBMEP 2024 F1 Q17, OBMEP 2025 F1 Q13, OBMEP 2021 F2 Q5, OBM 2018 Q4, OBM 2019 Q2, OPM 2020 Q3, OPM 2020 Q5, Canguru 2022 Q15 |
| `contagem-por-casos-e-conjuntos` | 5 | OBMEP 2022 F1 Q6, OBMEP 2025 F2 Q2, Canguru 2022 Q17, Canguru 2023 Q12, Canguru 2024 Q3 |
| `torneios-e-pontuacao` | 3 | OBM 2022 Q4, OBM 2024 Q5, OBM 2026 Q3 |
| `casa-dos-pombos` | 0 | evidência: OBMEP 2017 F1 Q20 |
| `jogos-e-estrategias` | 1 | OBM 2025 Q3 |
| `maximos-e-minimos` | 5 | OBMEP 2022 F2 Q3, OBM 2018 Q3, OBM 2021 Q5, OBM 2023 Q5, OBM 2026 Q4 |
| `figuras-e-angulos` | 9 | OBMEP 2024 F1 Q5, OBM 2022 Q3, OBM 2023 Q3, OBM 2024 Q3, OPM 2020 Q2, OPM 2021 Q5, OPM 2022 Q5, OPM 2023 Q4, OPM 2024 Q2 |
| `perimetro-e-area` | 9 | OBMEP 2022 F1 Q5, OBMEP 2023 F1 Q18, OBMEP 2024 F1 Q13, OBMEP 2024 F1 Q16, OBMEP 2025 F1 Q9, OBMEP 2023 F2 Q2, OBM 2018 Q1, OBM 2019 Q5, OBM 2026 Q1 |
| `quebra-cabecas-visuais` | 34 | OBMEP 2023 F1 Q3, OBMEP 2023 F1 Q4, OBMEP 2023 F1 Q5, OBMEP 2023 F1 Q9, OBMEP 2023 F1 Q11, OBMEP 2025 F1 Q2, OBMEP 2021 F2 Q3, OBM 2023 Q2, OPM 2022 Q6, OPM 2024 Q4, Canguru 2022 Q1, Canguru 2022 Q4, Canguru 2022 Q6, Canguru 2022 Q20, Canguru 2023 Q4, Canguru 2023 Q8, Canguru 2023 Q9, Canguru 2023 Q16, Canguru 2024 Q1, Canguru 2024 Q2, Canguru 2024 Q20, Canguru 2025 Q3, Canguru 2025 Q6, Canguru 2025 Q7, Canguru 2025 Q8, Canguru 2025 Q12, Canguru 2025 Q14, Canguru 2026 Q1, Canguru 2026 Q3, Canguru 2026 Q4, Canguru 2026 Q6, Canguru 2026 Q8, Canguru 2026 Q10, Canguru 2026 Q12 |
| `simetria-e-transformacoes` | 14 | OBMEP 2019 F1 Q3, OBMEP 2019 F1 Q5, OBMEP 2019 F1 Q13, OBMEP 2019 F1 Q20, Canguru 2022 Q2, Canguru 2022 Q14, Canguru 2022 Q23, Canguru 2023 Q3, Canguru 2023 Q6, Canguru 2023 Q18, Canguru 2023 Q22, Canguru 2024 Q15, Canguru 2025 Q4, Canguru 2025 Q19 |
| `areas-por-decomposicao` | 15 | OBMEP 2019 F1 Q4, OBMEP 2019 F1 Q11, OBMEP 2022 F1 Q8, OBMEP 2022 F1 Q13, OBMEP 2023 F1 Q7, OBMEP 2025 F1 Q15, OBMEP 2022 F2 Q4, OBMEP 2024 F2 Q3, OBMEP 2025 F2 Q5, OBM 2020 Q1, OBM 2021 Q3, OBM 2025 Q2, OPM 2020 Q6, OPM 2024 Q6, Canguru 2025 Q16 |
| `visao-espacial` | 22 | OBMEP 2019 F1 Q9, OBMEP 2022 F1 Q16, OBMEP 2023 F1 Q15, OBMEP 2024 F1 Q18, OBMEP 2024 F1 Q20, OBMEP 2025 F1 Q17, OBMEP 2024 F2 Q5, OBM 2018 Q5, OBM 2020 Q2, OBM 2022 Q1, OPM 2021 Q7, Canguru 2022 Q8, Canguru 2022 Q16, Canguru 2022 Q19, Canguru 2024 Q7, Canguru 2024 Q24, Canguru 2025 Q1, Canguru 2025 Q5, Canguru 2025 Q21, Canguru 2026 Q11, Canguru 2026 Q17, Canguru 2026 Q22 |
| `fracoes` | 9 | OBMEP 2019 F1 Q2, OBMEP 2019 F1 Q6, OBMEP 2019 F1 Q17, OBMEP 2023 F1 Q10, OBMEP 2023 F1 Q16, OBMEP 2024 F1 Q8, OBMEP 2025 F1 Q6, OPM 2021 Q6, OPM 2024 Q5 |
| `decimais` | 2 | OBMEP 2022 F1 Q3, OBMEP 2023 F1 Q6 |
| `porcentagem` | 3 | OBMEP 2025 F1 Q8, OPM 2021 Q2, OPM 2023 Q5 |
| `razao-e-proporcao` | 5 | OBMEP 2025 F1 Q12, OPM 2020 Q1, OPM 2021 Q3, OPM 2022 Q2, OPM 2024 Q1 |
| `tabelas-graficos-e-media` | 7 | OBMEP 2023 F1 Q2, OBMEP 2024 F1 Q1, OPM 2021 Q1, OPM 2022 Q1, Canguru 2023 Q1, Canguru 2023 Q5, Canguru 2025 Q10 |
| `soma-e-razao` | 1 | Canguru 2025 Q13 |
| `idades` | 0 | evidência: OBM 2006 F1 Q17 |
| `encontro-e-perseguicao` | 0 | evidência: OBM 2006 F1 Q9, evidência: OBM 2012 F1 Q5 |

### (f) Fontes

| Fonte | Prova | Ano | Fase | Questões | Acesso | Onde |
|---|---|---|---|---|---|---|
| `obmep-2019-f1` | OBMEP — Nível 1 | 2019 | 1 | 20 | público | https://drive.google.com/file/d/1F2iOxFkDwazxPCb2FbbXZbjKfvQ7F2Db/view |
| `obmep-2022-f1` | OBMEP — Nível 1 | 2022 | 1 | 20 | público | https://drive.google.com/file/d/1JguYNwwXsohIb8mfIiZwP6ZHB2pN7A_J/view |
| `obmep-2023-f1` | OBMEP — Nível 1 | 2023 | 1 | 20 | público | https://drive.google.com/file/d/1FmsUWfm05YtfrWLZIn0edsAArpXonxF0/view |
| `obmep-2024-f1` | OBMEP — Nível 1 | 2024 | 1 | 20 | público | https://drive.google.com/file/d/1z_MitHVqapoI4mPcW14-8Teo8QvLdFhg/view |
| `obmep-2025-f1` | OBMEP — Nível 1 | 2025 | 1 | 20 | público | https://drive.google.com/file/d/10amPdrx4OVcfmGoQwQ0RHxvj5J_RN9ui/view |
| `obmep-2021-f2` | OBMEP — Nível 1 | 2021 | 2 | 6 | público | https://drive.google.com/file/d/1lHgErZPzzjSzYTiD212v1W3vZe-lptQ7/view |
| `obmep-2022-f2` | OBMEP — Nível 1 | 2022 | 2 | 6 | público | https://drive.google.com/file/d/1qtJh6kcxjutTwM9NCqxnRfipeNlEWL4V/view |
| `obmep-2023-f2` | OBMEP — Nível 1 | 2023 | 2 | 6 | público | https://drive.google.com/file/d/1TCtUWruWWr6UMvWlGXZJchKPK25ufWYX/view |
| `obmep-2024-f2` | OBMEP — Nível 1 | 2024 | 2 | 6 | público | https://drive.google.com/file/d/1AtEuTwqIQUyxqKnj8rznB-l7yV7U5Zx3/view |
| `obmep-2025-f2` | OBMEP — Nível 1 | 2025 | 2 | 6 | público | https://drive.google.com/file/d/1zgEC42MpOvoNDaY2bK-_GSOPZ2lT18Mu/view |
| `obm-2018` | OBM — Nível 1 | 2018 | — | 5 | público | https://www.obm.org.br/content/uploads/2018/11/Prova_Nivel_1.pdf |
| `obm-2019` | OBM — Nível 1 | 2019 | — | 5 | público | https://www.obm.org.br/content/uploads/2019/11/Prova_Nivel_1_OBM_2019.pdf |
| `obm-2020` | OBM — Nível 1 | 2020 | — | 5 | público | https://www.obm.org.br/content/uploads/2021/03/OBM_2020_Nivel1.pdf |
| `obm-2021` | OBM — Nível 1 | 2021 | — | 5 | público | https://www.obm.org.br/content/uploads/2022/02/obm2021_nivel1.pdf |
| `obm-2022` | OBM — Nível 1 | 2022 | — | 5 | público | https://www.obm.org.br/content/uploads/2022/11/obm2022_nivel1.pdf |
| `obm-2023` | OBM — Nível 1 | 2023 | — | 5 | público | https://www.obm.org.br/content/uploads/2023/10/Nivel_1_OBM_2023.pdf |
| `obm-2024` | OBM — Nível 1 | 2024 | — | 5 | público | https://www.obm.org.br/content/uploads/2024/10/OBM2024_N1_Dia_1.pdf |
| `obm-2025` | OBM — Nível 1 | 2025 | — | 5 | público | https://www.obm.org.br/content/uploads/2025/10/prova_obm_2025_nivel_1.pdf |
| `obm-2026` | OBM — Nível 1 | 2026 | — | 5 | público | https://www.obm.org.br/content/uploads/2026/10/prova-2026-nivel_1.pdf |
| `opm-2020` | OPM — Categoria do 6º ano | 2020 | — | 7 | público | http://opm.mat.br/static/archive/opm_2020_1.pdf |
| `opm-2021` | OPM — Categoria do 6º ano | 2021 | — | 7 | público | http://opm.mat.br/static/archive/opm_2021_1.pdf |
| `opm-2022` | OPM — Categoria do 6º ano | 2022 | — | 7 | público | http://opm.mat.br/static/archive/opm_2022_1.pdf |
| `opm-2023` | OPM — Categoria do 6º ano | 2023 | — | 7 | público | http://opm.mat.br/static/archive/opm_2023_1.pdf |
| `opm-2024` | OPM — Categoria do 6º ano | 2024 | — | 7 | público | http://opm.mat.br/static/archive/opm_2024_1.pdf |
| `canguru-2022` | Canguru de Matemática Brasil — Nível E | 2022 | — | 24 | arquivo do usuário | provas/Prova+Nível+E+2022.pdf (arquivo do usuário, fora do git); origem: https://cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores |
| `canguru-2023` | Canguru de Matemática Brasil — Nível E | 2023 | — | 24 | arquivo do usuário | provas/Prova+Nível+E+2023.pdf (arquivo do usuário, fora do git); origem: https://cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores |
| `canguru-2024` | Canguru de Matemática Brasil — Nível E | 2024 | — | 24 | arquivo do usuário | provas/ProvaE_PT.pdf (arquivo do usuário, fora do git); origem: https://cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores |
| `canguru-2025` | Canguru de Matemática Brasil — Nível E | 2025 | — | 24 | arquivo do usuário | provas/02_Nivel_E_CANGURU2025_PROVA_PORT.pdf (arquivo do usuário, fora do git); origem: https://cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores |
| `canguru-2026` | Canguru de Matemática Brasil — Nível E | 2026 | — | 24 | arquivo do usuário | provas/F_02_Nivel_E_CANGURU2026_PROVA_PORT.pdf (arquivo do usuário, fora do git); origem: https://cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores |

<!-- fim do bloco gerado -->


## Como atualizar

1. Uma edição nova: baixe a prova pela página oficial (ou guarde o arquivo em `provas/`, que o git ignora).
2. Acrescente uma entrada em `fontes` do JSON, com `questoes` igual ao total real da prova e `observacao` dizendo o caderno
   ou o nível lido. Para o Canguru, `acesso` é `arquivo_do_usuario`; para as outras, `publico` com a URL em `onde`.
3. Classifique **todas** as questões (uma entrada em `classificacao` por questão, um tópico principal), pelos critérios
   acima. Se 3 ou mais questões não tiverem lugar claro, crie o tópico, ponha-o num bloco, na ordem de ensino, e anote a
   decisão acima.
4. Regenere as tabelas: `source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin doc-mapa-curricular`, e
   cole a saída no lugar do bloco entre as marcas (inclusive elas). Ao editar o JSON sem regenerar, o teste
   `doc_do_mapa_em_dia` falha e mostra o bloco esperado inteiro.
5. Rode `cargo test -p olimpic-core --test curriculo`. O teste `amostra_tem_as_edicoes_do_plano` fixa as fontes
   da amostra: ao acrescentar ou trocar edições, atualize-o junto, com o novo critério de amostra.

Uma aula nova não muda os pesos nem este arquivo: ela entra em `topicos[].aulas` do tópico certo, e o progresso se vê com
`source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso`.
