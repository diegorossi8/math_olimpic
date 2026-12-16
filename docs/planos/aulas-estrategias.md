# Plano: aulas-estrategias

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 9** "Jogos, máximos e mínimos" (`aulas-estrategias`):
tópicos `jogos-e-estrategias` (1 aula) e `maximos-e-minimos` (1 aula). São 2 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-contagem-1.md`. **API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`,
`aulas/LEIA-ME.md` e o molde `crates/olimpic-core/tests/aulas_numeros/` (bloco 1, já no `main`). **Depende de:** blocos
1 a 7 mergeados no `main` (a aula 1 tem `paridade`, do bloco 5, e `logica-e-deducao`, do bloco 2, como pré-requisitos) e
da feature sozinha `aulas-infra-contagem` (passo 0 de `docs/planos/aulas-contagem-2.md`), que cria
`comum::aulas::combinacoes`. **Roda em paralelo com** `aulas-contagem-2` (bloco 8), com arquivos disjuntos (seção
"Paralelismo").

## Objetivo
Escrever as 2 aulas do bloco, com todos os gabaritos conferidos por força bruta (busca no jogo e enumeração) no teste do
bloco:
- `jogos-de-estrategia`: achar as posições perdedoras de trás para frente, ganhar deixando sempre uma posição perdedora
  ("completar M + 1") e ganhar jogando em segundo por simetria;
