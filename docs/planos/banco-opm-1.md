# Plano: banco-opm-1

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 6 de `docs/planos/banco-e-simulados.md`): simulado 1 da
OPM, Nível α (6º e 7º anos), fase única — 7 problemas discursivos originais, valores 2, 2, 3, 3, 4, 4 e 6 pontos, valem
as 5 maiores notas, 4h30, calculadora permitida; itens encadeados, critérios de correção, resposta final conferível,
erros previstos e solução comentada por item.
**Tipo de entrega:** conteudo (com uma parte pequena de código de teste: extração condicional de auxiliares discursivos
para `tests/comum/banco.rs`)   **Data:** 2026-12-08

Procedimento comum: seção "O que toda questão do banco precisa ter" de `docs/planos/banco-e-simulados.md` (inclusive o
item **Discursivas**), as "Lições dos críticos" de `docs/planos/aulas-lotes.md`, o que os críticos cobraram em
`out/critic/banco-obmep-f1-1-{1,2,3}.json`, `out/critic/banco-canguru-1-{1,2}.json` e
`out/critic/banco-obmep-f2-1-{1,2}.json` (repetido abaixo) e os planos dos lotes discursivos anteriores,
`docs/planos/banco-obmep-f2-1.md` e `docs/planos/banco-obm-1.md`. Formato: doc de `crates/olimpic-core/src/banco/mod.rs`
— o formato já cobre tudo o que este lote usa (`Valores::Crescente { min: 2, max: 6 }`, `RegraDaNota::MelhoresN(5)`,
`calculadora: true` já estão em `FORMATOS_OFICIAIS`; a capa já escreve "Calculadora: permitida" e "Valem só as 5
maiores notas" a partir da tabela, em `prova::visao::linhas_da_capa`).

**Quando começar:** o worktree só é criado **depois do merge de `feat/banco-obm-1`** no `main` (onda 5): o passo 1 lê
os auxiliares que aquele lote deixou em `tests/comum/banco.rs` e o `tests/banco_obm_1/main.rs`. Não depende de
`prova-discursiva-tela` (pode começar antes do merge dela, se houver vaga de agente pesado). Antes de começar, o executor
lê `tests/comum/banco.rs`, `tests/banco_obmep_f2_1/main.rs` e `tests/banco_obm_1/main.rs` do `main`; se um nome
diferir deste plano, usa o real e registra no commit.

## Objetivo
`banco/opm-1.json` passa a ter um simulado completo e válido da OPM (`"simulado": "opm"`, 7 questões discursivas de
valores 2, 2, 3, 3, 4, 4 e 6, dificuldade crescente), com cada resposta final, valor de erro e critério conferido por
teste; o banco embutido passa a ter um simulado de cada um dos 5 estilos, e a sala de prova lista o da OPM com 4h30,
calculadora permitida e nota das 5 maiores (máximo 20 de 24 pontos).

## Fora do escopo
- Qualquer arquivo em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, `build.rs` e catálogo (o
  banco embutido lista a pasta sozinho).
- `tests/comum/{mod.rs,aulas.rs,fixtures.rs}` (só se importa deles). `tests/comum/banco.rs`,
  `tests/banco_obmep_f2_1/main.rs` e `tests/banco_obm_1/main.rs` só no passo 1, e só com as extrações listadas lá.
- **Meio ponto.** A OPM corrige com notas parciais; o formato do banco tem `pontos` inteiros (≥ 1) por critério. Por
  isso o número de itens de cada questão sai do valor dela: item com resposta final custa 2 pontos (critério `resposta` +
  uma justificativa), item só de justificativa custa 1. Mudar o formato para frações de ponto não entra aqui.
- Item com resposta de múltipla escolha dentro da discursiva (a tela da onda 5 não o desenha). Item que só pede prova ou
  explicação fica **sem** `resposta`.
- Conteúdo acima do 6º ano: Pitágoras, semelhança, congruência como teoria, raiz, conta com letra. Os fatos de geometria
  que a q2 usa vêm **escritos no enunciado** (como a OPM faz com a definição de congruência). Soluções em palavras e
  números; nada de "x" ou "n" como incógnita.
- Números com 4 ou mais algarismos **nunca** como resposta (o aluno escreveria "1.024" e `Numero::ler` lê o ponto como
  vírgula decimal). Nos dados, escrevê-los sem separador ("3892").

## Lições dos críticos que valem para este lote
1. **Original de verdade:** contexto **e** disposição trocados (personagem, objeto, ordem das frases, o que cada item
   pergunta). **Nenhuma frase da oficial**, nem parafraseada palavra por palavra (D2 do f2-1: "pode mentir em todas…").
   Os itens **não** espelham os da oficial na mesma ordem (D3 do f2-1). Nomes proibidos: os das provas da OPM 2020 a
   2024 (Catriona, Agg, Diego, Rattaggi, Hardy, Braess, Dietrich, Titu, Andreescu, Thābit, Qurra, Quang, Hung, Tran,
   Napoleão, Stebbins, Fischer, Robert, Bobby, James, Petter, Jillette, Shearer, Secker, Robillard, Hannigan, François,
   Esmeralda, Aldovisi), os das listas de `banco-obmep-f2-1.md` e `banco-obm-1.md`, e os dos avatares (Ana, Bruno,
   Clara, de `alunos::ALUNOS_INICIAIS`). Os nomes deste plano (Iara, Olavo, Mirela) já cumprem isso.
2. **Originalidade conferida no PDF e registrada no commit** (D2 do f1-1, D4 do canguru, D9 e D10 do f2-1): nenhum dado
   numérico da questão oficial reaparece **no mesmo papel**, e o commit **diz** também quando a **resposta** coincide
   com a da oficial. O executor baixa cada PDF fora do repositório
   (`curl -sSL -o <pasta temporária>/opmAAAA.pdf "http://opm.mat.br/static/archive/opm_AAAA_1.pdf"`, `pdftotext
   -layout`; o bloco do Nível α é o primeiro do PDF, antes do 2º cabeçalho "OLIMPÍADA PAULISTA"), reconfere cada
   questão (inclusive o que só está na figura) e escreve no corpo do commit uma linha por questão:
   `qN: conferida em OPM AAAA PK; coincidências: <nenhuma | número, papel, por que ficou>`. Nenhum PDF entra no git.
3. **Cenário fisicamente possível** (D1 e D11 do f1-1): o teste prova que **existe** um cenário que cumpre todos os dados
   e que a resposta não muda entre os cenários possíveis.
4. **Força bruta que não perde casos** (D1 do canguru): o teste percorre o espaço **inteiro** e afirma o tamanho do
   espaço percorrido (`assert_eq!(casos, 65536)`, `900`, `81`); laço que corta cedo prova no comentário que o corte não
   perde solução.
5. **Sem leitura alternativa** (D4, D8, D16 do f1-1; D5, D6 do canguru): o enunciado diz em palavras tudo o que a figura
   mostra e define as palavras de dois sentidos ("Definições obrigatórias" de cada questão). A figura nunca é a única
   fonte de um dado.
6. **Gabarito diferente dos dados** do enunciado e **respostas diferentes entre os itens da mesma questão** (D5 do f2-1;
   conferido abaixo, questão a questão).
7. **Valor ligado a erro previsto sai da regra do erro**, calculada no teste; nunca número digitado. A `origem` do erro
   descreve o raciocínio que **produz** aquele valor (D7 do f2-1: a origem levava a outro número).
8. **`reacao` genérica** (até `voz::MAX_CARACTERES_TRECHO` caracteres, sem número nem objeto da questão;
   `confere_reacoes_sem_numero`); `descricao` cita o número concreto. Antes do commit, ler cada `reacao` contra cada
   valor e critério que aponta o erro.
9. **`observacao`** começa com "Só a estrutura:" e descreve a estrutura que a questão **de fato** aproveita: use o texto
   da linha "Referência" de cada questão.
10. **Uma palavra, um sentido**; números são masculinos; frases citadas entre aspas; nada de expoente (`2⁶`).
11. **Solução por item:** cada passo de `solucao` começa com "(a) ", "(b) " ou "(c) ", na ordem; o trecho de cada item com
    resposta cita a resposta dele; passos curtos, para reler no caderno de erros. `ideia`: uma frase.
12. **Personagem e objeto certos em cada trecho** (D1 do f2-1: a solução trocava quem estava onde). **Nenhuma sobra de
    texto ao reescrever** (D11 e D12 do canguru): toda mudança de número, nome, objeto ou id em relação a este plano (ou
    pedida pelo crítico) vai no corpo do commit (antigo, novo, motivo) **e** o termo antigo é procurado:
    `grep -rni "<termo antigo>" banco/opm-1.json crates/olimpic-core/tests/banco_opm_1/` → nada.
13. **Auxiliar não se copia** (D3 do canguru, D4 do f2-1): o que existe em `tests/comum/{aulas,banco}.rs` se importa; o
    que este lote repetiria de `tests/banco_obmep_f2_1/main.rs` ou `tests/banco_obm_1/main.rs` é extraído no passo 1; o
    que é só deste lote e aparece em duas partes fica no `main.rs` do lote.
14. Glifos: só os já usados nas aulas (`confere_glifos`); ângulo com a unidade "graus" por extenso (nada de `°`).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato, `banco::carregar`, `ListaValida`, `conferir_banco`, `listas_da_pasta`, `Estilo::Opm.formato()` (7 questões, `Valores::Crescente { min: 2, max: 6 }`, 270 min, `RegraDaNota::MelhoresN(5)`, `calculadora: true`) | `crates/olimpic-core/src/banco/` | Ler e validar; o validador já confere soma dos critérios = valor, critério `resposta` ⇔ `resposta`, justificativa em todo item, erros usados, valores não decrescentes de 2 a 6 |
| `prova::nota::{maxima, texto_da_nota}` | `src/prova/nota.rs` | Nota máxima do simulado pela regra das 5 maiores (20) sem conta nova |
| `discursiva::ProvaDiscursiva` (responder, entregar, ver a solução, marcar, concluir) | `src/discursiva/mod.rs` | Teste `cinco_maiores_dao_a_nota` com o simulado real |
| `lista_do_banco`, `texto_do_banco`, `id_da_questao` (`opm-1-q01`), `questao_de`, `confere_cobertura_do_banco`, `confere_topicos`, `confere_referencias`, `confere_ineditas`, `confere_glifos`, `confere_reacoes`, `confere_reacoes_sem_numero`, `confere_dificuldade_crescente`, `confere_erros_ligados` | `crates/olimpic-core/tests/comum/banco.rs` | `main.rs` do lote, sem reescrever |
| Discursivos: `itens`, `passos_do_item`, `confere_solucao_por_item`, `item_como_pergunta`, `confere_item_numerico`, `confere_resposta_fora_dos_dados`, `CriterioEsperado`, `confere_criterios` | `tests/comum/banco.rs` (onda 4) | Cada item numérico, cada lista de critérios, a solução por item |
| O que `banco-obm-1` extraiu na onda 5 (no plano: `questao_do_banco`, `confere_simulado_discursivo`, `confere_rubrica`) | `tests/comum/banco.rs` (onda 5) | Usar o que couber; o que não couber na OPM (itens por questão variáveis) é generalizado no passo 1 |
| `Fr`, `inteiro`, `so_um`, `combinacoes`, `permutacoes`, `ErroLigado`, `cita`, `confere_enunciado` | `tests/comum/aulas.rs` | Contas exatas (q1, q6 em `Fr`), contagens (q5), conferência do enunciado |
| `catalogo::{PASTA_BANCO, mapa_curricular, banco}` | `src/catalogo.rs` | Achar o arquivo e todas as listas; amostra do tópico; o banco embutido |

## Arquivos (lista fechada)
- `banco/opm-1.json` (novo)
- `crates/olimpic-core/tests/banco_opm_1/main.rs`, `parte1.rs` (q1–q4), `parte2.rs` (q5–q7) (novos)
- Condicional (passo 1): `crates/olimpic-core/tests/comum/banco.rs`, `crates/olimpic-core/tests/banco_obmep_f2_1/main.rs`
  e `crates/olimpic-core/tests/banco_obm_1/main.rs` (só troca de corpo local por chamada à função extraída; nenhuma
  regra muda; `parteN.rs` desses lotes não mudam)

Nada em `src/`, `crates/olimpic-app/`, `tests/comum/{mod.rs,aulas.rs,fixtures.rs}`, `banco/LEIA-ME.md`, outros
`banco/*.json`.

## Passos

1. **Extrair o que o 3º lote discursivo repetiria** — arquivos (condicionais): `tests/comum/banco.rs`,
   `tests/banco_obmep_f2_1/main.rs`, `tests/banco_obm_1/main.rs`.
   - Regra: cada função ou corpo de teste abaixo que exista **local** em `banco_obmep_f2_1/main.rs` **ou** em
     `banco_obm_1/main.rs` e que este lote usaria vira função de `tests/comum/banco.rs` (com doc), e os lotes que a
     tinham passam a chamá-la (2º ou 3º uso, `CLAUDE.md` "Não repetir"). O que já estiver em `comum` só se importa.
     1. corpo de `banco_confere_com_o_mapa` (todas as listas de `listas_da_pasta(PASTA_BANCO)`, a do lote entre elas,
        `conferir_banco` vazio) → `pub fn confere_banco_inteiro(id: &str)`;
     2. corpo de `cobre_as_N_questoes` (cobertura + ordem dos ids) → `pub fn confere_questoes_em_ordem(lista: &Lista,
        ids: &[&str])`;
     3. `confere_rubrica(n, a, b, c)` do f2-1 (critérios dos três itens fixos) e o que o obm-1 tiver de igual →
        `pub fn confere_criterios_da_questao(q: &Questao, itens: &[(&str, &[CriterioEsperado])])`: os ids dos itens são
        exatamente os da tabela, na ordem, e cada item tem exatamente aqueles critérios (`confere_criterios`). A OPM
        precisa disso porque tem 1, 2 ou 3 itens por questão;
     4. `confere_solucao(n, item, contas)` do f2-1 (a solução do item cita cada conta) → `pub fn
        confere_solucao_cita(q: &Questao, item: &str, contas: &[String])`;
     5. se o obm-1 extraiu `confere_simulado_discursivo(lista, estilo, itens_por_questao: usize)`, ela **não** é
        mudada: o número de itens por questão da OPM é dado do lote e fica no teste `itens_e_rubrica_do_lote` (passo 3);
        este lote chama só a parte que serve (estilo, número de questões e valores do formato) se ela existir separada,
        senão confere localmente com `formato()` (nada digitado).
   - Se um caso não existir em nenhum dos dois lotes (ex.: o obm-1 já o extraiu com outro nome), o lote usa o que existe;
     o executor relata no commit quais foram extraídos, com o nome real.
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f2_1` e `--test banco_obm_1` → o mesmo número de testes de
     antes (16 e o número do `main`), todos passando. `grep -rn "fn confere_banco_inteiro\|fn
     confere_questoes_em_ordem\|fn confere_criterios_da_questao\|fn confere_solucao_cita" crates/olimpic-core/tests` → só
     `tests/comum/banco.rs`. Sem o passo, o `main.rs` deste lote teria a 3ª cópia (o crítico cobra em `engines`, como o
     D3 do canguru e o D4 do f2-1).

2. **As 7 questões** — arquivo: `banco/opm-1.json`. Lista `id` `opm-1`, `titulo` "Simulado 1 — OPM, 6º e 7º anos",
   `simulado` `opm`; questões `opm-1-q01` … `opm-1-q07` (formato de `id_da_questao`), `estilo` `opm`, `valor` da tabela
   "Distribuição", referência com `id` `ref`, `prova` `OPM`, `nivel` `Categoria do 6º ano`, **sem** `fase`, `ano` e
   `questao` da tabela. Itens `a`, `b`, `c` (o enunciado do item **sem** o rótulo: a tela escreve "a)"). Critérios com id
   `<item>-<nome>` e **1 ponto cada**. Resposta numérica com `unidade` onde a questão diz (`pontos`, `graus`, `m²`,
   `m`), sem tolerância. A seção "Questões" é a fonte.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, nome = id, ids entre
     listas) e os do passo 3.

