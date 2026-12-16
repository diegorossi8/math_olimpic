# Plano: sentar-alunos

**Item do roadmap:** Mover e sentar alunos: arrastar e soltar (e teclado) até uma carteira livre; o aluno senta;
carteira ocupada recusa; o aluno pode levantar.
**Tipo de entrega:** ui (lógica no `olimpic-core`; os testes do core seguem a rubrica `codigo`)   **Data:** 2026-12-05

## Objetivo
Ao abrir o app, três alunos (Ana, Bruno e Clara) estão de pé numa **área de espera** no piso da sala. O usuário
arrasta um aluno com o mouse até uma carteira, ou usa o teclado: Tab para escolher o aluno, Enter para pegá-lo,
setas para escolher a carteira e Enter para confirmar. Se a carteira estiver livre, o aluno senta e aparece na
cadeira. Se estiver ocupada, a ação é recusada e um aviso diz por quê. O aluno levanta quando é arrastado para fora
das carteiras ou com a tecla L (ou Backspace), e volta para a área de espera. Toda regra fica numa máquina de estados
pura no core (`ocupacao::Ocupacao`). Cada transição devolve eventos (`Evento::Sentou { aluno, carteira }` e
`Evento::Levantou { .. }`), que o item 4 vai consumir.

## Fora do escopo
- Contagem de 5 s, início da aula e qualquer uso de relógio (item 4). Neste item os eventos são gerados e
  **descartados** por `OlimpicApp::ui` (via `drenar_eventos`), com um comentário apontando para o item 4.
- Aluno de pé em posição livre no piso. Decisão deste plano: o aluno de pé fica **sempre na sua vaga** da área de
  espera, que é fixa pela ordem do aluno na lista. Assim a posição não depende da resolução e nenhum aluno fica em
  cima de uma carteira depois de redimensionar a janela. Soltar fora de uma carteira devolve o aluno à vaga.
- Criar, remover ou renomear alunos; perfis e persistência (localStorage); vários alunos com aulas próprias (item 14).
- Clicar numa carteira para sentar (o mouse usa arrastar; carteiras continuam só com `Sense::hover`, para o Tab
  não passar por 24 carteiras).
- Animações de caminhada e transições com tempo.
- Ressalvas D1 e D2 (`check.local.sh`, `test-cargo-env.sh`): não tocar.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `layout_sala`, `LayoutSala`, `Retangulo` (`contem`, `sobrepoe`, `encolhido`, `uniao`), `Grade`, `GRADES`, `IdCarteira`, `ids_carteiras`, `TOTAL_CARTEIRAS`, `RESOLUCOES_DE_REFERENCIA` | `crates/olimpic-core/src/sala.rs` | O layout ganha a área de espera, as vagas, a faixa de aviso e o teste de ponto. `Grade` ganha `id`/`vizinha`. A ocupação é guardada por `IdCarteira`, que é estável entre resoluções |
| Invariantes de teste `conferir_invariantes`, `em_todos`, `tamanhos` | `sala.rs` (`mod tests`) | A nova invariante `espera_livre` entra em `conferir_invariantes` e é rodada por `em_todos` (sem novo laço de resoluções) |
| `para_rect`, `rotular` | `crates/olimpic-app/src/cena.rs` | Conversão única Retangulo → Rect; rótulos de acessibilidade da área de espera |
| Padrão `scope_builder` + `set_clip_rect` + `ui.label(RichText)` de `escrever_na_lousa` | `cena.rs` | É usado pela **segunda vez** no aviso. Por isso será extraído para `fn escrever_em(ui, rect, conteudo: impl FnOnce(&mut egui::Ui))`, usado pela lousa e pelo aviso |
| Paleta, fórmulas de fonte e `razao_contraste` (teste) | `crates/olimpic-app/src/tema.rs` | Novas cores e tamanhos entram só aqui, e o teste de contraste existente ganha os novos pares |
| `Harness::builder().with_size(..)`, `get_by_label`, `Node::rect` | `crates/olimpic-app/tests/cena_sala.rs` | Passa para `build_ui_state(cena_sala, EstadoCena::default())`. Os auxiliares `cena`/`retangulo` vão para `tests/comum/mod.rs`, compartilhado pelos dois arquivos de teste |
| `Harness::drag_at` / `hover_at` / `drop_at` / `key_press` / `state()` / `set_size` e `Node::is_focused` | `egui_kittest 0.38` (`lib.rs:676-835`, `node.rs:199`) | Simulam o arraste e o teclado e inspecionam o `EstadoCena` |
| Enter/Espaço como clique no widget focado; ação Click do accesskit | `egui-0.38.0/src/context.rs:1776-1789` | `Response::clicked()` do avatar serve para "pegar" e "confirmar" pelo teclado e pelo leitor de tela, sem tratar Enter à mão |
| `Memory::set_focus_lock_filter` + `EventFilter { horizontal_arrows, vertical_arrows, escape }` | `egui-0.38.0/src/memory/mod.rs:929`, `data/input/event_filter.rs` | Durante a escolha de carteira, as setas e o Esc vão para o avatar e o foco não pula para outro widget |
| `scripts/smoke-web.sh --capturas DIR` | `scripts/` | Capturas do estado inicial (3 alunos na área de espera) para o crítico. Sem mudança no script |

