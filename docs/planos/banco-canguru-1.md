# Plano: banco-canguru-1

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 3 de `docs/planos/banco-e-simulados.md`): simulado 1 do
Canguru de Matemática Brasil, Nível E — 24 questões objetivas originais (8 de 3, 8 de 4 e 8 de 5 pontos), figuras só em
texto monoespaçado.
**Tipo de entrega:** conteudo   **Data:** 2026-12-07

Procedimento comum: seção "O que toda questão do banco precisa ter" de `docs/planos/banco-e-simulados.md`, as "Lições
dos críticos" de `docs/planos/aulas-lotes.md` (as que valem para questões, repetidas abaixo) e o formato do doc de
`crates/olimpic-core/src/banco/mod.rs`. Este lote usa os auxiliares que `banco-obmep-f1-1` (onda 2) cria em
`crates/olimpic-core/tests/comum/banco.rs`; ele só começa depois do merge da onda 2 (`banco-obmep-f1-1` e
`prova-objetiva`) no `main`.

## Objetivo
`banco/canguru-1.json` passa a ter um simulado completo e válido do Canguru Nível E (`"simulado": "canguru"`, 24
questões, valores 3/4/5 nas faixas oficiais), com cada gabarito, distrator e erro previsto recalculado por teste, e o
banco embutido (`catalogo::banco()`, da `prova-objetiva`) passa a ter o primeiro simulado do Canguru — o que a tela
(`prova-objetiva-tela`, em paralelo) abre.

## Fora do escopo
- Qualquer arquivo em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, `build.rs` e **todo**
  `crates/olimpic-core/tests/comum/` (nem `banco.rs`, nem `mod.rs`, nem `aulas.rs`): auxiliar novo fica no `main.rs` do
  lote. Se o lote precisar de mudança em `tests/comum`, no validador ou num glifo novo, o executor para e devolve ao
  orquestrador (vira feature de infraestrutura sozinha).
- Questão que só existe com desenho elaborado (vistas em perspectiva, figuras curvas). Toda figura deste lote é grade de
  caracteres ASCII (`#`, `.`, `/`, `\`, `|`, `-`, `+`, `>`, `<`, `^`, `v`, letras e algarismos), até 40 colunas.
- Questões do Canguru 2025 (o PDF é desenhado em curvas; nenhuma referência deste lote é de 2025) e de 2021 (fora da
  amostra do mapa).

## Lições dos críticos que valem para questões (de `docs/planos/aulas-lotes.md`)
1. **Original de verdade:** mudar só os números não basta; mude contexto **e** disposição (personagem, objeto, ordem das
   frases, o que se pergunta). Alternativas próprias, nunca a lista oficial.
2. **Números da oficial (regra deste lote):** nenhum **dado** numérico da questão oficial reaparece como dado; a lista de
   alternativas nunca repete a oficial (nem com outra ordem); o gabarito é diferente do gabarito oficial. No Canguru E
   as alternativas oficiais são quase sempre de 1 a 9, então um número pequeno de **uma** alternativa pode coincidir; o
   executor confere cada questão no PDF de `provas/` e registra no commit o que coincidiu e por quê ficou.
3. **Gabarito diferente dos dados** do enunciado, salvo quando a resposta é um nome, uma letra de figura ou um par da
   lista (questões 2, 3, 6, 8, 10, 11, 12, 15, 19, 24).
4. **Valor ligado a erro previsto sai da regra do erro**, calculada no teste; nunca número digitado.
5. **`reacao` genérica** (fala do professor, até `voz::MAX_CARACTERES_TRECHO` caracteres, sem número da questão);
   `descricao` cita o número concreto.
6. **`observacao`** começa com "Só a estrutura:" e descreve a estrutura que a questão **de fato** aproveita (a coluna
   "Referência" abaixo), nunca o enunciado oficial.
7. **Solução começa pela resposta** ou chega nela no último passo, citando o número ou o texto da alternativa; passos
   curtos, para reler no caderno de erros. `ideia`: uma frase.
8. **Uma palavra, um sentido**; números são masculinos; frases citadas entre aspas.
9. Toda mudança de número, texto de alternativa, figura ou id em relação a este plano vai no corpo do commit (antigo,
   novo, motivo).
10. Auxiliar que já existe em `tests/comum/aulas.rs` ou `tests/comum/banco.rs` não se copia: importa-se. Fecho repetido
    em duas partes do lote vai para o `main.rs` do lote.
11. Antes do commit, leia cada `reacao` contra a questão de cada alternativa que aponta o erro.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato, `banco::carregar`, `ListaValida`, `conferir_banco`, `Estilo::Canguru.formato()` (24 questões, `Valores::PorFaixa(&[(3, 8), (4, 8), (5, 8)])`) | `crates/olimpic-core/src/banco/` | Ler e validar; o validador já confere a ordem de valores do simulado |
| `lista_do_banco`, `questoes_por_id`, `como_pergunta`, `confere_cobertura_do_banco`, `confere_topicos`, `confere_referencias`, `confere_ineditas`, `confere_glifos`, `confere_reacoes` | `crates/olimpic-core/tests/comum/banco.rs` (onda 2) | Todo o `main.rs` do lote; nenhuma reescrita |
| `confere_gabarito_texto`, `confere_alternativas_por`, `confere_formulas`, `erros_do_json`, `erros_das_alternativas`, `erros_da_tabela`, `numero_do_texto`, `cita`, `permutacoes`, `combinacoes`, `so_um`, `confere_enunciado` | `crates/olimpic-core/tests/comum/aulas.rs` | Conferência de cada questão em `parteN.rs`, via `como_pergunta(q)` |
| `catalogo::{PASTA_BANCO, mapa_curricular}` | `src/catalogo.rs` | Achar o arquivo; amostra do tópico |
| Os 5 PDFs do Nível E em `provas/` (fora do git) | `docs/mapa-curricular.md`, "(f) Fontes" | Conferir estrutura e números de cada referência |

Nota sobre `confere_letras_equilibradas(&Lista, por_letra)` (de `comum::banco`): ela exige a mesma contagem para cada
letra, e 24 não divide por 5. O lote **não** a usa; o teste `letras_quase_equilibradas` do `main.rs` conta as letras com
`questoes_por_id` e confere a distribuição fixada abaixo (A, B, C, D com 5; E com 4). Se o crítico pedir uma versão
geral (`min..=max`), ela vira feature de infraestrutura depois desta onda (este lote não toca `tests/comum`).

## Arquivos (lista fechada)
- `banco/canguru-1.json` (novo)
- `crates/olimpic-core/tests/banco_canguru_1/main.rs`, `faixa3.rs`, `faixa4.rs`, `faixa5.rs` (novos; 8 questões cada,
  uma parte por faixa de pontos)

Nada mais. Em especial **nada** em `crates/olimpic-core/tests/comum/`, `src/`, `crates/olimpic-app/`.

## Passos

1. **As 24 questões** — arquivo: `banco/canguru-1.json`. Lista `id` `canguru-1`, `titulo` "Simulado 1 — Canguru de
   Matemática, Nível E", `simulado` `canguru`; questões `canguru-1-q01` … `canguru-1-q24`, `estilo` `canguru`, `valor` 3
   (q01–q08), 4 (q09–q16), 5 (q17–q24); referência com `id` `ref`, `prova` `Canguru de Matemática Brasil`, `nivel`
   `Nível E`, sem `fase`, `ano` e `questao` da tabela. A tabela "Questões" é a fonte.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido` com 2 listas, inclusive a regra
     `simulado` com as faixas 3/4/5) e os do passo 2.