3. **Testes do lote** — arquivos: `tests/banco_opm_1/main.rs`, `parte1.rs`, `parte2.rs`.
   - `main.rs` (doc no topo: o que o lote prova; `#[path = "../comum/mod.rs"] mod comum;`; `mod parte1; mod parte2;`;
     `const ID: &str = "opm-1";`; `pub const R`/`J` para os tipos de critério, se o `comum` não os tiver), testes gerais:
     - `lista_e_simulado_oficial`: `simulado == Some(Estilo::Opm)`; número de questões = `formato().questoes`; todas
       discursivas e do estilo; `formato().valores.conferir_simulado(&valores) == Ok(())`; `valores == [2, 2, 3, 3, 4,
       4, 6]` (a escolha do lote, a sequência da capa de 2024); `formato().calculadora`; `nota::maxima(formato().nota,
       &valores, false)` dá `"20"` (5 maiores) e a soma dos valores é 24.
     - `cobre_as_7_questoes` (`confere_questoes_em_ordem` com `id_da_questao(ID, 1..=7)`).
     - `topicos_seguem_a_tabela` (`confere_topicos` com a tabela "Distribuição" e a ordem das posições).
     - `referencias_da_amostra_e_ineditas` (`confere_referencias` + `confere_ineditas`).
     - `dificuldade_crescente` (`confere_dificuldade_crescente`: números de referência 2, 2, 3, 4, 6, 6, 7).
     - `itens_e_rubrica_do_lote`: itens por questão `[["a"], ["a"], ["a","b"], ["a","b"], ["a","b"], ["a","b"],
       ["a","b","c"]]`; todo critério vale 1; item com `resposta` tem exatamente 2 critérios (um `resposta`, um
       `justificativa`); item sem `resposta` tem exatamente 1 (`justificativa`); 11 itens com `resposta` e os sem
       resposta são `["opm-1-q03/b", "opm-1-q04/b"]`.
     - `solucao_por_item` (`confere_solucao_por_item`).
     - `glifos_das_aulas` (`confere_glifos`), `reacoes_curtas_e_genericas` (`confere_reacoes` +
       `confere_reacoes_sem_numero`).
     - `banco_confere_com_o_mapa` (`confere_banco_inteiro(ID)`).
     - `cinco_maiores_dao_a_nota` (a regra que a OPM tem e as outras provas não, com o simulado real): abre
       `ProvaDiscursiva::simulado(&lista_do_banco(ID))`; (i) responde cada item numérico com o `valor` do gabarito,
       entrega, vê todas as soluções, marca todo critério de justificativa como cumprido, conclui → nota `"20"` de
       `"20"`; (ii) o mesmo deixando q01 e q02 em branco e sem marcar → `"20"` (3 + 3 + 4 + 4 + 6); (iii) o mesmo
       deixando só a q07 em branco → `"16"` (4 + 4 + 3 + 3 + 2). Os nomes reais dos métodos são os de
       `src/discursiva/mod.rs` no `main`.
   - `parteN.rs`: um `#[test]` por questão: `q1_desafio_da_gincana`, `q2_angulo_no_quadrado`, `q3_pesos_completos`,
     `q4_tabuleiro_sem_uma_casa` (parte1), `q5_pecas_compridas`, `q6_terreno_com_cercas`, `q7_teimosia_dos_numeros`
     (parte2). Cada teste guarda os **dados** (constantes), percorre o espaço inteiro (lição 4) provando que o cenário
     existe e que cada resposta é a única, refaz cada resposta por um segundo caminho (coluna "Teste"), calcula cada
     valor de erro pela regra do erro e chama `confere_item_numerico` (itens com resposta), `confere_resposta_fora_dos_dados`
     e `confere_criterios_da_questao`. Figura de dados (q4) é lida do JSON e conferida contra os dados.
   - Teste: `cargo test -p olimpic-core --test banco_opm_1` → 18 passed (11 gerais + 7).

