# Plano: portao-recompila

**Item do roadmap:** Ressalva F1 (fluxo/orquestrador, major): o executor do sentar-alunos viu o cargo **não recompilar**
depois de editar arquivos no worktree em `/mnt/c` (NTFS via 9p no WSL2) e precisou de `touch`. Há risco de o portão
passar com binário ou teste velho. Investigar e tornar o portão imune. Junto: ressalvas D1 e D2 do esqueleto-app.
**Tipo de entrega:** ferramenta   **Data:** 2026-12-05

## Objetivo
Qualquer `cargo` rodado depois de `source scripts/cargo-env.sh` (no portão, no `app.sh` e nas chamadas manuais dos
agentes) passa a compilar **o conteúdo atual** do checkout. Isso vale para edições feitas segundos depois de um build
e para um target semeado a partir do main. Um teste automático do portão prova os dois casos.

## Diagnóstico (medido nesta máquina, 2026-12-05)

Fiz os experimentos numa pasta descartável em `/mnt/c/Users/Public` (já apagada) e no scratchpad. O cargo é o 1.100.1.

1. **Causa principal: dois relógios.** O 9p grava no `/mnt/c` o mtime com o relógio do **Windows**. O target fica em
   `~/.cache/olimpic-target/…` (ext4) e recebe o relógio da **VM Linux**. A VM está **15,1 s adiantada** e a diferença
   chegou a 15,5 s seis minutos depois, ou seja, ela vai mudando. Conferi de três formas: `echo > /mnt/c/...` seguido
   de `stat`, `powershell.exe [DateTimeOffset]::UtcNow` e um arquivo criado pelo `cmd.exe`.
   O cargo considera a fonte velha quando `mtime(fonte) <= mtime(fingerprint/dep-*)`. Esse `dep-*` recebe o mtime de
   `invoked.timestamp`, que é a hora Linux em que o rustc foi chamado. Por isso, uma edição feita até ~15 s depois do
   início de um build fica com mtime **anterior** à referência e o cargo responde "Fresh".
   **Reproduzido:** compilei um bin que imprime "versao 1", troquei para "versao 2" 2 s depois e o `cargo run`
   respondeu `Finished … 0.04s` e imprimiu **"versao 1"**. Esse é o ciclo editar→testar do executor, que é mais curto
   que 15 s.
2. **Hipótese 1 confirmada (semeadura).** Nos crates do workspace, o dep-info do fingerprint guarda caminhos relativos
   ao pacote (`src/main.rs`, conferido com `od` em `build/<crate>/<hash>/fingerprint/dep-bin-*`), e o hash da unidade
   não depende da pasta. Por isso o `cp -a` do target do main faz o worktree herdar o estado "fresco" do main.
   **Reproduzido:** o worktree tinha "v1"; o main avançou para "v2" e foi compilado antes da semeadura; o `cargo run`
   no worktree imprimiu **"v2-main"**, ou seja, rodou o código de outro branch. Basta o main ser compilado depois do
   checkout do worktree, por exemplo um merge de outra feature durante um trabalho em paralelo.
3. **Precisão do 9p.** Escrita pelo Windows tem resolução de 100 ns. Um `touch -d @t` explícito via 9p **é truncado
   para segundos inteiros** (pedi `…117.5588`, ficou gravado `…117.000`). Um `touch` sem data usa o relógio do Windows
   e por isso **não resolve** se for feito logo depois do build. Isso explica por que o `touch` do executor "às vezes"
   funcionou.
4. **Alternativas descartadas:**
   - `-Zchecksum-freshness`, a detecção por conteúdo do próprio cargo: no 1.100.1 continua instável. Exigiria
     `RUSTC_BOOTSTRAP=1`, que altera build scripts que sondam o nightly (proc-macro2, anyhow) e recompila tudo.
   - Acertar o relógio: não há sudo, e a VM já bate com o RTC (`timedatectl`), então quem desvia é o Windows. Isso está
     fora do controle do projeto e volta a derivar.
   - Target no NTFS: é a lentidão que o `cargo-env.sh` existe para evitar.

