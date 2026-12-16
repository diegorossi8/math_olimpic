#!/usr/bin/env bash
# test-critic-verdict.sh — testa scripts/critic-verdict.sh (jq ausente, gravação sem CRLF, pesos, last/summary).
#
# Uso: bash scripts/test-critic-verdict.sh   (imprime "test-critic-verdict: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
export OLIMPIC_CRITIC_DIR="$TMP/critic"
CV="$ROOT/scripts/critic-verdict.sh"

veredito() {  # veredito <peso_do_primeiro_criterio>: JSON válido (nota 92) com um defeito blocker
  cat <<JSON
Segue o veredito:
\`\`\`json
{"name":"f","iteration":1,"threshold":90,"score":92,
 "criteria":[{"id":"a","weight":$1,"score":40},{"id":"b","weight":60,"score":52}],
 "defects":[{"id":"D1","severity":"blocker","fix":"corrigir","description":"quebra","where":{"file":"x.rs","line":3}}],
 "stillOpen":["D1"],"verifiedFixed":[]}
\`\`\`
JSON
}

t_sem_jq() {
  mkdir -p "$TMP/vazio"; echo '{}' >"$TMP/vazio/v.json"
  local out rc=0
  out="$(HOME="$TMP/vazio" CARGO_HOME="$TMP/vazio" PATH=/usr/bin:/bin bash "$CV" validate "$TMP/vazio/v.json" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"jq ausente"* && "$out" != OK* ]]
}
t_save_sem_cr() {
  veredito 40 | bash "$CV" save f 1 >/dev/null || return 1
  local arq="$TMP/critic/f-1.json"
  [[ -f "$arq" ]] && ! grep -q $'\r' "$arq" && grep -q '"pass": false' "$arq"
}
t_pesos() {
  local out rc=0
  out="$(veredito 0 | bash "$CV" save g 1 2>&1)" || rc=$?
  [[ $rc == 1 && "$out" == *"devem somar 100"* ]]
}
t_last_e_summary() {
  veredito 40 | bash "$CV" save h 1 >/dev/null || return 1
  local ultimo; ultimo="$(bash "$CV" last h)"
  [[ "$ultimo" == *"h-1.json" ]] && [[ "$(bash "$CV" summary "$ultimo")" == *"nota 92/90 → NÃO PASSOU"* ]]
}

caso "sem jq: validate de {} falha com 'jq ausente' (nunca OK)" t_sem_jq
caso "save grava sem CRLF, com pass=false por causa do blocker" t_save_sem_cr
caso "pesos que não somam 100 reprovam" t_pesos
caso "last imprime o caminho e summary mostra a nota" t_last_e_summary

resumo test-critic-verdict
