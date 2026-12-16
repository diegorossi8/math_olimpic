#!/usr/bin/env bash
# check.local.sh — etapas próprias do projeto, carregado por scripts/check.sh (função check_local QUICK).
#
#   sempre:        arquitetura (core sem UI), nenhuma chamada ao WSL nos scripts e todos os scripts/test-*.sh
#                  (exceto test-smoke-web.sh)
#   só completo:   test-smoke-web, ferramentas (--conferir), clippy WASM + trunk build + smoke headless
# Roda todas as subetapas (não para na primeira falha) e retorna != 0 se qualquer uma falhar.

# Arquitetura: olimpic-core não pode depender de UI/web. Compara só o NOME dos pacotes da árvore (nunca o
# caminho, que pode conter "egui" num worktree) e falha, em vez de passar em silêncio, se o cargo tree falhar.
olimpic_arquitetura_core() {
  local arvore achados
  if ! arvore="$(cargo tree -p olimpic-core -e normal,build --prefix none --format '{p}')"; then
    echo "cargo tree falhou: não dá para conferir a arquitetura" >&2; return 1
  fi
  if ! grep -q '^olimpic-core ' <<<"$arvore"; then
    echo "saída inesperada do cargo tree" >&2; return 1
  fi
  achados="$(awk '{print $1}' <<<"$arvore" | sort -u | grep -Ex '(egui|eframe|winit|web-sys|wasm-bindgen|glow)([-_].*)?')" || true
  if [[ -n "$achados" ]]; then
    echo "olimpic-core não pode depender de UI/web; achei:" >&2
    echo "$achados" >&2
    return 1
  fi
}

# O fluxo roda só no Git Bash do Windows: nenhum scripts/*.sh pode chamar o WSL (trava a máquina). Lista arquivo:linha.
# O padrão é montado em pedaços para este arquivo não casar com ele mesmo.
olimpic_sem_wsl() {  # olimpic_sem_wsl <raiz>
  local raiz="${1:?raiz}" p achados
  p='ws''l'
  achados="$(grep -nE "${p}\.exe|(^|[;&|(]|[$][(])[[:space:]]*${p}[[:space:]]" "$raiz"/scripts/*.sh /dev/null)" || true
  if [[ -n "$achados" ]]; then
    echo "scripts não podem chamar o WSL (proibido nesta máquina); achei:" >&2
    echo "$achados" >&2
    return 1
  fi
}

check_local() {
  local quick="${1:-1}" rc=0 root t
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

  _local_etapa() {  # _local_etapa "nome" comando...
    local nome="$1"; shift
    echo "── $nome"
    "$@" || { echo "✘ $nome" >&2; rc=1; }
  }

  _local_etapa "arquitetura (olimpic-core sem UI)" olimpic_arquitetura_core
  _local_etapa "scripts sem chamada ao WSL" olimpic_sem_wsl "$root"
  for t in "$root"/scripts/test-*.sh; do
    [[ "$(basename "$t")" == test-smoke-web.sh ]] && continue
    _local_etapa "$(basename "$t" .sh)" bash "$t"
  done
  if [[ "$quick" != "1" ]]; then
    _local_etapa "ferramentas" bash "$root/scripts/instalar-ferramentas.sh" --conferir
    _local_etapa "clippy WASM" cargo clippy -p olimpic-app --target wasm32-unknown-unknown \
      -j "${CARGO_BUILD_JOBS:-1}" -- -D warnings
    _local_etapa "trunk build" bash "$root/scripts/app.sh" build
    _local_etapa "smoke web" bash "$root/scripts/smoke-web.sh"
    _local_etapa "test-smoke-web" bash "$root/scripts/test-smoke-web.sh"
  fi
  unset -f _local_etapa
  return $rc
}