**Correção pela causa raiz.** As referências do cargo estão no relógio Linux e não é possível mudar o critério do cargo
estável. Então o `cargo-env.sh` passa a trazer as fontes **alteradas** para esse mesmo relógio, e só elas. Ele guarda
um manifesto `(mtime, tamanho, caminho)` dos arquivos do checkout dentro do target. Todo arquivo cuja linha mudou
desde a última sincronização ganha o mtime `$(date +%s)+1`, um segundo inteiro por causa do truncamento do 9p. Esse
valor é sempre maior que qualquer referência que já existe. O método não depende do tamanho da diferença entre os
relógios nem do sentido dela. A semeadura não copia o manifesto, então o primeiro uso no worktree recarimba tudo: os 2
crates do workspace recompilam uma vez e as dependências do registro continuam aproveitadas.

## Fora do escopo
- Acertar o relógio do Windows/WSL ou exigir sudo/admin.
- `RUSTC_BOOTSTRAP` e `-Zchecksum-freshness`.
- Recompilação automática do `trunk serve` (watch) quando a edição é feita durante o serve. Fica documentado: reiniciar
  `app.sh serve`, que sincroniza ao carregar.
- Mudanças em `scripts/wt.sh`, `scripts/check.sh` e `CLAUDE.md`. O `check.sh` já carrega o `cargo-env.sh` e o
  `wt.sh gate` já chama o `check.sh`.
- Qualquer mudança em `crates/`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `olimpic_target_dir`, `olimpic_target_semear`, caminho de carga com `OLIMPIC_CARGO_ENV_SO_FUNCOES` | `scripts/cargo-env.sh` | Recebem a sincronização. `semear` passa a apagar o manifesto copiado |
| Carga do `cargo-env.sh` no portão | `scripts/check.sh:23`, `scripts/app.sh:17` | Sem mudança: ao carregar, sincroniza e define o `cargo()` que sincroniza a cada chamada |
| Mini-harness `caso` + resumo "X: N/N ok" | `scripts/test-cargo-env.sh:13-22,63-64` | **Extraído** para `scripts/lib-teste.sh`, porque passa a ser usado por dois testes (regra "não repetir") |
| Etapas locais do portão (`_local_etapa`) | `scripts/check.local.sh` | Recebe a etapa `test-check-local` e a função de arquitetura no nível de cima, para poder ser testada |
| `git ls-files -co --exclude-standard` | git | Lista as fontes do checkout, respeitando o `.gitignore` (`dist/`, `out/`, `target/`) |

## Passos

1. **Extrair o harness e corrigir D2** — arquivos: `scripts/lib-teste.sh` (novo), `scripts/test-cargo-env.sh`.
   - `lib-teste.sh` (carregado com `source`) define `TESTE_TOTAL=0 TESTE_OK=0`, `caso "desc" cmd...` (roda
     `( "$@" )` num subshell e imprime `  ok   desc` ou `  FALHOU desc`) e `resumo <nome>` (imprime
     `<nome>: OK/TOTAL ok` e retorna != 0 se algum caso falhou).
   - `test-cargo-env.sh` usa o lib, com `com_funcoes() { OLIMPIC_CARGO_ENV_SO_FUNCOES=1 source "$ROOT/scripts/cargo-env.sh"; "$@"; }`
     e `caso "…" com_funcoes t_x`.
   - Antes de trocar o `HOME`: `REAL_HOME=$HOME`. Se existir, `source "$REAL_HOME/.cargo/env"`. Depois
     `export CARGO_HOME="${CARGO_HOME:-$REAL_HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$REAL_HOME/.rustup}"`, porque
     sem isso o cargo e o rustup procurariam o toolchain no HOME descartável.
   - **D2:** `t_remover_recusa` usa `"$TMP/fora-do-cache"` em vez de `/tmp/olimpic-test-x` e não faz `rmdir` manual.
   - teste: `bash scripts/test-cargo-env.sh` → `test-cargo-env: 6/6 ok`. `grep -c olimpic-test-x scripts/test-cargo-env.sh`
     → `0`. Antes deste passo, o grep dá 2.

