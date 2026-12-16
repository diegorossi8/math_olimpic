#!/usr/bin/env bash
# test-resume.sh — testa scripts/resume-after-limit.sh com schtasks e claude FALSOS (nunca mexe na tarefa real).
#
# Uso: bash scripts/test-resume.sh   (imprime "test-resume: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
mkdir -p "$TMP/bin"
export OLIMPIC_STATE_DIR="$TMP/state"
export OLIMPIC_SCHTASKS="$TMP/bin/schtasks-falso" OLIMPIC_CLAUDE="$TMP/bin/claude-falso"
RESUME="$ROOT/scripts/resume-after-limit.sh"
LOG="$OLIMPIC_STATE_DIR/resume.log"
NOME="ClaudeResume-$(basename "$ROOT" | tr -c 'A-Za-z0-9\n' '-')"

# O schtasks falso devolve $SCHTASKS_RC_<VERBO> (ex.: SCHTASKS_RC_DELETE; padrão 0) e escreve $SCHTASKS_OUT.
falso_gravador "$OLIMPIC_SCHTASKS" "$TMP/schtasks.log" '[[ -n "${SCHTASKS_OUT:-}" ]] && echo "$SCHTASKS_OUT"; v="${1#/}"; r="SCHTASKS_RC_${v^^}"; exit "${!r:-0}"'
falso_gravador "$OLIMPIC_CLAUDE" "$TMP/claude.log" 'sleep "${CLAUDE_SLEEP:-0}"; case " $* " in *" --no-session-persistence "*) echo "$PING_RESP" ;; esac'

# Trava de segurança: nunca seguir adiante com o schtasks real.
[[ "$OLIMPIC_SCHTASKS" == "$TMP/bin/schtasks-falso" && -x "$OLIMPIC_SCHTASKS" ]] || { echo "ABORTADO: schtasks falso ausente" >&2; exit 2; }

zerar() { rm -rf -- "$OLIMPIC_STATE_DIR"; mkdir -p "$OLIMPIC_STATE_DIR"; : >"$TMP/schtasks.log"; : >"$TMP/claude.log"; }
estado() { bash "$ROOT/scripts/estado.sh" "$@" >/dev/null; }   # grava no estado de teste (OLIMPIC_STATE_DIR)
velho() { touch -d '2 hours ago' "$OLIMPIC_STATE_DIR/estado.md"; }

