#!/usr/bin/env bash
# test-smoke-web.sh — testa scripts/smoke-web.sh com dists falsas (precisa de Chrome/Edge; só roda no portão completo).
#
# Uso: bash scripts/test-smoke-web.sh   (imprime "test-smoke-web: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
SMOKE="$ROOT/scripts/smoke-web.sh"

dist() {  # dist <nome> <corpo do <body>>
  mkdir -p "$TMP/$1" && printf '<!DOCTYPE html><html><body>%s</body></html>\n' "$2" >"$TMP/$1/index.html"
}
MARCADOR='<script>if (location.search.includes("vitrine=aula-alternativas")) console.log("vitrine: aula-alternativas")</script>'
dist ok "<canvas id=\"olimpic_canvas\"></canvas>$MARCADOR"
dist semvitrine '<canvas id="olimpic_canvas"></canvas>'
dist carregando '<canvas id="olimpic_canvas"></canvas><div id="carregando">Carregando</div>'
dist panico '<canvas id="olimpic_canvas"></canvas><script>console.error("panicked at src/main.rs:1")</script>'

t_ok() { [[ "$(bash "$SMOKE" "$TMP/ok" 2>&1)" == *"smoke web: OK"* ]]; }
t_carregando() {
  local out rc=0; out="$(bash "$SMOKE" "$TMP/carregando" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"FALHOU"* && "$out" == *"#carregando"* ]]
}
t_panico() {
  local out rc=0; out="$(bash "$SMOKE" "$TMP/panico" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"pânico"* ]]
}
t_vitrine_ignorada() {  # o app abre, mas ignora ?vitrine=: sem o marcador no log, FALHOU
  local out rc=0; out="$(bash "$SMOKE" "$TMP/semvitrine" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"vitrine: aula-alternativas"* && "$out" == *"ignorado"* ]]
}
t_sem_navegador() {
  local out rc=0; out="$(OLIMPIC_CHROME=/c/nao/existe.exe bash "$SMOKE" "$TMP/ok" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"OLIMPIC_CHROME"* ]]
}
t_sem_sobras() {
  local out; out="$(bash "$ROOT/scripts/resources.sh" --leftovers 2>&1)" || return 1
  # nada de navegador headless nem dos perfis temporários dos casos anteriores
  ! grep -qE -- '--headless|smoke-web|tmp\.[A-Za-z0-9]+[/\\]perfil' <<<"$out"
}

t_capturas() {
  local out; out="$(bash "$SMOKE" --capturas "$TMP/cap" --telas sala-inicio,prova-folha "$TMP/ok" 2>&1)" || return 1
  [[ "$out" == *"capturas: 6 em"* ]] && (( $(find "$TMP/cap" -name "*.png" | wc -l) == 6 ))
}
t_tela_desconhecida() {
  local out rc=0; out="$(bash "$SMOKE" --capturas "$TMP/x" --telas nao-existe "$TMP/ok" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"tela desconhecida"* ]]
}
t_telas_sem_capturas() {
  local out rc=0; out="$(bash "$SMOKE" --telas sala-inicio "$TMP/ok" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"--capturas"* ]]
}
t_tela_com_espaco() {  # comparação exata: "sala-inicio prova-folha" não é um id
  local out rc=0; out="$(bash "$SMOKE" --capturas "$TMP/y" --telas "sala-inicio prova-folha" "$TMP/ok" 2>&1)" || rc=$?
  [[ $rc != 0 && "$out" == *"tela desconhecida"* ]]
}
t_ajuda() {
  local out rc=0; out="$(bash "$SMOKE" --help 2>&1)" || rc=$?
  [[ $rc == 0 && "$out" == *"Uso: bash scripts/smoke-web.sh"* ]]
}
t_lista_unica() {  # a lista das telas mora só em vitrine.txt
  [[ "$(grep -c -E "sala-inicio|prova-folha|turma-remover" "$SMOKE")" == 0 ]]
}

caso "dist boa: smoke web: OK" t_ok
caso "#carregando no DOM: FALHOU" t_carregando
caso "pânico no console do navegador: FALHOU" t_panico
caso "OLIMPIC_CHROME inexistente: FALHOU citando OLIMPIC_CHROME" t_sem_navegador
caso "?vitrine= ignorado pelo app (sem o marcador no log): FALHOU" t_vitrine_ignorada
caso "--capturas --telas sala-inicio,prova-folha: 6 PNG e capturas: 6" t_capturas
caso "--telas nao-existe: FALHOU citando tela desconhecida" t_tela_desconhecida
caso "--telas sem --capturas: FALHOU citando --capturas" t_telas_sem_capturas
caso "--telas com id de espaço: tela desconhecida" t_tela_com_espaco
caso "--help imprime o uso e sai 0" t_ajuda
caso "a lista das telas não foi copiada para smoke-web.sh" t_lista_unica
caso "sem navegador headless nem perfil temporário esquecidos" t_sem_sobras

resumo test-smoke-web
