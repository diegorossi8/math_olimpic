#!/usr/bin/env bash
# lib-teste.sh — mini-harness dos testes de shell (carregar com `source`, não executar).
#
#   caso "descrição" comando...   roda o comando num subshell; imprime "  ok   desc" ou "  FALHOU desc"
#   resumo <nome>                 imprime "<nome>: OK/TOTAL ok"; retorna != 0 se algum caso falhou
TESTE_TOTAL=0
TESTE_OK=0

caso() {
  local desc="$1"; shift
  TESTE_TOTAL=$((TESTE_TOTAL + 1))
  if ( "$@" ); then
    TESTE_OK=$((TESTE_OK + 1)); echo "  ok   $desc"
  else
    echo "  FALHOU $desc"
  fi
}

resumo() {
  echo "${1:?nome}: $TESTE_OK/$TESTE_TOTAL ok"
  [[ $TESTE_OK == "$TESTE_TOTAL" ]]
}

# Identidade para commits dentro de repositórios de teste:  git "${GIT_ID[@]}" commit ...
# shellcheck disable=SC2034  # usado pelos testes que carregam este arquivo
GIT_ID=(-c user.name=teste -c user.email=teste@exemplo)

# falso_gravador <executável> <log> [corpo extra]
#   Cria um executável falso que anota cada chamada no <log> como "$MSYS_NO_PATHCONV|<argumentos>" (a 1ª coluna prova
#   que o chamador usou fluxo_win) e depois roda o corpo extra (texto de script; pode usar $* e variáveis de ambiente).
falso_gravador() {
  printf '#!/usr/bin/env bash\necho "$MSYS_NO_PATHCONV|$*" >>"%s"\n%s\n' "$2" "${3:-}" >"$1"
  chmod +x "$1"
}