## Passos

1. **Layout: área de espera, vagas, aviso, ponto → carteira e navegação na grade (core).** Em
   `crates/olimpic-core/src/sala.rs`:
   - Constantes: `PROPORCAO_ESPERA: f32 = 0.16` (espessura da área de espera em relação ao menor lado da área útil
     do piso), `ASPECTO_ALUNO: f32 = 0.6` (largura/altura do avatar de pé), `ROTULO_ESPERA: &str = "Área de espera"`.
   - `Retangulo::contem_ponto(&self, x: f32, y: f32) -> bool` (bordas inclusas).
   - `Grade::id(&self, fileira: u8, coluna: u8) -> IdCarteira` (`(fileira − 1) × colunas + coluna`) e
     `Grade::posicao(&self, id: IdCarteira) -> Option<(u8, u8)>` (fileira, coluna; `None` fora de 1..=24). O
     `layout_sala` passa a usar `grade.id(fileira, coluna)`, para que a fórmula fique num lugar só.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Direcao { Cima, Baixo, Esquerda, Direita }` e
     `Grade::vizinha(&self, id: IdCarteira, d: Direcao) -> IdCarteira`. `Cima` vai para a fileira − 1 (em direção à
     lousa). Na borda, o id fica onde está (sem dar a volta). Um id inválido é devolvido sem mudança.
   - `LayoutSala` ganha `pub espera: Retangulo` e `pub aviso: Retangulo`. Em `layout_sala`, depois de
     `let area = piso.encolhido(margem)`:
     `espessura = PROPORCAO_ESPERA × min(area.largura, area.altura)`. Se `area.largura ≥ area.altura`, a área de
     espera é uma **coluna à esquerda** (`x = area.x`, largura = `espessura`, altura = `area.altura`) e as carteiras
     usam `area` sem `espessura + margem` à esquerda. Senão, é uma **faixa no fundo** (y = `area.base() − espessura`,
     largura total) e as carteiras usam `area` sem `espessura + margem` embaixo. `escolher_grade` e o laço das
     carteiras passam a usar essa área restante. Contas de conferência: em 1280×720 a área restante é ≈ 1169×422 e
     a grade continua 6×4 (métrica 0,14 contra 0,43 da 8×3); em 720×1280 a área restante é ≈ 691×671 e a grade
     continua 4×6 (0,03 contra 0,54 da 3×8).
   - `aviso`: `altura = clamp(0.05 × H, 24, 44)`, `largura = min(0.6 × W, W − 2 × margem)`, centralizado na
     horizontal, `y = H − margem − altura`. É uma faixa sobreposta ao rodapé do piso, desenhada só quando há aviso.
   - `LayoutSala::vaga_espera(&self, ordem: usize, total: usize) -> Option<Retangulo>` (`None` se
     `ordem ≥ total` ou `total == 0`). A `espera` é dividida em `total` células iguais ao longo do lado maior. Em
     cada célula, o avatar é centralizado com `altura = min(0.9 × célula.altura, 0.9 × célula.largura / ASPECTO_ALUNO)`
     e `largura = ASPECTO_ALUNO × altura`.
   - `LayoutSala::carteira_em(&self, x: f32, y: f32) -> Option<IdCarteira>`: a carteira cuja `area()` contém o
     ponto (coordenadas relativas à tela do layout).
   - `Carteira::lugar_aluno(&self) -> Retangulo`: onde o aluno sentado é desenhado. `x` e `largura` são os da
     `cadeira`; `y = mesa.base() − 0.25 × cadeira.altura`; `altura = cadeira.base() − y`. Fica dentro de `area()`.
   - Testes novos em `mod tests` (13 → 19). A função `espera_livre(l)` entra em `conferir_invariantes`. Ela confere
     que a espera fica dentro de `piso` e não sobrepõe nenhuma carteira, a lousa nem o professor.
     14. `area_de_espera_livre` → `em_todos(espera_livre)`, mais uma checagem: em 1280×720 a espera é uma coluna
         (`espera.altura > espera.largura`) e em 720×1280 é uma faixa (`espera.largura > espera.altura`).
     15. `vagas_de_espera_dentro_e_disjuntas`: em todos os tamanhos, para `total` de 1 a 6, cada vaga fica dentro de
         `espera`, os pares não se sobrepõem, `vaga_espera(total, total)` é `None` e a razão largura/altura da vaga é
         `ASPECTO_ALUNO` (±1e-3).
     16. `carteira_em_ponto`: o centro de cada `area()` devolve o próprio id; o centro da `espera`, da `lousa` e o
         ponto (−1, −1) devolvem `None`.
     17. `grade_id_e_vizinha`: com a grade 6×4, `id(2, 1) == IdCarteira(7)`, `posicao(IdCarteira(7)) == Some((2, 1))`,
         `posicao(IdCarteira(0))` e `posicao(IdCarteira(25))` são `None`. `vizinha(1, Esquerda) == 1`,
         `vizinha(1, Direita) == 2`, `vizinha(1, Baixo) == 7`, `vizinha(7, Cima) == 1`, `vizinha(6, Direita) == 6`,
         `vizinha(24, Baixo) == 24` e `vizinha(IdCarteira(0), Baixo) == IdCarteira(0)`. Para cada grade de `GRADES`, o
         round-trip `id(posicao(id))` dá o mesmo id nos 24 ids.
     18. `lugar_do_aluno_dentro_da_carteira`: em todos os tamanhos, `area().contem(&lugar_aluno())` e
         `lugar_aluno()` não sobrepõe a `area()` de nenhuma outra carteira.
     19. `faixa_de_aviso_dentro_da_tela`: em todos os tamanhos, `tela.contem(&aviso)`, `aviso.y ≥ piso.y` e a faixa
         fica centralizada (|centro − W/2| < 1e-3).
     O `rotulos_da_sala` passa a conferir também `ROTULO_ESPERA == "Área de espera"`.
   — arquivos: `crates/olimpic-core/src/sala.rs`
   — teste: `cargo test -p olimpic-core sala::` → 19 passed. Os 13 testes antigos continuam passando, inclusive o
   `grade_conforme_o_tamanho` (6×4 e 4×6). Se a espera sobrepuser uma carteira, `espera_livre` falha em todas as
   resoluções.

2. **Alunos iniciais num só lugar (core).** Criar `crates/olimpic-core/src/alunos.rs` e declarar `pub mod alunos;`
   em `lib.rs`. Conteúdo:
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct IdAluno(pub u8)`.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Rgb(pub u8, pub u8, pub u8)`: cor da camiseta, parte da
     identidade do aluno (o app só converte para `Color32` em `tema.rs`).
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Aluno { pub id: IdAluno, pub nome: &'static str, pub camiseta: Rgb }`
     e `Aluno::inicial(&self) -> char` (primeira letra do nome, desenhada na camiseta).
   - `pub const ALUNOS_INICIAIS: [Aluno; 3]`: Ana `#6A3FA0` (roxo), Bruno `#9C4A1A` (castanho), Clara `#0F6670`
     (azul-petróleo). São cores escuras, para que a inicial em branco tenha contraste ≥ 4,5:1, e distintas do verde e
     do vermelho do destaque.
   - Testes: `alunos_iniciais_distintos` (ids 1, 2 e 3, nomes não vazios e distintos, camisetas distintas) e
     `inicial_do_nome` (`'A'`, `'B'`, `'C'`).
   — arquivos: `crates/olimpic-core/src/alunos.rs` (novo), `crates/olimpic-core/src/lib.rs`
   — teste: `cargo test -p olimpic-core alunos::` → 2 passed.

