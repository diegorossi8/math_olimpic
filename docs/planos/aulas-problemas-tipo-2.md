# Plano: aulas-problemas-tipo-2

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 15** "Problemas-tipo II" (`aulas-problemas-tipo-2`):
tópicos `idades` (1 aula) e `encontro-e-perseguicao` (1 aula). São 2 aulas, as últimas do item 11.
**Tipo de entrega:** conteudo   **Data:** 2026-12-07

**Procedimento comum:** `docs/planos/aulas-lotes.md`, com a estrutura da aula, as falas, os números, as referências, o
aceite padrão e a seção final "Lições dos críticos", que vale inteira aqui. **Modelos de forma:**
`docs/planos/aulas-fracoes.md`, `docs/planos/aulas-geometria-3.md` e o plano irmão `docs/planos/aulas-proporcao.md`.
**API de teste:** `crates/olimpic-core/tests/comum/aulas.rs` (inclusive `Fr`, que já está no `main`) e
`aulas/LEIA-ME.md`. O molde é `crates/olimpic-core/tests/aulas_problemas_tipo_1/` (problema-tipo resolvido por
tabela, por partes e por força bruta). **Depende de:** blocos 1 a 13 mergeados no `main` (44 aulas). Os blocos 12 e 13
estão em execução e entram antes deste (passo 0). **Roda em paralelo com** `aulas-proporcao` (bloco 14), com arquivos
disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 2 aulas do bloco, com todo gabarito conferido por força bruta (anos varridos um a um, móveis andando minuto
a minuto) e por contas exatas (`Fr`) no teste do bloco:
- `idades`: a diferença entre duas idades não muda com o tempo; "N vezes a idade" pela tabela, pelas partes e pela
  balança; olhar para o passado; soma de idades que cresce um ano por pessoa; um "dobro" que nunca volta;
- `encontro-e-perseguicao`: dois móveis em sentidos opostos (as velocidades se somam) e no mesmo sentido (uma se tira
  da outra); o ponto de encontro; a vantagem de quem saiu antes; a pista circular.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md` e as pastas de teste
  de outros blocos. Por rodar em paralelo, o bloco **não** mexe em `tests/comum/`.
- Equação com letra nos textos falados. A letra `N` aparece só no quadro da aula `idades` (método da balança, forma
  compacta, que não é falada) e nas `v-regra` (consoantes separadas por espaço).
- Trem com comprimento que atravessa ponte ou túnel (exemplo da metodologia), ponteiros de relógio, velocidade que
  muda no meio do caminho (fora a troca de `questoes_reais` da OBM 2006 Q9), idades em meses e datas de aniversário.
- Uma velocidade só, escala e velocidade média: são do bloco 14 (`escala-e-velocidade`). Aqui há sempre **dois**
  móveis.
- Funções do bloco 14 (`km_andados`, `reparte_igual`, `pares_na_razao`...). Este bloco não importa nada de
  `tests/aulas_proporcao/` nem copia de lá (decisão 2).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, o executor troca o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Fração exata `Fr` (`de`, `novo`, `ler`, `inteiro`, `decimal`, `+ − × ÷`, `Ord`, `impl Valor`) | `crates/olimpic-core/tests/comum/aulas.rs` (já no `main`, feature `aulas-infra-fracoes`) | Valores de erro não inteiros (7,5; 6,5; 0,8; 0,75; 1,5) e o passo fracionário de `falta_na_chegada`. Tabelas `Linha<E, Fr>` nas duas aulas |
| Tabela de casos e erros | `Caso::{Conta, Num, Alts, Proprio}`, `Linha`, `confere_gabaritos`, `confere_erros_da_aula`, `erros_com_valor`, `erros_das_alternativas`, `erros_sem_valor` | `casos()` e `erros_do_proprio` de cada módulo, como nos blocos anteriores |
| Problema sem solução | `ItemSemSolucao`, `confere_sem_solucao`, `erros_dos_itens_sem_solucao` | `v-nunca` das duas aulas |
| Alternativas de texto | `confere_formulas`, `confere_gabarito(p, None)`, `confere_gabarito_texto` | as 2 `v-regra` |
| Força bruta | `so_um`, `tuplas` | soluções únicas; as triplas de idades de `v-tres-irmaos` (`tuplas(&[31; 3])`) |
| Exposição, quadro, variação, estrutura | `falas_da_exposicao`, `confere_falas`, `confere_quadro`, `confere_variacao`, `confere_estrutura_padrao`, `confere_enunciado`, `confere_pecas_da_revisao`, `confere_explicacao`, `juntar`, `virgulas` | Testes `contas_da_exposicao`, `sequencia_de_variacao` e `contagens` |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs` | Mesmo molde: `tests/aulas_problemas_tipo_2/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um `mod` por aula |
| Soma e diferença, partes iguais | aulas `soma-e-diferenca` (bloco 3) e `soma-e-razao` (bloco 14) | Pré-requisito citado no `plano` da aula `idades` ("1 parte", "2 partes"). `par`/`igualar` de `soma_e_diferenca.rs` e `pares_na_razao` do bloco 14 **não** são usadas: aqui a força bruta varre **anos**, e não divisões de um total |
| Velocidade | aula `escala-e-velocidade` (bloco 14) | Pré-requisito citado no `plano` da aula `encontro-e-perseguicao`. `km_andados` (bloco 14) **não** é usada: aqui tudo é em metros por minuto ou quilômetros por hora com horas inteiras, e os móveis andam passo a passo em `encontro`/`alcance` |
| Referências | evidências dos tópicos em `curriculo/mapa-curricular.json`; PDFs (seção "Referências lidas") | 6 referências, todas lidas pelo planejador. Nenhuma é citada por outra aula do `main`, dos branches `feat/aulas-geometria-3` e `feat/aulas-fracoes`, dos planos dos blocos 12, 13 e 14 |

## Decisões
1. **Ids.** `idades` (tópico `idades`) e `encontro-e-perseguicao` (tópico `encontro-e-perseguicao`). O id repete o do
   tópico, como `soma-e-diferenca`.
2. **Sem feature de infraestrutura.** `Fr` já está em `comum/`. Nenhuma função daqui existe em outro bloco: o
   planejador procurou `anos_ate`, `anos_atras`, `so_ao_mais_novo`, `so_ao_mais_velho`, `partes_erradas`,
   `nascimentos`, `cadastro`, `encontro`, `alcance`, `alcance_com_atraso`, `na_pista` e `falta_na_chegada` no `main` e
   nos branches dos blocos 12 e 13, sem achar nenhuma. `corrida` **não** é usado como nome, porque já existe em
   `aulas_logica/tabelas_e_ordens.rs`. As duas aulas não dividem função: cada uma fica no seu módulo, e o `main.rs` só
   tem a doc e os `mod`.
3. **Referências pelas evidências.** Os dois tópicos não têm questão na amostra; o teste
   `referencias_reais_e_da_amostra` aceita as **evidências** do tópico. A aula `idades` cita a evidência OBM 2006 F1
   Q17, e a aula `encontro-e-perseguicao` cita as duas evidências, OBM 2006 F1 Q9 e OBM 2012 F1 Q5. As outras 3
   referências (OBMEP 2005 F1 Q18 e Q20, OBM 2008 F1 Q20) são do Nível 1, fase 1, lidas no PDF.
4. **Unidades e números inteiros.** Velocidades em "metros por minuto" (ou "metros por segundo") e "quilômetros por
   hora", sempre com encontro em minutos, segundos ou horas **inteiros**. Abreviações ("m/min", "km/h", "m", "km")
   só no quadro. O teste genérico já acusa o "/" cru na voz.
5. **Sentido e direção.** "Sentidos opostos" e "mesmo sentido" são os dois termos da aula 2, definidos numa fala antes
   da 1ª pergunta. "Uma indo na direção da outra" só descreve o encontro, e não é usado com outro sentido.
6. **Contas exatas.** Tudo em `i64` ou `Fr`, sem `f64`. As forças brutas trabalham com contagens: anos somados um a
   um, metros andados minuto a minuto e metros da corrida passados um a um.
7. **Nenhuma resposta numérica a partir de 1000.** A maior é 675 (`v-inversao` da aula 2).

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-problemas-tipo-2`).** No `main`:
   ```
   git log --oneline main | grep -cE "merge: feat/aulas-(geometria-3|fracoes)$"   # 2
   ls aulas/*.json | wc -l                                                     # 44
   grep -c '"aulas": \[' curriculo/mapa-curricular.json                        # 31
   grep -rnE "fn (anos_ate|anos_atras|so_ao_mais_novo|so_ao_mais_velho|partes_erradas|nascimentos|cadastro|encontro|alcance|alcance_com_atraso|na_pista|falta_na_chegada)\b" crates/olimpic-core/tests/
   ```
   O último `grep` não acha nada. Se achar uma dessas funções em `comum/`, o bloco a usa. Se achar na pasta de outro
   bloco, o orquestrador a extrai antes, numa feature sozinha.
   — arquivos: nenhum — teste: os comandos.

