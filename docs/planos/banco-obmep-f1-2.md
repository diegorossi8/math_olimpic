# Plano: banco-obmep-f1-2

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 8 de `docs/planos/banco-lotes-2.md`: simulado 2 da OBMEP
Nível 1, 1ª fase. São 20 questões objetivas originais, cada uma com referência, tópico, erros previstos e solução comentada.
**Tipo de entrega:** conteudo   **Data:** 2026-12-08

Este plano segue o plano comum `docs/planos/banco-lotes-2.md`, que fixa referências, tópicos, letras, a lista fechada de
arquivos, o aceite padrão e as lições 1 a 15. Vale também o plano-mestre `docs/planos/banco-e-simulados.md`, seção "O que
toda questão do banco precisa ter". O lote só começa depois do merge de `banco-infra-lotes-2` no `main`, porque usa a macro
`testes_gerais_do_lote!` e a regra de referência inédita entre listas. O lote também precisa de `simulados-e-historico` no
`main` para rodar os testes de app do aceite.

## Objetivo
Criar `banco/obmep-f1-2.json`, o segundo simulado completo e válido da 1ª fase da OBMEP N1 (`"simulado": "obmep-f1"`,
20 questões de 1 ponto, referências em ordem não decrescente de número). Um teste recalcula cada gabarito, cada distrator
e cada erro previsto. O aluno passa a ter um segundo simulado da OBMEP para escolher e refazer.

