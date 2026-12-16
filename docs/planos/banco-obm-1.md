# Plano: banco-obm-1

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 5 de `docs/planos/banco-e-simulados.md`): simulado 1 da
OBM Nível 1, fase única — 5 problemas discursivos originais de 50 pontos, com itens (a), (b), (c), critérios de correção,
resposta final conferível, erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo (com uma parte pequena de código de teste: extração condicional de auxiliares discursivos
para `tests/comum/banco.rs`)   **Data:** 2026-12-08

Procedimento comum: seção "O que toda questão do banco precisa ter" de `docs/planos/banco-e-simulados.md` (inclusive o
item **Discursivas**), as "Lições dos críticos" de `docs/planos/aulas-lotes.md`, o que os críticos cobraram em
`out/critic/banco-obmep-f1-1-{1,2,3}.json` e `out/critic/banco-canguru-1-{1,2}.json` (repetido abaixo) e o plano do 1º
lote discursivo, `docs/planos/banco-obmep-f2-1.md`. Formato: doc de `crates/olimpic-core/src/banco/mod.rs` — o formato já
cobre tudo o que este lote usa. **Depende da onda 4 no `main`** (`banco-obmep-f2-1`, com os auxiliares discursivos de
`tests/comum/banco.rs`, e `prova-discursiva`): o worktree só é criado depois desses dois merges. Antes de começar, o
executor lê `tests/comum/banco.rs` e `tests/banco_obmep_f2_1/main.rs` do `main`; se um nome diferir deste plano, usa o
real e registra no commit.

## Objetivo
`banco/obm-1.json` passa a ter um simulado completo e válido da OBM Nível 1 (`"simulado": "obm"`, 5 questões de 50
pontos, 3 itens cada, dificuldade crescente), com cada resposta final, valor de erro e critério conferido por teste; o
banco embutido passa a ter o 1º simulado da OBM, que a tela da prova discursiva (`prova-discursiva-tela`, em paralelo)
abre com 4h30 de relógio.

## Fora do escopo
- Qualquer arquivo em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, `build.rs` e catálogo (o
  banco embutido lista a pasta sozinho).
- `tests/comum/{mod.rs,aulas.rs,fixtures.rs}` (só se importa deles). `tests/comum/banco.rs` só no passo 1, e só com as
  extrações listadas lá.
- Item com resposta de múltipla escolha dentro da discursiva (a tela da onda 5 não o desenha; ver o plano dela). Item
  que só pede prova ou exemplo fica **sem** `resposta` (só critérios de justificativa).
- Conteúdo acima do 6º ano: Pitágoras, semelhança, raiz, conta com letra (a OBM às vezes dá Pitágoras no enunciado; este
  simulado não usa). Soluções em palavras e números; nada de "x" ou "k" como incógnita.

## Lições dos críticos que valem para este lote
1. **Original de verdade:** contexto **e** disposição trocados (personagem, objeto, ordem das frases, o que cada item
   pergunta). Nomes proibidos: os das provas da OBM N1 de 2022 a 2026 (Janaína, Pedro, Ana, Beto, Arnaldo, Bernaldo) e
   os da lista de `docs/planos/banco-obmep-f2-1.md` (Janaína, Marco, Cláudia, Laura, Ana, Pedro, Roberta, Mariana,
   Aninha, Carlinhos, Alice, Beatriz, Joãozinho, Maria).
2. **Originalidade conferida no PDF e registrada no commit** (D2 do f1-1, D4 do canguru): nenhum dado numérico da
   questão oficial reaparece **no mesmo papel**. O plano já evitou, lendo o texto dos PDFs (lista por questão abaixo). O
   executor baixa cada PDF (`curl -sSL -o <pasta temporária>/obmAAAA.pdf "<onde da fonte obm-AAAA em
   curriculo/mapa-curricular.json>"`, `pdftotext -layout`; nenhum PDF entra no repositório), reconfere cada questão
   (inclusive o que só está na figura) e escreve no corpo do commit uma linha por questão:
   `qN: conferida em OBM AAAA QK; coincidências: <nenhuma | número, papel, por que ficou>`.
3. **Cenário fisicamente possível** (D1 e D11 do f1-1): o teste prova por força bruta que **existe** um cenário que
   cumpre todos os dados e que a resposta não muda entre os cenários possíveis.
4. **Força bruta que não perde casos** (D1 do canguru: `colocacoes` só tentava deslocamentos a partir da origem e perdia
   encaixes): todo teste percorre o espaço **inteiro** (todo subconjunto, toda ordem, todo resultado de partida, todo
   número) e afirma o tamanho do espaço percorrido (`assert_eq!(casos, 56)`, `3usize.pow(10)`, `5040`, `900`); um laço
   que corta cedo tem de provar no comentário que o corte não perde solução.
5. **Sem leitura alternativa** (D4, D8, D16 do f1-1; D5, D6 do canguru): o enunciado diz em palavras tudo o que a
   figura mostra e define as palavras de dois sentidos ("Definições obrigatórias" de cada questão).
6. **Gabarito diferente dos dados** do enunciado (conferido abaixo, questão a questão).
7. **Valor ligado a erro previsto sai da regra do erro**, calculada no teste; nunca número digitado.
8. **`reacao` genérica** (até `voz::MAX_CARACTERES_TRECHO` caracteres, sem número nem objeto da questão); `descricao`
   cita o número concreto. Antes do commit, ler cada `reacao` contra cada valor e critério que aponta o erro.
