# Plano: aulas-fracoes

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 13** "Frações e decimais" (`aulas-fracoes`): tópicos
`fracoes` (2 aulas), `decimais` (1 aula) e `porcentagem` (1 aula). São 4 aulas.
**Tipo de entrega:** conteudo (o passo 0, a feature sozinha `aulas-infra-fracoes`, é `codigo`)   **Data:** 2026-12-07

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão e a
seção final "Lições dos críticos", que vale inteira aqui). **Modelo de forma:** `docs/planos/aulas-geometria-1.md`.
**API de teste:** `crates/olimpic-core/tests/comum/aulas.rs`, `aulas/LEIA-ME.md` e os moldes
`crates/olimpic-core/tests/aulas_padroes_e_equacoes/` (frações exatas) e `crates/olimpic-core/tests/aulas_restos_e_medidas/`
(decimais e dinheiro). **Depende de:** blocos 1 a 11 mergeados no `main` (já estão: 36 aulas) e da feature sozinha
`aulas-infra-fracoes` (passo 0) mergeada. **Roda em paralelo com** `aulas-geometria-3` (bloco 12,
`docs/planos/aulas-geometria-3.md`), com arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta e por contas exatas de fração no teste
do bloco:
- `fracao-de-quantidade`: achar a fração de uma quantidade (barras, conta direta, pelo resto), o todo a partir da parte
  e a fração de uma fração;
- `somar-e-comparar-fracoes`: somar, subtrair e comparar frações pelo mesmo denominador (fatias, equivalentes, uma
  quantidade conveniente);
- `numeros-decimais`: comparar, ordenar, somar e multiplicar decimais (completar com zeros, casa a casa, frações
  decimais) e trocar de unidade;
- `porcentagem`: porcentagem de um valor, aumentos e descontos, o caminho inverso e porcentagens seguidas.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo" (no passo 0, fora da lista da feature `aulas-infra-fracoes`):
  `src/**`, `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md` e as pastas
  de teste de outros blocos. O bloco **não** mexe em `tests/comum/` (lição: blocos paralelos não mexem em `comum`); o
  que precisa de `comum` vem pronto do passo 0.
- Razão e proporção, regra de três, escalas e médias (bloco 14), juros, frações negativas, dízimas periódicas,
  arredondamento, divisão de frações como algoritmo ("inverter e multiplicar"): a fração de fração aparece só pelo
  sentido ("dois terços de três quartos de 48").
- **Mudar a voz** para ler "3/8" como "três oitavos". Hoje `voz.rs` lê "3 sobre 8"; este bloco contorna (decisão 3).
  Ler frações por extenso na voz é uma sugestão para um item futuro, não deste.
- Mudar o validador ou as fontes. Se um texto precisar de glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Fração exata `Fr` (hoje privada) | `tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs` → `tests/comum/aulas.rs` (passo 0) | Valor de toda tabela de casos (`Linha<E, Fr>`), contas da força bruta e do método, comparações |
| Escrita decimal de um racional | `formas_de_citar` em `comum/aulas.rs` → `pub fn escrita_decimal` (passo 0) | `Fr::decimal()` monta "0,75", "6,475" nas contas da exposição e nas explicações |
| Leitura de número com vírgula ou barra | `numero_do_texto` e `Numero::ler` (core) | `Fr::ler("3,125")` nos dados das aulas 3 e 4 |
| Tabela de casos e erros | `Caso::{Conta, Num, Alts, Proprio}`, `confere_gabaritos`, `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | igual aos blocos anteriores, com `V = Fr` (o passo 0 faz `impl Valor for Fr`) |
| Problema sem solução | `ItemSemSolucao`, `confere_sem_solucao`, `erros_dos_itens_sem_solucao` | `v-um-terco-de-25` |
| Alternativas de texto | `confere_formulas`, `confere_alternativas_por`, `confere_gabarito(p, None)` | as 4 `v-regra`, comparações (`ex-mais`, `v-numerador-igual`, `s-comparar`, `p-livro`, `ex-maior`, `v-fracao-ou-decimal`, `p-pacote`) |
| Força bruta e contas | `mdc`, `mmc`, `so_um`, `razao`, `inteiro` | fatias comuns, varreduras com resposta única |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao`, `com_milhar` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_geometria_1/main.rs` | Mesmo molde: `tests/aulas_fracoes/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| MMC e MDC | aula `mmc-e-mdc` (bloco 6) | Pré-requisito citado no `plano` da aula 2 (o denominador comum) |
| Dinheiro com vírgula | aula `medidas-tempo-e-dinheiro` (bloco 6) | Pré-requisito citado no `plano` das aulas 3 e 4. Os auxiliares de dinheiro de `medidas_tempo_e_dinheiro.rs` (`reais`, `com_virgula`) **não** são usados: aqui `Fr::decimal` basta, e "R$ 13,20" só aparece como dado literal |
| Referências | tabela (e) de `docs/mapa-curricular.md`; PDFs (seção "Referências lidas") | 12 referências, todas lidas pelo planejador; nenhuma citada por outra aula nem por outro plano |

## Decisões
1. **Ids.** `fracao-de-quantidade` e `somar-e-comparar-fracoes` (tópico `fracoes`, nessa ordem); `numeros-decimais`
   (tópico `decimais`); `porcentagem` (tópico `porcentagem`; o id pode repetir o do tópico, como `perimetro-e-area`).
2. **Infraestrutura antes, numa feature sozinha (`aulas-infra-fracoes`, passo 0).** O tipo `Fr` do bloco 4 seria usado
   pela **segunda vez** aqui (regra "segunda vez → extrair"); copiar seria defeito `engines`, e o bloco não pode mexer em
   `comum/` por rodar em paralelo. A feature move `Fr` para `comum/aulas.rs`, acrescenta as quatro operações, a ordem e
   a escrita decimal, e o bloco 4 passa a usar a cópia única.
3. **Frações por extenso na voz.** Falas, enunciados, alternativas e reações escrevem frações por extenso ("três
   oitavos", "um terço", "cinco doze avos"; números no masculino); "3/8" só no quadro e nas contas das explicações (a
   voz lê "3 sobre 8", aceitável dentro de uma conta). O `main.rs` do bloco tem `por_extenso(Fr) -> String`, usado para
   montar os trechos conferidos nas falas, com teste próprio. Gabaritos numéricos podem ser fração ("31/40") ou
   decimal ("6,475"): a dica do campo de resposta já é "ex.: 8, -3, 3/4 ou 0,75".
4. **Unidades e dinheiro.** "metros", "centímetros", "quilos", "litros" por extenso; dinheiro como "R$ 13,20" (a voz lê
   "13 reais e 20 centavos") ou "reais". Porcentagem com `%` (a voz lê "por cento").
5. **Contas exatas.** Tudo em `Fr` (nada de `f64`). A força bruta trabalha com **contagens** (objetos distribuídos um a
   um em grupos, fatias, quadradinhos de um quadriculado 10 por 10, centavos, 1% somado aos poucos); o método da aula
   é a conta com `Fr`.
6. **Nenhuma resposta numérica acima de 1000.** A maior é 990 (`s-aumento`); "10.000" só aparece numa alternativa de
   `v-regra` (múltipla escolha).
7. **Aviso ao bloco 14.** `ref-obmep-2025-n1-q12` (da amostra de `razao-e-proporcao`) é usada aqui, em
   `numeros-decimais`; o plano do bloco 14 não deve citá-la de novo.

## Passos

0. **Pré-condição: feature sozinha `aulas-infra-fracoes` (orquestrador, antes de `scripts/wt.sh new aulas-fracoes`).**
   No `main`:
   ```
   grep -rn "struct Fr\b" crates/olimpic-core/tests/
   ```
   Se só `comum/aulas.rs` aparecer, pule este passo. Senão, o orquestrador roda a feature `aulas-infra-fracoes` pelo
   fluxo normal (executor + crítico `codigo`). Ela pode rodar **junto** com o bloco 12 (arquivos disjuntos), nunca
   junto com este bloco.
   - mover `struct Fr { n, d }` e o `impl Fr` com `de`, `novo`, `inteiro`, `texto` e `numero` de
     `crates/olimpic-core/tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs` para
     `crates/olimpic-core/tests/comum/aulas.rs`, numa seção nova "Frações exatas", como `pub struct Fr { pub n: i64,
     pub d: i64 }` (`Clone, Copy, PartialEq, Eq, Hash, Debug`; sempre reduzida, `d > 0`) com doc; o `impl Fr { fn tira }`
     e a função `exato` ficam no bloco 4 (uso único; `impl` inerente vale em qualquer módulo do mesmo binário);
   - `Fr::texto()` passa a escrever também não inteiros: "7" ou "7/2" (com "-" no sinal, como `to_string` do inteiro);
     nos inteiros o texto não muda, então as chamadas do bloco 4 continuam iguais;
   - novos: `Fr::ler(texto: &str) -> Fr` (por `numero_do_texto`, "3,125" e "9/2"; pânico se não for número);
     `Fr::decimal(self) -> Option<String>` ("7" para inteiros; senão `escrita_decimal`); `impl Add, Sub, Mul, Div`
     (contas em `i128`, reduz com `mdc`, pânico se não couber em `i64` ou se o divisor for zero); `impl Ord, PartialOrd`
     (produto cruzado em `i128`); `impl Valor for Fr` (`razao(n, d)`);
   - extrair de `formas_de_citar` a função `pub fn escrita_decimal(n: &Numero) -> Option<String>` (a forma com vírgula,
     até 3 casas, só para não inteiros), sem mudar o comportamento de `cita`; `formas_de_citar` passa a chamá-la;
   - teste novo em `crates/olimpic-core/tests/aulas_do_curso.rs`, ao lado de `auxiliares_de_numero`:
     `fracoes_exatas_fazem_as_quatro_operacoes` (1/3 + 1/4 = 7/12; 3/4 − 2/3 = 1/12; 2/3 × 3/8 = 1/4; 3/4 ÷ 3/8 = 2;
     5/9 < 5/7 e 4/7 > 5/9; `Fr::novo(6, −8) == Fr::novo(−3, 4)`; `Fr::ler("3,125") == Fr::novo(25, 8)`; `decimal` de
     3/4 é "0,75", de 7/2 é "3,5", de 6 é "6", de 1/3 e de 1/2000 é `None`; `texto` de 7/2 é "7/2" e de 6 é "6";
     `numero()` de 6/8 é `razao(3, 4)`; `escrita_decimal(&razao(−7, 2))` é "−3,5", como `cita` já aceitava);
   - arquivos da feature: `crates/olimpic-core/tests/comum/aulas.rs`, `crates/olimpic-core/tests/aulas_do_curso.rs`,
     `crates/olimpic-core/tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs`;
   - aceite: `grep -rn "struct Fr\b" crates/olimpic-core/tests/` lista só `comum/aulas.rs`;
     `cargo test -p olimpic-core --test aulas_padroes_e_equacoes` (mesmos testes de antes, todos passando) e
     `--test aulas_do_curso` passam; `bash scripts/check.sh`.
   — arquivos: nenhum neste bloco — teste: o `grep`. Sem isso, este bloco teria uma 2ª cópia de `Fr` (o crítico cobra
   `engines`) ou mexeria em `comum/` em paralelo com o bloco 12.