t_register() {
  zerar
  bash "$RESUME" --register >/dev/null || return 1
  local criar tr
  criar="$(sed -n 1p "$TMP/schtasks.log")"
  tr="${criar#*/TR }"
  [[ "$criar" == "1|/Create /F /SC HOURLY /TN $NOME /TR conhost.exe --headless "* ]] &&
  [[ "$tr" == *'bash.exe" '* && "$tr" == *'resume-after-limit.sh" --run' && "$criar" != *[wW][sS][lL]* ]] &&
  (( ${#tr} <= 261 )) &&
  [[ "$(sed -n 2p "$TMP/schtasks.log")" == "1|/Change /TN $NOME /ENABLE" ]]
}
t_register_dry() {
  zerar
  local out; out="$(bash "$RESUME" --register --dry)"
  [[ "$out" == *"[dry] schtasks /Create /F /SC HOURLY /TN $NOME /TR conhost.exe --headless"* && ! -s "$TMP/schtasks.log" ]]
}
t_run_dry_ocioso() {
  zerar; estado idle
  [[ "$(bash "$RESUME" --run --dry)" == *"[dry] removeria o agendamento"* && ! -s "$TMP/schtasks.log" && ! -s "$TMP/claude.log" ]]
}
t_run_ocioso() {
  zerar; estado idle
  bash "$RESUME" --run >/dev/null
  [[ "$(cat "$TMP/schtasks.log")" == "1|/Delete /F /TN $NOME" && ! -s "$TMP/claude.log" ]]
}
t_bloqueado() {
  zerar; estado set status=bloqueado item=x; velho
  bash "$RESUME" --run >/dev/null
  [[ ! -s "$TMP/claude.log" && ! -s "$TMP/schtasks.log" ]] && grep -q 'bloqueado' "$LOG"
}
t_sessao_viva() {
  zerar; estado set status=em-andamento item=x
  bash "$RESUME" --run >/dev/null
  [[ ! -s "$TMP/claude.log" ]] && grep -q 'sessão viva' "$LOG"
}
t_ping_limite() {
  zerar; estado set status=em-andamento item=x sessao=abc; velho
  PING_RESP="limite de uso atingido" bash "$RESUME" --run >/dev/null
  grep -q 'ainda indisponível' "$LOG" && ! grep -q -- '--resume' "$TMP/claude.log"
}
t_ping_ok_retoma() {
  zerar; estado set status=em-andamento item=x sessao=abc; velho
  PING_RESP="OK" bash "$RESUME" --run >/dev/null
  grep -q '^1|--resume abc -p .* --permission-mode auto$' "$TMP/claude.log"
}
t_trava_viva() {
  zerar; estado set status=em-andamento item=x sessao=abc; velho
  sleep 30 & local p=$!
  mkdir "$OLIMPIC_STATE_DIR/resume.lock.d"; echo "$p" >"$OLIMPIC_STATE_DIR/resume.lock.d/pid"; date +%s >"$OLIMPIC_STATE_DIR/resume.lock.d/inicio"
  PING_RESP="OK" bash "$RESUME" --run >/dev/null
  local rc=0
  grep -q 'outra execução' "$LOG" && [[ ! -s "$TMP/claude.log" && -d "$OLIMPIC_STATE_DIR/resume.lock.d" ]] || rc=1
  kill "$p" 2>/dev/null
  return $rc
}
t_trava_orfa() {
  zerar; estado idle
  mkdir "$OLIMPIC_STATE_DIR/resume.lock.d"; echo 999999 >"$OLIMPIC_STATE_DIR/resume.lock.d/pid"; date +%s >"$OLIMPIC_STATE_DIR/resume.lock.d/inicio"
  bash "$RESUME" --run >/dev/null
  [[ "$(cat "$TMP/schtasks.log")" == "1|/Delete /F /TN $NOME" && ! -e "$OLIMPIC_STATE_DIR/resume.lock.d" ]]
}

t_unregister_falha() {  # /Delete falha e a tarefa existe (/Query ok): erro visível, código 1, nada de "removido"
  zerar
  local out rc=0
  out="$(SCHTASKS_RC_DELETE=1 SCHTASKS_OUT="acesso negado" bash "$RESUME" --unregister 2>&1)" || rc=$?
  [[ "$rc" == 1 && "$out" == *"schtasks /Delete falhou: acesso negado"* && "$out" != *"removida"* ]] &&
  grep -q 'falha ao remover o agendamento' "$LOG" && ! grep -q 'agendamento removido' "$LOG" &&
  grep -q "^1|/Query /TN $NOME" "$TMP/schtasks.log"
}
t_unregister_inexistente() {  # /Delete falha porque a tarefa não existe (/Query também falha): sucesso
  zerar
  local rc=0
  SCHTASKS_RC_DELETE=1 SCHTASKS_RC_QUERY=1 bash "$RESUME" --unregister >/dev/null 2>&1 || rc=$?
  [[ "$rc" == 0 ]] && grep -q 'já não existia' "$LOG"
}
t_trava_concorrente() {  # 4 execuções ao mesmo tempo sobre uma trava órfã: só uma chama o Claude, as outras saem
  zerar; estado set status=em-andamento item=x; velho
  mkdir "$OLIMPIC_STATE_DIR/resume.lock.d"; echo 999999 >"$OLIMPIC_STATE_DIR/resume.lock.d/pid"; echo 0 >"$OLIMPIC_STATE_DIR/resume.lock.d/inicio"
  local pids=()
  for _ in 1 2 3 4; do CLAUDE_SLEEP=6 PING_RESP="limite" bash "$RESUME" --run >/dev/null 2>&1 & pids+=($!); done
  wait "${pids[@]}"
  [[ "$(wc -l <"$TMP/claude.log")" == 1 && "$(grep -c 'outra execução' "$LOG")" == 3 && ! -e "$OLIMPIC_STATE_DIR/resume.lock.d" ]]
}

caso "--register chama /Create e /Change com conhost --headless, bash.exe, sem wsl" t_register
caso "--register --dry imprime o comando e não chama o schtasks" t_register_dry
caso "--run --dry ocioso diz que removeria o agendamento" t_run_dry_ocioso
caso "--run ocioso remove a tarefa (/Delete /F)" t_run_ocioso
caso "bloqueado não chama o Claude" t_bloqueado
caso "estado recente = sessão viva, sem chamar o Claude" t_sessao_viva
caso "ping com limite: 'ainda indisponível' e nenhum --resume" t_ping_limite
caso "ping OK: retoma com --resume abc ... --permission-mode auto" t_ping_ok_retoma
caso "trava de PID vivo: 'outra execução' e nada roda" t_trava_viva
caso "trava de PID morto: segue e solta a trava no fim" t_trava_orfa

caso "--unregister com /Delete falhando e tarefa existente: erro, código 1, sem 'removido'" t_unregister_falha
caso "--unregister com tarefa inexistente: sucesso (idempotente)" t_unregister_inexistente
caso "4 execuções simultâneas sobre trava órfã: só uma chama o Claude, a trava é solta no fim" t_trava_concorrente

resumo test-resume
