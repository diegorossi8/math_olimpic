# Plano: aulas-geometria-2

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 11** "Geometria II" (`aulas-geometria-2`): tópicos
`quebra-cabecas-visuais` (2 aulas) e `simetria-e-transformacoes` (1 aula). São 3 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão e a
seção final "Lições dos críticos", que vale inteira aqui). **Modelo de forma:** `docs/planos/aulas-contagem-2.md`.
**API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`, `aulas/LEIA-ME.md` e os moldes
`crates/olimpic-core/tests/aulas_numeros/` e `crates/olimpic-core/tests/aulas_logica/`. **Depende de:** blocos 1 a 9
mergeados no `main` (e da feature sozinha `aulas-infra-contagem`, do passo 0 de `docs/planos/aulas-contagem-2.md`).
**Roda em paralelo com** `aulas-geometria-1` (bloco 10, `docs/planos/aulas-geometria-1.md`), com arquivos disjuntos
(seção "Paralelismo").

## Objetivo
Escrever as 3 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `cobrir-tabuleiros`: decidir se e como um tabuleiro de casas é coberto por peças (dominós, peças retas de 3, peças
  em L), contando casas (área), pintando como xadrez (cores) e contando os jeitos de cobrir uma faixa;
- `pilhas-e-camadas`: numa pilha, achar o que precisa sair antes de pegar uma peça (tudo o que está em cima, direta ou
  indiretamente) e a ordem em que peças coladas umas sobre as outras foram postas;
- `girar-e-espelhar`: o que acontece com as casas numeradas de um quadriculado na meia-volta, no quarto de volta, no
  espelho e na dobra.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- **Figuras desenhadas.** O app não desenha figuras: tabuleiros, pilhas e folhas são descritos em palavras ("um
  tabuleiro de 4 por 6", "a caixa de linhas está apoiada na de botões", "1 a 4 na fileira de cima"). Nada de "veja a
  figura", de peças de formato que só um desenho mostra (pentaminós, nós, labirintos) nem de recorte de figura.
- Contagem de coberturas de tabuleiros grandes (só faixas de 2 por N e tabuleiros de até 12 casas); argumentos de
  coloração com mais de 2 cores ou com números (como o do diamante asteca).
- Ângulos medidos em graus e simetria de figuras planas (eixos de uma letra, de um polígono): a aula 3 trabalha com
  casas de um quadriculado; o quarto de volta e a meia-volta vêm da aula `angulos-numa-volta` (bloco 10).
- Visão espacial, cubos e planificações (bloco 12).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula e tabela de casos | `comum::aulas`: `aula_do_curso`, `perguntas_por_id`, `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos` | `casos()` de cada módulo; os numéricos comuns são `Conta`/`Num`, o resto `Proprio(E)` |
| Alternativas de texto e problema sem solução | `confere_formulas` (texto, dado, erro), `confere_gabarito(p, None)`, `confere_distratores` | `v-regra` das 3 aulas, `v-sem-vizinha` (aula 1), `ex-segundo-adesivo`, `v-ciclo`, `s-segundo`, `p-cartoes` (aula 2), `v-dois-quartos`, `p-painel`, `p-maquinas` (aula 3) |
| Erros | `confere_erros_da_aula`, `erros_com_valor`, `erros_sem_valor` | `erros_do_proprio` de cada módulo; nada de mapear erros à mão |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Ordens de colocação | `comum::aulas::permutacoes` (bloco 1) | Aula 2: todas as ordens de colagem dos adesivos e cartões, filtradas pelas regras "X cobre Y" |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `tests/aulas_geometria_2/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Paridade e cores | aula `paridade` (bloco 5) | Pré-requisito citado no `plano` da aula 1 (o argumento de cor é de par e ímpar) |
| Quarto de volta e meia-volta | aula `angulos-numa-volta` (bloco 10) | Pré-requisito citado no `plano` da aula 3 |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 9 referências, todas lidas pelo planejador; nenhuma citada por outro plano `docs/planos/aulas-*.md` |

## Decisões
1. **Ids.** `cobrir-tabuleiros` e `pilhas-e-camadas` (tópico `quebra-cabecas-visuais`, nessa ordem) e
   `girar-e-espelhar` (tópico `simetria-e-transformacoes`).
2. **Sem feature de infraestrutura.** Nenhum auxiliar deste bloco é usado pelo bloco 10, que roda em paralelo, nem por
   duas aulas deste bloco: o `main.rs` só liga os módulos. Cada aula tem os seus: tabuleiros como conjuntos de casas
   (aula 1), pilhas como listas de apoios (aula 2) e folhas como matrizes de números (aula 3). De `comum/` o bloco usa
   só o que já existe (`permutacoes`).
3. **Coberturas por busca, até onde é barato.** `jeitos(casas, pecas)` cobre sempre a primeira casa livre (em ordem
   de linha e coluna) com cada peça que caiba e conta as coberturas completas; `alguma(casas, pecas)` para na primeira.
   Contagem de jeitos só em faixas de 2 por N (N ≤ 6), na fileira de 10 e em tabuleiros de até 24 casas sem solução;
   tabuleiros maiores (6 por 7, 8 por 8, 4 por 9) usam `alguma` e contam as peças da cobertura achada. A cor de uma
   casa é escura quando linha + coluna é par (contando de 0): os cantos (0, 0) são escuros.
4. **Mínimo de uma pilha por subconjuntos.** A força bruta da aula 2 percorre, por máscara de bits, todos os
   subconjuntos S das outras peças (no máximo 2^15, na pirâmide de copos, contando só os copos de cima da fileira de
   baixo) e fica com o menor S que dá para tirar (quem está apoiado em alguém de S também está em S) e que deixa a peça
   pedida sem nada em cima. O segundo caminho é o método da aula: subir pelos apoios (`acima`, um ponto fixo).
5. **Folhas como matrizes.** Na aula 3, a folha de L linhas e C colunas é `Vec<Vec<i64>>` numerada linha por linha;
   `meia_volta`, `espelho_lados` (esquerda e direita), `espelho_cima` (cima e baixo) e `quarto_horario` devolvem a nova
   matriz; `no_lugar(antes, depois, x)` diz que número ficou na casa onde estava `x`. A dobra é uma simulação de
   camadas (cada casa dobrada vai para a posição espelhada pela linha da dobra), e as máquinas giram uma matriz de 2 por
   2 com a mesma `quarto_horario`. O segundo caminho é a regra da aula (`L × C + 1 − K`, linha e coluna trocadas).
6. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 50 (`p-dobra`); nenhuma alternativa precisa
   do ponto do milhar.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-geometria-2`).** A mesma do passo 0 de
   `docs/planos/aulas-geometria-1.md` (blocos 1 a 9 no `main`, 30 aulas) e mais:
   ```
   grep -n "pub fn permutacoes" crates/olimpic-core/tests/comum/aulas.rs
   grep -rnE "fn (jeitos|alguma|cores|acima|meia_volta|quarto_horario|no_lugar)\b" crates/olimpic-core/tests/
   ```
   O 1º acha a função; o 2º não acha nada (se achar em `comum/`, este bloco usa a de lá; se achar na pasta de outro
   bloco, o orquestrador extrai antes, numa feature sozinha).
   — arquivos: nenhum neste bloco — teste: os comandos.

1. **Aula `cobrir-tabuleiros`** (seção "Aula 1"). Escrever `aulas/cobrir-tabuleiros.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `quebra-cabecas-visuais`, trocar `"aulas_previstas": 2` por
   `"aulas_previstas": 2,` seguido de `"aulas": [`, `"cobrir-tabuleiros"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `soma-e-diferenca` (a lista ganha `"pilhas-e-camadas"` no passo 2). Criar
   `crates/olimpic-core/tests/aulas_geometria_2/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod comum;` e
   `mod cobrir_tabuleiros;`) e `crates/olimpic-core/tests/aulas_geometria_2/cobrir_tabuleiros.rs` com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e
   `questoes_reais`.
   — arquivos: `aulas/cobrir-tabuleiros.json`, `curriculo/mapa-curricular.json`, `.../aulas_geometria_2/main.rs`,
   `.../aulas_geometria_2/cobrir_tabuleiros.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_2 cobrir_tabuleiros`. Se o gabarito de `ex-escuras` for 12
   (metade de 25, para baixo), `cores(tabuleiro(5, 5, &[]))` dá (13, 12) e o teste falha. `cargo test -p olimpic-core
   --test curriculo` falha se o id não entrar no mapa.

2. **Aula `pilhas-e-camadas`** (seção "Aula 2"). Escrever `aulas/pilhas-e-camadas.json`; acrescentar
   `"pilhas-e-camadas"` à lista `aulas` de `quebra-cabecas-visuais`, depois de `"cobrir-tabuleiros"`. Acrescentar
   `mod pilhas_e_camadas;` ao `main.rs` e criar `.../pilhas_e_camadas.rs` com os 6 testes.
   — arquivos: `aulas/pilhas-e-camadas.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../pilhas_e_camadas.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_2 pilhas_e_camadas`. Se o gabarito de `ex-banana` for 2
   (só os caixotes que encostam nele), o menor subconjunto removível da decisão 4 tem 6 caixotes e o teste falha.

3. **Aula `girar-e-espelhar`** (seção "Aula 3"). Escrever `aulas/girar-e-espelhar.json`. No objeto
   `simetria-e-transformacoes` do mapa, a mesma troca de `"aulas_previstas": 1` (sem vírgula hoje), com
   `"girar-e-espelhar"`. Acrescentar `mod girar_e_espelhar;` ao `main.rs` e criar `.../girar_e_espelhar.rs` com os 6
   testes.
   — arquivos: `aulas/girar-e-espelhar.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../girar_e_espelhar.rs`
   — teste: `cargo test -p olimpic-core --test aulas_geometria_2 girar_e_espelhar`. Se o gabarito de `ex-sete` for 9 (só
   o espelho esquerda e direita), `no_lugar(f, meia_volta(&f), 7)` na folha 5 por 5 dá 19 e o teste falha.

4. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 8 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-geometria-2`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre as
   33 aulas do worktree).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md`: até 100 caracteres, falando com "você", nomes de pessoas (nunca letras como nomes), contagens narradas
sem ambiguidade ("a segunda fileira", "o terceiro cartão colado"). Letras que valem números só nas `v-regra`, e as
máquinas G e C de `p-maquinas`, consoantes separadas por espaço ou vírgula. Fala de transição não entrega a resposta do
item seguinte. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e justifica no commit.

### Aula 1 — `cobrir-tabuleiros`: "Cobrir tabuleiros: contar casas e pintar como xadrez"
- **topico:** "Quebra-cabeças visuais: cobrir tabuleiros com peças".
- **plano:** central: para cobrir um tabuleiro sem sobrar casa e sem sobrepor peças, o número de casas tem de ser o das
  peças juntas (área); pintando o tabuleiro como xadrez, cada dominó cobre uma casa clara e uma escura, então as duas
  cores têm de dar o mesmo número. Difícil: achar que basta a área dar certo; achar que as cores sempre dão meio a meio;
  esquecer as casas já tiradas ou cobertas; responder casas quando a pergunta é peças ou jeitos. Chave: contar as casas,
  pintar como xadrez e contar cada cor antes de tentar; para contar jeitos, decidir a peça da primeira casa e separar em
  casos. Pré-requisito: aula `paridade` (bloco 5) e área de retângulo.
- **Revisão:** `r-4-vezes-6` "Quanto é 4 × 6?" → 24; `r-6-por-2` → 3; `r-3-mais-2` → 5. Fala final: "Essas contas
  aparecem já, já, num tabuleiro."
- **Âncora:** um tabuleiro de 4 por 6 casas vai ser coberto com dominós, peças de 2 casas vizinhas, sem sobrar casa e
  sem sobrepor. Quantos dominós são precisos? (Escreve no quadro; diz que vai resolver de três jeitos.)
- **Exposição (no problema-âncora):** (1) **Área:** 4 × 6 = 24 casas; cada dominó cobre 2: 24 ÷ 2 = 12. (2) **Por
  fileiras:** numa fileira de 6 cabem 6 ÷ 2 = 3 dominós deitados; 4 fileiras: 4 × 3 = 12. (3) **Cores:** pintando como
  xadrez, ficam 12 escuras e 12 claras; cada dominó cobre uma de cada cor: 12 dominós. **Cuidado:** a área dar certo não
  basta. **Incógnita variada (quando não dá):** no tabuleiro de 4 por 4 sem dois cantos opostos, sobram 16 − 2 = 14
  casas, e 14 ÷ 2 = 7 pela área; mas os dois cantos opostos têm a mesma cor: sobram 8 − 2 = 6 escuras e 8 claras, e 7
  dominós precisariam de 7 de cada. Não dá. **Segundo exemplo (contar jeitos):** numa faixa de 2 por 4, a primeira
  coluna leva um dominó em pé (sobra uma faixa de 2 por 3, que tem 3 jeitos) ou dois deitados (sobra uma de 2 por 2, com
  2 jeitos): 3 + 2 = 5 jeitos.
- **Exploração (problemas novos):** `ex-dominos` (numérica) "Quantos dominós cobrem um tabuleiro de 6 por 7?" → 21
  (método 1); `ex-escuras` (numérica) "Num tabuleiro de 5 por 5 pintado como xadrez, com os cantos escuros, quantas casas
  são escuras?" → 13 (método 3); `ex-sem-cantos` (numérica) "Do tabuleiro de 6 por 6, com os cantos escuros, tiram-se
  dois cantos opostos. Quantas casas escuras sobram?" → 16 (incógnita variada); `ex-maneiras` (numérica) "De quantos
  jeitos dá para cobrir uma faixa de 2 por 5 com dominós?" → 8 (segundo exemplo).
- **Variação:**
  - `v-oito` (numérica): quantos dominós cobrem um tabuleiro de 8 por 8? → 32 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-pecas-em-l` (numérica): peças em L de 3 casas (duas lado a lado e uma em cima de uma delas) cobrem uma faixa de 2
    por 6. Quantas peças são precisas? → 4 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-sem-vizinha` (múltipla escolha): do tabuleiro de 5 por 5, com os cantos escuros, tira-se a casa ao lado de um
    canto. Quantos dominós cobrem o resto? → "Nenhum número: sobram 13 casas escuras e 11 claras" (alternativas a
    correta, "12", "24", "11", "13") [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-uma-fileira` (numérica): uma faixa tem uma fileira só, de 10 casas. De quantos jeitos dá para cobri-la com
    dominós? → 1 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-fileiras` (numérica): um tabuleiro de 3 fileiras iguais foi coberto por 12 dominós. Quantas casas tem cada
    fileira? → 8 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Um tabuleiro de M por N casas, com M × N par, foi coberto por dominós. O número de
    dominós é" → "M × N ÷ 2" (alternativas a correta, "M × N", "M + N", "(M + N) ÷ 2", "M × N ÷ 4") [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "peças = casas ÷ casas de cada peça" e "dominó: 1 escura e 1 clara; cores diferentes, não dá".
  `sv-sete-por-quatro` (numérica) "Quantos dominós cobrem um tabuleiro de 7 por 4?" → 14.
- **Saída:** `s-tres-por-dez` (numérica) "Quantos dominós cobrem um tabuleiro de 3 por 10?" → 15; `s-escuras` (numérica)
  "Num tabuleiro de 7 por 7 pintado como xadrez, com os cantos escuros, quantas casas são escuras?" → 25; `s-maneiras`
  (numérica) "De quantos jeitos dá para cobrir uma faixa de 2 por 6 com dominós?" → 13.
- **Prática:**
  - `p-faltam` (base, numérica): um tabuleiro de 4 por 9 vai ser coberto com peças retas de 3 casas, deitadas ou em pé.
    Já foram colocadas 5 peças, e dá para completar a cobertura. Quantas peças ainda faltam? → 7;
  - `p-pares` (variação, numérica): os números de 1 a 12 estão numa tabela de 3 fileiras de 4: 1 a 4 na de cima, 5 a 8
    na do meio e 9 a 12 na de baixo. Você vai separar os 12 números em 6 pares, cada par com dois números vizinhos na
    tabela (lado a lado ou um em cima do outro). O 1 já está com o 5, e o 7 com o 11. Com que número fica o 9? → 10;
  - `p-quadrados-e-triangulos` (extensão, numérica): você tem 14 peças: umas são quadradas, do tamanho de uma casa, e as
    outras são triângulos, metade de uma casa cortada na diagonal. Usando todas, sem sobrar e sem sobrepor, você cobre um
    tabuleiro de 2 por 5 casas. Quantos triângulos há? → 8.
- **Erros previstos:** `e-outra-quantidade` (leitura: responde casas quando a pergunta é peças, ou peças quando é jeitos:
  42 em vez de 21; reação "Releia o que a pergunta pede: peças, casas ou jeitos de cobrir?"); `e-so-area` (conceito: acha
  que basta a área dar certo: 12 dominós num tabuleiro sem cobertura; reação "A área pode dar certo e mesmo assim não
  caber: confira as cores do xadrez."); `e-metade-das-casas` (conceito: acha que as cores sempre dão meio a meio: 12 em
  vez de 13; reação "As cores nem sempre dão meio a meio: conte cada cor, olhando os cantos."); `e-esquece-ocupadas`
  (execução: esquece as casas já tiradas ou ocupadas: 18 em vez de 16; reação "Antes de contar, risque o que já foi
  tirado ou já está ocupado.").
- **Referências** (lidas pelo planejador; as três da amostra de `quebra-cabecas-visuais`):
  - `ref-obm-2023-n1-q2` (OBM, Nível 1, 2023, Q2; "Só a estrutura: tabuleiro de 6 por 9 coberto por peças retas de 3
    casas, com algumas já colocadas; quantas peças faltam, a posição forçada de uma peça e as maneiras de completar") →
    `p-faltam`. Na questão, 6 por 9 e 6 peças colocadas; na aula, 4 por 9, 5 peças e só o item de quantas faltam.
  - `ref-opm-2022-q6` (OPM, Categoria do 6º ano, 2022, Q6; "Só a estrutura: os números de uma tabela formam pares com
    diferença 1 ou 10, que são dominós na tabela; pintada como xadrez, com alguns pares fixados, acha-se o par forçado
    ou prova-se que é impossível") → `p-pares`. Na questão, 1 a 60 numa tabela de 6 por 10; na aula, 1 a 12 numa de 3
    por 4, com só um par forçado.
  - `ref-obmep-2023-n1-q9` (OBMEP, Nível 1, 2023, fase 1, Q9; "Só a estrutura: peças quadradas e triangulares, dois
    triângulos formando um quadrado, cobrem um tabuleiro usando todas; a área do tabuleiro, em quadrados, tem de ser a
    das peças") → `p-quadrados-e-triangulos`. Na questão, 8 quadrados e 9 triângulos e escolhe-se o tabuleiro; na aula, o
    tabuleiro é dado e pergunta-se quantos triângulos.
- **Quadro:** "Problema" (`q-ancora-1` "4 por 6 com dominós: quantos?", `q-ancora-2` "12 dominós", `q-sem-cantos` "4
  por 4 sem cantos opostos: 6 escuras e 8 claras", `q-exemplo-2` "2 por 4: 3 + 2 = 5 jeitos"); "Três jeitos"
  (`q-area` "4 × 6 = 24; 24 ÷ 2 = 12", `q-fileiras` "6 ÷ 2 = 3 por fileira; 4 × 3 = 12", `q-cores` "12 escuras e 12
  claras: 1 de cada por dominó", `q-cuidado` "área certa não basta: veja as cores"); "Variações" (`q-var-vizinha` "5 por
  5 sem a vizinha do canto: 13 e 11", `q-var-l` "peças em L: 12 ÷ 3 = 4"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 3): `tabuleiro(l, c, tirar: &[(i32, i32)]) -> BTreeSet<(i32, i32)>`, `cores(&casas) ->
