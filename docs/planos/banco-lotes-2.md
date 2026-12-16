# Plano comum: banco-lotes-2 (2ª rodada de simulados)

**Item do roadmap:** 12 — Banco de problemas e simulados, ondas 8+ de `docs/planos/banco-e-simulados.md`: o segundo
simulado de cada estilo (decisão 2 do orquestrador: 2 por estilo, 10 simulados, 124 questões).
**Tipo de entrega:** conteudo (cada lote)   **Data:** 2026-12-08

Este arquivo **não é uma feature**. Ele fixa, para os 5 lotes `banco-<estilo>-2`, o que vale para todos — ondas, pares,
referências escolhidas, distribuição de tópicos, procedimento, arquivos e aceite — e evita repetir isso em 5 planos.
Cada lote ainda tem a sua **ficha**, `docs/planos/banco-<estilo>-2.md`, escrita pelo planejador logo antes da onda do
lote, no modelo do lote 1 do mesmo estilo (`docs/planos/banco-<estilo>-1.md`): a tabela "Questões" (dados,
alternativas ou itens e critérios, gabarito, erros previstos com a regra de cada valor, e como o teste recalcula), as
definições obrigatórias de cada enunciado e os nomes proibidos. A ficha **não** troca as referências nem a distribuição
fixadas aqui, salvo pelas reservas da mesma linha (e diz por quê).

## Objetivo
`banco/` passa a ter 10 simulados válidos, dois por estilo; o treino da sala de prova sorteia dos dois; cada questão nova
é original, cita uma questão oficial **ainda não usada** por aula nem por outro simulado, e tem as contas refeitas por
teste.

## Fora do escopo
- Código em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `build.rs`, catálogo (o banco embutido lista a pasta).
- `tests/comum/` nos lotes: o que os lotes precisam em comum entra **antes**, em `banco-infra-lotes-2`
  (`docs/planos/banco-infra-lotes-2.md`). Lote que precisar de auxiliar novo em `comum` para e devolve; vira feature
  sozinha (regra do plano-mestre).
- Uma 3ª rodada. Se o usuário pedir, segue este mesmo procedimento (e precisa ampliar a amostra do mapa: ver
  "Disponibilidade").

## Features, ondas e pares
No máximo **2 agentes pesados por vez** (`CLAUDE.md`). Dois lotes em paralelo nunca tocam o mesmo arquivo (cada um só
cria `banco/<estilo>-2.json` e `crates/olimpic-core/tests/banco_<estilo_>_2/`).

| Onda | Feature | Tipo | Começa depois do merge de | Questões |
|---|---|---|---|---|
| 7 | `simulados-e-historico` | ui | `caderno-provas` | — (plano próprio) |
| 7 | `banco-infra-lotes-2` | codigo | `banco-opm-1` | — (plano próprio) |
| 8 | `banco-obmep-f1-2` | conteudo | `banco-infra-lotes-2` | 20 objetivas, 1 ponto |
| 8 | `banco-canguru-2` | conteudo | `banco-infra-lotes-2` | 24 objetivas, 3/4/5 pontos |
| 9 | `banco-obmep-f2-2` | conteudo | onda 8 | 6 discursivas, 20 pontos |
| 9 | `mapa-amostra-obm` | dados | onda 8 | — (plano próprio, a escrever; ver "Disponibilidade") |
| 10 | `banco-opm-2` | conteudo | onda 9 | 7 discursivas, 2, 2, 3, 3, 3, 4, 5 pontos |
| 10 | `banco-obm-2` | conteudo | onda 9 (inclui `mapa-amostra-obm`) | 5 discursivas, 50 pontos |

- A onda 8 pode começar assim que `banco-infra-lotes-2` estiver no `main`, mesmo com `simulados-e-historico` ainda
  rodando, **se** houver vaga de agente pesado (são 3 agentes; o limite é 2). Na prática: infra e
  `simulados-e-historico` juntos; quando a infra mergear, o 1º lote da onda 8 entra no lugar dela.
