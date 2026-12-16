# Plano: windows-nativo

**Item do roadmap:** (pré-requisito, fora da tabela) migrar o fluxo e o build do Olimpic do WSL para Windows nativo
(Git Bash + PowerShell 5.1; WSL proibido)   **Tipo de entrega:** ferramenta   **Data:** 2026-12-14

## Objetivo
Todos os scripts do fluxo (`scripts/*.sh`) e o portão completo (fmt, clippy nativo e WASM, testes, release, trunk e
smoke headless) rodam no Git Bash do Windows 10, sem nenhuma chamada a `wsl.exe`. A retomada após o limite de uso passa
a ser uma tarefa do Agendador que roda o Git Bash sem abrir janela. A medição de recursos e a limpeza de processos passam
a enxergar o Windows inteiro.

## Fora do escopo
- Manter compatibilidade com Linux/WSL. Os scripts passam a ser **só para Git Bash no Windows**. Não precisam quebrar
  de propósito no Linux, mas ninguém testa lá.
- Criar `.ps1`. A retomada continua em bash (justificativa no passo 7). O PowerShell só entra como consulta inline
  (`powershell.exe -NoProfile -NonInteractive -Command ...`) para listar processos.
- Registrar de verdade a tarefa agendada, rodar `schtasks /Run` ou matar processos reais durante a execução e os
  testes. Isso fica com o orquestrador depois do merge (ver o aceite).
- Mudar regras de negócio, telas ou conteúdo (`aulas/`, `banco/`). A única mudança de Rust é o comentário de doc da
  linha 1 de `crates/olimpic-app/src/main.rs`. Se um teste Rust falhar **só** por causa do Windows (caminho `/`, CRLF),
  a correção mínima é permitida e vai no relatório. Mesmo assim, é **proibido** tocar nos arquivos que os worktrees
  pendentes alteram: `crates/olimpic-core/src/{curriculo/pesos.rs,lib.rs,catalogo.rs,sala.rs,trilha/mod.rs,motor/atendimento.rs,motor/regencia.rs}`
  e `crates/olimpic-app/src/{cena.rs,interacao.rs,lib.rs,persistencia.rs,prova.rs}`, `crates/olimpic-app/tests/comum/mod.rs`.
- Tirar a feature `"x11"` do eframe (seria mexer no `Cargo.lock` com dois worktrees pendentes). Ela não tem efeito no
  Windows, porque o winit só a aplica em unix. Muda só o comentário.
- Editar `ROADMAP.md` ou `FEITO.md`. Ao registrar, o orquestrador troca a frase da Visão "este Windows 10 não tem WSLg"
  por "roda no navegador; o mesmo código abre janela nativa no Windows".
- Pedir exclusão no antivírus (Defender) para a pasta de targets: é opcional e fica a critério do usuário.

## Diagnóstico (medido nesta máquina em 2026-12-14, Git Bash MSYS 3.4.9, bash 5.2.21)
1. `bash scripts/resources.sh` imprime **`RAM: 100%`**. O `/proc/meminfo` do MSYS não tem `MemAvailable`, só `MemFree`,
   que bate com o `FreePhysicalMemory` do CIM (9,86 GB contra 9,75 GB). Com isso o `--wait` nunca libera.
   O `/proc/stat` tem só 4 campos (`user nice system idle`). O `cpu_pct` atual funciona, mas por acaso.
2. `resources.sh --leftovers` falha com `ps: unknown option -- o` e mesmo assim responde "Nenhum processo esquecido"
   (falha silenciosa). `/proc/<pid>/winpid` existe para PIDs do MSYS (exemplo: `$$=2024` → `8500`).
3. `jq`, `shellcheck`, `flock` e `crontab` não existem. Com o `jq` ausente, `critic-verdict.sh validate` imprime
   **`OK`** para `{}`, porque o `local errs; errs="$(jq ...)"` engole o erro. É outra falha silenciosa.
4. O `cargo` não está no PATH do Git Bash e `~/.cargo/env` não existe. Os binários estão em `$HOME/.cargo/bin`
   (cargo 1.100.1, trunk 0.22.2, targets `x86_64-pc-windows-msvc` e `wasm32-unknown-unknown`). O HOME tem espaço
   (`/c/Users/Diego Rossi`).
5. **VS Build Tools incompleto:** o `vswhere -all` dá `isComplete: 0`, o MSVC 14.44.35207 tem `link.exe`, mas **não há
   Windows SDK** (`C:\Program Files (x86)\Windows Kits\10\Lib` não existe). Sem o SDK nada linka (proc-macros
   incluídos). Também existe `/usr/bin/link.exe` (coreutils do MSYS) no PATH, e o rustc cai nele se não achar o MSVC.
6. `python3` é o stub da Microsoft Store. `py -3` → Python 3.14.7.
7. O cargo 1.100 usa o layout novo: o fingerprint do crate do workspace fica em
   `<perfil>/build/olimpic-core/<hash>/fingerprint/`, e o incremental fica em `<perfil>/incremental/olimpic_core-*`.
8. O `index.html` usa `data-wasm-opt="0"`, então só o `wasm-bindgen` é necessário. O `Cargo.lock` fixa
   `wasm-bindgen 0.2.130`. Sem esse binário no PATH, o trunk tenta baixá-lo da rede, o que é frágil nesta rede
   corporativa. O trunk aceita `--offline`/`TRUNK_OFFLINE`.
9. Downloads com `curl.exe --ssl-no-revoke` respondem 200: `trunk-x86_64-pc-windows-msvc.zip(.sha256)`
   (sha `d8bb35a396c6bc3df97ce108b945cb4b2f15f71b8be0972efd48b5e02664bcef`), jq 1.7.1 `sha256sum.txt`
   (`jq-windows-amd64.exe` = `7451fbbf37feffb9bf262bd97c54f0da558c63f0748e64152dd87b0a07b6d6ab`),
   `wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz(.sha256sum)` e `shellcheck-v0.10.0.zip` (este não publica checksum).