4. **Conferência final antes do commit** — sem arquivo novo.
   - Para cada questão: abrir o PDF da referência e escrever a linha da lição 2 no corpo do commit; ler cada `reacao`
     contra cada valor e critério que a aponta (lição 8); rodar o `grep` da lição 12 para cada termo trocado.
   - Teste: os comandos do "Aceite".

## Distribuição de tópicos (conferida por `topicos_seguem_a_tabela`)
Base: as 35 questões da OPM (Nível α) na amostra do mapa (2020 a 2024; coluna "OPM" da tabela (b) de
`docs/mapa-curricular.md`), × 0,2 (7 de 35), maior resto. `figuras-e-angulos` (1,0) tem 1 vaga inteira;
`razao-e-proporcao` (0,8) e `multiplos-e-divisores` (0,6) levam os dois maiores restos. Sobram 4 vagas para **nove**
tópicos empatados em 0,4. Desempate, nesta ordem: (1) fica fora o tópico sem questão da OPM inédita nas aulas
(`principio-multiplicativo`: 2020 Q3 e Q5 são de `escolhas-em-etapas` e `restricoes-primeiro`; `porcentagem`: 2021 Q2 e
2023 Q5 são de `porcentagem`), a mesma regra do canguru-1 e do obm-1; (2) entre os restantes, o maior **peso geral**
(tabela (c) do mapa): `quebra-cabecas-visuais` 8,8%, `contagem-por-listagem` 6,8%, `sistema-decimal-e-algarismos`
6,2%, `areas-por-decomposicao` 4,4% (ficam fora `divisao-e-restos` 4,0%, `fracoes` 2,8%, `tabelas-graficos-e-media`
2,4%).

