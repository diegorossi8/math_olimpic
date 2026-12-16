# Plano: contagem-inicio

**Item do roadmap:** Contagem de 5 s e início da aula: ao sentar, contagem 5-4-3-2-1 visível; ao fim, o professor
começa; levantar cancela; testes com relógio simulado.
**Tipo de entrega:** ui (lógica no `olimpic-core`; os testes do core seguem a rubrica `codigo`)   **Data:** 2026-12-05

## Objetivo
Quando um aluno senta (arrastando ou pelo teclado), a lousa troca o texto de identidade por
"Ana, a aula começa em" e por um número grande que conta 5, 4, 3, 2 e 1, um número por segundo. Aos 5,0 s o professor
começa: a lousa mostra "Olá, Ana!" e "Vamos começar.", e o core emite `EventoSessao::AulaIniciada { aluno, carteira }`.
Esse evento é o gancho que o motor da aula (item 6) vai consumir. Se o aluno levantar durante a contagem, ela é
cancelada. Toda a regra fica numa máquina de estados pura em `olimpic_core::sessao`, que recebe o relógio de fora
(segundos `f64`, a mesma unidade de `egui::InputState::time`). O app só lê `ui.input(|i| i.time)`, repassa esse valor
ao core, desenha o resultado e pede repaint enquanto a contagem corre.

## Regras da sessão (decididas aqui e documentadas no doc-comment de `sessao.rs`)
1. **Fases:** `Aguardando` → `Contagem { aluno, carteira, inicio }` → `AulaIniciada { aluno, carteira }`.
2. **Quem é o protagonista:** a sessão guarda os presentes em **ordem de chegada** (`Vec<(IdAluno, IdCarteira)>`,
   alimentada pelos eventos `Sentou` e `Levantou`). A contagem e a aula são sempre do protagonista.
3. **Sentou** em `Aguardando` faz esse aluno virar o protagonista e inicia a contagem com `inicio = agora`. O evento
   emitido é `ContagemIniciada`.
4. **Outro aluno senta** durante a contagem ou durante a aula: ele só entra na fila de presentes. A contagem **não
   reinicia** e nenhum evento é emitido.
5. **O protagonista levanta durante a contagem:** a sessão emite `ContagemCancelada`. Se ainda houver alguém sentado, a
   contagem **passa para o presente mais antigo**, recomeçando do 5 com `inicio = agora` (evento `ContagemIniciada`).
   Se não houver ninguém, a sessão volta para `Aguardando`. Com isso vale o invariante
   *`Aguardando` ⇔ ninguém presente*, e nenhum aluno sentado fica sem contagem.
6. **O protagonista levanta durante a aula:** a sessão emite `AulaEncerrada`. Depois vale a mesma regra do item 5: a
   contagem passa para o presente mais antigo, ou a sessão volta para `Aguardando`. Os controles de pausa ficam para o
   item 6.
7. **Um aluno que não é o protagonista levanta:** ele sai da fila, e nenhum evento é emitido.
8. **Trocar de carteira** chega do core como `Levantou` seguido de `Sentou` e é processado nessa ordem. Se o aluno
   estiver sozinho, a contagem recomeça do 5 na carteira nova (`ContagemCancelada` e depois `ContagemIniciada`). Se
   houver outros sentados, a contagem passa para o presente mais antigo, e quem trocou vai para o fim da fila.
9. **Fim da contagem:** quando `agora - inicio >= 5.0`, a sessão emite `AulaIniciada` uma única vez. A transição
   acontece em `avancar(agora)`, e `registrar(evento, agora)` chama `avancar(agora)` **antes** de aplicar o evento.
   Assim, um levantar que chega aos 5,5 s sem nenhum quadro intermediário produz `[AulaIniciada, AulaEncerrada]`, e não
   um cancelamento.
10. **Relógio defensivo:** a sessão guarda `ultimo: f64`, que começa em `0.0`. Um `agora` que não é finito ou que é
    menor que `ultimo` é trocado por `ultimo`. Assim o tempo nunca anda para trás e NaN nunca entra no estado.
