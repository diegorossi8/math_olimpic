# Plano: trilha-tela

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada (feature D de `docs/planos/trilha-dominio-revisao.md`):
a sala segue a trilha e o aluno vê e escolhe as aulas.
**Tipo de entrega:** ui (com parte `codigo` no core: `motor/atendimento.rs`, `motor/regencia.rs`, `trilha/tela.rs`,
`sala.rs`)   **Data:** 2026-12-08

**Onda 2**: o worktree só é criado **depois do merge de `feat/trilha-core` e de `feat/revisao-core`** (esta feature
edita `motor/atendimento.rs` e `motor/regencia.rs`, que `revisao-core` mudou, e usa `trilha::*` e `catalogo::aula`).
Roda em paralelo com `prontidao-core` (arquivos disjuntos). Antes de começar, o executor lê a API mergeada; se um nome
diferir deste plano, usa o real e registra no commit (antigo, real, onde).

## Objetivo
No app, a sala passa a dar a **aula da vez** da trilha (próxima não dominada, ou a escolhida); quando a aula chega ao
fim, o resultado dos itens de saída entra no **progresso da trilha**, que é gravado no navegador
(`olimpic.progresso-da-trilha.v1`) e lido de volta; sem aula em andamento, a 2ª linha da grade de botões mostra
"Trilha de estudo", que abre uma tela própria com a trilha: resumo, próxima aula e os 15 blocos com tópicos e aulas,
onde o aluno escolhe uma aula liberada ou dominada (as bloqueadas ficam desabilitadas e dizem o que falta).

## Fora do escopo
- Abas "Revisão" e "Prontidão" e a revisão do caderno na tela: feature E. Aqui a tela tem só a aba Trilha (a barra de
  abas só aparece com mais de uma aba; E acrescenta as outras).
- Mudar a lousa ou o resumo da aula para anunciar a próxima aula.
- Seletor de aluno, progresso por aluno (regra 8 do plano-mestre).
- Guardar a aula escolhida entre sessões (só o progresso é guardado).

## Decisões de comportamento
- **Conclusão (core, `motor/atendimento.rs`):** o cálculo dos itens de saída do `resumo` é **extraído** para
  `fn saida(&self, aula: &Aula) -> Option<SaidaDaAula { acertos, respondidos, total, dominio }>` (uma conta só; o
  `resumo` passa a usá-la, com os mesmos textos). `pub fn conclusao(&mut self, aula: &Aula) -> Option<AulaConcluida>`
  monta a `trilha::AulaConcluida` (aluno do registro, `aula.id`, acertos, total, domínio) com `nova_tentativa = true` na
  1ª conclusão desde `iniciar_aula` e `false` depois (contador zerado em `iniciar_aula`).
- **Regência (`motor/regencia.rs`):** no `EventoMotor::Concluida`, guarda `self.concluida =
  self.atendimento.conclusao(motor.aula())`; `pub fn tomar_aula_concluida(&mut self) -> Option<AulaConcluida>` a
  entrega uma vez; `pub fn aula_id(&self) -> &str`; `pub fn definir_aula(&mut self, aula: Arc<AulaValida>) -> bool`
  troca a aula só sem motor (com motor devolve `false` e nada muda).
- **Aula da vez no app (`EstadoCena`):** campos `trilha: Trilha`, `aula_pela_trilha: bool`, `tela_de_estudo:
  Option<TelaDeEstudo>`, `titulos: Option<Arc<BTreeMap<String, String>>>` (lido na 1ª vez, como o `mapa`).
  `EstadoCena::com_trilha(self, progresso: ProgressoDaTrilha) -> Self` liga `aula_pela_trilha`. A cada quadro,
  em `avancar`: (1) `levar_aula_concluida` — `regencia.tomar_aula_concluida()` → `trilha.registrar(&c, hoje)`
  (sempre, com ou sem `aula_pela_trilha`); (2) com `aula_pela_trilha` e sem motor, se `trilha.aula_da_vez(mapa)` é
  `Some(id)` e `id != regencia.aula_id()`, `regencia.definir_aula(catalogo::aula(id)?)`. `default()`, `com_aula`,
  `com_caderno` e `com_guardados` **não** ligam a trilha (os testes antigos seguem com a aula fixa).