(i64, i64)` (escuras, claras), as listas de orientações `DOMINO`, `RETA3` e `ELE3` (as 4 posições do L de 3 casas),
`jeitos(&casas, pecas) -> u64` e `alguma(&casas, pecas) -> Option<Vec<Vec<(i32, i32)>>>`. Em `p-faltam`, o teste põe 5
peças concretas (as 3 deitadas da fileira de cima e 2 deitadas no começo da segunda) e acha com `alguma` uma cobertura
do resto com 7 peças. Em `p-pares`, `pareamentos(&casas, fixos)` lista as coberturas por dominós da tabela de 3 por 4
que contêm os pares fixados; há uma só, e nela o 9 está com o 10. Em `p-quadrados-e-triangulos`, a força bruta varre
q de 0 a 14 com q + t = 14 e 2 × q + t = 2 × 10 (meias casas); o segundo caminho é "t triângulos fazem t ÷ 2 casas".

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-4-vezes-6 / r-6-por-2 / r-3-mais-2 | num | — | 24 / 3 / 5 | `Conta`; as três aparecem nas falas | — |
| ex-dominos | num | 6 por 7 | 21 | peças de `alguma(tabuleiro(6, 7), DOMINO)`; método 42 ÷ 2 | 42 = as casas (e-outra-quantidade) |
| ex-escuras | num | 5 por 5 | 13 | `cores(tabuleiro(5, 5)).0`; método 3 fileiras de 3 e 2 de 2: 9 + 4 | 12 = 25 ÷ 2, para baixo (e-metade-das-casas) |
| ex-sem-cantos | num | 6 por 6 sem (0, 0) e (5, 5) | 16 | `cores(..).0`; método 18 − 2 | 18 = as escuras do 6 por 6 inteiro (e-esquece-ocupadas); 17 = 34 ÷ 2 (e-metade-das-casas) |
| ex-maneiras | num | 2 por 5 | 8 | `jeitos(tabuleiro(2, 5), DOMINO)`; método 5 + 3 (2 por 4 e 2 por 3) | 5 = os dominós de uma cobertura (e-outra-quantidade) |
| v-oito | num | 8 por 8 | 32 | peças de `alguma(tabuleiro(8, 8), DOMINO)`; método 64 ÷ 2 | 64 = as casas (e-outra-quantidade) |
| v-pecas-em-l | num | 2 por 6, L de 3 | 4 | peças de `alguma(tabuleiro(2, 6), ELE3)` (e `jeitos > 0`); método 12 ÷ 3 | 12 = as casas (e-outra-quantidade) |
| v-sem-vizinha | ME | 5 por 5 sem (0, 1) | "Nenhum número: sobram 13 casas escuras e 11 claras" | `jeitos(.., DOMINO) == 0` → `confere_gabarito(p, None)`; `confere_distratores` (nenhum número de dominós cobre) | "12" = 24 ÷ 2 (e-so-area); "24" = as casas (e-outra-quantidade); "11", "13" (sem erro) |
| v-uma-fileira | num | 1 por 10 | 1 | `jeitos(tabuleiro(1, 10), DOMINO)` | 5 = os dominós (e-outra-quantidade) |
| v-fileiras | num | 3 fileiras; 12 dominós | 8 | os c de 1 a 30 com `alguma(tabuleiro(3, c), DOMINO)` de 12 peças: só [8]; método 12 × 2 ÷ 3 | 4 = 12 ÷ 3, dominós por fileira (e-outra-quantidade) |
| v-regra | ME | M, N | "M × N ÷ 2" | closures `fn(m, n) -> f64` contra as peças de `alguma(tabuleiro(m, n), DOMINO)` para m, n de 1 a 6 com m × n par; só a correta acerta todos (`confere_formulas`) | "M × N" (e-outra-quantidade); "M + N", "(M + N) ÷ 2", "M × N ÷ 4" (sem erro) |
| sv-sete-por-quatro | num | 7 por 4 | 14 | peças de `alguma`; método 28 ÷ 2 | 28 = as casas (e-outra-quantidade) |
| s-tres-por-dez | num | 3 por 10 | 15 | peças de `alguma`; método 30 ÷ 2 | 30 = as casas (e-outra-quantidade) |
| s-escuras | num | 7 por 7 | 25 | `cores(tabuleiro(7, 7)).0`; método 16 + 9 | 24 = 49 ÷ 2, para baixo (e-metade-das-casas) |
| s-maneiras | num | 2 por 6 | 13 | `jeitos(tabuleiro(2, 6), DOMINO)`; método 8 + 5 | 6 = os dominós (e-outra-quantidade) |
| p-faltam | num | 4 por 9; retas de 3; 5 colocadas | 7 | `alguma` cobre o resto com 7 peças; método (36 − 15) ÷ 3 | 12 = 36 ÷ 3, sem descontar as 5 (e-esquece-ocupadas); 21 = as casas livres (e-outra-quantidade) |
| p-pares | num | 1 a 12 em 3 por 4; {1, 5} e {7, 11} | 10 | `pareamentos` com os dois pares fixos: um só, com {9, 10}; método: os vizinhos do 9 são 5 (ocupado) e 10 | 5 = o vizinho já ocupado (e-esquece-ocupadas) |
| p-quadrados-e-triangulos | num | 2 por 5; 14 peças | 8 | a varredura dá só (q, t) = (6, 8); método (14 − 10) × 2 | 6 = os quadrados (e-outra-quantidade) |

Erros: 4 previstos e **20** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 20)`).
Contas da exposição conferidas (montadas com `format!` a partir de `tabuleiro`, `cores` e `jeitos`): "4 × 6 = 24",
"24 ÷ 2 = 12" (= peças de `alguma(tabuleiro(4, 6))`), "6 ÷ 2 = 3", "4 × 3 = 12", "12 escuras e 12 claras"
(= `cores(tabuleiro(4, 6))`), "16 − 2 = 14", "14 ÷ 2 = 7", "8 − 2 = 6" (com `cores(tabuleiro(4, 4, cantos opostos)) ==
(6, 8)` e `jeitos == 0`) e "3 + 2 = 5" (= `jeitos(2 por 3)`, `jeitos(2 por 2)` e `jeitos(2 por 4)`). `questoes_reais`:
o tabuleiro de 6 por 9 tem 18 peças retas e, com 6 colocadas, faltam 12 (OBM 2023 Q2), e com 8 quadrados e 9 triângulos
a área é 8 + 9 ÷ 2 = 12,5 casas (OBMEP 2023 Q9), sem citar nada disso na aula.

