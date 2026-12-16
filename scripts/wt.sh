#!/usr/bin/env bash
# wt.sh — worktrees das features: criar, rodar o portão, fazer merge e remover.
#
# Uso:
#   scripts/wt.sh new <feature>       cria ../<projeto>-wt/<feature> no branch feat/<feature> a partir do main
#   scripts/wt.sh path <feature>      imprime o caminho do worktree
#   scripts/wt.sh gate <feature>      portão COMPLETO dentro do worktree (etapa 4)
#   scripts/wt.sh merge <feature>     merge --no-ff no main + portão rápido no main (etapa 5)
#   scripts/wt.sh remove <feature>    remove o worktree e o branch (só se já mergeado)
#   scripts/wt.sh list                worktrees e branches feat/* existentes
#
# A remoção do worktree é sempre "git worktree remove" (não segue links simbólicos para fora). O único apagamento
# extra é o cache de build <base>/<feature> (padrão %LOCALAPPDATA%\olimpic-target), via olimpic_target_remover (scripts/cargo-env.sh).
set -euo pipefail

# shellcheck source=scripts/lib-fluxo.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-fluxo.sh"
ROOT="$(fluxo_raiz_principal "$(dirname "${BASH_SOURCE[0]}")/..")"
WT_ROOT="$(dirname "$ROOT")/$(basename "$ROOT")-wt"
MAIN=main

wt_path() { echo "$WT_ROOT/${1:?feature}"; }
valid() { [[ "$1" =~ ^[a-z0-9][a-z0-9-]*$ ]] || { echo "nome de feature inválido: '$1' (use kebab-case: a-z, 0-9, -)" >&2; exit 2; }; }

cmd="${1:-}"; f="${2:-}"
case "$cmd" in
  new)
    valid "$f"; p="$(wt_path "$f")"
    [[ -e "$p" ]] && { echo "já existe: $p" >&2; exit 1; }
    mkdir -p "$WT_ROOT"
    git -C "$ROOT" worktree add "$p" -b "feat/$f" "$MAIN"
    echo "$p" ;;
  path) valid "$f"; wt_path "$f" ;;
  gate)
    valid "$f"; p="$(wt_path "$f")"
    bash "$ROOT/scripts/resources.sh" --wait
    bash "$p/scripts/check.sh" ;;
  merge)
    valid "$f"
    cd "$ROOT"
    [[ "$(git branch --show-current)" == "$MAIN" ]] || { echo "a pasta principal não está no $MAIN" >&2; exit 1; }
    [[ -z "$(git status --porcelain --untracked-files=no)" ]] || { echo "o $MAIN tem alterações não commitadas; resolva antes do merge" >&2; exit 1; }
    git merge --no-ff "feat/$f" -m "merge: feat/$f"
    if ! bash "$ROOT/scripts/check.sh" --quick; then
      echo "O portão rápido FALHOU no $MAIN depois do merge." >&2
      echo "Para desfazer só este merge: git -C '$ROOT' reset --merge ORIG_HEAD" >&2
      exit 1
    fi
    echo "merge ok: $(git rev-parse --short HEAD)" ;;
  remove)
    valid "$f"; p="$(wt_path "$f")"
    if git -C "$ROOT" merge-base --is-ancestor "feat/$f" "$MAIN" 2>/dev/null; then :; else
      echo "feat/$f ainda não está no $MAIN; não removo" >&2; exit 1
    fi
    [[ -d "$p" ]] && git -C "$ROOT" worktree remove "$p"
    # cache de build do worktree (fora do repo): a função única do cargo-env.sh só apaga dentro da base dos targets
    (
      export OLIMPIC_CARGO_ENV_SO_FUNCOES=1
      # shellcheck source=/dev/null
      source "$ROOT/scripts/cargo-env.sh"
      olimpic_target_remover "$(olimpic_target_dir "$p")"
    ) || echo "aviso: cache de build de $f não removido" >&2
    git -C "$ROOT" worktree prune
    git -C "$ROOT" branch -d "feat/$f"
    rmdir "$WT_ROOT" 2>/dev/null || true
    echo "removidos: $p e feat/$f" ;;
  list) git -C "$ROOT" worktree list; git -C "$ROOT" branch --list 'feat/*' ;;
  *) sed -n '2,13p' "$0"; exit 2 ;;
esac