11. **Número visível:** `ceil(5 - decorrido)`, limitado a 1..=5. Com decorrido 0,0 ou 0,999 o número é 5; com 1,0 é 4;
    com 4,99 é 1; com 5,0 a aula começa.
12. **Montagem dos testes:** `Levantou` de quem não está na fila é ignorado. `Sentou` de quem já está na fila só
    atualiza a carteira, sem emitir evento. Por isso `EstadoCena::com_ocupacao` com alunos já sentados começa em
    `Aguardando` (os pré-sentados não disparam contagem; isso fica documentado no doc-comment de `com_ocupacao`).

## Fora do escopo
- O conteúdo real da aula, as etapas, a lousa progressiva e a fala do professor (itens 5 e 6). Neste item, o "professor
  começa" é só a saudação na lousa mais o evento `AulaIniciada`.
- Controles de pausar ou continuar, voz e animação do professor.
- Contagem desenhada junto ao aluno. Ela aparece **só na lousa**.
- Turma com aulas por aluno (item 14). A sessão tem um único protagonista.
- Persistência, som e novas cores. O número usa `tema::GIZ`, que já existe. Nenhuma cor nova é criada.
- Mudar o comportamento de sentar ou levantar (`ocupacao.rs` ganha só `nome` público).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Evento::{Sentou, Levantou}` | `crates/olimpic-core/src/ocupacao.rs` | Entrada única de `Sessao::registrar` |
| `Ocupacao::nome` (hoje privada) | `ocupacao.rs` | Vira `pub fn nome`. É a única fonte do nome e do fallback "Aluno desconhecido" usados nos textos da sessão |
| `IdAluno`, `IdCarteira` | `alunos.rs`, `sala.rs` | Campos das fases e dos eventos |
| `Lcg` (gerador da propriedade) | módulo `tests` de `ocupacao.rs` | **Segundo uso**: extrair para `crates/olimpic-core/src/teste_aux.rs` (`#[cfg(test)] pub(crate) mod teste_aux;` em `lib.rs`). `ocupacao` e `sessao` passam a importá-lo de lá |
| `EstadoCena::aplicar` | `crates/olimpic-app/src/interacao.rs` | Ponto único onde cada evento de ocupação é repassado a `Sessao::registrar` |
| `escrever_em`, `texto_fixo`, `escrever_na_lousa` | `crates/olimpic-app/src/cena.rs` | `escrever_na_lousa` passa a receber `&ConteudoLousa` e desenha os três casos com os mesmos auxiliares |
| `tema::tamanho_titulo`, `tema::tamanho_texto`, `tema::GIZ` | `crates/olimpic-app/src/tema.rs` | Chamada e saudação. Só a fonte do número é nova (`tamanho_contagem`) |
| `cena`, `cena_com`, `retangulo` | `crates/olimpic-app/tests/comum/mod.rs` | Montagem dos testes novos |
| `rotulo`, `aluno_rect`, `sentados`, `arrastar`, `foco`, `c` | hoje privados em `tests/sentar_alunos.rs` | **Segundo uso**: mover para `tests/comum/mod.rs`. `sentar_alunos.rs` passa a importá-los de lá, sem mudar nenhuma asserção |
| `sala::RESOLUCOES_DE_REFERENCIA`, `ROTULO_LOUSA` | `sala.rs` | Teste "a contagem cabe na lousa" |

## Passos
1. **Extrair o `Lcg`.** Criar `crates/olimpic-core/src/teste_aux.rs` com `pub(crate) struct Lcg(pub u64)` e
   `pub(crate) fn proximo(&mut self, limite: u64) -> u64`, com o mesmo corpo de hoje. Em `lib.rs`, declarar
   `#[cfg(test)] pub(crate) mod teste_aux;`. Em `ocupacao.rs`, apagar a cópia local e usar `crate::teste_aux::Lcg`.
   Tornar `fn nome` público (`pub fn nome(&self, id: IdAluno) -> &str`) e atualizar o doc do módulo para apontar para
   `sessao` — arquivos: `crates/olimpic-core/src/{teste_aux.rs,lib.rs,ocupacao.rs}` — teste:
   `sequencia_longa_preserva_invariantes` continua passando (refatoração; é a prova de que nada mudou).

