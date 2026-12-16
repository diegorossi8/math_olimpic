# Plano: aulas-problemas-tipo-1

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 3** "Problemas-tipo I" (`aulas-problemas-tipo-1`):
tópicos `soma-e-diferenca` (1 aula), `galinhas-e-coelhos` (já feita: a piloto `aulas/galinhas-e-coelhos.json`) e
`plantio-de-arvores` (1 aula). São 2 aulas novas.
**Tipo de entrega:** conteudo   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
**Modelo de forma:** `docs/planos/aulas-numeros.md` (bloco 1). **Depende de:** `feat/aulas-numeros` mergeado no `main`
(auxiliares `crates/olimpic-core/tests/comum/aulas.rs`, teste genérico `tests/aulas_do_curso.rs`, testes de tela de
todas as aulas, `doc-mapa-curricular --progresso`). **Roda em paralelo com** `aulas-logica` (bloco 2), com arquivos
disjuntos (seção "Paralelismo").

## Objetivo
Escrever as 2 aulas novas do bloco, `soma-e-diferenca` (tirar a diferença e repartir; igualar passando metade da
diferença) e `plantio-de-arvores` (contar intervalos e decidir as pontas: fila, fila sem pontas, volta, cantos), com
todos os gabaritos conferidos por força bruta no teste do bloco. Com a piloto, o bloco fica com 3 de 3 aulas.

## Fora do escopo
- A piloto: `aulas/galinhas-e-coelhos.json` e `crates/olimpic-core/tests/aula_piloto.rs` não mudam. O tópico
  `galinhas-e-coelhos` do mapa também não muda (já tem `"aulas": [ "galinhas-e-coelhos" ]`).
- Qualquer arquivo fora da lista da seção "Paralelismo": `tests/comum/`, `tests/aulas_do_curso.rs`, `src/**`,
  `crates/olimpic-app/**`, `docs/mapa-curricular.md`, `aulas/LEIA-ME.md`, `ROADMAP.md`, `FEITO.md`.
- Soma e razão (`soma-e-razao`, bloco 14) e sobra e falta (retirado do mapa). A variação `v-tres-irmaos` estende a soma
  e diferença a três quantidades, mas não entra em razão.
- Mudar o validador, a voz ou as fontes.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Leitura da aula, perguntas, gabaritos, distratores, erros, cobertura, quadro, falas, variação, contagens | `crates/olimpic-core/tests/comum/aulas.rs` (bloco 1): `aula_do_curso`, `perguntas_por_id`, `alternativas`, `textos_das_alternativas`, `inteiro`, `razao`, `numero_do_texto`, `confere_gabarito`, `confere_gabarito_texto`, `confere_distratores`, `valores_de_erro`, `confere_erros`, `confere_cobertura`, `confere_quadro`, `falas_da_exposicao`, `confere_falas`, `confere_variacao`, `contagem_por_uso` | Em cada módulo de aula. Respostas numéricas com `confere_gabarito`. Alternativas que são contas ("(34 + 6) ÷ 2") viram closures no módulo, como em `aulas-numeros` (`ex-distribuir`) |
| Binário de teste por bloco | `crates/olimpic-core/tests/aulas_numeros/main.rs` (bloco 1) | Mesmo molde: `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs` com `#[path = "../comum/mod.rs"] mod comum;` |
| Método da piloto (supor e corrigir; tabela; incógnita variada) | `aulas/galinhas-e-coelhos.json` | Mesma organização da exposição: método no problema-âncora, a outra quantidade, segundo exemplo, depois as perguntas |
| Moeda na voz | `voz::texto_falado` (`trocar_moeda`) | Valores em reais escritos `R$ 23,00` nas falas, lidos por extenso |
| Referências e amostra | tabela (e) de `docs/mapa-curricular.md`; PDFs da OBMEP no Drive; Canguru em `/mnt/c/Olimpic/provas/` | 6 referências lidas pelo planejador; ao menos uma por aula na amostra do tópico |

## Decisões
1. **Ids das aulas iguais aos dos tópicos** (`soma-e-diferenca`, `plantio-de-arvores`), como a piloto
   (`galinhas-e-coelhos`): tópicos com 1 aula prevista. O validador do mapa não proíbe, e a piloto é o precedente.
2. **Nenhuma resposta numérica fracionária ou acima de 1000.** As respostas são inteiras de 0 a 130. Os decimais só
   aparecem em distratores ("33,5", "42,5"), escritos com vírgula.
3. **Unidades por extenso nas falas e no quadro** ("metros", "segundos", "reais"), sem "m" nem "s" soltos, que a voz leria
   como letras.

## Passos

1. **Aula `soma-e-diferenca`** (seção "Aula 1" abaixo). Escrever `aulas/soma-e-diferenca.json`. Em
   `curriculo/mapa-curricular.json`, no objeto do tópico `soma-e-diferenca`, trocar `"aulas_previstas": 1` por
   `"aulas_previstas": 1,` seguido de `"aulas": [ "soma-e-diferenca" ]`, à mão e com a indentação do tópico
   `galinhas-e-coelhos` logo abaixo. Criar `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs`
   (`#[path = "../comum/mod.rs"] mod comum;` e `mod soma_e_diferenca;`) e
   `crates/olimpic-core/tests/aulas_problemas_tipo_1/soma_e_diferenca.rs` com os testes `gabaritos_recalculados`,
   `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`.
   — arquivos: `aulas/soma-e-diferenca.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs`,
   `crates/olimpic-core/tests/aulas_problemas_tipo_1/soma_e_diferenca.rs`
   — teste: `cargo test -p olimpic-core --test aulas_problemas_tipo_1 soma_e_diferenca`. Sem a aula, `aula_do_curso`
   para. Se o gabarito de `ex-meninos` virar 17 (a soma dividida por 2), a força bruta dos pares dá 14 e o teste falha.
   `cargo test -p olimpic-core --test curriculo` falha se o id não entrar no mapa.