3. **Máquina de estados da ocupação (core).** Criar `crates/olimpic-core/src/ocupacao.rs` e declarar
   `pub mod ocupacao;`. Sem egui e sem relógio. Tudo em `BTreeMap`, para a ordem ser determinística.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Situacao { EmPe, Sentado(IdCarteira) }`.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Evento { Sentou { aluno: IdAluno, carteira: IdCarteira }, Levantou { aluno: IdAluno, carteira: IdCarteira } }`
     é o contrato com o item 4: `Sentou` inicia a contagem e `Levantou` a cancela.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Recusa { CarteiraOcupada { carteira: IdCarteira, por: IdAluno }, CarteiraInexistente(IdCarteira), AlunoDesconhecido(IdAluno), JaEstaEmPe(IdAluno) }`.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Escolha { pub aluno: IdAluno, pub alvo: IdCarteira }`
     (escolha de carteira pelo teclado), com `Escolha::mover(self, grade: &Grade, d: Direcao) -> Escolha` (usa
     `Grade::vizinha`).
   - `#[derive(Debug, Clone, PartialEq)] pub struct Ocupacao { alunos: Vec<Aluno>, sentados: BTreeMap<IdAluno, IdCarteira> }`
     com `Default` = `com_alunos(&ALUNOS_INICIAIS)` e os métodos:
     - `com_alunos(alunos: &[Aluno]) -> Ocupacao`: ids repetidos ficam só com o primeiro; todos começam de pé.
     - `alunos(&self) -> &[Aluno]`, `aluno(&self, id) -> Option<&Aluno>`,
       `ordem(&self, id) -> Option<usize>` (índice na lista, que define a vaga de espera),
       `situacao(&self, id) -> Option<Situacao>`, `ocupante(&self, c: IdCarteira) -> Option<IdAluno>`.
     - `pode_sentar(&self, aluno, carteira) -> Result<(), Recusa>`. É a **regra única**, usada pelo comando e pelo
       destaque verde/vermelho. Aluno desconhecido → `AlunoDesconhecido`; carteira fora de 1..=`TOTAL_CARTEIRAS` →
       `CarteiraInexistente`; carteira com outro aluno → `CarteiraOcupada { carteira, por }`. A carteira livre ou a
       do próprio aluno → `Ok(())`.
     - `sentar(&mut self, aluno, carteira) -> Result<Vec<Evento>, Recusa>`: chama `pode_sentar` e, se recusar, não
       muda o estado. Na mesma carteira em que já está → `Ok(vec![])`, sem evento, para não reiniciar a contagem do
       item 4. Sentado em outra → `[Levantou { antiga }, Sentou { nova }]`. De pé → `[Sentou]`.
     - `levantar(&mut self, aluno) -> Result<Evento, Recusa>`: sentado → libera a carteira e devolve `Levantou`;
       de pé → `JaEstaEmPe`; desconhecido → `AlunoDesconhecido`.
     - `soltar(&mut self, aluno, alvo: Option<IdCarteira>) -> Result<Vec<Evento>, Recusa>` (fim do arraste):
       `Some(c)` → `sentar(aluno, c)`. Se recusar, o aluno fica onde estava: de pé na vaga ou na carteira antiga.
       `None` (soltou fora das carteiras) → se estava sentado, `[Levantou]` (volta à vaga); se estava de pé,
       `Ok(vec![])`.
     - `iniciar_escolha(&self, aluno) -> Option<Escolha>`: o alvo inicial é a carteira do aluno, se ele está sentado;
       senão, a primeira carteira livre por id; se todas estiverem ocupadas, `IdCarteira(1)`. Aluno desconhecido →
       `None`.
     - `confirmar(&mut self, e: &Escolha) -> Result<Vec<Evento>, Recusa>` = `sentar(e.aluno, e.alvo)`.
   - Textos (todos os textos visíveis desta feature ficam no core): `rotulo_aluno(&self, id) -> String`
     (`"Ana, em pé"` / `"Ana, na carteira 7"`), `descrever_evento(&self, &Evento) -> String`
     (`"Ana sentou na carteira 7"` / `"Ana levantou da carteira 7"`), `descrever_recusa(&self, &Recusa) -> String`
     (`"A carteira 7 está ocupada por Bruno"`, `"A carteira 25 não existe"`, `"Aluno desconhecido"`,
     `"Ana já está em pé"`), `descrever_escolha(&self, &Escolha) -> String`
     (`"Ana → carteira 7 (livre). Setas mudam, Enter senta, Esc cancela."`; com o alvo ocupado,
     `"(ocupada por Bruno)"`) e a constante `AJUDA_ALUNO: &str =
     "Arraste até uma carteira livre. Teclado: Enter pega, setas escolhem, Enter senta, L levanta."` (dica ao passar
     o mouse no avatar).
   - Testes em `mod tests` (15):
     1. `inicio_todos_em_pe_e_carteiras_livres`: 3 alunos `EmPe` e `ocupante` `None` nas 24 carteiras.
     2. `sentar_em_carteira_livre_gera_sentou`: `sentar(Ana, 7)` → `Ok([Sentou{Ana,7}])`, `ocupante(7) == Some(Ana)`.
     3. `carteira_ocupada_recusa_sem_mudar_estado`: Bruno na 7; `sentar(Ana, 7)` →
        `Err(CarteiraOcupada{7, Bruno})`; o `Ocupacao` fica igual (`==`) ao de antes.
     4. `sentar_na_propria_carteira_nao_gera_evento` → `Ok(vec![])`.
     5. `trocar_de_carteira_gera_levantou_e_sentou`: Ana 7 → 9 dá `[Levantou{Ana,7}, Sentou{Ana,9}]` e a 7 fica livre.
     6. `levantar_libera_a_carteira` → `Ok(Levantou{Ana,7})`, Ana `EmPe`, 7 livre.
     7. `levantar_quem_esta_em_pe_recusa` → `Err(JaEstaEmPe(Ana))`.
     8. `carteira_inexistente_recusa`: ids 0 e 25.
     9. `aluno_desconhecido_recusa`: `IdAluno(99)` em `sentar`, `levantar`, `soltar` e `iniciar_escolha` (`None`).
     10. `soltar_fora_levanta_ou_nao_faz_nada`: sentado → `[Levantou]`; de pé → `[]`.
     11. `soltar_em_ocupada_mantem_na_carteira_antiga`: Ana na 3, Bruno na 7; `soltar(Ana, Some(7))` → recusa e Ana
         continua `Sentado(3)`.
     12. `escolha_alvo_inicial_e_movimento`: de pé → 1ª livre (Bruno na 1 → alvo 2); sentado na 9 → alvo 9; com
         `com_alunos` de 25 alunos (ids 1..=25) e 24 sentados → alvo 1. `mover` com a grade 6×4: 2 → Baixo → 8.
         `confirmar` com o alvo livre senta.
     13. `com_alunos_ignora_id_repetido`: `[Ana, Ana']` com o mesmo id → 1 aluno.
     14. `textos_exatos`: as frases acima, comparadas com `assert_eq!`.
     15. `sequencia_longa_preserva_invariantes`: um gerador congruencial linear com semente fixa (sem crate `rand`)
         gera 500 comandos aleatórios (sentar/levantar/soltar com alunos 1..=4 e carteiras 0..=25). Depois de cada
         comando: nenhuma carteira tem dois alunos; `ocupante(c) == Some(a)` ⇔ `situacao(a) == Some(Sentado(c))`;
         uma recusa não muda o estado; o nº de `Sentou` − nº de `Levantou` acumulados = nº de sentados. Rodar duas
         vezes com a mesma semente dá o mesmo estado final (`==`).
   — arquivos: `crates/olimpic-core/src/ocupacao.rs` (novo), `crates/olimpic-core/src/lib.rs`
   — teste: `cargo test -p olimpic-core ocupacao::` → 15 passed. Sem a checagem de ocupada, os testes 3, 11 e 15
   falham; se `sentar` repetido emitir evento, o 4 falha.