- Os lotes não dependem de `simulados-e-historico` (nem ela deles): os testes do app e do core leem o banco embutido,
  sem número de simulados digitado.
- **Ordem de merge** (um por vez, `scripts/wt.sh merge`): `feat/banco-infra-lotes-2` → `feat/simulados-e-historico` →
  `feat/banco-obmep-f1-2` → `feat/banco-canguru-2` → `feat/banco-obmep-f2-2` → `feat/mapa-amostra-obm` →
  `feat/banco-opm-2` → `feat/banco-obm-2`. Dentro de um par, quem terminar primeiro pode mergear primeiro (arquivos
  disjuntos); o segundo faz `git merge main` no worktree antes do portão (a referência inédita passa a ser conferida
  contra o lote que entrou).
- O item 12 sai do `ROADMAP.md` depois do último merge desta tabela.

## Disponibilidade de referências (contada em 2026-12-08)
Regra que continua valendo: a referência é uma questão **da amostra do tópico** no mapa (`referencia_na_amostra`),
**da mesma prova** (e fase, na OBMEP), e **inédita**: não é referência de aula nem, depois de `banco-infra-lotes-2`, de
outro simulado (`confere_ineditas`).

| Estilo | Amostra | Usadas em aulas | Usadas no lote 1 | Livres | Precisa |
|---|---|---|---|---|---|
| OBMEP 1ª fase | 100 | 55 | 20 | 25 | 20 |
| OBMEP 2ª fase | 30 | 8 | 6 | 16 | 6 |
| Canguru E | 120 | 36 | 24 | 60 | 24 |
| OPM | 35 | 16 | 7 (`opm-1`, ainda na onda 6) | 12 | 7 |
| OBM | 25 | 17 | 5 | **3** | 5 |

- **OBM não fecha:** as 3 livres são 2022 Q1 (`visao-espacial`), 2025 Q5 (`contagem-por-listagem`) e 2026 Q5
  (`paridade`). Por isso a feature de dados `mapa-amostra-obm` entra antes de `banco-obm-2`: acrescenta ao mapa
  (`curriculo/mapa-curricular.json`, `fontes[]` e `classificacao[]`) ao menos **duas edições anteriores a 2022** da OBM
  Nível 1 no mesmo formato (fase única, problemas discursivos), lidas no site da OBM, classificadas nos tópicos do mapa;
  regenera `docs/mapa-curricular.md` com o binário `doc-mapa-curricular` e ajusta `tests/curriculo.rs` (hoje 25 fontes
  e os anos 2022–2026 da OBM). O planejador escreve `docs/planos/mapa-amostra-obm.md` antes da onda 9. Se a OBM não
  tiver publicado o Nível 1 nesse formato antes de 2022, o orquestrador leva ao usuário as duas saídas: o `obm-2` cita
  duas questões já usadas em aulas (o aluno viu a estrutura na aula), ou o item 12 fecha com um simulado só da OBM.
- **OBMEP 1ª fase sem frações:** as 7 questões de `fracoes` da amostra já são de aulas (5) ou do lote 1 (2); o mesmo vale
  para `principio-multiplicativo`, `padroes-e-sequencias`, `contagem-por-listagem` e `tabelas-graficos-e-media`. O
  simulado 2 fica sem esses tópicos; o treino por tópico do item 12 ainda os cobre pelo lote 1. Ampliar a amostra da
  OBMEP (outras edições) fica para uma 3ª rodada.
- Se, quando o lote começar, uma referência desta tabela já estiver usada no `main` (o `opm-1` ainda pode trocar
  referências na crítica), `confere_ineditas` acusa; o executor troca pela reserva da mesma linha e registra no commit.

## Distribuição de tópicos (regra da rodada 2)
A **união** dos simulados 1 e 2 de cada estilo fica o mais perto possível do peso da prova na amostra (2·n questões ×
fração da amostra), dentro das referências livres. Cada ficha repete a tabela abaixo e o teste do lote confere com
`confere_topicos` (via `testes_gerais_do_lote!`).