2. **Sincronização das fontes (funções)** — arquivo: `scripts/cargo-env.sh`.
   - `olimpic_fontes_manifesto <target>` → `echo "$target/.olimpic-fontes"`. É o único lugar que conhece o nome.
   - `olimpic_fontes_listar <raiz>` → para cada caminho de `git -C raiz ls-files -z -co --exclude-standard` **que
     exista** (rastreados e apagados ficam de fora), imprime `"%.9Y %s %n"` (mtime, tamanho, caminho relativo),
     ordenado. Usa um único `xargs -0 -r stat` dentro de `raiz`. Retorna != 0 se o git falhar.
   - `olimpic_fontes_sincronizar <raiz> <target>`:
     - lista os arquivos;
     - os caminhos cuja linha não está no manifesto (via `comm -13`) recebem
       `touch -m -d "@$carimbo"` com `carimbo=$(( $(date +%s) + 1 ))`;
     - grava o manifesto novo de forma **determinística**: as linhas que não mudaram ficam como estão e as carimbadas
       viram `"$carimbo.000000000 <tamanho> <caminho>"`. Não faz um novo `stat`, para não haver corrida com uma
       edição concorrente;
     - imprime em stderr `cargo-env: N arquivo(s) alterado(s) recarimbado(s) no relógio do Linux` só quando N > 0;
     - se git, stat, touch ou a escrita falharem, a mensagem diz qual arquivo ou comando falhou e a função retorna
       != 0. Nunca falha em silêncio.
   - teste (novos casos em `test-cargo-env.sh`, num repositório git descartável dentro de `$TMP`):
     - `t_sincronizar_carimba_so_o_alterado`: 2 arquivos; o primeiro sync carimba os 2; depois `a` é editado e tem
       o mtime atrasado em 60 s (`touch -m -d @$(( $(date +%s) - 60 ))`, simulando o relógio do Windows). O segundo
       sync deixa o mtime de `a` em ≥ agora e o de `b` igual ao anterior.
     - `t_sincronizar_idempotente`: um segundo sync seguido não muda nenhum mtime, não imprime nada e deixa o
       manifesto byte a byte igual.
     - Sem o passo, a função não existe e os dois casos falham.

3. **Semeadura sem manifesto** — arquivo: `scripts/cargo-env.sh` (`olimpic_target_semear`).
   - Depois do `cp -a`: `rm -f -- "$(olimpic_fontes_manifesto "$destino")"`. O primeiro sync do worktree recarimba
     tudo, porque o estado "fresco" herdado do main não vale para outro checkout (diagnóstico, item 2).
   - teste: `t_semear_sem_manifesto`: a semente tem `.olimpic-fontes` e `arq`; o destino tem `arq` e **não** tem o
     manifesto. Hoje falharia, porque o `cp -a` copia tudo.

4. **Carga: sincronizar sempre e embrulhar o `cargo`** — arquivos: `scripts/cargo-env.sh` (bloco final e cabeçalho),
   `scripts/test-cargo-env.sh`.
   - No bloco de carga (não quando `OLIMPIC_CARGO_ENV_SO_FUNCOES=1`):
     - guardar `OLIMPIC_RAIZ` (global, sem export) no lugar de `_olimpic_raiz`;
     - depois do target e dos jobs, rodar `olimpic_fontes_sincronizar "$OLIMPIC_RAIZ" "$CARGO_TARGET_DIR"`, também
       quando o `CARGO_TARGET_DIR` já veio definido. Se falhar: aviso em stderr;
     - definir
       `cargo() { olimpic_fontes_sincronizar "$OLIMPIC_RAIZ" "${CARGO_TARGET_DIR:?}" || { echo "cargo-env: não sincronizei as fontes; cargo NÃO executado" >&2; return 1; }; command cargo "$@"; }`.
     - O efeito é que cada `cargo …` do `check.sh` e do `check.local.sh` sincroniza antes. Isso também cobre um shell
       que carregou o env uma vez e editou depois (terminal do usuário, sessão persistente), e o `trunk` do `app.sh`
       se beneficia do sync feito na carga.
   - Atualizar o cabeçalho de `cargo-env.sh`: as funções novas, o manifesto, o `cargo()` e o porquê (os dois relógios,
     com os números do diagnóstico).
   - Testes (helper `projeto_falso <dir> <texto>`, rodando em `$TMP`):
     - O helper faz `git init -q -b main`, copia `$ROOT/scripts/cargo-env.sh` e `$ROOT/rust-toolchain.toml`, cria um
       `Cargo.toml` de bin `olimpic-e2e` (edition 2024, sem dependências), um `src/main.rs` que imprime `<texto>`,
       um `.gitignore` com `target/`, e faz o commit com `git -c user.name=teste -c user.email=teste@exemplo`.
       Usar `CARGO_BUILD_JOBS=1`, para o `resources.sh` não ser chamado.
     - `t_target_predefinido` (reescrito): roda no projeto falso, **não** na raiz real, para o teste nunca recarimbar
       o repositório verdadeiro. Continua conferindo que um `CARGO_TARGET_DIR` predefinido é respeitado, e agora
       também que o manifesto foi criado nele.
     - `t_e2e_edicao_com_relogio_atrasado`: num subshell, `source scripts/cargo-env.sh` e `cargo run -q`, que imprime
       `v1`. Em seguida troca para `v2` e atrasa o mtime em 60 s. Controle: `command cargo run -q` tem de imprimir
       `v1`; isso prova que a simulação reproduz o defeito, e se não imprimir o caso falha com "simulação inválida".
       Depois, `cargo run -q`, que agora é o embrulho, tem de imprimir `v2`. **Sem o passo 4, o `cargo` é o binário
       e imprime `v1`, e o caso falha.**
     - `t_e2e_semente_do_main_mais_novo`: `proj` em `v1`, `git worktree add ../wts/feat -b feat/x`, `proj` vai para
       `v2` com commit, e `(cd proj; source …; cargo run -q)` imprime `v2`. Depois atrasa em 60 s todos os arquivos de
       `wts/feat`, como num checkout anterior ao build do main. Então `(cd wts/feat; source scripts/cargo-env.sh; cargo run -q)`
       tem de imprimir **`v1`**. Hoje imprime `v2`, conforme a reprodução do diagnóstico.
   - Resultado esperado depois do passo: `test-cargo-env: 11/11 ok`.