4. **Tema: cores e tamanhos novos (app).** Em `crates/olimpic-app/src/tema.rs`:
   - Cores: `ESPERA` (piso da área de espera, mais claro que `PISO`), `ALVO_LIVRE` (verde, ex. `#2E9E4F`),
     `ALVO_OCUPADO` (vermelho, ex. `#C62828`), `AVISO_FUNDO` (escuro, ex. `#263238`), `AVISO_TEXTO` (= branco gelo),
     `TEXTO_CAMISETA` (branco), `NOME_ALUNO` (escuro, sobre `ESPERA`), `ALUNO_PELE`, `ALUNO_CALCA`.
   - `pub fn cor_aluno(a: &Aluno) -> Color32` (de `a.camiseta`). É o único `Color32::from_rgb` fora das constantes,
     ainda dentro de `tema.rs`.
   - `pub fn tamanho_nome(altura_vaga: f32) -> f32` = `clamp(0.14 × h, 10, 16)` e
     `pub fn tamanho_aviso(altura_aviso: f32) -> f32` = `clamp(0.5 × h, 12, 20)`.
   - Novo teste `contraste_alunos_e_aviso`: `TEXTO_CAMISETA` sobre `cor_aluno` de cada `ALUNOS_INICIAIS` ≥ 4,5;
     `AVISO_TEXTO` sobre `AVISO_FUNDO` ≥ 4,5; `NOME_ALUNO` sobre `ESPERA` ≥ 4,5; `ALVO_LIVRE` e `ALVO_OCUPADO` sobre
     `MESA` ≥ 3,0 (objeto gráfico, WCAG 1.4.11). Reusa a `razao_contraste` existente.
   — arquivos: `crates/olimpic-app/src/tema.rs`
   — teste: `cargo test -p olimpic-app --lib tema::` → 2 passed. O teste falha se alguém trocar uma camiseta por
   uma cor clara.