10. `git worktree list` já mostra caminhos `C:/...` (os metadados foram reparados) e `core.ignorecase=true`. O
    `git rev-parse --git-common-dir` devolve `C:/Olimpic/.git`, enquanto o `pwd` dá `/c/Olimpic`: comparar caminhos
    exige normalização.
11. O Git Bash converte argumentos que começam com `/` antes de passá-los a um `.exe` nativo, por exemplo
    `schtasks /Create` vira `C:/Program Files/Git/Create`. Isso afeta `schtasks` e `taskkill`.
12. O Chrome do usuário está aberto com o perfil padrão. O Chrome headless precisa de um `--user-data-dir` próprio.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Mini-harness `caso`/`resumo` | `scripts/lib-teste.sh` | Usado por todos os `test-*.sh`, inclusive os novos |
| `olimpic_target_dir/semear/remover` e o modo `OLIMPIC_CARGO_ENV_SO_FUNCOES=1` | `scripts/cargo-env.sh` | Mantidos, com outra base. `wt.sh remove` continua chamando `olimpic_target_remover` |
| Raiz principal via `git rev-parse --path-format=absolute --git-common-dir` | `scripts/wt.sh:16` | Vira `fluxo_raiz_principal` na lib (2º uso: `resources.sh` precisa do mesmo WT_ROOT a partir de um worktree) |
| `source "$HOME/.cargo/env"` (4 cópias: check.sh, app.sh, instalar-ferramentas.sh, test-cargo-env.sh) | — | As 4 viram uma função: `fluxo_garantir_path` |
| Fluxo de decisão de `--run` (ocioso / bloqueado / vivo / ping / retomada) e o prompt | `scripts/resume-after-limit.sh` | Mantidos. Trocam o agendador, a trava e a forma de chamar os binários |
| Download + SHA-256 do trunk | `scripts/instalar-ferramentas.sh` | Vira a função `baixar_conferido`, usada para trunk, wasm-bindgen, jq e shellcheck |
| Checagens do smoke (`#olimpic_canvas`, sem `#carregando`, sem `panicked`) e `--capturas` | `scripts/smoke-web.sh` | Mantidas. Trocam o navegador, o servidor e os caminhos |
| `projeto_falso` / e2e com cargo real | `scripts/test-cargo-env.sh` | Mantido o e2e da semeadura. Sai o do relógio |

## Passos

0. **Pré-voo (sem editar nada).** `export PATH="$HOME/.cargo/bin:$PATH"; cargo --version; rustup target list --installed`
   e `"/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`
   (precisa vir **não vazio**). Também `ls "/c/Program Files (x86)/Windows Kits/10/Lib/"*/um/x64/kernel32.lib`,
   que precisa existir. Se o MSVC completo ou o SDK faltar: **pare**, sem commit, e responda ao orquestrador
   `BLOQUEADO: VS Build Tools sem <o que falta>`. Os passos 1 a 11 até poderiam ser escritos, mas o aceite não roda.
   — arquivos: nenhum — teste: os próprios comandos.

1. **`scripts/lib-fluxo.sh` (novo, carregado com `source`, sem efeitos ao carregar).** Funções (cabeçalho com uso de cada uma):
   - `fluxo_caminho_win <p>` → `cygpath -m` (`/c/x` → `C:/x`; `C:\x` → `C:/x`; `C:/x` fica igual).
   - `fluxo_caminho_chave <p>` → `fluxo_caminho_win`, depois minúsculas e sem barra final. Serve para comparar caminhos
     e linhas de comando.
   - `fluxo_raiz_principal <dir>` → `dirname` do `git -C <dir> rev-parse --path-format=absolute --git-common-dir`
     (forma `C:/`).
   - `fluxo_state_dir <raiz>` → `${OLIMPIC_STATE_DIR:-<raiz>/.claude/state}`.
   - `fluxo_garantir_path` → põe `${CARGO_HOME:-$HOME/.cargo}/bin` e `$HOME/.local/bin` (onde fica o `claude.exe`)
     no início do PATH, só se existirem e ainda não estiverem lá (idempotente).
   - `fluxo_win <cmd> [args...]` → `MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' "$@"`, para executáveis nativos que
     recebem `/opção`.
   - `fluxo_python` → caminho de um `python.exe` real: `py -3 -c 'import sys;print(sys.executable)'` sem `\r`, com
     cache numa variável. Recusa caminho com `WindowsApps` e, se não achar nada, imprime vazio e retorna 1.
   - `fluxo_json_valido <arq>` → `jq empty` se o `jq` existir; senão `"$(fluxo_python)" -m json.tool <arq> >/dev/null`.
     Sem nenhum dos dois, retorna 1 com a mensagem "nem jq nem python".
   - Regra no cabeçalho: variável de ambiente ou argumento que contenha caminho e vá para um `.exe` nativo
     (`CARGO_TARGET_DIR`, `--user-data-dir`, `--directory`, `GIT_CEILING_DIRECTORIES`) passa por `fluxo_caminho_win`.
   — arquivos: `scripts/lib-fluxo.sh`, `scripts/test-lib-fluxo.sh` (novo) — teste: `bash scripts/test-lib-fluxo.sh` → **8/8**:
   (1) caminho_win nas 3 formas; (2) state_dir padrão e com `OLIMPIC_STATE_DIR`; (3) garantir_path põe `CARGO_HOME/bin`
   uma vez só, mesmo chamada 2×; (4) json_valido aceita `{}` e recusa `{`; (5) json_valido com `PATH=/usr/bin:/bin`
   (sem jq) usa o python e dá o mesmo resultado; (6) raiz_principal num `git worktree` descartável aponta para o repo
   principal; (7) `fluxo_win env` mostra `MSYS_NO_PATHCONV=1`; (8) `fluxo_python` devolve um executável que existe e
   não contém `WindowsApps`. Todos falham hoje porque o arquivo não existe.