### Aula 2 — `pilhas-e-camadas`: "Pilhas e camadas: o que está por cima"
- **topico:** "Quebra-cabeças visuais: pilhas, camadas e ordem de colocação".
- **plano:** central: numa pilha, uma peça só sai quando nada está apoiado nela; para pegar uma peça, é preciso tirar
  tudo o que está apoiado nela, e tudo o que está apoiado nessas, até o topo. Peças coladas umas sobre as outras foram
  postas na ordem inversa da que se tira: a de baixo de todas foi a primeira. Difícil: tirar só as que encostam; contar a
  própria peça; tirar peças que não estão no caminho; contar a ordem de cima para baixo. Chave: subir pelos apoios e
  listar cada peça uma vez; tirar camada por camada só o que está no caminho. Pré-requisito: aulas `tabelas-e-ordens`
  (bloco 2) e `listagem-organizada` (bloco 7).
- **Revisão:** `r-8-menos-1` → 7; `r-1-mais-2` → 3; `r-4-menos-3-mais-1` "Quanto é 4 − 3 + 1?" → 2. Fala final: "Essas
  contas aparecem já, já, num armário de caixas."
- **Âncora:** num armário há 8 caixas. A de botões e a de tesouras estão no chão. A de linhas e a de agulhas estão
  apoiadas na de botões; a de tecidos, na de linhas e na de agulhas; a de fitas, na de agulhas; a de lãs, na de fitas; a
  de colas, na de tesouras. Quantas caixas, no mínimo, você precisa tirar antes de abrir a de botões?
- **Exposição (no problema-âncora):** (1) **Subir pelos apoios:** na de botões se apoiam a de linhas e a de agulhas, 2;
  nelas, a de tecidos e a de fitas, mais 2; na de fitas, a de lãs, mais 1: 2 + 2 + 1 = 5. (2) **Camada por camada:**
  primeiro saem as que estão livres e no caminho, tecidos e lãs; depois linhas e fitas; por fim agulhas: 5 caixas. (3)
  **Pelo que fica:** das 8 caixas, sem a de botões, sobram 8 − 1 = 7; a de tesouras e a de colas não estão em cima dela:
  1 + 2 = 3 caixas não saem, e 8 − 3 = 5. **Cuidado:** não basta tirar as 2 que encostam na de botões: a de tecidos se
  apoia nas duas. **Incógnita variada (o outro extremo):** que caixas dá para tirar já, sem mexer em nenhuma outra? As
  que não têm nada em cima: tecidos, lãs e colas, 3 caixas. **Segundo exemplo (ordem de colagem):** 4 cartões foram
  colados um por vez: o verde cobre o azul e o amarelo; o amarelo cobre o azul; o vermelho cobre o verde. A ordem foi
  azul, amarelo, verde e vermelho; o terceiro colado, o verde, é o segundo de cima para baixo: 4 − 3 + 1 = 2.
- **Exploração (problema novo: numa feira, 10 caixotes. Maçã, banana e coco estão no chão; pera está apoiado em maçã; uva,
  em maçã e banana; kiwi, em banana e coco; manga, em pera e uva; figo, em uva e kiwi; limão, em manga e figo; caju, em
  kiwi):** `ex-banana` (numérica) "Quantos caixotes, no mínimo, você tira antes de pegar o de banana?" → 6 (método 1);
  `ex-livres` (numérica) "Quantos caixotes dá para tirar já, sem mexer em nenhum outro?" → 2 (método 2); `ex-ficam-coco`
  (numérica) "Para pegar o de coco, quantos caixotes não precisam sair do lugar, sem contar o de coco?" → 5 (método 3);
  `ex-segundo-adesivo` (múltipla escolha) "Cinco adesivos foram colados um por vez: a lua cobre a estrela; a nuvem cobre
  a estrela e a lua; o sol cobre a lua e a nuvem; o raio cobre o sol. Qual foi o segundo adesivo colado?" → "A lua"
  (alternativas "A lua", "O sol", "A estrela", "A nuvem", "Não dá para saber") (segundo exemplo).
- **Variação:**
  - `v-tres-caixas` (numérica): a caixa azul e a branca estão no chão; a vermelha está apoiada na azul; a verde, na azul
    e na branca; a preta, na vermelha e na verde; a roxa, na branca. Quantas caixas, no mínimo, saem antes de abrir a
    azul? → 3 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-ordens` (numérica): quatro adesivos foram colados um por vez: o raio cobre a lua e a estrela, e a nuvem cobre a
    estrela; nenhum outro toca outro. Em quantas ordens diferentes eles podem ter sido colados? → 5 [nao_padrao;
    contraste; um_problema_muitas_variacoes];
  - `v-ciclo` (múltipla escolha): três cartões: o azul cobre o verde, o verde cobre o roxo e o roxo cobre o azul. Qual
    foi colado primeiro? → "Nenhum: as coberturas dão uma volta" (alternativas a correta, "O azul", "O verde", "O roxo",
    "Qualquer um dos três") [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-pratos` (numérica): 7 pratos estão empilhados, um sobre o outro. Quantos você tira antes de pegar o de baixo? → 6
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-nono-prato` (numérica): numa pilha de 9 pratos, o azul foi o terceiro a ser posto. Ao desempilhar, ele é o
    quanto a sair? → 7 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa pilha de P pratos, o prato que foi o K-ésimo a ser posto sai, ao desempilhar,
    no lugar" → "P − K + 1" (alternativas a correta, "K", "P − K", "P + K", "P − K − 1") [generalizacao;
    generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "para pegar: tudo o que está em cima, subindo pelos apoios" e "a ordem de pôr é a inversa da de
  tirar". `sv-latas` (numérica) "Seis latas formam uma pirâmide: 3 embaixo, 2 no meio e 1 em cima, cada uma apoiada em
  duas de baixo. Quantas latas você tira antes de pegar a do meio da fileira de baixo?" → 3.
- **Saída:** `s-roupas` (numérica) "Sapatos e roupas estão no chão; bonés, em sapatos; meias, em sapatos e roupas;
  luvas, em roupas; cintos, em bonés e meias; chapéus, em cintos. Quantas caixas, no mínimo, saem antes de abrir a de
  roupas?" → 4; `s-livres` (numérica) "Nessa pilha, quantas caixas dá para tirar já, sem mexer em nenhuma outra?" → 2;
  `s-segundo` (múltipla escolha) "Quatro adesivos foram colados um por vez: o peixe cobre o barco; a âncora cobre o
  barco e o peixe; a gaivota cobre o peixe e a âncora. Qual foi o segundo colado?" → "O peixe" (alternativas "O peixe",
  "A âncora", "O barco", "A gaivota", "Não dá para saber").
- **Prática:**
  - `p-copos` (base, numérica): numa festa, 21 copos formam uma pirâmide de 6 fileiras: 6 embaixo, depois 5, 4, 3, 2 e
    1, cada copo apoiado em dois da fileira de baixo. Quantos copos você tira antes de pegar o segundo da fileira de
    baixo, contando da esquerda? → 9;
  - `p-galpao` (variação, numérica): num galpão, as caixas de ferramentas, tintas, pregos e parafusos estão no chão; a
    de lonas está apoiada nas de ferramentas e tintas; a de cordas, nas de tintas e pregos; a de telhas, na de
    parafusos; a de baldes, na de lonas; a de vassouras, nas de cordas e telhas; a de escadas, nas de baldes e vassouras.
    Quantas caixas, no mínimo, saem antes de abrir a de tintas? → 5;
  - `p-cartoes` (extensão, múltipla escolha): seis cartões foram colados um por vez. O rosa cobre o cinza; o vinho cobre
    o bege; o cinza cobre o branco; o lilás cobre o rosa e o branco; o bege cobre o lilás e o cinza. Qual foi o quarto
    cartão colado? → "O lilás" (alternativas "O lilás", "O rosa", "O bege", "O cinza", "Não dá para saber").
- **Erros previstos:** `e-so-de-cima` (conceito: tira só as peças que encostam na pedida: 2 em vez de 6; reação "Não
  basta tirar as que encostam: o que está em cima delas também sai."); `e-conta-a-propria` (execução: conta a peça pedida
  junto com as que saem antes: 7 em vez de 6; reação "A peça que você quer não entra na conta das que saem antes dela.");
  `e-mesma-ordem` (conceito: acha que se tira na mesma ordem em que se pôs, ou conta a ordem de cima para baixo: "O sol"
  em vez de "A lua"; reação "Quem foi posto por último sai primeiro: a ordem de tirar é a inversa."); `e-tira-tudo`
  (estratégia: tira também as peças que não estão no caminho: 9 em vez de 6; reação "Só sai o que está em cima, no
  caminho: as outras ficam no lugar.").
- **Referências** (lidas pelo planejador; a 2ª e a 3ª são da amostra de `quebra-cabecas-visuais`):
  - `ref-obmep-2023-n1-q1` (OBMEP, Nível 1, 2023, fase 1, Q1; "Só a estrutura: pirâmide de latas, cada uma apoiada em
    duas de baixo; para pegar uma lata da fileira de baixo, tiram-se todas as que se apoiam nela, direta ou
    indiretamente") → `p-copos`. Na questão, 5 fileiras e a quarta lata de baixo (resposta 7); na aula, copos, 6
    fileiras e a segunda de baixo.
  - `ref-canguru-2022-e-q4` (Canguru de Matemática Brasil, Nível E, 2022, Q4; "Só a estrutura: caixas empilhadas, algumas
    apoiadas em duas; o menor número de caixas a tirar antes de abrir uma caixa de baixo") → `p-galpao`. Na questão, a
    figura de uma pilha de caixas de brinquedos; na aula, a pilha é dada só pelos apoios, com outras caixas e outro
    arranjo.
  - `ref-obmep-2023-n1-q4` (OBMEP, Nível 1, 2023, fase 1, Q4; "Só a estrutura: cartões iguais colados um por vez, uns
    cobrindo partes dos outros; pela ordem de quem cobre quem, acha-se o cartão colado numa certa posição") →
    `p-cartoes`. Na questão, 5 triângulos numa figura e o terceiro colado; na aula, 6 cartões dados por frases e o
    quarto colado.
- **Quadro:** "Problema" (`q-ancora-1` "8 caixas: abrir a de botões", `q-ancora-2` "5 caixas antes", `q-livres` "livres
  já: tecidos, lãs, colas", `q-exemplo-2` "azul, amarelo, verde, vermelho: 4 − 3 + 1 = 2"); "Três jeitos" (`q-subir`
  "linhas, agulhas; tecidos, fitas; lãs: 2 + 2 + 1 = 5", `q-camadas` "tecidos e lãs → linhas e fitas → agulhas",
  `q-ficam` "8 − 1 = 7; ficam 1 + 2 = 3; 8 − 3 = 5", `q-cuidado` "não só as que encostam"); "Variações" (`q-var-ciclo`
  "coberturas em volta: nenhuma ordem", `q-var-pratos` "9 pratos: o 3º posto é o 7º a sair"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula: `Pilha` = lista de (peça, peças em que ela se apoia) mais as peças do chão; `acima(&pilha, x) ->
