#!/usr/bin/env bash
# resume-after-limit.sh — retoma a sessão do orquestrador depois que o limite de uso volta.
#
# Uso:
#   scripts/resume-after-limit.sh --register     registra a tarefa de hora em hora no Agendador do Windows
#   scripts/resume-after-limit.sh --register --dry   só mostra o comando do schtasks, sem registrar
#   scripts/resume-after-limit.sh --unregister   remove o agendamento
#   scripts/resume-after-limit.sh --status       mostra agendamento, estado e o fim do log
#   scripts/resume-after-limit.sh --run          o que o agendamento executa (pode rodar à mão para testar)
#   scripts/resume-after-limit.sh --run --dry    simula: diz o que faria, sem chamar o Claude
#
# A tarefa roda `conhost.exe --headless <Git Bash> resume-after-limit.sh --run`: sem janela, com o Git Bash do
# Windows. Uma só execução por vez (trava por mkdir de resume.lock.d). Variáveis de teste: OLIMPIC_SCHTASKS,
# OLIMPIC_CLAUDE, OLIMPIC_BASH_EXE, OLIMPIC_STATE_DIR.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
SELF="$(fluxo_caminho_win "$ROOT/scripts/resume-after-limit.sh")"
STATE_DIR="$(fluxo_state_dir "$ROOT")"
STATE="$STATE_DIR/estado.md"
LOG="$STATE_DIR/resume.log"
LOCK="$STATE_DIR/resume.lock.d"
NAME="$(basename "$ROOT" | tr -c 'A-Za-z0-9\n' '-')"
TASK="ClaudeResume-$NAME"
SCHTASKS="${OLIMPIC_SCHTASKS:-schtasks.exe}"
CLAUDE_BIN="${OLIMPIC_CLAUDE:-claude}"
BASH_EXE="${OLIMPIC_BASH_EXE:-$(cygpath -w /)bin\\bash.exe}"
HEARTBEAT_MIN=60
PING_TIMEOUT=180
RUN_TIMEOUT="${RUN_TIMEOUT:-8h}"
TRAVA_MAX_MIN=540   # maior que o RUN_TIMEOUT (8 h): uma trava mais velha é de uma execução que morreu

fluxo_garantir_path