- **Persistência:** `Carregado.progresso` (lido por `ler` com `(CHAVE_PROGRESSO, CHAVE_PROGRESSO_ILEGIVEL, "progresso
  da trilha")` e `trilha::ler_guardado`), `salvar_progresso`; `Mudou` ganha `progresso` (de `trilha.tomar_mudou()`); o
  `save` do eframe grava os três. `OlimpicApp::novo` faz `EstadoCena::com_guardados(caderno, historico)
  .com_trilha(progresso)`. Os três guardados passam a `persistir` num `struct Guardados<'a> { caderno, historico,
  progresso }` (evita 7 parâmetros).
- **Botão de entrada:** `LayoutSala::botao_estudo()` = a 2ª linha da grade de botões da aula (`botoes_aula[3..6]`
  unidos), vazia sem aula, como `botao_provas()` é a 1ª. A união de uma linha é **extraída** para `fn
  linha_da_grade(&self, linha: usize) -> Retangulo` (2º uso). O botão (rótulo `ROTULO_ESTUDO = "Trilha de estudo"`,
  dica `DICA_ESTUDO`) aparece só com `aula_pela_trilha` e sem motor; desenhado pela mesma peça do botão de provas
  (extraída de `prova::desenhar_entrada` para `cena::botao_de_entrada(ui, rect, rotulo, dica) -> bool`).
- **Tela de estudo (core `trilha/tela.rs`):** `TelaDeEstudo { aba: Aba, aviso: Option<String> }`; `Aba::Trilha`
  (`Aba::TODAS`, `Aba::rotulo` → `"Trilha"`); `escolher_aula(&mut self, trilha: &mut Trilha, mapa, aula_id)` chama
  `Trilha::escolher` e põe o aviso `"Aula escolhida: {título}. Para começar, arraste um aluno até uma carteira."` ou,
  recusada, `"Esta aula ainda está bloqueada."`; `visao(&self, trilha, mapa, titulos) -> VisaoTelaDeEstudo { titulo:
  TITULO_ESTUDO ("Trilha de estudo"), abas: Vec<(Aba, &'static str, bool)>, aviso, conteudo:
  ConteudoDoEstudo::Trilha(VisaoTrilha) }`. "Voltar à sala" usa `ROTULO_VOLTAR_SALA` (o mesmo da sala de prova).
- **Desenho (app `estudo.rs`):** como a sala de prova, uma tela própria que cobre a sala; a moldura (fundo, folha,
  margem, tamanhos de fonte, rótulos de acessibilidade) é **extraída** de `prova::desenhar` para `prova::tela_propria(ui,
  rotulo_area, rotulo_folha, conteudo: impl FnOnce(&mut Ui, Tamanhos))` e usada pelas duas. Fixos no alto: título,
  "Voltar à sala", barra de abas (só com mais de uma), aviso. Rolam: resumo, próxima, instrução e, por bloco, o título
  em negrito, o cabeçalho de cada tópico e um botão largo (`desenho_largo`) por aula, habilitado só se `escolhivel`,
  com `selected(da_vez)`; clicar chama `EstadoCena::acao_de_estudo(AcaoEstudo::EscolherAula(id))`. Esc fecha a tela.
  Com a tela aberta, nada da sala de aula age (como a sala de prova); a sessão e a aula seguem andando
  (`pedir_repaint_da_sala`).

## Peças reaproveitadas (e extraídas)
| O quê | Onde | Como será usado |
|---|---|---|
| `Trilha`, `ProgressoDaTrilha`, `AulaConcluida`, `trilha::visao`, `ler_guardado`, `CHAVE_PROGRESSO*` | `src/trilha/` (feature A) | Estado e texto da trilha |
| `catalogo::{aula, titulos_das_aulas, mapa_curricular}` | `src/catalogo.rs` (feature A) | Aula da vez e títulos |
| Conta dos itens de saída em `Atendimento::resumo` | `src/motor/atendimento.rs` | **Extraída** para `saida` (2º uso: `conclusao`) |
| `LayoutSala::botao_provas` (união da 1ª linha) | `src/sala.rs` | **Extraída** para `linha_da_grade(i)` (2º uso: `botao_estudo`) |
| `prova::desenhar_entrada` (desenho do botão de entrada) | app `src/prova.rs` | **Extraído** para `cena::botao_de_entrada` (2º uso) |
| Moldura de `prova::desenhar` | app `src/prova.rs` | **Extraída** para `prova::tela_propria` (2º uso) |
| `rolavel`, `botao`, `desenho_largo`, `Tamanhos`, `painel::texto`, `tema::*`, `ROTULO_VOLTAR_SALA` | app `prova.rs`, `painel.rs`, `tema.rs`; core `prova/visao.rs` | Desenho da tela, sem cor nova |
| `persistencia::{ler, gravar, ArmazemEmMemoria}`, `persistir`, `Mudou` | app `persistencia.rs`, `lib.rs` | 3º guardado pelo mesmo caminho |
| `comum::{cena_com, no_instante, sentar_pelo_teclado, clicar, clicar_rolando, existe_com, dia, armazem, T0}` | app `tests/comum/mod.rs` | Testes de tela |