| Posição | Tópico | Amostra OPM | × 0,2 | Valor | Itens | Referência (inédita nas aulas) |
|---|---|---|---|---|---|---|
| 1 | `razao-e-proporcao` | 4 | 0,8 | 2 | a | OPM 2022 P2 |
| 2 | `figuras-e-angulos` | 5 | 1,0 | 2 | a | OPM 2024 P2 |
| 3 | `multiplos-e-divisores` | 3 | 0,6 | 3 | a, b | OPM 2024 P3 |
| 4 | `quebra-cabecas-visuais` | 2 | 0,4 | 3 | a, b | OPM 2024 P4 |
| 5 | `contagem-por-listagem` | 2 | 0,4 | 4 | a, b | OPM 2023 P6 |
| 6 | `areas-por-decomposicao` | 2 | 0,4 | 4 | a, b | OPM 2020 P6 |
| 7 | `sistema-decimal-e-algarismos` | 2 | 0,4 | 6 | a, b, c | OPM 2022 P7 |
| | **Total** | 35 | | **24** | **13** | |

Referências da OPM usadas nas aulas (conferido em 2026-12-08, não usar): 2020 P1, P2, P3, P5; 2021 P2, P3, P7; 2022 P1,
P4, P6; 2023 P1, P2, P3, P5; 2024 P1, P5. Valores: a sequência da capa de 2024 (2, 2, 3, 3, 4, 4, 6), dentro da faixa
observada (`Valores::Crescente`). Números de referência 2, 2, 3, 4, 6, 6, 7 (não decrescem).

## Questões
Rubrica (todas): **todo critério vale 1 ponto**; item com resposta final = critério `<item>-resposta` + uma
justificativa (2 pontos); item só de justificativa = 1 critério (1 ponto). Notação: `resp` = resposta final; `erros` =
valores errados previstos (`resposta.numerica.erros`) com o id e a regra; critérios `id [erro]`. Enunciado, solução,
ideia e `descricao`/`origem`/`reacao` dos erros o executor escreve, pelas lições; o `tipo` sugerido de cada erro vem entre
parênteses e pode mudar com justificativa no commit. Todas as contas abaixo foram refeitas pelo planejador (força bruta
em Python) em 2026-12-08.

### q1 — `razao-e-proporcao` — ref. OPM 2022 P2 — valor 2
- **Referência (observacao):** "Só a estrutura: uma cotação escrita como 'a para b' diz quanto se ganha para cada b
  apostados, e quem acerta recebe de volta o que apostou mais o prêmio proporcional; calcular o total recebido."
- **Dados:** na gincana da escola, uma equipe pode arriscar pontos num desafio. A organizadora anuncia o desafio como
  **"7 para 3"**: para cada **3** pontos arriscados, a equipe que vence ganha **7** pontos de prêmio e ainda recebe de
  volta os 3 pontos arriscados. A equipe Laranja arrisca **21** pontos e vence o desafio. (Nada de apostas com dinheiro:
  é gincana, com pontos.)
- **(a)** Quantos pontos a equipe Laranja recebe ao todo? — `resp` 70, `unidade` `pontos`; `erros` 49 `e-so-o-premio`
  (21 × 7 ÷ 3: esquece os pontos arriscados que voltam) (leitura), 30 `e-inverte-a-cotacao` (21 + 21 × 3 ÷ 7: lê "3 de
  prêmio para cada 7") (conceito). Critérios: `a-resposta`, `a-proporcao [e-inverte-a-cotacao]` (21 são 7 grupos de 3;
  cada grupo rende 7 de prêmio, 49, e os 21 voltam: 70).
