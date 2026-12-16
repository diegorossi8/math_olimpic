#!/usr/bin/env bash
# test-cargo-env.sh — testa as funções de scripts/cargo-env.sh (e2e com o cargo real, em projetos descartáveis).
#
# Uso: bash scripts/test-cargo-env.sh   (imprime "test-cargo-env: N/N ok"; sai != 0 se algum caso falhar)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/lib-teste.sh
source "$ROOT/scripts/lib-teste.sh"
# shellcheck source=scripts/lib-fluxo.sh
source "$ROOT/scripts/lib-fluxo.sh"
fluxo_garantir_path
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
export OLIMPIC_TARGET_BASE="$TMP/base"   # o HOME não é trocado: CARGO_HOME/RUSTUP_HOME reais
unset CARGO_TARGET_DIR CARGO_BUILD_JOBS

com_funcoes() {  # com_funcoes comando...   (carrega só as funções do cargo-env.sh e roda o comando)
  OLIMPIC_CARGO_ENV_SO_FUNCOES=1 source "$ROOT/scripts/cargo-env.sh"; "$@"
}

t_mapeamento() {
  local base; base="$(fluxo_caminho_win "$TMP/base")"
  [[ "$(olimpic_target_dir /c/Olimpic)" == "$base/Olimpic" ]] &&
  [[ "$(olimpic_target_dir 'C:\Olimpic-wt\minha-feature')" == "$base/minha-feature" ]]
}
t_base_padrao() {
  unset OLIMPIC_TARGET_BASE
  local b; b="$(olimpic_target_base)"
  [[ "$b" =~ ^[A-Za-z]:/ && "$b" == "$(fluxo_caminho_win "$LOCALAPPDATA")/olimpic-target" ]]
}
t_semear_copia() {
  mkdir -p "$TMP/sem1" && echo marcador > "$TMP/sem1/arq"
  olimpic_target_semear "$TMP/dest1" "$TMP/sem1" && [[ "$(cat "$TMP/dest1/arq")" == marcador ]]
}
t_semear_nao_sobrescreve() {
  mkdir -p "$TMP/sem2" "$TMP/dest2" && echo novo > "$TMP/sem2/arq" && echo antigo > "$TMP/dest2/arq"
  olimpic_target_semear "$TMP/dest2" "$TMP/sem2" && [[ "$(cat "$TMP/dest2/arq")" == antigo ]] && [[ ! -e "$TMP/dest2/sem2" ]]
}
t_semear_limpa_o_workspace() {
  mkdir -p "$TMP/sem3/debug/build/olimpic-x" "$TMP/sem3/debug/.fingerprint/olimpic-x" "$TMP/sem3/debug/incremental/i" \
           "$TMP/sem3/debug/build/serde" "$TMP/sem3/debug/.fingerprint/serde-1"
  echo d >"$TMP/sem3/debug/build/serde/d"
  olimpic_target_semear "$TMP/dest3" "$TMP/sem3" || return 1
  [[ ! -e "$TMP/dest3/debug/build/olimpic-x" && ! -e "$TMP/dest3/debug/.fingerprint/olimpic-x" &&
     ! -e "$TMP/dest3/debug/incremental" && -f "$TMP/dest3/debug/build/serde/d" && -d "$TMP/dest3/debug/.fingerprint/serde-1" ]]
}

projeto_falso() {  # projeto_falso <dir> <texto>   repositório git com um bin que imprime <texto>
  local dir="${1:?dir}" texto="${2:?texto}"
  mkdir -p "$dir/src" "$dir/scripts"
  git -C "$dir" init -q -b main && git -C "$dir" config core.autocrlf false
  cp "$ROOT/scripts/cargo-env.sh" "$ROOT/scripts/lib-fluxo.sh" "$dir/scripts/"
  cp "$ROOT/rust-toolchain.toml" "$dir/"
  printf '[package]\nname = "olimpic-e2e"\nversion = "0.0.0"\nedition = "2024"\n' >"$dir/Cargo.toml"
  printf 'fn main() { println!("%s"); }\n' "$texto" >"$dir/src/main.rs"
  printf 'target/\n' >"$dir/.gitignore"
  git -C "$dir" add -A && git -C "$dir" "${GIT_ID[@]}" commit -q -m inicial
}
carregar() {  # carregar [target]   (no diretório atual: carrega o cargo-env.sh de verdade)
  unset OLIMPIC_CARGO_ENV_SO_FUNCOES CARGO_TARGET_DIR
  if [[ -n "${1:-}" ]]; then CARGO_TARGET_DIR="$(fluxo_caminho_win "$1")"; export CARGO_TARGET_DIR; fi
  export CARGO_BUILD_JOBS=1
  # shellcheck source=/dev/null
  source scripts/cargo-env.sh
}

