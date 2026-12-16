# Plano: metodos-antes-das-questoes

**Item do roadmap:** 8b — Explicar os métodos antes das questões (pedido do usuário, 2026-12-06). Na aula piloto, antes
de qualquer pergunta ao aluno, o professor explica cada um dos métodos de resolução (tabela, suposição, metade das
patas de Sunzi e álgebra simples) com exemplos resolvidos na lousa. Os exemplos variam a incógnita: descobrir primeiro
os coelhos e depois as galinhas, e o contrário, supondo todos galinhas e supondo todos coelhos. Os vários métodos são
aplicados ao mesmo problema, para comparar. Só depois vêm as perguntas.
**Tipo de entrega:** conteudo (+ codigo: o validador muda em duas regras, sem regra nova)   **Data:** 2026-12-06

Pedido literal do usuário: *"Quanto a questão das galinhas e coelhos gostaria que antes das questões fosse explicado
os vários métodos de resolver e inclusive com exemplos e mudando as variáveis tipo descobrir a quantidade de coelhos e
depois de galinhas e aplicando os vários métodos para resolver."*

> **Coordenação com 8a e 8c.** Este item roda **depois** do 8a (`fala-fluida`), que mexe na voz e no motor e pode
> reescrever falas do JSON, e **antes** do 8c (quadro de rascunho, só UI). Este plano foi escrito sobre o JSON do
> `main` em 2026-12-06 (commit `2ffd591`). O executor tem de partir do `main` **depois do merge do 8a**
> (`grep -n fala-fluida FEITO.md` precisa achar a linha). Antes de escrever, ele lê `docs/planos/fala-fluida.md` e
> `git log -p -- aulas/galinhas-e-coelhos.json`, e segue três regras:
> 1. As falas das etapas que este plano **não** reescreve (variação, prática e as falas da síntese marcadas
>    "mantida") ficam **como o 8a as deixou**.
> 2. As falas novas deste plano seguem as convenções que o 8a tiver criado: como escrever números, símbolos e termos
>    como "2c" para a voz, o tamanho máximo e o tom de conversa. Os textos abaixo são o conteúdo e os números. A
>    redação pode ser ajustada a essas convenções, mas nenhum número muda.
> 3. Todo teste que o 8a criou sobre falas da aula em uso continua passando.
>
> Se o 8a mudou alguma regra que contradiga este plano (por exemplo, um limite de caracteres menor), vale a regra do
> 8a, e o executor registra a adaptação no commit.

## Objetivo
Na aula piloto, o professor apresenta o problema de Sunzi (35 cabeças, 94 patas) **sem perguntar nada**. Em seguida
resolve esse problema na lousa pelos 4 métodos em dois sentidos: 4 caminhos dão primeiro os coelhos, e os outros 4
dão primeiro as galinhas. Depois resolve um segundo exemplo (20 cabeças, 56 patas) pelos dois sentidos da
suposição. Só então o aluno responde, primeiro a uma pergunta por método sobre um problema novo (15 cabeças, 44 patas)
e depois à variação, à síntese e à prática. Para isso, o validador passa a aceitar uma âncora apresentada e resolvida
pelo professor, sem pergunta. Em troca, a âncora passa a ter de escrever o problema no quadro.

## Fora do escopo
- Voz, motor, ritmo e encadeamento das falas (8a). Quadro de rascunho (8c).
- Mudar a duração da aula ou o limite do validador: a aula fica em **42 min** (40 a 45), com cada etapa dentro da
  faixa da metodologia 4.2.
- Regra nova no validador: continuam **33**. Só mudam a abrangência de `ancora-unica` e de `etapa-sem-quadro`.
- Variação (V1 a V7 e a inversão), itens de saída (`s1` a `s3`) e problemas de prova (`p1` a `p5`): o conteúdo, as
  perguntas e as falas ficam iguais. Na variação, só os dois `escrever` que perdem a entrada no quadro são removidos.
  Na prática, só uma fala muda (passo 4 do roteiro).
- Erros previstos, referências, `topico` e `pre_requisito`: ficam iguais.
- Fixture mínima (`crates/olimpic-core/tests/fixtures/aulas/minima.json`): fica igual.
- `ROADMAP.md` e `FEITO.md`: são do orquestrador.

## Decisões de projeto (e por quê)
1. **A revisão continua com 3 perguntas de cálculo mental puro** (35 × 2, 35 × 4, 94 ÷ 2), sem galinha nem coelho no
   enunciado. A metodologia 4.2 define a revisão como "cálculo mental" que "recupera exatamente o pré-requisito", e
   a 6.3 repete isso. A regra `revisao-sem-pergunta` também exige ao menos uma pergunta. Os três resultados são
   exatamente os números que os métodos usam (70, 140 e 47). Leitura adotada: o pedido "antes das questões" se refere
   às questões **de galinhas e coelhos**. Ver `DECISÃO DO USUÁRIO` no relatório.
2. **A âncora deixa de ter pergunta.** O problema é apresentado na âncora e resolvido pelo professor na exploração.
   Isso exige mudar o validador:
   - `ancora-unica` passa de "exatamente 1" para **"no máximo 1"** pergunta de uso `ancora`.
   - Em troca, `etapa-sem-quadro` passa a valer também para a **âncora** (`TipoEtapa::exige_escrita`): uma âncora sem
     pergunta ainda tem de pôr o problema no quadro.

   Justificativa pela metodologia: a 4.2 define a âncora como "situação ou problema cuidadosamente escolhido que
   torna o conceito novo necessário", ou seja, apresentar o problema; ela não exige que o aluno o tente antes. O
   quadro planejado (*bǎnshū*, 4.2) tem de mostrar a estrutura inteira, a começar pelo problema. A 2.1 item 7
   (*jīng jiǎng duō liàn*: exposição concisa, prática abundante) e a "progressão em degraus" de Qingpu (andaimes,
   *pūdiàn*, 2.1) amparam o exemplo resolvido antes da tentativa. "Exatamente 1" era uma leitura nossa, mais estrita
   que a metodologia.
