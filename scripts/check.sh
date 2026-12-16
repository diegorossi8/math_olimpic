#!/usr/bin/env bash
# check.sh — o PORTÃO: format + lint (warnings = erro) + testes + build.
#
# Uso:
#   scripts/check.sh            portão completo
#   scripts/check.sh --quick    sem as etapas lentas (build final)
#   scripts/check.sh --list     só mostra o que seria executado
#
# Rode a partir da raiz do repositório OU de um worktree (o portão usa a pasta onde está o script).
# A stack é detectada sozinha (Node, Python, Rust, Go). Etapas próprias do projeto vão em
# scripts/check.local.sh, que define a função  check_local QUICK  (QUICK = 1 no modo rápido).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 1
QUICK=0; LIST=0
for a in "$@"; do case "$a" in --quick) QUICK=1 ;; --list) LIST=1 ;; *) echo "opção desconhecida: $a" >&2; exit 2 ;; esac; done

# Rust (rustup) e ferramentas no PATH, mesmo fora de um shell de login (agendador, agentes).
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"; fluxo_garantir_path
# Target do cargo fora do repositório (um por worktree) e jobs limitados.
# shellcheck source=/dev/null
[[ -f "$ROOT/scripts/cargo-env.sh" ]] && source "$ROOT/scripts/cargo-env.sh"

JOBS="$(bash "$ROOT/scripts/resources.sh" --jobs 2>/dev/null || echo 1)"
FAILED=(); PASSED=(); SKIPPED=()

step() {  # step "nome" comando...
  local name="$1"; shift
  if (( LIST )); then echo "  - $name: $*"; return 0; fi
  printf '\n\033[1m▶ %s\033[0m  (%s)\n' "$name" "$*"
  local t0=$SECONDS
  if "$@"; then PASSED+=("$name ($((SECONDS - t0))s)"); else FAILED+=("$name"); fi
}
skip() { SKIPPED+=("$1"); (( LIST )) && echo "  - $1: (pulado)"; return 0; }
has() { command -v "$1" >/dev/null 2>&1; }
npm_has_script() { jq -e --arg s "$1" '.scripts[$s] // empty' package.json >/dev/null 2>&1; }

STACKS=()

# ---------- Fluxo (sempre): os próprios scripts e agentes ----------
check_flow() {
  local ok=0 f
  for f in scripts/*.sh; do bash -n "$f" || ok=1; done
  if has shellcheck; then shellcheck -S warning scripts/*.sh || ok=1; else echo "(shellcheck ausente: só bash -n — rode bash scripts/instalar-ferramentas.sh)"; fi
  for f in .claude/agents/*.md; do
    [[ -f "$f" ]] || continue
    for k in name description model; do
      awk -v k="$k" 'NR==1&&$0!="---"{exit 1} NR>1&&$0=="---"{exit 1} index($0,k":")==1{found=1; exit 0} END{exit !found}' "$f" \
        || { echo "agente sem '$k' no cabeçalho: $f"; ok=1; }
    done
  done
  if [[ -f .claude/settings.json ]]; then fluxo_json_valido .claude/settings.json || ok=1; fi
  return $ok
}
step "fluxo (scripts, agentes, settings)" check_flow

# ---------- Node / TypeScript ----------
if [[ -f package.json ]]; then
  STACKS+=(node)
  PM=npm; [[ -f pnpm-lock.yaml ]] && PM=pnpm; [[ -f yarn.lock ]] && PM=yarn
  [[ -d node_modules ]] || step "dependências ($PM)" "$PM" install
  for s in format:check lint typecheck test; do
    if npm_has_script "$s"; then step "$s" "$PM" run "$s"; else skip "node $s (sem script)"; fi
  done
  if (( ! QUICK )); then
    if npm_has_script build; then step "build" "$PM" run build; else skip "node build (sem script)"; fi
  fi
fi

# ---------- Python ----------
if [[ -f pyproject.toml || -f requirements.txt || -f setup.py ]]; then
  STACKS+=(python)
  PY="$(fluxo_python || true)"; [[ -x .venv/Scripts/python.exe ]] && PY=.venv/Scripts/python.exe
  if [[ -z "$PY" ]]; then
    skip "python (python.exe real não encontrado)"
  else
    if "$PY" -m ruff --version >/dev/null 2>&1; then
      step "format (ruff)" "$PY" -m ruff format --check .
      step "lint (ruff)" "$PY" -m ruff check .
    else skip "python ruff (não instalado)"; fi
    if "$PY" -m mypy --version >/dev/null 2>&1 && grep -qs mypy pyproject.toml; then step "typecheck (mypy)" "$PY" -m mypy .; fi
    if "$PY" -m pytest --version >/dev/null 2>&1; then step "testes (pytest)" "$PY" -m pytest -q -W error
    else skip "python pytest (não instalado)"; fi
    (( QUICK )) || { [[ -f pyproject.toml ]] && "$PY" -m build --version >/dev/null 2>&1 && step "build (python -m build)" "$PY" -m build; }
  fi
fi

# ---------- Rust ----------
if [[ -f Cargo.toml ]]; then
  STACKS+=(rust)
  step "format (cargo fmt)" cargo fmt --all -- --check
  step "lint (clippy)" cargo clippy --all-targets -j "$JOBS" -- -D warnings
  step "testes (cargo test)" cargo test -j "$JOBS"
  (( QUICK )) || step "build (release)" cargo build --release -j "$JOBS"
fi

# ---------- Go ----------
if [[ -f go.mod ]]; then
  STACKS+=(go)
  step "format (gofmt)" bash -c 'test -z "$(gofmt -l .)" || { gofmt -l .; exit 1; }'
  step "lint (go vet)" go vet ./...
  step "testes (go test)" go test -p "$JOBS" ./...
  (( QUICK )) || step "build (go build)" go build -p "$JOBS" ./...
fi

# ---------- Etapas próprias do projeto ----------
if [[ -f scripts/check.local.sh ]]; then
  # shellcheck source=/dev/null
  source scripts/check.local.sh
  if declare -F check_local >/dev/null; then step "etapas locais (check.local.sh)" check_local "$QUICK"; fi
fi

(( LIST )) && exit 0

echo
echo "════ Portão $( ((QUICK)) && echo rápido || echo completo ) — stacks: ${STACKS[*]:-nenhuma} ════"
for p in "${PASSED[@]}";  do echo "  ✔ $p"; done
for s in "${SKIPPED[@]}"; do echo "  – $s"; done
for f in "${FAILED[@]}";  do echo "  ✘ $f"; done
if (( ${#STACKS[@]} == 0 )) && [[ ! -f scripts/check.local.sh ]]; then
  echo "  ⚠ Nenhuma stack de código detectada: o portão só validou o fluxo. Crie o projeto ou scripts/check.local.sh."
fi
if (( ${#FAILED[@]} )); then echo "RESULTADO: FALHOU"; exit 1; fi
echo "RESULTADO: PASSOU"
