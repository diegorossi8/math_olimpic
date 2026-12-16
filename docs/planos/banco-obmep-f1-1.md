# Plano: banco-obmep-f1-1

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 2 de `docs/planos/banco-e-simulados.md`): simulado 1 da
OBMEP Nível 1, 1ª fase — 20 questões objetivas originais, com referência, tópico, erros previstos e solução comentada.
**Tipo de entrega:** conteudo (com uma parte pequena de código de teste: `tests/comum/banco.rs`)   **Data:** 2026-12-07

Procedimento comum: seção "O que toda questão do banco precisa ter" de `docs/planos/banco-e-simulados.md` e as "Lições
dos críticos" de `docs/planos/aulas-lotes.md` (as que valem para questões, repetidas abaixo). Formato: doc de
`crates/olimpic-core/src/banco/mod.rs` (feature `banco-formato`, já mergeada antes desta).

## Objetivo
`banco/obmep-f1-1.json` passa a ter um simulado completo e válido da 1ª fase da OBMEP N1 (`"simulado": "obmep-f1"`, 20
questões de 1 ponto, ordem de dificuldade crescente), com cada gabarito, distrator e erro previsto recalculado por teste.
Os próximos lotes (`banco-canguru-1`, `banco-obmep-f2-1` ...) ganham os auxiliares comuns em `tests/comum/banco.rs`.

## Fora do escopo
- Qualquer arquivo em `crates/olimpic-core/src/`, `crates/olimpic-app/`, `banco/LEIA-ME.md`, catálogo e `build.rs`
  (a feature `prova-objetiva`, em paralelo, cuida disso). O lote não sabe se o banco é embutido: os testes leem o disco
  (`catalogo::PASTA_BANCO`).
- Mudar o formato ou o validador do banco. Se faltar algo, o executor para e devolve ao orquestrador.
- Questões com desenho que não cabe em texto monoespaçado de 40 colunas.
- Mudar `tests/comum/aulas.rs` (só se importa dele).

## Lições dos críticos que valem para questões (de `docs/planos/aulas-lotes.md`)
1. **Original de verdade:** mudar só os números não basta; mude contexto **e** disposição (personagem, objeto, ordem das
   frases). Alternativas próprias, nunca a lista oficial; nenhum número da questão oficial (dados **ou** alternativas)
   reaparece como dado ou alternativa (o plano já evitou; o executor confere no PDF).
2. **Gabarito diferente dos dados** do enunciado (quem copia um dado não acerta por acaso), salvo quando a resposta é um
   nome da lista (questões 2, 8, 14, 18).
3. **Valor ligado a erro previsto sai da regra do erro**, calculada no teste; nunca número digitado.
4. **`reacao` genérica** (fala do professor ao aluno, até 100 caracteres, sem citar número da questão): o caderno de
   erros mostra a reação depois. `descricao` cita o número concreto.
5. **`observacao` da referência** começa com "Só a estrutura:" e descreve a estrutura que a questão **de fato**
   aproveita, nunca o enunciado oficial.
6. **Solução começa pela resposta** ou chega nela no último passo, citando o número (ou o texto da alternativa); passos
   curtos, para reler no caderno dias depois. `ideia`: uma frase.
7. **Uma palavra, um sentido**; números são masculinos; frases citadas entre aspas.
8. Toda mudança de número, texto de alternativa ou id em relação a este plano vai no corpo do commit (antigo, novo,
   motivo).