1. **Aula `idades`** (seção "Aula 5"). Escrever `aulas/idades.json`. Em `curriculo/mapa-curricular.json`, no objeto do
   tópico `idades`, logo depois da linha `"aulas_previstas": 1,` (que já tem vírgula e é seguida de `"evidencias"`),
   **inserir** três linhas: `"aulas": [`, `"idades"` e `],`, com a indentação do objeto. Nenhuma outra linha muda.
   Criar `crates/olimpic-core/tests/aulas_problemas_tipo_2/main.rs` (doc do bloco, `#[path = "../comum/mod.rs"] mod
   comum;` e `mod idades;`) e `crates/olimpic-core/tests/aulas_problemas_tipo_2/idades.rs` com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao`, `contagens` e
   `questoes_reais`.
   — arquivos: `aulas/idades.json`, `curriculo/mapa-curricular.json`, `.../aulas_problemas_tipo_2/main.rs`,
   `.../aulas_problemas_tipo_2/idades.rs`
   — teste: `cargo test -p olimpic-core --test aulas_problemas_tipo_2 idades`. Se o gabarito de `ex-quadruplo` fosse 9
   (68 ÷ 4 − 8, o tempo passando só para a neta), `anos_ate(68, 8, 4)` daria 12 e o teste falharia.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `encontro-e-perseguicao`** (seção "Aula 6"). Escrever `aulas/encontro-e-perseguicao.json`. No objeto
   `encontro-e-perseguicao` do mapa, a mesma inserção de três linhas depois de `"aulas_previstas": 1,`, com
   `"encontro-e-perseguicao"`. Acrescentar `mod encontro_e_perseguicao;` ao `main.rs` e criar
   `.../encontro_e_perseguicao.rs` com os 6 testes.
   — arquivos: `aulas/encontro-e-perseguicao.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../encontro_e_perseguicao.rs`
   — teste: `cargo test -p olimpic-core --test aulas_problemas_tipo_2 encontro_e_perseguicao`. Se o gabarito de
   `ex-tempo` fosse 18 (360 ÷ 20, as velocidades tiradas em vez de somadas), `encontro(360, 50, 70)` daria
   `Some((3, 150))` e o teste falharia.

3. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 6 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-problemas-tipo-2`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão.

## As aulas do bloco

Valem para as duas aulas:
- 42 min (4, 3, 12, 12, 3, 8) e 20 perguntas: 8 de verificação, 6 de variação, 3 de saída e 3 de prática.
- Âncora sem pergunta. Exposição com ao menos 10 falas e um `escrever` por método **antes** da 1ª pergunta.
- Quadro com 4 regiões de 4, 4, 2 e 2 entradas (`confere_estrutura_padrao`).

Os textos das falas são do executor, dentro das regras de `aulas-lotes.md` e das decisões 4 e 5. Outras regras:
- **Toda palavra técnica usada numa pergunta é definida numa fala antes dela** (lição do bloco 10). Aula 5: "diferença",
  "dobro", "triplo", "quádruplo", "N vezes", "parte". Aula 6: "velocidade", "sentidos opostos", "mesmo sentido",
  "alcançar", "vantagem", "pista circular", "volta".
- **Toda pergunta se entende sozinha** (lição do bloco 11): ela repete os dados.
- Letras que valem números só nas `v-regra` (consoantes separadas por espaço) e, na aula 5, na linha da balança do
  quadro (forma compacta, não falada). A fala da balança diz "os anos que faltam", e não "N".
- Fala de transição não entrega a resposta do item seguinte.
- A aula 6 explica a pista circular **na exposição**, antes das perguntas: em sentidos opostos, os dois se encontram
  quando, juntos, completam uma volta; no mesmo sentido, o mais rápido alcança o outro quando está uma volta à frente.

**Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de casos e lista a mudança no commit.

A variação de toda aula segue esta ordem, com todos os itens `um_problema_muitas_variacoes` menos o último: padrao
[separacao], nao_padrao [contraste], impossibilidade [contraste], caso_limite [contraste] e inversao [separacao]. Por
último vem `v-regra` [generalizacao; generalizacao; muitos_problemas_uma_solucao].

### Aula 5 — `idades`: "Idades: a diferença não muda"
- **topico:** "Idades: a diferença entre as idades é constante; dobro, triplo e N vezes no futuro e no passado".
- **plano:**
  - Central: o tempo passa igual para todos. A cada ano, cada pessoa ganha 1 ano, e a diferença entre duas idades
    nunca muda. Se a mãe tem 36 e o filho 8, a diferença é 28 hoje e sempre. Quando a mãe tiver o triplo, a diferença
    vale 2 partes (3 partes − 1 parte), então 1 parte = 14: o filho terá 14, daqui a 14 − 8 = 6 anos.
  - Difícil: passar o tempo só para uma pessoa (36 ÷ 3 = 12; 12 − 8 = 4); achar que "o triplo" dá 3 partes de
    diferença; somar os anos uma vez só numa soma de idades; achar que a razão entre as idades fica fixa.
  - Chave: escrever a diferença primeiro; desenhar as partes; conferir na tabela de anos.
  - Pré-requisito: a aula `soma-e-diferenca` (bloco 3) e a aula `soma-e-razao` (bloco 14).
- **Revisão:** `r-36-menos-8` → 28; `r-28-por-2` → 14; `r-14-vezes-3` → 42. Fala final: "Essas contas aparecem já,
  já, num problema de idades."
