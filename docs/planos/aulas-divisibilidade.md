# Plano: aulas-divisibilidade

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 5** "Divisibilidade" (`aulas-divisibilidade`): tópicos
`multiplos-e-divisores` (2 aulas), `primos-e-fatoracao` (1 aula) e `paridade` (1 aula). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-logica.md` e `docs/planos/aulas-problemas-tipo-1.md`. **Depende de:**
`feat/aulas-numeros`, `feat/aulas-logica` e `feat/aulas-problemas-tipo-1` mergeados no `main` (auxiliares
`crates/olimpic-core/tests/comum/aulas.rs`, inclusive `permutacoes`; teste genérico `tests/aulas_do_curso.rs`; testes
de tela de todas as aulas; `doc-mapa-curricular --progresso`). **Roda em paralelo com** `aulas-padroes-e-equacoes`
(bloco 4), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `criterios-de-divisibilidade`: decidir se um número é múltiplo de 2, 3, 4, 5, 6, 9 ou 10 olhando os algarismos, e
  achar o algarismo que falta;
- `divisores-e-multiplos`: listar divisores em pares e contar múltiplos num intervalo;
- `primos-e-fatoracao`: fatorar em primos e usar a fatoração (quadrado perfeito, número de divisores);
- `paridade`: achar o que não muda de par para ímpar e provar que um fim é impossível.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- MMC e MDC (eventos que coincidem, agrupar sem sobra) e restos e ciclos: são `mmc-e-mdc` e `divisao-e-restos`, do
  bloco 6. Aqui o resto aparece só na divisão por 9 pela soma dos algarismos (`ex-resto`, `s-resto`, `p-resto`).
- Expoentes acima de 2 escritos com sobrescrito. Potências vão como produto repetido ("2 × 2 × 2"); só `²` pode aparecer
  (tem glifo e leitura "ao quadrado"). Nada de `³`, `⁴`, `|` ou `mdc(…)` no quadro ou nas falas.
- Coloração de tabuleiros e dominós (o argumento de cor é de `quebra-cabecas-visuais`, bloco 11).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de um glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas, gabaritos, distratores, erros, cobertura, quadro, falas, variação e contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `inteiro`, `numero_do_texto`, `com_milhar`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula |
| Permutações | `comum::aulas::permutacoes` (bloco 1) | `p-trocas` (as 6 ordens de três pessoas) |
| Soma dos algarismos | a do bloco 1 (aula `soma-dos-algarismos`), se for uma função | Ver o passo 0: se estiver só em `tests/aulas_numeros/`, este bloco é o 2º uso e ela é extraída antes para `comum/aulas.rs` |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `crates/olimpic-core/tests/aulas_divisibilidade/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um módulo por aula |
| Letras que valem algarismos na voz | regra de `aulas-lotes.md` e a aula `contas-armadas` (bloco 1) | "3 D 7 2" e "5 2 B 4" nas falas e enunciados (consoantes separadas por espaço); "3D72" compacto só no quadro |
| `B C + C B = 11 × (B + C)` | aula `contas-armadas` (bloco 1), `v-sempre-11` | Pré-requisito de `p-soma-das-trocas`; a fala cita a aula anterior |
| Referências e amostra | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive, da OBM e da OPM (`onde` em `curriculo/mapa-curricular.json`; da OPM, só o bloco do Nível α); Canguru em `/mnt/c/Olimpic/provas/` | 12 referências, todas lidas pelo planejador e todas na amostra do tópico da aula |

## Decisões
1. **Ids iguais aos dos tópicos quando o tópico tem 1 aula** (`primos-e-fatoracao`, `paridade`), como
   `galinhas-e-coelhos`. As duas aulas de `multiplos-e-divisores` têm ids próprios (`criterios-de-divisibilidade`,
   `divisores-e-multiplos`).
2. **Auxiliares do bloco no `main.rs` do bloco.** `pub fn divisores(n: u64) -> Vec<u64>` (busca de 1 a n) e
   `pub fn fatoracao(n: u64) -> Vec<u64>` (primos em ordem, com repetição, por divisões sucessivas) ficam em
   `crates/olimpic-core/tests/aulas_divisibilidade/main.rs`, usados pelas aulas 2 e 3 (e pela 1, em `v-regra`). Eles
   não vão para `comum/` agora: só este bloco os usa. Quando o bloco 6 (`mmc-e-mdc`) precisar deles, a extração vira a
   feature sozinha que o procedimento pede (`aulas-lotes.md`, "Mudança de infraestrutura").
3. **Jogos de lousa e de moedas por busca completa.** Em `paridade`, `finais(numeros) -> BTreeSet<u64>` enumera, com
   memória (`HashMap` por lista ordenada), todos os números que podem sobrar quando se troca dois números pela diferença;
   `jogadas(n_moedas, coroas_inicio, vira) -> BTreeMap<usize, usize>` faz busca em largura do número de coroas e dá a
   menor quantidade de jogadas até cada número de coroas. O invariante ensinado é conferido contra essas buscas, e não
   contra ele mesmo.
4. **Nenhuma resposta numérica acima de 1000.** Resultados maiores (3.600, 1.888) vão em múltipla escolha com o ponto do
   milhar.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-divisibilidade` e antes do worktree do bloco 4).**
   No `main`, depois dos merges dos blocos 1 a 3:
   - `grep -n "pub fn permutacoes" crates/olimpic-core/tests/comum/aulas.rs` deve achar a função;
   - `grep -rn "fn soma_dos_algarismos\|fn soma_algarismos\|fn soma_digitos" crates/olimpic-core/tests/`:
     - se achar em `tests/comum/aulas.rs`, a aula 1 usa essa função;
     - se achar só em `tests/aulas_numeros/`, este bloco seria o 2º uso. O orquestrador roda antes a feature pequena
       `aulas-infra-algarismos`: mover a função para `tests/comum/aulas.rs` como `pub fn soma_dos_algarismos(n: u64) ->
       u64`, com um teste (`soma_dos_algarismos(2026) == 10` e `soma_dos_algarismos(0) == 0`), e fazer o bloco 1
       usá-la. Só depois cria os worktrees dos blocos 4 e 5;
     - se não achar nenhuma, a aula 1 cria `fn soma_dos_algarismos(n: u64) -> u64` no `main.rs` deste bloco.
   — arquivos: nenhum neste bloco — teste: os dois `grep`. Sem isso, o crítico cobra duplicação (`engines`).

1. **Aula `criterios-de-divisibilidade`** (seção "Aula 1"). Escrever `aulas/criterios-de-divisibilidade.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `multiplos-e-divisores`, trocar `"aulas_previstas": 2` por
   `"aulas_previstas": 2,` seguido de `"aulas": [`, `"criterios-de-divisibilidade"` e `]`, em linhas separadas, à mão e
   com a indentação do objeto `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_divisibilidade/main.rs`
   (`#[path = "../comum/mod.rs"] mod comum;`, `divisores`, `fatoracao` e `mod criterios_de_divisibilidade;`) e
   `crates/olimpic-core/tests/aulas_divisibilidade/criterios_de_divisibilidade.rs`, com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/criterios-de-divisibilidade.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_divisibilidade/main.rs`,
   `crates/olimpic-core/tests/aulas_divisibilidade/criterios_de_divisibilidade.rs`
   — teste: `cargo test -p olimpic-core --test aulas_divisibilidade criterios_de_divisibilidade`. Se o gabarito de
   `ex-multiplo-de-4` virar 3 (soma dos algarismos múltipla de 4), a busca dos B com `5 2 B 4 % 4 == 0` dá 5 e o teste
   falha. `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `divisores-e-multiplos`** (seção "Aula 2"). Escrever `aulas/divisores-e-multiplos.json`. No objeto
   `multiplos-e-divisores`, a lista vira `"criterios-de-divisibilidade"`, `"divisores-e-multiplos"` (nessa ordem, um por
   linha). Acrescentar `mod divisores_e_multiplos;` ao `main.rs` e criar `.../divisores_e_multiplos.rs` com os 5 testes.
   — arquivos: `aulas/divisores-e-multiplos.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../divisores_e_multiplos.rs`
   — teste: `cargo test -p olimpic-core --test aulas_divisibilidade divisores_e_multiplos`. Se o gabarito de
   `v-quadrado` for 10 (6 × 6 contado duas vezes), `divisores(36).len()` dá 9 e o teste falha.

3. **Aula `primos-e-fatoracao`** (seção "Aula 3"). Escrever `aulas/primos-e-fatoracao.json`. No objeto
   `primos-e-fatoracao`, a troca com `"aulas": [ "primos-e-fatoracao" ]` (um id por linha). Acrescentar
   `mod primos_e_fatoracao;` e criar `.../primos_e_fatoracao.rs` com os 5 testes.
   — arquivos: `aulas/primos-e-fatoracao.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../primos_e_fatoracao.rs`
   — teste: `cargo test -p olimpic-core --test aulas_divisibilidade primos_e_fatoracao`. Se o gabarito de
   `ex-quadrado` for 5 (completar só o 5), 240 × 5 = 1.200 não é quadrado e o teste falha.