5. **D1: arquitetura sem falso positivo e sem silêncio** — arquivos: `scripts/check.local.sh`,
   `scripts/test-check-local.sh` (novo).
   - Em `check.local.sh`, uma função no nível de cima `olimpic_arquitetura_core`:
     - `arvore="$(cargo tree -p olimpic-core -e normal,build --prefix none --format '{p}')"`. Se falhar, a mensagem é
       "cargo tree falhou: não dá para conferir a arquitetura" e a função retorna 1;
     - se nenhuma linha começa com `olimpic-core `, a mensagem é "saída inesperada do cargo tree" e a função retorna 1;
     - os nomes de pacote saem de `awk '{print $1}' | sort -u` e são comparados com
       `grep -Ex '(egui|eframe|winit|web-sys|wasm-bindgen|glow)([-_].*)?'`. Só o nome entra na comparação, nunca o
       caminho;
     - qualquer achado é listado e a função retorna 1.
   - O `check_local` passa a chamar `_local_etapa "arquitetura (olimpic-core sem UI)" olimpic_arquitetura_core` (o
     `_local_arquitetura` sai) e ganha `_local_etapa "test-check-local" bash "$root/scripts/test-check-local.sh"`.
   - `test-check-local.sh` (usa `lib-teste.sh`): coloca um `cargo` falso em `$TMP/bin` no começo do `PATH`. Ele
     imprime `$CARGO_FALSO_SAIDA` e sai com `$CARGO_FALSO_RC`. O teste faz `source scripts/check.local.sh`, que só
     define funções. Casos:
     1. cargo com rc=1 → a função falha. Hoje passaria, por causa do `|| true`.
     2. saída vazia com rc=0 → a função falha.
     3. `olimpic-core v0.1.0 (/mnt/c/Olimpic-wt/egui-tema/crates/olimpic-core)` + `serde v1.0.0` → a função passa.
        Hoje acusaria `egui`.
     4. `olimpic-core v0.1.0 (…)` + `egui-winit v0.38.0` → a função falha e lista `egui-winit`.
   - teste: `bash scripts/test-check-local.sh` → `test-check-local: 4/4 ok`.

6. **Portão e prova no 9p real** — sem arquivos novos.
   - `bash scripts/check.sh --quick` no worktree.
   - Fazer o roteiro manual do aceite, item "9p real", e colar a saída no relatório do executor.

## Paralelismo
Sequencial. `scripts/lib-teste.sh` é usado pelos passos 1, 4 e 5. Os passos 2 a 4 mexem nas mesmas funções de
`cargo-env.sh` e em `test-cargo-env.sh`. O item é pequeno (P) e um único executor é mais seguro do que dividir.