9. **`observacao`** começa com "Só a estrutura:" e descreve a estrutura que a questão **de fato** aproveita: use o texto
   da linha "Referência" de cada questão.
10. **Uma palavra, um sentido**; números são masculinos; frases citadas entre aspas; nada de expoente (`2⁶`): escreva
    "2 × 2 × 2 × 2 × 2 × 2".
11. **Solução por item:** cada passo de `solucao` começa com "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item
    com resposta cita a resposta dele; passos curtos, para reler no caderno de erros. `ideia`: uma frase.
12. **Nenhuma sobra de texto ao reescrever** (D11 e D12 do canguru: "círculos ligados" e "cartões" ficaram em reações,
    cabeçalhos e nomes de teste depois da troca de contexto). Toda mudança de número, nome, objeto ou id em relação a
    este plano (ou pedida pelo crítico) vai no corpo do commit (antigo, novo, motivo) **e** o termo antigo é procurado:
    `grep -rni "<termo antigo>" banco/obm-1.json crates/olimpic-core/tests/banco_obm_1/` → nada (enunciado, erros,
    reações, solução, ideia, nomes de teste, mensagens de `assert`, comentários).
13. **Auxiliar não se copia** (D3 do canguru): o que existe em `tests/comum/{aulas,banco}.rs` se importa; o que o lote
    repetiria do `tests/banco_obmep_f2_1/main.rs` é extraído no passo 1; o que é só deste lote e aparece em duas partes
    fica no `main.rs` do lote.
14. Glifos: só os já usados nas aulas (`confere_glifos`); ângulo com a unidade "graus" por extenso.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato, `banco::carregar`, `ListaValida`, `conferir_banco`, `listas_da_pasta`, `Estilo::Obm.formato()` (5 questões, `Valores::Fixo(50)`, 270 min, `RegraDaNota::Soma`) | `crates/olimpic-core/src/banco/` | Ler e validar; o validador já confere soma dos critérios = 50, critério `resposta` ⇔ `resposta`, justificativa em todo item, erros usados |
| `lista_do_banco`, `texto_do_banco`, `questoes_por_id`, `id_da_questao` (`obm-1-q01`), `confere_cobertura_do_banco`, `confere_topicos`, `confere_referencias`, `confere_ineditas`, `confere_glifos`, `confere_reacoes` | `crates/olimpic-core/tests/comum/banco.rs` | `main.rs` do lote, sem reescrever |
| Auxiliares discursivos da onda 4: `itens`, `passos_do_item`, `confere_solucao_por_item`, `item_como_pergunta`, `confere_item_numerico`, `CriterioEsperado`, `confere_criterios`, `confere_dificuldade_crescente`, `confere_erros_ligados` | `tests/comum/banco.rs` (criados por `banco-obmep-f2-1`) | Cada item numérico (`confere_item_numerico`), cada lista de critérios (`confere_criterios`), solução por item, ordem das referências |
| `Fr`, `inteiro`, `razao`, `so_um`, `permutacoes`, `combinacoes`, `ErroLigado`, `cita`, `confere_enunciado` | `tests/comum/aulas.rs` | Contas exatas (q2 em `Fr`), contagens (q1, q4), conferência do enunciado |
| `catalogo::{PASTA_BANCO, mapa_curricular, banco}` | `src/catalogo.rs` | Achar o arquivo e todas as listas; o banco embutido (teste `todo_simulado_discursivo_embutido_abre` da onda 4) |
| PDFs da OBM N1 2022 a 2026 | `onde` das fontes `obm-AAAA` de `curriculo/mapa-curricular.json` | Conferir estrutura e números de cada referência (fora do repositório) |

## Arquivos (lista fechada)
- `banco/obm-1.json` (novo)
- `crates/olimpic-core/tests/banco_obm_1/main.rs`, `parte1.rs` (q1–q3), `parte2.rs` (q4–q5) (novos)
- Condicional (passo 1): `crates/olimpic-core/tests/comum/banco.rs` e `crates/olimpic-core/tests/banco_obmep_f2_1/main.rs`
  (só troca de corpo local por chamada à função extraída; nenhuma regra muda)

Nada em `src/`, `crates/olimpic-app/`, `tests/comum/{mod.rs,aulas.rs,fixtures.rs}`, `banco/LEIA-ME.md`.

## Passos