2. **Testes do lote** — arquivos: `tests/banco_canguru_1/main.rs`, `faixa3.rs`, `faixa4.rs`, `faixa5.rs`.
   - `main.rs` (doc no topo: o que o lote prova; `#[path = "../comum/mod.rs"] mod comum;` como `banco_obmep_f1_1`;
     `mod faixa3; mod faixa4; mod faixa5;`), com os testes gerais:
     - `lista_e_simulado_oficial`: `simulado == Some(Estilo::Canguru)`, 24 questões, todas objetivas, valores
       `[3; 8] ++ [4; 8] ++ [5; 8]` (a ordem vem de `Estilo::Canguru.formato().valores`, nada digitado).
     - `cobre_as_24_questoes` (`confere_cobertura_do_banco` com os 24 ids).
     - `topicos_seguem_a_tabela` (`confere_topicos` com a tabela "Distribuição").
     - `referencias_da_amostra_e_ineditas` (`confere_referencias` + `confere_ineditas`: nenhuma referência é de aula
       nem do lote `obmep-f1-1`, que é de outra prova).
     - `faixa_da_referencia_e_a_da_posicao`: a questão da posição *i* (de 0) tem `referencia.questao` em
       `8·(i/8)+1 ..= 8·(i/8)+8` — a questão de 3 pontos imita uma de 3 pontos da prova real, e assim por diante (é a
       "dificuldade crescente" do Canguru). Sem o passo 1 ou com uma referência trocada de faixa, falha.
     - `letras_quase_equilibradas` (A, B, C, D: 5 vezes; E: 4 vezes; ver nota acima).
     - `glifos_das_aulas` (`confere_glifos` sobre o texto do arquivo), `reacoes_curtas` (`confere_reacoes`),
       `banco_confere_com_o_mapa` (`conferir_banco(&[obmep_f1_1, canguru_1], &mapa_curricular())` vazio: ids sem
       repetição entre as duas listas).
     - Auxiliares do lote, se aparecerem em duas faixas: `grade(&str) -> Vec<Vec<char>>` (lê a figura em linhas),
       `pecas_cobrem(regiao, pecas, girar, virar) -> Vec<…>` (poliminós: usado nas questões 2, 11 e 24) e
       `sem_unidade(&str)`. Ficam no `main.rs`, com doc.
   - `faixaN.rs`: um `#[test]` por questão (`q01_aspersores_da_horta` …). Cada teste guarda os **dados** (constantes ou
     a figura lida do próprio JSON por `grade`, quando o dado **é** a figura), **recalcula** o gabarito por força bruta e
     por um segundo caminho (coluna "Teste"), confere as alternativas na ordem (`confere_alternativas_por`,
     `confere_formulas`, `confere_gabarito_texto` sobre `como_pergunta(q)`), calcula cada valor de erro pela regra do
     erro e compara `erros_do_json` com a tabela (`erros_das_alternativas`, `erros_da_tabela`), e confere com
     `confere_enunciado` que o enunciado cita os dados.
   - Teste: `cargo test -p olimpic-core --test banco_canguru_1` → 33 passed (9 gerais + 24).

