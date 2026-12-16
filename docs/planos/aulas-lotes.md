# Plano: aulas-lotes (procedimento comum do item 11)

**Item do roadmap:** 11 — Geração das aulas em lotes (autonomia aprovada no item 9): uma feature por bloco do mapa,
cada aula no formato do item 5, criticada pela rubrica `conteudo`.
**Tipo de entrega:** conteudo (cada bloco; o bloco 1 também é `codigo`, porque cria as ferramentas de teste comuns)
**Data:** 2026-12-06

Este arquivo **não é uma feature**. Ele guarda o que vale para os 15 blocos e evita repetir isso em 15 planos. Cada
bloco tem o seu plano, `docs/planos/aulas-<bloco>.md`, que cita este procedimento e traz só o que é próprio do bloco:
as aulas, as contas e as referências. O primeiro é `docs/planos/aulas-numeros.md` (bloco 1), que também cria as
ferramentas usadas pelos outros blocos.

## Objetivo
Escrever as 49 aulas que faltam (50 previstas, menos a piloto) num padrão único, verificável por teste, e com blocos que
podem rodar dois a dois em worktrees separados sem conflito de merge.

## Fora do escopo (do item 11 inteiro)
- **Escolher qual aula a sala dá.** `catalogo::AULA_EM_USO_JSON` continua sendo a piloto, e nenhum bloco muda
  `crates/olimpic-core/src/catalogo.rs` (só o bloco 1 acrescenta uma constante de caminho, ver abaixo) nem o app.
  A seleção da aula e a sequência pelo mapa ficam para o **item 13 (trilha)**. O item 11 só **produz e valida** as aulas.
  Até lá, uma aula nova só "aparece" nos testes: o core percorre todas e o app desenha cada uma em tela de teste.
- Banco de problemas e simulados (item 12).
- Mudar o formato da aula ou o validador (as 33 regras). Se um bloco precisar disso, ele para, e a mudança vira uma
  feature à parte, sozinha (ver "Mudança de infraestrutura").
- Reescrever a aula piloto. Ela só muda no bloco 1, e apenas no teste (a refatoração para os auxiliares comuns).

## Blocos e features
A fonte é a tabela "(d) Ordem de ensino e blocos" de `docs/mapa-curricular.md` (ou `blocos[]` de
`curriculo/mapa-curricular.json`). Feature = id do bloco. Aulas do bloco = tópicos do bloco, **na ordem**, com
`aulas_previstas` aulas cada.

| # | Feature | Tópicos | Aulas novas |
|---|---|---|---|
| 1 | `aulas-numeros` | operacoes-e-calculo-esperto (2), sistema-decimal-e-algarismos (2) | 4 |
| 2 | `aulas-logica` | logica-e-deducao (2) | 2 |
| 3 | `aulas-problemas-tipo-1` | soma-e-diferenca (1), galinhas-e-coelhos (feita), plantio-de-arvores (1) | 2 |
| 4 | `aulas-padroes-e-equacoes` | padroes-e-sequencias (1), equacoes-e-balancas (2), de-tras-para-frente (1) | 4 |
| 5 | `aulas-divisibilidade` | multiplos-e-divisores (2), primos-e-fatoracao (1), paridade (1) | 4 |
| 6 | `aulas-restos-e-medidas` | mmc-e-mdc (1), divisao-e-restos (2), medidas-tempo-e-dinheiro (1) | 4 |
| 7 | `aulas-contagem-1` | contagem-por-listagem (2), principio-multiplicativo (2) | 4 |
| 8 | `aulas-contagem-2` | contagem-por-casos-e-conjuntos (1), torneios-e-pontuacao (1), casa-dos-pombos (1) | 3 |
| 9 | `aulas-estrategias` | jogos-e-estrategias (1), maximos-e-minimos (1) | 2 |
| 10 | `aulas-geometria-1` | figuras-e-angulos (2), perimetro-e-area (1) | 3 |
| 11 | `aulas-geometria-2` | quebra-cabecas-visuais (2), simetria-e-transformacoes (1) | 3 |
| 12 | `aulas-geometria-3` | areas-por-decomposicao (2), visao-espacial (2) | 4 |
| 13 | `aulas-fracoes` | fracoes (2), decimais (1), porcentagem (1) | 4 |
| 14 | `aulas-proporcao` | razao-e-proporcao (2), tabelas-graficos-e-media (1), soma-e-razao (1) | 4 |
| 15 | `aulas-problemas-tipo-2` | idades (1), encontro-e-perseguicao (1) | 2 |