- **Âncora:** a mãe tem 36 anos, e o filho, 8. Daqui a quantos anos a mãe terá o triplo da idade do filho?
- **Exposição:**
  - (1) **Tabela de anos:** 36 e 8; 37 e 9; ... até 42 e 14, quando 14 × 3 = 42. São 6 anos.
  - (2) **Partes:** a diferença é 36 − 8 = 28 e nunca muda. No triplo, a mãe tem 3 partes e o filho 1: a diferença é
    2 partes. 28 ÷ 2 = 14 é o filho; 14 − 8 = 6 anos.
  - (3) **Balança:** daqui a alguns anos, a mãe terá 36 mais esses anos, e isso pesa o mesmo que 3 vezes o filho com
    esses anos. Tirando dos dois lados, 36 − 24 = 12 vale 2 vezes os anos: 12 ÷ 2 = 6. No quadro, a forma compacta com
    `N`.
  - **Cuidado:** o tempo passa para os dois. 36 ÷ 3 = 12 e 12 − 8 = 4 está errado: daqui a 4 anos, a mãe terá 40, e
    não 36.
  - **Incógnita variada (o passado):** há quantos anos a mãe tinha 8 vezes a idade do filho? A diferença 28 vale
    8 − 1 = 7 partes: 28 ÷ 7 = 4 é o filho naquela época, e 8 − 4 = 4 anos atrás (36 − 4 = 32 e 8 × 4 = 32).
  - **Segundo exemplo (soma):** dois irmãos somam 20 anos. Daqui a 5 anos, cada um ganha 5: 20 + 10 = 30.
- **Exploração (problema novo: um avô tem 68 anos, e a neta, 8):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-diferenca` | "Um avô tem 68 anos, e a neta, 8. Daqui a 15 anos, qual será a diferença entre as duas idades?" | 60 | a diferença não muda |
  | `ex-quadruplo` | "Um avô tem 68 anos, e a neta, 8. Daqui a quantos anos o avô terá o quádruplo da idade da neta?" | 12 | 2: 60 = 3 partes |
  | `ex-13-vezes` | "Um avô tem 68 anos, e a neta, 8. Há quantos anos o avô tinha 13 vezes a idade da neta?" | 3 | o passado: 60 = 12 partes |
  | `ex-soma` | "Um avô tem 68 anos, e a neta, 8. Qual será a soma das duas idades daqui a 5 anos?" | 86 | segundo exemplo |

- **Variação:**
  - `v-padrao` [padrao]: um pai tem 40 anos, e a filha, 10. Daqui a quantos anos o pai terá o dobro da idade da filha?
    → 20.
  - `v-tres-irmaos` [nao_padrao]: três irmãos somam 30 anos. Qual será a soma das idades deles daqui a 4 anos? → 42.
  - `v-nunca` [impossibilidade] (múltipla escolha): a Lia tem 11 anos, e o irmão, 6. Daqui a quantos anos a Lia terá o
    dobro da idade do irmão? → "Nenhum: isso aconteceu há 1 ano e não volta". Alternativas: a correta, "1", "5", "3"
    e "7".
  - `v-ao-nascer` [caso_limite]: a mãe tinha 30 anos quando o filho nasceu. Hoje ela tem o quádruplo da idade dele.
    Quantos anos o filho tem? → 10.
  - `v-inversao` [inversao]: a mãe é 27 anos mais velha que o filho. Daqui a 5 anos, ela terá o dobro da idade dele.
    Quantos anos o filho tem hoje? → 22.
  - `v-regra` (múltipla escolha) [generalizacao]: "A mãe é D anos mais velha que o filho. Quantos anos o filho terá
    quando a mãe tiver N vezes a idade dele?" → "D ÷ (N − 1)". Alternativas: a correta, "D ÷ N", "D ÷ (N + 1)",
    "D × N" e "D − N".
- **Síntese:** quadro "a diferença das idades nunca muda" e "N vezes: a diferença vale N − 1 partes".
  `sv-dobro` (numérica) "Um pai tem 44 anos, e o filho, 12. Daqui a quantos anos o pai terá o dobro da idade do
  filho?" → 20.
- **Saída:**
  - `s-futuro`: uma tia tem 51 anos, e o sobrinho, 9. Daqui a quantos anos a tia terá o triplo da idade dele? → 12.
  - `s-passado`: uma mãe tem 38 anos, e a filha, 10. Há quantos anos a mãe tinha 8 vezes a idade da filha? → 6.
  - `s-vezes`: uma mãe tem 36 anos, e o filho, 12. Daqui a 12 anos, a idade da mãe será quantas vezes a do filho? → 2.
- **Prática:**
  - `p-nascimento` (base, numérica): no fim de 2020, a idade de um pai era o quádruplo da idade da filha, a Bia. Os
    anos em que os dois nasceram somam 4000. Quantos anos o pai faz em 2026? → 38. (Nasceram em 1988 e 2012.)
  - `p-cadastro` (variação, numérica): em 2026, o Davi preencheu um cadastro e, sem querer, trocou de lugar os dois
    últimos algarismos do ano em que nasceu. O sistema calculou que ele tinha só 5 anos. Contando a idade como o ano
    de agora menos o ano de nascimento, quantos anos o Davi tem? → 14. (Nasceu em 2012; o sistema leu 2021.)
  - `p-soma-idades` (extensão, numérica): numa família, o pai e a mãe somam 80 anos, e os três filhos somam 20.
    Daqui a quantos anos a soma das idades dos pais será o dobro da soma das idades dos filhos? → 10.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-soma-so-a-um` | conceito | passa o tempo só para uma das pessoas | "O tempo passa para os dois: some ou tire os anos das duas idades." |
  | `e-partes-erradas` | execução | põe N partes na diferença, em vez de N − 1 | "A diferença vale só as partes a mais: no dobro é 1 parte, no triplo são 2." |
  | `e-soma-uma-vez` | execução | soma os anos uma vez só numa soma de idades | "Cada pessoa ganha esses anos: some os anos uma vez para cada pessoa." |
  | `e-razao-fixa` | conceito | acha que a razão entre as idades não muda | "A razão muda com o tempo; só a diferença fica igual." |

