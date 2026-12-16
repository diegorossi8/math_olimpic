# Plano: cena-sala

**Item do roadmap:** Cena da sala: lousa com 1/3 da altura da tela, professor ao lado, fileiras de carteiras nos 2/3
restantes; layout responsivo; testes que medem a proporção da lousa.
**Tipo de entrega:** ui (com a geometria no `olimpic-core`, tipo `codigo` nos testes do core)   **Data:** 2026-12-05

## Objetivo
Ao abrir o app, o usuário vê a sala de aula ocupando a janela inteira: a lousa verde-escura com moldura na frente,
com altura de 1/3 da tela (33,3%, tolerância ±2%) em qualquer tamanho, o professor de pé ao lado dela e 24 carteiras
(mesa + cadeira) em fileiras viradas para a lousa nos 2/3 de baixo. A geometria vem de uma função pura do core
(`sala::layout_sala(largura, altura)`), testada em várias resoluções. O app só desenha.

## Fora do escopo
- Alunos/avatares, arrastar e soltar, teclado, sentar, carteira ocupada, levantar (item 3). **Não** criar
  `carteira_em(x, y)`, estado de ocupação, foco de teclado nem `Sense::click/drag` nas carteiras.
- Contagem regressiva e início da aula (item 4). Conteúdo de aula na lousa (itens 5 e 6): a lousa só mostra os
  textos de identidade que hoje estão na tela inicial.
- Área de espera dos alunos fora das carteiras (fica para o item 3 decidir; ver Riscos).
- Imagens, fontes ou qualquer asset externo; animações; perspectiva 3D. Desenho 2D com `egui::Painter` apenas.
- Ressalvas D1 e D2 (`check.local.sh`, `test-cargo-env.sh`): este plano não toca esses arquivos.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Textos de identidade (`NOME_APP`, `SUBTITULO`, `PROVAS_ALVO`, `ProvaAlvo::rotulo`, `versao`) | `crates/olimpic-core/src/identidade.rs` | Escritos **na lousa** (a tela inicial vira o conteúdo da lousa antes da aula). Nada redigitado no app |
| Testes de tela sem GPU | `crates/olimpic-app/tests/tela_inicial.rs` (`egui_kittest`, `get_by_label`) | O arquivo é renomeado (`git mv`) para `tests/cena_sala.rs`; os 3 testes de texto viram 1 teste que também confere que os textos ficam dentro da lousa |
| `Harness::builder().with_size(..).build_ui(..)` e `Node::rect()` | `egui_kittest 0.38` (`builder.rs:73`, `node.rs:169`) | Medir, em coordenadas lógicas, os retângulos da lousa, do professor e das carteiras na tela renderizada |
| Servidor http + Chromium headless com SwiftShader | `scripts/smoke-web.sh` | Ganha a opção `--capturas DIR` que, com o **mesmo** servidor, salva PNGs da sala em 3 tamanhos para o crítico ver (testado nesta máquina: `--screenshot` captura canvas WebGL2 via SwiftShader) |
| `eframe::egui` (reexport) | `crates/olimpic-app` | Os testes de tela usam `eframe::egui::vec2` (sem nova dependência) |
| Portão | `scripts/check.sh` + `scripts/check.local.sh` | Sem mudança: já roda fmt, clippy (nativo e WASM), testes, trunk build e smoke |

## Passos