5. **Estado da cena e tradução de eventos (app).** Criar `crates/olimpic-app/src/interacao.rs` e reexportar em
   `lib.rs` (`pub use interacao::{Destaque, EstadoCena};`):
   - `#[derive(Default)] pub struct EstadoCena { ocupacao: Ocupacao, arraste: Option<Arraste>, escolha: Option<Escolha>, destaque: Option<Destaque>, aviso: Option<String>, eventos: Vec<Evento> }`,
     com `struct Arraste { aluno: IdAluno, pos: egui::Pos2 }` (privado; `pos` é a última posição conhecida do
     ponteiro).
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Destaque { pub carteira: IdCarteira, pub livre: bool }`.
     `livre` = `ocupacao.pode_sentar(aluno, carteira).is_ok()`.
   - API pública: `com_ocupacao(Ocupacao) -> Self` (montagem dos testes), `ocupacao(&self) -> &Ocupacao`,
     `escolha(&self) -> Option<Escolha>`, `destaque(&self) -> Option<Destaque>`, `aviso(&self) -> Option<&str>` e
     `drenar_eventos(&mut self) -> Vec<Evento>` (o item 4 vai consumir daqui).
   - Uma função privada `aplicar(&mut self, r: Result<Vec<Evento>, Recusa>)` concentra o pós-comando. Com `Ok`,
     acrescenta os eventos em `eventos` e põe no aviso o `descrever_evento` do último evento; com `Ok(vec![])`, não
     muda o aviso. Com `Err`, põe no aviso o `descrever_recusa`. Todo comando passa por ela.
   - Tradução, chamada por `cena_sala` para cada aluno (em ordem de `ocupacao.alunos()`, para o Tab seguir sempre
     Ana → Bruno → Clara), a partir da `egui::Response` de `ui.interact(rect_do_aluno, id, Sense::click_and_drag())`:
     - **Arraste:** em `drag_started()` → `arraste = Some(..)`, `escolha = None`, `aviso = None`. Enquanto
       `dragged()` → atualiza `pos` com `interact_pointer_pos()` (só se `Some`), calcula
       `layout.carteira_em(pos − origem)` → `destaque`. Em `drag_stopped()` → usa a **última `pos` guardada** (o
       `drop_at` do kittest manda `PointerGone` no mesmo quadro) e chama
       `aplicar(ocupacao.soltar(aluno, carteira_em(pos)))`; depois `arraste = None`, `destaque = None`. Cursor: `Grab`
       ao passar o mouse e `Grabbing` enquanto arrasta.
     - **Teclado:** `clicked()` (Enter, Espaço, clique do mouse ou ação Click do leitor de tela) sem escolha ativa
       deste aluno → `escolha = ocupacao.iniciar_escolha(aluno)` e aviso = `descrever_escolha`. Com escolha ativa
       deste aluno → `aplicar(ocupacao.confirmar(&e))`; com `Ok`, `escolha = None`, e com recusa ela continua.
       Enquanto houver escolha e o avatar tiver foco: `memory.set_focus_lock_filter(id, EventFilter { horizontal_arrows: true, vertical_arrows: true, escape: true, tab: false })`;
       as setas → `e.mover(&layout.grade, Direcao::..)` e o aviso é atualizado; Esc → `escolha = None`, aviso = None.
       Se o aluno da escolha perder o foco (Tab, clique fora), `escolha = None`. A `destaque` da escolha é
       `Destaque { carteira: e.alvo, livre: pode_sentar(..).is_ok() }`.
     - **Levantar:** com o avatar focado e sem escolha, `Key::L` ou `Key::Backspace` →
       `aplicar(ocupacao.levantar(aluno).map(|e| vec![e]))`. De pé, isso dá a recusa "Ana já está em pé" no aviso.
     - Sem escolha nem arraste, a seta move o foco entre os avatares (navegação espacial padrão do egui).
   — arquivos: `crates/olimpic-app/src/interacao.rs` (novo), `crates/olimpic-app/src/lib.rs`
   — teste: os do passo 7. Sem a tradução, nenhum evento chega ao core e `situacao` continua `EmPe`.

6. **Desenho: área de espera, alunos, destaque e aviso (app).** Em `crates/olimpic-app/src/cena.rs`:
   - A assinatura passa a ser `pub fn cena_sala(ui: &mut egui::Ui, estado: &mut EstadoCena)`. Em `lib.rs`,
     `OlimpicApp` guarda um `EstadoCena` e chama
     `CentralPanel::default().frame(Frame::NONE).show(ui, |ui| cena_sala(ui, &mut self.estado))`. Depois do painel
     vem `self.estado.drenar_eventos();`, com o comentário `// item 4: a contagem de 5 s consome estes eventos`.
   - Ordem de pintura: fundo → área de espera (`tema::ESPERA`, cantos arredondados, contorno, e
     `rotular(.., sala::ROTULO_ESPERA)`) → lousa → professor → carteiras → **destaque** → alunos sentados (em
     `lugar_aluno()` da carteira) → alunos de pé (em `vaga_espera(ordem, total)`) → aluno arrastado (centralizado no
     ponteiro, com o tamanho da sua vaga) → aviso. O aluno arrastado não é desenhado no lugar de origem.
   - Destaque: `fn destacar(pintor, carteira: Rect, d: Destaque)`, uma só para o arraste e para o teclado. Usa
     preenchimento translúcido e contorno grosso (`ALVO_LIVRE` ou `ALVO_OCUPADO`). Na carteira ocupada, desenha
     também um **X** em duas diagonais, para a recusa não depender só da cor (WCAG 1.4.1).
   - `fn desenhar_aluno(pintor, rect: Rect, aluno: &Aluno, sentado: bool)` é a mesma função para de pé, sentado e
     arrastado. Cabeça (`ALUNO_PELE`, contorno) e tronco (`tema::cor_aluno`) com a `inicial()` em `TEXTO_CAMISETA`.
     De pé, desenha também as pernas (`ALUNO_CALCA`) e o nome embaixo (`NOME_ALUNO`, `tamanho_nome`). Sentado, só
     cabeça e ombros, dentro do `lugar_aluno`. As proporções são relativas ao `rect`.
   - A área interativa e o nó de acessibilidade de cada aluno são criados por `ui.interact` com
     `.widget_info(|| WidgetInfo::labeled(Role::Button, true, ocupacao.rotulo_aluno(id)))` e
     `.on_hover_text(ocupacao::AJUDA_ALUNO)`. Em ordem de lista, **antes** de pintar os alunos.
   - Aviso: se `estado.aviso()` for `Some`, pinta `AVISO_FUNDO` em `layout.aviso` e escreve o texto com o novo
     auxiliar `escrever_em` (o mesmo da lousa), centralizado, em `AVISO_TEXTO` e `tamanho_aviso`, como `ui.label`,
     para virar nó de acessibilidade.
   — arquivos: `crates/olimpic-app/src/cena.rs`, `crates/olimpic-app/src/lib.rs`
   — teste: passo 7 e os 4 testes de `cena_sala.rs`, que continuam passando com a nova assinatura.