2. **Aula `plantio-de-arvores`** (seção "Aula 2"). Escrever `aulas/plantio-de-arvores.json`. No objeto do tópico
   `plantio-de-arvores`, a mesma troca, com `"aulas": [ "plantio-de-arvores" ]`. Acrescentar `mod plantio_de_arvores;`
   ao `main.rs` e criar `crates/olimpic-core/tests/aulas_problemas_tipo_1/plantio_de_arvores.rs` com os mesmos 5 testes.
   — arquivos: `aulas/plantio-de-arvores.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs`,
   `crates/olimpic-core/tests/aulas_problemas_tipo_1/plantio_de_arvores.rs`
   — teste: `cargo test -p olimpic-core --test aulas_problemas_tipo_1 plantio_de_arvores`. Se o gabarito da âncora for 12
   (intervalos no lugar de árvores), a contagem dos pontos de 0 a 60 de 5 em 5 dá 13 e o teste falha.

3. **Portão rápido e conferência dos arquivos.** `bash scripts/check.sh --quick` no worktree e
   `git diff --stat main...HEAD`, que deve listar só os 6 caminhos da seção "Paralelismo". O portão completo
   (`scripts/wt.sh gate aulas-problemas-tipo-1`) é do orquestrador.
   — arquivos: nenhum — teste: o próprio portão (inclui `aulas_do_curso`, `curriculo`, `aula_piloto` e os testes de tela
   sobre as 7 aulas).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. Ordinais por extenso ("terceiro andar").
**Os números abaixo não mudam.** Quem mudar um número atualiza a tabela de contas no teste e justifica no commit.

### Aula 1 — `soma-e-diferenca`: "Soma e diferença: tirar a diferença e repartir"
- **topico:** "Problemas-tipo: soma e diferença".
- **plano:** central: sabendo a soma e a diferença de duas quantidades, tire a diferença da soma e divida por 2 para
  achar a menor; some a diferença à soma e divida por 2 para achar a maior. Para igualar, passe a metade da diferença.
  Difícil: não dividir a soma por 2 e parar (43 e 43); não tirar a diferença inteira depois de dividir (43 − 18 = 25);
  para igualar, não passar a diferença inteira (18 em vez de 9). Chave: o desenho de duas barras, em que a maior é a
  menor mais um pedaço do tamanho da diferença; tirando o pedaço, sobram duas barras iguais. Pré-requisito: somar,
  subtrair e dividir por 2 com números até 200.
- **Revisão:** `r-86-menos-18` 86 − 18 = 68; `r-metade-de-68` 68 ÷ 2 = 34; `r-86-mais-18` 86 + 18 = 104.
- **Âncora:** dois irmãos têm juntos 86 figurinhas. O mais velho tem 18 a mais que o mais novo. Quantas tem cada um?
- **Exposição (no problema-âncora):** (1) **Tirar a diferença:** (86 − 18) ÷ 2 = 68 ÷ 2 = 34, o mais novo; 34 + 18 = 52,
  o mais velho. (2) **Somar a diferença** (a outra quantidade primeiro): (86 + 18) ÷ 2 = 104 ÷ 2 = 52, o mais velho;
  52 − 18 = 34. (3) **Partir do meio:** 86 ÷ 2 = 43; a diferença 18 se reparte em 9 para cada lado: 43 − 9 = 34 e
  43 + 9 = 52. Conferir: 34 + 52 = 86 e 52 − 34 = 18. **Incógnita variada (igualar):** quantas o mais velho deve dar ao
  mais novo para ficarem iguais? 18 ÷ 2 = 9, e não 18 (com 18, ficariam 34 e 52 trocados). **Segundo exemplo:** uma
  caneta e um caderno custam juntos R$ 23,00, e o caderno custa R$ 7,00 a mais. (23 − 7) ÷ 2 = 16 ÷ 2 = 8: caneta
  R$ 8,00 e caderno R$ 15,00.
- **Exploração (problema novo: 34 alunos, 6 meninas a mais que meninos):** `ex-meninos` (numérica, método 1) → 14;
  `ex-conta-das-meninas` (múltipla escolha, método 2) "Qual conta dá o número de meninas?" → "(34 + 6) ÷ 2";
  `ex-igualar` (numérica, método 3) "O Téo tem 50 bolinhas e a Lia tem 32. Quantas o Téo deve dar à Lia para ficarem
  iguais?" → 9; `ex-outro-par` (numérica) "Dois números somam 100 e o maior passa o menor em 30. Qual é o maior?" → 65.
