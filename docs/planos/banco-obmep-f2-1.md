# Plano: banco-obmep-f2-1

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 4 de `docs/planos/banco-e-simulados.md`): simulado 1 da
OBMEP Nível 1, 2ª fase — 6 questões discursivas originais, com itens (a), (b), (c), critérios de correção que somam 20,
resposta final conferível, erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo (com uma parte pequena de código de teste: auxiliares discursivos em `tests/comum/banco.rs`)
**Data:** 2026-12-08

Procedimento comum: seção "O que toda questão do banco precisa ter" de `docs/planos/banco-e-simulados.md` (inclusive o
item **Discursivas**, acrescentado com este plano), as "Lições dos críticos" de `docs/planos/aulas-lotes.md` e o que o
crítico cobrou em `out/critic/banco-obmep-f1-1-{1,2,3}.json` (repetidos abaixo). Formato: doc de
`crates/olimpic-core/src/banco/mod.rs` — **o formato já cobre tudo o que este lote usa** (itens, `resposta` numérica com
`erros`, critérios `resposta`/`justificativa` com `erro`, soma dos pontos = valor). Nenhuma extensão de formato,
validador, `src/banco/` ou `banco/LEIA-ME.md` entra nesta onda; o que a correção precisa de `src/banco/` (métodos, não
formato) é da feature `prova-discursiva`, em paralelo.

## Objetivo
`banco/obmep-f2-1.json` passa a ter um simulado completo e válido da 2ª fase da OBMEP N1 (`"simulado": "obmep-f2"`, 6
questões de 20 pontos, 3 itens cada, dificuldade crescente), com cada resposta final, valor de erro e critério conferido
por teste; e `tests/comum/banco.rs` ganha os auxiliares que os próximos lotes discursivos (`banco-obm-1`, `banco-opm-1`)
reusam sem copiar.

## Fora do escopo
- Qualquer arquivo em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, `build.rs` e catálogo (o
  banco embutido lista a pasta sozinho). A correção e a autoavaliação são da `prova-discursiva`.
- Arquivos da onda 3, em execução: `banco/canguru-1.json`, `tests/banco_canguru_1/` (salvo o caso condicional do passo
  2), `src/prova/{mod.rs,sala.rs,visao.rs}`, `src/sala.rs`, `crates/olimpic-app/**`.
- Itens cuja resposta é desenho, lista ou frase com resposta conferida automaticamente: esses itens ficam **sem**
  `resposta` (só critérios de justificativa). Múltipla escolha dentro de item discursivo não é usada.
- Conteúdo acima do 6º ano (semelhança, Pitágoras, equação com letra, raiz), mesmo que "resolva mais rápido".
- Mudar `tests/comum/aulas.rs`, `tests/comum/mod.rs` ou `tests/comum/fixtures.rs` (só se importa deles).

## Lições dos críticos que valem para este lote
1. **Original de verdade:** contexto **e** disposição trocados (personagem, objeto, ordem das frases, o que cada item
   pergunta). Nomes proibidos (estão nas provas de 2021 a 2025 da 2ª fase): Janaína, Marco, Cláudia, Laura, Ana, Pedro,
   Roberta, Mariana, Aninha, Carlinhos, Alice, Beatriz, Joãozinho, Maria.
2. **Números da oficial (D2 da rodada 1 do f1-1):** nenhum dado numérico da questão oficial reaparece **no mesmo papel**
   (quantidade, medida, soma, posição). O plano já evitou, conferindo o texto dos PDFs (lista por questão abaixo). O
   executor reconfere cada questão no PDF (inclusive o que só está na figura) e escreve no corpo do commit uma linha por
   questão: `qN: conferida em OBMEP AAAA 2ª fase QK; coincidências: <nenhuma | número, papel, por que ficou>`.
3. **Cenário fisicamente possível (D1 e D11 do f1-1):** cada situação precisa existir no mundo (preços positivos,
   poltronas dentro da fileira, janelas que cabem). O teste prova por força bruta que **existe** um cenário que cumpre
   todos os dados e que a resposta não muda entre os cenários possíveis.
4. **Sem leitura alternativa (D4, D8, D16 do f1-1):** o enunciado diz em palavras tudo o que a figura mostra e define as
   palavras que podem ter dois sentidos (ver "Definições obrigatórias" de cada questão). A figura nunca é a única fonte
   de um dado.
5. **Nada acima do 6º ano (D14 do f1-1):** áreas por decomposição e metades, divisores, múltiplos, restos, contagem por
   listagem e produto; nenhuma conta com letra, raiz ou semelhança.
6. **Gabarito diferente dos dados**, salvo quando a resposta é um elemento de uma lista dada (q1 item c) ou o número de
   uma pergunta (q1 item b).