3. **A exploração vira exposição seguida de perguntas.** A 4.2 descreve a exploração como "os alunos tentam [...]; o
   professor conduz por perguntas encadeadas e formaliza no quadro". Atendendo ao pedido do usuário, a tentativa vem
   **logo depois** da exposição, ainda na exploração: 4 perguntas, uma por método, sobre um problema novo. A exposição
   aplica a variação procedimental "variação dos métodos" e o "um problema, muitas soluções" (一题多解, 2.2 e
   mini-roteiro C) nos **dois sentidos**. Mesmo assim, ela é concisa: 22 falas curtas, sem conteúdo fora dos 4
   métodos.
4. **Álgebra simples com uma letra** (`c coelhos: 70 + 2c = 94`; `g galinhas: 140 − 2g = 94`), e não com o sistema
   de duas equações de hoje. É o que o ROADMAP pede ("álgebra simples") e é mais próximo do 6º ano (equações simples,
   metodologia 2.3). A ligação com a suposição fica visível: o 70 é "todos galinhas", o 140 é "todos coelhos" e o 2 é
   a diferença entre as patas. É a mesma ligação "a suposição é a álgebra" do mini-roteiro C, agora sem eliminação.
5. **Título** passa a `Galinhas e coelhos: quatro métodos`. A aula deixa de ser só "o método da suposição", e o título
   antigo ficaria falso.
6. **Perguntas cujo conteúdo muda recebem id novo.** O caderno de erros guarda cada erro pela dupla (aula, pergunta)
   (`caderno.rs`, `registrar_erro`). Com o mesmo id, um erro antigo (por exemplo, o do `ex2` de hoje) ficaria com o
   enunciado velho e a resposta nova. Ficam os ids de conteúdo igual (`r1`, `ex3`, `v*`, `sv1`, `s*`, `p*`). A regra
   vai para `aulas/LEIA-ME.md`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Validador e regras | `crates/olimpic-core/src/aula/validar.rs` (`regras_da_etapa`), `tipos.rs` (`TipoEtapa::exige_escrita`, `usos_permitidos`), `erro.rs` (macro `regras!`) | Muda o limite de `AncoraUnica` (de `!= 1` para `> 1`) e o conjunto de `exige_escrita`. Nenhuma regra nova (`Regra::TODAS.len()` continua 33) |
| Fixtures inválidas e remendos | `crates/olimpic-core/tests/formato_aula.rs` (`cada_invalida_da_exatamente_o_erro_esperado`, `cada_regra_tem_fixture`, `fixtures_com_a_regra_principal_no_nome`), `tests/comum/mod.rs` (`Remendo`: `trocar`/`remover`/`inserir`) | Fixture nova `etapa-sem-quadro-2.json` no mesmo formato. Sai `ancora-unica-1.json`, que vira caso válido |
| `minima()` dos testes unitários | `crates/olimpic-core/src/aula/validar.rs` (`mod tests`, `fn minima`, `fn regras`) | Os testes unitários novos da âncora sem pergunta partem da mínima |
| Recalculadores da piloto | `crates/olimpic-core/tests/aula_piloto.rs` (`Dados::{resolver, pela_suposicao, por_enumeracao, explica_o_erro}`, `Caso::{DoisTipos, Conta, Conceitual}`, `confere_gabarito`, `confere_distratores`, `EXPRESSOES_V7`) | As perguntas novas entram em `CASOS` com os casos que já existem. A pergunta da equação ganha `Caso::Equacao`, no molde de `Caso::Formula`. A comparação dos textos das alternativas com a tabela é **extraída** para um auxiliar só (`textos_das_alternativas`), usado por `Formula` e `Equacao` |
| Auxiliares de tela | `crates/olimpic-app/tests/comum/mod.rs` (`em_aula_em_uso`, `ir_para_pergunta`, `na_lousa`, `campo`, `foco`, `retangulo`, `pergunta_ativa`, `clicar`) | Testes de tela da piloto ajustados e um novo |
| Árbitros automáticos da aula em uso | `crates/olimpic-app/tests/motor_aula.rs` (`quadro_final_cabe_nas_regioes`, `fontes_tem_glifo_de_todo_texto_da_aula_em_uso`), `crates/olimpic-app/src/cena.rs` (`textos_da_legenda_da_aula_em_uso_cabem`) e o que o 8a tiver criado | Medem as 16 entradas novas e todas as falas e explicações sem código novo |
| Catálogo | `crates/olimpic-core/src/catalogo.rs` (`aula_em_uso_e_valida`) | Só o título esperado muda |
| Convenções de fala do 8a | `docs/planos/fala-fluida.md` e o código que ele mergear | As falas novas seguem essas convenções (ver a caixa de coordenação) |

## Roteiro didático (o executor escreve o JSON a partir daqui)

Regras de escrita que continuam valendo, salvo se o 8a as mudou:
- Falas com no máximo 120 caracteres, em palavras e sem símbolos (`×`, `÷` e `−` só no quadro, nos enunciados e nas
  explicações).
- `"Isso mesmo! "` mais a explicação: no máximo 120 caracteres.
- Entradas do quadro com no máximo 45 caracteres e únicas na tela.
- Valores do gabarito em ASCII (`"3,5"`).

Os comprimentos abaixo foram contados: a fala mais longa tem 108 caracteres, a explicação com "Isso mesmo!" mais longa
tem 111 e a entrada mais longa tem 44.

### Cabeçalho e plano
- `titulo`: `Galinhas e coelhos: quatro métodos`. `id`, `versao_formato`, `topico`: iguais.
- `plano.ponto_central`: "Com dois tipos e dois totais, suponha todos de um tipo e divida o que falta pela
  diferença que cada troca causa; tabela, Sunzi e álgebra fazem a mesma conta".
- `plano.ponto_dificil`: "Saber por que se divide por 2, e não por 4, e qual tipo a conta acha: supondo todos
  galinhas, acham-se os coelhos; supondo todos coelhos, as galinhas".
