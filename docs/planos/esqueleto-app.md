# Plano: esqueleto-app

**Item do roadmap:** Esqueleto do app em Rust: workspace Cargo (`olimpic-core` + `olimpic-app` egui/eframe → WASM via
`trunk`), `rustfmt`, `clippy -D warnings`, testes, build WASM no portão completo, uma tela inicial mínima no navegador;
atualizar a seção "Projeto" do `CLAUDE.md` com comandos e regras de arquitetura.
**Tipo de entrega:** codigo   **Data:** 2026-12-05

## Objetivo
O repositório passa a ser um workspace Rust com dois crates (`olimpic-core`, lógica pura; `olimpic-app`, egui/eframe)
que o portão formata, analisa, testa e compila (nativo e WASM). Com `bash scripts/app.sh serve`, o navegador do Windows
mostra em `http://localhost:8080` a tela inicial "Olimpic", cujos textos vêm do `olimpic-core`.

## Fora do escopo
- Sala, lousa, carteiras, proporções, arrastar, sentar e contagem (itens 2 a 4). **Não** criar módulos `sala`, `layout`
  ou `contagem` no core.
- Esquema JSON de aula, serde, motor da aula e persistência/localStorage (itens 5 a 7). Não ligar a feature
  `persistence` do eframe.
- Janela nativa no WSL. O binário nativo só precisa **compilar** (`cargo build --release`); não é executado.
- Otimização do `.wasm` com `wasm-opt` (fica desligada: `data-wasm-opt="0"`), PWA/service worker, ícones, deploy.
- CI remoto, `cargo-binstall`, `sccache`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Etapas Rust do portão | `scripts/check.sh` (bloco "Rust") | Já roda `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test` e `cargo build --release` com `-j`. Só se acrescenta **uma** linha que carrega `scripts/cargo-env.sh` |
| Gancho de etapas locais | `scripts/check.sh` → `scripts/check.local.sh` (`check_local QUICK`) | Recebe a checagem de arquitetura (rápido e completo) e clippy WASM + `trunk build` + smoke web (só completo) |
| Jobs, espera e registro de processos | `scripts/resources.sh --jobs`, `--wait`, `--track` | `cargo-env.sh` exporta `CARGO_BUILD_JOBS` a partir de `--jobs` (vale também para o cargo chamado pelo trunk); `app.sh serve` orienta `--track` |
| Worktrees | `scripts/wt.sh` (`remove`) | Ao remover um worktree, apaga também o cache de build dele (via função única do `cargo-env.sh`) |
| Padrão do `eframe_template` (emilk) | externo, conferir em docs.rs do eframe 0.38 | Estrutura de `main.rs` nativo/WASM (`WebRunner`), `index.html` com canvas e texto de carregamento |
| Chromium headless já instalado | `~/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell` | Smoke test do WASM no portão completo (`--dump-dom`; WebGL2 via SwiftShader foi testado e funciona nesta máquina) |
| Rust já instalado | `~/.cargo` (cargo 1.100, rustfmt, clippy, target `wasm32-unknown-unknown`) | `check.sh` já faz `source ~/.cargo/env` |
| `.gitignore` | raiz | Já ignora `target/` e `dist/` (qualquer nível); não precisa mudar |

## Passos

1. **Instalar o trunk por binário pré-compilado (reprodutível).** Criar `scripts/instalar-ferramentas.sh`:
   versão fixa `TRUNK_VERSAO=0.22.2`; se `trunk --version` já imprime `trunk 0.22.2`, diz "trunk 0.22.2 já instalado" e
   sai 0 sem baixar nada; senão baixa, num `mktemp -d`, `https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-gnu.tar.gz`
   e o `.sha256` correspondente, confere com `sha256sum -c` (falha = sai ≠ 0 sem instalar), extrai e move só o binário
   `trunk` para `~/.cargo/bin/`. Também garante `rustup target add wasm32-unknown-unknown` e
   `rustup component add rustfmt clippy` (idempotentes). Justificativa: compilar o trunk do zero leva minutos e muita
   RAM nesta máquina; `cargo-binstall` seria mais uma ferramenta a instalar. Rodar o script uma vez (fora do repo:
   altera só `~/.cargo`).
   — arquivos: `scripts/instalar-ferramentas.sh`
   — teste: `bash scripts/instalar-ferramentas.sh && trunk --version` → `trunk 0.22.2`; segunda execução imprime
   "já instalado" e não acessa a rede. Sem o passo, `trunk` não existe e o passo 7 falha.