- **Referências** (lidas pelo planejador; a primeira é a evidência do tópico `idades`):
  - `ref-obm-2006-n1-q17` (OBM, Nível 1, 2006, fase 1, Q17) → `p-nascimento`. Observação: "Só a estrutura: num ano
    dado, a idade de uma pessoa é um múltiplo da de outra, e os dois anos de nascimento somam um total dado; daí saem
    as idades e a idade pedida em outro ano". Na questão, neto e avó (metade, fim de 1994, soma 3844), e pede-se a
    idade do neto em 2006. Na aula, pai e filha (quádruplo, fim de 2020, soma 4000), e pede-se a idade do **pai**.
  - `ref-obmep-2005-n1-q20` (OBMEP, Nível 1, 2005, fase 1, Q20) → `p-cadastro`. Observação: "Só a estrutura: o ano de
    nascimento escrito com os dois últimos algarismos trocados dá uma idade errada, e a idade certa sai dessa troca".
    Na questão, a idade errada é **maior** (56) e o menino escreve o ano. Na aula, um sistema de cadastro calcula uma
    idade **menor** (5), em 2026.
  - `ref-obmep-2005-n1-q18` (OBMEP, Nível 1, 2005, fase 1, Q18) → `p-soma-idades`. Observação: "Só a estrutura: duas
    quantidades crescem em ritmos diferentes, e pergunta-se quando uma será um múltiplo da outra". Na questão,
    moedas guardadas por mês (uma criança para em junho) e o triplo; na aula, somas de idades que crescem 2 e 3 por
    ano, e o dobro.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "mãe 36, filho 8; triplo quando?", `q-ancora-2` "daqui a 6 anos: 42 e 14", `q-inverso` "8 vezes: 28 ÷ 7 = 4 → há 4 anos", `q-exemplo-2` "soma 20 → daqui a 5: 20 + 10 = 30" |
  | "Três jeitos" | `q-tabela` "36 e 8; 37 e 9; ... 42 e 14", `q-partes` "28 = 2 partes; 1 parte = 14; 14 − 8 = 6", `q-balanca` "36 + N = 3 × (8 + N) → 12 = 2 × N → N = 6", `q-cuidado` "36 ÷ 3 − 8 = 4: não" |
  | "Variações" | `q-var-nunca` "Lia 11, irmão 6: o dobro foi há 1 ano", `q-var-nascer` "diferença 30 = 3 partes → 10" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `anos_ate(a, b, n) -> Option<i64>`: varre t de 0 a 120, somando 1 ano às **duas** idades, e devolve o único t com
  `a + t == n × (b + t)` (`None` se não há).
- `anos_atras(a, b, n) -> Option<i64>`: varre x de 0 a b com `a − x == n × (b − x)`.
- `nascimentos(ano, vezes, soma_dos_anos) -> (i64, i64)`: varre a idade menor m de 0 a 120, com a maior = vezes × m, e
  guarda a que tem `(ano − m) + (ano − vezes × m) == soma_dos_anos` (`so_um`). Devolve (menor, maior) naquele ano.
- `cadastro(ano, mostrada) -> i64`: varre os anos de nascimento y de 1900 a `ano`, troca os dois últimos algarismos e
  guarda o y com `ano − trocado == mostrada` (`so_um`). Devolve a idade certa, `ano − y`.
- As regras dos erros: `e-soma-so-a-um` = `so_ao_mais_novo(a, b, n)` = a ÷ n − b, ou `so_ao_mais_velho(a, b, n)` =
  n × b − a (em `v-nunca`), ou (a + t) − b (em `ex-diferenca`); `e-partes-erradas` = `partes_erradas(dif, n)` = dif ÷
  n (a idade do mais novo), menos a idade de hoje no futuro, ou tirada dela no passado; `e-soma-uma-vez` = soma + t;
  `e-razao-fixa` = a ÷ b de hoje.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-36-menos-8 / r-28-por-2 / r-14-vezes-3 | num | — | 28 / 14 / 42 | `Conta`; aparecem nas falas | — |
| ex-diferenca | num | 68 e 8; 15 anos | 60 | a diferença `(68 + t) − (8 + t)` para todo t de 0 a 120 é uma só (`so_um` do conjunto); a de t = 15 | 75 = (68 + 15) − 8 (e-soma-so-a-um) |
| ex-quadruplo | num | 68 e 8; 4 vezes | 12 | `anos_ate(68, 8, 4)`; método 60 ÷ 3 − 8 | 9 = 68 ÷ 4 − 8 (e-soma-so-a-um); 7 = 60 ÷ 4 − 8 (e-partes-erradas) |
| ex-13-vezes | num | 68 e 8; 13 vezes | 3 | `anos_atras(68, 8, 13)`; método 8 − 60 ÷ 12 | — |
| ex-soma | num | 68 e 8; 5 anos | 86 | a soma das duas idades com 1 ano a mais para cada uma, 5 vezes | 81 = 76 + 5 (e-soma-uma-vez) |
| v-padrao | num | 40 e 10; dobro | 20 | `anos_ate(40, 10, 2)` | 10 = 40 ÷ 2 − 10 (e-soma-so-a-um); 5 = 30 ÷ 2 − 10 (e-partes-erradas) |
| v-tres-irmaos | num | soma 30; 4 anos | 42 | para toda tripla de `tuplas(&[31; 3])` com soma 30, a soma daqui a 4 anos é a mesma (`so_um` do conjunto) | 34 = 30 + 4 (e-soma-uma-vez) |
| v-nunca | ME sem solução | 11 e 6; dobro | "Nenhum: isso aconteceu há 1 ano e não volta" | `anos_ate(11, 6, 2) == None` e `anos_atras(11, 6, 2) == Some(1)`; `confere_sem_solucao` com `serve(t) = 11 + t == 2 × (6 + t)` | "1" = 2 × 6 − 11 (e-soma-so-a-um); "5", "3", "7" (sem erro) |
| v-ao-nascer | num | diferença 30; quádruplo | 10 | as idades s de 0 a 120 com s + 30 == 4 × s (`so_um`); método 30 ÷ 3 | 7,5 = 30 ÷ 4 (e-partes-erradas) |
| v-inversao | num | diferença 27; dobro em 5 anos | 22 | as idades s de 0 a 120 com `anos_ate(s + 27, s, 2) == Some(5)` (`so_um`); método 27 − 5 | — |
| v-regra | ME | D, N | "D ÷ (N − 1)" | closures `fn(d, n) -> Fr` contra a varredura das idades s com s + d == n × s, para n de 2 a 6 e d múltiplo de n − 1 até 120; só a correta acerta todas (`confere_formulas`) | "D ÷ N" e "D ÷ (N + 1)" (e-partes-erradas); "D × N", "D − N" (sem erro) |
| sv-dobro | num | 44 e 12; dobro | 20 | `anos_ate(44, 12, 2)` | 10 = 44 ÷ 2 − 12 (e-soma-so-a-um) |
| s-futuro | num | 51 e 9; triplo | 12 | `anos_ate(51, 9, 3)` | 8 = 51 ÷ 3 − 9 (e-soma-so-a-um); 5 = 42 ÷ 3 − 9 (e-partes-erradas) |
| s-passado | num | 38 e 10; 8 vezes | 6 | `anos_atras(38, 10, 8)` | 6,5 = 10 − 28 ÷ 8 (e-partes-erradas) |
| s-vezes | num | 36 e 12; 12 anos | 2 | os k de 1 a 99 com 36 + 12 == k × (12 + 12) (`so_um`) | 3 = 36 ÷ 12 (e-razao-fixa) |
| p-nascimento | num | 2020; quádruplo; soma 4000; 2026 | 38 | `nascimentos(2020, 4, 4000)` = (8, 32); 32 + (2026 − 2020) | — |
| p-cadastro | num | 2026; mostrou 5 | 14 | `cadastro(2026, 5)` | — |
| p-soma-idades | num | pais 80; 3 filhos 20; dobro | 10 | os t de 0 a 120 com 80 + 2 × t == 2 × (20 + 3 × t) (`so_um`); método 40 ÷ 4 | — |