7. **Valor ligado a erro previsto sai da regra do erro**, calculada no teste; nunca número digitado.
8. **`reacao` genérica** (até `voz::MAX_CARACTERES_TRECHO` caracteres, sem número nem objeto da questão; D7 e D13 do
   f1-1); `descricao` cita o número concreto. Antes do commit, ler cada `reacao` contra cada item e critério que aponta
   o erro.
9. **`observacao`** começa com "Só a estrutura:" e descreve a estrutura que a questão **de fato** aproveita (D15 do f1-1):
   use o texto da coluna "Referência" abaixo.
10. **Uma palavra, um sentido** (D5, D6 do f1-1); números são masculinos; frases citadas entre aspas.
11. **Solução por item:** cada passo de `solucao` começa com "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item
    cita a resposta dele; passos curtos, para reler no caderno de erros. `ideia`: uma frase.
12. **Glifos:** só os das aulas (`→ × ÷ − = + < > ≤ ≥ ≠ ≈ ² ³ % √`; `confere_glifos` falha com outro): nada de
    expoente como `2⁶`, setas duplas ou símbolos de figura fora do ASCII; escreva "dividir por 2 seis vezes".
13. Toda mudança de número, texto, figura ou id em relação a este plano vai no corpo do commit (antigo, novo, motivo).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato, `banco::carregar`, `ListaValida`, `conferir_banco`, `listas_da_pasta`, `Estilo::ObmepF2.formato()` (6 questões, `Valores::Fixo(20)`, 180 min) | `crates/olimpic-core/src/banco/` | Ler e validar; o validador já confere soma dos critérios = 20, critério `resposta` ⇔ `resposta`, justificativa em todo item, erros usados |
| `lista_do_banco`, `texto_do_banco`, `questoes_por_id`, `confere_cobertura_do_banco`, `confere_topicos`, `confere_referencias`, `confere_ineditas`, `confere_glifos`, `confere_reacoes` | `crates/olimpic-core/tests/comum/banco.rs` | `main.rs` do lote, sem reescrever |
| `confere_gabarito`, `erros_do_json`, `erros_com_valor`, `ErroLigado`, `cita`, `confere_enunciado`, `Fr`, `inteiro`, `razao`, `so_um`, `permutacoes`, `combinacoes` | `crates/olimpic-core/tests/comum/aulas.rs` | Conferência de cada item numérico via `item_como_pergunta` (abaixo) |
| `confere_erros_ligados` e o corpo de `dificuldade_crescente` | hoje só em `tests/banco_obmep_f1_1/main.rs:49` e `:162` | **Extraídos** (2ª ocorrência) para `tests/comum/banco.rs`; o f1-1 passa a importá-los |
| `catalogo::{PASTA_BANCO, mapa_curricular}` | `src/catalogo.rs` | Achar o arquivo e todas as listas; amostra do tópico |
| PDFs da 2ª fase N1 (2021 a 2025) | ids do Drive em `fontes[]` de `curriculo/mapa-curricular.json` (`obmep-AAAA-f2`) | Conferir estrutura e números de cada referência (baixar fora do repositório) |

## Arquivos (lista fechada)
- `banco/obmep-f2-1.json` (novo)
- `crates/olimpic-core/tests/banco_obmep_f2_1/main.rs`, `parte1.rs` (q1–q3), `parte2.rs` (q4–q6) (novos)
- `crates/olimpic-core/tests/comum/banco.rs` (auxiliares discursivos + os dois extraídos)
- `crates/olimpic-core/tests/banco_obmep_f1_1/main.rs` (só troca as duas definições locais por `pub use` de `comum::banco`;
  nenhuma regra muda; `parte1.rs`–`parte4.rs` não mudam)
- Condicional (passo 2): `crates/olimpic-core/tests/banco_canguru_1/main.rs`

Nada em `src/`, `crates/olimpic-app/`, `tests/comum/{mod.rs,aulas.rs,fixtures.rs}`.

## Passos