1. **Extrair o que o 2º lote discursivo repetiria** — arquivos (condicionais): `tests/comum/banco.rs`,
   `tests/banco_obmep_f2_1/main.rs`. A onda 5 permite: a feature paralela (`prova-discursiva-tela`) não toca
   `crates/olimpic-core/tests/`.
   - Ler `tests/banco_obmep_f2_1/main.rs` no `main`. Para cada caso abaixo que lá exista como função local ou como corpo
     de teste que este lote repetiria, extrair para `tests/comum/banco.rs` (com doc) e trocar o f2-1 para chamá-la:
     1. leitura de uma questão discursiva pelo id → `pub fn questao_do_banco(lista: &str, id: &str) -> Questao` (a
        `questao(lista, n)` existente passa a usá-la: `let q = questao_do_banco(lista, &id_da_questao(lista, n));`);
     2. conferência do simulado discursivo oficial (estilo, nº de questões e valor tirados de `formato()`, todas
        discursivas, `valores.conferir_simulado` ok, nº de itens por questão) →
        `pub fn confere_simulado_discursivo(lista: &Lista, estilo: Estilo, itens_por_questao: usize)`;
     3. rubrica por item → `pub fn confere_rubrica(lista: &Lista, pontos_dos_itens: &[u32], pontos_da_resposta: &[u32])`
        (em toda questão o item *i* soma `pontos_dos_itens[i]`; o critério `resposta` do item *i*, se houver, vale
        `pontos_da_resposta[i]`). A contagem de itens com e sem resposta fica no teste de cada lote (é dado do lote).
   - Se o f2-1 não tiver um deles (ex.: já usa outro auxiliar de `comum`), aquele caso não é extraído e o lote usa o
     que existe; o executor relata no commit quais foram extraídos.
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f2_1` → 16 passed (o mesmo número de antes; o f2-1 passa
     a usar as extraídas). `grep -rn "fn confere_simulado_discursivo\|fn confere_rubrica\|fn questao_do_banco"
     crates/olimpic-core/tests` → só `tests/comum/banco.rs`. Sem o passo, o lote do passo 3 teria a 2ª cópia (o
     crítico cobra em `engines`, como o D3 do canguru).

2. **As 5 questões** — arquivo: `banco/obm-1.json`. Lista `id` `obm-1`, `titulo` "Simulado 1 — OBM Nível 1", `simulado`
   `obm`; questões `obm-1-q01` … `obm-1-q05` (formato de `id_da_questao`), `estilo` `obm`, `valor` 50, referência com
   `id` `ref`, `prova` `OBM`, `nivel` `Nível 1`, **sem** `fase`, `ano` e `questao` da tabela. Itens `a`, `b`, `c` (o
   enunciado do item **sem** o rótulo: a tela escreve "a)"). Critérios com id `<item>-<nome>` (tabelas abaixo). Resposta
   numérica com `unidade` onde a questão diz (`graus`, `cm`), sem tolerância. A seção "Questões" é a fonte.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, nome = id, ids entre
     listas) e os do passo 3.

3. **Testes do lote** — arquivos: `tests/banco_obm_1/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs` (doc no topo: o que o lote prova; `#[path = "../comum/mod.rs"] mod comum;`; `mod parte1; mod parte2;`;
     `const ID: &str = "obm-1";`), testes gerais:
     - `lista_e_simulado_oficial`: `confere_simulado_discursivo(lista, Estilo::Obm, 3)` (ou o equivalente que existir);
       nada digitado: 5 e 50 vêm do formato.
     - `cobre_as_5_questoes` (`confere_cobertura_do_banco` + ordem `q01`…`q05`).
     - `topicos_seguem_a_tabela` (`confere_topicos` com a tabela "Distribuição").
     - `referencias_da_amostra_e_ineditas` (`confere_referencias` + `confere_ineditas`).
     - `dificuldade_crescente` (`confere_dificuldade_crescente`: números de referência 2, 3, 4, 4, 5).
     - `rubrica_do_lote`: `confere_rubrica(lista, &[10, 20, 20], &[4, 5, 5])`; 14 itens com `resposta` numérica e 1 sem
       (q03 b).
     - `solucao_por_item` (`confere_solucao_por_item`).
     - `glifos_das_aulas` (`confere_glifos`), `reacoes_curtas` (`confere_reacoes`).
     - `banco_confere_com_o_mapa`: `conferir_banco` sobre **todas** as listas de `listas_da_pasta(PASTA_BANCO)` vazio.
   - `parteN.rs`: um `#[test]` por questão: `q1_horta_de_regadores`, `q2_hexagono_prolongado`,
     `q3_torneio_de_xadrez` (parte1), `q4_fichas_na_regua`, `q5_numeros_amarrados` (parte2). Cada teste guarda os
     **dados** (constantes), percorre o espaço inteiro (lição 4) provando que o cenário existe e que cada resposta é a
     única, refaz cada resposta por um segundo caminho (coluna "Teste"), calcula cada valor de erro pela regra do erro e
     chama `confere_item_numerico` (itens com resposta) e `confere_criterios` (os três itens). Figura de dados (q1, q4)
     é lida do JSON e conferida contra os dados.
   - Teste: `cargo test -p olimpic-core --test banco_obm_1` → 15 passed (10 gerais + 5).

4. **Conferência final antes do commit** — sem arquivo novo.
   - Para cada questão: abrir o PDF da referência e escrever a linha da lição 2 no corpo do commit; ler cada `reacao`
     contra cada valor e critério que a aponta (lição 8); rodar o `grep` da lição 12 para cada termo trocado.
   - Teste: os comandos do "Aceite".

## Distribuição de tópicos (conferida por `topicos_seguem_a_tabela`)
Base: as 25 questões da OBM N1 na amostra do mapa (2022 a 2026; coluna "OBM — Nível 1" da tabela (b) de
`docs/mapa-curricular.md`), × 0,2 (5 de 25), maior resto. Nenhum tópico chega a 1 inteiro; as 5 vagas vão para os 5
maiores restos. O 5º é empate em 0,4 entre `multiplos-e-divisores` e `maximos-e-minimos`: as duas questões da OBM de
`multiplos-e-divisores` (2025 Q1 e Q4) já são referência de aulas (`divisores-e-multiplos`,
`criterios-de-divisibilidade`), então a vaga é de `maximos-e-minimos` (mesma regra do canguru-1).

