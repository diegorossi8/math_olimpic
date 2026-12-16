# Plano: banco-canguru-2

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 8 de `docs/planos/banco-lotes-2.md`: simulado 2 do Canguru
de Matemática Brasil, Nível E. São 24 questões objetivas originais (8 de 3, 8 de 4 e 8 de 5 pontos), com figuras só em
texto monoespaçado.
**Tipo de entrega:** conteudo   **Data:** 2026-12-08

Este plano segue o plano comum `docs/planos/banco-lotes-2.md`, que fixa referências, tópicos, letras, a lista fechada de
arquivos, o aceite padrão e as lições 1 a 15. Vale também o plano-mestre `docs/planos/banco-e-simulados.md`. O lote só
começa depois do merge de `banco-infra-lotes-2` no `main`, porque usa a macro `testes_gerais_do_lote!`, a faixa da
referência lida de `Valores::PorFaixa` e a regra de referência inédita entre listas. O lote também precisa de
`simulados-e-historico` no `main` para rodar os testes de app do aceite.

## Objetivo
Criar `banco/canguru-2.json`, o segundo simulado completo e válido do Canguru Nível E (`"simulado": "canguru"`, 24
questões com valores 3/4/5 nas faixas oficiais). Um teste recalcula cada gabarito, cada distrator e cada erro previsto.
O aluno passa a ter dois simulados do Canguru para escolher.