9. Auxiliar que já existe em `tests/comum/aulas.rs` não se copia: importa-se.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato, `banco::carregar`, `ListaValida`, `conferir_banco`, `Estilo::ObmepF1.formato()` | `crates/olimpic-core/src/banco/` | Ler e validar a lista; conferir simulado (20 questões, valor 1) |
| `catalogo::PASTA_BANCO`, `catalogo::mapa_curricular()`, `PASTA_AULAS` | `src/catalogo.rs` | Achar `banco/obmep-f1-1.json`; amostra por tópico; referências já usadas nas aulas |
| `MapaValido::questoes_do_topico`, `Topico::evidencias` | `src/curriculo/mod.rs` | Referência da amostra do tópico |
| `aula::{Pergunta, Resposta, MultiplaEscolha, UsoPergunta, Letra, Numero}` | `src/aula/tipos.rs` | Adaptador `como_pergunta` (abaixo) |
| `confere_gabarito`, `confere_gabarito_texto`, `confere_alternativas_por`, `confere_formulas`, `erros_do_json`, `erros_com_valor`, `erros_das_alternativas`, `erros_da_tabela`, `numero_do_texto`, `cita`, `Fr`, `permutacoes`, `combinacoes`, `so_um` | `tests/comum/aulas.rs` | Todas as conferências de gabarito, distratores e erros, via `como_pergunta` (nenhuma reescrita) |
| `aulas_da_pasta` | `src/aula/pasta.rs` | Ler as referências já usadas nas aulas e os glifos das aulas |
| `voz::MAX_CARACTERES_TRECHO` | `src/voz.rs` | Limite das `reacao` |
| Predicado "referência da amostra ou evidência do tópico" e `PREFIXO_OBSERVACAO` | hoje só em `tests/aulas_do_curso.rs:36,248-285` | **Extraídos** (2ª ocorrência) para `tests/comum/mod.rs`; `aulas_do_curso.rs` passa a chamá-los |

## Arquivos (lista fechada)
- `banco/obmep-f1-1.json` (novo)
- `crates/olimpic-core/tests/banco_obmep_f1_1/main.rs` e `parte1.rs`, `parte2.rs`, `parte3.rs`, `parte4.rs` (novos;
  5 questões cada)
- `crates/olimpic-core/tests/comum/banco.rs` (novo)
- `crates/olimpic-core/tests/comum/mod.rs` (só `pub mod banco;`, `PREFIXO_OBSERVACAO` e `referencia_na_amostra`)
- `crates/olimpic-core/tests/aulas_do_curso.rs` (só trocar a constante e o predicado locais pelos de `comum`; nenhuma
  regra muda)

## Passos

1. **Referência da amostra em comum** — arquivos: `tests/comum/mod.rs`, `tests/aulas_do_curso.rs`.
   - `pub const PREFIXO_OBSERVACAO: &str = "Só a estrutura:";` e
     `pub fn referencia_na_amostra(mapa: &MapaValido, topico: &str, r: &Referencia) -> bool` (o corpo de
     `aulas_do_curso.rs:267-279`: questão da amostra do tópico com mesma prova, ano, fase e número, ou evidência do
     tópico). `aulas_do_curso.rs` importa os dois e apaga as cópias locais.
   - Teste: `cargo test -p olimpic-core --test aulas_do_curso` passa igual (inclusive `cada_regra_acusa_o_defeito`,
     que estraga a referência da piloto e prova que o predicado movido ainda acusa).

