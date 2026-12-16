#!/usr/bin/env bash
# test-resources.sh — testa scripts/resources.sh (RAM, CPU, jobs, origem dos processos, --track e --kill-session).
#
# Uso: bash scripts/test-resources.sh   (imprime "test-resources: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
export OLIMPIC_STATE_DIR="$TMP/state"; mkdir -p "$OLIMPIC_STATE_DIR"
RES="$ROOT/scripts/resources.sh"
TAB=$'\t'
# A raiz principal na forma do Windows (C:\Olimpic), como aparece nas linhas de comando reais.
RAIZ_W="$(cygpath -w "$(fluxo_raiz_principal "$ROOT")")"

ram() {  # ram "<conteúdo do meminfo>" -> imprime o RAM%
  printf '%b' "$1" >"$TMP/meminfo"
  OLIMPIC_MEMINFO="$TMP/meminfo" bash "$RES" | sed -E 's/.*RAM: ([0-9]+)%.*/\1/'
}
t_ram_available() { [[ "$(ram 'MemTotal: 16000000 kB\nMemFree: 1000000 kB\nMemAvailable: 4000000 kB\n')" == 75 ]]; }
t_ram_so_memfree() { [[ "$(ram 'MemTotal: 16000000 kB\nMemFree: 8000000 kB\n')" == 50 ]]; }
t_cpu_real() {
  local c; c="$(bash "$RES" | sed -E 's/^CPU: ([0-9]+)%.*/\1/')"
  [[ "$c" =~ ^[0-9]+$ ]] && (( c >= 0 && c <= 100 ))
}
t_jobs() {
  local n j; n="$(nproc)"; j=$(( n * 3 / 4 )); (( j >= 1 )) || j=1
  [[ "$(bash "$RES" --jobs)" == "$j" ]]
}

tabela() {  # tabela <linhas...>: grava o TSV falso (pid ppid nome linha, separados por TAB)
  printf '%s\n' "$@" >"$TMP/procs.tsv"
}
lista() { OLIMPIC_PROCESSOS_TSV="$TMP/procs.tsv" bash "$RES" --leftovers 2>&1; }
linha_de() { grep -E "^$1${TAB}" <<<"$2"; }