1. **Geometria da sala no core (`sala.rs`), sem dependências.** Criar `crates/olimpic-core/src/sala.rs` e declarar
   `pub mod sala;` em `crates/olimpic-core/src/lib.rs`. Unidades: pontos lógicos (`f32`), origem no canto superior
   esquerdo, y para baixo. Conteúdo (nomes exatos):
   - `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Retangulo { pub x: f32, pub y: f32, pub largura: f32, pub altura: f32 }`
     com `pub fn direita(&self) -> f32`, `pub fn base(&self) -> f32`, `pub fn centro_x(&self) -> f32`,
     `pub fn contem(&self, outro: &Retangulo) -> bool` (com folga `EPSILON = 1e-3`),
     `pub fn sobrepoe(&self, outro: &Retangulo) -> bool` (interseção de **área** positiva; bordas encostadas não
     contam), `pub fn encolhido(&self, margem: f32) -> Retangulo` e `pub fn uniao(&self, outro: &Retangulo) -> Retangulo`.
   - Constantes públicas (a única fonte desses números):
     `PROPORCAO_LOUSA: f32 = 1.0 / 3.0`; `TOLERANCIA_LOUSA: f32 = 0.02` (requisito do ROADMAP);
     `LARGURA_MINIMA: f32 = 320.0`; `ALTURA_MINIMA: f32 = 360.0`; `TOTAL_CARTEIRAS: u8 = 24`;
     `GRADES: [Grade; 4]` = colunas×fileiras 8×3, 6×4, 4×6, 3×8 (todas com 24 lugares);
     `ASPECTO_CELULA_ALVO: f32 = 1.6`; `ASPECTO_MAXIMO_LOUSA: f32 = 3.0`;
     `RESOLUCOES_DE_REFERENCIA: [(f32, f32); 7]` = 1280×720, 1366×768, 1920×1080, 2560×1440, 1280×1024, 3840×1080
     (ultralarga) e 720×1280 (retrato) — usada pelos testes do core **e** do app (lista única).
   - Rótulos do domínio (acessibilidade e testes): `ROTULO_SALA = "Sala de aula"`, `ROTULO_LOUSA = "Lousa"`,
     `ROTULO_PROFESSOR = "Professor"`.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct IdCarteira(pub u8)` (1..=24,
     **o mesmo conjunto em qualquer tamanho de tela**; é a chave que os itens 3 e 4 vão usar para ocupação), com
     `pub fn rotulo(&self) -> String` → `"Carteira 7"`, e `pub fn ids_carteiras() -> impl Iterator<Item = IdCarteira>`
     (1..=TOTAL_CARTEIRAS).
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Grade { pub colunas: u8, pub fileiras: u8 }`.
   - `#[derive(Debug, Clone, PartialEq)] pub struct Carteira { pub id: IdCarteira, pub fileira: u8, pub coluna: u8, pub mesa: Retangulo, pub cadeira: Retangulo }`
     com `pub fn area(&self) -> Retangulo` (= `mesa.uniao(&cadeira)`). `fileira` 1 = mais perto da lousa;
     `coluna` 1 = esquerda; `id = (fileira − 1) × colunas + coluna`.
   - `#[derive(Debug, Clone, PartialEq)] pub struct LayoutSala { pub tela, pub frente, pub lousa, pub quadro, pub professor, pub piso: Retangulo, pub grade: Grade, pub carteiras: Vec<Carteira> }`
     (`carteiras` em ordem de id; `quadro` = área de escrita dentro da moldura, que o motor da aula do item 6 usará)
     e `pub fn carteira(&self, id: IdCarteira) -> Option<&Carteira>`.
   - `pub fn layout_sala(largura: f32, altura: f32) -> LayoutSala`, determinística, regras:
     1. `W = largura.max(LARGURA_MINIMA)`, `H = altura.max(ALTURA_MINIMA)` (`f32::max` também troca NaN e negativos
        pelo mínimo); `tela = (0, 0, W, H)`; `margem = 0.02 × min(W, H)`.
     2. Lousa: `altura = H × PROPORCAO_LOUSA`, `y = margem`. Professor: `altura = 0.9 × lousa.altura`,
        `largura = min(0.45 × professor.altura, 0.18 × W)`, base alinhada à base da lousa. Largura da lousa =
        `min(ASPECTO_MAXIMO_LOUSA × lousa.altura, W − 3 × margem − professor.largura)`. O bloco
        lousa + margem + professor é centralizado na horizontal; o professor fica **à direita** da lousa, a
        `margem` de distância.
     3. `quadro = lousa.encolhido(0.06 × lousa.altura)` (moldura). `frente = (0, 0, W, lousa.base() + margem)`;
        `piso = (0, frente.base(), W, H − frente.base())`.
     4. Área das carteiras = `piso.encolhido(margem)`. Escolhe em `GRADES` a grade cuja célula
        (`area.largura / colunas` × `area.altura / fileiras`) tem razão largura/altura mais próxima de
        `ASPECTO_CELULA_ALVO` pela métrica `|ln(razão / alvo)|`; empate → a primeira de `GRADES`.
        Resultado esperado: 6×4 em paisagem 16:9 e 4×6 em 720×1280.
     5. Em cada célula, a carteira tem altura `ch = 0.85 × célula.altura` e largura `cw = min(0.8 × célula.largura, 1.6 × ch)`,
        centralizada na célula. `mesa = (x, y, cw, 0.5 × ch)` (na frente, perto da lousa);
        `cadeira = (x + 0.25 × cw, y + 0.6 × ch, 0.5 × cw, 0.4 × ch)` (atrás da mesa: o aluno fica de frente para a
        lousa).
   - Testes em `#[cfg(test)] mod tests` no próprio arquivo (13, cada um falha sem a regra correspondente):
     1. `retangulo_sobrepoe_e_contem` — bordas encostadas não sobrepõem; 1 px de interseção sobrepõe; `contem` e
        `uniao` em casos simples.
     2. `lousa_tem_um_terco_da_altura_em_varias_resolucoes` — para cada `RESOLUCOES_DE_REFERENCIA`:
        `|lousa.altura / H − PROPORCAO_LOUSA| ≤ TOLERANCIA_LOUSA`.
     3. `tudo_dentro_da_tela` — lousa, quadro (dentro da lousa), professor e cada mesa/cadeira contidos em `tela`.
     4. `carteiras_nos_dois_tercos_inferiores` — toda `carteira.area()` tem `y ≥ H / 3`, `y ≥ lousa.base()`,
        `base() ≤ H` e está contida em `piso`.
     5. `carteiras_nao_se_sobrepoem` — os 276 pares de `area()` sem sobreposição, em todas as resoluções.
     6. `carteiras_nao_sobrepoem_lousa_nem_professor`.
     7. `professor_ao_lado_da_lousa_sem_sobrepor` — `!professor.sobrepoe(&lousa)`, `professor.x ≥ lousa.direita()`,
        `professor.x − lousa.direita() ≤ 2 × margem` (encostado ao lado, não do outro lado da sala), faixas verticais
        se cruzam em ≥ 80% da altura do professor, professor contido em `frente`.
     8. `carteiras_viradas_para_a_lousa` — `cadeira.y ≥ mesa.base()` e `|cadeira.centro_x() − mesa.centro_x()| < 1e-3`.
     9. `ids_estaveis_em_qualquer_tamanho` — em todas as resoluções (e em 320×360), os ids das carteiras são
        exatamente `ids_carteiras()` em ordem, e `id == (fileira − 1) × colunas + coluna`.
     10. `grade_conforme_o_tamanho` — 1280×720 → `Grade { colunas: 6, fileiras: 4 }`; 720×1280 → `{ colunas: 4, fileiras: 6 }`;
         sempre `colunas × fileiras == TOTAL_CARTEIRAS`.
     11. `tamanho_invalido_usa_o_minimo` — `layout_sala(0.0, 0.0)`, `layout_sala(f32::NAN, -5.0)` e
         `layout_sala(100.0, 100.0)` são iguais a `layout_sala(320.0, 360.0)`, cuja `tela` é 320×360 e cujas
         propriedades dos testes 2–8 valem.
     12. `layout_deterministico` — duas chamadas com a mesma entrada dão `LayoutSala` iguais (`==`).
     13. `rotulos_da_sala` — `IdCarteira(7).rotulo() == "Carteira 7"` e os três `ROTULO_*`.
   As propriedades dos testes 3–8 ficam numa função auxiliar de teste `fn conferir_invariantes(l: &LayoutSala)`
   chamada para cada resolução (sem repetir o laço em cada teste).
   — arquivos: `crates/olimpic-core/src/sala.rs` (novo), `crates/olimpic-core/src/lib.rs`
   — teste: `cargo test -p olimpic-core sala::` → 13 passed. Sem o módulo, nada compila; com uma regra errada (ex.:
   lousa = H/2, cadeira na frente da mesa, grade fixa 8×3) o teste correspondente falha.

