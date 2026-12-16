# Plano: banco-opm-2

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 10 de `docs/planos/banco-lotes-2.md`: simulado 2 da OPM,
Nível α — 7 problemas discursivos originais de 2, 2, 3, 3, 3, 4 e 5 pontos (valem as 5 maiores notas), com itens,
critérios de 1 ponto, resposta final conferível, erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo   **Data:** 2026-12-08

Este plano segue o plano comum `docs/planos/banco-lotes-2.md` (referências, valores, lista fechada de arquivos, aceite
padrão e lições 1 a 15) e o plano-mestre `docs/planos/banco-e-simulados.md` ("O que toda questão do banco precisa ter",
inclusive **Discursivas**). O modelo é o lote 1 do mesmo estilo, `docs/planos/banco-opm-1.md`, e o que ficou no `main`:
`banco/opm-1.json` e `crates/olimpic-core/tests/banco_opm_1/`. A macro `testes_gerais_do_lote!` já está no `main`
(`tests/comum/banco.rs`). **Não depende** de `banco-obmep-f2-2` (em execução) nem de `banco-obm-2`: as referências são da
OPM e os arquivos são disjuntos. O worktree sai do `main` de hoje.

Todas as contas desta ficha foram refeitas por força bruta em Python pelo planejador em 2026-12-08 (scripts fora do
repositório). As 7 questões oficiais citadas foram lidas nos PDFs, no bloco do Nível α (o primeiro de cada PDF).

## Objetivo
`banco/opm-2.json` passa a ter o segundo simulado completo e válido da OPM (`"simulado": "opm"`, 7 questões de valores
2, 2, 3, 3, 3, 4 e 5, nota máxima 18 pelas 5 maiores), com cada resposta, valor de erro e critério conferido por teste.
O aluno ganha um segundo simulado da OPM para escolher na sala de prova.

