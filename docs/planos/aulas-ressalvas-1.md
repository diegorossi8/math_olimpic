# Plano — aulas-ressalvas-1 (ressalvas de conteúdo dos blocos 5, 6 e 7)

Escrito pelo orquestrador a partir dos vereditos (que já trazem a correção). Roda sozinha, antes de `aulas-infra-textos`
e de novos blocos, porque inclui uma ressalva `major`. Tipo de entrega: `conteudo`.

## Itens

1. **aulas-restos-e-medidas D8 (major)** — `out/critic/aulas-restos-e-medidas-3.json`:
   - p-portos (`aulas/voltas-e-ultimo-algarismo.json`): 7 portos; a parada 1 é no porto 5, seguindo para o 4. Ciclo de
     12 (5,4,3,2,1,2,3,4,5,6,7,6); o porto 1 é a 5ª parada; a terceira vez é a parada 5 + 2 × 12 = 29. Erros: ciclo de 7
     sem volta (5,4,3,2,1,7,6) → 19; partida contada como parada 0 → 28. A `observacao` passa a ser verdadeira.
   - p-pistas (`aulas/mmc-e-mdc.json`): tirar o par quadrado/retângulo com canto comum. Ex.: pista de 36 m em volta e
     corredor reto de 24 m em ida e volta (48 m), mesma velocidade, mesmo ponto de partida; metros até estarem juntos
     de novo no ponto de partida → 144; erro 1728. `observacao` diz o que a prova usa e o que a aula troca.
2. **aulas-restos-e-medidas D11** — p-roda-de-passes: roda de 16, passe 6 para trás; "Em que passe a bola chega à
   criança 9 pela segunda vez?" → 12 (ciclo 1,11,5,15,9,3,13,7; 1ª vez no passe 4); erro do ciclo de 16 → 20.
3. **aulas-divisibilidade D10–D12** — `out/critic/aulas-divisibilidade-2.json`, em `aulas/primos-e-fatoracao.json`:
   reação de e-fator-nao-primo que sirva em v-soma-51 (ou desligar o erro da alternativa "2 e 49"); p-soma-dos-fatores
   pergunta o número de trocas até parar (4); tirar de ex-quadrado a frase que entrega o gabarito de ex-menor-quadrado.
4. **aulas-contagem-1 D10** — `out/critic/aulas-contagem-1-2.json`: derivar de `PREDIO`, `ESTANTE` e `const FICHAS` os
   números digitados nos testes de p-predio, p-estante e p-fichas.

## Regras

Lições dos críticos de `docs/planos/aulas-lotes.md`: reação contra cada pergunta ligada; gabarito diferente dos dados;
explicação de ME começa pela correta; explicações cabendo na legenda; `observacao` começando com "Só a estrutura:" e
verdadeira no resto. Testes recalculam tudo dos dados. Não alterar `tests/comum/` nem os auxiliares de texto (isso é de
`aulas-infra-textos`). Commit lista cada pergunta mudada (antigo → novo, motivo).

## Arquivos

`aulas/{voltas-e-ultimo-algarismo,mmc-e-mdc,primos-e-fatoracao}.json` e os módulos de teste correspondentes em
`tests/aulas_restos_e_medidas/`, `tests/aulas_divisibilidade/` e `tests/aulas_contagem_1/` (só os das aulas citadas).

## Aceite

`validar-aula aulas/` com 25 ok; `cargo test --workspace` e `bash scripts/check.sh --quick` passam; `git diff --stat main`
só nos arquivos acima.