t_sessao_por_ancestral() {
  tabela "100${TAB}1${TAB}bash.exe${TAB}\"C:\\Program Files\\Git\\bin\\bash.exe\" ${RAIZ_W}\\scripts\\check.sh" \
         "101${TAB}100${TAB}cargo.exe${TAB}cargo test"
  [[ "$(linha_de 101 "$(lista)")" == *"${TAB}sessao${TAB}"* ]]
}
t_ide_outra() {
  tabela "200${TAB}1${TAB}Code.exe${TAB}Code.exe" \
         "201${TAB}200${TAB}cargo.exe${TAB}cargo check --manifest-path ${RAIZ_W}\\Cargo.toml"
  [[ "$(linha_de 201 "$(lista)")" == *"${TAB}outra${TAB}"* ]]
}
t_chrome() {
  tabela "300${TAB}1${TAB}chrome.exe${TAB}chrome.exe --profile-directory=Default" \
         "301${TAB}1${TAB}chrome.exe${TAB}chrome.exe --headless=new --dump-dom http://x/"
  local out; out="$(lista)"
  [[ -z "$(linha_de 300 "$out")" && "$(linha_de 301 "$out")" == *"${TAB}outra${TAB}"* ]]
}
t_registrado_e_minusculas() {
  printf '%s\t%s\n' 400 "trunk serve" >"$OLIMPIC_STATE_DIR/pids.tsv"
  tabela "400${TAB}1${TAB}trunk.exe${TAB}trunk serve" \
         "401${TAB}1${TAB}rustc.exe${TAB}rustc ${RAIZ_W,,}-wt\\x\\crates\\a.rs"
  local out; out="$(lista)"; rm -f "$OLIMPIC_STATE_DIR/pids.tsv"
  [[ "$(linha_de 400 "$out")" == *"${TAB}sessao${TAB}"* && "$(linha_de 401 "$out")" == *"${TAB}sessao${TAB}"* ]]
}
t_claude_fora() {
  tabela "500${TAB}1${TAB}claude.exe${TAB}claude.exe --resume x cargo trunk" \
         "501${TAB}1${TAB}powershell.exe${TAB}powershell.exe -Command cargo"
  [[ -z "$(linha_de 500 "$(lista)")" && -z "$(linha_de 501 "$(lista)")" ]]
}
t_track_winpid() {
  sleep 30 & local p=$!
  local esperado; esperado="$(cat "/proc/$p/winpid")"
  bash "$RES" --track "$p" "sono de teste" >/dev/null
  local gravado; gravado="$(cut -f1 "$OLIMPIC_STATE_DIR/pids.tsv")"
  kill "$p" 2>/dev/null; rm -f "$OLIMPIC_STATE_DIR/pids.tsv"
  [[ -n "$esperado" && "$gravado" == "$esperado" ]]
}
t_kill_session() {
  mkdir -p "$TMP/bin"
  falso_gravador "$TMP/bin/taskkill-falso" "$TMP/taskkill.log"
  : >"$TMP/taskkill.log"
  printf '%s\t%s\n' 600 "trunk serve" >"$OLIMPIC_STATE_DIR/pids.tsv"
  tabela "600${TAB}1${TAB}trunk.exe${TAB}trunk serve" \
         "601${TAB}1${TAB}cargo.exe${TAB}cargo build --manifest-path C:\\outro\\Cargo.toml"
  OLIMPIC_TASKKILL="$TMP/bin/taskkill-falso" OLIMPIC_PROCESSOS_TSV="$TMP/procs.tsv" bash "$RES" --kill-session >/dev/null 2>&1
  [[ -s "$TMP/taskkill.log" ]] && ! grep -q 601 "$TMP/taskkill.log" && grep -q '^1|/PID 600 /T' "$TMP/taskkill.log" \
    && [[ ! -s "$OLIMPIC_STATE_DIR/pids.tsv" ]]
}

