#!/usr/bin/env bash
# cargo-env.sh — ambiente do cargo: um target por worktree fora do repositório e jobs limitados.
#
# Uso (carregar, não executar):   source scripts/cargo-env.sh
#
# No NTFS nativo, fonte e target usam o mesmo relógio: a sincronização de mtime da ressalva F1 (que existia por causa
# do relógio do WSL e do 9p) não é mais necessária e foi removida.
#
# Ao ser carregado:
#   - põe ~/.cargo/bin no PATH (fluxo_garantir_path);
#   - define OLIMPIC_RAIZ (global) = raiz do checkout que carregou o env;
#   - exporta CARGO_TARGET_DIR=<base>/<nome da pasta da raiz> (se ainda não definido), onde <base> é
#     $OLIMPIC_TARGET_BASE ou %LOCALAPPDATA%/olimpic-target, sempre na forma C:/. Semeia-o a partir do target do main
#     (reaproveita as dependências já compiladas, mas NÃO os crates do workspace: ver olimpic_target_semear);
#   - exporta CARGO_BUILD_JOBS com `scripts/resources.sh --jobs` (se ainda não definido).
# Com OLIMPIC_CARGO_ENV_SO_FUNCOES=1 só define as funções (sem exports e sem cópia).
#
# Funções:
#   olimpic_target_base                          base dos targets (C:/...)
#   olimpic_target_dir <raiz>                    target dessa raiz (main -> <base>/Olimpic, worktree -> <base>/<feature>)
#   olimpic_target_semear <destino> <semente>    copia <semente> para <destino> só se <destino> não existe e <semente>
#                                                existe; depois apaga da cópia o que é do workspace (build/olimpic-*,
#                                                .fingerprint/olimpic-*, incremental): o worktree recompila os crates do
#                                                workspace em vez de herdar o estado "fresco" do código de outro branch
#   olimpic_target_remover <dir>                 apaga <dir> SOMENTE se estiver dentro da base (sem "..", nunca a própria base)

# shellcheck source=scripts/lib-fluxo.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-fluxo.sh"

olimpic_target_base() {
  if [[ -n "${OLIMPIC_TARGET_BASE:-}" ]]; then fluxo_caminho_win "$OLIMPIC_TARGET_BASE"
  else echo "$(fluxo_caminho_win "${LOCALAPPDATA:-$HOME/AppData/Local}")/olimpic-target"; fi
}

olimpic_target_dir() {
  local raiz="${1:?raiz}"
  echo "$(olimpic_target_base)/$(basename "$(fluxo_caminho_win "$raiz")")"
}

olimpic_target_semear() {
  local destino="${1:?destino}" semente="${2:?semente}"
  [[ "$destino" == "$semente" ]] && return 0
  if [[ ! -e "$destino" && -d "$semente" ]]; then
    mkdir -p "$(dirname "$destino")"
    cp -a "$semente" "$destino"
    find "$destino" -type d \( -path '*/build/olimpic-*' -o -path '*/.fingerprint/olimpic-*' -o -name incremental \) \
      -prune -exec rm -rf -- {} +
  fi
  return 0
}

olimpic_target_remover() {
  local dir="${1:?dir}" base chave chave_base
  case "$dir" in
    *..*) echo "recusado (contém '..'): $dir" >&2; return 1 ;;
  esac
  base="$(olimpic_target_base)"
  chave="$(fluxo_caminho_chave "$dir")"; chave_base="$(fluxo_caminho_chave "$base")"
  if [[ "$chave" == "$chave_base"/?* ]]; then
    rm -rf -- "$(fluxo_caminho_win "$dir")"
  else
    echo "recusado (fora de $base/): $dir" >&2; return 1
  fi
}

if [[ "${OLIMPIC_CARGO_ENV_SO_FUNCOES:-}" != "1" ]]; then
  fluxo_garantir_path
  OLIMPIC_RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    CARGO_TARGET_DIR="$(olimpic_target_dir "$OLIMPIC_RAIZ")"
    export CARGO_TARGET_DIR
    _olimpic_main="$(fluxo_raiz_principal "$OLIMPIC_RAIZ" 2>/dev/null || true)"
    [[ -n "$_olimpic_main" ]] && olimpic_target_semear "$CARGO_TARGET_DIR" "$(olimpic_target_dir "$_olimpic_main")"
    unset _olimpic_main
  fi
  if [[ -z "${CARGO_BUILD_JOBS:-}" ]]; then
    CARGO_BUILD_JOBS="$(bash "$OLIMPIC_RAIZ/scripts/resources.sh" --jobs 2>/dev/null || echo 1)"
    export CARGO_BUILD_JOBS
  fi
fi
