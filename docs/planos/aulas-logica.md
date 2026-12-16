# Plano: aulas-logica

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 2** "Lógica e dedução" (`aulas-logica`): tópico
`logica-e-deducao` (2 aulas).
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-numeros.md` (bloco 1). **Depende de:** `feat/aulas-numeros` mergeado no `main`
(auxiliares `crates/olimpic-core/tests/comum/aulas.rs`, teste genérico `tests/aulas_do_curso.rs`, testes de tela de
todas as aulas, `doc-mapa-curricular --progresso`). **Roda em paralelo com** `aulas-problemas-tipo-1` (bloco 3), com
arquivos disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 2 aulas do tópico `logica-e-deducao`, que é o de maior peso do mapa (9,0%, 42 questões na amostra):
`verdade-e-mentira` (supor um caso e testar; frases que se contradizem; verazes e mentirosos) e `tabelas-e-ordens`
(tabela de possibilidades, ordens e posições, coloração mínima descrita em texto), com todos os gabaritos conferidos
por força bruta no teste do bloco.

## Fora do escopo
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md`.
- Figuras desenhadas no quadro (o formato só tem texto). A coloração mínima entra como **uma** variação descrita em
  palavras (`v-pizza`); as questões de coloração com figura (OBMEP 2024 F1 Q7, Canguru 2023 Q15) não são citadas.
- Mudar o validador, a voz (`voz.rs`) ou as fontes. Se um texto precisar de glifo novo, troque o texto.
- Os outros 13 blocos e a seleção da aula na sala (item 13).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas por id, alternativas, cobertura, quadro, falas, variação, contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula. A maioria das respostas é nome ou frase: `confere_gabarito_texto` para a correta; cada alternativa é mapeada para um candidato e a força bruta confere que só a correta serve |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` (bloco 1) | Mesmo molde: `crates/olimpic-core/tests/aulas_logica/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` e um módulo por aula |
| Gerador de permutações, se o bloco 1 tiver criado um | `crates/olimpic-core/tests/aulas_numeros/` ou `tests/comum/aulas.rs` | Ver o passo 0. A aula 2 enumera distribuições (4! = 24, 3! × 3! = 36, rodas de 5 = 120) |
| Referências e amostra do tópico | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive (`onde` de `curriculo/mapa-curricular.json`); Canguru em `/mnt/c/Olimpic/provas/` | As 6 referências abaixo estão todas na amostra de `logica-e-deducao` e foram lidas pelo planejador |

## Decisões
1. **Dois recortes do tópico.** Aula 1 = verdade e mentira, com teste de casos (OBMEP 2019 F1 Q18, OBMEP 2025 F1 Q20,
   OBMEP 2024 F2 Q1, Canguru 2023 Q20 e Q24). Aula 2 = tabelas de possibilidades e ordens (OBMEP 2022 F1 Q15 e Q19,
   Canguru 2022 Q9 e Q11, Canguru 2024 Q10, Canguru 2026 Q5, Q7, Q9, Q15, Q16 e Q19). Esses dois grupos cobrem a maior
   parte da amostra. A coloração mínima entra como variação da aula 2, porque também se resolve com uma "tabela" de
   cores possíveis e eliminação.
2. **Revisão em lógica.** Em vez de cálculo mental, a revisão pergunta as três peças que a exposição usa (o número de
   casos, quantas frases são falsas, o valor da frase "Não fui eu" dita pelo culpado). O teste genérico não exige
   aritmética na revisão.
3. **Frases montadas a partir dos dados.** No teste da aula 1, cada frase é um dado (`enum Frase { Acusa(&str),
   Nega(&str), FuiEu, NaoFuiEu, Mente(&str) }`). O mesmo dado gera o texto, conferido no enunciado com `format!`, e a função de
   verdade usada na força bruta. Assim o modelo e o texto não se separam. O `enum` fica no módulo da aula, porque só
   ela o usa.

## Passos

0. **Pré-condição (orquestrador, antes de `scripts/wt.sh new aulas-logica`).** Rodar
   `grep -rn "fn permuta" crates/olimpic-core/tests/` no `main`.
   - Se a função estiver em `tests/comum/aulas.rs`, a aula 2 a usa.
   - Se estiver só em `tests/aulas_numeros/` (bloco 1), este bloco seria o 2º uso. Pela regra "segunda vez → extrair"
     (`aulas-lotes.md`, "Mudança de infraestrutura"), o orquestrador roda antes a feature pequena
     `aulas-infra-permutacoes`: mover a função para `tests/comum/aulas.rs`, com o mesmo nome e um teste (`permutacoes(&[1, 2, 3])`
     tem 6 itens distintos), e fazer o bloco 1 usá-la. Só depois cria os worktrees dos blocos 2 e 3.
   - Se não houver nenhuma, a aula 2 cria `fn permutacoes<T: Clone>(itens: &[T]) -> Vec<Vec<T>>` no próprio módulo
     `tabelas_e_ordens.rs`.
   — arquivos: nenhum neste bloco — teste: o `grep` acima. Sem isso, o crítico cobra duplicação (`engines`).

1. **Aula `verdade-e-mentira`** (seção "Aula 1" abaixo). Escrever `aulas/verdade-e-mentira.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `logica-e-deducao`, trocar `"aulas_previstas": 2` por
   `"aulas_previstas": 2,` seguido de `"aulas": [ "verdade-e-mentira" ]`, editando à mão com a mesma indentação do tópico
   `galinhas-e-coelhos`. Criar `crates/olimpic-core/tests/aulas_logica/main.rs` (`#[path = "../comum/mod.rs"] mod comum;`
   e `mod verdade_e_mentira;`) e `crates/olimpic-core/tests/aulas_logica/verdade_e_mentira.rs` com os testes
   `gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/verdade-e-mentira.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_logica/main.rs`, `crates/olimpic-core/tests/aulas_logica/verdade_e_mentira.rs`
   — teste: `cargo test -p olimpic-core --test aulas_logica verdade_e_mentira`. Sem a aula, `aula_do_curso` para. Se a
   condição da âncora for trocada para "só um mente", a força bruta dá o Caio e `gabaritos_recalculados` falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `tabelas-e-ordens`** (seção "Aula 2"). Escrever `aulas/tabelas-e-ordens.json`. No mapa, a lista vira
   `"aulas": [ "verdade-e-mentira", "tabelas-e-ordens" ]`. Acrescentar `mod tabelas_e_ordens;` ao `main.rs` e criar
   `crates/olimpic-core/tests/aulas_logica/tabelas_e_ordens.rs` com os mesmos 5 testes.
   — arquivos: `aulas/tabelas-e-ordens.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_logica/main.rs`, `crates/olimpic-core/tests/aulas_logica/tabelas_e_ordens.rs`
   — teste: `cargo test -p olimpic-core --test aulas_logica tabelas_e_ordens`. Sem a pista 4 da âncora, a enumeração dá
   2 distribuições e `gabaritos_recalculados` falha. Uma alternativa errada que também sirva faz o teste do distrator falhar.

3. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 6 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-logica`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo` e os testes de tela do app sobre
   as 7 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Nomes de pessoas no lugar de letras. As
frases ditas pelos personagens vão entre aspas retas no enunciado. No quadro, use a forma "Bia: foi o Caio", com
dois-pontos. Ordinais por extenso ("primeira", "sexta"), sem `ª`. Nenhum `×` como "contra": diga "se contradizem".
**Os dados abaixo não mudam.** Quem mudar um dado atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `verdade-e-mentira`: "Verdade e mentira: supor um caso e testar"
- **topico:** "Lógica e dedução: verdade e mentira".
- **plano:** central: quando não se sabe quem mente, suponha um caso de cada vez (quem foi, ou quem diz a verdade), conte
  as frases verdadeiras e fique só com o caso que obedece à condição. Difícil: avaliar cada frase **naquele** caso (o
  culpado também pode dizer a verdade) e conferir **todos** os casos antes de responder. Chave: duas frases que se
  contradizem têm exatamente uma verdadeira; se só uma frase é verdadeira, todas as outras são mentira. Pré-requisito:
  ler frases com "não"; uma frase e o seu contrário não valem juntas; contar casos.
- **Revisão:** `r-quatro-casos` "Há 4 suspeitos e um só culpado. Quantos casos você precisa testar?" → 4;
  `r-tres-falsas` "Quatro frases, e só uma é verdadeira. Quantas são falsas?" → 3; `r-nao-fui-eu` (múltipla escolha)
  "O culpado diz: 'Não fui eu.' Essa frase é…" → "Falsa".
- **Âncora:** alguém comeu o bolo. Bia: "Foi o Caio." Caio: "Foi o Davi." Davi: "O Caio está mentindo." Edu: "Não fui
  eu." Só um deles diz a verdade. Quem comeu o bolo?
- **Exposição (no problema-âncora):** (1) **Supor o culpado:** para cada culpado, conta as frases verdadeiras: Bia 2,
  Caio 3, Davi 2, Edu 1. Só o Edu dá 1. (2) **Supor quem diz a verdade:** só a Bia, então foi o Caio, mas aí a frase do
  Edu também vale (não serve). Só o Caio, então foi o Davi, e a do Edu também vale (não serve). Só o Davi: o Caio
  mente, então não foi o Davi; a Bia mente, então não foi o Caio; o Edu mente, então foi o Edu (serve). Só o Edu: o Davi
  mente, então o Caio diz a verdade (não serve). (3) **Frases que se contradizem:** o Davi diz que o Caio mente, e uma
  das duas frases é verdadeira. Essa já é a única verdade, então a Bia e o Edu mentem, e o Edu mentir quer dizer que foi
  ele. **Incógnita variada (a outra condição):** se só um mentisse, o culpado teria 3 verdades: o Caio. Pela
  contradição: a única mentira está entre Caio e Davi, então a Bia diz a verdade, e foi o Caio. **Segundo exemplo
  (ilha):** cada morador sempre diz a verdade ou sempre mente. Fábio diz: "Nós dois somos mentirosos", falando dele e
  do Gil. Se o Fábio dissesse a verdade, seria mentiroso, o que é impossível. Então ele mente, e a frase é falsa: não
  são os dois mentirosos, logo o Gil diz a verdade.
- **Exploração (problema novo: o vaso quebrado):** Lara: "Foi a Rita." Nino: "Foi o Tito." Rita: "O Nino está
  mentindo." Tito: "Não foi a Lara." Só um deles diz a verdade. Perguntas: `ex-par-contrario` (múltipla escolha) "Quais
  duas frases não podem ser falsas ao mesmo tempo?" → "A do Nino e a da Rita" (método 3); `ex-falsas-se-fosse-a-rita`
  (numérica) "Se a Rita tivesse quebrado, quantas frases seriam falsas?" → 1 (método 1); `ex-quem-quebrou` (múltipla
  escolha) → "A Lara" (método 2, e qualquer um serve); `ex-so-um-mente` (múltipla escolha) "E se só um mentisse, quem
  teria quebrado?" → "A Rita" (incógnita variada).