- `plano.ponto_chave`: "Ver a mesma conta nos quatro métodos: 70 + 2c = 94 é supor todos galinhas com letra;
  140 − 2g = 94 é supor todos coelhos".
- `plano.pre_requisito`, `referencias` (6) e `erros_previstos` (6): iguais.

### Quadro planejado: 4 regiões × 4 entradas (a mesma capacidade de hoje, que já passa em `quadro_final_cabe_nas_regioes`)
| Região (`id` — `titulo`) | Entradas (`id`: texto), na ordem | Escrita na etapa |
|---|---|---|
| `q-ancora` — `Problemas` | `q-ancora-1`: `35 cabeças e 94 patas` · `q-ancora-2`: `galinha: 2 patas; coelho: 4 patas` · `q-ancora-3`: `23 galinhas e 12 coelhos: 46 + 48 = 94` · `q-exemplo-2`: `20 cabeças, 56 patas: 12 galinhas, 8 coelhos` | âncora (1 e 2); exploração (3 e exemplo 2) |
| `q-coelhos` — `Coelhos primeiro` | `q-c-tabela`: `tabela: 70, 72, 74... até 94: 12 trocas` · `q-c-suposicao`: `todos galinhas: (94 − 70) ÷ 2 = 12 coelhos` · `q-c-sunzi`: `Sunzi: 94 ÷ 2 = 47; 47 − 35 = 12 coelhos` · `q-c-algebra`: `c coelhos: 70 + 2c = 94, logo c = 12` | exploração |
| `q-galinhas` — `Galinhas primeiro` | `q-g-tabela`: `tabela: 140, 138, 136... até 94: 23 trocas` · `q-g-suposicao`: `todos coelhos: (140 − 94) ÷ 2 = 23 galinhas` · `q-g-sunzi`: `Sunzi: 35 × 2 = 70; 70 − 47 = 23 galinhas` · `q-g-algebra`: `g galinhas: 140 − 2g = 94, logo g = 23` | exploração |
| `q-sintese` — `Variações e síntese` | `q-var-diferenca`: `divide-se pela diferença: 2, 1 ou 7` · `q-var-impossivel`: `patas ímpares ou fora de 70 a 140: impossível` · `q-sint-formulas`: `c = (p − 2n) ÷ 2 e g = (4n − p) ÷ 2` · `q-sint-condicao`: `só se p é par e 2n ≤ p ≤ 4n` | variação (1 e 2); síntese (3 e 4) |

Saem do quadro: `q-ancora-4`, `q-sol-*`, `q-var-inversao`, `q-var-historia` e `q-sint-1` a `q-sint-4`. O conteúdo
dessas entradas está agora nas regiões novas. As duas regiões de métodos têm a mesma ordem (tabela, suposição, Sunzi,
álgebra), para que o aluno compare linha a linha.

### Etapa 1 — `revisao` (4 min): cálculo mental puro
1. fala: "Antes do problema de hoje, vamos aquecer com três contas de cabeça."
2. `r1` (**mantida**): "Quanto é 35 × 2?" → `70`.
3. `r-35-vezes-4` (verificacao, numérica): "Quanto é 35 × 4?" → `140`. Explicação: "35 × 4 = 140: 35 × 2 = 70 e
   70 × 2 = 140."
4. `r-metade-de-94` (verificacao, numérica): "Quanto é 94 ÷ 2?" → `47`. Explicação: "94 ÷ 2 = 47: metade de 80 é 40
   e metade de 14 é 7."
5. fala: "Guardem 70, 140 e 47: são as contas de um problema de mais de 1.500 anos."

### Etapa 2 — `ancora` (3 min): apresenta, não pergunta
1. fala: "No Sunzi Suanjing, um livro chinês antigo, há este problema. Eram faisões; aqui, galinhas." (fala de hoje, na
   versão do 8a)
2. escrever `q-ancora-1`. 3. escrever `q-ancora-2`.
4. fala: "Numa gaiola há galinhas e coelhos: 35 cabeças e 94 patas. Quantos são de cada tipo?"
5. fala: "Hoje eu resolvo com você de quatro jeitos: primeiro achando os coelhos, depois achando as galinhas."
6. fala: "Só depois vem a sua vez de responder. Agora é só acompanhar e anotar."

A pergunta `a1` sai da aula. A referência dela (`ref-obm-2014-n1-q7`) continua usada por `p1`.

### Etapa 3 — `exploracao` (12 min: cerca de 7 de exposição e 5 de perguntas)
**Coelhos primeiro**
1. fala: "Primeiro jeito, a tabela. Começo com 35 galinhas e nenhum coelho: 35 vezes 2 dá 70 patas."
2. fala: "Troco uma galinha por um coelho: 34 galinhas e 1 coelho dão 72 patas. Cada troca soma 2."
3. escrever `q-c-tabela`
4. fala: "De 70 até 94 faltam 24 patas, ou seja, 12 trocas: 12 coelhos. E as galinhas? 35 menos 12, 23."
5. fala: "Segundo jeito, a suposição: finjo que todos são galinhas e corrijo a diferença de uma vez só."
6. fala: "Todos galinhas dão 70 patas; faltam 24. Cada coelho tem 2 patas a mais: 24 dividido por 2, 12 coelhos."
7. escrever `q-c-suposicao`
8. fala: "Cuidado com a armadilha: não se divide por 4. Cada troca soma só 2 patas, a diferença entre 4 e 2."
   (antecipa `e-diferenca-errada`, metodologia 2.4)
9. fala: "Terceiro jeito, o de Sunzi: cada animal levanta metade das patas. Ficam 47 patas no chão."
10. fala: "Cada galinha apoia 1 pata e cada coelho, 2. Tirando 1 por cabeça, 47 menos 35, sobram 12: os coelhos."
11. escrever `q-c-sunzi`
12. fala: "Quarto jeito, a álgebra: chamo os coelhos de c. Então as galinhas são 35 menos c."
13. fala: "As galinhas têm o dobro de 35 menos c, ou 70 menos 2c patas. Somando 4c dos coelhos: 70 mais 2c, igual a 94."
14. fala: "Então 2c é 24 e c é 12. Viu o 70 e o 2? É a suposição de todos galinhas, agora com letra."
15. escrever `q-c-algebra`