- `maior-e-menor-possivel`: achar o maior ou o menor valor possível mostrando **um exemplo que chega lá** e **o motivo de
  não haver melhor**, em divisões com quantidades diferentes, números formados com algarismos dados e distâncias numa rua.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/` (só o passo 0 do bloco 8, numa feature à parte,
  mexe nele), `tests/aulas_do_curso.rs`, `src/**`, `crates/olimpic-app/**`, `docs/mapa-curricular.md`,
  `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- Teoria de jogos com nome (Nim com soma binária, Grundy, Fibonacci/Zeckendorf): a prática `p-dobro` é resolvida de trás
  para frente, com poucas fichas.
- Jogos de sorte e probabilidade; jogos de mais de dois jogadores.
- Médias, desigualdades com letras e geometria de máximos (áreas e perímetros máximos ficam para os blocos de geometria).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula e tabela de casos | `comum::aulas`: `aula_do_curso`, `perguntas_por_id`, `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos` | `casos()` de cada módulo |
| Alternativas numéricas | `Caso::Alts` (usa `confere_alternativas_por`) | `ex-perdedora`, `v-um-por-vez`, `s-perdedora` (aula 1): o `valor` é a única alternativa perdedora pela busca, e o comum confere que só ela é a correta |
| Alternativas de texto | `confere_formulas` (texto, dado, erro) | `v-regra` das duas aulas |
| Problema sem solução | `confere_gabarito(p, None)` e `confere_distratores` | `v-vinte` (aula 1) e `v-quinze` (aula 2) |
| Erros | `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `erros_do_proprio` de cada módulo |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Permutações | `comum::aulas::permutacoes` (bloco 1) | Aula 2: todos os jeitos de pôr os algarismos nas casas (segundo exemplo, `v-maior-soma`, `s-algarismos`) |
| Subconjuntos de k itens | `comum::aulas::combinacoes` (passo 0 do bloco 8) | Aula 1: os trios de números circulados em `p-circulos`; aula 2: os traços da régua (`p-regua`) e as escolhas de peças (`p-pecas`) |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `tests/aulas_estrategias/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Paridade e "de trás para frente" | aulas de `paridade` (bloco 5) e `de-tras-para-frente` (bloco 4) | Pré-requisitos citados no `plano` da aula 1 |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 6 referências, todas lidas pelo planejador; nenhuma citada por outro plano `docs/planos/aulas-*.md` |

## Decisões
1. **Ids.** `jogos-de-estrategia` (tópico `jogos-e-estrategias`) e `maior-e-menor-possivel` (`maximos-e-minimos`).
2. **Busca no jogo, e não a regra da aula.** O teste decide quem ganha por busca de trás para frente (memória num `Vec`
   ou `BTreeMap`): uma posição é vencedora se existe lance para uma perdedora. A regra "perde quem fica com múltiplo de
   M + 1" (o método da aula) é conferida **contra** essa busca, para M de 1 a 6 e até 40 palitos. Os auxiliares de busca
   (`vence_palitos`, `vence_pilhas`, `jogadas_possiveis`, `vence_dobro`, `vence_circulos`) ficam no módulo da aula: só
   ela os usa.
3. **Máximos por enumeração.** `distribuicoes(total, n, minimo)` gera todas as listas estritamente crescentes de n
   inteiros ≥ `minimo` com soma `total` (recursão com corte), e o maior/menor valor sai de `max`/`min` sobre elas. A regra
   "total menos 1 + 2 + … + (n − 1)" é conferida contra a enumeração. Fica no módulo da aula 2.
4. **Sem `tuplas`.** Nenhuma aula deste bloco precisa de produto cartesiano: as buscas andam pelos lances, e as escolhas
   usam `permutacoes` e `combinacoes`. Assim o bloco depende do passo 0 do bloco 8 só por `combinacoes`.
5. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 290 (`p-rua`); o maior valor de erro é 146
   (`s-algarismos`). Nenhuma múltipla escolha precisa do ponto do milhar.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-estrategias`).** O passo 0 de
   `docs/planos/aulas-contagem-2.md` (feature sozinha `aulas-infra-contagem`) está mergeado no `main`:
   `grep -n "pub fn combinacoes" crates/olimpic-core/tests/comum/aulas.rs` acha a função. Se não achar, este bloco
   **não** cria a sua: espera a feature (o bloco 8 também a usa, e uma cópia aqui seria a duplicação que o crítico cobra).
   — arquivos: nenhum neste bloco — teste: o `grep`.

1. **Aula `jogos-de-estrategia`** (seção "Aula 1"). Escrever `aulas/jogos-de-estrategia.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `jogos-e-estrategias`, trocar `"aulas_previstas": 1` por
   `"aulas_previstas": 1,` seguido de `"aulas": [`, `"jogos-de-estrategia"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_estrategias/main.rs` (doc do bloco,
   `#[path = "../comum/mod.rs"] mod comum;` e `mod jogos_de_estrategia;`) e
   `crates/olimpic-core/tests/aulas_estrategias/jogos_de_estrategia.rs` com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e `questoes_reais`.
   — arquivos: `aulas/jogos-de-estrategia.json`, `curriculo/mapa-curricular.json`, `.../aulas_estrategias/main.rs`,
   `.../aulas_estrategias/jogos_de_estrategia.rs`
   — teste: `cargo test -p olimpic-core --test aulas_estrategias jogos_de_estrategia`. Se o gabarito de `ex-primeira` for
   4 (tirar o máximo), a busca `lances_vencedores(26, 4)` dá só [1] e o teste falha. `cargo test -p olimpic-core --test
   curriculo` falha se o id não entrar no mapa.

2. **Aula `maior-e-menor-possivel`** (seção "Aula 2"). Escrever `aulas/maior-e-menor-possivel.json`. No objeto
   `maximos-e-minimos`, a mesma troca, com `"maior-e-menor-possivel"`. Acrescentar `mod maior_e_menor_possivel;` ao
   `main.rs` e criar `.../maior_e_menor_possivel.rs` com os 6 testes.
   — arquivos: `aulas/maior-e-menor-possivel.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../maior_e_menor_possivel.rs`
   — teste: `cargo test -p olimpic-core --test aulas_estrategias maior_e_menor_possivel`. Se o gabarito de `ex-maior` for
   26 (dando 1 a cada um dos outros, sem quantidades diferentes), o máximo sobre `distribuicoes(30, 5, 1)` dá 20 e o teste
   falha.

3. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 6 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-estrategias`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre as
   27 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md`: até 100 caracteres, falando com "você", nomes de pessoas (Lia, Téo, Bia, Rita), contagens narradas sem
ambiguidade ("na primeira jogada", "depois de 2 rodadas"). Letras que valem números só nas `v-regra` (M, T, N),
consoantes separadas por espaço. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e
justifica no commit.

### Aula 1 — `jogos-de-estrategia`: "Jogos: posições que ganham e posições que perdem"
- **topico:** "Jogos e estratégias: posições vencedoras e perdedoras".
- **plano:** central: num jogo de dois em que quem tira o último ganha, uma posição é perdedora para quem vai jogar se
  todo lance leva a uma posição vencedora para o outro; descubra as perdedoras de trás para frente e jogue sempre para
  uma delas. Tirando de 1 a M por vez, as perdedoras são os múltiplos de M + 1, e depois de cada lance do outro você
  completa M + 1. Com duas pilhas iguais, quem joga em segundo copia o lance na outra pilha. Difícil: tirar sempre o
  máximo; usar múltiplos de M em vez de M + 1; trocar a regra quando quem tira o último **perde**; desfazer o espelho.
  Chave: a lista 0, 4, 8, 12, … montada de baixo para cima e a pergunta "o que sobra para o outro?". Pré-requisito:
  paridade (bloco 5), lógica e dedução (bloco 2), de trás para frente (bloco 4).
- **Revisão:** `r-4-vezes-4` → 16; `r-16-menos-4` → 12; `r-12-menos-4` → 8. Fala final: "Guarde estes números: 16, 12
  e 8 vão mandar no jogo de hoje."
- **Âncora:** há 17 palitos na mesa. Você e a Lia jogam alternadamente, e você começa. Em cada jogada tira-se 1, 2 ou 3
  palitos. Quem tirar o último palito ganha. Quantos palitos você deve tirar na primeira jogada para ter certeza de ganhar?
- **Exposição (no problema-âncora):** (1) **De trás para frente:** com 1, 2 ou 3 palitos, quem joga tira tudo e ganha;
  com 4, todo lance deixa 1, 2 ou 3 para o outro: perde; com 5, 6 ou 7, ganha deixando 4; com 8, perde. As perdedoras são
  0, 4, 8, 12, 16: tire 1 e deixe 16. (2) **Completar 4:** depois que você deixa 16, se a Lia tira 1, 2 ou 3, você tira
  3, 2 ou 1; a cada rodada saem 4: 16, 12, 8, 4, 0, e o último palito é seu. (3) **Resto da divisão:** 17 = 4 × 4 + 1:
  tire o resto, 1. **Cuidado:** tirar 3 (o máximo) deixa 14; a Lia tira 2, deixa 12, e quem perde é você. **Incógnita
  variada (o outro lado):** com 16 palitos, quem começa perde: qualquer lance deixa 13, 14 ou 15, e a Lia volta a 12.
  **Segundo exemplo (simetria):** duas pilhas de 7 moedas; em cada jogada tira-se quantas quiser de uma pilha só; quem
  tira a última ganha. Quem joga em segundo repete na outra pilha o lance do outro: as pilhas ficam sempre iguais, e a
  última moeda é dele.
- **Exploração (problema novo: 26 palitos, tira-se de 1 a 4 por vez, quem tira o último ganha):** `ex-perdedora`
  (múltipla escolha) "Com qual destes números de palitos quem vai jogar perde?" → "15" (alternativas 12, 14, 15, 16, 18)
  (método 1); `ex-primeira` (numérica) "Você começa com 26. Quantos palitos tira na primeira jogada para ter certeza de
  ganhar?" → 1 (método 3); `ex-resposta` (numérica) "Você deixou 25, e a Lia tirou 3. Quantos você tira agora?" → 2
  (método 2); `ex-maior-perdedora` (numérica) "Qual é o maior número de palitos, menor que 40, com o qual quem começa
  perde?" → 35 (incógnita variada).
- **Variação:**
  - `v-trinta` (numérica): 30 palitos, tira-se de 1 a 3, quem tira o último ganha, e você começa. Quantos tira na
    primeira jogada para ter certeza de ganhar? → 2 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-ultimo-perde` (numérica): 18 palitos, tira-se de 1 a 3, mas agora quem tira o último **perde**. Você começa.
    Quantos tira na primeira jogada? → 1 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-vinte` (múltipla escolha): 20 palitos, tira-se de 1 a 3, quem tira o último ganha, e você começa. Quantos tira
    para ter certeza de ganhar? → "Nenhum lance garante: 20 é múltiplo de 4, e a Lia sempre completa 4" (alternativas 1,
    2, 3, 4 e a correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-um-por-vez` (múltipla escolha): agora só se pode tirar 1 palito por vez. Com qual destes números de palitos quem
    começa perde? → "16" (alternativas 13, 15, 16, 17, 19) [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-qual-maximo` (numérica): num jogo de tirar palitos em que quem tira o último ganha, as posições perdedoras são 0,
    7, 14, 21 e assim por diante. Quantos palitos, no máximo, se pode tirar numa jogada? → 6 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Tirando de 1 a M palitos por vez, e ganhando quem tira o último, quem vai jogar perde
    quando o número de palitos é" → "Múltiplo de M + 1" (alternativas "Múltiplo de M", "Ímpar", "Par", "Um a mais que um
    múltiplo de M + 1" e a correta) [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "deixe sempre uma posição perdedora para o outro" e "tirando de 1 a M: perde quem fica com múltiplo
  de M + 1; duas pilhas iguais: copie". `sv-vinte-e-sete` (numérica) "27 palitos, tira-se de 1 a 4, e você começa.
  Quantos tira na primeira jogada?" → 2.
- **Saída:** `s-vinte-e-um` (numérica) "21 palitos, tira-se de 1 a 3, quem tira o último ganha, e você começa. Quantos
  tira na primeira jogada?" → 1; `s-simetria` (numérica) "Duas pilhas de 6 moedas; em cada jogada tira-se quantas quiser
  de uma pilha só; quem tira a última ganha. A Lia começou tirando 4 moedas de uma pilha. Quantas você tira, e da outra
  pilha, para ter certeza de ganhar?" → 4; `s-perdedora` (múltipla escolha) "Tirando 1 ou 2 palitos por vez, com qual
  destes números quem vai jogar perde?" → "12" (alternativas 10, 11, 12, 13, 14).
- **Prática:**
  - `p-pilhas` (base, numérica): há duas pilhas de fichas, uma com 9 e outra com 6. Você e o Téo jogam alternadamente;
    cada jogada divide uma pilha em duas pilhas menores, cada uma com pelo menos 1 ficha. Quem não conseguir jogar perde.
    Quantas jogadas tem a partida, não importa como joguem? → 13;
  - `p-dobro` (variação, numérica): há 10 fichas. Quem começa tira pelo menos 1 e não todas; depois, cada um tira de 1 até
    o dobro do que o outro acabou de tirar. Quem tira a última ficha ganha. Você começa. Quantas fichas você tira na
    primeira jogada para ter certeza de ganhar? → 2;
  - `p-circulos` (extensão, numérica): os números de 1 a 9 estão no quadro. Você e a Bia, alternadamente, circulam um
    número ainda não circulado. Perde quem, ao circular, deixa três números circulados com soma múltipla de 3. Qual é o
    maior número de números que podem estar circulados sem que ninguém tenha perdido? → 4.
- **Erros previstos:** `e-tira-o-maximo` (estratégia: tira sempre o máximo permitido: 4 com 26 palitos, deixando 22, de
  onde a Lia ganha); `e-divide-pelo-maior-lance` (conceito: usa múltiplos de M em vez de M + 1: com 26 e lances de 1 a 4,
  tira 26 − 24 = 2); `e-troca-a-regra` (leitura: quando quem tira o último perde, joga como na regra de sempre: 2 com 18
  palitos em vez de 1); `e-quebra-a-simetria` (estratégia: joga na mesma pilha do outro e desfaz o espelho: tira 2 da
  pilha de 2 e deixa 0 e 6).
- **Referências** (lidas pelo planejador; a 3ª é da amostra de `jogos-e-estrategias`):
  - `ref-obm-2013-n1-f3-q2` (OBM, Nível 1, 2013, fase 3, Q2; "Só a estrutura: cada jogada divide uma pilha em duas
    menores, e quem não puder jogar sai; cada jogada aumenta em 1 o número de pilhas, então o número de jogadas não
    depende de como se joga e decide quem faz a última") → `p-pilhas`. Na questão, três jogadoras e pilhas de 19, 13 e 6
    moedas; na aula, dois jogadores e pilhas de 9 e 6.
  - `ref-obm-2014-n1-f3-q5` (OBM, Nível 1, 2014, fase 3, Q5; "Só a estrutura: tira-se ao menos uma moeda e, depois da
    primeira jogada, no máximo o dobro do que o outro tirou; ganha quem tira a última; achar o lance que garante a
    vitória") → `p-dobro`. Na questão, 11 e 15 moedas; na aula, 10 fichas.
  - `ref-obm-2025-n1-q3` (OBM, Nível 1, 2025, Q3; "Só a estrutura: dois jogadores circulam números de uma lista, e perde
    quem deixa três circulados com soma múltipla de 3; pelos restos na divisão por 3, só cabem poucos números circulados,
    e isso decide quem tem a estratégia vencedora") → `p-circulos`. Na questão, os números de 1 a 25 e a jogada a partir
    de três já circulados; na aula, de 1 a 9 e o maior número de circulados.
- **Quadro:** "Problema" (`q-ancora-1` "17 palitos; tira 1, 2 ou 3; quem tira o último ganha", `q-ancora-2` "tire 1 e
  deixe 16", `q-dezesseis` "com 16, quem começa perde", `q-exemplo-2` "7 e 7: quem joga em segundo copia na outra
  pilha"); "Três jeitos" (`q-tras` "perdedoras: 0, 4, 8, 12, 16", `q-completa` "Lia tira 1, 2 ou 3 → você tira 3, 2 ou
  1", `q-resto` "17 = 4 × 4 + 1: tire 1", `q-cuidado` "tirar 3 deixa 14: a Lia tira 2 e deixa 12"); "Variações"
  (`q-var-ultimo-perde` "último perde: deixe 1, 5, 9, 13, 17", `q-var-vinte` "20 = 4 × 5: quem começa perde");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 2): `vence_palitos(n, m, ultimo_ganha) -> bool` (de 0 a n, guardando num `Vec`),
`lances_vencedores(n, m, ultimo_ganha) -> Vec<usize>`; `vence_pilhas(a, b) -> bool` (duas pilhas, tira quantas quiser de
uma); `jogadas_possiveis(pilhas) -> BTreeSet<usize>` (todas as durações de partida, por busca em profundidade sobre as
divisões); `vence_dobro(n, limite) -> bool` e `primeiras_vencedoras(n)` (a primeira jogada vai de 1 a n − 1);
`vence_circulos(circulados, n) -> bool` (busca com `BTreeMap`; `perde(conjunto)` olha os trios de `combinacoes(conjunto,
3)`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-4-vezes-4 / r-16-menos-4 / r-12-menos-4 | num | — | 16 / 12 / 8 | `Conta`; aparecem nas falas | — |
| ex-perdedora | ME (`Alts`) | 1 a 4 | "15" | `valor` = a única alternativa com `!vence_palitos(x, 4, true)` (o teste confere que é uma só); método 3 × 5 | "12" e "16" (múltiplos de 4: e-divide-pelo-maior-lance); "14", "18" (sem erro) |
| ex-primeira | num | 26; 1 a 4 | 1 | `lances_vencedores(26, 4, true) == [1]`; método 26 − 25 | 4 = o máximo (e-tira-o-maximo); 2 = 26 − 24 (e-divide-pelo-maior-lance) |
| ex-resposta | num | 25 − 3 = 22 | 2 | `lances_vencedores(22, 4, true) == [2]`; método 5 − 3 | 1 = 4 − 3 (e-divide-pelo-maior-lance) |
| ex-maior-perdedora | num | abaixo de 40; 1 a 4 | 35 | maior n < 40 com `!vence_palitos(n, 4, true)`; método 7 × 5 | 36 = maior múltiplo de 4 (e-divide-pelo-maior-lance) |
| v-trinta | num | 30; 1 a 3 | 2 | `lances_vencedores(30, 3, true) == [2]` | 3 (e-tira-o-maximo) |
| v-ultimo-perde | num | 18; 1 a 3; último perde | 1 | `lances_vencedores(18, 3, false) == [1]` | 2 = `lances_vencedores(18, 3, true)` (e-troca-a-regra) |
| v-vinte | ME | 20; 1 a 3 | "Nenhum lance garante: 20 é múltiplo de 4, e a Lia sempre completa 4" | `lances_vencedores(20, 3, true)` vazia → `confere_gabarito(p, None)`; cada alternativa falha (lance que não leva a perdedora, ou fora de 1 a 3) | "2" = 20 − 18 (e-divide-pelo-maior-lance); "3" (e-tira-o-maximo); "1", "4" (sem erro) |
| v-um-por-vez | ME (`Alts`) | só 1 por vez | "16" | `valor` = a única alternativa com `!vence_palitos(x, 1, true)`; método 8 × 2 | "13", "15", "17", "19" (sem erro) |
| v-qual-maximo | num | perdedoras 0, 7, 14, … | 6 | os M de 1 a 9 cujas perdedoras até 40 são exatamente os múltiplos de 7: só [6] | 7 (e-divide-pelo-maior-lance) |
| v-regra | ME | M | "Múltiplo de M + 1" | cada alternativa é um predicado `fn(n, m) -> bool`; para M de 1 a 6 e n de 0 a 40, só a correta coincide com `!vence_palitos(n, m, true)` (`confere_formulas`) | "Múltiplo de M" (e-divide-pelo-maior-lance); "Um a mais que um múltiplo de M + 1" (e-troca-a-regra: é a regra de quando o último perde, também conferida pela busca); "Ímpar", "Par" (sem erro) |
| sv-vinte-e-sete | num | 27; 1 a 4 | 2 | `lances_vencedores(27, 4, true) == [2]` | 3 = 27 − 24 (e-divide-pelo-maior-lance); 4 (e-tira-o-maximo) |
| s-vinte-e-um | num | 21; 1 a 3 | 1 | `lances_vencedores(21, 3, true) == [1]` | 3 (e-tira-o-maximo) |
| s-simetria | num | 6 e 6; a Lia tira 4 | 4 | de (2, 6), os lances para posição perdedora de `vence_pilhas` são só "tirar 4 da pilha de 6" | 2 = esvaziar a pilha de 2 (e-quebra-a-simetria) |
| s-perdedora | ME (`Alts`) | 1 ou 2 | "12" | `valor` = a única alternativa com `!vence_palitos(x, 2, true)`; método 4 × 3 | "10" e "14" (múltiplos de 2: e-divide-pelo-maior-lance); "11", "13" (sem erro) |
| p-pilhas | num | 9 e 6 | 13 | `jogadas_possiveis(&[9, 6]) == {13}` (todas as partidas têm 13 jogadas); método 15 − 2 | — |
| p-dobro | num | 10 fichas | 2 | `primeiras_vencedoras(10) == [2]` | — |
| p-circulos | num | 1 a 9 | 4 | maior tamanho de subconjunto de 1 a 9 sem trio de soma múltipla de 3 (sobre `combinacoes`); o teste também confere que `vence_circulos(∅, 9)` é falso (quem joga em segundo ganha, como diz a explicação) | — |

Erros: 4 previstos e **19** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 19)`).
Contas da exposição conferidas (montadas com `format!` e procuradas nas falas e no quadro): a lista "0, 4, 8, 12, 16"
(= os n ≤ 17 com `!vence_palitos(n, 3, true)`), "16, 12, 8, 4, 0", "17 = 4 × 4 + 1", "deixa 14" e "deixa 12" (o cuidado:
`vence_palitos(14, 3, true)` é verdadeiro e o lance vencedor de 14 é 2), "13, 14 ou 15" (os lances a partir de 16, todos
vencedores para a Lia) e, no segundo exemplo, `vence_pilhas(7, 7)` falso. No quadro, "deixe 1, 5, 9, 13, 17" (= os n ≤ 17
com `!vence_palitos(n, 3, false)`) e "20 = 4 × 5". `questoes_reais`: `jogadas_possiveis` não enumera 19, 13 e 6 (grande
demais), mas a conta da invariante 38 − 3 = 35 é conferida contra a busca em pilhas pequenas (para toda lista de pilhas
com total até 10, as durações são {total − pilhas}); com 11 moedas e a Ana tirando 2, `vence_dobro(9, 4)` é verdadeiro
(a Beatriz ganha); com 15, `primeiras_vencedoras(15)` não é vazia; com 1 a 25 e ninguém circulado,
`vence_circulos(∅, 25)` é falso (o segundo jogador ganha). Nada disso é citado na aula.

### Aula 2 — `maior-e-menor-possivel`: "Máximos e mínimos: um exemplo e um porquê"
- **topico:** "Máximos e mínimos: construir e provar".
- **plano:** central: para achar o maior (ou o menor) valor possível, faça duas coisas: mostre **um exemplo** que chega
  lá e explique **por que** não dá para passar dele; para deixar uma parte grande, deixe as outras com o mínimo que a
  regra permite. Difícil: ignorar "todas diferentes"; começar do 0 quando a regra pede pelo menos 1; pôr algarismos grandes
  nas casas de menos valor; responder o maior quando se pede o menor; parar no primeiro exemplo que funciona. Chave: o
  par "exemplo + motivo" escrito no quadro, e a pergunta "dá para melhorar?". Pré-requisito: lógica e dedução (bloco 2) e
  cálculo esperto (bloco 1).
- **Revisão:** `r-soma-1-a-5` "Quanto é 1 + 2 + 3 + 4 + 5?" → 15; `r-soma-1-a-6` → 21; `r-25-menos-21` → 4.
- **Âncora:** a Rita vai dividir 25 balas entre 6 crianças. Cada criança ganha pelo menos 1 bala, e todas ganham
  quantidades diferentes. Qual é o maior número de balas que a criança que ganhou mais pode ter?
- **Exposição (no problema-âncora):** (1) **Exemplo (construção):** as outras 5 ficam com o mínimo, 1, 2, 3, 4 e 5:
  1 + 2 + 3 + 4 + 5 = 15; a maior fica com 25 − 15 = 10. (2) **Por que não dá mais (prova):** se a maior tivesse 11, as
  outras 5, diferentes, teriam pelo menos 15: 11 + 15 = 26, e só há 25. (3) **Começar do menor e ajustar:** 1, 2, 3, 4,
  5, 6 somam 21; sobram 25 − 21 = 4; dando as 4 à maior: 6 + 4 = 10. **Cuidado:** a resposta é o par: um exemplo que
  chega a 10 e o motivo de 11 não dar. **Incógnita variada (o outro extremo):** o **menor** número possível para quem
  ganhou mais é 7, com 7 + 6 + 5 + 4 + 2 + 1 = 25; com 6, o total seria no máximo 1 + 2 + 3 + 4 + 5 + 6 = 21.
  **Segundo exemplo:** com os algarismos 1, 2, 3, 4, 5 e 6, cada um uma vez, forme dois números de três algarismos com a
  menor soma: os menores vão nas centenas, os do meio nas dezenas e os maiores nas unidades: 135 + 246 = 381; trocar um
  algarismo grande para uma casa de mais valor só aumenta a soma.
- **Exploração (problema novo: 30 figurinhas para 5 amigos, cada um com pelo menos 1, todos com quantidades
  diferentes):** `ex-minimo-dos-outros` (numérica) "No mínimo, quantas figurinhas os 4 que ganharam menos têm juntos?" →
  10 (método 2); `ex-maior` (numérica) "Qual é o maior número de figurinhas que o que ganhou mais pode ter?" → 20 (método
  1); `ex-sobram` (numérica) "Começando com 1, 2, 3, 4 e 5 figurinhas, quantas das 30 sobram para dar?" → 15 (método 3);
  `ex-menor-maximo` (numérica) "E qual é o menor número que o que ganhou mais pode ter?" → 8 (incógnita variada).
- **Variação:**
  - `v-quarenta` (numérica): 40 balas para 6 crianças, cada uma com pelo menos 1, todas diferentes. Qual é o maior
    número que uma criança pode ter? → 25 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-maior-soma` (numérica): com os algarismos 1, 3, 5 e 7, cada um uma vez, forme dois números de dois algarismos com
    a maior soma possível. Qual é essa soma? → 124 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-quinze` (múltipla escolha): 15 balas para 6 crianças, cada uma com pelo menos 1, todas diferentes. Qual é o maior
    número que uma criança pode ter? → "Nenhum: 6 quantidades diferentes somam pelo menos 21" (alternativas 0, 5, 10, 15 e
    a correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-vinte-e-um` (numérica): 21 balas para 6 crianças, cada uma com pelo menos 1, todas diferentes. Qual é o maior
    número que uma criança pode ter? → 6 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-total` (numérica): 5 amigos dividiram figurinhas, cada um com pelo menos 1 e todos com quantidades diferentes, e o
    que ganhou mais podia ter no máximo 14. Quantas figurinhas havia? → 24 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Dividindo T objetos entre N pessoas, cada uma com pelo menos 1 e todas com quantidades
    diferentes, o maior número que uma pessoa pode ter é" → "T menos a soma de 1 até N − 1" (alternativas "T menos
    (N − 1)", "T menos a soma de 0 até N − 2", "T dividido por N", "A soma de 1 até N" e a correta) [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "máximo ou mínimo = um exemplo que chega lá + o motivo de não dar mais" e "para uma parte ficar
  grande, as outras ficam com o mínimo da regra". `sv-vinte-e-duas` (numérica) "22 balas para 4 crianças, cada uma com
  pelo menos 1, todas diferentes: qual é o maior número que uma pode ter?" → 16.
- **Saída:** `s-maior` (numérica) "35 figurinhas para 7 amigos, cada um com pelo menos 1, todos diferentes: qual é o
  maior número que um pode ter?" → 14; `s-menor-maximo` (numérica) "No mesmo caso, qual é o menor número que o que ganhou
  mais pode ter?" → 8; `s-algarismos` (numérica) "Com 2, 4, 6 e 8, cada um uma vez, forme dois números de dois algarismos
  com a menor soma possível. Qual é essa soma?" → 74.
- **Prática:**
  - `p-rua` (base, numérica): cinco amigos moram numa rua reta, a 0, 30, 50, 120 e 200 metros do começo dela. Eles vão se
    encontrar num ponto da rua. Qual é a menor soma possível das distâncias que eles andam, em metros? → 290;
  - `p-regua` (variação, numérica): uma régua de 6 centímetros não tem marcas. Você quer fazer o menor número de traços,
    contando os das duas pontas, para medir de uma vez, entre dois traços, qualquer comprimento inteiro de 1 a 6
    centímetros. Quantos traços, no mínimo? → 4;
  - `p-pecas` (extensão, numérica): numa caixa há 6 peças: uma azul pequena redonda, uma azul pequena quadrada, uma azul
    grande redonda, uma azul grande quadrada, uma vermelha pequena redonda e uma vermelha pequena quadrada. A Bia pegou
    algumas e disse: "entre as minhas há exatamente 2 vermelhas, 2 grandes e 2 quadradas". No mínimo, quantas peças ela
    pegou? → 4.
- **Erros previstos:** `e-esquece-diferentes` (leitura: ignora "todas diferentes": dá 1 a cada um dos outros, 30 − 4 = 26
  em vez de 20, ou divide igual, 30 ÷ 5 = 6 em vez de 8); `e-comeca-do-zero` (execução: começa os outros do 0, como se
  alguém pudesse ficar sem nada: 30 − 6 = 24); `e-casa-errada` (conceito: põe os algarismos grandes nas casas de menos
  valor: 31 + 21 = 52 em vez de 124); `e-confunde-extremos` (leitura: responde o maior quando se pede o menor: 20 em vez
  de 8); `e-para-no-exemplo` (verificação: mostra um jeito que funciona e não procura um melhor: marcar todo centímetro,
  7 traços em vez de 4).
- **Referências** (lidas pelo planejador; as duas primeiras são da amostra de `maximos-e-minimos`):
  - `ref-obmep-2022-n1-f2-q3` (OBMEP, Nível 1, 2022, fase 2, Q3; "Só a estrutura: pessoas que moram numa rua reta se
    encontram num ponto dela; a soma das distâncias andadas é a menor quando o encontro é na casa do meio") → `p-rua`. Na
    questão, três amigas numa rua de 200 metros (encontro a 80 metros); na aula, cinco amigos e outras posições.
  - `ref-obm-2023-n1-q5` (OBM, Nível 1, 2023, Q5; "Só a estrutura: pontos cujas distâncias entre si devem cobrir todos os
    inteiros de 1 até o número de pares de pontos; o número de pares limita o que dá para medir, e para os casos
    possíveis mostra-se uma construção") → `p-regua`. Na questão, pontos no plano e todos os n; na aula, traços numa régua
    de 6 centímetros.
  - `ref-canguru-2022-e-q17` (Canguru de Matemática Brasil, Nível E, 2022, Q17; "Só a estrutura: figuras com três
    propriedades (cor, tamanho e forma); escolher o menor grupo com exatamente duas figuras de cada propriedade, usando
    figuras que têm mais de uma") → `p-pecas`. É da amostra de `contagem-por-casos-e-conjuntos`, e nenhum plano a cita.
    Na questão, 6 figuras e resposta 3; na aula, outras 6 peças, sem vermelha grande, e resposta 4.
- **Quadro:** "Problema" (`q-ancora-1` "25 balas, 6 crianças: pelo menos 1, todas diferentes", `q-ancora-2` "quem ganhou
  mais: no máximo 10", `q-outro-extremo` "no mínimo 7: 7 + 6 + 5 + 4 + 2 + 1 = 25", `q-exemplo-2` "1 a 6, menor soma:
  135 + 246 = 381"); "Três jeitos" (`q-construcao` "1 + 2 + 3 + 4 + 5 = 15; 25 − 15 = 10", `q-prova` "com 11: 11 + 15 =
  26 > 25", `q-ajuste` "1 a 6 = 21; sobram 4; 6 + 4 = 10", `q-cuidado` "resposta = exemplo que chega lá + motivo de não
  dar mais"); "Variações" (`q-var-quinze` "15 balas: 6 diferentes pedem pelo menos 21", `q-var-vinte-e-um` "21 balas: só
  1, 2, 3, 4, 5, 6"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 3): `distribuicoes(total, n, minimo) -> Vec<Vec<i64>>`, `maior(total, n, minimo)` e
`menor_maximo(total, n)`; `melhor_soma(algarismos, casas, menor: bool)` (todas as `permutacoes`, cortadas em dois números);
`soma_das_distancias(casas, ponto)` (o teste varre os pontos inteiros de 0 a 200); `regua_minima(comprimento)` (o menor
número de traços: as pontas mais `combinacoes` dos pontos internos, até as diferenças cobrirem 1 a `comprimento`);
`pecas_minimas(pecas)` (o menor subconjunto, via `combinacoes`, com exatamente 2 de cada propriedade).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-soma-1-a-5 / r-soma-1-a-6 / r-25-menos-21 | num | — | 15 / 21 / 4 | `Conta`; aparecem nas falas | — |
| ex-minimo-dos-outros | num | 30, 5 | 10 | menor soma das 4 menores entre as `distribuicoes(30, 5, 1)`; método 1 + 2 + 3 + 4 | 6 = 0 + 1 + 2 + 3 (e-comeca-do-zero) |
| ex-maior | num | 30, 5 | 20 | `maior(30, 5, 1)`; método 30 − 10 | 26 = 30 − 4 (e-esquece-diferentes); 24 = `maior(30, 5, 0)` (e-comeca-do-zero) |
| ex-sobram | num | 30; 1 a 5 | 15 | 30 − soma de 1 a 5; o teste confere 5 + 15 = `maior(30, 5, 1)` | — |
| ex-menor-maximo | num | 30, 5 | 8 | `menor_maximo(30, 5)`; método: o menor m com m + (m − 1) + … + (m − 4) ≥ 30 | 6 = 30 ÷ 5 (e-esquece-diferentes); 20 = `maior(30, 5, 1)` (e-confunde-extremos) |
| v-quarenta | num | 40, 6 | 25 | `maior(40, 6, 1)`; método 40 − 15 | 35 = 40 − 5 (e-esquece-diferentes); 30 = `maior(40, 6, 0)` (e-comeca-do-zero) |
| v-maior-soma | num | 1, 3, 5, 7 | 124 | `melhor_soma(&[1, 3, 5, 7], 2, false)`; método (7 + 5) × 10 + 3 + 1 | 52 = (1 + 3) × 10 + 5 + 7 (e-casa-errada) |
| v-quinze | ME | 15, 6 | "Nenhum: 6 quantidades diferentes somam pelo menos 21" | `distribuicoes(15, 6, 1)` vazia → `confere_gabarito(p, None)`; cada alternativa falha | "5" = 15 − (0 + 1 + 2 + 3 + 4) (e-comeca-do-zero); "10" = 15 − 5 (e-esquece-diferentes); "0", "15" (sem erro) |
| v-vinte-e-um | num | 21, 6 | 6 | `maior(21, 6, 1)` (a única distribuição é 1 a 6) | 16 = 21 − 5 (e-esquece-diferentes) |
| v-total | num | 5; máximo 14 | 24 | os T de 5 a 80 com `maior(T, 5, 1) == 14`: só [24]; método 14 + 10 | 18 = 14 + 4 (e-esquece-diferentes); 20 = 14 + 6 (e-comeca-do-zero) |
| v-regra | ME | T, N | "T menos a soma de 1 até N − 1" | cada alternativa é `fn(t, n) -> i64`; para N de 1 a 5 e T de 1 + … + N a 40, só a correta coincide com `maior(T, N, 1)` (`confere_formulas`) | "T menos (N − 1)" (e-esquece-diferentes); "T menos a soma de 0 até N − 2" (e-comeca-do-zero); "T dividido por N", "A soma de 1 até N" (sem erro) |
| sv-vinte-e-duas | num | 22, 4 | 16 | `maior(22, 4, 1)`; método 22 − 6 | 19 = 22 − 3 (e-esquece-diferentes) |
| s-maior | num | 35, 7 | 14 | `maior(35, 7, 1)`; método 35 − 21 | 29 = 35 − 6 (e-esquece-diferentes); 20 = `maior(35, 7, 0)` (e-comeca-do-zero) |
| s-menor-maximo | num | 35, 7 | 8 | `menor_maximo(35, 7)` (a lista 2 a 8) | 5 = 35 ÷ 7 (e-esquece-diferentes); 14 (e-confunde-extremos) |
| s-algarismos | num | 2, 4, 6, 8 | 74 | `melhor_soma(&[2, 4, 6, 8], 2, true)`; método (2 + 4) × 10 + 6 + 8 | 146 = (6 + 8) × 10 + 2 + 4 (e-casa-errada) |
| p-rua | num | 0, 30, 50, 120, 200 | 290 | mínimo de `soma_das_distancias` nos pontos de 0 a 200 (atingido só em 50, a casa do meio) | — |
| p-regua | num | 6 cm | 4 | `regua_minima(6)` = 4 (exemplo 0, 1, 4, 6); com 3 traços há só 3 pares, menos que 6 comprimentos | 7 = um traço por centímetro (e-para-no-exemplo) |
| p-pecas | num | 6 peças | 4 | `pecas_minimas` sobre as 6 peças (todos os subconjuntos via `combinacoes`) | — |

Erros: 5 previstos e **22** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 22)`).
Contas da exposição conferidas: "1 + 2 + 3 + 4 + 5 = 15", "25 − 15 = 10" (= `maior(25, 6, 1)`), "11 + 15 = 26",
"1 + 2 + 3 + 4 + 5 + 6 = 21", "25 − 21 = 4", "6 + 4 = 10", "7 + 6 + 5 + 4 + 2 + 1 = 25" (= a única distribuição de
`distribuicoes(25, 6, 1)` com máximo `menor_maximo(25, 6) == 7`) e "135 + 246 = 381" (= `melhor_soma(&[1, …, 6], 3,
true)`). `questoes_reais`: com casas em 0, 80 e 200, o mínimo de `soma_das_distancias` é 200, no ponto 80 (OBMEP 2022 F2
Q3); nas 6 figuras da Canguru 2022 Q17 (codificadas por escura, grande e redonda), `pecas_minimas` dá 3. Nada disso é
citado na aula. A OBM 2023 Q5 (pontos no plano) não é enumerada.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBM 2013 F3 Q2 | `https://www.obm.org.br/content/uploads/2017/01/3fase_nivel1_2013.pdf` (Problema 2) |
| OBM 2014 F3 Q5 | `https://www.obm.org.br/content/uploads/2017/01/3fase_nivel1_2014.pdf` (Problema 5) |
| OBM 2025 Q3; OBM 2023 Q5 | `onde` das fontes `obm-2025` e `obm-2023` em `curriculo/mapa-curricular.json` |
| OBMEP 2022 F2 Q3 | `onde` da fonte `obmep-2022-f2` (Drive) |
| Canguru 2022 Q17 (figuras: ler como imagem, página 4) | `/mnt/c/Olimpic/provas/Prova+Nível+E+2022.pdf` |

## Paralelismo
Este bloco roda **em paralelo com o bloco 8** (`aulas-contagem-2`), cada um no seu worktree, criados depois do merge da
feature sozinha `aulas-infra-contagem` (passo 0 do bloco 8):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-contagem-2` / `feat/aulas-contagem-2` | `aulas/casos-e-conjuntos.json`, `aulas/torneios-e-pontos.json`, `aulas/casa-dos-pombos.json`, `curriculo/mapa-curricular.json` (só os objetos `contagem-por-casos-e-conjuntos`, `torneios-e-pontuacao` e `casa-dos-pombos`), `crates/olimpic-core/tests/aulas_contagem_2/main.rs`, `.../casos_e_conjuntos.rs`, `.../torneios_e_pontos.rs`, `.../casa_dos_pombos.rs` |
| `../Olimpic-wt/aulas-estrategias` / `feat/aulas-estrategias` | `aulas/jogos-de-estrategia.json`, `aulas/maior-e-menor-possivel.json`, `curriculo/mapa-curricular.json` (só os objetos `jogos-e-estrategias` e `maximos-e-minimos`), `crates/olimpic-core/tests/aulas_estrategias/main.rs`, `.../jogos_de_estrategia.rs`, `.../maior_e_menor_possivel.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha `"aulas_previstas"`
de `jogos-e-estrategias` e de `maximos-e-minimos` (e acrescenta 3 linhas abaixo de cada); entre os dois objetos há 10
linhas intactas. A edição mais próxima do bloco 8 (o objeto `casa-dos-pombos`) fica antes das `evidencias` dele e do
objeto `logica-e-deducao` inteiro. O planejador simulou as duas edições num clone e `git merge-tree --write-tree` saiu 0,
sem conflito, com o JSON válido. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 e 2 são **sequenciais** no mesmo worktree, porque os dois mexem no `main.rs` e no JSON do
mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-contagem-1 (já mergeados) → feat/aulas-infra-contagem (passo 0 do bloco 8, sozinha)
→ feat/aulas-contagem-2 → **feat/aulas-estrategias**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `grep -n "pub fn combinacoes" crates/olimpic-core/tests/comum/aulas.rs` → acha a função;
      `grep -rnE "fn (tuplas|combinacoes|permutacoes)\b" crates/olimpic-core/tests/aulas_estrategias/` → nada.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 27 linhas `ok:` (as 25 do `main` depois do bloco 7 e
      as 2 do bloco), as 2 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_estrategias` → 12 testes passam (6 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 27 aulas.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos percorrem as 27 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 9. Jogos, máximos e mínimos (\`aulas-estrategias\`) | 2 | 2 | \`jogos-de-estrategia\`, \`maior-e-menor-possivel\` |`
      e `| **Total** | 50 | 27 | |`.
- [ ] `git diff --stat main...feat/aulas-estrategias` → só os 6 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-estrategias -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `jogos-e-estrategias` (4) e `maximos-e-minimos` (4); nenhuma outra linha.
- [ ] Depois do merge de `feat/aulas-contagem-2`, no repositório principal:
      `git merge-tree --write-tree main feat/aulas-estrategias` → saída 0, sem conflito. Depois deste merge,
      `validar-aula -- aulas` no `main` → 30 linhas `ok:` e `--progresso` → `| **Total** | 50 | 30 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 2 tabelas de contas; abre as 6 questões citadas (Canguru 2022 Q17 é
      figura: ler como imagem) e confirma a estrutura das `observacao`; compara `p-circulos` com a OBM 2025 Q3, `p-dobro`
      com a OBM 2014 F3 Q5 e `p-pecas` com a Canguru 2022 Q17 (contexto e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Regra da aula conferida por ela mesma (o teste copia "múltiplo de M + 1") | média | Decisão 2: a busca de trás para frente decide; a regra é comparada com a busca |
| Busca de `p-circulos` com 1 a 25 lenta | baixa | Só conjuntos seguros (no máximo 4 circulados) entram na memória: poucos milhares de estados |
| `jogadas_possiveis` com as pilhas da questão real (19, 13, 6) lenta | média | Não se enumera a real; a invariante é conferida em pilhas pequenas (total até 10) |
| `combinacoes` ainda não está em `comum/` | média | Passo 0: espera a feature `aulas-infra-contagem`; o bloco não cria cópia |
| `v-regra` com letras lidas como palavras | baixa | Só consoantes (M, T, N), separadas por espaço; o teste genérico acusa vogal e letra colada |
| "No mínimo"/"no máximo" confundidos pelo aluno | média | Erro `e-confunde-extremos`; os dois extremos lado a lado no quadro (`q-ancora-2` e `q-outro-extremo`) |
| Enunciado parecido demais com a questão real | baixa | Contexto e números trocados (OBM 2013 F3 Q2: 3 jogadoras e 19, 13, 6 → 2 jogadores e 9, 6, pergunta pela duração; OBM 2014 F3 Q5: 11 e 15 → 10; OBM 2025 Q3: 1 a 25 → 1 a 9, pergunta pelo maior número de circulados; OBMEP 2022 F2 Q3: 3 amigas → 5 amigos; OBM 2023 Q5: plano → régua; Canguru 2022 Q17: outras figuras e resposta 4); o crítico compara |
| Conflito no JSON do mapa com o bloco 8 | baixa | Objetos distantes; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("na primeira jogada", "depois de cada rodada", e não "na linha 4"). `fala-fluida` D7 (letra solta) e D8
(`-x²`) são contornadas: as letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente nem sinal de menos
antes de letra.

## Ajuste do orquestrador (antes da execução)

- Já estão em `comum::aulas` (não recriar no bloco): `tuplas`, `combinacoes`, `permutacoes`, `divisores`, `fatoracao`,
  `mdc`, `mmc`, `so_um`, `juntar`, `lista`, `unidos`, `virgulas`, `algarismos`, `soma_dos_algarismos`,
  `falas_da_revisao`, `confere_pecas_da_revisao` e `confere_explicacao`. Se o plano manda criar alguma delas no passo 0
  ou no `main.rs` do bloco, pular e importar de `comum::aulas`. Não alterar `tests/comum/`.
- Quadro 4,4,2,2 em todas as aulas.
- Seguir todas as "Lições dos críticos" de `docs/planos/aulas-lotes.md`, em especial: contexto **e** disposição
  originais (nada de questão oficial com outros números), reação contra cada pergunta ligada, gabarito diferente dos
  dados, mudanças em relação ao plano listadas no commit.