Total: 49 aulas novas. No bloco 3, a piloto continua sendo testada por `tests/aula_piloto.rs`, e a pasta do bloco cobre
só as 2 aulas novas. Antes de executar um bloco, o planejador escreve o plano dele a partir deste procedimento. O
orquestrador registra **cada bloco** no `FEITO.md` (linha "11 — bloco N"). O item 11 sai do `ROADMAP.md` só depois do
bloco 15. Sugestão ao orquestrador: na linha do item 11 do ROADMAP, manter a lista dos blocos que faltam.

## Arquivos que cada bloco toca (e por que dois blocos não conflitam)

Notação: `<b>` é o id do bloco sem o prefixo `aulas-` (`numeros`, `problemas-tipo-1`) e `<b_>` é o mesmo com `_` no
lugar de `-` (`numeros`, `problemas_tipo_1`). Feature e branch: `aulas-<b>`; pasta e binário de teste: `aulas_<b_>`.

Depois do merge do bloco 1, um bloco `aulas-<b>` toca **só**:

| Arquivo | O que muda | Por que não conflita |
|---|---|---|
| `aulas/<id>.json` (um por aula) | arquivo novo | o id é único no curso |
| `curriculo/mapa-curricular.json` | só o campo `aulas` dos **tópicos do próprio bloco**, editado à mão e sem reformatar o arquivo | cada tópico é um objeto separado, com ao menos 6 linhas intactas entre os de blocos diferentes, e o git junta os dois lados sozinho |
| `crates/olimpic-core/tests/aulas_<b_>/main.rs` e `crates/olimpic-core/tests/aulas_<b_>/<aula>.rs` | pasta nova, um binário de teste por bloco | a pasta é do bloco (ex.: `aulas_numeros`, `aulas_problemas_tipo_1`) |

**Nenhum outro arquivo.** Em particular, os blocos **não** mexem em: `docs/mapa-curricular.md`,
`crates/olimpic-core/tests/comum/`, `crates/olimpic-core/tests/aulas_do_curso.rs`, `crates/olimpic-core/tests/aula_piloto.rs`,
`aulas/LEIA-ME.md`, `crates/olimpic-core/src/**`, `crates/olimpic-app/**`, `ROADMAP.md` e `FEITO.md`.
`git diff --stat main...feat/aulas-<b>` tem de listar só os caminhos da tabela. Isso faz parte do aceite.

**"Aulas feitas" sem conflito.** Hoje as tabelas (a) e (d) do doc gerado têm a coluna "Aulas feitas", e a linha
"**Total**" da tabela (d) muda a cada aula nova. Dois blocos em paralelo teriam conflito certo nessa linha e nas linhas
vizinhas da tabela (a). O bloco 1 resolve isso assim:
- **Tira** a coluna "Aulas feitas" das tabelas (a) e (d) do bloco gerado. O doc só muda quando mudam tópicos, pesos ou
  blocos, e não quando chega uma aula.
- O que conta como feito continua **derivado**, sem número escrito à mão: é `topicos[].aulas` do JSON, conferido contra os
  arquivos de `aulas/` pelo teste `aulas_do_repositorio_estao_no_mapa`. Ele aparece por
  `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` (tabela por bloco: previstas, feitas e ids).
- O orquestrador copia o total do `--progresso` para a linha do bloco no `FEITO.md`.

Alternativa sem mudar código: manter a coluna e rodar os blocos **em sequência**. É mais lenta (15 blocos um a um), e
por isso não foi escolhida.

## Paralelismo e ordem
- **Bloco 1 sozinho e primeiro.** Ele cria os auxiliares de teste e o teste genérico, e os outros blocos dependem disso.
- Depois, até **2 blocos ao mesmo tempo** (limite de 2 agentes pesados do `CLAUDE.md`), um worktree cada
  (`scripts/wt.sh new aulas-<b>`). Pares sugeridos, na ordem do mapa: (2, 3), (4, 5), (6, 7), (8, 9), (10, 11), (12, 13),
  (14, 15).
- **Merge sequencial, em ordem crescente de bloco** (`feat/aulas-logica` → `feat/aulas-problemas-tipo-1` → ...). O 2º
  merge de um par não deve conflitar. Se conflitar no JSON do mapa, alguém reformatou o arquivo: o executor do 2º bloco
  refaz a edição à mão sobre o `main` (`git merge main` no worktree e resolve mantendo as duas listas `aulas`).