**Galinhas primeiro** (mesmo problema e mesmos métodos, mudando a incógnita)
16. fala: "Agora o contrário: vamos achar primeiro as galinhas, pelos mesmos quatro jeitos."
17. fala: "Na tabela, começo com 35 coelhos: 140 patas. Cada coelho trocado por galinha tira 2 patas."
18. escrever `q-g-tabela`
19. fala: "De 140 até 94 sobram 46 patas: 23 trocas, então 23 galinhas. E 35 menos 23 dá 12 coelhos."
20. fala: "Na suposição, finjo que todos são coelhos: 140 patas, 46 a mais. Cada galinha tem 2 a menos: 23 galinhas."
21. escrever `q-g-suposicao`
22. fala: "Repare: supor todos coelhos dá primeiro as galinhas. A conta sempre acha o tipo que você não supôs."
    (antecipa `e-outra-quantidade`)
23. fala: "Em Sunzi, com metade das patas, 35 coelhos apoiariam 70. Há só 47: faltam 23, uma por galinha."
24. escrever `q-g-sunzi`
25. fala: "Com g galinhas, os coelhos são 35 menos g e têm 140 menos 4g patas. Somando 2g: 140 menos 2g, igual a 94."
26. fala: "Então 2g é 46 e g é 23. O 140 é a suposição de todos coelhos."
27. escrever `q-g-algebra`

**Comparar, conferir e um segundo exemplo**
28. fala: "Oito caminhos, a mesma resposta: 23 galinhas e 12 coelhos. Confira: 46 patas mais 48 dá 94."
29. escrever `q-ancora-3`
30. fala: "Mais um exemplo: 20 cabeças e 56 patas. Todos galinhas dão 40; faltam 16, então 8 coelhos."
31. fala: "Ou todos coelhos: 80 patas, 24 a mais, então 12 galinhas. As duas contas fecham: 8 mais 12 dá 20."
32. escrever `q-exemplo-2`

**Só agora, as perguntas** (um problema novo, 15 cabeças e 44 patas, uma pergunta por método)
33. fala: "Agora é a sua vez. Uma gaiola tem 15 cabeças e 44 patas. Use cada jeito que vimos."
34. `ex-tabela` (verificacao, numérica): "Uma gaiola tem 15 cabeças e 44 patas. Na tabela, a primeira linha é 15 galinhas
    e nenhum coelho, com 30 patas. Quantas trocas de galinha por coelho levam a 44 patas?" → `7`. Erros: `8` →
    `e-outra-quantidade` (galinhas); `14` → `e-esquece-dividir` (44 − 30); `22` → `e-so-um-total` (44 ÷ 2); `11` →
    `e-so-um-total` (44 ÷ 4); `3,5` → `e-diferenca-errada` (14 ÷ 4). Explicação: "Da 1ª linha (30 patas) até 44
    faltam 14; cada troca soma 2: 14 ÷ 2 = 7 trocas, ou 7 coelhos."
35. `ex-supor-coelhos` (verificacao, numérica): "Na mesma gaiola, com 15 cabeças e 44 patas, suponha que todos são
    coelhos. Quantas galinhas há?" → `8`. Erros: `7` → `e-outra-quantidade` (coelhos); `16` → `e-esquece-dividir`
    (60 − 44); `11` → `e-so-um-total` (44 ÷ 4); `22` → `e-so-um-total` (44 ÷ 2); `4` → `e-diferenca-errada`
    (16 ÷ 4). Explicação: "Todos coelhos: 15 × 4 = 60. Sobram 60 − 44 = 16; cada galinha tem 2 a menos: 8 galinhas,
    7 coelhos."
36. `ex3` (**mantida**: múltipla escolha conceitual sobre por que 47 − 35 dá os coelhos; correta A). É o "por quê"
    depois da resposta (metodologia 2.1 item 5 e 6.3).
37. `ex-equacao` (verificacao, múltipla escolha, correta **A**): "Na mesma gaiola (15 cabeças e 44 patas), chame de c o
    número de coelhos. Qual equação está certa?" A) `30 + 2c = 44` · B) `2c + 4c = 44` · C) `15 + 2c = 44` ·
    D) `60 − 2c = 44` (`e-outra-quantidade`: é a equação das galinhas, com a letra trocada) · E) `2 × 15 + 4c = 44`.
    Explicação: "As 15 − c galinhas têm 30 − 2c patas; com as 4c dos coelhos: 30 + 2c = 44, e c = 7."
38. fala: "Conferindo a gaiola: 8 galinhas têm 16 patas, 7 coelhos têm 28, e 16 mais 28 dá 44."

### Etapa 4 — `variacao` (12 min): **mantida**
Mesmos passos e perguntas (`v1`, `v-inv`, `v2`, `v3`, `v4`, `v5`, `v6`, `v7`, nesta ordem). Saem só
`escrever q-var-inversao` e `escrever q-var-historia`. Ficam `escrever q-var-diferenca` (depois de `v4`) e
`escrever q-var-impossivel` (depois de `v6`), agora na região `q-sintese`.

### Etapa 5 — `sintese` (3 min)
1. fala (**mantida**): "Resumindo: suponha todos de um tipo, veja quanto falta e divida pela diferença que cada troca faz."
2. fala: "Com letras, n cabeças e p patas: coelhos, p menos 2n, dividido por 2; galinhas, 4n menos p, dividido por 2."
3. escrever `q-sint-formulas`
4. fala (mantida; só "A fórmula só vale" vira "As fórmulas só valem"): "As fórmulas só valem se as patas forem pares e
   ficarem entre o dobro e o quádruplo das cabeças."