- **Definições obrigatórias:** "7 para 3" (a definição acima, com as palavras "prêmio" e "de volta"); "ao todo" =
  prêmio + pontos arriscados.
- **Teste:** regra do total com `Fr` (`arriscado + arriscado × 7/3`) → 70; existe (21 é múltiplo de 3, prêmio inteiro);
  2º caminho: 7 grupos × (3 + 7). Erros pelas regras.
- **Números da oficial evitados:** 9/2, 750/1, 100, 2 → 11, dado de 6 faces, 5/1, 4/2, 2/1, 0,65; 2,30; 4,50. Aqui 7, 3,
  21.
- **Gabarito × dados:** dados 7, 3, 21; resposta 70.

### q2 — `figuras-e-angulos` — ref. OPM 2024 P2 — valor 2
- **Referência:** "Só a estrutura: dentro de um quadrado, dois triângulos retângulos iguais, um girado em relação ao
  outro; por serem iguais, o ângulo entre os dois lados maiores é reto e o triângulo formado tem dois lados iguais, o
  que dá o ângulo pedido."
- **Dados:** quadrado ABCD de lado **7 cm** (A embaixo à esquerda, B embaixo à direita, C em cima à direita, D em cima à
  esquerda). P fica no lado AD, com AP = **5 cm**; R fica no lado AB, com AR = **2 cm**; Q fica no lado BC, com BQ =
  **2 cm**. Traçam-se os segmentos PR, RQ e PQ. O enunciado dá três fatos (no estilo da OPM, que escreve a definição de
  que precisa): (1) a soma dos ângulos de um triângulo é 180 graus; (2) dois triângulos retângulos cujos lados em volta
  do ângulo reto medem o mesmo são iguais: têm os mesmos ângulos e o terceiro lado igual; (3) num triângulo com dois
  lados iguais, os ângulos opostos a esses lados são iguais. Figura (do executor, até 40 colunas): o quadrado com A, B,
  C, D, P, R, Q e os três segmentos.
- **(a)** Quanto mede o ângulo RPQ? — `resp` 45, `unidade` `graus`; `erros` 90 `e-para-no-angulo-reto` (responde o
  ângulo PRQ) (estratégia), 60 `e-divide-por-tres` (180 ÷ 3: acha que os três ângulos de PRQ são iguais) (conceito).
  Critérios: `a-resposta`, `a-angulo-reto [e-para-no-angulo-reto]` (PAR e RBQ são iguais, pois AP = RB = 5 e AR = BQ =
  2; os ângulos ARP e BRQ somam 90, então PRQ = 90; PR = RQ, e os dois ângulos que sobram somam 90 e são iguais: 45).
- **Definições obrigatórias:** a posição dos quatro vértices; "ângulo RPQ" = o ângulo com vértice em P entre PR e PQ;
  RB = 7 − 2 dito no enunciado ou deixado ao aluno (o teste confere que 5 sai dos dados).
- **Teste:** coordenadas inteiras A (0, 0), B (7, 0), C (7, 7), D (0, 7), P (0, 5), R (2, 0), Q (7, 2); P, R, Q nos
  lados certos; os catetos de PAR (5, 2) e de RBQ (5, 2) iguais; produto escalar de RP e RQ = 0 (reto) e quadrados dos
  comprimentos iguais (29 e 29, sem raiz) → triângulo retângulo com dois lados iguais → 45; 2º caminho: em P, o
  produto escalar de PR e PQ é igual ao módulo do produto vetorial (29 e 29), ou seja, o ângulo tem "subida igual ao
  avanço" (45). Erros pelas regras. A figura tem os 7 pontos nomeados e nenhuma linha passa de 40 colunas.
- **Números da oficial evitados:** a oficial não tem números (lados a e b, três quadrados). A resposta 45 provavelmente
  coincide com a da oficial (é a consequência da estrutura): o executor confere e **registra no commit** (lição 2).
- **Gabarito × dados:** dados 7, 5, 2, 2 (e 180 e 90 dos fatos); resposta 45.

### q3 — `multiplos-e-divisores` — ref. OPM 2024 P3 — valor 3
- **Referência:** "Só a estrutura: um número tem uma propriedade quando todos os números de 1 até ele são somas de
  divisores dele, distintos; testar a propriedade pela definição em vários números e mostrar que um número a tem."
- **Dados:** Iara tem uma balança de dois pratos. Para cada número n, ela usa um jogo de pesos com **um** peso de cada
  divisor de n, em gramas (para n = 6: pesos de 1, 2, 3 e 6 g). A mercadoria vai num prato e os pesos, só no outro.
  O número n é **completo** quando, com o seu jogo, Iara equilibra **toda** massa inteira de 1 g até n g. Exemplos do
  enunciado: 6 é completo (1, 2, 3, 4 = 1 + 3, 5 = 2 + 3, 6); 9 não é (pesos 1, 3 e 9: não há como fazer 2 g).
- **(a)** Quantos números de **2 a 20** são completos? — `resp` 8; `erros` 10 `e-todo-par-serve` (conta os 10 pares de 2 a
  20) (verificação), 4 `e-so-potencias-de-dois` (só 2, 4, 8 e 16) (estratégia). Critérios: `a-resposta`, `a-testes
  [e-todo-par-serve]` (os ímpares não fazem 2 g; 10 e 14 não fazem 4 g, pois 10 tem 1, 2, 5, 10 e 14 tem 1, 2, 7, 14;
  os completos são 2, 4, 6, 8, 12, 16, 18 e 20).
- **(b)** Mostre que **64** é completo. — **sem** `resposta`. Critérios: `b-dobros [e-so-alguns-exemplos]` (os pesos são 1,
  2, 4, 8, 16, 32 e 64; toda massa de 1 a 63 se forma escolhendo, do maior peso para o menor, cada peso que ainda cabe,
  e 64 é um peso; vale para todas as massas, não só para alguns exemplos) (estratégia).
- **Definições obrigatórias:** "divisor"; "um peso de cada"; "pesos só num prato"; "massa inteira de 1 g até n g".
- **Teste:** somas de subconjuntos dos divisores de cada n de 2 a 20 (`assert_eq!` de 19 números percorridos) → os 8;
  2º caminho: para cada n, a menor massa que falta (o "primeiro buraco") e a lista dos que não têm buraco; (b) as somas
  dos 7 pesos de 64 cobrem 1 a 127 (2 elevado a 7 subconjuntos, `assert_eq!(128, ...)`) e, por isso, 1 a 64; 2º
  caminho: o método guloso do critério dá cada massa de 1 a 64. Erros: contagem dos pares; contagem das potências de 2.