7. **Testes de tela da interação (app, egui_kittest).**
   - Criar `crates/olimpic-app/tests/comum/mod.rs` com `pub fn cena(largura, altura) -> Harness<'static, EstadoCena>`
     (`Harness::builder().with_size(..).build_ui_state(olimpic_app::cena_sala, EstadoCena::default())`),
     `pub fn cena_com(largura, altura, estado: EstadoCena)` e `pub fn retangulo(h, rotulo) -> Rect`. Em
     `tests/cena_sala.rs`, trocar as funções locais por `mod comum; use comum::*;` (os 4 testes continuam iguais).
   - Criar `crates/olimpic-app/tests/sentar_alunos.rs` (9 testes, em 1280×720 salvo indicação). Os nomes vêm de
     `ALUNOS_INICIAIS` e os rótulos de `rotulo_aluno`/`IdCarteira::rotulo` (nada digitado no teste). Auxiliar local
     `arrastar(h, de: Pos2, para: Pos2)` = `drag_at(de)`, `run`, `hover_at(de + (12, 12))`, `run`, `hover_at(para)`,
     `run`, `drop_at(para)`, `run`:
     1. `alunos_comecam_na_area_de_espera`: em 1280×720 e 720×1280, os 3 nós `"<nome>, em pé"` existem, estão
        dentro do nó `"Área de espera"` e não se sobrepõem.
     2. `arrastar_ate_carteira_livre_senta`: arrasta Ana até o centro de "Carteira 7". Antes do `drop_at`,
        `state().destaque() == Some(Destaque { carteira: 7, livre: true })`. Depois, `situacao(Ana) == Sentado(7)`,
        `drenar_eventos() == [Sentou{Ana, 7}]`, o nó `"Ana, na carteira 7"` fica dentro do retângulo de
        "Carteira 7", `destaque()` é `None` e o aviso é `"Ana sentou na carteira 7"` (nó encontrado por
        `get_by_label`).
     3. `arrastar_para_carteira_ocupada_recusa`: estado com Bruno na 7. Arrasta Ana até a 7: antes do drop,
        `destaque == Some{7, livre: false}`; depois, Ana `EmPe`, Bruno `Sentado(7)`, `drenar_eventos()` vazio,
        aviso = `"A carteira 7 está ocupada por Bruno"`.
     4. `arrastar_sentado_para_fora_levanta`: Ana na 7; arrasta o nó "Ana, na carteira 7" até o centro da área de
        espera → Ana `EmPe`, eventos `[Levantou{Ana, 7}]`, nó "Ana, em pé" de volta na vaga 0.
     5. `soltar_fora_volta_para_a_vaga`: arrasta Ana (de pé) até o centro da lousa → `EmPe`, sem eventos, e o
        retângulo de "Ana, em pé" é o mesmo de antes (±0,5 px).
     6. `teclado_tab_enter_setas_enter_senta`: `key_press(Tab)` → o nó "Ana, em pé" `is_focused()`; `Enter` →
        `escolha() == Some{Ana, alvo: 1}`; `ArrowRight` → alvo 2; `ArrowDown` → alvo 8 (grade 6×4); `Enter` → Ana
        `Sentado(8)`, eventos `[Sentou{Ana, 8}]`, `escolha()` `None`. Um segundo `Tab` foca Bruno (ordem estável).
     7. `teclado_recusa_e_esc_cancela`: Bruno na 1; Tab, Enter → alvo 2 (1ª livre); `ArrowLeft` → alvo 1 e
        `destaque == Some{1, livre: false}`; Enter → recusa (Ana `EmPe`, sem eventos, aviso de ocupada, escolha
        continua); `Escape` → `escolha()` `None` e o foco continua em Ana.
     8. `teclado_l_levanta`: Ana na 5; Tab (foca Ana) e `key_press(Key::L)` → `EmPe`, eventos `[Levantou{Ana, 5}]`.
        Um novo `L` → aviso `"Ana já está em pé"`, sem eventos. `Backspace` com Ana sentada também levanta.
     9. `sentado_acompanha_o_redimensionamento`: Ana na 7 em 1280×720; `set_size(720×1280)`, `run` → o nó
        "Ana, na carteira 7" fica dentro do novo retângulo de "Carteira 7".
   — arquivos: `crates/olimpic-app/tests/comum/mod.rs` (novo), `crates/olimpic-app/tests/cena_sala.rs`,
     `crates/olimpic-app/tests/sentar_alunos.rs` (novo)
   — teste: `cargo test -p olimpic-app --test sentar_alunos` → 9 passed. Sem `pode_sentar` no drop, o 3 falha; sem
   o filtro de foco, as setas tiram o foco de Ana e o 6 falha.

