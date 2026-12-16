# Plano-mestre: trilha-dominio-revisao (item 13)

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada: sequência de aulas pelo mapa, domínio por tópico (não
avança sem os itens de saída), revisão do caderno de erros com +1 dia, +1 semana e +1 mês, painel de prontidão por
prova.
**Tipo de entrega:** vários (cada feature declara o seu; ver "Features")   **Data:** 2026-12-08

Este arquivo **não é uma feature**. Ele divide o item 13 (esforço M) em cinco features, fixa as regras comuns, a ordem,
o paralelismo e o tipo de crítico de cada uma. Cada feature tem o seu plano em `docs/planos/<feature>.md`.

> O item 12 continua na 1ª linha do `ROADMAP.md` (lotes do banco). Os lotes do banco só mexem em `banco/*.json` e em
> `crates/olimpic-core/tests/banco_*` / `tests/comum/banco.rs`, que nenhuma feature deste plano toca: podem correr em
> paralelo com o item 13 sem conflito de arquivo (respeitando o limite de 2 executores pesados).

## Objetivo
O aluno segue a **trilha** do mapa curricular: a sala dá sozinha a próxima aula (ou a que ele escolher entre as
liberadas); um tópico só libera os que dependem dele quando todas as suas aulas foram **dominadas** pelos itens de saída
(2 de 3 certos na 1ª tentativa, regra que já existe); as questões do caderno de erros vencidas em +1 dia, +1 semana e
+1 mês são **refeitas sem consulta** numa tela de revisão; e um **painel de prontidão** mostra, por prova-alvo, quanto
da prova os tópicos dominados cobrem, como foram os simulados e o que estudar em seguida — sem prometer medalha.

## O que já existe (não refazer)
| Peça | Onde | Situação |
|---|---|---|
| Domínio de uma aula pelos itens de saída (`Dominio`, `DOMINIO_NUM/DEN` = 2 de 3) | `motor/atendimento.rs` (`resumo`) | Pronto; só é calculado para o resumo e **não é guardado** |
| Agenda do caderno (+1, +7, +30 dias; sai com 3 acertos seguidos; `vencidas(hoje)`, `registrar_revisao`) | `caderno/mod.rs` | Pronta; **não há tela de revisão** — só a "revisão de passagem" ao refazer a aula (regra 7 do atendimento) |
| Mapa curricular: 36 tópicos, 15 blocos, 50 aulas, pré-requisitos sem ciclo, ordem de ensino que respeita os pré-requisitos, pesos por prova (`peso`, `percentual_decimos`, `formatar_decimos`) | `curriculo/` | Pronto |
| Histórico de provas (simulado e treino, nota, por tópico), versionado | `historico.rs` | Pronto; "o painel de prontidão (item 13) lê daqui" |
| Persistência versionada e defensiva (`guardado::ler_versionado`, chave `.ilegivel`) | `guardado.rs`, app `persistencia.rs` | Pronta; generalizada para N guardados |
| Tela própria (sala de prova) com saídas fixas, rolagem, itens largos | app `prova.rs`, `simulados.rs` | Pronta |
| As 50 aulas em `aulas/` | `aulas/*.json` | Validadas por teste; **o app só embute a piloto** (`catalogo::AULA_EM_USO_JSON`) |

## Regras comuns (fonte única: o doc de `crates/olimpic-core/src/trilha/mod.rs`)
1. **Ordem das aulas:** a dos tópicos em `MapaValido::ordem_de_ensino()` e, dentro do tópico, a de `Topico::aulas`.
2. **Aula dominada:** alguma conclusão dela com `Dominio::Alcancado`. O domínio **não se perde** (DECISÃO 3).
3. **Tópico dominado:** tem ao menos uma aula e todas as suas aulas estão dominadas. Tópico sem aula nunca é dominado.
4. **Aula liberada:** todos os pré-requisitos do tópico dela estão dominados **e** as aulas anteriores do mesmo tópico
   estão dominadas (DECISÃO 1). Aula dominada continua escolhível (refazer).
5. **Próxima aula:** a 1ª aula, na ordem da regra 1, ainda não dominada. Pela regra 4 e pela validação do mapa (todo
   tópico vem depois dos pré-requisitos), ela está sempre liberada — um teste confere isso no mapa real.
6. **Aula da vez:** a escolhida pelo aluno na tela da trilha, senão a próxima. A escolha some quando aquela aula é
   concluída. Com tudo dominado não há aula da vez e a sala mantém a aula que tinha.
7. **Conclusão:** quando o motor chega a `Concluida`, a regência entrega **uma** `AulaConcluida` (aluno, aula, acertos e
   total dos itens de saída, domínio, `nova_tentativa`). Voltar etapa e concluir de novo na mesma aula entrega outra
   conclusão com `nova_tentativa = false` (não conta tentativa, mas pode dar o domínio a quem respondeu depois).