2. **Tipos e constantes da sessão.** Criar `crates/olimpic-core/src/sessao.rs` com o doc-comment das regras 1 a 12
   acima e:
   - `pub const DURACAO_CONTAGEM: f64 = 5.0;` (segundos);
   - `pub enum Fase { Aguardando, Contagem { aluno: IdAluno, carteira: IdCarteira, inicio: f64 }, AulaIniciada { aluno: IdAluno, carteira: IdCarteira } }`
     (`Debug, Clone, Copy, PartialEq`);
   - `pub enum EventoSessao { ContagemIniciada {aluno, carteira}, ContagemCancelada {aluno, carteira}, AulaIniciada {aluno, carteira}, AulaEncerrada {aluno, carteira} }`
     (`Debug, Clone, Copy, PartialEq, Eq`). O doc de `AulaIniciada` diz: "gancho do motor da aula (item 6)";
   - `pub struct Sessao { fase: Fase, presentes: Vec<(IdAluno, IdCarteira)>, ultimo: f64 }` com `Default`
     (`Aguardando`, fila vazia, `ultimo = 0.0`) e `pub fn fase(&self) -> Fase`.

   Declarar `pub mod sessao;` em `lib.rs` — arquivos: `sessao.rs`, `lib.rs` — teste: `inicio_aguardando` (o
   `Sessao::default().fase() == Fase::Aguardando`). Sem o passo, o teste não compila.

