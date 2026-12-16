# Plano-mestre: banco-e-simulados (item 12)

**Item do roadmap:** 12 — Banco de problemas e simulados: questões originais no estilo de cada prova (1ª fase com
múltipla escolha e relógio; 2ª fase discursiva com correção por etapas e solução comentada); simulados completos com o
tempo oficial.
**Tipo de entrega:** vários (cada feature declara o seu; ver a tabela "Features")   **Data:** 2026-12-07

Este arquivo **não é uma feature**. Ele divide o item 12 (esforço G) em features pequenas, fixa a ordem, o paralelismo e
o tipo de crítico de cada uma, e guarda o que vale para todos os lotes de conteúdo. Cada feature tem o seu plano em
`docs/planos/<feature>.md`, escrito pelo planejador antes de executar. O primeiro é `docs/planos/banco-formato.md`.

## Objetivo
O aluno treina em **condição de prova**: abre um simulado completo de OBMEP N1 (1ª ou 2ª fase), Canguru E, OBM N1 ou
OPM, com o número de questões, o tempo e a regra de nota oficiais; responde à 1ª fase em múltipla escolha com relógio;
na 2ª fase resolve no papel e é corrigido **por etapas**, com a solução comentada; e toda questão errada vai para o
caderno de erros com o diagnóstico.

## Fora do escopo (do item 12 inteiro)
- Trilha, domínio por tópico, revisão espaçada do caderno e **painel de prontidão por prova**: item 13. O item 12 só
  guarda os resultados dos simulados de um jeito que o item 13 possa ler.
- Vários alunos e visão do professor ou responsável (correção humana da 2ª fase): item 14.
- Correção de texto livre por LLM ou por reconhecimento de escrita. A correção discursiva é por critérios (ver
  "Correção da 2ª fase sem LLM").
- Imagens (PNG/SVG) nas questões. Figura só como texto monoespaçado (campo `figura`); questão do Canguru que só existe
  com desenho elaborado não entra.
- Copiar enunciado oficial. Toda questão é original e cita a questão real que a inspirou (só a estrutura), como as aulas.

## Formato oficial das provas (pesquisado em 2026-12-07)

Estes números viram constantes do core (`banco::FORMATOS_OFICIAIS`, feature 1), com a fonte no doc de cada uma.

| Estilo (`estilo`) | Prova | Questões | Tipo | Tempo | Valor de cada questão | Nota | Fonte |
|---|---|---|---|---|---|---|---|
| `obmep-f1` | OBMEP Nível 1, 1ª fase | 20 | múltipla escolha, A a E, uma certa | 2h30 (150 min) | 1 ponto | soma (máx. 20) | Regulamento da 21ª OBMEP 2026, itens 4.1.1 e 4.2.2 (`https://www.obmep.org.br/regulamento.htm`); capa das provas N1 de 2009, 2012, 2019, 2022, 2024 e 2025: "A duração da prova é de 2 horas e 30 minutos" |
| `obmep-f2` | OBMEP Nível 1, 2ª fase | 6 | discursiva, com itens (a), (b), (c); "respostas sem justificativa não serão consideradas" | 3h (180 min) | até 20 pontos | soma (máx. 120) | Regulamento 2026, itens 5.1.1 e 5.2.7; capa da prova N1 da 2ª fase de 2022 |
| `canguru` | Canguru de Matemática Brasil, Nível E | 24 | múltipla escolha, A a E | 1h40 (100 min), duração máxima | 3 (questões 1–8), 4 (9–16), 5 (17–24) | errada, rasurada ou dupla: perde 25% do valor; em branco: 0; soma-se 24 (máx. 120) | Regulamento do Canguru, itens 6.3, 6.4, 6.8 e 6.9 (`https://www.cangurudematematicabrasil.com.br/pt-br/o-concurso/regulamento`); faixas 8/8/8 conferidas nos PDFs de `provas/` (2021 a 2026) |
| `obm` | OBM Nível 1, fase única | 5 | discursiva | 4h30 (270 min) | 50 pontos | soma (máx. 250) | Regulamento da 48ª OBM, itens 6.1.1 e 9.1.1 (`https://www.obm.org.br/content/uploads/2026/03/Regulamento_48_OBM.pdf`) |
| `opm` | OPM, Nível α (6º e 7º anos), fase única | 7, das quais o aluno resolve 5 | discursiva, itens encadeados | 4h30 (270 min) | de 2 a 6 pontos, crescente ao longo da prova | soma das **5 maiores** notas, parciais inclusive; **calculadora sem internet permitida** | Capa das provas de 2020, 2021, 2022 e 2024 (`http://opm.mat.br/static/archive/opm_AAAA_1.pdf`): valores 2,3,3,3,3,4,4 / 2,2,3,3,3,4,5 / 2,3,3,3,3,4,5 / 2,2,3,3,4,4,6 |