1. **Auxiliares discursivos em `tests/comum/banco.rs`** — arquivo: `tests/comum/banco.rs` (doc do topo passa a citar
   as discursivas).
   - `pub fn confere_erros_ligados(p: &Pergunta, tabela: Vec<ErroLigado>)` — movida de `banco_obmep_f1_1/main.rs:49`
     sem mudar o corpo.
   - `pub fn confere_dificuldade_crescente(lista: &Lista)` — o corpo de `dificuldade_crescente` do f1-1 (número da
     questão de referência não decresce).
   - `pub fn itens(q: &Questao) -> &[Item]` (pânico em objetiva, como `como_pergunta` faz com discursiva).
   - `pub fn passos_do_item<'a>(q: &'a Questao, item: &str) -> Vec<&'a str>`: os passos de `solucao` que começam com
     `"({item}) "`.
   - `pub fn confere_solucao_por_item(lista: &Lista)`: em toda discursiva, todo passo começa com `"(x) "` de um item
     da questão, os rótulos aparecem na ordem dos itens e todo item tem ao menos um passo.
   - `pub fn item_como_pergunta(q: &Questao, item: &str) -> Pergunta`: `id` = `"<questão>/<item>"`, `enunciado` =
     enunciado da questão + `"\n"` + enunciado do item, `resposta` = a do item (pânico se o item não tem), `explicacao`
     = `passos_do_item(q, item).join(" ")`, `uso` `Verificacao`, demais `None`. É o que deixa usar `confere_gabarito`,
     `erros_do_json`, `cita` e `confere_enunciado` das aulas sem reescrevê-los.
   - `pub fn confere_item_numerico(q: &Questao, item: &str, esperado: Numero, erros: Vec<ErroLigado>, dados: &[&str])`:
     sobre `item_como_pergunta` — `confere_gabarito(&p, Some(esperado))` (aceita, sem tolerância, explicação cita),
     `confere_erros_ligados(&p, erros)` e `confere_enunciado(&p, dados)`.
   - `pub type CriterioEsperado = (&'static str, TipoCriterio, u32, Option<&'static str>)` e
     `pub fn confere_criterios(q: &Questao, item: &str, esperados: &[CriterioEsperado])`: os critérios do item são
     exatamente esses (id, tipo, pontos, erro), na ordem.
   - Teste: os testes do passo 4 usam cada função (sem o passo, não compilam); `cargo test -p olimpic-core --test
     banco_obmep_f1_1` → 29 passed (o f1-1 usa as duas extraídas).