3. **Transições puras.** Em `impl Sessao`:
   - `fn relogio(&mut self, agora: f64) -> f64` (privada; regra 10);
   - `pub fn avancar(&mut self, agora: f64) -> Vec<EventoSessao>` (regra 9);
   - `pub fn registrar(&mut self, evento: &Evento, agora: f64) -> Vec<EventoSessao>` (chama `avancar` primeiro e depois
     aplica as regras 3 a 8 e 12);
   - `pub fn numero(&self, agora: f64) -> Option<u8>` (regra 11; `None` fora de `Contagem`; não muda o estado e usa
     `agora.max(ultimo)` quando `agora` é finito, senão `ultimo`);
   - `pub fn ate_proxima_mudanca(&self, agora: f64) -> Option<f64>`: `Some(s)` só em `Contagem`, com
     `restante = DURACAO_CONTAGEM - decorrido` e `s = restante - (restante.ceil() - 1.0)`, limitado a
     `[0.001, 1.0]`. Nunca devolve zero, porque `request_repaint_after(0)` faria o `Harness::run` estourar
     `max_steps`.

   Arquivo: `sessao.rs`. Testes no `mod tests` (todos com tempos absolutos que não começam em zero, para provar que
   só o decorrido importa):
   - `sentar_inicia_contagem_de_5`: `Sentou` com Ana na carteira 7 aos 10,0 s dá `[ContagemIniciada{ANA,c7}]`, e
     `numero(10.0) == Some(5)`;
   - `numeros_de_5_a_1`: decorrido 0,0 / 0,5 / 0,999 / 1,0 / 2,0 / 3,0 / 4,0 / 4,99 dá 5,5,5,4,3,2,1,1;
   - `aos_4_99_ainda_conta`: `avancar(14.99)` devolve `[]` e a fase continua `Contagem`;
   - `aos_5_00_exatos_a_aula_comeca`: `avancar(15.0)` devolve `[AulaIniciada{ANA,c7}]`, depois `numero == None`, e um
     segundo `avancar(20.0)` devolve `[]` (evento único);
   - `levantar_aos_2s_cancela`: `Levantou` aos 12,0 s dá `[ContagemCancelada{ANA,c7}]` e a fase `Aguardando`;
     `avancar(100.0)` devolve `[]`;
   - `levantar_depois_de_5s_sem_quadro_inicia_e_encerra`: sentou aos 10, levantou aos 15,5 sem `avancar` no meio, dá
     `[AulaIniciada, AulaEncerrada]`;
   - `outro_senta_durante_a_contagem_nao_reinicia`: Ana aos 10, Bruno aos 11 dá `[]`; `numero(11.0) == Some(4)`;
     aos 15,0 a aula é de Ana;
   - `contagem_passa_para_o_presente_mais_antigo`: Ana aos 10, Bruno aos 11, Clara aos 11,5; Ana levanta aos 12 e dá
     `[ContagemCancelada{ANA}, ContagemIniciada{BRUNO}]`; `avancar(16.99)` devolve `[]`; `avancar(17.0)` devolve
     `[AulaIniciada{BRUNO}]`;
   - `outro_levanta_nao_afeta`: Ana aos 10, Bruno aos 11, Bruno levanta aos 12 e dá `[]`; aos 15 a aula é de Ana;
   - `trocar_de_carteira_sozinho_reinicia`: `[Levantou c7, Sentou c9]` aos 12 dá `[ContagemCancelada{c7},
     ContagemIniciada{c9}]`; `AulaIniciada{ANA,c9}` sai aos 17,0 e não sai aos 16,99;
   - `durante_a_aula`: outro senta ou levanta e dá `[]`; o protagonista levanta e dá `[AulaEncerrada]` mais, se houver
     outro presente, `ContagemIniciada` dele;
   - `relogio_nao_volta_nem_aceita_nan`: depois de `avancar(15.0)` (aula iniciada), `avancar(3.0)` não muda nada;
     com a contagem iniciada aos 10, `avancar(f64::NAN)` e `avancar(f64::INFINITY)` não mudam a fase, e
     `numero(f64::NAN) == Some(5)`;
   - `montagem_ignora_quem_nao_esta_na_fila`: `Levantou` de quem nunca sentou dá `[]` e a fase `Aguardando`;
   - `ate_proxima_mudanca_entre_0_e_1`: decorrido 0 dá 1,0; decorrido 0,7 dá ≈0,3 (±1e-9); decorrido 4,99 dá ≈0,01;
     em `Aguardando` e em `AulaIniciada` dá `None`;
   - `sequencia_aleatoria_preserva_invariantes`: usa `teste_aux::Lcg` com semente fixa, 500 passos de comandos de
     `Ocupacao` (sentar, levantar, soltar) intercalados com `avancar(t)`, onde `t` cresce entre 0 e 2 s por passo, e
     os eventos são repassados a `registrar`. A cada passo valem:
     (a) `Aguardando` se e somente se nenhum aluno estiver sentado na `Ocupacao`;
     (b) o protagonista da fase está sentado na `Ocupacao` na carteira da fase;
     (c) todo `AulaIniciada` sai com `t - inicio >= 5.0` da `ContagemIniciada` correspondente;
     (d) o total de `AulaIniciada` é ≤ o total de `ContagemIniciada`.
     A mesma semente produz a mesma sequência de eventos.

   Cada teste falharia sem a regra correspondente: por exemplo, com `>` em vez de `>=`, `aos_5_00_exatos` falha; sem o
   `avancar` dentro de `registrar`, o teste do levantar sem quadro falha.