São 4 erros previstos e **16** valores conferidos (`e-soma-so-a-um` 6, `e-partes-erradas` 7, `e-soma-uma-vez` 2,
`e-razao-fixa` 1): `confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 16)`. Contas da exposição conferidas,
montadas com `format!` a partir de `anos_ate`, `anos_atras` e dos dados: "36 − 8 = 28", "28 ÷ 2 = 14", "14 − 8 = 6"
(= `anos_ate(36, 8, 3)`), "14 × 3 = 42", "36 − 24 = 12", "12 ÷ 2 = 6", "36 ÷ 3 = 12", "12 − 8 = 4", "28 ÷ 7 = 4",
"8 − 4 = 4" (= `anos_atras(36, 8, 8)`), "36 − 4 = 32", "8 × 4 = 32" e "20 + 10 = 30".

`questoes_reais` confere as questões, sem citar nada disso na aula:
- OBM 2006 Q17: `nascimentos(1994, 2, 3844)` = (48, 96), e o neto tem 48 + 12 = 60 anos em 2006;
- OBMEP 2005 Q20: `cadastro(2005, 56)` = 11 (nasceu em 1994; escrito 1949);
- OBMEP 2005 Q18: com 20 moedas por mês até junho (120) e 30 por mês, o único mês m de 1 a 12 com 30 × m == 3 × 120
  é 12 (dezembro).

### Aula 6 — `encontro-e-perseguicao`: "Encontro e perseguição: somar ou tirar velocidades"
- **topico:** "Encontro e perseguição: sentidos opostos somam as velocidades; mesmo sentido tira uma da outra; pista
  circular".
- **plano:**
  - Central: quando duas pessoas andam em sentidos opostos, uma indo na direção da outra, a distância entre elas
    diminui a soma das velocidades a cada minuto. Quando andam no mesmo sentido, a de trás tira a diferença das
    velocidades a cada minuto. O tempo é a distância ÷ (soma ou diferença). Numa pista circular, a distância é uma
    volta.
  - Difícil: somar quando é para tirar, e o contrário; medir o ponto de encontro do lugar errado; calcular a vantagem
    com a velocidade de quem sai depois; dar o tempo quando se pede a distância.
  - Chave: fazer a tabela minuto a minuto; perguntar "a distância entre elas diminui quanto por minuto?"; desenhar a
    reta com as duas casas.
  - Pré-requisito: a aula `escala-e-velocidade` (bloco 14).
- **Revisão:** `r-70-mais-80` → 150; `r-6-vezes-70` → 420; `r-120-menos-70` → 50. Fala final: "Essas contas
  aparecem já, já, num encontro de duas amigas."
- **Âncora:** a casa da Lia e a casa da Bia ficam a 900 metros uma da outra. As duas saem ao mesmo tempo, uma indo na
  direção da outra. A Lia anda 70 metros por minuto, e a Bia, 80. Em quantos minutos elas se encontram?
- **Exposição:**
  - (1) **Tabela:** a cada minuto, a distância cai 70 + 80 = 150: 900, 750, 600, 450, 300, 150, 0. São 6 minutos.
  - (2) **Soma das velocidades:** 70 + 80 = 150 metros por minuto de aproximação; 900 ÷ 150 = 6.
  - (3) **Razão das velocidades:** a Lia anda 7 metros para cada 8 da Bia; 900 ÷ 15 = 60; a Lia anda 7 × 60 = 420
    metros, e 420 ÷ 70 = 6 minutos.
  - **Cuidado:** em sentidos opostos, não se tira uma velocidade da outra. 900 ÷ 10 = 90 está errado.
  - **Incógnita variada (o ponto de encontro):** elas se encontram a 6 × 70 = 420 metros da casa da Lia. Conferindo:
    6 × 80 = 480 e 420 + 480 = 900.
  - **Segundo exemplo (perseguição, mesmo sentido):** a Lia sai de casa a 70 metros por minuto. O irmão sai 5 minutos
    depois, pelo mesmo caminho, a 120. A vantagem da Lia é 5 × 70 = 350 metros; a cada minuto, o irmão tira
    120 − 70 = 50; ele a alcança em 350 ÷ 50 = 7 minutos.
  - **Pista circular:** em sentidos opostos, os dois se encontram quando, juntos, completam uma volta; no mesmo
    sentido, o mais rápido alcança o outro quando está uma volta à frente.
- **Exploração (problema novo: duas estações a 360 quilômetros; dois trens saem ao mesmo tempo, um na direção do
  outro, a 50 e a 70 quilômetros por hora):**

  | Id | Pergunta | Gabarito | Método |
  |---|---|---|---|
  | `ex-por-hora` | "Duas estações ficam a 360 quilômetros. Dois trens saem ao mesmo tempo, um na direção do outro, a 50 e a 70 quilômetros por hora. Quantos quilômetros a distância entre eles diminui a cada hora?" | 120 | 2 |
  | `ex-tempo` | "... Em quantas horas os trens se cruzam?" (com os dados repetidos) | 3 | 2 |
  | `ex-ponto` | "... A quantos quilômetros da estação do trem mais lento eles se cruzam?" | 150 | ponto de encontro |
  | `ex-alcance` | "Um trem de carga sai de uma estação a 50 quilômetros por hora. 2 horas depois, um trem rápido sai da mesma estação, no mesmo sentido, a 75. Em quantas horas, depois de sair, o rápido alcança o de carga?" | 4 | segundo exemplo |

- **Variação:**
  - `v-padrao` [padrao]: duas casas ficam a 1.050 metros. A Lia e a Bia saem ao mesmo tempo, uma na direção da outra,
    a 70 e a 80 metros por minuto. Em quantos minutos se encontram? → 7.
  - `v-pista` [nao_padrao]: numa pista circular de 400 metros, dois corredores saem juntos do mesmo ponto, em sentidos
    opostos, a 90 e a 110 metros por minuto. Em quantos minutos eles se cruzam pela primeira vez? → 2.
  - `v-nunca` [impossibilidade] (múltipla escolha): a Lia está 100 metros à frente do irmão, no mesmo sentido. Ela anda
    70 metros por minuto, e ele, 60. Em quantos minutos ele a alcança? → "Nenhum: ele é mais lento e nunca a alcança".
    Alternativas: a correta, "10", "5", "20" e "50".
  - `v-meio` [caso_limite]: duas casas ficam a 900 metros. Duas amigas saem ao mesmo tempo, uma na direção da outra,
    as duas a 75 metros por minuto. A quantos metros da casa da primeira elas se encontram? → 450.
  - `v-inversao` [inversao]: duas amigas saem ao mesmo tempo, uma na direção da outra, a 60 e a 75 metros por minuto, e
    se encontram depois de 5 minutos. Quantos metros havia entre elas no começo? → 675.
  - `v-regra` (múltipla escolha) [generalizacao]: "Duas pessoas a D metros saem ao mesmo tempo, uma na direção da
    outra, a P e a Q metros por minuto. Em quantos minutos se encontram?" → "D ÷ (P + Q)". Alternativas: a correta,
    "D ÷ (P − Q)", "D × (P + Q)", "(P + Q) ÷ D" e "D ÷ P + D ÷ Q".
- **Síntese:** quadro "sentidos opostos: some as velocidades; mesmo sentido: tire uma da outra" e "tempo = distância ÷
  (soma ou diferença)". `sv-perseguicao` (numérica) "Um ciclista está 300 metros à frente de outro, no mesmo sentido.
  O da frente anda 150 metros por minuto, e o de trás, 250. Em quantos minutos o de trás o alcança?" → 3.