### `banco-obmep-f1-2` — 20 questões, ordem pelo número da questão de referência (não decrescente)
Letras: 4 por letra (`letras = [4; 5]`). Todas OBMEP Nível 1, 1ª fase.

| # | Tópico | Referência | | # | Tópico | Referência |
|---|---|---|---|---|---|---|
| 1 | `equacoes-e-balancas` | 2019 Q1 | | 11 | `quebra-cabecas-visuais` | 2023 Q11 |
| 2 | `quebra-cabecas-visuais` | 2025 Q2 | | 12 | `divisao-e-restos` | 2022 Q12 |
| 3 | `divisao-e-restos` | 2024 Q2 | | 13 | `perimetro-e-area` | 2024 Q13 |
| 4 | `quebra-cabecas-visuais` | 2023 Q3 | | 14 | `equacoes-e-balancas` | 2022 Q14 |
| 5 | `logica-e-deducao` | 2022 Q4 | | 15 | `visao-espacial` | 2023 Q15 |
| 6 | `perimetro-e-area` | 2022 Q5 | | 16 | `areas-por-decomposicao` | 2025 Q15 |
| 7 | `logica-e-deducao` | 2024 Q7 | | 17 | `logica-e-deducao` | 2019 Q16 |
| 8 | `areas-por-decomposicao` | 2022 Q8 | | 18 | `equacoes-e-balancas` | 2025 Q18 |
| 9 | `logica-e-deducao` | 2022 Q9 | | 19 | `logica-e-deducao` | 2024 Q19 |
| 10 | `divisao-e-restos` | 2022 Q11 | | 20 | `simetria-e-transformacoes` | 2019 Q20 |

Distribuição: lógica 5, equações 3, divisão e restos 3, quebra-cabeças 3, áreas 2, perímetro 2, visão espacial 1,
simetria 1. União com o lote 1 (pesos × 0,4): lógica 8 (5,6), equações 6 (4,4), divisão 4 (2,4), quebra-cabeças 4 (2,4),
áreas 3 (2,4), perímetro 3 (2,0). Reservas: lógica 2022 Q7, 2025 Q7; equações 2025 Q4, 2019 Q19; `galinhas-e-coelhos`
2023 Q13.

### `banco-canguru-2` — 24 questões, a referência na faixa da posição (1–8, 9–16, 17–24)
Letras: `[4, 5, 5, 5, 5]` (o lote 1 tem `[5, 5, 5, 5, 4]`; juntos, 9 ou 10 por letra). Só Canguru Nível E de 2022, 2023,
2024 e 2026 (o PDF de 2025 é desenhado em curvas, como no lote 1). Os PDFs estão em `/mnt/c/Olimpic/provas/` (fora do
git; o worktree não tem a pasta).

| # | Tópico | Ref. | | # | Tópico | Ref. | | # | Tópico | Ref. |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | `tabelas-graficos-e-media` | 2023 Q1 | | 9 | `galinhas-e-coelhos` | 2024 Q9 | | 17 | `simetria-e-transformacoes` | 2023 Q18 |
| 2 | `quebra-cabecas-visuais` | 2024 Q2 | | 10 | `quebra-cabecas-visuais` | 2026 Q10 | | 18 | `quebra-cabecas-visuais` | 2022 Q20 |
| 3 | `logica-e-deducao` | 2022 Q3 | | 11 | `logica-e-deducao` | 2022 Q11 | | 19 | `logica-e-deducao` | 2024 Q21 |
| 4 | `quebra-cabecas-visuais` | 2026 Q4 | | 12 | `visao-espacial` | 2026 Q11 | | 20 | `equacoes-e-balancas` | 2023 Q21 |
| 5 | `simetria-e-transformacoes` | 2023 Q6 | | 13 | `equacoes-e-balancas` | 2024 Q13 | | 21 | `visao-espacial` | 2026 Q22 |
| 6 | `contagem-por-listagem` | 2023 Q7 | | 14 | `galinhas-e-coelhos` | 2026 Q14 | | 22 | `simetria-e-transformacoes` | 2022 Q23 |
| 7 | `visao-espacial` | 2024 Q7 | | 15 | `logica-e-deducao` | 2023 Q15 | | 23 | `logica-e-deducao` | 2024 Q23 |
| 8 | `quebra-cabecas-visuais` | 2023 Q8 | | 16 | `equacoes-e-balancas` | 2024 Q16 | | 24 | `logica-e-deducao` | 2026 Q24 |