t_target_predefinido() {
  projeto_falso "$TMP/p-pre" v1
  ( cd "$TMP/p-pre" || exit 1
    carregar "$TMP/meu-target"
    [[ "$CARGO_TARGET_DIR" == "$(fluxo_caminho_win "$TMP/meu-target")" && ! -e "$TMP/base" ]] )
}
t_carregar_exporta() {
  projeto_falso "$TMP/p-env" v1
  ( cd "$TMP/p-env" || exit 1
    unset OLIMPIC_CARGO_ENV_SO_FUNCOES CARGO_TARGET_DIR CARGO_BUILD_JOBS
    # shellcheck source=/dev/null
    source scripts/cargo-env.sh
    [[ "$CARGO_TARGET_DIR" =~ ^[A-Za-z]:/ && "$CARGO_TARGET_DIR" == "$(fluxo_caminho_win "$TMP/base")/p-env" ]] &&
    [[ "$CARGO_BUILD_JOBS" =~ ^[0-9]+$ ]] && command -v cargo >/dev/null && ! declare -F cargo >/dev/null )
}
t_remover_recusa() {
  mkdir -p "$TMP/fora-da-base" "$TMP/base/dentro"
  local r1=0 r2=0 r3=0
  olimpic_target_remover "$TMP/fora-da-base" 2>/dev/null && r1=1
  olimpic_target_remover "$TMP/base/../fora-da-base" 2>/dev/null && r2=1
  olimpic_target_remover "$TMP/base" 2>/dev/null && r3=1
  [[ $r1 == 0 && $r2 == 0 && $r3 == 0 && -d "$TMP/fora-da-base" && -d "$TMP/base/dentro" ]]
}
t_remover_apaga() {
  local forma
  for forma in "$TMP/base/a" "$(cygpath -m "$TMP/base/b")" "$(cygpath -w "$TMP/base/c")"; do
    mkdir -p "$TMP/base/a/s" "$TMP/base/b/s" "$TMP/base/c/s"
    olimpic_target_remover "$forma" || return 1
    [[ ! -e "$(cygpath -u "$forma")" ]] || { echo "não apagou $forma" >&2; return 1; }
  done
  [[ -d "$TMP/base/b/s" ]]   # só a forma pedida foi apagada
}

t_e2e_edicao_sem_sleep() {
  projeto_falso "$TMP/p-e2e" v1
  cd "$TMP/p-e2e" || return 1
  carregar "$TMP/e2e-target"
  [[ "$(cargo run -q 2>/dev/null)" == v1 ]] || { echo "primeira execução não imprimiu v1" >&2; return 1; }
  printf 'fn main() { println!("v2"); }\n' >src/main.rs
  [[ "$(cargo run -q 2>/dev/null)" == v2 ]]
}
t_e2e_semente_do_main_mais_novo() {
  projeto_falso "$TMP/e2e2/proj" v1
  git -C "$TMP/e2e2/proj" worktree add -q "$TMP/e2e2/wts/feat" -b feat/x || return 1
  ( cd "$TMP/e2e2/proj" || exit 1
    printf 'fn main() { println!("v2"); }\n' >src/main.rs
    git add -A && git "${GIT_ID[@]}" commit -q -m v2
    carregar
    [[ "$(cargo run -q 2>/dev/null)" == v2 ]] ) || { echo "main não imprimiu v2" >&2; return 1; }
  # o main já compilou o v2; o worktree (ainda no v1) é semeado dele e precisa recompilar o seu código
  ( cd "$TMP/e2e2/wts/feat" || exit 1
    carregar
    [[ -d "$CARGO_TARGET_DIR" ]] || exit 1
    [[ "$(cargo run -q 2>/dev/null)" == v1 ]] )
}

caso "mapeamento main/worktree (formas /c/ e C:\\)" com_funcoes t_mapeamento
caso "base padrão sob LOCALAPPDATA em forma C:/" com_funcoes t_base_padrao
caso "semear copia o marcador" com_funcoes t_semear_copia
caso "semear não sobrescreve destino existente" com_funcoes t_semear_nao_sobrescreve
caso "semear apaga o workspace e mantém as dependências" com_funcoes t_semear_limpa_o_workspace
caso "CARGO_TARGET_DIR predefinido é respeitado" com_funcoes t_target_predefinido
caso "carregar exporta target (C:/) e jobs, acha o cargo, sem cargo()" com_funcoes t_carregar_exporta
caso "remover recusa fora da base, com '..' e a própria base" com_funcoes t_remover_recusa
caso "remover apaga dentro da base nas formas /c/, C:/ e C:\\" com_funcoes t_remover_apaga
caso "e2e: edição imediata (sem sleep) é recompilada" com_funcoes t_e2e_edicao_sem_sleep
caso "e2e: worktree semeado de main mais novo recompila o seu código" com_funcoes t_e2e_semente_do_main_mais_novo

resumo test-cargo-env
