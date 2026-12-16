# Plano: revisao-prontidao-tela

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada (feature E de `docs/planos/trilha-dominio-revisao.md`):
a revisão do caderno (+1 dia, +1 semana, +1 mês) e o painel de prontidão por prova, na tela de estudo.
**Tipo de entrega:** ui (com parte `codigo` no core: `trilha/tela.rs`)   **Data:** 2026-12-08

**Onda 3**: o worktree só é criado **depois do merge de `feat/prontidao-core` e de `feat/trilha-tela`**. Antes de
começar, o executor lê a API mergeada (`TelaDeEstudo`, `AcaoEstudo`, `SessaoDeRevisao`, `prontidao::*`); se um nome
diferir deste plano, usa o real e registra no commit (antigo, real, onde).

## Objetivo
A tela de estudo ganha duas abas ao lado de "Trilha": **"Revisão (n)"**, onde o aluno refaz, sem consulta, as `n`
questões do caderno vencidas hoje (resposta conferida pelo core ou autoavaliação depois da solução) e cada resultado
grava o caderno com a agenda nova; e **"Prontidão"**, com um cartão por prova-alvo (domínio, simulados, o que reforçar,
próximo passo) e o aviso de que a medida não garante medalha.

## Fora do escopo
- Mudar regras da sessão de revisão, da agenda ou da prontidão (features B e C).
- Revisar fora da tela de estudo (no painel do caderno), revisar antes do vencimento.
- Figura monoespaçada nas questões revisadas (a página do caderno não guarda a figura).
- Seletor de aluno.

## Decisões de comportamento
- **Abas (core `trilha/tela.rs`):** `Aba::{Trilha, Revisao, Prontidao}` (`TODAS` nesta ordem). Rótulos: `"Trilha"`,
  `"Revisão ({n})"` com `n = caderno.vencidas(hoje).count()` (no momento do desenho) e `"Prontidão"`. A tela abre na
  Trilha. `DICA_ESTUDO` passa a: `"A trilha das aulas, a revisão do caderno de erros e a prontidão por prova."`.
- **Contexto:** `pub struct ContextoDoEstudo<'a> { pub caderno: &'a CadernoErros, pub historico: &'a
  HistoricoDeProvas, pub banco: &'a [ListaValida], pub hoje: Data }`. `abrir_aba(&mut self, aba, trilha, mapa,
  titulos, ctx)`: Revisão monta uma `SessaoDeRevisao::nova(ctx.caderno, ctx.hoje, |e| gabarito_da_pagina(e,
  catalogo::aula, ctx.banco))` **a cada abertura** da aba (a fila é a de hoje); Prontidão monta a
  `prontidao::visao(&prontidao::prontidao(...), mapa, titulos)` na abertura (como o histórico, não muda enquanto o
  aluno lê). `ConteudoDoEstudo` ganha `Revisao(VisaoRevisao)` e `Prontidao(VisaoProntidao)`.
- **Ações:** `AcaoEstudo` ganha `ResponderRevisao(EntradaAluno)`, `VerSolucao`, `MarcarRevisao(bool)`,
  `ProximaRevisao`, `AbrirAba(Aba)`. No `EstadoCena`, responder/marcar seguem a ligação de `revisao-core`: a sessão
  devolve `Revisada` → `regencia.revisar(&r, hoje)` → `sessao.anotar(rev)`; o caderno muda pela regência e é gravado
  pelo caminho que já existe (`tomar_caderno_mudou`). O texto do campo numérico da revisão é um campo próprio
  (`entrada_da_revisao`), limpo a cada tentativa aceita e a cada questão nova.
- **Teclado:** com a aba Revisão e alternativas na tela, as teclas 1 a 5 (`TECLAS_ALTERNATIVAS`, pela guarda única
  `teclas_apertadas`) respondem; Enter no campo numérico responde; Esc fecha a tela (de `trilha-tela`).
- **Desenho (`estudo.rs`):** barra de abas fixa no alto (agora com 3), botões com `selected` e rótulo acessível com o
  estado ("Revisão (2), selecionada"). Revisão: progresso ("Questão 1 de 2"), cabeçalho, instrução, enunciado,
  alternativas por `painel::alternativas`, campo por `painel::campo_numerico` + botão "Responder"
  (`ROTULO_RESPONDER`), mensagem de entrada, linhas do retorno e os botões de `VisaoRevisao::botoes`; vazio e fim como
  texto. Prontidão: o aviso em negrito no alto, depois um bloco por cartão (título em negrito e as linhas). Nenhuma cor
  nova (`tema::*`).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `SessaoDeRevisao`, `gabarito_da_pagina`, `Revisada`, `VisaoRevisao`, `AcaoDaRevisao`, `Regencia::revisar` | core `caderno/revisao.rs`, `motor/regencia.rs` (feature B) | A aba Revisão inteira |
| `prontidao::{prontidao, visao, VisaoProntidao}` | core `prontidao.rs` (feature C) | A aba Prontidão |
| `TelaDeEstudo`, `AcaoEstudo`, `estudo::desenhar`, `prova::tela_propria`, barra de abas | core `trilha/tela.rs`, app `estudo.rs`, `prova.rs` (feature D) | Mesma tela, abas novas |
| `painel::{alternativas, campo_numerico, texto}`, `prova::{botao, rolavel, Tamanhos}`, `TECLAS_ALTERNATIVAS`, `teclas_apertadas` | app `painel.rs`, `prova.rs`, `interacao.rs` | Responder como na aula; nada de botão ou tecla novos |
| `catalogo::{aula, banco, titulos_das_aulas}` | core `catalogo.rs` | Gabarito das páginas e títulos |
| `comum::{cena_com, clicar, clicar_rolando, existe_com, campo, dia, armazem, no_instante}` | app `tests/comum/mod.rs` | Testes de tela |