- **Números da oficial evitados:** 12, 30, 102, 2024, 17, 198, 3030, 28, 26, 42, 72 e σ. O 12 aparece entre os completos
  de (a) (é um número contado, não um dado): registrar. Os itens não seguem os da oficial (lá: ímpar prático, 30, 102,
  2024 pela caracterização, múltiplo de 17).
- **Gabarito × dados:** dados 2, 20, 64, 6, 9 (e 1, 2, 3); resposta 8.

### q4 — `quebra-cabecas-visuais` — ref. OPM 2024 P4 — valor 3
- **Referência:** "Só a estrutura: numerar as casas de uma figura de modo que toda peça, onde quer que caia, cubra uma
  soma com o mesmo resto; comparar com a soma de todas as casas para provar que a figura não pode ser coberta."
- **Dados:** um tabuleiro 4 × 4 de casas, **sem a casa da linha 1, coluna 2**. As linhas são numeradas de 1 a 4 de cima
  para baixo e as colunas de 1 a 4 da esquerda para a direita; em cada casa está escrito **linha + coluna** (figura,
  `+---+` com os números e um `X` na casa tirada; 17 colunas). Peças **1 × 3** cobrem 3 casas seguidas numa linha ou
  numa coluna.
- **(a)** Qual é a soma de todos os números escritos na figura? — `resp` 77; `erros` 80 `e-esquece-a-casa-tirada` (soma do
  4 × 4 inteiro) (leitura). Critérios: `a-resposta`, `a-soma [e-esquece-a-casa-tirada]` (cada linha do quadrado inteiro
  soma 4 vezes o número da linha mais 1 + 2 + 3 + 4: 14, 18, 22, 26, total 80; tira-se o 3 da casa que falta: 77).
- **(b)** Mostre que não é possível cobrir a figura com peças 1 × 3, sem sobrepor peças e sem sair da figura. — **sem**
  `resposta`. Critérios: `b-multiplo-de-3 [e-tenta-algumas-coberturas]` (uma peça cobre três números seguidos, cuja
  soma é 3 vezes o do meio, um múltiplo de 3; peças que cobrem a figura somariam um múltiplo de 3, e 77 não é) (estratégia).
- **Definições obrigatórias:** "linha 1 de cima, coluna 1 da esquerda"; "cobrir" = toda casa da figura coberta por
  exatamente uma peça; "peça 1 × 3 deitada ou em pé".
- **Teste:** lê a figura do JSON e confere os 15 números e o `X` contra a regra linha + coluna; enumera **todas** as
  colocações de peças 1 × 3 na figura (`assert_eq!` do número delas) e confere que toda colocação soma múltiplo de 3;
  cobertura exata por busca completa → 0 maneiras; 2º caminho: 77 = 80 − 3 e 77 não é múltiplo de 3. Erro: soma do 4 × 4.
- **Números da oficial evitados:** diamante de tamanho 3 e 5, números de 1 a 11, tetraminós, resto 2 na divisão por 4. O
  "3" do tamanho da peça coincide com o "tamanho 3" do diamante da oficial em outro papel: registrar.
- **Gabarito × dados:** dados 4, 1, 2, 3 (e os números 2 a 8 da figura); resposta 77.

### q5 — `contagem-por-listagem` — ref. OPM 2023 P6 — valor 4
- **Referência:** "Só a estrutura: cobrir um tabuleiro com pecinhas 1 × 1 e peças compridas deitadas ou em pé, que só
  diferem pela posição das compridas; contar as coberturas separando os casos pelo número de peças em cada direção."
- **Dados:** tabuleiro **4 × 4**. Há pecinhas 1 × 1 e peças compridas **1 × 3**, que ficam **deitadas** (3 casas
  seguidas numa linha) ou **em pé** (3 casas seguidas numa coluna); toda casa é coberta por exatamente uma peça e
  nenhuma peça sai do tabuleiro. Duas coberturas são a mesma **maneira** quando as peças compridas estão nas mesmas
  casas (as pecinhas completam do único jeito). Cobrir só com pecinhas também é uma maneira. Figura (opcional, do
  executor): um exemplo com uma deitada e uma em pé.
- **(a)** De quantas maneiras dá para cobrir o tabuleiro sem nenhuma peça comprida em pé? — `resp` 81; `erros` 12
  `e-soma-as-linhas` (3 + 3 + 3 + 3: soma as escolhas das linhas em vez de multiplicar) (conceito), 80
  `e-esquece-a-so-de-pecinhas` (81 − 1) (leitura). Critérios: `a-resposta`, `a-linhas [e-soma-as-linhas]` (cada linha
  tem 3 escolhas, nenhuma deitada, a da esquerda ou a da direita, e as linhas não se atrapalham: 3 × 3 × 3 × 3 = 81).
- **(b)** De quantas maneiras dá para cobrir o tabuleiro usando **exatamente duas** peças compridas? — `resp` 76; `erros`
  120 `e-esquece-as-sobreposicoes` (escolhe 2 das 16 posições sem ver se as peças se cruzam) (verificação), 28
  `e-so-uma-de-cada` (conta só uma deitada com uma em pé) (leitura). Critérios: `b-resposta`, `b-casos
  [e-esquece-as-sobreposicoes]` (duas deitadas: 28 pares de posições menos os 4 da mesma linha = 24; duas em pé: 24;
  uma de cada: 8 × 8 = 64 menos as 36 que se cruzam (uma deitada na linha 1 ou 4 cruza 3 posições em pé; na linha 2
  ou 3, cruza 6; 2 × (3 + 6 + 6 + 3) = 36) = 28; total 76).
- **Definições obrigatórias:** "deitada", "em pé", "maneira", "cobrir"; as 8 posições de deitadas (2 por linha) e as 8
  de em pé ditas no enunciado.
- **Teste:** as 16 posições de peças compridas; percorre os 2 elevado a 16 = 65536 subconjuntos (`assert_eq!`), guarda os
  que não se sobrepõem e conta por (deitadas, em pé): (a) soma dos casos sem em pé = 81 e 2º caminho 3 × 3 × 3 × 3; (b)
  casos com 2 peças = 76 e 2º caminho `combinacoes(8, 2) − 4` duas vezes + (64 − 36), com o 36 contado par a par. Erros:
  4 × 3; 81 − 1; `combinacoes(16, 2)`; 28.