Distribuição: lógica 6, quebra-cabeças 5, equações 3, visão espacial 3, simetria 3, galinhas e coelhos 2, contagem 1,
tabelas 1. União (pesos × 0,4): quebra-cabeças 10 (9,6), lógica 11 (9,2), equações 7 (7,2), visão 6 (4,4), simetria 5
(4,0), galinhas 3 (1,6). Reservas por faixa — 1–8: quebra-cabeças 2022 Q1, 2024 Q1, 2026 Q1, Q3, Q6, Q8; lógica 2026 Q7;
visão 2022 Q8; `padroes-e-sequencias` 2024 Q8. 9–16: quebra-cabeças 2023 Q16; lógica 2023 Q11, 2024 Q11, 2026 Q9, Q13,
Q15; galinhas 2023 Q13. 17–24: lógica 2026 Q20, 2023 Q24. Questão do Canguru que só vive com desenho elaborado troca
pela reserva da mesma faixa e tópico (plano-mestre).

### `banco-obmep-f2-2` — 6 questões, ordem pelo número da referência
Todas OBMEP Nível 1, 2ª fase.

| # | Tópico | Referência |
|---|---|---|
| 1 | `logica-e-deducao` | 2022 Q1 |
| 2 | `divisao-e-restos` | 2022 Q2 |
| 3 | `multiplos-e-divisores` | 2023 Q3 |
| 4 | `areas-por-decomposicao` | 2025 Q5 |
| 5 | `paridade` | 2023 Q6 |
| 6 | `contagem-por-listagem` | 2022 Q6 |

União (pesos × 0,4): contagem 2 (2,0), lógica 2 (1,6), múltiplos 2 (1,6), divisão 2 (1,2), áreas 2 (1,2), equações 1
(1,2), paridade 1 (0,8). Reservas: lógica 2025 Q1, 2025 Q3; contagem 2021 Q4, 2021 Q6; equações 2021 Q1, 2022 Q5;
`perimetro-e-area` 2023 Q2; `quebra-cabecas-visuais` 2021 Q3; `principio-multiplicativo` 2021 Q5; `visao-espacial` 2024
Q5. Rubrica e itens: os do lote 1 (`docs/planos/banco-obmep-f2-1.md`), para a `rubrica_do_lote` seguir o mesmo molde.

### `banco-opm-2` — 7 questões, valores 2, 2, 3, 3, 3, 4, 5 (capa da OPM 2021), valem as 5 maiores
Todas OPM, Nível α. Nota máxima: 3 + 3 + 3 + 4 + 5 = 18 (o `opm-1` tem 2, 2, 3, 3, 4, 4, 6).

| # | Valor | Tópico | Referência |
|---|---|---|---|
| 1 | 2 | `tabelas-graficos-e-media` | 2021 Q1 |
| 2 | 2 | `equacoes-e-balancas` | 2022 Q3 |
| 3 | 3 | `divisao-e-restos` | 2020 Q4 |
| 4 | 3 | `figuras-e-angulos` | 2023 Q4 |
| 5 | 3 | `figuras-e-angulos` | 2022 Q5 |
| 6 | 4 | `fracoes` | 2021 Q6 |
| 7 | 5 | `logica-e-deducao` | 2020 Q7 |