BTreeSet<&str>` (ponto fixo: quem se apoia em x ou em alguém do conjunto; o método 1); `livres(&pilha)` (as peças em que
ninguém se apoia; o método 2); `minimo(&pilha, x) -> usize` (a força bruta da decisão 4, por máscara de bits);
`piramide(fileiras)` monta a pilha de copos (fileira f, posição p) apoiados em (f − 1, p) e (f − 1, p + 1);
`ordens(itens, cobre) -> Vec<Vec<&str>>` filtra `permutacoes(itens)` pelas regras "X cobre Y" (Y vem antes de X); a
posição pedida sai da única ordem, e "Não dá para saber" serve quando há mais de uma. `desempilhar(p, k)` monta a pilha
de `p` pratos, inverte e acha a posição do k-ésimo posto. Os erros são regras: `e-so-de-cima` conta só quem se apoia
direto, `e-conta-a-propria` soma 1, `e-tira-tudo` conta todas as outras peças e `e-mesma-ordem` lê a ordem de trás para
frente.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-8-menos-1 / r-1-mais-2 / r-4-menos-3-mais-1 | num | — | 7 / 3 / 2 | `Conta`; aparecem nas falas | — |
| ex-banana | num | feira de 10 | 6 | `minimo(feira, banana)`; método `acima(..).len()` | 2 = uva e kiwi, os que encostam (e-so-de-cima); 7 = 6 + 1 (e-conta-a-propria); 9 = os outros (e-tira-tudo) |
| ex-livres | num | feira de 10 | 2 | as peças que saem sozinhas: cada uma tem `minimo == 0`; método `livres(feira).len()` (limão e caju) | — |
| ex-ficam-coco | num | feira de 10 | 5 | 10 − 1 − `minimo(feira, coco)`; método 10 − 1 − `acima(..).len()` | 6 = 10 − 4, contando o de coco entre os que ficam (e-conta-a-propria) |
| ex-segundo-adesivo | ME | 5 adesivos | "A lua" | `ordens` tem uma só: estrela, lua, nuvem, sol, raio; cada alternativa é um adesivo (ou "não dá"); só a correta bate (`confere_formulas`) | "O sol" = o segundo de cima para baixo (e-mesma-ordem); "A estrela", "A nuvem", "Não dá para saber" (sem erro) |
| v-tres-caixas | num | 6 caixas | 3 | `minimo(.., azul)`; método `acima` | 2 = vermelha e verde (e-so-de-cima); 4 (e-conta-a-propria); 5 = as outras (e-tira-tudo) |
| v-ordens | num | 4 adesivos | 5 | `ordens(..).len()`; método: com a lua e a estrela antes do raio e a estrela antes da nuvem, contam-se os casos pela posição do raio | — |
| v-ciclo | ME | azul, verde, roxo em volta | "Nenhum: as coberturas dão uma volta" | `ordens(..)` vazia → `confere_gabarito(p, None)` e `confere_formulas` com dado `Option` | "O azul", "O verde", "O roxo", "Qualquer um dos três" (sem erro) |
| v-pratos | num | 7 pratos | 6 | `minimo(pilha de 7, o de baixo)`; método 7 − 1 | 1 = o de cima (e-so-de-cima); 7 (e-conta-a-propria) |
| v-nono-prato | num | 9 pratos; 3º posto | 7 | `desempilhar(9, 3)`; método 9 − 3 + 1 | 3 = a ordem de pôr (e-mesma-ordem) |
| v-regra | ME | P, K | "P − K + 1" | closures `fn(p, k) -> i64` contra `desempilhar(p, k)` para p de 1 a 8 e k de 1 a p; só a correta acerta todos (`confere_formulas`) | "K" (e-mesma-ordem); "P − K", "P + K", "P − K − 1" (sem erro) |
| sv-latas | num | pirâmide 3, 2, 1 | 3 | `minimo(piramide(3), (0, 1))`; método `acima` | 2 (e-so-de-cima); 4 (e-conta-a-propria); 5 = as outras (e-tira-tudo) |
| s-roupas | num | 7 caixas | 4 | `minimo(.., roupas)`; método `acima` (meias, luvas, cintos, chapéus) | 2 = meias e luvas (e-so-de-cima); 5 (e-conta-a-propria); 6 = as outras (e-tira-tudo) |
| s-livres | num | as mesmas 7 | 2 | as de `minimo == 0`; método `livres` (luvas e chapéus) | — |
| s-segundo | ME | 4 adesivos | "O peixe" | `ordens` tem uma só: barco, peixe, âncora, gaivota; só a correta bate | "A âncora" = o segundo de cima (e-mesma-ordem); "O barco", "A gaivota", "Não dá para saber" (sem erro) |
| p-copos | num | pirâmide de 6; 2º de baixo | 9 | `minimo(piramide(6), (0, 1))` (2^15 subconjuntos dos copos de cima); método `acima`: 2 + 2 + 2 + 2 + 1 | 2 (e-so-de-cima); 10 (e-conta-a-propria); 20 = os outros (e-tira-tudo) |
| p-galpao | num | 10 caixas | 5 | `minimo(.., tintas)`; método `acima` (lonas, cordas, baldes, vassouras, escadas) | 2 = lonas e cordas (e-so-de-cima); 6 (e-conta-a-propria); 9 = as outras (e-tira-tudo) |
| p-cartoes | ME | 6 cartões | "O lilás" | `ordens` tem uma só: branco, cinza, rosa, lilás, bege, vinho; só a correta bate | "O rosa" = o quarto de cima (e-mesma-ordem); "O bege", "O cinza", "Não dá para saber" (sem erro) |

Erros: 4 previstos e **26** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 26)`).
Contas da exposição conferidas (montadas a partir da pilha da âncora): "2 + 2 + 1 = 5" (as parcelas são os tamanhos das
camadas de `acima`, e a soma é `minimo(armario, botões)`), "8 − 1 = 7", "1 + 2 = 3", "8 − 3 = 5", as caixas livres
tecidos, lãs e colas (= `livres`, 3) e "4 − 3 + 1 = 2" (com a única ordem dos 4 cartões, azul, amarelo, verde e
vermelho, e `desempilhar(4, 3) == 2`). `questoes_reais`: `minimo(piramide(5), (0, 3)) == 7` (OBMEP 2023 Q1), sem citar
nada disso na aula.