4. **Textos da sessão (só no core).** Em `sessao.rs`:
   - `pub const CONVITE: &str = "Vamos começar.";`;
   - `pub enum ConteudoLousa { Identidade, Contagem { chamada: String, numero: u8 }, Inicio { saudacao: String, convite: &'static str } }`;
   - `pub fn conteudo_lousa(&self, agora: f64, ocupacao: &Ocupacao) -> ConteudoLousa`: chamada `"{nome}, a aula começa
     em"` e saudação `"Olá, {nome}!"` (a saudação não depende da hora do dia, que não é injetada);
   - `pub fn aviso(e: &EventoSessao, ocupacao: &Ocupacao) -> Option<String>`: `ContagemCancelada` dá
     `"{nome} levantou da carteira {n}: contagem cancelada"`; `AulaEncerrada` dá
     `"{nome} levantou da carteira {n}: aula encerrada"`; os outros eventos dão `None`.

   Arquivo: `sessao.rs`. Teste: `textos_exatos` confere as quatro strings e os três casos de `conteudo_lousa`. Com 25
   alunos, o nome vem de `Ocupacao::nome` e cai em "Aluno desconhecido" para um id inexistente.

5. **Mover os auxiliares de teste do app.** Mover `c`, `rotulo`, `aluno_rect`, `situacao`, `sentados`, `arrastar` e
   `foco` (mais as constantes `ANA`, `BRUNO`, `CLARA`) de `tests/sentar_alunos.rs` para `tests/comum/mod.rs`, como
   `pub`. Acrescentar:
   - `pub fn no_instante(h: &mut Harness<'_, EstadoCena>, t: f64)`, que faz `h.input_mut().time = Some(t); h.run();`.
     O `RawInput::take` do egui 0.38 preserva `time`, então o relógio fica **congelado** em `t` até a próxima chamada,
     e os passos do `Harness` não somam o `step_dt` de 0,25 s;
   - `pub fn atraso_de_repaint(h: &Harness<'_, EstadoCena>) -> Duration`, que lê
     `h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay`.

   Arquivos: `crates/olimpic-app/tests/{comum/mod.rs,sentar_alunos.rs}` — teste: `cargo test -p olimpic-app --test
   sentar_alunos` continua com 11 passando, sem mudar nenhuma asserção.

6. **Sessão no estado da cena.** Em `crates/olimpic-app/src/interacao.rs`, `EstadoCena` ganha `sessao: Sessao`,
   `agora: f64` e `eventos_sessao: Vec<EventoSessao>`, além de:
   - `pub fn sessao(&self) -> &Sessao`;
   - `pub fn agora(&self) -> f64`;
   - `pub fn drenar_eventos_sessao(&mut self) -> Vec<EventoSessao>`, com o doc "gancho do motor da aula (item 6)";
   - `pub(crate) fn avancar(&mut self, agora: f64)`, que guarda `agora`, chama `self.sessao.avancar(agora)` e acumula
     os eventos.

   Em `aplicar(Ok(eventos))`, cada evento vai para `self.sessao.registrar(e, self.agora)`. Os eventos da sessão são
   acumulados, e o aviso segue esta regra: começa como hoje (`descrever_evento` do último evento de ocupação); se
   algum evento da sessão tiver `sessao::aviso(..)` igual a `Some(texto)`, o último desses textos substitui o aviso.
   Assim o "Ana sentou na carteira 7" atual continua igual, porque `ContagemIniciada` não tem aviso. Documentar em
   `com_ocupacao` a regra 12. Arquivo: `interacao.rs` — teste: passos 7 e 8.