2. **Cache de build fora do NTFS, um por worktree (lugar único).** Criar `scripts/cargo-env.sh` (só funções e exports,
   para ser carregado com `source`):
   - `olimpic_target_dir <raiz>` → imprime `$HOME/.cache/olimpic-target/<basename da raiz>` (main → `.../Olimpic`,
     worktree `/mnt/c/Olimpic-wt/<feature>` → `.../<feature>`), então worktrees paralelos nunca dividem o target.
   - `olimpic_target_semear <destino> <semente>` → se `<destino>` não existe e `<semente>` existe, `cp -a` da semente
     (reaproveita as dependências do registry já compiladas no main e evita build frio de eframe em cada worktree);
     se `<destino>` existe, não toca.
   - `olimpic_target_remover <dir>` → `rm -rf -- "$dir"` **somente** se `$dir` casa com `"$HOME/.cache/olimpic-target/"?*`
     e não contém `..`; caso contrário imprime erro e retorna 1.
   - Ao ser carregado: calcula a raiz pela localização do próprio arquivo; se `CARGO_TARGET_DIR` não estiver definido,
     exporta `CARGO_TARGET_DIR="$(olimpic_target_dir "$raiz")"`, semeando a partir do target do main
     (raiz do main = `dirname` do `git rev-parse --path-format=absolute --git-common-dir`); se `CARGO_BUILD_JOBS` não
     estiver definido, exporta-o com `scripts/resources.sh --jobs`.
   Em `scripts/check.sh`, logo após a linha `[[ -f "$HOME/.cargo/env" ]] && source ...`, acrescentar
   `[[ -f "$ROOT/scripts/cargo-env.sh" ]] && source "$ROOT/scripts/cargo-env.sh"` (com comentário
   `# shellcheck source=/dev/null`). Em `scripts/wt.sh remove`, depois do `git worktree remove`, carregar o
   `cargo-env.sh` do `$ROOT` e chamar `olimpic_target_remover "$(olimpic_target_dir "$p")"` (sem `rm -rf` direto no wt.sh).
   Criar `scripts/test-cargo-env.sh` que, com `HOME` apontando para um `mktemp -d`, verifica: (a) mapeamento main →
   `Olimpic` e worktree → nome da feature; (b) semear copia um arquivo-marcador; (c) semear não sobrescreve destino
   existente; (d) `CARGO_TARGET_DIR` pré-definido é respeitado; (e) `olimpic_target_remover /tmp/x` e
   `olimpic_target_remover "$HOME/.cache/olimpic-target/../x"` retornam ≠ 0 e não apagam nada; (f) remover dentro do
   cache apaga. Imprime `test-cargo-env: N/N ok` e sai ≠ 0 se algum falhar.
   — arquivos: `scripts/cargo-env.sh`, `scripts/test-cargo-env.sh`, `scripts/check.sh` (1 linha + comentário),
   `scripts/wt.sh` (bloco `remove`)
   — teste: `bash scripts/test-cargo-env.sh` → `test-cargo-env: 6/6 ok`; sem as funções, todos os casos falham.
   Prova no portão: após `bash scripts/check.sh --quick` no worktree, existe `~/.cache/olimpic-target/esqueleto-app/`
   e **não** existe `target/` no worktree.

3. **Workspace Cargo e ferramentas de formato.** Na raiz:
   - `Cargo.toml` virtual: `[workspace] members = ["crates/olimpic-core", "crates/olimpic-app"]`, `resolver = "3"`;
     `[workspace.package] version = "0.1.0"`, `edition = "2024"`, `rust-version = "1.95"` (mínimo do eframe 0.38),
     `publish = false`; `[workspace.dependencies]` com `eframe = { version = "0.38", default-features = false, features = ["default_fonts", "glow", "x11"] }`,
     `egui_kittest = "0.38"`, `log = "0.4"`, `wasm-bindgen-futures = "0.4"`, `web-sys = "0.3"` (versões **só aqui**;
     crates usam `workspace = true`); `[workspace.lints.rust] unsafe_code = "forbid"`;
     `[workspace.lints.clippy] all = { level = "warn", priority = -1 }`.
     Motivo das features do eframe: `glow` em vez de `wgpu` (padrão) compila muito mais rápido e com menos RAM; `x11`
     usa dlopen (não exige `-dev` do sistema); sem `wayland` porque pode exigir `libwayland-dev` no link.
   - `rust-toolchain.toml`: `channel = "stable"`, `components = ["rustfmt", "clippy"]`, `targets = ["wasm32-unknown-unknown"]`.
   - `rustfmt.toml`: `style_edition = "2024"`, `max_width = 100`.
   - `Cargo.lock` versionado (é aplicação).
   — arquivos: `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `Cargo.lock`
   — teste: `cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name' | sort` → `olimpic-app` e
   `olimpic-core`; o portão passa a listar a stack `rust` (`bash scripts/check.sh --list` mostra as 4 etapas cargo).

