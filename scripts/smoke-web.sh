#!/usr/bin/env bash
# smoke-web.sh — abre o app web (dist do trunk) num Chrome/Edge headless e confere que ele iniciou.
#
# Uso: bash scripts/smoke-web.sh [-h|--help] [--capturas DIR [--telas id1,id2]] [dir_dist]   (dist padrão: crates/olimpic-app/dist)
# Sempre abre a sala (/) e a tela de vitrine `?vitrine=aula-alternativas` e confere cada uma: o DOM tem
# #olimpic_canvas, NÃO tem #carregando (o app iniciou e removeu o texto) e o log do navegador (console, via
# --enable-logging=stderr) não contém "panicked". Imprime "smoke web: OK" ou o motivo da falha.
# Com --capturas DIR, depois das checagens e no mesmo servidor, salva em DIR um PNG por tela da vitrine e por tamanho
# (1280x720, 1920x1080, 720x1280): DIR/<id>-<L>x<A>.png, de `?vitrine=<id>`, e imprime "capturas: N em DIR". A lista das
# telas é a de crates/olimpic-app/vitrine.txt (uma só, sem cópia aqui); --telas filtra por ids separados por vírgula, e
# um id fora da lista sai com "tela desconhecida". A captura inteira (23 telas × 3 tamanhos) leva alguns minutos.
# Na tela de vitrine o app registra `vitrine: <id>` no console (log::info!): o smoke exige esse marcador no log, senão o
# modo vitrine foi ignorado (o app normal abriria e a checagem passaria à toa). `--telas` exige `--capturas`.
# Navegador: $OLIMPIC_CHROME ou o primeiro que existir entre o Chrome (Program Files, Program Files (x86), perfil do
# usuário) e o Edge. Roda com um --user-data-dir próprio (o Chrome do usuário, com o perfil padrão, pode estar aberto).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
fluxo_garantir_path
CAPTURAS=""
TELAS=""
while [[ "${1:-}" == -* ]]; do
  case "$1" in
    -h|--help) awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "${BASH_SOURCE[0]}"; exit 0 ;;
    --capturas) CAPTURAS="${2:-}"; [[ -n "$CAPTURAS" ]] || { echo "smoke web: FALHOU — --capturas exige um diretório" >&2; exit 1; }; shift 2 ;;
    --telas) TELAS="${2:-}"; [[ -n "$TELAS" ]] || { echo "smoke web: FALHOU — --telas exige ids separados por vírgula" >&2; exit 1; }; shift 2 ;;
    *) echo "smoke web: FALHOU — opção desconhecida: $1" >&2; exit 1 ;;
  esac
done
[[ -z "$TELAS" || -n "$CAPTURAS" ]] || { echo "smoke web: FALHOU — --telas só vale com --capturas DIR" >&2; exit 1; }
DIST="${1:-$ROOT/crates/olimpic-app/dist}"
TAMANHOS_CAPTURA="1280,720 1920,1080 720,1280"
LISTA_VITRINE="$ROOT/crates/olimpic-app/vitrine.txt"
TELA_DO_SMOKE="aula-alternativas"

falha() { echo "smoke web: FALHOU — $*" >&2; exit 1; }

# As telas da vitrine: um id por linha, sem comentário nem linha em branco.
[[ -f "$LISTA_VITRINE" ]] || falha "sem $LISTA_VITRINE"
mapfile -t VALIDAS < <(grep -vE '^[[:space:]]*(#|$)' "$LISTA_VITRINE" | sed 's/[[:space:]]//g')
if [[ -n "$TELAS" ]]; then
  IFS=',' read -r -a ESCOLHIDAS <<<"$TELAS"
  for id in "${ESCOLHIDAS[@]}"; do
    existe=0
    for v in "${VALIDAS[@]}"; do [[ "$v" == "$id" ]] && existe=1; done
    (( existe )) || falha "tela desconhecida: '$id' (válidas: ${VALIDAS[*]})"
  done
else
  ESCOLHIDAS=("${VALIDAS[@]}")
fi

[[ -f "$DIST/index.html" ]] || falha "sem $DIST/index.html (rode bash scripts/app.sh build)"

CHROME="${OLIMPIC_CHROME:-}"
if [[ -z "$CHROME" ]]; then
  for c in "C:/Program Files/Google/Chrome/Application/chrome.exe" \
           "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe" \
           "${LOCALAPPDATA:-$HOME/AppData/Local}/Google/Chrome/Application/chrome.exe" \
           "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"; do
    [[ -f "$c" ]] && { CHROME="$c"; break; }
  done