2. **Rótulo da versão no core (resolve a ressalva D3).** Em `crates/olimpic-core/src/identidade.rs` acrescentar
   `pub fn rotulo_versao() -> String` → `"versão 0.1.0"` (formato `"versão {versao}"`) e o teste
   `rotulo_versao_tem_a_versao` (verifica `starts_with("versão ")` e `ends_with(versao())`, sem remontar o
   `format!`). O app e o teste de tela passam a usar só `identidade::rotulo_versao()`.
   — arquivos: `crates/olimpic-core/src/identidade.rs`
   — teste: `cargo test -p olimpic-core identidade::` → 5 passed (4 antigos + 1).

3. **Paleta e tamanhos de desenho num lugar só (app).** Criar `crates/olimpic-app/src/tema.rs` com as cores
   (`egui::Color32`) — `PAREDE`, `PISO`, `LOUSA` (verde-escuro, ex. `#1F4D3A`), `MOLDURA` (madeira, ex. `#7A5230`),
   `GIZ` (quase branco, ex. `#F2F2EC`), `MESA`, `CADEIRA`, `CONTORNO`, `PROFESSOR_PELE`, `PROFESSOR_ROUPA`,
   `PROFESSOR_CALCA`, `NUMERO_CARTEIRA` — e as funções `tamanho_titulo(altura_quadro: f32) -> f32`
   (= `clamp(0.16 × h, 18, 48)`) e `tamanho_texto(altura_quadro: f32) -> f32` (= `clamp(0.075 × h, 11, 22)`).
   Contraste: giz sobre `LOUSA` e `NUMERO_CARTEIRA` sobre `MESA` com razão ≥ 4,5:1 (WCAG AA); teste unitário
   `contraste_giz_na_lousa_e_numero_na_mesa` em `tema.rs` calculando a luminância relativa WCAG (função
   `fn razao_contraste(a: Color32, b: Color32) -> f32` só no módulo de teste).
   — arquivos: `crates/olimpic-app/src/tema.rs` (novo)
   — teste: `cargo test -p olimpic-app --lib tema::` → 1 passed; falha se a cor da lousa ou do giz for trocada por
   uma de baixo contraste.