**Suposições explícitas** (ficam no doc da constante e no `banco/LEIA-ME.md`):
- OPM: o regulamento não foi lido (a página `opm.mat.br/regulamento` não responde); vale o que dizem as capas de 4
  edições. A faixa "2 a 6, não decrescente" é a observada, e não uma regra publicada.
- OBMEP 2ª fase: o regulamento diz "até 20 pontos"; o simulado usa 20 em cada questão.
- Canguru: a nota do simulado segue o regulamento (desconto de 25% e mais 24). A "rasurada ou dupla" não existe no app
  (só se marca uma alternativa), então só a errada perde pontos.
- Tempo especial (alunos com deficiência: OBMEP 1ª fase 3h30, 2ª fase 4h) fica fora; pode virar opção depois.

## Correção da 2ª fase sem LLM (proposta; ver DECISÃO 1)

Cada questão discursiva tem **itens**, e cada item tem **critérios de correção** com pontos (o nome é o da OBM:
"critérios de correção"). A soma dos critérios é o valor oficial da questão (20 na OBMEP, 50 na OBM, de 2 a 6 na OPM).
Há dois tipos de critério:
- `resposta`: a resposta final do item (número ou alternativa), conferida **automaticamente** com o mesmo código das
  aulas (`RespostaNumerica::aceita`, `avaliacao::ler_resposta_numerica`). O aluno digita o número; o ponto vem sozinho.
