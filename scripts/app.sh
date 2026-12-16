#!/usr/bin/env bash
# app.sh — build e servidor de desenvolvimento do app web (trunk).
#
# Uso:
#   bash scripts/app.sh build [-- args extras do trunk]   gera crates/olimpic-app/dist/
#   bash scripts/app.sh serve [-- args extras do trunk]   serve em http://localhost:8080
#
# Os dois rodam com --offline: o trunk usa o wasm-bindgen do PATH (versão do Cargo.lock, instalada por
# scripts/instalar-ferramentas.sh) em vez de baixar um da rede. Confira com: bash scripts/instalar-ferramentas.sh --conferir
# Agente que deixar o serve em segundo plano registra o PID:  scripts/resources.sh --track <PID> "trunk serve"
# e encerra ao terminar (scripts/resources.sh --leftovers).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/cargo-env.sh
source "$ROOT/scripts/cargo-env.sh"   # também põe ~/.cargo/bin no PATH

modo="${1:-}"
[[ $# -gt 0 ]] && shift
[[ "${1:-}" == "--" ]] && shift

command -v trunk >/dev/null 2>&1 || { echo "trunk ausente: rode bash scripts/instalar-ferramentas.sh" >&2; exit 1; }

cd "$ROOT/crates/olimpic-app"
case "$modo" in
  build|serve) trunk "$modo" --release --offline "$@" || { echo "trunk falhou: falta o wasm-bindgen certo? rode bash scripts/instalar-ferramentas.sh --conferir" >&2; exit 1; } ;;
  *) sed -n '2,9p' "${BASH_SOURCE[0]}"; exit 2 ;;
esac