| Tópico | Amostra OBM | × 0,2 | Questões | Posição | Referência (inédita nas aulas) |
|---|---|---|---|---|---|
| `sistema-decimal-e-algarismos` | 4 | 0,8 | 1 | 5 | OBM 2022 Q5 |
| `contagem-por-listagem` | 3 | 0,6 | 1 | 1 | OBM 2024 Q2 |
| `figuras-e-angulos` | 3 | 0,6 | 1 | 2 | OBM 2024 Q3 |
| `torneios-e-pontuacao` | 3 | 0,6 | 1 | 3 | OBM 2022 Q4 |
| `maximos-e-minimos` | 2 | 0,4 | 1 | 4 | OBM 2026 Q4 |
| **Total** | 25 | | **5** | | |

Referências usadas nas aulas (conferido em 2026-12-08, não usar): OBM 2022 Q2, Q3; 2023 Q1 a Q5; 2024 Q1, Q4, Q5; 2025
Q1 a Q4; 2026 Q1, Q2, Q3. A posição segue o número da referência (2, 3, 4, 4, 5: não decresce).

## Questões
Rubrica (todas): itens (a) 10, (b) 20, (c) 20 pontos; critério `resposta` vale 4 em (a) e 5 em (b) e (c); o resto do item
são critérios de justificativa. Notação: `resp` = resposta final; `erros` = valores errados previstos
(`resposta.numerica.erros`) com o id e a regra; critérios `id pontos [erro]`. Enunciado, solução, ideia e
`descricao`/`origem`/`reacao` dos erros o executor escreve, pelas lições. Todas as respostas são inteiros ou frações
menores que 1000 (regra do `Numero::ler`).

### q1 — `contagem-por-listagem` — ref. OBM 2024, Q2
- **Referência (observacao):** "Só a estrutura: peças de dois tipos com alcances diferentes num tabuleiro pequeno; o
  tabuleiro fica completo quando toda casa tem peça ou é alcançada; achar o menor número de peças e contar as maneiras
  de completá-lo."
- **Dados:** a horta de Dora tem 8 canteiros em **2** fileiras de **4**. Um **regador** posto num canteiro molha esse
  canteiro e os vizinhos de lado; um **borrifador** molha o seu canteiro e os vizinhos de canto. No máximo um aparelho
  por canteiro. Figura (do executor, até 40 colunas, `+ - |`): dois exemplos na grade 2 × 4 — um regador `R` na 1ª
  fileira, 2ª coluna, com `*` nos canteiros que ele molha; um borrifador `B` na 2ª fileira, 4ª coluna, com `*` no que
  ele molha. O enunciado diz tudo isso em palavras.
- **(a)** Usando só regadores, qual é o menor número deles que molha todos os canteiros? — `resp` 3; `erros` 2
  `e-divide-pelo-alcance` (8 ÷ 4: canteiros divididos pelo maior alcance de um regador). Critérios: `a-resposta 4`,
  `a-exemplo 2` (mostra 3 regadores que molham tudo), `a-limite 4 [e-divide-pelo-alcance]` (um regador molha no máximo
  4 canteiros, e só nas duas colunas do meio; dois desses sempre molham um canteiro em comum, então 2 não bastam).
- **(b)** De quantas maneiras Dora pode escolher 3 canteiros para os regadores de modo que todos fiquem molhados? —
  `resp` 12; `erros` 72 `e-conta-a-ordem` (12 × 3 × 2 × 1: conta a ordem de pôr os regadores), 56
  `e-conta-todas-as-escolhas` (escolhas de 3 canteiros entre 8, sem conferir se molham tudo). Critérios:
  `b-resposta 5`, `b-metades 8 [e-conta-todas-as-escolhas]` (os cantos da esquerda só são molhados por regador das 2
  colunas da esquerda, e os da direita, das 2 da direita; com 3 regadores, uma metade tem 1 só, e ele fica na coluna da
  ponta), `b-conta 7 [e-conta-a-ordem]` (com 1 regador na ponta da esquerda: 2 escolhas; na direita, o da 3ª coluna na
  fileira oposta à desse regador fica forçado e o último tem 3 escolhas; 2 × 3 = 6 de cada lado, 12 ao todo, sem contar a ordem).
- **(c)** Agora só com borrifadores: de quantas maneiras Dora molha todos os canteiros usando o menor número possível de
  borrifadores? — `resp` 16; `erros` 8 `e-soma-as-cores` (4 + 4 em vez de 4 × 4). Critérios: `c-resposta 5`,
  `c-cores 8` (pintando a horta como um tabuleiro de xadrez, um borrifador só molha canteiros da sua cor: as duas cores,
  de 4 canteiros cada, se resolvem separadas, e cada uma precisa de 2 borrifadores; o mínimo é 4),
  `c-conta 7 [e-soma-as-cores]` (4 maneiras em cada cor, 4 × 4 = 16).