4. **Desenho da cena (app).** Criar `crates/olimpic-app/src/cena.rs` com `pub fn cena_sala(ui: &mut egui::Ui)` e
   reexportá-la em `lib.rs` (`pub use cena::cena_sala;`). Regras:
   - `let area = ui.max_rect();` `let l = sala::layout_sala(area.width(), area.height());` Toda conversão
     `Retangulo → egui::Rect` passa por **uma** função `fn para_rect(origem: egui::Pos2, r: &sala::Retangulo) -> egui::Rect`.
   - Desenha com `ui.painter()`: parede (`frente`), piso (`piso`); lousa = moldura `MOLDURA` arredondada + `quadro`
     em `LOUSA` + bandeja de giz (faixa fina na base do quadro); professor estilizado dentro de `professor` (cabeça
     círculo, tronco, pernas, um braço estendido para a lousa segurando um apontador que toca a borda direita da
     lousa), proporções relativas ao retângulo dele; cada carteira = mesa (`MESA`, cantos arredondados, contorno) +
     cadeira (`CADEIRA`, assento + linha de encosto do lado de trás) + o número `id.0` pequeno sobre a mesa em
     `NUMERO_CARTEIRA` (fonte proporcional à altura da mesa, mínimo 9).
   - Textos de identidade **dentro do `quadro`**, num `ui.scope_builder(egui::UiBuilder::new().max_rect(quadro))`
     com `set_clip_rect(quadro)`, centralizados, cor `GIZ`: `NOME_APP` (`tamanho_titulo`), `SUBTITULO`, cada
     `prova.rotulo()` (`tamanho_texto`) e `identidade::rotulo_versao()` (texto menor, `0.8 × tamanho_texto`) —
     todos como `ui.label(RichText)`, para aparecerem na árvore de acessibilidade.
   - Nós de acessibilidade para a sala, a lousa, o professor e cada carteira por **uma** função
     `fn rotular(ui: &mut egui::Ui, rect: egui::Rect, rotulo: &str)` que faz
     `ui.interact(rect, ui.id().with(rotulo), egui::Sense::hover())` e `.widget_info(|| egui::WidgetInfo::labeled(<papel>, true, rotulo))`
     (conferir em `egui-0.38.0/src/data/output.rs:703` o tipo do papel). Rótulos vêm de `sala::ROTULO_*` e
     `IdCarteira::rotulo()`. Só `Sense::hover()`: nada de clique/arrasto (item 3).
   - Em `crates/olimpic-app/src/lib.rs`: apagar `tela_inicial`; `OlimpicApp::ui` passa a usar
     `egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, cena_sala)` (sem margem: a sala ocupa a janela
     inteira e a proporção vale em relação à janela); `mod cena; mod tema;`. Atualizar o doc do crate.
   — arquivos: `crates/olimpic-app/src/cena.rs` (novo), `crates/olimpic-app/src/lib.rs`
   — teste: os do passo 5 (sem `cena_sala`, nenhum nó "Lousa"/"Carteira N" existe e `get_by_label` entra em pânico).