- `justificativa`: uma etapa do raciocínio ("mostra que a diferença das idades não muda", "conclui que 7 é o único
  caso"). O aluno resolve no papel (ou no quadro de rascunho), lê a **solução comentada** e marca, critério a critério,
  o que a sua solução tem (**autoavaliação guiada**). Todo item tem ao menos um critério de justificativa, como na
  OBMEP ("respostas sem justificativa não serão consideradas").

Um critério pode apontar um erro previsto (`erro`): se o aluno não o cumpriu, o caderno de erros recebe aquele
diagnóstico. O formato da feature 1 serve às duas leituras da decisão (com ou sem autoavaliação), então ela não espera a
decisão.

## Features

Ondas: cada onda roda junto (no máximo 2 agentes pesados, `CLAUDE.md`) e só começa depois do merge da anterior. O
nome do lote de conteúdo é `banco-<estilo>-<n>`; o arquivo é `banco/<estilo>-<n>.json`; a pasta de teste é
`crates/olimpic-core/tests/banco_<estilo_>_<n>/` (`-` vira `_`).

| Onda | Feature | Tipo (rubrica do crítico) | O que entrega | Arquivos (lista fechada no plano de cada uma) |
|---|---|---|---|---|
| 1 | `banco-formato` | codigo | Formato JSON do banco (listas e simulados), tabela dos formatos oficiais, validador com fixtures, conferência cruzada com o mapa curricular; extrai as peças de validação que viram 3ª cópia | `crates/olimpic-core/src/{validacao.rs,lib.rs,catalogo.rs}`, `src/aula/{validar.rs,pasta.rs,mod.rs,erro.rs,resposta.rs}`, `src/curriculo/{validar.rs,erro.rs}`, `src/banco/*` (novo), `tests/comum/{mod.rs,fixtures.rs}`, `tests/{formato_aula.rs,curriculo.rs,banco.rs}`, `tests/fixtures/banco/`, `tests/fixtures/banco-invalidas/`, `banco/LEIA-ME.md` |
| 2 | `banco-obmep-f1-1` | conteudo | Simulado 1 da OBMEP 1ª fase: 20 questões objetivas originais, com referência, tópico, erros previstos, solução comentada e ideia-chave; testes que refazem as contas; cria `tests/comum/banco.rs` (auxiliares dos lotes) | `banco/obmep-f1-1.json`, `crates/olimpic-core/tests/banco_obmep_f1_1/`, `crates/olimpic-core/tests/comum/banco.rs`, `crates/olimpic-core/tests/comum/mod.rs` (só `pub mod banco;`) |
| 2 | `prova-objetiva` | codigo | Core da aplicação de prova objetiva: relógio injetado (reusa `relogio::Relogio`), responder, limpar, marcar para revisar, tempo esgotado entrega sozinho, nota pela regra oficial (Canguru exato com `aula::Numero`), resultado por questão e por tópico; treino sorteado por semente (move `teste_aux::Lcg` para `src/sorteio.rs`); banco embutido no binário por `build.rs` (lista `banco/*.json` em ordem de nome, sem lista à mão) e `catalogo::banco()` | `crates/olimpic-core/build.rs` (novo), `src/prova/*` (novo), `src/sorteio.rs` (novo), `src/teste_aux.rs`, `src/catalogo.rs`, `src/lib.rs`, `tests/prova_objetiva.rs`, `tests/fixtures/banco-embutido/` |
| 3 | `banco-canguru-1` | conteudo | Simulado 1 do Canguru E: 24 questões (8 de 3, 8 de 4, 8 de 5 pontos), figuras só em texto monoespaçado | `banco/canguru-1.json`, `crates/olimpic-core/tests/banco_canguru_1/` |
| 3 | `prova-objetiva-tela` | ui | Entrada "Provas e simulados" na sala (DECISÃO 4), folha de prova com relógio, grade de questões (respondida, marcada, em branco), teclas 1–5 (reusa `TECLAS_ALTERNATIVAS`), entregar com confirmação, tempo esgotado, resultado com solução comentada e diagnóstico; teste de glifos do banco | `crates/olimpic-app/src/{prova.rs (novo),lib.rs,cena.rs,interacao.rs,tema.rs}`, `crates/olimpic-app/tests/prova_objetiva.rs` |
| 4 | `banco-obmep-f2-1` | conteudo | Simulado 1 da OBMEP 2ª fase: 6 questões discursivas com itens, critérios (soma 20) e solução comentada; auxiliares dos lotes discursivos em `tests/comum/banco.rs` (1º lote discursivo) | `banco/obmep-f2-1.json`, `crates/olimpic-core/tests/banco_obmep_f2_1/`, `tests/comum/banco.rs`, `tests/banco_obmep_f1_1/main.rs` (ver `docs/planos/banco-obmep-f2-1.md`) |
| 4 | `prova-discursiva` | codigo | Core da correção por etapas, **sem relógio**: respostas dos itens conferidas sozinhas, critérios de justificativa marcados pelo aluno depois de ver a solução, nota por questão e total (soma; OPM: 5 maiores), erros dos critérios não cumpridos | `crates/olimpic-core/src/discursiva/*` (novo; fora de `src/prova/mod.rs`, que a onda 3 edita), `src/{lib.rs,avaliacao.rs,teste_aux.rs}`, `src/aula/tipos.rs`, `src/banco/tipos.rs`, `src/prova/{nota.rs,resultado.rs}`, `tests/prova_discursiva.rs` (ver `docs/planos/prova-discursiva.md`) |
| 5 | `banco-obm-1` | conteudo | Simulado 1 da OBM N1: 5 problemas (50 pontos cada) | `banco/obm-1.json`, `crates/olimpic-core/tests/banco_obm_1/` |
| 5 | `prova-discursiva-tela` | ui (com parte `codigo` no core) | Folha da 2ª fase com relógio; ao entregar: resposta de cada item, solução comentada e autoavaliação critério a critério; nota. No core: extrai o relógio de `Prova` (pausa, tempo esgotado) para `src/prova/tempo.rs` e o usa na folha discursiva (2º uso) | `crates/olimpic-core/src/prova/{tempo.rs (novo),mod.rs}`, `src/discursiva/*`, `crates/olimpic-app/src/{prova_discursiva.rs (novo),prova.rs,lib.rs}`, `crates/olimpic-app/tests/prova_discursiva.rs` |
| 6 | `banco-opm-1` | conteudo | Simulado 1 da OPM: 7 problemas, valores 2, 2, 3, 3, 4, 4, 6 (contam os 5 maiores), calculadora permitida (já na capa); extrai para `tests/comum/banco.rs` o que seria a 3ª cópia dos auxiliares discursivos | `banco/opm-1.json`, `crates/olimpic-core/tests/banco_opm_1/`, condicional `tests/comum/banco.rs`, `tests/banco_{obmep_f2_1,obm_1}/main.rs` (ver `docs/planos/banco-opm-1.md`) |
| 6 | `caderno-provas` | codigo | Caderno de erros com origem (aula, simulado ou treino; `#[serde(default)]` para ler os cadernos v1 já guardados), registro dos erros das provas objetiva e discursiva com o erro previsto da alternativa ou do critério | `crates/olimpic-core/src/caderno.rs` → `src/caderno/{mod.rs,provas.rs}`, `src/{avaliacao.rs,ocupacao.rs}`, `src/curriculo/mod.rs`, `src/motor/{atendimento.rs,regencia.rs}`, `src/prova/{sala.rs,visao.rs}`, `src/discursiva/visao.rs`, `crates/olimpic-app/src/{interacao.rs,persistencia.rs}`, `tests/caderno_provas.rs` (core e app); worktree só depois do merge de `prova-discursiva-tela` (ver `docs/planos/caderno-provas.md`) |
| 7 | `simulados-e-historico` | ui (com parte `codigo` no core) | Tela de escolha: simulados completos (tempo e número oficiais), treino por estilo ou tópico com tempo proporcional; histórico dos resultados guardado no navegador (formato versionado no core, como o caderno) | `crates/olimpic-core/src/historico.rs` (novo), `crates/olimpic-app/src/{simulados.rs (novo),persistencia.rs,lib.rs,prova.rs}`, testes |
| 8+ | `banco-<estilo>-2` (5 lotes) | conteudo | Segunda rodada de simulados (DECISÃO 2), dois lotes por onda | `banco/<estilo>-2.json`, `tests/banco_<estilo_>_2/` |

## Paralelismo e ordem de merge
- **Onda 1 sozinha.** `banco-formato` mexe nos validadores de aula e de currículo e em `tests/comum`; tudo depende dela.
- Ondas 2 a 7: em cada par, os arquivos são disjuntos (coluna "Arquivos"). Lotes de conteúdo só criam `banco/<id>.json`
  e a pasta de teste própria; nunca tocam `src/`, `crates/olimpic-app/`, `tests/comum/` (exceto o 1º lote, que cria
  `tests/comum/banco.rs`, numa onda em que a outra feature não toca `tests/comum`).
- `build.rs` (onda 2) lista a pasta `banco/` sozinho, por isso os lotes **não** editam o catálogo e dois lotes nunca
  conflitam. Antes do merge de `prova-objetiva`, os lotes são lidos do disco pelos testes.
- **Merge sequencial, na ordem da tabela** (dentro da onda, de cima para baixo):
  `feat/banco-formato` → `feat/banco-obmep-f1-1` → `feat/prova-objetiva` → `feat/banco-canguru-1` →
  `feat/prova-objetiva-tela` → `feat/banco-obmep-f2-1` → `feat/prova-discursiva` → `feat/banco-obm-1` →
  `feat/prova-discursiva-tela` → `feat/banco-opm-1` → `feat/caderno-provas` → `feat/simulados-e-historico` →
  lotes `-2`.
- Mudança de infraestrutura pedida por um lote (auxiliar novo em `tests/comum/banco.rs`, regra nova do validador, glifo
  novo): o executor para e devolve; vira feature pequena e sozinha, como no item 11 (`docs/planos/aulas-lotes.md`).
- O orquestrador registra cada feature no `FEITO.md` ("12 — …"); o item 12 sai do `ROADMAP.md` depois de
  `simulados-e-historico` e dos lotes que a DECISÃO 2 fixar.

## O que toda questão do banco precisa ter (procedimento dos lotes)
Os lotes seguem o formato da feature 1 (doc de `crates/olimpic-core/src/banco/mod.rs`) e mais isto, conferido pelos
testes do lote e pelo crítico (`conteudo`):
- **Original**, com `referencia` a uma questão real **da mesma prova** (e da mesma fase, na OBMEP), com `questao`
  preenchida e `observacao` começando com "Só a estrutura:" (mesmo prefixo das aulas). De preferência uma questão da
  amostra do tópico (`docs/mapa-curricular.md`, tabela "(e)"), ou uma evidência do tópico.
- `topico` é um id do mapa curricular. A distribuição de tópicos de um simulado segue a coluna da prova na tabela de
  pesos do mapa (o plano do lote fixa a tabela tópico → nº de questões e o teste confere).
- **Contas conferidas por teste**: o teste do lote guarda os dados de cada questão e **refaz** o gabarito, os valores
  das alternativas erradas a partir da regra de cada erro previsto, e as respostas dos itens discursivos (nada copiado
  do JSON, como em `tests/comum/aulas.rs`).
- Alternativas erradas plausíveis; ao menos 1 erro previsto por questão, apontado por alternativa, valor numérico ou
  critério.
- `solucao`: passos curtos, que o aluno relê dias depois no caderno de erros; `ideia`: a ideia-chave em uma frase
  (metodologia 6.2, item 5).
- Simulado: ordem de dificuldade crescente (no Canguru, as faixas de 3, 4 e 5 pontos; na OPM, valores não decrescentes).
- **Discursivas** (OBMEP 2ª fase, OBM, OPM): cada item com resposta final numérica tem critério `resposta` e erros de
  valor (`resposta.numerica.erros`) calculados pela regra do erro; item que só pede explicação não tem `resposta`. A
  solução comentada é escrita **por item**: cada passo começa com o rótulo do item ("(a) ", "(b) " ...), na ordem, e
  o trecho de cada item cita a resposta dele. O teste do lote confere isso com os auxiliares de `tests/comum/banco.rs`
  (criados por `banco-obmep-f2-1`).
- Glifos: só os já usados nas aulas (`→ × ÷ − = + < > ≤ ≥ ≠ ≈ ² ³ % √`), até a tela (onda 3) ter o teste de glifos do
  banco. Figura: texto monoespaçado de até 40 colunas.

## Aceite verificável (do item inteiro)
- [ ] `cargo test -p olimpic-core --test banco` passa e `banco/` tem ao menos 5 simulados válidos, um por estilo
      (`simulado` = `obmep-f1`, `obmep-f2`, `canguru`, `obm`, `opm`).
- [ ] Na tela de simulados (teste `egui_kittest`), cada simulado mostra o tempo oficial: 2h30, 3h, 1h40, 4h30, 4h30.
- [ ] Um simulado do Canguru com 24 respostas conhecidas dá a nota da regra oficial (teste do core com números fixos).
- [ ] Um simulado discursivo corrigido por critérios dá a nota esperada e manda para o caderno os critérios não cumpridos.
- [ ] `scripts/check.sh` (completo) passa no `main` depois de cada merge.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Volume de conteúdo (62 questões na 1ª rodada, cada uma com contas, erros e solução) atrasa o item | alta | Um simulado por lote, em paralelo com as features de código; DECISÃO 2 fixa a quantidade |
| Canguru depende de figura | alta | Só questões que vivem em texto ou figura monoespaçada; o plano do lote escolhe as referências por isso |
| Autoavaliação permite o aluno "se dar" pontos | média | É treino, não certificação; o resultado diz "nota por autoavaliação" e a visão do responsável (item 14) pode revisar |
| `build.rs` não perceber arquivo novo (relógio do Windows atrás da VM, ver `portao-recompila`) | baixa | `cargo:rerun-if-changed=<pasta banco>` (o cargo varre a pasta) e teste que compara o embutido com a pasta |
| Simulado de 4h30 longo demais para uma sessão | média | DECISÃO 3 (pausa) e treino com tempo proporcional |

## DECISÕES DO USUÁRIO (o orquestrador pergunta antes da onda indicada)
1. **Correção da 2ª fase (antes da onda 4, `prova-discursiva`).** Recomendação: autoavaliação guiada pelos critérios,
   depois de ver a solução comentada, com a resposta final de cada item conferida automaticamente. Alternativa: só a
   resposta final de cada item (100% automática, mas não treina a justificativa, que a OBMEP exige).
2. **Quantidade de simulados (antes da onda 8).** Recomendação: 2 por estilo (10 simulados, 124 questões), em duas
   rodadas; o treino por tópico sorteia desse banco. Mais rodadas, se o usuário quiser, seguem o mesmo procedimento.
3. **Pausa no simulado (antes da onda 2, `prova-objetiva`).** Recomendação: o relógio oficial corre só com a prova
   aberta; "Pausar" é permitido e fica registrado no resultado ("feito com pausa"); recarregar a página perde o
   simulado em andamento (com aviso). Alternativa: sem pausa, fiel à prova.
4. **Entrada no app (antes da onda 3, `prova-objetiva-tela`).** Recomendação: botão "Provas e simulados" na sala, visível
   antes de o aluno sentar; abre a "sala de prova" (tela própria com a folha e o relógio; o professor vira fiscal) e tem
   "Voltar à sala". A navegação geral fica para o item 13.

## Decisões tomadas pelo orquestrador (2026-12-07)

O usuário autorizou seguir até o fim sem perguntar. As quatro DECISÕES DO USUÁRIO acima ficam com a recomendação do
planejador, e podem ser revistas pelo usuário antes da onda correspondente:

1. 2ª fase sem LLM: autoavaliação guiada pelos critérios de correção, depois de ver a solução comentada; a resposta
   final de cada item é conferida sozinha.
2. Simulados: 2 por estilo (10 simulados, 124 questões).
3. Pausa no simulado: permitida e registrada no resultado; recarregar a página perde a prova em andamento.
4. Entrada: botão "Provas e simulados" na sala, que abre uma sala de prova própria com "Voltar à sala".