5. escrever `q-sint-condicao`
6. `sv1` (**mantida**)
7. fala: "Qual jeito usar? A tabela é boa com poucos animais; a suposição e Sunzi são rápidos; a álgebra serve sempre."
8. fala: "E lembre: supor todos galinhas acha os coelhos; supor todos coelhos acha as galinhas."

### Etapa 6 — `pratica_individual` (8 min): **mantida**
A única mudança é a fala do passo 5: "Use a suposição e confira cada resposta" vira "Use o jeito que preferir e
confira cada resposta".

### Totais
- **24 perguntas**: 8 de verificação (`r1`, `r-35-vezes-4`, `r-metade-de-94`, `ex-tabela`, `ex-supor-coelhos`, `ex3`,
  `ex-equacao`, `sv1`), 0 de âncora, 8 de variação, 3 de saída e 5 de prática.
- **Minutos** 4 + 3 + 12 + 12 + 3 + 8 = **42**, cada etapa dentro da faixa da 4.2.
- **81 passos**: 5 + 6 + 38 + 13 + 8 + 11, se o 8a não mudou o número de passos das etapas mantidas.
- 16 entradas, todas escritas e nenhuma apagada; 6 erros previstos, todos apontados; 6 referências, todas usadas.

### Contas conferidas pelo planejador (os testes do passo 3 refazem todas)
| Onde | Dados | Conta | Resultado |
|---|---|---|---|
| r1, r-35-vezes-4, r-metade-de-94 | — | 35 × 2; 35 × 4; 94 ÷ 2 | 70; 140; 47 |
| tabela, coelhos primeiro | 35; 94; 2 e 4 | 35 galinhas = 70; 34 + 1 = 68 + 4 = 72; (94 − 70) ÷ 2 | 12 trocas → 12 coelhos, 35 − 12 = 23 galinhas |
| suposição, todos galinhas | idem | 35 × 2 = 70; 94 − 70 = 24; 24 ÷ (4 − 2) | 12 coelhos |
| Sunzi, coelhos primeiro | idem | 94 ÷ 2 = 47 (galinha 1, coelho 2); 47 − 35 | 12 coelhos |
| álgebra, c | idem | 2 × (35 − c) + 4c = 70 + 2c = 94 → 2c = 24 | c = 12 |
| tabela, galinhas primeiro | idem | 35 coelhos = 140; 34 + 1 = 136 + 2 = 138; (140 − 94) ÷ 2 | 23 trocas → 23 galinhas, 35 − 23 = 12 coelhos |
| suposição, todos coelhos | idem | 35 × 4 = 140; 140 − 94 = 46; 46 ÷ 2 | 23 galinhas |
| Sunzi, galinhas primeiro | idem | metade das patas: 35 coelhos apoiariam 35 × 2 = 70; 70 − 47 | 23 galinhas (2n − p ÷ 2) |
| álgebra, g | idem | 2g + 4 × (35 − g) = 140 − 2g = 94 → 2g = 46 | g = 23 |
| conferência da âncora | 23 e 12 | 23 × 2 + 12 × 4 = 46 + 48 | 94 ✓ |
| exemplo 2 | 20; 56 | todos galinhas: 40, faltam 16, ÷ 2; todos coelhos: 80, sobram 24, ÷ 2 | 8 coelhos e 12 galinhas; 8 + 12 = 20 ✓; 24 + 32 = 56 ✓ |
| ex-tabela | 15; 44 | 15 × 2 = 30; 44 − 30 = 14; 14 ÷ 2 | 7 (distratores: 8 galinhas; 14; 44 ÷ 2 = 22; 44 ÷ 4 = 11; 14 ÷ 4 = 3,5) |
| ex-supor-coelhos | 15; 44 | 15 × 4 = 60; 60 − 44 = 16; 16 ÷ 2 | 8 (distratores: 7 coelhos; 16; 11; 22; 16 ÷ 4 = 4) |
| ex-equacao | 15; 44 | 2 × (15 − c) + 4c = 30 + 2c = 44 | c = 7. Só A é identidade com o modelo; D = 2g + 4 × (15 − g) = 60 − 2g, a equação das galinhas (g = 8) |
| conferência do problema novo | 8 e 7 | 8 × 2 + 7 × 4 = 16 + 28 | 44 ✓ |
| síntese | n, p | coelhos (p − 2n) ÷ 2; galinhas (4n − p) ÷ 2; soma = (4n − 2n) ÷ 2 = n ✓ | — |
| v1 a v7, sv1, s1 a s3, p1 a p5 | iguais ao plano `aula-piloto` | — | sem mudança |

