# Plano: banco-obmep-f2-2

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 9 de `docs/planos/banco-lotes-2.md`: simulado 2 da OBMEP
Nível 1, 2ª fase — 6 questões discursivas originais, com itens (a), (b), (c), critérios que somam 20, resposta final
conferível, erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo   **Data:** 2026-12-08

Este plano segue o plano comum `docs/planos/banco-lotes-2.md` (referências, distribuição, lista fechada de arquivos,
aceite padrão e lições 1 a 15) e o plano-mestre `docs/planos/banco-e-simulados.md` ("O que toda questão do banco precisa
ter", inclusive **Discursivas**). O modelo é o lote 1 do mesmo estilo, `docs/planos/banco-obmep-f2-1.md`, e o que ficou
no `main`: `banco/obmep-f2-1.json` e `crates/olimpic-core/tests/banco_obmep_f2_1/`. A macro `testes_gerais_do_lote!` já
está no `main` (`tests/comum/banco.rs`). **Não depende da onda 8** (`banco-obmep-f1-2`, `banco-canguru-2`): o worktree
pode sair do `main` de hoje; as referências são da 2ª fase e não cruzam com as da 1ª fase nem do Canguru.

Todas as contas desta ficha foram refeitas por força bruta em Python pelo planejador em 2026-12-08 (scripts fora do
repositório). As 6 questões oficiais citadas foram lidas nos PDFs da 2ª fase (ids do Drive em `fontes[]` do mapa).

## Objetivo
`banco/obmep-f2-2.json` passa a ter o segundo simulado completo e válido da 2ª fase da OBMEP N1 (`"simulado":
"obmep-f2"`, 6 questões de 20 pontos, 3 itens cada, referências em ordem não decrescente), com cada resposta, valor de
erro e critério conferido por teste; o aluno ganha um segundo simulado discursivo da OBMEP para escolher e refazer.

## Fora do escopo
- Qualquer arquivo fora da lista fechada: `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros
  `banco/*.json`, `curriculo/`. Faltou auxiliar em `comum` → o executor para e devolve ao orquestrador.
- Trocar referência. Só vale a reserva da mesma linha do plano comum, com o motivo no commit.
- Itens cuja resposta é desenho, lista ou frase com conferência automática: esses itens ficam **sem** `resposta` (só
  critérios de justificativa). Múltipla escolha dentro de item discursivo não é usada.
- Conteúdo acima do 6º ano (equação com letra, semelhança, Pitágoras, potência escrita com expoente).
- Ressalvas de `tests/comum/aulas.rs` e das pastas `aulas_*`.

## Lições dos críticos que valem para este lote
As 15 do plano comum (resumo dos `out/critic/banco-*-1-*.json`), com o que mais pesou nos lotes discursivos:
1. **Original de verdade** (f2-1 D2/D3, opm-1 D1/D3, obm-1 D7): contexto **e** disposição trocados — personagem,
   objeto, ordem das frases, o que cada item pergunta. Nenhuma frase da oficial; a ordem dos itens desta ficha já difere
   da oficial em cada questão (coluna "Disposição").
2. **Conferência no PDF registrada no commit**, uma linha por questão: `qN: conferida em OBMEP AAAA 2ª fase QK;
   coincidências: <nenhuma | número, papel, por que ficou>`, **inclusive** quando a resposta coincide com um número da
   oficial (f2-1 D9/D10). As coincidências já conhecidas estão em cada questão.
3. **Cenário possível e força bruta completa** (f1-1 D1/D11, canguru D1): o teste prova que existe cenário, que cada
   resposta é a única e **afirma o tamanho do espaço percorrido** (números na coluna "Teste").
4. **Sem leitura alternativa** (f1-1 D4/D8/D16, obm-1 D3/D4): o enunciado diz em palavras tudo o que a figura mostra; as
   "Definições obrigatórias" de cada questão entram no enunciado.
5. **Uma palavra, um sentido; pronomes sem ambiguidade** (obm-1 D2: "número" com três sentidos). Em q3 "placa" é o
   objeto e "número da placa" o valor; em q5 "casa" é o lugar e "ficha" o objeto; em q6 "casa" e "letra" nunca se
   trocam.
6. **Erro previsto natural** (f2-1 D7, opm-1 D5): o valor sai da regra do erro, calculada no teste; a `origem` descreve o
   raciocínio que **produz** aquele valor e cada valor tem **uma** origem.
7. **`reacao` genérica**, sem algarismo nem objeto da questão (`confere_reacoes_sem_numero`); `descricao` cita o número.
8. **`observacao`** = o texto da linha "Referência" de cada questão (começa com "Só a estrutura:").
9. **Nada sobra ao reescrever** (canguru D11/D12, opm-1 D4/D9/D10, f2-1 D1): toda troca vai no commit (antigo, novo,
   motivo) e o termo antigo é procurado com `grep -rni` no JSON e na pasta de teste; personagem e objeto certos em cada
   trecho da solução e em cada critério.
10. **Nível do 6º ano** (f1-1 D14): nada de letra no lugar de número na solução.
11. **Respostas diferentes dos dados e entre os itens** da mesma questão (f2-1 D5, D8): conferido abaixo; o teste chama
    `confere_resposta_fora_dos_dados` em todo item numérico.
12. **`ideia` diz a ideia, não a conta, e não afirma o que a questão não prova** (opm-1 D8).
13. **Auxiliar não se copia** (canguru D3, f2-1 D4/D6, obm-1 D5/D6, opm-1 D2): o que existe em
    `tests/comum/{aulas,banco,figuras}.rs` se importa; padrão usado em duas questões vai para o `main.rs` do lote;
    literal repetido vira constante.
14. **Só os arquivos do lote** (obm-1 D1): `git diff --stat` no aceite.
15. **Nomes:** só Mila (q1), Yuri (q3), Bento (q4), Luna (q5) e Ravi (q6) — nenhum usado em `aulas/` nem em `banco/`
    (conferido com `grep` em 2026-12-08). Proibidos: os das provas da 2ª fase de 2021 a 2025 (Janaína, Joãozinho, Maria,
    Mariana, Alice, Beatriz, Cláudia, Marco, Aninha, Carlinhos, Ana, Pedro, Bia, Carla, Laura, Roberta), os do
    `obmep-f2-1` (Lia, Téo, Nina, Rui, Vera, Gil, Hana, Ivo) e os avatares (Ana, Bruno, Clara).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `testes_gerais_do_lote!` (braço `discursivo`, com `referencias`) | `crates/olimpic-core/tests/comum/banco.rs` | Uma chamada no `main.rs`: 9 testes gerais (simulado oficial, cobertura em ordem, tópicos na ordem, referências da amostra, inéditas e as da tabela, ordem de dificuldade, glifos, reações curtas e sem número, banco com o mapa, solução por item) |
| `questao_discursiva`, `itens`, `confere_rubrica`, `confere_item_numerico`, `confere_criterios_da_questao`, `confere_resposta_fora_dos_dados`, `confere_unidade`, `confere_solucao_do_item`, `mesmo_valor`, `R`, `J`, `lista_do_banco` | `tests/comum/banco.rs` | `main.rs` (rubrica) e cada `#[test]` de questão, como em `banco_obmep_f2_1/parte1.rs` |
| `Fr`, `inteiro`, `so_um`, `permutacoes`, `lista`, `numeros_do_texto`, `erros_com_valor` | `tests/comum/aulas.rs` | Contas exatas, unicidade, erros com valor |
| `figura_da`, `grade`, `casas_cheias` | `tests/comum/figuras.rs` | Ler as figuras de q1, q4, q5 e q6 do JSON e comparar com as constantes |
| Modelo do lote 1 (doc, `ID`, `questao(n)`, `TOPICOS`, `rubrica_do_lote`, duas partes) | `crates/olimpic-core/tests/banco_obmep_f2_1/` | Mesma organização |
| PDFs da 2ª fase N1 2022, 2023, 2025 | ids do Drive em `fontes[]` (`obmep-2022-f2`, `obmep-2023-f2`, `obmep-2025-f2`) de `curriculo/mapa-curricular.json` | Conferência de cada referência: `curl -sSL -o <tmp>/o.pdf "https://drive.google.com/uc?export=download&id=<id>"` e `pdftotext -layout` (figuras: `pdftoppm -r 80 -png -f N -l N`) |

## Arquivos (lista fechada)
- `banco/obmep-f2-2.json` (novo): `id` `obmep-f2-2`, `titulo` `"Simulado 2 – OBMEP Nível 1, 2ª fase"` (o mesmo
  travessão "–" de `banco/obmep-f2-1.json`), `simulado` `obmep-f2`; questões `obmep-f2-2-q1` … `-q6`, `estilo`
  `obmep-f2`, `valor` 20; referência `id` `ref`, `prova` `OBMEP`, `nivel` `Nível 1`, `fase` 2, `ano` e `questao` da
  tabela; itens `a`, `b`, `c` (enunciado do item **sem** o rótulo); critérios `<item>-<nome>`.
- `crates/olimpic-core/tests/banco_obmep_f2_2/main.rs`, `parte1.rs` (q1–q3), `parte2.rs` (q4–q6), todos novos.

## Distribuição de tópicos (`TOPICOS`, conferida por `topicos_seguem_a_tabela` na ordem)
A do plano comum. União com o lote 1 (pesos × 0,4): contagem 2 (2,0), lógica 2 (1,6), múltiplos 2 (1,6), divisão 2
(1,2), áreas 2 (1,2), equações 1 (1,2), paridade 1 (0,8).

| # | Tópico | Referência (`REFERENCIAS`) |
|---|---|---|
| 1 | `logica-e-deducao` | 2022 Q1 |
| 2 | `divisao-e-restos` | 2022 Q2 |
| 3 | `multiplos-e-divisores` | 2023 Q3 |
| 4 | `areas-por-decomposicao` | 2025 Q5 |
| 5 | `paridade` | 2023 Q6 |
| 6 | `contagem-por-listagem` | 2022 Q6 |

`REFERENCIAS: [(u16, u16); 6] = [(2022, 1), (2022, 2), (2023, 3), (2025, 5), (2023, 6), (2022, 6)]` — todas da amostra
do tópico, nenhuma em `aulas/` nem em `banco/` (conferido em 2026-12-08). Números de questão 1, 2, 3, 5, 6, 6 (não
decrescem).

## Rubrica do lote (`rubrica_do_lote`)
Em toda questão os itens valem **6, 7 e 7** pontos; todo critério `resposta` vale **2** (como o lote 1). **16** itens
com `resposta` numérica e **2** sem: `obmep-f2-2-q4/b` e `obmep-f2-2-q6/b` (explicações).

## Questões
Notação: `resp` = resposta final; `erros` = valores errados (`resposta.numerica.erros`) com o id do erro; critérios
`id pontos [erro]`. O executor escreve enunciado, solução, `ideia` e os textos dos erros (`tipo`, `descricao` com o
número, `origem`, `reacao` genérica) com palavras próprias, a partir destes dados. Todo erro listado é usado por um valor
ou por um critério (o validador acusa erro sem uso).

### q1 — `logica-e-deducao` — ref. OBMEP 2022, 2ª fase, Q1 (Mila)
- **Referência (observacao):** "Só a estrutura: símbolos que valem números inteiros diferentes, tirados de uma faixa
  dada, num quadro com a soma de cada linha ou coluna; os valores saem um a um, combinando somas e descartando valores
  repetidos."
- **Dados:** Mila tem cinco carimbos — sol (S), lua (L), estrela (E), nuvem (N) e raio (R). Cada carimbo vale um número
  inteiro de 6 a 11, carimbos diferentes valem números diferentes e um dos números de 6 a 11 não é valor de nenhum
  carimbo. Ela carimbou um cartão de três linhas e quatro colunas e escreveu embaixo de cada coluna a soma dos valores
  dela. Figura (letras separadas por dois espaços, somas na última linha): `S  L  E  R` / `S  L  N  N` / `L  S  S  L` /
  `20 19 28 24`. O enunciado diz também em palavras as quatro colunas, de cima para baixo (sol, sol, lua; lua, lua, sol;
  estrela, nuvem, sol; raio, nuvem, lua) e as somas 20, 19, 28 e 24.
- **Valores (únicos):** S = 7, L = 6, E = 11, N = 10, R = 8; o 9 fica sem carimbo.
- **(a)** Quanto vale o sol? — `resp` 7; `erros` 10 `e-esquece-a-lua` (divide a 1ª soma por 2, como se a coluna tivesse
  só os dois sóis: 20 ÷ 2), 1 `e-diferenca-e-o-valor` (20 − 19 é a diferença entre sol e lua, e não o valor do sol).
  Critérios: `a-resposta 2`, `a-colunas 4 [e-esquece-a-lua]` (as duas primeiras colunas juntas têm 3 sóis e 3 luas:
  20 + 19 = 39, então sol + lua = 13; a 1ª coluna é esse par mais um sol: 20 − 13 = 7).
- **(b)** Quanto vale o raio? — `resp` 8; `erros` 7 `e-repete-valor` (aceita nuvem 11 e raio 7, sem ver que 7 já é o
  sol). Critérios: `b-resposta 2`, `b-par 3` (lua 6; estrela + nuvem = 28 − 7 = 21, e entre 8, 9, 10 e 11 só 10 e 11
  somam 21), `b-diferentes 2 [e-repete-valor]` (raio + nuvem = 24 − 6 = 18: nuvem 11 daria raio 7, valor do sol; logo
  nuvem 10 e raio 8).
- **(c)** Quanto valem, somados, os cinco carimbos (um de cada)? — `resp` 42; `erros` 91 `e-soma-o-cartao` (soma as
  quatro colunas, as 12 casas do cartão: 20 + 19 + 28 + 24), 41 `e-repete-valor` (com raio 7 e estrela 10:
  7 + 6 + 10 + 11 + 7). Critérios: `c-resposta 2`, `c-estrela 3 [e-repete-valor]` (estrela = 21 − 10 = 11),
  `c-soma 2 [e-soma-o-cartao]` (7 + 6 + 11 + 10 + 8 = 42, um carimbo de cada).
- **Definições obrigatórias:** "vale" = o número do carimbo; "soma da coluna" = soma dos valores dos três carimbos da
  coluna; "um de cada" (item c).
- **Disposição:** a oficial tem 4 linhas com somas ao lado, valores 1 a 5 todos usados e pede O, B, M e "qual letra é o
  5"; aqui são colunas com somas embaixo, faixa 6 a 11 com um valor sobrando, o 1º valor sai de duas colunas juntas e o
  item (c) pede o total.
- **Teste:** percorre os 6⁵ = 7776 jeitos de dar a cada carimbo um valor de 6 a 11 (no teste, `6..=11` em 5 laços):
  com valores diferentes (720 casos) só (7, 6, 11, 10, 8) cumpre as somas; sem exigir diferentes, cumprem exatamente 2,
  e o outro é (7, 6, 10, 11, 7) — é dele que saem os valores de `e-repete-valor` (7 e 41). 2º caminho: (20 + 19) ÷ 3 =
  13 e 20 − 13 = 7. A figura do JSON (lida com `grade`) é a das constantes `CARTAO` e `SOMAS`.
- **Números da oficial evitados:** somas 4, 7, 10, 12 e valores 1 a 5 não aparecem; nenhuma resposta (7, 8, 42) é
  número da oficial. Coincidências: nenhuma.

### q2 — `divisao-e-restos` — ref. OBMEP 2022, 2ª fase, Q2 (sem personagem)
- **Referência:** "Só a estrutura: marcas igualmente espaçadas de três tipos, conforme a posição seja múltipla de um
  número maior, de um menor ou de nenhum dos dois; contar as marcas de um tipo, achar a posição da n-ésima marca de um
  tipo e a marca que fica a uma distância dada dela."
- **Dados:** o mostrador do relógio da escola tem 60 marcas, uma em cada minuto, contadas a partir do 12 (a marca do 12
  é a do minuto 0) no sentido horário, até o minuto 59. As marcas dos minutos múltiplos de 15 são **grandes**; as dos
  outros múltiplos de 5 são **médias**; as demais são **pequenas**. A 1ª marca pequena é a do minuto 1.
- **(a)** Quantas marcas pequenas tem o mostrador? — `resp` 48; `erros` 56 `e-esquece-as-medias` (60 − 4, tira só as
  grandes), 44 `e-grandes-duas-vezes` (tira 12 médias, uma por múltiplo de 5, e mais as 4 grandes). Critérios:
  `a-resposta 2`, `a-tipos 4 [e-grandes-duas-vezes]` (12 marcas em múltiplos de 5, das quais 4 são grandes e 8 médias;
  60 − 12 = 48).
- **(b)** Em que minuto fica a 25ª marca pequena? — `resp` 31; `erros` 25 `e-conta-todas` (conta todas as marcas como
  pequenas e responde o minuto 25), 30 `e-esquece-o-resto` (25 = 6 × 4 + 1 e responde 6 × 5). Critérios:
  `b-resposta 2`, `b-blocos 3 [e-conta-todas]` (cada bloco de 5 minutos, que começa num múltiplo de 5, tem 4 marcas
  pequenas), `b-divisao 2 [e-esquece-o-resto]` (25 = 6 × 4 + 1: passam 6 blocos, minutos 0 a 29, e a 1ª pequena do 7º
  bloco é o minuto 31).
- **(c)** O ponteiro dos minutos está na 25ª marca pequena e anda 100 minutos. Mostre que ele para numa marca pequena e
  diga qual é o número de ordem dela entre as marcas pequenas. — `resp` 9; `erros` 29 `e-anda-em-pequenas` (anda 100
  marcas pequenas: 25 + 100 = 125 e 125 − 2 × 48 = 29), 11 `e-minuto` (responde o minuto, e não a ordem). Critérios:
  `c-resposta 2`, `c-volta 3 [e-anda-em-pequenas]` (31 + 100 = 131 e 131 − 2 × 60 = 11: para no minuto 11, que não é
  múltiplo de 5), `c-ordem 2 [e-minuto]` (antes do minuto 11 há 2 blocos completos, 8 pequenas, e o 11 é a 1ª do 3º:
  a 9ª).
- **Definições obrigatórias:** "minuto m" = a marca a m minutos do 12; "múltiplo"; "número de ordem" (contado a partir
  do 12, no sentido horário); "anda 100 minutos" (passa pelo 12 e continua, sempre no sentido horário).
- **Disposição:** a oficial é uma régua reta (pede uma distância, depois a contagem, depois a marcação a uma distância);
  aqui é um círculo (a volta entra no item c), e a ordem é contagem → posição → marca depois de andar.
- **Teste:** constrói as 60 marcas e o tipo de cada uma; (a) conta; (b) percorre as pequenas até a 25ª; (c) simula 100
  minutos marca a marca (`(31 + k) % 60`) e acha a ordem da marca final entre as 48 pequenas. 2º caminho: (a) 60 − 60 ÷
  5; (b) 25 = 6 × 4 + 1 → 6 × 5 + 1; (c) 131 % 60 = 11 e 11 = 2 × 5 + 1 → 2 × 4 + 1. Erros pelas regras (o de (c) com
  `(25 + 100 − 1) % 48 + 1`). `confere_resposta_fora_dos_dados` nos três itens.
- **Números da oficial evitados:** 30 cm, 11ª, 3ª, 215ª, 73 mm e as respostas oficiais (12 mm, 240, 39ª média) não
  aparecem como dado nem resposta. **Coincidências a registrar:** (1) as marcas médias a cada 5 — mesmo papel da régua
  oficial (média a cada 5 mm); ficou porque é a divisão das horas no mostrador, e as grandes (15) e a volta (60) mudam
  toda a conta; (2) o valor de erro 11 (`e-minuto`) é o "11ª" da oficial, em outro papel.

### q3 — `multiplos-e-divisores` — ref. OBMEP 2023, 2ª fase, Q3 (Yuri)
- **Referência:** "Só a estrutura: cartões numerados postos em fila, com a regra de que, de dois vizinhos, um é
  múltiplo do outro; os números que têm poucos múltiplos e divisores na coleção ficam presos às pontas e limitam o
  tamanho da fila."
- **Dados:** Yuri tem 11 placas, numeradas de 2 a 12, uma de cada número. Ele monta **trilhas**: filas de placas
  diferentes, da esquerda para a direita, em que, para quaisquer duas placas vizinhas, o número de uma é múltiplo do
  número da outra. Ele não precisa usar todas as placas.
- **(a)** Qual é o menor número de placas de uma trilha que começa com a placa 9 e termina com a placa 10? — `resp` 5;
  `erros` 4 `e-conta-as-ligacoes` (conta as 4 ligações de 9, 3, 6, 2, 10, e não as placas). Critérios: `a-resposta 2`,
  `a-forcadas 2` (a única vizinha possível do 9 é o 3; as do 10 são o 2 e o 5; o 3 e o 2 não podem ser vizinhos, então
  falta ao menos uma placa entre eles), `a-trilha 2 [e-conta-as-ligacoes]` (mostra 9, 3, 6, 2, 10 e conta 5 placas).
- **(b)** Quantas trilhas diferentes começam com a placa 9 e terminam com a placa 10? — `resp` 8; `erros` 2
  `e-so-as-mais-curtas` (conta só as de 5 placas, 9-3-6-2-10 e 9-3-12-2-10). Critérios: `b-resposta 2`,
  `b-pontas 3` (toda trilha dessas começa 9, 3 e termina 2, 10; o 5 não entra, pois só pode ficar ao lado do 10; o meio
  liga o 3 ao 2 com placas de 4, 6, 8 e 12), `b-lista 2 [e-so-as-mais-curtas]` (lista as 8: meios 6; 12; 6-12; 12-6;
  12-4; 6-12-4; 12-4-8; 6-12-4-8).
- **(c)** Qual é o maior número de placas que uma trilha pode ter? — `resp` 9; `erros` 11 `e-usa-todas` (todas as
  placas), 10 `e-so-tira-o-sete` (tira o 7, cujo dobro passa de 12, e esquece o 11). Critérios: `c-resposta 2`,
  `c-isoladas 3 [e-usa-todas]` (o 7 e o 11 não têm vizinha possível: nenhum outro número de 2 a 12 é múltiplo ou divisor
  deles), `c-exemplo 2` (mostra 5, 10, 2, 8, 4, 12, 6, 3, 9).
- **Definições obrigatórias:** "múltiplo", com o exemplo "12 é múltiplo de 6 porque 12 = 6 × 2" (sem 5, 8 ou 9, que
  são respostas); "começa com" = placa da ponta esquerda; trilhas com as mesmas placas em outra ordem são diferentes.
- **Disposição:** a oficial (cartões 1 a 9) pede construções (7 cartões começando com 6 e 2; 8 cartões; 3 cartões com 5
  e 7) e prova de impossibilidade com os nove; aqui (placas 2 a 12, sem o 1) os três itens pedem números: o menor
  caminho entre duas placas, quantos caminhos, o máximo.
- **Teste:** busca em profundidade de todas as trilhas (sequências de placas distintas com a regra): são 473 trilhas
  (contando as de uma placa); as de 9 a 10 são exatamente 8, a menor com 5 placas e 2 delas com 5 placas; o maior
  tamanho é 9, atingido só por 5-10-2-8-4-12-6-3-9 e pela inversa. 2º caminho: (a) e (b) contam os caminhos de 3 a 2 no
  grafo {2, 3, 4, 6, 8, 12} e somam as 4 placas fixas; (c) as placas sem vizinha são exatamente 7 e 11. Erros pelas
  regras.
- **Números da oficial evitados:** nenhum dado oficial (6 e 2 iniciais, 7 e 8 cartões, 5 e 7) é dado aqui. **Coincidência
  a registrar:** a resposta 9 de (c) é o "nove cartões" da oficial (tamanho da fila): lá 9 é impossível, aqui é o
  máximo; ficou porque sai da coleção 2 a 12, e trocar a coleção (2 a 15) leva o máximo a 11 com prova longa demais.

### q4 — `areas-por-decomposicao` — ref. OBMEP 2025, 2ª fase, Q5 (Bento)
- **Referência:** "Só a estrutura: figura numa malha montada com peças de uma e de duas casas; a área sai de contar
  casas inteiras e metades, e cada peça de duas casas cobre uma casa de cada tipo, o que limita quantas cabem e dá o
  menor número de peças."
- **Dados:** numa malha de quadradinhos de 1 cm, Bento desenha um triângulo com dois lados de 8 cm sobre linhas da malha
  (um deitado, embaixo, e um em pé, à esquerda, formando um canto reto) e o terceiro lado cortando os quadradinhos pela
  diagonal. Dentro do triângulo ficam quadradinhos inteiros, que formam uma **escada** de 7 degraus (linhas de 1, 2, …,
  7 quadradinhos, de cima para baixo), e metades de quadradinho ao longo do lado inclinado. Figura (8 linhas, `#` =
  quadradinho inteiro, `\` = metade): `\`, `#\`, `##\`, …, `#######\`. Peças: **quadradinho** (1 cm por 1 cm) e
  **dominó** (2 quadradinhos lado a lado, 1 cm por 2 cm, pode ser girado); as peças seguem as linhas da malha, não se
  sobrepõem e não saem da escada.
- **(a)** Qual é a área do triângulo? — `resp` 32, `unidade` `cm²`; `erros` 28 `e-so-os-inteiros` (só os quadradinhos
  inteiros), 36 `e-meio-como-inteiro` (conta cada metade como um quadradinho), 64 `e-esquece-a-metade` (8 × 8).
  Critérios: `a-resposta 2`, `a-decompoe 4 [e-so-os-inteiros]` (1 + 2 + … + 7 = 28 inteiros e 8 metades, que somam 4:
  28 + 4 = 32).
- **(b)** Explique por que não dá para cobrir a escada só com dominós, mesmo ela tendo um número par de quadradinhos. —
  **sem** `resposta`. Critérios: `b-cores 4` (pinta a escada como um tabuleiro de xadrez: 16 quadradinhos de uma cor e
  12 da outra), `b-domino 3 [e-area-par-basta]` (cada dominó cobre um quadradinho de cada cor, então só dominós cobririam
  tantos de uma cor quanto da outra).
- **(c)** Bento quer cobrir a escada inteira com dominós e quadradinhos usando o menor número possível de peças. Quantas
  peças ele usa? — `resp` 16; `erros` 14 `e-area-par-basta` (28 ÷ 2, achando que cabem 14 dominós), 12
  `e-conta-so-dominos` (responde o número de dominós, e não o de peças). Critérios: `c-resposta 2`,
  `c-limite 3 [e-area-par-basta]` (no máximo 12 dominós, um por quadradinho da cor que tem 12; sobram ao menos 4
  quadradinhos, cada um uma peça: 12 + 4 = 16), `c-exemplo 2 [e-conta-so-dominos]` (mostra uma arrumação com 12 dominós
  e 4 quadradinhos).
- **Definições obrigatórias:** "metade de quadradinho" (o triângulo que sobra quando a diagonal corta o quadradinho);
  "cobrir" (cada quadradinho da escada fica sob exatamente uma peça); "dominó pode ser girado".
- **Disposição:** a oficial usa malha triangular, triângulos e losangos, pede desenho de quadriláteros de área 8, a área de
  um retângulo parcialmente coberto e o número de losangos; aqui a malha é quadrada, a área é a do triângulo, o (b) é a
  explicação e o (c) pede o total de peças.
- **Teste:** (a) classifica os 64 quadradinhos do quadrado 8 × 8 pela posição em relação à diagonal (`i + j + 2 ≤ 8`
  inteiro, `i + j + 1 = 8` metade): 28 e 8, área `Fr` 32; 2º caminho 8 × 8 ÷ 2. (b) conta as cores (16 e 12). (c) busca
  exaustiva, com memória, do maior número de dominós que cabem na escada (estados = conjuntos de casas livres; o 1º
  quadradinho livre ou fica sozinho ou forma dominó com o da direita ou o de cima): 12; logo 28 − 12 = 16 peças; o teste
  mostra uma arrumação com 12 dominós. A figura do JSON tem 8 linhas, 28 `#` e 8 `\`, e nenhuma linha passa de 40
  colunas. `confere_unidade(q, "a", "cm²")`.
- **Números da oficial evitados:** área 1 cm² do triângulo, 8 cm² dos quadriláteros e a resposta oficial (6 losangos) não
  são dados nem respostas. **Coincidências a registrar:** o "8 cm" do lado aqui é medida, e o "8 cm²" da oficial é área;
  a resposta 16 de (c) é o número de triângulos do triângulo oficial (área dele), em outro papel.

### q5 — `paridade` — ref. OBMEP 2023, 2ª fase, Q6 (Luna)
- **Referência:** "Só a estrutura: fichas em casas de duas cores alternadas, movidas aos pares a cada etapa; a quantidade
  de fichas nas casas de uma cor muda de 2 em 2, e essa paridade decide o que é possível alcançar."
- **Dados:** uma fila de 7 casas numeradas de 1 a 7, da esquerda para a direita, com uma ficha em cada casa. Um
  **lance** de Luna: ela escolhe duas fichas (podem estar na mesma casa) e move cada uma para uma casa vizinha, cada uma
  para o lado que quiser, sem sair da fila. Uma casa pode ter várias fichas. Figura: `o  o  o  o  o  o  o` sobre
  `[1][2][3][4][5][6][7]`.
- **(a)** Qual é o menor número de lances para juntar as 7 fichas na casa 2? — `resp` 8; `erros` 16
  `e-um-passo-por-lance` (soma das distâncias até a casa 2), 5 `e-so-a-mais-longe` (só a ficha da casa 7). Critérios:
  `a-resposta 2`, `a-limite 2 [e-um-passo-por-lance]` (as fichas precisam andar 1 + 0 + 1 + 2 + 3 + 4 + 5 = 16 casas e
  cada lance anda 2: ao menos 8), `a-exemplo 2` (mostra 8 lances que juntam tudo na casa 2).
- **(b)** Depois de alguns lances, qual é o maior número de fichas que pode haver, ao mesmo tempo, nas casas de número
  ímpar? — `resp` 6; `erros` 7 `e-todas` (todas as fichas, sem olhar a paridade), 4 `e-nao-muda` (acha que a
  quantidade nas casas ímpares nunca muda). Critérios: `b-resposta 2`, `b-invariante 3 [e-todas]` (cada ficha que anda
  troca de casa ímpar para par ou ao contrário, então num lance a quantidade nas casas ímpares muda em 2 para menos, 0
  ou 2 para mais; começa em 4, logo é sempre par e não chega a 7), `b-exemplo 2 [e-nao-muda]` (mostra lances que deixam
  6 fichas em casas ímpares).
- **(c)** Em quantas casas da fila é possível juntar as 7 fichas? — `resp` 3; `erros` 7 `e-qualquer-casa`, 4
  `e-troca-par-impar` (as 4 casas ímpares). Critérios: `c-resposta 2`, `c-impar 3 [e-qualquer-casa]` (juntar numa casa
  ímpar deixaria 7 fichas, número ímpar, nas casas ímpares: impossível pelo item b), `c-par 2 [e-troca-par-impar]`
  (mostra que dá nas casas 2, 4 e 6).
- **Definições obrigatórias:** "casa vizinha" (a do lado, número 1 a mais ou a menos); "juntar" (as 7 fichas na mesma
  casa ao mesmo tempo); "duas fichas" são duas fichas diferentes.
- **Disposição:** a oficial é um tabuleiro circular de 6 setores, as duas bolinhas andam em sentidos opostos e os itens
  são construir, explicar o invariante, provar a impossibilidade; aqui é uma fila com pontas, as fichas andam para onde
  quiserem e os três itens pedem números (mínimo, máximo, quantas casas).
- **Teste:** busca em largura nos estados (quantas fichas em cada casa; 1716 distribuições de 7 fichas em 7 casas):
  alcança exatamente 848, que são todas as que têm número par de fichas nas casas ímpares; distância até "7 na casa 2" =
  8; o maior número em casas ímpares entre os alcançados é 6; as distribuições "7 numa casa" alcançadas são as das
  casas 2, 4 e 6. 2º caminho: (a) 16 ÷ 2; (b) paridade conferida em cada lance gerado; (c) casas pares. Erros pelas
  regras. Figura: 7 fichas e 7 casas.
- **Números da oficial evitados:** 6 setores e as 3 etapas não são dados. **Coincidência a registrar:** a resposta 6 de
  (b) é o número de setores da oficial, em outro papel.

### q6 — `contagem-por-listagem` — ref. OBMEP 2022, 2ª fase, Q6 (Ravi)
- **Referência:** "Só a estrutura: caminhos num tabuleiro com três tipos de passo, pintado com três cores que se sucedem
  a cada passo; contar os caminhos curtos que voltam ao início e usar a sequência de cores para decidir onde um caminho
  pode terminar e se ele passa por todas as casas."
- **Dados:** o robô de Ravi anda num tabuleiro de 4 linhas e 4 colunas; cada casa tem uma letra (figura, letras
  separadas por espaço, linha de cima primeiro): `A B C A` / `B C A B` / `C A B C` / `A B C A`. Cada **passo** leva o
  robô para a casa vizinha à direita, para a de baixo ou para a casa na diagonal acima e à esquerda; ele nunca sai do
  tabuleiro. O enunciado diz em palavras a regra das letras: andando para a direita ou para baixo, a letra segue A, B,
  C, A, …, e as quatro linhas são as da figura.
- **(a)** Saindo da casa do canto de cima à esquerda, quantos caminhos de 3 passos terminam nessa mesma casa? — `resp`
  2; `erros` 6 `e-esquece-a-borda` (as 3 × 2 × 1 ordens de um passo de cada tipo, sem olhar a borda). Critérios:
  `a-resposta 2`, `a-um-de-cada 2` (para voltar, o caminho usa um passo de cada tipo), `a-borda 2 [e-esquece-a-borda]`
  (do canto, a diagonal não pode vir antes dos outros dois: sobram direita-baixo-diagonal e baixo-direita-diagonal).
- **(b)** Explique por que, saindo de uma casa com a letra B, o robô não consegue passar por todas as casas do
  tabuleiro, uma vez cada. — **sem** `resposta`. Critérios: `b-letras 4 [e-ignora-o-ciclo]` (cada passo leva de A para
  B, de B para C e de C para A), `b-contagem 3 [e-so-conta-casas]` (um passeio pelas 16 casas a partir de B passaria por
  6 casas B, 5 C e 5 A; o tabuleiro tem 5 B, 5 C e 6 A).
- **(c)** Saindo da casa do canto de cima à direita, o robô dá 6 passos. Em quantas casas diferentes ele pode parar? —
  `resp` 5; `erros` 6 `e-todas-da-letra` (todas as casas A). Critérios: `c-resposta 2`,
  `c-letra 3 [e-ignora-o-ciclo]` (6 passos levam de A para A: só as 6 casas A podem ser o fim),
  `c-longe 2 [e-todas-da-letra]` (a casa A do canto de baixo à esquerda fica de fora: andar 3 colunas para a esquerda pede
  3 diagonais, que sobem 3 linhas, e terminar 3 linhas abaixo pede mais 6 passos para baixo, 9 passos ao todo; as
  outras 5 são alcançadas, com um caminho para cada).
- **Definições obrigatórias:** "caminho de 3 passos" (a sequência dos passos; dois caminhos são diferentes se algum
  passo muda); "passar por todas as casas uma vez cada" (a casa de saída conta como visitada).
- **Disposição:** a oficial é uma colmeia hexagonal de três cores com uma abelha: (a) desenhar um caminho de 3 passos que
  volta, (b) cor depois de 8 passos, (c) impossibilidade saindo do branco; aqui a malha é quadrada, (a) conta os
  caminhos que voltam, (b) é a impossibilidade e (c) conta as casas de chegada.
- **Teste:** (a) gera os 3³ = 27 caminhos de 3 passos do canto (cortando os que saem): 2 voltam; (b) busca em
  profundidade dos passeios pelas 16 casas a partir de cada casa B: nenhum (e a contagem de letras 6/5/5 confere com a
  figura); (c) gera os caminhos de 6 passos a partir do canto de cima à direita (43 caminhos) e as casas de chegada: 5,
  todas com a letra A, sem o canto de baixo à esquerda. 2º caminho: a letra da casa (linha + coluna) dividida por 3
  deixa o resto que sobe 1 a cada passo. A figura do JSON é a das constantes.
- **Números da oficial evitados:** "oito passos" não é dado aqui. **Coincidência a registrar:** os "3 passos" do item (a)
  são os da oficial, no mesmo papel; é estrutural (o menor caminho que volta tem um passo de cada tipo) e o item pede a
  contagem, e não o desenho.

## Passos
1. **As 6 questões** — arquivo: `banco/obmep-f2-2.json`. A seção "Questões" é a fonte: dados, respostas, erros (ids e
   valores), critérios (ids, pontos, erros). Enunciados com palavras próprias, com as "Definições obrigatórias".
   `solucao`: passos curtos, cada um começando com "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item numérico cita
   a resposta dele; nada de letra no lugar de número. `ideia`: uma frase. Figuras de q1, q4, q5, q6 com até 40 colunas.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, soma dos critérios 20,
     erros usados, ids únicos entre listas) e os do passo 2. Sem o JSON, `lista_do_banco("obmep-f2-2")` falha.
2. **Testes do lote** — arquivos: `tests/banco_obmep_f2_2/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs`, no molde de `banco_obmep_f2_1/main.rs`: doc no topo (o que o lote prova), `#[path = "../comum/mod.rs"]
     mod comum;`, `mod parte1; mod parte2;`, `const ID: &str = "obmep-f2-2";`, `pub fn questao(n) -> Questao`
     (`questao_discursiva(ID, n)`), `const TOPICOS: [(&str, usize); 6]` (tabela acima, na ordem), `const REFERENCIAS:
     [(u16, u16); 6]`, `testes_gerais_do_lote!(discursivo: ID, Estilo::ObmepF2, TOPICOS, itens = 3, referencias =
     REFERENCIAS);` e `#[test] fn rubrica_do_lote()` (`confere_rubrica(…, &[6, 7, 7], &[2, 2, 2])`, 16 itens com
     resposta, `sem_resposta == [q4/b, q6/b]`).
   - Auxiliar usado por duas questões vai para o `main.rs`, com doc (previsto: nenhum; a busca em largura da q5 e a
     busca em profundidade da q6 são de uma questão só). Literais repetidos viram constantes (`MARCAS = 60`, `CASAS = 7`
     etc.).
   - `parte1.rs`: `q1_carimbos_do_cartao`, `q2_marcas_do_relogio`, `q3_trilha_de_placas`; `parte2.rs`:
     `q4_escada_de_dominos`, `q5_fichas_na_fila`, `q6_robo_das_letras`. Cada teste: guarda os dados (ou lê a figura),
     monta o cenário e faz a força bruta da coluna "Teste" **afirmando o tamanho do espaço**, refaz cada resposta pelo
     2º caminho, calcula cada valor de erro pela regra, e chama `confere_item_numerico` (resposta, erros do item, dados
     citados no enunciado), `confere_resposta_fora_dos_dados` (itens numéricos), `confere_criterios_da_questao` (as três
     tabelas de critérios) e `confere_solucao_do_item` com as contas-chave montadas por `format!` (ex.: q1 (a)
     `"20 + 19 = 39"`, q2 (c) `"131"`, q4 (a) `"28 + 4 = 32"`).
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f2_2` → 16 passed (9 da macro + `rubrica_do_lote` + 6). Com
     um valor de erro trocado no JSON, falha o teste da questão; com um critério a mais, falham a validação e a rubrica.
3. **Conferência final e commit** no branch `feat/banco-obmep-f2-2`: ler cada `reacao` contra cada item e critério que
   aponta o erro; corpo do commit com a linha de conferência no PDF de cada questão (lição 2, com as coincidências
   listadas aqui) e toda troca em relação a esta ficha (antigo, novo, motivo), conferida com
   `grep -rni "<termo antigo>" banco/obmep-f2-2.json crates/olimpic-core/tests/banco_obmep_f2_2/`.

## Paralelismo
Roda em paralelo com `mapa-amostra-obm` (onda 9), cada um no seu worktree, com arquivos disjuntos:
- `../Olimpic-wt/banco-obmep-f2-2`: `banco/obmep-f2-2.json`, `crates/olimpic-core/tests/banco_obmep_f2_2/`.
- `../Olimpic-wt/mapa-amostra-obm`: `curriculo/mapa-curricular.json`, `docs/mapa-curricular.md`,
  `crates/olimpic-core/tests/curriculo.rs`.

O mapa novo só acrescenta fontes e questões da OBM: não muda a amostra da OBMEP que este lote cita. Os dois são agentes
pesados; enquanto a onda 8 ocupa as 2 vagas, esperam (`scripts/resources.sh --wait`).

## Ordem de merge
(onda 8: feat/banco-obmep-f1-2 → feat/banco-canguru-2) → feat/banco-obmep-f2-2 → feat/mapa-amostra-obm

Nenhum dos dois depende da onda 8 nem um do outro: quem passar primeiro pelo crítico e pelo portão pode mergear
primeiro. Quem vier depois de outro merge faz `git merge main` no worktree e roda `scripts/wt.sh gate` de novo (as
referências inéditas passam a ser conferidas contra as listas novas).

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f2_2` → 16 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f2_1` → 16 passed (o mesmo de antes; a referência inédita entre
      listas passa dos dois lados).
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas` → passa.
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa (o
      simulado novo aparece na escolha; glifos do banco).
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f2-2.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']),[x['topico'] for x in q],[(x['referencia']['ano'],x['referencia']['questao']) for x in q])"`
      → `obmep-f2 6 18 16 120`, os 6 tópicos na ordem da tabela e as 6 referências de `REFERENCIAS`.
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f2-2.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `grep -cE "Mila|Yuri|Bento|Luna|Ravi" banco/obmep-f2-2.json` → maior que 0, e
      `grep -cE "\b(Lia|Téo|Nina|Rui|Vera|Gil|Hana|Ivo|Ana|Bruno|Clara|Pedro|Laura|Roberta|Marco|Alice|Beatriz)\b" banco/obmep-f2-2.json` → 0.
- [ ] `git diff --stat main...HEAD` → só `banco/obmep-f2-2.json` e `crates/olimpic-core/tests/banco_obmep_f2_2/`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 6 questões.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF, confirma estrutura, ausência de cópia
      (frases, ordem das frases e dos itens), cenário possível, leitura única, nível de 6º ano e que cada valor de erro
      sai da origem descrita.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Número da oficial no mesmo papel (q2 "5", q3 "9", q6 "3 passos") | certa nesses três | Coincidências listadas aqui, com o motivo; linha no commit; o crítico decide se pede troca |
| q6 lida de outro jeito ("diagonal acima e à esquerda", "caminho") | média | Definições obrigatórias; a figura dá as letras e o enunciado diz a regra; força bruta sobre o tabuleiro lido do JSON |
| q5 com lance ambíguo (mesma ficha duas vezes, as duas para o mesmo lado) | média | "duas fichas diferentes", "cada uma para o lado que quiser"; a busca em largura usa exatamente essa regra |
| q4 (b) e (c) parecidos com uma aula de coloração (`cobrir-tabuleiros`) | média | A referência é inédita; a aula cita outra questão; o item (a) de área por metades é o centro do tópico e a `observacao` descreve as duas partes |
| Critério de justificativa vago para a autoavaliação | média | Cada `descricao` diz o fato concreto (números da coluna de critérios); o crítico lê cada um contra a solução |
| Conflito com `mapa-amostra-obm` ou com a onda 8 | baixa | Arquivos disjuntos; merge sequencial com `git merge main` antes do 2º portão |

## Ressalvas pendentes afetadas
Nenhuma (o lote não toca `tests/comum/` nem as pastas `aulas_*`).
