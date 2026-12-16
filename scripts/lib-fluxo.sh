#!/usr/bin/env bash
# lib-fluxo.sh — funções comuns dos scripts do fluxo no Git Bash do Windows (carregar com `source`; sem efeitos ao carregar).
#
# Regra: variável de ambiente ou argumento que contenha caminho e vá para um .exe nativo (CARGO_TARGET_DIR,
# --user-data-dir, --directory, GIT_CEILING_DIRECTORIES) passa por fluxo_caminho_win. Chamada de .exe que recebe
# "/opção" (schtasks, taskkill) passa por fluxo_win.
#
# Funções:
#   fluxo_caminho_win <p>          caminho no formato C:/x (aceita /c/x, C:\x e C:/x)
#   fluxo_caminho_chave <p>        C:/x em minúsculas e sem barra final: para comparar caminhos e linhas de comando
#   fluxo_raiz_principal <dir>     raiz do checkout PRINCIPAL (main) do repositório que contém <dir>, em C:/
#   fluxo_state_dir <raiz>         pasta do estado: $OLIMPIC_STATE_DIR ou <raiz>/.claude/state
#   fluxo_garantir_path            põe ~/.cargo/bin (ou $CARGO_HOME/bin) e ~/.local/bin no início do PATH (idempotente)
#   fluxo_win <cmd> [args...]      roda um .exe nativo sem a conversão de caminhos do MSYS (MSYS_NO_PATHCONV=1)
#   fluxo_python                   caminho (C:/...) de um python.exe real (nunca o stub da Microsoft Store); vazio e 1 se não há
#   fluxo_json_valido <arq>        0 se o arquivo é JSON válido (jq ou, sem jq, python)

fluxo_caminho_win() {
  # cygpath -m deixa nomes curtos (DIEGOR~1, do TEMP) como vieram; expande o trecho que existe (cygpath -ml) para que o
  # mesmo caminho tenha sempre a mesma grafia (git, mktemp e a variável TEMP discordam).
  local p resto="" pai
  p="$(cygpath -m -- "${1:?caminho}")" || return 1
  if [[ "$p" == *~[0-9]* ]]; then
    pai="$p"
    while [[ ! -e "$pai" && "$pai" == */* ]]; do resto="/${pai##*/}$resto"; pai="${pai%/*}"; done
    [[ -e "$pai" ]] && p="$(cygpath -ml -- "$pai")$resto"
  fi
  printf '%s\n' "$p"
}

fluxo_caminho_chave() {
  local p
  p="$(fluxo_caminho_win "${1:?caminho}")" || return 1
  p="${p,,}"
  while [[ "$p" == */ && "$p" != */:/ && ${#p} -gt 3 ]]; do p="${p%/}"; done
  printf '%s\n' "$p"
}

fluxo_raiz_principal() {
  local comum
  comum="$(git -C "${1:?dir}" rev-parse --path-format=absolute --git-common-dir)" || return 1
  fluxo_caminho_win "$(dirname -- "$comum")"
}

fluxo_state_dir() { printf '%s\n' "${OLIMPIC_STATE_DIR:-${1:?raiz}/.claude/state}"; }

fluxo_garantir_path() {
  local d
  for d in "$HOME/.local/bin" "${CARGO_HOME:-$HOME/.cargo}/bin"; do
    [[ -d "$d" ]] || continue
    case ":$PATH:" in *":$d:"*) ;; *) PATH="$d:$PATH" ;; esac
  done
  export PATH
}

fluxo_win() { MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' "$@"; }

_FLUXO_PYTHON=""
fluxo_python() {
  if [[ -z "$_FLUXO_PYTHON" ]]; then
    local py out
    py="$(command -v py 2>/dev/null || true)"
    [[ -n "$py" ]] || { py="$(cygpath -u "${SYSTEMROOT:-C:/Windows}")/py.exe"; [[ -x "$py" ]] || py=""; }
    [[ -n "$py" ]] || return 1
    out="$("$py" -3 -c 'import sys;print(sys.executable)' 2>/dev/null | tr -d '\r')" || return 1
    [[ -n "$out" && "$out" != *WindowsApps* ]] || return 1
    _FLUXO_PYTHON="$(fluxo_caminho_win "$out")"
  fi
  printf '%s\n' "$_FLUXO_PYTHON"
}

fluxo_json_valido() {
  local arq="${1:?arquivo}" py
  if command -v jq >/dev/null 2>&1; then jq empty "$arq"; return; fi
  if py="$(fluxo_python)" && [[ -n "$py" ]]; then "$py" -m json.tool "$arq" >/dev/null; return; fi
  echo "nem jq nem python: não consigo validar $arq" >&2
  return 1
}