fi
[[ -n "$CHROME" && -f "$CHROME" ]] || falha "navegador não encontrado (Chrome ou Edge). Instale um ou defina OLIMPIC_CHROME com o caminho do chrome.exe"

PY="$(fluxo_python)" || falha "python.exe real não encontrado (o stub da Microsoft Store não serve): instale o Python 3"

TMP="$(mktemp -d)"
SERVER_PID=""
limpar() {
  [[ -n "$SERVER_PID" ]] && kill "$SERVER_PID" 2>/dev/null && wait "$SERVER_PID" 2>/dev/null
  # O navegador pode segurar o perfil por um instante depois de sair.
  for _ in 1 2 3 4 5 6 7 8 9 10; do rm -rf -- "$TMP" 2>/dev/null; [[ -e "$TMP" ]] || return 0; sleep 0.5; done
  return 0
}
trap limpar EXIT

"$PY" -u -m http.server 0 --bind 127.0.0.1 --directory "$(fluxo_caminho_win "$DIST")" >"$TMP/server.log" 2>&1 &
SERVER_PID=$!
PORTA=""
for _ in $(seq 1 50); do
  PORTA="$(grep -oE 'port [0-9]+' "$TMP/server.log" | head -1 | grep -oE '[0-9]+')"
  [[ -n "$PORTA" ]] && break
  sleep 0.1
done
[[ -n "$PORTA" ]] || falha "servidor http não subiu ($(cat "$TMP/server.log"))"

PERFIL="$(fluxo_caminho_win "$TMP")/perfil"
CHROME_FLAGS=(--headless=new --no-sandbox --no-first-run --no-default-browser-check --disable-extensions
  --use-angle=swiftshader --enable-unsafe-swiftshader --virtual-time-budget=15000 --user-data-dir="$PERFIL")


# Abre `$1` (caminho na raiz do servidor) e confere o DOM e o log do navegador; com `$2`, o log tem de conter esse texto.
checar() {
  local rc=0
  timeout 60 "$CHROME" "${CHROME_FLAGS[@]}" --enable-logging=stderr --v=0 --dump-dom \
    "http://127.0.0.1:$PORTA/$1" >"$TMP/dom.html" 2>"$TMP/stderr.log" || rc=$?
  (( rc == 0 )) || falha "navegador saiu com código $rc em /$1 (ver: $(tail -3 "$TMP/stderr.log" | tr '\n' ' '))"
  grep -q 'id="olimpic_canvas"' "$TMP/dom.html" || falha "DOM sem #olimpic_canvas em /$1"
  grep -q 'id="carregando"' "$TMP/dom.html" && falha "#carregando ainda no DOM em /$1: o app não iniciou"
  grep -q 'panicked' "$TMP/stderr.log" && falha "pânico no navegador em /$1: $(grep -m1 panicked "$TMP/stderr.log")"
  [[ -z "${2:-}" ]] || grep -qF -- "$2" "$TMP/stderr.log" || falha "o log do navegador não tem '$2' em /$1: o modo vitrine foi ignorado"
  return 0
}
checar ""
# O caminho da vitrine também roda no portão completo: um roteiro que entra em pânico falha aqui.
checar "?vitrine=$TELA_DO_SMOKE" "vitrine: $TELA_DO_SMOKE"
echo "smoke web: OK"

if [[ -n "$CAPTURAS" ]]; then
  mkdir -p "$CAPTURAS" || falha "não consegui criar $CAPTURAS"
  DESTINO="$(cd "$CAPTURAS" && pwd)"   # o Chrome grava relativo ao diretório dele: passa o caminho absoluto
  capturas=0
  for id in "${ESCOLHIDAS[@]}"; do
    for tamanho in $TAMANHOS_CAPTURA; do
      png="$DESTINO/$id-${tamanho/,/x}.png"
      rm -f -- "$png"
      timeout 60 "$CHROME" "${CHROME_FLAGS[@]}" --hide-scrollbars --window-size="$tamanho" \
        --screenshot="$(fluxo_caminho_win "$png")" "http://127.0.0.1:$PORTA/?vitrine=$id" >"$TMP/captura.log" 2>&1
      [[ -s "$png" ]] || falha "captura $id $tamanho não foi criada ($(tail -3 "$TMP/captura.log" | tr '\n' ' '))"
      capturas=$((capturas + 1))
    done
  done
  echo "capturas: $capturas em $CAPTURAS"
fi