## Passos
1. **Validador: âncora sem pergunta, mas com o problema no quadro.** Arquivos:
   - `crates/olimpic-core/src/aula/tipos.rs`: `exige_escrita` passa a ser
     `matches!(self, TipoEtapa::Ancora | TipoEtapa::Exploracao | TipoEtapa::Sintese)`, com o doc "o problema-âncora,
     a formalização e a síntese vão para o quadro (metodologia 4.2, *bǎnshū*)". O teste `usos_por_etapa` passa a
     esperar as 3 etapas em `exigem`.
   - `crates/olimpic-core/src/aula/validar.rs`, `regras_da_etapa`: `if ancoras != 1` vira `if ancoras > 1`, com a
     mensagem "a etapa {nome} tem {ancoras} perguntas de uso `ancora`; aceita no máximo 1: o problema-âncora pode ser
     só apresentado e resolvido pelo professor (metodologia 4.2)". O comentário "Regras 10 a 12" é atualizado.
   - `crates/olimpic-core/src/aula/erro.rs`: duas descrições mudam. `AncoraUnica` passa a "etapa âncora com mais de 1
     pergunta de uso ancora". `EtapaSemQuadro` passa a "âncora, exploração ou síntese sem nenhum escrever".
   - `crates/olimpic-core/src/aula/mod.rs`: o doc de `etapas[]` diz que a âncora escreve o problema no quadro e tem 0
     ou 1 pergunta de uso `ancora`, com o porquê numa frase.
   - Fixtures: **remover** `crates/olimpic-core/tests/fixtures/aulas-invalidas/ancora-unica-1.json` (0 âncoras passa
     a ser válido; `ancora-unica-2.json`, com 2 âncoras, continua cobrindo a regra). **Criar**
     `etapa-sem-quadro-2.json` com a descrição "âncora que não escreve o problema no quadro". Remendos sobre a
     mínima: `remover /etapas/1/passos/1` (o `escrever q-ancora-1`) e
     `inserir /etapas/2/passos/0 {"escrever": "q-ancora-1"}`. Resultado esperado:
     `[{"regra": "etapa-sem-quadro", "caminho": "etapas[1]"}]`.
   - Testes unitários novos em `validar.rs` (`mod tests`):
     - `ancora_sem_pergunta_e_valida_se_escreve_o_problema`: na mínima, (a) trocar o `uso` de `a1` para
       `verificacao` e (b) remover a pergunta `a1` da âncora. Nos dois casos, `validar` devolve `[]`.
     - `ancora_sem_escrever_acusa_etapa_sem_quadro`: o mesmo remendo da fixture nova dá exatamente
       `["etapa-sem-quadro"]`.

   Teste: `cargo test -p olimpic-core --lib aula` e `cargo test -p olimpic-core --test formato_aula`.
   - Sem o passo, os dois testes da âncora sem pergunta falham com `ancora-unica`, e a fixture nova falha porque o
     erro esperado não aparece.
   - `cada_regra_tem_fixture` continua com 33 regras.
   - Se outra fixture passar a dar `etapa-sem-quadro` a mais, acrescente o erro ao `esperado` dela e registre no
     commit. Pela análise, nenhuma dá: só `etapas-ordem-1` mexe na âncora inteira, e as duas etapas trocadas
     escrevem.
2. **Reescrever a aula.** Arquivo: `aulas/galinhas-e-coelhos.json`, exatamente como no roteiro: cabeçalho, plano,
   quadro e etapas 1 a 3 novos; etapa 5 com as mudanças indicadas; etapas 4 e 6 com os ajustes mínimos indicados. A
   formatação continua igual (2 espaços, um campo por linha) e as falas mantidas ficam na redação do 8a. Na mesma
   mudança vai `aulas/LEIA-ME.md`, com uma frase nova na seção sobre perguntas: "Mudou o enunciado ou o gabarito de
   uma pergunta? Dê a ela um id novo: o caderno de erros guarda cada erro por (aula, pergunta)." Teste: `validar-aula`
   e `aulas_do_repositorio_sao_validas` (`crates/olimpic-core/tests/validar_aula.rs`). Sem o passo 1, este JSON falha
   em `ancora-unica`. Com uma entrada sem escrever, falha em `quadro-incompleto`.
3. **Recalcular a aula nova.** Arquivo: `crates/olimpic-core/tests/aula_piloto.rs`.
   - `CASOS`: sai `a1`. `r2` vira `("r-35-vezes-4", Conta(35 * 4), &["35", "4"])` e `r3` vira
     `("r-metade-de-94", Conta(94 / 2), &["94", "2"])`. Entram:
     - `ex-tabela`: `DoisTipos { n: 15, total: 44, pesos: GALINHA_COELHO, suposto: 0, pede: 1 }`, trechos
       `["15 cabeças", "44 patas"]`.
     - `ex-supor-coelhos`: `DoisTipos { n: 15, total: 44, pesos: GALINHA_COELHO, suposto: 1, pede: 0 }`, trechos
       `["15 cabeças", "44 patas", "coelhos"]`.
     - `ex-equacao`: `Equacao`, trechos `["15 cabeças", "44 patas"]`.

     `ex3` fica `Conceitual(Letra::A)`, e `CASOS.len()` passa a ser 24.
   - `Caso::Equacao`, com `const EQUACOES_EX: [(&str, fn(i64) -> i64); 5]`, que dá o lado esquerdo em `c` das cinco
     alternativas. O lado direito é 44. Confere:
     - os textos das alternativas, pelo auxiliar extraído `textos_das_alternativas`, que `Formula` também passa a usar;
     - que a correta é identidade com o modelo `2 × (15 − c) + 4c` para todo `c` em `0..=15`, e que o único `c` que
       fecha 44 é `resolver()[1]` de `DoisTipos { 15, 44 }`;
     - que cada errada difere do modelo em algum `c`;
     - que a alternativa ligada a `e-outra-quantidade` é identidade com `2g + 4 × (15 − g)`.
   - `erros_numericos_recalculados`: `verificados` passa de 45 para **51** e `(outras, esquecidas)` passa a
     **(11, 10)**. A conta: sai `a1`, com 4 valores (1 de outra quantidade e 1 de "esquece de dividir"); entram
     `ex-tabela` e `ex-supor-coelhos`, com 5 valores cada (1 e 1 cada). O comentário dos números é atualizado.
   - `contagens_da_aula`: minutos `[4, 3, 12, 12, 3, 8]` e soma 42. O mapa de usos fica sem `ancora`, com
     verificação 8, variação `VARIACAO_MAX`, saída `SAIDA_MIN` e prática 5. São 24 perguntas, e continuam 4 regiões
     de 4 entradas.
   - Teste novo `exposicao_vem_antes_das_perguntas`:
     - a etapa âncora não tem `Passo::Pergunta`;
     - nenhum enunciado das perguntas da revisão contém "galinha" ou "coelho" (comparação em minúsculas);
     - na exploração, todo `escrever` de `regioes[1]`, de `regioes[2]`, de `q-ancora-3` e de `q-exemplo-2` está nela
       e vem antes da primeira pergunta;
     - as entradas de `regioes[1]` e `regioes[2]` formam pares na mesma ordem, com os prefixos
       `("tabela:", "tabela:")`, `("todos galinhas:", "todos coelhos:")`, `("Sunzi:", "Sunzi:")` e
       `("c coelhos:", "g galinhas:")`.
   - Teste novo `contas_do_quadro_recalculadas`: com `Dados { n: 35, total: 94, .. }.resolver()` (`[g, c]`) e
     `Dados { n: 20, total: 56, .. }.resolver()`, o texto de cada entrada **contém** a conta montada em Rust com
     `format!`, sem números literais:
     - `q-c-suposicao`: `format!("({} − {}) ÷ 2 = {c} coelhos", 94, 35 * 2)`;
     - `q-c-sunzi`: `format!("{} ÷ 2 = {}; {} − 35 = {c}", 94, 94 / 2, 94 / 2)`;
     - `q-c-algebra`: `format!("{} + 2c = 94", 35 * 2)` e `format!("c = {c}")`;
     - `q-c-tabela`: `format!("{}, {}, {}", 70, 72, 74)`, com os números vindos de `35 * 2 + k * 2`, e
       `format!("{c} trocas")`;
     - as quatro `q-g-*`: o espelho das anteriores, com 140 = `35 * 4`, `2 * 35 - 94 / 2` para Sunzi e `{g}`;
     - `q-ancora-3`: `format!("{g} galinhas e {c} coelhos: {} + {} = 94", 2 * g, 4 * c)`;
     - `q-exemplo-2`: `format!("{} galinhas, {} coelhos", ...)` com a solução do exemplo 2.

     O teste também confere, para todo `n` de 1 a 50 e todo `p` par em `[2n, 4n]`, que as duas contas de Sunzi
     (`p/2 − n` coelhos e `2n − p/2` galinhas) batem com a enumeração. Isso prova o método nos dois sentidos, não só
     no 35/94.

   Teste: `cargo test -p olimpic-core --test aula_piloto`, com **7 testes**. Falha com o JSON de hoje (tem `a1`,
   25 perguntas e nenhuma região `q-coelhos`) e com qualquer número trocado no quadro.