- **Saída:**
  - `s-encontro`: dois amigos a 840 metros saem ao mesmo tempo, um na direção do outro, a 130 e a 150 metros por
    minuto. Em quantos minutos se encontram? → 3.
  - `s-alcance`: um gato está 45 metros à frente de um cachorro, no mesmo sentido. O gato corre 6 metros por segundo, e
    o cachorro, 9. Em quantos segundos o cachorro alcança o gato? → 15.
  - `s-pista`: numa pista circular de 300 metros, dois amigos saem juntos do mesmo ponto, no mesmo sentido, a 70 e a
    130 metros por minuto. Em quantos minutos o mais rápido fica uma volta à frente e passa pelo outro? → 5.
- **Prática:**
  - `p-ciclovia` (base, numérica): numa pista circular de 600 metros, a Lia e a Bia saem juntas do mesmo ponto, em
    sentidos opostos. A Lia anda 80 metros por minuto, e a Bia, 70. Quantos metros a Bia andou quando elas se cruzam
    pela primeira vez? → 280.
  - `p-a-pe` (variação, numérica): o Davi e a mãe saem juntos de casa para o clube. Ela vai de carro, e ele, a pé, a
    75 metros por minuto. Quando a mãe chega ao clube, ainda faltam 900 metros para o Davi. Quantos minutos depois dela
    ele chega? → 12.
  - `p-corrida` (extensão, numérica): numa corrida de 600 metros, cada um corre sempre no mesmo ritmo. Quando a Lia
    chegou, a Bia estava 120 metros atrás dela, e o Caio, 200 metros atrás. Quantos metros faltam para o Caio quando a
    Bia chega? → 100.
- **Erros previstos:**

  | Id | Tipo | O erro | Reação |
  |---|---|---|---|
  | `e-soma-ou-tira` | conceito | tira as velocidades no encontro, ou soma na perseguição | "Em sentidos opostos as velocidades se somam; no mesmo sentido, tire uma da outra." |
  | `e-ponto-trocado` | leitura | mede o ponto de encontro a partir do outro ponto de partida | "Essa é a distância até o outro ponto de partida: confira de onde se mede." |
  | `e-vantagem-errada` | execução | calcula a vantagem com a velocidade de quem sai depois | "A vantagem é o que o da frente andou antes: use a velocidade dele." |
  | `e-da-o-tempo` | leitura | dá o tempo quando se pede a distância | "Esse é o tempo; a pergunta pede a distância: multiplique pela velocidade." |

- **Referências** (lidas pelo planejador; as duas primeiras são as evidências do tópico `encontro-e-perseguicao`):
  - `ref-obm-2006-n1-q9` (OBM, Nível 1, 2006, fase 1, Q9) → `p-ciclovia`. Observação: "Só a estrutura: duas pessoas
    partem juntas, em sentidos opostos, numa pista circular, e se cruzam quando, juntas, completam uma volta". Na
    questão, 45 quilômetros, 20 e 25 por hora, a troca de velocidades e o tempo de espera. Na aula, 600 metros, 80 e 70
    por minuto, e pede-se quanto uma delas andou até o 1º encontro.
  - `ref-obm-2012-n1-q5` (OBM, Nível 1, 2012, fase 1, Q5) → `p-a-pe`. Observação: "Só a estrutura: duas pessoas fazem
    o mesmo trajeto com velocidades diferentes; a distância que falta a quem chega depois e a velocidade dele dão a
    diferença de tempo". Na questão, dá-se a velocidade e a diferença de tempo e pede-se a distância. Na aula, o
    caminho inverso: dá-se a distância e pede-se a diferença de tempo, com mãe e filho, carro e a pé.
  - `ref-obm-2008-n1-q20` (OBM, Nível 1, 2008, fase 1, Q20) → `p-corrida`. Observação: "Só a estrutura: numa corrida
    com ritmos constantes, as distâncias que faltam quando o primeiro chega dão a razão das velocidades dos outros
    dois". Na questão, carros, 100 metros e as posições 80 e 50. Na aula, crianças, 600 metros e 120 e 200 metros atrás.
- **Quadro:**

  | Região | Entradas |
  |---|---|
  | "Problema" | `q-ancora-1` "900 m; 70 e 80 m/min, uma na direção da outra", `q-ancora-2` "6 minutos", `q-inverso` "Lia: 6 × 70 = 420 m", `q-exemplo-2` "vantagem 5 × 70 = 350; 350 ÷ 50 = 7" |
  | "Três jeitos" | `q-tabela` "900, 750, 600, 450, 300, 150, 0", `q-soma` "70 + 80 = 150; 900 ÷ 150 = 6", `q-razao` "7 para 8: 900 ÷ 15 = 60; 7 × 60 = 420; 420 ÷ 70 = 6", `q-cuidado` "900 ÷ 10 = 90: não; opostos somam" |
  | "Variações" | `q-var-pista` "pista 400: 90 + 110 = 200; 400 ÷ 200 = 2", `q-var-nunca` "o mais lento atrás: nunca alcança" |
  | "Síntese" | `q-sint-1`, `q-sint-2` |

**Funções do módulo da aula:**
- `encontro(d, v1, v2) -> Option<(i64, i64)>`: as duas andam passo a passo (um minuto, um segundo ou uma hora), a 1ª
  da posição 0 e a 2ª da posição d, uma na direção da outra. Devolve (passos, metros andados pela 1ª) quando as
  posições coincidem exatamente, e `None` se uma passa da outra no meio de um passo.
- `alcance(vantagem, v_frente, v_tras) -> Option<i64>`: as duas andam no mesmo sentido, a de trás `vantagem` atrás,
  até as posições coincidirem; `None` se a distância não diminui ou se passa no meio de um passo. `p-a-pe` usa
  `alcance(900, 0, 75)`: o clube não anda.
- `alcance_com_atraso(atraso, v_frente, v_tras) -> Option<i64>`: a da frente anda sozinha `atraso` passos; depois as
  duas andam juntas. Devolve os passos contados desde a saída da de trás.
- `na_pista(volta, v1, v2, opostos) -> i64`: as duas saem juntas; passo a passo, soma (opostos) ou tira (mesmo sentido)
  as distâncias andadas até dar uma volta.
- `falta_na_chegada(total, atras_b, atras_c) -> Fr`: a B anda os `atras_b` metros que faltam, um a um; a cada metro, o
  C anda `Fr::novo(total − atras_c, total − atras_b)` metros. Devolve o que falta ao C quando a B chega.
- As regras dos erros: `e-soma-ou-tira` = d ÷ (v2 − v1) no encontro, ou vantagem ÷ (v_frente + v_tras) na
  perseguição e na pista no mesmo sentido; `e-ponto-trocado` = d − ponto; `e-vantagem-errada` = atraso × v_tras ÷
  (v_tras − v_frente); `e-da-o-tempo` = os passos de `encontro`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Erros (origem recalculada) |