7. **Desenho e repaint.** Em `crates/olimpic-app/src/cena.rs`, `cena_sala`:
   1. Na primeira linha, chamar `let agora = ui.input(|i| i.time); estado.avancar(agora);`.
   2. Mover a chamada de `escrever_na_lousa` para **depois** do laço dos avatares, para que um sentar ou levantar
      tratado neste quadro já apareça na lousa no mesmo quadro. Sem isso, o `Harness::run` para no primeiro quadro,
      porque o repaint tem atraso maior que zero, e o "5" não apareceria. O fundo da lousa continua sendo desenhado
      antes, e a ordem de pintura não muda nada visível, porque os avatares não ficam sobre o quadro.
   3. `escrever_na_lousa(ui, quadro, &estado.sessao().conteudo_lousa(agora, estado.ocupacao()))` passa a fazer
      `match`:
      - `Identidade`: exatamente o que faz hoje;
      - `Contagem`: a chamada em `tamanho_texto`, seguida do número com `.strong()` em `tema::tamanho_contagem`;
      - `Inicio`: a saudação com `.strong()` em `tamanho_titulo`, seguida do convite em `tamanho_texto`.

      Tudo usa `texto_fixo`, cada texto vira um nó de acessibilidade com o próprio texto, e a cor é `tema::GIZ`.
   4. No fim: `if let Some(s) = estado.sessao().ate_proxima_mudanca(agora) { ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(s)); }`.

   Em `crates/olimpic-app/src/tema.rs`, criar `pub fn tamanho_contagem(altura_quadro: f32) -> f32 { (0.5 *
   altura_quadro).clamp(28.0, 200.0) }`. Em `crates/olimpic-app/src/lib.rs`, `OlimpicApp::ui` drena também
   `drenar_eventos_sessao()` e troca o comentário por `// item 6: o motor da aula consome EventoSessao::AulaIniciada`.
   Arquivos: `cena.rs`, `tema.rs`, `lib.rs` — teste: passo 8.

8. **Testes de tela com relógio simulado.** Criar `crates/olimpic-app/tests/contagem_inicio.rs`. Todos os testes
   chamam `no_instante` antes de qualquer interação, e Ana senta pelo teclado (Tab, Enter, Enter, carteira 1), para
   o ponteiro não abrir dica com repaint próprio.
   - `contagem_aparece_e_conta_ate_a_aula`: aos 100,0 s Ana senta. A lousa tem `chamada` e `"5"`, e os dois
     retângulos ficam dentro de `ROTULO_LOUSA`. Aos 101,0 aparece "4", aos 102,0 "3", aos 103,0 "2", aos 104,0 "1" e
     aos 104,99 ainda "1". Aos 105,0 não há nó "1"; há "Olá, Ana!" e `CONVITE` dentro da lousa, e
     `drenar_eventos_sessao() == [ContagemIniciada{ANA,c1}, AulaIniciada{ANA,c1}]`. Esse teste falharia sem o passo 7
     (lousa com a identidade) ou sem o passo 6 (sessão não alimentada);
   - `levantar_cancela_a_contagem`: Ana senta aos 100 e aos 102 aperta L. Não há nó de número, `identidade::NOME_APP`
     volta à lousa e `aviso() == sessao::aviso(&ContagemCancelada{ANA,c1}, ocupacao)`. Aos 110 nenhum `AulaIniciada`
     é drenado e `fase() == Aguardando`;
   - `pede_repaint_so_durante_a_contagem`: antes de sentar, `atraso_de_repaint > 1 s`. Depois de sentar aos 100,0,
     fica `0 < atraso <= 1 s`. Aos 100,7, fica entre 0,29 s e 0,31 s. Aos 105,0 (aula iniciada), volta a ser `> 1 s`.
     Sem o passo 7.4, o atraso durante a contagem seria `Duration::MAX` e o teste falharia;
   - `segundo_aluno_nao_reinicia_e_herda_ao_cancelar`: Ana senta aos 100. Aos 101, Tab vai para Bruno, que senta com
     Enter Enter (carteira 2), e a lousa continua com a chamada de Ana e "4". Aos 102, `key_press_modifiers(SHIFT,
     Tab)` volta para Ana, e L faz Ana levantar. Se o Shift+Tab não focar Ana, usar `arrastar` de Ana até
     `ROTULO_ESPERA`. Depois disso a lousa mostra a chamada de Bruno e "5". Aos 106,99 ainda há contagem; aos 107,0
     aparece "Olá, Bruno!";
   - `contagem_e_saudacao_cabem_na_lousa`: para cada `sala::RESOLUCOES_DE_REFERENCIA`, Ana senta aos 100. A chamada e o
     "5" ficam dentro do retângulo de `ROTULO_LOUSA`. Aos 105, a saudação e o convite também ficam dentro dele.

   Arquivo: `contagem_inicio.rs`.