- **Definições obrigatórias:** "vizinho de lado" (tem um lado em comum); "vizinho de canto" (só um canto em comum);
  "maneira" = o conjunto de canteiros escolhidos (os aparelhos de um tipo são iguais; a ordem de pôr não conta).
- **Teste:** grade 2 × 4; (a) o maior número de canteiros molhados por 2 regadores, sobre os 28 pares, é 7 < 8, e
  existe trio que molha tudo; (b) percorre os 56 trios (`assert_eq!` do tamanho) → 12; 2º caminho: a conta por metades
  (2 × 3 × 2); (c) percorre os 256 subconjuntos de borrifadores: nenhum com 3 ou menos molha tudo, 16 com 4; 2º caminho:
  em cada cor, os pares que molham as 4 casas da cor são 4 (4 × 4). Erros: 8 ÷ 4; 12 × `permutacoes(3)`;
  `combinacoes(8, 3)`; 4 + 4. A figura lida do JSON: os `*` de cada exemplo são exatamente os canteiros que a peça
  molha pela regra.
- **Números da oficial evitados:** tabuleiro 3 × 3, 9 casas, ataques de 2 e de 4, exemplos com 3 torres, "uma torre e
  dois cavalos". Aqui 2 × 4, regras próprias (o aparelho molha a sua casa). O "3" de (a) coincide com o "3 torres" do
  exemplo oficial em outro papel (registrar).
- **Gabarito × dados:** dados 2, 4 (e 8 derivado); respostas 3, 12, 16.

### q2 — `figuras-e-angulos` — ref. OBM 2024, Q3
- **Referência:** "Só a estrutura: polígono regular de ângulo interno dado, com lados prolongados até se encontrarem; o
  ângulo interno mostra que as figuras formadas são de um tipo conhecido, e daí saem medidas de segmentos."
- **Dados:** hexágono regular ABCDEF (vértices nessa ordem), lado **4 cm**; cada ângulo interno mede **120 graus** (dado
  no enunciado). Prolongam-se os lados AB (além de B) e CD (além de C) até se encontrarem no ponto P. Figura (do
  executor, opcional, até 40 colunas): o hexágono com os seis vértices nomeados, sem os prolongamentos.
- **(a)** Quanto mede o ângulo BPC? — `resp` 60, `unidade` `graus`; `erros` 120 `e-angulo-do-hexagono` (responde o
  ângulo interno do hexágono). Critérios: `a-resposta 4`, `a-suplemento 6 [e-angulo-do-hexagono]` (os ângulos PBC e PCB
  medem 180 − 120 = 60 graus; a soma dos ângulos do triângulo BPC dá 60 para o ângulo em P).
- **(b)** Prolongando também o lado EF, as retas AB, CD e EF formam um triângulo em volta do hexágono. Qual é o perímetro
  desse triângulo? — `resp` 36, `unidade` `cm`; `erros` 24 `e-esquece-o-lado-do-meio` (3 × (4 + 4)), 12
  `e-responde-o-lado` (dá um lado do triângulo grande, 4 + 4 + 4). Critérios: `b-resposta 5`, `b-equilateros 8` (os três
  triângulos dos cantos têm os três ângulos de 60 graus, logo os três lados iguais ao lado do hexágono, 4 cm),
  `b-lado 7 [e-esquece-o-lado-do-meio]` (cada lado do triângulo grande soma 4 + 4 + 4 = 12; perímetro 3 × 12 = 36).
- **(c)** A área do hexágono é que fração da área desse triângulo? — `resp` 2/3; `erros` 3/2 `e-inverte-a-razao`, 1/3
  `e-troca-as-regioes` (responde a fração dos três cantos). Critérios: `c-resposta 5`,
  `c-decompoe 8 [e-troca-as-regioes]` (o triângulo grande se divide em 9 triângulos iguais aos dos cantos, e o hexágono
  é formado por 6 deles), `c-razao 7 [e-inverte-a-razao]` (6 de 9 = 2/3).
- **Definições obrigatórias:** "hexágono regular" (6 lados iguais e 6 ângulos iguais); "prolongar o lado AB além de B"
  (continuar a reta de A para B depois de B); a ordem dos vértices.
- **Teste:** coordenadas exatas (`Fr`) numa malha de triângulos (base (1, 0) e (1/2, altura); as contas usam só as
  coordenadas na base, sem raiz): A (4, 0), B (8, 0), C (8, 4), D (4, 8), E (0, 8), F (0, 4); confere que os 6 lados
  têm 4 unidades e que as direções giram de 60 em 60 graus (o hexágono é regular); acha P, Q, R como interseção das
  retas (P = (12, 0)); (a) o triângulo BPC tem os três lados com 4 unidades (equilátero) e 2º caminho
  180 − 2 × (180 − 120); (b) lados do triângulo PQR somados (36) e 2º caminho 3 × (4 + 4 + 4); (c) razão das áreas pela
  fórmula do cadarço nas coordenadas da base (a mudança de base multiplica as duas áreas pelo mesmo número) = 2/3 e 2º
  caminho 6/9 contando triângulos da malha de lado 4. Erros pelas regras.
- **Números da oficial evitados:** octógono, lado 6 cm, BP = CQ = 5 cm, 135 graus, quadrado OMTN, Pitágoras. Aqui
  hexágono de lado 4 (o 4 não é dado na oficial), sem Pitágoras.