- **Números da oficial evitados:** 5 × 5, peças 1 × 4, h = 3 e v = 1 do exemplo, linhas 2, 3 e 4. Os itens não seguem
  os da oficial (lá: h ≥ 2 e v ≥ 2; h = 1 e v = 1; h = 0; h = 1 e v ≥ 2; total).
- **Gabarito × dados:** dados 4, 1, 3; respostas 81 e 76.

### q6 — `areas-por-decomposicao` — ref. OPM 2020 P6 — valor 4
- **Referência:** "Só a estrutura: um retângulo dividido em quatro retângulos por um corte vertical e um horizontal;
  comparar a soma das áreas de dois retângulos com a dos outros dois, e a diferença aparece como a área de um retângulo
  menor."
- **Dados:** seu Olavo divide terrenos retangulares com duas cercas retas, uma paralela aos lados verticais e outra aos
  horizontais, em quatro retângulos: **de baixo à esquerda**, **de baixo à direita**, **de cima à esquerda** e **de cima
  à direita**. Figura (opcional): o desenho dos quatro retângulos com os nomes.
- **(a)** Um terreno tem **15 m** de largura e **10 m** de altura; a cerca vertical fica a **9 m** do lado esquerdo e a
  horizontal a **7 m** do lado de baixo. Quantos metros quadrados a soma das áreas de baixo à esquerda e de cima à
  direita tem a mais que a soma das áreas de baixo à direita e de cima à esquerda? — `resp` 12, `unidade` `m²`; `erros` 0
  `e-acha-que-sao-iguais` (conceito), 81 `e-so-a-primeira-soma` (63 + 18: responde a primeira soma) (leitura).
  Critérios: `a-resposta`, `a-retangulo [e-acha-que-sao-iguais]` (63 + 18 = 81 e 42 + 27 = 69; a diferença é um retângulo
  de (9 − 6) por (7 − 3): 12).
- **(b)** Outro terreno é um quadrado de **20 m** de lado; a cerca vertical fica a **12 m** do lado esquerdo. A soma das
  áreas de baixo à esquerda e de cima à direita tem **32 m²** a mais que a soma das outras duas. A que distância do lado
  de baixo fica a cerca horizontal? — `resp` 14, `unidade` `m`; `erros` 8 `e-responde-a-diferenca` (dá a diferença das
  alturas, 32 ÷ 4) (leitura), 6 `e-troca-as-partes` (dá a altura da parte de cima) (leitura). Critérios: `b-resposta`,
  `b-alturas [e-responde-a-diferenca]` (como em (a), a diferença é um retângulo de (12 − 8) por (altura de baixo −
  altura de cima); 32 ÷ 4 = 8; duas alturas que somam 20 e diferem 8: 14 e 6; a de baixo é 14).
- **Definições obrigatórias:** os nomes dos quatro retângulos; "a cerca fica a 7 m do lado de baixo" (distância medida
  na vertical); "tem a mais que".
- **Teste:** (a) áreas por multiplicação e diferença; 2º caminho (9 − 6) × (7 − 3); (b) percorre a altura de 0 a 20 m em
  quartos de metro (`Fr`, 81 valores, `assert_eq!`) → só 14 dá 32; a diferença cresce 2 m² a cada quarto de metro
  (constante: fora da grade não há outra solução); 2º caminho 32 ÷ (12 − 8) = 8 e (20 + 8) ÷ 2 = 14. Erros pelas regras.
- **Números da oficial evitados:** a oficial só tem letras (a, b, x, y) e o lema de Titu; nenhum número.
- **Gabarito × dados:** dados 15, 10, 9, 7 (a) e 20, 12, 32 (b); respostas 12 e 14.

### q7 — `sistema-decimal-e-algarismos` — ref. OPM 2022 P7 — valor 6
- **Referência:** "Só a estrutura: trocar um número por uma conta feita com os seus algarismos, repetir até parar e
  contar as trocas; a ordem dos algarismos não muda a conta, o que ajuda a achar e a contar números com muitas trocas."
- **Dados:** Mirela troca um número pelo **produto dos seus algarismos** e repete com o resultado até chegar a um número
  de um algarismo. A **teimosia** do número é quantas trocas ela faz (número de um algarismo tem teimosia 0). Exemplo do
  enunciado: 25 → 10 → 0, teimosia 2 (o zero também é algarismo). A calculadora pode ajudar (a OPM permite).
- **(a)** Qual é a teimosia de **3892**? — `resp` 3; `erros` 4 `e-conta-o-numero-inicial` (conta os números da cadeia,
  3892, 432, 24, 8, em vez das trocas) (leitura), 2 `e-soma-os-algarismos` (troca pela soma: 3892 → 22 → 4) (leitura).
  Critérios: `a-resposta`, `a-cadeia [e-conta-o-numero-inicial]` (3892 → 432 → 24 → 8: três trocas).
- **(b)** Qual é o menor número com teimosia 4? — `resp` 77; `erros` 39 `e-conta-o-numero-inicial` (o menor com cadeia de
  4 números, que tem teimosia 3). Critérios: `b-resposta`, `b-limite` (77 → 49 → 36 → 18 → 8; abaixo de 77 o produto dos
  dois algarismos é no máximo 54, e os números até 54 com teimosia 3 são 39, 47 e 49: 39 e 47 não são produto de dois
  algarismos e 49 = 7 × 7 só vem de 77).
- **(c)** Quantos números de **três algarismos** têm teimosia 5? — `resp` 9; `erros` 6 `e-so-uma-familia` (só as ordens de
  6, 7 e 9) (estratégia), 12 `e-conta-repetidos-como-diferentes` (conta 6 ordens para 6, 8, 8) (execução). Critérios:
  `c-resposta`, `c-produtos [e-conta-repetidos-como-diferentes]` (a 1ª troca tem de dar um número de teimosia 4 que seja
  produto de três algarismos: só 378 = 6 × 7 × 9 e 384 = 6 × 8 × 8; os números são as 6 ordens de 6, 7, 9 e as 3 de 6,
  8, 8: 9).
- **Definições obrigatórias:** "produto dos algarismos"; "troca"; "teimosia" (com o exemplo); "número de três
  algarismos" (o primeiro não é 0).