## Ordem de merge
feat/portao-recompila

## Aceite verificável
- [ ] `bash scripts/test-cargo-env.sh` → `test-cargo-env: 11/11 ok`.
- [ ] Teste falha sem a correção: no worktree, `t=$(mktemp) && cp scripts/cargo-env.sh "$t" && git show main:scripts/cargo-env.sh > scripts/cargo-env.sh && bash scripts/test-cargo-env.sh; cp "$t" scripts/cargo-env.sh; rm -f "$t"` → `test-cargo-env: 6/11 ok`. Os 5 casos novos, `semear sem manifesto`, `sincronizar ×2` e `e2e ×2`, aparecem como `FALHOU`. Depois, `git status --porcelain scripts/cargo-env.sh` → vazio.
- [ ] `bash scripts/test-check-local.sh` → `test-check-local: 4/4 ok`.
- [ ] `grep -c olimpic-test-x scripts/test-cargo-env.sh` → `0` (D2).
- [ ] Idempotência e custo: `bash -c 'source scripts/cargo-env.sh; time (source scripts/cargo-env.sh)' 2>&1` → a segunda carga não imprime `recarimbado` e leva `real` < 1 s.
- [ ] 9p real, no worktree em `/mnt/c`, cada linha logo depois da anterior (< 10 s):
  1. `source scripts/cargo-env.sh && cargo test -p olimpic-core -q` → passa.
  2. `printf '\n#[test]\nfn sentinela_f1() { panic!("sentinela F1"); }\n' >> crates/olimpic-core/src/lib.rs`
  3. `source scripts/cargo-env.sh && cargo test -p olimpic-core -q` → **falha** com `sentinela F1` (stderr mostra `1 arquivo(s) … recarimbado(s)`).
  4. `git checkout -- crates/olimpic-core/src/lib.rs && source scripts/cargo-env.sh && cargo test -p olimpic-core -q` → passa.
- [ ] `bash scripts/check.sh --quick` passa no worktree, e `scripts/wt.sh gate portao-recompila` (completo) passa.
- [ ] `shellcheck -S warning scripts/*.sh` sem achados (já faz parte do portão).
- [ ] `scripts/check.sh` passa.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O carimbo `agora+1` fica ≤ 1 s no futuro, e um build iniciado nesse segundo recompila de novo na próxima vez | média | É só uma recompilação extra e depois fica estável. Não afeta a correção do resultado |
| O embrulho `cargo()` surpreende num shell interativo que carregou o env | baixa | Só existe depois de `source scripts/cargo-env.sh`. Está documentado no cabeçalho. `command cargo` dá o binário cru |
| Ferramenta que chama o binário cargo direto (`trunk serve` em watch) com edição durante o serve | média | Fora do escopo. Documentado no cabeçalho: reiniciar `app.sh serve`. O portão usa `trunk build` depois do sync da carga |
| O relógio Linux é atrasado de uma vez pelo NTP, e as referências ficam no futuro | baixa | Hoje `System clock synchronized: no`. Se acontecer, o carimbo seguinte de cada arquivo editado cobre. Pior caso: `cargo clean` no target do worktree |
| O teste e2e depende de cargo/rustup com `HOME` trocado | média | `CARGO_HOME`/`RUSTUP_HOME` apontam para o HOME real (passo 1). Se o cargo não existir, o caso falha com mensagem (não é pulado) |
| Recarimbar o mtime muda metadados de arquivos versionados | baixa | O conteúdo não muda e o `git status` continua limpo, porque o git compara o conteúdo quando o stat muda |
| A semeadura passa a recompilar os 2 crates do workspace uma vez por worktree | certa | Custo de segundos a 1 min, e as dependências do registro (egui etc.) continuam aproveitadas. É o preço de não rodar o código de outro branch |

## Ressalvas pendentes afetadas
- **F1 (major):** resolvida. As duas causas, o relógio do Windows ~15 s atrás e o target semeado do main tido como
  fresco, ficam cobertas, com teste automático no portão e prova manual no 9p.
- **D1 (esqueleto-app, minor):** resolvida no passo 5.
- **D2 (esqueleto-app, minor):** resolvida no passo 1.