8. **Um aluno só (DECISÃO 2):** os registros guardam o nome do aluno (como o caderno e o histórico), mas trilha,
   revisão e prontidão **somam todos os alunos**: o app é usado por uma criança. Separar por perfil é do item 14.
9. **Revisão (metodologia 6.2, "refazer sem olhar"):** entra toda página ativa e vencida em `hoje`, da revisão mais
   atrasada para a mais nova. Com gabarito conferível (pergunta de aula; questão objetiva do banco) vale **uma**
   tentativa, conferida pelo core; sem gabarito conferível (discursiva; aula que mudou) o aluno resolve, abre a solução
   e marca "Acertei sem consultar" ou "Errei" (autoavaliação, como a correção da 2ª fase). O resultado vai para
   `CadernoErros::registrar_revisao` (regra existente: certo soma, errado zera e reagenda, 3 seguidos saem).
10. **Prontidão (DECISÃO 4):** sem índice único. Por prova-alvo: cobertura dos tópicos dominados (questões da amostra),
    simulados por estilo (último e média dos 3 últimos), até 3 tópicos de maior peso ainda não dominados e **um**
    próximo passo por prioridade fixa; e o aviso de que a medida não garante medalha.
11. **Tempo e semente:** a data entra de fora (`hoje: Data`); nada aqui sorteia.

## Features
| # | Feature | Tipo | Depende de | Plano |
|---|---|---|---|---|
| A | `trilha-core` | codigo | — | `docs/planos/trilha-core.md` |
| B | `revisao-core` | codigo | — | `docs/planos/revisao-core.md` |
| C | `prontidao-core` | codigo | A mergeada | `docs/planos/prontidao-core.md` |
| D | `trilha-tela` | ui (com parte `codigo` no core: motor e `trilha/tela.rs`) | A e B mergeadas | `docs/planos/trilha-tela.md` |
| E | `revisao-prontidao-tela` | ui | C e D mergeadas | `docs/planos/revisao-prontidao-tela.md` |

Resumo do que cada uma entrega:
- **A — trilha-core:** embute as 50 aulas (`build.rs` gera `AULAS_JSON`; `catalogo::aula(id)`, `titulos_das_aulas()`);
  módulo `trilha` (progresso guardado e versionado, regras 1–6, `Trilha` com escolha e aula da vez, visão da trilha).
- **B — revisao-core:** sessão de revisão do caderno (`caderno/revisao.rs`), gabarito da página (aula ou banco),
  `Regencia::revisar`, e a extração das peças da pergunta que a revisão reusa do atendimento (ler a entrada, botões
  das alternativas, campo numérico, linha da revisão).
- **C — prontidao-core:** módulo `prontidao` (regra 10) e a razão em décimos de ponto percentual para notas.
- **D — trilha-tela:** a conclusão da aula sai do motor e entra na trilha; a sala dá a aula da vez; o progresso é
  gravado no navegador; botão "Trilha de estudo" na 2ª linha da grade (sem aula) e a tela de estudo com a aba Trilha.
- **E — revisao-prontidao-tela:** abas "Revisão (n)" e "Prontidão" na tela de estudo.

## Paralelismo (máximo 2 executores pesados ao mesmo tempo)
| Onda | Worktrees em paralelo | Arquivos (disjuntos entre si) |
|---|---|---|
| 1 | `../Olimpic-wt/trilha-core` ‖ `../Olimpic-wt/revisao-core` | A: `build.rs`, `src/pasta_json.rs`, `src/catalogo.rs`, `src/lib.rs`, `src/curriculo/mod.rs`, `src/trilha/**`, `tests/trilha.rs`. B: `src/caderno/mod.rs`, `src/caderno/revisao.rs`, `src/motor/atendimento.rs`, `src/motor/regencia.rs`, `tests/revisao_caderno.rs` |
| 2 | `../Olimpic-wt/prontidao-core` ‖ `../Olimpic-wt/trilha-tela` | C: `src/prontidao.rs`, `src/lib.rs`, `src/curriculo/pesos.rs`, `tests/prontidao.rs`. D: `src/motor/{atendimento,regencia}.rs`, `src/trilha/{mod,tela}.rs`, `src/sala.rs`, todo o `crates/olimpic-app` listado no plano D |
| 3 | `../Olimpic-wt/revisao-prontidao-tela` (sozinha) | E: `src/trilha/tela.rs` e o app listado no plano E |

Caminhos de core relativos a `crates/olimpic-core/`. A onda 2 só começa com A **e** B mergeadas (D usa as duas; C usa
A). A onda 3 só começa com C **e** D mergeadas.

## Ordem de merge
feat/trilha-core → feat/revisao-core → feat/prontidao-core → feat/trilha-tela → feat/revisao-prontidao-tela

(Na onda 1 e na onda 2, quem terminar primeiro espera: o merge segue esta ordem, um branch por vez, cada um com o
portão rápido no `main`.)