- **Gabarito × dados:** dados 4, 120 (e 6 lados); respostas 60, 36, 2/3.

### q3 — `torneios-e-pontuacao` — ref. OBM 2022, Q4
- **Referência:** "Só a estrutura: torneio em que cada time joga uma vez com cada outro, com 3 pontos por vitória, 1 por
  empate e 0 por derrota; contar as vitórias pelo número de partidas para provar o que é impossível e estudar o time de
  mais pontos com poucas vitórias."
- **Dados:** torneio de xadrez entre **cinco** equipes; cada equipe joga uma partida com cada outra; vitória vale 3
  pontos, empate 1 ponto para cada equipe, derrota 0. Ao final, a soma dos pontos de todas as equipes foi **26**.
- **(a)** Quantas partidas terminaram empatadas? — `resp` 4; `erros` 2 `e-empate-da-um-ponto-so` (acha que o empate dá 1
  ponto no total da partida: 3 × (10 − empates) + empates = 26). Critérios: `a-resposta 4`,
  `a-total 6 [e-empate-da-um-ponto-so]` (são 10 partidas; a que tem vencedor dá 3 pontos e o empate dá 2; com todas
  decididas seriam 30, e cada empate tira 1: 30 − 26 = 4).
- **(b)** Mostre que, nesse torneio, alguma equipe venceu no máximo uma partida. — **sem** `resposta`. Critérios:
  `b-vitorias 12` (há 10 − 4 = 6 partidas com vencedor, logo 6 vitórias ao todo), `b-conclusao 8 [e-so-um-exemplo]` (se
  cada uma das 5 equipes vencesse 2 ou mais, seriam ao menos 10 vitórias, mais que 6; vale para todo torneio com esses
  dados, não só para um exemplo).
- **(c)** Em outro torneio com as mesmas regras, também com cinco equipes, a equipe campeã fez mais pontos que cada uma
  das outras quatro e venceu só uma partida. Quantos pontos ela fez? — `resp` 6; `erros` 3
  `e-esquece-os-jogos-dos-outros` (conta só a vitória e acha que basta). Critérios: `c-resposta 5`,
  `c-empates 8 [e-esquece-os-jogos-dos-outros]` (com 1 vitória ela fez 3 pontos mais 1 por empate, no máximo 6; se
  empatasse 2 vezes ou menos, as outras quatro somariam ao menos 12 pontos nas 6 partidas entre elas mais o que tiraram
  dela, e alguma chegaria ao total da campeã), `c-exemplo 7` (mostra um torneio em que isso acontece: por exemplo, cada
  equipe vence exatamente uma partida, a campeã empata as outras 3 e fica com 6, e as outras ficam com no máximo 5).
- **Definições obrigatórias:** "campeã" = fez mais pontos que **cada** uma das outras (sem empate no 1º lugar); cada par
  de equipes joga **uma** vez.
- **Teste:** percorre os 3^10 = 59049 resultados possíveis das 10 partidas (`assert_eq!` do tamanho); (a) existe ao
  menos um com soma 26 e todos têm 4 empates; 2º caminho 30 − 26; (b) em todos os de soma 26 há equipe com no máximo 1
  vitória e o total de vitórias é 6; (c) existe torneio com campeã de exatamente 1 vitória e, em todos, ela tem 6
  pontos; 2º caminho: a conta da média (para 0, 1, 2 e 3 empates da campeã, o mínimo da soma das outras dividido por 4,
  arredondado para cima, contra os pontos dela) só deixa 3 empates. Erros: 30 − 2 × empates = 26; 3 (só a vitória).
- **Números da oficial evitados:** 8 times, "3 vitórias", "4 ou mais vitórias", futebol. Aqui 5 equipes de xadrez e
  soma 26. As regras 3/1/0 são a estrutura (a regra do torneio). O "4" de (a) coincide com o "4 ou mais vitórias" da
  oficial em outro papel (registrar).
- **Gabarito × dados:** dados 5, 3, 1, 0, 26 (e "uma partida" em (c)); respostas 4, 6.

### q4 — `maximos-e-minimos` — ref. OBM 2026, Q4
- **Referência:** "Só a estrutura: jogo de uma pessoa só, em que cada jogada põe uma peça numa casa vazia e a pontuação
  depende de como as peças se juntam; achar a maior pontuação com um exemplo e um argumento de limite, e contar as
  maneiras de alcançá-la."
- **Dados:** uma régua de **7** casas em fila, numeradas de 1 a 7 (figura: `| 1 | 2 | 3 | 4 | 5 | 6 | 7 |`). Caio põe 7
  fichas, uma por vez, cada uma numa casa vazia. Depois de pôr cada ficha, ele ganha tantos pontos quantas são as fichas
  do **bloco** dela. Exemplo do enunciado: "se só as casas 5 e 6 têm fichas e Caio põe uma na casa 7, ele ganha 3
  pontos".
- **(a)** Caio põe as fichas nas casas 4, 2, 6, 3, 5, 1 e 7, nessa ordem. Quantos pontos ele faz ao todo? — `resp` 24;
  `erros` 17 `e-esquece-a-propria-ficha` (conta só as fichas que já estavam no bloco: 24 − 7). Critérios:
  `a-resposta 4`, `a-jogadas 6 [e-esquece-a-propria-ficha]` (os pontos de cada jogada: 1, 1, 1, 3, 5, 6 e 7).