## Fora do escopo
- Qualquer arquivo fora da lista fechada: `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros
  `banco/*.json` e `curriculo/`. Se faltar um auxiliar ou um glifo, o executor para e devolve ao orquestrador.
- Trocar referência. Só pode trocar pela reserva da mesma linha do plano comum, e o motivo vai no commit.
- Figuras com mais de 40 colunas ou que só existem em desenho (perspectiva, curvas).
- Frações e contagem: o limite da amostra está registrado no plano comum.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `testes_gerais_do_lote!` (9 testes gerais: lista, cobertura em ordem, tópicos, referências inéditas, ordem de dificuldade, glifos, reações, banco com o mapa, letras) | `crates/olimpic-core/tests/comum/banco.rs` (de `banco-infra-lotes-2`) | Uma chamada no `main.rs`: `testes_gerais_do_lote!(objetivo: ID, Estilo::ObmepF1, TOPICOS, letras = [4; 5], referencias = REFERENCIAS)` |
| `questao(lista, n)`, `confere_erros_ligados`, `sem_sufixo`, `letra_da_correta`, `mesmo_valor` | `tests/comum/banco.rs` | O `questao(n)` local do lote embrulha `comum::banco::questao(ID, n)`, como em `banco_obmep_f1_1/main.rs` |
| `confere_alternativas_por`, `AlternativaNumerica`, `confere_gabarito_texto`, `confere_formulas`, `erros_das_alternativas`, `erros_da_tabela`, `confere_enunciado`, `numero_do_texto`, `numeros_do_texto`, `cita`, `Fr`, `permutacoes`, `combinacoes`, `so_um` | `tests/comum/aulas.rs` | Conferência de cada questão em `parteN.rs` |
| `figura_da`, `grade`, `casas_cheias`, `normaliza`, `orientacoes`, `colocacoes`, `pecas_cobrem` | `tests/comum/figuras.rs` | Leitura das figuras do JSON (q02, q05, q07, q11, q13, q15) e cobertura de peças (q11) |
| Modelo do lote 1 (doc, `questao(n)`, `TOPICOS`, quatro partes) | `crates/olimpic-core/tests/banco_obmep_f1_1/` | Mesma organização: `main.rs` + `parte1.rs` … `parte4.rs` |
| PDFs OBMEP N1 1ª fase 2019, 2022, 2023, 2024, 2025 | Drive da amostra (`docs/mapa-curricular.md`, "(f) Fontes"); baixar para fora do repositório | Conferência de cada referência pelo executor e pelo crítico (2023 é só imagem: `pdftoppm`) |

## Arquivos (lista fechada)
- `banco/obmep-f1-2.json` (novo). `id` `obmep-f1-2`, `titulo` igual ao do lote 1 com "1" trocado por "2"
  (`"Simulado 2 – OBMEP Nível 1, 1ª fase"`, com o mesmo travessão "–" de `banco/obmep-f1-1.json`), `simulado` `obmep-f1`.
  Questões `obmep-f1-2-q01` … `obmep-f1-2-q20`, todas com `valor` 1. Referência: `id` `ref`, `prova` `OBMEP`, `nivel`
  `Nível 1`, `fase` 1, e `ano` e `questao` da tabela.
- `crates/olimpic-core/tests/banco_obmep_f1_2/main.rs`, `parte1.rs` (q01–q05), `parte2.rs` (q06–q10), `parte3.rs`
  (q11–q15) e `parte4.rs` (q16–q20), todos novos.

## Regras desta ficha (além das lições 1 a 15 do plano comum)
- **Alternativas:**
  - números em ordem crescente;
  - nomes e rótulos na ordem em que a lista aparece no enunciado (q03, q10, q12, q19);
  - figuras e sequências em ordem alfabética do texto da alternativa, com linhas separadas por `/` e `#` antes de `.`
    (q04, q11).
  - A tabela já está nessa ordem, e as letras saem dela.
- **Nomes de pessoas:** só Nuno, Sara, Teca e Lino (q14 Teca; q19 Nuno e Sara; nenhuma outra questão tem pessoa). Ficam de
  fora os nomes das provas OBMEP N1 da amostra, os 24 personagens do `obmep-f1-1` (Ana, Beto, Bia, Caio, Davi, Dora, Duda,
  Eli, Fábio, Gil, Gina, Hana, Hugo, Ivo, Juca, Lia, Mara, Nina, Otto, Paulo, Rita, Rui, Tom, Zeca) e os avatares (Ana,
  Bruno, Clara).
- **Toda figura é dita também em palavras:**
  - o enunciado diz o que cada símbolo é;
  - o teste lê a figura do JSON com `grade`/`figura_da` e confere que ela é a dos dados da tabela;
  - largura máxima de 40 colunas.
- **Glifos:** só os das aulas (`confere_glifos`). Pares e intervalos usam hífen ASCII ("1-6"). Nada de `□`, `△` ou setas
  novas.
- **Sem conta com letra** na solução (lição 10): o lote 1 usou "x" na q02, e aqui isso não se repete.

## Distribuição de tópicos (`TOPICOS`, conferida por `topicos_seguem_a_tabela`)
É a do plano comum.

| Tópico | Questões | Posições |
|---|---|---|
| `logica-e-deducao` | 5 | 5, 7, 9, 17, 19 |
| `equacoes-e-balancas` | 3 | 1, 14, 18 |
| `divisao-e-restos` | 3 | 3, 10, 12 |
| `quebra-cabecas-visuais` | 3 | 2, 4, 11 |
| `areas-por-decomposicao` | 2 | 8, 16 |
| `perimetro-e-area` | 2 | 6, 13 |
| `visao-espacial` | 1 | 15 |
| `simetria-e-transformacoes` | 1 | 20 |

`REFERENCIAS` (todas OBMEP N1, 1ª fase, nenhuma usada em `aulas/` nem em `banco/`; conferido em 2026-12-08):
`[(2019, 1), (2025, 2), (2024, 2), (2023, 3), (2022, 4), (2022, 5), (2024, 7), (2022, 8), (2022, 9), (2022, 11),
(2023, 11), (2022, 12), (2024, 13), (2022, 14), (2023, 15), (2025, 15), (2019, 16), (2025, 18), (2024, 19), (2019, 20)]`.

Gabarito: D B A E C A B D C E A E C B D A E C D B. Cada letra aparece 4 vezes e nenhuma aparece três vezes seguidas.

## Questões
Notação das alternativas, na ordem de A a E: `*` marca a correta e `[e-id]` marca o erro previsto que ela revela.

O executor escreve o enunciado, a solução, a `ideia` e os erros previstos (tipo, `descricao` com o número, `origem`,
`reacao` genérica) a partir da coluna "Enunciado-base". Escreve com palavras próprias, sem frase da oficial. A coluna "Teste"
diz o que o `#[test]` da questão recalcula: o espaço percorrido e o 2º caminho. Todas as contas desta ficha foram refeitas
por força bruta em Python pelo planejador em 2026-12-08.

### `parte1.rs` (q01–q05)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 1 D | 2019 Q1 — "Só a estrutura: uma conta com um número escondido por uma mancha; achar o número para a igualdade valer" | Uma mancha de tinta cobriu um número na igualdade `5 + 4 × 6 = 60 − ?`, em que o `?` marca a mancha. O enunciado diz que a mancha esconde um só número e que a igualdade está certa. Não anuncia a ordem das contas: a regra usual vale, e o distrator 6 mede justamente quem a esquece. Que número está sob a mancha? | 6 [e-ordem-das-contas] · 25 · 29 [e-responde-o-lado] · **31*** · 89 [e-soma-em-vez-de-tirar] | Testa de 0 a 99 o número que iguala os dois lados: só 31. 2º caminho: 5 + 24 = 29 e 60 − 29 = 31. Erros: (5 + 4) × 6 = 54 dá 60 − 54 = 6; responde o lado esquerdo, 29; 60 + 29 = 89 |
| 2 B | 2025 Q2 — "Só a estrutura: carros num estacionamento em grade que só andam na própria direção; menor número de movimentos de outros carros para liberar a saída" | Estacionamento 5 × 5 (figura, uma letra por casa, `.` vazio): `.B.CC` / `.BEA.` / `XXEA.` / `..DDD` / `..FF.`. Cada letra é um carro e ocupa as casas dela. Carros deitados (X, C, D, F) só andam para a esquerda e para a direita, e carros em pé (B, E, A) só andam para cima e para baixo. Um movimento é um carro andar quantas casas quiser numa direção, sem passar por cima de outro. A saída fica à direita da 3ª linha. Menor número de movimentos de **outros** carros (sem contar os do X) para o X poder sair? | 2 [e-so-os-da-frente] · **4*** · 5 [e-conta-a-saida] · 6 [e-move-todos] · 7 | Busca em largura nos estados, em que cada movimento é um carro andando k casas, e o custo conta só os carros que não são o X: 4 (E sobe, D vai à esquerda, F vai à esquerda, A desce). O teste confere que nenhuma sequência de 3 serve. Erros: os 2 carros na frente do X na 3ª linha (E e A); 4 + 1, contando o X saindo; os 6 carros que não são o X |
| 3 A | 2024 Q2 — "Só a estrutura: algo gira um passo por vez num ciclo de posições; depois de muitos passos, o que fica numa posição" | Um cata-vento tem 6 pás, nesta ordem no sentido horário a partir da pá de cima: azul, verde, roxa, laranja, rosa e cinza. Cada sopro gira o cata-vento uma pá no sentido horário: a pá de cima vai para o lugar da seguinte. Depois de 95 sopros, que pá fica em cima? | **verde*** · roxa [e-conta-a-partida] · laranja · rosa · cinza [e-sentido-trocado] | Simula 95 sopros (pá de cima = índice (−k) mod 6): verde. 2º caminho: 95 = 6 × 15 + 5, e 5 passos horários equivalem a 1 anti-horário. Erros: 94 sopros dão roxa; girar ao contrário dá cinza. Alternativas na ordem das pás, sem a azul |
| 4 E | 2023 Q3 — "Só a estrutura: um caminho fechado que cruza uma reta em pontos numerados; com as ligações de um lado, achar as do outro" | Uma ferrovia é uma única volta fechada e cruza uma estrada reta em 8 pontos, numerados de 1 a 8 de oeste para leste. Ao norte da estrada, os trilhos ligam 1-6, 2-3, 4-5 e 7-8. Os trilhos nunca se cruzam e formam uma volta só. Quais são as ligações ao sul? | 1-2, 3-4, 5-6, 7-8 [e-duas-voltas] · 1-4, 2-3, 5-8, 6-7 · 1-6, 2-3, 4-5, 7-8 [e-repete-o-de-cima] · 1-8, 2-6, 3-4, 5-7 [e-trilhos-se-cruzam] · **1-8, 2-7, 3-4, 5-6*** | Percorre os 105 emparelhamentos perfeitos de 1 a 8 e confere duas coisas: nenhum cruzamento (pares a<c<b<d) e o número de voltas da união com as ligações do norte. Só 1-8, 2-7, 3-4, 5-6 serve. Erros: o 1º dá 2 voltas; o 3º dá 4 voltas (repete o norte); o 4º dá 1 volta mas cruza. O 2º dá 2 voltas e fica neutro. Ordem: alfabética do texto |
| 5 C | 2022 Q4 — "Só a estrutura: objetos numa grade que devem ficar com uma quantidade certa por linha e por coluna; menor número de mudanças" | Num canteiro 5 × 5 há 10 vasos (figura, `V` vaso, `.` vazio): `VV.V.` / `V.V.V` / `...V.` / `.V...` / `.V.V.`. Mudar um vaso de lugar é tirá-lo de uma casa e pô-lo em qualquer casa vazia. Menor número de mudanças para que cada linha e cada coluna fiquem com exatamente 2 vasos? | 1 · 2 [e-cada-vaso-conserta-linha-e-coluna] · **3*** · 4 [e-sobras] · 8 [e-conta-linhas-e-colunas-erradas] | Enumera as 2040 configurações com 2 vasos por linha e coluna e toma o mínimo de vasos fora do lugar: 3. 2º caminho (limite de baixo): as duas linhas com 3 vasos pedem pelo menos 2 mudanças, uma saindo de cada; as colunas com sobra (2ª e 4ª) só se consertam se um vaso sair delas; a 2ª linha (`V.V.V`) não tem vaso nessas colunas, então duas mudanças consertam no máximo uma coluna com sobra. Logo são pelo menos 3, e o teste mostra uma sequência de 3. Erros: (sobra de linhas + sobra de colunas) ÷ 2 = 2; sobras somadas = 4; linhas erradas (4) + colunas erradas (4) = 8 |

### `parte2.rs` (q06–q10)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 6 A | 2022 Q5 — "Só a estrutura: quadrados encostados, com áreas dadas e um alinhamento; perímetro da figura toda" | Três quadrados encostados. O 1º tem área 100 cm². À direita dele, com o lado de cima alinhado ao do 1º, fica um quadrado de área 49 cm². Embaixo deste, encostado também no 1º, fica um 3º quadrado cuja base está alinhada à base do 1º. Qual é o perímetro da figura formada (contorno de fora)? | **54*** · 60 [e-esquece-a-emenda-de-baixo] · 80 [e-soma-os-perimetros] · 108 · 158 [e-area] | Lados 10 e 7, e o 3º tem lado 10 − 7 = 3. Contorno por uma grade de 1 cm: 54. 2º caminho: retângulo 17 × 10 sem o canto 4 × 3, que tem o mesmo perímetro, 2 × 27 = 54. Erros: 40 + 28 + 12 = 80; 80 − 2 × 10 = 60; área 100 + 49 + 9 = 158 |
| 7 B | 2024 Q7 — "Só a estrutura: mapa de regiões vizinhas; menor número de cores para vizinhas ficarem diferentes" | Mapa 5 × 5 (figura, uma letra por região): `PPQQQ` / `PMMMR` / `UMMMR` / `UMMMS` / `UTTSS`. Regiões vizinhas têm um lado de casa em comum, e encostar só pela ponta não conta. A região M é cercada por P, Q, R, S, T, U. Menor número de cores? | 2 [e-xadrez] · **3*** · 4 [e-roda-sempre-tres] · 6 · 7 [e-uma-por-regiao] | Constrói as vizinhanças pela grade e tenta k cores de 1 a 7 por força bruta (k^7 colorações): o mínimo é 3. 2º caminho: o anel tem 6 regiões (número par), com 2 cores alternadas, e M recebe a 3ª. Erros: 2; 4, achando que um anel sempre pede 3 cores e somando M; 7 regiões |
| 8 D | 2022 Q8 — "Só a estrutura: retângulo dividido por pontos médios e diagonais; área de partes sombreadas" | Retângulo ABCD de 8 cm por 6 cm, com A em cima à esquerda, B em cima à direita, C embaixo à direita e D embaixo à esquerda. E é o ponto médio de AB e F o ponto médio de DC. As diagonais de AEFD se cruzam em P, e as de EBCF se cruzam em Q. São sombreados o triângulo APD e o losango PEQF. Área sombreada? | 9 · 12 [e-losango-como-um-triangulo] · 15 · **18*** · 36 [e-esquece-a-metade] | Coordenadas e fórmula do polígono com `Fr`: APD = 6 e PEQF = 12, total 18. 2º caminho: cada metade 4 × 6 se divide em 4 triângulos de 6 cm². Erros: o losango tomado como um triângulo só (6 + 6); sem dividir por 2 na área do triângulo (36) |
| 9 C | 2022 Q9 — "Só a estrutura: cartas em roda, cada uma com quantas vizinhas têm uma marca; contar as marcas" | Sete cartas em roda, no sentido horário, mostram 0, 2, 1, 1, 1, 0, 1. Algumas cartas têm uma estrela no verso. O número de cada carta diz quantas das suas **duas vizinhas** têm estrela, e a própria carta não conta. Quantas estrelas há? | 1 · 2 · **3*** · 5 [e-conta-cartas-com-numero] · 6 [e-soma-os-numeros] | Percorre os 128 subconjuntos: só um cumpre os números, com 3 estrelas. 2º caminho: cada estrela é contada por 2 cartas, então a soma 6 dividida por 2 dá 3. Erros: cartas com número diferente de 0 (5); soma dos números (6) |
| 10 E | 2022 Q11 — "Só a estrutura: um ciclo de durações diferentes que se repete; o que aparece num instante" | Um painel repete sempre a mesma sequência: OFERTA por 20 s, BOM DIA por 10 s, ABERTO por 15 s, PROMOÇÃO por 10 s e BEM-VINDO por 25 s. Ligou às 9h00 mostrando OFERTA. O que mostra às 9h21? | OFERTA [e-quociente-no-lugar-do-resto] · BOM DIA · ABERTO · PROMOÇÃO [e-duracoes-iguais] · **BEM-VINDO*** | Simula segundo a segundo até 1260 s: BEM-VINDO. 2º caminho: ciclo de 80 s, 1260 = 15 × 80 + 60, e o segundo 60 cai em BEM-VINDO (55 a 80). Erros: usar o quociente 15 dá OFERTA (15 < 20); com durações iguais de 16 s, 60 cai na 4ª mensagem, PROMOÇÃO. Alternativas na ordem do painel |

### `parte3.rs` (q11–q15)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 11 A | 2023 Q11 — "Só a estrutura: uma folha retangular cortada em duas peças; dada uma, achar a outra entre figuras giradas" | Uma folha de 4 × 5 casas, colorida só de um lado, foi cortada em duas peças pelas linhas da grade. Uma delas é P (figura): `###` / `#.#` / `#..` / `##.` (8 casas). As peças podem ser giradas na mesa, mas não viradas, porque o lado colorido fica para cima. Qual é a outra peça? | **`####/####/..##/.##.`*** · `###./##../###./####` [e-troca-uma-casa] · `###/#.#/#.#/#.#/###` [e-so-conta-casas] · `.###/####/#.##/..##` [e-vira-a-peca] · `.#../##.#/####/####` | `pecas_cobrem(retângulo 4 × 5 e 5 × 4, [P, opção], girar, sem virar)`: só a 1ª cobre. Com virar = true, a 4ª também cobre, e é esse o erro de virar. As 5 têm 12 casas. A 2ª e a 5ª não cobrem nem virando, e a 3ª (anel 3 × 5) também não. Ordem alfabética do texto |
| 12 E | 2022 Q12 — "Só a estrutura: um robô repete uma sequência de passos e giros; onde ele está depois de muitos passos" | Um robô anda numa grade de 1 m. Começa no ponto O virado para o norte e repete sempre: anda 1 m e vira à direita; anda 1 m e vira à direita; anda 1 m e vira à esquerda. A figura mostra O e os pontos A (1 m ao norte de O), B (1 m a oeste), C (1 m ao sul), D (2 m ao sul) e E (1 m a oeste e 1 m ao sul). Onde ele está depois de andar 250 m? | A [e-periodo-3] · B [e-um-a-mais] · C [e-conta-a-partida] · D [e-quociente] · **E*** | Simula 250 passos: (−1, −1) = E. 2º caminho: volta a O a cada 12 m, 250 = 12 × 20 + 10, e a posição 10 da lista é E. Erros: 250 mod 3 = 1, que dá A; posição 251, que dá B; posição 249, que dá C; posição 20 mod 12 = 8, que dá D. O teste confere que as cinco posições são diferentes |
| 13 C | 2024 Q13 — "Só a estrutura: dois bichos andam na mesma velocidade por contornos que se sobrepõem em parte; quanto tempo ficam juntos" | Um retângulo de 6 m por 4 m (a formiga anda pela borda) contém a região cinza da figura: `####..` / `#####.` / `######` / `##.###`, com casas de 1 m. A aranha anda pela borda da região cinza. As duas saem juntas do canto de cima à esquerda, no sentido horário, a 1 m por minuto, e dão uma volta cada uma. Durante quantos minutos, ao todo, estão no mesmo ponto? | 4 [e-ate-separar] · 8 · **9*** · 15 [e-conta-o-contorno-comum] · 20 [e-todo-o-caminho] | Simula minuto a minuto as duas posições nos contornos (20 m e 22 m): juntas 9 minutos. 2º caminho: só os trechos percorridos ao mesmo tempo contam, e não todo o contorno comum. Erros: só até a 1ª separação (4); comprimento do contorno comum (15); a volta da formiga (20). Lista oficial 6, 7, 10, 11, 12: nenhuma coincide |
| 14 B | 2022 Q14 — "Só a estrutura: lugares em ordem numa reta, um percurso de ida e volta com total dado; achar uma distância" (invertida: a oficial dá as distâncias e pede o percurso) | Numa rua reta ficam, nesta ordem, a casa de Teca, a escola, a praça e a biblioteca. Teca fez casa → praça → escola → biblioteca → casa e andou 2400 m. Qual é a distância entre o ponto do meio do trecho casa-escola e o ponto do meio do trecho praça-biblioteca? | 300 · **600*** · 800 [e-conta-tres-trechos] · 1200 [e-ida-e-volta] · 2400 [e-total-e-a-distancia] | Percorre as posições em múltiplos de 50 m que dão 2400 m (121 cenários): a distância é sempre 600. 2º caminho: com a casa no 0, o percurso é 2 × (praça + biblioteca − escola) = 2400. A distância pedida é (praça + biblioteca − escola) ÷ 2 = 1200 ÷ 2. Erros: 2400 ÷ 3; 2400 ÷ 2; 2400 |
| 15 D | 2023 Q15 — "Só a estrutura: pilhas de cubos num quadriculado com faces visíveis de cores diferentes; quantos cubos podem ser de uma cor só" | Mapa 4 × 4 de pilhas de cubos (figura, número de cubos por casa): `2 3 3 2` / `3 1 4 3` / `3 4 2 3` / `2 3 3 2` (43 cubos). Cada face de cima que fica à mostra é azul, cada face de lado à mostra (não encostada noutro cubo) é branca, e as faces escondidas podem ter qualquer cor. No máximo quantos cubos podem ter todas as faces azuis? | 2 [e-esquece-os-escondidos] · 3 [e-so-os-escondidos] · 4 · **5*** · 11 [e-todos-os-do-meio] | Percorre os 43 cubos e marca os que não têm nenhuma face lateral à mostra (vizinhos mais altos nos 4 lados): 5, sendo 3 escondidos e 2 vistos só de cima. Erros: só os vistos de cima (2); só os escondidos (3); as 4 pilhas do meio, 1 + 4 + 4 + 2 = 11 |

### `parte4.rs` (q16–q20)

| # | Referência (só a estrutura) | Enunciado-base (dados e definições) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|
| 16 A | 2025 Q15 — "Só a estrutura: quadrado cortado por diagonal e segmentos a pontos médios em peças; área de algumas peças juntas" | Um quadrado de 12 cm de lado é cortado por uma diagonal em duas metades. Numa metade, o segmento que liga os pontos médios dos dois lados do ângulo reto separa um triângulo P do canto e um trapézio Q. Na outra metade, o segmento do canto do ângulo reto ao ponto médio da diagonal separa os triângulos R e S. Qual é a área de P, R e S juntos? | **90*** · 108 [e-ponto-medio-como-metade] · 126 · 144 [e-soma-todas] · 180 [e-esquece-a-metade] | `Fr`: P = 6 × 6 ÷ 2 = 18, Q = 72 − 18 = 54, R = S = 36, total 90. 2º caminho: 144 − Q. Erros: P tomado como metade da metade (36 + 72 = 108); as 4 peças (144); sem dividir por 2 (180) |
| 17 E | 2019 Q16 — "Só a estrutura: livros numa estante, com capas e miolo de espessuras dadas e um deles virado; distância entre duas páginas" | Três volumes I, II, III em pé numa estante, nessa ordem da esquerda para a direita, com a lombada virada para quem olha. Num volume em pé, a 1ª página fica do lado direito e a última do lado esquerdo. Cada capa tem 2 mm e cada miolo 30 mm. O volume II está de cabeça para baixo. Qual é a distância, em mm, da 1ª página do II à 1ª página do III? | 4 [e-primeira-a-esquerda] · 34 [e-ignora-a-virada] · 60 [e-esquece-as-capas] · 62 · **64*** | Posições em mm (cada volume tem 34): II virado tem a 1ª página em 36, e a do III fica em 100, então 64. Erros: com a 1ª página à esquerda nos volumes em pé, 70 − 66 = 4; sem virar o II, 100 − 66 = 34; sem capas, 90 − 30 = 60. Lista oficial 88 a 92: nenhuma coincide |
| 18 C | 2025 Q18 — "Só a estrutura: faixa de duas linhas em que todas as janelas 2 × 2 têm a mesma soma; achar números escondidos" | Faixa 2 × 5 (figura): em cima `6 11 ? 8 10`, embaixo `9 8 12 ? ?`. As quatro janelas de 2 × 2 casas vizinhas têm a mesma soma. Qual é a soma dos três números escondidos? | 15 [e-colunas-todas-iguais] · 17 · **19*** · 27 [e-coluna-igual-a-vizinha] · 34 [e-responde-a-janela] | Testa de 0 a 40 em cada `?`: só 3, 11 e 5 servem, soma 19. 2º caminho: as colunas 1, 3, 5 têm a mesma soma (15) e as colunas 2, 4 também (19). Erros: todas as colunas somando 15 dá 3 + 7 + 5 = 15; cada coluna igual à da esquerda dá 7 + 11 + 9 = 27; a soma da janela, 34. Dados oficiais {1, 2, 3, 4, 7} e alternativas {22, 23, 25, 26, 28}: nenhum coincide |
| 19 D | 2024 Q19 — "Só a estrutura: duas pessoas sabem cada uma um atributo de um objeto escolhido; falas de 'não sei' e 'agora sei' determinam o objeto" | Nove cartas: círculo azul, círculo verde, quadrado azul, quadrado verde, triângulo azul, triângulo amarelo, estrela azul, coração verde, coração amarelo. A professora escolhe uma, conta a cor a Nuno e a forma a Sara. Nuno diz: "Não sei qual é, e sei que a Sara também não sabe." Sara diz: "Agora eu sei." Nuno diz: "Agora eu também sei." Qual é a carta? | círculo verde · quadrado verde · triângulo azul · **triângulo amarelo*** · estrela azul [e-ignora-o-sei-que-ela-nao-sabe] | Filtra as 9 cartas fala por fala (conhecimento como conjuntos): sobra só o triângulo amarelo. Erro: sem a 2ª parte da 1ª fala, a estrela azul (forma única) já seria a de Sara saber. Alternativas na ordem da lista do enunciado |
| 20 B | 2019 Q20 — "Só a estrutura: papel quadrado dobrado na diagonal e depois em pontas; área visível da figura final" | Um quadrado de papel de 10 cm de lado é dobrado na diagonal e vira um triângulo com o ângulo reto em A e catetos AB e AD (área 50 cm²). A ponta B é dobrada para dentro numa linha perpendicular a AB a 2 cm de B. A ponta D é dobrada numa linha perpendicular a AD a 4 cm de D. As abas caem dentro do triângulo e não se tocam. Qual é a área da figura vista de cima? | 30 [e-tira-duas-vezes] · **40*** · 42 [e-esquece-uma-aba] · 46 · 50 [e-so-a-diagonal] | Polígono final por coordenadas com `Fr`: 50 − 2 − 8 = 40. As pontas cortadas são triângulos de catetos 2 e 2 (2 cm²) e de catetos 4 e 4 (8 cm²); dobradas para dentro, saem do contorno. Erros: tirar duas vezes cada ponta, 50 − 4 − 16 = 30; tirar só a ponta D, 50 − 8 = 42; não dobrar as pontas, 50. A oficial usa lado 8 |

Notas para o executor:
- **Fonte dos dados:** a tabela fixa dados, alternativas, ordem e gabarito.
- **Figuras de dados** (q02, q05, q07, q11, q13, q15, q18): o teste lê a figura do JSON e compara com as constantes. Quem
  muda uma sem mudar a outra faz o teste falhar.
- **Erros:** cada `e-…` é um erro previsto da questão com esse id. O valor de cada um sai da regra do erro calculada no
  teste, nunca de número digitado. Quando a origem não produz exatamente o valor da tabela, a alternativa vira neutra e
  o commit registra a mudança.
- **Conferência no PDF:** o executor abre cada referência e registra no commit uma linha por questão, no formato `qN:
  conferida em OBMEP <ano> Q<k>; coincidências: <nenhuma | o quê, em que papel, por que ficou>`.
  - Coincidências já conhecidas: q07 tem alternativas 2, 3, 4, 6 em comum com a lista oficial {2, 3, 4, 5, 6}. Toda
    questão de menor número de cores tem respostas de 2 a 7, e a lista não é a mesma. Se o gabarito oficial for 3, trocar o
    mapa para um anel de 5 regiões (gabarito 4) e registrar.
  - q01: dados oficiais conferidos, nenhum repetido.

## Passos
1. **As 20 questões.** Arquivo: `banco/obmep-f1-2.json`. A tabela "Questões" é a fonte. Enunciados em palavras próprias,
   com cada símbolo da figura definido.
   - `observacao` = o texto entre aspas da coluna "Referência".
   - `solucao`: começa pela resposta ou chega nela no último passo, com passos curtos e sem letra no lugar de número.
   - `ideia`: uma frase que é a chave da questão (não o resumo da conta).
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido` com a nova lista) e os do passo 2.
     Sem o JSON, `lista_do_banco("obmep-f1-2")` falha.
2. **Testes do lote.** Arquivos: `crates/olimpic-core/tests/banco_obmep_f1_2/main.rs` e `parte1.rs` … `parte4.rs`.
   - O `main.rs` segue o `banco_obmep_f1_1/main.rs` do infra:
     - doc no topo (o que o lote prova);
     - `#[path = "../comum/mod.rs"] mod comum;`, `mod parte1;` … `mod parte4;`;
     - `pub use comum::banco::{confere_erros_ligados, sem_sufixo};`, `const ID: &str = "obmep-f1-2";` e
       `pub fn questao(n)`;
     - `const TOPICOS: [(&str, usize); 8]` e `const REFERENCIAS: [(u32, u32); 20]` (o tipo que a macro aceitar), com
       as tabelas acima;
     - `testes_gerais_do_lote!(objetivo: ID, Estilo::ObmepF1, TOPICOS, letras = [4; 5], referencias = REFERENCIAS);`.
   - Auxiliar usado em duas partes fica no `main.rs`, com doc. Previstos: a simulação de posições por passo (q03, q12) e a
     força bruta de "k cores" (q07), se a q05 ou outra precisar dela. Nada se copia de `tests/comum`.
   - `parteN.rs`: um `#[test]` por questão (`q01_mancha_na_conta` … `q20_triangulo_dobrado`). Cada teste faz o seguinte:
     - guarda os dados (ou lê a figura com `figura_da`/`grade`);
     - recalcula o gabarito pela força bruta da coluna "Teste", afirmando o tamanho do espaço percorrido, e pelo 2º
       caminho;
     - confere as alternativas na ordem (`confere_alternativas_por` ou `confere_gabarito_texto`);
     - calcula cada valor de erro pela regra e compara com `confere_erros_ligados`;
     - confere com `confere_enunciado` que o enunciado cita os dados.
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f1_2` → 29 passed (9 gerais + 20). Sem o passo 1, todos
     falham ao carregar a lista. Com um gabarito trocado, falham `letras_do_gabarito` e o teste da questão.
3. **Commit** no branch `feat/banco-obmep-f1-2`. O corpo traz uma linha de conferência no PDF por questão (lição 2) e
   toda troca em relação a esta ficha (antigo, novo, motivo), procurada com
   `grep -rni "<termo antigo>" banco/obmep-f1-2.json crates/olimpic-core/tests/banco_obmep_f1_2/`.

## Paralelismo
- O lote roda em paralelo com `banco-canguru-2`, cada um no seu worktree:
  - `../Olimpic-wt/banco-obmep-f1-2`: `banco/obmep-f1-2.json` e `crates/olimpic-core/tests/banco_obmep_f1_2/`.
  - `../Olimpic-wt/banco-canguru-2`: `banco/canguru-2.json` e `crates/olimpic-core/tests/banco_canguru_2/`.
- Os arquivos são disjuntos e nenhum dos dois toca `tests/comum/`.
- `confere_banco_inteiro` e `confere_ineditas` leem todas as listas de `banco/`. Isso não cria conflito: as referências
  são de provas diferentes e os ids são diferentes.

## Ordem de merge
feat/banco-infra-lotes-2 → feat/simulados-e-historico → feat/banco-obmep-f1-2 → feat/banco-canguru-2

Os dois lotes desta onda podem entrar em qualquer ordem: entra primeiro quem passar primeiro pelo crítico e pelo portão.
O segundo faz `git merge main` no seu worktree e roda `scripts/wt.sh gate` de novo antes do merge.

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f1_2` → 29 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f1_1` → o mesmo número de testes de antes, todos passando. A
      referência inédita entre listas passa dos dois lados.
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas` → passa.
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa. O
      simulado novo aparece na escolha.
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f1-2.json'));q=l['questoes'];print(l['simulado'],len(q),''.join(x['gabarito']['objetiva']['correta'] for x in q),sorted({x['topico'] for x in q}))"`
      → `obmep-f1 20 DBAECABDCEAECBDAECDB` e os 8 tópicos da tabela.
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f1-2.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `git diff --stat main...HEAD` → só `banco/obmep-f1-2.json` e `crates/olimpic-core/tests/banco_obmep_f1_2/`.
- [ ] `bash scripts/check.sh --quick` passa. O completo roda na etapa 4.
- [ ] Crítico (`conteudo`), em cada questão:
  - refaz cada conta;
  - abre a questão citada no PDF;
  - confirma que a `observacao` descreve o que a questão aproveita e que nenhuma frase, ordem de frases, sequência de
    itens ou lista de alternativas foi copiada da oficial;
  - confirma que cada distrator sai exatamente da origem do seu erro e que o gabarito não aparece como dado.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Figura em texto lida de outro jeito (q02, q05, q07, q11, q13, q15) | alta | Enunciado define cada símbolo e a vizinhança (lado comum); o teste lê a figura do JSON |
| Erro previsto que não sai da origem descrita | média | O teste calcula cada valor pela regra. Se não bater, a alternativa vira neutra e o commit registra |
| Coincidência numérica com a oficial (q07: respostas de 2 a 7) | certa na q07 | Lista diferente da oficial, gabarito conferido contra o oficial, linha no commit |
| q02 (estacionamento) com solução mais curta não vista | baixa | Busca em largura completa no teste, que afirma que nenhuma sequência de 3 serve |
| q19 (falas de conhecimento) com leitura dupla de "sei que a Sara também não sabe" | média | O enunciado diz que Nuno sabe só a cor e Sara só a forma. A solução explica cada fala; o teste filtra fala por fala |
| Lote 2 parecido com o lote 1 | baixa | Referências diferentes por construção; o crítico compara com `banco/obmep-f1-1.json` |

## Ressalvas pendentes afetadas
Nenhuma.