## Aceite verificável do item 13 (depois do último merge, no `main`)
- [ ] `bash scripts/check.sh` passa (portão completo, com clippy WASM, `trunk build` e smoke web).
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --test trilha` → inclui
      `mapa_real_no_comeco_libera_4_aulas` e `proxima_aula_sempre_liberada_no_mapa_real`, todos passando.
- [ ] `cargo test -p olimpic-core --test revisao_caderno` e `cargo test -p olimpic-core --test prontidao` passam.
- [ ] `cargo test -p olimpic-app --test trilha_tela` e `cargo test -p olimpic-app --test revisao_prontidao` passam.
- [ ] No navegador (`bash scripts/app.sh serve`), com o armazenamento limpo: a sala mostra "Provas e simulados" e
      "Trilha de estudo"; Ana senta e a aula é "Cálculo esperto: agrupar, distribuir e compensar"; a trilha mostra
      "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50" e 4 aulas escolhíveis; a aba Prontidão mostra os 4
      cartões (OBMEP, Canguru, OBM, OPM) e o aviso "nenhuma delas garante medalha".

## Decisões (o usuário autorizou seguir com as recomendações)
1. **DECISÃO DO USUÁRIO — liberação:** (a) pelos pré-requisitos do mapa — vários tópicos abrem juntos (no começo, 4
   aulas: cálculo, lógica, contagem e ângulos) e a "próxima aula" segue a ordem de ensino; ou (b) estritamente linear —
   só a próxima aula da ordem fica aberta. **Recomendado: (a)**, porque respeita o "não avança sem dominar" (o tópico
   só abre com os pré-requisitos dominados) sem prender geometria atrás de toda a aritmética, e o aluno ainda recebe
   uma sugestão única de próxima aula.
2. **DECISÃO DO USUÁRIO — de quem é o progresso:** (a) um aluno só no item 13 (soma tudo; os registros já guardam o
   nome para o item 14 separar); ou (b) já separar por avatar (Ana, Bruno, Clara) com seletor nas telas. **Recomendado:
   (a)**: hoje as provas feitas sem ninguém sentado vão para "Aluno", então separar por avatar agora daria painéis
   incoerentes; perfis de verdade são o item 14 (Turma).
3. **DECISÃO DO USUÁRIO — domínio pode se perder?** (a) não: dominou, fica dominado; a retenção é cuidada pela revisão
   espaçada do caderno; ou (b) errar de novo numa questão do tópico tira o domínio. **Recomendado: (a)**, simples,
   previsível e fiel à metodologia (o caderno é o mecanismo de recuperação; a trilha mede a passagem pelo degrau).
4. **DECISÃO DO USUÁRIO — painel de prontidão:** (a) sem nota única: cobertura, simulados, tópicos a reforçar e um
   próximo passo, com o aviso de que não garante medalha; ou (b) um índice composto (ex.: média de cobertura e
   simulados). **Recomendado: (a)**: cada número é medido e explicável; um índice único soaria como previsão de
   resultado, o que a visão do produto proíbe.

Consequência que o usuário deve conhecer (não é decisão): no app, a sala deixa de abrir sempre a aula piloto e passa a
dar a aula da vez da trilha (num armazenamento novo, "Cálculo esperto"). A piloto continua escolhível quando
"Operações e cálculo esperto" estiver dominado, e continua sendo a aula das montagens de teste sem trilha.

## Fora do escopo (do item 13 inteiro)
- Perfis, seletor de aluno, progresso separado por aluno, visão do professor/responsável: item 14.
- Itens de saída diferentes a cada nova tentativa da mesma aula (variação nova): hoje a aula repete os mesmos itens.
- Revisar antes do vencimento, revisar uma página escolhida, contagem mensal de erros por tipo com recomendação.
- Lousa ou resumo da aula anunciando a próxima aula da trilha.
- Treino gerado a partir dos erros ("só o que errei").

## Riscos do item
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Embutir as 50 aulas aumenta o WASM (~1,5 MB sobre ~7 MB) e o tempo de abertura | média | Embute só o texto (`include_str!`); valida e monta **só a aula da vez** e os títulos (leitura leve); o smoke web confere que o app abre |
| Mudança do mapa (lotes de amostra) quebra números literais dos testes | média | Números exatos na fixture `tests/fixtures/curriculo/minimo.json`; no mapa real, os testes derivam o esperado de `mapa.peso`/`ordem_de_ensino` e só 3 literais de sanidade (4 aulas no começo, próxima "calculo-esperto", 14 depois do 1º tópico), comentados com "atualizar se o mapa mudar" |
| D e E mexem em muitos arquivos do app | alta | Ondas sequenciais no app (D antes de E); listas fechadas; testes de tela por rótulo (`egui_kittest`) |
| Testes antigos do app assumem a piloto e a grade vazia sem aula | média | A trilha só liga em `EstadoCena::com_trilha` (o app usa; `default`/`com_aula` continuam com aula fixa e sem o botão novo) |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. As features B e D editam `motor/atendimento.rs` e `motor/regencia.rs`, mas nenhuma
ressalva aberta aponta para esses arquivos.