- **Variação:**
  - `v-outra-historia` (múltipla escolha): sumiu um livro. Olga: "O Paulo está mentindo." Paulo: "Foi a Sara." Sara: "Não
    fui eu." Ulisses: "Foi o Paulo." Só um diz a verdade. Quem pegou? → "A Sara" [padrao, mudanca_de_contexto;
    generalizacao; muitos_problemas_uma_solucao];
  - `v-ilha` (múltipla escolha): Hugo: "O Ivo é mentiroso." Ivo: "Nós dois somos do mesmo tipo." → "O Hugo diz a verdade
    e o Ivo mente" [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-todos-mentem` (múltipla escolha): a âncora com "todos mentem" → "Nenhum: o Caio e o Davi não podem mentir juntos"
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-duas-verdades` (múltipla escolha): a âncora com "exatamente dois dizem a verdade" → "Não dá para saber: pode ter
    sido a Bia ou o Davi" [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-para-ser-o-caio` (numérica): "Na âncora, quantos teriam de dizer a verdade para o culpado ser o Caio?" → 3
    [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Quando uma frase diz que outra é mentira, quantas das duas são verdadeiras?" →
    "Exatamente uma" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "suponha um caso, conte as verdades, fique com o que bate" e "duas frases que se contradizem:
  exatamente uma é verdadeira". `sv-tres-suspeitos` (múltipla escolha): Duda: "Fui eu." Enzo: "Não fui eu." Juca: "Foi a
  Duda." Só um diz a verdade. Quem foi? → "O Juca".
- **Saída:** `s-quem-apagou` (múltipla escolha): alguém apagou o quadro. Rafa: "Não foi o Téo." Sol: "Foi a Vivi."
  Téo: "A Sol está mentindo." Vivi: "Foi o Rafa." Só um diz a verdade. → "O Téo"; `s-se-fosse-o-rafa` (numérica): as
  mesmas frases, "se tivesse sido o Rafa, quantas frases seriam verdadeiras?" → 3; `s-eu-minto` (múltipla escolha):
  "Numa ilha de verazes e mentirosos, quem pode dizer 'Eu sou mentiroso'?" → "Nenhum morador da ilha".
- **Prática:**
  - `p-relogios` (base, numérica): cinco relógios marcam 3 horas, 4 horas, 5 horas, 9 horas e 11 horas. Um está certo,
    um está 1 hora adiantado, um está 1 hora atrasado e dois estão parados. Que horas são? → 4;
  - `p-potes` (variação, múltipla escolha): cinco potes em fila. O primeiro tem tampa e o quinto não tem. Dos outros três
    não se sabe nada. O que é certo? → "Há um pote com tampa logo antes de um pote sem tampa";
  - `p-moeda-na-fila` (extensão, múltipla escolha): seis crianças em fila, uma delas esconde uma moeda. Cada uma diz uma
    destas frases: "Não estou com a moeda" ou "A moeda está com alguém do meu lado". Só uma das seis diz a verdade. Com
    quem pode estar a moeda? → "Com a primeira ou com a sexta criança da fila".
- **Erros previstos:** `e-acredita-em-quem-acusa` (estratégia: aceita a primeira acusação sem testar);
  `e-troca-condicao` (leitura: lê "só um diz a verdade" como "só um mente", ou conta verdades no lugar de mentiras);
  `e-culpado-mente` (conceito: acha que o culpado sempre mente, ou que quem diz a verdade não pode ser o culpado);
  `e-para-no-primeiro` (verificação: para no primeiro caso que parece servir e não confere os outros);
  `e-frase-sobre-si` (conceito: esquece que "Não fui eu", "Eu minto" e "Nós dois" falam de quem diz a frase).
- **Referências** (todas na amostra de `logica-e-deducao`; lidas pelo planejador):
  - `ref-canguru-2023-e-q20` (Canguru de Matemática Brasil, Nível E, 2023, Q20; "Só a estrutura: cinco relógios, um
    certo, um adiantado e um atrasado na mesma quantidade e dois parados; supor cada um como o certo e testar") →
    `p-relogios`;
  - `ref-obmep-2019-n1-q18` (OBMEP, Nível 1, 2019, fase 1, Q18; "Só a estrutura: uma fila de três em que se conhece o
    primeiro e o último, mas não o do meio; separar os dois casos do meio e ver o que vale nos dois") → `p-potes`;
  - `ref-obmep-2025-n1-q20` (OBMEP, Nível 1, 2025, fase 1, Q20; "Só a estrutura: pessoas em fila, cada uma diz uma de
    duas frases sobre quem ganhou, e só uma diz a verdade; descobrir onde o vencedor pode estar") → `p-moeda-na-fila`.
- **Quadro:** "Problema" (`q-ancora-1` "Bia: foi o Caio. Caio: foi o Davi.", `q-ancora-2` "Davi: o Caio mente. Edu: não
  fui eu. Só um diz a verdade.", `q-exemplo-2` "Fábio: nós dois mentimos → Fábio mente, Gil diz a verdade"); "Três
  jeitos" (`q-supor-culpado` "verdades: Bia 2, Caio 3, Davi 2, Edu 1 → Edu", `q-supor-verdade` "só o Davi diz a verdade →
  foi o Edu", `q-contradicao` "Caio e Davi se contradizem: uma verdade → Bia e Edu mentem → Edu"); "Variações"
  (`q-var-so-um-mente` "só um mente → Caio", `q-var-todos-mentem` "todos mentem: impossível"); "Síntese" (`q-sint-1`,
  `q-sint-2`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-quatro-casos | num | 4 suspeitos | 4 | `SUSPEITOS_ANCORA.len()` | — |
| r-tres-falsas | num | 4 frases, 1 verdadeira | 3 | 4 − 1 | 1 = a única verdadeira (e-troca-condicao) |
| r-nao-fui-eu | ME | `NaoFuiEu` dita pelo culpado | "Falsa" | valor de `NaoFuiEu` com quem fala = culpado | "Verdadeira" (e-frase-sobre-si); "Depende de quem ouviu", "Verdadeira só se ele for mentiroso", "Nenhuma das duas" (sem erro) |
| ex-par-contrario | ME | vaso: Lara `Acusa(Rita)`, Nino `Acusa(Tito)`, Rita `Mente(Nino)`, Tito `Nega(Lara)` | "A do Nino e a da Rita" | para cada par de falantes, em todos os 4 culpados conta as verdadeiras; só o par (Nino, Rita) dá sempre 1 | "A da Lara e a do Nino", "A da Lara e a do Tito", "A da Rita e a do Tito", "A do Nino e a do Tito" (sem erro) |
| ex-falsas-se-fosse-a-rita | num | culpada = Rita | 1 | 4 − verdades(Rita) = 4 − 3 | 2: conta a frase da Rita como falsa (e-culpado-mente); 3 = verdades(Rita) (e-troca-condicao) |
| ex-quem-quebrou | ME | só 1 verdade | "A Lara" | verdades por culpado = Lara 1, Nino 2, Rita 3, Tito 2; único com 1 | "A Rita" = único com 1 mentira (e-troca-condicao); "O Tito" = acusação do Nino (e-acredita-em-quem-acusa); "O Nino", "Nenhum: não dá para saber" (sem erro) |
| ex-so-um-mente | ME | só 1 mentira | "A Rita" | único culpado com 3 verdades | "A Lara" = resposta com 1 verdade (e-troca-condicao); "O Nino", "O Tito", "Nenhum: é impossível" (sem erro) |
| v-outra-historia | ME | livro: Olga `Mente(Paulo)`, Paulo `Acusa(Sara)`, Sara `NaoFuiEu`, Ulisses `Acusa(Paulo)` | "A Sara" | verdades: Olga 2, Paulo 3, Sara 1, Ulisses 2 | "O Paulo" = único com 1 mentira (e-troca-condicao); "A Olga", "O Ulisses", "Nenhum: é impossível" (sem erro) |
| v-ilha | ME | Hugo: "Ivo mente"; Ivo: "mesmo tipo" | "O Hugo diz a verdade e o Ivo mente" | as 4 combinações (veraz ou mentiroso); só (Hugo veraz, Ivo mentiroso) é coerente | "O Hugo mente e o Ivo diz a verdade", "Os dois dizem a verdade", "Os dois mentem" (sem erro); "Nenhum: não há resposta" (sem erro) |
| v-todos-mentem | ME | âncora, 0 verdades | "Nenhum: o Caio e o Davi não podem mentir juntos" | nenhum culpado dá 0 verdades (`confere_gabarito(p, None)`) | "O Edu", "O Caio", "A Bia", "O Davi" (sem erro) |
| v-duas-verdades | ME | âncora, 2 verdades | "Não dá para saber: pode ter sido a Bia ou o Davi" | culpados com 2 verdades = {Bia, Davi}; o texto da correta cita os dois; nenhuma alternativa de um nome só é a única | "A Bia" = 1º caso que serve (e-para-no-primeiro); "O Davi", "O Caio", "Nenhum: é impossível" (sem erro) |
| v-para-ser-o-caio | num | âncora, culpado Caio | 3 | verdades(Caio); e 3 é a contagem de nenhum outro culpado | 1 = mentiras no caso do Caio (e-troca-condicao) |
| v-regra | ME | frase P e "P é mentira" | "Exatamente uma" | cada alternativa vira o conjunto de contagens que ela permite; o conjunto observado (P verdadeira ou falsa) é {1}; só a correta é igual | "As duas" {2}, "Nenhuma" {0}, "Pelo menos uma, talvez as duas" {1, 2}, "Depende de quem é o culpado" {0, 1, 2} (sem erro) |
| sv-tres-suspeitos | ME | Duda `FuiEu`, Enzo `NaoFuiEu`, Juca `Acusa(Duda)` | "O Juca" | verdades: Duda 3, Enzo 0, Juca 1 | "A Duda" = a acusação do Juca (e-acredita-em-quem-acusa); "O Enzo", "Nenhum: é impossível", "Não dá para saber" (sem erro) |
| s-quem-apagou | ME | Rafa `Nega(Téo)`, Sol `Acusa(Vivi)`, Téo `Mente(Sol)`, Vivi `Acusa(Rafa)` | "O Téo" | verdades: Rafa 3, Sol 2, Téo 1, Vivi 2 | "A Vivi" = acusação da Sol (e-acredita-em-quem-acusa); "O Rafa" = único com 1 mentira (e-troca-condicao); "Nenhum: é impossível" = descarta o Téo por dizer a verdade (e-culpado-mente); "A Sol" (sem erro) |
| s-se-fosse-o-rafa | num | culpado Rafa | 3 | verdades(Rafa) | 2: conta a frase do Rafa como falsa (e-culpado-mente) |
| s-eu-minto | ME | "Eu sou mentiroso" | "Nenhum morador da ilha" | para veraz e para mentiroso, a frase dita por ele não é coerente: conjunto vazio | "Só os mentirosos" (e-frase-sobre-si); "Só os que dizem a verdade", "Todos os moradores", "Metade dos moradores" (sem erro) |
| p-relogios | num | {3, 4, 5, 9, 11}, relógio de 12 horas | 4 | para cada hora h mostrada, h − 1 e h + 1 (de 1 a 12, dando a volta) estão entre as outras: só 4 | 3 = a 1ª hora, em ordem, que tem a seguinte na lista (e-para-no-primeiro) |
| p-potes | ME | 5 potes, 1º com tampa, 5º sem | "Há um pote com tampa logo antes de um pote sem tampa" | os 2³ = 8 casos do meio: a correta vale nos 8; cada errada falha em algum | "O pote do meio tem tampa" (e-para-no-primeiro); "Há exatamente um pote com tampa logo antes de um sem tampa", "Há dois potes com tampa", "Os três potes do meio são iguais" (sem erro) |
| p-moeda-na-fila | ME | 6 crianças, 2 frases, 1 verdade | "Com a primeira ou com a sexta criança da fila" | para a moeda em 1..=6 e as 2⁶ escolhas de frase, guarda as posições com exatamente 1 verdade: {1, 6} | "Com qualquer uma das seis" (e-para-no-primeiro); "Com a segunda ou com a quinta", "Com a terceira ou com a quarta", "Nenhum lugar: é impossível" (sem erro) |

Contas da exposição conferidas (montadas com `format!` a partir da força bruta e procuradas nas falas e no quadro):
"Bia 2, Caio 3, Davi 2, Edu 1", "só o Davi diz a verdade", "foi o Edu", "só um mente → Caio" (quadro) e os textos das
quatro frases da âncora gerados de `Frase`. O teste também confere que o caso "ilha" (Fábio e Gil) tem uma só
combinação coerente.

### Aula 2 — `tabelas-e-ordens`: "Tabelas, ordens e cores: cruzar as pistas"
- **topico:** "Lógica e dedução: tabelas de possibilidades, ordens e coloração".
- **plano:** central: com várias pessoas e várias opções, monte a tabela (pessoas nas linhas, opções nas colunas), marque
  "não" no que as pistas proíbem e use que cada linha e cada coluna têm um só "sim". Em ordens, ponha as pistas numa
  linha só, começando pelo que é certo. Difícil: usar as pistas com "não… nem…" por inteiro e lembrar que um "sim" apaga
  a linha **e** a coluna. Chave: procurar a linha ou a coluna com uma casa livre só; quando nenhuma aparece, testar um
  caso e ver se ele trava. Pré-requisito: ler "não", "nem" e "ou"; antes e depois, maior e menor; tabela de dupla entrada.
- **Revisão:** `r-casas-da-tabela` "Quatro pessoas e quatro instrumentos: quantas casas tem a tabela?" → 16;
  `r-ultima-casa` (múltipla escolha) "Numa linha, três casas têm 'não'. A quarta casa é…" → "Sim, com certeza";
  `r-mais-baixa` (múltipla escolha) "A Ana é mais alta que a Bia, e a Bia é mais alta que a Cris. Quem é a mais baixa?"
  → "A Cris".
- **Âncora:** Lia, Rui, Téo e Vera tocam instrumentos diferentes: piano, violão, flauta e bateria. (1) A Lia não toca
  piano nem bateria. (2) O Rui não toca piano nem violão. (3) O Téo não toca piano nem flauta. (4) Quem toca violão é
  uma menina. Quem toca o quê?
- **Exposição:** (1) **Tabela:** as pistas 1 a 3 põem 6 "não". A coluna do piano fica com uma casa livre: a Vera toca
  piano. Esse "sim" apaga o resto da linha da Vera. O violão fica entre a Lia e o Téo, e a pista 4 tira o Téo: a Lia
  toca violão. A flauta só pode ser do Rui, e a bateria fica para o Téo. (2) **Testar um caso:** depois do piano, a Lia
  fica entre violão e flauta. Se a Lia tocasse flauta, o Rui (flauta ou bateria) tocaria bateria e o Téo, violão; mas o
  violão é de menina, então o caso trava. Logo a Lia toca violão. **Incógnita variada (quantas respostas):** sem a pista
  4, sobram 2 distribuições (a da resposta e a do caso testado). A pista 4 é a que escolhe uma. **Segundo exemplo
  (ordem):** cinco crianças na fila do lanche. O Gil é o primeiro; o Caio está logo à frente da Duda; a Nina está atrás
  da Duda; o Hugo está atrás da Nina. Pondo numa linha: Gil, Caio, Duda, Nina, Hugo.
- **Exploração (problema novo):** Gabi, Hélio, Ivo e Júlia fazem esportes diferentes: natação, judô, vôlei e xadrez. (1)
  A Gabi não faz natação nem judô. (2) O Hélio não faz natação, vôlei nem xadrez. (3) O Ivo não faz natação nem xadrez.
  (4) A Júlia não faz judô nem vôlei. Perguntas: `ex-linha-unica` (múltipla escolha) "Só pelas pistas, quem já tem o
  esporte decidido?" → "O Hélio"; `ex-teste-de-caso` (múltipla escolha) "Se a Gabi fizesse vôlei, o que aconteceria?" →
  "O Ivo ficaria sem esporte"; `ex-quem-faz-xadrez` (múltipla escolha) → "A Gabi"; `ex-terceiro-na-corrida` (múltipla
  escolha, ordem) "Numa corrida, a Rita chegou antes da Sol, o Téo chegou logo depois da Rita e o Uri chegou depois da
  Sol. Quem chegou em terceiro?" → "A Sol".
- **Variação:**
  - `v-violao-de-menino` (múltipla escolha): a âncora com a pista 4 trocada por "quem toca violão é um menino". Quem toca
    bateria? → "O Rui" [padrao; separacao; um_problema_muitas_variacoes];
  - `v-pizza` (numérica): o desenho de uma pizza tem um círculo no meio e, em volta, um anel dividido em 5 partes. O
    círculo toca as 5 partes, e cada parte do anel toca as duas vizinhas. Partes que se tocam têm cores diferentes. Qual
    é o menor número de cores? → 4 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-vera-sem-piano` (múltipla escolha): a âncora mais a pista "a Vera não toca piano" → "Nenhum: as pistas se
    contradizem" [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-sem-pistas` (numérica): "Sem nenhuma pista, de quantos jeitos os quatro podem dividir os instrumentos?" → 24
    [caso_limite; separacao; um_problema_muitas_variacoes];
  - `v-qual-pista-falsa` (múltipla escolha): "A resposta da âncora é Lia violão, Rui flauta, Téo bateria e Vera piano.
    Qual destas frases é falsa?" → "O Téo toca flauta ou violão" [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Numa tabela com n pessoas e n opções, ao marcar um sim, quantas casas viram não?" →
    "2 × (n − 1)" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "tabela: risque os não; linha ou coluna com uma casa livre é sim" e "ordem: ponha tudo numa linha;
  confira se a resposta é única". `sv-so-duas-pistas` (numérica) "Só com as pistas 1 e 2 da âncora, quantas
  distribuições servem?" → 6.
- **Saída:** `s-bichos` (múltipla escolha): Caio, Davi e Enzo têm cachorro, gato e peixe, um bicho cada. O Caio não tem
  gato. O Davi não tem gato nem peixe. Quem tem o peixe? → "O Caio"; `s-pilha` (múltipla escolha): cinco livros
  empilhados. O branco está no topo; o azul está logo acima do verde; o vermelho está abaixo do verde; o preto está
  acima do azul. Qual livro está no meio da pilha? → "O azul"; `s-sem-morango` (numérica): Rui, Bel e Gui escolhem
  sorvetes diferentes: morango, uva e limão. A única pista é que o Rui não quer morango. Quantas distribuições servem? → 4.
- **Prática:**
  - `p-sucos` (base, múltipla escolha): Nina, Otto e Pia pediram sucos diferentes (uva, caju e manga), em copos
    diferentes (pequeno, médio e grande). O suco de caju veio no copo pequeno. O copo do Otto é maior que o da Nina. A
    Nina não pediu caju nem manga. Qual é o suco do Otto? → "Manga";
  - `p-roda` (variação, múltipla escolha): Davi, Elis, Fred, Gina e Hana estão sentados em volta de uma mesa redonda. A
    Elis está ao lado do Davi. O Fred não está ao lado da Elis nem do Davi. Quem são os vizinhos do Fred? → "A Gina e a
    Hana";
  - `p-irmaos` (extensão, numérica): as irmãs Lu, Mia e Nara ganharam 2, 3 e 4 figurinhas, nessa ordem. Cada uma tem um
    irmão: o Oto ganhou tantas quanto a irmã dele, o Pepe ganhou o triplo da irmã dele e o Quim, o dobro da irmã dele.
    O Pepe ganhou menos que o Quim. Quantas figurinhas os três irmãos ganharam juntos? → 17.
- **Erros previstos:** `e-ignora-pista-negativa` (leitura: esquece uma parte de "não… nem…" ou uma pista "não"
  inteira); `e-so-a-linha` (execução: ao marcar um sim, risca só a linha e deixa a coluna livre); `e-para-antes-da-unica`
  (verificação: acha uma distribuição que serve e não confere se há outra); `e-ordem-invertida` (conceito: troca antes e
  depois, acima e abaixo, maior e menor); `e-chute-sem-caso` (estratégia: preenche na ordem, sem testar se o resto fecha).
- **Referências** (todas na amostra de `logica-e-deducao`; lidas pelo planejador):
  - `ref-canguru-2026-e-q16` (Canguru de Matemática Brasil, Nível E, 2026, Q16; "Só a estrutura: três pessoas, três
    sabores e três quantidades, com pistas de 'não' e uma de tamanho; cruzar as duas tabelas") → `p-sucos`;
  - `ref-canguru-2026-e-q19` (Canguru de Matemática Brasil, Nível E, 2026, Q19; "Só a estrutura: cinco pessoas em roda,
    com pistas de quem está ao lado de quem; descobrir os vizinhos de uma delas") → `p-roda`;
  - `ref-obmep-2022-n1-q19` (OBMEP, Nível 1, 2022, fase 1, Q19; "Só a estrutura: três irmãs com quantidades dadas e três
    irmãos que pegam múltiplos diferentes da irmã; uma comparação entre dois irmãos decide os pares, por casos") →
    `p-irmaos`.
- **Quadro:** "Problema" (`q-ancora-1` "Lia: não piano, não bateria. Rui: não piano, não violão.", `q-ancora-2` "Téo: não
  piano, não flauta. Violão: menina.", `q-sem-pista-4` "sem a pista 4: 2 respostas", `q-exemplo-2` "fila: Gil, Caio,
  Duda, Nina, Hugo"); "Dois jeitos" (`q-tabela-1` "piano: só a Vera → Vera piano", `q-tabela-2` "violão: Lia ou Téo;
  menina → Lia", `q-tabela-3` "flauta → Rui; bateria → Téo", `q-teste` "Lia flauta → Rui bateria → Téo violão: trava");
  "Variações" (`q-var-pizza` "anel de 5 partes: 2 cores não fecham → 4 cores", `q-var-sem-piano` "Vera sem piano: ninguém
  toca piano"); "Síntese" (`q-sint-1`, `q-sint-2`). Sem `✓` nem `✗` (o teste de glifos não garante esses símbolos).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-casas-da-tabela | num | 4 × 4 | 16 | 4 · 4 | — |
| r-ultima-casa | ME | linha com 3 "não" | "Sim, com certeza" | cada linha tem exatamente 1 sim: a casa livre que sobra é o sim | "Não, com certeza", "Pode ser sim ou não", "Fica em branco", "Nenhum: a linha fica vazia" (sem erro) |
| r-mais-baixa | ME | Ana > Bia > Cris | "A Cris" | permutações de 3 com as duas pistas: uma só; a última é a Cris | "A Ana" = a mais baixa com a ordem invertida (e-ordem-invertida); "A Bia", "Não dá para saber", "Nenhum: é impossível" (sem erro) |
| ex-linha-unica | ME | pistas dos esportes | "O Hélio" | opções por pessoa depois das pistas: Gabi {vôlei, xadrez}, Hélio {judô}, Ivo {judô, vôlei}, Júlia {natação, xadrez}; só o Hélio tem 1 | "Nenhum: todos têm duas opções" = sem a parte "vôlei nem xadrez" da pista 2, o Hélio fica com 3 opções (e-ignora-pista-negativa); "A Gabi", "O Ivo", "A Júlia" (sem erro) |
| ex-teste-de-caso | ME | Gabi = vôlei | "O Ivo ficaria sem esporte" | com Hélio = judô e Gabi = vôlei, as opções do Ivo ficam vazias; as da Júlia não | "Nada: a Gabi pode fazer vôlei" (e-chute-sem-caso); "A Júlia ficaria sem esporte", "O Hélio ficaria sem esporte", "Dois fariam xadrez" (sem erro) |
| ex-quem-faz-xadrez | ME | pistas dos esportes | "A Gabi" | 24 permutações: só (Gabi xadrez, Hélio judô, Ivo vôlei, Júlia natação) | "A Júlia", "O Ivo", "O Hélio", "Nenhum: ninguém pode" (sem erro) |
| ex-terceiro-na-corrida | ME | Rita < Sol; Téo = Rita + 1; Uri > Sol | "A Sol" | 24 permutações: só Rita, Téo, Sol, Uri | "O Téo" = 3º com as relações invertidas (Uri, Sol, Téo, Rita) (e-ordem-invertida); "A Rita", "O Uri", "Não dá para saber" (sem erro) |
| v-violao-de-menino | ME | pistas 1 a 3 + "violão é de menino" | "O Rui" | só (Lia flauta, Rui bateria, Téo violão, Vera piano) | "O Téo" (resposta da âncora, sem erro); "A Lia", "A Vera", "Nenhum: as pistas se contradizem" (sem erro) |
| v-pizza | num | centro + anel de 5 | 4 | menor k tal que existe coloração de 6 regiões com k cores (força bruta em kⁿ); k = 3 falha e k = 4 serve | 3 = alterna duas cores no anel (e-chute-sem-caso) |
| v-vera-sem-piano | ME | pistas 1 a 4 + "Vera não piano" | "Nenhum: as pistas se contradizem" | 0 distribuições; cada alternativa com nome viola uma pista | "A Lia toca piano" = sem a parte "piano" da pista 1 a distribuição fecha com a Lia no piano (e-ignora-pista-negativa); "O Rui toca piano", "O Téo toca piano", "A Vera toca violão" (sem erro) |
| v-sem-pistas | num | 4 pessoas, 4 instrumentos | 24 | conta as permutações | 256 = 4⁴, cada pessoa escolhe sem apagar a coluna (e-so-a-linha) |
| v-qual-pista-falsa | ME | resposta da âncora | "O Téo toca flauta ou violão" | avalia cada frase na resposta: só ela é falsa | "O Rui não toca bateria", "A Lia não toca flauta", "Quem toca piano é menina", "A Vera não toca violão" (verdadeiras, sem erro) |
| v-regra | ME | tabela n × n | "2 × (n − 1)" | para n de 2 a 8, marca (0, 0) e conta as casas da mesma linha ou coluna; cada errada falha em algum n | "n − 1" (e-so-a-linha); "2 × n", "n × n − 1", "n" (sem erro) |
| sv-so-duas-pistas | num | só pistas 1 e 2 | 6 | enumeração | 1 = parar na 1ª que serve (e-para-antes-da-unica) |
| s-bichos | ME | Caio ≠ gato; Davi ∉ {gato, peixe} | "O Caio" | 6 permutações: uma só (Caio peixe, Davi cachorro, Enzo gato) | "O Davi" = sem o "nem peixe" ele pode ter o peixe (e-ignora-pista-negativa); "O Enzo", "Nenhum: as pistas se contradizem", "Não dá para saber" (sem erro) |
| s-pilha | ME | topo = branco; azul logo acima do verde; vermelho abaixo do verde; preto acima do azul | "O azul" | 120 permutações: só branco, preto, azul, verde, vermelho | "O verde" = meio com acima e abaixo trocados (branco, vermelho, verde, azul, preto) (e-ordem-invertida); "O preto", "O vermelho", "O branco" (sem erro) |
| s-sem-morango | num | 3 sorvetes, Rui ≠ morango | 4 | conta as 6 permutações com a pista | 6 = sem a pista (e-ignora-pista-negativa) |
| p-sucos | ME | caju no pequeno; Otto > Nina; Nina ∉ {caju, manga} | "Manga" | 3! × 3! = 36 combinações: uma só (Nina uva médio, Otto manga grande, Pia caju pequeno) | "Uva" = sem "nem manga" o Otto pode ter uva (e-ignora-pista-negativa); "Caju" = com "maior" lido como "menor" o Otto pode ter caju (e-ordem-invertida); "Nenhum: as pistas se contradizem", "Não dá para saber" (sem erro) |
| p-roda | ME | 5 em roda; Elis ao lado de Davi; Fred longe de Elis e Davi | "A Gina e a Hana" | 120 permutações em roda: em todas as válidas os vizinhos do Fred são {Gina, Hana}; cada outro par falha | "O Davi e a Elis", "A Elis e a Gina", "O Davi e a Hana", "Não dá para saber" (sem erro) |
| p-irmaos | num | irmãs 2, 3, 4; Oto × 1, Pepe × 3, Quim × 2; Pepe < Quim | 17 | 6 permutações de quem é irmã de quem: só (Oto–Mia, Pepe–Lu, Quim–Nara) cumpre 3b < 2c; total 3 + 6 + 8 | 19 = pares na ordem dada (2 + 9 + 8), sem testar a pista (e-chute-sem-caso) |

Contas da exposição conferidas: "6" (casas "não" das pistas 1 a 3), "Vera" como única casa livre da coluna do piano
(calculado), "2" distribuições sem a pista 4 (enumerado), a ordem "Gil, Caio, Duda, Nina, Hugo" (enumerada, única) e as
quatro pistas da âncora geradas dos mesmos dados que a enumeração usa.

## Paralelismo
Este bloco roda **em paralelo com o bloco 3** (`aulas-problemas-tipo-1`), cada um no seu worktree, criados depois do
merge de `feat/aulas-numeros` (e da feature de infraestrutura do passo 0, se ela for necessária):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-logica` / `feat/aulas-logica` | `aulas/verdade-e-mentira.json`, `aulas/tabelas-e-ordens.json`, `curriculo/mapa-curricular.json` (só o objeto do tópico `logica-e-deducao`), `crates/olimpic-core/tests/aulas_logica/main.rs`, `crates/olimpic-core/tests/aulas_logica/verdade_e_mentira.rs`, `crates/olimpic-core/tests/aulas_logica/tabelas_e_ordens.rs` |
| `../Olimpic-wt/aulas-problemas-tipo-1` / `feat/aulas-problemas-tipo-1` | `aulas/soma-e-diferenca.json`, `aulas/plantio-de-arvores.json`, `curriculo/mapa-curricular.json` (só os objetos `soma-e-diferenca` e `plantio-de-arvores`), `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_1/soma_e_diferenca.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_1/plantio_de_arvores.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`, que os dois editam em trechos afastados.
No `main` de hoje, o tópico `logica-e-deducao` está na linha 219 e os tópicos do bloco 3, nas linhas 49 e 72 (o bloco 1
desloca tudo umas 6 linhas). Há mais de 140 linhas intactas entre os trechos, e o git junta os dois lados sozinho
(`aulas-lotes.md`, "Arquivos que cada bloco toca"). Nenhum dos dois reformata o arquivo.

Dentro do bloco, os passos 1 e 2 são **sequenciais** no mesmo worktree, porque os dois mexem no `main.rs` e no mesmo
objeto do mapa.

## Ordem de merge
feat/aulas-numeros (já mergeado) → [aulas-infra-permutacoes, se o passo 0 pedir] → **feat/aulas-logica** →
feat/aulas-problemas-tipo-1

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 7 linhas `ok:` (as 5 do `main` + `tabelas-e-ordens`
      e `verdade-e-mentira`), as 2 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_logica` → 10 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 7 aulas.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (mapa e aulas batem).
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 7 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 2. Lógica e dedução (\`aulas-logica\`) | 2 | 2 | \`verdade-e-mentira\`, \`tabelas-e-ordens\` |` e
      `| **Total** | 50 | 7 | |`.
- [ ] `git diff --stat main...feat/aulas-logica` → só os 6 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-logica -- curriculo/mapa-curricular.json` → só linhas acrescentadas no objeto
      `logica-e-deducao` (4 linhas: a vírgula e a lista `aulas`).
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 2 tabelas de contas; abre as 6 questões citadas e confirma a
      estrutura das `observacao`; compara `p-sucos` com o Canguru 2026 Q16 e `p-moeda-na-fila` com a OBMEP 2025 F1 Q20
      (contexto e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O modelo da frase no teste diz outra coisa que o texto (ex.: "O Caio está mentindo" lido como "foi o Caio") | média | Decisão 3: o texto da frase é gerado do mesmo `Frase` usado na força bruta e conferido no enunciado |
| Puzzle com mais de uma resposta (pista redundante ou faltando) | média | Toda resposta sai de enumeração completa com `assert_eq!(solucoes.len(), 1)`; o planejador já conferiu cada puzzle por força bruta (a pista "Vera não toca flauta nem bateria" foi tirada da âncora por ser redundante) |
| Duplicar um gerador de permutações do bloco 1 | média | Passo 0 (extrair antes, numa feature sozinha) |
| Voz lê mal nomes ou ordinais ("1ª") | baixa | Ordinais por extenso; nomes comuns; o teste genérico acusa siglas e letras soltas |
| Quadro com linha longa demais | média | Os testes de tela pegam; encurtar o texto sem mudar o dado |
| Enunciado parecido demais com a questão real | baixa | Contexto e números trocados (Q16: sorvete → suco, bolas → copos, outra forma de pista; Q20: 5 → 6 pessoas, prêmio → moeda); o crítico compara |
| Conflito no JSON do mapa com o bloco 3 | baixa | Trechos afastados, edição à mão, merge na ordem acima |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A regra de contagens narradas sem ambiguidade (`metodos-antes-das-questoes` D9) vale
para as falas: diga "depois de testar os 4 casos", e não "na linha 4".
