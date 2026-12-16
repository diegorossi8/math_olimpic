# Plano: aulas-restos-e-medidas

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 6** "Restos e medidas" (`aulas-restos-e-medidas`): tópicos
`mmc-e-mdc` (1 aula), `divisao-e-restos` (2 aulas) e `medidas-tempo-e-dinheiro` (1 aula). São 4 aulas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-padroes-e-equacoes.md` e `docs/planos/aulas-divisibilidade.md`. **Depende de:**
blocos 1 a 5 mergeados no `main` (auxiliares `crates/olimpic-core/tests/comum/aulas.rs`, inclusive `permutacoes`,
`divisores`, `fatoracao`, `mdc` e `mmc` — ver o passo 0; teste genérico `tests/aulas_do_curso.rs`; testes de tela de todas
as aulas; `doc-mapa-curricular --progresso`). **Roda em paralelo com** `aulas-contagem-1` (bloco 7), com arquivos
disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 4 aulas do bloco, com todos os gabaritos conferidos por força bruta no teste do bloco:
- `mmc-e-mdc`: achar quando dois ciclos voltam a coincidir (menor múltiplo comum) e repartir sem sobra no maior grupo
  (maior divisor comum);
- `ciclos-e-calendario`: trocar a posição num padrão que se repete, ou um dia do calendário, pelo resto da divisão;
- `voltas-e-ultimo-algarismo`: achar o ciclo certo (ida e volta, roda que pula lugares, último algarismo de produtos
  repetidos) e usar o resto;
- `medidas-tempo-e-dinheiro`: somar e subtrair horas e minutos na base 60, converter unidades, troco e preço por unidade.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md` e `FEITO.md`.
- Mexer nos auxiliares comuns. Se o passo 0 achar falta de algum, a extração é a feature sozinha descrita lá, antes deste
  bloco e do bloco 7.
- Siglas "MMC" e "MDC" na voz. A regra `letras_e_siglas_na_voz` só aceita OBMEP, OBM e OPM. As siglas aparecem só no
  `titulo`, no `topico` e no quadro, que não são falados. Em falas, enunciados, alternativas, explicações e reações,
  escreve-se "o menor múltiplo comum" e "o maior divisor comum".
- Potências com expoente escrito. O último algarismo de "2 × 2 × … × 2" é dito como "o produto de 50 fatores iguais a
  2". Nada de `³`, `⁴` ou `^`, nem no quadro (a mesma regra do bloco 5).
- Ordinais com `º` ou `ª`. Use "a bandeirinha número 83", "a parada número 50", "o quarto andar".
- Velocidade, distância e encontros (`encontro-e-perseguicao`, bloco 15), frações de hora ("meia hora" pode ser dito, mas
  nenhuma conta usa 0,5 hora) e porcentagem (bloco 13).
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de um glifo novo, troque o texto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas, gabaritos, distratores, erros, cobertura, quadro, falas, variação e contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `inteiro`, `razao`, `numero_do_texto`, `com_milhar`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula |
| Divisores e fatoração | `comum::aulas::divisores`, `comum::aulas::fatoracao` (bloco 5, por decisão do orquestrador) | Aula 1: o maior divisor comum por força bruta (maior elemento comum de `divisores(a)` e `divisores(b)`); o menor múltiplo comum pela fatoração (cada primo com a maior quantidade de vezes), conferido contra a busca |
| `mdc` e `mmc` | `comum::aulas::mdc`, `comum::aulas::mmc` (passo 0) | Só como **segundo caminho**: o primeiro é sempre a busca (primeira coincidência por varredura, divisor comum pela lista). Aula 3: `v-regra` (`R ÷ mdc(R, P)`) |
| Permutações | `comum::aulas::permutacoes` (bloco 1) | Aula 3, `p-fitas`: as 6 distribuições dos tamanhos 2, 3 e 4 entre três pessoas |
| Calendário real | `olimpic_core::data::Data` (`civil`, `dias`) | Aula 2: confere as regras do calendário em datas reais (dia da semana = `(d.dias() + 3).rem_euclid(7)`, 0 = segunda, porque 01/01/1970 foi quinta) e o `v-maio` em 2026 |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` | Mesmo molde: `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um módulo por aula |
| Alternativas que são regras (closures) | `aulas-problemas-tipo-1` (`v-regra`) e `aulas-padroes-e-equacoes` (`v-regra`) | Os `v-regra` das 4 aulas: cada alternativa vira uma closure, testada contra a força bruta numa faixa |
| Ciclos e restos já ensinados | `padroes-e-sequencias` (bloco 4) e `criterios-de-divisibilidade` (bloco 5, resto por 9) | Pré-requisito citado no `plano` e numa fala da revisão |
| Moeda, milhar e horas na voz | `voz::texto_falado` | Preços como `R$ 8,75`; `1.043 minutos` lido por extenso; horas sempre por extenso nas falas ("14 horas e 45 minutos") |
| Referências e amostra | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive, OPM (só o Nível α) em `onde` do JSON; Canguru em `/mnt/c/Olimpic/provas/` | 12 referências, todas lidas pelo planejador e todas na amostra de um tópico deste bloco |

## Decisões
1. **Ids.** `mmc-e-mdc` e `medidas-tempo-e-dinheiro` repetem o id do tópico (1 aula cada), como `galinhas-e-coelhos`.
   As duas aulas de `divisao-e-restos` são `ciclos-e-calendario` e `voltas-e-ultimo-algarismo`.
2. **Busca primeiro, fórmula depois.** Todo "menor múltiplo comum" do teste sai de `primeira_coincidencia(&[a, b, …])`
   (varre t = 1, 2, … até todos dividirem t) e todo "maior divisor comum" sai da interseção de `divisores`. `mmc`/`mdc`
   de `comum` e a fatoração são o segundo caminho, comparados com a busca.
3. **Ciclos como listas.** Nas aulas 2 e 3, um ciclo é um `&[&str]` (cores, dias, portos), e a posição n é
   `ciclo[(n − 1) % ciclo.len()]` **conferida contra uma simulação** que anda item a item a partir do começo. Ida e volta
   é gerada da lista de lugares (`ida_e_volta(lugares)` = ida + volta sem repetir as pontas) e simulada passo a passo.
   Os dias da semana do teste são a lista `SEMANA` (segunda a domingo), e a aula 2 confere a regra "o dia N está N − 1
   dias depois do dia 1" contra `Data` em todos os meses de 2020 a 2030.
4. **Tempo em minutos.** Na aula 4, todo horário vira `minutos(h, m) = 60 × h + m`; a resposta em "H horas e M minutos"
   é gerada de `divmod 60` e comparada com o texto da alternativa (que o teste monta com `format!`). O erro "base 100"
   é recalculado lendo "14,45" como número decimal (`razao`), exatamente o que o aluno faz.
5. **Nenhuma resposta numérica acima de 1000.** O maior gabarito numérico é 360 (`p-relogio` dá 288). Os 1.043 minutos da
   âncora só aparecem na exposição.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-restos-e-medidas` e antes do worktree do bloco 7).**
   No `main`, depois dos merges dos blocos 1 a 5:
   ```
   grep -nE "pub fn (permutacoes|divisores|fatoracao|mdc|mmc)\b" crates/olimpic-core/tests/comum/aulas.rs
   ```
   deve achar as 5 funções. Se faltar alguma (por exemplo, o bloco 5 deixou `divisores`/`fatoracao` no `main.rs` dele, ou
   o `mdc` de `p-liga` ficou local), o orquestrador roda **antes** a feature sozinha `aulas-infra-mdc` (não conta como
   bloco; nenhum worktree de bloco aberto):
   - mover para `crates/olimpic-core/tests/comum/aulas.rs`, todas `pub`: `divisores(n: i64) -> Vec<i64>` (busca de 1 a
     n), `fatoracao(n: i64) -> Vec<i64>` (primos em ordem, com repetição), `mdc(a: i64, b: i64) -> i64` (Euclides) e
     `mmc(a: i64, b: i64) -> i64` (`a / mdc(a, b) * b`);
   - apagar as cópias locais (`tests/aulas_divisibilidade/main.rs` e o `mdc` de `.../divisores_e_multiplos.rs`) e usar
     as de `comum`;
   - teste novo em `crates/olimpic-core/tests/aulas_do_curso.rs`, ao lado de `permutacoes_enumera_todas_sem_repetir`:
     `divisores_mdc_e_mmc_conferem_com_a_busca` (para a e b de 1 a 60: `mdc` = maior d que divide os dois, `mmc` = menor
     t ≥ 1 múltiplo dos dois, `fatoracao(n)` tem produto n e só primos);
   - aceite: `grep -rnE "fn (divisores|fatoracao|mdc|mmc)\b" crates/olimpic-core/tests/` lista só `comum/aulas.rs`.
   — arquivos: nenhum neste bloco — teste: o `grep`. Sem isso, o crítico cobra duplicação (`engines`).

1. **Aula `mmc-e-mdc`** (seção "Aula 1"). Escrever `aulas/mmc-e-mdc.json`. Em `curriculo/mapa-curricular.json`, no
   objeto do tópico `mmc-e-mdc`, trocar `"aulas_previstas": 1` por `"aulas_previstas": 1,` seguido de `"aulas": [`,
   `"mmc-e-mdc"` e `]`, em linhas separadas, à mão e com a indentação do objeto `galinhas-e-coelhos`. Criar
   `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs` (`#[path = "../comum/mod.rs"] mod comum;`,
   `pub fn primeira_coincidencia(periodos: &[i64]) -> i64` e `mod mmc_e_mdc;`) e
   `crates/olimpic-core/tests/aulas_restos_e_medidas/mmc_e_mdc.rs`, com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/mmc-e-mdc.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs`, `crates/olimpic-core/tests/aulas_restos_e_medidas/mmc_e_mdc.rs`
   — teste: `cargo test -p olimpic-core --test aulas_restos_e_medidas mmc_e_mdc`. Se o gabarito de `v-onibus` virar 216
   (12 × 18), `primeira_coincidencia(&[12, 18])` dá 36 e o teste falha. `cargo test -p olimpic-core --test curriculo`
   falha se o id não entrar no mapa.

2. **Aula `ciclos-e-calendario`** (seção "Aula 2"). Escrever `aulas/ciclos-e-calendario.json`. No objeto
   `divisao-e-restos`, a mesma troca com `"aulas_previstas": 2,` e `"aulas": [ "ciclos-e-calendario" ]` (um id por
   linha). Acrescentar ao `main.rs` `pub const SEMANA: [&str; 7]` (segunda a domingo),
   `pub fn posicao_no_ciclo<T: Copy>(ciclo: &[T], n: usize) -> T` (por simulação: anda n − 1 vezes a partir do primeiro;
   a aula 3 também a usa) e `mod ciclos_e_calendario;`, e criar `.../ciclos_e_calendario.rs` com os mesmos 5 testes e
   `regra_do_calendario_bate_com_datas_reais`.
   — arquivos: `aulas/ciclos-e-calendario.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../ciclos_e_calendario.rs`
   — teste: `cargo test -p olimpic-core --test aulas_restos_e_medidas ciclos_e_calendario`. Se a correta de `ex-dia-26`
   for "Sábado" (resto de 26 por 7, a partir do dia 1), a simulação dia a dia dá sexta e o teste falha.

3. **Aula `voltas-e-ultimo-algarismo`** (seção "Aula 3"). Escrever `aulas/voltas-e-ultimo-algarismo.json`. No objeto
   `divisao-e-restos`, a lista vira `"ciclos-e-calendario"`, `"voltas-e-ultimo-algarismo"` (nessa ordem, um por linha).
   Acrescentar `mod voltas_e_ultimo_algarismo;` ao `main.rs` e criar `.../voltas_e_ultimo_algarismo.rs` com os 5 testes
   (usa `posicao_no_ciclo` do `main.rs`).
   — arquivos: `aulas/voltas-e-ultimo-algarismo.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../voltas_e_ultimo_algarismo.rs`
   — teste: `cargo test -p olimpic-core --test aulas_restos_e_medidas voltas_e_ultimo_algarismo`. Se o gabarito de
   `p-portos` for 6 (ciclo de 7 portos, sem ida e volta), a simulação da ida e volta dá o porto 3 e o teste falha.

4. **Aula `medidas-tempo-e-dinheiro`** (seção "Aula 4"). Escrever `aulas/medidas-tempo-e-dinheiro.json`. No objeto
   `medidas-tempo-e-dinheiro` (área `numeros`, perto do topo do arquivo), a troca com
   `"aulas": [ "medidas-tempo-e-dinheiro" ]`. Acrescentar `mod medidas_tempo_e_dinheiro;` e criar
   `.../medidas_tempo_e_dinheiro.rs` com os 5 testes.
   — arquivos: `aulas/medidas-tempo-e-dinheiro.json`, `curriculo/mapa-curricular.json`, `.../main.rs`,
   `.../medidas_tempo_e_dinheiro.rs`
   — teste: `cargo test -p olimpic-core --test aulas_restos_e_medidas medidas_tempo_e_dinheiro`. Se a correta da âncora
   em `ex-volta` for "16 horas e 70 minutos" (base 100), `minutos(20, 10) − minutos(3, 40)` dá 16 h 30 min e o teste
   falha.

5. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 10 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-restos-e-medidas`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre
   as 21 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Horas por extenso nas falas e enunciados