### Aula 3 — `girar-e-espelhar`: "Girar, espelhar e dobrar no quadriculado"
- **topico:** "Simetria e transformações: meia-volta, quarto de volta, espelho e dobra".
- **plano:** central: girar, espelhar e dobrar mudam as casas de lugar, mas não a forma. Numa folha quadriculada
  numerada em ordem, a meia-volta troca a primeira linha pela última e a primeira coluna pela última, e leva o número K
  para o lugar de (total + 1 − K); espelhar troca só um dos dois; a meia-volta é dois espelhos seguidos; dobrar é
  espelhar pela linha da dobra. Difícil: trocar a meia-volta por um espelho; girar o quarto de volta para o lado errado;
  esquecer o "mais 1"; achar que repetir o mesmo giro desfaz; na dobra, esquecer que cada dobra dobra as camadas. Chave:
  seguir uma casa de canto e uma linha inteira; na meia-volta, os pares somam total + 1. Pré-requisito: aula
  `angulos-numa-volta` (bloco 10: quarto de volta, meia-volta, sentido dos ponteiros).
- **Revisão:** `r-4-vezes-4` → 16; `r-16-mais-1` → 17; `r-9-mais-1` → 10. Fala final: "Essas contas aparecem já, já,
  numa folha quadriculada."
- **Âncora:** uma folha quadriculada de 4 por 4 tem as casas numeradas de 1 a 16, da esquerda para a direita, começando
  pela linha de cima. Você gira a folha meia-volta sobre a mesa. Que número fica agora na casa onde estava o 6?
- **Exposição (no problema-âncora):** (1) **Linha e coluna:** o 6 está na 2ª linha e na 2ª coluna; na meia-volta, a 2ª
  linha de cima troca de lugar com a 2ª de baixo, que é a 3ª, e o mesmo com as colunas: no lugar do 6 fica o número da
  3ª linha e 3ª coluna, o 11. (2) **Soma constante:** a meia-volta troca o 1 com o 16, o 2 com o 15, e assim por diante:
  4 × 4 = 16 casas, e cada par soma 16 + 1 = 17; 17 − 6 = 11. (3) **Dois espelhos:** espelhar de cima para baixo põe no
  lugar do 6 o 10; espelhar depois da esquerda para a direita põe no lugar do 10 o 11: 6 → 10 → 11. **Cuidado:** só o
  espelho da esquerda para a direita poria o 7 no lugar do 6: espelho não é meia-volta. **Incógnita variada (o caminho
  inverso):** e para onde foi o 6? Para o lugar do 11: a meia-volta desfaz a si mesma. **Segundo exemplo (quarto de
  volta):** numa folha de 3 por 3, com 1 a 9, um quarto de volta no sentido dos ponteiros leva a linha de cima, 1, 2 e 3,
  para a coluna da direita, de cima para baixo; o 7, do canto de baixo à esquerda, vai para o canto de cima à esquerda.
  Aqui não há soma fixa como na meia-volta, em que os pares somam 9 + 1 = 10: siga um canto.
- **Exploração (problema novo: uma folha de 5 por 5, com 1 a 25, linha por linha a partir da de cima):** `ex-sete`
  (numérica) "Depois de uma meia-volta, que número fica no lugar onde estava o 7?" → 19 (método 2); `ex-quatro`
  (numérica) "E no lugar do 4, na primeira linha e quarta coluna?" → 22 (método 1); `ex-quarto` (numérica) "Agora, em
  vez da meia-volta, um quarto de volta no sentido dos ponteiros. Que número fica no canto de cima, à esquerda?" → 21
  (segundo exemplo); `ex-inverso` (numérica) "Depois de uma meia-volta, o 3 fica numa casa. Que número estava nessa casa
  antes?" → 23 (caminho inverso).