1. **Aula `fracao-de-quantidade`** (seção "Aula 1"). Escrever `aulas/fracao-de-quantidade.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `fracoes`, trocar `"aulas_previstas": 2` (sem vírgula hoje) por
   `"aulas_previstas": 2,` seguido de `"aulas": [`, `"fracao-de-quantidade"` e `]`, em linhas separadas, à mão e com a
   indentação do objeto `perimetro-e-area` (a lista ganha `"somar-e-comparar-fracoes"` no passo 2). Criar
   `crates/olimpic-core/tests/aulas_fracoes/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod comum;`,
   `mod fracao_de_quantidade;`, `pub fn por_extenso(f: Fr) -> String` — numeradores de 1 a 12 por nome ("um", "dois",
   …, "doze"), denominadores 2 a 12, 20, 100 e 1000 ("meio", "terço", "quarto", "quinto", "sexto", "sétimo", "oitavo",
   "nono", "décimo", "onze avos", "doze avos", "vinte avos", "centésimo", "milésimo"), plural com "s" quando o numerador
   passa de 1 (menos em "avos"), pânico fora disso — e o teste `fracoes_por_extenso`: 3/8 "três oitavos", 2/3 "dois
   terços", 1/4 "um quarto", 1/2 "um meio", 5/12 "cinco doze avos", 3/20 "três vinte avos", 7/10 "sete décimos", 9/100
   "nove centésimos") e `crates/olimpic-core/tests/aulas_fracoes/fracao_de_quantidade.rs` com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e
   `questoes_reais`.
   — arquivos: `aulas/fracao-de-quantidade.json`, `curriculo/mapa-curricular.json`, `.../aulas_fracoes/main.rs`,
   `.../aulas_fracoes/fracao_de_quantidade.rs`
   — teste: `cargo test -p olimpic-core --test aulas_fracoes fracao_de_quantidade`. Se o gabarito de `ex-todo` for 18
   (aplicando três quartos aos 24), a varredura dos álbuns com `fracao_de(q, 3, 4) == Some(24)` dá só 32 e o teste falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `somar-e-comparar-fracoes`** (seção "Aula 2"). Escrever `aulas/somar-e-comparar-fracoes.json`; acrescentar
   `"somar-e-comparar-fracoes"` à lista `aulas` de `fracoes`, depois de `"fracao-de-quantidade"`. Acrescentar
   `mod somar_e_comparar_fracoes;` ao `main.rs` e criar `.../somar_e_comparar_fracoes.rs` com os 6 testes.
   — arquivos: `aulas/somar-e-comparar-fracoes.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../somar_e_comparar_fracoes.rs`
   — teste: `cargo test -p olimpic-core --test aulas_fracoes somar_e_comparar_fracoes`. Se o gabarito de `ex-soma` for
   5/13 (somando em cima e embaixo), `fatias(2/5, 3/8)` dá 16 + 15 de 40 e o teste falha.

3. **Aula `numeros-decimais`** (seção "Aula 3"). Escrever `aulas/numeros-decimais.json`. No objeto `decimais` do mapa,
   a mesma troca de `"aulas_previstas": 1` (sem vírgula hoje), com `"numeros-decimais"`. Acrescentar
   `mod numeros_decimais;` ao `main.rs` e criar `.../numeros_decimais.rs` com os 6 testes.
   — arquivos: `aulas/numeros-decimais.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../numeros_decimais.rs`
   — teste: `cargo test -p olimpic-core --test aulas_fracoes numeros_decimais`. Se o gabarito de `v-produto` for 0,6, a
   contagem de quadradinhos (3 por 2 num quadriculado de 10 por 10) dá 6 de 100 e o teste falha.

4. **Aula `porcentagem`** (seção "Aula 4"). Escrever `aulas/porcentagem.json`. No objeto `porcentagem` do mapa, a mesma
   troca de `"aulas_previstas": 1` (sem vírgula hoje), com `"porcentagem"`. Acrescentar `mod porcentagem;` ao `main.rs`
   e criar `.../porcentagem.rs` com os 6 testes.
   — arquivos: `aulas/porcentagem.json`, `curriculo/mapa-curricular.json`, `.../main.rs`, `.../porcentagem.rs`
   — teste: `cargo test -p olimpic-core --test aulas_fracoes porcentagem`. Se o gabarito de `v-dois-descontos` for 160
   (somando os dois 10%), a simulação de 1% em 1% dá 162 e o teste falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-fracoes`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão.

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta, e o quadro com 4
regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`). Os textos das falas são do executor, dentro das regras de
`aulas-lotes.md` e da decisão 3. **Toda palavra técnica usada numa pergunta é definida numa fala antes dela** (lição do
bloco 10): "numerador", "denominador", "frações equivalentes", "denominador comum", "décimos/centésimos/milésimos",
"por cento", "desconto", "aumento". **Toda pergunta se entende sozinha** (lição do bloco 11): repete os dados. Letras
que valem números só nas `v-regra`, consoantes separadas por espaço. Fala de transição não entrega a resposta do item
seguinte. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e lista a mudança no commit.

Variação de toda aula, nesta ordem: padrao [separacao], nao_padrao [contraste], contraexemplo ou impossibilidade
[contraste], caso_limite [contraste], inversao [separacao] — todas `um_problema_muitas_variacoes` — e por último
`v-regra` [generalizacao; generalizacao; muitos_problemas_uma_solucao].

### Aula 1 — `fracao-de-quantidade`: "Fração de uma quantidade: partes iguais de um todo"
- **topico:** "Frações: a fração de uma quantidade, o todo a partir da parte e a fração de uma fração".
- **plano:** central: o denominador diz em quantas partes iguais o todo se divide e o numerador, quantas se pegam:
  três oitavos de 24 é 24 ÷ 8 × 3. O caminho inverso parte da parte: se 10 são dois quintos, um quinto é 10 ÷ 2 e o
  todo, 5 desses. Difícil: dividir pelo numerador; responder a outra parte; aplicar a fração à parte dada no caminho
  inverso; na fração de fração, aplicar a segunda ao todo. Chave: desenhar a barra com as partes iguais; perguntar
  "fração de quê?". Pré-requisito: divisão exata (bloco 1) e a aula `mmc-e-mdc` (bloco 6).
- **Revisão:** `r-24-por-8` → 3; `r-24-vezes-3` → 72; `r-5-vezes-3` → 15. Fala final: "Essas contas aparecem já, já,
  numa caixa de lápis."
- **Âncora:** uma caixa tem 24 lápis, e três oitavos deles são vermelhos. Quantos lápis vermelhos há?
- **Exposição:** (1) **Barras:** divida os 24 em 8 partes iguais: 24 ÷ 8 = 3 em cada; três partes: 3 × 3 = 9.
  (2) **Conta direta:** 24 × 3 = 72 e 72 ÷ 8 = 9. (3) **Pelo resto:** os outros são cinco oitavos: 5 × 3 = 15; 24 − 15 =
  9. **Cuidado:** o 3 de cima não divide: 24 ÷ 3 × 8 daria 64, mais que a caixa. **Incógnita variada (o caminho
  inverso):** se 10 lápis são dois quintos da caixa, um quinto é 10 ÷ 2 = 5, e a caixa tem 5 × 5 = 25. **Segundo
  exemplo (fração de fração):** dois terços dos 9 vermelhos são apontados: 9 ÷ 3 × 2 = 6, que é um quarto dos 24
  (24 ÷ 4 = 6).
- **Exploração (problema novo: um álbum de 40 figurinhas tem três quintos delas já coladas):** `ex-um-quinto` "Quantas
  figurinhas são um quinto do álbum?" → 8 (método 1); `ex-coladas` "Quantas estão coladas?" → 24 (método 2);
  `ex-faltam` "Quantas faltam colar?" → 16 (método 3); `ex-todo` "Noutro álbum, 24 figurinhas coladas são três quartos
  dele. Quantas figurinhas tem esse álbum?" → 32 (caminho inverso).
- **Variação:** `v-dois-tercos` (dois terços de 30) → 20; `v-fracao-de-fracao` (uma caixa de 48 bombons; três quartos
  são de chocolate e, desses, dois terços têm recheio; quantos têm recheio?) → 24; `v-um-terco-de-25` (múltipla
  escolha: quantas balas são um terço de 25 balas, sem partir nenhuma?) → "Nenhum número: 25 não se divide em 3 grupos
  iguais" (alternativas "8", "9", "75", "22" e a correta); `v-um-de-doze` (quanto é um doze avos de 12 ovos?) → 1;
  `v-todo` (30 alunos são cinco sextos da turma; quantos alunos tem a turma?) → 36; `v-regra` (múltipla escolha) "Para
  achar a fração de numerador N e denominador D de uma quantidade Q, faz-se" → "Q ÷ D × N" (alternativas a correta,
  "Q ÷ N × D", "Q × D ÷ N", "Q − N ÷ D", "Q ÷ D + N").
- **Síntese:** quadro "fração de Q: Q ÷ denominador × numerador" e "parte → todo: ÷ numerador × denominador".
  `sv-tres-quartos` (numérica) "Quanto são três quartos de 36?" → 27.
- **Saída:** `s-dois-quintos` (dois quintos de 30) → 12; `s-sobra` (a Bia tinha 32 reais e gastou três oitavos;
  quanto sobrou?) → 20; `s-todo` (14 páginas são dois sétimos de um livro; quantas páginas tem o livro?) → 49.
- **Prática:**
  - `p-chocolate` (base, numérica): o Davi comeu metade de uma barra de chocolate; depois, metade do que sobrou; depois,
    de novo metade do que sobrou. Sobraram 4 quadradinhos. Quantos quadradinhos tinha a barra? → 32;
  - `p-esporte` (variação, numérica): uma escola tem 600 alunos; dois quintos fazem algum esporte e, desses, três quartos
    jogam futebol. Quantos alunos fazem esporte mas não jogam futebol? → 60;
  - `p-bolos` (extensão, numérica): 5 bolos iguais vão ser repartidos igualmente entre 3 crianças. Que fração de um bolo
    cada criança recebe? → 5/3.
- **Erros previstos:** `e-divide-pelo-numerador` (conceito: divide pelo numerador e multiplica pelo denominador; reação
  "Divida pelo denominador, o de baixo: ele diz em quantas partes o todo foi cortado."); `e-pega-o-resto` (leitura:
  responde a outra parte; reação "Essa é a outra parte: leia de novo qual parte a pergunta pede."); `e-inverso-multiplica`
  (conceito: no caminho inverso, aplica a fração ao número dado; reação "O número dado já é a parte; o todo é maior:
  divida pelo numerador e multiplique pelo denominador."); `e-fracao-do-todo` (execução: aplica a segunda fração ao
  todo; reação "A segunda fração é do pedaço que sobrou da primeira, não do total.").
- **Referências** (lidas pelo planejador; as três da amostra de `fracoes`):
  - `ref-obmep-2025-n1-q6` (OBMEP, Nível 1, 2025, fase 1, Q6; "Só a estrutura: um todo é cortado ao meio e depois sempre
    ao meio de um pedaço; os pedaços são metades de metades") → `p-chocolate`. Na questão, um canudinho com 4 cortes e
    pede-se o comprimento dos menores; na aula, uma barra comida metade a metade e pede-se o todo a partir do que sobra.
  - `ref-obmep-2023-n1-q16` (OBMEP, Nível 1, 2023, fase 1, Q16; "Só a estrutura: uma fração de uma população tem uma
    propriedade e uma fração desses tem outra; acha-se a parte com a primeira e sem a segunda") → `p-esporte`. Na
    questão, bicicletas e pede-se a fração da população; na aula, alunos e esporte, com o total dado e pede-se a
    quantidade.
  - `ref-opm-2024-q5` (OPM, Categoria do 6º ano, 2024, Q5; "Só a estrutura: bolinhos iguais repartidos igualmente entre
    pessoas; cada uma recebe bolinhos ÷ pessoas, uma fração que pode passar de 1") → `p-bolos`. Na questão, cortes que
    maximizam o menor pedaço; na aula, só a parte de cada criança.
- **Quadro:** "Problema" (`q-ancora-1` "24 lápis; 3/8 vermelhos", `q-ancora-2` "9", `q-inverso` "10 = 2/5 → 10 ÷ 2 = 5;
  5 × 5 = 25", `q-exemplo-2` "2/3 de 9 = 6 = 1/4 de 24"); "Três jeitos" (`q-barras` "24 ÷ 8 = 3; 3 × 3 = 9", `q-direta`
  "24 × 3 = 72; 72 ÷ 8 = 9", `q-resto` "5 × 3 = 15; 24 − 15 = 9", `q-cuidado` "24 ÷ 3 × 8 = 64: não"); "Variações"
  (`q-var-25` "25 ÷ 3 não é exato", `q-var-fracao` "2/3 de 3/4 de 48"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `fracao_de(q, n, d) -> Option<i64>` distribui os `q` objetos um a um em `d` grupos, em rodízio;
devolve `None` se os grupos ficam desiguais e, senão, a soma de `n` grupos (força bruta); o método é
`(Fr::de(q) / Fr::de(d) * Fr::de(n)).inteiro()`. `todo_de(parte, n, d)` varre q de 1 a 999 com `fracao_de(q, n, d) ==
Some(parte)` (com `so_um`). `metades(t, vezes)` simula comer metade do que há `vezes` vezes (`None` se em algum passo
não for par). `repartir(bolos, criancas)` corta cada bolo em `criancas` pedaços iguais, distribui os pedaços em rodízio
e devolve a parte de cada um como `Fr`. Os erros são regras: `e-divide-pelo-numerador` = q ÷ n × d;
`e-pega-o-resto` = q − parte; `e-inverso-multiplica` = parte ÷ d × n; `e-fracao-do-todo` = a segunda fração do todo.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-24-por-8 / r-24-vezes-3 / r-5-vezes-3 | num | — | 3 / 72 / 15 | `Conta`; aparecem nas falas | — |
| ex-um-quinto | num | 40; um quinto | 8 | `fracao_de(40, 1, 5)`; método 40 ÷ 5 | — |
| ex-coladas | num | 40; três quintos | 24 | `fracao_de(40, 3, 5)`; método 40 × 3 ÷ 5 | 16 = 40 − 24 (e-pega-o-resto) |
| ex-faltam | num | idem | 16 | `fracao_de(40, 2, 5)`; método 40 − 24 | 24 (e-pega-o-resto) |
| ex-todo | num | 24 são três quartos | 32 | `todo_de(24, 3, 4)`; método 24 ÷ 3 × 4 | 18 = 24 ÷ 4 × 3 (e-inverso-multiplica) |
| v-dois-tercos | num | 30 | 20 | `fracao_de(30, 2, 3)` | 45 = 30 ÷ 2 × 3 (e-divide-pelo-numerador) |
| v-fracao-de-fracao | num | 48; 3/4; 2/3 | 24 | `fracao_de(fracao_de(48, 3, 4), 2, 3)`; método 48 × 3/4 × 2/3 | 32 = `fracao_de(48, 2, 3)` (e-fracao-do-todo) |
| v-um-terco-de-25 | ME sem solução | 25 | "Nenhum número: …" | `fracao_de(25, 1, 3) == None`; `confere_sem_solucao` com `serve(k) = 3 × k == 25` | "75" = 25 ÷ 1 × 3 (e-divide-pelo-numerador); "8", "9", "22" (sem erro) |
| v-um-de-doze | num | 12 | 1 | `fracao_de(12, 1, 12)` | — |
| v-todo | num | 30 são cinco sextos | 36 | `todo_de(30, 5, 6)` | 25 = 30 ÷ 6 × 5 (e-inverso-multiplica) |
| v-regra | ME | Q, N, D | "Q ÷ D × N" | closures `fn(q, n, d) -> Fr` contra `fracao_de` para d de 2 a 12, n de 1 a d − 1 e q múltiplo de d até 120; só a correta acerta todas (`confere_formulas`) | "Q ÷ N × D" (e-divide-pelo-numerador); "Q × D ÷ N", "Q − N ÷ D", "Q ÷ D + N" (sem erro) |
| sv-tres-quartos | num | 36 | 27 | `fracao_de(36, 3, 4)` | 48 = 36 ÷ 3 × 4 (e-divide-pelo-numerador) |
| s-dois-quintos | num | 30 | 12 | `fracao_de(30, 2, 5)` | 75 = 30 ÷ 2 × 5 (e-divide-pelo-numerador) |
| s-sobra | num | 32; gastou três oitavos | 20 | `fracao_de(32, 5, 8)`; método 32 − 12 | 12 = o gasto (e-pega-o-resto) |
| s-todo | num | 14 são dois sétimos | 49 | `todo_de(14, 2, 7)` | 4 = 14 ÷ 7 × 2 (e-inverso-multiplica) |
| p-chocolate | num | 3 metades; sobram 4 | 32 | os t de 1 a 999 com `metades(t, 3) == Some(4)`: só [32]; método 4 × 2 × 2 × 2 | — |
| p-esporte | num | 600; 2/5; 3/4 | 60 | `fracao_de(600, 2, 5)` − `fracao_de(240, 3, 4)`; método 600 × 2/5 × 1/4 | — |
| p-bolos | num | 5 bolos; 3 crianças | 5/3 | `repartir(5, 3)`; método 5 ÷ 3 | — |

Erros: 4 previstos e **12** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 12)`).
Contas da exposição conferidas (montadas com `format!` a partir de `fracao_de` e dos dados): "24 ÷ 8 = 3", "3 × 3 = 9",
"24 × 3 = 72", "72 ÷ 8 = 9", "5 × 3 = 15", "24 − 15 = 9", "24 ÷ 3 × 8 = 64", "10 ÷ 2 = 5", "5 × 5 = 25" (= `todo_de(10,
2, 5)`), "9 ÷ 3 × 2 = 6" e "24 ÷ 4 = 6", e as frações faladas `por_extenso(3/8)`, `por_extenso(5/8)`,
`por_extenso(2/5)`. `questoes_reais`: na OBMEP 2023 Q16, um quarto vezes (1 − um terço) dá 1/6 em `Fr` e, numa cidade de
120 pessoas, `fracao_de(fracao_de(120, 1, 4), 2, 3)` dá 20 = 120 × 1/6; na OPM 2024 Q5, 7 bolinhos para 4 pessoas dão
`repartir(7, 4) == 7/4`, e os pedaços de 7/12 e 5/12 do exemplo da questão somam 1, sem citar nada disso na aula.