4. **Título.** Arquivos:
   - `crates/olimpic-core/src/catalogo.rs`: `aula_em_uso_e_valida` passa a esperar
     `"Galinhas e coelhos: quatro métodos"`.
   - `crates/olimpic-app/tests/aula_piloto.rs`: `TITULO_DA_PILOTO` com o mesmo texto.

   Teste: `cargo test -p olimpic-core catalogo` e `sala_da_a_aula_piloto`. Os dois falham com o título antigo.
5. **Testes de tela da piloto.** Arquivo: `crates/olimpic-app/tests/aula_piloto.rs`. Os textos vêm de
   `catalogo::aula_em_uso()`.
   - `piloto_percorre_as_25_perguntas_em_ordem` vira `piloto_percorre_as_24_perguntas_em_ordem` e passa a esperar 24.
     A conferência de "Variação 8 de 8" em `v7` fica.
   - `erro_previsto_na_ancora_mostra_diagnostico_e_reacao` vira
     `erro_previsto_na_exploracao_mostra_diagnostico_e_reacao`: com `ir_para_pergunta(.., "ex-supor-coelhos")` e a
     resposta `16` + Enter, aparecem "Ainda não.", o diagnóstico de `e-esquece-dividir` e a `reacao` dentro da faixa.
   - Teste novo `metodos_na_lousa_antes_da_primeira_pergunta_do_problema`: em 1280×720, com
     `ir_para_pergunta(.., "ex-tabela")`, todas as entradas de `regioes[1]` e `regioes[2]`, mais `q-ancora-3` e
     `q-exemplo-2`, estão `na_lousa`. A lista de perguntas visitadas até ali é exatamente `r1`, `r-35-vezes-4` e
     `r-metade-de-94`, conferida com `pergunta_ativa` antes de cada "Pular pergunta".
   - Os auxiliares de `comum/mod.rs` ficam como o 8a os deixou. Se o 8a mudou como o relógio avança a fala (evento
     de fim de fala), use os auxiliares que ele criou para isso.

   Teste: `cargo test -p olimpic-app --test aula_piloto`, com **4 testes**. O teste novo falha se alguma pergunta vier
   antes da exposição (por exemplo, com `a1` na âncora).
6. **Árbitros e portão.** Rode, sem mudar código:
   - `cargo test -p olimpic-app --test motor_aula`: `quadro_final_cabe_nas_regioes` mede as 16 entradas novas nas
     7 resoluções, e `fontes_tem_glifo_de_todo_texto_da_aula_em_uso` confere os glifos;
   - `cargo test -p olimpic-app --lib textos_da_legenda_da_aula_em_uso_cabem`, que mede todas as falas e
     explicações;
   - os testes de fala que o 8a tiver criado;
   - `bash scripts/check.sh --quick`.

   Se uma entrada não couber, encurte o **texto**, nunca o número, e ajuste o `format!` do passo 3 se for preciso.
   Anote no commit as contagens obtidas (perguntas, passos, minutos e entradas).

## Paralelismo
Sequencial, num worktree só (`feat/metodos-antes-das-questoes`). O JSON novo (passo 2) só é válido com o validador do
passo 1, e os testes dos passos 3 a 5 dependem do JSON. Separar os passos exigiria mergear um branch com o portão
vermelho. A parte de código é pequena (cerca de 20 linhas mais os testes); o grosso é o conteúdo, que não tem o que
paralelizar.

## Ordem de merge
feat/fala-fluida (8a, já mergeado antes de começar) → feat/metodos-antes-das-questoes → feat/<8c>

