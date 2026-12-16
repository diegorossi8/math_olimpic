#!/usr/bin/env bash
# test-lib-fluxo.sh — testa scripts/lib-fluxo.sh.
#
# Uso: bash scripts/test-lib-fluxo.sh   (imprime "test-lib-fluxo: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT

t_caminho_win() {
  [[ "$(fluxo_caminho_win /c/x)" == "C:/x" && "$(fluxo_caminho_win 'C:\x')" == "C:/x" && "$(fluxo_caminho_win C:/x)" == "C:/x" ]]
}
t_state_dir() {
  [[ "$(unset OLIMPIC_STATE_DIR; fluxo_state_dir /r)" == "/r/.claude/state" ]] &&
  [[ "$(OLIMPIC_STATE_DIR=/t/s fluxo_state_dir /r)" == "/t/s" ]]
}
t_garantir_path() {
  mkdir -p "$TMP/ch/bin"
  CARGO_HOME="$TMP/ch" fluxo_garantir_path
  CARGO_HOME="$TMP/ch" fluxo_garantir_path
  local n
  n="$(tr ':' '\n' <<<"$PATH" | grep -cxF "$TMP/ch/bin")"
  [[ "$n" == 1 && "${PATH%%:*}" == "$TMP/ch/bin" ]]
}
t_json_valido() {
  echo '{}' >"$TMP/ok.json"; echo '{' >"$TMP/ruim.json"
  fluxo_json_valido "$TMP/ok.json" && ! fluxo_json_valido "$TMP/ruim.json" 2>/dev/null
}
t_json_sem_jq() {
  # PATH mínimo: sem jq (e sem py no PATH: o fluxo_python acha o py.exe pelo SYSTEMROOT)
  PATH=/usr/bin:/bin
  ! command -v jq >/dev/null || return 1
  _FLUXO_PYTHON=""
  fluxo_json_valido "$TMP/ok.json" && ! fluxo_json_valido "$TMP/ruim.json" 2>/dev/null
}
t_raiz_principal() {
  mkdir -p "$TMP/proj" && git -C "$TMP/proj" init -q -b main &&
  git -C "$TMP/proj" "${GIT_ID[@]}" commit -q --allow-empty -m i &&
  git -C "$TMP/proj" worktree add -q "$TMP/proj-wt" -b feat/x || return 1
  [[ "$(fluxo_caminho_chave "$(fluxo_raiz_principal "$TMP/proj-wt")")" == "$(fluxo_caminho_chave "$TMP/proj")" ]]
}
t_win_sem_conversao() { [[ "$(fluxo_win env | grep '^MSYS_NO_PATHCONV=')" == "MSYS_NO_PATHCONV=1" ]]; }
t_python() {
  local py; py="$(fluxo_python)" || return 1
  [[ -f "$py" && "$py" != *WindowsApps* ]]
}

caso "caminho_win aceita /c/x, C:\\x e C:/x" t_caminho_win
caso "state_dir padrão e com OLIMPIC_STATE_DIR" t_state_dir
caso "garantir_path põe CARGO_HOME/bin uma vez só" t_garantir_path
caso "json_valido aceita {} e recusa {" t_json_valido
caso "json_valido sem jq usa o python" t_json_sem_jq
caso "raiz_principal de um worktree aponta para o repo principal" t_raiz_principal
caso "fluxo_win exporta MSYS_NO_PATHCONV=1" t_win_sem_conversao
caso "fluxo_python devolve um python.exe real" t_python

resumo test-lib-fluxo