- **(b)** Qual é o maior total de pontos que Caio pode fazer? — `resp` 28; `erros` 21 `e-esquece-a-ultima-ficha`
  (1 + 2 + … + 6). Critérios: `b-resposta 5`, `b-limite 8 [e-esquece-a-ultima-ficha]` (quando ele põe a ficha de número
  1, 2, …, 7 na ordem do jogo, o bloco dela tem no máximo esse número de fichas; o total é no máximo 1 + 2 + … + 7 = 28),
  `b-exemplo 7` (pondo da casa 1 à 7, em ordem, ele faz 28).
- **(c)** De quantas ordens diferentes Caio pode pôr as fichas para fazer esse maior total? — `resp` 64; `erros` 128
  `e-duas-escolhas-sempre` (2 escolhas para cada uma das 7 fichas), 2 `e-so-em-ordem` (só da casa 1 à 7 ou da 7 à 1).
  Critérios: `c-resposta 5`, `c-um-bloco 8 [e-so-em-ordem]` (para fazer 28 cada ficha tem de cair numa ponta do bloco
  único: as fichas formam sempre um bloco só), `c-conta 7 [e-duas-escolhas-sempre]` (de trás para a frente: a última
  ficha está na casa 1 ou na 7, e o bloco que sobra também tem duas pontas; 2 escolhas em cada uma das 6 últimas fichas
  e 1 na primeira: 2 × 2 × 2 × 2 × 2 × 2 = 64).
- **Definições obrigatórias:** "bloco" = as fichas em casas seguidas, sem casa vazia no meio, que contêm a ficha que
  acabou de ser posta (contando ela); "ordem" = a lista das casas na ordem em que recebem as fichas.
- **Teste:** simula o jogo; percorre as 7! = 5040 ordens (`assert_eq!` do tamanho); (a) pela simulação, com a lista de
  pontos por jogada; (b) máximo sobre todas = 28 e 2º caminho 1 + … + 7; (c) ordens que dão 28 = 64; 2º caminho: a
  soma das escolhas pela 1ª casa, `combinacoes(6, p − 1)` para p de 1 a 7, e 2 × … × 2 (seis vezes). A figura lida do
  JSON tem as casas 1 a 7 em ordem. Erros: 24 − 7; 1 + … + 6; 2 elevado a 7 (`2u32.pow(7)`); 2.
- **Números da oficial evitados:** tabuleiro 3 × 3, peças de valor 2, 9 casas, 4 direções, fusão. Aqui fila de 7 sem
  fusão (o bloco só conta fichas).
- **Gabarito × dados:** dados 7, 1 a 7, a ordem de (a), o exemplo (5, 6, 7, 3); respostas 24, 28, 64.

### q5 — `sistema-decimal-e-algarismos` — ref. OBM 2022, Q5
- **Referência:** "Só a estrutura: número cortado em duas partes de algarismos (o começo e o fim), com uma igualdade
  entre o número e uma conta feita com as partes; achar todos os números que a cumprem."
- **Dados:** um número de três algarismos é **amarrado a um número** quando é igual a esse número vezes a soma de duas
  partes: o número formado pelos seus dois primeiros algarismos e o seu último algarismo. Exemplos do enunciado: 230 é
  amarrado ao 10, pois 10 × (23 + 0) = 230; 371 não é amarrado ao 3, pois 3 × (37 + 1) = 114.
- **(a)** Quantos números de três algarismos são amarrados ao 9? — `resp` 8; `erros` 9 `e-aceita-dois-algarismos`
  (conta também o 81, que tem dois algarismos). Critérios: `a-resposta 4`, `a-regra 6 [e-aceita-dois-algarismos]` (o
  número é 10 vezes os dois primeiros mais o último; igualar a 9 vezes a soma dá: os dois primeiros = 8 vezes o último;
  o último vai de 2 a 9, porque com 1 a parte da frente seria 8, de um algarismo só).
- **(b)** Qual é a soma de todos os números de três algarismos amarrados ao 7? — `resp` 735; `erros` 945
  `e-aceita-dois-algarismos` (soma também 21, 42, 63 e 84). Critérios: `b-resposta 5`,
  `b-regra 8 [e-aceita-dois-algarismos]` (os dois primeiros são o dobro do último; o último vai de 5 a 9 para a frente
  ter dois algarismos: 105, 126, 147, 168, 189), `b-soma 7` (cada um é 21 vezes o último: 21 × (5 + 6 + 7 + 8 + 9) =
  21 × 35 = 735).
- **(c)** Quantos dos números 1, 2, 3, …, 9 têm algum número de três algarismos amarrado a eles? — `resp` 4; `erros` 9
  `e-todo-numero-serve`, 2 `e-so-os-dos-itens` (só o 7 e o 9, vistos em (a) e (b)). Critérios: `c-resposta 5`,
  `c-limite 8 [e-todo-numero-serve]` (de 1 a 5 não há: a parte da frente tem pelo menos 10 e o último no máximo 9, e a
  igualdade fica impossível — ex.: amarrado ao 5 pede 5 vezes a frente = 4 vezes o último, no máximo 36),
  `c-exemplos 7 [e-so-os-dos-itens]` (exemplos para 6, 7, 8 e 9: 108, 105, 144 e 162).
