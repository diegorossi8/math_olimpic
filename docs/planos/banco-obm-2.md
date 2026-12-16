# Plano: banco-obm-2

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 10 de `docs/planos/banco-lotes-2.md`: simulado 2 da OBM
Nível 1 — 5 problemas discursivos originais de 50 pontos, com itens (a), (b) e (c) de 10, 20 e 20 pontos, critérios,
resposta final conferível, erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo   **Data:** 2026-12-08

Este plano segue o plano comum `docs/planos/banco-lotes-2.md` (referências, lista fechada de arquivos, aceite padrão e
lições 1 a 15) e o plano-mestre `docs/planos/banco-e-simulados.md` ("O que toda questão do banco precisa ter", inclusive
**Discursivas**). O modelo é o lote 1 do mesmo estilo, `docs/planos/banco-obm-1.md`, e o que ficou no `main`:
`banco/obm-1.json` e `crates/olimpic-core/tests/banco_obm_1/`. A macro `testes_gerais_do_lote!` já está no `main`
(`tests/comum/banco.rs`). Depende de `mapa-amostra-obm`, **já no `main`** (e772952): o mapa tem agora a OBM 2018–2026
Nível 1, com 45 questões, 23 delas livres. **Não depende** de `banco-obmep-f2-2` (em execução) nem de `banco-opm-2`. O
worktree sai do `main` de hoje.

Todas as contas desta ficha foram refeitas por força bruta em Python pelo planejador em 2026-12-08 (scripts fora do
repositório). As 5 questões oficiais citadas foram lidas nos PDFs.

## Objetivo
`banco/obm-2.json` passa a ter o segundo simulado completo e válido da OBM Nível 1 (`"simulado": "obm"`, 5 questões de 50
pontos, 3 itens cada, referências em ordem não decrescente), com cada resposta, valor de erro e critério conferido por
teste. O aluno ganha um segundo simulado da OBM para escolher na sala de prova.