2. **`scripts/cargo-env.sh` reescrito sem a sincronização de mtime.** Remover `olimpic_fontes_manifesto`,
   `olimpic_fontes_listar`, `olimpic_fontes_sincronizar` e a função `cargo()`, além do texto "Por que sincronizar".
   O cabeçalho passa a dizer, em 3 linhas, que no NTFS nativo fonte e target usam o mesmo relógio e por isso a
   sincronização (ressalva F1, WSL) não é mais necessária. Fica assim:
   - base `OLIMPIC_TARGET_BASE` (padrão `$(fluxo_caminho_win "${LOCALAPPDATA:-$HOME/AppData/Local}")/olimpic-target`);
     `olimpic_target_dir <raiz>` → `<base>/<basename raiz>`, sempre na forma `C:/`.
   - `olimpic_target_semear <destino> <semente>`: copia (`cp -a`) só se o destino não existe e a semente existe.
     Depois **apaga da cópia** os diretórios `*/build/olimpic-*`, `*/.fingerprint/olimpic-*` (layout antigo) e
     `*/incremental` (`find "$destino" -type d \( -path '*/build/olimpic-*' -o -path '*/.fingerprint/olimpic-*' -o -name incremental \) -prune -exec rm -rf -- {} +`).
     Assim o worktree reaproveita as dependências do registro, mas recompila os crates do workspace. É isso que
     resolve o problema 2 do `portao-recompila` (herdar o estado "fresco" do main) sem manifesto.
   - `olimpic_target_remover <dir>`: normaliza com `fluxo_caminho_chave` o dir e a base. Recusa `..`, a própria base e
     qualquer caminho fora de `<base>/`. Aceita as formas `/c/...`, `C:/...` e `C:\...`.
   - Ao carregar (sem `OLIMPIC_CARGO_ENV_SO_FUNCOES=1`): `source lib-fluxo.sh`, `fluxo_garantir_path`,
     `OLIMPIC_RAIZ`, exportar `CARGO_TARGET_DIR` (se não definido; semeia a partir de
     `olimpic_target_dir "$(fluxo_raiz_principal ...)"`) e `CARGO_BUILD_JOBS` via `bash "$OLIMPIC_RAIZ/scripts/resources.sh" --jobs`.
   — arquivos: `scripts/cargo-env.sh`, `scripts/test-cargo-env.sh` — teste: `bash scripts/test-cargo-env.sh` → **11/11**.
   Os casos usam `OLIMPIC_TARGET_BASE="$TMP/base"` (o HOME não é trocado: `CARGO_HOME`/`RUSTUP_HOME` reais):
   (1) mapeamento main/worktree; (2) base padrão sob `LOCALAPPDATA` em forma `C:/`; (3) semear copia;
   (4) semear não sobrescreve; (5) semear apaga `debug/build/olimpic-x/`, `debug/.fingerprint/olimpic-x/` e
   `debug/incremental/` e **mantém** `debug/build/serde/`; (6) `CARGO_TARGET_DIR` predefinido é respeitado;
   (7) carregar exporta `CARGO_TARGET_DIR` começando com `[A-Za-z]:/` e `CARGO_BUILD_JOBS`, acha o `cargo`
   (`command -v cargo`) e **não** define `cargo()` (`! declare -F cargo`); (8) remover recusa fora da base, com `..` e
   a própria base; (9) remover apaga dentro da base nas formas `/c/`, `C:/` e `C:\`; (10) e2e: `cargo run` imprime
   v1, `src/main.rs` vira v2 **imediatamente** (sem sleep) e `cargo run` imprime v2; (11) e2e: worktree criado em v1,
   main avança para v2, é commitado e compilado, e **só depois** o worktree carrega o env (semeado do main) →
   imprime **v1**. O caso 11 falharia sem a limpeza do passo de semear (imprimiria v2). O caso 5 garante que a
   limpeza não apaga dependências.

3. **`scripts/instalar-ferramentas.sh` para Windows.** Constantes fixas no topo: `TRUNK_VERSAO=0.22.2` +
   `TRUNK_SHA256=d8bb35a3...cef` (zip `trunk-x86_64-pc-windows-msvc.zip`); `WASM_BINDGEN_VERSAO=0.2.130` + SHA do
   `.tar.gz` (copiado do `.sha256sum` publicado); `JQ_VERSAO=1.7.1` + `JQ_SHA256=7451fbbf...6ab`
   (`jq-windows-amd64.exe`); `SHELLCHECK_VERSAO=0.10.0` + SHA do zip. Este último não tem checksum publicado: o
   executor baixa uma vez, calcula, fixa a constante e registra isso num comentário. A função única
   `baixar_conferido <url> <sha256> <arquivo>` usa `curl.exe --ssl-no-revoke -fsSL` e `sha256sum`, e apaga o arquivo
   se o hash não bate. Instala `trunk.exe`, `wasm-bindgen.exe`, `jq.exe` e `shellcheck.exe` em
   `${CARGO_HOME:-$HOME/.cargo}/bin` (que já está no PATH via `fluxo_garantir_path`). Cada ferramenta é pulada se
   `<ferramenta> --version` já mostra a versão certa (idempotente). Depois roda `rustup target add wasm32-unknown-unknown`
   e `rustup component add rustfmt clippy`. Novo modo **`--conferir`** (sem rede): imprime uma linha `ok`/`FALTA` para
   trunk, wasm-bindgen, jq, shellcheck, os 2 targets, MSVC (vswhere com `VC.Tools.x86.x64`) e Windows SDK
   (`kernel32.lib`), além de conferir que `WASM_BINDGEN_VERSAO` é igual à versão do `wasm-bindgen` no `Cargo.lock`.
   Sai com 1 se algo falta, e cada `FALTA` diz o que fazer (rodar o script; instalar a carga "Desenvolvimento para
   desktop com C++" com o Windows SDK). O executor **roda** o script uma vez (ele só escreve em `~/.cargo/bin`).
   — arquivos: `scripts/instalar-ferramentas.sh` — teste: `bash scripts/instalar-ferramentas.sh` 2× (a 2ª imprime
   "já instalado" para as 4 ferramentas) e `bash scripts/instalar-ferramentas.sh --conferir` → código 0. Também
   `OLIMPIC_CARGO_LOCK=<cópia com 0.2.999> bash scripts/instalar-ferramentas.sh --conferir` → código 1 e mensagem
   citando `WASM_BINDGEN_VERSAO` (a variável `OLIMPIC_CARGO_LOCK`, padrão `$ROOT/Cargo.lock`, existe para esse teste).

4. **`scripts/check.sh` e `scripts/check.local.sh`.**
   - `check.sh`: trocar `source "$HOME/.cargo/env"` por `source scripts/lib-fluxo.sh; fluxo_garantir_path`;
     `jq empty .claude/settings.json` → `fluxo_json_valido`; `PY=python3` → `PY="$(fluxo_python)"` (pula o Python se
     vazio); `"$ROOT/scripts/resources.sh" --jobs` → `bash "$ROOT/scripts/resources.sh" --jobs`. A mensagem
     "(shellcheck ausente: só bash -n)" ganha "— rode bash scripts/instalar-ferramentas.sh".
   - `check.local.sh`: nova função `olimpic_sem_wsl <dir>` que reprova (e lista arquivo:linha) qualquer `scripts/*.sh`
     com `wsl.exe` ou `wsl ` como comando. O padrão é montado sem a palavra literal, para o próprio arquivo não casar
     (exemplo: `p='ws''l'`). Os testes de shell rodam **num laço**: `for t in "$root"/scripts/test-*.sh`, exceto
     `test-smoke-web.sh`, que só roda no completo. Teste novo entra sem editar o `check.local.sh`. No completo, antes
     do clippy WASM: `_local_etapa "ferramentas" bash "$root/scripts/instalar-ferramentas.sh" --conferir`.
   — arquivos: `scripts/check.sh`, `scripts/check.local.sh`, `scripts/test-check-local.sh` — teste:
   `bash scripts/test-check-local.sh` → **6/6** (os 4 de hoje com `CORE` em caminho `C:\Olimpic-wt\...`, mais
   (5) pasta falsa com `scripts/x.sh` contendo `wsl.exe -d Ubuntu` reprova e cita `x.sh`; (6) pasta limpa passa).
   `bash scripts/check.sh --list` lista as etapas sem erro.

5. **`scripts/resources.sh` para Windows.** O cabeçalho passa a dizer "mede o Windows inteiro".
   - `ram_pct`: lê `${OLIMPIC_MEMINFO:-/proc/meminfo}` e usa `MemAvailable` se existir, senão `MemFree`.
   - `cpu_pct`: lê `${OLIMPIC_PROC_STAT:-/proc/stat}` e soma **só os campos presentes** (`${#a[@]}`). O idle é o campo 4
     (mais o 5, se existir).
   - `jobs_rec`: sem mudança (`nproc` = 4 → 3).
   - Tabela de processos numa função só, `processos_tsv`, que imprime `pid<TAB>ppid<TAB>nome<TAB>linha de comando`
     sem `\r`. Por padrão é uma consulta `powershell.exe -NoProfile -NonInteractive -Command` com
     `Get-CimInstance Win32_Process` e `[Console]::OutputEncoding=UTF8`; troca TAB e quebra de linha da linha de
     comando por espaço e exclui o próprio `$PID`. Se `OLIMPIC_PROCESSOS_TSV` aponta para um arquivo, lê dele (testes).
   - Candidatos = linhas cujo `nome + linha` casa com o padrão Windows:
     `cargo|rustc|trunk|wasm-bindgen|(chrome|msedge|chrome-headless-shell)(\.exe)?.*--headless|python[0-9.]*(\.exe)?.*-m (http\.server|pytest)|node(\.exe)?.*(serve|dev|watch|vite)`.
     Ficam sempre de fora: `claude.exe`, `powershell.exe` e o processo do próprio script.
   - `origin_of`: devolve `sessao` se o PID (Windows) está em `pids.tsv` (em `fluxo_state_dir`) ou é descendente de um
     registrado, **ou** se a linha dele, ou de um ancestral (até 10 níveis, pelo `ppid`), contém, normalizada por
     `fluxo_caminho_chave`, a raiz principal, `<raiz principal>-wt/` ou a base dos targets. Exceção: se algum ancestral
     for `Code.exe`, `rust-analyzer.exe` ou `devenv.exe`, a origem é `outra` (cargo do IDE). Nos demais casos, `outra`.
     O `WT_ROOT` sai de `fluxo_raiz_principal`, então rodar de um worktree não gera mais `windows-nativo-wt`.
   - `--track <pid> [desc]`: se `/proc/<pid>/winpid` existe (PID do MSYS, como `$!`), grava o winpid; senão grava o
     número como PID do Windows. Imprime `registrado: <winpid> (<desc>)`.
   - `--kill-session`: `fluxo_win "${OLIMPIC_TASKKILL:-taskkill.exe}" /PID <pid> /T` nos de origem `sessao`; depois de
     2 s, nos que sobraram, de novo com `/F`. No fim esvazia o `pids.tsv`. `outra` nunca é tocada.
   - Se a consulta ao PowerShell falha, `--leftovers` sai com código 1 e "não consegui listar os processos" (nada de
     "Nenhum processo esquecido" falso).
   — arquivos: `scripts/resources.sh`, `scripts/test-resources.sh` (novo) — teste: `bash scripts/test-resources.sh` →
   **11/11**: (1) RAM com `MemAvailable`; (2) RAM só com `MemFree` (8 de 16 GB livres → 50; hoje dá 100);
   (3) `cpu_pct` real devolve um inteiro de 0 a 100; (4) `--jobs` = max(1, nproc·3/4); com a tabela falsa
   (`OLIMPIC_PROCESSOS_TSV`, raiz real em forma `C:\`): (5) `cargo.exe` filho de `bash.exe ... C:\Olimpic\scripts\check.sh`
   → `sessao`; (6) `cargo.exe ... --manifest-path C:\Olimpic\Cargo.toml` filho de `Code.exe` → `outra`;
   (7) `chrome.exe` sem `--headless` não aparece e `chrome.exe --headless=new` sem caminho do projeto → `outra`;
   (8) `trunk.exe` registrado em `pids.tsv` → `sessao`, e `rustc.exe` com `c:\olimpic-wt\x\crates\...` (minúsculas)
   → `sessao`; (9) `claude.exe` nunca aparece; (10) `sleep 30 &` + `--track $!` grava o valor de `/proc/$!/winpid`;
   (11) `--kill-session` com `taskkill` falso (`OLIMPIC_TASKKILL`, que grava os argumentos e `MSYS_NO_PATHCONV`) só
   recebe os PIDs `sessao`, com `MSYS_NO_PATHCONV=1`, e o `pids.tsv` fica vazio. O estado sempre vai em
   `OLIMPIC_STATE_DIR="$TMP/state"`.

6. **`scripts/estado.sh`:** `STATE_DIR="$(fluxo_state_dir "$ROOT")"` (via `source lib-fluxo.sh`). Mais nada muda.
   — arquivos: `scripts/estado.sh` — teste: coberto pelos casos 3–10 do passo 7, que dependem de o `estado.sh get`
   ler o `OLIMPIC_STATE_DIR`. Sem isso eles leriam o estado real.

7. **`scripts/resume-after-limit.sh` em bash para Windows (sem `.ps1`).** Por que bash e não o
   `resume-after-limit.ps1` do `fluxo 1.md`: (a) uma só implementação, que reaproveita o `estado.sh` e o harness
   `lib-teste.sh`; (b) o `.ps1` esbarra na ExecutionPolicy de máquina corporativa, coisa que um `-Command` inline e o
   bash não fazem; (c) o `conhost.exe --headless` já foi provado nesta máquina (§8 de `docs/fluxo-implementado.md`)
   para rodar a tarefa sem janela. Mudanças:
   - Remover `DISTRO`, `register_cron`, todo uso de `crontab`/`flock`/`wsl.exe` e o texto "liga o WSL".
   - `SCHTASKS="${OLIMPIC_SCHTASKS:-schtasks.exe}"` e `CLAUDE_BIN="${OLIMPIC_CLAUDE:-claude}"`, sempre chamados
     com `fluxo_win`.
   - `BASH_EXE="${OLIMPIC_BASH_EXE:-$(cygpath -w /)bin\bash.exe}"`, que resolve para `C:\Program Files\Git\bin\bash.exe`.
     `/TR` = `conhost.exe --headless "<BASH_EXE>" "<SELF em forma C:/>" --run` (com limite de 261 caracteres, como hoje).
   - `--register`: `/Create /F /SC HOURLY /TN "$TASK" /TR "$tr"`, seguido de `/Change /TN "$TASK" /ENABLE` (a tarefa
     antiga está desativada). Com `--dry` (`--register --dry`) só imprime `[dry] schtasks <args>` e não chama nada.
     Falha → código 1 com a saída do schtasks.
   - `--unregister` e `--status` com o schtasks (`/Delete /F`, `/Query /TN ... /FO LIST`) e sem cron.
   - Trava sem flock: `trava_pegar` faz `mkdir "$STATE_DIR/resume.lock.d"` (atômico) e grava `pid` e o epoch. Se o
     `mkdir` falha e o PID gravado está vivo (`kill -0`) e a trava tem menos de `TRAVA_MAX_MIN=540` min (mais que o
     `RUN_TIMEOUT` de 8 h), registra "outra execução em curso; saindo" e sai com 0. Caso contrário, apaga a trava
     órfã e tenta de novo uma vez. `trap trava_soltar EXIT`. O nome `resume.lock.d` não colide com o
     `resume.lock` antigo.
   - `PATH`: `fluxo_garantir_path` no lugar do `export PATH=...npm-global...`. `STATE_DIR` vem de `fluxo_state_dir`.
     Chamadas a outros scripts com `bash "$ROOT/scripts/estado.sh"`.
   — arquivos: `scripts/resume-after-limit.sh`, `scripts/test-resume.sh` (novo) — teste: `bash scripts/test-resume.sh`
   → **10/10**. O teste usa sempre `OLIMPIC_STATE_DIR`, `OLIMPIC_SCHTASKS` e `OLIMPIC_CLAUDE` apontando para falsos em
   `$TMP/bin`, que gravam os argumentos e o `MSYS_NO_PATHCONV` num arquivo. **Antes de qualquer caso**, o teste
   aborta se `OLIMPIC_SCHTASKS` não é o falso. Casos: (1) `--register` → falso recebe `/Create /F /SC HOURLY /TN ClaudeResume-<basename ROOT>`
   e `/TR` com `conhost.exe --headless`, `bash.exe` e `resume-after-limit.sh --run`, sem `wsl`, com no máximo 261
   caracteres e `MSYS_NO_PATHCONV=1`, depois `/Change ... /ENABLE`; (2) `--register --dry` imprime o comando e o
   falso **não** é chamado; (3) `--run --dry` com `status: ocioso` → `[dry] removeria o agendamento`; (4) `--run`
   ocioso → falso recebe `/Delete /F /TN ClaudeResume-...`; (5) `bloqueado` → claude falso não é chamado;
   (6) estado tocado agora → "sessão viva", claude não chamado; (7) estado com `touch -d '2 hours ago'` e ping
   respondendo `limite` → log "ainda indisponível" e nenhuma chamada `--resume`; (8) idem com ping `OK` e
   `sessao: abc` → claude falso recebe `--resume abc -p ... --permission-mode auto`; (9) com `resume.lock.d/pid` de um
   `sleep 30 &` vivo → log "outra execução" e claude não chamado; (10) com a trava de um PID morto → a execução segue
   e, ao fim, `resume.lock.d` não existe.

8. **`scripts/critic-verdict.sh`:** logo depois do `set`, `command -v jq >/dev/null || { echo "jq ausente: rode bash scripts/instalar-ferramentas.sh" >&2; exit 1; }`.
   Função `jq() { command jq -b "$@"; }`: sem `-b`, o `jq.exe` do Windows escreve CRLF. `OUT="${OLIMPIC_CRITIC_DIR:-$ROOT/out/critic}"`.
   `validate_json`: separar `local errs` da atribuição e checar o código do jq. Erro do jq = veredito inválido, nunca "OK".
   — arquivos: `scripts/critic-verdict.sh`, `scripts/test-critic-verdict.sh` (novo) — teste:
   `bash scripts/test-critic-verdict.sh` → **4/4**: (1) com `PATH=/usr/bin:/bin` e `CARGO_HOME`/`HOME` num tmp vazio,
   `validate` de `{}` sai com ≠0 e a mensagem "jq ausente" (hoje imprime OK); (2) `save f 1` de um veredito válido
   dentro de bloco ```json, nota 92 e um defeito `blocker`, grava `$OLIMPIC_CRITIC_DIR/f-1.json` sem `\r`
   (`! grep -q $'\r'`) e com `"pass": false`; (3) pesos somando 60 → código 1 e "devem somar 100"; (4) `last f` imprime
   o caminho, e o `summary` mostra "nota 92/90 → NÃO PASSOU".

9. **`scripts/smoke-web.sh` e `scripts/app.sh`.**
   - smoke: o navegador é `$OLIMPIC_CHROME`; senão, o primeiro que existir entre
     `C:/Program Files/Google/Chrome/Application/chrome.exe`, `C:/Program Files (x86)/Google/Chrome/Application/chrome.exe`,
     `$LOCALAPPDATA/Google/Chrome/Application/chrome.exe` e `C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe`.
     Sem nenhum: falha com a mensagem que cita `OLIMPIC_CHROME`. Flags: `--headless=new --no-sandbox --no-first-run
     --no-default-browser-check --disable-extensions --use-angle=swiftshader --enable-unsafe-swiftshader
     --virtual-time-budget=15000 --user-data-dir=<fluxo_caminho_win $TMP/perfil>`. O `--screenshot` também vai em forma
     `C:/`. Servidor: `"$(fluxo_python)" -u -m http.server 0 --bind 127.0.0.1 --directory "$(fluxo_caminho_win "$DIST")"`
     (o `python.exe` real, para o `kill` não deixar o filho do `py.exe` vivo). Detecção de pânico: grep `panicked` no
     stderr **e** no log do navegador (`--enable-logging=stderr --v=0`; se no Windows o console não chegar ao stderr,
     usar também `--log-file=<C:/…/chrome.log>`). O executor escolhe o canal que o caso 3 do teste provar. `limpar`:
     mata o servidor e tenta o `rm -rf "$TMP"` até 10× com 0,5 s de intervalo (o Chrome pode segurar o perfil por um
     instante). Cabeçalho atualizado.
   - app.sh: `source lib-fluxo.sh; fluxo_garantir_path` no lugar de `~/.cargo/env`. `trunk build --release --offline`
     e `trunk serve --release --offline`. Se o trunk falhar, mensagem "falta o wasm-bindgen certo? rode bash
     scripts/instalar-ferramentas.sh --conferir". Sai a linha sobre o encaminhamento de localhost do WSL.
   — arquivos: `scripts/smoke-web.sh`, `scripts/app.sh`, `scripts/test-smoke-web.sh` (novo, só no portão completo) —
   teste: `bash scripts/test-smoke-web.sh` → **5/5**, com dists falsas em `$TMP`: (1) `index.html` com
   `<canvas id="olimpic_canvas">` → `smoke web: OK`; (2) com `<div id="carregando">` → FALHOU com "#carregando";
   (3) com `<script>console.error("panicked at src/main.rs:1")</script>` → FALHOU com "pânico"; (4)
   `OLIMPIC_CHROME=/c/nao/existe.exe` → FALHOU citando `OLIMPIC_CHROME`; (5) depois dos casos 1–3, a consulta **real** de
   processos (`bash scripts/resources.sh --leftovers`, sem `OLIMPIC_PROCESSOS_TSV`) não lista nenhuma linha com
   `--headless` nem com o `--user-data-dir` dos perfis temporários.

10. **`scripts/wt.sh`:** `ROOT="$(fluxo_raiz_principal "$(dirname "${BASH_SOURCE[0]}")/..")"` (via lib) e
    `bash "$ROOT/scripts/resources.sh" --wait` no `gate`. O comentário do cache de build passa a citar a base
    `olimpic-target` em `%LOCALAPPDATA%`. O resto continua igual.
    — arquivos: `scripts/wt.sh`, `scripts/test-wt.sh` (novo) — teste: `bash scripts/test-wt.sh` → **6/6**, num repo
    falso em `$TMP/proj`: copia `scripts/` **sem** `check.local.sh`, mais `.claude/agents` e `.claude/settings.json`
    (sem `Cargo.toml`, o portão só valida o fluxo, que é rápido), com `OLIMPIC_TARGET_BASE="$TMP/base"`. Casos:
    (1) nome `X_y` → código 2; (2) `new f` cria `$TMP/proj-wt/f` no branch `feat/f` (comparado com
    `fluxo_caminho_chave`); (3) `remove f` antes do merge → recusado, o worktree continua; (4) commit no worktree,
    `merge f` → `merge ok`, e `git log --merges` tem `merge: feat/f`; (5) `$TMP/base/f` criado de antemão + `remove f`
    → worktree, branch e `$TMP/base/f` somem; (6) `merge` com o main sujo → recusado.

11. **Comentários de código e configuração.** `Cargo.toml:13`: "glow (em vez de wgpu) compila mais rápido e com menos
    RAM; x11 só vale no Linux (no Windows não tem efeito)". `crates/olimpic-app/src/main.rs:1`:
    `//! Ponto de entrada: janela nativa (Windows) e WASM no navegador.`. `.gitattributes`: as linhas 1–2 passam a
    dizer "Scripts rodam no Git Bash do Windows: força LF para scripts e textos, senão o bash quebra com CRLF"; a regra
    `*.ps1 text eol=crlf` fica.
    — arquivos: `Cargo.toml`, `crates/olimpic-app/src/main.rs`, `.gitattributes` — teste: `cargo fmt --all -- --check`
    e `cargo clippy --all-targets -- -D warnings` no portão (o app compila nativo para `x86_64-pc-windows-msvc`).

12. **Documentação.**
    - `CLAUDE.md`, seção Projeto: pasta `C:\Olimpic` (Git Bash: `/c/Olimpic`), Windows 10 **nativo**, scripts no Git
      Bash (`bash scripts/x.sh`), "**WSL proibido** (trava a máquina): nunca chamar `wsl.exe`". Comandos:
      `instalar-ferramentas.sh` (trunk, wasm-bindgen, jq e shellcheck com SHA-256, mais targets) e `--conferir`;
      pré-requisito VS Build Tools C++ com Windows SDK; `app.sh serve` → `http://localhost:8080` (sem o parêntese do
      WSL); janela nativa opcional com `source scripts/cargo-env.sh && cargo run -p olimpic-app --release`. O item
      "Build fora do NTFS" vira "**Target fora do repo:** `%LOCALAPPDATA%\olimpic-target\<worktree>` (semeado do main
      sem os crates do workspace; apagado por `wt.sh remove`; `OLIMPIC_TARGET_BASE` muda a base)". Paralelismo:
      "90% de CPU ou RAM (do Windows)" e "4 núcleos e 15,8 GB: no máximo 2 agentes pesados; jobs = 3". Limite de uso:
      "tarefa do Agendador do Windows, de hora em hora, que roda o Git Bash sem janela (`conhost.exe --headless`)",
      sem o cron. Na tabela de scripts, `resume-after-limit.sh` ganha `--register --dry`.
    - `.claude/agents/executor.md:10`: exemplo `C:/<projeto>-wt/<feature>` (no Git Bash, `/c/<projeto>-wt/<feature>`).
      O cabeçalho YAML fica intacto.
    - `docs/fluxo-implementado.md`: §1 (ambiente Windows nativo, 4 núcleos, 15,8 GB, Git Bash, sem jq/shellcheck de
      fábrica), §3 (árvore: `lib-fluxo.sh`, `test-*.sh`, `resume.lock.d`), §5.3 (tarefa com
      `conhost.exe --headless "C:\Program Files\Git\bin\bash.exe" C:/Olimpic/scripts/resume-after-limit.sh --run`,
      trava por `mkdir`, sem cron), §5.6 (mede o Windows inteiro; origem por PID registrado, ancestral ou caminho na
      linha de comando; `taskkill`), §7 (linhas 1, 2, 5, 16 e 19), §9 (tirar 9p/WSL; dizer que um `cargo.exe` sem
      caminho na linha e sem ancestral conhecido aparece como `outra`) e §10. No fim, nova seção
      "§11 Migração WSL → Windows nativo (2026-12-14)" com os 12 itens do Diagnóstico deste plano, resumidos.
    — arquivos: `CLAUDE.md`, `.claude/agents/executor.md`, `docs/fluxo-implementado.md` — teste:
    `git grep -n -i -E 'wsl|/mnt/c|ext4|9p|7,8 GB' -- CLAUDE.md .claude docs/fluxo-implementado.md scripts` só pode
    devolver as linhas que dizem que o WSL é proibido e a §11 histórica. O `check_flow` valida os cabeçalhos dos agentes.

13. **Portão completo e commit.** `bash scripts/resources.sh --wait`; `bash scripts/check.sh` completo passando;
    commits no branch `feat/windows-nativo` (pode ser um por grupo de passos), por exemplo
    `feat(windows-nativo): migra scripts do fluxo para o Git Bash do Windows`.

## Paralelismo
Sequencial, num único worktree `../Olimpic-wt/windows-nativo` (decisão do orquestrador). Quase todos os passos
dependem do `lib-fluxo.sh` (passo 1), o `check.local.sh` junta os testes de todos e o aceite depende do build nativo.
Os worktrees `../Olimpic-wt/prontidao-core` e `../Olimpic-wt/trilha-tela` **não podem ser tocados** (nem `git status`
sem `--no-optional-locks`). Nenhum deles mexe em `scripts/`, `CLAUDE.md`, `Cargo.toml`, `.gitattributes` ou `main.rs`.

## Ordem de merge
feat/windows-nativo. É um só e vem antes de qualquer merge da onda 2 do item 13. Depois do merge, os worktrees
pendentes recebem os scripts novos ao mesclar o main.

## Aceite verificável
Tudo no Git Bash, dentro de `C:/Olimpic-wt/windows-nativo` (salvo indicação):
- [ ] `bash scripts/instalar-ferramentas.sh --conferir` → código 0, com `ok` para trunk 0.22.2, wasm-bindgen 0.2.130,
      jq 1.7.1, shellcheck 0.10.0, os targets wasm32 e msvc, MSVC e Windows SDK.
- [ ] `bash scripts/instalar-ferramentas.sh` rodado pela 2ª vez → "já instalado" para as 4 ferramentas e código 0.
- [ ] `bash scripts/test-lib-fluxo.sh` → `test-lib-fluxo: 8/8 ok`
- [ ] `bash scripts/test-cargo-env.sh` → `test-cargo-env: 11/11 ok`
- [ ] `bash scripts/test-check-local.sh` → `test-check-local: 6/6 ok`
- [ ] `bash scripts/test-resources.sh` → `test-resources: 11/11 ok`
- [ ] `bash scripts/test-resume.sh` → `test-resume: 10/10 ok`
- [ ] `bash scripts/test-critic-verdict.sh` → `test-critic-verdict: 4/4 ok`
- [ ] `bash scripts/test-smoke-web.sh` → `test-smoke-web: 5/5 ok`
- [ ] `bash scripts/test-wt.sh` → `test-wt: 6/6 ok`
- [ ] `bash scripts/resources.sh` → `núcleos: 4  jobs recomendados: 3`, com RAM < 100 e a até 5 pontos de
      `powershell.exe -NoProfile -Command '$o=Get-CimInstance Win32_OperatingSystem; [int](100*($o.TotalVisibleMemorySize-$o.FreePhysicalMemory)/$o.TotalVisibleMemorySize)'`.
- [ ] `bash scripts/resources.sh --wait 90 30` → `OK: CPU …% RAM …% (< 90%)`, código 0.
- [ ] `bash scripts/resources.sh --leftovers` → código 0, sem `unknown option`.
- [ ] `bash scripts/resume-after-limit.sh --register --dry` → uma linha `[dry] schtasks /Create /F /SC HOURLY /TN ClaudeResume-windows-nativo /TR conhost.exe --headless "C:\Program Files\Git\bin\bash.exe" …resume-after-limit.sh" --run`;
      `bash scripts/resume-after-limit.sh --register --dry | grep -ci wsl` → `0`.
- [ ] `bash scripts/resume-after-limit.sh --run --dry` → uma das 4 respostas `[dry]`/log, sem chamar o Claude nem o schtasks.
- [ ] `bash scripts/app.sh build && bash scripts/smoke-web.sh` → `smoke web: OK`;
      `bash scripts/smoke-web.sh --capturas "$(mktemp -d)"` → `capturas: 3 em …`.
- [ ] `bash scripts/check.sh` (completo) → `RESULTADO: PASSOU`, sem a linha `(shellcheck ausente`, com as etapas
      clippy WASM, trunk build e smoke web listadas com ✔.
- [ ] `git grep -n -E 'wsl\.exe|crontab|flock|/mnt/c|\.cargo/env|python3 ' -- scripts` → vazio.
- [ ] `ls docs/planos/windows-nativo.md scripts/*.ps1 2>/dev/null` → só o plano (nenhum `.ps1` criado).
- [ ] **Orquestrador, depois do merge, no main:** `bash scripts/check.sh --quick` passa (o primeiro build em
      `%LOCALAPPDATA%\olimpic-target\Olimpic` é do zero). Com `status=ocioso` gravado só para o teste:
      `bash scripts/resume-after-limit.sh --register`, `schtasks /Run /TN ClaudeResume-Olimpic` (no Git Bash:
      `MSYS_NO_PATHCONV=1 schtasks /Run /TN ClaudeResume-Olimpic`). Em até 1 min, o `.claude/state/resume.log` mostra
      "removendo o agendamento", e `schtasks /Query /TN ClaudeResume-Olimpic` falha (a tarefa se removeu) sem abrir
      janela. Depois, restaurar o estado real com `scripts/estado.sh set ...`.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| VS Build Tools sem Windows SDK (medido: `isComplete: 0`) → nada linka, e o rustc pode cair no `/usr/bin/link.exe` do MSYS ("link: extra operand") | alta hoje | Passo 0 para e reporta. `instalar-ferramentas.sh --conferir` detecta MSVC e SDK e diz o que instalar. O portão completo roda o `--conferir` antes do WASM |
| O console do Chrome headless no Windows não chega ao stderr (GUI subsystem) → o pânico passa despercebido | média | Caso 3 do `test-smoke-web.sh` obrigatório; alternativa `--log-file`. Sem o caso 3 passando, não há commit |
| Chrome deixa processos filhos ou trava o perfil depois do `timeout` | média | `--user-data-dir` próprio; `rm -rf` com repetição; caso 5 do teste e `--leftovers` no aceite |
| `jq.exe` escreve CRLF e quebra comparações e vereditos | alta sem `-b` | Wrapper `jq -b` em `critic-verdict.sh`; caso 2 confere a ausência de `\r` |
| Conversão de caminhos do MSYS: `/Create`, `/PID` e variáveis com `/c/...` para `.exe` nativos | alta | `fluxo_win` (`MSYS_NO_PATHCONV=1`) e `fluxo_caminho_win`; falsos dos testes conferem `MSYS_NO_PATHCONV=1` |
| HOME e LOCALAPPDATA com espaço (`Diego Rossi`) quebram algum argumento sem aspas | média | Aspas em tudo (o shellcheck cobra); os testes usam o `LOCALAPPDATA` real no caso 2 do `test-cargo-env` |
| Caminhos longos (> 260) dentro do target em `AppData\Local\olimpic-target\<feature>\wasm32…\build\…` fazem o `link.exe` falhar | baixa | `OLIMPIC_TARGET_BASE` permite base curta (ex.: `C:/ot`); documentado no CLAUDE.md |
| `cp -a` da semente grande no NTFS fica lento | média | A semeadura tira `incremental/` e os crates do workspace; só acontece no 1º uso do worktree |
| `cargo.exe` sem caminho na linha e sem ancestral conhecido classificado como `outra` | média | Conservador: o orquestrador pergunta. Agentes registram servidores com `--track` (vira winpid) |
| `cargo` do rust-analyzer ou do VS Code morto por `--kill-session` | baixa | Ancestral `Code.exe`/`rust-analyzer.exe`/`devenv.exe` → `outra` (caso 6) |
| Hash do shellcheck fixado por confiança no primeiro uso (o release não publica checksum) | baixa | Constante fixada e comentada; os outros 3 vêm de checksums publicados |
| Teste do resume registrar ou apagar a tarefa real | baixa, mas grave | Falsos obrigatórios via `OLIMPIC_SCHTASKS`; o teste aborta antes do 1º caso se o falso não estiver ativo |
| `mv` do `estado.sh` falhar se outro processo estiver lendo o `estado.md` no Windows | baixa | O MSYS 3.4 usa semântica POSIX de rename no NTFS; se aparecer, repetir o `mv` 3× (registrar como desvio) |
| A tarefa agendada não acha o `claude`/`cargo` (PATH mínimo do agendador) | média | `fluxo_garantir_path` põe `~/.local/bin` e `~/.cargo/bin`; teste ponta a ponta do orquestrador no aceite |

## Ressalvas pendentes afetadas
Nenhuma da tabela atual (todas são de código Rust ou de conteúdo). Este trabalho **aposenta** o mecanismo da ressalva
F1 (`portao-recompila`, sincronização de mtime do WSL) e mantém coberto o problema 2 dela (semeadura), agora pela
limpeza dos crates do workspace (caso 11 do `test-cargo-env`). Ao registrar, o orquestrador ajusta a frase "não tem
WSLg" da Visão no `ROADMAP.md`.