5. **Testes de tela da cena.** `git mv crates/olimpic-app/tests/tela_inicial.rs crates/olimpic-app/tests/cena_sala.rs`
   e reescrever com um auxiliar `fn cena(largura: f32, altura: f32) -> Harness<'static>` =
   `Harness::builder().with_size(egui::vec2(largura, altura)).build_ui(olimpic_app::cena_sala)` (o harness põe 8 px
   de margem externa; por isso a proporção é medida contra o nó "Sala de aula" **e** contra a tela). Testes (4):
   1. `lousa_tem_um_terco_da_altura` — para cada `sala::RESOLUCOES_DE_REFERENCIA`: com
      `lousa = get_by_label(ROTULO_LOUSA).rect()` e `sala = get_by_label(ROTULO_SALA).rect()`,
      `|lousa.height() / sala.height() − PROPORCAO_LOUSA| ≤ TOLERANCIA_LOUSA` e
      `|lousa.height() / H − PROPORCAO_LOUSA| ≤ TOLERANCIA_LOUSA` (1280×720: ≈ 0,326).
   2. `carteiras_atras_da_lousa_e_sem_sobreposicao` — em 1280×720 e 720×1280: para cada id de `ids_carteiras()`,
      `get_by_label(&id.rotulo())` existe (24 nós), `rect.min.y ≥ lousa.max.y`, `rect.max.y ≤ sala.max.y + 0.5`, e
      nenhum par de retângulos de carteira se intersecta com área > 0,5 px².
   3. `professor_ao_lado_da_lousa` — em 1280×720 e 720×1280: `prof.min.x ≥ lousa.max.x − 0.5`, sem interseção
      com a lousa, `prof.max.y ≤ lousa.max.y + 0.5` (de pé na faixa da frente, não entre as carteiras) e
      `prof.min.x − lousa.max.x ≤ 0.05 × sala.width()` (encostado à lousa).
   4. `textos_da_identidade_na_lousa` — em 1280×720: `NOME_APP`, `SUBTITULO`, cada `prova.rotulo()` e
      `rotulo_versao()` existem e cada `rect()` está contido no retângulo da lousa (substitui os 3 testes antigos).
   — arquivos: `crates/olimpic-app/tests/cena_sala.rs` (renomeado de `tela_inicial.rs`)
   — teste: `cargo test -p olimpic-app --test cena_sala` → 4 passed. Falha se a lousa não tiver 1/3, se o app
   desenhar carteiras na frente, ou se os textos saírem da lousa.