## Arquivos (lista fechada)
- `crates/olimpic-core/src/trilha/tela.rs` (abas, contexto, conteúdo, testes)
- `crates/olimpic-app/src/estudo.rs`
- `crates/olimpic-app/src/interacao.rs`
- `crates/olimpic-app/tests/revisao_prontidao.rs` (novo)
- `crates/olimpic-app/tests/comum/mod.rs` (helper `caderno_com_vencidas(hoje)` com 3 páginas: pergunta da piloto,
  objetiva de `obmep-f1-1`, discursiva de `obmep-f2-1`, registradas na véspera)

## Passos
1. **Abas no core** — arquivo: `trilha/tela.rs` — testes: `tres_abas_e_rotulo_com_vencidas` (`"Revisão (3)"` com o
   caderno de 3 vencidas; `"Revisão (0)"` vazio), `abrir_revisao_monta_a_fila_de_hoje` (3 itens; abrir de novo depois
   de revisar 1 com acerto dá 2), `abrir_prontidao_tem_4_cartoes_e_o_aviso`. Falham sem as variantes novas.
2. **Ligação no app** — arquivo: `interacao.rs` — ações, `entrada_da_revisao`, teclas 1 a 5 na aba Revisão; o
   `ContextoDoEstudo` montado com `self.caderno()`, `self.historico`, `catalogo::banco()` (lido uma vez, guardado como
   o `mapa`) e `self.hoje`.
3. **Desenho** — arquivo: `estudo.rs` — as duas abas como nas decisões.
4. **Testes de tela** — arquivo: `tests/revisao_prontidao.rs` (data fixa `dia()` = 05/12/2026; caderno de
   `caderno_com_vencidas`):
   - `aba_revisao_mostra_a_contagem` (existe "Revisão (3)");
   - `pergunta_de_aula_certa_grava_o_caderno` (responde certo a da piloto; a página fica com 1 acerto seguido e próxima
     revisão em 11/12/2026; o retorno mostra "Revisão do caderno de erros: 1 de 3 acertos seguidos."; `persistir` grava
     `CHAVE_CADERNO`);
   - `objetiva_do_banco_errada_reagenda` (tecla de uma letra errada; existe "Revisão do caderno de erros: a contagem
     voltou a 0; nova revisão em +1 dia."; a página vai a 06/12/2026);
   - `entrada_invalida_nao_gasta` (numérica: "abc" mostra a mensagem e a questão segue aberta);
   - `discursiva_por_autoavaliacao` ("Ver a solução" → aparecem "Acertei sem consultar" e "Errei"; "Acertei…" → 1
     acerto seguido);
   - `revisao_vazia_diz_a_proxima_data` (caderno sem vencidas e uma futura: "Nenhuma questão do caderno para revisar
     hoje. Próxima revisão: …");
   - `aba_prontidao_mostra_4_cartoes_e_o_aviso` ("OBMEP — Nível 1", "Canguru de Matemática Brasil — Nível E", "OBM —
     Nível 1", "OPM — Categoria do 6º ano" e "Estas medidas mostram o preparo de hoje; nenhuma delas garante
     medalha.");
   - `prontidao_com_um_simulado` (histórico com um simulado `obmep-f1` de nota 14 de 20 em 05/12/2026: existe "OBMEP
     Nível 1 — 1ª fase: 1 simulado feito, em 05/12/2026: nota 14 de 20 (70,0%).");
   - `abas_e_saida_cabem_na_menor_tela` (320×360: as 3 abas e "Voltar à sala" dentro da folha).
5. **Docs** — `//!` de `estudo.rs` e de `trilha/tela.rs` com as três abas.

## Paralelismo
Sequencial (onda 3, sozinha): é a única feature que mexe no app depois de `trilha-tela`.

## Ordem de merge
feat/trilha-tela → feat/revisao-prontidao-tela (último merge do item 13)

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --lib trilha::tela` → passa, com os 3 testes novos.
- [ ] `cargo test -p olimpic-app --test revisao_prontidao` → 9 testes passando.
- [ ] `cargo test -p olimpic-app` → todos os testes antigos passam (inclusive `trilha_tela`).
- [ ] `bash scripts/check.sh` (completo) passa.
- [ ] No navegador: errar uma pergunta numa aula, avançar a data do sistema um dia (ou usar um caderno com página de
      ontem), abrir "Trilha de estudo" → "Revisão (1)" → responder → o caderno mostra "Acertos seguidos: 1 de 3 ·
      próxima revisão: … (+1 semana)".

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Teclas 1 a 5 da revisão dispararem também na aula ou na prova | baixa | Só com a tela de estudo aberta e a aba Revisão; a sala de aula não age com a tela aberta (de `trilha-tela`) |
| Questão do banco com texto longo em tela pequena | média | Tudo rola; botões de saída e abas fixos; teste na menor tela |
| `catalogo::banco()` validado de novo a cada abertura | baixa | Lido uma vez e guardado no `EstadoCena` (`Arc`), como o mapa |
| Rótulo "Revisão (n)" desatualizado | baixa | Calculado no desenho a partir do caderno atual |

## Ressalvas pendentes afetadas
Nenhuma.