## Fora do escopo
- Qualquer arquivo fora da lista fechada: `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros
  `banco/*.json`, `curriculo/`. Se faltar auxiliar em `comum`, o executor para e devolve ao orquestrador.
- Trocar referência. Só valem as reservas da seção "Referências", com o motivo no commit.
- Itens cuja resposta é desenho, lista ou frase: ficam **sem** `resposta` (só critérios de justificativa). Múltipla
  escolha dentro de item não é usada.
- Conteúdo acima do 6º ano (letra no lugar de número, Pitágoras, semelhança, potência escrita com expoente: escreva
  "2 × 2 × … × 2").
- Números com 4 ou mais algarismos como resposta (o `1008` da q3 aparece só na solução, como conta).

## Lições dos críticos que valem para este lote
As 15 do plano comum, com o que pesou nas rodadas recentes (`out/critic/banco-obm-1-1.json`,
`banco-obmep-f1-2-*.json`, `banco-canguru-2-*.json`, `banco-opm-1-*.json`):
1. **Original de verdade** (f1-2 D2, canguru-2 D1, obm-1 D7). Trocar o contexto, os personagens **e** a ordem das
   frases. Nenhuma frase da oficial, nem parafraseada termo a termo. Termos próprios da oficial ficam proibidos:
   "arrumadinho caótico", "cartela", "pirâmide", "terreno", "gramado", "muro". A coluna "Disposição" de cada questão
   diz o que mudou.
2. **Conferência no PDF de verdade, registrada no commit** (f1-2 D1 e canguru-2 D2: a conferência foi escrita de
   memória e estava errada). O executor abre cada PDF e escreve, no corpo do commit, uma linha por questão:
   `qN: conferida em OBM AAAA QK (Nível 1); coincidências: <nenhuma | número — papel aqui / papel lá — por que ficou>`.
   Vale também quando a **resposta** ou um **valor de erro** coincide. As coincidências já conhecidas estão em cada
   questão e são o mínimo: tudo o que o executor achar a mais entra também.
3. **Cenário possível e força bruta completa:** o teste afirma o tamanho do espaço percorrido (coluna "Teste").
4. **Sem leitura alternativa** (obm-1 D3/D4): o enunciado diz em palavras tudo o que a figura mostra ("Definições
   obrigatórias").
5. **Uma palavra, um sentido** (obm-1 D2). Em q4, "lugar" é a posição e "livro" o objeto. Em q5, "número" é sempre o
   que está escrito na lousa; a quantidade de números pares se diz "quantos pares há".
6. **Erro previsto natural:** o valor sai da regra do erro, calculada no teste. Cada valor tem **uma** origem, e a
   `origem` descreve o raciocínio que produz aquele valor (canguru-2 D4). Um mesmo erro pode valer em dois itens (q1
   `e-esquece-o-fundo`), com um valor por item.
7. **`reacao` genérica**, sem algarismo nem objeto da questão; `descricao` cita o número.
8. **`observacao`** = o texto da linha "Referência" de cada questão (começa com "Só a estrutura:").
9. **Desvios da ficha no formato antigo → novo → motivo** (f1-2 D3, canguru-2 D3). Toda troca em relação a esta
   ficha vai no commit, uma linha por troca: `qN <campo>: <antigo> → <novo> — <motivo>`, inclusive **ids renomeados**
   (erro, critério, nome de teste). O termo antigo é procurado com
   `grep -rni "<antigo>" banco/obm-2.json crates/olimpic-core/tests/banco_obm_2/` → vazio.
10. **Nível do 6º ano:** nada de letra no lugar de número na solução.
11. **Respostas diferentes dos dados e entre os itens:** `confere_resposta_fora_dos_dados` em todo item de resposta
    inteira. O enunciado comum de cada questão não escreve número que seja resposta de um item (q2: "quatro tábuas" por
    extenso, porque 5 é resposta do (c) e a figura de exemplo não entra no enunciado).
12. **`ideia` diz a ideia, e não a conta, e não afirma o que a questão não prova** (opm-1 D8).
13. **Auxiliar não se copia:** importar de `tests/comum/{aulas,banco,figuras,poligonos}.rs`. O que duas questões do
    lote usarem vai para o `main.rs` do lote (previsto: nenhum). Literal repetido vira constante.
14. **Só os arquivos do lote:** `git diff --stat` no aceite.
15. **Nomes:** só Telma (q1), Saulo (q2), Matilde (q3), Dario (q4) e Heloísa (q5). Nenhum deles aparece em `aulas/`,
    em `banco/` ou nos PDFs da OBM 2018–2026 (conferido com `grep` em 2026-12-08). Proibidos: os das provas da OBM
    2018–2026 (Pedro, Ana, Pablo, Juca, Arnaldo, Bernaldo, Beto, João, José, Bruno, Célia, Dirce, Janaína, Betinha), os
    do `obm-1` (Dora, Caio), os das fichas -2 (Mila, Yuri, Bento, Luna, Ravi, Rômulo, Fausto, Celeste, Valter) e os
    avatares (Ana, Bruno, Clara).
16. **Números da oficial** (vale para os valores de erro também): nenhum dado, resposta ou valor de erro repete um
    número da oficial no mesmo papel, quando a regra do erro permite escolher. O que não dá para evitar é registrado
    (lição 2).

## Referências e distribuição de tópicos (`TOPICOS`, conferida por `topicos_seguem_a_tabela` na ordem)
O plano comum fixou três referências (2022 Q1, 2025 Q5, 2026 Q5) e manda escolher as outras duas entre as edições novas,
de tópicos fora do `obm-1`. A regra é a do plano comum: a união dos dois simulados fica o mais perto possível do peso da
prova na amostra (10 × fração das 45 questões da OBM).
- Fora do `obm-1` e das três fixadas, os tópicos de maior peso na OBM empatam em 0,67: `perimetro-e-area`,
  `areas-por-decomposicao`, `primos-e-fatoracao` e `multiplos-e-divisores`.
- Desempate pelo peso geral (tabela (c) de `docs/mapa-curricular.md`): áreas 5,0%, múltiplos 4,6%, perímetro 2,8%,
  primos 2,1%.
- **Múltiplos fica fora.** A única livre, OBM 2021 Q2 (triplas a < b < c, cada uma divisora da seguinte, soma até 20),
  tem a estrutura da OPM 2022 P4 ("número fofo"), que a aula `divisores-e-multiplos` já usa. O aluno veria a mesma
  ideia da aula, o tipo de repetição que o crítico apontou no canguru-2 (D5).
- Entram então áreas e perímetro. Áreas usa 2021 Q3 em vez de 2020 Q1, para a ordem ficar 1, 1, 3, 5, 5. Perímetro usa
  2018 Q1 em vez de 2019 Q5, que deixaria três questões de número 5 no mesmo simulado.

| # | Tópico | Referência (`REFERENCIAS`) | Origem |
|---|---|---|---|
| 1 | `visao-espacial` | 2022 Q1 | fixada no plano comum |
| 2 | `perimetro-e-area` | 2018 Q1 | edição nova (`mapa-amostra-obm`) |
| 3 | `areas-por-decomposicao` | 2021 Q3 | edição nova |
| 4 | `contagem-por-listagem` | 2025 Q5 | fixada no plano comum |
| 5 | `paridade` | 2026 Q5 | fixada no plano comum |

`REFERENCIAS: [(u16, u16); 5] = [(2022, 1), (2018, 1), (2021, 3), (2025, 5), (2026, 5)]`. Todas estão na amostra do
tópico e nenhuma está em `aulas/` nem em `banco/` (conferido em 2026-12-08). Os números de questão 1, 1, 3, 5, 5 não
decrescem.

União com o `obm-1` (× 10/45): sistema decimal 1 (1,11), máximos 1 (0,89), figuras 1 (0,67), torneios 1 (0,67), visão 1
(0,67), perímetro 1 (0,67), áreas 1 (0,67), contagem 2 (0,67), paridade 1 (0,44). Fora: primos e múltiplos (0,67 cada).
A contagem fica com 2 porque o plano comum fixou a 2025 Q5 quando só havia 3 livres. A ficha não troca uma referência
fixada (ver "Riscos").

**Reservas** (mesma posição, mesmo tópico ou o seguinte do desempate): posição 2 → `perimetro-e-area` 2019 Q5;
posição 3 → `areas-por-decomposicao` 2020 Q1; qualquer das duas → `primos-e-fatoracao` 2020 Q4 ou 2021 Q4. Usar reserva
muda `TOPICOS`/`REFERENCIAS` e exige a ordem não decrescente; o motivo vai no commit.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `testes_gerais_do_lote!` (braço `discursivo`, `itens = 3`, `referencias`) | `crates/olimpic-core/tests/comum/banco.rs` | Uma chamada no `main.rs`: 9 testes gerais (simulado oficial, cobertura em ordem, tópicos na ordem, referências da amostra e inéditas entre as listas, ordem de dificuldade, glifos, reações curtas e sem número, banco com o mapa, solução por item) |
| `questao_discursiva`, `itens`, `confere_rubrica`, `confere_item_numerico`, `confere_criterios_da_questao`, `confere_resposta_fora_dos_dados`, `confere_unidade`, `confere_solucao_do_item`, `mesmo_valor`, `R`, `J`, `lista_do_banco` | `tests/comum/banco.rs` | `main.rs` (rubrica) e cada `#[test]` de questão, como em `banco_obm_1/` |
| `Fr`, `so_um`, `combinacoes`, `numeros_do_texto`, `erros_com_valor` | `tests/comum/aulas.rs` | Contas exatas, contagens (q4: `combinacoes`), unicidade |
| `area_do_poligono`, `Ponto` | `tests/comum/poligonos.rs` | q3: áreas das partes da bandeira por coordenadas inteiras (cadarço e contagem de pontos concordando) |
| `figura_da`, `grade`, `pecas_cobrem` | `tests/comum/figuras.rs` | Ler as figuras de q1 e q2; q2: as quatro tábuas cobrem o anel em volta do buraco |
| Modelo do lote 1 (doc, `ID`, `questao(n)`, `TOPICOS`, `REFERENCIAS`, `rubrica_do_lote`, duas partes) | `crates/olimpic-core/tests/banco_obm_1/` | Mesma organização |
| PDFs da OBM | 2018–2021: `/tmp/claude-1000/s/820650460799/scratchpad/obm/obm20AA.pdf` (e `.txt`); 2022, 2025, 2026: `/mnt/c/Olimpic/out/tmp/obm-pdfs/obm20AA.pdf`. Fora do git; o worktree não tem `out/`. Se sumirem: `curl -sSL -o <tmp>/obmAAAA.pdf "<onde da fonte obm-AAAA em curriculo/mapa-curricular.json>"` | Conferência de cada referência: `pdftotext -layout`; figuras com `pdftoppm -r 70 -png -f N -l N` (as figuras da 2018 Q1, 2021 Q3 e 2022 Q1 só existem no desenho) |

## Arquivos (lista fechada)
- `banco/obm-2.json` (novo): `id` `obm-2`, `titulo` `"Simulado 2 – OBM Nível 1"` (o mesmo travessão "–" de
  `banco/obm-1.json`), `simulado` `obm`; questões `obm-2-q1` … `obm-2-q5`, `estilo` `obm`, `valor` 50; referência `id`
  `ref`, `prova` `OBM`, `nivel` `Nível 1`, **sem** `fase`, `ano` e `questao` da tabela; itens `a`, `b`, `c` (enunciado do
  item **sem** o rótulo); critérios `<item>-<nome>`.
- `crates/olimpic-core/tests/banco_obm_2/main.rs`, `parte1.rs` (q1–q3), `parte2.rs` (q4–q5), todos novos.

## Rubrica do lote (`rubrica_do_lote`)
Como o `obm-1`: em toda questão os itens valem **10, 20 e 20** pontos, e o critério `resposta` vale **4, 5 e 5**. São
**14** itens com resposta numérica e **1** sem: `obm-2-q5/b` (prova). Unidades: q2/a `centímetros`, q2/b `centímetros
quadrados`, q3/a `centímetros quadrados`, q3/b e q3/c `centímetros`; os outros itens não têm unidade.

## Questões
Notação: `resp` = resposta final; `erros` = valores errados (`resposta.numerica.erros`) com o id e a regra; critérios
`id pontos [erro]`. Enunciado, solução, `ideia` e os textos dos erros (`tipo`, `descricao` com o número, `origem`,
`reacao` genérica) o executor escreve com palavras próprias, a partir destes dados. Todo erro listado é usado por um
valor ou por um critério.

### q1 — `visao-espacial` — ref. OBM 2022 Q1 (Telma)
- **Referência (observacao):** "Só a estrutura: um sólido montado com cubinhos em camadas que crescem de cima para
  baixo, pintado por fora inclusive embaixo; contar os cubinhos e quantos têm um certo número de faces pintadas, pela
  posição de cada um na camada."
- **Dados:** Telma monta torres em degraus colando cubinhos iguais. A camada de cima tem 1 cubinho; cada camada abaixo é
  um quadrado com 2 cubinhos a mais de lado que a de cima (3 × 3, 5 × 5, 7 × 7, …) e fica centrada embaixo dela,
  sobrando uma volta de cubinhos de cada lado. Pronta a torre, ela pinta todas as faces de fora, inclusive a de baixo,
  que fica apoiada na mesa. Figura: a torre de 4 camadas vista de frente, um `[]` por cubinho, linhas centradas:
  `[]` / `[][][]` / `[][][][][]` / `[][][][][][][]` (14 colunas).
- **(a)** Quantos cubinhos tem a torre de 5 camadas? — `resp` 165; `erros` 25 `e-soma-os-lados` (1 + 3 + 5 + 7 + 9:
  soma os lados das camadas em vez dos cubinhos), 81 `e-so-a-base` (só a camada de baixo, 9 × 9). Critérios:
  `a-resposta 4`, `a-camadas 6 [e-soma-os-lados]` (1 + 9 + 25 + 49 + 81 = 165).
- **(b)** Na torre de 4 camadas, quantos cubinhos têm exatamente duas faces pintadas? — `resp` 16; `erros` 12
  `e-so-uma-camada` (conta só os da camada de 5 × 5), 36 `e-esquece-o-fundo` (soma também os 20 cubinhos da beira da
  camada de baixo que não são cantos, como se o fundo não fosse pintado). Critérios: `b-resposta 5`,
  `b-fundo 8 [e-esquece-o-fundo]` (na camada de baixo todo cubinho tem o fundo pintado; os da beira têm fundo, lado e
  topo, e os cantos têm 4 faces: nenhum tem só 2), `b-conta 7 [e-so-uma-camada]` (nas camadas do meio, os da beira que
  não são cantos têm só o lado e o topo: 3 × 4 = 12 na de 5 × 5 e 1 × 4 = 4 na de 3 × 3; 16 ao todo).
- **(c)** Na torre de 5 camadas, quantos cubinhos ficam sem nenhuma face pintada? — `resp` 35; `erros` 84
  `e-esquece-o-fundo` (soma também os 49 do miolo da camada de baixo), 25 `e-so-uma-camada` (só o miolo da camada de
  7 × 7). Critérios: `c-resposta 5`, `c-miolo 8 [e-esquece-o-fundo]` (na camada de baixo todos têm o fundo pintado; em
  cada outra camada, o miolo fica coberto pela camada de cima e cercado dos lados), `c-soma 7 [e-so-uma-camada]`
  (1 + 9 + 25 = 35, um miolo por camada acima da de baixo).
- **Definições obrigatórias:** "camada centrada" (a volta que sobra de cada lado); "face pintada" (face que não encosta
  em outro cubinho, a de baixo incluída); "vista de frente".
- **Disposição:** a oficial é uma pirâmide de camadas triangulares (1, 3, 6), pede a 4ª camada, os cubinhos com 3 faces
  e com 1 face pintada. Aqui as camadas são quadradas e centradas (1, 9, 25, …), e o (a) pede o total de 5 camadas, o (b)
  pede 2 faces na torre de 4 e o (c) pede 0 faces na de 5.
- **Teste:** monta o conjunto de cubinhos (x, y, z) das torres de 4 e 5 camadas (`assert_eq!` de 84 e 165 cubinhos) e
  conta, para cada um, as 6 vizinhas vazias (a de baixo da camada de baixo é a mesa: pintada). (a) 165; 2º caminho 1 +
  9 + 25 + 49 + 81. (b) 16; 2º caminho 3 × 4 + 1 × 4. (c) 35; 2º caminho 1 + 9 + 25. Erros: as mesmas contagens com o
  fundo **não** pintado dão 36 e 84; 1 + 3 + 5 + 7 + 9; 9 × 9; 12; 25. A figura do JSON (`grade`) tem 4 linhas com 1,
  3, 5 e 7 `[]`, centradas.
- **Números da oficial evitados:** camadas 1, 3, 6, 10 e as respostas da oficial (10 na base; 3 faces; 1 face). **Coincidência
  a registrar:** o "1 cubinho na camada de cima" é o mesmo da oficial, no mesmo papel; é a ponta de qualquer torre em
  degraus.

### q2 — `perimetro-e-area` — ref. OBM 2018 Q1 (Saulo)
- **Referência:** "Só a estrutura: quatro retângulos iguais em volta de um buraco quadrado formam um quadrado, como
  as pás de um catavento; o lado de fora é comprimento + largura e o buraco é comprimento − largura; contar as escolhas
  de medidas inteiras que cumprem uma condição."
- **Dados:** Saulo tem quatro tábuas retangulares iguais, com medidas inteiras em centímetros e comprimento maior que a
  largura. Ele as monta em volta de um buraco quadrado, como as pás de um catavento: cada tábua encosta a ponta (o lado
  menor) no lado maior da tábua seguinte, nenhuma se sobrepõe a outra e o contorno de fora é um quadrado. Figura (o jeito
  de montar, com outras medidas; não entra no enunciado como dado): `A A A A A B B` / `A A A A A B B` /
  `D D . . . B B` / `D D . . . B B` / `D D . . . B B` / `D D C C C C C` / `D D C C C C C` (letras = tábuas, `.` =
  buraco). O enunciado diz em palavras o que a figura mostra e escreve "quatro" por extenso.
- **(a)** O quadrado de fora tem 80 cm de perímetro. Qual é o perímetro de cada tábua? — `resp` 40, `unidade`
  `centímetros`; `erros` 20 `e-lado-e-perimetro` (dá o lado do quadrado de fora, 80 ÷ 4, que é só comprimento +
  largura). Critérios: `a-resposta 4`, `a-lado 6 [e-lado-e-perimetro]` (o lado de fora é o comprimento de uma tábua
  mais a largura da seguinte: 20; o perímetro da tábua é 2 × 20 = 40).
- **(b)** Com o quadrado de fora de 80 cm de perímetro, o buraco tem 8 cm de lado. Qual é a área de cada tábua? —
  `resp` 84, `unidade` `centímetros quadrados`; `erros` 64 `e-area-do-buraco` (8 × 8), 96 `e-buraco-e-a-largura` (toma a
  largura igual ao lado do buraco: 8 × 12). Critérios: `b-resposta 5`, `b-buraco 8 [e-buraco-e-a-largura]` (o lado do
  buraco é comprimento − largura: 8), `b-medidas 7 [e-area-do-buraco]` (soma 20 e diferença 8: comprimento 14 e largura
  6; área 14 × 6 = 84).
- **(c)** Considerando todas as tábuas possíveis (medidas inteiras, comprimento maior que a largura) que formam o quadrado
  de fora de 80 cm de perímetro, em quantas a área do buraco é maior que a área de uma tábua? — `resp` 5; `erros` 9
  `e-conta-todas` (conta todas as escolhas), 2 `e-compara-com-as-quatro` (compara com a área das quatro tábuas
  juntas). Critérios: `c-resposta 5`, `c-lista 8 [e-conta-todas]` (são 9 escolhas: largura de 1 a 9, comprimento 20 menos
  a largura, buraco 20 − 2 × largura), `c-compara 7 [e-compara-com-as-quatro]` (largura 1 a 5: 324 > 19, 256 > 36,
  196 > 51, 144 > 64, 100 > 75; largura 6: 64 < 84; daí em diante o buraco diminui e a tábua aumenta).
- **Definições obrigatórias:** "quadrado de fora" e o seu perímetro; "buraco"; a montagem em catavento (dita em
  palavras); "tábuas possíveis" no (c).
- **Disposição:** a oficial dá o perímetro de um retângulo (24 cm), pede o lado do quadrado grande e quantas medidas
  inteiras pode ter o quadrado de dentro. Aqui dá o perímetro de fora e pede o da tábua, a área com o buraco dado e uma
  comparação de áreas entre as escolhas.
- **Teste:** para cada largura de 1 a 19 com comprimento 20 − largura maior que ela (9 casos, `assert_eq!`), monta o
  catavento numa grade (as quatro tábuas e o buraco, como na figura) e confere que as casas das tábuas são disjuntas e,
  com o buraco, formam o quadrado 20 × 20; o buraco tem (20 − 2 × largura)². Para (14, 6), `pecas_cobrem` acha ao menos
  uma cobertura do anel em volta do buraco 8 × 8 com quatro tábuas 14 × 6. (a) 2 × 80 ÷ 4; (b) o único caso com buraco 8
  é (14, 6): 84; (c) 5 pela lista; 2º caminho: a área do buraco diminui e a da tábua aumenta com a largura, e a troca
  acontece entre 5 e 6. Erros: 80 ÷ 4; 8 × 8; 8 × (20 − 8); 9; a contagem contra 4 × área. A figura do JSON (`grade`)
  tem 4 letras com 10 casas cada e 9 `.` em quadrado.
- **Números da oficial evitados:** 24 cm, lado 12, e as medidas do quadrado de dentro. **Coincidência a registrar:** o (c)
  conta escolhas de medidas inteiras, como o (b) oficial, com outra condição (comparação de áreas); a montagem em
  catavento é a estrutura.

### q3 — `areas-por-decomposicao` — ref. OBM 2021 Q3 (Matilde)
- **Referência:** "Só a estrutura: uma região retangular dividida por uma linha reta oblíqua; a área de cada parte sai
  de decompor em retângulos e triângulos, e a posição da linha que dá a fração pedida da área sai dessa conta."
- **Dados:** Matilde pinta uma bandeira retangular ABCD com AB = 42 cm (lado de baixo) e BC = 24 cm; A embaixo à
  esquerda, B embaixo à direita, C em cima à direita, D em cima à esquerda. Em cada item, ela traça uma linha reta de um
  lado ao outro da bandeira e pinta as duas partes de cores diferentes.
- **(a)** A linha vai de A até o ponto Q do lado DC, com DQ = 15 cm. Qual é a área do triângulo ADQ? — `resp` 180,
  `unidade` `centímetros quadrados`; `erros` 360 `e-esquece-a-metade` (24 × 15). Critérios: `a-resposta 4`,
  `a-triangulo 6 [e-esquece-a-metade]` (o triângulo é metade do retângulo de lados 24 e 15: 24 × 15 ÷ 2 = 180).
- **(b)** Agora a linha vai de A até um ponto Q de DC, e o triângulo ADQ tem a terça parte da área da bandeira. Quanto
  mede DQ? — `resp` 28, `unidade` `centímetros`; `erros` 14 `e-terco-do-lado` (divide o lado DC em três, 42 ÷ 3, como se
  o triângulo ocupasse do lado a mesma fração que da área). Critérios: `b-resposta 5`, `b-area 8` (a bandeira tem
  42 × 24 = 1008 centímetros quadrados; a terça parte é 336), `b-lado 7 [e-terco-do-lado]` (DQ × 24 ÷ 2 = 336, então
  DQ = 28, que são dois terços do lado).
- **(c)** Agora a linha vai do ponto P de AB, com AP = 10 cm, até um ponto Q de DC, e as duas partes têm a mesma área.
  Quanto mede DQ? — `resp` 32, `unidade` `centímetros`; `erros` 10 `e-linha-em-pe` (põe a linha em pé, com DQ igual a
  AP), 21 `e-meio-do-lado` (põe Q no meio de DC). Critérios: `c-resposta 5`, `c-decompoe 8 [e-linha-em-pe]` (a parte da
  esquerda, APQD, é um retângulo de altura 24 mais um triângulo; a área dela é (AP + DQ) × 24 ÷ 2),
  `c-metade 7 [e-meio-do-lado]` (metade da bandeira é 504; (10 + DQ) × 12 = 504, então 10 + DQ = 42 e DQ = 32).
- **Definições obrigatórias:** posição dos quatro vértices; "DQ" = a distância de D até Q, sobre o lado de cima;
  "terça parte da área"; "as duas partes" (as regiões em que a linha divide a bandeira).
- **Disposição:** a oficial tem dois terrenos vizinhos (um retangular e um quadrado) de 400 m² com um muro de 36 m na
  frente, e pede os perímetros, a área de um gramado em L de 2 m e a largura de uma passagem que mantém as áreas iguais.
  Aqui há uma bandeira só, sem faixa em L, e os três itens movem a mesma linha: a área de um triângulo, a posição para
  um terço e a posição para metades.
- **Teste:** coordenadas inteiras A (0, 0), B (42, 0), C (42, 24), D (0, 24). (a) `area_do_poligono([A, D, Q])` com
  Q = (15, 24) = 180. (b) Percorre DQ de 0 a 42 (43 casos, `assert_eq!`): só DQ = 28 dá 3 × área = 1008 (a área do
  triângulo cresce com DQ, então não há solução entre os inteiros). (c) Percorre DQ de 0 a 42 (43 casos): só DQ = 32
  deixa `area_do_poligono([A, P, Q, D])` igual à de `[P, B, C, Q]`. 2º caminho: (b) 2 × 42 ÷ 3; (c) 42 − 10. Erros:
  24 × 15; 42 ÷ 3; 10; 42 ÷ 2.
- **Números da oficial evitados:** 400, 36, 2 m, 20 e 16 × 25 (lados dos terrenos), x. **Coincidência a registrar:** o (c)
  pede uma linha reta que deixa as duas partes com a mesma área, como o (c) oficial (é a estrutura).

### q4 — `contagem-por-listagem` — ref. OBM 2025 Q5 (Dario)
- **Referência:** "Só a estrutura: arrumações de uma fila em que cada elemento só pode ir para uma posição perto da sua;
  listar os casos pequenos organizando pelo que acontece com o primeiro e contar os casos grandes pela regra que
  aparece."
- **Dados:** na estante de Dario há uma fileira de lugares numerados 1, 2, 3, … da esquerda para a direita, e o livro de
  número k mora no lugar k. Ele tira todos os livros e os recoloca, um por lugar, de modo que cada livro volte ao seu
  lugar ou vá para um lugar vizinho (o de número 1 a mais ou 1 a menos). Uma **arrumação** é a ordem em que os livros
  ficam; a arrumação de antes também conta. Exemplo do enunciado: com 3 livros há 3 arrumações, 123, 213 e 132.
- **(a)** Com 5 livros, quantas arrumações há? — `resp` 8; `erros` 16 `e-trocas-independentes` (2 × 2 × 2 × 2: cada par
  de lugares vizinhos troca ou não, sem ver que duas trocas não podem usar o mesmo livro), 7 `e-esquece-a-original`.
  Critérios: `a-resposta 4`, `a-lista 6 [e-trocas-independentes]` (lista as 8, organizadas pelo livro 1: ele fica, e
  sobram as arrumações de 4 livros, ou troca com o livro 2, e sobram as de 3).
- **(b)** Com 10 livros, quantas arrumações há? — `resp` 89; `erros` 512 `e-trocas-independentes` (2 × 2 × … × 2, nove
  vezes), 88 `e-esquece-a-original`. Critérios: `b-resposta 5`, `b-regra 8 [e-trocas-independentes]` (o livro 1 fica no
  lugar ou troca com o 2; por isso o número de arrumações de uma fileira é a soma dos números das duas fileiras menores),
  `b-sequencia 7 [e-esquece-a-original]` (1, 2, 3, 5, 8, 13, 21, 34, 55, 89, contando a arrumação de antes em cada
  passo).
- **(c)** Com 12 livros, em quantas arrumações exatamente dois livros ficam no seu lugar? — `resp` 21; `erros` 66
  `e-escolhe-quaisquer-dois` (escolhe 2 dos 12 lugares, sem ver que os outros livros têm de trocar aos pares), 6
  `e-separa-os-dois` (só aceita os dois livros parados longe um do outro e longe das pontas). Critérios: `c-resposta 5`,
  `c-blocos 8 [e-escolhe-quaisquer-dois]` (os outros 10 livros formam 5 trocas de vizinhos; a arrumação é uma fila de
  7 blocos, 5 trocas e 2 livros parados), `c-conta 7 [e-separa-os-dois]` (basta escolher quais 2 dos 7 blocos são os
  parados: 21, inclusive lado a lado e nas pontas).
- **Definições obrigatórias:** "lugar vizinho"; "arrumação" (a de antes conta); "ficar no seu lugar"; "exatamente dois".
- **Disposição:** a oficial é uma cartela 2 × n em que cada número vai para uma das duas colunas mais próximas de cada
  lado, nunca fica na mesma coluna, e nenhum começo da 2ª fila pode formar {1, …, k}; pede um exemplo para n = 8 e o total
  para n = 2025. Aqui cada livro fica ou vai para o vizinho, sem regra de começo, e os itens pedem 5, 10 e 12 livros com
  dois parados.
- **Teste:** para 5, 10 e 12 livros, percorre as 3ⁿ escolhas de destino (lugar − 1, o mesmo, lugar + 1) de cada livro
  (243, 59049 e 531441 casos, `assert_eq!`) e guarda as que são arrumações (todo destino dentro da fileira, nenhum lugar
  com dois livros): 8, 89 e 233, das quais 21 com exatamente 2 parados. 2º caminho: a regra da soma dos dois anteriores
  (1, 2, 3, 5, …) e `combinacoes` de 7 blocos tomados 2 a 2. Erros: 2 × … × 2 (n − 1 vezes); total − 1; `combinacoes` de
  12 tomados 2 a 2 (66); as escolhas com os 3 grupos de trocas não vazios (6).
- **Números da oficial evitados:** 2025, a resposta oficial (2) e os tabuleiros do exemplo. **Coincidência a registrar:**
  a resposta 8 do (a) é o "n = 8" da cartela do (a) oficial, em outro papel (tamanho lá, contagem aqui).

### q5 — `paridade` — ref. OBM 2026 Q5 (Heloísa)
- **Referência:** "Só a estrutura: uma lousa com números em que cada jogada apaga dois números, sob uma condição de
  paridade, e escreve um só; o que a jogada conserva decide o que pode sobrar no fim, e uma sequência de jogadas mostra
  o que é possível."
- **Dados:** Heloísa escreve números na lousa. Uma **jogada**: ela apaga dois números que são **ambos pares ou ambos
  ímpares** e escreve no lugar deles a soma dos dois **mais 1**. Quando não há mais dois números ambos pares nem dois
  ambos ímpares, o jogo acaba. Exemplo do enunciado: com 5, 8 e 11 na lousa, ela apaga 5 e 11 e escreve 17; ficam 8 e
  17, e o jogo acaba.
- **(a)** Ela começa com os números 1, 2, 3, 4, 5, 6, 7 e 8, e o jogo acaba com um número só. Qual é esse número? —
  `resp` 43; `erros` 36 `e-esquece-o-mais-um` (só a soma dos números), 44 `e-uma-jogada-a-mais` (conta 8 jogadas, uma por
  número: 36 + 8). Critérios: `a-resposta 4`, `a-soma 6 [e-esquece-o-mais-um]` (cada jogada aumenta em 1 a soma da
  lousa; de 8 números para 1 são 7 jogadas: 36 + 7 = 43).
- **(b)** Ela começa com os números 1, 2, 3, …, 10. Mostre que o jogo nunca acaba com um número só. — **sem**
  `resposta`. Critérios: `b-pares 12 [e-so-um-exemplo]` (juntar dois pares tira 2 pares e põe um ímpar; juntar dois
  ímpares não muda quantos pares há; começa com 5 pares, então há sempre um número ímpar de pares, nunca 0; isso vale
  para qualquer ordem de jogadas, e não só para uma partida), `b-impares 8` (quantos ímpares há só diminui quando dois
  ímpares viram um, e isso pede ao menos 2; então sempre há ao menos 1 ímpar; no fim há ao menos um par e um ímpar).
- **(c)** Ainda começando com 1, 2, 3, …, 10, qual é o maior número que pode ficar na lousa quando o jogo acaba? —
  `resp` 61; `erros` 64 `e-acha-que-sobra-um` (55 + 9: como se sobrasse um número só), 53 `e-guarda-o-maior-par` (deixa o
  10 de fora). Critérios: `c-resposta 5`, `c-sobra 8 [e-acha-que-sobra-um]` (o jogo acaba com um par e um ímpar; o par
  nunca foi apagado, porque toda jogada escreve um ímpar, então é um dos números 2, 4, 6, 8 e 10; são 8 jogadas e os
  dois números somam 55 + 8 = 63), `c-conta 7 [e-guarda-o-maior-par]` (o ímpar é 63 menos o par, e é maior quando o par
  é 2: 61; exemplo: junta 4 e 6, depois 8 e 10, e vai juntando os ímpares dois a dois).
- **Definições obrigatórias:** "jogada"; "ambos pares ou ambos ímpares"; "o jogo acaba"; "o número que fica" (no (c), o
  maior dos que ficam).
- **Disposição:** a oficial apaga um número par a e um número b e escreve a metade de a mais b; começa com 1 a 100 e
  204, prova que o fim não é 1 nem 2, mostra uma sequência que deixa 4 e pede o menor fim para 1 a 100. Aqui a condição é
  a mesma paridade, escreve-se a soma mais 1, e os itens pedem o fim de 1 a 8, a impossibilidade de um número só para 1 a
  10 e o maior número que pode ficar.
- **Teste:** busca com memória sobre as listas ordenadas de números da lousa: a partir de 1 a 8 visita 383 listas
  (`assert_eq!`) e todo fim é a lista com o 43; a partir de 1 a 10 visita 3403 listas (`assert_eq!`), e os fins são
  exatamente (2, 61), (4, 59), (6, 57), (8, 55) e (10, 53), nenhum com um número só; o maior número de um fim é 61. 2º
  caminho: (a) 36 + 7; (c) 55 + 8 − 2; em toda jogada gerada, quantos pares há muda em 0 ou em −2. Erros: 36; 36 + 8;
  55 + 9; 55 + 8 − 10. `confere_resposta_fora_dos_dados` em (a) e (c).
- **Números da oficial evitados:** 100, 101, 204, 1, 2 e 4 como finais, o exemplo 6, 6, 31. **Coincidência a registrar:**
  os números escritos de 1 a 8 e de 1 a 10 incluem 1, 2 e 4 (finais impossíveis ou possíveis da oficial), em outro papel
  (números de partida aqui).

## Passos
1. **As 5 questões** — arquivo: `banco/obm-2.json`. A seção "Questões" é a fonte: dados, respostas, erros (ids e
   valores), critérios (ids, pontos e erros), unidades. Enunciados com palavras próprias, com as "Definições
   obrigatórias" e com personagem, objeto e ordem das frases diferentes da oficial (lição 1). `solucao` em passos
   curtos, cada um começando com "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item com resposta cita a resposta.
   `ideia`: uma frase. Figuras de q1 e q2 com até 40 colunas.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, soma dos critérios 50,
     critério `resposta` ⇔ `resposta`, erros usados, ids únicos entre listas). Sem o JSON, `lista_do_banco("obm-2")`
     falha.
2. **Testes do lote** — arquivos: `tests/banco_obm_2/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs`, no molde de `banco_obm_1/main.rs`: doc no topo (o que o lote prova e por que as duas referências novas
     são estas), `#[path = "../comum/mod.rs"] mod comum;`, `mod parte1; mod parte2;`, `const ID: &str = "obm-2";`,
     `pub fn questao(n) -> Questao` (`questao_discursiva(ID, n)`), `const TOPICOS: [(&str, usize); 5]` e
     `const REFERENCIAS` (tabela acima, na ordem), `testes_gerais_do_lote!(discursivo: ID, Estilo::Obm, TOPICOS,
     itens = 3, referencias = REFERENCIAS);` e `#[test] fn rubrica_do_lote()` (`confere_rubrica(…, &[10, 20, 20],
     &[4, 5, 5])`, 15 itens, 14 com resposta, `sem_resposta == [obm-2-q5/b]`).
   - `parte1.rs`: `q1_torre_em_degraus`, `q2_tabuas_em_catavento`, `q3_bandeira_cortada`; `parte2.rs`:
     `q4_estante_de_livros`, `q5_lousa_de_paridade`. Cada teste guarda os dados (ou lê a figura), faz a força bruta da
     coluna "Teste" **afirmando o tamanho do espaço**, refaz cada resposta pelo 2º caminho, calcula cada valor de erro pela
     regra e chama `confere_item_numerico` (resposta, erros do item, dados citados no enunciado),
     `confere_resposta_fora_dos_dados` (todos os itens com resposta), `confere_criterios_da_questao` (as três tabelas),
     `confere_unidade` (itens com unidade) e `confere_solucao_do_item` com as contas-chave montadas por `format!` (ex.:
     q1 (c) `"1 + 9 + 25 = 35"`, q3 (c) `"42 − 10 = 32"`, q5 (a) `"36 + 7 = 43"`).
   - Literais repetidos viram constantes (`LADO_DE_FORA = 20`, `LIVROS_C = 12` etc.).
   - Teste: `cargo test -p olimpic-core --test banco_obm_2` → 15 passed (9 da macro + `rubrica_do_lote` + 5). Com um
     valor de erro trocado no JSON, falha o teste da questão; com um critério a mais, falham a validação e a rubrica.
3. **Conferência final e commit** no branch `feat/banco-obm-2`.
   - Abrir cada PDF (não de memória) e escrever a linha da lição 2 de cada questão no corpo do commit, com as
     coincidências listadas aqui e as que o executor achar.
   - Ler cada `reacao` contra cada item e critério que aponta o erro.
   - Escrever a seção "Desvios da ficha" (lição 9), com o `grep` de cada termo antigo vazio. Sem desvio, escrever
     "Desvios da ficha: nenhum".

## Paralelismo
Roda em paralelo com `banco-opm-2` (onda 10) e com `banco-obmep-f2-2` (onda 9, em execução), cada um no seu worktree,
com arquivos disjuntos:
- `../Olimpic-wt/banco-obm-2`: `banco/obm-2.json`, `crates/olimpic-core/tests/banco_obm_2/`.
- `../Olimpic-wt/banco-opm-2`: `banco/opm-2.json`, `crates/olimpic-core/tests/banco_opm_2/`.
- `../Olimpic-wt/banco-obmep-f2-2`: `banco/obmep-f2-2.json`, `crates/olimpic-core/tests/banco_obmep_f2_2/`.

São três agentes pesados e o limite é 2 (`CLAUDE.md`). Enquanto `banco-obmep-f2-2` roda, só um dos dois lotes da onda 10
trabalha; o outro espera a vaga (`scripts/resources.sh --wait`).

## Ordem de merge
feat/banco-obmep-f2-2 → feat/banco-opm-2 → feat/banco-obm-2

Os três não dependem um do outro: quem passar primeiro pelo crítico e pelo portão pode mergear primeiro. Quem vier depois
de outro merge faz `git merge main` no worktree e roda `scripts/wt.sh gate` de novo (a referência inédita passa a ser
conferida contra as listas novas). Depois do último merge da onda 10, o item 12 sai do `ROADMAP.md` (plano comum).

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obm_2` → 15 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obm_1` → 15 passed (o mesmo de antes; a referência inédita entre listas
      passa dos dois lados).
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas --test prova_discursiva --test curriculo`
      → passa (`todo_simulado_discursivo_embutido_abre` abre o `obm-2` com nota máxima 250 e nota 0 em branco).
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa sem
      mexer no app (o simulado novo aparece na escolha; `abrir_simulado` já rola até o item da lista; glifos do banco).
- [ ] `python3 -c "import json;l=json.load(open('banco/obm-2.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']),[x['topico'] for x in q],[(x['referencia']['ano'],x['referencia']['questao']) for x in q])"`
      → `obm 5 15 14 250 ['visao-espacial', 'perimetro-e-area', 'areas-por-decomposicao', 'contagem-por-listagem', 'paridade'] [(2022, 1), (2018, 1), (2021, 3), (2025, 5), (2026, 5)]`.
- [ ] `python3 -c "import json;l=json.load(open('banco/obm-2.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `grep -cE "Telma|Saulo|Matilde|Dario|Heloísa" banco/obm-2.json` → maior que 0, e
      `grep -cwE "Pedro|Ana|Pablo|Juca|Arnaldo|Bernaldo|Beto|João|José|Janaína|Betinha|Dora|Caio|Bruno|Clara" banco/obm-2.json` → 0.
- [ ] `grep -ciE "arrumadinho|cartela|pir[aâ]mide|terreno|gramado|muro" banco/obm-2.json` → 0.
- [ ] `git diff --stat main...HEAD` → só `banco/obm-2.json` e `crates/olimpic-core/tests/banco_obm_2/`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 5 questões e a seção "Desvios da ficha".
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF, confirma estrutura, ausência de cópia
      (frases, ordem das frases e dos itens, termos), cenário possível, leitura única, nível de 6º ano e que cada valor
      de erro sai da origem descrita.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Número da oficial no mesmo papel (q1 "1 no topo", q4 "8") | certa nesses | Coincidências listadas com o motivo; linha no commit; o crítico decide se pede troca |
| Contagem com 2 na união (peso 0,67) e primos/múltiplos sem questão | certa | Consequência da 2025 Q5 fixada pelo plano comum; registrado aqui. Trocar a 2025 Q5 por primos (2020 Q4 ou 2021 Q4) seria desvio do plano comum e fica para o orquestrador decidir, se o crítico cobrar |
| q1 parecida com a aula `pilhas-de-cubos` (cubo pintado, miolo sem tinta) | média | A torre é em degraus, com o fundo pintado e camadas que cobrem o miolo da de baixo; o erro `e-esquece-o-fundo` mede essa diferença; o crítico compara |
| q2 lida com outra montagem (as tábuas lado a lado, sem buraco) | média | A montagem em catavento vem dita em palavras e na figura; o teste monta o catavento e confere o quadrado de fora |
| q5 (b) aceito com um exemplo só | média | O critério `b-pares` exige o argumento para qualquer ordem; erro `e-so-um-exemplo` |
| Força bruta lenta (q4 com 531441 casos, q5 com 3403 listas) | baixa | São contas de inteiros, poucos milissegundos em Rust; o `assert_eq!` do tamanho prova que nada foi cortado |
| Três agentes pesados ao mesmo tempo | média | Só um lote da onda 10 roda enquanto `banco-obmep-f2-2` roda (seção "Paralelismo") |

## Ressalvas pendentes afetadas
Nenhuma (o lote não toca `tests/comum/` nem as pastas `aulas_*`).