## Distribuição de tópicos (conferida por `topicos_seguem_a_tabela`)
Base: as 120 questões do Canguru E na amostra do mapa (2022 a 2026), × 0,2 (24 de 120), arredondado pelo maior resto.
`divisao-e-restos` (0,8), `operacoes-e-calculo-esperto` (0,6) e `contagem-por-casos-e-conjuntos` (0,6) têm **todas** as
questões do Canguru já usadas em aulas; as 3 vagas foram para os três maiores pesos (`quebra-cabecas-visuais`,
`logica-e-deducao` e `visao-espacial`, que ganha a 3ª vaga por ter o maior resto entre os seguintes). Os tópicos de 0,2
a 0,4 (`padroes-e-sequencias` 0,4 entra pelo maior resto) completam.

| Tópico | Amostra Canguru | × 0,2 | Questões | Posições |
|---|---|---|---|---|
| `quebra-cabecas-visuais` | 24 | 4,8 | 5 | 2, 8, 11, 12, 24 |
| `logica-e-deducao` | 23 | 4,6 | 5 | 3, 10, 19, 20, 21 |
| `equacoes-e-balancas` | 18 | 3,6 | 4 | 5, 13, 17, 18 |
| `visao-espacial` | 11 | 2,2 | 3 | 14, 22, 23 |
| `simetria-e-transformacoes` | 10 | 2,0 | 2 | 6, 15 |
| `galinhas-e-coelhos` | 4 | 0,8 | 1 | 9 |
| `contagem-por-listagem` | 4 | 0,8 | 1 | 16 |
| `sistema-decimal-e-algarismos` | 3 | 0,6 | 1 | 7 |
| `tabelas-graficos-e-media` | 3 | 0,6 | 1 | 1 |
| `padroes-e-sequencias` | 2 | 0,4 | 1 | 4 |
| **Total** | | | **24** | |

## Questões
Referências: todas Canguru de Matemática Brasil, Nível E, da amostra do tópico (tabela "(e)" de
`docs/mapa-curricular.md`) e **nenhuma** já usada em `aulas/*.json` (conferido em 2026-12-07 contra as 36 referências do
Canguru nas aulas; o teste `referencias_da_amostra_e_ineditas` refaz). A faixa da referência é a da posição.
Gabaritos: A, B, C, D 5 vezes; E 4 vezes.

Notação: alternativas na ordem A a E; `*` marca a correta; `[e-id]` o erro previsto que ela revela. Onde a coluna diz
"figura do executor", o plano fixa a regra, o gabarito e os erros; o executor desenha a figura (até 40 colunas) e o
teste prova por força bruta que ela tem **uma** resposta e que cada distrator vem da regra do seu erro.

### Faixa de 3 pontos (`faixa3.rs`)