("14 horas e 45 minutos"); no quadro vale "14h45". Dias da semana por extenso ("sexta-feira"). Nomes de pessoas, e não
letras. **Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `mmc-e-mdc`: "MMC e MDC: quando os ciclos se encontram e como repartir sem sobra"
- **topico:** "MMC e MDC".
- **plano:** central: dois ciclos que começam juntos voltam a coincidir no menor múltiplo comum dos períodos; repartir
  duas quantidades em grupos iguais, sem sobra e com o maior número de grupos, pede o maior divisor comum. Difícil:
  multiplicar os períodos (6 × 8 = 48) em vez de achar o menor comum; trocar um pelo outro; contar o encontro do começo
  como mais um. Chave: listar os múltiplos do maior período até achar um do menor; pela fatoração, cada primo com a
  maior quantidade de vezes; e perguntar "a resposta fica maior que os números (encontro) ou menor (repartir)?".
  Pré-requisito: múltiplos, divisores e fatoração (bloco 5).
- **Revisão:** `r-24-por-6` 24 ÷ 6 = 4; `r-24-por-8` 24 ÷ 8 = 3; `r-120-por-24` 120 ÷ 24 = 5. Fala final: "essas contas
  vão contar piscadas e encontros".
- **Âncora:** dois faróis acabaram de piscar juntos. Um pisca a cada 6 segundos; o outro, a cada 8 segundos. Daqui a
  quantos segundos eles piscam juntos de novo?
- **Exposição (no problema-âncora):** (1) **Listar os múltiplos do maior:** 8, 16, 24; o 24 é o primeiro que também é
  múltiplo de 6 → 24 segundos. (2) **Fatorar:** 6 = 2 × 3 e 8 = 2 × 2 × 2; cada primo com a maior quantidade de vezes:
  2 × 2 × 2 × 3 = 24. (3) **Contar as piscadas:** em 24 segundos o primeiro pisca 24 ÷ 6 = 4 vezes e o segundo
  24 ÷ 8 = 3 vezes, e os dois fecham a volta juntos. **Cuidado:** 6 × 8 = 48 também é um encontro, mas não o primeiro.
  **Incógnita variada (quantos encontros):** em 2 minutos (120 segundos), sem contar o do começo, eles piscam juntos
  120 ÷ 24 = 5 vezes. **Segundo exemplo (repartir sem sobra):** 36 balas e 48 pirulitos em saquinhos iguais, sem sobrar
  nada: o maior número de saquinhos é o maior divisor comum. Divisores de 36: 1, 2, 3, 4, 6, 9, 12, 18, 36; de 48: 1, 2,
  3, 4, 6, 8, 12, 16, 24, 48; o maior comum é 12, com 36 ÷ 12 = 3 balas e 48 ÷ 12 = 4 pirulitos em cada saquinho.
- **Exploração (problema novo: a Lia treina a cada 4 dias e o Caio a cada 10 dias; hoje, o dia 0, treinaram juntos):**
  `ex-multiplos` (numérica) "Listando os múltiplos de 10, qual é o primeiro que também é múltiplo de 4?" → 20 (método 1);
  `ex-fatoracao` (múltipla escolha) "Qual produto dá o menor múltiplo comum de 4 e 10 pela fatoração?" → "2 × 2 × 5"
  (método 2); `ex-vezes-juntos` (numérica) "Do dia 1 ao dia 60, em quantos dias eles treinam juntos?" → 3 (método 3 e
  incógnita variada); `ex-pacotes` (numérica) "A Lia tem 24 figurinhas e 40 adesivos para pôr em pacotes iguais, sem
  sobrar nada. Qual é o maior número de pacotes?" → 8 (segundo exemplo).