6. **Capturas da sala no navegador para o crítico.** Em `scripts/smoke-web.sh`, aceitar
   `bash scripts/smoke-web.sh [--capturas DIR] [dir_dist]` (atualizar o cabeçalho de uso). Sem a opção, nada muda.
   Com ela, depois das checagens atuais e usando o **mesmo** servidor, rodar para cada tamanho de
   `1280,720 1920,1080 720,1280`:
   `timeout 60 "$CHROME" --no-sandbox --use-angle=swiftshader --enable-unsafe-swiftshader --hide-scrollbars --virtual-time-budget=15000 --window-size=W,H --screenshot="$DIR/sala-WxH.png" "http://127.0.0.1:$PORTA/"`
   (as flags comuns do Chromium ficam num array `CHROME_FLAGS` usado pelas duas chamadas, sem repetir); falha
   (sai ≠ 0 com mensagem) se algum PNG não for criado; imprime `capturas: 3 em DIR`. O portão continua chamando
   sem `--capturas`.
   — arquivos: `scripts/smoke-web.sh`
   — teste: `bash scripts/app.sh build && bash scripts/smoke-web.sh --capturas out/capturas/cena-sala` →
   `smoke web: OK` e `capturas: 3 em out/capturas/cena-sala`; `file out/capturas/cena-sala/sala-1280x720.png` →
   `PNG image data, 1280 x 720`. Abrir os PNGs (Read) e conferir visualmente: lousa verde com moldura no terço de
   cima, professor à direita, 4 fileiras de 6 carteiras (retrato: 6 de 4). `out/` já é ignorado pelo git.

7. **Portão completo e commit.** `scripts/resources.sh --wait`; `bash scripts/check.sh` (completo) no worktree;
   commit no branch `feat/cena-sala` (`feat(cena-sala): ...`). Não registrar nada em `ROADMAP.md`/`FEITO.md`
   (é do orquestrador).
   — arquivos: nenhum novo
   — teste: `RESULTADO: PASSOU`.

## Paralelismo
Sequencial. O app (passos 3–5) depende da API do core (passo 1), o teste de tela depende do desenho, e as capturas
(passo 6) dependem do app pronto. Além disso, dois builds do eframe ao mesmo tempo nesta máquina (4 núcleos,
7,8 GB) disputariam CPU/RAM sem ganho real para uma feature deste tamanho.