4. **Aula `paridade`** (seção "Aula 4"). Escrever `aulas/paridade.json`. No objeto `paridade`, a troca com
   `"aulas": [ "paridade" ]`. Acrescentar `mod paridade;` e criar `.../paridade.rs` com os 5 testes.
   — arquivos: `aulas/paridade.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../paridade.rs`
   — teste: `cargo test -p olimpic-core --test aulas_divisibilidade paridade`. Se a correta de `ex-paridade-final` for
   "Pode ser par ou ímpar", `finais(1..=8)` = {0, 2, 4, 6, 8} não tem ímpar e o teste falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-divisibilidade`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre
   as 13 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Números de 1000 para cima com o ponto do
milhar ("3.672", "1.001"). Algarismo escondido = consoante separada por espaço nas falas ("3 D 7 2"). Unidades por
extenso. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `criterios-de-divisibilidade`: "Critérios de divisibilidade: o que os algarismos contam"
- **topico:** "Múltiplos e divisores: critérios de divisibilidade".
- **plano:** central: para 2, 5 e 10, olhe o último algarismo; para 4, os dois últimos; para 3 e 9, a soma dos
  algarismos; para 6, par e múltiplo de 3. Difícil: não usar o último algarismo para o 3 e o 9 (13 não é múltiplo de 3);
  não usar a soma para o 4; testar **todos** os algarismos possíveis, e não parar no primeiro. Chave: 10, 100 e 1.000
  são 9, 99 e 999 mais 1; por isso o número e a soma dos seus algarismos deixam o mesmo resto na divisão por 9 (e por
  3). Pré-requisito: tabuada do 3, 4 e 9; valor posicional; divisão com resto.
- **Revisão:** `r-3-mais-7-mais-2` 3 + 7 + 2 = 12; `r-proximo-multiplo-de-9` "Qual é o menor múltiplo de 9 maior que
  12?" → 18; `r-18-menos-12` 18 − 12 = 6.
- **Âncora:** o número de quatro algarismos 3 D 7 2 é múltiplo de 9. Qual algarismo é o D?
- **Exposição (no problema-âncora):** (1) **Soma dos algarismos:** 3 + 7 + 2 = 12; com o D, a soma tem de ser múltiplo
  de 9; o próximo é 18 (o 27 pediria D = 15, que não é algarismo): D = 18 − 12 = 6. (2) **Testar a lista:** com D de 0 a
  9, as somas vão de 12 a 21, e só 18 é múltiplo de 9. (3) **Por que funciona (tirar os noves):** 3.672 = 3 × 999 +
  6 × 99 + 7 × 9 + 18; as três primeiras parcelas são múltiplos de 9, então tudo depende da soma 18. Conferir:
  3.672 ÷ 9 = 408. **Incógnita variada (outro divisor):** para 3 D 7 2 ser múltiplo de 3, servem D = 0, 3, 6 ou 9: 4
  algarismos. **Segundo exemplo (o critério do 4):** para 5 3 B ser múltiplo de 4, olha-se o número formado pelos dois
  últimos algarismos, 3 B: 32 e 36 servem, então B = 2 ou B = 6.
- **Exploração (problema novo: o número 5 2 B 4):** `ex-multiplo-de-9` (numérica) "Qual algarismo B faz 5 2 B 4 ser
  múltiplo de 9?" → 7 (método 1); `ex-quantos-de-3` (numérica) "Quantos algarismos B fazem 5 2 B 4 ser múltiplo de 3?"
  → 3 (método 2); `ex-resto` (numérica) "Qual é o resto de 5.284 na divisão por 9?" → 1 (método 3); `ex-multiplo-de-4`
  (numérica) "Quantos algarismos B fazem 5 2 B 4 ser múltiplo de 4?" → 5 (segundo exemplo).
- **Variação:**
  - `v-multiplo-de-9` (numérica): qual algarismo B faz 6 B 3 5 ser múltiplo de 9? → 4 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-multiplo-de-6` (numérica): quantos algarismos B fazem 7 2 B ser múltiplo de 6? → 2 [nao_padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-termina-em-3` (múltipla escolha): a Lia diz: "Todo número que termina em 3 é múltiplo de 3." Qual número mostra
    que ela errou? → "23" (alternativas 33, 63, 123, 23 e 93) [contraexemplo; contraste; um_problema_muitas_variacoes];
  - `v-zero-ou-nove` (numérica): quantos algarismos B fazem 8 B 1 ser múltiplo de 9? → 2 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-9-e-10` (numérica): qual é o menor número de três algarismos que é múltiplo de 9 e de 10? → 180 [inversao;
    separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Na divisão por 9, um número e a soma dos seus algarismos deixam" → "O mesmo resto"
    [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "2, 5 e 10: o último algarismo; 4: os dois últimos" e "3 e 9: a soma dos algarismos; 6: par e
  múltiplo de 3". `sv-multiplo-de-6` (numérica) "Quantos algarismos B fazem 4 7 B ser múltiplo de 6?" → 1.
- **Saída:** `s-multiplo-de-9` (numérica) "Qual algarismo B faz 2 B 5 8 ser múltiplo de 9?" → 3; `s-multiplo-de-4`
  (múltipla escolha) "Qual destes números é múltiplo de 4?" → "6.132" (alternativas 3.126, 5.314, 7.218, 6.132 e
  2.250); `s-resto` (numérica) "Qual é o resto de 4.444 na divisão por 9?" → 7.
- **Prática:**
  - `p-resto` (base, numérica): "Qual é o resto de 20.262.026 na divisão por 9?" → 2;
  - `p-repdigitos` (variação, múltipla escolha): a Bia soma três números de três algarismos iguais, diferentes entre si
    (como 111 + 444 + 777). Qual destes resultados ela **não** pode obter? → "1.888" (alternativas 1.554, 1.665, 1.776,
    1.888 e 1.998);
  - `p-soma-das-trocas` (extensão, numérica): para um número de dois algarismos B C, sem zero, a soma das trocas é
    B C + C B. Para quantos números de dois algarismos sem zero a soma das trocas é múltiplo de 9? → 9.
- **Erros previstos:** `e-ultimo-algarismo` (conceito: julga o 3 e o 9 pelo último algarismo, ou acha que o resto por 9
  é o último algarismo: resto 4 para 5.284); `e-soma-para-o-4` (conceito: usa a soma dos algarismos para o 4: 3.126 tem
  soma 12); `e-esquece-um-caso` (verificação: acha um algarismo que serve e não testa os outros: só o 0 em 8 B 1);
  `e-multiplo-errado` (execução: completa a soma até um múltiplo de 3 quando pedia 9: B = 1 em 5 2 B 4);
  `e-6-sem-o-2` (conceito: para o 6, confere só o 3 e esquece que tem de ser par: 4 algarismos em 7 2 B).
- **Referências** (todas na amostra de `multiplos-e-divisores`; lidas pelo planejador):
  - `ref-opm-2023-q2` (OPM, Categoria do 6º ano, 2023, Q2; "Só a estrutura: um número menos a soma dos seus algarismos
    é múltiplo de 9, porque 10 − 1, 100 − 1 e 1.000 − 1 são; daí o resto na divisão por 9 sai da soma dos algarismos")
    → `p-resto`. No PDF, só o bloco do Nível α.
  - `ref-obmep-2023-n1-f2-q4` (OBMEP, Nível 1, 2023, fase 2, Q4; "Só a estrutura: somas de três números de três
    algarismos iguais, com parcelas diferentes; toda soma é 111 vezes a soma dos algarismos usados, o que decide os
    resultados possíveis") → `p-repdigitos`. Na questão os resultados são 1.332 e 2.109; na aula, 1.554 a 1.998.
  - `ref-obm-2025-n1-q4` (OBM, Nível 1, 2025, Q4; "Só a estrutura: somar um número com os números formados trocando a
    ordem dos seus algarismos; decidir quando essa soma é múltiplo de 9 pela soma dos algarismos") → `p-soma-das-trocas`.
    Na questão, a "supersoma" de todas as ordens e o 2025; na aula, só dois algarismos.
- **Quadro:** "Problema" (`q-ancora-1` "3D72 é múltiplo de 9: D = ?", `q-ancora-2` "3 + 7 + 2 = 12 → 18 → D = 6",
  `q-de-3` "múltiplo de 3: D = 0, 3, 6 ou 9", `q-exemplo-2` "53B múltiplo de 4: 32 ou 36 → B = 2 ou 6"); "Três jeitos"
  (`q-soma` "12 + D = 18", `q-lista` "D de 0 a 9: somas de 12 a 21; só 18 serve", `q-noves` "3.672 = 3 × 999 + 6 × 99 +
  7 × 9 + 18"); "Variações" (`q-var-6` "6: par e múltiplo de 3", `q-var-23` "23 termina em 3 e não é múltiplo de 3");
  "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `com_algarismo(molde: &str, b: u64) -> u64` (troca a letra do molde "52B4" pelo algarismo) e
`servem(molde, k) -> Vec<u64>` (os algarismos de 0 a 9 que dão múltiplo de k). O texto falado de cada molde ("5 2 B 4")
é gerado do mesmo molde e conferido no enunciado.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-3-mais-7-mais-2 / r-proximo-multiplo-de-9 / r-18-menos-12 | num | 3, 7, 2 | 12 / 18 / 6 | conta; o menor múltiplo de 9 acima de 12 por busca; os três aparecem nas falas | — |
| ex-multiplo-de-9 | num | 52B4, 9 | 7 | `servem("52B4", 9)` = [7]; e 18 − 11 | 1 = torna a soma 12, múltiplo de 3 (e-multiplo-errado) |
| ex-quantos-de-3 | num | 52B4, 3 | 3 | `servem("52B4", 3).len()` ([1, 4, 7]) | 1 = só o primeiro que serve (e-esquece-um-caso) |
| ex-resto | num | 5.284 | 1 | 5284 % 9; e soma dos algarismos (19) % 9 | 4 = o último algarismo (e-ultimo-algarismo) |
| ex-multiplo-de-4 | num | 52B4, 4 | 5 | `servem("52B4", 4).len()` ([0, 2, 4, 6, 8]) | 3 = os B com soma 11 + B múltipla de 4 (e-soma-para-o-4); 1 (e-esquece-um-caso) |
| v-multiplo-de-9 | num | 6B35, 9 | 4 | `servem("6B35", 9)` = [4] | 1 = soma 15, múltiplo de 3 (e-multiplo-errado) |
| v-multiplo-de-6 | num | 72B, 6 | 2 | `servem("72B", 6).len()` ([0, 6]) | 4 = `servem("72B", 3).len()` (e-6-sem-o-2) |
| v-termina-em-3 | ME | 33, 63, 123, 23, 93 | "23" | todas terminam em 3; só a correta não é múltiplo de 3 | "33", "63", "123", "93" (são múltiplos: sem erro) |
| v-zero-ou-nove | num | 8B1, 9 | 2 | `servem("8B1", 9).len()` ([0, 9]) | 1 (e-esquece-um-caso) |
| v-9-e-10 | num | 9 e 10 | 180 | menor n de 100 a 999 com n % 90 == 0 | 120 = menor de três algarismos que é múltiplo de 3 e de 10 (e-multiplo-errado); 190 (sem erro) |
| v-regra | ME | n e a soma dos algarismos | "O mesmo resto" | cada alternativa é um predicado; para n de 1 a 5.000 a correta vale sempre e cada errada falha em algum n | "O resto que é o último algarismo" (e-ultimo-algarismo); "O mesmo quociente", "Restos que somam 9", "Resto 0, sempre" (sem erro) |
| sv-multiplo-de-6 | num | 47B, 6 | 1 | `servem("47B", 6).len()` ([4]) | 3 = `servem("47B", 3).len()` (e-6-sem-o-2) |
| s-multiplo-de-9 | num | 2B58, 9 | 3 | `servem("2B58", 9)` = [3] | 0 = soma 15, múltiplo de 3 (e-multiplo-errado) |
| s-multiplo-de-4 | ME | 3.126, 5.314, 7.218, 6.132, 2.250 | "6.132" | n % 4 para cada alternativa: só a correta dá 0 | "3.126" = soma dos algarismos 12, múltiplo de 4 (e-soma-para-o-4); "5.314" = termina em 4 (e-ultimo-algarismo); "7.218", "2.250" (sem erro) |
| s-resto | num | 4.444 | 7 | 4444 % 9; e soma 16 % 9 | 4 (e-ultimo-algarismo) |
| p-resto | num | 20.262.026 | 2 | 20262026 % 9; e soma 20 % 9 | 6 = o último algarismo (e-ultimo-algarismo) |
| p-repdigitos | ME | três de {111, …, 999}, diferentes | "1.888" | o conjunto das somas de 3 diferentes (combinações de 1 a 9) contém 1.554, 1.665, 1.776 e 1.998 e não contém 1.888; e 1888 % 111 ≠ 0 | "1.554", "1.665", "1.776", "1.998" (possíveis: sem erro) |
| p-soma-das-trocas | num | B, C de 1 a 9 | 9 | conta os pares com (10B + C + 10C + B) % 9 == 0 | 8 = só os de soma 9, sem o 99 (e-esquece-um-caso) |

Contas da exposição conferidas: "3 + 7 + 2 = 12", "18 − 12 = 6", "3 × 999 + 6 × 99 + 7 × 9 + 18" (o teste confere que a
expressão vale 3672), "3.672 ÷ 9 = 408", as somas "de 12 a 21", `servem("3D72", 3)` = [0, 3, 6, 9] e
`servem("53B", 4)` = [2, 6] com os números "32" e "36".

### Aula 2 — `divisores-e-multiplos`: "Divisores aos pares e múltiplos num intervalo"
- **topico:** "Múltiplos e divisores: lista de divisores e múltiplos num intervalo".
- **plano:** central: se d divide n, então n ÷ d também divide; os divisores vêm em pares d × (n ÷ d), e basta testar
  até o par se repetir. Os múltiplos de k de A a B são k vezes os números do primeiro quociente ao último: último −
  primeiro + 1. Difícil: contar pares e não divisores; no quadrado (6 × 6), contar o par do meio uma vez; não parar de
  testar antes do meio; não esquecer o "+ 1". Chave: escrever a lista em duas colunas (o menor e o maior de cada par) e
  parar quando d × d passa de n. Pré-requisito: tabuada; critérios de divisibilidade (aula 1); plantio de árvores
  (pontas, + 1).
- **Revisão:** `r-8-vezes-9` 8 × 9 = 72; `r-72-por-6` 72 ÷ 6 = 12; `r-7-vezes-15` 7 × 15 = 105.
- **Âncora:** uma professora quer arrumar 72 carteiras em fileiras, todas com o mesmo número de carteiras, sem sobrar
  nenhuma (vale 1 fileira só, ou 1 carteira por fileira). De quantos jeitos ela pode escolher o número de carteiras por
  fileira?
- **Exposição (no problema-âncora):** (1) **Pares de divisores:** 1 × 72, 2 × 36, 3 × 24, 4 × 18, 6 × 12 e 8 × 9: são 6
  pares e 12 divisores, então 12 jeitos. (2) **Testar até o meio:** testa 1, 2, …, 8 com os critérios; 8 × 8 = 64 ainda
  cabe em 72, mas 9 × 9 = 81 passa, então qualquer divisor maior que 8 já apareceu como o par de um menor. **Cuidado:**
  quem para de testar no 6 perde o par 8 × 9 e acha 10. **Incógnita variada (o outro lado do par):** com pelo menos 3
  fileiras e pelo menos 3 carteiras por fileira, servem 3, 4, 6, 8, 9, 12, 18 e 24: 8 jeitos. **Segundo exemplo
  (múltiplos num intervalo):** quantos múltiplos de 7 há de 100 a 200? O primeiro é 7 × 15 = 105 e o último é
  7 × 28 = 196: 28 − 15 + 1 = 14.
- **Exploração (problema novo: o número 48):** `ex-pares` (numérica) "Quantos pares d × q com d ≤ q dão 48?" → 5
  (método 1); `ex-divisores-de-48` (numérica) "Quantos divisores tem 48?" → 10 (método 2); `ex-com-pelo-menos-4`
  (numérica) "Com 48 carteiras, pelo menos 4 fileiras e pelo menos 4 carteiras por fileira: quantos jeitos?" → 4
  (incógnita variada); `ex-multiplos-de-6` (numérica) "Quantos múltiplos de 6 há de 50 a 150?" → 17 (segundo exemplo).
- **Variação:**
  - `v-divisores-de-90` (numérica): quantos divisores tem 90? → 12 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-quadrado` (numérica): quantos divisores tem 36? → 9 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-cinco-fileiras` (múltipla escolha): com 72 carteiras em 5 fileiras iguais, quantas carteiras ficam em cada
    fileira? → "Nenhum número: 72 não termina em 0 nem em 5" (alternativas 12, 13, 14, 15 e a correta) [impossibilidade;
    contraste; um_problema_muitas_variacoes];
  - `v-primo` (numérica): com 37 carteiras, de quantos jeitos? → 2 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-seis-divisores` (numérica): qual é o menor número que tem exatamente 6 divisores? → 12 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Quando n não é um quadrado perfeito, o número de divisores de n é" → "Par"
    [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "divisores em pares: d × (n ÷ d); pare quando d × d passa de n; no quadrado, o do meio conta uma
  vez" e "múltiplos de k de A a B: último quociente − primeiro + 1". `sv-divisores-de-100` (numérica) "Quantos divisores
  tem 100?" → 9.
- **Saída:** `s-divisores-de-84` (numérica) "Quantos divisores tem 84?" → 12; `s-multiplos-de-8` (numérica) "Quantos
  múltiplos de 8 há de 30 a 130?" → 13; `s-64-mudas` (numérica) "Uma horta terá 64 mudas em fileiras iguais, sem sobrar.
  De quantos jeitos dá para escolher o número de mudas por fileira?" → 7.
- **Prática:**
  - `p-liga` (base, numérica): numa fila de três casas, a primeira tem 3 e a última tem 5. Na do meio vai um número
    diferente desses, que tem um divisor comum maior que 1 com cada vizinho. Qual é o menor número possível? → 15;
  - `p-encadeado` (variação, numérica): de quantos jeitos dá para escrever 21 como a + b + c, com a < b < c, a divisor
    de b e b divisor de c? → 4;
  - `p-anos-certinhos` (extensão, numérica): um ano é "certinho" quando é múltiplo do número formado pelos seus dois
    últimos algarismos (que não podem ser 00); por exemplo, 2025 é certinho porque 2.025 ÷ 25 = 81. Quantos anos
    certinhos há de 2101 a 2199? → 23.
- **Erros previstos:** `e-conta-pares` (conceito: conta os pares e diz que é o número de divisores: 6 para 72);
  `e-esquece-o-1-e-o-numero` (execução: esquece o 1 ou o próprio número na lista: 8 para 48, 0 para 37);
  `e-conta-o-par-duas-vezes` (execução: num quadrado, conta 6 × 6 como dois divisores: 10 para 36);
  `e-esquece-o-mais-1` (execução: nos múltiplos de um intervalo, faz último − primeiro e esquece o + 1: 13 em vez de 14);
  `e-para-cedo` (verificação: para de testar antes do par do meio e perde divisores: 10 para 72).
- **Referências** (todas na amostra de `multiplos-e-divisores`; lidas pelo planejador):
  - `ref-obmep-2024-n1-f2-q4` (OBMEP, Nível 1, 2024, fase 2, Q4; "Só a estrutura: círculos ligados recebem números
    diferentes que têm um divisor comum maior que 1; escolher números que liguem os vizinhos dados, com o menor maior
    número possível") → `p-liga`. Na questão é um diagrama de círculos; na aula, uma fila de três casas.
  - `ref-opm-2022-q4` (OPM, Categoria do 6º ano, 2022, Q4; "Só a estrutura: escrever um número como soma de três números
    crescentes, cada um divisor do seguinte; procurar os jeitos testando o primeiro e o segundo") → `p-encadeado`. Na
    questão pede-se o menor número com a propriedade e outros itens; na aula, quantos jeitos para o 21.
  - `ref-obm-2025-n1-q1` (OBM, Nível 1, 2025, Q1; "Só a estrutura: um ano dividido pelo número dos seus dois últimos
    algarismos; como o ano é um múltiplo de 100 mais esse número, basta esse número dividir o múltiplo de 100") →
    `p-anos-certinhos`. Na questão, os anos depois de 2025 e de 1900 a 1999; na aula, de 2101 a 2199.
- **Quadro:** "Problema" (`q-ancora-1` "72 carteiras em fileiras iguais: quantos jeitos?", `q-ancora-2` "12 divisores →
  12 jeitos", `q-pelo-menos-3` "pelo menos 3 e 3: 3, 4, 6, 8, 9, 12, 18, 24 → 8 jeitos", `q-exemplo-2` "7 × 15 = 105 até
  7 × 28 = 196 → 28 − 15 + 1 = 14"); "Dois jeitos" (`q-pares` "1 × 72, 2 × 36, 3 × 24, 4 × 18, 6 × 12, 8 × 9",
  `q-ate-8` "8 × 8 = 64 cabe; 9 × 9 = 81 passa: teste de 1 a 8"); "Variações" (`q-var-quadrado` "36: 6 × 6 conta uma vez
  → 9", `q-var-primo` "37: 1 × 37 → 2"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `multiplos_entre(k, a, b) -> usize` (conta de a a b) e `jeitos(n, minimo)` (divisores d com
`minimo ≤ d ≤ n ÷ minimo`). Os divisores vêm de `divisores` do `main.rs` (decisão 2).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-8-vezes-9 / r-72-por-6 / r-7-vezes-15 | num | — | 72 / 12 / 105 | conta; aparecem nas falas | — |
| ex-pares | num | 48 | 5 | divisores d de 48 com d × d ≤ 48 | — |
| ex-divisores-de-48 | num | 48 | 10 | `divisores(48).len()` | 5 = pares (e-conta-pares); 8 = sem o 1 e o 48 (e-esquece-o-1-e-o-numero) |
| ex-com-pelo-menos-4 | num | 48, mínimo 4 | 4 | `jeitos(48, 4)` = [4, 6, 8, 12] | 2 = os pares (4, 12) e (6, 8) (e-conta-pares) |
| ex-multiplos-de-6 | num | 6, de 50 a 150 | 17 | `multiplos_entre(6, 50, 150)`; e 25 − 9 + 1 | 16 = 25 − 9 (e-esquece-o-mais-1) |
| v-divisores-de-90 | num | 90 | 12 | `divisores(90).len()` | 6 (e-conta-pares) |
| v-quadrado | num | 36 | 9 | `divisores(36).len()` | 10 = 2 × 5 pares, o 6 contado duas vezes (e-conta-o-par-duas-vezes) |
| v-cinco-fileiras | ME | 72 e 5 | "Nenhum número: 72 não termina em 0 nem em 5" | 72 % 5 ≠ 0 (`confere_gabarito(p, None)`); cada alternativa k dá 5 × k ≠ 72 | "14" ≈ 72 ÷ 5 (sem erro); "12", "13", "15" (sem erro) |
| v-primo | num | 37 | 2 | `divisores(37).len()` | 0 = sem o 1 e o 37 (e-esquece-o-1-e-o-numero) |
| v-seis-divisores | num | 6 divisores | 12 | menor n de 1 a 500 com `divisores(n).len() == 6` | — |
| v-regra | ME | n não quadrado | "Par" | para n de 2 a 500 não quadrados, cada alternativa é um predicado sobre `divisores(n).len()`; só a correta vale em todos | "Ímpar" (e-conta-o-par-duas-vezes); "Sempre 2", "Igual a n ÷ 2", "Múltiplo de 4" (sem erro) |
| sv-divisores-de-100 | num | 100 | 9 | `divisores(100).len()` | 10 (e-conta-o-par-duas-vezes); 5 (e-conta-pares) |
| s-divisores-de-84 | num | 84 | 12 | `divisores(84).len()` | 6 (e-conta-pares); 10 = só os achados testando até 6, com seus pares (e-para-cedo) |
| s-multiplos-de-8 | num | 8, de 30 a 130 | 13 | `multiplos_entre(8, 30, 130)`; e 16 − 4 + 1 | 12 (e-esquece-o-mais-1) |
| s-64-mudas | num | 64 | 7 | `divisores(64).len()` | 8 (e-conta-o-par-duas-vezes) |
| p-liga | num | vizinhos 3 e 5 | 15 | menor n de 2 a 100, diferente de 3 e 5, com mdc(n, 3) > 1 e mdc(n, 5) > 1 (mdc por Euclides no módulo) | — |
| p-encadeado | num | 21 | 4 | conta (a, b, c) com a < b < c, a + b + c = 21, b % a == 0 e c % b == 0: (1, 2, 18), (1, 4, 16), (1, 5, 15), (3, 6, 12) | 3 = sem o (3, 6, 12), testando só a = 1 (e-para-cedo) |
| p-anos-certinhos | num | de 2101 a 2199 | 23 | conta os anos n com n % (n % 100) == 0; e confere que é `divisores(2100)` abaixo de 100; o teste também confere a questão real (os três depois de 2025 são 2040, 2050 e 2080) sem citá-la na aula | 16 = só os divisores de dois algarismos (e-esquece-o-1-e-o-numero) |

Contas da exposição conferidas: os seis pares de 72 (gerados de `divisores(72)`), "8 × 8 = 64", "9 × 9 = 81", a lista
"3, 4, 6, 8, 9, 12, 18, 24" (`jeitos(72, 3)`), "7 × 15 = 105", "7 × 28 = 196", "28 − 15 + 1 = 14"
(`multiplos_entre(7, 100, 200)`) e o "10" de quem para no 6.

### Aula 3 — `primos-e-fatoracao`: "Primos e fatoração: os tijolos dos números"
- **topico:** "Primos e fatoração".
- **plano:** central: todo número maior que 1 é um produto de primos, de um jeito só; a fatoração mostra se ele é
  quadrado perfeito (cada primo aparece um número par de vezes) e quantos divisores tem (para cada primo, de 0 até o
  número de vezes que ele aparece; multiplicam-se as escolhas). Difícil: parar a árvore num número que não é primo (4,
  9, 15); perder um fator; para virar quadrado, completar **todos** os primos sem par; no número de divisores, lembrar da
  escolha "0 vezes". Chave: escrever a fatoração em fila, com os primos iguais juntos, e marcar os pares. Pré-requisito:
  tabuada; critérios de divisibilidade (aula 1); divisores em pares (aula 2).
- **Revisão:** `r-18-vezes-10` 18 × 10 = 180; `r-45-por-3` 45 ÷ 3 = 15; `r-30-vezes-30` 30 × 30 = 900.
- **Âncora:** qual é o menor número inteiro positivo pelo qual se multiplica 180 para obter um quadrado perfeito (um
  número que é outro número vezes ele mesmo, como 900 = 30 × 30)?
- **Exposição (no problema-âncora):** (1) **Árvore de fatores:** 180 = 18 × 10 = 2 × 9 × 2 × 5 = 2 × 2 × 3 × 3 × 5. Em
  pares: (2 × 2) e (3 × 3); o 5 fica sozinho, então falta um 5: 180 × 5 = 900 = 30 × 30. (2) **Escada de divisões:**
  180 ÷ 2 = 90, 90 ÷ 2 = 45, 45 ÷ 3 = 15, 15 ÷ 3 = 5, 5 ÷ 5 = 1: os mesmos primos, 2, 2, 3, 3 e 5. (3) **Testar os
  múltiplos:** 360, 540 e 720 não são quadrados; 900 = 30 × 30 é, e 900 ÷ 180 = 5. **Incógnita variada (outra coisa que a
  fatoração diz):** quantos divisores tem 180? Para o 2, de 0 a 2 vezes (3 escolhas); para o 3, também 3; para o 5, de 0
  a 1 (2 escolhas): 3 × 3 × 2 = 18. **Segundo exemplo:** fatorar 1.001: não é múltiplo de 2, 3 nem 5; 1.001 ÷ 7 = 143,
  e 143 = 11 × 13, então 1.001 = 7 × 11 × 13.
- **Exploração (problema novo: o número 240):** `ex-fatoracao` (múltipla escolha) "Qual é a fatoração de 240 em primos?"
  → "2 × 2 × 2 × 2 × 3 × 5" (métodos 1 e 2); `ex-quadrado` (numérica) "Qual é o menor número pelo qual se multiplica
  240 para obter um quadrado perfeito?" → 15; `ex-menor-quadrado` (múltipla escolha) "Qual é o menor quadrado perfeito
  que é múltiplo de 240?" → "3.600" (método 3); `ex-divisores` (numérica) "Quantos divisores tem 240?" → 20 (incógnita
  variada).
- **Variação:**
  - `v-252` (numérica): qual é o menor número pelo qual se multiplica 252 para obter um quadrado perfeito? → 7 [padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-cubo` (numérica): qual é o menor número pelo qual se multiplica 12 para obter um cubo perfeito (como 8 = 2 × 2 × 2
    ou 27 = 3 × 3 × 3)? → 18 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-soma-51` (múltipla escolha): quais dois primos somam 51? → "Nenhum par: um deles teria de ser 2, e 49 = 7 × 7 não
    é primo" (alternativas "2 e 49", "4 e 47", "13 e 38", "11 e 40" e a correta) [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-um-primo-so` (numérica): quantos divisores tem 2 × 2 × 2 × 2 × 2 × 2 (= 64)? → 7 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-dez-divisores` (numérica): qual é o menor número que tem exatamente 10 divisores? → 48 [inversao; separacao;
    um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Um número é quadrado perfeito exatamente quando, na fatoração em primos," → "Cada
    primo aparece um número par de vezes" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "fatore até sobrarem só primos; para quadrado, cada primo um número par de vezes" e "divisores:
  para cada primo, (vezes + 1) escolhas; multiplique". `sv-divisores-de-72` (numérica) "Quantos divisores tem 72 = 2 × 2
  × 2 × 3 × 3?" → 12.
- **Saída:** `s-fatoracao-150` (múltipla escolha) "Qual é a fatoração de 150 em primos?" → "2 × 3 × 5 × 5";
  `s-quadrado-98` (numérica) "Qual é o menor número pelo qual se multiplica 98 para obter um quadrado perfeito?" → 2;
  `s-divisores-108` (numérica) "Quantos divisores tem 2 × 2 × 3 × 3 × 3 (= 108)?" → 12.
- **Prática:**
  - `p-tabela-de-primos` (base, numérica): numa tabela de 2 linhas e 2 colunas, cada casa tem um número primo. O
    produto da linha de cima é 21, o da linha de baixo é 10, o da coluna da esquerda é 14 e o da coluna da direita é 15.
    Que primo está na casa de cima, à esquerda? → 7;
  - `p-tirar-fatores` (variação, numérica): no produto 1 × 2 × 3 × 4 × 5 × 6 × 7 × 8, quantos fatores, no mínimo, é
    preciso apagar para que o resultado seja um quadrado perfeito? → 3;
  - `p-troca-o-maior` (extensão, numérica): comece com 77. A cada passo, fatore o número e troque o maior primo p da
    fatoração (todas as vezes que ele aparece) por p + 1; pare quando sobrarem só fatores 2. Quantos números tem a
    sequência, contando o 77? → 4.
- **Erros previstos:** `e-fator-nao-primo` (conceito: para a árvore num número que não é primo: 2 × 2 × 4 × 3 × 5, ou
  acha 49 primo); `e-perde-um-fator` (execução: perde um fator na escada ou na árvore: 2 × 2 × 2 × 3 × 5 para 240);
  `e-completa-um-so` (estratégia: para virar quadrado, completa só um dos primos sem par: 240 × 5 = 1.200);
  `e-esquece-o-zero` (conceito: no número de divisores, multiplica as vezes sem somar 1, esquecendo a escolha "0 vezes":
  4 × 1 × 1 = 4 para 240); `e-soma-as-escolhas` (conceito: soma as escolhas em vez de multiplicar: 5 + 2 + 2 = 9).
- **Referências** (todas na amostra de `primos-e-fatoracao`; lidas pelo planejador):
  - `ref-obmep-2019-n1-q7` (OBMEP, Nível 1, 2019, fase 1, Q7; "Só a estrutura: casas preenchidas com primos e o produto
    de cada linha e coluna dado; fatorar os produtos e cruzar os fatores nas casas comuns") → `p-tabela-de-primos`. Na
    questão é uma cruzadinha maior (produtos 294, 462, 495, 84 e 150); na aula, uma tabela 2 × 2.
  - `ref-obmep-2025-n1-q16` (OBMEP, Nível 1, 2025, fase 1, Q16; "Só a estrutura: apagar o menor número de fatores do
    produto 1 × 2 × … × n para sobrar um quadrado perfeito; olhar quantas vezes cada primo aparece") → `p-tirar-fatores`.
    Na questão vai até 10 (resposta 1); na aula, até 8 (resposta 3).
  - `ref-obm-2024-n1-q4` (OBM, Nível 1, 2024, Q4; "Só a estrutura: na fatoração, trocar o maior primo p por p + 1 e
    fatorar de novo, até sobrar uma potência de 2; contar os termos da sequência") → `p-troca-o-maior`. Na questão o
    exemplo começa em 300; na aula, em 77.
- **Quadro:** "Problema" (`q-ancora-1` "180 × ? = quadrado perfeito", `q-ancora-2` "180 × 5 = 900 = 30 × 30",
  `q-divisores` "divisores de 180: 3 × 3 × 2 = 18", `q-exemplo-2` "1.001 = 7 × 11 × 13"); "Três jeitos" (`q-arvore` "180
  = 18 × 10 = 2 × 9 × 2 × 5 = 2 × 2 × 3 × 3 × 5", `q-escada` "180, 90, 45, 15, 5, 1: divide por 2, 2, 3, 3, 5",
  `q-testar` "360, 540, 720: não; 900 = 30 × 30"); "Variações" (`q-var-cubo` "cubo: trios → 12 × 18 = 216 = 6 × 6 × 6",
  `q-var-51` "51 é ímpar: um primo seria 2, e 49 = 7 × 7"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `e_primo(n)`, `e_quadrado(n)`, `e_cubo(n)`, `menor_para_quadrado(n)` (busca k de 1 a 1.000 com
`e_quadrado(n × k)`) e `numero_de_divisores_pela_fatoracao(n)` (produto de "vezes + 1"), conferido contra
`divisores(n).len()` do `main.rs` para n de 2 a 2.000. As alternativas de fatoração são listas de fatores geradas do
texto ("2 × 2 × 4 × 3 × 5" → [2, 2, 4, 3, 5]).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-18-vezes-10 / r-45-por-3 / r-30-vezes-30 | num | — | 180 / 15 / 900 | conta; aparecem nas falas | — |
| ex-fatoracao | ME | 240 | "2 × 2 × 2 × 2 × 3 × 5" | cada alternativa vira lista; só a correta tem produto 240 e todos os fatores primos; e é igual a `fatoracao(240)` | "2 × 2 × 4 × 3 × 5" e "2 × 2 × 2 × 2 × 15" (produto 240, fator não primo: e-fator-nao-primo); "2 × 2 × 2 × 3 × 5" (= 120: e-perde-um-fator); "2 × 2 × 2 × 2 × 3 × 3 × 5" (= 720: sem erro) |
| ex-quadrado | num | 240 | 15 | `menor_para_quadrado(240)` | 3 e 5 = completa só um primo (e-completa-um-so) |
| ex-menor-quadrado | ME | 240 | "3.600" | menor múltiplo de 240 que é quadrado (busca até 100.000) | "1.200" = 240 × 5 e "720" = 240 × 3 (e-completa-um-so); "2.400", "57.600" (sem erro) |
| ex-divisores | num | 240 | 20 | `divisores(240).len()`; e (4 + 1) × (1 + 1) × (1 + 1) | 4 = 4 × 1 × 1 (e-esquece-o-zero); 9 = 5 + 2 + 2 (e-soma-as-escolhas) |
| v-252 | num | 252 | 7 | `menor_para_quadrado(252)` | — |
| v-cubo | num | 12 | 18 | menor k com `e_cubo(12 × k)` | 3 = completa um par, e não um trio (sem erro) |
| v-soma-51 | ME | 51 | "Nenhum par: …" | nenhum par de primos soma 51 (`confere_gabarito(p, None)`); cada alternativa tem um número não primo | "2 e 49", "4 e 47" (e-fator-nao-primo); "13 e 38", "11 e 40" (sem erro) |
| v-um-primo-so | num | 64 | 7 | `divisores(64).len()` | 6 (e-esquece-o-zero) |
| v-dez-divisores | num | 10 divisores | 48 | menor n de 1 a 2.000 com `divisores(n).len() == 10` | — |
| v-regra | ME | n | "Cada primo aparece um número par de vezes" | cada alternativa é um predicado sobre `fatoracao(n)`; para n de 2 a 2.000 só a correta coincide com `e_quadrado` | "Cada primo aparece pelo menos duas vezes" (falha em 8: sem erro); "Aparece o primo 2", "Todos os primos são diferentes", "Cada primo aparece um número ímpar de vezes" (sem erro) |
| sv-divisores-de-72 | num | 72 | 12 | `divisores(72).len()`; e 4 × 3 | 6 = 3 × 2 (e-esquece-o-zero); 7 = 4 + 3 (e-soma-as-escolhas) |
| s-fatoracao-150 | ME | 150 | "2 × 3 × 5 × 5" | como em `ex-fatoracao` | "2 × 3 × 25" e "2 × 5 × 15" (e-fator-nao-primo); "2 × 3 × 5" e "3 × 5 × 5" (e-perde-um-fator) |
| s-quadrado-98 | num | 98 | 2 | `menor_para_quadrado(98)` | 7 (sem erro) |
| s-divisores-108 | num | 108 | 12 | `divisores(108).len()`; e 3 × 4 | 6 = 2 × 3 (e-esquece-o-zero); 7 = 3 + 4 (e-soma-as-escolhas) |
| p-tabela-de-primos | num | linhas 21 e 10; colunas 14 e 15 | 7 | busca (a, b, c, d) primos até 30 com a × b = 21, c × d = 10, a × c = 14, b × d = 15: único (7, 3, 2, 5) | — |
| p-tirar-fatores | num | 1 × … × 8 | 3 | menor tamanho de subconjunto de {1, …, 8} cuja retirada deixa um quadrado (busca por tamanho crescente); o teste também confere a questão real (até 10 → 1) sem citá-la na aula | 2 = apaga só o 5 e o 7 (e-completa-um-so) |
| p-troca-o-maior | num | 77 | 4 | simula: 77, 84, 96, 128 (`fatoracao` a cada passo) | 3 = sem contar o 77 (sem erro) |

Contas da exposição conferidas: "18 × 10", "2 × 2 × 3 × 3 × 5" (= `fatoracao(180)`), os quocientes da escada "90", "45",
"15", "5", "1", "180 × 5 = 900", "30 × 30", "360", "540", "720" (múltiplos de 180 que não são quadrados), "3 × 3 × 2 =
18" (= `divisores(180).len()`), "1.001 ÷ 7 = 143", "11 × 13" e "7 × 11 × 13" (= `fatoracao(1001)`).

### Aula 4 — `paridade`: "Paridade: o que não muda de par para ímpar"
- **topico:** "Paridade".
- **plano:** central: quando um processo se repete, procure o que não muda a cada passo (a paridade de uma soma, de uma
  contagem); se o fim pedido tem a paridade contrária, ele é impossível, por mais tentativas que se façam. Difícil: achar
  que ímpar menos ímpar dá ímpar; confundir a regra da soma com a da diferença; concluir "impossível" só porque as
  tentativas falharam, ou "possível" por um exemplo só; usar um invariante que não vale para a regra nova (virar 3
  moedas não é como virar 2). Chave: par ± par = par, ímpar ± ímpar = par, par ± ímpar = ímpar; então a + b e a − b têm a
  mesma paridade. Pré-requisito: par e ímpar; soma de 1 a n; múltiplos de 2 (aula 1).
- **Revisão:** `r-soma-1-a-10` 1 + 2 + … + 10 = 55; `r-7-mais-3` 7 + 3 = 10; `r-7-menos-3` 7 − 3 = 4.
- **Âncora:** na lousa estão os números de 1 a 10. A cada passo, a Bia apaga dois números e escreve a diferença entre o
  maior e o menor. Depois de 9 passos sobra um número só. Esse número pode ser 4?
- **Exposição (no problema-âncora):** (1) **Casos pequenos:** com 1, 2 e 3 (soma 6), o que sobra é sempre par (0 ou 2);
  com 1 a 10, um jeito de jogar: (10, 9), (8, 7), (6, 5), (4, 3), (2, 1) dão cinco 1; depois 1 e 1 dão 0 duas vezes; 0 e
  0 dão 0; 0 e 1 dão 1. Sobra 1, ímpar. Um exemplo não prova nada sozinho. (2) **A soma não muda de paridade:** a + b e
  a − b são os dois pares ou os dois ímpares (7 + 3 = 10 e 7 − 3 = 4); trocar a e b por a − b tira da soma um número par.
  A soma começa em 55, ímpar, e fica ímpar até o fim; então o último número é ímpar e não pode ser 4. (3) **Contar os
  ímpares:** apagar dois ímpares e escrever um par tira 2 ímpares; nos outros casos, o número de ímpares não muda. Começa
  com 5 ímpares, e a quantidade fica ímpar: no fim, 1 ímpar. **Incógnita variada (o que pode sobrar):** pode sobrar 1
  (o jogo acima), mas nunca um par. **Segundo exemplo (moedas):** 7 moedas, todas com cara. A cada jogada viram-se
  exatamente 2 moedas. O número de coroas muda em 0 ou em 2, e começa em 0: fica sempre par. Para todas ficarem com
  coroa, seriam 7 coroas, ímpar: impossível.
- **Exploração (problema novo: os números de 1 a 8, com a mesma regra):** `ex-soma-1-a-8` (numérica) "Quanto é a soma
  de 1 a 8?" → 36 (método 2); `ex-impares-depois` (numérica) "Se a primeira jogada apagar o 3 e o 5, quantos ímpares
  ficam na lousa?" → 2 (método 3); `ex-paridade-final` (múltipla escolha) "O número que sobra no fim é" → "Sempre par";
  `ex-pode-sobrar` (múltipla escolha) "Qual destes pode sobrar no fim?" → "0" (alternativas 0, 1, 3, 7 e 36; incógnita
  variada).
- **Variação:**
  - `v-1-a-6` (múltipla escolha): com os números de 1 a 6 e a regra da diferença, o número que sobra é → "Sempre ímpar"
    [padrao; separacao; um_problema_muitas_variacoes];
  - `v-tres-moedas` (múltipla escolha): 10 moedas, todas com cara. A cada jogada viram-se exatamente 3 moedas. Qual é o
    menor número de jogadas para todas ficarem com coroa? → "4" (alternativas 3, 4, 5, 10 e "Nenhum: é impossível")
    [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-nove-moedas` (múltipla escolha): 9 moedas, 4 com coroa e 5 com cara. Virando 2 por jogada, com quantas jogadas
    todas ficam com coroa? → "Nenhum: o número de coroas fica sempre par" (alternativas 1, 2, 3, 5 e a correta)
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-maior-final` (numérica): com os números de 1 a 6 e a regra da diferença, qual é o maior número que pode sobrar? →
    5 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-qual-apagou` (múltipla escolha): na lousa estavam os números de 1 a 7, e alguém apagou um deles antes de começar.
    Com a regra da diferença, no fim sobrou 2. Qual número pode ter sido apagado? → "O 2, o 4 ou o 6" [inversao;
    separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Trocando dois números a e b (a maior ou igual a b) por a − b, a soma de todos os
    números da lousa" → "Diminui um número par" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "procure o que não muda: a paridade da soma, ou de quantas moedas têm coroa" e "se o fim pedido
  tem a outra paridade, é impossível; se tem a mesma, mostre um jeito". `sv-1-a-9` (múltipla escolha) "Com os números de
  1 a 9 e a regra da diferença, o último número pode ser 8?" → "Não: ele é sempre ímpar".
- **Saída:** `s-1-a-5` (múltipla escolha) "Com os números de 1 a 5 e a regra da diferença, qual destes pode sobrar?" →
  "1" (alternativas 0, 1, 2, 4 e 15); `s-seis-moedas` (múltipla escolha) "Seis moedas, todas com cara; virando 2 por
  jogada, dá para ficar com exatamente 3 coroas?" → "Não: o número de coroas é sempre par"; `s-pares-no-maximo`
  (numérica) "Cinco números inteiros positivos somam 31. Quantos deles, no máximo, podem ser pares?" → 4.
- **Prática:**
  - `p-pesos` (base, múltipla escolha): a Nina tem 7 pesos, de 1, 2, 3, 4, 5, 6 e 7 quilos. Ela põe 6 deles numa
    balança de dois pratos, deixa 1 de fora, e a balança fica equilibrada. Qual peso pode ter ficado de fora? → "O de 2,
    o de 4 ou o de 6 quilos";
  - `p-pedacos` (variação, múltipla escolha): numa caixa há 4 cartões. A cada vez, a Lia pega um pedaço e o rasga em 3,
    ou o Téo pega um pedaço e o rasga em 7, e os pedaços voltam para a caixa. Qual destes números de pedaços pode
    aparecer na caixa? → "100" (alternativas 51, 75, 99, 100 e 2.025);
  - `p-trocas` (extensão, múltipla escolha): o Rui, a Sol e o Téo estão sentados em fila, nessa ordem. Exatamente 7
    vezes, dois deles trocam de lugar. Qual destas ordens pode aparecer no fim? → "Sol, Rui, Téo" (alternativas "Rui,
    Sol, Téo", "Sol, Téo, Rui", "Téo, Rui, Sol", "Sol, Rui, Téo" e "Nenhuma: é impossível").
- **Erros previstos:** `e-testa-um-caso` (verificação: conclui por um exemplo só, ou diz "impossível" porque não achou
  um jeito, sem o invariante); `e-impar-menos-impar` (conceito: acha que ímpar menos ímpar dá ímpar: conta 3 ímpares
  depois de apagar 3 e 5); `e-confunde-soma-com-diferenca` (leitura: trata a regra da diferença como a da soma: acha que
  sobra sempre 36); `e-invariante-errado` (estratégia: usa um invariante que não vale para a regra nova: acha que virar
  3 moedas também deixa a paridade das coroas fixa).
- **Referências** (todas na amostra de `paridade`; lidas pelo planejador):
  - `ref-canguru-2023-e-q10` (Canguru de Matemática Brasil, Nível E, 2023, Q10; "Só a estrutura: pesos de 1 a n, um
    fica de fora e os outros equilibram uma balança; a soma dos que ficam tem de ser par, e depois se confere a divisão")
    → `p-pesos`. Na questão são 6 pesos e a figura já põe dois deles nos pratos (resposta única); na aula, 7 pesos e
    três respostas.
  - `ref-obmep-2024-n1-f2-q2` (OBMEP, Nível 1, 2024, fase 2, Q2; "Só a estrutura: pedaços de papel numa cesta, cortados
    em 3 ou em 5 partes que voltam para a cesta; cada corte soma um número par de pedaços, então a paridade do total não
    muda") → `p-pedacos`. Na questão começa com 3 pedaços e o alvo é 2024; na aula, 4 pedaços, cortes em 3 ou 7.
  - `ref-opm-2023-q3` (OPM, Categoria do 6º ano, 2023, Q3; "Só a estrutura: três pessoas trocam objetos dois a dois
    muitas vezes; cada troca inverte o sentido de 'quem vence quem', e o número de trocas, par ou ímpar, decide o
    resultado") → `p-trocas`. No PDF, só o bloco do Nível α. Na questão são objetos de pedra, papel e tesoura; na aula,
    lugares numa fila.
- **Quadro:** "Problema" (`q-ancora-1` "1 a 10: troca dois pela diferença; sobra 4?", `q-ancora-2` "soma 55, ímpar →
  o último é ímpar → não", `q-um-jeito` "(10, 9), (8, 7), (6, 5), (4, 3), (2, 1) → cinco 1 → sobra 1", `q-exemplo-2` "7
  moedas, vira 2: coroas mudam 0 ou 2 → sempre par → 7 coroas: não"); "Três jeitos" (`q-casos` "1, 2, 3: soma 6 → sobra
  par", `q-soma` "a + b e a − b: mesma paridade (7 + 3 = 10, 7 − 3 = 4)", `q-impares` "ímpares: mudam 0 ou 2; começam 5
  → ficam ímpares"); "Variações" (`q-var-tres` "vira 3: a paridade muda a cada jogada → 4 jogadas", `q-var-nove` "4
  coroas, vira 2: sempre par → 9 coroas: não"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula (decisão 3): `finais`, `jogadas`, e `trocas(k)` (ordens alcançáveis com exatamente k trocas, a partir
de `permutacoes` de três nomes). `p-pedacos` usa busca dos totais alcançáveis até 3.000. `p-pesos` usa os subconjuntos
dos 6 pesos que ficam.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-soma-1-a-10 / r-7-mais-3 / r-7-menos-3 | num | — | 55 / 10 / 4 | conta; aparecem nas falas | — |
| ex-soma-1-a-8 | num | 1 a 8 | 36 | soma | — |
| ex-impares-depois | num | 1 a 8, apaga 3 e 5, escreve 2 | 2 | conta os ímpares da nova lista | 3 = acha 5 − 3 ímpar (e-impar-menos-impar) |
| ex-paridade-final | ME | 1 a 8 | "Sempre par" | `finais(1..=8)` = {0, 2, 4, 6, 8}: cada alternativa é um predicado sobre esse conjunto; só a correta vale | "Pode ser par ou ímpar" (e-testa-um-caso); "Sempre 36" (e-confunde-soma-com-diferenca); "Sempre ímpar", "Sempre 0" (sem erro) |
| ex-pode-sobrar | ME | 1 a 8 | "0" | só a correta está em `finais(1..=8)` | "36" (e-confunde-soma-com-diferenca); "1", "3", "7" (sem erro) |
| v-1-a-6 | ME | 1 a 6 | "Sempre ímpar" | `finais(1..=6)` = {1, 3, 5} | "Pode ser par ou ímpar" (e-testa-um-caso); "Sempre 21" (e-confunde-soma-com-diferenca); "Sempre par", "Sempre 1" (sem erro) |
| v-tres-moedas | ME | 10 moedas, vira 3, de 0 a 10 coroas | "4" | `jogadas(10, 0, 3)[10]` = 4 | "Nenhum: é impossível" (e-invariante-errado); "3", "5", "10" (sem erro) |
| v-nove-moedas | ME | 9 moedas, 4 coroas, vira 2 | "Nenhum: …" | 9 não está em `jogadas(9, 4, 2)` (`confere_gabarito(p, None)`) | "5" = 9 − 4, uma coroa por jogada (e-invariante-errado); "1", "2", "3" (sem erro) |
| v-maior-final | num | 1 a 6 | 5 | máximo de `finais(1..=6)` | 21 = a soma (e-confunde-soma-com-diferenca); 6 = o maior da lousa (sem erro) |
| v-qual-apagou | ME | 1 a 7, um apagado, sobrou 2 | "O 2, o 4 ou o 6" | os x de 1 a 7 com 2 em `finais` da lista sem x = {2, 4, 6}; cada alternativa é um conjunto e só a correta é igual | "Qualquer um" (e-testa-um-caso); "O 1, o 3, o 5 ou o 7", "Só o 7", "Nenhum: é impossível" (sem erro) |
| v-regra | ME | a ≥ b de 0 a 40 | "Diminui um número par" | (a + b) − (a − b) para todos os pares; cada alternativa é um predicado sobre essa queda | "Fica igual" (e-confunde-soma-com-diferenca); "Diminui um número ímpar" (e-impar-menos-impar); "Diminui 1", "Pode aumentar" (sem erro) |
| sv-1-a-9 | ME | 1 a 9 | "Não: ele é sempre ímpar" | 8 não está em `finais(1..=9)` = {1, 3, 5, 7, 9} | "Sim, se começar pelo 9" (e-testa-um-caso); "Não: ele é sempre 45" (e-confunde-soma-com-diferenca); "Sim", "Não: ele é sempre 0" (sem erro) |
| s-1-a-5 | ME | 1 a 5 | "1" | só a correta está em `finais(1..=5)` = {1, 3, 5} | "15" (e-confunde-soma-com-diferenca); "0", "2", "4" (sem erro) |
| s-seis-moedas | ME | 6 moedas, vira 2, alvo 3 | "Não: o número de coroas é sempre par" | 3 não está em `jogadas(6, 0, 2)` | "Sim, com 3 jogadas" = uma coroa por jogada (e-invariante-errado); "Sim, com 2 jogadas" (e-testa-um-caso); "Sim, com 1 jogada", "Sim, com 4 jogadas" (sem erro) |
| s-pares-no-maximo | num | 5 números, soma 31 | 4 | para cada número de pares de 0 a 5: com 5 pares a soma é par (não dá 31); com 4, o exemplo 2 + 4 + 6 + 8 + 11 = 31 | 5 = todos pares (sem erro) |
| p-pesos | ME | 1 a 7, um de fora | "O de 2, o de 4 ou o de 6 quilos" | para cada x, há subconjunto dos 6 que ficam com metade da soma: x ∈ {2, 4, 6}; cada alternativa é um conjunto | "Só o de 4 quilos" (e-testa-um-caso); "O de 1, o de 3, o de 5 ou o de 7 quilos", "Só o de 7 quilos", "Qualquer um" (sem erro) |
| p-pedacos | ME | começa em 4; + 2 ou + 6 | "100" | totais alcançáveis até 3.000; só a correta está entre eles | "51", "75", "99", "2.025" (sem erro) |
| p-trocas | ME | Rui, Sol, Téo; 7 trocas | "Sol, Rui, Téo" | `trocas(7)` = as 3 ordens com uma troca de diferença; só a correta está entre elas | "Rui, Sol, Téo" = a ordem do começo (e-testa-um-caso); "Sol, Téo, Rui", "Téo, Rui, Sol", "Nenhuma: é impossível" (sem erro) |

Contas da exposição conferidas: "7 + 3 = 10", "7 − 3 = 4", "55" (= soma de 1 a 10), o jogo do quadro `q-um-jeito`
(simulado passo a passo, termina em 1), 1 ∈ `finais(1..=10)` e nenhum par em `finais(1..=10)`, `finais([1, 2, 3])` =
{0, 2}, "5 ímpares" e `jogadas(7, 0, 2)` sem o 7.

## Paralelismo
Este bloco roda **em paralelo com o bloco 4** (`aulas-padroes-e-equacoes`), cada um no seu worktree, criados depois dos
merges dos blocos 1 a 3 (e da feature `aulas-infra-algarismos`, se o passo 0 a pedir):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-padroes-e-equacoes` / `feat/aulas-padroes-e-equacoes` | `aulas/padroes-e-sequencias.json`, `aulas/balancas-e-comparacao.json`, `aulas/somas-e-sistemas.json`, `aulas/de-tras-para-frente.json`, `curriculo/mapa-curricular.json` (só os objetos `padroes-e-sequencias`, `equacoes-e-balancas` e `de-tras-para-frente`), `crates/olimpic-core/tests/aulas_padroes_e_equacoes/main.rs`, `.../padroes_e_sequencias.rs`, `.../balancas_e_comparacao.rs`, `.../somas_e_sistemas.rs`, `.../de_tras_para_frente.rs` |
| `../Olimpic-wt/aulas-divisibilidade` / `feat/aulas-divisibilidade` | `aulas/criterios-de-divisibilidade.json`, `aulas/divisores-e-multiplos.json`, `aulas/primos-e-fatoracao.json`, `aulas/paridade.json`, `curriculo/mapa-curricular.json` (só os objetos `multiplos-e-divisores`, `primos-e-fatoracao` e `paridade`), `crates/olimpic-core/tests/aulas_divisibilidade/main.rs`, `.../criterios_de_divisibilidade.rs`, `.../divisores_e_multiplos.rs`, `.../primos_e_fatoracao.rs`, `.../paridade.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Os dois blocos editam objetos diferentes,
mas o primeiro deste bloco (`multiplos-e-divisores`) é **vizinho** do último do bloco 4 (`de-tras-para-frente`). Entre a
linha `"aulas_previstas": 1` de `de-tras-para-frente` (que o bloco 4 muda, mais as 3 que acrescenta) e a linha
`"aulas_previstas": 2` de `multiplos-e-divisores` (que este bloco muda) há **10 linhas** que nenhum dos dois toca
(`},`, `{`, `id`, `nome`, `area`, `descricao`, `"pre_requisitos": [`, dois ids e `],`). Entre os objetos deste bloco
também há 9 linhas intactas cada. Ninguém reformata o arquivo nem mexe nessas linhas.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → feat/aulas-logica → feat/aulas-problemas-tipo-1 (já mergeados) → [aulas-infra-algarismos, se o
passo 0 pedir] → feat/aulas-padroes-e-equacoes → **feat/aulas-divisibilidade**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 13 linhas `ok:` (as 9 do `main` e as 4 do bloco),
      as 4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_divisibilidade` → 20 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 13 aulas.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 13 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 5. Divisibilidade (\`aulas-divisibilidade\`) | 4 | 4 | \`criterios-de-divisibilidade\`, \`divisores-e-multiplos\`, \`primos-e-fatoracao\`, \`paridade\` |`
      e `| **Total** | 50 | 13 | |`.
- [ ] `git diff --stat main...feat/aulas-divisibilidade` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-divisibilidade -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `multiplos-e-divisores` (5), `primos-e-fatoracao` (4) e `paridade` (4); nenhuma outra linha.
- [ ] `grep -c "fn soma_dos_algarismos\|fn soma_algarismos\|fn soma_digitos" crates/olimpic-core/tests/aulas_divisibilidade/*.rs`
      → 0 em todos, se a função já estiver em `comum/aulas.rs` (passo 0).
- [ ] Depois do merge de `feat/aulas-padroes-e-equacoes`, no repositório principal:
      `git merge-tree --write-tree main feat/aulas-divisibilidade` → saída 0, sem conflito. Depois deste merge,
      `validar-aula -- aulas` no `main` → 17 linhas `ok:` e `--progresso` → `| **Total** | 50 | 17 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas (a OBMEP 2019 F1 Q7
      e a Canguru 2023 Q10 são figuras: ler como imagem; da OPM, só o bloco do Nível α) e confirma a estrutura das
      `observacao`; compara `p-tirar-fatores` com a OBMEP 2025 F1 Q16 e `p-anos-certinhos` com a OBM 2025 Q1 (contexto e
      números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Voz lê "3 D 7 2" como "três dê setenta e dois" ou cola a letra | média | Consoantes separadas por espaço nas falas; o teste genérico acusa letra colada a dígito; o teste da aula confere o texto falado do molde, como `contas-armadas` |
| Busca de `finais` lenta (lousa de 1 a 10) | baixa | Memória por lista ordenada; o planejador rodou a mesma busca em menos de 1 segundo; se passar de 5 segundos no portão, reduzir a âncora no teste para conferir só a paridade e um caminho |
| "Quadrado perfeito" e "cubo perfeito" sem definição na fala | média | A âncora e `v-cubo` dão a definição com exemplo (900 = 30 × 30; 8 = 2 × 2 × 2) |
| Soma dos algarismos duplicada com o bloco 1 | média | Passo 0 (extrair antes, numa feature sozinha) |
| `divisores` e `fatoracao` duplicados quando o bloco 6 chegar | certa (no futuro) | Decisão 2: ficam no `main.rs` deste bloco; o plano do bloco 6 manda extrair para `comum/` numa feature sozinha antes |
| Conflito no JSON do mapa com o bloco 4 (objetos vizinhos) | baixa | 10 linhas intactas entre os trechos; edição à mão; merge na ordem acima; `git merge-tree` no aceite |
| Enunciado parecido demais com a questão real | baixa | Contextos e números trocados (Q16 2025: até 10 → até 8; Q1 OBM 2025: depois de 2025 → 2101 a 2199; Q2 F2 2024: 3 pedaços, cortes 5 e 3 → 4 cartões, cortes 3 e 7; Q10 Canguru 2023: 6 pesos → 7 pesos); o crítico compara |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas: "depois de 9 passos", "depois de 4 jogadas", e não "na linha 9".