| # | Tópico | Referência (só a estrutura) | Questão original (dados) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|---|
| 1 | `tabelas-graficos-e-media` | 2023 Q5 — "Só a estrutura: linha do tempo com os períodos em que cada uma de três coisas está ligada; somar o tempo que cumpre uma condição sobre quantas estão ligadas" | Três aspersores da horta, de 0 a 20 minutos, um `#` por minuto ligado (figura): `Norte  ..##.....##.........`, `Centro ....##############..`, `Sul    .##...#####.........`. Durante quantos minutos, ao todo, **exatamente um** aspersor fica ligado? | 14 [e-tira-so-as-sobreposicoes] · 4 · **11*** · 17 [e-pelo-menos-um] · 25 [e-soma-as-barras] | Conta minuto a minuto pelos intervalos N [2,4)∪[9,11), C [4,18), S [1,3)∪[6,11): 11; 2º caminho: (minutos com algum) − (com dois ou três) = 17 − 6. Erros: 20 − 6 (esquece os 3 minutos sem nenhum); 17; 4+14+7 |
| 2 | `quebra-cabecas-visuais` | 2023 Q4 — "Só a estrutura: escolher, entre várias peças, as duas que juntas formam um quadrado" | Cinco peças (figura, `#`), que podem ser giradas mas **não** viradas: P `.#./###`, Q `##./.#./.##`, R `..#/###`, S `##/.#/##`, T `##./###` (`/` separa as linhas). Quais duas formam um quadrado 3 × 3? | P e Q [e-conta-so-casas] · R e T [e-vira-a-peca] · **P e S*** · Q e R [e-conta-so-casas] · S e T | `pecas_cobrem` nos 10 pares (só girando): só P e S cobrem; 2º caminho: contagem de casas (4 + 5 = 9) e o encaixe explícito. Erros: pares com 9 casas que não cobrem nem virando (P e Q, Q e R); par que só cobre virando uma peça (R e T) |
| 3 | `logica-e-deducao` | 2026 Q5 — "Só a estrutura: objetos de comprimentos diferentes na figura, pistas de maior, de iguais e de comparação; achar o objeto de uma cor" | Cinco fitas P, Q, R, S, T (figura: barras de `=` com 7, 4, 9, 4 e 6 caracteres). A fita mais comprida é vermelha; a amarela e a branca têm o mesmo comprimento; a azul é mais comprida que a verde. Qual é a fita verde? | P [e-inverte-a-comparacao] · Q · R · S · **T*** | Força bruta nas 120 atribuições de cores que cumprem as pistas: verde é sempre T. Erro: com "a azul é mais **curta** que a verde", a verde é sempre P |
| 4 | `padroes-e-sequencias` | 2022 Q5 — "Só a estrutura: um ciclo de saltos de dois tamanhos na reta numerada; quantos saltos até um ponto" | Um robô na reta numerada sai do 0 e repete: passo de 1, passo de 1, passo de 4. Quantos passos ele dá até parar exatamente no 32? | 5 [e-conta-ciclos] · 11 · 15 [e-esquece-o-resto] · **17*** · 18 [e-conta-a-partida] | Simula as posições até 32 (17 passos, e 32 é atingido); 2º caminho: 32 = 5 × 6 + 2 → 5 × 3 + 2. Erros: 32 ÷ 6 inteiro (5); 5 × 3; 17 + 1 |
| 5 | `equacoes-e-balancas` | 2022 Q7 — "Só a estrutura: igualdade com um número faltando de cada lado; achar o par que a torna certa pela diferença dos números dados" | A + 135 = B + 142, em que A e B são números escondidos em fichas. Que números podem estar em A e em B, nessa ordem? | 6 e 1 [e-soma-em-vez-de-diferenca] · 8 e 15 [e-troca-a-ordem] · **20 e 13*** · 13 e 20 [e-troca-a-ordem] · 10 e 5 | Confere a igualdade em cada par (só "20 e 13"); 2º caminho: A − B = 142 − 135 = 7. Erros: par com soma 7; par com B − A = 7 |
| 6 | `simetria-e-transformacoes` | 2022 Q2 — "Só a estrutura: um raio de luz refletido por espelhos de duas faces numa grade; onde ele sai" | Figura do executor: grade 5 × 5 com espelhos `/` e `\` (de 4 a 6), o raio entra pela esquerda numa linha marcada com `>`; a borda tem letras F, G, H, J, K nas saídas possíveis. Em que letra o raio chega? | **F*** · G [e-reflete-ao-contrario] · H [e-atravessa-o-espelho] · J · K | Simula o raio (direção muda: `/` troca direita↔cima e esquerda↔baixo; `\` troca direita↔baixo e esquerda↔cima). Erros: simulação com `/` e `\` trocados (G); simulação que ignora o 1º espelho do caminho (H). O teste confere que as três simulações dão letras diferentes |
| 7 | `sistema-decimal-e-algarismos` | 2024 Q5 — "Só a estrutura: números consecutivos com algarismos apagados; descobrir o que foi apagado" | Quatro números consecutivos, em ordem crescente, com algarismos apagados: `6?8`, `?99`, `7??`, `?01`. Qual é a soma de todos os algarismos apagados? | 21 [e-centena-repetida] · **22*** · 24 · 40 [e-soma-os-visiveis] · 19 | Força bruta: único início n de 100 a 996 com n, n+1, n+2, n+3 cumprindo os moldes (698); soma 9 + 6 + 0 + 0 + 7. Erros: o 4º com a centena do 1º (601); soma dos algarismos que aparecem |
| 8 | `quebra-cabecas-visuais` | 2022 Q6 — "Só a estrutura: quadriculado com números em que casas vizinhas não repetem; escolher a peça que completa o buraco" | Figura do executor: quadriculado 4 × 4 com os números 1, 2 e 3 e um buraco 2 × 2 (`?`); casas com um lado em comum não têm o mesmo número. Alternativas: cinco peças 2 × 2 escritas como "a b / c d". Qual completa? | A [e-confere-so-por-dentro] · B [e-confere-so-as-linhas] · C · D · **E*** | Para cada peça, confere todas as vizinhanças do quadriculado completo: só E serve. Erros: peça sem repetição dentro dela mas que repete com a borda (A); peça que só repete na vertical (B). O teste confere que C e D também repetem |

### Faixa de 4 pontos (`faixa4.rs`)

| # | Tópico | Referência (só a estrutura) | Questão original (dados) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|---|
| 9 | `galinhas-e-coelhos` | 2024 Q12 — "Só a estrutura: total fixo repartido todo dia em duas porções desiguais entre dois; do total de um, achar o do outro" | Uma mãe-pássaro traz 13 sementes por dia aos dois filhotes: 7 ao que chega primeiro e 6 ao outro. Em alguns dias, um filhote comeu 45 sementes. Quantas o outro comeu? | 33 [e-dias-errados] · 38 [e-sempre-um-a-menos] · 40 · **46*** · 52 [e-sempre-um-a-mais] | Força bruta em dias d e vezes k que ele chegou primeiro (7k + 6(d − k) = 45, 0 ≤ k ≤ d): único d = 7; o outro: 13 × 7 − 45. Erros: d = 45 ÷ 7 truncado (6) → 13 × 6 − 45; 45 − 7; 45 + 7 |
| 10 | `logica-e-deducao` | 2024 Q10 — "Só a estrutura: cada pessoa escolhe uma coisa de que gosta, todas diferentes; pela lista de gostos, achar quem fica com qual" | Figura do executor: tabela 5 × 5 (crianças Ari, Bia, Cadu, Davi, Eva × brinquedos bola, pipa, peteca, ioiô, carrinho) com `X` onde a criança gosta; cada uma pega um brinquedo de que gosta, todos diferentes. Quem fica com a peteca? | Ari [e-escolhe-na-ordem] · **Bia*** · Cadu · Davi [e-esquece-todos-diferentes] · Eva | Permutações: só uma distribuição cumpre a tabela; nela a peteca é de Bia. Erros: distribuição gulosa na ordem da tabela (cada um pega o 1º livre de que gosta) dá a peteca a Ari; sem "todos diferentes", Davi também pode pegá-la e é o único outro (o teste confere) |
| 11 | `quebra-cabecas-visuais` | 2023 Q9 — "Só a estrutura: uma figura coberta por várias peças diferentes; qual peça cobre a casa marcada" | Figura do executor: região de 20 casas (`#`, uma delas `*`) e cinco peças de 4 casas chamadas I, O, T, L, S, que podem ser giradas e viradas, cada uma usada uma vez. Qual peça cobre a `*`? | **L*** · T [e-encaixa-por-partes] · O · I · S | `pecas_cobrem` acha todas as coberturas; em todas, a `*` fica sob L (o executor ajusta a região até isso valer). Erro: a peça que cobre a `*` numa cobertura **parcial** de 16 casas que o aluno começa pelo canto e não fecha (o teste monta essa cobertura e confere que é T) |
| 12 | `quebra-cabecas-visuais` | 2026 Q12 — "Só a estrutura: cada casa tem uma seta para a vizinha; de onde começar para passar por todas uma vez" | Quadriculado 3 × 5, casas numeradas de 1 a 15 por linhas, cada uma com uma seta (`>` `<` `^` `v`): 1 v, 2 <, 3 <, 4 <, 5 <, 6 v, 7 >, 8 >, 9 v, 10 ^, 11 >, 12 >, 13 ^, 14 >, 15 ^. Em que casa começar para visitar as 15, uma vez cada? | 1 [e-comeca-num-canto] · **7*** · 8 · 12 · 13 [e-comeca-no-fim] | Segue as setas a partir de cada casa: só a 7 visita as 15 (7, 8, 9, 14, 15, 10, 5, 4, 3, 2, 1, 6, 11, 12, 13); 2º caminho: a 7 é a única casa para a qual nenhuma seta aponta. Erros: a casa 1 (canto) e a 13 (a última do caminho) visitam só 14 casas |
| 13 | `equacoes-e-balancas` | 2022 Q12 — "Só a estrutura: tabuleiro 3 × 3 em que linhas e colunas deviam ter a mesma soma; um número está errado" | Tabuleiro (figura): `11 6 13` / `12 10 15` / `7 14 9`. As três linhas e as três colunas deviam ter a mesma soma, mas um número está errado. Qual? | **15*** · 12 [e-confere-so-as-linhas] · 13 [e-confere-so-as-colunas] · 10 [e-confere-so-as-linhas] · 14 | Para cada casa, testa valores de 1 a 40: só trocar o 15 (por 8) iguala as seis somas; 2º caminho: a linha e a coluna com soma 37 se cruzam no 15. Erros: casas cuja troca iguala só as linhas (12, 10) ou só as colunas (13) |
| 14 | `visao-espacial` | 2022 Q16 — "Só a estrutura: cubo grande montado com cubinhos de tipos diferentes; contar os de um tipo, inclusive os que não aparecem" | Um cubo 4 × 4 × 4 de cubinhos brancos é pintado de azul por fora e desmontado. Quantos cubinhos têm exatamente duas faces azuis? | 12 [e-uma-por-aresta] · **24*** · 32 [e-inclui-os-cantos] · 48 [e-quatro-por-aresta] · 56 [e-todos-de-fora] | Percorre os 64 cubinhos e conta faces na borda: 24; 2º caminho: 12 arestas × (4 − 2). Erros: 12; 24 + 8; 12 × 4; 64 − 8 |
| 15 | `simetria-e-transformacoes` | 2024 Q15 — "Só a estrutura: folha numerada na frente e no verso, virada e cortada em cartões; descobrir os números escondidos" | Figura do executor: folha 2 × 3 com 1 a 6 na frente (figura da frente) e 7 a 12 no verso (figura do verso **como se vê depois de virar a folha da esquerda para a direita**); cortada em 6 cartões postos em fila mostrando algumas faces e dois `?`. Qual a soma dos números nos `?`? | A · B · C · D [e-sem-espelhar] · **E*** | Monta cada cartão (frente, verso) refletindo as colunas do verso; acha o lado escondido de cada cartão da fila; soma. Erro: mesma conta sem refletir as colunas do verso (o teste confere que dá o valor da D e que difere da E) |
| 16 | `contagem-por-listagem` | 2024 Q14 — "Só a estrutura: montar uma fila com peças fixas nas pontas e algumas peças diferentes no meio; contar as filas possíveis" | Um trem de brinquedo tem a locomotiva na frente, o vagão de fim atrás e, entre eles, 2 ou 3 vagões escolhidos entre um vermelho, um azul, um verde e um amarelo (sem repetir cor; a ordem importa). Quantos trens diferentes? | 10 [e-ordem-nao-importa] · 12 [e-esquece-um-caso] · 24 [e-esquece-um-caso] · **36*** · 80 [e-repete-a-cor] | Lista as sequências de 2 e 3 cores distintas (`permutacoes`): 12 + 24; 2º caminho: 4 × 3 + 4 × 3 × 2. Erros: `combinacoes` (6 + 4); só 2 vagões; só 3; 4² + 4³ |

