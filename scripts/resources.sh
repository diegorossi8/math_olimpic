#!/usr/bin/env bash
# resources.sh — CPU/RAM do Windows inteiro, espera abaixo do limite e processos esquecidos.
#
# Uso:
#   scripts/resources.sh                       mostra CPU%, RAM%, núcleos e jobs recomendados
#   scripts/resources.sh --wait [LIM] [MAX_S]  espera CPU e RAM < LIM% (padrão 90) por até MAX_S s (padrão 900)
#   scripts/resources.sh --jobs                imprime o nº de jobs de compilação recomendado (75% dos núcleos)
#   scripts/resources.sh --track PID "desc"    registra um processo iniciado pela sessão (PID do shell, como $!, ou do Windows)
#   scripts/resources.sh --leftovers           lista processos esquecidos (da sessão e de outra origem)
#   scripts/resources.sh --kill-session        encerra SÓ os processos da sessão (taskkill /T; depois /F nos que sobrarem)
#
# Observação: mede o Windows inteiro (o /proc do Git Bash reflete o sistema). Os processos vêm de uma consulta ao
# PowerShell (Win32_Process). ORIGEM=sessao: PID registrado com --track (ou descendente dele), ou linha de comando
# (do processo ou de um ancestral) com a raiz do projeto, os worktrees (<raiz>-wt/) ou a base dos targets.
# Cargo/rust-analyzer lançado por Code.exe/devenv.exe é sempre ORIGEM=outra. Sem pista nenhuma: outra.
# Variáveis de teste: OLIMPIC_MEMINFO, OLIMPIC_PROC_STAT, OLIMPIC_PROCESSOS_TSV, OLIMPIC_TASKKILL, OLIMPIC_STATE_DIR.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
OLIMPIC_CARGO_ENV_SO_FUNCOES=1 source "$ROOT/scripts/cargo-env.sh"
MAIN_ROOT="$(fluxo_raiz_principal "$ROOT")"
STATE_DIR="$(fluxo_state_dir "$ROOT")"
PIDS="$STATE_DIR/pids.tsv"
LIMIT_DEFAULT=90