### Aula 2 — `somar-e-comparar-fracoes`: "Somar e comparar frações: o mesmo denominador"
- **topico:** "Frações: frações equivalentes, soma, diferença e comparação".
- **plano:** central: só se somam ou comparam frações cortadas em partes do mesmo tamanho; troca-se cada uma por uma
  equivalente com o denominador comum (o MMC dos denominadores) e somam-se os numeradores. Difícil: somar em cima e
  embaixo (um meio mais um terço "dá" dois quintos, menos que um meio); trocar o denominador sem trocar o numerador;
  achar maior a fração de números maiores; responder a parte usada em vez da que sobra. Chave: cortar em fatias
  iguais; conferir com uma quantidade conveniente (24 pedaços). Pré-requisito: aula `fracao-de-quantidade` e
  `mmc-e-mdc` (bloco 6).
- **Revisão:** `r-mmc-3-e-4` "Qual é o menor número que é múltiplo de 3 e de 4?" → 12; `r-12-por-3` → 4; `r-12-por-4` →
  3. Fala final: "Essas contas aparecem numa pizza."
- **Âncora:** a Lia comeu um terço de uma pizza e o Davi, um quarto da mesma pizza. Que fração da pizza eles comeram?
- **Exposição:** (1) **Fatias:** corte a pizza em 12 fatias iguais: um terço são 12 ÷ 3 = 4 fatias, um quarto são
  12 ÷ 4 = 3; 4 + 3 = 7 fatias: sete doze avos. (2) **Equivalentes:** 1/3 = 4/12 e 1/4 = 3/12; 4/12 + 3/12 = 7/12.
  (3) **Uma quantidade:** pense numa pizza de 24 pedaços: um terço são 24 ÷ 3 = 8, um quarto são 24 ÷ 4 = 6; 8 + 6 = 14
  de 24, e 14/24 = 7/12. **Cuidado:** não é dois sétimos; dois sétimos é menos que o um terço que a Lia comeu sozinha.
  **Incógnita variada:** sobraram 12 − 7 = 5 fatias: cinco doze avos. **Segundo exemplo (comparar):** dois terços ou
  três quintos? Com denominador 15: 2/3 = 10/15 e 3/5 = 9/15; dois terços é maior.