- **Mudança de infraestrutura** (auxiliar novo em `tests/comum/aulas.rs`, glifo novo em `fontes.rs`, leitura nova em
  `voz.rs`, regra do validador): nunca dentro de um bloco que roda em paralelo. Se o bloco precisar dela, o executor
  para e devolve ao orquestrador. A mudança vira uma feature pequena e sozinha (ex.: `aulas-infra-fracoes`), e os blocos
  só seguem depois do merge dela. Um auxiliar usado por **um** bloco fica no `main.rs` desse bloco. Quando um segundo
  bloco precisar do mesmo auxiliar, ele é extraído para `comum/aulas.rs` numa feature sozinha (regra "segunda vez →
  extrair").

## O que toda aula precisa ter

### Formato (item 5, validado pelas 33 regras)
O doc de `crates/olimpic-core/src/aula/mod.rs` e a fixture `crates/olimpic-core/tests/fixtures/aulas/minima.json`. A
aula é um JSON em `aulas/<id>.json`, com `id` igual ao nome do arquivo, em kebab-case e único no curso.

### Estrutura padrão (metodologia 4.2, 2.2, 2.4, 6.3, e as lições da piloto)

| Etapa | Minutos | Conteúdo |
|---|---|---|
| revisão | 4 (3–5) | 3 perguntas de **cálculo mental** que são exatamente as peças da exposição (na piloto: 35 × 2, 35 × 4, 94 ÷ 2). Não resolvem a âncora. Uma fala final diz para que servem |
| âncora | 3 (3–5) | **Sem pergunta.** Escreve o problema no quadro, diz que vai resolvê-lo de N jeitos e que o aluno responde depois |
| exploração | 12 (10–12) | **Exposição primeiro:** cada método resolvido no problema-âncora, com um `escrever` por método (一题多解); a **incógnita variada** (achar a outra quantidade, o caminho inverso ou o outro extremo); um **segundo exemplo** resolvido. **Só depois**, 3 ou 4 perguntas de `verificacao` num problema novo, de preferência uma por método. Nenhum `escrever` depois da 1ª pergunta |
| variação | 12 (10–12) | **4 a 6 itens** (`variacao`), cada um com `funcao`, `muda` e `permanece`; cobrindo `nao_padrao`, `contraexemplo` ou `impossibilidade`, `caso_limite`, `inversao` e `generalizacao`, terminando em `generalizacao`. Os 8 itens são exceção só da piloto |
| síntese | 3 (2–3) | 2 ou 3 falas de resumo (método e cuidados), 2 `escrever` e 1 pergunta de `verificacao` |
| prática individual | 8 (5–8) | 3 de `saida` (vale a 1ª tentativa) e 3 de `pratica` (`base`, `variacao` e `extensao`), cada uma com `referencia` a uma questão real |

Soma padrão: 42 min. Total típico: 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática).

**Plano (`plano`)**: o ponto central cabe numa frase; o ponto difícil diz onde o aluno tropeça; o ponto-chave diz a ideia
que destrava; o pré-requisito diz o que a revisão recupera.

**Erros previstos**: de 3 a 5, cada um com `tipo`, `descricao` (o erro, com um número concreto), `origem` (por que
acontece) e `reacao`. A `reacao` é **fala do professor** ao aluno ("Você multiplicou só o 20. ..."), com até 100
caracteres. Cada erro é apontado por ao menos uma alternativa ou valor numérico de erro, com valor **recalculado** pelo
teste a partir de uma regra de origem.

**Explicação** de cada pergunta: cita a resposta e o caminho e serve para reler no caderno de erros dias depois.

**Ids de pergunta**: `r-…` (revisão), `ex-…` (exploração), `v-…` (variação), `sv-…` (síntese), `s-…` (saída), `p-…`
(prática). Se o enunciado ou o gabarito de uma pergunta mudar depois do merge, ela ganha id novo (`aulas/LEIA-ME.md`,
"Perguntas").

### Falas, voz e legenda (lições 8a, 8b e da piloto)
- Toda `fala` e toda `reacao` têm **até 100 caracteres** (`voz::MAX_CARACTERES_TRECHO`), são escritas **como se fala** e
  se dirigem a **você**.