### Faixa de 5 pontos (`faixa5.rs`)

| # | Tópico | Referência (só a estrutura) | Questão original (dados) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|---|
| 17 | `equacoes-e-balancas` | 2022 Q18 — "Só a estrutura: símbolos que escondem números diferentes de uma lista; com as igualdades dadas, achar o valor de uma expressão" | Sol, Lua, Estrela e Nuvem escondem os números 4, 6, 9 e 11, um em cada. Sol + Lua = Estrela + 1, e Nuvem é maior que Sol. Quanto vale Estrela + Nuvem? | 10 [e-responde-outra-soma] · 17 · 19 [e-responde-outra-soma] · **20*** · 30 [e-soma-os-quatro] | Permutações: duas atribuições cumprem as pistas (Sol e Lua trocam 4 e 6), as duas com Estrela 9 e Nuvem 11 → 20 (a pergunta não depende da troca; o teste confere as duas). Erros: Sol + Lua (10); Sol + Lua + Estrela (19); soma dos quatro |
| 18 | `equacoes-e-balancas` | 2023 Q23 — "Só a estrutura: números diferentes em círculos ligados; cada ligação mostra a soma dos dois; achar o número de um círculo" | Seis círculos em fila recebem 2, 3, 4, 5, 6 e 7, um em cada; as somas de vizinhos, da esquerda para a direita, são 12, 9, 8, 9 e 7 (figura: `( )12( )9( )8( )9( )7( )`, o 3º círculo pintado). Que número fica no círculo pintado? | **2*** · 3 · 4 [e-metade-da-soma] · 6 · 7 | Permutações de 2 a 7: única fila 5, 7, 2, 6, 3, 4; 2º caminho: 12 só sai de 5 + 7 e o 2º vizinho do 12 tem de estar também no 9 → 7, depois 9 − 7. Erro: metade da soma 8 (supõe os dois vizinhos iguais) |
| 19 | `logica-e-deducao` | 2023 Q17 — "Só a estrutura: fila com poucos de um tipo; em todo grupo de alguns seguidos há exatamente um; achar uma posição certa" | Fila de 15 crianças, 3 delas de boné; em cada grupo de 4 crianças seguidas há exatamente uma de boné. Em que posição certamente há uma criança de boné? | 3ª · **8ª*** · 9ª [e-comeca-no-inicio] · 10ª [e-espaco-errado] · 13ª | Força bruta nos C(15, 3) conjuntos: único {4, 8, 12}; 2º caminho: bonés a cada 4 e o 1º na 4ª (senão sobra grupo sem boné no fim). Erros: começar na 1ª (1, 5, 9); espaçar de 5 (5, 10, 15) |
| 20 | `logica-e-deducao` | 2026 Q23 — "Só a estrutura: botões em fila; apertar um troca o estado dele e dos vizinhos; menor número de apertos" | Seis lâmpadas em fila, da esquerda para a direita: apagada, apagada, apagada, apagada, acesa, apagada. Apertar uma lâmpada troca o estado dela e das vizinhas. Menor número de apertos para todas ficarem acesas? | **3*** · 2 · 4 · 5 [e-uma-por-apagada] · 6 [e-conta-as-lampadas] | Busca em largura nos 64 estados: 3 (e nenhum par de apertos serve); 2º caminho: apertar as lâmpadas 2, 5 e 6 (o teste confere). Erros: número de apagadas; número de lâmpadas |
| 21 | `logica-e-deducao` | 2024 Q22 — "Só a estrutura: cada casa mostra quantas vizinhas têm algo escondido; descobrir quantas têm" | Quadriculado 3 × 4 (figura): `1 2 0 1` / `1 2 3 0` / `2 2 1 1`; algumas casas têm uma moeda, e o número de cada casa diz quantas casas vizinhas (lado comum) têm moeda. Quantas moedas há? | 3 · 4 [e-divide-por-quatro] · **5*** · 6 · 16 [e-soma-os-numeros] | Força bruta nos 4096 conjuntos: um só cumpre os números (5 moedas); 2º caminho: a soma 16 = soma dos vizinhos de cada moeda (o teste confere). Erros: soma dos números; soma ÷ 4 |
| 22 | `visao-espacial` | 2022 Q19 — "Só a estrutura: pilhas de cubos iguais; uma formiga sobe, anda e desce por cima delas; distância percorrida" | Seis pilhas em fila de cubos de 4 cm, com 1, 3, 2, 2, 4 e 1 cubos (figura de lado, `#`). A formiga sai da mesa logo antes da 1ª pilha, anda sempre por cima e desce à mesa logo depois da última. Quantos centímetros anda? | 24 [e-so-o-chao] · 40 [e-so-vertical] · 44 [e-esquece-as-descidas] · **64*** · 128 [e-sobe-e-desce-cada-pilha] | Horizontal 6 × 4 = 24 mais vertical 4 × Σ\|diferença\| das alturas com 0 nas pontas (0, 1, 3, 2, 2, 4, 1, 0 → 10) = 40; 2º caminho: subidas = descidas = 4 × 5, então 24 + 2 × 20. Erros: 24; 40; 24 + 20; 24 + 2 × 4 × 13 |
| 23 | `visao-espacial` | 2024 Q24 — "Só a estrutura: cubo grande montado com cubinhos de dois tipos; mínimo de um tipo, pensando nos cubinhos que ficam escondidos" | Um cubo 3 × 3 × 3 vai ficar apoiado numa mesa. Só os cubinhos que aparecem (de cima ou dos lados) precisam ser vermelhos. Pelo menos quantos vermelhos? | 9 [e-so-o-de-cima] · 18 · **25*** · 26 [e-esquece-a-mesa] · 45 [e-conta-as-faces] | Percorre os 27 e marca os que têm face em cima ou dos lados: 25; 2º caminho: 27 − 2 (os dois da coluna do meio que não estão no topo). Erros: 9; 27 − 1; 5 × 9 |
| 24 | `quebra-cabecas-visuais` | 2024 Q20 — "Só a estrutura: três peças pequenas, que podem ser giradas, montam blocos maiores; qual bloco elas NÃO montam" | Figura do executor: três peças (de 2, 3 e 4 casas) e cinco blocos de 9 casas numerados 1 a 5; as peças podem ser giradas, não viradas. Qual bloco **não** pode ser montado? | 1 [e-nao-gira] · 2 · 3 · 4 · **5*** | `pecas_cobrem` com girar: blocos 1 a 4 cobertos, o 5 não. Erro: o bloco 1 só é coberto girando alguma peça (sem girar, não cobre: o aluno que não gira o descarta). O teste confere também que o bloco 5 não é coberto nem virando |