- **Variação:**
  - `v-onibus` (numérica): um ônibus sai do ponto a cada 12 minutos e outro a cada 18 minutos. Saíram juntos às 7 horas.
    Daqui a quantos minutos saem juntos de novo? → 36 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-tres-sinos` (numérica): três sinos tocam a cada 4, a cada 6 e a cada 10 minutos, e acabaram de tocar juntos.
    Daqui a quantos minutos tocam os três juntos de novo? → 60 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-atraso` (múltipla escolha): um farol pisca nos segundos 0, 6, 12, …; o outro, nos segundos 1, 9, 17, … (a cada
    8, começando no 1). Em que segundo eles piscam juntos pela primeira vez? → "Nenhum: um pisca só nos segundos pares e
    o outro só nos ímpares" (alternativas 24, 25, 48, 49 e a correta) [impossibilidade; contraste;
    um_problema_muitas_variacoes];
  - `v-5-e-15` (numérica): uma planta é regada a cada 5 dias e adubada a cada 15 dias, e hoje recebeu as duas coisas.
    Daqui a quantos dias recebe as duas de novo? → 15 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-qual-periodo` (numérica): dois faróis piscaram juntos no segundo 0 e, pela primeira vez de novo, no segundo 40.
    Um pisca a cada 8 segundos; o outro, a cada um número de segundos maior que 8 e menor que 15. Qual é esse número? →
    10 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Dois ciclos de P dias e de R dias começam juntos. Eles voltam a coincidir, pela
    primeira vez, depois de" → "O menor múltiplo comum de P e R dias" [generalizacao; generalizacao;
    muitos_problemas_uma_solucao].
- **Síntese:** quadro "encontros de ciclos: MMC (o menor múltiplo comum; nem sempre é o produto)" e "repartir sem sobra
  no maior número de grupos: MDC (o maior divisor comum)". `sv-pratos` (numérica) "Há 30 pães de queijo e 45 coxinhas
  para montar pratos iguais, sem sobrar. Qual é o maior número de pratos?" → 15.
- **Saída:** `s-luzes` (numérica) "Duas luzes piscam a cada 10 e a cada 15 segundos e acabaram de piscar juntas. Daqui a
  quantos segundos piscam juntas de novo?" → 30; `s-buques` (numérica) "Com 42 rosas e 56 margaridas, quantos buquês
  iguais, no máximo, dá para montar sem sobrar flor?" → 14; `s-treinos` (numérica) "O Davi nada a cada 6 dias e a Nina a
  cada 9 dias; hoje, o dia 0, nadaram juntos. Do dia 1 ao dia 100, em quantos dias nadam juntos?" → 5.
- **Prática:**
  - `p-pistas` (base, numérica): duas pistas de caminhada se tocam num ponto. Uma volta numa pista mede 24 metros; na
    outra, 40 metros. O Rui (pista de 24) e a Sol (pista de 40) saem juntos desse ponto, na mesma velocidade. Quantas
    voltas o Rui completa até os dois se encontrarem de novo nesse ponto pela primeira vez? → 5;
  - `p-bones` (variação, numérica): numa fila de 72 crianças, os bonés seguem azul, branco, cinza, azul, branco, cinza…;
    as camisetas seguem verde, amarela, vermelha, roxa, verde… Quantas crianças têm boné branco e camiseta roxa? → 6;
  - `p-vagoes` (extensão, numérica): um trem tem vagões numerados de 1 a 500. O vagão 1 é azul, os três seguintes são
    cinza, o 5 é azul, mais três cinza, e assim por diante. Os vagões de número múltiplo de 3 levam uma lanterna.
    Quantos vagões azuis levam lanterna? → 41.
- **Erros previstos:** `e-multiplica-os-periodos` (estratégia: multiplica os períodos em vez de achar o menor comum:
  6 × 8 = 48); `e-troca-mmc-mdc` (conceito: usa o maior divisor comum quando a pergunta é de encontro, ou o contrário: 2
  em vez de 20; 120 em vez de 8); `e-conta-o-comeco` (leitura: conta o encontro do dia 0 junto: 4 em vez de 3);
  `e-um-ciclo-so` (estratégia: olha só um dos ciclos, ou esquece um dos três: 72 ÷ 3 = 24; 12 para os três sinos);
  `e-ignora-o-atraso` (leitura: não vê que um ciclo começa depois e responde o encontro de ciclos alinhados: 24).
- **Referências** (lidas pelo planejador):
  - `ref-canguru-2022-e-q21` (Canguru de Matemática Brasil, Nível E, 2022, Q21; "Só a estrutura: duas pessoas saem juntas
    de um ponto comum a dois percursos fechados de comprimentos diferentes, na mesma velocidade; voltam a se encontrar
    ali no menor múltiplo comum dos comprimentos; pergunta-se quantas voltas uma delas deu") → `p-pistas`. Na amostra de
    `mmc-e-mdc` (lida como imagem: parques com perímetros 20 e 30 metros, resposta 3 voltas); na aula, 24 e 40 metros
    (5 voltas).
  - `ref-canguru-2024-e-q19` (Canguru de Matemática Brasil, Nível E, 2024, Q19; "Só a estrutura: numa fila, dois padrões
    de cores se repetem com tamanhos diferentes; contar quantas pessoas têm uma combinação dada, que se repete a cada
    menor múltiplo comum dos tamanhos") → `p-bones`. Na amostra de `mmc-e-mdc` (na questão, padrões de 2 e 3 cores em 60
    pessoas); na aula, 3 e 4 cores em 72.
  - `ref-obmep-2023-n1-f2-q1` (OBMEP, Nível 1, 2023, fase 2, Q1; "Só a estrutura: vagões numerados com um padrão de cores
    que se repete e uma marca nos vagões de número par; contar os vagões de uma cor com a marca até um número dado") →
    `p-vagoes`. Da amostra de `divisao-e-restos` (na questão, branco e dois verdes, bandeirinha nos pares, até 2023); na
    aula, azul e três cinza, lanterna nos múltiplos de 3, até 500.
- **Quadro:** "Problema" (`q-ancora-1` "faróis: a cada 6 s e a cada 8 s → juntos de novo?", `q-ancora-2` "MMC(6, 8) =
  24 segundos", `q-encontros` "em 120 s: 120 ÷ 24 = 5 encontros", `q-exemplo-2` "36 balas e 48 pirulitos: MDC = 12 →
  3 balas e 4 pirulitos"); "Três jeitos" (`q-listar` "8, 16, 24: o 24 é múltiplo de 6", `q-fatorar` "6 = 2 × 3; 8 = 2 ×
  2 × 2 → 2 × 2 × 2 × 3 = 24", `q-piscadas` "24 ÷ 6 = 4 e 24 ÷ 8 = 3; 6 × 8 = 48 não é o primeiro"); "Variações"
  (`q-var-atraso` "0, 6, 12… pares; 1, 9, 17… ímpares → nunca", `q-var-5-15` "15 é múltiplo de 5 → 15"); "Síntese"
  (`q-sint-1`, `q-sint-2`).

No módulo da aula: `maior_divisor_comum(a, b)` (maior elemento comum de `divisores`), `pela_fatoracao(a, b)` (cada primo
de `fatoracao` com a maior quantidade de vezes) e `juntos_ate(periodos, ultimo_dia)` (conta os t de 1 a `ultimo_dia`
múltiplos de todos). O texto de cada alternativa de `ex-fatoracao` vira lista de fatores ("2 × 2 × 5" → [2, 2, 5]).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-24-por-6 / r-24-por-8 / r-120-por-24 | num | 6, 8, 120 | 4 / 3 / 5 | conta; o teste confere que 4, 3 e 5 aparecem nas falas da exposição | — |
| ex-multiplos | num | 4 e 10 | 20 | primeiro múltiplo de 10 (10, 20, …) divisível por 4; e `primeira_coincidencia(&[4, 10])` | 40 = 4 × 10 (e-multiplica-os-periodos); 2 = `maior_divisor_comum(4, 10)` (e-troca-mmc-mdc) |
| ex-fatoracao | ME | 4 = 2 × 2; 10 = 2 × 5 | "2 × 2 × 5" | o produto de cada alternativa; só a correta dá `primeira_coincidencia(&[4, 10])` e é igual a `pela_fatoracao(4, 10)` | "2 × 2 × 2 × 5" = 40 (e-multiplica-os-periodos); "2" (e-troca-mmc-mdc); "2 × 5", "2 × 2 × 5 × 5" (sem erro) |
| ex-vezes-juntos | num | 4 e 10, dias 1 a 60 | 3 | `juntos_ate(&[4, 10], 60)` (20, 40, 60) | 4 = com o dia 0 (e-conta-o-comeco); 1 = 60 ÷ 40 (e-multiplica-os-periodos) |
| ex-pacotes | num | 24 e 40 | 8 | `maior_divisor_comum(24, 40)`; e `mdc` | 120 = `primeira_coincidencia(&[24, 40])` (e-troca-mmc-mdc) |
| v-onibus | num | 12 e 18 | 36 | `primeira_coincidencia(&[12, 18])`; e `mmc` | 216 = 12 × 18 (e-multiplica-os-periodos); 6 (e-troca-mmc-mdc) |
| v-tres-sinos | num | 4, 6, 10 | 60 | `primeira_coincidencia(&[4, 6, 10])` | 240 = 4 × 6 × 10 (e-multiplica-os-periodos); 12 = `primeira_coincidencia(&[4, 6])` (e-um-ciclo-so) |
| v-atraso | ME | 6k e 1 + 8k | "Nenhum: um pisca só nos segundos pares e o outro só nos ímpares" | os conjuntos {6k} e {1 + 8k} até 10.000 não se cruzam (`confere_gabarito(p, None)`); cada alternativa numérica fica fora de um deles | "24" = `primeira_coincidencia(&[6, 8])` (e-ignora-o-atraso); "48" (e-multiplica-os-periodos); "25", "49" (sem erro) |
| v-5-e-15 | num | 5 e 15 | 15 | `primeira_coincidencia(&[5, 15])` | 75 (e-multiplica-os-periodos); 5 (e-troca-mmc-mdc) |
| v-qual-periodo | num | 8, encontro em 40, período de 9 a 14 | 10 | os K de 9 a 14 com `primeira_coincidencia(&[8, K]) == 40`: só [10] (o teste também confere que de 9 a 40 seriam [10, 20, 40]) | 5 = 40 ÷ 8 (sem erro) |
| v-regra | ME | P e R | "O menor múltiplo comum de P e R dias" | closures para P e R de 1 a 30 contra `primeira_coincidencia(&[P, R])`; só a correta acerta todas, cada errada falha em algum par | "P × R dias" (e-multiplica-os-periodos); "O maior divisor comum de P e R dias" (e-troca-mmc-mdc); "P + R dias", "O maior entre P e R dias" (sem erro) |
| sv-pratos | num | 30 e 45 | 15 | `maior_divisor_comum(30, 45)` | 90 (e-troca-mmc-mdc) |
| s-luzes | num | 10 e 15 | 30 | `primeira_coincidencia(&[10, 15])` | 150 (e-multiplica-os-periodos); 5 (e-troca-mmc-mdc) |
| s-buques | num | 42 e 56 | 14 | `maior_divisor_comum(42, 56)` | 168 (e-troca-mmc-mdc) |
| s-treinos | num | 6 e 9, dias 1 a 100 | 5 | `juntos_ate(&[6, 9], 100)` (18, 36, 54, 72, 90) | 6 (e-conta-o-comeco); 1 = 100 ÷ 54 (e-multiplica-os-periodos) |
| p-pistas | num | 24 e 40 metros | 5 | simula os dois andando metro a metro até estarem os dois no ponto (120 metros); voltas do Rui = 120 ÷ 24; o teste também confere a questão real (20 e 30 → 3) sem citá-la na aula | 40 = (24 × 40) ÷ 24 (e-multiplica-os-periodos); 3 = voltas da Sol (sem erro) |
| p-bones | num | 72 crianças; bonés de 3 cores, camisetas de 4 | 6 | conta as posições 1 a 72 com boné branco (posição no ciclo de 3) e camiseta roxa (ciclo de 4); o teste também confere a questão real (2 e 3 cores, 60, → 10) | 24 = só o boné (e-um-ciclo-so); 18 = só a camiseta (e-um-ciclo-so) |
| p-vagoes | num | vagões 1 a 500 | 41 | conta n de 1 a 500 com n no ciclo de 4 na posição 1 e n % 3 == 0; o teste também confere a questão real (até 2023 → 337) | 125 = azuis (e-um-ciclo-so); 166 = com lanterna (e-um-ciclo-so); 42 = 500 ÷ 12 arredondado para cima (sem erro) |

Contas da exposição conferidas (montadas com `format!` dos dados e procuradas nas falas e no quadro): "8, 16, 24",
"2 × 2 × 2 × 3 = 24" (= `pela_fatoracao(6, 8)`), "24 ÷ 6 = 4", "24 ÷ 8 = 3", "6 × 8 = 48", "120 ÷ 24 = 5", as listas
de `divisores(36)` e `divisores(48)`, "36 ÷ 12 = 3" e "48 ÷ 12 = 4".

### Aula 2 — `ciclos-e-calendario`: "Ciclos e calendário: o resto diz onde você está"
- **topico:** "Divisão e restos: ciclos e calendário".
- **plano:** central: num padrão que se repete a cada P itens, a posição N cai no mesmo lugar que o resto de N por P
  (resto 0 é o último do bloco); no calendário, a semana é um ciclo de 7, e o dia N do mês está N − 1 dias depois do
  dia 1. Difícil: o resto 0 é o fim do bloco, e não o começo; contar a partir do dia 1 (o dia 26 está 25 dias depois);
  meses com 30 ou 31 dias, que não são semanas inteiras. Chave: numerar o bloco de 1 a P, trocar N pelo resto e conferir
  num caso pequeno (o dia 8 é o mesmo dia da semana que o dia 1). Pré-requisito: divisão com resto; padrões (bloco 4).
- **Revisão:** `r-16-vezes-5` 16 × 5 = 80; `r-83-menos-80` 83 − 80 = 3; `r-resto-100-por-7` "Qual é o resto de 100 na
  divisão por 7?" → 2.
- **Âncora:** numa festa, as bandeirinhas seguem a ordem vermelha, azul, verde, amarela, branca, e essa ordem se
  repete. Qual é a cor da bandeirinha número 83?
- **Exposição (no problema-âncora):** (1) **Blocos e resto:** cada bloco tem 5 bandeirinhas; 83 = 16 × 5 + 3; depois de
  16 blocos inteiros, sobra a 3ª cor: verde. (2) **Último do bloco:** a bandeirinha 80 é múltiplo de 5, então fecha um
  bloco: é branca; a 81 é vermelha, a 82 azul e a 83 verde. (3) **As posições de cada cor:** as verdes são 3, 8, 13, …,
  ou seja, 3 mais um múltiplo de 5; 83 = 3 + 16 × 5, então é verde. **Incógnita variada (a posição):** a 20ª verde está
  na posição 3 + 19 × 5 = 98. **Segundo exemplo (calendário):** hoje é terça-feira; que dia será daqui a 100 dias?
  100 = 14 × 7 + 2: 14 semanas inteiras voltam à terça, e mais 2 dias dão quinta-feira.
- **Exploração (problema novo: num mês de 31 dias, o dia 1 caiu numa segunda-feira):** `ex-dia-26` (múltipla escolha)
  "Que dia da semana é o dia 26?" → "Sexta-feira" (método 1: 26 − 1 = 25 = 3 × 7 + 4); `ex-segundas` (numérica)
  "Quantas segundas-feiras tem esse mês?" → 5 (método 3: 1, 8, 15, 22, 29); `ex-quintas` (numérica) "E quantas
  quintas-feiras?" → 4 (método 3); `ex-proximo-mes` (múltipla escolha) "Que dia da semana é o dia 1 do mês seguinte?" →
  "Quinta-feira" (incógnita variada: andar 31 dias).
- **Variação:**
  - `v-cor-134` (múltipla escolha): na fila de bandeirinhas da âncora, qual é a cor da número 134? → "Amarela" [padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-maio` (múltipla escolha): num ano em que 1º de março cai num domingo, em que dia da semana cai 1º de maio? →
    "Sexta-feira" [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-quinta-sexta` (múltipla escolha): num mês de 30 dias, o dia 1 é sábado. Em que dia do mês cai a quinta
    sexta-feira? → "Nenhum: esse mês só tem 4 sextas-feiras (7, 14, 21 e 28)" (alternativas 28, 29, 31, 35 e a correta)
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-cor-200` (múltipla escolha): e a bandeirinha número 200? → "Branca" [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-dia-1` (múltipla escolha): num mês, o dia 25 é um sábado. Que dia da semana foi o dia 1? → "Quarta-feira"
    [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Num padrão que se repete a cada P itens, o item da posição N é igual ao item da
    posição" → "R, o resto de N por P (e P quando o resto é 0)" [generalizacao; generalizacao;
    muitos_problemas_uma_solucao].
- **Síntese:** quadro "posição N num ciclo de P: o resto de N por P; resto 0 é o último do bloco" e "calendário: o dia N
  está N − 1 dias depois do dia 1; andar D dias é andar o resto de D por 7". `sv-50-dias` (múltipla escolha) "Hoje é
  sábado. Que dia da semana será daqui a 50 dias?" → "Domingo".
- **Saída:** `s-cor-77` (múltipla escolha) "Numa fila de bandeirinhas na ordem roxa, laranja, rosa, cinza, que se
  repete, qual é a cor da número 77?" → "Roxa"; `s-dia-23` (múltipla escolha) "O dia 1 de um mês foi quinta-feira. Que
  dia da semana é o dia 23?" → "Sexta-feira"; `s-sabados` (numérica) "Num mês de 31 dias que começa num sábado, quantos
  sábados há?" → 5.
- **Prática:**
  - `p-planeta` (base, múltipla escolha): no planeta Zil, a semana tem 6 dias: Lum, Mar, Nir, Pol, Ras e Tom, nessa
    ordem. O ano tem 4 meses de 40 dias. O primeiro dia de um ano foi Mar. Qual foi o último dia desse ano? → "Ras"
    (alternativas Lum, Mar, Pol, Ras e Tom);
  - `p-sabados-impares` (variação, múltipla escolha): num mês de 30 dias, três sábados caem em dias ímpares. Que dia da
    semana é o dia 20? → "Quinta-feira";
  - `p-calendario` (extensão, múltipla escolha): numa folha de calendário, cada linha vai de segunda a domingo. A casa
    da terça-feira na segunda linha e a casa do sábado na quarta linha têm dias que somam 32. Em que dia da semana
    começou esse mês? → "Quarta-feira".
- **Erros previstos:** `e-conta-o-primeiro` (execução: usa o resto de N, e não de N − 1, a partir do dia 1: o dia 26
  vira sábado); `e-resto-zero-primeiro` (conceito: acha que resto 0 é o começo do bloco: a número 200 vira vermelha);
  `e-usa-o-quociente` (conceito: usa o quociente da divisão no lugar do resto: 26 ÷ 7 = 3 → quinta-feira);
  `e-so-blocos-completos` (estratégia: conta só semanas inteiras ou acha que todo dia da semana aparece igual: 4
  segundas em 31 dias; 1º de maio também domingo); `e-ignora-o-tamanho-do-mes` (leitura: não olha quantos dias o mês
  tem: a quinta sexta-feira no dia 35; março com 30 dias).
- **Referências** (todas na amostra de `divisao-e-restos`; lidas pelo planejador):
  - `ref-obmep-2019-n1-q10` (OBMEP, Nível 1, 2019, fase 1, Q10; "Só a estrutura: um planeta com semana de poucos dias e
    ano de alguns meses iguais; dado o dia da semana do primeiro dia do ano, achar o do último pelo resto") →
    `p-planeta`. Na questão, semana de 5 dias e 6 meses de 27; na aula, semana de 6 dias e 4 meses de 40.
  - `ref-obmep-2023-n1-q12` (OBMEP, Nível 1, 2023, fase 1, Q12; "Só a estrutura: num mês, três domingos caem em dias de
    mesma paridade; isso fixa as datas desses dias e permite achar o dia da semana de outra data") →
    `p-sabados-impares` (lida como imagem: na questão, domingos em dias pares e o dia 10); na aula, sábados em dias
    ímpares, mês de 30 dias e o dia 20.
  - `ref-canguru-2025-e-q20` (Canguru de Matemática Brasil, Nível E, 2025, Q20; "Só a estrutura: folha de calendário sem
    números com duas casas destacadas cuja soma é dada; descer uma linha soma 7; achar o dia da semana em que o mês
    começa") → `p-calendario` (lida como imagem: na questão, quinta da 2ª linha e quarta da 4ª, soma 29); na aula, terça
    da 2ª e sábado da 4ª, soma 32.
- **Quadro:** "Problema" (`q-ancora-1` "vermelha, azul, verde, amarela, branca, … → número 83?", `q-ancora-2` "83 = 16 ×
  5 + 3 → verde", `q-vigesima` "20ª verde: 3 + 19 × 5 = 98", `q-exemplo-2` "terça + 100 dias: 100 = 14 × 7 + 2 →
  quinta"); "Três jeitos" (`q-resto` "resto 3 → 3ª cor", `q-ultimo` "80 fecha bloco (branca) → 81, 82, 83: verde",
  `q-posicoes` "verdes: 3, 8, 13, … = 3 + múltiplo de 5"); "Variações" (`q-var-maio` "31 + 30 = 61 = 8 × 7 + 5 →
  domingo + 5 = sexta", `q-var-200` "resto 0 → último do bloco: branca"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `dia_do_mes(inicio: usize, n: usize) -> usize` (índice em `SEMANA`, por simulação dia a dia),
`quantos_no_mes(inicio, tamanho, dia_da_semana)` e o teste `regra_do_calendario_bate_com_datas_reais` (para todo mês de
2020 a 2030 e todo dia N, `dia_do_mes` a partir do dia 1 é igual ao dia da semana de `Data::civil(ano, mes, N)`). As
alternativas com dia da semana são comparadas com `SEMANA` pelo texto.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-16-vezes-5 / r-83-menos-80 / r-resto-100-por-7 | num | 83, 5, 100, 7 | 80 / 3 / 2 | conta; aparecem nas falas | — |
| ex-dia-26 | ME | início segunda | "Sexta-feira" | `dia_do_mes(segunda, 26)` | "Sábado" = segunda + (26 % 7) (e-conta-o-primeiro); "Quinta-feira" = segunda + (26 ÷ 7) (e-usa-o-quociente); "Domingo", "Segunda-feira" (sem erro) |
| ex-segundas | num | 31 dias, início segunda | 5 | `quantos_no_mes(segunda, 31, segunda)` | 4 = 31 ÷ 7 (e-so-blocos-completos) |
| ex-quintas | num | idem | 4 | `quantos_no_mes(segunda, 31, quinta)` | 5 = como as segundas (e-so-blocos-completos) |
| ex-proximo-mes | ME | idem | "Quinta-feira" | `dia_do_mes(segunda, 32)` | "Sexta-feira" = segunda + (32 % 7) (e-conta-o-primeiro); "Segunda-feira" (e-so-blocos-completos); "Quarta-feira", "Domingo" (sem erro) |
| v-cor-134 | ME | 5 cores | "Amarela" | `posicao_no_ciclo(&CORES, 134)` | "Vermelha" = cor da posição 134 ÷ 5 = 26 (e-usa-o-quociente); "Azul", "Verde", "Branca" (sem erro) |
| v-maio | ME | 1º de março domingo | "Sexta-feira" | domingo + 61 dias por simulação; e `Data::civil(2026, 3, 1)` é domingo e `Data::civil(2026, 5, 1)` é sexta | "Domingo" (e-so-blocos-completos); "Quinta-feira" = março com 30 dias (e-ignora-o-tamanho-do-mes); "Sábado" (e-conta-o-primeiro); "Segunda-feira" (sem erro) |
| v-quinta-sexta | ME | 30 dias, início sábado | "Nenhum: esse mês só tem 4 sextas-feiras (7, 14, 21 e 28)" | `quantos_no_mes(sábado, 30, sexta) == 4` (`confere_gabarito(p, None)`); a lista 7, 14, 21, 28 vem da simulação | "35" = 7 + 4 × 7 (e-ignora-o-tamanho-do-mes); "28", "29", "31" (sem erro) |
| v-cor-200 | ME | 5 cores | "Branca" | `posicao_no_ciclo(&CORES, 200)` | "Vermelha" (e-resto-zero-primeiro); "Azul", "Verde", "Amarela" (sem erro) |
| v-dia-1 | ME | dia 25 sábado | "Quarta-feira" | os 7 começos possíveis; só um dá `dia_do_mes(início, 25) == sábado` | "Terça-feira" = sábado − (25 % 7) (e-conta-o-primeiro); "Sábado" (e-so-blocos-completos); "Quinta-feira", "Domingo" (sem erro) |
| v-regra | ME | P e N | "R, o resto de N por P (e P quando o resto é 0)" | closures para P de 2 a 9 e N de 1 a 100 contra `posicao_no_ciclo`; cada errada falha em algum caso | "O quociente de N por P" (e-usa-o-quociente); "R, o resto de N por P (e 1 quando o resto é 0)" (e-resto-zero-primeiro); "N − P", "O resto de P por N" (sem erro) |
| sv-50-dias | ME | sábado + 50 | "Domingo" | simulação de 50 dias | "Sábado" (e-so-blocos-completos); "Segunda-feira" = sábado + (51 % 7) (e-conta-o-primeiro); "Sexta-feira", "Terça-feira" (sem erro) |
| s-cor-77 | ME | 4 cores | "Roxa" | `posicao_no_ciclo` | "Rosa" = cor da posição 77 ÷ 4 = 19 (e-usa-o-quociente); "Cinza", "Laranja", "Branca" (sem erro) |
| s-dia-23 | ME | início quinta | "Sexta-feira" | `dia_do_mes(quinta, 23)` | "Sábado" = quinta + (23 % 7) (e-conta-o-primeiro); "Quinta-feira" (e-so-blocos-completos); "Domingo", "Quarta-feira" (sem erro) |
| s-sabados | num | 31 dias, início sábado | 5 | `quantos_no_mes(sábado, 31, sábado)` | 4 (e-so-blocos-completos) |
| p-planeta | ME | semana de 6; ano de 160 dias; dia 1 = Mar | "Ras" | simulação de 160 dias no ciclo de 6; o teste também confere a questão real (semana de 5, 162 dias, começo na 2ª → a 3ª) | "Tom" = Mar + (160 % 6) (e-conta-o-primeiro); "Lum", "Mar", "Pol" (sem erro) |
| p-sabados-impares | ME | 30 dias; 3 sábados ímpares | "Quinta-feira" | os 7 começos; só o sábado dá 3 sábados em dias ímpares (o teste também mostra que com 31 dias seriam 2 começos); `dia_do_mes(sábado, 20)` | "Sexta-feira" = sábado + (20 % 7) (e-conta-o-primeiro); "Sábado", "Terça-feira", "Domingo" (sem erro) |
| p-calendario | ME | terça da linha 2 + sábado da linha 4 = 32 | "Quarta-feira" | para cada começo s de 0 a 6 e mês de 28 a 31 dias, as casas (linha, coluna) dão dias 7(l − 1) + c − s + 1 dentro do mês com soma 32: só s = quarta (dias 7 e 25); o teste também confere a questão real (quinta da 2ª e quarta da 4ª, soma 29 → quinta) | "Segunda-feira" = sem a diferença de colunas, só 14 dias entre as casas (sem erro); "Terça-feira", "Quinta-feira", "Domingo" (sem erro) |

Contas da exposição conferidas: "83 = 16 × 5 + 3", "80", "3 + 16 × 5", "3 + 19 × 5 = 98", "100 = 14 × 7 + 2", "31 + 30 =
61", "61 = 8 × 7 + 5", e a sequência "3, 8, 13" (= posições da verde por `posicao_no_ciclo`).

### Aula 3 — `voltas-e-ultimo-algarismo`: "Voltas, idas e vindas e o último algarismo"
- **topico:** "Divisão e restos: voltas e último algarismo".
- **plano:** central: quando algo anda em volta (roda, ida e volta, produtos repetidos), escreva os primeiros casos até
  ver a repetição; o tamanho do ciclo nem sempre é o número de lugares (ida e volta por 5 andares tem ciclo 8; numa roda
  de 6 com passe de 2 em 2, só 3 crianças recebem); depois use o resto. Difícil: achar o ciclo certo; o resto 0 é o fim
  do ciclo; confundir "50 fatores 2" com 2 × 50. Chave: no último algarismo, só os últimos algarismos importam, e os
  finais de 2, 3, 7 e 8 se repetem a cada 4 fatores. Pré-requisito: aula `ciclos-e-calendario`.
- **Revisão:** `r-quatro-dois` "Quanto é 2 × 2 × 2 × 2?" → 16; `r-resto-50-por-4` "Qual é o resto de 50 na divisão por
  4?" → 2; `r-6-vezes-6` 6 × 6 = 36.
- **Âncora:** qual é o algarismo das unidades do produto de 50 fatores iguais a 2 (2 × 2 × 2 × … × 2)?
- **Exposição (no problema-âncora):** (1) **Ciclo dos finais e resto:** os produtos 2, 4, 8, 16, 32, 64, … terminam em
  2, 4, 8, 6, 2, 4, …: ciclo de 4; 50 = 12 × 4 + 2, então termina como o 2º do ciclo: 4. (2) **Só o último algarismo
  importa:** para continuar a lista, multiplique só o último algarismo: 6 × 2 = 12 → 2; 2 × 2 = 4; não precisa do
  número inteiro. (3) **Blocos de 4 fatores:** 2 × 2 × 2 × 2 = 16 termina em 6, e 6 × 6 = 36 também termina em 6; então
  48 fatores terminam em 6, e mais 2 × 2: 6 × 4 = 24 → 4. **Cuidado:** 2 × 50 = 100 não tem nada a ver: são 50 fatores,
  e não 2 vezes 50. **Incógnita variada (quantos fatores):** o menor número de fatores 2, acima de 50, com produto
  terminando em 8 é 51. **Segundo exemplo (roda):** seis crianças numa roda, numeradas de 1 a 6; a bola começa na 1 e cada
  passe vai 2 lugares à frente: 1, 3, 5, 1, … — o ciclo tem 3, e não 6. Depois de 20 passes, 20 = 6 × 3 + 2: a bola está
  na criança 5.
- **Exploração (problema novo: produtos de fatores iguais a 3, que terminam em 3, 9, 7, 1, …):** `ex-30-fatores`
  (numérica) "Qual é o algarismo das unidades do produto de 30 fatores iguais a 3?" → 9 (método 1); `ex-so-o-ultimo`
  (numérica) "O produto de 5 fatores 3 é 243. Em que algarismo termina o produto de 7 fatores 3?" → 7 (método 2);
  `ex-40-fatores` (numérica) "O produto de 4 fatores 3 é 81. Em que algarismo termina o de 40 fatores?" → 1 (método 3);
  `ex-menor-com-7` (numérica) "Qual é o menor número de fatores 3, acima de 30, com o produto terminando em 7?" → 31
  (incógnita variada).
- **Variação:**
  - `v-fatores-7` (numérica): algarismo das unidades do produto de 25 fatores iguais a 7? → 7 [padrao; separacao;
    um_problema_muitas_variacoes];
  - `v-elevador` (múltipla escolha): um elevador para no térreo, no primeiro, segundo, terceiro e quarto andar, depois
    desce parando no terceiro, segundo, primeiro e térreo, e repete. A parada número 1 é no térreo. Onde é a parada número
    50? → "No primeiro andar" [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-crianca-4` (múltipla escolha): na roda de 6 crianças do exemplo, com passes de 2 em 2 a partir da 1, em que passe
    a bola chega à criança 4 pela primeira vez? → "Nenhum: a bola só passa pelas crianças 1, 3 e 5" (alternativas 2, 3,
    6, 9 e a correta) [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-48-fatores` (numérica): algarismo das unidades do produto de 48 fatores iguais a 2? → 6 [caso_limite; contraste;
    um_problema_muitas_variacoes];
  - `v-quantos-fatores` (numérica): o produto de N fatores iguais a 7 termina em 3. Qual é o maior N menor que 50? → 47
    [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa roda de R crianças, a bola começa numa delas e cada passe vai P lugares à frente.
    Ela volta à criança do começo, pela primeira vez, depois de" → "R ÷ (o maior divisor comum de R e P) passes"
    [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "escreva os casos até repetir: o ciclo nem sempre é o número de lugares" e "último algarismo: só os
  últimos algarismos importam; 2, 3, 7 e 8 repetem os finais a cada 4 fatores; resto 0 = o 4º do ciclo".
  `sv-fatores-8` (numérica) "Algarismo das unidades do produto de 22 fatores iguais a 8?" → 4.
- **Saída:** `s-43-fatores` (numérica) "Algarismo das unidades do produto de 43 fatores iguais a 3?" → 7; `s-roda`
  (numérica) "Dez crianças numa roda, numeradas de 1 a 10. A bola começa na 1 e cada passe vai 4 lugares à frente. Que
  criança recebe o passe número 23?" → 3; `s-postes` (numérica) "Um vigia anda numa fila de 6 postes, numerados de 1 a 6:
  vai do 1 ao 6, volta ao 1 e repete, contando um número em cada poste. Ele conta 1 no poste 1. Em que poste ele conta
  40?" → 2.
- **Prática:**
  - `p-portos` (base, numérica): um barco percorre 7 portos em linha reta, numerados de 1 a 7. Ao chegar a uma ponta, ele
    volta no sentido contrário. Ele está no porto 3 e a parada número 1 é no porto 4. Em que porto é a parada número 80?
    → 3;
  - `p-roda-de-passes` (variação, numérica): treze crianças numa roda, numeradas de 1 a 13. A bola começa na 1 e cada uma
    passa para a criança 4 lugares à frente. O jogo acaba quando alguém recebe a bola pela segunda vez. Que criança deu o
    último passe? → 10;
  - `p-fitas` (extensão, numérica): o Davi, o Gil e o Rui têm fitas: um só tem fitas de 2 centímetros, outro só de 3 e
    outro só de 4. Eles colam fitas numa fila, uma de cada vez, nesta ordem: Davi, Gil, Rui, Davi, Gil, Rui… O Davi colou
    a primeira, e a fila acabou com 58 centímetros. Quantos centímetros tem cada fita do Davi? → 4.
- **Erros previstos:** `e-ciclo-errado` (conceito: usa o número de lugares como ciclo: ida e volta por 5 andares tratada
  como ciclo de 5 ou de 10; roda de 6 com passes de 2 tratada como ciclo de 6); `e-resto-zero-primeiro` (conceito: resto
  0 vira o 1º do ciclo: 48 fatores 2 → 2); `e-multiplica-a-base` (leitura: troca "50 fatores 2" por 2 × 50: final 0);
  `e-nao-acha-o-inicio` (execução: começa a contar do lugar errado, contando a posição de partida como um passe: 9 em
  vez de 3 na roda de 10).
- **Referências** (todas na amostra de `divisao-e-restos`; lidas pelo planejador):
  - `ref-canguru-2023-e-q14` (Canguru de Matemática Brasil, Nível E, 2023, Q14; "Só a estrutura: um trem para em todas
    as estações de uma linha reta e volta ao chegar às pontas; dada a primeira parada, achar a estação de uma parada
    distante pelo ciclo de ida e volta") → `p-portos`. Na questão, 6 estações e a parada 96; na aula, 7 portos e a 80.
  - `ref-canguru-2024-e-q4` (Canguru de Matemática Brasil, Nível E, 2024, Q4; "Só a estrutura: jogadores numerados numa
    roda passam a bola sempre um número fixo de lugares; o jogo acaba quando alguém recebe a bola pela segunda vez; achar
    quem deu o último passe") → `p-roda-de-passes`. Na questão, 11 jogadores e passe para o terceiro; na aula, 13 e
    passe de 4.
  - `ref-canguru-2026-e-q21` (Canguru de Matemática Brasil, Nível E, 2026, Q21; "Só a estrutura: três pessoas com
    palitos de tamanhos diferentes colocam um por vez, em ordem fixa, formando uma linha de comprimento dado; o resto do
    comprimento por uma rodada decide quem pôs o último e quem tem cada tamanho") → `p-fitas`. Na questão, 1, 2 e 3
    centímetros e 50; na aula, 2, 3 e 4 e 58.
- **Quadro:** "Problema" (`q-ancora-1` "50 fatores 2: final?", `q-ancora-2` "2, 4, 8, 6, 2, … → 50 = 12 × 4 + 2 → 4",
  `q-acima-de-50` "final 8: resto 3 → 51 fatores", `q-exemplo-2` "roda de 6, passe 2: 1, 3, 5, 1 → ciclo 3; 20 = 6 × 3 +
  2 → criança 5"); "Três jeitos" (`q-ciclo` "finais 2, 4, 8, 6: ciclo de 4", `q-ultimo` "só o último: 6 × 2 = 12 → 2",
  `q-blocos` "2 × 2 × 2 × 2 = 16 → 6; 6 × 6 = 36 → 6; 6 × 4 = 24 → 4"); "Variações" (`q-var-elevador` "térreo, 1, 2,
  3, 4, 3, 2, 1: ciclo de 8", `q-var-roda` "1, 3, 5: a criança 4 nunca recebe"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `final_do_produto(base, fatores)` (multiplica guardando só o último algarismo, um fator por vez),
`ida_e_volta(lugares)` (a lista de ida e volta sem repetir as pontas), `roda(r, p, passes)` (simula os passes) e
`ultimo_passe(r, p)` (simula até alguém receber pela segunda vez). `p-fitas` usa `permutacoes(&[2, 3, 4])` e simula a
fila até passar de 58.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-quatro-dois / r-resto-50-por-4 / r-6-vezes-6 | num | — | 16 / 2 / 36 | conta; aparecem nas falas | — |
| ex-30-fatores | num | base 3, 30 fatores | 9 | `final_do_produto(3, 30)` | 0 = final de 3 × 30 (e-multiplica-a-base) |
| ex-so-o-ultimo | num | base 3, 7 fatores | 7 | `final_do_produto(3, 7)`; e 243 × 3 × 3 = 2.187 | 9 = final de 6 fatores (e-nao-acha-o-inicio) |
| ex-40-fatores | num | base 3, 40 fatores | 1 | `final_do_produto(3, 40)` | 3 = 1º do ciclo (e-resto-zero-primeiro); 0 = final de 3 × 40 (e-multiplica-a-base) |
| ex-menor-com-7 | num | base 3, acima de 30 | 31 | menor n de 31 a 100 com `final_do_produto(3, n) == 7` | 35 (sem erro) |
| v-fatores-7 | num | base 7, 25 fatores | 7 | `final_do_produto(7, 25)` | 5 = final de 7 × 25 (e-multiplica-a-base) |
| v-elevador | ME | térreo a 4; parada 50 | "No primeiro andar" | `posicao_no_ciclo(&ida_e_volta(5 lugares), 50)` e simulação andar a andar | "No quarto andar" = ciclo de 5 (e-ciclo-errado); "No térreo" = ciclo de 10 repetindo as pontas (e-ciclo-errado); "No segundo andar", "No terceiro andar" (sem erro) |
| v-crianca-4 | ME | roda 6, passe 2 | "Nenhum: a bola só passa pelas crianças 1, 3 e 5" | o conjunto de `roda(6, 2, k)` para k de 0 a 100 é {1, 3, 5} (`confere_gabarito(p, None)`) | "3" = andando 1 lugar por passe (e-ciclo-errado); "2", "6", "9" (sem erro) |
| v-48-fatores | num | base 2, 48 fatores | 6 | `final_do_produto(2, 48)` | 2 (e-resto-zero-primeiro) |
| v-quantos-fatores | num | base 7, final 3, N < 50 | 47 | maior n de 1 a 49 com `final_do_produto(7, n) == 3` | 49 (sem erro) |
| v-regra | ME | R e P | "R ÷ (o maior divisor comum de R e P) passes" | para R de 2 a 20 e P de 1 a R − 1, a primeira volta por `roda` contra cada closure (`mdc` de `comum`); só a correta acerta todas | "R passes" (e-ciclo-errado); "P passes", "R × P passes", "R ÷ P passes" (sem erro) |
| sv-fatores-8 | num | base 8, 22 fatores | 4 | `final_do_produto(8, 22)` | 6 = final de 8 × 22 (e-multiplica-a-base) |
| s-43-fatores | num | base 3, 43 fatores | 7 | `final_do_produto(3, 43)` | 9 = final de 3 × 43 (e-multiplica-a-base) |
| s-roda | num | roda 10, passe 4, passe 23 | 3 | `roda(10, 4, 23)` | 9 = `roda(10, 4, 22)` (e-nao-acha-o-inicio) |
| s-postes | num | 6 postes, conta 40 | 2 | `posicao_no_ciclo(&ida_e_volta(6), 40)` e simulação | 4 = ciclo de 6 (e-ciclo-errado); 1 = resto 0 como começo (e-resto-zero-primeiro) |
| p-portos | num | 7 portos; parada 1 no porto 4 vindo do 3 | 3 | simulação parada a parada; o teste também confere a questão real (6 estações, B → C, parada 96 → D) | 6 = ciclo de 7 portos (e-ciclo-errado); 4 = contando o porto 3 como parada 1 (e-nao-acha-o-inicio) |
| p-roda-de-passes | num | roda 13, passe 4 | 10 | `ultimo_passe(13, 4)` (todos recebem, e a 10 passa para a 1); o teste também confere a questão real (11, passe 3 → 9) | 1 = quem recebe pela segunda vez (sem erro) |
| p-fitas | num | tamanhos 2, 3, 4; 58 cm | 4 | das 6 `permutacoes`, as que fecham 58 exatamente são (4, 2, 3) e (4, 3, 2): o Davi tem 4 nas duas; o teste também confere a questão real (1, 2, 3 e 50 → Léia com 2) | 2 (sem erro) |

Contas da exposição conferidas: "2, 4, 8, 6" (= finais de `final_do_produto(2, 1..=4)`), "50 = 12 × 4 + 2",
"2 × 2 × 2 × 2 = 16", "6 × 6 = 36", "6 × 4 = 24", "6 × 2 = 12", "2 × 50 = 100", "51", "1, 3, 5" (= `roda(6, 2, 0..3)`) e
"20 = 6 × 3 + 2" com `roda(6, 2, 20) == 5`.

### Aula 4 — `medidas-tempo-e-dinheiro`: "Tempo e dinheiro: base 60 e troco sem tropeço"
- **topico:** "Medidas de tempo e dinheiro".
- **plano:** central: 1 hora tem 60 minutos, e não 100; para somar ou subtrair horários, passe tudo para minutos, ou
  some horas com horas e minutos com minutos e troque cada 60 minutos por 1 hora; no dinheiro, preço vezes quantidade e
  troco = pago menos gasto. Difícil: ler "14 horas e 45" como 14,45; não levar a hora quando os minutos passam de 59;
  emprestar 100 em vez de 60 na subtração; passar da meia-noite. Chave: converter para a menor unidade, fazer a conta e
  voltar com a divisão por 60 (quociente = horas, resto = minutos). Pré-requisito: divisão com resto (aulas anteriores);
  decimais com vírgula no dinheiro.
- **Revisão:** `r-14-vezes-60` 14 × 60 = 840; `r-45-mais-38` 45 + 38 = 83; `r-83-menos-60` 83 − 60 = 23.
- **Âncora:** uma sessão de cinema começou às 14 horas e 45 minutos, e o filme durou 2 horas e 38 minutos. A que horas
  ele terminou?
- **Exposição (no problema-âncora):** (1) **Tudo em minutos:** 14 horas e 45 minutos = 14 × 60 + 45 = 885 minutos; 2
  horas e 38 minutos = 158 minutos; 885 + 158 = 1.043 minutos; 1.043 ÷ 60 = 17, resto 23 → 17 horas e 23 minutos. (2)
  **Horas com horas, minutos com minutos:** 14 + 2 = 16 horas; 45 + 38 = 83 minutos = 1 hora e 23 minutos; 16 + 1 = 17
  → 17 horas e 23 minutos. (3) **Completar a hora cheia:** das 14 e 45 até as 15 faltam 15 minutos; dos 2 horas e 38
  sobram 2 horas e 23; 15 horas + 2 horas e 23 = 17 horas e 23 minutos. **Cuidado:** 14,45 + 2,38 = 16,83 daria "16 horas
  e 83 minutos", que não existe. **Incógnita variada (a duração):** se o filme começou às 14 e 45 e terminou às 17 e 23,
  quanto durou? 23 − 45 não dá: troque 1 hora por 60 minutos, 83 − 45 = 38 e 16 − 14 = 2 → 2 horas e 38 minutos.
  **Segundo exemplo (dinheiro):** 4 lápis de R$ 2,75 custam 4 × 2,75 = 11 reais; pagando com R$ 20,00, o troco é
  20 − 11 = 9 reais.
- **Exploração (problema novo: um ônibus saiu às 9 horas e 50 minutos e chegou às 13 horas e 15 minutos):**
  `ex-minutos` (numérica) "Quantos minutos durou a viagem?" → 205 (método 1); `ex-horas-e-minutos` (múltipla escolha)
  "Quanto durou em horas e minutos?" → "3 horas e 25 minutos" (método 2); `ex-faltam` (numérica) "Na saída, quantos
  minutos faltavam para as 10 horas?" → 10 (método 3); `ex-volta` (múltipla escolha) "A volta durou 3 horas e 40
  minutos e chegou às 20 horas e 10 minutos. A que horas saiu?" → "16 horas e 30 minutos" (incógnita variada).
- **Variação:**
  - `v-episodios` (múltipla escolha): três episódios de 48 minutos, um atrás do outro, começando às 19 horas e 30
    minutos. A que horas acaba o último? → "21 horas e 54 minutos" [padrao; separacao; um_problema_muitas_variacoes];
  - `v-troco` (numérica): a Bia comprou 3 cadernos de R$ 8,75 e pagou com uma nota de R$ 50,00. Quantos reais de troco
    ela recebeu? → 23,75 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-moedas` (múltipla escolha): só com moedas de 25 e de 50 centavos, quantas moedas formam R$ 3,10? → "Nenhum: com
    moedas de 25 e de 50 centavos, o total é sempre um múltiplo de 25 centavos" (alternativas 6, 7, 11, 12 e a correta)
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-meia-noite` (múltipla escolha): um plantão começou às 22 horas e 40 minutos e durou 3 horas e 35 minutos. A que
    horas terminou? → "2 horas e 15 minutos do dia seguinte" [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-comecou` (múltipla escolha): um filme de 1 hora e 55 minutos terminou às 21 horas e 10 minutos. A que horas
    começou? → "19 horas e 15 minutos" [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Somando P horas e M minutos com R horas e N minutos, quando M + N passa de 59, o
    resultado é" → "P + R + 1 horas e M + N − 60 minutos" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "1 hora = 60 minutos: passe para minutos ou complete a hora cheia; nunca use vírgula nas horas" e
  "dinheiro: preço × quantidade; troco = pago − gasto; confira com a conta de volta". `sv-minutos` (numérica) "Quantos
  minutos há em 3 horas e 20 minutos?" → 200.
- **Saída:** `s-aula` (múltipla escolha) "As aulas começam às 7 horas e 25 minutos e duram 4 horas e 50 minutos. A que
  horas terminam?" → "12 horas e 15 minutos"; `s-picoles` (numérica) "5 picolés de R$ 3,40, pagos com R$ 20,00: quantos
  reais de troco?" → 3; `s-fora` (numérica) "Saiu às 10 horas e 35 minutos e voltou às 13 horas e 5 minutos. Quantos
  minutos ficou fora?" → 150.
- **Prática:**
  - `p-relogio` (base, numérica): o relógio da Sol só tem o ponteiro das horas, e o mostrador tem 60 marcas pequenas;
    de uma marca à seguinte, o ponteiro leva 12 minutos. Ela saiu de manhã com o ponteiro exatamente na marca 50
    (contando do 12) e voltou à tarde com ele exatamente na marca 14. Quantos minutos ficou fora? → 288;
  - `p-episodios` (variação, numérica): uma série tem 150 episódios de 26 minutos, e cada um tem 2 minutos de abertura
    que dá para pular. Pulando as aberturas, quantas horas leva para ver todos, um atrás do outro? → 60;
  - `p-conchas` (extensão, numérica): no jogo do Nico, uma concha vale 6 pontos e uma pérola vale 1 ponto. Ele quer
    juntar exatamente 25 pontos com o menor número de peças. Quantas peças ele usa? → 5.
- **Erros previstos:** `e-base-100` (conceito: trata os minutos como centésimos: 14,45 + 2,38 = 16,83; empresta 100 na
  subtração: 3 horas e 65 minutos); `e-esquece-de-levar-a-hora` (execução: deixa 83 minutos sem trocar 60 por 1 hora,
  ou empresta a hora e não a tira: 20 horas e 15 em vez de 19 e 15); `e-passa-de-24` (leitura: passa da meia-noite sem
  virar o dia: 26 horas e 15 minutos); `e-esquece-de-multiplicar` (execução: usa o preço ou a duração de um só item:
  troco de 50 − 8,75 = 41,25); `e-marca-e-minuto` (leitura: conta marcas do relógio como minutos: 24 em vez de 288).
- **Referências** (todas na amostra de `medidas-tempo-e-dinheiro`; lidas pelo planejador):
  - `ref-obmep-2023-n1-q17` (OBMEP, Nível 1, 2023, fase 1, Q17; "Só a estrutura: relógio só com o ponteiro das horas;
    cada marca pequena vale 12 minutos; contar as marcas entre a saída de manhã e a volta à tarde, passando pelo 12, e
    converter em horas e minutos") → `p-relogio` (lida como imagem: na questão, das marcas 32 a 11, 7 horas e 48
    minutos); na aula, das marcas 50 a 14, 288 minutos.
  - `ref-opm-2023-q1` (OPM, Categoria do 6º ano, 2023, Q1; "Só a estrutura: muitos episódios de duração fixa, parte de
    cada um pulável; converter o tempo total de minutos para horas e dias") → `p-episodios`. No PDF, só o bloco do Nível
    α (na questão, 1075 episódios de 24 minutos com 4 puláveis, em dias e com a rotina da pessoa); na aula, 150 de 26 com
    2 puláveis, em horas.
  - `ref-canguru-2025-e-q9` (Canguru de Matemática Brasil, Nível E, 2025, Q9; "Só a estrutura: dois tipos de peça com
    valores 6 e 1; achar a combinação de peças que soma um total dado") → `p-conchas` (lida como imagem: na questão, qual
    alternativa soma 16); na aula, a combinação com menos peças para 25.
- **Quadro:** "Problema" (`q-ancora-1` "14h45 + 2h38 = ?", `q-ancora-2` "terminou às 17h23", `q-duracao` "17h23 − 14h45:
  83 − 45 = 38; 16 − 14 = 2 → 2h38", `q-exemplo-2` "4 × R$ 2,75 = R$ 11,00; troco 20 − 11 = R$ 9,00"); "Três jeitos"
  (`q-minutos` "885 + 158 = 1.043 min; 1.043 ÷ 60 = 17, resto 23", `q-separado` "16 h e 83 min = 17 h e 23 min",
  `q-hora-cheia` "14h45 + 15 min = 15h; + 2h23 = 17h23"); "Variações" (`q-var-meia-noite` "22h40 + 3h35 = 26h15 → 2h15
  do dia seguinte", `q-var-moedas` "25 e 50 centavos: só múltiplos de 25 → R$ 3,10 não dá"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

No módulo da aula (decisão 4): `minutos(h, m)`, `horario(total) -> (h, m)` (com `% (24 × 60)` e o aviso de dia seguinte),
`texto_horario(h, m)` ("17 horas e 23 minutos"; "1 hora" no singular) e `base_100(h, m)` (lê "h,m" com `razao`, a regra do
erro). Dinheiro em centavos (`i64`) e respostas comparadas com `Numero`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-14-vezes-60 / r-45-mais-38 / r-83-menos-60 | num | âncora | 840 / 83 / 23 | conta; aparecem nas falas | — |
| ex-minutos | num | 9h50 → 13h15 | 205 | `minutos(13, 15) − minutos(9, 50)`; e contando minuto a minuto | 245 = "3,65" lido como 3 horas e 65 minutos (e-base-100) |
| ex-horas-e-minutos | ME | idem | "3 horas e 25 minutos" | `texto_horario(horario(205))` | "3 horas e 65 minutos" = 13,15 − 9,50 (e-base-100); "4 horas e 25 minutos", "3 horas e 35 minutos", "2 horas e 25 minutos" (sem erro) |
| ex-faltam | num | 9h50 | 10 | `minutos(10, 0) − minutos(9, 50)` | 50 = 100 − 50 (e-base-100) |
| ex-volta | ME | chegou 20h10, durou 3h40 | "16 horas e 30 minutos" | `horario(minutos(20, 10) − minutos(3, 40))` | "16 horas e 70 minutos" = 20,10 − 3,40 (e-base-100); "17 horas e 30 minutos" (e-esquece-de-levar-a-hora); "23 horas e 50 minutos", "16 horas e 50 minutos" (sem erro) |
| v-episodios | ME | 19h30 + 3 × 48 | "21 horas e 54 minutos" | `horario(minutos(19, 30) + 3 × 48)` | "20 horas e 18 minutos" = um episódio só (e-esquece-de-multiplicar); "19 horas e 174 minutos" (e-esquece-de-levar-a-hora); "22 horas e 14 minutos", "21 horas e 44 minutos" (sem erro) |
| v-troco | num | 3 × R$ 8,75; R$ 50,00 | 23,75 | 5000 − 3 × 875 centavos | 41,25 = 50 − 8,75 (e-esquece-de-multiplicar) |
| v-moedas | ME | 25 e 50 centavos; 310 | "Nenhum: com moedas de 25 e de 50 centavos, o total é sempre um múltiplo de 25 centavos" | nenhum (a, b) de 0 a 20 com 25a + 50b = 310 (`confere_gabarito(p, None)`); cada alternativa k não tem combinação de k moedas que dê 310 | "12", "6", "7", "11" (sem erro) |
| v-meia-noite | ME | 22h40 + 3h35 | "2 horas e 15 minutos do dia seguinte" | `horario(minutos(22, 40) + minutos(3, 35))` passa de 24 × 60 | "26 horas e 15 minutos" (e-passa-de-24); "25 horas e 75 minutos" (e-esquece-de-levar-a-hora); "1 hora e 15 minutos do dia seguinte", "3 horas e 15 minutos do dia seguinte" (sem erro) |
| v-comecou | ME | terminou 21h10, durou 1h55 | "19 horas e 15 minutos" | `horario(minutos(21, 10) − minutos(1, 55))` | "19 horas e 55 minutos" = 21,10 − 1,55 (e-base-100); "20 horas e 15 minutos" (e-esquece-de-levar-a-hora); "23 horas e 5 minutos", "19 horas e 5 minutos" (sem erro) |
| v-regra | ME | P, M, R, N | "P + R + 1 horas e M + N − 60 minutos" | closures para P e R de 0 a 9 e M, N de 0 a 59 com M + N ≥ 60, contra `horario(minutos(P, M) + minutos(R, N))`; só a correta acerta todas | "P + R horas e M + N minutos" e "P + R horas e M + N − 60 minutos" (e-esquece-de-levar-a-hora); "P + R + 1 horas e M + N − 100 minutos" (e-base-100); "P × R horas e M + N minutos" (sem erro) |
| sv-minutos | num | 3h20 | 200 | `minutos(3, 20)` | 320 = "3,20" lido como 320 (e-base-100) |
| s-aula | ME | 7h25 + 4h50 | "12 horas e 15 minutos" | `horario(minutos(7, 25) + minutos(4, 50))` | "11 horas e 75 minutos" (e-esquece-de-levar-a-hora); "11 horas e 15 minutos", "12 horas e 35 minutos", "12 horas e 75 minutos" (sem erro) |
| s-picoles | num | 5 × R$ 3,40; R$ 20,00 | 3 | 2000 − 5 × 340 centavos | 16,60 = 20 − 3,40 (e-esquece-de-multiplicar) |
| s-fora | num | 10h35 → 13h05 | 150 | `minutos(13, 5) − minutos(10, 35)` | 270 = "2,70" lido como 270 (e-base-100) |
| p-relogio | num | marcas 50 → 14, 12 minutos por marca | 288 | anda marca a marca de 50 até 14, passando pelo 60 (24 marcas), × 12; o teste também confere a questão real (32 → 11: 7 horas e 48 minutos) | 24 = as marcas (e-marca-e-minuto); 432 = (50 − 14) × 12 (sem erro) |
| p-episodios | num | 150 × (26 − 2) minutos | 60 | 150 × 24 = 3.600 minutos ÷ 60 | 65 = sem pular (sem erro); 36 = 3.600 ÷ 100 (e-base-100) |
| p-conchas | num | 6 e 1; 25 | 5 | menor c + p com 6c + p = 25, c de 0 a 4 | 25 = só pérolas (sem erro) |

Contas da exposição conferidas: "14 × 60 + 45 = 885", "158" (= `minutos(2, 38)`), "885 + 158 = 1.043" (com `com_milhar`),
"1.043 ÷ 60 = 17, resto 23", "45 + 38 = 83", "16 + 1 = 17", "15 minutos", "2 horas e 23", "14,45 + 2,38 = 16,83" (o
teste confere com `razao` que 1445/100 + 238/100 = 1683/100), "83 − 45 = 38", "16 − 14 = 2", "4 × 2,75 = 11" e
"20 − 11 = 9".

## Paralelismo
Este bloco roda **em paralelo com o bloco 7** (`aulas-contagem-1`), cada um no seu worktree, criados depois dos merges dos
blocos 1 a 5 (e da feature `aulas-infra-mdc`, se o passo 0 a pedir):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-restos-e-medidas` / `feat/aulas-restos-e-medidas` | `aulas/mmc-e-mdc.json`, `aulas/ciclos-e-calendario.json`, `aulas/voltas-e-ultimo-algarismo.json`, `aulas/medidas-tempo-e-dinheiro.json`, `curriculo/mapa-curricular.json` (só os objetos `medidas-tempo-e-dinheiro`, `mmc-e-mdc` e `divisao-e-restos`), `crates/olimpic-core/tests/aulas_restos_e_medidas/main.rs`, `.../mmc_e_mdc.rs`, `.../ciclos_e_calendario.rs`, `.../voltas_e_ultimo_algarismo.rs`, `.../medidas_tempo_e_dinheiro.rs` |
| `../Olimpic-wt/aulas-contagem-1` / `feat/aulas-contagem-1` | `aulas/listagem-organizada.json`, `aulas/arvores-e-caminhos.json`, `aulas/escolhas-em-etapas.json`, `aulas/restricoes-primeiro.json`, `curriculo/mapa-curricular.json` (só os objetos `contagem-por-listagem` e `principio-multiplicativo`), `crates/olimpic-core/tests/aulas_contagem_1/main.rs`, `.../listagem_organizada.rs`, `.../arvores_e_caminhos.rs`, `.../escolhas_em_etapas.rs`, `.../restricoes_primeiro.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`. Os dois blocos editam objetos diferentes,
mas o último deste bloco no arquivo (`divisao-e-restos`) é **vizinho** do primeiro do bloco 7 (`contagem-por-listagem`).
Entre a linha `"aulas_previstas": 2` de `divisao-e-restos` (que este bloco muda, mais as 4 que acrescenta logo abaixo) e a
linha `"aulas_previstas": 2` de `contagem-por-listagem` (que o bloco 7 muda) há **6 linhas** que nenhum dos dois toca
(`},`, `{`, `id`, `nome`, `area`, `descricao`), o mínimo do procedimento. O planejador simulou as duas edições num clone
e `git merge-tree --write-tree` saiu 0, sem conflito, com o JSON válido depois do merge. Ninguém reformata o arquivo nem
mexe nessas 6 linhas. O objeto `medidas-tempo-e-dinheiro` fica no começo do arquivo (área `numeros`), longe de tudo.

Dentro do bloco, os passos 1 a 4 são **sequenciais** no mesmo worktree, porque todos mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros → … → feat/aulas-divisibilidade (já mergeados) → [aulas-infra-mdc, se o passo 0 pedir] →
**feat/aulas-restos-e-medidas** → feat/aulas-contagem-1

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 21 linhas `ok:` (as 17 do `main` e as 4 do bloco),
      as 4 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_restos_e_medidas` → 21 testes passam (5 por aula, mais
      `regra_do_calendario_bate_com_datas_reais`).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 21 aulas (inclui `letras_e_siglas_na_voz`: nenhum
      "MMC"/"MDC" falado).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 21 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 6. Restos e medidas (\`aulas-restos-e-medidas\`) | 4 | 4 | \`mmc-e-mdc\`, \`ciclos-e-calendario\`, \`voltas-e-ultimo-algarismo\`, \`medidas-tempo-e-dinheiro\` |`
      e `| **Total** | 50 | 21 | |`.
- [ ] `git diff --stat main...feat/aulas-restos-e-medidas` → só os 10 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-restos-e-medidas -- curriculo/mapa-curricular.json` → só linhas nos objetos
      `medidas-tempo-e-dinheiro` (4), `mmc-e-mdc` (4) e `divisao-e-restos` (5), cada um com a linha `"aulas_previstas"`
      ganhando vírgula e a lista `aulas` logo abaixo; nenhuma outra linha.
- [ ] `grep -rnE "fn (divisores|fatoracao|mdc|mmc|permutacoes)\b" crates/olimpic-core/tests/aulas_restos_e_medidas/` → nada
      (vêm de `comum`).
- [ ] `grep -n "MMC\|MDC" aulas/mmc-e-mdc.json` → só nas linhas de `titulo`, `topico` e de entradas do quadro.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 4 tabelas de contas; abre as 12 questões citadas (Canguru 2022 Q21,
      OBMEP 2023 F1 Q12 e Q17, Canguru 2025 Q9 e Q20 são figuras ou imagem: ler como imagem; da OPM, só o Nível α) e
      confirma a estrutura das `observacao`; compara `p-relogio` com a OBMEP 2023 F1 Q17 e `p-fitas` com a Canguru 2026
      Q21 (contexto e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| "MMC"/"MDC" falados e reprovados por `letras_e_siglas_na_voz` | alta, se ninguém avisar | Fora do escopo explícito: por extenso em tudo que é falado; siglas só no título, tópico e quadro; aceite com `grep` |
| Off-by-one no calendário (dia N contra N − 1 dias depois) na própria aula | média | `dia_do_mes` simula dia a dia; o teste `regra_do_calendario_bate_com_datas_reais` compara com `Data` em 132 meses reais |
| "Sábado/quinta" escritos de jeitos diferentes nas alternativas | média | Os textos de dia vêm de `SEMANA` no teste e são comparados pelo texto exato; "Sexta-feira" com hífen, "Sábado" e "Domingo" sem |
| Ida e volta com as pontas contadas duas vezes na própria aula | média | `ida_e_volta` gerada da lista de lugares e conferida contra a simulação parada a parada; o erro (ciclo de 10) é recalculado à parte |
| Horários lidos mal pela voz ("14h45") | média | Horas por extenso nas falas e enunciados; a forma "14h45" só no quadro |
| Dinheiro com centavos e `Numero::ler` | baixa | Respostas "23,75" e "3" lidas como `Numero`; contas em centavos inteiros no teste |
| Conflito no JSON do mapa com o bloco 7 (objetos vizinhos) | baixa | 6 linhas intactas; merge simulado pelo planejador sem conflito; edição à mão; merge na ordem acima; o aceite do bloco 7 tem `git merge-tree` |
| `divisores`/`fatoracao`/`mdc`/`mmc` ainda locais em outro bloco | média | Passo 0 (extrair antes, numa feature sozinha) |
| Enunciado parecido demais com a questão real | baixa | Contextos e números trocados (Canguru 2022 Q21: 20 e 30 → 24 e 40; Canguru 2024 Q19: 2 e 3 cores em 60 → 3 e 4 em 72; OBMEP 2019 Q10: semana de 5 → 6; OBMEP 2023 Q17: 32 → 11 → 50 → 14; Canguru 2026 Q21: 1, 2, 3 e 50 → 2, 3, 4 e 58); o crítico compara |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas: "a parada número 50", "depois de 20 passes", e não "na linha 50". `fala-fluida` D8 ("-x²") não se aplica:
o bloco não usa sinal de menos antes de potência.

## Ajuste do orquestrador (após aulas-infra-auxiliares, 02faa58)

O passo 0 já foi feito pela feature `aulas-infra-auxiliares`: `divisores`, `fatoracao`, `mdc`, `mmc`, `so_um`, `tuplas` e
`combinacoes` estão em `comum::aulas`, em **i64** (não u64). Este bloco pula o passo 0, só importa de `comum::aulas` e
usa i64 (inclusive `primeira_coincidencia(periodos: &[i64]) -> i64`). Não altera `tests/comum/`.