4. **`olimpic-core`: lógica pura mínima, testada.** `crates/olimpic-core/Cargo.toml` **sem nenhuma dependência**
   (`[lints] workspace = true`). `src/lib.rs` declara `pub mod identidade;` e documenta (doc de crate) a regra: sem UI,
   sem relógio/aleatoriedade implícitos. `src/identidade.rs`:
   - `pub const NOME_APP: &str = "Olimpic";`
   - `pub const SUBTITULO: &str = "Preparatório para olimpíadas de matemática do 6º ano";`
   - `pub fn versao() -> &'static str` (= `env!("CARGO_PKG_VERSION")`, versão única do workspace);
   - `pub fn titulo_janela() -> String` → `"Olimpic 0.1.0"` (formato `"{NOME_APP} {versao}"`);
   - `pub struct ProvaAlvo { pub nome: &'static str, pub nivel: &'static str }` com `pub fn rotulo(&self) -> String`
     → `"OBMEP — Nível 1"` (nome, travessão, nível);
   - `pub const PROVAS_ALVO: [ProvaAlvo; 4]` = OBMEP/"Nível 1", "Canguru de Matemática Brasil"/"Nível E",
     OBM/"Nível 1", "OPM"/"Categoria do 6º ano" (mesma tabela do topo do `ROADMAP.md`).
   Testes em `#[cfg(test)] mod tests` no próprio arquivo: `titulo_janela` começa com `"Olimpic "` e termina com
   `versao()`; `versao()` tem 3 partes numéricas separadas por ponto; `PROVAS_ALVO` tem 4 itens com nomes distintos
   (comparação via `BTreeSet`, determinística) e nenhum campo vazio; `PROVAS_ALVO[0].rotulo() == "OBMEP — Nível 1"` e
   `PROVAS_ALVO[1].rotulo() == "Canguru de Matemática Brasil — Nível E"`.
   — arquivos: `crates/olimpic-core/Cargo.toml`, `crates/olimpic-core/src/lib.rs`, `crates/olimpic-core/src/identidade.rs`
   — teste: `cargo test -p olimpic-core` → 4 testes ok, 0 falhas; cada um falha se a constante/formatação mudar ou
   faltar.