União (pesos × 0,4): figuras 3 (2,0); os demais 1 a 2 contra 0,4 a 1,6. Reservas: figuras 2021 Q5; divisão 2024 Q7;
`areas-por-decomposicao` 2024 Q6; `contagem-por-listagem` 2021 Q4; `sistema-decimal-e-algarismos` 2023 Q7. Itens e
pontos seguem a regra do `opm-1` (item com resposta final custa 2 pontos; item só de justificativa, 1): a ficha fixa os
itens de cada valor.

### `banco-obm-2` — 5 questões de 50 pontos, ordem pelo número da referência
Três já fixadas: `visao-espacial` 2022 Q1, `contagem-por-listagem` 2025 Q5, `paridade` 2026 Q5. As outras duas saem das
edições que `mapa-amostra-obm` acrescentar (a ficha escolhe, de tópicos fora do `obm-1`). Rubrica: 10, 20 e 20 pontos por
item, como o `obm-1`.

## Procedimento de cada lote
Vale tudo de "O que toda questão do banco precisa ter" (plano-mestre), das "Lições dos críticos" de
`docs/planos/aulas-lotes.md` e das lições numeradas de `docs/planos/banco-opm-1.md`. Resumo do que os críticos mais
cobraram nos lotes 1 (`out/critic/banco-*-1-*.json`), para a ficha e o executor:
1. **Original de verdade:** contexto **e** disposição trocados (personagem, objeto, ordem das frases, o que cada item
   pergunta); nenhuma frase da oficial; nenhum número da oficial no mesmo papel (dado, alternativa ou resposta) — f1-1
   D2/D3, canguru D2/D10, f2-1 D2/D3, obm D7.
2. **Conferência no PDF registrada no commit**, uma linha por questão: `qN: conferida em <prova> <ano> Q<k>;
   coincidências: <nenhuma | o quê, em que papel, por que ficou>` — inclusive quando a **resposta** coincide (f2-1 D9/D10).
3. **Cenário possível e força bruta completa:** o teste prova que existe cenário que cumpre todos os dados, que a
   resposta é única entre os cenários e afirma o tamanho do espaço percorrido (f1-1 D1/D11, canguru D1).
4. **Sem leitura alternativa:** o enunciado diz em palavras tudo o que a figura mostra; palavra de dois sentidos é
   definida; nada de "como mostra a figura" apontando para tabela (f1-1 D4/D8/D11/D16, canguru D5/D6, obm D3/D4).
5. **Uma palavra, um sentido; pronomes sem ambiguidade** (f1-1 D5, obm D2: "número" com três sentidos).
6. **Erro previsto natural:** o valor sai da regra do erro, calculada no teste; a `origem` descreve o raciocínio que
   **produz** aquele valor; nada de erro artificial só para ocupar alternativa (f2-1 D7, canguru D8).
7. **`reacao` genérica**, sem número nem objeto da questão (f1-1 D7, canguru D9); `descricao` cita o número.
8. **`observacao`** descreve a estrutura que a questão **de fato** aproveita (f1-1 D15, canguru D7).
9. **Nada sobra ao reescrever:** toda troca (número, nome, objeto, id) vai no commit (antigo, novo, motivo) e o termo
   antigo é procurado com `grep -rni` no JSON e na pasta de teste (canguru D11/D12, f1-1 D12/D13); personagem certo em
   cada trecho da solução (f2-1 D1).
10. **Nível do 6º ano:** nada de semelhança, Pitágoras, conta com letra (f1-1 D14).
11. **Gabarito diferente dos dados; respostas diferentes entre os itens** da mesma questão (f2-1 D5).
12. **Alternativas** em ordem natural (crescente, ou a de um nome da lista), nunca espelhando a lista oficial (f1-1
    D10, canguru D10).
