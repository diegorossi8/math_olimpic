#!/usr/bin/env bash
# instalar-ferramentas.sh — instala (uma vez) as ferramentas do projeto no Windows, de forma reprodutível.
#
# Uso:
#   bash scripts/instalar-ferramentas.sh             instala o que falta (idempotente)
#   bash scripts/instalar-ferramentas.sh --conferir  só confere (sem rede); código 1 se algo falta
#
# - trunk, wasm-bindgen, jq e shellcheck: binários pré-compilados de versão fixa, conferidos por SHA-256, em
#   ${CARGO_HOME:-~/.cargo}/bin (que o fluxo_garantir_path põe no PATH). O wasm-bindgen TEM de ser a versão do
#   Cargo.lock; o trunk o usa sem baixar nada (index.html tem data-wasm-opt="0").
# - target wasm32-unknown-unknown, rustfmt e clippy: via rustup (idempotente).
# - Pré-requisito que este script NÃO instala: Visual Studio Build Tools com a carga "Desenvolvimento para desktop
#   com C++" (MSVC + Windows SDK). O --conferir diz se falta.
# Downloads com curl.exe --ssl-no-revoke (a rede corporativa não consulta a revogação de certificados).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
fluxo_garantir_path

TRUNK_VERSAO=0.22.2
TRUNK_ARQ="trunk-x86_64-pc-windows-msvc.zip"
TRUNK_URL="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSAO}/${TRUNK_ARQ}"
TRUNK_SHA256=d8bb35a396c6bc3df97ce108b945cb4b2f15f71b8be0972efd48b5e02664bcef

WASM_BINDGEN_VERSAO=0.2.130
WASM_BINDGEN_ARQ="wasm-bindgen-${WASM_BINDGEN_VERSAO}-x86_64-pc-windows-msvc.tar.gz"
WASM_BINDGEN_URL="https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSAO}/${WASM_BINDGEN_ARQ}"
WASM_BINDGEN_SHA256=844d23f1b56097549b936dd2e0d561fadebc1e8c9e985d5068b6b919654104ad   # do .sha256sum publicado

JQ_VERSAO=1.7.1
JQ_URL="https://github.com/jqlang/jq/releases/download/jq-${JQ_VERSAO}/jq-windows-amd64.exe"
JQ_SHA256=7451fbbf37feffb9bf262bd97c54f0da558c63f0748e64152dd87b0a07b6d6ab   # do sha256sum.txt publicado

SHELLCHECK_VERSAO=0.10.0
SHELLCHECK_ARQ="shellcheck-v${SHELLCHECK_VERSAO}.zip"
SHELLCHECK_URL="https://github.com/koalaman/shellcheck/releases/download/v${SHELLCHECK_VERSAO}/${SHELLCHECK_ARQ}"
# O release do shellcheck não publica checksum: este hash foi calculado uma vez, no primeiro download (2026-12-14),
# e fixado aqui (confiança no primeiro uso). Os outros três vêm de checksums publicados.
SHELLCHECK_SHA256=eb6cd53a54ea97a56540e9d296ce7e2fa68715aa507ff23574646c1e12b2e143

BIN="${CARGO_HOME:-$HOME/.cargo}/bin"
CARGO_LOCK="${OLIMPIC_CARGO_LOCK:-$ROOT/Cargo.lock}"
VSWHERE="/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe"

versao_de() {  # versao_de <ferramenta>: só o número da versão instalada (vazio se não há)
  local saida
  case "$1" in
    trunk)        saida="$(trunk --version 2>/dev/null | head -1)"; echo "${saida#trunk }" ;;
    wasm-bindgen) saida="$(wasm-bindgen --version 2>/dev/null | head -1)"; echo "${saida#wasm-bindgen }" ;;
    jq)           saida="$(jq --version 2>/dev/null | head -1)"; echo "${saida#jq-}" ;;
    shellcheck)   shellcheck --version 2>/dev/null | awk '/^version:/{print $2; exit}' ;;
  esac | tr -d '\r'
}

baixar_conferido() {  # baixar_conferido <url> <sha256> <arquivo>: baixa e confere; apaga o arquivo se o hash não bate
  local url="$1" sha="$2" arq="$3" real
  curl.exe --ssl-no-revoke -fsSL -o "$arq" "$url"
  real="$(sha256sum "$arq" | awk '{print $1}')"
  if [[ "$real" != "$sha" ]]; then
    rm -f -- "$arq"
    echo "SHA-256 não confere para $url (esperado $sha, veio $real): nada foi instalado" >&2
    return 1
  fi
}

instalar() {  # instalar <ferramenta> <versao> <url> <sha256> <arquivo no tmp> <comando de extração>
  local nome="$1" versao="$2" url="$3" sha="$4" arq="$5" extrair="$6" tmp
  if [[ "$(versao_de "$nome")" == "$versao" ]]; then echo "$nome $versao já instalado"; return 0; fi
  tmp="$(mktemp -d)"
  echo "baixando $nome $versao..."
  if ! { baixar_conferido "$url" "$sha" "$tmp/$arq" && mkdir -p "$BIN" && (cd "$tmp" && eval "$extrair"); }; then
    rm -rf -- "$tmp"; echo "falha ao instalar $nome" >&2; return 1
  fi
  rm -rf -- "$tmp"
  echo "$nome instalado: $(versao_de "$nome")"
}