## Ordem de merge
feat/cena-sala

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core` → `18 passed; 0 failed` (4 antigos de identidade +
      `rotulo_versao_tem_a_versao` + 13 de `sala::`); mais testes são aceitos, menos não.
- [ ] `cargo test -p olimpic-app` → 5 passed, 0 failed (1 em `tema::` + 4 em `tests/cena_sala.rs`).
- [ ] `cargo test -p olimpic-core sala::tests::lousa_tem_um_terco_da_altura_em_varias_resolucoes` → 1 passed, cobrindo
      as 7 resoluções de `RESOLUCOES_DE_REFERENCIA` (1280×720, 1366×768, 1920×1080, 2560×1440, 1280×1024, 3840×1080,
      720×1280).
- [ ] `cargo test -p olimpic-core sala::tests::grade_conforme_o_tamanho` → passa com 6×4 em 1280×720 e 4×6 em 720×1280.
- [ ] `git grep -n "tela_inicial" crates/` → nenhuma linha; `git grep -n '"versão' crates/olimpic-app` → nenhuma
      linha (D3 resolvida: o texto só existe no core).
- [ ] `git grep -nE '"(Lousa|Professor|Sala de aula|Carteira)' crates/olimpic-app` → nenhuma linha (rótulos só no core).
- [ ] `git grep -n "Color32::from" crates/olimpic-app/src | grep -v "src/tema.rs"` → nenhuma linha (cores só em `tema.rs`).
- [ ] `cargo tree -p olimpic-core -e normal,build --prefix none | wc -l` → `1` (só o próprio core: sem dependências).
- [ ] `bash scripts/check.sh` (completo) → `RESULTADO: PASSOU`, com ✔ em clippy, testes, build (release) e etapas
      locais (clippy WASM, `trunk build`, `smoke web: OK`).
- [ ] `bash scripts/smoke-web.sh --capturas out/capturas/cena-sala` → `smoke web: OK` e `capturas: 3 em out/capturas/cena-sala`;
      `file out/capturas/cena-sala/*.png` → 3 linhas `PNG image data` com 1280 x 720, 1920 x 1080 e 720 x 1280.
- [ ] Comportamento observável (crítico, nos PNGs; usuário, em `bash scripts/app.sh serve` → `http://localhost:8080`,
      redimensionando a janela): a lousa verde-escura com moldura ocupa o terço de cima com "Olimpic", o subtítulo,
      as 4 provas e a versão legíveis em giz; o professor está de pé à direita da lousa apontando para ela; as
      carteiras (mesa na frente, cadeira atrás, número visível) formam fileiras alinhadas nos 2/3 de baixo, sem
      se tocar; ao redimensionar, tudo se reajusta sem cortar nem sobrepor.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `ui.interact` + `widget_info` não gerar nó accesskit consultável pelo kittest | média | Rodar o teste 1 do passo 5 assim que `rotular` existir; se o nó não aparecer, trocar só o corpo de `rotular` por `ui.scope_builder(UiBuilder::new().max_rect(rect).sense(Sense::hover()), ..)` e `.response.widget_info(..)` (a mudança fica num lugar) e registrar a escolha no commit |
| Margem de 8 px do harness distorcer a medida | baixa | Medir contra o nó "Sala de aula" e contra a tela; 1280×720 dá ≈ 0,326, dentro de ±0,02 |
| Texto não caber na lousa em telas pequenas (320×360: quadro ≈ 106 px) | média | Fontes por `tema::tamanho_*` com mínimo 11/18 e `set_clip_rect(quadro)`; o teste 4 do passo 5 confere em 1280×720 (domínio do requisito); abaixo disso, cortar é aceitável e não sobrepõe carteiras |
| Escolha de grade instável perto do empate (célula com razão entre as de duas grades) | baixa | Métrica `|ln(razão/alvo)|` com alvo 1,6 dá folga larga nas resoluções de referência (6×4 vs 8×3 em 1280×720: 0,21 vs 0,37); empate decidido pela ordem de `GRADES` (determinístico) |
| Ids mudarem de posição entre paisagem e retrato com aluno sentado (item 3) | média | O conjunto de ids (1..=24) é fixo; o item 3 guarda a ocupação por `IdCarteira`, não por posição, e a carteira continua existindo após o redimensionamento |
| Item 3 precisar de uma área de espera para os alunos fora das carteiras | média | Fora do escopo; `LayoutSala` é uma struct com campos nomeados, então o item 3 pode acrescentar um retângulo (ex.: corredor lateral) sem quebrar os ids |
| Captura headless sair preta ou vazia | baixa | Testado nesta máquina: `--screenshot` com `--use-angle=swiftshader` captura WebGL2; `--virtual-time-budget=15000` dá tempo ao WASM iniciar; o passo 6 falha se o PNG não existir e o crítico abre as imagens |
| Build pesado (nativo + release + WASM) | média | `scripts/resources.sh --wait` antes do portão; `CARGO_BUILD_JOBS` do `cargo-env.sh`; worktree semeado do target do main |

## Ressalvas pendentes afetadas
- **esqueleto-app D3 (nit)** — resolvida: `identidade::rotulo_versao()` no core (passo 2); app e teste deixam de montar
  `"versão {}"` (o arquivo `tests/tela_inicial.rs` é o mesmo que vira `tests/cena_sala.rs`).
- D1 e D2 (minor): não afetadas (`check.local.sh` e `test-cargo-env.sh` não são tocados).