|---|---|---|---|---|---|
| r-70-mais-80 / r-6-vezes-70 / r-120-menos-70 | num | — | 150 / 420 / 50 | `Conta`; aparecem nas falas | — |
| ex-por-hora | num | 360; 50 e 70 | 120 | a distância depois de 1 hora andada, tirada de 360; método 50 + 70 | — |
| ex-tempo | num | idem | 3 | `encontro(360, 50, 70)`.0; método 360 ÷ 120 | 18 = 360 ÷ 20 (e-soma-ou-tira) |
| ex-ponto | num | idem | 150 | `encontro(360, 50, 70)`.1 | 210 = 360 − 150 (e-ponto-trocado); 3 (e-da-o-tempo) |
| ex-alcance | num | 50; 2 h depois a 75 | 4 | `alcance_com_atraso(2, 50, 75)`; método 100 ÷ 25 | 0,8 = 100 ÷ 125 (e-soma-ou-tira); 6 = 2 × 75 ÷ 25 (e-vantagem-errada) |
| v-padrao | num | 1.050; 70 e 80 | 7 | `encontro(1050, 70, 80)`.0 | 105 = 1050 ÷ 10 (e-soma-ou-tira) |
| v-pista | num | volta 400; 90 e 110; opostos | 2 | `na_pista(400, 90, 110, true)` | 20 = 400 ÷ 20 (e-soma-ou-tira) |
| v-nunca | ME sem solução | 100 atrás; 70 na frente, 60 atrás | "Nenhum: ele é mais lento e nunca a alcança" | `alcance(100, 70, 60) == None`; `confere_sem_solucao` com `serve(t) = 60 × t == 100 + 70 × t` | "10", "5", "20", "50" (sem erro) |
| v-meio | num | 900; 75 e 75 | 450 | `encontro(900, 75, 75)`.1 | 6 (e-da-o-tempo) |
| v-inversao | num | 60 e 75; 5 min | 675 | os d de 1 a 999 com `encontro(d, 60, 75)` em 5 passos (`so_um`); método 5 × 135 | — |
| v-regra | ME | D, P, Q | "D ÷ (P + Q)" | closures `fn(d, p, q) -> Fr` contra `encontro(d, p, q)` para p e q de 1 a 12 e d múltiplo de p + q até 600; só a correta acerta todas (`confere_formulas`) | "D ÷ (P − Q)" (e-soma-ou-tira); "D × (P + Q)", "(P + Q) ÷ D", "D ÷ P + D ÷ Q" (sem erro) |
| sv-perseguicao | num | 300 à frente; 150 e 250 | 3 | `alcance(300, 150, 250)` | 0,75 = 300 ÷ 400 (e-soma-ou-tira) |
| s-encontro | num | 840; 130 e 150 | 3 | `encontro(840, 130, 150)`.0 | 42 = 840 ÷ 20 (e-soma-ou-tira) |
| s-alcance | num | 45 à frente; 6 e 9 | 15 | `alcance(45, 6, 9)` | 3 = 45 ÷ 15 (e-soma-ou-tira) |
| s-pista | num | volta 300; 70 e 130; mesmo sentido | 5 | `na_pista(300, 70, 130, false)` | 1,5 = 300 ÷ 200 (e-soma-ou-tira) |
| p-ciclovia | num | volta 600; 80 e 70; opostos | 280 | `na_pista(600, 80, 70, true)` = 4; 4 × 70 | — |
| p-a-pe | num | 900 faltando; 75 | 12 | `alcance(900, 0, 75)` | — |
| p-corrida | num | 600; 120 e 200 atrás | 100 | `falta_na_chegada(600, 120, 200)`; método 120 × 400 ÷ 480 = 100 andados, 200 − 100 | — |

São 4 erros previstos e **13** valores conferidos (`e-soma-ou-tira` 9, `e-ponto-trocado` 1, `e-vantagem-errada` 1,
`e-da-o-tempo` 2): `confere_erros_da_aula(aula, &casos(), erros_do_proprio, 4, 13)`. Contas da exposição conferidas,
montadas com `format!` a partir de `encontro`, `alcance_com_atraso` e dos dados: "70 + 80 = 150", "900 ÷ 150 = 6"
(= `encontro(900, 70, 80)`.0), "900 ÷ 15 = 60", "7 × 60 = 420", "420 ÷ 70 = 6", "6 × 70 = 420"
(= `encontro(900, 70, 80)`.1), "6 × 80 = 480", "420 + 480 = 900", "900 ÷ 10 = 90", "5 × 70 = 350", "120 − 70 = 50" e
"350 ÷ 50 = 7" (= `alcance_com_atraso(5, 70, 120)`). A tabela "900, 750, 600, 450, 300, 150, 0" sai das distâncias
passo a passo de `encontro`, juntadas com `virgulas`.

`questoes_reais` confere, sem citar nada disso na aula:
- OBM 2006 Q9: `na_pista(45, 20, 25, true)` = 1 hora; depois da troca, cada um tem de andar o que o outro andou, na
  velocidade do outro: 25 ÷ 25 = 20 ÷ 20 = 1 hora, e a espera é 0;
- OBM 2012 Q5: a 18 quilômetros por hora, 300 metros por minuto, 20 minutos somam 6000 metros, 6 quilômetros;
- OBM 2008 Q20: `falta_na_chegada(100, 20, 50)` = 37,5.

## Referências lidas (para o crítico abrir)
| Referência | Onde |
|---|---|
| OBM 2006 F1 Q9 e Q17 | `https://www.obm.org.br/content/uploads/2017/01/1Fase_Nivel1_2006.pdf` (página "Provas e gabaritos" da OBM); gabarito em `.../gabarito_Nivel1_2006.pdf`. São as evidências dos dois tópicos no mapa |
| OBM 2008 F1 Q20 | `https://www.obm.org.br/content/uploads/2017/01/1Fase_Nivel1_2008.pdf` |
| OBM 2012 F1 Q5 | `https://www.obm.org.br/content/uploads/2017/01/1fase_nivel1_2012.pdf` (nome em minúsculas) |
| OBMEP 2005 F1 Q18 e Q20 | `https://www.obmep.org.br/provas-2005.htm`, 1º link da 1ª fase (Nível 1). Drive `1KH0HaBdExd2b5KZ9DXjKmpr7prPRL1wf` (`curl -sSL -o x.pdf "https://drive.google.com/uc?export=download&id=<id>"`) |

## Paralelismo
Este bloco roda **em paralelo com o bloco 14** (`aulas-proporcao`), cada um no seu worktree (2 agentes pesados no
máximo). Os dois worktrees só abrem **depois** do merge dos blocos 12 e 13 (passo 0), para nascerem de um `main` com 44
aulas.

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-proporcao` / `feat/aulas-proporcao` | ver `docs/planos/aulas-proporcao.md` (4 aulas, objetos `razao-e-proporcao`, `tabelas-graficos-e-media` e `soma-e-razao` do mapa e `tests/aulas_proporcao/`) |
| `../Olimpic-wt/aulas-problemas-tipo-2` / `feat/aulas-problemas-tipo-2` | `aulas/idades.json`, `aulas/encontro-e-perseguicao.json`, `curriculo/mapa-curricular.json` (só os objetos `idades` e `encontro-e-perseguicao`), `crates/olimpic-core/tests/aulas_problemas_tipo_2/main.rs`, `.../idades.rs`, `.../encontro_e_perseguicao.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Depois dos merges dos blocos 12 e 13,
`"aulas_previstas": 1,` de `idades` está na linha 475 e a de `encontro-e-perseguicao` na 496; este bloco só **insere**
três linhas depois de cada uma, sem mudar nenhuma linha existente. O bloco 14 muda a linha 465 (`soma-e-razao`) e
acrescenta a lista abaixo dela; entre as duas edições ficam 9 linhas intactas: `},`, `{`, `id`, `nome`, `area`,
`descricao` e os 3 de `pre_requisitos` de `idades`.