wasm_bindgen_do_lock() {
  awk '/^name = "wasm-bindgen"$/{f=1; next} f && /^version = /{print $3; exit}' "$CARGO_LOCK" | tr -d '"\r'
}

conferir() {
  local falta=0 v lock
  ok() { echo "ok     $*"; }
  nao() { echo "FALTA  $*"; falta=1; }
  v="$(versao_de trunk)";        [[ "$v" == "$TRUNK_VERSAO" ]] && ok "trunk $v" || nao "trunk $TRUNK_VERSAO (achei '${v:--}'): rode bash scripts/instalar-ferramentas.sh"
  v="$(versao_de wasm-bindgen)"; [[ "$v" == "$WASM_BINDGEN_VERSAO" ]] && ok "wasm-bindgen $v" || nao "wasm-bindgen $WASM_BINDGEN_VERSAO (achei '${v:--}'): rode bash scripts/instalar-ferramentas.sh"
  v="$(versao_de jq)";           [[ "$v" == "$JQ_VERSAO" ]] && ok "jq $v" || nao "jq $JQ_VERSAO (achei '${v:--}'): rode bash scripts/instalar-ferramentas.sh"
  v="$(versao_de shellcheck)";   [[ "$v" == "$SHELLCHECK_VERSAO" ]] && ok "shellcheck $v" || nao "shellcheck $SHELLCHECK_VERSAO (achei '${v:--}'): rode bash scripts/instalar-ferramentas.sh"
  local alvos t
  alvos="$(rustup target list --installed 2>/dev/null | tr -d '\r')"
  for t in wasm32-unknown-unknown x86_64-pc-windows-msvc; do
    if grep -qx "$t" <<<"$alvos"; then ok "target $t"; else nao "target $t: rode rustup target add $t"; fi
  done
  if [[ -x "$VSWHERE" ]] && [[ -n "$("$VSWHERE" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>/dev/null | tr -d '\r')" ]]; then
    ok "MSVC (VS Build Tools)"
  else
    nao "MSVC: instale o Visual Studio Build Tools com a carga \"Desenvolvimento para desktop com C++\""
  fi
  if compgen -G "/c/Program Files (x86)/Windows Kits/10/Lib/*/um/x64/kernel32.lib" >/dev/null; then
    ok "Windows SDK"
  else
    nao "Windows SDK: instale a carga \"Desenvolvimento para desktop com C++\" (inclui o Windows SDK)"
  fi
  lock="$(wasm_bindgen_do_lock)"
  if [[ "$lock" == "$WASM_BINDGEN_VERSAO" ]]; then ok "WASM_BINDGEN_VERSAO = Cargo.lock ($lock)"
  else nao "WASM_BINDGEN_VERSAO ($WASM_BINDGEN_VERSAO) difere do wasm-bindgen do Cargo.lock ('${lock:--}'): atualize a constante e o SHA-256 em scripts/instalar-ferramentas.sh"; fi
  return "$falta"
}

if [[ "${1:-}" == "--conferir" ]]; then conferir; exit $?; fi
[[ $# -eq 0 ]] || { sed -n '2,6p' "${BASH_SOURCE[0]}"; exit 2; }

command -v curl.exe >/dev/null 2>&1 || { echo "curl.exe ausente" >&2; exit 1; }
instalar trunk "$TRUNK_VERSAO" "$TRUNK_URL" "$TRUNK_SHA256" "$TRUNK_ARQ" \
  "unzip -qo '$TRUNK_ARQ' trunk.exe && mv -f trunk.exe '$BIN/trunk.exe'"
instalar wasm-bindgen "$WASM_BINDGEN_VERSAO" "$WASM_BINDGEN_URL" "$WASM_BINDGEN_SHA256" "$WASM_BINDGEN_ARQ" \
  "tar -xzf '$WASM_BINDGEN_ARQ' --strip-components=1 --wildcards '*/wasm-bindgen.exe' && mv -f wasm-bindgen.exe '$BIN/wasm-bindgen.exe'"
instalar jq "$JQ_VERSAO" "$JQ_URL" "$JQ_SHA256" "jq.exe" "mv -f jq.exe '$BIN/jq.exe'"
instalar shellcheck "$SHELLCHECK_VERSAO" "$SHELLCHECK_URL" "$SHELLCHECK_SHA256" "$SHELLCHECK_ARQ" \
  "unzip -qo '$SHELLCHECK_ARQ' shellcheck.exe && mv -f shellcheck.exe '$BIN/shellcheck.exe'"

if command -v rustup >/dev/null 2>&1; then
  rustup target add wasm32-unknown-unknown
  rustup component add rustfmt clippy
else
  echo "rustup ausente: instale o Rust (https://rustup.rs) e rode de novo" >&2
  exit 1
fi