## Aceite verificável
- [ ] `grep -c fala-fluida FEITO.md` → ≥ 1 antes de começar, e o branch parte do `main` com esse registro.
- [ ] `source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin validar-aula -- aulas/galinhas-e-coelhos.json`
      → código 0 e `ok: aulas/galinhas-e-coelhos.json — Galinhas e coelhos: quatro métodos (6 etapas, 81 passos, 24 perguntas)`.
      O número de passos pode diferir só se o 8a mudou o número de passos das etapas mantidas; nesse caso, o commit
      diz o número obtido.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- --regras | wc -l` → `33`; e
      `... -- --regras | grep -E '^(ancora-unica|etapa-sem-quadro) '` → as duas descrições novas.
- [ ] `cargo test -p olimpic-core --test formato_aula` → todos passam (inclui `etapa-sem-quadro-2.json`), e
      `ls crates/olimpic-core/tests/fixtures/aulas-invalidas/ancora-unica-*.json` → só `ancora-unica-2.json`.
- [ ] `cargo test -p olimpic-core --lib aula` → passam `ancora_sem_pergunta_e_valida_se_escreve_o_problema`,
      `ancora_sem_escrever_acusa_etapa_sem_quadro` e `usos_por_etapa`.
- [ ] `cargo test -p olimpic-core --test aula_piloto` → 7 testes passam.
- [ ] `jq '[.etapas[].passos[].pergunta | select(. != null) | .uso] | group_by(.) | map({(.[0]): length}) | add' aulas/galinhas-e-coelhos.json`
      → `{"pratica":5,"saida":3,"variacao":8,"verificacao":8}`.
- [ ] `jq '[.etapas[].minutos]' aulas/galinhas-e-coelhos.json` → `[4,3,12,12,3,8]`;
      `jq '[.etapas[].minutos] | add'` → `42`.
- [ ] `jq '[.etapas[] | select(.etapa=="ancora") | .passos[] | select(.pergunta)] | length' aulas/galinhas-e-coelhos.json` → `0`.
- [ ] `jq '.etapas[2].passos | map(if .pergunta then "?" elif .escrever then "W" else "F" end) | join("") | test("^[FW]+[?]{4}F$")' aulas/galinhas-e-coelhos.json`
      → `true`: toda a exposição vem antes das 4 perguntas da exploração.
- [ ] `jq '[.quadro.regioes[].entradas[]] | length'` → `16`; `jq '[.quadro.regioes[].titulo]'` →
      `["Problemas","Coelhos primeiro","Galinhas primeiro","Variações e síntese"]`.
- [ ] `cargo test -p olimpic-core catalogo` → `aula_em_uso_e_valida` passa com o título novo.
- [ ] `cargo test -p olimpic-app --test aula_piloto` → 4 testes passam; `cargo test -p olimpic-app --test motor_aula`
      → todos passam (`quadro_final_cabe_nas_regioes` com as entradas novas nas 7 resoluções);
      `cargo test -p olimpic-app --lib textos_da_legenda_da_aula_em_uso_cabem` → passa.
- [ ] `bash scripts/check.sh` passa (portão completo).
- [ ] **Roteiro manual (para o usuário avaliar no item 9).** Rode `bash scripts/app.sh serve` e abra
      `http://localhost:8080` (ou use `-- --address 0.0.0.0`).
      1. Sente Ana. A lousa mostra "Galinhas e coelhos: quatro métodos". A revisão faz 3 contas de cabeça: 70, 140
         e 47.
      2. A âncora escreve o problema e **não pergunta nada**.
      3. A região "Coelhos primeiro" ganha as 4 linhas (tabela, suposição, Sunzi, álgebra), e depois "Galinhas
         primeiro" ganha as outras 4. A resposta 23 e 12 é conferida, e o exemplo 2 (20 e 56) também. Até aqui,
         nenhuma pergunta.
      4. Só então aparecem as 4 perguntas sobre a gaiola de 15 cabeças e 44 patas. Responda `16` na de "todos
         coelhos" para ver o diagnóstico de "esquece de dividir".
      5. Variação, síntese (as duas fórmulas no quadro) e prática, como antes.

      O que avaliar: se a explicação dos métodos ficou clara e no ritmo certo, se a troca de incógnita ficou
      visível, se o exemplo 2 ajuda e se as perguntas depois da exposição medem cada método.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Conflito com o 8a no mesmo JSON (falas reescritas) | alta, se começar antes do merge do 8a | O executor parte do `main` depois do 8a (primeiro item do aceite). As falas mantidas ficam na redação do 8a, e as novas seguem as convenções dele |
| Exposição longa demais, contra a "exposição concisa" (2.1) | média | 22 falas curtas, cada uma com um passo da conta; o 8a deixa a fala contínua. O usuário avalia o ritmo no item 9. Se pedir menos, o exemplo 2 (3 passos) é o primeiro corte |
| Relaxar `ancora-unica` deixa passar aula sem problema-âncora | baixa | A âncora passa a exigir `escrever` (`etapa-sem-quadro`), a `etapa-vazia` continua valendo e há fixture e teste unitário para os dois casos |
| Entradas novas não cabem na fatia do quadro (1280×720, colunas de cerca de 235 px) | baixa | Mesma capacidade de hoje (4 × 4, máximo de 44 caracteres contra os 45 já aprovados). `quadro_final_cabe_nas_regioes` arbitra. Encurta-se o texto, nunca o número |
| A voz lê mal "2c", "4g" ou "35 menos c" | média | Segue a convenção do 8a. Se ele não tratar termos com letra, a fala escreve "2 c" ou "duas vezes c", e o executor registra a escolha |
| Caderno guardado no navegador com perguntas antigas da piloto (`a1`, `r2`, `ex2`...) | média | Perguntas com conteúdo novo ganham ids novos (decisão 6). As entradas antigas guardam o próprio enunciado e continuam legíveis. A regra vai para `aulas/LEIA-ME.md` |
| O aluno decora a resposta de `ex-tabela` (7) e responde `ex-supor-coelhos` como 15 − 7 | baixa | É desejado: a conferência entre métodos (um problema, muitas soluções). A fala final confere 8 e 7 |

## Ressalvas pendentes afetadas
Nenhuma. A D9 de `interacao-aluno` (predicado de vencimento duplicado no caderno) não é tocada.

## Registro da execução

As correções do crítico (tabela linha a linha com linhas-âncora, `ex-sunzi` numérica) mudaram os números do aceite: `validar-aula` dá 6 etapas, **91 passos**, 24 perguntas; `aula_piloto` do core tem **10 testes**; a exposição tem **33 falas** (antes 81, 7 e 22). Vereditos em `out/critic/metodos-antes-das-questoes-{1,2,3}.json`.