## Fora do escopo
- Qualquer arquivo fora da lista fechada: `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros
  `banco/*.json` e `curriculo/`. Se faltar algo, o executor para e devolve ao orquestrador.
- Questões do Canguru 2025, porque o PDF é desenhado em curvas, e de 2021, que fica fora da amostra.
- Figura com mais de 40 colunas, em perspectiva ou curva. Toda figura é grade de caracteres ASCII (`#`, `.`, `=`, `H`,
  `|`, `-`, `+`, `*`, letras e algarismos).

## Trocas de referência em relação ao plano comum
As duas trocas usam reservas da mesma faixa e do mesmo tópico (`logica-e-deducao`), como o plano comum permite, e o motivo
vai no commit.

| Posição | Plano comum | Fica | Motivo |
|---|---|---|---|
| 3 | 2022 Q3 (mover uma moeda para cada linha e coluna ter 2) | **2026 Q7** (reserva 1–8): quadriculado em que cada linha e coluna tem um de cada; qual é o bloco destacado | A 2022 Q3 repete a estrutura da posição 19 (2024 Q21: 2 por linha e por coluna) no mesmo simulado. Ela também se parece com a q05 da `obmep-f1-2` (vasos 2 por linha e coluna), da mesma onda |
| 15 | 2023 Q15 (menor número de cores) | **2024 Q11** (reserva 9–16): tirar de uma pilha, em sequência, o k-ésimo, o (k+1)-ésimo… de baixo; como fica a pilha | A `obmep-f1-2` (q07, 2024 Q7) já tem uma de menor número de cores na mesma onda. Além disso, a lista oficial da 2023 Q15 (2, 3, 4, 5, 6) cobre todas as respostas plausíveis, então qualquer lista nova repetiria 4 números dela |

As referências 2026 Q7 e 2024 Q11 não estão em `aulas/` nem em `banco/` (conferido em 2026-12-08), e cada uma fica na faixa
da sua posição.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `testes_gerais_do_lote!` (9 testes gerais, entre eles `ordem_de_dificuldade`, que confere que a referência da posição *i* está na faixa de *i*) | `crates/olimpic-core/tests/comum/banco.rs` (de `banco-infra-lotes-2`) | `testes_gerais_do_lote!(objetivo: ID, Estilo::Canguru, TOPICOS, letras = [4, 5, 5, 5, 5], referencias = REFERENCIAS, anos = [2022, 2023, 2024, 2026]);` |
| `questao`, `confere_erros_ligados`, `sem_sufixo`, `letra_da_correta`, `mesmo_valor` | `tests/comum/banco.rs` | `questao(n)` local embrulha `comum::banco::questao(ID, n)`, como em `banco_canguru_1/main.rs` |
| `confere_alternativas_por`, `confere_gabarito_texto`, `confere_formulas`, `erros_das_alternativas`, `erros_da_tabela`, `confere_enunciado`, `numero_do_texto`, `cita`, `permutacoes`, `combinacoes`, `so_um` | `tests/comum/aulas.rs` | Conferência de cada questão |
| `figura_da`, `grade`, `casas_cheias`, `normaliza`, `orientacoes`, `colocacoes`, `pecas_cobrem` | `tests/comum/figuras.rs` | Leitura das figuras do JSON; cobertura de peças na q10 |
| Modelo do lote 1 (doc, `questao(n)`, `TOPICOS`, três faixas) | `crates/olimpic-core/tests/banco_canguru_1/` | Mesma organização: `main.rs` + `faixa3.rs`, `faixa4.rs`, `faixa5.rs` |
| PDFs do Nível E 2022, 2023, 2024, 2026 | `/mnt/c/Olimpic/provas/` (fora do git; o worktree não tem a pasta) | Conferência de cada referência |

## Arquivos (lista fechada)
- `banco/canguru-2.json` (novo):
  - `id` `canguru-2`, `simulado` `canguru`;
  - `titulo` `"Simulado 2 – Canguru de Matemática, Nível E"`, com o mesmo travessão "–" de `banco/canguru-1.json`;
  - questões `canguru-2-q01` … `canguru-2-q24`: `valor` 3 de q01 a q08, 4 de q09 a q16 e 5 de q17 a q24;
  - referência: `id` `ref`, `prova` `Canguru de Matemática Brasil`, `nivel` `Nível E`, sem `fase`.
- `crates/olimpic-core/tests/banco_canguru_2/main.rs`, `faixa3.rs`, `faixa4.rs` e `faixa5.rs`, todos novos.

## Regras desta ficha (além das lições 1 a 15 do plano comum)
- **Alternativas:**
  - números em ordem crescente;
  - nomes e rótulos na ordem da lista do enunciado (q01, q10, q11);
  - figuras, blocos, mapas, sequências e ordens de nomes em **ordem alfabética do texto da alternativa**, com linhas
    separadas por `/` e `#` antes de `.` (q03, q05, q07, q08, q12, q17, q22, q23).
  - A tabela já está nessa ordem, e as letras saem dela.
- **Números da oficial** (lição 1): nenhum dado oficial reaparece como dado, a lista de alternativas nunca é a oficial e o
  gabarito nunca é o oficial. Duas alternativas pequenas coincidem com alternativas oficiais, e o commit registra as
  duas:
  - q02: o 5, na lista oficial 4 a 8;
  - q09: o 5, na lista oficial 1 a 5.
- **Nomes de pessoas** (lição 15):
  - permitidos: Bento e Lívia (q09); Heitor, Cecília, Gael, Flora e Ravi (q11); Joca e Malu (q20); Pietra, Caetano e Nalu
    (q23). As outras questões não têm pessoa;
  - proibidos: os nomes das provas Canguru E da amostra, os do `canguru-1` (Léo, Mara, Rui, Ari, Bia, Cadu, Davi, Eva, Teo,
    Rute, Pio, Zilda, Nando) e os avatares (Ana, Bruno, Clara).
- **Toda figura é dita também em palavras:** o que cada caractere é, o que é vizinho (lado comum) e de onde se olha.
  Largura máxima de 40 colunas.
- **Glifos:** só os das aulas. Pares usam hífen ASCII.

## Distribuição de tópicos (`TOPICOS`, conferida por `topicos_seguem_a_tabela`)
| Tópico | Questões | Posições |
|---|---|---|
| `logica-e-deducao` | 6 | 3, 11, 15, 19, 23, 24 |
| `quebra-cabecas-visuais` | 5 | 2, 4, 8, 10, 18 |
| `equacoes-e-balancas` | 3 | 13, 16, 20 |
| `visao-espacial` | 3 | 7, 12, 21 |
| `simetria-e-transformacoes` | 3 | 5, 17, 22 |
| `galinhas-e-coelhos` | 2 | 9, 14 |
| `contagem-por-listagem` | 1 | 6 |
| `tabelas-graficos-e-media` | 1 | 1 |

`REFERENCIAS` (Canguru Nível E, na ordem do simulado):
`[(2023, 1), (2024, 2), (2026, 7), (2026, 4), (2023, 6), (2023, 7), (2024, 7), (2023, 8), (2024, 9), (2026, 10),
(2022, 11), (2026, 11), (2024, 13), (2026, 14), (2024, 11), (2024, 16), (2023, 18), (2022, 20), (2024, 21), (2023, 21),
(2026, 22), (2022, 23), (2024, 23), (2026, 24)]`.

Gabarito: A B E D A B E A | C E C B C B C B | C D A D D E E D. São A 4, B 5, C 5, D 5 e E 5, e nenhuma letra aparece três
vezes seguidas.

## Questões
Notação das alternativas, na ordem de A a E: `*` marca a correta e `[e-id]` marca o erro previsto que ela revela.

O executor escreve o enunciado, a solução, a `ideia` e os erros previstos a partir do "Enunciado-base", com palavras
próprias e sem frase nem ordem de frases da oficial. Todas as contas foram refeitas por força bruta em Python pelo
planejador em 2026-12-08.

### Faixa de 3 pontos (`faixa3.rs`)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 1 A | 2023 Q1 — "Só a estrutura: cinco coisas iguais começam juntas e param em momentos diferentes; pelo resultado na figura, qual parou primeiro" | Cinco torneiras iguais, P, Q, R, S e T, foram abertas ao mesmo tempo, cada uma sobre um balde igual, e jogam a mesma água por minuto. Cada uma foi fechada num momento diferente. Figura (uma linha por balde, `#` = um copo de água): `P ####`, `Q ##########`, `R ######`, `S ########`, `T #######`. Qual torneira foi fechada primeiro? | **P*** · Q [e-maior-e-primeiro] · R · S · T | Ordena pelos copos (4, 10, 6, 8, 7): a menor é P. 2º caminho: mesma vazão, então tempo aberta = água. Erro: a de mais água (Q). O teste lê as barras da figura |
| 2 B | 2024 Q2 — "Só a estrutura: andaime de andares com buracos e escadas entre andares; menor número de escadas para chegar a um ponto, sem pular buracos" | Andaime de 4 andares (figura, de cima para baixo; `=` piso, espaço é buraco, `H` escada que liga o andar de cima ao de baixo naquela coluna, `B` o pedreiro, `F` a caixa de ferramentas): `============ ===F` / `H     H    H H   ` / `= ======= =======` / `H       H    H   ` / `===== = =========` / `   H    H  H     ` / `B==== === =======`. Ele anda pelo piso, não pula buracos e sobe ou desce escadas. Menor número de escadas usadas até a caixa? | 3 [e-ignora-os-buracos] · **5*** · 9 · 10 [e-conta-todas] · 12 | Busca em largura no grafo de trechos de piso: 5 (sobe 3, desce 1, sobe 1). Só subindo não chega (o teste confere). Erros: ignorando buracos bastam 3; total de escadas da figura, 10. Oficial: lista 4 a 8 e gabarito 6. O 5 coincide numa alternativa e é registrado |
| 3 E | 2026 Q7 — "Só a estrutura: quadriculado em que cada linha e cada coluna têm um de cada tipo; escolher como fica um bloco destacado" | Quadriculado 4 × 4 de copos, com cores azul (A), verde (V), rosa (R) e laranja (L) e `.` para casa vazia: `V.LA` / `.VR.` / `.A??` / `.L??`. Cada linha e cada coluna deve ter um copo de cada cor. Como fica o bloco 2 × 2 marcado com `?` (linha de cima / linha de baixo)? | `A V / V R` [e-so-as-colunas] · `L R / A V` [e-so-as-linhas] · `R V / A L` · `V L / A V` [e-linhas-e-colunas-separadas] · **`V R / A V`*** | Percorre os 256 blocos e, para cada um, os 4^7 preenchimentos das casas vazias: só `V R / A V` completa o quadriculado. Erros: blocos que completam só com a regra das colunas, só com a das linhas, ou com cada regra sozinha mas não com as duas juntas (o teste confere cada propriedade). O 3º não cumpre nenhuma |
| 4 D | 2026 Q4 — "Só a estrutura: caminho num quadriculado com uma escala de distância; quanto se anda até um ponto marcado" | Trilha desenhada nas linhas de um quadriculado. A escala do mapa mostra 0 e 30 m separados por 5 lados de casa. A trilha sai do início e vai 2 lados para a direita, 2 para cima, 3 para a direita, 3 para baixo e 1 para a direita até a estrela (`*`). Depois segue 1 para cima e 2 para a direita até o fim. Quantos metros do início até a estrela? | 11 [e-conta-casas] · 55 [e-escala-pelas-marcas] · 60 · **66*** · 84 [e-ate-o-fim] | Soma os lados até a estrela (11) e multiplica por 30 ÷ 5 = 6. O teste refaz pela figura, contando os traços. Erros: 11 sem escala; a escala com 6 marcas (30 ÷ 6 = 5) dá 55; o caminho todo (14 × 6) dá 84. Oficial: 0 e 24, lista 6 a 16, nenhuma coincidência |
| 5 A | 2023 Q6 — "Só a estrutura: folha transparente desenhada, dobrada ao meio; o que se vê depois de dobrada" | Folha transparente de 4 linhas × 5 colunas, com `#` = casa pintada: `#....` / `..#..` / `....#` / `.#...`. Ela é dobrada na linha do meio (horizontal), e a metade de baixo vira por cima da de cima. Olhando de frente, como fica (linha de cima / linha de baixo)? | **`##.../..#.#`*** · `#..#./#.#..` [e-espelha-de-lado] · `#...#/.##..` [e-sem-espelhar] · `#..../..#..` [e-esquece-a-de-baixo] · `.##../..#.#` | Calcula linha 1 ∪ linha 4 e linha 2 ∪ linha 3. Erros: a metade de baixo virada também de lado (linhas invertidas da direita para a esquerda); só deslizada para cima (linha 1 ∪ linha 3, linha 2 ∪ linha 4); só a metade de cima |
| 6 B | 2023 Q7 — "Só a estrutura: objetos de tamanhos diferentes; quantos conjuntos de 3 se encaixam do maior para o menor" | Cinco vasos de tamanhos diferentes. Um vaso menor cabe dentro de qualquer maior. Uma torre de encaixe tem 3 vasos, um dentro do outro. Quantas torres diferentes dá para montar? (Duas torres são iguais quando usam os mesmos vasos.) | 3 [e-so-tamanhos-seguidos] · **10*** · 15 [e-multiplica] · 20 · 60 [e-ordem-importa] | `combinacoes(5, 3)` = 10, com a ordem forçada pelo tamanho. 2º caminho: lista explícita. Erros: só tamanhos vizinhos (123, 234, 345); 5 × 3; `permutacoes` de 3 entre 5 (60). Oficial: 4 discos, lista 1, 2, 4, 5, 6, nenhuma coincidência |
| 7 E | 2024 Q7 — "Só a estrutura: um bloco caiu de uma construção; qual podia ser a construção antes" | Mapa de pilhas de cubos: cada casa diz quantos cubos estão empilhados ali. Uma bola bateu e derrubou o cubo de cima de **uma** pilha, e o cubo rolou para longe. O mapa agora é `1 3 2 / 2 1 1`. Qual mapa pode ser o de antes? | `1 2 2 / 2 1 1` [e-tirou-em-vez-de-por] · `1 3 1 / 2 2 1` [e-mudou-de-pilha] · `1 3 2 / 2 1 1` [e-igual-ao-de-agora] · `1 4 2 / 2 1 2` [e-dois-cubos] · **`2 3 2 / 2 1 1`*** | Para cada opção, a diferença casa a casa contra o mapa de agora: só a última tem exatamente uma casa com +1 e as outras com 0. Erros: uma casa com −1; +1 numa e −1 noutra; nenhuma mudança; duas casas com +1 |
| 8 A | 2023 Q8 — "Só a estrutura: duas peças coladas, em qualquer ordem e com sobreposição, sobre uma base; qual resultado NÃO é possível" | Fita de 7 casas preta (`P`). Sobre ela se colam um adesivo cinza (`C`) de 4 casas seguidas e um branco (`B`) de 2 casas seguidas, um depois do outro, em qualquer ordem. O de cima cobre o de baixo onde se sobrepõem, e os adesivos não saem da fita. Qual fita **não** pode aparecer? | **`CBBCCPP`*** · `CCCCBBP` · `PCBBCPP` [e-nao-ve-a-sobreposicao] · `PCCCCPP` [e-esquece-que-o-branco-pode-sumir] · `PPBBCCC` | Percorre as 4 × 6 × 2 = 48 colagens (início do cinza, início do branco, ordem): 34 fitas possíveis, e a 1ª opção não está entre elas (o cinza visível iria da casa 1 à 5, que são 5 casas). Erros: fita com o cinza partido pelo branco (possível: branco por cima); fita sem branco (possível: cinza por cima do branco) |

### Faixa de 4 pontos (`faixa4.rs`)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 9 C | 2024 Q9 — "Só a estrutura: jogo em que acertar avança e errar volta uma casa sem sair da partida; pelas posições finais, contar os erros" | Bento e Lívia jogam 6 rodadas cada. Quem acerta anda 4 casas para a frente, e quem erra volta 1 casa, mas quem está na partida (casa 0) fica nela. Bento terminou na casa 3 e Lívia na casa 15. Quantos erros os dois fizeram ao todo? | 5 [e-conta-os-acertos] · 6 [e-esquece-o-erro-na-partida] · **7*** · 8 · 10 | Percorre as 2^6 sequências de cada um: Bento termina em 3 só com 5 erros, e Lívia em 15 só com 2 (um deles na partida). Total 7. Erros: acertos (1 + 4 = 5); Lívia contada como 16 − 15 = 1 erro (5 + 1 = 6). Oficial: +3, 4 lances, 4 e 8, lista 1 a 5. O 5 coincide numa alternativa e é registrado |
| 10 E | 2026 Q10 — "Só a estrutura: completar uma figura com quatro de cinco peças; qual peça sobra" | Buraco de 12 casas (figura, `#` buraco): `..#..` / `.##..` / `####.` / `.###.` / `..##.`. Peças: 1 dominó (`##`); 2 L de 3 casas (`##/#.`); 3 reta de 3 (`###`); 4 T de 4 (`###/.#.`); 5 quadrado 2 × 2. Podem ser giradas, não viradas. Com quatro delas, cobre-se o buraco sem sobra nem sobreposição. Qual peça fica de fora? | 1 · 2 · 3 · 4 [e-so-conta-casas] · **5*** | `pecas_cobrem` com girar: deixando de fora a 5 há 8 coberturas, e deixando a 4, nenhuma. A 1, a 2 e a 3 deixam 13 ou 14 casas, nunca 12. Erro: pela conta de casas (16 − 12 = 4) sobra uma peça de 4, e o aluno marca a T sem testar o encaixe |
| 11 C | 2022 Q11 — "Só a estrutura: cinco cartões com desenhos para cinco amigos; pistas sobre o que cada cartão tem; achar o de um amigo" | Cartões: P barco e sol; Q dois peixes e barco; R gato; S gato, árvore e sol; T árvore e pássaro. Animais são peixes, gatos e pássaros. Pistas, nesta ordem: o de Flora tem árvore; o de Ravi tem gato e sol; o de Cecília tem barco; o de Gael tem dois animais; o de Heitor não tem sol. Cada amigo recebeu um cartão diferente. Qual cartão é o de Heitor? | P · Q [e-so-a-pista-dele] · **R*** · S · T [e-le-so-gato-na-pista-do-ravi] | Percorre as 120 distribuições: só uma cumpre as pistas, com Heitor R. Erros: o 1º cartão sem sol, sem cruzar com as outras pistas (Q); lendo "tem gato" na pista de Ravi e dando a ele o R, Heitor fica com T (o teste confere que, com essa leitura, T é uma das duas saídas). Ordem das pistas diferente da oficial (a negação vem por último) |
| 12 B | 2026 Q11 — "Só a estrutura: blocos iguais com faces opostas de cores ligadas, empilhados; o que se vê de outro lado" | Três cubos iguais: em cada um, a face oposta à preta é branca, e as outras quatro faces são cinza. Dois estão lado a lado na mesa e o 3º em cima do da esquerda. Vista de frente (`P` preta, `C` cinza, `B` branca, `.` nada): `P .` / `C B`. O que se vê olhando de **trás** (linha de cima / linha de baixo)? | `. B / C P` · **`. B / P C`*** · `. P / B C` [e-sem-trocar-as-cores] · `B . / C P` [e-sem-espelhar] · `P . / C B` [e-igual-a-frente] | Constrói a vista de trás: espelha as colunas e troca cada cor pela oposta (P↔B, C↔C). Erros: espelha sem trocar; troca sem espelhar; a própria vista de frente. A 1ª (neutra) acerta a linha de cima, e na de baixo troca as cores sem espelhar |
| 13 C | 2024 Q13 — "Só a estrutura: cartões numerados em grupos que se sobrepõem, cada grupo com a mesma soma; achar um cartão" | Moldura quadrada de 8 casas (figura): 4 cantos e 4 meios de lado, cada lado com 3 casas. Os cartões de 5 a 12 vão um em cada casa, e cada lado soma 26. Já estão o 12 no canto de cima à esquerda, o 9 no meio de cima e o 11 no canto de baixo à direita. Que número vai no canto de baixo à esquerda (marcado `X`)? | 6 [e-confere-um-lado-so] · 7 [e-responde-a-casa-do-meio] · **8*** · 10 · 14 [e-responde-a-soma-do-par] | Percorre as 8! = 40320 colocações: só uma cumpre os dados, com `X` = 8. 2º caminho: canto de cima à direita 5, meio da direita 10; sobram 6, 7, 8; o lado esquerdo pede par com soma 14 (6 e 8) e o de baixo pede `X` + meio = 15, então `X` = 8. Erros: escolher 6 no par sem conferir o lado de baixo; o meio de baixo (7); a soma do par (14) |
| 14 B | 2026 Q14 — "Só a estrutura: dois tipos de coisa com quantidades diferentes de duas partes; pelos totais das partes, achar quantos de um tipo" | Robôs de dois modelos: Bip tem 2 antenas e 3 rodas, e Bop tem 1 antena e 4 rodas. Juntos, têm 19 antenas e 46 rodas. Quantos robôs Bop há? | 6 [e-responde-o-outro-modelo] · **7*** · 8 · 10 · 13 [e-total-de-robos] | Testa Bip de 0 a 9 e Bop de 0 a 19: só 6 Bip e 7 Bop. 2º caminho: 4 × 19 − 46 = 30 = 5 × Bip. Erros: Bip (6); 6 + 7 = 13. Oficial: 9 olhos e 16 pernas, lista 1 a 5, nenhuma coincidência |
| 15 C | 2024 Q11 — "Só a estrutura: pilha numerada da qual se tira, em sequência, o k-ésimo, depois o (k+1)-ésimo… contando de baixo na pilha nova; como fica no fim" | Pilha de 9 livros numerados de 1 (o de baixo) a 9 (o de cima). Tira-se o 3º livro contando de baixo. Da pilha que sobra, tira-se o 4º de baixo, depois o 5º de baixo e depois o 6º de baixo. Qual é a soma dos números dos livros que ficam? | 18 · 20 · **21*** · 27 [e-numera-pela-pilha-de-antes] · 29 [e-conta-de-cima] | Simula as retiradas: ficam 1, 2, 4, 6, 8, soma 21. Erros: tirar os livros 3, 4, 5 e 6 da numeração inicial dá 27; contar de cima para baixo dá 29. Oficial: 8 discos, tira 2º, 3º, 4º, 5º, alternativas em figura, nenhuma coincidência |
| 16 B | 2024 Q16 — "Só a estrutura: peças retangulares e quadradas em fileiras do mesmo comprimento; achar o lado do quadrado" | Duas fileiras do mesmo comprimento no chão: numa, 2 placas retangulares deitadas, ponta com ponta; na outra, 4 placas iguais a essas, em pé (lado a lado pela largura), e 3 placas quadradas iguais, sem sobra. As retangulares medem 32 cm por 10 cm. Qual é o lado do quadrado? | 2 · **8*** · 12 · 22 [e-diferenca-das-medidas] · 24 [e-um-quadrado-so] | Testa lados de 1 a 30: só 8 cumpre 2 × 32 = 4 × 10 + 3 × lado. Erros: 32 − 10 = 22; 64 − 40 = 24 (um quadrado só). Oficial: 23 × 11, lista 3 a 7, nenhuma coincidência |

### Faixa de 5 pontos (`faixa5.rs`)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 17 C | 2023 Q18 — "Só a estrutura: papel quadrado dobrado duas vezes, um canto cortado; como fica desdobrado" | Folha 6 × 6 casas. Dobra-se a metade de cima sobre a de baixo e depois a metade da esquerda sobre a da direita, o que dá um quadrado de 3 × 3. Corta-se a casa do canto de baixo, do lado da dobra (o canto de baixo à esquerda do quadrado dobrado). Como fica a folha aberta (`#` papel, `.` buraco, linhas de cima para baixo)? | `######/######/######/######/######/##..##` [e-desdobra-so-uma-vez] · `######/######/##..##/##..##/######/######` [e-canto-das-dobras] · **`##..##/######/######/######/######/##..##`*** · `#..###/######/######/######/######/#..###` · `.####./######/######/######/######/.####.` [e-canto-da-folha] | Desdobra a casa cortada (linha 6, coluna 4) por espelho na vertical e depois na horizontal: casas (1,3), (1,4), (6,3), (6,4). Erros: desdobrar só a 2ª dobra; cortar o canto onde as duas dobras se encontram (buraco 2 × 2 no meio); cortar o canto da folha (as quatro pontas). A 4ª é neutra |
| 18 D | 2022 Q20 — "Só a estrutura: peças com estradas que podem ser giradas no meio de um mapa; quais ligam umas saídas e não outra" | Praça quadrada vazia no meio do mapa, com quatro saídas: oeste para a cidade A, norte para B, leste para C e sul para D. Uma estrada por fora liga A e B direto. Cinco peças quadradas podem ocupar a praça, giradas mas não viradas: 1 estrada reta de norte a sul; 2 duas curvas que não se tocam, oeste-norte e leste-sul; 3 três estradas que se encontram no centro, de oeste, norte e leste; 4 cruz; 5 curva norte-leste. Quer-se ir de A a B e de A a C, sem poder chegar a D. Quantas peças servem? | 0 · 1 [e-esquece-a-estrada-de-fora] · 2 [e-nao-gira] · **3*** · 5 [e-esquece-a-proibida] | Para cada peça e cada um dos 4 giros, monta o grafo das cidades e testa o alcance: servem 1, 3 e 5. Erros: sem a estrada de fora, só a 3; sem girar, a 3 e a 5; sem a proibição de D, as 5. O teste confere os quatro números |
| 19 A | 2024 Q21 — "Só a estrutura: tabuleiro com a mesma quantidade de peças por linha e coluna; duas peças pulam ao mesmo tempo para vizinhas e a regra continua valendo; de quantas maneiras" | Tabuleiro 4 × 4 com 12 pinos (`#` pino, `.` vazia): `#.##` / `###.` / `.###` / `##.#`, ou seja 3 por linha e por coluna. Dois pinos deslizam ao mesmo tempo, cada um para uma casa vizinha (lado comum) que estava vazia, e não vão para a mesma casa. Depois disso ainda há 3 pinos em cada linha e em cada coluna. De quantas maneiras dá para fazer isso (quais dois pinos e para onde)? | **6*** · 8 · 9 · 12 [e-conta-a-ordem] · 18 [e-ocupa-a-casa-que-vagou] | Percorre todos os pares de pinos e destinos: 6 maneiras. O teste lista as 6. Erros: contar (pino 1, pino 2) e (pino 2, pino 1) como diferentes dá 12; deixar um pino ir para a casa que o outro acabou de liberar dá 18. Oficial: 3 × 3 com 2 por linha, lista 1 a 5, nenhuma coincidência |
| 20 D | 2023 Q21 — "Só a estrutura: duas pessoas com o mesmo total de dois tipos; totais por tipo e uma relação de múltiplo para uma delas; achar quanto a outra tem de um tipo" | Joca e Malu têm 24 figurinhas cada. Juntos, têm 17 de futebol e 31 de animais. Das figurinhas de Malu, as de animais são três vezes as de futebol. Quantas figurinhas de futebol Joca tem? | 7 · 9 [e-divide-o-total-por-tres] · 10 · **11*** · 13 [e-responde-os-animais] | Testa o futebol de Malu de 0 a 24: só 6 cumpre (6 e 18). Joca: 17 − 6 = 11. Erros: Malu com 24 ÷ 3 = 8 de futebol dá 17 − 8 = 9; os animais de Joca (31 − 18 = 13). Oficial: 9 cada, 8 e 10, dobro, lista 0, 3, 4, 5, 6, nenhuma coincidência |
| 21 D | 2026 Q22 — "Só a estrutura: cubo 3 × 3 × 3 de cubinhos de duas cores, com o total de uma cor dado; o que se vê numa face que não aparece" | Cubo 3 × 3 × 3 de cubinhos cinza (`#`) e brancos (`.`), com exatamente 7 brancos. Três vistas: **frente** (esquerda do desenho = esquerda do cubo, linha de cima = camada de cima) `#.#` / `.#.` / `#.#`; **cima** (a linha de baixo do desenho é a beirada da frente) `###` / `##.` / `#.#`; **lado direito** (a coluna da esquerda do desenho é a beirada da frente) `#.#` / `.##` / `#..`. Quantos cubinhos cinza aparecem na face de trás? | 4 [e-esquece-os-escondidos] · 5 [e-copia-a-frente] · 6 · **8*** · 12 [e-soma-os-oito-escondidos] | As vistas fixam os 19 cubinhos visíveis, com 7 brancos. Então os 8 escondidos são cinza (o teste percorre os 2^8 casos: só 1 dá 7 brancos). Face de trás: 4 cinza visíveis + 4 escondidos = 8. Erros: só os visíveis (4); a contagem da frente (5); 4 + 8 = 12. Oficial: 16 cinza e 11 brancos, nenhuma coincidência |
| 22 E | 2022 Q23 — "Só a estrutura: uma fileira de peças que se dobra em duas fileiras; qual figura pode ser a dobrada" | Lagarta de brinquedo com 8 contas, da cabeça ao rabo: preta, branca, branca, cinza, preta, cinza, cinza, branca (`P`, `B`, `C`). Para guardar, ela é dobrada ao meio: as 4 primeiras ficam numa fileira e as 4 últimas voltam na fileira ao lado, com a 4ª e a 5ª lado a lado na dobra. A lagarta dobrada pode estar em qualquer posição na mesa (girada, ou dobrada para o outro lado). Qual figura pode ser ela (fileira de cima / fileira de baixo)? | `CBBP/BCCP` [e-so-uma-fileira-girada] · `PBBC/BCPC` · `PBBC/PCCB` [e-sem-inverter] · `PCBC/CBBP` · **`PCCB/CBBP`*** | As posições possíveis são 4: (1234 / 8765) e suas imagens por giro de meia volta e pelos dois espelhos. Só a última opção está entre elas. Erros: a fileira de volta sem inverter (5678); só uma fileira invertida. A 2ª e a 4ª têm as mesmas contas e não são possíveis |
| 23 E | 2024 Q23 — "Só a estrutura: três pessoas, uma depois da outra, pegam todos os itens de um tipo que ainda restam; pelas quantidades pegas, descobrir a ordem" | Cesto com 10 bolas: 1 vermelha pequena listrada, 1 vermelha pequena lisa, 2 azuis grandes listradas, 1 azul grande lisa, 2 azuis pequenas listradas e 3 azuis pequenas lisas. Pietra pega todas as vermelhas que encontrar, Caetano todas as grandes e Nalu todas as listradas. Eles vão ao cesto um de cada vez, numa ordem que não se sabe. Um pegou 1 bola, outro 2 e outro 4. Em que ordem foram? | `Caetano, Nalu, Pietra` · `Caetano, Pietra, Nalu` · `Nalu, Pietra, Caetano` · `Pietra, Caetano, Nalu` [e-ordem-do-enunciado] · **`Pietra, Nalu, Caetano`*** | Percorre as 6 ordens e calcula o que cada um pega: só Pietra, Nalu, Caetano dá {2, 4, 1}. As outras dão {2, 3, 2}, {3, 2, 2}, {3, 3, 1}, {5, 1, 1} e {5, 1, 1}. Erro: a ordem em que o enunciado apresenta os três (o teste confere que dá {2, 3, 2}). Oficial: 3, 6 e 7, porções em figura, nenhuma coincidência |
| 24 D | 2026 Q24 — "Só a estrutura: quadriculado em que números dizem quantos objetos há nas casas vizinhas, cada casa com pelo menos um; total de objetos" | Caixa de 2 linhas e 4 colunas, cada casa com pelo menos 1 bala. Em quatro casas há um número: a soma das balas das casas vizinhas (lado comum), sem contar a própria casa. Figura: `. 5 . 2` / `. 5 . 2`. Quantas balas há na caixa? | 8 · 10 [e-so-as-pistas-do-meio] · 11 · **12*** · 14 [e-soma-as-pistas] | Percorre 1 a 6 balas por casa (6^8 = 1 679 616 casos, e nenhuma casa passa de 3): 9 cenários, todos com 12. 2º caminho: cada 2 da direita força as duas vizinhas a ter 1; os dois 5 cobrem as outras 6 casas, uma vez cada; 10 + 1 + 1 = 12. Erros: só os dois 5 (10); soma das quatro pistas (14). Oficial: 3 × 3, lista 16 a 21, nenhuma coincidência |

Notas para o executor:
- **Fonte dos dados:** a tabela fixa dados, alternativas, ordem e gabarito.
- **Figuras de dados** (q01, q02, q03, q05, q10, q12, q13, q19, q21, q24): o teste lê a figura do JSON e compara com as
  constantes.
- **q04 e q18:** o executor desenha a figura (até 40 colunas, com `+ - | *` e letras). O teste confere a figura contra a
  descrição em palavras do enunciado: na q04, o número de traços até `*`; na q18, as saídas e a estrada de fora.
- **Erros:** cada valor de erro sai da regra calculada no teste. Se uma origem não produzir exatamente o valor da tabela,
  a alternativa vira neutra e o commit registra a mudança.
- **Conferência no PDF:** o executor abre cada referência em `/mnt/c/Olimpic/provas/` e registra no commit uma linha por
  questão, no formato `qN: conferida em Canguru <ano> Q<k>; coincidências: …`. A coluna "Teste" já traz as coincidências
  que o planejador conferiu.

## Passos
1. **As 24 questões.** Arquivo: `banco/canguru-2.json`, com a tabela "Questões" como fonte.
   - `observacao` = o texto entre aspas da coluna "Referência".
   - `solucao`: começa pela resposta ou chega nela no último passo, sem conta com letra.
   - `ideia`: uma frase que é a chave da questão.
   - `figura`: a grade da tabela, linha por linha.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`, inclusive as faixas 3/4/5) e os do
     passo 2.
2. **Testes do lote.** Arquivos: `crates/olimpic-core/tests/banco_canguru_2/main.rs`, `faixa3.rs`, `faixa4.rs` e
   `faixa5.rs`.
   - O `main.rs` segue o `banco_canguru_1/main.rs` do infra, menos os testes da busca de peças, que já estão no lote 1:
     - doc no topo;
     - `#[path = "../comum/mod.rs"] mod comum;`, `mod faixa3; mod faixa4; mod faixa5;`;
     - `pub use comum::banco::{confere_erros_ligados, sem_sufixo};`, `const ID: &str = "canguru-2";` e
       `pub fn questao(n)`;
     - `const TOPICOS: [(&str, usize); 8]` e `const REFERENCIAS` (tabela acima);
     - a chamada da macro com `letras = [4, 5, 5, 5, 5]`, `referencias = REFERENCIAS` e
       `anos = [2022, 2023, 2024, 2026]`.
   - Auxiliares usados em duas faixas ficam no `main.rs`, com doc. Previstos:
     - vizinhas de lado comum numa grade (`vizinhas(pos, linhas, colunas)`), usada nas q19 e q24;
     - "espelha colunas" de uma figura em texto, usada nas q05, q12, q17 e q22;
     - a ordem alfabética das alternativas de texto, conferida num auxiliar `alternativas_em_ordem(p)`, usada em oito
       questões.
     - Nada se copia de `tests/comum`.
   - `faixaN.rs`: um `#[test]` por questão (`q01_torneiras` … `q24_balas_na_caixa`). Cada teste faz o seguinte:
     - guarda os dados (ou lê a figura com `figura_da`/`grade`);
     - recalcula o gabarito pela força bruta da coluna "Teste", afirmando o tamanho do espaço, e por um 2º caminho
       quando houver;
     - confere as alternativas na ordem;
     - calcula cada valor de erro pela regra (`confere_erros_ligados`);
     - confere com `confere_enunciado` que o enunciado cita os dados.
   - Teste: `cargo test -p olimpic-core --test banco_canguru_2` → 33 passed (9 gerais + 24). Uma referência fora da
     faixa da posição faz falhar `ordem_de_dificuldade`. Uma letra trocada faz falhar `letras_do_gabarito`.
3. **Commit** no branch `feat/banco-canguru-2`. O corpo traz:
   - as duas trocas de referência e o motivo (seção "Trocas");
   - uma linha de conferência no PDF por questão;
   - toda troca em relação a esta ficha (antigo, novo, motivo), procurada com
     `grep -rni "<termo antigo>" banco/canguru-2.json crates/olimpic-core/tests/banco_canguru_2/`.

## Paralelismo
- O lote roda em paralelo com `banco-obmep-f1-2`, cada um no seu worktree:
  - `../Olimpic-wt/banco-canguru-2`: `banco/canguru-2.json` e `crates/olimpic-core/tests/banco_canguru_2/`.
  - `../Olimpic-wt/banco-obmep-f1-2`: `banco/obmep-f1-2.json` e `crates/olimpic-core/tests/banco_obmep_f1_2/`.
- Os arquivos são disjuntos e nenhum dos dois toca `tests/comum/`.
- As referências dos dois lotes são de provas diferentes, então `confere_ineditas` não cruza um com o outro.
- Dois agentes pesados ao mesmo tempo, no limite da máquina: rodar `scripts/resources.sh --wait` antes de cada build.

## Ordem de merge
feat/banco-infra-lotes-2 → feat/simulados-e-historico → feat/banco-obmep-f1-2 → feat/banco-canguru-2

Entre os dois lotes, entra primeiro quem passar primeiro pelo crítico e pelo portão. O segundo faz `git merge main` no
worktree e repete `scripts/wt.sh gate` antes do merge.

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_canguru_2` → 33 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_canguru_1` → o mesmo número de testes de antes, todos passando.
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas` → passa.
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa.
- [ ] `python3 -c "import json;l=json.load(open('banco/canguru-2.json'));q=l['questoes'];print(l['simulado'],len(q),[x['valor'] for x in q].count(3),[x['valor'] for x in q].count(4),[x['valor'] for x in q].count(5),''.join(x['gabarito']['objetiva']['correta'] for x in q))"`
      → `canguru 24 8 8 8 ABEDABEACECBCBCBCDADDEED`.
- [ ] `python3 -c "import json;l=json.load(open('banco/canguru-2.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `git diff --stat main...HEAD` → só `banco/canguru-2.json` e `crates/olimpic-core/tests/banco_canguru_2/`.
- [ ] `bash scripts/check.sh --quick` passa. O completo roda na etapa 4.
- [ ] Crítico (`conteudo`):
  - refaz cada conta;
  - abre cada questão citada no PDF de `provas/`;
  - confirma a estrutura contra a `observacao`;
  - confirma que nenhuma frase, ordem de frases, sequência de itens ou lista de alternativas veio da oficial;
  - confirma que cada distrator sai exatamente da origem do seu erro, que o gabarito não aparece como dado e que cada
    figura se lê sem ambiguidade em 40 colunas.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Figura em texto ambígua (q12 e q21: de onde se olha; q17 e q22: dobras) | alta | Enunciado define o lado de onde se olha e a orientação de cada desenho; o teste refaz a partir da figura lida do JSON |
| Questão de 3 pontos fácil demais (q07) ou de 5 difícil demais (q19, q21) | média | A faixa é a da referência (conferida pela macro); o crítico julga o nível |
| Leitura dupla de "dois animais" (q11: o Q tem dois peixes) | média | O enunciado diz que peixes, gatos e pássaros são animais e que dois peixes contam como dois |
| Alternativa pequena coincidir com a oficial (q02, q09) | certa | Uma por questão, registrada no commit (lição 1) |
| Troca de referência contestada | baixa | Reservas da mesma faixa e tópico, motivo no commit e na seção "Trocas" |
| Lote 2 parecido com o lote 1 (q24 e `canguru-1` q21: números de vizinhas) | média | Aqui é soma de balas com pelo menos 1 por casa e total pedido; lá, contagem de moedas. Grade 2 × 4 contra 3 × 4 |

## Ressalvas pendentes afetadas
Nenhuma.
