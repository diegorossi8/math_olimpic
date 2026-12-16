#!/usr/bin/env bash
# critic-verdict.sh — valida, grava e resume os vereditos do crítico (out/critic/<feature>-<n>.json).
#
# Uso:
#   scripts/critic-verdict.sh save <feature> <n> [arquivo|-]   lê o JSON (stdin por padrão), valida,
#                                                             recalcula "pass" e grava em out/critic/
#   scripts/critic-verdict.sh validate <arquivo>              só valida
#   scripts/critic-verdict.sh summary <arquivo>               nota, pass e defeitos abertos em uma tela
#   scripts/critic-verdict.sh last <feature>                  caminho do veredito mais recente da feature
#
# O crítico não tem ferramenta de escrita: ele devolve o JSON na resposta e o orquestrador grava aqui.
# "pass" é recalculado: score >= threshold E nenhum blocker (lista "blockers" ou defeito severity=blocker).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
fluxo_garantir_path
OUT="${OLIMPIC_CRITIC_DIR:-$ROOT/out/critic}"

command -v jq >/dev/null || { echo "jq ausente: rode bash scripts/instalar-ferramentas.sh" >&2; exit 1; }
# O jq.exe do Windows escreve CRLF; -b (binário) mantém LF.
jq() { command jq -b "$@"; }

# Extrai o primeiro objeto JSON de um texto (o crítico às vezes embrulha em ```json ... ```).
extract_json() {
  local txt; txt="$(cat)"
  if jq -e . >/dev/null 2>&1 <<<"$txt"; then printf '%s' "$txt"; return; fi
  local inner; inner="$(awk '/^```(json)?[[:space:]]*$/{f=!f; next} f' <<<"$txt")"
  if [[ -n "$inner" ]] && jq -e . >/dev/null 2>&1 <<<"$inner"; then printf '%s' "$inner"; return; fi
  echo "não encontrei um JSON válido no veredito" >&2; return 1
}

VALIDATE='
  def err(m): {error: m};
  [
    (if (.name|type)!="string" then err("name ausente") else empty end),
    (if (.iteration|type)!="number" then err("iteration ausente") else empty end),
    (if (.threshold|type)!="number" then err("threshold ausente") else empty end),
    (if (.score|type)!="number" or .score<0 or .score>100 then err("score fora de 0-100") else empty end),
    (if (.criteria|type)!="array" or (.criteria|length)==0 then err("criteria vazio") else empty end),
    (if (.criteria|type)=="array" and ([.criteria[].weight]|add)!=100 then err("pesos de criteria somam \([.criteria[].weight]|add), devem somar 100") else empty end),
    (if (.criteria|type)=="array" and ([.criteria[].score]|add)!=.score then err("soma dos criteria (\([.criteria[].score]|add)) diferente de score (\(.score))") else empty end),
    (.criteria[]? | select(.score>.weight or .score<0) | err("criterio \(.id): score \(.score) fora de 0..\(.weight)")),
    (.defects[]? | select((.severity|IN("blocker","major","minor","nit"))|not) | err("defeito \(.id): severity inválida \(.severity)")),
    (.defects[]? | select((.id|type)!="string" or (.fix|type)!="string") | err("defeito sem id ou sem fix")),
    (if (.stillOpen|type)!="array" or (.verifiedFixed|type)!="array" then err("stillOpen/verifiedFixed ausentes") else empty end)
  ] | map(.error)'

COMPUTE_PASS='.pass = ((.score >= .threshold) and ((.blockers // [])|length==0) and ([.defects[]? | select(.severity=="blocker")]|length==0))'

validate_json() {  # stdin: JSON; imprime erros; retorna 1 se houver
  local errs
  errs="$(jq -r "$VALIDATE | .[]")" || { echo "Veredito inválido: o jq não conseguiu processá-lo" >&2; return 1; }
  if [[ -n "$errs" ]]; then echo "Veredito inválido:" >&2; sed 's/^/  - /' <<<"$errs" >&2; return 1; fi
}

cmd="${1:-}"; shift || true
case "$cmd" in
  save)
    feature="${1:?feature}"; n="${2:?número da rodada}"; src="${3:--}"
    json="$( { if [[ "$src" == - ]]; then cat; else cat "$src"; fi; } | extract_json)"
    validate_json <<<"$json"
    claimed="$(jq -r '.pass' <<<"$json")"
    json="$(jq --arg f "$feature" --argjson n "$n" "$COMPUTE_PASS | .iteration = \$n | .name = \$f" <<<"$json")"
    computed="$(jq -r '.pass' <<<"$json")"
    [[ "$claimed" == "$computed" ]] || echo "aviso: o crítico declarou pass=$claimed, recalculado para pass=$computed" >&2
    mkdir -p "$OUT"; dest="$OUT/$feature-$n.json"
    jq . <<<"$json" > "$dest"
    echo "$dest"
    "$0" summary "$dest" ;;
  validate) validate_json < "${1:?arquivo}" && echo "OK: ${1}" ;;
  summary)
    jq -r '"\(.name) rodada \(.iteration): nota \(.score)/\(.threshold) → \(if .pass then "PASSOU" else "NÃO PASSOU" end)",
           (.criteria[] | "  \(.id): \(.score)/\(.weight)"),
           (if (.defects|length)>0 then "  defeitos:" else empty end),
           (.defects[]? | "   [\(.severity)] \(.id) \(.where.file // "-"):\(.where.line // "-") — \(.description)"),
           "  abertos: \(.stillOpen|join(", ")|if .=="" then "-" else . end)   corrigidos: \(.verifiedFixed|join(", ")|if .=="" then "-" else . end)"' "${1:?arquivo}" ;;
  last)
    f="$(ls -1 "$OUT/${1:?feature}"-*.json 2>/dev/null | sort -V | tail -1 || true)"
    [[ -n "$f" ]] && echo "$f" || { echo "nenhum veredito para ${1}" >&2; exit 1; } ;;
  *) sed -n '2,12p' "$0"; exit 2 ;;
esac
