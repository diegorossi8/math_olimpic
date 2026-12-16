#!/usr/bin/env bash
# test-check-local.sh — testa as checagens de scripts/check.local.sh: arquitetura (com um `cargo` falso) e ausência de WSL.
#
# Uso: bash scripts/test-check-local.sh   (imprime "test-check-local: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
# shellcheck source=scripts/check.local.sh
source "$ROOT/scripts/check.local.sh"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
mkdir -p "$TMP/bin"
cat >"$TMP/bin/cargo" <<'FALSO'
#!/usr/bin/env bash
printf '%s' "$CARGO_FALSO_SAIDA"
exit "${CARGO_FALSO_RC:-0}"
FALSO
chmod +x "$TMP/bin/cargo"
export PATH="$TMP/bin:$PATH"

NL=$'\n'
CORE='olimpic-core v0.1.0 (C:\Olimpic-wt\egui-tema\crates\olimpic-core)'

t_cargo_falha() { CARGO_FALSO_SAIDA="" CARGO_FALSO_RC=1 olimpic_arquitetura_core 2>/dev/null && return 1 || return 0; }
t_saida_vazia() { CARGO_FALSO_SAIDA="" CARGO_FALSO_RC=0 olimpic_arquitetura_core 2>/dev/null && return 1 || return 0; }
t_caminho_nao_conta() { CARGO_FALSO_SAIDA="$CORE${NL}serde v1.0.0${NL}" CARGO_FALSO_RC=0 olimpic_arquitetura_core 2>/dev/null; }
t_dependencia_ui() {
  local msg
  msg="$(CARGO_FALSO_SAIDA="$CORE${NL}egui-winit v0.38.0${NL}" CARGO_FALSO_RC=0 olimpic_arquitetura_core 2>&1)" && return 1
  grep -q 'egui-winit' <<<"$msg"
}

t_wsl_reprova() {
  mkdir -p "$TMP/sujo/scripts"
  printf '#!/usr/bin/env bash\n%s.exe -d Ubuntu -- ls\n' "ws""l" >"$TMP/sujo/scripts/x.sh"
  local msg
  msg="$(olimpic_sem_wsl "$TMP/sujo" 2>&1)" && return 1
  grep -q 'x.sh' <<<"$msg"
}
t_wsl_limpo() {
  mkdir -p "$TMP/limpo/scripts"
  printf '#!/usr/bin/env bash\necho ola\n' >"$TMP/limpo/scripts/y.sh"
  olimpic_sem_wsl "$TMP/limpo"
}

caso "cargo tree falhando reprova" t_cargo_falha
caso "saída vazia reprova" t_saida_vazia
caso "'egui' só no caminho do worktree não reprova" t_caminho_nao_conta
caso "dependência egui-winit reprova e é listada" t_dependencia_ui
caso "script que chama o WSL reprova e cita o arquivo" t_wsl_reprova
caso "pasta de scripts limpa passa" t_wsl_limpo

resumo test-check-local