- Unidades por extenso ("reais", "metros"). Símbolos que a voz lê: `× ÷ − = + < > ≤ ≥ ≠ → ≈ ² ³ %`, `1/2`,
  parênteses, `R$ 3,00`, `1.500`. No quadro, prefira os glifos que a piloto já usa (`→ × ÷ ≠ ≤ ≥ − √`). Um símbolo
  novo só entra se `fontes_tem_glifo_de_todo_texto_das_aulas` passar.
- **Letras que valem algarismos**: só consoantes (B, C, D, F, G, M, N, P...), nunca vogais, porque "A", "E" e "O" são
  lidas como palavras. Nos textos falados (falas e enunciados), cada letra fica **separada por espaço** dos vizinhos:
  "B C + C B = D B D", "4 B + C 6 = 103". Assim a voz lê "bê cê mais cê bê". No quadro, que não é falado, vale a forma
  compacta "BC + CB = DBD". Siglas maiúsculas permitidas na voz: OBMEP, OBM e OPM.
- **Nada de marcador de espaço vazio** (`□`, `?`, `_`) nos textos falados: use letra, ou diga em palavras.
- Contagens narradas sem ambiguidade: "depois de 8 trocas", e não "na linha 8" quando a linha inicial conta como 0
  (ressalva D9 da piloto).
- O que a legenda mostra (falas, reações, "Isso mesmo! + explicação") tem de caber na faixa. O teste de tela confere
  isso em todas as aulas. Na menor tela só o "Isso mesmo!..." pode cortar, porque o painel mostra a explicação inteira.
- O aluno tem o **quadro de rascunho** (8c). Uma fala pode mandar "arme a conta no rascunho".

### Números nas respostas
- `Numero::ler` lê `1.200` como 1,2 (o ponto é decimal na entrada do aluno). Por isso **resposta numérica só com valor
  absoluto menor que 1000**. Resultado de 1000 para cima vai em **múltipla escolha**, com o milhar escrito com ponto
  (`1.075`). O auxiliar `numero_do_texto` dos testes lê esse ponto como milhar.
- Decimais com vírgula (`4,5`). Frações como `3/4`.
- Múltipla escolha: 5 alternativas; nenhuma alternativa errada pode dizer o mesmo número da correta; problema sem
  solução tem a correta começando por "Nenhum".

### Contas conferidas por teste (lição da piloto, sem copiar o teste)
Toda aula tem um módulo de teste em `crates/olimpic-core/tests/aulas_<b_>/<aula>.rs`, que usa os auxiliares de
`crates/olimpic-core/tests/comum/aulas.rs` (criados no bloco 1). O módulo:
1. guarda uma tabela `CASOS` com os **dados** de cada pergunta (nunca a resposta copiada do JSON);
2. **recalcula** cada gabarito em Rust, por enumeração ou força bruta sempre que der, e por um segundo caminho (fórmula
   ou método da aula) quando houver, e confere os dois;
3. confere que **toda alternativa errada falha** na conta e que **todo valor ligado a um erro previsto** sai da regra
   de origem daquele erro;
4. confere que **toda pergunta** da aula está na tabela (`confere_cobertura`);
5. confere as **contas da exposição**: cada trecho numérico das falas e de cada entrada do quadro é montado com
   `format!` a partir dos dados, e tem de estar no texto;
6. confere a **sequência de variação** (categorias, padrão de Marton e formato de cada item);
7. confere as contagens (perguntas por uso, número de erros previstos, de referências e de regiões do quadro).

O **teste genérico** `crates/olimpic-core/tests/aulas_do_curso.rs` (bloco 1) roda sobre **todas** as aulas de
`aulas/`, sem nada a acrescentar por aula: nome do arquivo, faixas de minutos, âncora sem pergunta, exposição antes
das perguntas, falas curtas, voz sem símbolo cru, letras e siglas, gabaritos coerentes, respostas numéricas abaixo de
1000, referências e tamanho da variação. Os testes de tela do app (bloco 1) desenham cada aula e conferem a legenda, o
quadro final e os glifos.

## Referências (como escolher e citar)
1. Abra a tabela "(e) Questões da amostra por tópico" de `docs/mapa-curricular.md` no tópico da aula. Ela dá prova, ano,
   fase e número. **Ao menos uma referência de cada aula é uma questão dessa lista** (o teste genérico confere). Nos
   tópicos sem amostra (`casa-dos-pombos`, `idades`, `encontro-e-perseguicao`), a evidência do tópico vale.