Notas para o executor:
- A tabela fixa dados, alternativas, ordem e gabarito (onde não diz "figura do executor"). Enunciado, solução, ideia e
  erros previstos (tipo, descrição com número, origem, reação genérica) o executor escreve, pelas lições. Cada `e-…` é um
  erro previsto da questão com o mesmo id; duas alternativas com o mesmo erro (questões 2, 5, 13, 16, 17) são permitidas
  pelo formato.
- "Figura do executor" (questões 6, 8, 10, 11, 15, 24): desenhar, rodar o teste da questão (que procura por força bruta)
  e ajustar a figura até o teste provar resposta única, a letra do gabarito da tabela e cada distrator de erro vindo da
  sua regra. A figura final vai no corpo do commit.
- Figuras de dados (questões 1, 2, 3, 12, 13, 18, 21, 22): o teste lê a figura do JSON com `grade` e confere que ela é a
  dos dados da tabela (quem muda a figura e esquece a conta, ou o contrário, faz o teste falhar).
- Alternativas com texto ("P e S", "8ª", "20 e 13"): `confere_gabarito_texto`; números puros: `confere_alternativas_por`.
- Glifos: só os já usados nas aulas (`confere_glifos`); por isso a questão 5 usa fichas "A" e "B" (`□` e `△` não
  aparecem em nenhuma aula, conferido em 2026-12-07).