- **Exploração (problema novo: a Bia pintou um muro com uma lata de tinta; de manhã gastou dois quintos da lata e à
  tarde, três oitavos):** `ex-partes` "Dividindo a lata em 40 partes iguais, quantas partes ela gastou no dia?" → 31
  (método 1); `ex-soma` "Que fração da lata ela gastou no dia?" → 31/40 (método 2); `ex-sobra` "Que fração da lata
  sobrou?" → 9/40; `ex-mais` (múltipla escolha) "Em que parte do dia ela gastou mais tinta?" → "De manhã" (alternativas
  "De manhã", "À tarde", "Gastou o mesmo nas duas", "Não dá para saber sem o tamanho da lata", "Não gastou tinta à
  tarde") (comparar).
- **Variação:** `v-padrao` (um meio mais um sexto) → 2/3; `v-numerador-igual` (múltipla escolha: qual destas é a
  maior?) → "Cinco sétimos" (alternativas "Cinco sétimos", "Cinco oitavos", "Cinco nonos", "Cinco onze avos", "Cinco
  doze avos"); `v-dois-quintos` (o Caio diz que "um meio mais um terço dá dois quintos"; quanto dá de verdade?) → 5/6;
  `v-inteiro` (três quartos mais um quarto) → 1; `v-falta` (quanto falta a um quarto para chegar a cinco sextos?) →
  7/12; `v-regra` (múltipla escolha) "Para N e M maiores que 1, quanto é 1 ÷ N mais 1 ÷ M?" →
  "(N + M) ÷ (N × M)" (alternativas a correta, "2 ÷ (N + M)", "2 ÷ (N × M)",
  "1 ÷ (N + M)", "(N + M) ÷ 2").
- **Síntese:** quadro "mesmo denominador: some os numeradores" e "compare com o mesmo denominador".
  `sv-dois-tercos-e-um-quinto` (numérica) "Quanto é dois terços mais um quinto?" → 13/15.
- **Saída:** `s-soma` (um sexto mais três oitavos) → 13/24; `s-comparar` (múltipla escolha: qual é maior, quatro
  sétimos ou cinco nonos?) → "Quatro sétimos" (alternativas "Quatro sétimos", "Cinco nonos", "São iguais", "Não dá para
  saber sem fazer a divisão", "Depende do tamanho do inteiro"); `s-diferenca` (três quartos menos dois terços) → 1/12.
- **Prática:**
  - `p-livro` (base, múltipla escolha): a Lia já leu dois terços de um livro, e o Davi, cinco oitavos do mesmo livro.
    Quem leu mais páginas? → "A Lia" (alternativas "A Lia", "O Davi", "Leram o mesmo número de páginas", "Não dá para
    saber sem o número de páginas", "Nenhum dos dois passou da metade");
  - `p-tortas` (variação, numérica): depois da festa sobraram 8 pratos com três quartos de torta cada e 2 pratos com
    meia torta cada. Juntando os pedaços, quantas tortas inteiras se formam? → 7;
  - `p-copos` (extensão, numérica): com o copo cheio, a Bia enche dois terços da garrafa; com a garrafa cheia, ela enche
    três quartos da jarra. Quantos copos cheios enchem a jarra vazia? → 2.
- **Erros previstos:** `e-soma-em-cima-e-embaixo` (conceito: soma numeradores e denominadores; reação "Não se somam os
  denominadores: deixe as frações com o mesmo denominador e some os de cima."); `e-so-o-de-baixo` (execução: troca o
  denominador pelo comum sem trocar os numeradores; reação "Ao mudar o denominador, mude o numerador junto: as fatias
  mudaram de tamanho."); `e-denominador-maior` (conceito: acha maior a fração de números maiores; reação "Denominador
  maior quer dizer pedaços menores: compare com o mesmo denominador."); `e-sobra-errada` (leitura: dá a parte usada em
  vez da que sobra; reação "Essa é a parte usada; o que sobra é o inteiro menos ela.").
- **Referências** (lidas pelo planejador; as três da amostra de `fracoes`):
  - `ref-obmep-2023-n1-q10` (OBMEP, Nível 1, 2023, fase 1, Q10; "Só a estrutura: duas pessoas têm frações diferentes da
    mesma quantidade; compara-se as frações para saber quem tem mais") → `p-livro`. Na questão, figurinhas de três
    amigos (quatro quintos e três quartos das de um deles) e pede-se o maior e o menor; na aula, páginas do mesmo livro
    e só quem leu mais.
  - `ref-obmep-2019-n1-q2` (OBMEP, Nível 1, 2019, fase 1, Q2; "Só a estrutura: pedaços de frações iguais de vários
    inteiros se juntam em inteiros; soma-se as frações") → `p-tortas`. Na questão, pizzas de oito pedaços desenhadas;
    na aula, tortas em pratos, com três quartos e meias, em palavras.
  - `ref-obmep-2019-n1-q17` (OBMEP, Nível 1, 2019, fase 1, Q17; "Só a estrutura: um recipiente enche uma fração de
    outro, que enche uma fração de um terceiro; multiplica-se as frações") → `p-copos`. Na questão, três canecas (três
    quintos e cinco oitavos) e as duas despejadas na grande; na aula, copo, garrafa e jarra (dois terços e três
    quartos), e pede-se quantos copos enchem a jarra.
- **Quadro:** "Problema" (`q-ancora-1` "1/3 + 1/4 da pizza", `q-ancora-2` "7/12", `q-inverso` "sobrou 12 − 7 = 5:
  5/12", `q-exemplo-2` "2/3 = 10/15 > 9/15 = 3/5"); "Três jeitos" (`q-fatias` "12 fatias: 4 + 3 = 7", `q-equivalentes`
  "4/12 + 3/12 = 7/12", `q-quantidade` "de 24: 8 + 6 = 14; 14/24 = 7/12", `q-cuidado` "2/7 não: é menos que 1/3");
  "Variações" (`q-var-numerador` "mesmo numerador: menor denominador, maior", `q-var-quintos` "1/2 + 1/3 = 5/6, não
  2/5"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `fatias(a: Fr, b: Fr) -> (i64, i64, i64)` varre k = 1, 2, … até `a × k` e `b × k` serem inteiros e
devolve (k, a × k, b × k) (força bruta: as fatias comuns); a soma é (a × k + b × k) ÷ k e a comparação é a das fatias.
O método é a conta com `Fr` (+, −, `Ord`) e o denominador comum `mmc`. `encher(a, b)` varre o volume da jarra de 1 a
999 (o menor com garrafa e copo inteiros) e conta quantos copos cabem. Os erros são regras:
`e-soma-em-cima-e-embaixo` = (a.n + b.n) ÷ (a.d + b.d); `e-so-o-de-baixo` = (a.n + b.n) ÷ `mmc`(a.d, b.d);
`e-denominador-maior` = escolhe a de maior denominador; `e-sobra-errada` = a parte usada.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-mmc-3-e-4 / r-12-por-3 / r-12-por-4 | num | — | 12 / 4 / 3 | `Conta` (o 1º é o menor k de 1 a 12 múltiplo de 3 e de 4; método `mmc(3, 4)`) | — |
| ex-partes | num | 2/5 e 3/8; 40 partes | 31 | `fatias(2/5, 3/8)` com k = 40: 16 + 15 | — |
| ex-soma | num | idem | 31/40 | `fatias` ÷ 40; método 2/5 + 3/8 | 5/13 (e-soma-em-cima-e-embaixo); 1/8 = 5/40 (e-so-o-de-baixo) |
| ex-sobra | num | idem | 9/40 | 1 − soma das fatias; método 1 − 31/40 | 31/40 (e-sobra-errada) |
| ex-mais | ME | idem | "De manhã" | `fatias` 16 > 15; cada alternativa é `Option<Ordering>`; só a correta (`confere_formulas`) | "À tarde" (e-denominador-maior); as outras três sem erro |
| v-padrao | num | 1/2 + 1/6 | 2/3 | `fatias(1/2, 1/6)`; método `Fr` | 1/4 = 2/8 (e-soma-em-cima-e-embaixo); 1/3 = 2/6 (e-so-o-de-baixo) |
| v-numerador-igual | ME | 5/7, 5/8, 5/9, 5/11, 5/12 | "Cinco sétimos" | o maior por `fatias` dois a dois; cada alternativa é `Fr`; só a correta é a maior (`confere_formulas`) | "Cinco doze avos" (e-denominador-maior); as outras três sem erro |
| v-dois-quintos | num | 1/2 + 1/3 | 5/6 | `fatias(1/2, 1/3)` | 2/5 (e-soma-em-cima-e-embaixo) |
| v-inteiro | num | 3/4 + 1/4 | 1 | `fatias(3/4, 1/4)` | 1/2 = 4/8 (e-soma-em-cima-e-embaixo) |
| v-falta | num | de 1/4 a 5/6 | 7/12 | as frações x de denominador até 24 com `fatias` de 1/4 + x = 5/6: só 7/12; método 5/6 − 1/4 | — |
| v-regra | ME | N, M | "(N + M) ÷ (N × M)" | closures `fn(n, m) -> Fr` contra `fatias(1/n, 1/m)` para n, m de 2 a 12; só a correta acerta todas (`confere_formulas`) | "2 ÷ (N + M)" (e-soma-em-cima-e-embaixo); "2 ÷ (N × M)" (e-so-o-de-baixo); "1 ÷ (N + M)", "(N + M) ÷ 2" (sem erro) |
| sv-dois-tercos-e-um-quinto | num | 2/3 + 1/5 | 13/15 | `fatias(2/3, 1/5)` | 3/8 (e-soma-em-cima-e-embaixo) |
| s-soma | num | 1/6 + 3/8 | 13/24 | `fatias(1/6, 3/8)` | 2/7 = 4/14 (e-soma-em-cima-e-embaixo) |
| s-comparar | ME | 4/7 e 5/9 | "Quatro sétimos" | `fatias` 36 > 35; só a correta (`confere_formulas`) | "Cinco nonos" (e-denominador-maior); as outras três sem erro |
| s-diferenca | num | 3/4 − 2/3 | 1/12 | `fatias(3/4, 2/3)`: (9 − 8) ÷ 12 | — |
| p-livro | ME | 2/3 e 5/8 do mesmo livro | "A Lia" | `fatias` 16 > 15; só a correta (`confere_formulas`) | "O Davi" (e-denominador-maior); as outras três sem erro |
| p-tortas | num | 8 × 3/4 e 2 × 1/2 | 7 | os quartos contados um a um: 8 × 3 + 2 × 2 = 28, ÷ 4; método 6 + 1 | — |
| p-copos | num | 2/3 e 3/4 | 2 | `encher(2/3, 3/4)`; método 1 ÷ (2/3 × 3/4) | — |

Erros: 4 previstos e **15** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 15)`).
Contas da exposição conferidas: "12 ÷ 3 = 4", "12 ÷ 4 = 3", "4 + 3 = 7" (= `fatias(1/3, 1/4)`), "1/3 = 4/12",
"1/4 = 3/12", "4/12 + 3/12 = 7/12", "24 ÷ 3 = 8", "24 ÷ 4 = 6", "8 + 6 = 14", "14/24 = 7/12", "12 − 7 = 5",
"2/3 = 10/15", "3/5 = 9/15", e `por_extenso(7/12)` e `por_extenso(5/12)` nas falas. `questoes_reais`: na OBMEP 2023 Q10,
com quatro quintos e três quartos das figurinhas do Benedito, o maior é o Benedito e o menor, o Carlos (`Ord` de `Fr`);
na OBMEP 2019 Q17, três quintos vezes cinco oitavos mais cinco oitavos dá exatamente 1, sem citar nada disso na aula.

### Aula 3 — `numeros-decimais`: "Números decimais: comparar, somar e multiplicar"
- **topico:** "Números decimais: comparar, ordenar, operar e trocar de unidade".
- **plano:** central: cada casa depois da vírgula vale um décimo da anterior (décimos, centésimos, milésimos); para
  comparar, completa-se com zeros até as mesmas casas e compara-se como números inteiros; na soma, vírgula embaixo de
  vírgula; no produto, as casas se somam. Difícil: achar maior o que tem mais algarismos; no produto, pôr só uma casa;
  ler uma fração pelos algarismos (três quintos "é" 0,35); trocar de unidade andando uma casa só. Chave: completar com
  zeros; pensar em centavos ou milímetros. Pré-requisito: aula `somar-e-comparar-fracoes`, aula
  `medidas-tempo-e-dinheiro` (bloco 6) e o valor posicional (bloco 1).
- **Revisão:** `r-4-vezes-25` → 100; `r-3-vezes-25` → 75; `r-650-menos-605` → 45. Fala final: "Essas contas aparecem
  já, já, comparando decimais."
- **Âncora:** ponha em ordem, do menor para o maior: 0,7; 0,65; 0,605; 0,07. Qual fica em segundo lugar?
- **Exposição:** (1) **Completar com zeros:** com três casas, 0,700; 0,650; 0,605; 0,070, que se comparam como 700, 650,
  605 e 70: a ordem é 0,07; 0,605; 0,65; 0,7. (2) **Casa a casa:** primeiro os décimos: 0 no 0,07, 6 no 0,65 e no
  0,605, 7 no 0,7; empate no 6, olham-se os centésimos: 5 contra 0, e 0,605 é menor. (3) **Quanto passa de 0,6:**
  0,605 passa 5 milésimos e 0,65 passa 50 milésimos. **Cuidado:** 0,605 tem mais algarismos, mas é menor que 0,65.
  **Incógnita variada:** o maior é 0,7, que tem só um algarismo depois da vírgula. **Segundo exemplo (fração e
  decimal):** três quartos é 3 × 25 = 75 de 4 × 25 = 100, isto é 0,75, maior que 0,7.
- **Exploração (problema novo: num campeonato de salto em distância, os saltos foram de 3,4 metros; 3,08 metros; 3,35
  metros e 3,125 metros):** `ex-maior` (múltipla escolha) "Qual foi o salto mais longo?" → "3,4 metros" (alternativas
  "3,4 metros", "3,08 metros", "3,35 metros", "3,125 metros", "Os quatro têm o mesmo tamanho") (método 1);
  `ex-diferenca` "Quantos metros o salto mais longo passou do mais curto?" → 0,32 (método 2); `ex-centimetros` "Quantos
  centímetros tem o salto de 3,08 metros?" → 308; `ex-soma` "Quanto dão juntos os saltos de 3,35 e de 3,125 metros?" →
  6,475.
- **Variação:** `v-menor` (múltipla escolha: qual é o menor: 3,9; 3,45; 3,405; 3,5; 3,41?) → "3,405" (as cinco
  alternativas); `v-fracao-ou-decimal` (múltipla escolha: qual é maior, três quintos ou 0,35?) → "Três quintos"
  (alternativas "Três quintos", "0,35", "São iguais", "Não dá para comparar fração com decimal", "Depende do tamanho do
  inteiro"); `v-produto` (a Bia diz que "0,3 × 0,2 = 0,6"; quanto dá de verdade?) → 0,06; `v-vira-inteiro` (0,9 + 0,1) →
  1; `v-quanto-falta` (quanto falta a 2,75 para chegar a 4?) → 1,25; `v-regra` (múltipla escolha) "Para comparar dois
  decimais com a mesma parte inteira, o certo é" → "Completar com zeros até as mesmas casas e comparar como números
  inteiros" (alternativas a correta, "Comparar as partes depois da vírgula como números inteiros, do jeito que estão",
  "Escolher o que tem menos algarismos depois da vírgula", "Comparar só o último algarismo", "Arredondar para inteiro e
  comparar").
- **Síntese:** quadro "complete com zeros e compare" e "produto: as casas se somam". `sv-soma` (numérica) "Quanto é
  1,5 + 0,75?" → 2,25.
- **Saída:** `s-menor` (múltipla escolha: qual é o menor: 0,5; 0,45; 0,405; 0,054; 0,06?) → "0,054"; `s-soma` (2,4 +
  0,65) → 3,05; `s-produto` (0,4 × 0,3) → 0,12.
- **Prática:**
  - `p-pacote` (base, múltipla escolha): uma caixa de correio aceita pacotes de até 0,45 metro de comprimento. Qual destes
    pacotes cabe? → "O de 0,405 metro" (alternativas "O de 0,5 metro", "O de 0,6 metro", "O de 0,46 metro", "O de 0,451
    metro", "O de 0,405 metro");
  - `p-ordem` (variação, numérica): entre dois quintos; 0,38; 0,41; 0,401 e 0,04, qual é a diferença entre o maior e o
    menor? → 0,37;
  - `p-lapis` (extensão, numérica): 30 lápis custam R$ 13,20 a mais do que 6 lápis iguais. Quanto custa um lápis, em
    reais? → 0,55.
- **Erros previstos:** `e-mais-algarismos-maior` (conceito: compara as partes depois da vírgula como inteiros, sem
  completar; reação "Mais algarismos não quer dizer maior: complete com zeros e compare casa a casa."); `e-produto-como-
  soma` (execução: no produto, deixa uma casa só, como na soma; reação "No produto, as casas depois da vírgula se somam:
  uma casa vezes uma casa dá duas."); `e-fracao-pelos-algarismos` (conceito: lê a fração pelos algarismos; reação "Uma
  fração é uma divisão: três quintos é 3 ÷ 5, e não 0,35."); `e-casas-erradas` (execução: na troca de unidade, anda uma
  casa só; reação "De metro para centímetro, multiplique por 100: a vírgula anda duas casas.").
- **Referências** (lidas pelo planejador; as duas primeiras da amostra de `decimais`; a terceira é da amostra de
  `razao-e-proporcao`, ver decisão 7):
  - `ref-obmep-2022-n1-q3` (OBMEP, Nível 1, 2022, fase 1, Q3; "Só a estrutura: um limite dado com decimais e opções com
    números de casas diferentes; passa só a que não ultrapassa o limite") → `p-pacote`. Na questão, uma ponte com
    largura e peso máximos e cinco caminhões; na aula, uma caixa de correio, só o comprimento.
  - `ref-obmep-2023-n1-q6` (OBMEP, Nível 1, 2023, fase 1, Q6; "Só a estrutura: frações e decimais de casas diferentes
    postos em ordem") → `p-ordem`. Na questão, pede-se o terceiro em ordem crescente; na aula, a diferença entre o maior
    e o menor, com outros números.
  - `ref-obmep-2025-n1-q12` (OBMEP, Nível 1, 2025, fase 1, Q12; "Só a estrutura: um grupo maior custa uma quantia a mais
    que um grupo menor; a diferença de itens custa essa quantia") → `p-lapis`. Na questão, pirulitos, R$ 20,25 e pede-se
    o preço de 50; na aula, lápis, R$ 13,20 e pede-se o preço de um.
- **Quadro:** "Problema" (`q-ancora-1` "0,7; 0,65; 0,605; 0,07", `q-ancora-2` "2º: 0,605", `q-inverso` "maior: 0,7",
  `q-exemplo-2` "3/4 = 75/100 = 0,75 > 0,7"); "Três jeitos" (`q-zeros` "700, 650, 605, 70", `q-casas` "décimos: 0 < 6 =
  6 < 7; centésimos: 0 < 5", `q-passa` "0,605: 5 milésimos; 0,65: 50", `q-cuidado` "mais algarismos ≠ maior");
  "Variações" (`q-var-produto` "0,3 × 0,2 = 0,06", `q-var-fracao` "3/5 = 0,6 > 0,35"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula: os dados entram como texto ("3,125") e viram `Fr` por `Fr::ler`. A força bruta de comparação é
`milesimos(texto) -> i64`: completa a parte depois da vírgula com zeros até 3 casas e lê como inteiro (com a parte
inteira); o método é `Ord` de `Fr`. Produto: `quadradinhos(a, b)` conta, num quadriculado de 10 por 10 (de 100 por 100
quando há centésimos), as casas do retângulo de a por b, e divide pelo total; o método é `Fr` ×. Troca de unidade:
`Fr` × 100 contra a vírgula andando duas casas no texto. `v-quanto-falta` e `p-lapis` varrem centésimos/centavos de 0 a
1000 (`so_um`). Os erros são regras: `e-mais-algarismos-maior` compara as partes depois da vírgula como inteiros, sem
completar; `e-produto-como-soma` multiplica os algarismos e põe uma casa; `e-fracao-pelos-algarismos` escreve "n/d"
como "0,nd"; `e-casas-erradas` multiplica por 10.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-4-vezes-25 / r-3-vezes-25 / r-650-menos-605 | num | — | 100 / 75 / 45 | `Conta`; aparecem nas falas | — |
| ex-maior | ME | 3,4; 3,08; 3,35; 3,125 | "3,4 metros" | o maior por `milesimos`; cada alternativa é `Option<Fr>`; só a correta (`confere_formulas`) | "3,125 metros" (e-mais-algarismos-maior); as outras três sem erro |
| ex-diferenca | num | idem | 0,32 | `milesimos` 3400 − 3080 = 320 milésimos; método `Fr` 3,4 − 3,08 | — |
| ex-centimetros | num | 3,08 m | 308 | a vírgula anda duas casas no texto; método `Fr` × 100 | 30,8 (e-casas-erradas) |
| ex-soma | num | 3,35 + 3,125 | 6,475 | `milesimos` 3350 + 3125; método `Fr` + | — |
| v-menor | ME num | 3,9; 3,45; 3,405; 3,5; 3,41 | "3,405" | `Alts`: valor = o menor por `milesimos`, método `Ord` de `Fr` | "3,5" (e-mais-algarismos-maior); as outras três sem erro |
| v-fracao-ou-decimal | ME | 3/5 e 0,35 | "Três quintos" | 3/5 = 6/10 = 600 milésimos > 350; só a correta (`confere_formulas`) | "São iguais" (e-fracao-pelos-algarismos); as outras três sem erro |
| v-produto | num | 0,3 × 0,2 | 0,06 | `quadradinhos(3/10, 2/10)` = 6 de 100; método `Fr` × | 0,6 (e-produto-como-soma) |
| v-vira-inteiro | num | 0,9 + 0,1 | 1 | `milesimos` 900 + 100 = 1000 | — |
| v-quanto-falta | num | 2,75 → 4 | 1,25 | os centésimos c de 0 a 400 com 275 + c = 400: só [125]; método 4 − 2,75 | — |
| v-regra | ME | duas casas e três | "Completar com zeros …" | cada regra é uma closure `fn(&str, &str) -> Ordering` contra `Ord` de `Fr` em todos os pares de decimais de 0,001 a 0,999 com 1 a 3 casas escritas; só a correta acerta todos (`confere_formulas`) | "Comparar as partes depois da vírgula como números inteiros, do jeito que estão" (e-mais-algarismos-maior); as outras três sem erro |
| sv-soma | num | 1,5 + 0,75 | 2,25 | `milesimos` 1500 + 750 | — |
| s-menor | ME num | 0,5; 0,45; 0,405; 0,054; 0,06 | "0,054" | `Alts` como `v-menor` | "0,5" (e-mais-algarismos-maior); as outras três sem erro |
| s-soma | num | 2,4 + 0,65 | 3,05 | `milesimos` 2400 + 650 | — |
| s-produto | num | 0,4 × 0,3 | 0,12 | `quadradinhos(4/10, 3/10)` = 12 de 100 | 1,2 (e-produto-como-soma) |
| p-pacote | ME | até 0,45 | "O de 0,405 metro" | só a alternativa com `milesimos` ≤ 450 (`confere_formulas`) | "O de 0,5 metro" e "O de 0,6 metro", que passariam comparando 5 e 6 com 45 (e-mais-algarismos-maior); "O de 0,46 metro", "O de 0,451 metro" (sem erro) |
| p-ordem | num | 2/5; 0,38; 0,41; 0,401; 0,04 | 0,37 | maior e menor por `milesimos` (2/5 = 400): 410 − 40; método `Fr` | — |
| p-lapis | num | 30 e 6; R$ 13,20 | 0,55 | os centavos p de 1 a 1000 com 30 × p − 6 × p = 1320: só [55]; método 13,20 ÷ 24 | — |

Erros: 4 previstos e **10** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 10)`).
Contas da exposição conferidas: "4 × 25 = 100", "3 × 25 = 75", as formas com zeros "0,700", "0,650", "0,605", "0,070"
(montadas a partir de `milesimos`), a ordem "0,07; 0,605; 0,65; 0,7" (= `sort` por `Fr`), "3/4 = 75/100 = 0,75" (com
`Fr::decimal`) e "650 − 605 = 45" (5 e 50 milésimos). `questoes_reais`: na OBMEP 2022 Q3, só o caminhão de 4290 quilos e
3,2 metros passa nos limites de 4300 e 3,25 (e o de 3,3 metros passaria pela regra de `e-mais-algarismos-maior`, pois
3 < 25); na OBMEP 2023 Q6, a ordem crescente de 1/6, 6/10, 16/100, 0,06 e 0,166 põe 0,166 em terceiro; na OBMEP 2025
Q12, 45 pirulitos custam R$ 20,25, e 50 custam R$ 22,50, sem citar nada disso na aula.

### Aula 4 — `porcentagem`: "Porcentagem: partes de 100, aumentos e descontos"
- **topico:** "Porcentagem: porcentagem de um valor, aumentos, descontos e o caminho inverso".
- **plano:** central: X por cento é a fração X/100; 10% é a décima parte, 5% a metade disso, 25% a quarta parte, 50% a
  metade; desconto de X% deixa (100 − X)% do preço, e aumento de X% deixa (100 + X)%. Porcentagens seguidas se aplicam
  uma depois da outra, sobre o valor novo. Difícil: tratar X% como X reais; dar só a parte que muda; no caminho
  inverso, aplicar a porcentagem ao valor final; somar porcentagens seguidas. Chave: montar com 10%, 5% e 1%; pensar no
  que fica (85% depois de 15% de desconto). Pré-requisito: aulas `fracao-de-quantidade` e `numeros-decimais`.
- **Revisão:** `r-80-por-10` → 8; `r-8-por-2` → 4; `r-8-mais-4` → 12. Fala final: "Essas contas aparecem numa loja."
- **Âncora:** um tênis custa 80 reais e está com 15% de desconto. Quanto ele custa com o desconto?
- **Exposição:** (1) **10% e 5%:** 10% de 80 é 80 ÷ 10 = 8; 5% é a metade, 8 ÷ 2 = 4; 15% é 8 + 4 = 12; 80 − 12 = 68.
  (2) **Fração:** 15% é 15/100 = 3/20; 80 ÷ 20 × 3 = 12; 80 − 12 = 68. (3) **O que fica:** com 15% a menos, paga-se 85%:
  80 × 0,85 = 68. **Cuidado:** 15% não são 15 reais: 80 − 15 = 65 está errado. **Incógnita variada (o caminho
  inverso):** com 25% de desconto, o Davi pagou 45; 45 são 75%, então 25% são 45 ÷ 3 = 15 e o preço era 15 × 4 = 60.
  **Segundo exemplo (seguidas):** 50 reais sobem 20%: 50 + 10 = 60; depois descem 20%: 60 − 12 = 48, não voltam a 50.
- **Exploração (problema novo: uma bicicleta custa 240 reais):** `ex-dez` "Quanto é 10% do preço?" → 24 (método 1);
  `ex-desconto-35` "Com 35% de desconto, quanto ela custa?" → 156 (método 2); `ex-aumento-25` "Se o preço subir 25%,
  para quanto vai?" → 300 (método 3); `ex-inverso` "Outra bicicleta subiu 50% e passou a custar 270 reais. Quanto
  custava antes?" → 180 (caminho inverso).
- **Variação:** `v-padrao` (30% de 150) → 45; `v-mais-de-cem` (150% de 40) → 60; `v-dois-descontos` (um preço de 200
  reais tem desconto de 10% e, depois, mais 10% sobre o novo preço; quanto fica?) → 162; `v-cem` (35 reais com aumento de
  100%) → 70; `v-inverso` (36 é 45% de que número?) → 80; `v-regra` (múltipla escolha) "Um preço P sobe X% e depois
  desce X%. O preço final é" → "P − P × X × X ÷ 10.000" (alternativas a correta, "P", "P − X", "P − P × X ÷ 100",
  "P × X ÷ 100").
- **Síntese:** quadro "X% = X/100; 10% = ÷ 10" e "seguidas: uma depois da outra, sobre o valor novo".
  `sv-desconto-20` (numérica) "Com 20% de desconto, quanto fica um preço de 45 reais?" → 36.
- **Saída:** `s-aumento` (900 reais com aumento de 10%) → 990; `s-desconto` (64 reais com 25% de desconto) → 48;
  `s-inverso` (com 10% de desconto, a Lia pagou 81 reais; qual era o preço?) → 90.
- **Prática:**
  - `p-barco` (base, numérica): um barco pequeno pode levar carga de até 25% do próprio peso. O Davi pôs 12,5 quilos de
    peixe e uma caixa de 3,5 quilos, e a carga ficou exatamente no limite. Quantos quilos pesa o barco? → 64;
  - `p-preco` (variação, numérica): o preço de um jogo subiu 50% e, depois, caiu 10%. Ao todo, o preço subiu quantos por
    cento? → 35;
  - `p-tanque` (extensão, numérica): um tanque tem 800 litros de água e, a cada hora, perde 10% da água que tem. Quantos
    litros sobram depois de 2 horas? → 648.
- **Erros previstos:** `e-porcento-como-reais` (conceito: trata X% como X reais; reação "Por cento é parte do preço, não
  reais: ache a parte antes de somar ou tirar."); `e-responde-a-parte` (leitura: dá só a parte que muda; reação "Essa é
  só a parte que muda; some ou tire do valor para achar o novo."); `e-inverso-aplica` (conceito: no caminho inverso,
  aplica a porcentagem ao valor dado; reação "A porcentagem é do número que você procura, não do que foi dado.");
  `e-soma-porcentagens` (conceito: soma porcentagens seguidas; reação "A segunda porcentagem é sobre o valor novo: faça
  um passo de cada vez.").
- **Referências** (lidas pelo planejador; as três da amostra de `porcentagem`):
  - `ref-obmep-2025-n1-q8` (OBMEP, Nível 1, 2025, fase 1, Q8; "Só a estrutura: o peso de uma carga com o recipiente não
    deve passar de uma porcentagem de outro peso") → `p-barco`. Na questão, a mochila de uma estudante, 12% do peso
    dela, e pede-se o material; na aula, a carga de um barco, 25% do peso dele, e pede-se o peso do barco (o caminho
    inverso). A âncora e a exploração não usam mochila.
  - `ref-opm-2021-q2` (OPM, Categoria do 6º ano, 2021, Q2; "Só a estrutura: um preço é multiplicado por fatores seguidos
    e acha-se a variação percentual de um ciclo") → `p-preco`. Na questão, dois vendedores na internet e fatores com
    muitas casas; na aula, um aumento e um desconto inteiros.
  - `ref-opm-2023-q5` (OPM, Categoria do 6º ano, 2023, Q5; "Só a estrutura: a cada passo sai 10% do que há, e o que sai
    depende do valor novo") → `p-tanque`. Na questão, duas jarras trocando suco a cada minuto; na aula, um tanque que só
    perde água.
- **Quadro:** "Problema" (`q-ancora-1` "tênis 80; 15% de desconto", `q-ancora-2` "68", `q-inverso` "75% = 45 → 25% = 15
  → 60", `q-exemplo-2` "50 → 60 → 48"); "Três jeitos" (`q-dez` "10% = 8; 5% = 4; 80 − 12 = 68", `q-fracao` "15/100 =
  3/20; 80 ÷ 20 × 3 = 12", `q-fica` "80 × 0,85 = 68", `q-cuidado` "15% ≠ 15 reais"); "Variações" (`q-var-dois` "200 →
  180 → 162", `q-var-cem` "+100% = dobro"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `aos_poucos(valor: Fr, pct: i64) -> Fr` soma (ou tira) `|pct|` vezes o 1% do valor (força bruta: um
por cento de cada vez); o método é `valor × (100 + pct) / 100` ou a decomposição 10% + 5%. `antes(pago, pct)` varre o
preço antigo em centavos de 1 a 100.000 com `aos_poucos == pago` (`so_um`). `seguidas(valor, &[pct])` aplica um depois
do outro. `jarras(minutos)` simula a OPM 2023 Q5. Os erros são regras: `e-porcento-como-reais` = valor ± pct;
`e-responde-a-parte` = a parte que muda; `e-inverso-aplica` = `aos_poucos(pago, −pct)` (a porcentagem do valor final);
`e-soma-porcentagens` = `aos_poucos` com a soma das porcentagens.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-80-por-10 / r-8-por-2 / r-8-mais-4 | num | — | 8 / 4 / 12 | `Conta`; aparecem nas falas | — |
| ex-dez | num | 240; 10% | 24 | 10 vezes o 1% de 240; método 240 ÷ 10 | — |
| ex-desconto-35 | num | 240; −35% | 156 | `aos_poucos(240, −35)`; método 240 × 65/100 | 205 = 240 − 35 (e-porcento-como-reais); 84 = o desconto (e-responde-a-parte) |
| ex-aumento-25 | num | 240; +25% | 300 | `aos_poucos(240, 25)`; método 240 ÷ 4 + 240 | 60 = o aumento (e-responde-a-parte) |
| ex-inverso | num | +50% → 270 | 180 | `antes(270, 50)`; método 270 ÷ 3 × 2 | 135 = 270 − 50% de 270 (e-inverso-aplica) |
| v-padrao | num | 30% de 150 | 45 | 30 vezes o 1% de 150 | — |
| v-mais-de-cem | num | 150% de 40 | 60 | 150 vezes o 1% de 40; método 40 + 20 | — |
| v-dois-descontos | num | 200; −10%, −10% | 162 | `seguidas(200, &[−10, −10])`; método 200 × 0,9 × 0,9 | 160 = `aos_poucos(200, −20)` (e-soma-porcentagens) |
| v-cem | num | 35; +100% | 70 | `aos_poucos(35, 100)`; método 2 × 35 | 135 = 35 + 100 (e-porcento-como-reais) |
| v-inverso | num | 36 é 45% | 80 | os x em centésimos de 1 a 100.000 com 45% de x = 36: só 80; método 36 ÷ 45 × 100 | 16,2 = 45% de 36 (e-inverso-aplica) |
| v-regra | ME | P, X | "P − P × X × X ÷ 10.000" | closures `fn(p, x) -> Fr` contra `seguidas(p, &[x, −x])` para p de 1 a 200 e x de 1 a 99; só a correta acerta todas (`confere_formulas`) | "P" (e-soma-porcentagens); "P − X", "P − P × X ÷ 100", "P × X ÷ 100" (sem erro) |
| sv-desconto-20 | num | 45; −20% | 36 | `aos_poucos(45, −20)` | — |
| s-aumento | num | 900; +10% | 990 | `aos_poucos(900, 10)` | 910 = 900 + 10 (e-porcento-como-reais) |
| s-desconto | num | 64; −25% | 48 | `aos_poucos(64, −25)` | 16 = o desconto (e-responde-a-parte) |
| s-inverso | num | −10% → 81 | 90 | `antes(81, −10)`; método 81 ÷ 9 × 10 | 89,1 = 81 + 10% de 81 (e-inverso-aplica) |
| p-barco | num | 12,5 + 3,5; 25% | 64 | os pesos x em décimos de 1 a 10.000 com 25% de x = 16: só 64; método 16 × 4 | 4 = 25% de 16 (e-inverso-aplica) |
| p-preco | num | +50%, −10% | 35 | `seguidas(100, &[50, −10])` − 100, conferido para outros preços iniciais (o resultado não depende do preço); método 1,5 × 0,9 = 1,35 | 40 = 50 − 10 (e-soma-porcentagens) |
| p-tanque | num | 800; −10% por hora; 2 h | 648 | `seguidas(800, &[−10, −10])`; método 800 × 0,9 × 0,9 | 640 = `aos_poucos(800, −20)` (e-soma-porcentagens) |

Erros: 4 previstos e **14** valores conferidos (`confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 14)`).
Contas da exposição conferidas: "80 ÷ 10 = 8", "8 ÷ 2 = 4", "8 + 4 = 12", "80 − 12 = 68" (= `aos_poucos(80, −15)`),
"15/100 = 3/20", "80 ÷ 20 × 3 = 12", "80 × 0,85 = 68" (com `Fr::decimal`), "80 − 15 = 65", "45 ÷ 3 = 15",
"15 × 4 = 60" (= `antes(45, −25)`), "50 + 10 = 60" e "60 − 12 = 48" (= `seguidas(50, &[20, −20])`). `questoes_reais`:
na OPM 2023 Q5, `jarras(1)` dá 910 e 90 (o exemplo do enunciado) e `jarras(2)` dá 837,1 e 162,9 (o item a), sem citar nada
disso na aula.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBMEP 2019 F1 Q2 e Q17; 2022 F1 Q3; 2023 F1 Q6, Q10 e Q16; 2025 F1 Q6, Q8 e Q12 | `onde` das fontes `obmep-2019-f1`, `obmep-2022-f1`, `obmep-2023-f1` e `obmep-2025-f1` em `curriculo/mapa-curricular.json` (Drive: `curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`). A prova de 2023 é imagem: ler as páginas 2 a 4 como imagem |
| OPM 2021 Q2; OPM 2023 Q5; OPM 2024 Q5 | `onde` das fontes `opm-2021`, `opm-2023` e `opm-2024`, só o bloco do 6º e 7º anos |

## Paralelismo
Antes do worktree deste bloco, **sequencial**, a feature `aulas-infra-fracoes` do passo 0 (mexe em `tests/comum/`, que
este bloco usa). Ela pode rodar junto com o bloco 12, cujos arquivos não toca. Depois do merge dela, este bloco roda
**em paralelo com o bloco 12** (`aulas-geometria-3`), cada um no seu worktree (2 agentes pesados no máximo).

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-infra-fracoes` / `feat/aulas-infra-fracoes` (passo 0) | `crates/olimpic-core/tests/comum/aulas.rs`, `crates/olimpic-core/tests/aulas_do_curso.rs`, `crates/olimpic-core/tests/aulas_padroes_e_equacoes/de_tras_para_frente.rs` |
| `../Olimpic-wt/aulas-geometria-3` / `feat/aulas-geometria-3` | ver `docs/planos/aulas-geometria-3.md` (objetos `areas-por-decomposicao` e `visao-espacial` do mapa e `tests/aulas_geometria_3/`) |
| `../Olimpic-wt/aulas-fracoes` / `feat/aulas-fracoes` | `aulas/fracao-de-quantidade.json`, `aulas/somar-e-comparar-fracoes.json`, `aulas/numeros-decimais.json`, `aulas/porcentagem.json`, `curriculo/mapa-curricular.json` (só os objetos `fracoes`, `decimais` e `porcentagem`), `crates/olimpic-core/tests/aulas_fracoes/main.rs`, `.../fracao_de_quantidade.rs`, `.../somar_e_comparar_fracoes.rs`, `.../numeros_decimais.rs`, `.../porcentagem.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Este bloco muda a linha
`"aulas_previstas"` de `fracoes` (linha 394 hoje), `decimais` (405) e `porcentagem` (416); o bloco 12, as de
`areas-por-decomposicao` (374) e `visao-espacial` (384). Entre a última linha que o bloco 12 toca e a primeira deste
ficam 9 linhas intactas (`},`, `{`, `id`, `nome`, `area`, `descricao` e os 3 de `pre_requisitos` de `fracoes`). O
planejador simulou as duas edições num clone: `git merge-tree --write-tree` entre os dois branches saiu 0, e também
entre o `main` com o bloco 12 e o branch deste; depois dos dois merges o JSON é válido e tem 31 tópicos com lista
`aulas`. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do
mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-geometria-2 (já mergeados) → **feat/aulas-infra-fracoes** (passo 0, sozinha) →
feat/aulas-geometria-3 → **feat/aulas-fracoes**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0 (no `main`, depois do merge da infra): `grep -rn "struct Fr\b" crates/olimpic-core/tests/` → só
      `comum/aulas.rs`; `cargo test -p olimpic-core --test aulas_padroes_e_equacoes` e `--test aulas_do_curso` passam
      (este com `fracoes_exatas_fazem_as_quatro_operacoes`).
- [ ] `grep -rn "struct Fr\b\|fn escrita_decimal" crates/olimpic-core/tests/aulas_fracoes/` → nada (o bloco não copia).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 40 linhas `ok:` (as 36 do `main` e as 4 do bloco), as
      4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_fracoes` → 25 testes passam (6 por aula e `fracoes_por_extenso`).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 40 aulas (inclui
      `referencias_de_toda_aula_reais_e_da_amostra` e a voz sem símbolo cru: "/" entre dígitos vira "sobre", "%" vira
      "por cento").
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; legenda, quadro final e glifos percorrem as 40 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 13. Frações e decimais (\`aulas-fracoes\`) | 4 | 4 | \`fracao-de-quantidade\`, \`somar-e-comparar-fracoes\`, \`numeros-decimais\`, \`porcentagem\` |`
      e `| **Total** | 50 | 40 | |`.
- [ ] `git diff --stat main...feat/aulas-fracoes` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-fracoes -- curriculo/mapa-curricular.json` → só linhas nos objetos `fracoes` (5),
      `decimais` (4) e `porcentagem` (4).
- [ ] Frações por extenso fora do quadro e das contas: nenhuma fala (`"fala"`) das 4 aulas tem `[0-9]/[0-9]` sem ser
      conta com `=` (o executor confere com `grep -n '"fala": "[^"]*[0-9]/[0-9]' aulas/fracao-de-quantidade.json
      aulas/somar-e-comparar-fracoes.json aulas/numeros-decimais.json aulas/porcentagem.json` e justifica cada linha).
- [ ] Depois do merge do bloco 12, no repositório principal: `git merge-tree --write-tree main feat/aulas-fracoes` →
      saída 0. Depois dos dois merges, `validar-aula -- aulas` no `main` → 44 linhas `ok:` e `--progresso` →
      `| **Total** | 50 | 44 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas e confirma a
      estrutura das `observacao`; compara `p-esporte` com a OBMEP 2023 Q16, `p-livro` com a OBMEP 2023 Q10, `p-copos` com
      a OBMEP 2019 Q17, `p-pacote` com a OBMEP 2022 Q3, `p-lapis` com a OBMEP 2025 Q12 e `p-barco` com a OBMEP 2025 Q8
      (contexto, disposição e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A voz ler "3/8" como "3 sobre 8" nas falas | alta | Decisão 3: por extenso nas falas, enunciados, alternativas e reações; "3/8" só no quadro e em contas; aceite com o `grep`; mudar a voz fica para um item futuro |
| Infra quebrar o bloco 4 ao mover `Fr` | baixa | `texto()` de inteiros não muda; o aceite do passo 0 roda `aulas_padroes_e_equacoes` inteiro; `escrita_decimal` com o mesmo resultado de `cita` (teste) |
| Estouro nas contas de `Fr` | baixa | `i128` nas contas e pânico claro se não couber; os números do bloco são pequenos |
| Gabarito decimal digitado de outro jeito ("0,320", "8/25") | baixa | O core compara `Numero` exato: "0,32", "0,320" e "8/25" são o mesmo número |
| Termo usado sem definição ("numerador", "denominador comum", "milésimo") | média | Regra das falas desta seção (lição do bloco 10); o executor lista, no commit, a fala que define cada termo |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas; antes do commit, o executor lê cada reação contra cada pergunta ligada (lição do bloco 5) |
| Enunciado parecido demais com a questão real | média | Contexto, disposição e pergunta trocados (ver "Referências" de cada aula: canudinho → chocolate, pede-se o todo; bicicletas → esporte, pede-se a quantidade; figurinhas de três → livro de dois; canecas despejadas → copos que enchem a jarra; ponte com dois limites → caixa com um; terceiro em ordem → diferença; pirulitos, preço de 50 → lápis, preço de um; mochila → barco, caminho inverso); o crítico compara |
| Bloco 14 citar de novo a OBMEP 2025 Q12 | média | Decisão 7; o orquestrador repassa o aviso ao planejador do bloco 14 |
| Conflito no JSON do mapa com o bloco 12 | baixa | 9 linhas intactas entre as edições; merge simulado sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas ("a terceira casa depois da vírgula"). `fala-fluida` D7 (letra solta) e D8 (`-x²`) são contornadas: as
letras só aparecem nas `v-regra`, separadas por espaço, e não há expoente.