8. **Capturas, portão completo e commit.** `bash scripts/app.sh build && bash scripts/smoke-web.sh --capturas out/capturas/sentar-alunos`.
   Abrir os 3 PNGs (Read) e conferir visualmente a área de espera com os 3 alunos e os nomes legíveis, sem
   sobrepor carteiras (coluna à esquerda em paisagem, faixa no fundo em retrato). `scripts/resources.sh --wait`;
   `bash scripts/check.sh` (completo); commit no branch `feat/sentar-alunos` (`feat(sentar-alunos): ...`). Não mexer
   em `ROADMAP.md`/`FEITO.md`.
   — arquivos: nenhum novo
   — teste: `smoke web: OK`, `capturas: 3 em out/capturas/sentar-alunos`, `RESULTADO: PASSOU`.

## Paralelismo
Sequencial. O app (passos 4 a 7) depende da API nova do core (passos 1 a 3), os testes de tela dependem do desenho
e da tradução, e a feature é M. Dois builds do eframe ao mesmo tempo nesta máquina (4 núcleos, 7,8 GB) não trariam
ganho. Dentro do core, os passos 1 → 2 → 3 também são sequenciais, porque `ocupacao.rs` usa `Grade`/`Direcao` e
`Aluno`.

## Ordem de merge
feat/sentar-alunos

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core` → **41 passed; 0 failed** (5 de `identidade` + 19
      de `sala` + 2 de `alunos` + 15 de `ocupacao`). Mais testes são aceitos; menos, não.
- [ ] `cargo test -p olimpic-core sala::tests::grade_conforme_o_tamanho` → passa: com a área de espera, 1280×720
      continua 6×4 e 720×1280 continua 4×6.
- [ ] `cargo test -p olimpic-app` → **15 passed; 0 failed** (2 em `tema::` + 4 em `tests/cena_sala.rs` + 9 em
      `tests/sentar_alunos.rs`).
- [ ] `cargo tree -p olimpic-core -e normal,build --prefix none | wc -l` → `1` (core sem dependências).
- [ ] `git grep -nE '"(Ana|Bruno|Clara)' crates/olimpic-app` → nenhuma linha (os nomes só existem no core).
- [ ] `git grep -nE '"[^"]*(sentou|levantou|ocupada|em pé|Área de espera)' crates/olimpic-app` → nenhuma linha
      (textos do domínio só no core).
- [ ] `git grep -n "Color32::from" crates/olimpic-app/src | grep -v "src/tema.rs"` → nenhuma linha.
- [ ] `git grep -n "scope_builder" crates/olimpic-app/src` → **1** linha (dentro de `escrever_em`, que a lousa e o
      aviso usam).
- [ ] `git grep -nE "BTreeMap|HashMap" crates/olimpic-core/src/ocupacao.rs | grep -c HashMap` → `0` (ordem
      determinística).
- [ ] `bash scripts/check.sh` (completo) → `RESULTADO: PASSOU` (fmt, clippy nativo e WASM, testes, build release,
      `trunk build`, `smoke web: OK`).
- [ ] `bash scripts/smoke-web.sh --capturas out/capturas/sentar-alunos` → `smoke web: OK` e
      `capturas: 3 em out/capturas/sentar-alunos`. Nos PNGs, os 3 alunos aparecem de pé na área de espera (à
      esquerda em 1280×720 e 1920×1080, no fundo em 720×1280), com os nomes legíveis e as 24 carteiras visíveis.
- [ ] Comportamento observável (usuário, com `bash scripts/app.sh serve` → `http://localhost:8080`):
      1. arrastar Ana até uma carteira livre faz a carteira ficar verde durante o arraste; ao soltar, Ana aparece
         sentada na cadeira e o aviso diz "Ana sentou na carteira N";
      2. arrastar Bruno para a mesma carteira deixa ela vermelha com um X; ao soltar, Bruno volta à vaga e o aviso
         diz "A carteira N está ocupada por Ana";
      3. arrastar Ana para fora das carteiras faz ela levantar e voltar à área de espera;
      4. Tab → Enter → setas → Enter senta Clara sem mouse, e L faz Clara levantar;
      5. ao redimensionar a janela, quem está sentado continua na mesma carteira.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A área de espera mudar a grade escolhida ou quebrar invariantes em alguma resolução | média | As contas do passo 1 mostram 6×4 e 4×6 mantidas com folga. `espera_livre` entra em `conferir_invariantes`, que roda nas 8 resoluções. Se alguma falhar, ajustar só `PROPORCAO_ESPERA` (entre 0,12 e 0,18), sem mexer nos testes antigos |