cpu_pct() {
  local a b f="${OLIMPIC_PROC_STAT:-/proc/stat}"
  read -r -a a < <(grep '^cpu ' "$f")
  sleep 1
  read -r -a b < <(grep '^cpu ' "$f")
  # O /proc/stat do MSYS tem só user nice system idle; o do Linux tem mais campos. Soma só os que existem.
  local n=${#a[@]} i tot_a=0 tot_b=0 idle_a idle_b
  for (( i = 1; i < n; i++ )); do tot_a=$(( tot_a + a[i] )); tot_b=$(( tot_b + b[i] )); done
  idle_a=${a[4]}; idle_b=${b[4]}
  (( n > 5 )) && { idle_a=$(( idle_a + a[5] )); idle_b=$(( idle_b + b[5] )); }
  local dt=$(( tot_b - tot_a )) di=$(( idle_b - idle_a ))
  (( dt > 0 )) || { echo 0; return; }
  echo $(( (100 * (dt - di)) / dt ))
}

ram_pct() {
  # MemAvailable (Linux); no MSYS só existe MemFree, que bate com o FreePhysicalMemory do Windows.
  awk '/^MemTotal:/{t=$2} /^MemAvailable:/{a=$2; ok=1} /^MemFree:/{f=$2} END{ if (!ok) a=f; printf "%d\n", (100*(t-a))/t }' "${OLIMPIC_MEMINFO:-/proc/meminfo}"
}

jobs_rec() { local n; n="$(nproc)"; local j=$(( n * 3 / 4 )); (( j >= 1 )) || j=1; echo "$j"; }

PS_PROCESSOS='[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID } | ForEach-Object { @([string]$_.ProcessId, [string]$_.ParentProcessId, [string]$_.Name, ([string]$_.CommandLine -replace "[\t\r\n]+", " ")) -join [string][char]9 }'

processos_tsv() {  # imprime: pid<TAB>ppid<TAB>nome<TAB>linha de comando (sem \r); retorna != 0 se a consulta falha
  if [[ -n "${OLIMPIC_PROCESSOS_TSV:-}" ]]; then tr -d '\r' < "$OLIMPIC_PROCESSOS_TSV"; return; fi
  powershell.exe -NoProfile -NonInteractive -Command "$PS_PROCESSOS" | tr -d '\r'
}

# Processos que costumam ficar órfãos (servidores, navegadores headless, builds). Casa com "nome linha-de-comando",
# ancorado no nome do processo (senão "node_modules" ou um caminho com "cargo" dariam falso positivo).
PATTERN='^((cargo|rustc|trunk|wasm-bindgen)(\.exe)?( |$)|(chrome|msedge|chrome-headless-shell)(\.exe)? .*--headless|python[0-9.]*(\.exe)? .*-m (http\.server|pytest)|node(\.exe)? .*(serve|dev|watch|vite))'
EXCLUIDOS_RE='^(claude|powershell|pwsh|bash|sh|conhost)(\.exe)?$'
IDE_RE='^(code|rust-analyzer|devenv)(\.exe)?$'

declare -A P_PPID=() P_NOME=() P_LINHA=() REGISTRADO=()
CHAVES=()

carregar_tabela() {  # carrega o TSV nas tabelas e as pistas de origem
  local tsv pid ppid nome linha reg desc
  tsv="$(processos_tsv)" || { echo "não consegui listar os processos (consulta ao PowerShell falhou)" >&2; return 1; }
  P_PPID=(); P_NOME=(); P_LINHA=(); REGISTRADO=()
  while IFS=$'\t' read -r pid ppid nome linha; do
    [[ "$pid" =~ ^[0-9]+$ ]] || continue
    P_PPID[$pid]="$ppid"; P_NOME[$pid]="${nome,,}"; P_LINHA[$pid]="$linha"
  done <<<"$tsv"
  if [[ -f "$PIDS" ]]; then
    while IFS=$'\t' read -r reg desc; do [[ -n "$reg" ]] && REGISTRADO[$reg]="$desc"; done < "$PIDS"
  fi
  CHAVES=("$(fluxo_caminho_chave "$MAIN_ROOT")" "$(fluxo_caminho_chave "$MAIN_ROOT")-wt/" "$(fluxo_caminho_chave "$(olimpic_target_base)")")
}

linha_chave() {  # minúsculas, "/" no lugar de "\" e /c/x (MSYS) -> c:/x, para casar com fluxo_caminho_chave
  local l="${1,,}"; l="${l//\\//}"
  sed -E 's#(^|[[:space:]"=])/([a-z])/#\1\2:/#g' <<<"$l"
}

origin_of() {  # origin_of <pid do Windows>: "sessao" ou "outra" (precisa de carregar_tabela)
  local pid="$1" nivel c chave achou=0 l
  for (( nivel = 0; nivel < 10 && ${#pid} > 0; nivel++ )); do
    [[ -n "${REGISTRADO[$pid]+x}" ]] && { echo sessao; return; }
    pid="${P_PPID[$pid]:-}"
  done
  pid="$1"
  for (( nivel = 0; nivel < 10 && ${#pid} > 0; nivel++ )); do
    [[ "${P_NOME[$pid]:-}" =~ $IDE_RE ]] && { echo outra; return; }
    pid="${P_PPID[$pid]:-}"
  done
  pid="$1"
  for (( nivel = 0; nivel < 10 && ${#pid} > 0 && achou == 0; nivel++ )); do
    l="$(linha_chave "${P_LINHA[$pid]:-}")"
    for chave in "${CHAVES[@]}"; do [[ "$l" == *"$chave"* ]] && achou=1; done
    pid="${P_PPID[$pid]:-}"
  done
  c=outra; (( achou )) && c=sessao
  echo "$c"
}

leftovers() {  # imprime: pid<TAB>origem<TAB>comando
  local self pid nome linha
  carregar_tabela || return 1
  self="$(cat /proc/$$/winpid 2>/dev/null || echo 0)"
  for pid in "${!P_NOME[@]}"; do
    nome="${P_NOME[$pid]}"; linha="${P_LINHA[$pid]}"
    [[ "$pid" == "$self" ]] && continue
    # EXCLUIDOS_RE (claude, shells) só vale para o casamento com PATTERN; um PID registrado com --track é sempre listado.
    if [[ ! "$nome" =~ $EXCLUIDOS_RE && "$nome $linha" =~ $PATTERN ]]; then
      printf '%s\t%s\t%s\n' "$pid" "$(origin_of "$pid")" "${nome} ${linha:0:160}"
    elif [[ -n "${REGISTRADO[$pid]+x}" ]]; then
      printf '%s\tsessao\t%s (registrado)\n' "$pid" "${REGISTRADO[$pid]}"
    fi
  done | sort -n
}

kill_session() {
  local n=0 pid origin saida falhas=()
  saida="$(leftovers)" || return 1
  while IFS=$'\t' read -r pid origin _; do
    [[ "$origin" == sessao ]] || continue
    fluxo_win "${OLIMPIC_TASKKILL:-taskkill.exe}" /PID "$pid" /T >/dev/null 2>&1 && { echo "encerrado: $pid"; n=$((n+1)); } || true
  done <<<"$saida"
  sleep 2
  saida="$(leftovers)" || return 1
  while IFS=$'\t' read -r pid origin _; do
    [[ "$origin" == sessao ]] || continue
    if fluxo_win "${OLIMPIC_TASKKILL:-taskkill.exe}" /F /PID "$pid" /T >/dev/null 2>&1; then echo "forçado: $pid"; else falhas+=("$pid"); fi
  done <<<"$saida"
  if (( ${#falhas[@]} )); then   # sobrou processo da sessão que o taskkill não encerrou: não esvazia o registro
    echo "não consegui encerrar: ${falhas[*]} (o registro em pids.tsv foi mantido)" >&2
    return 1
  fi
  : > "$PIDS" 2>/dev/null || true
  echo "$n processo(s) da sessão encerrado(s). Os de outra origem não foram tocados."
}

case "${1:-}" in
  "" )
    printf 'CPU: %s%%  RAM: %s%%  núcleos: %s  jobs recomendados: %s  limite: %s%%\n' \
      "$(cpu_pct)" "$(ram_pct)" "$(nproc)" "$(jobs_rec)" "$LIMIT_DEFAULT" ;;
  --jobs) jobs_rec ;;
  --wait)
    lim="${2:-$LIMIT_DEFAULT}"; max="${3:-900}"; start=$SECONDS
    while :; do
      c="$(cpu_pct)"; r="$(ram_pct)"
      if (( c < lim && r < lim )); then echo "OK: CPU ${c}% RAM ${r}% (< ${lim}%)"; exit 0; fi
      if (( SECONDS - start >= max )); then echo "TIMEOUT: CPU ${c}% RAM ${r}% continua >= ${lim}% após ${max}s" >&2; exit 1; fi
      echo "aguardando: CPU ${c}% RAM ${r}% (limite ${lim}%)" >&2
      sleep 14
    done ;;
  --track)
    pid="${2:?informe o PID}"; desc="${3:-sem descrição}"
    # PID do shell ($!) -> PID do Windows; um número que não existe no /proc já é do Windows.
    if [[ -r "/proc/$pid/winpid" ]]; then pid="$(cat "/proc/$pid/winpid")"; fi
    mkdir -p "$STATE_DIR"; printf '%s\t%s\n' "$pid" "$desc" >> "$PIDS"; echo "registrado: $pid ($desc)" ;;
  --leftovers)
    out="$(leftovers)" || exit 1
    if [[ -z "$out" ]]; then echo "Nenhum processo esquecido."; exit 0; fi
    printf 'PID\tORIGEM\tCOMANDO\n%s\n' "$out"
    if grep -q $'\toutra\t' <<<"$out"; then
      echo "Atenção: processos com ORIGEM=outra não foram iniciados por esta sessão — pergunte antes de encerrar." >&2
    fi ;;
  --kill-session) kill_session ;;
  *) sed -n '2,12p' "$0"; exit 2 ;;
esac