5. **`olimpic-app`: tela inicial que usa o core, testada sem GPU.** `crates/olimpic-app/Cargo.toml`: dependências
   `olimpic-core = { path = "../olimpic-core" }`, `eframe`, `log` (workspace); em
   `[target.'cfg(target_arch = "wasm32")'.dependencies]`: `wasm-bindgen-futures`, `web-sys` (com as features que o
   `WebRunner` do eframe 0.38 pedir, ex. `Document`, `Window`, `HtmlCanvasElement`, `Element`);
   `[dev-dependencies] egui_kittest = { workspace = true }`; `[lints] workspace = true`.
   - `src/lib.rs`: `pub struct OlimpicApp` (`Default`) que implementa `eframe::App` (conferir em docs.rs do eframe 0.38
     se o método obrigatório é `update(&mut self, ctx, frame)` ou `ui(...)`) e, num `CentralPanel`, chama
     `pub fn tela_inicial(ui: &mut egui::Ui)` (`use eframe::egui;`). `tela_inicial` desenha: `heading` com
     `identidade::NOME_APP`, `label` com `identidade::SUBTITULO`, um `label` por `PROVAS_ALVO` com `prova.rotulo()`,
     e `label` com `format!("versão {}", identidade::versao())`. **Nenhum texto do domínio escrito à mão no app**:
     tudo vem do core (regra de reuso).
   - `src/main.rs`: `#[cfg(not(target_arch = "wasm32"))] fn main() -> eframe::Result` com `eframe::run_native(&identidade::titulo_janela(), NativeOptions::default(), Box::new(|_cc| Ok(Box::new(OlimpicApp::default()))))`;
     `#[cfg(target_arch = "wasm32")] fn main()` no padrão do `eframe_template`: `eframe::WebLogger::init`, busca o
     canvas `olimpic_canvas`, `eframe::WebRunner::new().start(...)` em `wasm_bindgen_futures::spawn_local`; em `Ok`
     remove o elemento `#carregando`; em `Err` troca o texto de `#carregando` por
     `"Falha ao iniciar o Olimpic. Veja o console do navegador."` e registra o erro com `log::error!`. Os ids
     `olimpic_canvas`/`carregando` ficam numa `const` em `main.rs` e no `index.html` (passo 6) — só esses dois lugares.
   - `tests/tela_inicial.rs` com `egui_kittest::Harness::new_ui(olimpic_app::tela_inicial)`: (a) `harness.get_by_label(identidade::NOME_APP)`
     e `get_by_label(identidade::SUBTITULO)` existem; (b) para cada `PROVAS_ALVO`, `get_by_label(&prova.rotulo())`
     existe; (c) `get_by_label(&format!("versão {}", versao()))` existe. Sem a tela, `get_by_label` entra em pânico e o
     teste falha.
   — arquivos: `crates/olimpic-app/Cargo.toml`, `crates/olimpic-app/src/lib.rs`, `crates/olimpic-app/src/main.rs`,
   `crates/olimpic-app/tests/tela_inicial.rs`
   — teste: `cargo test -p olimpic-app` → 3 testes ok; `cargo build --release -p olimpic-app` compila o nativo (sem
   abrir janela).

6. **Build web com trunk, num lugar só.** Em `crates/olimpic-app/`:
   - `index.html`: `lang="pt-BR"`, `<title>Olimpic</title>`, CSS mínimo (html/body 100%, margem 0, canvas ocupando a
     janela), `<link data-trunk rel="rust" data-wasm-opt="0" />`, `<canvas id="olimpic_canvas"></canvas>` e
     `<p id="carregando">Carregando…</p>`.
   - `Trunk.toml`: `[build] target = "index.html"`, `dist = "dist"`; `[serve]` endereço `127.0.0.1`, porta `8080`
     (conferir os nomes das chaves no trunk 0.22 com `trunk config show`).
   - `scripts/app.sh build|serve [-- args extras do trunk]`: carrega `scripts/cargo-env.sh`, entra em
     `crates/olimpic-app` e roda `trunk build --release "$@"` ou `trunk serve --release "$@"`; sem trunk → mensagem
     "trunk ausente: rode bash scripts/instalar-ferramentas.sh" e sai 1. No cabeçalho: `serve` abre em
     `http://localhost:8080` no navegador do Windows; se o encaminhamento de localhost do WSL não funcionar, usar
     `bash scripts/app.sh serve -- --address 0.0.0.0`; agente que deixar o serve em segundo plano registra o PID com
     `scripts/resources.sh --track`.
   — arquivos: `crates/olimpic-app/index.html`, `crates/olimpic-app/Trunk.toml`, `scripts/app.sh`
   — teste: `bash scripts/app.sh build` sai 0 e `ls crates/olimpic-app/dist/*.wasm crates/olimpic-app/dist/index.html`
   lista 1 `.wasm` e o `index.html`; `git status --porcelain` não mostra `dist/`.

7. **Smoke test do WASM num navegador headless.** `scripts/smoke-web.sh [dir_dist]` (padrão
   `crates/olimpic-app/dist`): localiza o navegador por `OLIMPIC_CHROME` ou pelo glob mais novo
   `~/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell` (ausente →
   mensagem com `npx playwright install chromium-headless-shell` e sai 1, **não** pula em silêncio); sobe
   `python3 -u -m http.server 0 --bind 127.0.0.1 --directory <dir>` (porta livre lida da saída), com `trap` que mata o
   servidor em qualquer saída; roda `timeout 60 chrome-headless-shell --no-sandbox --use-angle=swiftshader --enable-unsafe-swiftshader --enable-logging=stderr --v=0 --virtual-time-budget=15000 --dump-dom http://127.0.0.1:<porta>/`.
   Passa só se: o DOM tem `id="olimpic_canvas"`, **não** tem `id="carregando"` (o app iniciou e removeu o texto) e o
   stderr não contém `panicked`. Imprime `smoke web: OK` ou o motivo da falha.
   — arquivos: `scripts/smoke-web.sh`
   — teste: `bash scripts/smoke-web.sh` → `smoke web: OK` com o dist do passo 6; contraprova: com um diretório
   temporário contendo só um `index.html` com `<p id="carregando">` (o que aconteceria se o WASM não iniciasse),
   `bash scripts/smoke-web.sh <esse dir>` sai ≠ 0. Depois de qualquer execução, `pgrep -f "http.server 0"` não acha
   servidor.

