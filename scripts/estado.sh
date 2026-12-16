#!/usr/bin/env bash
# estado.sh — lê e grava o "batimento" do orquestrador em .claude/state/estado.md
#
# Uso:
#   scripts/estado.sh init                        cria o arquivo (status: ocioso) se não existir
#   scripts/estado.sh show                        mostra o arquivo
#   scripts/estado.sh get <chave>                 imprime o valor de uma chave
#   scripts/estado.sh set chave=valor [...]       altera chaves e carimba "atualizado"
#   scripts/estado.sh idle                        status: ocioso, limpa o resto
#   scripts/estado.sh hook                        usado pelo hook SessionStart (imprime só se em andamento)
#
# Chaves: status (em-andamento | ocioso | bloqueado), item, etapa (0-7), rodada (1-3),
#         worktrees, agentes, sessao, proximo, atualizado (automática).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
STATE_DIR="$(fluxo_state_dir "$ROOT")"
STATE="$STATE_DIR/estado.md"
KEYS=(status item etapa rodada worktrees agentes sessao proximo atualizado)

now() { date '+%Y-%m-%dT%H:%M:%S%z'; }

write_default() {
  mkdir -p "$STATE_DIR"
  {
    echo "# Estado do orquestrador"
    echo
    echo "<!-- Gerado por scripts/estado.sh. Uma chave por linha: 'chave: valor'. -->"
    echo
    echo "status: ocioso"
    for k in item etapa rodada worktrees agentes sessao proximo; do echo "$k: -"; done
    echo "atualizado: $(now)"
  } > "$STATE"
}

get() {
  [[ -f "$STATE" ]] || { echo "-"; return; }
  awk -v k="$1" 'index($0, k": ")==1 { print substr($0, length(k)+3); found=1; exit } END { if (!found) print "-" }' "$STATE"
}

set_kv() {
  [[ -f "$STATE" ]] || write_default
  local tmp; tmp="$(mktemp "$STATE_DIR/.estado.XXXXXX")"
  cp "$STATE" "$tmp"
  local pair k v
  local -a extra=("atualizado=$(now)")
  # Grava sozinho o id da sessão do Claude Code (variável que o Claude Code exporta para o shell),
  # para a retomada usar --resume <id> em vez de --continue (que pega a conversa mais recente, qualquer que seja).
  if [[ -n "${CLAUDE_CODE_SESSION_ID:-}" && " $* " != *" sessao="* ]]; then extra+=("sessao=$CLAUDE_CODE_SESSION_ID"); fi
  for pair in "$@" "${extra[@]}"; do
    [[ "$pair" == *=* ]] || { echo "argumento inválido (use chave=valor): $pair" >&2; rm -f "$tmp"; exit 2; }
    k="${pair%%=*}"; v="${pair#*=}"
    [[ " ${KEYS[*]} " == *" $k "* ]] || { echo "chave desconhecida: $k (válidas: ${KEYS[*]})" >&2; rm -f "$tmp"; exit 2; }
    v="${v//$'\n'/ }"
    if grep -q "^$k: " "$tmp"; then
      K="$k" V="$v" awk 'BEGIN{k=ENVIRON["K"]; v=ENVIRON["V"]} index($0, k": ")==1 { print k": "v; next } { print }' "$tmp" > "$tmp.n"
      mv "$tmp.n" "$tmp"
    else
      echo "$k: $v" >> "$tmp"
    fi
  done
  mv "$tmp" "$STATE"   # troca atômica: a tarefa de retomada nunca lê um arquivo pela metade
}

cmd="${1:-show}"; shift || true
case "$cmd" in
  init)  [[ -f "$STATE" ]] || write_default; cat "$STATE" ;;
  show)  [[ -f "$STATE" ]] && cat "$STATE" || echo "(sem estado: $STATE)" ;;
  get)   get "${1:?informe a chave}" ;;
  set)   [[ $# -gt 0 ]] || { echo "nada para gravar" >&2; exit 2; }; set_kv "$@"; cat "$STATE" ;;
  idle)  write_default; cat "$STATE" ;;
  hook)
    if [[ -f "$STATE" && "$(get status)" != "ocioso" ]]; then
      echo "[fluxo] Há trabalho do orquestrador em andamento. Estado atual (.claude/state/estado.md):"
      cat "$STATE"
      echo "[fluxo] Se esta sessão for continuar esse trabalho, siga o fluxo do CLAUDE.md a partir de 'proximo'."
    fi
    ;;
  *) sed -n '2,13p' "$0"; exit 2 ;;
esac