- Ao conferir no PDF de `provas/`, se um **dado** coincidir com a questão oficial, trocar e registrar no commit (lição 2).

## Paralelismo
Roda em paralelo com `prova-objetiva-tela` (onda 3), cada um no seu worktree, depois do merge da onda 2. Arquivos
disjuntos: este lote só toca `banco/canguru-1.json` e `crates/olimpic-core/tests/banco_canguru_1/`; a tela toca
`crates/olimpic-core/src/{prova/sala.rs,prova/visao.rs,prova/mod.rs,sala.rs}`, `crates/olimpic-app/**`. Nenhum dos dois
toca `crates/olimpic-core/tests/comum/`. O teste de glifos do banco da tela lê o banco embutido: depois do merge dos
dois, ele passa a cobrir também `canguru-1` no `main` (por isso o lote entra primeiro).

## Ordem de merge
feat/banco-canguru-1 → feat/prova-objetiva-tela

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_canguru_1` → 33 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco` → passa (`banco_do_repositorio_e_valido` com 2 listas).
- [ ] `cargo test -p olimpic-core --lib catalogo::` → passa (o banco embutido tem as 2 listas e confere com a pasta).
- [ ] `cargo test -p olimpic-core --test prova_objetiva` → passa (`todo_simulado_objetivo_embutido_abre` abre o
      `canguru-1`: 24 questões, 6000 s; entregue em branco dá 24).