O planejador simulou as edições num clone, com o branch real `feat/aulas-geometria-3`, o branch real
`feat/aulas-fracoes` mais a lista de `porcentagem` do plano dele, e as edições planejadas dos blocos 14 e 15. O
`git merge-tree --write-tree` saiu 0 em todos estes casos:
- 14 × 15, abertos do `main` de hoje;
- (`main` + 12 + 13) × 14;
- (`main` + 12 + 13 + 14) × 15;
- os mesmos casos com 14 e 15 abertos de `main` + 12 + 13.

Depois dos quatro merges, o JSON é válido e tem os 36 tópicos com lista `aulas`, 50 aulas, e toda lista tem o tamanho de
`aulas_previstas`. O diff do bloco 15 no mapa tem 6 linhas `+` e nenhuma `-`. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 e 2 são **sequenciais** no mesmo worktree, porque os dois mexem no `main.rs` e no JSON do
mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-geometria-2 → feat/aulas-infra-fracoes (já mergeados) → feat/aulas-geometria-3 →
feat/aulas-fracoes → feat/aulas-proporcao → **feat/aulas-problemas-tipo-2**

Se o bloco 14 ficar bloqueado, este pode entrar antes dele: a simulação 14 × 15 a partir de `main` + 12 + 13 não teve
conflito, e as duas listas de arquivos só se tocam no mapa, em linhas separadas.

## Aceite verificável
Os comandos rodam no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] Passo 0: os quatro comandos dão 2, 44, 31 e nada.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 46 linhas `ok:` (as 44 do `main` e as 2 do bloco).
      As 2 novas mostram "(6 etapas, … passos, 20 perguntas)". Saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_problemas_tipo_2` → 12 testes passam (6 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 46 aulas. Inclui
      `referencias_de_toda_aula_reais_e_da_amostra` (aqui pelas evidências: OBM 2006 Q17 em `idades`; OBM 2006 Q9 e
      OBM 2012 Q5 em `encontro-e-perseguicao`) e a voz sem símbolo cru, que acusaria "m/min" ou "km/h" fora do quadro.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa: legenda, quadro final e glifos percorrem as 46 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 15. Problemas-tipo II (\`aulas-problemas-tipo-2\`) | 2 | 2 | \`idades\`, \`encontro-e-perseguicao\` |`
      e `| **Total** | 50 | 46 | |`.
- [ ] `git diff --stat main...feat/aulas-problemas-tipo-2` → só os 6 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-problemas-tipo-2 -- curriculo/mapa-curricular.json` → 6 linhas `+` e nenhuma `-`, 3
      no objeto `idades` e 3 em `encontro-e-perseguicao`.
- [ ] Nenhuma referência repetida no curso:
      `cat aulas/*.json | grep -o '"id": "ref-[^"]*"' | sort | uniq -d` → nada.
- [ ] `grep -rnE "struct Fr\b|fn (km_andados|reparte_igual|pares_na_razao|por_extenso|corrida)\b" crates/olimpic-core/tests/aulas_problemas_tipo_2/`
      → nada (o bloco não copia).
- [ ] Depois do merge do bloco 14, no repositório principal:
      `git merge-tree --write-tree main feat/aulas-problemas-tipo-2` → saída 0. Depois dos dois merges, no `main`:
      `validar-aula -- aulas` → 50 linhas `ok:`; `--progresso` → `| **Total** | 50 | 50 | |`;
      `grep -c '"aulas": \[' curriculo/mapa-curricular.json` → 36.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 2 tabelas de contas. Abre as 6 questões citadas e confirma a
      estrutura das `observacao`. Compara, quanto a contexto, disposição e números trocados e enunciado não copiado:
      `p-nascimento` com a OBM 2006 Q17, `p-cadastro` com a OBMEP 2005 Q20, `p-soma-idades` com a OBMEP 2005 Q18,
      `p-ciclovia` com a OBM 2006 Q9, `p-a-pe` com a OBM 2012 Q5 e `p-corrida` com a OBM 2008 Q20.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Unidade abreviada falada ("m/min" lido "eme barra mín") | média | Decisão 4: abreviação só no quadro; o teste genérico acusa o "/" cru na voz |
| Letra `N` da balança falada ou vogal como incógnita | média | A fala diz "os anos que faltam"; `N` só no quadro (forma compacta) e nas `v-regra` com consoantes separadas; o teste genérico acusa letra colada a dígito na voz |
| Encontro em tempo não inteiro (a força bruta "passa" uma pessoa pela outra) | baixa | Todos os dados da tabela dão passos inteiros; `encontro` e `alcance` devolvem `None` quando uma passa da outra no meio do passo, e o teste falha |
| Termo usado sem definição ("sentidos opostos", "vantagem", "pista circular", "quádruplo") | média | Regra das falas desta seção (lição do bloco 10); a pista circular é explicada na exposição; o executor lista, no commit, a fala que define cada termo |
| Reação de erro que não serve a uma pergunta ligada | média | Reações genéricas. Antes do commit, o executor lê cada reação contra cada pergunta ligada (lição do bloco 5). Ex.: `e-soma-ou-tira` serve tanto a `ex-tempo` (somar) quanto a `s-pista` (tirar); `e-partes-erradas` em `v-ao-nascer` (quádruplo, 3 partes) e em `v-regra` |
| `v-nunca` (idades) confuso: "o dobro já aconteceu" | média | A correta diz por quê ("aconteceu há 1 ano e não volta"); `anos_atras(11, 6, 2) == Some(1)` confere a frase; o quadro de variações mostra a conta |
| `p-cadastro` sem resposta única pela data de aniversário | baixa | O enunciado fixa "a idade como o ano de agora menos o ano de nascimento"; `cadastro` exige `so_um` |
| Enunciado parecido demais com a questão real | média | Contexto, disposição e pergunta trocados em toda prática: neto/avó e idade do neto → pai/filha e idade do pai; ano escrito e idade maior → cadastro e idade menor; moedas por mês → somas de idades; espera depois da troca → metros até o 1º encontro; distância pedida → tempo pedido; carros e 100 metros → crianças e 600 metros. O crítico compara |
| Referência repetida com os blocos 12, 13 e 14 | baixa | As 6 foram conferidas contra o `main`, os branches e os três planos; o aceite procura ids `ref-` repetidos |
| Conflito no JSON do mapa com o bloco 14 | baixa | Só inserção, 9 linhas intactas entre as edições; merges simulados sem conflito; edição à mão; `git merge-tree` no aceite |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para a tabela de anos e a de minutos ("depois de 6 minutos", "daqui a 6 anos"). `fala-fluida` D7 (letra solta) e D8
(`-x²`) são contornadas: as letras só aparecem nas `v-regra`, separadas por espaço, e na linha da balança do quadro, que
não é falada; não há expoente. As ressalvas de `aulas-infra-textos` (D1–D5) não mexem neste bloco. Mesmo assim, o
executor usa `confere_explicacao` em vez de escrever o `contains` à mão, e `juntar`/`virgulas` de `comum::aulas` em vez
de refazê-los.