13. **Auxiliar não se copia:** o que existe em `tests/comum/{aulas,banco,figuras}.rs` se importa; padrão que se
    repete dentro do lote vai para o `main.rs` do lote; literal repetido vira constante (canguru D3, f2-1 D4/D6, obm
    D5/D6).
14. **Só os arquivos do lote** (obm D1): `git diff --stat` no aceite.
15. **Nomes:** nenhum nome das provas oficiais do estilo (as listas das fichas dos lotes 1), nenhum personagem do lote 1
    do mesmo estilo e nenhum avatar (Ana, Bruno, Clara).

## Arquivos de cada lote (lista fechada)
- `banco/<estilo>-2.json` (novo): `id` `<estilo>-2`, `titulo` "Simulado 2 – <o mesmo rótulo do lote 1>" (ex.: "Simulado
  2 – OBMEP Nível 1, 1ª fase"), `simulado` = o estilo, questões `<estilo>-2-q01`… (objetivas) ou `<estilo>-2-q1`…
  (discursivas).
- `crates/olimpic-core/tests/banco_<estilo_>_2/main.rs` (doc, `ID`, `TOPICOS`, `testes_gerais_do_lote!`, os dados do
  lote) e `parteN.rs` ou `faixaN.rs` (um `#[test]` por questão, como no lote 1).

Nada em `tests/comum/`, `src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, outros `banco/*.json`, `curriculo/`.

## Aceite padrão de um lote
Todos no worktree, depois de `source scripts/cargo-env.sh`. A ficha põe os números exatos.
- [ ] `cargo test -p olimpic-core --test banco_<estilo_>_2` → N passed, 0 failed (os gerais da macro + os dados do lote
      + 1 por questão).
- [ ] `cargo test -p olimpic-core --test banco_<estilo_>_1` → o mesmo número de antes (a referência inédita entre
      listas passa dos dois lados).
- [ ] `cargo test -p olimpic-core --test banco --test historico --test caderno_provas` → passa (o simulado novo é
      embutido, aplicado e registrado como os outros).
- [ ] `cargo test -p olimpic-app --test simulados_e_historico --test prova_objetiva --test prova_discursiva` → passa (o
      simulado novo aparece na escolha; glifos do banco).
- [ ] `python3 -c "import json;l=json.load(open('banco/<estilo>-2.json'));print(l['simulado'],len(l['questoes']),sorted({q['topico'] for q in l['questoes']}))"`
      → o estilo, o número oficial de questões e os tópicos da tabela deste plano.
- [ ] `git diff --stat main...HEAD` → só `banco/<estilo>-2.json` e `crates/olimpic-core/tests/banco_<estilo_>_2/`.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): confere cada conta da ficha, abre cada questão citada, confirma a estrutura e que nem o
      enunciado nem os números foram copiados.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Referência fixada aqui já usada quando o lote começa (o `opm-1` ainda pode mudar) | baixa | `confere_ineditas` (infra) acusa; troca pela reserva da mesma linha, registrada no commit |
| OBM sem edição anterior a 2022 no mesmo formato | média | `mapa-amostra-obm` descobre antes da onda 10; as duas saídas vão ao usuário (seção "Disponibilidade") |
| Simulado 2 parecido com o 1 do mesmo estilo (mesmo tópico, mesma ideia) | média | Referências diferentes por construção; a ficha compara com o lote 1 e o crítico também |
| Questão do Canguru presa a figura | alta | Reservas por faixa e tópico; figura em texto de até 40 colunas, dita também em palavras |
| Distribuição da OBMEP 1ª fase sem frações e contagem | certa | Limite da amostra, registrado aqui; treino por tópico ainda cobre pelo lote 1; ampliar a amostra é 3ª rodada |
| Dois lotes em paralelo pedirem a mesma mudança em `comum` | baixa | A infra entra antes; lote para e devolve se faltar algo |

## Ressalvas pendentes afetadas
Nenhuma (os lotes não tocam `tests/comum/aulas.rs` nem as pastas `aulas_*`, onde estão as ressalvas de teste abertas).