## Arquivos (lista fechada)
Core:
- `crates/olimpic-core/src/motor/atendimento.rs` (`saida`, `conclusao`, testes)
- `crates/olimpic-core/src/motor/regencia.rs` (`tomar_aula_concluida`, `aula_id`, `definir_aula`, testes)
- `crates/olimpic-core/src/trilha/mod.rs` (só `pub mod tela;` e o `pub use`)
- `crates/olimpic-core/src/trilha/tela.rs` (novo)
- `crates/olimpic-core/src/sala.rs` (`linha_da_grade`, `botao_estudo`, teste)
App:
- `crates/olimpic-app/src/estudo.rs` (novo)
- `crates/olimpic-app/src/interacao.rs`
- `crates/olimpic-app/src/cena.rs` (ramo da tela de estudo, botão de entrada, `botao_de_entrada`, teste de rótulo)
- `crates/olimpic-app/src/prova.rs` (`tela_propria`; `desenhar_entrada` passa a usar `botao_de_entrada`)
- `crates/olimpic-app/src/persistencia.rs`
- `crates/olimpic-app/src/lib.rs`
- `crates/olimpic-app/tests/trilha_tela.rs` (novo)
- `crates/olimpic-app/tests/comum/mod.rs` (helpers `com_trilha_de`, `na_tela_de_estudo`)

## Passos
1. **Conclusão no motor** — arquivos: `motor/atendimento.rs`, `motor/regencia.rs` — testes: os de `resumo` existentes
   sem mudança de esperado; novos `conclusao_com_dominio_e_nova_tentativa` (aula mínima: 3 itens de saída, 2 certos →
   `AulaConcluida{acertos:2,total:3,dominio:Alcancado,nova_tentativa:true}`; 2ª chamada sem `iniciar_aula` →
   `nova_tentativa:false`), `conclusao_sem_aula_iniciada_e_none`, `regencia_entrega_a_conclusao_uma_vez` (avançar
   etapa até `Concluida` → `tomar_aula_concluida()` é `Some` e depois `None`), `definir_aula_so_sem_motor` (`false` com
   aula em andamento, `aula_id` não muda; `true` sem motor e `aula_id` novo). Falham sem o passo.
2. **Botão na grade** — arquivo: `sala.rs` — teste `botao_estudo_e_a_segunda_linha` (em todas as
   `telas_testadas()`: igual à união de `botoes_aula[3..6]`, não sobrepõe `botao_provas()`, dentro da tela); o teste
   do `botao_provas` continua.