| `drop_at` do kittest mandar `PointerGone` no mesmo quadro do release, e `interact_pointer_pos()` vir `None` | alta | O drop usa a última posição guardada em `Arraste.pos` (passo 5); o teste 2 do passo 7 cobre o caso |
| O arraste não começar no kittest (limiar de movimento) | média | O auxiliar `arrastar` faz um movimento intermediário de 12 px antes de ir ao alvo e chama `run()` entre os eventos. Se não bastar, usar `harness.step()` entre os eventos e registrar a escolha no commit |
| As setas moverem o foco do egui em vez do alvo da escolha | média | `set_focus_lock_filter` a cada quadro com a escolha ativa (ele só vale para quem já tinha foco no quadro anterior, e o avatar tem). O teste 6 falha se as setas escaparem |
| Os nós "Carteira N" (só hover) roubarem o arraste do avatar sentado | baixa | `Sense::hover` não disputa clique nem arraste no hit-test do egui. Além disso, os avatares são registrados depois das carteiras (ficam por cima). O teste 4 do passo 7 cobre o caso |
| O aviso sobreposto cobrir parte da última fileira | média | Ele só aparece depois de uma ação, some quando um novo arraste começa e é uma faixa estreita (≤ 44 px) centralizada. O hit-test não é afetado (o aviso não é interativo) |
| Avatar pequeno demais na tela mínima (320×360: vaga ≈ 31×51 px) | baixa | O domínio do requisito começa em 1280×720 (vaga ≈ 61×101). Em telas menores o nome pode ser cortado, mas não sobrepõe nada |
| A tecla L gerar também `Event::Text` | baixa | Não há campo de texto na cena; a tradução usa `key_pressed(Key::L)` |
| Contrato de eventos insuficiente para o item 4 | baixa | `Evento` é `Copy` e tem aluno e carteira; `sentar` repetido não emite evento; a troca de carteira emite `Levantou` e depois `Sentou` (o item 4 cancela e reinicia). `drenar_eventos` é o ponto de consumo |

## Ressalvas pendentes afetadas
Nenhuma. D1 e D2 do esqueleto-app (`check.local.sh`, `test-cargo-env.sh`) não são tocadas.