- [ ] `python3 -c "import json;l=json.load(open('banco/canguru-1.json'));q=l['questoes'];print(l['simulado'],len(q),[x['valor'] for x in q].count(3),[x['valor'] for x in q].count(4),[x['valor'] for x in q].count(5),sorted({x['gabarito']['objetiva']['correta'] for x in q}))"`
      → `canguru 24 8 8 8 ['A', 'B', 'C', 'D', 'E']`.
- [ ] `python3 -c "import json;l=json.load(open('banco/canguru-1.json'));print(max(len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))))"`
      → no máximo 40.
- [ ] `git diff --stat main...HEAD` → só `banco/canguru-1.json` e `crates/olimpic-core/tests/banco_canguru_1/`.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF de `provas/`, confirma que a estrutura bate
      com a `observacao`, que nem o enunciado nem a lista de alternativas foram copiados e que cada figura se lê sem
      ambiguidade em 40 colunas.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Figura em texto ambígua (2, 6, 8, 11, 15, 24) | alta | O enunciado diz em palavras a regra (girar, virar, vizinho = lado comum); o teste recalcula a partir da figura lida do JSON |
| Questão parecida demais com a oficial | média | Contexto, disposição e o que se pergunta trocados na tabela (ex.: 1 pergunta "exatamente um", a oficial outro critério; 2 usa letras e 5 peças); o crítico compara no PDF |
| Números pequenos coincidirem com alternativas oficiais (1 a 9) | alta | Regra da lição 2 deste lote: dado nunca, lista nunca, gabarito nunca; uma alternativa pequena pode, registrada no commit |
| "Figura do executor" sem resposta única | média | O teste por força bruta é escrito **antes** da figura; o executor ajusta até passar |
| `confere_letras_equilibradas` não serve para 24 | certa | Teste local `letras_quase_equilibradas`; extração geral fica para depois (lote não toca `tests/comum`) |
| Conflito com `prova-objetiva-tela` | baixa | Arquivos disjuntos; merge do lote primeiro |

## Ressalvas pendentes afetadas
Nenhuma.
