#!/usr/bin/env bash
# test-wt.sh — testa scripts/wt.sh num repositório falso (sem Cargo.toml: o portão só valida o fluxo).
#
# Uso: bash scripts/test-wt.sh   (imprime "test-wt: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
fluxo_garantir_path
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
export OLIMPIC_TARGET_BASE="$TMP/base"
unset CARGO_TARGET_DIR CARGO_BUILD_JOBS OLIMPIC_STATE_DIR
PROJ="$TMP/proj"
WT="$PROJ/scripts/wt.sh"

mkdir -p "$PROJ/scripts" "$PROJ/.claude"
git -C "$PROJ" init -q -b main && git -C "$PROJ" config core.autocrlf false
for f in "$ROOT"/scripts/*.sh; do
  [[ "$(basename "$f")" == check.local.sh ]] && continue
  cp "$f" "$PROJ/scripts/"
done
cp -r "$ROOT/.claude/agents" "$PROJ/.claude/agents"
cp "$ROOT/.claude/settings.json" "$PROJ/.claude/settings.json"
printf 'out/\n.claude/state/\n' >"$PROJ/.gitignore"
git -C "$PROJ" add -A && git -C "$PROJ" "${GIT_ID[@]}" commit -q -m inicial
# Dentro de um worktree o git precisa de identidade; vale para todos os comandos deste teste.
export GIT_AUTHOR_NAME=teste GIT_AUTHOR_EMAIL=teste@exemplo GIT_COMMITTER_NAME=teste GIT_COMMITTER_EMAIL=teste@exemplo

t_nome_invalido() { bash "$WT" new X_y >/dev/null 2>&1; [[ $? == 2 ]]; }
t_new() {
  bash "$WT" new f >/dev/null 2>&1 || return 1
  [[ -d "$TMP/proj-wt/f" ]] &&
  [[ "$(git -C "$TMP/proj-wt/f" branch --show-current)" == feat/f ]] &&
  [[ "$(fluxo_caminho_chave "$(bash "$WT" path f)")" == "$(fluxo_caminho_chave "$TMP/proj-wt/f")" ]]
}
t_remove_antes_do_merge() {
  echo novo >"$TMP/proj-wt/f/novo.txt"
  git -C "$TMP/proj-wt/f" add -A && git -C "$TMP/proj-wt/f" commit -q -m "feat: novo"
  bash "$WT" remove f >/dev/null 2>&1 && return 1
  [[ -d "$TMP/proj-wt/f" ]]
}
t_merge() {
  local out; out="$(bash "$WT" merge f 2>&1)" || { echo "$out" >&2; return 1; }
  [[ "$out" == *"merge ok"* ]] && git -C "$PROJ" log --merges --format=%s | grep -qx 'merge: feat/f' && [[ -f "$PROJ/novo.txt" ]]
}
t_remove_limpa_tudo() {
  mkdir -p "$TMP/base/f/debug"
  bash "$WT" remove f >/dev/null 2>&1 || return 1
  [[ ! -e "$TMP/proj-wt/f" && ! -e "$TMP/base/f" ]] && ! git -C "$PROJ" branch --list 'feat/f' | grep -q .
}
t_merge_main_sujo() {
  bash "$WT" new g >/dev/null 2>&1 || return 1
  git -C "$TMP/proj-wt/g" commit -q --allow-empty -m "feat: g"
  echo sujo >>"$PROJ/novo.txt"
  bash "$WT" merge g >/dev/null 2>&1 && return 1
  ! git -C "$PROJ" log --merges --format=%s | grep -qx 'merge: feat/g'
}

caso "nome fora do kebab-case: código 2" t_nome_invalido
caso "new cria o worktree no branch feat/f" t_new
caso "remove antes do merge é recusado" t_remove_antes_do_merge
caso "merge faz --no-ff com 'merge: feat/f' e portão rápido" t_merge
caso "remove apaga worktree, branch e cache de build" t_remove_limpa_tudo
caso "merge com o main sujo é recusado" t_merge_main_sujo

resumo test-wt