2. **Leia a questão real** antes de citá-la:
   - OBMEP, OBM e OPM: o PDF está em `onde` da fonte, em `curriculo/mapa-curricular.json`. A OBMEP fica no Google
     Drive: `curl -sSL -o <pasta temporária>/oAAAA.pdf "https://drive.google.com/uc?export=download&id=<id do onde>"`.
     A OPM tem 3 níveis no PDF: use só o bloco "Nível α (6º e 7º anos)".
   - Canguru: arquivos do usuário em **`/mnt/c/Olimpic/provas/`** (caminho absoluto, fora do git; **o worktree não tem
     essa pasta**): 2022 `Prova+Nível+E+2022.pdf`, 2023 `Prova+Nível+E+2023.pdf`, 2024 `ProvaE_PT.pdf`, 2025
     `02_Nivel_E_CANGURU2025_PROVA_PORT.pdf` (texto em curvas: leia como imagem), 2026
     `F_02_Nivel_E_CANGURU2026_PROVA_PORT.pdf`.
   - Texto: `pdftotext -layout "<pdf>" <pasta temporária>/x.txt`. Imagem de uma página:
     `pdftoppm -r 90 -png -f N -l N "<pdf>" <pasta temporária>/p`. Nenhum PDF entra no repositório.
3. Cite em `referencias[]`: `prova` com o nome exato da prova-alvo (`OBMEP`, `Canguru de Matemática Brasil`, `OBM`,
   `OPM`), o `nivel` dela (`Nível 1`, `Nível E`, `Nível 1`, `Categoria do 6º ano`), `ano`, `fase` (só OBMEP) e `questao`
   (sempre). A `observacao` **começa com "Só a estrutura:"** e descreve a estrutura, nunca o enunciado.
4. **Nada de copiar.** O problema da aula muda o contexto **e** os números da questão real. Exemplo: a OBMEP 2023 F1 Q14
   usa 12 meses com 2 a 6 aniversariantes; a aula do bloco 1 usa 10 caixas com 3 a 8 bombons.
5. Toda referência é usada por uma pergunta (regra `referencia-sem-uso`), em geral as 3 de `pratica`.

## Marcar a aula no mapa
No mesmo commit da aula, acrescente o id em `topicos[].aulas` do tópico dela, em `curriculo/mapa-curricular.json`,
**na ordem de ensino**. Edite à mão: não reformate nem reserialize o arquivo. O teste `aulas_do_repositorio_estao_no_mapa`
falha se a aula existe sem estar no mapa, ou o contrário. Depois do bloco 1, **não** se regenera o doc do mapa: ele não
tem mais a coluna de aulas feitas. Para ver o progresso:
`source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso`.

## Modelo do plano de um bloco (`docs/planos/aulas-<b>.md`)
Cabeçalho do formato do planejador; "Procedimento: `docs/planos/aulas-lotes.md`". Para cada aula: id, título, tópico,
plano (os 4 pontos), revisão, âncora, métodos da exposição (com os números), segundo exemplo, perguntas da exploração,
variação (categoria, padrão, formato), síntese, saída, prática, erros previstos (id, tipo, valores) e referências
(questão real e estrutura). Depois, a **tabela de contas conferidas** (pergunta → dados → resposta → como o teste
recalcula → distratores e origens), a lista de arquivos (só a da tabela acima) e o aceite.