8. **Etapas locais do portão.** Criar `scripts/check.local.sh` com `check_local QUICK`:
   - sempre: **arquitetura** — `cargo tree -p olimpic-core -e normal,build --prefix none` não pode conter
     `egui`, `eframe`, `winit`, `web-sys`, `wasm-bindgen` nem `glow` (falha listando o que achou);
     `bash scripts/test-cargo-env.sh`;
   - só no completo (`QUICK=0`): `cargo clippy -p olimpic-app --target wasm32-unknown-unknown -- -D warnings`
     (o código `cfg(target_arch = "wasm32")` não é visto pelo clippy nativo); `bash scripts/app.sh build`;
     `bash scripts/smoke-web.sh`.
   Cada subetapa imprime seu nome; a função retorna ≠ 0 se qualquer uma falhar (não para na primeira, para o relatório
   mostrar tudo).
   — arquivos: `scripts/check.local.sh`
   — teste: `bash scripts/check.sh --quick` mostra "etapas locais (check.local.sh)" ✔; contraprova manual: acrescentar
   temporariamente `eframe` às dependências do core faz o portão rápido falhar na checagem de arquitetura (desfazer
   antes do commit).

9. **Documentar no `CLAUDE.md` (seção "Projeto").** Substituir o item "Stack de código: ainda não definida…" por:
   - **Stack:** Rust stable (`rust-toolchain.toml`), workspace com `crates/olimpic-core` (lógica pura) e
     `crates/olimpic-app` (egui/eframe 0.38, backend glow; WASM via trunk 0.22.2).
   - **Comandos:** `bash scripts/instalar-ferramentas.sh` (uma vez: trunk, target wasm, rustfmt, clippy);
     `bash scripts/check.sh [--quick]`; `cargo test -p olimpic-core`; `bash scripts/app.sh serve` → abrir
     `http://localhost:8080` no navegador do Windows; `bash scripts/app.sh build` (gera `crates/olimpic-app/dist/`);
     `bash scripts/smoke-web.sh`.
   - **Build fora do NTFS:** `scripts/cargo-env.sh` põe o target em `~/.cache/olimpic-target/<worktree>` (semeado a
     partir do main; apagado por `wt.sh remove`). Rodar cargo à mão: `source scripts/cargo-env.sh` antes.
   - **Regras de arquitetura:** (1) `olimpic-core` não depende de egui/eframe/web-sys/wasm-bindgen — o portão confere;
     (2) toda regra de negócio, número e texto do domínio mora no core, com teste; o app só desenha e traduz eventos em
     chamadas ao core; (3) tempo e aleatoriedade entram como parâmetro (relógio/semente injetados), nunca lidos
     escondidos no core; (4) versões de dependências só em `[workspace.dependencies]`; (5) `unsafe` proibido
     (`forbid`); (6) testes de tela com `egui_kittest` (sem GPU); o portão completo inclui clippy WASM, `trunk build`
     e o smoke headless.
   — arquivos: `CLAUDE.md` (só a seção "Projeto")
   — teste: `grep -n "olimpic-core" CLAUDE.md` acha a seção; `grep -c "ainda não definida" CLAUDE.md` → 0.

10. **Portão completo e commit.** `scripts/resources.sh --wait`, depois `bash scripts/check.sh` (completo) no
    worktree; anotar no relatório o tempo de cada etapa impresso pelo portão. Commit no branch `feat/esqueleto-app`.
    — arquivos: nenhum novo
    — teste: `RESULTADO: PASSOU`, stacks: `rust`.

## Paralelismo
Sequencial. Os passos dependem em cadeia (o trunk do passo 1 é usado no 6–8; o `cargo-env.sh` do 2 é usado por
`check.sh`, `app.sh` e `check.local.sh`; o app do 5 depende do core do 4), e o gargalo é a compilação do eframe, que
com 4 núcleos e 7,8 GB não deve rodar duas vezes ao mesmo tempo.