- **Teste:** função teimosia; (a) pela função e pela cadeia guardada; (b) percorre 10 a 77 → o 1º com teimosia 4 é 77
  (e nenhum de 0 a 76); 2º caminho: a conta do critério (produtos de dois algarismos até 54 contra os de teimosia 3);
  (c) percorre 100 a 999 (`assert_eq!(900, ...)`) → 9 (679, 688, 697, 769, 796, 868, 886, 967, 976); 2º caminho: os
  produtos de três algarismos com teimosia 4 são {378, 384} e as ordens contadas com `permutacoes` (6 + 3). Erros:
  tamanho da cadeia de 3892; teimosia pela soma; o menor com teimosia 3; 6; 6 + 6.
- **Números da oficial evitados:** 7, 49, 97, 130, 10, 13, 94, 79, 31, 301, 3010, 3, 19, 23, 2021, 356, 78999, 977, 973,
  1111111, 129, 133, 188, 1880, 193. Ficam: 49 como passo da cadeia de 77 (outra conta, outro papel) e a resposta 3 de
  (a) (na oficial, 3 é um número testado em (a)); o 10 aparece no exemplo (25 → 10). Registrar as três no commit.
- **Gabarito × dados:** dados 3892, 25, 10, 0, 4, 5 e "três algarismos"; respostas 3, 77 e 9 (diferentes entre si).

## Paralelismo
Roda em paralelo com `caderno-provas` (onda 6), cada um no seu worktree. Arquivos disjuntos: este lote só toca a seção
"Arquivos" (`banco/opm-1.json`, `crates/olimpic-core/tests/banco_opm_1/` e, no passo 1, `tests/comum/banco.rs`,
`tests/banco_obmep_f2_1/main.rs`, `tests/banco_obm_1/main.rs`); `caderno-provas` toca `crates/olimpic-core/src/`,
`crates/olimpic-core/tests/caderno_provas.rs` e `crates/olimpic-app/` (nunca `banco/` nem `tests/comum/banco.rs`).
Nenhum dos dois toca os arquivos da onda 5 enquanto ela roda: este worktree nasce depois do merge de `banco-obm-1`.
Começa quando houver vaga de agente pesado (máximo 2, `CLAUDE.md`).

## Ordem de merge
feat/banco-opm-1 → feat/caderno-provas

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_opm_1` → 18 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f2_1` e `--test banco_obm_1` → mesmo número de testes de antes,
      todos passando.
- [ ] `cargo test -p olimpic-core --test banco` → passa (`banco_do_repositorio_e_valido` com a lista nova).
- [ ] `cargo test -p olimpic-core --test prova_discursiva` → passa (`todo_simulado_discursivo_embutido_abre` abre o
      `opm-1`: 7 questões, nota máxima `"20"`, entregue em branco dá `"0"`).
- [ ] `cargo test -p olimpic-app --test prova_objetiva fontes_tem_glifo_de_todo_o_banco` → passa.
- [ ] `python3 -c "import json;l=json.load(open('banco/opm-1.json'));q=l['questoes'];its=[i for x in q for i in x['gabarito']['discursiva']['itens']];print(l['simulado'],len(q),[x['valor'] for x in q],len(its),sum('resposta' in i for i in its),sum(c['pontos'] for i in its for c in i['criterios']))"`
      → `opm 7 [2, 2, 3, 3, 4, 4, 6] 13 11 24`.
- [ ] `python3 -c "import json;l=json.load(open('banco/opm-1.json'));print(max((len(s) for x in l['questoes'] for s in x.get('figura','').split(chr(10))),default=0))"`
      → no máximo 40.
- [ ] `grep -rn "fn confere_banco_inteiro\|fn confere_questoes_em_ordem\|fn confere_criterios_da_questao\|fn confere_solucao_cita\|fn confere_erros_ligados" crates/olimpic-core/tests`
      → só `tests/comum/banco.rs` (as que o passo 1 extraiu, com o nome real registrado no commit).
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `crates/olimpic-core/src/`,
      `crates/olimpic-app/`, `banco/LEIA-ME.md`.
- [ ] Corpo do commit com a linha de conferência no PDF de cada uma das 7 questões (lição 2, inclusive coincidência de
      resposta) e, para cada termo trocado em relação ao plano, o `grep` da lição 12 vazio.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): refaz cada conta, abre cada questão citada no PDF da OPM (bloco do Nível α), confirma
      estrutura, ausência de cópia (frases e ordem dos itens), cenário possível, leitura única, força bruta sobre o espaço
      inteiro e nível de 6º ano.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Questões de 2 e 3 pontos "magras" (1 ou 2 itens) perto das da OPM, que têm 4 a 8 itens | alta | Consequência dos pontos inteiros (Fora do escopo); o contexto longo e os fatos dados no enunciado mantêm o estilo; registrado no plano para o crítico |
| Número ou frase da oficial no mesmo papel | média | Lista por questão acima; conferência no PDF registrada no commit, inclusive a resposta (D10 do f2-1) |
| q2 exigir geometria acima do 6º ano | média | Os três fatos vêm escritos no enunciado; a solução só soma ângulos e usa os fatos dados; o teste prova o 45 sem raiz |
| q7 (b) e (c) longas sem calculadora | média | A OPM permite calculadora (a capa diz); o enunciado lembra; os critérios pedem a ideia (produtos de três algarismos), não a lista de 900 contas |
| Força bruta que corta cedo e perde casos | média | Lição 4: espaço inteiro e `assert_eq!` do tamanho em cada teste (65536, 900, 81, 19) |
| Leitura dupla ("completo", "maneira", "teimosia", "tem a mais") | média | "Definições obrigatórias" em cada questão; a figura da q4 é conferida contra a regra |
| Auxiliar do f2-1 ou do obm-1 repetido neste lote | média | Passo 1 (3º uso) e o `grep` do aceite |
| Nome real dos auxiliares da onda 5 diferente do plano | média | O executor lê o `main` antes e usa o nome real, registrado no commit |
| Conflito com `caderno-provas` | baixa | Listas disjuntas; este lote entra primeiro |

## Ressalvas pendentes afetadas
Nenhuma. (O passo 1 evita a 3ª cópia de auxiliares discursivos; não toca `voz.rs`, `caderno.rs`, `curriculo/` nem os
testes das aulas.)