- **Variação:**
  - `v-diferenca-24` (numérica): 86 figurinhas, o mais velho tem 24 a mais. Quantas tem o mais novo? → 31 [padrao;
    separacao; um_problema_muitas_variacoes];
  - `v-tres-irmaos` (numérica): três irmãos têm juntos 96 figurinhas; o do meio tem 6 a mais que o caçula, e o mais
    velho, 6 a mais que o do meio. Quantas tem o caçula? → 26 [nao_padrao; separacao; um_problema_muitas_variacoes];
  - `v-total-impar` (múltipla escolha): 85 figurinhas, 18 a mais. Quantas tem o mais novo? → "Nenhum: 85 − 18 = 67 é
    ímpar e não dá para repartir" [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-diferenca-igual-a-soma` (numérica): juntos têm 86, e o mais velho tem 86 a mais. Quantas tem o mais novo? → 0
    [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-quanto-era-a-diferenca` (numérica): o mais velho deu 9 figurinhas ao mais novo e os dois ficaram iguais. Quantas o
    mais velho tinha a mais? → 18 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Se a soma é S e a diferença é D, a menor quantidade é" → "(S − D) ÷ 2"
    [generalizacao; generalizacao; muitos_problemas_uma_solucao]. Letras S e D: consoantes, como `v-sempre-11` do bloco 1.
- **Síntese:** quadro "menor = (soma − diferença) ÷ 2; maior = menor + diferença" e "para igualar, passe metade da
  diferença". `sv-duas-caixas` (numérica) "Duas caixas têm juntas 70 lápis, e uma tem 12 a mais. Quantos lápis tem a
  maior?" → 41.
- **Saída:** `s-menor` (numérica) "Dois números somam 120 e diferem 28. Qual é o menor?" → 46; `s-jarras` (numérica) "Uma
  jarra tem 35 copos de suco e outra, 19. Quantos copos passar da primeira para a segunda para ficarem iguais?" → 8;
  `s-conta-do-maior` (múltipla escolha) "A soma é 58 e a diferença é 14. Qual conta dá a maior quantidade?" →
  "(58 + 14) ÷ 2".
- **Prática:**
  - `p-piquenique` (base, numérica): para um piquenique, a Lia gastou R$ 31,00 e o Caio, R$ 17,00. Quantos reais o Caio
    deve dar à Lia para que os dois tenham gastado o mesmo? → 7;
  - `p-bolinhas` (variação, numérica): o Rui e a Sol têm juntos 44 bolinhas. O Rui diz: "Se você me der 4 bolinhas,
    ficamos com a mesma quantidade". Quantas bolinhas tem a Sol? → 26;
  - `p-somou-o-mesmo` (extensão, numérica): a Bia escolheu três números que somam 50. Somou o mesmo número a cada um e
    obteve 20, 23 e 31. Que número ela somou? → 8.
- **Erros previstos:** `e-divide-sem-tirar` (conceito: divide a soma por 2 e para, sem usar a diferença: 43 e 43);
  `e-tira-a-diferenca-depois` (execução: divide a soma por 2 e depois tira ou soma a diferença inteira: 43 − 18 = 25);
  `e-esquece-de-dividir` (execução: tira a diferença e não divide por 2: 68); `e-da-a-diferenca-inteira` (conceito: para
  igualar, passa a diferença inteira, 18 em vez de 9); `e-troca-maior-menor` (leitura: acha a maior quando pedia a menor,
  ou o contrário).
- **Referências:**
  - `ref-obmep-2023-n1-q8` (OBMEP, Nível 1, 2023, fase 1, Q8; "Só a estrutura: duas pessoas pagam compras de valores
    diferentes; quanto uma deve dar à outra para as duas contribuírem com o mesmo: metade da diferença") →
    `p-piquenique`. Na amostra de `soma-e-diferenca` (é a única questão do tópico).
  - `ref-canguru-2026-e-q18` (Canguru de Matemática Brasil, Nível E, 2026, Q18; "Só a estrutura: 'dê k para mim e
    ficamos iguais' diz que a diferença é 2k; junto com outra informação, identificar as quantidades") → `p-bolinhas`.
    Da amostra de `logica-e-deducao`.
  - `ref-obmep-2024-n1-q15` (OBMEP, Nível 1, 2024, fase 1, Q15; "Só a estrutura: números com soma conhecida, de cada um se
    tira o mesmo valor e os resultados são dados; o valor sai da diferença das somas repartida") → `p-somou-o-mesmo`. Da
    amostra de `equacoes-e-balancas`.
- **Quadro:** "Problema" (`q-ancora-1` "86 figurinhas; o mais velho tem 18 a mais", `q-ancora-2` "mais novo: 34; mais
  velho: 52", `q-igualar` "igualar: 18 ÷ 2 = 9", `q-exemplo-2` "caneta + caderno = R$ 23,00; caderno R$ 7,00 a mais →
  caneta R$ 8,00"); "Três jeitos" (`q-tirar` "(86 − 18) ÷ 2 = 68 ÷ 2 = 34", `q-somar` "(86 + 18) ÷ 2 = 104 ÷ 2 = 52",
  `q-meio` "86 ÷ 2 = 43; 43 − 9 = 34 e 43 + 9 = 52"); "Variações" (`q-var-impar` "85 − 18 = 67: ímpar, não dá",
  `q-var-tres` "96 − 6 − 12 = 78; 78 ÷ 3 = 26"); "Síntese" (`q-sint-1`, `q-sint-2`).

`par(soma, dif)` fica no módulo da aula: busca os pares (a, b) com a + b = soma e b − a = dif, para a e b de 0 até a
soma, e devolve a lista (vazia quando não há).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-86-menos-18 / r-metade-de-68 / r-86-mais-18 | num | 86, 18 | 68 / 34 / 104 | conta; o teste confere que 68, 34 e 104 aparecem nas falas da exposição | — |
| ex-meninos | num | soma 34, dif 6 | 14 | `par(34, 6)` = [(14, 20)]; e (34 − 6) ÷ 2 | 17 = 34 ÷ 2 (e-divide-sem-tirar); 11 = 34 ÷ 2 − 6 (e-tira-a-diferenca-depois); 28 = 34 − 6 (e-esquece-de-dividir) |
| ex-conta-das-meninas | ME | soma 34, dif 6 | "(34 + 6) ÷ 2" | cada alternativa é uma closure; só a correta dá o b de `par(34, 6)` = 20 | "34 ÷ 2 + 6" = 23 (e-tira-a-diferenca-depois); "(34 − 6) ÷ 2" = 14 (e-troca-maior-menor); "34 + 6 ÷ 2" = 37, "(34 + 6) × 2" = 80 (sem erro) |
| ex-igualar | num | 50 e 32 | 9 | busca k em 0..=50 com 50 − k = 32 + k: único | 18 = 50 − 32 (e-da-a-diferenca-inteira) |
| ex-outro-par | num | soma 100, dif 30 | 65 | `par(100, 30)` = [(35, 65)] | 80 = 100 ÷ 2 + 30 (e-tira-a-diferenca-depois); 35 (e-troca-maior-menor); 130 = 100 + 30 (e-esquece-de-dividir) |
| v-diferenca-24 | num | soma 86, dif 24 | 31 | `par(86, 24)` = [(31, 55)] | 19 = 43 − 24 (e-tira-a-diferenca-depois); 62 = 86 − 24 (e-esquece-de-dividir); 55 (e-troca-maior-menor) |
| v-tres-irmaos | num | soma 96, +6, +6 | 26 | busca (a, a + 6, a + 12) com soma 96: único a = 26; e (96 − 6 − 12) ÷ 3 | 32 = 96 ÷ 3 (e-divide-sem-tirar) |
| v-total-impar | ME | soma 85, dif 18 | "Nenhum: 85 − 18 = 67 é ímpar e não dá para repartir" | `par(85, 18)` vazio (`confere_gabarito(p, None)`) | "42,5" = 85 ÷ 2 (e-divide-sem-tirar); "33,5", "33", "34" (sem erro) |
| v-diferenca-igual-a-soma | num | soma 86, dif 86 | 0 | `par(86, 86)` = [(0, 86)] | 43 (e-divide-sem-tirar); 86 (e-troca-maior-menor) |
| v-quanto-era-a-diferenca | num | deu 9 e igualou | 18 | busca d em 0..=100 com (a + d) − 9 = a + 9 para um a qualquer (a = 34): único | 9 = o que foi dado (e-da-a-diferenca-inteira) |
| v-regra | ME | S, D | "(S − D) ÷ 2" | closures para todo S de 0 a 60 e D de 0 a S com S − D par, contra `par(S, D)`; cada errada falha em algum par | "S ÷ 2 − D" (e-tira-a-diferenca-depois); "S − D" (e-esquece-de-dividir); "(S + D) ÷ 2" (e-troca-maior-menor); "S ÷ 2" (e-divide-sem-tirar) |
| sv-duas-caixas | num | soma 70, dif 12 | 41 | `par(70, 12)` = [(29, 41)] | 47 = 35 + 12 (e-tira-a-diferenca-depois); 29 (e-troca-maior-menor) |
| s-menor | num | soma 120, dif 28 | 46 | `par(120, 28)` = [(46, 74)] | 32 = 60 − 28 (e-tira-a-diferenca-depois); 74 (e-troca-maior-menor); 92 = 120 − 28 (e-esquece-de-dividir) |
| s-jarras | num | 35 e 19 | 8 | busca k com 35 − k = 19 + k | 16 = 35 − 19 (e-da-a-diferenca-inteira) |
| s-conta-do-maior | ME | soma 58, dif 14 | "(58 + 14) ÷ 2" | closures; só a correta dá o b de `par(58, 14)` = 36 | "58 ÷ 2 + 14" = 43 (e-tira-a-diferenca-depois); "(58 − 14) ÷ 2" = 22 (e-troca-maior-menor); "58 + 14" = 72 (e-esquece-de-dividir); "58 ÷ 2" = 29 (e-divide-sem-tirar) |
| p-piquenique | num | 31 e 17 | 7 | busca k com 31 − k = 17 + k | 14 = 31 − 17 (e-da-a-diferenca-inteira) |
| p-bolinhas | num | juntos 44; Sol dá 4 e igualam | 26 | busca (rui, sol) com rui + sol = 44 e rui + 4 = sol − 4: único (18, 26) | 22 = 44 ÷ 2 (e-divide-sem-tirar); 24 = (44 + 4) ÷ 2, diferença lida como 4 (e-da-a-diferenca-inteira) |
| p-somou-o-mesmo | num | soma 50; obteve 20, 23, 31 | 8 | busca k em 0..=30 com (20 − k) + (23 − k) + (31 − k) = 50: único; os números escolhidos são 12, 15 e 23 | 24 = 74 − 50, sem dividir por 3 (e-esquece-de-dividir) |

Contas da exposição conferidas (montadas com `format!` dos dados): "86 − 18 = 68", "68 ÷ 2 = 34", "34 + 18 = 52",
"86 + 18 = 104", "104 ÷ 2 = 52", "52 − 18 = 34", "86 ÷ 2 = 43", "18 ÷ 2 = 9", "43 − 9 = 34", "43 + 9 = 52",
"23 − 7 = 16", "16 ÷ 2 = 8" (segundo exemplo, com `par(23, 7)` = [(8, 15)]).

### Aula 2 — `plantio-de-arvores`: "Plantio de árvores: pontos, intervalos e pontas"
- **topico:** "Problemas-tipo: plantio de árvores (intervalos e extremos)".
- **plano:** central: primeiro conte os intervalos (comprimento ÷ distância); depois olhe as pontas. Numa fila com as
  duas pontas há um ponto a mais que intervalos; sem as pontas, um a menos; numa volta fechada, o mesmo número. Difícil:
  lembrar que 60 ÷ 5 = 12 conta intervalos, e não árvores; nos cantos e nas voltas, não contar o mesmo ponto duas vezes;
  em tempo (badaladas, andares), dividir pelos intervalos. Chave: desenhar um caso pequeno (15 metros: 4 árvores e 3
  intervalos) e copiar a regra para o grande. Pré-requisito: divisão exata; múltiplos de um número; contar de 1 em 1.
- **Revisão:** `r-60-por-5` 60 ÷ 5 = 12; `r-marcas-da-regua` "Numa régua, quantas marcas de centímetro há do 0 ao 3,
  contando as duas pontas?" → 4; `r-espacos-entre-postes` "Quatro postes em fila: quantos espaços há entre eles?" → 3.
- **Âncora:** uma rua reta tem 60 metros. Vão plantar uma árvore a cada 5 metros, de uma ponta à outra, com árvore nas
  duas pontas. Quantas árvores?
- **Exposição:** (1) **Caso pequeno:** 15 metros, árvores em 0, 5, 10 e 15: 3 intervalos e 4 árvores, um ponto a mais
  que intervalos. (2) **Conta direta:** 60 ÷ 5 = 12 intervalos, 12 + 1 = 13 árvores. (3) **Lista das posições:** as
  árvores ficam em 0, 5, 10, …, 60, os múltiplos de 5 até 60 contando o zero: 60 ÷ 5 + 1 = 13. **Incógnita variada:** sem
  árvore nas pontas (há um muro em cada ponta), 12 − 1 = 11; em volta de uma praça redonda de 60 metros, 12 (o ponto de
  partida é o de chegada); caminho inverso: 13 árvores a cada 5 metros, numa fila com as pontas, ocupam (13 − 1) × 5 = 60
  metros, e não 13 × 5 = 65. **Segundo exemplo (tempo):** um relógio bate 4 badaladas em 6 segundos. São 3 intervalos,
  6 ÷ 3 = 2 segundos cada. Para 7 badaladas, 6 intervalos: 6 × 2 = 12 segundos (cuidado: 6 ÷ 4 = 1,5 por badalada está
  errado).
- **Exploração (problema novo: cerca de 48 metros, um poste a cada 4 metros):** `ex-intervalos` (numérica) → 12;
  `ex-postes-com-pontas` (numérica, postes nas duas pontas) → 13; `ex-postes-em-volta` (numérica, a cerca fecha uma volta
  em torno de um canteiro) → 12; `ex-comprimento` (numérica, inverso) "Com 9 postes a cada 4 metros, em fila e com postes
  nas pontas, qual é o comprimento?" → 32.
- **Variação:**
  - `v-sem-pontas` (numérica): a âncora sem árvores nas pontas → 11 [padrao; separacao; um_problema_muitas_variacoes];
  - `v-quadrado` (numérica): um canteiro quadrado tem 5 vasos em cada lado, com um vaso em cada canto. Quantos vasos? →
    16 [nao_padrao; contraste; um_problema_muitas_variacoes];
  - `v-62-metros` (múltipla escolha): uma rua de 62 metros, uma árvore a cada 5 metros, com árvores nas duas pontas.
    Quantas árvores? → "Nenhum: 62 não é múltiplo de 5, então não dá para ter árvore nas duas pontas"
    [impossibilidade; contraste; um_problema_muitas_variacoes];
  - `v-uma-so-distancia` (numérica): uma rua de 5 metros, árvore a cada 5 metros, sem árvores nas pontas. Quantas
    árvores? → 0 [caso_limite; contraste; um_problema_muitas_variacoes];
  - `v-badaladas` (numérica): um relógio bateu durante 10 segundos, com 2 segundos entre uma badalada e a seguinte.
    Quantas badaladas? → 6 [inversao; separacao; um_problema_muitas_variacoes];
  - `v-regra` (múltipla escolha): "Com n intervalos, uma fila com as pontas, uma fila sem as pontas e uma volta fechada
    têm, nessa ordem, quantos pontos?" → "n + 1, n − 1 e n" [generalizacao; generalizacao;
    muitos_problemas_uma_solucao].
- **Síntese:** quadro "conte os intervalos: comprimento ÷ distância" e "fila com pontas: +1; sem pontas: −1; volta:
  igual". `sv-pista-redonda` (numérica) "Uma pista redonda de 360 metros terá uma bandeira a cada 24 metros. Quantas
  bandeiras?" → 15.
- **Saída:** `s-ponte` (numérica) "Uma ponte de 91 metros terá um poste a cada 7 metros, com poste nas duas pontas.
  Quantos postes?" → 14; `s-andares` (numérica) "A Bia sobe do térreo ao terceiro andar em 30 segundos. No mesmo ritmo,
  em quantos segundos sobe do térreo ao nono andar?" → 90; `s-retangulo` (numérica) "Um terreno retangular de 30 metros
  por 20 metros terá uma estaca a cada 5 metros em volta, com estaca em cada canto. Quantas estacas?" → 20.
- **Prática:**
  - `p-moldura` (base, numérica): uma moldura quadrada tem duas fileiras de botões ao longo de cada lado, e todas as
    fileiras têm 9 botões. Quantos botões há na moldura? → 56;
  - `p-guardanapos` (variação, numérica): em volta de uma mesa redonda há 40 pratos. Entre cada dois pratos vizinhos põe-se
    um copo. Depois, entre cada prato e cada copo vizinhos põe-se um guardanapo. Quantos guardanapos? → 80;
  - `p-pinos` (extensão, numérica): um piso de 12 metros por 8 metros é coberto por lajotas quadradas de 1 metro. Em cada
    ponto onde se encontram 4 lajotas põe-se um pino. Quantos pinos? → 77.
- **Erros previstos:** `e-intervalos-como-pontos` (conceito: conta os intervalos e diz que são os pontos: 12 em vez de
  13); `e-pontas-sem-olhar` (leitura: soma ou tira 1 sem ver se é fila com pontas, fila sem pontas ou volta: 13 numa
  volta); `e-canto-duas-vezes` (execução: no quadrado ou no retângulo, conta o canto nos dois lados: 20 em vez de 16);
  `e-tempo-por-ponto` (conceito: divide o tempo pelos pontos, e não pelos intervalos: 6 ÷ 4 = 1,5);
  `e-inverso-sem-menos-um` (estratégia: no caminho inverso, multiplica os pontos pela distância: 13 × 5 = 65).
- **Referências:**
  - `ref-canguru-2022-e-q13` (Canguru de Matemática Brasil, Nível E, 2022, Q13; "Só a estrutura: duas fileiras de
    pontos ao longo de cada lado de um quadrado, todas com o mesmo número de pontos; contar o total sem repetir os
    cantos") → `p-moldura`. Na amostra de `plantio-de-arvores` (lida como imagem pelo planejador: na questão, 6 por
    fileira dão 32).
  - `ref-obmep-2024-n1-q11` (OBMEP, Nível 1, 2024, fase 1, Q11; "Só a estrutura: pontos numa volta fechada, um ponto novo
    em cada intervalo, depois outro em cada intervalo entre cores diferentes; numa volta, intervalos = pontos") →
    `p-guardanapos`. Na amostra de `plantio-de-arvores`.
  - `ref-obmep-2024-n1-q9` (OBMEP, Nível 1, 2024, fase 1, Q9; "Só a estrutura: piso retangular de ladrilhos de 1 metro;
    contar os vértices internos onde se juntam 4 ladrilhos, (comprimento − 1) × (largura − 1)") → `p-pinos`. Da amostra de
    `principio-multiplicativo`.
- **Quadro:** "Problema" (`q-ancora-1` "rua de 60 metros, árvore a cada 5 metros, nas duas pontas", `q-ancora-2` "60 ÷ 5 =
  12 intervalos → 13 árvores", `q-inverso` "13 árvores → (13 − 1) × 5 = 60 metros", `q-exemplo-2` "4 badaladas em 6
  segundos: 6 ÷ 3 = 2; 7 badaladas: 6 × 2 = 12 segundos"); "Pontas" (`q-caso-pequeno` "15 metros: 0, 5, 10, 15 → 3
  intervalos, 4 árvores", `q-fila` "fila com as pontas: 12 + 1 = 13", `q-sem-pontas` "sem as pontas: 12 − 1 = 11",
  `q-volta` "em volta: 12 árvores"); "Variações" (`q-var-quadrado` "4 × 5 − 4 = 16: cada canto conta uma vez",
  `q-var-62` "62 ÷ 5 não é exata: não dá"); "Síntese" (`q-sint-1`, `q-sint-2`).

No módulo da aula: `fila(comp, passo, pontas: bool) -> Option<usize>` (pontos de 0 a `comp` de `passo` em `passo`, com ou
sem as pontas; `None` se a divisão não for exata) e `volta(comp, passo) -> Option<usize>` (os mesmos pontos módulo
`comp`, sem repetir). A moldura, o quadrado, o retângulo e o piso são conjuntos de casas ou pontos `(x, y)` contados com
`BTreeSet`.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-60-por-5 / r-marcas-da-regua / r-espacos-entre-postes | num | 60 e 5; régua 0..=3; 4 postes | 12 / 4 / 3 | conta; `fila(3, 1, true)`; 4 − 1 | — |
| ex-intervalos | num | 48, 4 | 12 | 48 ÷ 4 | — |
| ex-postes-com-pontas | num | 48, 4, pontas | 13 | `fila(48, 4, true)` | 12 (e-intervalos-como-pontos) |
| ex-postes-em-volta | num | 48, 4, volta | 12 | `volta(48, 4)` | 13 (e-pontas-sem-olhar) |
| ex-comprimento | num | 9 postes, 4 | 32 | busca comp com `fila(comp, 4, true) == Some(9)`: único | 36 = 9 × 4 (e-inverso-sem-menos-um) |
| v-sem-pontas | num | 60, 5, sem pontas | 11 | `fila(60, 5, false)` | 13 (e-pontas-sem-olhar); 12 (e-intervalos-como-pontos) |
| v-quadrado | num | lado com 5 vasos | 16 | pontos (x, y) com x, y em 0..5 na borda | 20 = 4 × 5 (e-canto-duas-vezes) |
| v-62-metros | ME | 62, 5, pontas | "Nenhum: 62 não é múltiplo de 5, …" | `fila(62, 5, true)` = `None` (`confere_gabarito(p, None)`) | "13" (e-pontas-sem-olhar); "12" (e-intervalos-como-pontos); "14", "12,4" (sem erro) |
| v-uma-so-distancia | num | 5, 5, sem pontas | 0 | `fila(5, 5, false)` | 2 (e-pontas-sem-olhar); 1 (e-intervalos-como-pontos) |
| v-badaladas | num | 10 segundos, 2 por intervalo | 6 | busca b com (b − 1) × 2 = 10 | 5 = 10 ÷ 2 (e-intervalos-como-pontos) |
| v-regra | ME | n intervalos | "n + 1, n − 1 e n" | closures para n de 1 a 20 contra (`fila(n, 1, true)`, `fila(n, 1, false)`, `volta(n, 1)`); cada errada falha em algum n | "n + 1, n + 1 e n + 1" (e-pontas-sem-olhar); "n, n e n" (e-intervalos-como-pontos); "n, n − 1 e n + 1", "n + 1, n e n − 1" (sem erro) |
| sv-pista-redonda | num | 360, 24, volta | 15 | `volta(360, 24)` | 16 (e-pontas-sem-olhar) |
| s-ponte | num | 91, 7, pontas | 14 | `fila(91, 7, true)` | 13 (e-intervalos-como-pontos) |
| s-andares | num | térreo ao 3º em 30 segundos | 90 | 3 lances → 10 segundos por lance; 9 lances | 75 = 30 ÷ 4 × 10, por andar contado (e-tempo-por-ponto) |
| s-retangulo | num | 30 × 20, 5, cantos | 20 | pontos (x, y) de 5 em 5 na borda do retângulo | 24 = 7 + 7 + 5 + 5 (e-canto-duas-vezes) |
| p-moldura | num | fileiras de 9, duas por lado | 56 | casas (r, c) de 0..9 com r < 2, r ≥ 7, c < 2 ou c ≥ 7; o teste também confere 32 para 6 (o caso da questão real, sem citá-lo na aula) | 72 = 4 × 2 × 9 (e-canto-duas-vezes) |
| p-guardanapos | num | 40 pratos em volta | 80 | 40 pratos + 40 copos = 80 objetos em volta: `volta(80, 1)` intervalos | 79 = como fila (e-pontas-sem-olhar) |
| p-pinos | num | 12 × 8 | 77 | pontos (x, y) com 0 < x < 12 e 0 < y < 8 | 117 = 13 × 9, com as bordas (e-pontas-sem-olhar); 96 = 12 × 8 (sem erro) |

Contas da exposição conferidas: "60 ÷ 5 = 12", "12 + 1 = 13", "12 − 1 = 11", "(13 − 1) × 5 = 60", "13 × 5 = 65",
"6 ÷ 3 = 2", "6 × 2 = 12", "6 ÷ 4 = 1,5", "4 × 5 − 4 = 16", e o caso pequeno "0, 5, 10, 15" com `fila(15, 5, true)` = 4.

## Paralelismo
Este bloco roda **em paralelo com o bloco 2** (`aulas-logica`), cada um no seu worktree, criados depois do merge de
`feat/aulas-numeros` (e da feature `aulas-infra-permutacoes`, se o passo 0 de `docs/planos/aulas-logica.md` a pedir; este
bloco não usa permutações):

| Worktree / branch | Arquivos (lista fechada) |
|---|---|
| `../Olimpic-wt/aulas-logica` / `feat/aulas-logica` | `aulas/verdade-e-mentira.json`, `aulas/tabelas-e-ordens.json`, `curriculo/mapa-curricular.json` (só o objeto do tópico `logica-e-deducao`), `crates/olimpic-core/tests/aulas_logica/main.rs`, `crates/olimpic-core/tests/aulas_logica/verdade_e_mentira.rs`, `crates/olimpic-core/tests/aulas_logica/tabelas_e_ordens.rs` |
| `../Olimpic-wt/aulas-problemas-tipo-1` / `feat/aulas-problemas-tipo-1` | `aulas/soma-e-diferenca.json`, `aulas/plantio-de-arvores.json`, `curriculo/mapa-curricular.json` (só os objetos `soma-e-diferenca` e `plantio-de-arvores`), `crates/olimpic-core/tests/aulas_problemas_tipo_1/main.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_1/soma_e_diferenca.rs`, `crates/olimpic-core/tests/aulas_problemas_tipo_1/plantio_de_arvores.rs` |

Os arquivos são disjuntos, com uma exceção: `curriculo/mapa-curricular.json`, editado pelos dois em trechos afastados.
No `main` de hoje, `soma-e-diferenca` termina na linha 49, `plantio-de-arvores` na 72 e `logica-e-deducao` na 219 (o
bloco 1 desloca tudo umas 6 linhas). Há mais de 140 linhas intactas entre os trechos dos dois blocos. O objeto
`galinhas-e-coelhos`, entre os dois trechos deste bloco, não muda. Ninguém reformata o arquivo.

Dentro do bloco, os passos 1 e 2 são **sequenciais** no mesmo worktree, porque os dois mexem no `main.rs` e no JSON do mapa.

## Ordem de merge
feat/aulas-numeros (já mergeado) → [aulas-infra-permutacoes, se houver] → feat/aulas-logica →
**feat/aulas-problemas-tipo-1**

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 7 linhas `ok:` (as 5 do `main` + `plantio-de-arvores`
      e `soma-e-diferenca`), as 2 novas com "(6 etapas, … passos, 20 perguntas)"; saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_problemas_tipo_1` → 10 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa sobre as 7 aulas.
- [ ] `cargo test -p olimpic-core --test aula_piloto` → passa sem mudança (`git diff main...HEAD -- aulas/galinhas-e-coelhos.json crates/olimpic-core/tests/aula_piloto.rs` vazio).
- [ ] `cargo test -p olimpic-core --test curriculo` → passa.
- [ ] `cargo test -p olimpic-app` → passa; os testes de legenda, quadro final e glifos percorrem 7 aulas.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 3. Problemas-tipo I (\`aulas-problemas-tipo-1\`) | 3 | 3 | \`soma-e-diferenca\`, \`galinhas-e-coelhos\`, \`plantio-de-arvores\` |`
      e `| **Total** | 50 | 7 | |`.
- [ ] `git diff --stat main...feat/aulas-problemas-tipo-1` → só os 6 caminhos da tabela de paralelismo.
- [ ] `git diff main...feat/aulas-problemas-tipo-1 -- curriculo/mapa-curricular.json` → só linhas acrescentadas nos
      objetos `soma-e-diferenca` e `plantio-de-arvores` (4 linhas em cada).
- [ ] Depois do merge de `feat/aulas-logica`, no repositório principal:
      `git merge-tree --write-tree main feat/aulas-problemas-tipo-1` → saída 0, sem conflito. Depois deste merge,
      `validar-aula -- aulas` no `main` → 9 linhas `ok:` e `--progresso` → `| **Total** | 50 | 9 | |`.
- [ ] `bash scripts/check.sh` passa (portão completo, etapa 4).
- [ ] Crítico (`conteudo`): confere cada linha das 2 tabelas de contas; abre as 6 questões citadas (a Canguru 2022 Q13 é
      figura: ler como imagem) e confirma a estrutura das `observacao`; compara `p-piquenique` com a OBMEP 2023 F1 Q8 e
      `p-guardanapos` com a OBMEP 2024 F1 Q11 (contexto e números trocados, sem enunciado copiado).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| "6 s" ou "60 m" lidos como letras pela voz | média | Decisão 3 (unidades por extenso); o teste genérico acusa letra solta colada a número |
| Distrator coincide com o gabarito em outra leitura (ex.: a volta de 48 metros dá 12, igual aos intervalos) | média | `ex-intervalos` e `ex-postes-em-volta` têm o mesmo número de propósito (é a lição: numa volta, pontos = intervalos); são perguntas separadas, e o erro de cada uma é outro número (13) |
| Moldura de duas fileiras lida como 4 × 9 + 4 × 7 (fileiras de dentro menores) | média | O enunciado diz "todas as fileiras têm 9 botões", como na questão real; o teste conta casas, e não fileiras |
| Exemplo de badaladas confunde "às 4 horas" com 4 intervalos | baixa | A fala diz "4 badaladas, 3 intervalos" e o quadro mostra "6 ÷ 3 = 2" |
| Enunciado parecido demais com a questão real | baixa | Contextos e números trocados (Q8: supermercado → piquenique; Q11: 506 pontos → 40 pratos; Q13: 6 → 9 por fileira; Q9: 20 × 30 → 12 × 8); o crítico compara |
| Conflito no JSON do mapa com o bloco 2 | baixa | Trechos afastados, edição à mão, merge na ordem acima, `git merge-tree` no aceite |
| Teste de tela mais lento com 9 aulas | baixa | Medir `cargo test -p olimpic-app` e anotar no commit; ressalva se passar de 2 min (`aulas-lotes.md`) |

## Ressalvas pendentes afetadas
Nenhuma é resolvida nem piorada. A piloto não muda, então `metodos-antes-das-questoes` D9 ("Na linha 8") continua aberta.
As aulas novas seguem a regra de contagens sem ambiguidade ("depois de 3 intervalos", e não "na linha 3").

## Registro da execução

Correções da rodada 1 (`out/critic/aulas-problemas-tipo-1-1.json`): `s-andares` virou **`s-andares-do-primeiro`**
(1º ao 3º andar em 30 s; 1º ao 9º = **120**; erro 90 = 30 ÷ 3 × 9, `e-tempo-por-ponto`); `s-jarras` virou **`s-lapis`**
(mesmos números); em `v-62-metros` a alternativa 13 ficou sem erro; 5 testes por aula.