- **Variação:**
  - `v-seis` (numérica): numa folha de 6 por 6, com 1 a 36, depois de uma meia-volta, que número fica no lugar do 10? →
    27 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-retangulo` (numérica): uma folha de 2 linhas e 6 colunas tem as casas numeradas de 1 a 12, linha por linha.
    Depois de uma meia-volta, que número fica no lugar do 4? → 9 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-dois-quartos` (múltipla escolha): na folha de 4 por 4, você dá um quarto de volta no sentido dos ponteiros e
    depois mais um, no mesmo sentido. Onde fica o 1? → "No canto de baixo, à direita" (alternativas a correta, "No canto
    de cima, à esquerda", "No canto de cima, à direita", "No canto de baixo, à esquerda", "No meio da folha")
    [contraexemplo; contraste; um_problema_muitas_variacoes];
  - `v-fixo` (numérica): na folha de 5 por 5, que número não sai do lugar na meia-volta? → 13 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-quantas-casas` (numérica): uma folha retangular foi numerada de 1 até o fim, linha por linha. Depois de uma
    meia-volta, o 21 ficou no lugar onde estava o 4. Quantas casas tem a folha? → 24 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa folha de L linhas e C colunas, numerada de 1 a L × C linha por linha, depois de
    uma meia-volta, no lugar do número K fica o número" → "L × C + 1 − K" (alternativas a correta, "L × C − K", "C + 1 −
    K", "K + L × C ÷ 2", "L + C − K") [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "meia-volta: os pares somam total + 1; = dois espelhos" e "quarto de volta: siga um canto; 4
  quartos dão a volta". `sv-catorze` (numérica) "Na folha de 4 por 4, depois de uma meia-volta, que número fica no lugar
  do 14?" → 3.
- **Saída:** `s-dois` (numérica) "Uma folha de 3 linhas e 5 colunas tem 1 a 15, linha por linha. Depois de uma
  meia-volta, que número fica no lugar do 2?" → 14; `s-espelho` (numérica) "Na folha de 4 por 4, espelhando da esquerda
  para a direita, que número fica no lugar do 5?" → 8; `s-quarto` (numérica) "Numa folha de 3 por 3, com 1 a 9, depois
  de um quarto de volta no sentido dos ponteiros, que número fica no meio da linha de cima?" → 4.
- **Prática:**
  - `p-painel` (base, múltipla escolha): o painel de um cofre tem 12 botões em 3 fileiras de 4, numerados de 1 a 12: 1 a
    4 na de cima, 5 a 8 na do meio e 9 a 12 na de baixo. O painel foi instalado de cabeça para baixo, uma meia-volta. Sem
    perceber, a Rita apertou os botões nos lugares onde costumam ficar o 2, o 7 e o 11, nessa ordem. Que números ela
    apertou? → "11, 6 e 2" (alternativas "11, 6 e 2", "3, 6 e 10", "10, 5 e 1", "10, 7 e 3", "2, 7 e 11");
  - `p-maquinas` (variação, múltipla escolha): um cartão quadrado em branco passa por máquinas, uma de cada vez. A
    máquina G gira o cartão um quarto de volta no sentido dos ponteiros; a máquina C carimba um ponto no canto de cima, à
    esquerda. Que sequência deixa o cartão com pontos só nos dois cantos da direita? → "C, G, C, G" (alternativas "C, G,
    C, G", "C, G, C, G, G", "G, C, G, C", "C, C, G, G", "C, G, G, C");
  - `p-dobra` (extensão, numérica): uma folha de 4 linhas e 6 colunas tem as casas numeradas de 1 a 24, linha por linha,
    a partir da de cima. Você dobra a folha ao meio trazendo a metade da direita sobre a da esquerda; depois dobra de novo
    ao meio, trazendo a metade de baixo sobre a de cima. Então faz um furo que atravessa todas as camadas, na casa do canto
    de cima que fica junto da primeira dobra. Qual é a soma dos números das casas furadas? → 50.
- **Erros previstos:** `e-espelho-por-giro` (conceito: troca a meia-volta por um espelho, só da esquerda para a direita:
  9 em vez de 19; reação "Meia-volta troca em cima com embaixo e esquerda com direita, as duas coisas.");
  `e-sentido-trocado` (execução: gira o quarto de volta no sentido contrário: 5 em vez de 21; reação "No sentido dos
  ponteiros, o que está em cima vai para a direita."); `e-sem-o-mais-um` (execução: usa total − K: 18 em vez de 19;
  reação "Os pares da meia-volta somam o total mais 1, como o 1 e o último."); `e-giro-desfaz` (conceito: acha que
  repetir o mesmo quarto de volta desfaz o giro: "No canto de cima, à esquerda"; reação "Só a meia-volta se desfaz
  sozinha; dois quartos de volta fazem uma meia-volta."); `e-uma-camada` (conceito: na dobra, espelha por uma dobra só:
  3 + 4 = 7 em vez de 50; reação "Cada dobra dobra as camadas: depois de duas dobras, o furo passa por 4 casas.").
- **Referências** (lidas pelo planejador; as três da amostra de `simetria-e-transformacoes`):
  - `ref-obmep-2019-n1-q5` (OBMEP, Nível 1, 2019, fase 1, Q5; "Só a estrutura: um teclado de 3 por 3, de 1 a 9, girado
    meia-volta; digitando pelas posições de costume, sai outro número, e cada algarismo vira 10 menos ele") →
    `p-painel`. Na questão, teclado de 3 por 3 e uma senha de 4 algarismos; na aula, painel de 3 fileiras de 4 (os pares
    somam 13) e 3 botões.
  - `ref-canguru-2023-e-q22` (Canguru de Matemática Brasil, Nível E, 2023, Q22; "Só a estrutura: duas máquinas, uma gira
    a folha um quarto de volta no sentido dos ponteiros e a outra carimba uma figura num lugar fixo; acha-se a ordem das
    máquinas que dá o resultado") → `p-maquinas`. Na questão, folha com uma marca inicial e um carimbo de figura, 3
    máquinas; na aula, cartão em branco, um ponto, 4 máquinas e alternativas próprias.
  - `ref-canguru-2022-e-q14` (Canguru de Matemática Brasil, Nível E, 2022, Q14; "Só a estrutura: uma folha quadriculada
    numerada é dobrada duas vezes ao meio e furada; o furo atravessa as casas simétricas pelas dobras, e pergunta-se que
    números foram furados") → `p-dobra`. Na questão, 6 por 6, de 1 a 36, e pede-se a lista; na aula, 4 por 6, dobras na
    outra ordem, e pede-se a soma.
- **Quadro:** "Problema" (`q-ancora-1` "4 por 4, de 1 a 16: meia-volta. No lugar do 6?", `q-ancora-2` "o 11",
  `q-inverso` "e o 6 vai para o lugar do 11", `q-exemplo-2` "3 por 3, quarto de volta: o 7 vai ao canto de cima");
  "Três jeitos" (`q-linha` "2ª linha, 2ª coluna → 3ª linha, 3ª coluna", `q-soma` "4 × 4 = 16; 16 + 1 = 17; 17 − 6 =
  11", `q-espelhos` "cima e baixo, depois lados: 6 → 10 → 11", `q-cuidado` "só os lados: 6 → 7, não é meia-volta");
  "Variações" (`q-var-retangulo` "2 por 6: os pares somam 13", `q-var-quartos` "dois quartos = meia-volta"); "Síntese"
  (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 5): `folha(l, c)`, `meia_volta`, `espelho_lados`, `espelho_cima`, `quarto_horario`,
`quarto_anti` (três `quarto_horario`) e `no_lugar(antes, depois, x)`. `onde_fica(depois, x)` dá a casa de `x`.
`dobrar(l, c, dobras) -> Vec<i64>` empilha as camadas: cada casa do lado que dobra vai para a posição espelhada pela
linha da dobra; o furo pega os números na posição final pedida. `maquinas(seq, sentido) -> BTreeSet<(usize, usize)>`
guarda os cantos com ponto numa matriz de 2 por 2 de `bool`, girada por `quarto_horario` (ou `quarto_anti`, a regra do
erro). O segundo caminho de cada meia-volta é `l × c + 1 − k`; o do espelho, `c + 1 − coluna` na mesma linha; o do
quarto de volta, (linha, coluna) → (coluna, l + 1 − linha).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-4-vezes-4 / r-16-mais-1 / r-9-mais-1 | num | — | 16 / 17 / 10 | `Conta`; aparecem nas falas | — |
| ex-sete | num | 5 por 5; 7 | 19 | `no_lugar(f, meia_volta(&f), 7)`; método 26 − 7 | 18 = 25 − 7 (e-sem-o-mais-um); 9 = `espelho_lados` (e-espelho-por-giro) |
| ex-quatro | num | 5 por 5; 4 | 22 | `no_lugar(.., 4)`; método 5ª linha, 2ª coluna | 21 = 25 − 4 (e-sem-o-mais-um); 2 = `espelho_lados` (e-espelho-por-giro) |
| ex-quarto | num | 5 por 5; canto de cima à esquerda | 21 | `quarto_horario(&f)[0][0]`; método: vem do canto de baixo à esquerda | 5 = `quarto_anti(&f)[0][0]` (e-sentido-trocado) |
| ex-inverso | num | 5 por 5; 3 | 23 | o número cuja casa, depois da meia-volta, é a do 3: `no_lugar` ao contrário; método 26 − 3 | 22 = 25 − 3 (e-sem-o-mais-um) |
| v-seis | num | 6 por 6; 10 | 27 | `no_lugar(.., 10)`; método 37 − 10 | 26 = 36 − 10 (e-sem-o-mais-um); 9 = `espelho_lados` (e-espelho-por-giro) |
| v-retangulo | num | 2 por 6; 4 | 9 | `no_lugar(folha(2, 6), .., 4)`; método 13 − 4 | 8 = 12 − 4 (e-sem-o-mais-um); 3 = `espelho_lados` (e-espelho-por-giro) |
| v-dois-quartos | ME | 4 por 4; dois quartos | "No canto de baixo, à direita" | `onde_fica(quarto_horario(&quarto_horario(&f)), 1)`; cada alternativa é uma casa (ou "meio"); só a correta bate (`confere_formulas`) | "No canto de cima, à esquerda" (e-giro-desfaz); "No canto de cima, à direita", "No canto de baixo, à esquerda", "No meio da folha" (sem erro) |
| v-fixo | num | 5 por 5 | 13 | os x de 1 a 25 com `no_lugar(.., x) == x`: só [13]; método 26 ÷ 2 | — |
| v-quantas-casas | num | 21 no lugar do 4 | 24 | os (l, c) com l × c de 4 a 60 e `no_lugar(folha(l, c), .., 4) == 21`: todos com l × c = 24; método 21 + 4 − 1 | 25 = 21 + 4 (e-sem-o-mais-um) |
| v-regra | ME | L, C, K | "L × C + 1 − K" | closures `fn(l, c, k) -> i64` contra `meia_volta` para l, c de 1 a 6 e todo k; só a correta acerta todos (`confere_formulas`) | "L × C − K" (e-sem-o-mais-um); "C + 1 − K", "K + L × C ÷ 2", "L + C − K" (sem erro) |
| sv-catorze | num | 4 por 4; 14 | 3 | `no_lugar(.., 14)`; método 17 − 14 | 2 = 16 − 14 (e-sem-o-mais-um); 15 = `espelho_lados` (e-espelho-por-giro) |
| s-dois | num | 3 por 5; 2 | 14 | `no_lugar(folha(3, 5), .., 2)`; método 16 − 2 | 13 (e-sem-o-mais-um); 4 = `espelho_lados` (e-espelho-por-giro) |
| s-espelho | num | 4 por 4; 5 | 8 | `no_lugar(f, espelho_lados(&f), 5)`; método 2ª linha, 4 + 1 − 1 = 4ª coluna | — |
| s-quarto | num | 3 por 3; meio de cima | 4 | `quarto_horario(&f)[0][1]`; método: vem do meio da coluna da esquerda | 6 = `quarto_anti(&f)[0][1]` (e-sentido-trocado) |
| p-painel | ME | 3 por 4; lugares do 2, 7, 11 | "11, 6 e 2" | cada alternativa é uma lista; serve se é `no_lugar(.., meia_volta)` dos três; só a correta (`confere_formulas`) | "3, 6 e 10" = `espelho_lados` (e-espelho-por-giro); "10, 5 e 1" = 12 − x (e-sem-o-mais-um); "10, 7 e 3" = `espelho_cima`, "2, 7 e 11" (sem erro) |
| p-maquinas | ME | G e C; pontos nos cantos da direita | "C, G, C, G" | `maquinas(seq, horário)` para cada alternativa; só a correta dá {cima à direita, baixo à direita}; e nenhuma sequência de até 3 máquinas dá | "C, G, C, G, G" = certa só com G anti-horária (e-sentido-trocado); "G, C, G, C", "C, C, G, G", "C, G, G, C" (sem erro) |
| p-dobra | num | 4 por 6; duas dobras; furo | 50 | `dobrar(4, 6, ..)` dá os furados {3, 4, 21, 22}; método: a casa 3 e os seus espelhos pelas duas dobras | 7 = 3 + 4, só a 1ª dobra (e-uma-camada); 24 = 3 + 21, só a 2ª (e-uma-camada) |

Erros: 5 previstos e **23** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 5, 23)`).
Contas da exposição conferidas: "4 × 4 = 16", "16 + 1 = 17", "17 − 6 = 11" (= `no_lugar(folha(4, 4), meia_volta, 6)`),
no quadro "6 → 10 → 11" (= `espelho_cima` e depois `espelho_lados`), "o 7" no lugar do 6 só com `espelho_lados`, o 7
no canto de cima à esquerda (= `quarto_horario(folha(3, 3))[0][0]`) e "9 + 1 = 10". `questoes_reais`: com o teclado de
3 por 3, a senha 5149 vira 5961 (OBMEP 2019 Q5), sem citar nada disso na aula.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBMEP 2019 F1 Q5; OBMEP 2023 F1 Q1, Q4 e Q9 | `onde` das fontes `obmep-2019-f1` e `obmep-2023-f1` em `curriculo/mapa-curricular.json` (Drive: `curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`). O PDF de 2023 não tem texto: ler como imagem (páginas 1 e 2) |
| OBM 2023 Q2 | `onde` da fonte `obm-2023` |
| OPM 2022 Q6 | `onde` da fonte `opm-2022`, só o bloco "Nível α" |
| Canguru 2022 Q4 e Q14; Canguru 2023 Q22 | `/mnt/c/Olimpic/provas/Prova+Nível+E+2022.pdf` (páginas 1 e 3) e `/mnt/c/Olimpic/provas/Prova+Nível+E+2023.pdf` (página 5); figuras: ler como imagem |