3. **Tela no core** — arquivos: `trilha/tela.rs`, `trilha/mod.rs` — testes `visao_da_tela_so_trilha` (título "Trilha
   de estudo", 1 aba selecionada "Trilha", conteúdo igual a `trilha::visao`), `escolher_liberada_da_aviso` e
   `escolher_bloqueada_da_aviso` (textos exatos com o mapa real e `catalogo::titulos_das_aulas`).
4. **Persistência** — arquivos: app `persistencia.rs`, `lib.rs` — testes (unitários): `carregar_le_o_progresso` e
   `progresso_ilegivel_vira_copia` (em `persistencia.rs`), e o teste `persistir_copia_os_ilegiveis_e_grava_so_o_que_mudou`
   de `lib.rs` ampliado para o 3º guardado (`so_o_progresso` grava só `CHAVE_PROGRESSO`).
5. **Estado e ligação** — arquivos: app `interacao.rs`, `cena.rs`, `prova.rs`, `estudo.rs` — testes de tela em
   `tests/trilha_tela.rs` (1280×720 salvo dito):
   - `sem_trilha_nao_ha_botao_de_estudo` (`EstadoCena::default()`: nenhum nó "Trilha de estudo");
   - `com_trilha_vazia_a_aula_e_calculo_esperto` (`com_trilha(default)`; Ana senta; em T0 + 5
     `regencia().aula_id() == "calculo-esperto"`);
   - `abrir_a_trilha_mostra_resumo_e_4_escolhiveis` (clica "Trilha de estudo"; existe "Tópicos dominados: 0 de 36 ·
     Aulas dominadas: 0 de 50"; os 4 botões de aula liberados habilitados; o da aula "Galinhas e coelhos: quatro
     métodos" existe e está desabilitado);
   - `escolher_aula_muda_a_aula_da_sala` (progresso com `calculo-esperto` e `estimativa-e-limites` dominadas; escolhe
     "Galinhas e coelhos…"; aparece o aviso "Aula escolhida: …"; "Voltar à sala"; Ana senta; a aula é
     `galinhas-e-coelhos`);
   - `concluir_a_aula_grava_o_progresso` (`com_trilha`; Ana senta; avança etapa até `Concluida`; no quadro seguinte o
     progresso tem `calculo-esperto` com 1 tentativa e sem domínio; `persistir` com o armazém grava
     `CHAVE_PROGRESSO` contendo `"aula":"calculo-esperto"`);
   - `botao_de_estudo_some_com_aula` (durante a aula, nenhum nó "Trilha de estudo");
   - `tela_de_estudo_cabe_na_menor_tela` (320×360: "Voltar à sala" e o 1º botão de aula dentro da folha; a lista
     rola até o último bloco com `clicar_rolando`);
   - `esc_fecha_a_tela_de_estudo`.
   Em `cena.rs` (teste unitário): `rotulo_do_botao_de_estudo_cabe_sem_truncar` (como o do botão de provas, em todas as
   telas testadas).
6. **Docs** — `//!` de `trilha/tela.rs`, de `estudo.rs` e de `interacao.rs` (o que a cena guarda); `catalogo.rs`: a
   frase "Qual aula a sala dá" passa a dizer que o app segue a trilha e `aula_em_uso` é a da montagem sem trilha.

## Paralelismo
Sequencial dentro da feature (o app é um conjunto só de arquivos). Em paralelo com `prontidao-core` (onda 2), que só
toca `src/prontidao.rs`, `src/lib.rs`, `src/curriculo/pesos.rs` e `tests/prontidao.rs` do core — nenhum desta lista.

## Ordem de merge
feat/prontidao-core → feat/trilha-tela → feat/revisao-prontidao-tela

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --lib motor::` → passa, com os 4 testes novos do
      passo 1 e os de `resumo` sem mudança de esperado.
- [ ] `cargo test -p olimpic-core --lib trilha::tela` → 3 testes passando; `cargo test -p olimpic-core --lib sala::`
      passa com `botao_estudo_e_a_segunda_linha`.
- [ ] `cargo test -p olimpic-app --test trilha_tela` → 8 testes passando.
- [ ] `cargo test -p olimpic-app` → todos os testes antigos passam sem mudança de esperado (a trilha só liga com
      `com_trilha`).
- [ ] `bash scripts/check.sh` (completo, no portão do orquestrador) passa: clippy WASM, `trunk build` e smoke web (o
      app real abre com `com_trilha` sem pânico).
- [ ] No navegador, com armazenamento limpo: "Trilha de estudo" aparece abaixo de "Provas e simulados"; Ana senta e o
      professor dá "Cálculo esperto: agrupar, distribuir e compensar"; recarregar a página depois de concluir a aula
      mantém a tentativa na trilha.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Trocar a aula no meio da contagem confundir o aluno | baixa | Troca só sem motor; a lousa da contagem não cita a aula; teste `escolher_aula_muda_a_aula_da_sala` |
| Testes antigos quebrarem com o botão novo ou a aula trocada | média | Trilha desligada por padrão; `cargo test -p olimpic-app` inteiro no aceite |
| Conclusão perdida se o aluno levanta no mesmo quadro | baixa | A regência guarda a conclusão até alguém tomá-la; `AulaEncerrada` não a apaga; tomada no `avancar` do quadro seguinte |
| Lista de 15 blocos longa em tela pequena | média | Tudo rola; saídas fixas no alto; teste na menor tela |
| Validar a aula da vez a cada quadro | baixa | Só quando o id muda (`aula_id` comparado antes de `catalogo::aula`) |

## Ressalvas pendentes afetadas
Nenhuma.