## Fora do escopo
- Qualquer arquivo fora da lista fechada: `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros
  `banco/*.json`, `curriculo/`. Se faltar auxiliar em `comum`, o executor para e devolve ao orquestrador.
- Trocar referência. Só vale a reserva da mesma linha do plano comum, com o motivo no commit.
- Copiar de `banco_opm_1/main.rs` o `itens_e_rubrica_do_lote`, o `corrigir` e o `cinco_maiores_dao_a_nota`: seriam a
  2ª cópia, e o lote não pode extrair para `comum`. A rubrica fica conferida questão a questão, pelas tabelas de
  critérios (passo 2). A nota pelas 5 maiores de todo simulado embutido já é conferida por
  `prova_discursiva::todo_simulado_discursivo_embutido_abre`.
- Escrever produto escalar ou vetorial: seria a 2ª cópia de `produto`/`cruz`, que são privados em
  `banco_obm_1/parte1.rs`. A geometria de q4 e q5 usa `area_dobrada` de `tests/comum/poligonos.rs` (área 0 = pontos
  alinhados), o giro de um quarto de volta e o teste `|dx| = |dy|` (ver q4).
- Meio ponto, múltipla escolha dentro de item e conteúdo acima do 6º ano (as mesmas regras do `opm-1`). Os fatos de
  geometria vêm escritos no enunciado.
- Números com 4 ou mais algarismos como resposta.

## Lições dos críticos que valem para este lote
As 15 do plano comum, com o que pesou nas rodadas recentes (`out/critic/banco-opm-1-*.json`,
`banco-obmep-f1-2-*.json`, `banco-canguru-2-*.json`):
1. **Original de verdade** (f1-2 D2, opm-1 D1/D3, canguru-2 D1). Trocar o contexto, os personagens **e** a ordem das
   frases. Nenhuma frase da oficial, nem parafraseada termo a termo. Termos próprios da oficial ficam proibidos: "número
   do meio", "quadradobrado", "equilíbrio", "INÍCIO/FINAL", "pilha de Si Stebbins", "Chrono". A coluna "Disposição" de
   cada questão diz o que mudou.
2. **Conferência no PDF de verdade, registrada no commit** (f1-2 D1 e canguru-2 D2: a conferência foi escrita de
   memória e estava errada). O executor abre cada PDF e escreve, no corpo do commit, uma linha por questão:
   `qN: conferida em OPM AAAA PK (Nível α); coincidências: <nenhuma | número — papel aqui / papel lá — por que ficou>`.
   Vale também quando a **resposta** ou um **valor de erro** coincide. As coincidências já conhecidas estão em cada
   questão e são o mínimo: tudo o que o executor achar a mais entra também.
3. **Cenário possível e força bruta completa:** o teste afirma o tamanho do espaço percorrido (coluna "Teste").
4. **Sem leitura alternativa:** o enunciado diz em palavras tudo o que a figura mostra ("Definições obrigatórias").
5. **Uma palavra, um sentido** (opm-1 D9/D10). Em q3, "cartão" é o objeto e "número do cartão" o valor. Em q7,
   "casa", "número", "parceiro" e "resultado" nunca se trocam.
6. **Erro previsto natural:** o valor sai da regra do erro, calculada no teste. Cada valor tem **uma** origem (opm-1 D5)
   e a `origem` descreve o raciocínio que produz aquele valor (canguru-2 D4).
7. **`reacao` genérica**, sem algarismo nem objeto da questão; `descricao` cita o número.
8. **`observacao`** = o texto da linha "Referência" de cada questão (começa com "Só a estrutura:").
9. **Desvios da ficha no formato antigo → novo → motivo** (f1-2 D3, canguru-2 D3). Toda troca em relação a esta
   ficha vai no commit, uma linha por troca: `qN <campo>: <antigo> → <novo> — <motivo>`, inclusive **ids renomeados**
   (erro, critério, nome de teste). O termo antigo é procurado com
   `grep -rni "<antigo>" banco/opm-2.json crates/olimpic-core/tests/banco_opm_2/` → vazio.
10. **Nível do 6º ano:** nada de letra no lugar de número na solução; nada de congruência como teoria (os fatos vêm
    dados).
11. **Respostas diferentes dos dados e entre os itens** (`confere_resposta_fora_dos_dados` nos itens de resposta
    inteira, menos q7 (a), cuja resposta é um número do quadro dado).
12. **`ideia` diz a ideia, e não a conta, e não afirma o que a questão não prova** (opm-1 D8).
13. **Auxiliar não se copia:** importar de `tests/comum/{aulas,banco,figuras,poligonos}.rs`; o que duas questões do
    lote usam vai para o `main.rs` do lote (previsto: `quarto_de_volta`, de q4 e q5); literal repetido vira constante.
14. **Só os arquivos do lote:** `git diff --stat` no aceite.
15. **Nomes:** só Rômulo (q3), Fausto (q5), Celeste (q6) e Valter (q7); q1, q2 e q4 não têm pessoa. Nenhum deles aparece
    em `aulas/`, em `banco/` ou nos PDFs da OPM 2020–2024 (conferido com `grep` em 2026-12-08). Proibidos: os das provas
    da OPM 2020–2024 (lista de `banco-opm-1.md`), os do `opm-1` (Iara, Olavo, Mirela), os das fichas -2 (Mila, Yuri,
    Bento, Luna, Ravi e os do `canguru-2`) e os avatares (Ana, Bruno, Clara).
16. **Números da oficial** (vale para os valores de erro também): nenhum dado, resposta ou valor de erro repete um
    número da oficial no mesmo papel, quando a regra do erro permite escolher. O que não dá para evitar é registrado
    (lição 2).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `testes_gerais_do_lote!` (braço `discursivo`, `itens = [1, 1, 2, 2, 2, 2, 3]`, `referencias`) | `crates/olimpic-core/tests/comum/banco.rs` | Uma chamada no `main.rs`: 9 testes gerais (simulado oficial com os valores aceitos pelo formato, cobertura em ordem, tópicos na ordem, referências da amostra e inéditas entre as listas, ordem de dificuldade, glifos, reações curtas e sem número, banco com o mapa, solução por item) |
| `questao_discursiva`, `itens`, `confere_item_numerico`, `confere_resposta_fora_dos_dados`, `confere_unidade`, `confere_criterios_dos_itens` (qualquer número de itens), `confere_solucao_do_item`, `mesmo_valor`, `R`, `J`, `lista_do_banco` | `tests/comum/banco.rs` | Cada `#[test]` de questão. `confere_criterios_dos_itens` com critérios de 1 ponto **é** a conferência da rubrica |
| `prova::nota::{maxima, texto_da_nota}` | `src/prova/nota.rs` | Nota máxima 18 no teste do lote |
| `Fr`, `so_um`, `numeros_do_texto`, `erros_com_valor`, `combinacoes` | `tests/comum/aulas.rs` | Contas exatas (q1, q2, q6), unicidade, erros com valor |
| `area_dobrada`, `Ponto` | `tests/comum/poligonos.rs` | q4: três pontos alinhados ⇔ área dobrada 0 |
| `figura_da`, `grade` | `tests/comum/figuras.rs` | Ler as figuras de q1 e q7 e comparar com as constantes |
| Modelo do lote 1 (doc, `ID`, `questao(n)`, `TOPICOS`, `REFERENCIAS`, duas partes) | `crates/olimpic-core/tests/banco_opm_1/` | Mesma organização, sem os testes do lote que seriam 2ª cópia (ver "Fora do escopo") |
| PDFs da OPM 2020–2023 | `/mnt/c/Olimpic/out/tmp/opm-pdfs/opmAAAA.pdf` e `.txt` (fora do git; o worktree não tem `out/`). Se sumirem: `curl -sSL -o <tmp>/opmAAAA.pdf "http://opm.mat.br/static/archive/opm_AAAA_1.pdf"` (o `onde` das fontes `opm-AAAA` do mapa) | Conferência de cada referência: `pdftotext -layout` (o bloco do Nível α vem antes do 2º "OLIMPÍADA PAULISTA"); figuras com `pdftoppm -r 70 -png -f N -l N` (a 2022 P5 está na página 4) |

## Arquivos (lista fechada)
- `banco/opm-2.json` (novo): `id` `opm-2`, `titulo` `"Simulado 2 – OPM, 6º e 7º anos"` (o mesmo travessão "–" de
  `banco/opm-1.json`), `simulado` `opm`; questões `opm-2-q1` … `opm-2-q7`, `estilo` `opm`, `valor` da tabela; referência
  `id` `ref`, `prova` `OPM`, `nivel` `Categoria do 6º ano`, **sem** `fase`, `ano` e `questao` da tabela; itens `a`, `b`,
  `c` (enunciado do item **sem** o rótulo); critérios `<item>-<nome>`, **todos de 1 ponto**.
- `crates/olimpic-core/tests/banco_opm_2/main.rs`, `parte1.rs` (q1–q4), `parte2.rs` (q5–q7), todos novos.

## Distribuição de tópicos (`TOPICOS`, conferida por `topicos_seguem_a_tabela` na ordem)
A do plano comum. União com o lote 1 (pesos × 0,4): figuras 3 (2,0); os demais 1 a 2 contra 0,4 a 1,6.

| # | Valor | Itens | Tópico | Referência (`REFERENCIAS`) |
|---|---|---|---|---|
| 1 | 2 | a | `tabelas-graficos-e-media` | 2021 P1 |
| 2 | 2 | a | `equacoes-e-balancas` | 2022 P3 |
| 3 | 3 | a, b | `divisao-e-restos` | 2020 P4 |
| 4 | 3 | a, b | `figuras-e-angulos` | 2023 P4 |
| 5 | 3 | a, b | `figuras-e-angulos` | 2022 P5 |
| 6 | 4 | a, b | `fracoes` | 2021 P6 |
| 7 | 5 | a, b, c | `logica-e-deducao` | 2020 P7 |

`REFERENCIAS: [(u16, u16); 7] = [(2021, 1), (2022, 3), (2020, 4), (2023, 4), (2022, 5), (2021, 6), (2020, 7)]`. Todas
estão na amostra do tópico e nenhuma está em `aulas/` nem em `banco/` (conferido em 2026-12-08). Os números de questão
1, 3, 4, 4, 5, 6, 7 não decrescem. `VALORES: [u32; 7] = [2, 2, 3, 3, 3, 4, 5]` (capa da OPM 2021), soma 22, nota máxima
3 + 3 + 3 + 4 + 5 = 18.

## Rubrica do lote
É a regra do `opm-1`: **todo critério vale 1 ponto**. Item com resposta final = critério `<item>-resposta` (tipo
`resposta`) + uma justificativa (2 pontos). Item só de justificativa = 1 critério (1 ponto). São **13** itens, **9** com
resposta numérica. Os **4** sem resposta são `opm-2-q3/b`, `opm-2-q4/b`, `opm-2-q5/b` e `opm-2-q7/c` (provas).
Unidades: q1/a `pontos`, q2/a `carros`, q4/a `graus`, q5/a `graus`; os outros itens não têm unidade.

## Questões
Notação: `resp` = resposta final; `erros` = valores errados (`resposta.numerica.erros`) com o id e a regra; critérios
`id [erro]`, todos de 1 ponto. Enunciado, solução, `ideia` e os textos dos erros (`tipo`, `descricao` com o número,
`origem`, `reacao` genérica) o executor escreve com palavras próprias, a partir destes dados. Todo erro listado é usado
por um valor ou por um critério.

### q1 — `tabelas-graficos-e-media` — ref. OPM 2021 P1 — valor 2 (sem personagem)
- **Referência (observacao):** "Só a estrutura: uma tabela com as quantidades de três tipos de prêmio de cada
  participante; cada tipo vale um peso, a pontuação é a soma ponderada, e classificar pela pontuação dividida por outra
  coluna da tabela muda o vencedor."
- **Dados:** no concurso de leitura da escola, cada livro lido vale pontos para a turma: **fino 3**, **médio 5**,
  **grosso 9**. Vence a turma com mais **pontos por aluno** (os pontos da turma divididos pelo número de alunos dela).
  Tabela (figura, colunas alinhadas, até 40 colunas): `Turma Finos Médios Grossos Alunos` / `6º A 24 3 25 24` /
  `6º B 25 24 29 24` / `6º C 3 24 29 15`. O enunciado repete cada linha em palavras.
- **(a)** Quantos pontos por aluno tem a turma vencedora? — `resp` 26, `unidade` `pontos`; `erros` 19
  `e-fica-com-o-total` (escolhe a turma com mais pontos no total, o 6º B, 456 ÷ 24), 13 `e-menor-e-melhor` (escolhe a
  turma com menos pontos por aluno, como se fosse a classificação "menor é melhor"). Critérios: `a-resposta`,
  `a-contas [e-fica-com-o-total]` (pontos 312, 456 e 390; por aluno 13, 19 e 26; vence o 6º C, que não tem o maior
  total).
- **Definições obrigatórias:** "pontos por aluno"; "vence quem tem mais" (dito com essas palavras).
- **Disposição:** a oficial é um quadro de medalhas olímpicas com pesos 4, 2 e 1, divide **população por ponto** e o
  **menor** vence, e pede pontuação, população por ponto, PIB por ponto e renda por ponto. Aqui são livros lidos por
  turmas, pesos 3, 5 e 9, divide **pontos por aluno**, o **maior** vence, e há um item só.
- **Teste:** percorre as 3 turmas (`assert_eq!(3, …)`), calcula os pontos (soma ponderada) e a razão com `Fr`. Só o
  6º C tem a maior razão (`so_um`), e ela não é a turma de maior total. 2º caminho: comparação cruzada sem divisão
  (390 × 24 > 456 × 15 e 390 × 24 > 312 × 15). A figura do JSON (`grade`) tem os números das constantes. Erros pelas
  regras.
- **Números da oficial evitados:** pesos 4, 2, 1; medalhas da oficial (39, 41, 33, 7, 6, 8, 27, 14, 17…); 271.
  **Coincidência a registrar:** três participantes na tabela de dados (a oficial também tem três países), estrutural.

### q2 — `equacoes-e-balancas` — ref. OPM 2022 P3 — valor 2 (sem personagem)
- **Referência:** "Só a estrutura: carros vão de um ponto a outro por dois caminhos, cada um com um trecho de tempo
  fixo e outro cujo tempo cresce com o número de carros; os motoristas se dividem até os dois caminhos levarem o mesmo
  tempo, e a divisão sai de igualar os dois tempos."
- **Dados:** toda manhã, **480** carros por hora vão do bairro Alto ao Centro, por um de dois caminhos. **Pela ponte:**
  uma estrada de **15** minutos e depois a ponte, em que cada carro leva **1 minuto para cada 25 carros** que passam por
  ela naquela hora (exemplo: com 50 carros por hora, 2 minutos). **Pelo túnel:** o túnel, com **1 minuto para cada 20
  carros** que passam por ele naquela hora, e depois uma avenida de **18** minutos. Os motoristas se dividem até que os
  dois caminhos levem exatamente o mesmo tempo (nenhum ganha trocando de caminho).
- **(a)** Quantos carros por hora passam pela ponte? — `resp` 300, `unidade` `carros`; `erros` 240 `e-divide-ao-meio`
  (480 ÷ 2), 180 `e-troca-os-caminhos` (dá os carros do túnel). Critérios: `a-resposta`,
  `a-iguala [e-divide-ao-meio]` (com 300 na ponte, 15 + 12 = 27 minutos; com 180 no túnel, 9 + 18 = 27; e é a única
  divisão: cada carro que passa do túnel para a ponte aumenta um tempo e diminui o outro).
- **Definições obrigatórias:** "1 minuto para cada 25 carros" (com o exemplo); "os dois caminhos levam o mesmo tempo";
  todo carro usa um dos dois caminhos.
- **Disposição:** a oficial tem dois caminhos simétricos (45 minutos e n ÷ 100), 4000 carros, pede o tempo com todos
  por A, a divisão (que dá a metade) e depois a nova via (o paradoxo). Aqui os caminhos são desiguais, a ordem dos
  trechos troca de um caminho para o outro, a divisão **não** é a metade e não há via nova.
- **Teste:** percorre a quantidade pela ponte de 0 a 480 (481 casos, `assert_eq!`) com `Fr`: exatamente um caso iguala
  os tempos (300, com 27 minutos). 2º caminho: com todos no túnel a diferença é 18 + 24 − 15 = 27 minutos, e cada carro
  que passa para a ponte a diminui em 1/25 + 1/20 = 9/100 de minuto: 27 ÷ 9/100 = 300. Erros: 480 ÷ 2; 480 − 300.
- **Números da oficial evitados:** 4000, 45, 100, 10, 51, 3500, 2000. **Coincidência a registrar:** o item pergunta,
  como o (b) oficial, quantos carros vão por um dos caminhos. Ficou porque é a pergunta da estrutura; aqui a resposta
  não é a metade.

### q3 — `divisao-e-restos` — ref. OPM 2020 P4 — valor 3 (Rômulo)
- **Referência:** "Só a estrutura: cartões numerados postos em fila somando sempre o mesmo número e tirando o total
  quando a conta passa dele; o número de uma posição sai do resto da divisão, e o pulo e o total não podem ter divisor
  comum para todos os cartões aparecerem."
- **Dados:** Rômulo tem 15 cartões numerados de 1 a 15 e monta uma pilha, de cima para baixo. O cartão de cima é o 2.
  Cada cartão seguinte tem o número do anterior **mais 4**, e se a conta passar de 15, tira 15. Os cinco de cima são 2, 6,
  10, 14 e 3, e assim ele usa os 15 cartões.
- **(a)** Qual é o número do 13º cartão, contando de cima? — `resp` 5; `erros` 35 `e-tira-so-uma-vez` (2 + 12 × 4 = 50 e
  tira 15 uma vez só), 9 `e-conta-13-pulos` (2 + 13 × 4 = 54 e tira 45). Critérios: `a-resposta`,
  `a-resto [e-conta-13-pulos]` (do 1º ao 13º são 12 pulos de 4: 2 + 48 = 50; tirando 15 três vezes, 50 − 45 = 5).
- **(b)** Com cartões de 1 a 18 e pulos de 4, mostre que Rômulo não consegue montar a pilha com todos os cartões, seja
  qual for o cartão de cima. — **sem** `resposta`. Critério: `b-paridade [e-tenta-um-comeco]` (somar 4 e tirar 18 não
  mudam se o número é par ou ímpar; todos os cartões da pilha têm a paridade do de cima, e os 9 da outra paridade nunca
  entram; vale para qualquer cartão de cima, e não só para um).
- **Definições obrigatórias:** "13º cartão" (o de cima é o 1º); "mais 4, e se passar de 15, tira 15" (com o exemplo
  14 → 3); em (b), "não consegue" = em algum momento o próximo número é de um cartão já usado.
- **Disposição:** a oficial é um baralho de 52 cartas com naipes, soma 3 e tira 13, pede as 4 cartas seguintes, a
  anterior e a seguinte de duas cartas, a impossibilidade com 12 e os valores de n que funcionam. Aqui são 15 cartões
  sem naipe, pulo de 4, pede a carta de uma posição distante (resto) e a impossibilidade com 18 (paridade).
- **Teste:** (a) simula a pilha (os 15 números distintos, `assert_eq!`) e lê o 13º; 2º caminho
  `(2 + 12 × 4 − 1) % 15 + 1`. (b) Percorre os 18 cartões de cima possíveis (`assert_eq!(18, …)`): a sequência de 18
  passos tem só 9 números diferentes, todos com a paridade do de cima. Erros: 50 − 15; `(2 + 13 × 4 − 1) % 15 + 1`.
- **Números da oficial evitados:** 52, soma 3, total 13, 12 e pulo 3 do (c). **Coincidências a registrar:** (1) "13º"
  é posição aqui; lá 13 é o valor do rei e o total de cada naipe; (2) os valores 1 a 15 dos cartões incluem os valores de
  carta 1 a 13 da oficial (inevitável), e a resposta 5 é o valor do "5 de espadas" do (b1) oficial, em outro papel
  (carta perguntada lá, carta achada aqui); (3) o (b) é uma impossibilidade com outro total, como o (c) oficial
  (estrutural; outro total, outro pulo, outra prova).

### q4 — `figuras-e-angulos` — ref. OPM 2023 P4 — valor 3 (sem personagem)
- **Referência:** "Só a estrutura: quadrados construídos por fora sobre os lados de um quadrilátero; os centros desses
  quadrados formam um quadrado, o que se prova somando ângulos nos vértices e usando as diagonais dos quadrados."
- **Dados:** retângulo ABCD com AB = 6 cm (lado de baixo) e BC = 2 cm; A embaixo à esquerda, B embaixo à direita, C em
  cima à direita, D em cima à esquerda. Sobre cada lado, **por fora** do retângulo, desenha-se o quadrado que tem esse
  lado. X é o centro do quadrado de AB (embaixo), Y o do quadrado de BC (à direita), Z o de CD (em cima), W o de DA (à
  esquerda). Fatos dados no enunciado: o centro de um quadrado é o ponto em que as duas diagonais se cortam; as
  diagonais de um quadrado têm o mesmo comprimento, cortam-se ao meio e formam ângulo reto; cada diagonal divide os
  ângulos retos das suas pontas em dois ângulos de 45 graus. Figura do executor (opcional, até 40 colunas). O enunciado
  **não** escreve o número 180.
- **(a)** Quanto mede o ângulo XBY? — `resp` 180, `unidade` `graus`; `erros` 90 `e-so-o-retangulo` (dá só o ângulo do
  retângulo em B), 135 `e-esquece-um-quadrado` (soma 45 e 90, esquecendo o outro quadrado). Critérios: `a-resposta`,
  `a-soma [e-esquece-um-quadrado]` (XBA = 45, ABC = 90 e CBY = 45: 180; X, B e Y estão alinhados).
- **(b)** Mostre que os quatro ângulos do quadrilátero XYZW são retos. — **sem** `resposta`. Critério:
  `b-diagonais [e-mede-no-desenho]` (pelo item (a), a reta XY passa por B e a reta YZ passa por C; o ângulo XYZ é o
  ângulo BYC entre as duas diagonais do quadrado de BC, que é reto; o mesmo vale em Z, W e X; não basta medir na
  figura).
- **Definições obrigatórias:** posição dos quatro vértices; "por fora"; "centro"; "ângulo XBY" = o ângulo de vértice B
  entre BX e BY.
- **Disposição:** a oficial é um quadrilátero qualquer com dois quadrados e dois paralelogramos, pede igualdades de
  lados e ângulos, triângulos congruentes, o ângulo reto e a conclusão. Aqui é um retângulo com quatro quadrados, o (a)
  pede uma medida de ângulo (um ângulo raso) e só o (b) pede prova.
- **Teste:** coordenadas inteiras A (0, 0), B (6, 0), C (6, 2), D (0, 2), X (3, −3), Y (7, 1), Z (3, 5), W (−1, 1). X e Y
  saem do **giro de um quarto de volta** (`quarto_de_volta`, no `main.rs`) do lado em torno do meio dele. Percorre os
  retângulos de lados pares 2 a 20 por 2 a 20 (100 casos, `assert_eq!`): em todos, `area_dobrada([X, B, Y]) == 0` com B
  entre X e Y (alinhados); BX e BY têm `|dx| = |dy|` (direção de 45 graus com os lados); e em cada vértice de XYZW um lado
  é o giro de um quarto de volta do outro (ângulo reto). A resposta é `mesmo_valor` de 45 + 90 + 45 sobre os 100 casos.
  Erros: 90; 45 + 90.
- **Números da oficial evitados:** 1825, 2016. **Coincidências a registrar:** 180 é a resposta aqui e, na oficial, o
  limite dos ângulos internos (outro papel); o 90 (valor de erro aqui) está nas condições da oficial e no item (d) dela,
  "∠WXY = 90°"; o (b) daqui pede ângulos retos como o (d) oficial (é a conclusão da estrutura).

### q5 — `figuras-e-angulos` — ref. OPM 2022 P5 — valor 3 (Fausto)
- **Referência:** "Só a estrutura: um quadrado inclinado e triângulos retângulos formados com retas paralelas aos lados
  de baixo; os ângulos mostram que os triângulos são iguais, e as medidas passam de um triângulo para o outro."
- **Dados:** Fausto encosta um quadro quadrado ABCD numa prateleira reta, de modo que só o vértice A toque a prateleira.
  B fica acima dela, à direita de A; D fica acima, à esquerda de A; C é o vértice mais alto. O lado AB faz **34 graus** com
  a prateleira. P é o ponto da prateleira bem embaixo de B e Q o ponto bem embaixo de D (BP e DQ são perpendiculares à
  prateleira). Fatos dados: os ângulos de um triângulo somam 180 graus; os ângulos que ficam de um mesmo lado de uma
  reta, em volta de um ponto dela, também somam 180 graus; dois triângulos retângulos com o lado maior igual e os mesmos
  ângulos são iguais (os lados opostos a ângulos iguais medem o mesmo).
- **(a)** Quanto mede o ângulo DAQ, entre o lado AD e a prateleira? — `resp` 56, `unidade` `graus`; `erros` 34
  `e-acha-iguais` (acha que os dois lados fazem o mesmo ângulo com a prateleira), 146 `e-esquece-o-angulo-reto`
  (180 − 34). Critérios: `a-resposta`, `a-reta [e-esquece-o-angulo-reto]` (em A, do lado de cima da prateleira:
  34 + 90 + DAQ = 180, logo 56).
- **(b)** Mostre que AP mede o mesmo que DQ. — **sem** `resposta`. Critério: `b-triangulos [e-um-angulo-so]` (no
  triângulo APB o ângulo em B mede 180 − 90 − 34 = 56, igual a DAQ; APB e DQA são retângulos, têm o lado maior igual
  (AB = AD) e os mesmos ângulos, então são iguais; AP e DQ ficam opostos aos ângulos de 56 graus; o ângulo reto sozinho
  não basta).
- **Definições obrigatórias:** "só o vértice A toca"; "bem embaixo" (perpendicular); quais vértices ficam à esquerda e
  à direita; "lado maior" do triângulo retângulo (o oposto ao ângulo reto).
- **Disposição:** a oficial tem um quadrado central de área 4, quatro quadrados em volta com vértices comuns, retas
  auxiliares e pede o lado, igualdades de ângulos, três congruências, um segmento 4 − y e o comprimento x. Aqui há um
  quadrado só, apoiado numa reta, pede um ângulo e uma igualdade de segmentos.
- **Teste:** (a) 180 − 90 − 34 = 56 com as constantes; 2º caminho: o ângulo em B de APB, 180 − 90 − 34, é o mesmo.
  (b) Percorre os quadrados de vértices inteiros apoiados em A = (0, 0), com B = (u, v), u e v de 1 a 12 (144 casos,
  `assert_eq!`), e D = `quarto_de_volta(B)` = (−v, u). Em todos, P = (u, 0) e Q = (−v, 0), AP = u = altura de D e
  AQ = v = altura de B: os triângulos APB e DQA têm os mesmos catetos. Erros: 34; 180 − 34.
- **Números da oficial evitados:** área 4, x, y, 4 − y. **Coincidência a registrar:** a igualdade de triângulos
  retângulos pelo giro do quadrado é a mesma ideia da oficial (estrutura); nenhum número coincide.

### q6 — `fracoes` — ref. OPM 2021 P6 — valor 4 (Celeste)
- **Referência:** "Só a estrutura: escrever duas vezes seguidas os algarismos do numerador e os do denominador é
  multiplicar cada um por 11, 101 ou 1001, conforme o número de algarismos; comparar a fração nova com a antiga é
  multiplicar pela fração desses fatores."
- **Dados:** Celeste chama de **gêmea** de uma fração a fração que se obtém escrevendo duas vezes seguidas os algarismos
  do numerador e duas vezes seguidas os do denominador. Exemplos do enunciado: a gêmea de 27/38 é 2727/3838, que é igual
  a 27/38; a gêmea de 4/13 é 44/1313.
- **(a)** Por qual fração é preciso multiplicar 4/13 para obter a gêmea dela? — `resp` 11/101; `erros` 1
  `e-gemea-e-igual` (acha que a gêmea é sempre igual à fração, como no exemplo 27/38), 101/11 `e-inverte-os-fatores`.
  Critérios: `a-resposta`, `a-fatores [e-gemea-e-igual]` (44 = 4 × 11 e 1313 = 13 × 101; os fatores são diferentes
  porque 4 tem um algarismo e 13 tem dois; 44/1313 = 4/13 × 11/101).
- **(b)** Quantas frações com numerador de dois algarismos e denominador de um algarismo têm a gêmea igual a um número
  inteiro? Frações escritas de jeitos diferentes contam separadas, mesmo que valham o mesmo número (33/3 e 11/1 são
  duas). — `resp` 23; `erros` 81 `e-so-olha-o-numerador` (conta todo numerador múltiplo de 11, com qualquer
  denominador: 9 × 9), 9 `e-conta-os-valores` (conta os números inteiros diferentes que as gêmeas dão, e não as
  frações). Critérios: `b-resposta`, `b-divisor [e-so-olha-o-numerador]` (a gêmea é a fração vezes 101/11; como 101 não
  é múltiplo de 11 nem de 2 a 9, ela só é inteira se o numerador for múltiplo de 11 vezes o denominador; por
  denominador: 9 + 4 + 3 + 2 + 1 + 1 + 1 + 1 + 1 = 23).
- **Definições obrigatórias:** "gêmea" (com os dois exemplos); "numerador de dois algarismos" (de 10 a 99);
  "denominador de um algarismo" (de 1 a 9); a regra de contagem do (b).
- **Disposição:** a oficial define "quadradobrado" (o quadrado da fração igual à fração repetida), mostra o fator 1/91,
  pede provas com 1/91, 101/1000001, x³ + 1 e a infinidade. Aqui não há quadrado nem 1/91: o (a) pede o fator e o (b)
  conta frações.
- **Teste:** a gêmea é montada repetindo o texto dos algarismos (`format!("{a}{a}")`). (a) `Fr(44, 1313) / Fr(4, 13)`
  = 11/101 e as fatorações 44 = 4 × 11, 1313 = 13 × 101. (b) Percorre as 90 × 9 = 810 frações (`assert_eq!`) e conta
  23 com gêmea inteira, com 9 valores inteiros diferentes. 2º caminho: soma, por denominador, os múltiplos de 11 vezes ele
  entre 10 e 99. Erros: 81 (numeradores múltiplos de 11 vezes 9 denominadores); 9; 1; 101/11. `confere_resposta_fora_dos_dados`
  só no (b).
- **Números da oficial evitados:** 91, 182, 123, 1001, 1000001, 9901. **Coincidência a registrar:** os fatores 11 e 101
  da resposta do (a) aparecem na oficial (11/1001 e 101/1000001), no mesmo papel de "fator que repete algarismos".
  Ficou porque repetir um algarismo é multiplicar por 11 e repetir dois é multiplicar por 101 (é a estrutura).

### q7 — `logica-e-deducao` — ref. OPM 2020 P7 — valor 5 (Valter)
- **Referência:** "Só a estrutura: um quadro de números percorrido inteiro, sempre de uma casa para uma vizinha, em que
  cada número é o resultado de uma conta com os dois anteriores; os cantos e os números que nenhuma conta com os vizinhos
  produz decidem o papel de cada número e o caminho."
- **Dados:** Valter inventou um jogo num quadro de 3 linhas e 5 colunas (figura, números alinhados à direita, a
  largada entre colchetes): `31  13  18  12  30` / `5   4  41  10   6` / `45 [ 9] 51  15  36`. O enunciado diz em
  palavras as três linhas, de cima para baixo, e que a **largada** é o 9 (linha de baixo, 2ª coluna). Regra: ligar os 15
  números com uma linha que passa **uma vez** por cada casa, sempre de uma casa para uma **vizinha** (lado ou canto em
  comum). O 1º número (a largada) e o 2º fazem uma conta (+, −, × ou ÷, nessa ordem: o 1º antes do sinal) cujo resultado
  inteiro e positivo é o 3º; o 3º e o 4º fazem a conta seguinte, que dá o 5º; e assim até o 15º. O 2º número de cada
  conta é o **parceiro**; o número que sai de uma conta é um **resultado**; a largada não é nem parceiro nem resultado.
- **(a)** Qual é o último número da linha? — `resp` 31; `erros` 51 `e-o-maior-fecha` (acha que a linha termina no maior
  número do quadro). Critérios: `a-resposta`, `a-caminho [e-o-maior-fecha]` (mostra a linha inteira: 9 × 5 = 45,
  45 − 4 = 41, 41 + 10 = 51, 51 − 15 = 36, 36 − 6 = 30, 30 − 12 = 18, 18 + 13 = 31).
- **(b)** Qual é a soma dos sete resultados? — `resp` 252; `erros` 261 `e-largada-e-resultado` (soma também o 9 da
  largada), 65 `e-soma-os-parceiros` (soma os sete parceiros). Critérios: `b-resposta`,
  `b-papeis [e-largada-e-resultado]` (os resultados são 45, 41, 51, 36, 30, 18 e 31; a largada não é resultado).
- **(c)** Mostre que o 31 não pode ser parceiro. — **sem** `resposta`. Critério: `c-canto [e-testa-uma-conta]` (o 31
  está num canto e os vizinhos dele são 13, 5 e 4; se fosse parceiro, o número antes dele e o resultado seriam dois
  desses vizinhos; somar 31 ou multiplicar por 31 passa de todos eles, e tirar 31 ou dividir por 31 não dá inteiro
  positivo; é preciso testar as quatro contas).
- **Definições obrigatórias:** "vizinha" (lado ou canto); "uma vez por cada casa"; a ordem da conta (o número de antes
  vem antes do sinal); "parceiro", "resultado", "largada".
- **Disposição:** a oficial é um quadro 5 × 5 com dois exemplos e uma explicação longa de estratégia, e pede provas
  sobre o 28, o 60 e o 6 e depois a solução. Aqui o quadro é 3 × 5, sem exemplo resolvido, o (a) e o (b) pedem números da
  solução e só o (c) é prova.
- **Teste:** lê a figura do JSON (`grade`) e confere os 15 números e a largada contra a constante `QUADRO`. Percorre
  **todos** os caminhos que passam uma vez por casa a partir da largada (4410, `assert_eq!`) e confere a regra em cada
  um: exatamente 1 a cumpre (`so_um`). (a) último 31; (b) soma das posições 3, 5, …, 15 = 252. 2º caminho: a busca que
  corta pela regra a cada conta acha o mesmo caminho em 18 passos de busca (`assert_eq!`). (c) Para os 6 pares ordenados
  de vizinhos do 31, nenhuma das 4 contas dá o outro. Erros: o maior do quadro (51); 252 + 9; soma dos parceiros (65).
  Sem `confere_resposta_fora_dos_dados` no (a), porque o 31 está no quadro dado.
- **Números da oficial evitados:** nenhuma das 12 contas da solução oficial (54 ÷ 2 = 27, …, 4 × 8 = 32, …, 40 ÷ 4 = 10)
  aparece aqui (conferido). **Coincidências a registrar:** (1) números pequenos do quadro (4, 5, 6, 9, 10, 12, 18) aparecem
  nos quadros oficiais, em outras casas e outras contas; (2) o (c) é do mesmo tipo do (a) oficial (provar que um número
  de canto não é o 2º de uma conta). Ficou porque é a dedução que a estrutura ensina; o número, a posição e a ordem dos
  itens mudaram.

## Passos
1. **As 7 questões** — arquivo: `banco/opm-2.json`. A seção "Questões" é a fonte: dados, respostas, erros (ids e
   valores), critérios (ids e erros), unidades. Enunciados com palavras próprias, com as "Definições obrigatórias" e com
   personagem, objeto e ordem das frases diferentes da oficial (lição 1). `solucao` em passos curtos, cada um começando com
   "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item com resposta cita a resposta. `ideia`: uma frase. Figuras de
   q1 e q7 com até 40 colunas; a de q4, se houver, também.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, valores crescentes de 2 a
     6, soma dos critérios = valor, critério `resposta` ⇔ `resposta`, erros usados, ids únicos entre listas). Sem o JSON,
     `lista_do_banco("opm-2")` falha.
2. **Testes do lote** — arquivos: `tests/banco_opm_2/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs`, no molde de `banco_opm_1/main.rs`: doc no topo (o que o lote prova), `#[path = "../comum/mod.rs"] mod
     comum;`, `mod parte1; mod parte2;`, `const ID: &str = "opm-2";`, `pub fn questao(n) -> Questao`
     (`questao_discursiva(ID, n)`), `const VALORES`, `const TOPICOS: [(&str, usize); 7]` e `const REFERENCIAS` (tabela
     acima, na ordem), `testes_gerais_do_lote!(discursivo: ID, Estilo::Opm, TOPICOS, itens = [1, 1, 2, 2, 2, 2, 3],
     referencias = REFERENCIAS);`.
   - `pub fn quarto_de_volta(v: Ponto) -> Ponto` (`(x, y)` → `(−y, x)`), com doc: usado por q4 e q5. `Ponto` vem de
     `comum::poligonos`.
   - Um teste do lote, `valores_e_nota_do_lote` (só dados do lote, sem copiar o `opm-1`): valores == `VALORES`; soma
     22; `texto_da_nota(&maxima(Estilo::Opm.formato().nota, &valores, false)) == "18"`; os itens sem `resposta` são
     exatamente `[q3/b, q4/b, q5/b, q7/c]` (um `filter` sobre `itens(q)`), e os com resposta são 9.
   - A rubrica de 1 ponto por critério é conferida em cada teste de questão por `confere_criterios_dos_itens(&q,
     &[("a", &[("a-resposta", R, 1, None), ("a-contas", J, 1, Some("e-fica-com-o-total"))]), …])`, que exige ids,
     tipos, pontos e erros exatos. As unidades são conferidas por `confere_unidade`.
   - `parte1.rs`: `q1_concurso_de_leitura`, `q2_ponte_e_tunel`, `q3_pilha_de_cartoes`, `q4_quadrados_nos_lados`.
     `parte2.rs`: `q5_quadro_na_prateleira`, `q6_fracao_gemea`, `q7_quadro_de_contas`. Cada teste guarda os dados (ou
     lê a figura), faz a força bruta da coluna "Teste" **afirmando o tamanho do espaço**, refaz cada resposta pelo 2º
     caminho, calcula cada valor de erro pela regra e chama `confere_item_numerico` (resposta, erros do item, dados
     citados no enunciado), `confere_resposta_fora_dos_dados` (itens de resposta inteira, menos q7 (a)),
     `confere_criterios_dos_itens` e `confere_solucao_do_item` com as contas-chave montadas por `format!` (ex.: q2
     `"15 + 12 = 27"`, q3 `"50 − 45 = 5"`, q7 (b) `"252"`).
   - Literais repetidos viram constantes (`CARTOES = 15`, `PULO = 4`, `ANGULO = 34` etc.).
   - Teste: `cargo test -p olimpic-core --test banco_opm_2` → 17 passed (9 da macro + `valores_e_nota_do_lote` + 7).
     Com um valor de erro trocado no JSON, falha o teste da questão; com um critério de 2 pontos, falham a validação (soma)
     e a tabela de critérios.
3. **Conferência final e commit** no branch `feat/banco-opm-2`.
   - Abrir cada PDF (não de memória) e escrever a linha da lição 2 de cada questão no corpo do commit, com as
     coincidências listadas aqui e as que o executor achar.
   - Ler cada `reacao` contra cada item e critério que aponta o erro.
   - Escrever a seção "Desvios da ficha" (lição 9), com o `grep` de cada termo antigo vazio. Sem desvio, escrever
     "Desvios da ficha: nenhum".

## Paralelismo
Roda em paralelo com `banco-obm-2` (onda 10) e com `banco-obmep-f2-2` (onda 9, em execução), cada um no seu worktree,
com arquivos disjuntos:
- `../Olimpic-wt/banco-opm-2`: `banco/opm-2.json`, `crates/olimpic-core/tests/banco_opm_2/`.
- `../Olimpic-wt/banco-obm-2`: `banco/obm-2.json`, `crates/olimpic-core/tests/banco_obm_2/`.
- `../Olimpic-wt/banco-obmep-f2-2`: `banco/obmep-f2-2.json`, `crates/olimpic-core/tests/banco_obmep_f2_2/`.

São três agentes pesados e o limite é 2 (`CLAUDE.md`). Enquanto `banco-obmep-f2-2` roda, só um dos dois lotes da onda 10
trabalha; o outro espera a vaga (`scripts/resources.sh --wait`). Sugestão: `banco-opm-2` primeiro, pela ordem de merge.

## Ordem de merge
feat/banco-obmep-f2-2 → feat/banco-opm-2 → feat/banco-obm-2

Os três não dependem um do outro: quem passar primeiro pelo crítico e pelo portão pode mergear primeiro. Quem vier depois
de outro merge faz `git merge main` no worktree e roda `scripts/wt.sh gate` de novo (a referência inédita passa a ser
conferida contra as listas novas).

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_opm_2` → 17 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_opm_1` → 18 passed (o mesmo de antes; a referência inédita entre listas
      passa dos dois lados).
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas --test prova_discursiva` → passa
      (`todo_simulado_discursivo_embutido_abre` abre o `opm-2` com nota máxima 18 e nota 0 em branco).
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa sem
      mexer no app (o simulado novo aparece na escolha; `abrir_simulado` já rola até o item da lista; glifos do banco).
- [ ] `python3 -c "import json;l=json.load(open('banco/opm-2.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),[x['valor'] for x in q],len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']),{c['pontos'] for i in its for c in i['criterios']},[x['topico'] for x in q],[(x['referencia']['ano'],x['referencia']['questao']) for x in q])"`
      → `opm 7 [2, 2, 3, 3, 3, 4, 5] 13 9 22 {1}`, os 7 tópicos na ordem da tabela e as 7 referências de `REFERENCIAS`.
- [ ] `python3 -c "import json;l=json.load(open('banco/opm-2.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `grep -cE "Rômulo|Fausto|Celeste|Valter" banco/opm-2.json` → maior que 0, e
      `grep -cwE "Iara|Olavo|Mirela|Mila|Yuri|Bento|Luna|Ravi|Ana|Bruno|Clara|Catriona|Diego|Robert|James|François" banco/opm-2.json` → 0.
- [ ] `grep -ciE "n[uú]mero do meio|quadradobrado|equil[ií]brio|Stebbins|Chrono" banco/opm-2.json` → 0.
- [ ] `git diff --stat main...HEAD` → só `banco/opm-2.json` e `crates/olimpic-core/tests/banco_opm_2/`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 7 questões e a seção "Desvios da ficha".
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF (bloco do Nível α), confirma estrutura,
      ausência de cópia (frases, ordem das frases e dos itens, termos), cenário possível, leitura única, nível de 6º ano,
      que cada valor de erro sai da origem descrita e que a rubrica é de 1 ponto por critério.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Número da oficial no mesmo papel (q3 "13º" e "5", q4 "90", q6 "11" e "101") | certa nesses | Coincidências listadas, com o motivo; linha no commit; o crítico decide se pede troca |
| Executor copia `itens_e_rubrica_do_lote`/`corrigir` do `opm-1` (2ª cópia sem poder extrair) | média | "Fora do escopo" e passo 2: rubrica pelas tabelas de critérios de cada questão; nota máxima por `maxima` numa linha |
| q4 (a) parece "conta pronta" (45 + 90 + 45) | média | É o item de 2 pontos de uma questão de 3, no nível da OPM; o (b) usa o (a) para a prova; o teste mostra que vale para 100 retângulos |
| q5 parecida com a q2 do `opm-1` (triângulos retângulos iguais num quadrado) | média | Aqui o quadrado está apoiado numa reta, o (a) é um ângulo com a reta e o (b) transfere um segmento; a `observacao` descreve isso. O crítico compara |
| q6 (b) lido como "valores diferentes" | média | A regra de contagem vem no enunciado com o exemplo 33/3 e 11/1; o erro `e-conta-os-valores` cobre a outra leitura |
| q7 com outra linha válida que o executor não viu | baixa | O teste percorre os 4410 caminhos e exige exatamente 1 |
| Três agentes pesados ao mesmo tempo | média | Só um lote da onda 10 roda enquanto `banco-obmep-f2-2` roda (seção "Paralelismo") |

## Ressalvas pendentes afetadas
Nenhuma (o lote não toca `tests/comum/` nem as pastas `aulas_*`).