t_sessao_caminho_msys() {  # bash.exe /c/<raiz>-wt/... (caminho do MSYS): o cargo filho é sessao; /c/outro é outra
  local raiz_u; raiz_u="$(cygpath -u "$(fluxo_raiz_principal "$ROOT")")"
  tabela "700${TAB}1${TAB}bash.exe${TAB}\"C:\\Program Files\\Git\\bin\\bash.exe\" ${raiz_u}-wt/x/scripts/check.sh" \
         "701${TAB}700${TAB}cargo.exe${TAB}cargo test" \
         "702${TAB}1${TAB}bash.exe${TAB}\"C:\\Program Files\\Git\\bin\\bash.exe\" /c/outro/scripts/check.sh" \
         "703${TAB}702${TAB}cargo.exe${TAB}cargo test"
  local out; out="$(lista)"
  [[ "$(linha_de 701 "$out")" == *"${TAB}sessao${TAB}"* && "$(linha_de 703 "$out")" == *"${TAB}outra${TAB}"* ]]
}
t_registrado_bash() {  # bash.exe só aparece (e só é encerrado) se foi registrado com --track
  printf '%s\t%s\n' 800 "shell de teste" >"$OLIMPIC_STATE_DIR/pids.tsv"
  tabela "800${TAB}1${TAB}bash.exe${TAB}bash.exe -c sleep" "801${TAB}1${TAB}bash.exe${TAB}bash.exe -c sleep"
  local out; out="$(lista)"
  : >"$TMP/taskkill.log"; mkdir -p "$TMP/bin"; falso_gravador "$TMP/bin/taskkill-falso" "$TMP/taskkill.log"
  OLIMPIC_TASKKILL="$TMP/bin/taskkill-falso" OLIMPIC_PROCESSOS_TSV="$TMP/procs.tsv" bash "$RES" --kill-session >/dev/null 2>&1
  rm -f "$OLIMPIC_STATE_DIR/pids.tsv"
  [[ "$(linha_de 800 "$out")" == *"${TAB}sessao${TAB}"* && -z "$(linha_de 801 "$out")" ]] &&
  grep -q '^1|/PID 800 /T' "$TMP/taskkill.log" && ! grep -q 801 "$TMP/taskkill.log"
}
t_leftovers_consulta_falha() {  # a consulta de processos falha: erro, código 1 e nada de "Nenhum processo esquecido"
  local out rc=0
  out="$(OLIMPIC_PROCESSOS_TSV=/c/nao/existe bash "$RES" --leftovers 2>&1)" || rc=$?
  [[ "$rc" == 1 && "$out" == *"não consegui listar os processos"* && "$out" != *"Nenhum processo esquecido"* ]]
}
t_kill_consulta_falha() {  # consulta falha: kill-session sai 1, não chama o taskkill e mantém o pids.tsv
  : >"$TMP/taskkill.log"; mkdir -p "$TMP/bin"; falso_gravador "$TMP/bin/taskkill-falso" "$TMP/taskkill.log"
  printf '%s\t%s\n' 900 "trunk serve" >"$OLIMPIC_STATE_DIR/pids.tsv"
  local out rc=0
  out="$(OLIMPIC_TASKKILL="$TMP/bin/taskkill-falso" OLIMPIC_PROCESSOS_TSV=/c/nao/existe bash "$RES" --kill-session 2>&1)" || rc=$?
  local manteve=0; [[ -s "$OLIMPIC_STATE_DIR/pids.tsv" ]] && manteve=1
  rm -f "$OLIMPIC_STATE_DIR/pids.tsv"
  [[ "$rc" == 1 && "$out" == *"não consegui listar os processos"* && "$out" != *"encerrado(s)"* && ! -s "$TMP/taskkill.log" && "$manteve" == 1 ]]
}
t_kill_sem_taskkill() {  # o taskkill não existe: o processo da sessão sobra, então erro (código 1) e pids.tsv mantido
  printf '%s\t%s\n' 950 "trunk serve" >"$OLIMPIC_STATE_DIR/pids.tsv"
  tabela "950${TAB}1${TAB}trunk.exe${TAB}trunk serve"
  local out rc=0
  out="$(OLIMPIC_TASKKILL=/nao/existe/taskkill OLIMPIC_PROCESSOS_TSV="$TMP/procs.tsv" bash "$RES" --kill-session 2>&1)" || rc=$?
  local manteve=0; [[ -s "$OLIMPIC_STATE_DIR/pids.tsv" ]] && manteve=1
  rm -f "$OLIMPIC_STATE_DIR/pids.tsv"
  [[ "$rc" == 1 && "$out" == *"não consegui encerrar: 950"* && "$out" != *"encerrado(s)"* && "$manteve" == 1 ]]
}

caso "RAM usa MemAvailable" t_ram_available
caso "RAM só com MemFree (8 de 16 GB livres = 50)" t_ram_so_memfree
caso "CPU real é um inteiro de 0 a 100" t_cpu_real
caso "--jobs = max(1, nproc*3/4)" t_jobs
caso "cargo.exe filho de bash.exe do projeto é sessao" t_sessao_por_ancestral
caso "cargo.exe filho do Code.exe é outra" t_ide_outra
caso "chrome sem --headless não aparece; headless sem caminho é outra" t_chrome
caso "PID registrado e caminho em minúsculas são sessao" t_registrado_e_minusculas
caso "claude.exe e powershell.exe nunca aparecem" t_claude_fora
caso "--track grava o winpid do PID do shell" t_track_winpid
caso "--kill-session só mata sessao, com MSYS_NO_PATHCONV=1, e esvazia o pids.tsv" t_kill_session

caso "bash.exe com caminho MSYS /c/<raiz>-wt/ é sessao; /c/outro é outra" t_sessao_caminho_msys
caso "bash.exe registrado com --track é listado e encerrado; o não registrado não" t_registrado_bash
caso "--leftovers com a consulta falhando: erro, código 1, sem 'Nenhum processo esquecido'" t_leftovers_consulta_falha
caso "--kill-session com a consulta falhando: código 1, sem taskkill, pids.tsv mantido" t_kill_consulta_falha
caso "--kill-session sem taskkill: código 1 e pids.tsv mantido" t_kill_sem_taskkill

resumo test-resources