2. **Auxiliares dos lotes** — arquivo: `tests/comum/banco.rs`, com doc no topo ("auxiliares dos lotes do banco; o que é
   de uma questão fica no teste do lote").
   - `lista_do_banco(id) -> ListaValida` (lê `PASTA_BANCO/<id>.json`; pânico com a lista de violações).
   - `questoes_por_id(&Lista) -> BTreeMap<&str, &Questao>`.
   - `como_pergunta(q: &Questao) -> Pergunta`: `id`, `enunciado`, `resposta = Resposta::MultiplaEscolha(...)` do
     gabarito objetivo, `explicacao = q.solucao.join(" ")`, `uso = UsoPergunta::Verificacao`, demais `None`. Pânico em
     questão discursiva. É o que deixa usar **todos** os `confere_*` de `comum::aulas` sem reescrevê-los.
   - `confere_cobertura_do_banco(&Lista, ids: &[&str])`: cada questão está na tabela do teste e vice-versa.
   - `confere_topicos(&Lista, tabela: &[(&str, usize)])`: contagem de questões por tópico igual à tabela.
   - `confere_referencias(&Lista, &MapaValido)`: para cada questão, `prova`/`nivel`/`fase` = os do estilo
     (`formato().prova`, `fase`), `questao` presente, `observacao` com `PREFIXO_OBSERVACAO`, e
     `referencia_na_amostra(mapa, &q.topico, &q.referencia)`.
   - `referencias_das_aulas() -> BTreeSet<(String, u16, Option<u8>, u16)>` (via `aulas_da_pasta(PASTA_AULAS)`) e
     `confere_ineditas(&Lista)`: nenhuma referência do lote já é referência de aula.
   - `confere_glifos(texto_do_json)`: todo caractere não ASCII do arquivo aparece em algum `aulas/*.json` (o conjunto
     vem das aulas, que o teste de fontes do app já cobre; nenhuma lista à mão). Vale até a onda 3 ter o teste de
     glifos do banco.
   - `confere_reacoes(&Lista)`: toda `reacao` com até `voz::MAX_CARACTERES_TRECHO` caracteres.
   - `confere_letras_equilibradas(&Lista, por_letra: usize)`: cada letra é a correta em exatamente `por_letra` questões.
   - Teste: os testes do passo 4 usam cada função; sem o arquivo eles não compilam.

3. **As 20 questões** — arquivo: `banco/obmep-f1-1.json`. `id` da lista `obmep-f1-1`, `titulo` "Simulado 1 — OBMEP
   Nível 1, 1ª fase", `simulado` `obmep-f1`; questões `obmep-f1-1-q01` ... `-q20`, `estilo` `obmep-f1`, `valor` 1,
   referência com `id` `ref`, `prova` `OBMEP`, `nivel` `Nível 1`, `fase` 1. A tabela "Questões" abaixo é a fonte.
   - Teste: `cargo test -p olimpic-core --test banco` (`banco_do_repositorio_e_valido`: válido, nome = id, tópicos no
     mapa) e os do passo 4.

4. **Testes do lote** — arquivos: `tests/banco_obmep_f1_1/main.rs` e `parte1.rs` a `parte4.rs`.
   - `main.rs` (doc: o que o lote prova; `mod comum;` com `#[path = "../comum/mod.rs"]`, como as pastas `aulas_*`):
     `lista_e_simulado_oficial` (simulado `ObmepF1`, 20 questões, todas valor 1, objetivas), `cobre_as_20_questoes`,
     `topicos_seguem_a_tabela` (tabela "Distribuição"), `referencias_da_amostra_e_ineditas` (`confere_referencias` +
     `confere_ineditas`), `dificuldade_crescente` (os números das questões de referência, na ordem do simulado, não
     decrescem — a OBMEP ordena por dificuldade), `cada_letra_e_correta_4_vezes`, `glifos_das_aulas`,
     `reacoes_curtas`, `banco_confere_com_o_mapa` (`conferir_banco(&[lista], &mapa_curricular())` vazio).
   - `parteN.rs`: um `#[test]` por questão (`q01_tabela_de_livros` ...). Cada teste guarda os **dados** (constantes),
     **recalcula** o gabarito por força bruta e por um segundo caminho (coluna "Teste"), confere as alternativas na
     ordem com `confere_alternativas_por` / `confere_formulas` / `confere_gabarito_texto` sobre `como_pergunta(q)`,
     calcula cada valor de erro pela regra do erro e compara `erros_do_json` com a tabela (`erros_das_alternativas`,
     `erros_da_tabela`), e confere com `confere_enunciado` que o enunciado cita os dados.
   - Teste: `cargo test -p olimpic-core --test banco_obmep_f1_1` → 29 passed (9 + 20).

## Distribuição de tópicos (conferida por `topicos_seguem_a_tabela`)
Base: as 100 questões da 1ª fase da OBMEP N1 na amostra do mapa (2019, 2022 a 2025), × 0,2, arredondado. As 5 questões
de `operacoes-e-calculo-esperto` (peso 1,0) já são referência de aulas; a vaga foi para `equacoes-e-balancas` (2,2 → 3).
`decimais`, `primos-e-fatoracao` e `sistema-decimal-e-algarismos` (0,2 a 0,4 cada, e todas as referências já usadas)
ficam de fora.

| Tópico | Amostra F1 | × 0,2 | Questões | Posições |
|---|---|---|---|---|
| `logica-e-deducao` | 14 | 2,8 | 3 | 8, 14, 18 |
| `equacoes-e-balancas` | 11 | 2,2 | 3 | 2, 11, 15 |
| `fracoes` | 7 | 1,4 | 2 | 6, 9 |
| `quebra-cabecas-visuais`, `areas-por-decomposicao`, `visao-espacial`, `divisao-e-restos` | 6 cada | 1,2 | 1 cada | 4; 7; 16; 10 |
| `perimetro-e-area`, `principio-multiplicativo` | 5 cada | 1,0 | 1 cada | 17; 20 |
| `padroes-e-sequencias`, `simetria-e-transformacoes` | 4 cada | 0,8 | 1 cada | 5; 13 |
| `contagem-por-listagem` | 3 | 0,6 | 1 | 12 |
| `galinhas-e-coelhos`, `tabelas-graficos-e-media` | 2 cada | 0,4 | 1 cada | 3; 1 |
| `paridade` | 1 | 0,2 | 1 | 19 |
| **Total** | | | **20** | |

## Questões
Referências: todas OBMEP N1, 1ª fase, conferidas nos PDFs do 1º caderno (ids do Drive em `fontes[]` de
`curriculo/mapa-curricular.json`), todas da amostra do tópico e **nenhuma** já usada em `aulas/*.json` (conferido em
2026-12-07; o teste `referencias_da_amostra_e_ineditas` refaz a conferência). A ordem segue o número da questão de
referência (dificuldade crescente). Gabaritos: 4 por letra.

Notação das alternativas: na ordem A a E; `*` marca a correta; `[e-id]` o erro previsto que ela revela.

| # | Tópico | Referência (só a estrutura) | Questão original (dados) | Alternativas | Teste (como recalcula) |
|---|---|---|---|---|---|
| 1 | `tabelas-graficos-e-media` | 2024 Q1 — "Só a estrutura: ler duas medidas num gráfico com escala e dar a diferença" | Gráfico de barras em texto (figura): livros lidos no mês por Ana (6 `#`), Bia (9), Caio (4) e Davi (7); "cada # vale 5 livros". Quantos livros Bia leu a mais que Caio? | 5 [e-sem-escala] · 20 [e-uma-barra-so] · **25*** · 45 [e-uma-barra-so] · 65 [e-soma-as-barras] | (9−4)×5 e 9×5 − 4×5; erros: 9−4; 4×5 e 9×5; (9+4)×5 |
| 2 | `equacoes-e-balancas` | 2024 Q3 — "Só a estrutura: entre cinco números, achar o que é uma fração da soma dos outros; vira fração do total" | Figurinhas: Ana 25, Beto 40, Caio 12, Dora 13, Eli 30. "Um deles tem um terço do que os outros quatro têm juntos." Quem? | Ana · Beto [e-terco-do-total] · Caio · Dora · **Eli*** | Força bruta: só x = 30 cumpre 3x = 120 − x; 2º caminho: x = 120 ÷ 4. Erro: x = 120 ÷ 3 = 40 (Beto) — confunde "dos outros" com o total |
| 3 | `galinhas-e-coelhos` | 2024 Q4 — "Só a estrutura: dois tamanhos de embalagem com preços diferentes; quantidade exata; achar quantas de cada e o custo" | Pacotes de 6 lápis a 7 reais e de 10 lápis a 11 reais; Lia comprou exatamente 38 lápis. Quanto gastou? | 41 · **43*** · 44 [e-arredonda-com-grandes] · 47 [e-troca-os-precos] · 49 [e-arredonda-com-pequenos] | Força bruta 6a + 10b = 38 → (3, 2), único; 7×3 + 11×2. Erros: ⌈38/10⌉×11; 11×3 + 7×2; ⌈38/6⌉×7 |
| 4 | `quebra-cabecas-visuais` | 2023 Q5 — "Só a estrutura: carimbos sobrepostos no mesmo lugar; achar quais formam a figura" | Seis carimbos 3×3 numerados (figura com `#` e `.`): 1 linha de cima, 2 coluna da esquerda, 3 coluna da direita, 4 coluna do meio, 5 diagonal, 6 linha do meio. A figura carimbada (3 carimbos) é `###/##./#.#`. Quais carimbos? | 1, 3 e 5 · 2, 5 e 6 · 1, 4 e 5 · **1, 2 e 5*** · 1, 2 e 4 [e-confere-so-parte] | Força bruta nas 20 trincas: só {1,2,5} dá a figura; cada alternativa recalcula a união. Erro: a união de 1, 2 e 4 acerta as duas linhas de cima e erra a de baixo (regra: iguais nas linhas 1 e 2) |
| 5 | `padroes-e-sequencias` | 2025 Q5 — "Só a estrutura: figuras iguais encaixadas em fila, perímetro do contorno de uma figura distante da sequência" | Lajotas octogonais de lado 1 cm, em fila, cada uma encostada na seguinte por um lado. Perímetro da fila de 50 lajotas? | **302 cm*** · 300 cm [e-esquece-as-pontas] · 308 cm [e-primeira-duas-vezes] · 351 cm [e-desconta-um-lado] · 400 cm [e-sem-desconto] | 8n − 2(n−1) e 6n + 2 com n = 50; conta explícita para n = 1, 2, 3 (8, 14, 20). Erros: 6n; 8 + 6n; 8n − (n−1); 8n |
| 6 | `fracoes` | 2019 Q6 — "Só a estrutura: várias escritas de uma mesma conta com fração; achar a que tem valor diferente" | Lia quer saber quanto é 2/3 de 18 balas. Qual conta **não** serve? | 18 ÷ 3 × 2 · 18 × 2 ÷ 3 [e-ordem-muda-o-valor] · 2/3 × 18 · 18 ÷ 3 + 18 ÷ 3 [e-soma-nao-serve] · **18 ÷ 2 × 3*** | Calcula cada expressão com `Fr`: só a E ≠ 12 (dá 27). Erros sem valor (`confere_formulas`): B tem a mesma conta em outra ordem; D é a única com "+" |
| 7 | `areas-por-decomposicao` | 2023 Q7 — "Só a estrutura: retângulo em faixas horizontais iguais, triângulo cortado pelas faixas, fração pintada" | Retângulo em 4 faixas horizontais de mesma altura; triângulo com a base no lado de baixo inteiro e o vértice no meio do lado de cima; pinta-se a parte do triângulo nas 2 faixas de baixo. Que fração do retângulo? | 1/8 [e-faixas-de-cima] · 1/4 [e-metade-das-faixas] · **3/8*** · 1/2 [e-faixas-inteiras] · 5/8 [e-complemento] | Faixa k (de cima): (2k−1)/16 do triângulo (`Fr`); 2º caminho: trapézio (média das larguras × altura). (5+7)/16 × 1/2. Erros: (1+3)/32; 1/2 ÷ 2; 2/4; 1 − 3/8 |
| 8 | `logica-e-deducao` | 2019 Q8 — "Só a estrutura: cinco pessoas em ordem com pistas de antes e depois; uma delas logo em seguida de outra" | Fila de Fábio, Gil, Hugo, Ivo e Juca: Gil está logo atrás de Juca; Ivo está à frente de Hugo; Hugo está à frente de Fábio; Fábio não é o último. Quem é o último? | Fábio [e-esquece-uma-pista] · **Gil*** · Hugo · Ivo · Juca [e-atras-vira-frente] | Permutações: ordem única Ivo, Hugo, Fábio, Juca, Gil. Erros: sem "Fábio não é o último" há ordem com Fábio no fim; com "logo à frente" a única ordem termina em Juca |
| 9 | `fracoes` | 2024 Q8 — "Só a estrutura: total dividido em porções iguais de uma fração; quantas porções" | 15 litros de suco em copos de 3/4 de litro. Quantos copos ficam cheios? | **20*** · 60 [e-esquece-o-numerador] · 11,25 [e-multiplica] · 5 [e-divide-pelo-numerador] · 18 | 15 ÷ 3/4 (`Fr`); 2º caminho: 3 litros = 4 copos, 15 = 5 × 3. Erros: 15 × 4; 15 × 3/4; 15 ÷ 3 |
| 10 | `divisao-e-restos` | 2022 Q10 — "Só a estrutura: números em tabela que vai e volta (zigue-zague); onde cai um número grande" | Cadeiras numeradas a partir de 1, 5 por fileira: 1ª fileira da esquerda para a direita, 2ª da direita para a esquerda, alternando. Em que coluna (contando da esquerda) fica a 87? | 1ª coluna · 2ª coluna [e-sem-zigue-zague] · 3ª coluna · **4ª coluna*** · 5ª coluna | Simula a numeração até 100; 2º caminho: fileira 86 ÷ 5 → 17 (18ª, par, volta), resto 1 → 2ª da direita = 4ª. Erro: (87−1) mod 5 + 1 = 2 |
| 11 | `equacoes-e-balancas` | 2025 Q11 — "Só a estrutura: dois objetos com duas medidas, somados de três jeitos; achar o quarto jeito" | Duas caixas, P e Q, encostadas: P deitada + Q deitada = 26 cm; P deitada + Q em pé = 21 cm; P em pé + Q deitada = 20 cm. Quanto medem P em pé + Q em pé? | 5 cm [e-so-a-diferenca] · **15 cm*** · 25 cm [e-subtrai-a-errada] · 27 cm [e-subtrai-a-errada] · 13 cm | Força bruta nas medidas inteiras de 1 a 30 que cumprem as três somas: todas dão 15; 2º caminho 21 + 20 − 26. Erros: 26 − 21; 26 + 20 − 21; 26 + 21 − 20 |
| 12 | `contagem-por-listagem` | 2024 Q12 — "Só a estrutura: algarismos de palitos, cada um com seu custo; contar números com um total de palitos" | Figura: palitos de cada algarismo (0:6, 1:2, 2:5, 3:5, 4:4, 5:5, 6:6, 7:3, 8:7, 9:6). Quantos números de 3 algarismos usam exatamente 9 palitos? | 5 [e-esquece-a-ordem] · 12 · **16*** · 24 · 30 [e-seis-ordens] | Força bruta de 100 a 999; 2º caminho: 5 multiconjuntos {1,1,2}, {1,1,3}, {1,1,5}, {1,4,7}, {7,7,7} com 3 + 3 + 3 + 6 + 1 arranjos. Erros: nº de multiconjuntos; 6 × nº de multiconjuntos |
| 13 | `simetria-e-transformacoes` | 2019 Q13 — "Só a estrutura: folha dobrada duas vezes e furada; contar o que aparece ao desdobrar" | Folha quadrada dobrada ao meio e de novo ao meio (4 camadas); 3 furos: um longe das dobras, um em cima de uma dobra só, um no ponto onde as duas dobras se cruzam. Quantos furos ao desdobrar? | 3 [e-nao-desdobra] · 9 [e-dobra-como-livre] · 10 [e-centro-como-livre] · 12 [e-quatro-de-cada] · **7*** | Pontos (2,3), (0,2), (0,0) no quadrante; desdobra = reflexões em x = 0 e y = 0; conta os pontos distintos (4 + 2 + 1). Erros: 3; 4+4+1; 4+2+4; 4×3 |
| 14 | `logica-e-deducao` | 2022 Q15 — "Só a estrutura: crianças distribuídas em lugares de dois, pistas de quem está com quem; achar um par" | Seis amigos (Beto, Caio, Fábio; Duda, Gina, Hana) em 3 bancos de 2 numa fila de bancos: cada banco tem um menino e uma menina; Fábio senta com Hana; Beto senta num banco vizinho ao de Gina. Com quem Gina senta? | Duda [e-esquece-menino-e-menina] · Beto [e-esquece-o-vizinho] · Fábio [e-esquece-fabio-e-hana] · **Caio*** · Hana | Força bruta nas distribuições: o par de Gina é sempre Caio. Cada erro: tira a pista e o par passa a poder ser o nome da alternativa (e só ele, além de Caio) |
| 15 | `equacoes-e-balancas` | 2022 Q17 — "Só a estrutura: roda de meninos e meninas, quem tem quem à direita; contagem pelos vizinhos" | Roda de 38 crianças, 21 meninas; exatamente 7 meninas têm um menino à direita. Quantos meninos têm um menino à direita? | **10*** · 7 [e-mesmo-numero] · 14 [e-conta-as-meninas] · 17 [e-todos-os-meninos] · 24 | Monta rodas com 7 blocos de meninas e 7 de meninos (todas as composições de 17 em 7 partes): sempre 10; 2º caminho 17 − 7. Erros: 7; 21 − 7; 38 − 21 |
| 16 | `visao-espacial` | 2025 Q17 — "Só a estrutura: andar por arestas consecutivas de um sólido; em quantos vértices pode terminar" | Prisma de base pentagonal (10 vértices: cada um ligado aos 2 vizinhos da sua base e ao de cima ou de baixo). Uma formiga sai de um vértice e anda por 3 arestas, sem repetir aresta. Em quantos vértices diferentes pode chegar? | 4 [e-duas-arestas] · 10 [e-todos-os-vertices] · **7*** · 12 [e-conta-os-caminhos] · 9 | Grafo do prisma: trilhas de 3 arestas → 7 vértices finais (passeios e caminhos simples também dão 7: sem ambiguidade). Erros: finais com 2 arestas (4); 10; nº de trilhas (12) |
| 17 | `perimetro-e-area` | 2023 Q18 — "Só a estrutura: contorno em escada com poucas medidas dadas; perímetro pelo retângulo que a envolve" | Figura em escada de 4 degraus (larguras 2, 4, 3 e 5 cm; alturas 3, 2, 4 e 1 cm), só a largura total 14 cm e a altura total 10 cm marcadas. Perímetro? | 24 cm [e-meio-contorno] · **48 cm*** · 44 cm · 56 cm · 140 cm [e-area] | Soma os lados do polígono montado com os degraus; 2º caminho 2 × (14 + 10). Erros: 14 + 10; 14 × 10 |
| 18 | `logica-e-deducao` | 2023 Q19 — "Só a estrutura: cada um afirma algo dos outros; só quem tem uma característica mente; achar quem é quem" | Davi, Lia, Rui e Tom vestem azul, verde, branca e preta (uma cor cada). Davi: "Rui não está de branca"; Lia: "Tom está de verde"; Rui: "Lia está de branca"; Tom: "Rui está de azul". Só quem está de azul mente. Quem está de preta? | Davi [e-todos-dizem-verdade] · Tom · Rui · Não dá para saber · **Lia*** | Permutações das cores: única (Davi branca, Lia preta, Rui azul, Tom verde). Erro: se todos dizem a verdade, a única distribuição põe Davi de preta |
| 19 | `paridade` | 2025 Q19 — "Só a estrutura: algo troca de estado a cada passagem que vai e volta; quantos ficam num estado no fim" | 10 lâmpadas em fila, apagadas; uma ficha para na 1, anda até a 10, volta até a 1, e assim por diante; cada parada troca a lâmpada (apagada ↔ acesa). Depois de 50 paradas, quantas acesas? | **6*** · 4 [e-conta-as-apagadas] · 5 · 10 [e-sem-volta] · 3 | Simula as 50 paradas; 2º caminho: período de 18 paradas, 50 = 2 × 18 + 14, paridade das visitas de cada lâmpada. Erros: 10 − 6; simulando 1 a 10 repetido (todas 5 vezes → 10) |
| 20 | `principio-multiplicativo` | 2023 Q20 — "Só a estrutura: caminhos para a direita e para cima numa malha passando por pontos marcados" | Malha de 5 × 3 quadradinhos, de A (canto de baixo à esquerda) a B (canto de cima à direita), só para a direita ou para cima; pontos P (1 à direita, 1 acima de A) e Q (4 à direita, 2 acima). Quantos caminhos passam por P ou por Q? | 12 [e-os-que-evitam] · 16 [e-so-os-dois] · 56 [e-todos] · **44*** · 60 [e-soma-sem-descontar] | Enumera as 56 sequências; 2º caminho: 30 + 30 − 16 com binomiais. Erros: 56 − 44; P e Q juntos; total; 30 + 30 |

Notas para o executor:
- A tabela fixa **dados, alternativas, ordem e gabarito**. O texto do enunciado, a solução, a ideia e os erros previstos
  (tipo, descrição com número, origem, reação genérica) o executor escreve, seguindo as lições. Cada id `e-…` da tabela
  é um erro previsto da questão (com o mesmo id). Questão 11 tem duas alternativas com o mesmo erro
  (`e-subtrai-a-errada`), o que o formato permite.
- Figuras (campo `figura`, até 40 colunas): questões 1 (barras com `#`), 4 (os seis carimbos lado a lado, linha em
  branco, a figura carimbada), 7 (retângulo com as faixas e o triângulo), 12 (tabela algarismo/palitos), 17 (escada com
  14 cm e 10 cm), 20 (malha com A, B, P, Q). As demais vivem em texto.
- Unidades: alternativas com unidade onde a original usa ("302 cm"); `numero_do_texto` não lê "302 cm": nessas, o teste
  usa `confere_formulas` com o número como dado, ou tira a unidade antes de ler (no `parteN.rs`; se a mesma função de
  "tirar a unidade" aparecer em duas partes, ela vai para `main.rs`).
- Ao conferir no PDF, se um número de dado ou alternativa coincidir com a questão oficial, trocar e registrar no commit.

## Paralelismo
Roda em paralelo com `prova-objetiva` (onda 2), em worktree próprio. Arquivos disjuntos: este lote só toca a lista da
seção "Arquivos"; `prova-objetiva` toca `crates/olimpic-core/build.rs`, `src/**`, `tests/prova_objetiva.rs` e
`tests/fixtures/banco-embutido/`. Nenhum dos dois toca o arquivo do outro (`tests/comum/` é só deste lote).

## Ordem de merge
feat/banco-obmep-f1-1 → feat/prova-objetiva

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test banco_obmep_f1_1` → 29 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --test banco` → passa (`banco_do_repositorio_e_valido` com 1 lista).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → passa, com o mesmo número de testes de antes.
- [ ] `python3 -c "import json;l=json.load(open('banco/obmep-f1-1.json'));print(l['simulado'],len(l['questoes']),sorted({q['gabarito']['objetiva']['correta'] for q in l['questoes']}))"`
      → `obmep-f1 20 ['A', 'B', 'C', 'D', 'E']`.
- [ ] `git diff --stat main...HEAD` → só `banco/obmep-f1-1.json`, `crates/olimpic-core/tests/banco_obmep_f1_1/`,
      `crates/olimpic-core/tests/comum/{banco.rs,mod.rs}` e `crates/olimpic-core/tests/aulas_do_curso.rs`.
- [ ] `grep -c "PREFIXO_OBSERVACAO: &str" crates/olimpic-core/tests/aulas_do_curso.rs` → 0 (mora em `comum/mod.rs`).
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`conteudo`): confere cada conta da tabela, abre cada questão citada no PDF, confirma que a estrutura bate
      com a `observacao` e que nem o enunciado nem os números foram copiados.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Questão parecida demais com a oficial | média | Contexto e disposição trocados na tabela; nenhum número da oficial; o crítico compara no PDF |
| Figura em texto ambígua (questões 4, 7, 17) | média | O enunciado diz em palavras o que a figura mostra; o teste recalcula a partir dos dados do enunciado, não da figura |
| Enunciado de lógica com duas leituras (8, 14, 18) | média | Força bruta prova solução única; cada erro previsto é uma leitura errada concreta e testada |
| Distribuição de tópicos discutível (operações fora) | baixa | Justificada na tabela; o lote `-2` pode usar referências de anos fora da amostra se o orquestrador pedir |
| Adaptador `como_pergunta` esconder diferença entre questão e pergunta | baixa | Só objetivas; a explicação vira a solução inteira, então `cita` confere que a solução diz a resposta |
| Conflito com `prova-objetiva` | baixa | Arquivos disjuntos; merge deste lote primeiro |

## Ressalvas pendentes afetadas
- `aulas-infra-textos` D1 (`juntar` com lista vazia): não usado aqui; nenhuma mudança.
- Nenhuma outra. A extração do passo 1 evita a 2ª cópia do predicado de referência (o crítico cobraria em `engines`).