## Paralelismo
Este bloco roda **em paralelo com o bloco 10** (`aulas-geometria-1`), cada um no seu worktree. Nenhuma feature de
infraestrutura antes (decisão 2).

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-geometria-2` / `feat/aulas-geometria-2` | `aulas/cobrir-tabuleiros.json`, `aulas/pilhas-e-camadas.json`, `aulas/girar-e-espelhar.json`, `curriculo/mapa-curricular.json` (só os objetos `quebra-cabecas-visuais` e `simetria-e-transformacoes`), `crates/olimpic-core/tests/aulas_geometria_2/main.rs`, `.../cobrir_tabuleiros.rs`, `.../pilhas_e_camadas.rs`, `.../girar_e_espelhar.rs` |
| `../Olimpic-wt/aulas-geometria-1` / `feat/aulas-geometria-1` | `aulas/angulos-numa-volta.json`, `aulas/angulos-dos-poligonos.json`, `aulas/perimetro-e-area.json`, `curriculo/mapa-curricular.json` (só os objetos `figuras-e-angulos` e `perimetro-e-area`), `crates/olimpic-core/tests/aulas_geometria_1/main.rs`, `.../angulos_numa_volta.rs`, `.../angulos_dos_poligonos.rs`, `.../perimetro_e_area.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha
`"aulas_previstas"` dos objetos `quebra-cabecas-visuais` (e acrescenta 4 linhas) e `simetria-e-transformacoes` (3
linhas); o bloco 10, a dos dois objetos anteriores. Entre a última linha que o bloco 10 toca (no fim de
`perimetro-e-area`) e a primeira deste (`"aulas_previstas": 2` de `quebra-cabecas-visuais`) ficam 9 linhas intactas. O
planejador simulou as duas edições num clone e `git merge-tree --write-tree` saiu 0, sem conflito, com o JSON válido.
Ninguém reformata o arquivo. Os dois blocos não tocam em mais nada em comum.

Dentro do bloco, os passos 1 a 3 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-estrategias (já mergeados) → feat/aulas-geometria-1 → **feat/aulas-geometria-2**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: `grep -rnE "fn (jeitos|alguma|cores|acima|meia_volta|quarto_horario|no_lugar)\b" crates/olimpic-core/tests/`
      → só `aulas_geometria_2/` (no fim do bloco); `grep -rn "fn permutacoes" crates/olimpic-core/tests/aulas_geometria_2/`
      → nada (usa a de `comum/`).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 33 linhas `ok:` (as 30 do `main` depois do bloco 9 e
      as 3 do bloco), as 3 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_geometria_2` → 18 testes passam (6 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 33 aulas (inclui
      `referencias_de_toda_aula_reais_e_da_amostra`: `pilhas-e-camadas` passa por Canguru 2022 Q4 e OBMEP 2023 F1 Q4).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos percorrem as 33 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 11. Geometria II (\`aulas-geometria-2\`) | 3 | 3 | \`cobrir-tabuleiros\`, \`pilhas-e-camadas\`, \`girar-e-espelhar\` |`
      e `| **Total** | 50 | 33 | |` (36 depois do merge dos blocos 10 e 11).
- [ ] `git diff --stat main...feat/aulas-geometria-2` → só os 8 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-geometria-2 -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `quebra-cabecas-visuais` (5) e `simetria-e-transformacoes` (4).
- [ ] Depois do merge do bloco 10 no `main`: `git merge-tree --write-tree main feat/aulas-geometria-2` → saída 0; se
      der conflito, o executor faz `git merge main` no worktree e mantém as quatro listas `aulas`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 3 tabelas de contas; abre as 9 questões citadas (OBMEP 2023 F1 sem
      texto e as Canguru são figuras: ler como imagem) e confirma a estrutura das `observacao`; compara `p-faltam` com a
      OBM 2023 Q2, `p-copos` com a OBMEP 2023 Q1, `p-cartoes` com a OBMEP 2023 Q4, `p-painel` com a OBMEP 2019 Q5 e
      `p-dobra` com a Canguru 2022 Q14 (contexto, disposição e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Tabuleiro, pilha ou folha mal entendidos só pela fala | média | Tudo descrito por fileiras, apoios e números, curto e repetido no quadro; peças só de formato fácil de dizer (dominó, reta de 3, L de 3); o crítico lê cada enunciado sem desenho |
| Busca de coberturas lenta no portão (debug) | baixa | Decisão 3: contar jeitos só em tabuleiros pequenos; `alguma` para na primeira cobertura; o maior caso sem solução tem 24 casas |
| Subconjuntos demais na pirâmide | baixa | Decisão 4: só os 15 copos de cima da fileira de baixo (2^15) |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas ("peças, casas ou jeitos?", "risque o que já está ocupado"); antes do commit, o executor lê cada reação contra cada pergunta ligada (lição do bloco 5) |
| Alternativas de "Nenhum" e "Não dá para saber" confundidas | baixa | `confere_gabarito(p, None)` só onde não há solução (`v-sem-vizinha`, `v-ciclo`); "Não dá para saber" é sempre errada aqui, porque cada ordem pedida é única (o teste confere) |
| Enunciado parecido demais com a questão real | baixa | Contexto e disposição trocados (OBM 2023 Q2: 6 por 9, 6 peças → 4 por 9, 5; OPM 2022 Q6: 1 a 60 → 1 a 12, par forçado; OBMEP 2023 Q9: escolher o tabuleiro → contar os triângulos; OBMEP 2023 Q1: latas, 5 fileiras → copos, 6; Canguru 2022 Q4: figura de brinquedos → galpão por apoios; OBMEP 2023 Q4: 5 triângulos, o 3º → 6 cartões por frases, o 4º; OBMEP 2019 Q5: teclado 3 por 3 → painel 3 por 4; Canguru 2023 Q22: marca e carimbo de figura → ponto e cartão em branco; Canguru 2022 Q14: 6 por 6, lista → 4 por 6, soma); o crítico compara |
| Conflito no JSON do mapa com o bloco 10 | baixa | 9 linhas intactas entre as edições; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("a segunda fileira", "o terceiro cartão colado"). `fala-fluida` D7 (letra solta) é contornada: as letras
só aparecem nas `v-regra` e nas máquinas G e C, separadas por espaço ou vírgula.