## Ordem de merge
feat/esqueleto-app

## Aceite verificável
- [ ] `trunk --version` → `trunk 0.22.2`; `bash scripts/instalar-ferramentas.sh` na segunda vez imprime "já instalado".
- [ ] `bash scripts/test-cargo-env.sh` → `test-cargo-env: 6/6 ok`.
- [ ] `cargo test -p olimpic-core` (após `source scripts/cargo-env.sh`) → `4 passed; 0 failed`.
- [ ] `cargo test -p olimpic-app` → `3 passed; 0 failed` (testes `egui_kittest`).
- [ ] `cargo tree -p olimpic-core -e normal,build --prefix none | grep -Ei 'egui|eframe|winit|web-sys|wasm-bindgen|glow'` → nenhuma linha (core sem dependências).
- [ ] `bash scripts/check.sh --quick` → `RESULTADO: PASSOU`, stacks `rust`, com ✔ em format, clippy, testes e "etapas locais".
- [ ] `bash scripts/check.sh` (completo) → `RESULTADO: PASSOU`, incluindo ✔ "build (release)" e "etapas locais"
      (clippy WASM, `trunk build`, `smoke web: OK`).
- [ ] `ls crates/olimpic-app/dist/*.wasm | wc -l` → `1`.
- [ ] `bash scripts/smoke-web.sh <dir temporário com index.html contendo id="carregando">` → sai ≠ 0 (o smoke detecta app que não iniciou).
- [ ] Depois do portão no worktree: `test -d ~/.cache/olimpic-target/esqueleto-app && test ! -d /mnt/c/Olimpic-wt/esqueleto-app/target` → sai 0.
- [ ] `git ls-files | grep -E '(^|/)(target|dist)/'` → nenhuma linha; `git ls-files Cargo.lock` → `Cargo.lock`.
- [ ] `grep -c "ainda não definida" CLAUDE.md` → `0`; a seção "Projeto" lista os comandos e as 6 regras do passo 9.
- [ ] Comportamento observável (orquestrador/usuário): `bash scripts/app.sh serve` e abrir `http://localhost:8080` no
      navegador do Windows → tela com o título "Olimpic", o subtítulo, as 4 provas-alvo e "versão 0.1.0". Encerrar o
      serve ao fim (`scripts/resources.sh --leftovers`).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Build frio do eframe lento/pesado (nativo debug + release + WASM) | alta | Backend `glow` em vez de `wgpu`; `CARGO_BUILD_JOBS=3`; target em ext4 (`~/.cache/olimpic-target`); `resources.sh --wait` antes; worktrees futuros semeados do main |
| `cp -a` da semente gasta disco (cada target pode ter 1–3 GB) | média | Um diretório por worktree, apagado por `wt.sh remove`; 847 GB livres no disco do Linux |
| eframe nativo com `x11` exigir biblioteca `-dev` do sistema | baixa | x11 do winit/glutin usa dlopen; se falhar, registrar o erro e trocar a feature (ex.: sem `x11` e só checagem) **sem** instalar pacotes do sistema sem avisar o orquestrador |
| API do eframe 0.38 diferente do template conhecido (`update` vs `ui`, assinatura do `WebRunner::start`) | média | Executor confere em docs.rs/eframe/0.38.0 e no `eframe_template` antes de escrever `main.rs` |
| trunk baixa `wasm-bindgen-cli` na primeira build (rede) | média | Ocorre uma vez (cache em `~/.cache/trunk`); `wasm-opt` desligado evita baixar o binaryen |
| Encaminhamento de localhost WSL→Windows não funcionar com `127.0.0.1` | baixa | `bash scripts/app.sh serve -- --address 0.0.0.0` documentado no `app.sh` e no `CLAUDE.md` |
| Smoke headless instável (WebGL por SwiftShader, tempo virtual) | baixa | Testado nesta máquina: `getContext('webgl2')` funciona com `--use-angle=swiftshader`; `timeout 60`; contraprova prova que o smoke detecta falha |
| Servidor do smoke órfão | baixa | `trap` mata o `http.server`; aceite confere com `pgrep` |
| `rm -rf` do cache apagar algo errado | baixa | Só via `olimpic_target_remover`, com guarda de prefixo e de `..`, coberta por `test-cargo-env.sh` |

## Ressalvas pendentes afetadas
Nenhuma (a tabela de ressalvas está vazia).