- **Definições obrigatórias:** "número de três algarismos" (o primeiro não é 0); "os dois primeiros algarismos" formam um
  número de dois algarismos (23 em 230); "amarrado a um número" (a definição, com os dois exemplos).
- **Teste:** percorre os 900 números de 100 a 999 para cada número de 1 a 9 (`assert_eq!` do tamanho); 2º caminho pelas
  partes (frente de 10 a 99, último de 0 a 9) e pela regra "frente = 8 × último" (a), "frente = 2 × último" e 21 × último
  (b); (c) o conjunto dos que têm solução é {6, 7, 8, 9}. Erros: as mesmas contas aceitando frente de 1 a 99 (dá 9 em
  (a) e 21 × (1 + … + 9) = 945 em (b)); 9; 2. Os exemplos do enunciado são conferidos pela definição (230 amarrado ao
  10; 371 não amarrado ao 3).
- **Números da oficial evitados:** 2022, 20, 22, 2k algarismos, 101045, 884, 3010, "2, 4 e 6 algarismos". Aqui três
  algarismos cortados em 2 + 1.
- **Gabarito × dados:** dados 9, 7, 230, 10, 23, 0, 371, 3, 37, 1, 114; respostas 8, 735, 4.

## Paralelismo
Roda em paralelo com `prova-discursiva-tela` (onda 5), cada um no seu worktree, os dois criados **depois do merge da
onda 4** no `main`. Arquivos disjuntos: este lote só toca a seção "Arquivos" (`banco/obm-1.json`,
`crates/olimpic-core/tests/banco_obm_1/` e, no passo 1, `crates/olimpic-core/tests/comum/banco.rs` e
`crates/olimpic-core/tests/banco_obmep_f2_1/main.rs`); a tela toca `crates/olimpic-core/src/{prova,discursiva}/` e
`crates/olimpic-app/` (nunca `crates/olimpic-core/tests/` nem `banco/`). Começa quando houver vaga de agente pesado
(máximo 2, `CLAUDE.md`).

## Ordem de merge
feat/banco-obm-1 → feat/prova-discursiva-tela

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obm_1` → 15 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f2_1` → 16 passed (mesmo número de antes).
- [ ] `cargo test -p olimpic-core --test banco` → passa (`banco_do_repositorio_e_valido` com a lista nova).
- [ ] `cargo test -p olimpic-core --test prova_discursiva` → passa (`todo_simulado_discursivo_embutido_abre` abre o
      `obm-1`: 5 questões, nota máxima 250, entregue em branco dá 0).
- [ ] `cargo test -p olimpic-app --test prova_objetiva fontes_tem_glifo_de_todo_o_banco` → passa (a fonte desenha todo
      caractere do `obm-1`).
- [ ] `python3 -c "import json;l=json.load(open('banco/obm-1.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']))"`
      → `obm 5 15 14 250`.
- [ ] `python3 -c "import json;l=json.load(open('banco/obm-1.json'));print(max((len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))),default=0))"`
      → no máximo 40.
- [ ] `grep -rn "fn confere_erros_ligados\|fn confere_simulado_discursivo\|fn confere_rubrica\|fn questao_do_banco" crates/olimpic-core/tests`
      → só `tests/comum/banco.rs` (as que o passo 1 extraiu, mais a `confere_erros_ligados` da onda 4).
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `crates/olimpic-core/src/`,
      `crates/olimpic-app/`, `banco/LEIA-ME.md`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 5 questões (lição 2) e, para cada termo trocado
      em relação ao plano, o `grep` da lição 12 vazio.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF da OBM, confirma estrutura, ausência de
      cópia, cenário possível, leitura única, força bruta sobre o espaço inteiro e nível de 6º ano.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Número da oficial no mesmo papel | média | Lista por questão acima; conferência no PDF registrada no commit; coincidências em outro papel registradas (q1 "3", q3 "4") |
| Prova de (a) da q1 e de (c) da q3 difícil demais para o 6º ano | média | Os critérios dividem a prova em fatos concretos (alcance 4, colunas do meio; soma mínima dos outros); a solução comentada escreve a conta; a força bruta garante que a afirmação é verdadeira |
| Força bruta que corta cedo e perde casos | média | Lição 4: espaço inteiro e `assert_eq!` do tamanho em cada teste |
| Leitura dupla ("vizinho", "bloco", "campeã", "dois primeiros algarismos") | média | "Definições obrigatórias" em cada questão; figuras de dados conferidas contra a regra |
| Auxiliar do f2-1 repetido neste lote | média | Passo 1 extrai os três casos para `tests/comum/banco.rs`; `grep` do aceite |
| Sobra de contexto trocado no JSON ou nos testes | média | Lição 12 com `grep` registrado no commit |
| Nome real de auxiliar da onda 4 diferente do plano | baixa | O executor lê o `main` antes e usa o nome real, registrado no commit |
| Conflito com `prova-discursiva-tela` | baixa | Listas disjuntas; o lote entra primeiro |

## Ressalvas pendentes afetadas
Nenhuma. (O passo 1 evita a 2ª cópia de auxiliares discursivos; não toca `voz.rs`, `caderno.rs`, `curriculo/` nem os
testes das aulas.)