mkdir -p "$STATE_DIR"
log() { printf '%s %s\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$*" >> "$LOG"; }
get() { bash "$ROOT/scripts/estado.sh" get "$1" 2>/dev/null; }
schtasks() { fluxo_win "$SCHTASKS" "$@"; }

PROMPT="Retomada automática após o limite de uso. Leia CLAUDE.md e .claude/state/estado.md e continue o fluxo \
exatamente do passo indicado em 'proximo' (item, etapa e rodada do crítico registrados). Antes de lançar agentes ou \
builds rode scripts/resources.sh --wait. Atualize o estado a cada mudança de etapa com scripts/estado.sh set. \
Ao concluir todo o ROADMAP (ou se depender de decisão do usuário), registre status=ocioso (ou bloqueado, com o motivo em 'proximo')."

register() {
  local dry="${1:-}" tr saida
  # conhost --headless: roda sem abrir janela a cada hora.
  tr="conhost.exe --headless \"$BASH_EXE\" \"$SELF\" --run"
  (( ${#tr} <= 261 )) || { echo "comando grande demais para o schtasks (/TR)" >&2; return 1; }
  if [[ -n "$dry" ]]; then
    echo "[dry] schtasks /Create /F /SC HOURLY /TN $TASK /TR $tr"
    echo "[dry] schtasks /Change /TN $TASK /ENABLE"
    return 0
  fi
  saida="$(schtasks /Create /F /SC HOURLY /TN "$TASK" /TR "$tr" 2>&1)" || { echo "schtasks /Create falhou: $saida" >&2; return 1; }
  saida="$(schtasks /Change /TN "$TASK" /ENABLE 2>&1)" || { echo "schtasks /Change falhou: $saida" >&2; return 1; }
}

unregister() {
  local saida
  if saida="$(schtasks /Delete /F /TN "$TASK" 2>&1)"; then
    echo "tarefa do Windows removida: $TASK"; log "agendamento removido"; return 0
  fi
  # /Delete falhou: se a tarefa já não existe é sucesso (idempotente); se existe, a falha é real.
  if ! schtasks /Query /TN "$TASK" >/dev/null 2>&1; then
    echo "tarefa do Windows já não existia: $TASK"; log "agendamento já não existia"; return 0
  fi
  echo "schtasks /Delete falhou: $saida" >&2
  log "falha ao remover o agendamento: $(head -c 200 <<<"$saida" | tr '\n' ' ')"
  return 1
}

mtime_age_min() { echo $(( ( $(date +%s) - $(stat -c %Y "$1") ) / 60 )); }

trava_soltar() { rm -rf -- "$LOCK"; }

trava_viva() {  # 0 se a pasta de trava <d> é de uma execução viva e recente
  local d="$1" pid inicio
  pid="$(cat "$d/pid" 2>/dev/null || true)"; inicio="$(cat "$d/inicio" 2>/dev/null || echo 0)"
  kill -0 "$pid" 2>/dev/null && (( ( $(date +%s) - inicio ) / 60 < TRAVA_MAX_MIN ))
}

trava_pegar() {  # 0 = pegou; 1 = outra execução viva em curso
  # A trava é montada pronta numa pasta própria e publicada por rename atômico (mv -T falha se $LOCK já existe), então
  # nunca existe trava sem pid (uma pasta vazia, se sobrar, é substituída: rename sobre pasta vazia é permitido).
  # A órfã sai por mv atômico para um nome só nosso: só um concorrente a leva.
  local novo="$LOCK.novo.$$" velha="$LOCK.velha.$$"
  for _ in 1 2 3; do
    rm -rf -- "$novo"; mkdir "$novo"
    printf '%s\n' "$$" >"$novo/pid"; date +%s >"$novo/inicio"
    if mv -T "$novo" "$LOCK" 2>/dev/null; then trap trava_soltar EXIT; return 0; fi
    rm -rf -- "$novo"
    trava_viva "$LOCK" && return 1
    if mv "$LOCK" "$velha" 2>/dev/null; then
      if trava_viva "$velha"; then   # era uma trava nova de outro concorrente: devolve e desiste
        mv -T "$velha" "$LOCK" 2>/dev/null || rm -rf -- "$velha"
        return 1
      fi
      rm -rf -- "$velha"
    fi
  done
  return 1
}

run() {
  local dry="${1:-}"
  trava_pegar || { log "outra execução em curso; saindo"; return 0; }   # nunca duas retomadas ao mesmo tempo

  if [[ ! -f "$STATE" || "$(get status)" == "ocioso" ]]; then
    log "status ocioso (ou sem estado): removendo o agendamento"
    [[ -n "$dry" ]] && { echo "[dry] removeria o agendamento"; return 0; }
    unregister >/dev/null || return 1; return 0
  fi
  if [[ "$(get status)" == "bloqueado" ]]; then
    log "status bloqueado (aguarda o usuário): nada a fazer"; [[ -n "$dry" ]] && echo "[dry] bloqueado: nada a fazer"; return 0
  fi

  local age; age="$(mtime_age_min "$STATE")"
  if (( age < HEARTBEAT_MIN )); then
    log "estado atualizado há ${age} min: sessão viva"; [[ -n "$dry" ]] && echo "[dry] sessão viva (${age} min)"; return 0
  fi

  if [[ -n "$dry" ]]; then echo "[dry] estado parado há ${age} min: testaria o Claude e retomaria"; return 0; fi

  local ping
  ping="$(cd "$ROOT" && fluxo_win timeout "$PING_TIMEOUT" "$CLAUDE_BIN" -p "Responda apenas: OK" --model haiku --no-session-persistence 2>&1 || true)"
  if ! grep -qx '[[:space:]]*OK[.!]\?[[:space:]]*' <<<"$ping"; then
    log "Claude ainda indisponível: $(head -c 200 <<<"$ping" | tr '\n' ' ')"; return 0
  fi

  local sess; sess="$(get sessao)"
  local -a target=(--continue)
  [[ -n "$sess" && "$sess" != "-" ]] && target=(--resume "$sess")
  log "limite liberado; retomando (${target[*]}), estado parado há ${age} min"
  bash "$ROOT/scripts/estado.sh" set "agentes=retomada automática em curso" >/dev/null
  ( cd "$ROOT" && fluxo_win timeout "$RUN_TIMEOUT" "$CLAUDE_BIN" "${target[@]}" -p "$PROMPT" --permission-mode auto >> "$LOG" 2>&1 )
  log "retomada terminou (código $?)"
}

case "${1:-}" in
  --register)
    if register "${2:-}"; then
      [[ "${2:-}" == "--dry" ]] || { echo "registrado no Agendador do Windows: $TASK (de hora em hora)"; log "registrado: $TASK"; }
    else
      exit 1
    fi ;;
  --unregister) unregister ;;
  --status)
    echo "== agendamento"
    schtasks /Query /TN "$TASK" /FO LIST 2>/dev/null || echo "(sem tarefa no Windows)"
    echo "== estado"; bash "$ROOT/scripts/estado.sh" show
    echo "== log (últimas 10 linhas)"; tail -n 10 "$LOG" 2>/dev/null || echo "(sem log)" ;;
  --run) run "${2:-}" ;;
  *) sed -n '2,12p' "$0"; exit 2 ;;
esac