2. **f1-1 usa os extraídos** — arquivo: `tests/banco_obmep_f1_1/main.rs`.
   - Apaga `fn confere_erros_ligados` e troca por `pub use comum::banco::confere_erros_ligados;` (as partes continuam
     com `use crate::confere_erros_ligados`); o teste `dificuldade_crescente` passa a chamar
     `confere_dificuldade_crescente(lista_do_banco(ID).lista())`.
   - **Condicional:** se, ao criar o worktree, `tests/banco_canguru_1/main.rs` já estiver no `main` com cópia própria de
     `confere_erros_ligados`, ela vira o mesmo `pub use` (uma troca, nenhuma regra muda). Se o lote do Canguru ainda não
     estiver no `main`, o arquivo não é tocado e o executor relata no commit; o orquestrador registra a cópia como
     ressalva ao mergear (o Canguru mergeia antes deste lote).
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f1_1` → 29 passed;
     `grep -rn "fn confere_erros_ligados" crates/olimpic-core/tests` → só `comum/banco.rs`.

3. **As 6 questões** — arquivo: `banco/obmep-f2-1.json`. Lista `id` `obmep-f2-1`, `titulo` "Simulado 1 — OBMEP Nível 1,
   2ª fase", `simulado` `obmep-f2`; questões `obmep-f2-1-q1` … `-q6`, `estilo` `obmep-f2`, `valor` 20, referência com
   `id` `ref`, `prova` `OBMEP`, `nivel` `Nível 1`, `fase` 2, `ano` e `questao` da tabela. Itens `a`, `b`, `c` (o
   enunciado do item **sem** o rótulo: a tela escreve "a)"). Critérios com id `<item>-<nome>` (tabela). Resposta
   numérica com `unidade` onde a tabela diz (`cm²`, `reais`), sem tolerância. A tabela "Questões" é a fonte.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, nome = id, tópicos e ids
     entre listas) e os do passo 4.

4. **Testes do lote** — arquivos: `tests/banco_obmep_f2_1/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs` (doc no topo: o que o lote prova; `#[path = "../comum/mod.rs"] mod comum;`; `mod parte1; mod parte2;`;
     `fn questao(n) -> Questao`), testes gerais:
     - `lista_e_simulado_oficial`: `simulado == Some(Estilo::ObmepF2)`, 6 questões, todas discursivas, `valor` 20, 3
       itens cada; `formato().valores.conferir_simulado` ok (nada digitado: 6 e 20 vêm do formato).
     - `cobre_as_6_questoes` (`confere_cobertura_do_banco` + ordem `q1`…`q6`).
     - `topicos_seguem_a_tabela` (`confere_topicos` com a tabela "Distribuição").
     - `referencias_da_amostra_e_ineditas` (`confere_referencias` + `confere_ineditas`).
     - `dificuldade_crescente` (`confere_dificuldade_crescente`).
     - `rubrica_do_lote`: em toda questão os itens valem 6, 7 e 7 pontos (a, b, c); todo critério `resposta` vale 2;
       17 itens com `resposta` numérica e 1 sem (q4 b).
     - `solucao_por_item` (`confere_solucao_por_item`).
     - `glifos_das_aulas` (`confere_glifos`), `reacoes_curtas` (`confere_reacoes`).
     - `banco_confere_com_o_mapa`: `conferir_banco` sobre **todas** as listas de `listas_da_pasta(PASTA_BANCO)` vazio
       (pega id repetido com `obmep-f1-1` e, se já mergeado, `canguru-1`).
   - `parteN.rs`: um `#[test]` por questão (`q1_numero_escondido`, `q2_varal_de_bandeirinhas`, `q3_quadrados_dos_meios`,
     `q4_combos_da_lanchonete`, `q5_poltronas_do_teatro`, `q6_fachada_variada`). Cada teste guarda os **dados**
     (constantes), **monta o cenário** e prova por força bruta que ele existe e que cada resposta é a única (coluna
     "Teste"), refaz cada resposta por um segundo caminho, calcula cada valor de erro pela regra do erro e chama
     `confere_item_numerico` e `confere_criterios` para os três itens.
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f2_1` → 16 passed (10 gerais + 6).

## Distribuição de tópicos (conferida por `topicos_seguem_a_tabela`)
Base: as 30 questões da 2ª fase da OBMEP N1 na amostra do mapa (2021 a 2025), × 0,2 (6 de 30), maior resto. Os três
tópicos de resto 0,6 cabem exatamente nas 3 vagas restantes.

| Tópico | Amostra F2 | × 0,2 | Questões | Posição |
|---|---|---|---|---|
| `contagem-por-listagem` | 5 | 1,0 | 1 | 6 |
| `logica-e-deducao` | 4 | 0,8 | 1 | 1 |
| `multiplos-e-divisores` | 4 | 0,8 | 1 | 5 |
| `equacoes-e-balancas` | 3 | 0,6 | 1 | 4 |
| `divisao-e-restos` | 3 | 0,6 | 1 | 2 |
| `areas-por-decomposicao` | 3 | 0,6 | 1 | 3 |
| **Total** | | | **6** | |

## Questões
Referências: todas OBMEP N1, **2ª fase**, da amostra do tópico e **nenhuma** já usada em `aulas/*.json` (conferido em
2026-12-08: as usadas são 2022 Q3, Q4; 2023 Q1, Q4, Q5; 2024 Q2, Q4; 2025 Q2). Números das referências 1, 2, 3, 4, 6, 6
(não decrescem). Pontos: (a) 6, (b) 7, (c) 7; critério `resposta` = 2 em todo item com resposta.

Notação: `resp` = resposta final (numérica); `erros` = valores errados previstos (`resposta.numerica.erros`) com o id e
a regra; critérios `id pontos [erro]`. Os textos de enunciado, solução, ideia, `descricao`/`origem`/`reacao` dos erros
o executor escreve, seguindo as lições.

### q1 — `logica-e-deducao` — ref. OBMEP 2024, 2ª fase, Q1
- **Referência (observacao):** "Só a estrutura: quem responde sim ou não a uma série de perguntas sobre o que escolheu
  mente em todas ou diz a verdade em todas; uma pergunta cuja resposta verdadeira é a mesma para todas as escolhas
  revela se houve mentira, e com ela se descobre a escolha."
- **Dados:** Lia escolhe um número do quadro **6, 8, 9, 12, 14, 15, 20, 30** (figura: o quadro). Téo faz **cinco**
  perguntas, nesta ordem, e Lia responde SIM ou NÃO; ela mente em **todas** as respostas ou diz a verdade em **todas**.
  P1 "O número é par?"; P2 "O número é maior que 10?"; P3 "O número tem três algarismos?"; P4 "O número é múltiplo de
  3?"; P5 "O número é múltiplo de 4?".
- **(a)** Lia escolheu o 20 e decidiu mentir em todas. Quantas vezes ela respondeu SIM? — `resp` 2;
  `erros` 3 `e-diz-a-verdade` (conta os SIM das respostas verdadeiras). Critérios: `a-resposta 2`,
  `a-respostas 4 [e-diz-a-verdade]` (escreve as cinco respostas NÃO, NÃO, SIM, SIM, NÃO).
- **(b)** Com qual das perguntas Téo descobre se Lia mentiu? Responda com o número da pergunta. — `resp` 3;
  `erros` 5 `e-pergunta-rara` (escolhe a pergunta com menos SIM verdadeiros: só 8, 12 e 20 são múltiplos de 4).
  Critérios: `b-resposta 2`, `b-sempre-nao 3` (nenhum número do quadro tem três algarismos: quem diz a verdade responde
  NÃO; quem mente, SIM), `b-outras-nao 2 [e-pergunta-rara]` (para cada outra pergunta, SIM e NÃO podem vir de quem diz
  a verdade).
- **(c)** Lia respondeu SIM, NÃO, SIM, NÃO, SIM. Em que número ela pensou? — `resp` 15; `erros` 8
  `e-acredita-nas-respostas` (lê as respostas P1, P2, P4, P5 como verdadeiras: par, até 10, não múltiplo de 3,
  múltiplo de 4). Critérios: `c-resposta 2`, `c-mentiu 2 [e-acredita-nas-respostas]` (a P3 mostra que ela mentiu),
  `c-inverte 3` (inverte as respostas: ímpar, maior que 10, múltiplo de 3, não múltiplo de 4 → só 15).
- **Definições obrigatórias:** "mentir" = responder o contrário da verdade em cada pergunta; "três algarismos" (o 30
  tem dois).
- **Teste:** força bruta nos 8 números × {mente, verdade}: os 16 padrões de resposta são todos diferentes (cada padrão
  diz número e atitude); (a) conta os SIM do padrão (20, mente); (b) a única pergunta cuja resposta verdadeira é a mesma
  nos 8 números é a 3ª; (c) o padrão dado vem só de (15, mente). Erros: SIM de (20, verdade); a pergunta de menor
  número de SIM verdadeiros entre as outras quatro; o único número cujas respostas verdadeiras a P1, P2, P4 e P5 batem
  com as dadas.
- **Números da oficial evitados:** a oficial tem 8 planetas e 4 perguntas; aqui são 5 perguntas, números em vez de
  nomes, e o padrão de (c) não é o da oficial nem o inverso dele. O "8" do tamanho do quadro coincide com o número de
  planetas (mesmo papel): o executor troca para 9 números se o crítico cobrar, com o teste refazendo a unicidade.

### q2 — `divisao-e-restos` — ref. OBMEP 2021, 2ª fase, Q2
- **Referência:** "Só a estrutura: uma fila em que todo bloco de posições seguidas de tamanho fixo tem a mesma
  quantidade de cada tipo; a fila se repete com período igual ao tamanho do bloco e as perguntas são sobre contagem e
  posições distantes."
- **Dados:** varal com **92** bandeirinhas, numeradas da esquerda para a direita a partir da 1ª, cada uma azul ou
  amarela; em quaisquer **8** bandeirinhas seguidas há exatamente **4** amarelas; as **quatro primeiras** são azuis.
- **(a)** Quantas bandeirinhas azuis há no varal? — `resp` 48; `erros` 46 `e-metade` (92 ÷ 2), 44 `e-so-os-grupos`
  (11 grupos de 8 × 4, sem as 4 primeiras). Critérios: `a-resposta 2`, `a-grupos 4 [e-so-os-grupos]` (as 4 primeiras
  azuis e as outras 88 em 11 grupos de 8 seguidas, cada um com 4 amarelas: 44 amarelas, 48 azuis).
- **(b)** Qual é o número da última bandeirinha amarela? — `resp` 88; `erros` 92 `e-ultima-e-amarela`, 85
  `e-primeira-do-bloco` (a primeira do último bloco de amarelas). Critérios: `b-resposta 2`,
  `b-periodo 3 [e-sem-periodo]` (as bandeirinhas n e n + 8 têm a mesma cor: os grupos que começam em n e em n + 1
  dividem 7 bandeirinhas), `b-fim 2 [e-ultima-e-amarela]` (89 a 92 repetem 1 a 4, azuis; 85 a 88 repetem 5 a 8).
- **(c)** Quantas bandeirinhas amarelas há da 30ª à 50ª, contando as duas? — `resp` 11; `erros` 10
  `e-metade-do-trecho` (21 bandeirinhas, metade arredondada para baixo). Critérios: `c-resposta 2`,
  `c-cores 3 [e-sem-periodo]` (amarelas são as que deixam resto 5, 6, 7 ou 0 na divisão por 8),
  `c-contagem 2 [e-metade-do-trecho]` (lista 30, 31, 32, 37 a 40, 45 a 48).
- **Teste:** força bruta nas cores das 8 primeiras com as 4 primeiras azuis e 4 amarelas na janela 1–8 (uma só); a
  regra da janela em todas as 85 janelas força o resto do varal (constrói posição a posição e prova que não há escolha);
  conta (a) e (c) e acha (b) no varal construído; 2º caminho por restos da divisão por 8. Erros pelas regras.
- **Números da oficial evitados:** 100, 5, 3, 2, posições 1, 3, 13–17, 98–100 (nenhum aparece; "quatro primeiras" e
  janela de 8 são novos).

### q3 — `areas-por-decomposicao` — ref. OBMEP 2024, 2ª fase, Q3
- **Referência:** "Só a estrutura: figura de quadrados e triângulos com lados paralelos aos lados ou às diagonais de um
  quadrado de medida dada; a área de cada região sai de decompor a figura em triângulos iguais."
- **Dados:** quadrado ABCD de lado **12 cm**. Nina liga os pontos médios dos lados de ABCD e obtém um quadrado
  inclinado; liga os pontos médios dos lados do inclinado e obtém o quadrado do meio (lados paralelos aos de ABCD).
  Os 4 triângulos entre ABCD e o inclinado são cinza; os 4 entre o inclinado e o do meio, brancos; o do meio, preto.
  Figura (13 linhas × 25 colunas, `+ - | / \ *`): o executor desenha os três quadrados; o enunciado diz tudo isso em
  palavras.
- **(a)** Qual é a área do quadrado inclinado? — `resp` 72, `unidade` `cm²`; `erros` 36 `e-lado-pela-metade` (acha que
  o lado do inclinado mede 6 cm), 144 `e-diagonais-sem-metade` (12 × 12, as diagonais do inclinado, sem dividir por 2).
  Critérios: `a-resposta 2`, `a-metade 4 [e-lado-pela-metade]` (os segmentos que ligam pontos médios opostos dividem
  ABCD em 4 quadrados de 6 cm, e o lado do inclinado corta cada um ao meio).
- **(b)** Qual é a área da região branca? — `resp` 36, `cm²`; `erros` 108 `e-subtrai-do-grande` (144 − 36), 72
  `e-troca-as-regioes` (a área cinza). Critérios: `b-resposta 2`, `b-meio 3` (o do meio é metade do inclinado: 36),
  `b-diferenca 2 [e-subtrai-do-grande]` (72 − 36).
- **(c)** Nina continua: em cada novo quadrado liga os pontos médios dos lados e obtém o seguinte. Contando ABCD como o
  1º, qual é a área do 6º quadrado? — `resp` 9/2 (o aluno escreve 4,5), `cm²`; `erros` 9/4 `e-um-passo-a-mais`
  (144 dividido por 2 seis vezes), 9 `e-um-passo-a-menos` (quatro vezes). Critérios: `c-resposta 2`, `c-metade 3` (cada novo quadrado tem
  metade da área do anterior), `c-conta 2 [e-um-passo-a-mais]` (144 → 72 → 36 → 18 → 9 → 4,5: cinco metades).
- **Definições obrigatórias:** "ponto médio" (o ponto do lado que o divide em duas partes iguais); "o 1º é ABCD".
- **Teste:** coordenadas exatas (`Fr`) dos vértices, construção dos pontos médios seis vezes e área por decomposição em
  triângulos retângulos da malha (soma de metades de retângulos); 2º caminho: halving (cada área é metade da anterior).
  Áreas das regiões = diferenças. Erros pelas regras. Confere que a figura tem 13 linhas e nenhuma passa de 40 colunas.
- **Números da oficial evitados:** a oficial dá só "2 cm"; nenhuma área da oficial é dado aqui.

### q4 — `equacoes-e-balancas` — ref. OBMEP 2025, 2ª fase, Q4
- **Referência:** "Só a estrutura: uma tabela em que cada casa é a soma do valor da sua linha com o da sua coluna;
  reconstruir casas pela diferença constante entre linhas e somar a tabela inteira contando quantas vezes cada valor
  entra."
- **Dados:** lanchonete com **2** sanduíches (queijo, frango) e **6** sucos (uva, laranja, caju, manga, limão, goiaba);
  um combo é um sanduíche e um suco, e o preço do combo é a soma dos dois preços (sem desconto). Queijo com uva custa
  **22** reais, queijo com laranja **25**, frango com uva **26**.
- **(a)** Quanto custa o combo frango com laranja? — `resp` 29, `unidade` `reais`; `erros` 23
  `e-diferenca-ao-contrario` (26 − 3). Critérios: `a-resposta 2`, `a-diferenca 4 [e-diferenca-ao-contrario]` (trocar
  uva por laranja aumenta 3 reais com qualquer sanduíche).
- **(b)** Explique por que, para dois sanduíches e dois sucos quaisquer, a soma dos preços de "sanduíche 1 com suco 1" e
  "sanduíche 2 com suco 2" é igual à soma de "sanduíche 1 com suco 2" e "sanduíche 2 com suco 1". — **sem** `resposta`.
  Critérios: `b-mesmas-parcelas 4` (as duas somas têm as mesmas quatro parcelas, os preços dos dois sanduíches e dos
  dois sucos), `b-geral 3 [e-so-um-exemplo]` (vale para quaisquer preços, não só para um exemplo).
- **(c)** Somando os preços de todos os 12 combos diferentes, dá **280** reais; os dois sanduíches juntos custam **32**
  reais. Quanto custam juntos os seis sucos? — `resp` 44, `reais`; `erros` 124 `e-cada-sanduiche-uma-vez`
  ((280 − 32) ÷ 2), 88 `e-esquece-de-dividir` (280 − 6 × 32). Critérios: `c-resposta 2`,
  `c-repeticoes 3 [e-cada-sanduiche-uma-vez]` (cada sanduíche aparece em 6 combos e cada suco em 2),
  `c-conta 2 [e-esquece-de-dividir]` (280 − 192 = 88, e 88 ÷ 2 = 44).
- **Teste:** força bruta nos preços inteiros de 1 a 40 dos 2 sanduíches e dos 6 sucos que cumprem todos os dados de (a)
  e (c) (cortando cedo): existe ao menos um (ex.: queijo 14, frango 18, uva 8, laranja 11) e, em todos, frango com
  laranja = 29 e a soma dos sucos = 44; (b) é a identidade conferida em todos os cenários achados. Erros pelas regras.
- **Números da oficial evitados:** a oficial usa 3 × 3 e os números 3, 4, 5, 7 a 12, 14, 15, 17 a 21, 23, 27 e 150;
  aqui a tabela é 2 × 6 e os dados são 22, 25, 26, 280 e 32. O "12" de "12 combos" é a contagem (2 × 6), e não uma
  casa da tabela: se o crítico cobrar, o enunciado troca "12 combos diferentes" por "todos os combos diferentes".

### q5 — `multiplos-e-divisores` — ref. OBMEP 2025, 2ª fase, Q6
- **Referência:** "Só a estrutura: números escritos em ordem, linha por linha, numa grade; casas em posições relativas
  fixas diferem por quantias fixas, e um divisor comum de três delas tem de dividir essas diferenças."
- **Dados:** teatro com **6** fileiras, de A (a da frente) a F, cada uma com **13** poltronas; numeração de 1 a 78,
  fileira por fileira, começando pela A, e em cada fileira da esquerda para a direita (A: 1 a 13; B: 14 a 26; …).
- **(a)** Rui está na poltrona 24. Ana está duas fileiras atrás de Rui e quatro poltronas à esquerda dele. Qual é o
  número da poltrona de Ana? — `resp` 46; `erros` 54 `e-esquerda-vira-direita` (24 + 26 + 4), 33 `e-uma-fileira-so`
  (24 + 13 − 4). Critérios: `a-resposta 2`, `a-fileira 4 [e-uma-fileira-so]` (uma fileira atrás soma 13).
- **(b)** As poltronas y, z e w: z está uma fileira atrás de y e sete poltronas à direita; w está duas fileiras atrás de
  y e uma poltrona à esquerda. Os números y, z e w são divisíveis por um mesmo número d maior que 1. Qual é d? —
  `resp` 5; `erros` 2 `e-so-a-primeira-diferenca` (menor divisor maior que 1 de 20), 13 `e-esquece-as-colunas` (usa só
  as fileiras: 13 e 26). Critérios: `b-resposta 2`, `b-diferencas 3 [e-esquece-as-colunas]` (z = y + 20 e w = y + 25),
  `b-divisor 2 [e-so-a-primeira-diferenca]` (d divide 20 e 25, então d = 5).
- **(c)** No item anterior, qual é o maior valor possível de y? — `resp` 45; `erros` 50 `e-ignora-as-bordas` (maior
  múltiplo de 5 das fileiras A a D, sem olhar as colunas), 70 `e-esquece-as-fileiras` (deixa y na fileira E).
  Critérios: `c-resposta 2`, `c-colunas 3 [e-ignora-as-bordas]` (y fica entre a 2ª e a 6ª poltrona da sua fileira),
  `c-fileiras 2 [e-esquece-as-fileiras]` (y fica nas fileiras A a D; os valores são 5, 15, 30 e 45).
- **Definições obrigatórias:** "atrás" = fileira de letra seguinte; "à esquerda" = número menor na mesma fileira.
- **Teste:** grade 6 × 13 construída; (a) por coordenadas; (b) força bruta em todo y com z e w dentro do teatro: o
  conjunto dos d > 1 que dividem os três, unido sobre todos os y, é {5}; (c) maior y desse conjunto com d = 5 é 45
  (lista {5, 15, 30, 45}); 2º caminho pelo mdc(20, 25). Erros pelas regras.
- **Números da oficial evitados:** 3, 20, 60, 21, 40, 41, 17 não aparecem como dado nem resposta. O "1" de "uma
  fileira"/"uma poltrona" e da numeração é estrutura (registrar no commit).

### q6 — `contagem-por-listagem` — ref. OBMEP 2024, 2ª fase, Q6
- **Referência:** "Só a estrutura: tabela quadrada de casas marcadas ou não, com a regra de que as quantidades por
  linha são todas diferentes e as por coluna também; contar as tabelas que cumprem a regra, com e sem uma linha fixada."
- **Dados:** prédio de **3** andares com **3** janelas por andar, uma em cima da outra (3 colunas); cada janela acesa ou
  apagada. A fachada é "variada" quando os três andares têm quantidades diferentes de janelas acesas **e** as três
  colunas também. Figura: um exemplo de fachada variada (`#` acesa, `.` apagada: `##.`, `#..`, `###`) e um de fachada
  que não é (dois andares com 2 acesas).
- **(a)** Qual é o maior número de janelas acesas numa fachada variada? — `resp` 6; `erros` 9 `e-esquece-a-regra`.
  Critérios: `a-resposta 2`, `a-limite 2 [e-esquece-a-regra]` (andares diferentes, de 0 a 3: no máximo 3 + 2 + 1),
  `a-exemplo 2` (mostra uma variada com 6).
- **(b)** Quantas fachadas variadas têm o andar de cima com as três janelas acesas? — `resp` 12; `erros` 6
  `e-fixa-os-andares` (só uma ordem para os dois andares de baixo), 30 `e-esquece-as-colunas` (só a regra dos andares).
  Critérios: `b-resposta 2`, `b-andares 3 [e-esquece-as-colunas]` (cada coluna tem ao menos 1 acesa, logo as colunas
  têm 1, 2 e 3, e os andares de baixo têm 1 e 2), `b-conta 2 [e-fixa-os-andares]` (2 ordens dos andares × 6 das
  colunas).
- **(c)** Quantas fachadas variadas existem ao todo? — `resp` 72; `erros` 36 `e-esquece-o-andar-apagado`. Critérios:
  `c-resposta 2`, `c-totais 3 [e-esquece-o-andar-apagado]` (só há variadas com andares 1, 2, 3 ou 0, 1, 2 acesas),
  `c-conta 2` (36 de cada tipo: trocar acesa por apagada leva um tipo no outro).
- **Teste:** força bruta nas 2⁹ = 512 fachadas: (a) máximo de acesas entre as variadas; (b) as variadas com o andar de
  cima cheio; (c) todas; 2º caminho: 6 × 6 por tipo e trocar acesa por apagada é uma bijeção entre os tipos.
  Erros: (b) contagem com os andares de baixo numa ordem só; contagem só com a regra dos andares; (c) só o tipo 1, 2, 3.
  Confere que a figura de exemplo é variada e a outra não (lida do JSON).
- **Números da oficial evitados:** a oficial é 4 × 4 com 0 e 1 e somas 1 a 4; aqui 3 × 3 sem exigir os valores das
  somas (o tipo 0, 1, 2 é novo). O "3" do tamanho coincide com uma soma da oficial em outro papel (registrar).

## Paralelismo
Roda em paralelo com `prova-discursiva` (onda 4), cada um no seu worktree. Arquivos disjuntos: este lote só toca a
seção "Arquivos"; `prova-discursiva` toca `src/{discursiva/*,lib.rs,avaliacao.rs,teste_aux.rs}`, `src/aula/tipos.rs`,
`src/banco/tipos.rs`, `src/prova/{nota.rs,resultado.rs}` e `tests/prova_discursiva.rs` (nunca `tests/comum/` nem
`banco/`). Os dois evitam os arquivos da onda 3 (em execução). Começa quando houver vaga de agente pesado (máximo 2,
`CLAUDE.md`).

## Ordem de merge
feat/banco-obmep-f2-1 → feat/prova-discursiva

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f2_1` → 16 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f1_1` → 29 passed (mesmo número de antes).
- [ ] `cargo test -p olimpic-core --test banco` → passa (`banco_do_repositorio_e_valido` com a lista nova).
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f2-1.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']))"`
      → `obmep-f2 6 18 17 120`.
- [ ] `grep -rn "fn confere_erros_ligados\|fn confere_dificuldade_crescente" crates/olimpic-core/tests` → só
      `tests/comum/banco.rs` (2 linhas).
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `crates/olimpic-core/src/`,
      `crates/olimpic-app/`, `banco/LEIA-ME.md`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 6 questões (lição 2).
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4; depois do merge da onda 3, o teste de glifos do
      banco do app também cobre este arquivo).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF, confirma estrutura, ausência de cópia,
      cenário possível, leitura única e nível de 6º ano.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Número da oficial no mesmo papel (como "7 meninas" no f1-1) | média | Lista por questão acima; conferência no PDF registrada no commit; trocas previstas (q1 "8 números", q4 "12 combos") |
| Cenário impossível ou enunciado com duas leituras | média | "Definições obrigatórias" por questão; força bruta prova existência e unicidade de cada resposta |
| Critério de justificativa vago demais para a autoavaliação | média | `descricao` diz o fato que a solução tem de conter (número ou frase concreta), como na coluna de critérios; o crítico lê cada um contra a solução |
| Solução comentada não separável por item | baixa | `confere_solucao_por_item` e `item_como_pergunta` (a explicação do item é só o trecho dele e precisa citar a resposta) |
| `banco_canguru_1/main.rs` com cópia de `confere_erros_ligados` | média | Passo 2 condicional; senão, ressalva registrada pelo orquestrador |
| Conflito com `prova-discursiva` ou com a onda 3 | baixa | Listas de arquivos disjuntas; merge deste lote primeiro |

## Ressalvas pendentes afetadas
Nenhuma. (A extração do passo 1 evita a 2ª cópia de `confere_erros_ligados` e da regra de dificuldade crescente; o
crítico cobraria em `engines`.)