## Aceite padrão de um bloco
Todos os comandos rodam no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → uma linha `ok:` por aula de `aulas/` (as anteriores +
      as do bloco), saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_<b_>` → passa. Cada aula tem os testes de gabaritos, erros, exposição,
      variação e contagens.
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa, com as aulas novas incluídas.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa (aulas e mapa batem).
- [ ] `cargo test -p olimpic-app` → passa (legenda, quadro final e glifos de cada aula).
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → a linha do bloco mostra feitas = previstas.
- [ ] `git diff --stat main...feat/aulas-<b>` → só `aulas/<ids>.json`, `curriculo/mapa-curricular.json` e
      `crates/olimpic-core/tests/aulas_<b_>/`.
- [ ] `bash scripts/check.sh` passa (o portão completo roda na etapa 4).
- [ ] Crítico (`conteudo`): confere cada conta da tabela do plano, abre cada questão citada e confirma que a estrutura
      bate com a `observacao` e que o enunciado não foi copiado.

## Riscos comuns e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Referência errada (questão que não é aquela, ou estrutura mal descrita) | média | Ler o PDF (passo 2 das referências); o teste confere que a questão está na amostra do tópico; o crítico abre a questão |
| Enunciado parecido demais com a prova | média | Trocar contexto e números (regra 4); o crítico compara |
| Conta errada na exposição ou num distrator | média | Teste do bloco recalcula tudo dos dados; força bruta sempre que der |
| Voz lê mal letras e siglas | média | Regra das consoantes separadas; o teste genérico acusa sigla e letra colada a dígito |
| Conflito no JSON do mapa entre blocos paralelos | baixa | Só o `aulas` dos próprios tópicos, editado à mão; merge em ordem |
| Bloco precisa de infraestrutura nova | baixa | O executor para; a mudança vira uma feature sozinha antes do bloco |
| Testes de tela ficam lentos com 50 aulas | baixa | 3 resoluções por aula; se passar de 2 min, o orquestrador abre ressalva para amostrar |

## Ressalvas pendentes afetadas
- `metodos-antes-das-questoes` D10 (literais na revisão de `aula_piloto.rs`): resolvida no bloco 1, que refatora esse
  teste.
- `metodos-antes-das-questoes` D9 ("Na linha 8"): fica aberta, porque mexe no texto da piloto. A regra "contagens narradas sem
  ambiguidade" evita repetir o defeito nas aulas novas.
- `fala-fluida` D7 e D8 (voz): nenhum bloco mexe em `voz.rs`. As regras de escrita (consoantes separadas, sem `-x²`)
  contornam os casos.

## Lições dos críticos (valem para todos os blocos)

- **Reação de erro previsto genérica:** a `reacao` é falada em **toda** pergunta ligada àquele erro. Não cite objeto,
  número nem cor da âncora; escreva a orientação que vale em todas as perguntas ligadas (blocos 3 e 4).
- **Problemas originais de verdade:** mudar só os números de uma questão oficial não basta; mude a disposição, a
  sequência ou o contexto, mantendo o método (bloco 4).
- **Gabarito diferente dos dados** do enunciado (quem copia um dado não pode acertar por acaso).
- **Explicação começa pelo texto da alternativa correta**, sem maiúscula no meio da frase.
- **Segundo caminho derivado do método**, nunca a mesma conta do valor nem número digitado; conferências que dependem
  dos dados (blocos 2 e 4).
- **Frases citadas entre aspas**; alternativas próprias, sem espelhar a lista oficial (bloco 2).
- **Blocos paralelos não alteram `tests/comum/`**: auxiliar novo fica no `main.rs` do bloco; o orquestrador extrai
  depois numa feature de infraestrutura (bloco 2).
- **Fala de transição não entrega a resposta** do item seguinte: diga o que muda, não o resultado (bloco 5).
- **Antes do commit, percorra cada erro previsto e leia a reação contra CADA pergunta ligada** a ele; onde não servir,
  reescreva ou tire a ligação. Foi o defeito mais comum dos blocos 3, 4 e 5.
- (blocos 6 e 7) Auxiliar que já existe no `main.rs` de **outro** bloco não se copia: o executor importa de `comum::aulas`
  se já estiver lá; senão, relata ao orquestrador, que extrai numa feature de infraestrutura sozinha. Dentro do bloco,
  fecho/função repetida em dois módulos vai para o `main.rs` do bloco.
- (blocos 6 e 7) Toda mudança de número, pergunta ou id em relação ao plano é listada no corpo do commit: valor antigo,
  novo e motivo.
- (blocos 6 e 7) Mudar contexto **e** disposição: manter personagem, objeto, ordem das frases ou alternativas oficiais
  com outros números ainda é cópia.
- (blocos 8 e 9) Pergunta derivada de questão oficial não reaproveita os **números** dela (ex.: mesma soma de pontos do
  torneio oficial). Múltipla escolha com a mesma lista de afirmações da oficial é cópia, mesmo com outros números.
- (blocos 8 e 9) A `observacao` da referência descreve a estrutura que a prática **de fato** aproveita, não a da questão
  oficial inteira.
- (blocos 8 e 9) O erro ligado a um valor é o raciocínio que **produz** aquele valor (o teste o calcula pela regra
  daquele erro); valores de erro nunca digitados.
- (blocos 8 e 9) Uma palavra, um sentido na aula (ex.: "gaveta" do princípio × gaveta de meias). Números são
  masculinos: "esses números aparecem", não "elas".
- (blocos 8 e 9) `comum::aulas` já tem `ItemSemSolucao`, `confere_sem_solucao`, `erros_dos_itens_sem_solucao` e
  `numero_de`: importar, nunca recriar.