9. **Portão.** Rodar `source scripts/cargo-env.sh && bash scripts/check.sh --quick`, corrigir o que o fmt e o clippy
   apontarem e fazer o commit no branch `feat/contagem-inicio`.

## Paralelismo
Sequencial. O item é pequeno (P), os passos 6 a 8 do app dependem da API do core definida nos passos 2 a 4, e o
passo 5 mexe em `tests/comum/mod.rs`, que os testes novos usam. Dividir em worktrees custaria mais do que economiza.

## Ordem de merge
feat/contagem-inicio

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core sessao` → ≥ 15 testes passando, 0 falhas.
- [ ] `cargo test -p olimpic-core` → ≥ 58 passando (43 de hoje mais ≥ 15 novos), 0 falhas; os 15 de `ocupacao`
      continuam lá.
- [ ] `cargo test -p olimpic-app --test contagem_inicio` → 5 passando.
- [ ] `cargo test -p olimpic-app --test sentar_alunos` → 11 passando, e `--test cena_sala` → 4 passando. As asserções
      não mudam; só os auxiliares foram movidos para `comum`.
- [ ] `grep -rnE "Instant|SystemTime|chrono|std::time" crates/olimpic-core/src` → nenhuma linha (o relógio é
      injetado).
- [ ] `grep -rn "Color32::from_rgb" crates/olimpic-app/src | grep -v tema.rs` → nenhuma linha.
- [ ] `grep -rnE '"[^"]*(aula|Olá|começar|contagem)[^"]*"' crates/olimpic-app/src` → nenhuma linha (os textos estão no
      core).
- [ ] `grep -n "struct Lcg" -r crates/olimpic-core/src` → uma única linha, em `teste_aux.rs`.
- [ ] `bash scripts/check.sh` passa (o portão completo inclui o clippy WASM, o `trunk build` e o smoke headless).
- [ ] Manual: em `bash scripts/app.sh serve`, ao arrastar Ana até uma carteira, a lousa mostra "Ana, a aula começa
      em" e o número 5, que cai até 1, um por segundo; em seguida aparecem "Olá, Ana!" e "Vamos começar.". Ao arrastar
      Ana de volta antes do fim, o aviso diz "Ana levantou da carteira N: contagem cancelada" e a lousa volta à
      identidade.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `Harness::run` para no primeiro quadro (repaint com atraso maior que zero), e a lousa ainda mostra o estado de antes do comando | alta se ignorado | Passo 7.2: desenhar o texto da lousa depois dos avatares. O teste `contagem_aparece...` confere o "5" logo depois do Enter |
| `request_repaint_after(0)` faz o `run` estourar `max_steps` (pânico) | média | `ate_proxima_mudanca` é limitado a `[0.001, 1.0]`, com teste no core |
| O relógio implícito do kittest (0,25 s por passo, quando `time` é `None`) faz a contagem andar nos testes antigos | baixa | Nenhum teste antigo tem 20 passos depois de sentar. Os testes novos congelam o tempo com `no_instante` |
| A dica (`on_hover_text`) pede repaint próprio e confunde o teste de repaint | média | Sentar pelo teclado nesse teste, sem ponteiro sobre avatares |
| O número grande não cabe no quadro em telas pequenas | baixa | `tamanho_contagem` limitado e teste em todas as `RESOLUCOES_DE_REFERENCIA` |
| Rótulo "5" ambíguo para `get_by_label` | baixa | Os números das carteiras são pintados com `painter.text` e não criam nó de acessibilidade. Os nós das carteiras são "Carteira N" |
| Shift+Tab não volta o foco para Ana no kittest | baixa | O teste usa `arrastar` (de `comum`) como alternativa |
| Mudar o aviso quebra `arrastar_ate_carteira_livre_senta` | baixa | `ContagemIniciada` não tem aviso. Só o cancelamento e o encerramento substituem o texto |

## Ressalvas pendentes afetadas
Nenhuma (a tabela de "Ressalvas pendentes" do ROADMAP está vazia).
