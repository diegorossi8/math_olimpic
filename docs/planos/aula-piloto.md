# Plano: aula-piloto

**Item do roadmap:** Aula piloto (1 conteúdo): uma aula completa sobre "Galinhas e coelhos: o método da suposição"
(*jī tù tóng lóng*, seções 2.2 e 3.3 da metodologia), no nível OBMEP N1 / Canguru E, com âncora, 4 soluções
conectadas, 8 variações (as 7 do mini-roteiro C da seção 2.2 + 1 inversão, exigida pelo formato do item 5), erros
previstos, 3 itens de saída e 5 problemas de prática com referência de inspiração.
**Tipo de entrega:** conteudo (rubrica `conteudo`; a parte de código — catálogo, construtor do app e testes — é
avaliada também pelos critérios obrigatórios e pela rubrica `codigo`)   **Data:** 2026-12-05

## Objetivo
A sala passa a dar a aula piloto `aulas/galinhas-e-coelhos.json` (no lugar da fixture mínima): 6 etapas em 43 minutos
planejados, âncora de Sunzi (35 cabeças, 94 patas), 4 soluções conectadas, 8 itens de variação, síntese com a fórmula
e suas condições, 3 itens de saída e 5 problemas de prova originais com referência verificada. Toda conta e todo
gabarito são recalculados por um teste Rust a partir dos dados do problema, e é a aula que o usuário vai aprovar no
item 9.

## Fora do escopo
- Outras aulas, mapa curricular (item 10), banco de problemas (item 12).
- Mudar o formato da aula (as 33 regras do validador), o motor, o atendimento ou o caderno de erros (exceto a
  extração de `fala_acerto`, passo 4, que não muda comportamento).
- Ideogramas chineses e pinyin com acento tonal no JSON (sem glifo garantido e a voz pt-BR os lê mal). O pinyin fica
  só neste plano.
- Referências ao Canguru: as provas anteriores do Canguru Brasil só são entregues depois de um formulário com nome,
  e-mail e WhatsApp (`/pt-br/o-concurso/provas-anteriores`), então não foi possível conferir nenhuma questão. Os
  problemas seguem o formato comum às duas provas (5 alternativas, enunciado curto). As referências usadas são da OBMEP
  N1 e da OBM N1, conferidas nos PDFs oficiais (tabela abaixo).
- Ajustar a fala do motor ao ritmo real (minutos são planejados; o motor não os usa).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato + validador (33 regras) | `crates/olimpic-core/src/aula/` (`carregar`, `Aula::perguntas`, `RespostaNumerica::aceita`, `Numero::ler`/`inteiro`) | O JSON é validado por `carregar`; o teste novo percorre `Aula::perguntas()` e confere gabaritos com `Numero`/`aceita` |
| `validar-aula` + teste `aulas_do_repositorio_sao_validas` | `crates/olimpic-core/src/bin/validar-aula.rs`, `crates/olimpic-core/tests/validar_aula.rs` | A aula nova em `aulas/` entra no portão sem código novo |
| Constantes do formato | `aula::{AULA_MINUTOS_MIN, AULA_MINUTOS_MAX, VARIACAO_MAX, SAIDA_MIN, ORDEM_ETAPAS}` | O teste de contagem compara com elas (nada de literal duplicado para os limites do formato) |
| Catálogo | `crates/olimpic-core/src/catalogo.rs` (`AULA_EM_USO_JSON`, `aula_em_uso`) | Muda **uma** linha: passa a apontar para `aulas/galinhas-e-coelhos.json` |
| Fixture mínima | `crates/olimpic-core/tests/fixtures/aulas/minima.json` | Continua sendo a aula dos testes de mecânica (core e app); não é alterada |
| `Regencia::com_caderno(aula, caderno)` | `crates/olimpic-core/src/motor/regencia.rs` | Base do novo `EstadoCena::com_aula(aula, caderno)` |
| Auxiliares de teste de tela | `crates/olimpic-app/tests/comum/mod.rs` (`cena_com`, `em_aula`, `em_aula_com`, `ir_para_pergunta`, `pergunta_ativa`, `campo`, `clicar`, `na_lousa`, `retangulo`) | Os testes da piloto usam os mesmos auxiliares; `em_aula`/`em_aula_com` passam a montar a sala com a mínima |
| Teste do quadro e dos glifos | `crates/olimpic-app/tests/motor_aula.rs` (`quadro_final_cabe_nas_regioes`, `fontes_tem_glifo_de_todo_texto_da_aula_em_uso`) | Passam a valer para a piloto (a aula em uso) |
| Padrão de teste de "texto cabe" | `crates/olimpic-app/src/cena.rs`, teste `rotulo_do_caderno_cabe_em_duas_linhas` | Modelo do teste novo `textos_da_legenda_da_aula_em_uso_cabem` |
| Fala do acerto | `crates/olimpic-core/src/motor/atendimento.rs` (`format!("Isso mesmo! {}", p.explicacao)`) | Extraída para `pub fn fala_acerto(p: &Pergunta) -> String`, usada pelo feedback e pela lista de textos da legenda (um lugar só) |
| Mini-roteiro C e exemplo do trapézio | `metodologia.md` 2.2 e 4.2 | Fonte das variações V1–V7 e da estrutura das etapas |

## Referências (todas conferidas nos PDFs oficiais em 2026-12-05)
Só a **estrutura** é aproveitada; nenhum enunciado é copiado. O campo `observacao` do JSON diz o que foi aproveitado.

| id | prova / nivel / ano / fase / questao | Onde está | Estrutura aproveitada | Usada por |
|---|---|---|---|---|
| `ref-obm-2014-n1-q7` | `OBM` / `Nível 1` / 2014 / 1 / 7 | https://www.obm.org.br/content/uploads/2017/01/prova_1fase_nivel1_2014.pdf (36ª OBM, Primeira Fase, Nível 1) | 15 moedas de 25 e 10 centavos com valor total de R$ 2,70; pede a equação do número de moedas de 25: dois tipos, dois totais | `a1`, `p1` |
| `ref-obmep-2012-n1-q1` | `OBMEP` / `Nível 1` / 2012 / 1 / 1 | obmep.org.br/provas.htm → 2012 → 1ª fase → Nível 1 (Drive `1AxzfVbDtFxQq0xBBrr4Yye8Z8HxuEB0m`) | R$ 4,30 em moedas de 10 e 25 centavos, dada a quantidade de um tipo; pede o outro: dado um dos resultados, achar o resto | `v-inv` |
| `ref-obm-2023-n1-q1` | `OBM` / `Nível 1` / 2023 / (sem `fase`: fase única) / 1 | https://www.obm.org.br/content/uploads/2023/10/Nivel_1_OBM_2023.pdf (45ª OBM, Fase Única, Nível 1) | Ganha 3 por ponto vencido e dá 2 por ponto perdido em 100 pontos; achar as vitórias e decidir se um saldo é possível: peso negativo e impossibilidade | `v4`, `p2` |
| `ref-obmep-2005-n1-q10` | `OBMEP` / `Nível 1` / 2005 / 1 / 10 | obmep.org.br/provas.htm → 2005 → 1ª fase → Nível 1 (Drive `1KH0HaBdExd2b5KZ9DXjKmpr7prPRL1wf`) | 3 pontos por vitória, 1 por empate, 0 por derrota, 20 jogos; pede os pontos: pontuação com dois pesos | `p3` |
| `ref-obmep-2008-n1-q10` | `OBMEP` / `Nível 1` / 2008 / 1 / 10 | obmep.org.br/provas.htm → 2008 → 1ª fase → Nível 1 (Drive `1-n85hyZwloC3mYaGdwCnANNn9XwVVY8u`) | Pessoas, vacas e banquinhos (2, 4 e 3 pés) com 5 cabeças e 22 pés: três tipos, dois totais | `p4` |
| `ref-obmep-2025-n1-q1` | `OBMEP` / `Nível 1` / 2025 / 1 / 1 | obmep.org.br/provas.htm → 2025 → 1ª fase → Nível 1 (Drive `10amPdrx4OVcfmGoQwQ0RHxvj5J_RN9ui`) | Notas de 2 e de 5 reais para pagar 20 reais; contar as maneiras: um total só, várias soluções | `p5` |

O problema-âncora (35 cabeças, 94 patas → 23 e 12) é o do *Sūnzǐ Suànjīng* (volume 3; no original, 雉兔同笼:
faisões e coelhos), em domínio público e citado em `metodologia.md` 2.2. A fala diz "livro chinês de mais de 1.500
anos" (a datação do livro varia entre os séculos III e V; "mais de 1.500 anos" vale em qualquer caso).

## Roteiro didático (o executor escreve o JSON a partir daqui)

### Cabeçalho
- `versao_formato`: 1; `id`: `galinhas-e-coelhos`; `titulo`: `Galinhas e coelhos: o método da suposição`;
  `topico`: `Problemas-tipo: galinhas e coelhos (dois tipos, dois totais)`.
- `plano.ponto_central`: "Com dois tipos e dois totais, suponha que todos são de um tipo e divida o que falta pela
  diferença que cada troca causa".
- `plano.ponto_dificil`: "Entender por que se divide por 2, e não por 4: trocar uma galinha por um coelho acrescenta
  2 patas".
- `plano.ponto_chave`: "Supor todos galinhas e contar quantas trocas fecham a diferença; na álgebra, é multiplicar a
  primeira equação por 2 e subtrair".
- `plano.pre_requisito`: "Multiplicar por 2 e por 4, subtrair e dividir por 2 com números até 150; diferença entre
  duas quantidades".

### Erros previstos (6; a `reacao` é fala dirigida ao aluno e aparece na legenda: no máximo 120 caracteres)
| id | tipo | descricao | origem | reacao |
|---|---|---|---|---|
| `e-so-um-total` | estrategia | Usa só um dos totais: divide as patas por 4 ou por 2 (94 ÷ 4 = 23,5; 94 ÷ 2 = 47) e para aí | Não percebe que os dois totais (cabeças e patas) precisam ser usados juntos | Você usou só um dos totais. Com 47 animais haveria 47 cabeças, e são 35. Suponha que todos são galinhas. |
| `e-esquece-dividir` | execucao | Acha o que falta (94 − 70 = 24) e responde isso, sem dividir pelo que cada troca acrescenta | Confunde patas que faltam com animais trocados | Cada troca de galinha por coelho dá só 2 patas a mais. Divida as patas que faltam por 2. |
| `e-outra-quantidade` | verificacao | Faz a conta certa, mas responde a outra quantidade: galinhas no lugar de coelhos, acertos no lugar de erros | Não volta à pergunta depois da conta | Releia a pergunta: se você supôs todos de um tipo, a divisão conta o outro tipo. |
| `e-diferenca-errada` | conceito | Divide pela diferença errada: usa sempre 2, ou o valor de um tipo só, em vez de quanto o total muda a cada troca (4 − 3 = 1; 5 − (−2) = 7) | Decorou "divide por 2" sem entender de onde vem o 2 | Quanto o total muda quando você troca um tipo pelo outro? Divida por essa diferença. |
| `e-aceita-invalida` | verificacao | Aceita um resultado que não pode ser quantidade: não inteiro (12,5), negativo (−5) ou maior que o total de cabeças | Não confere se a resposta faz sentido no problema | Meio animal ou animal negativo não existe. Confira: patas pares, entre 2 e 4 vezes as cabeças. |
| `e-ignora-condicao` | leitura | Não usa uma condição do enunciado, como "pelo menos um de cada tipo" | Lê depressa e não marca as condições (exame do enunciado, metodologia 3.1) | Volte ao enunciado e marque as condições, como pelo menos um de cada tipo. |

### Quadro planejado (*bǎnshū*): 4 regiões × 4 entradas
Quatro regiões ficam numa fileira só no quadro largo (1280×720: colunas de ~160 px) e em 2×2 no estreito (720×1280).
Cada entrada tem no máximo 45 caracteres (2 linhas na fonte mínima de 10 px). Textos únicos (não podem repetir
nenhum outro rótulo da tela: o teste do quadro busca o nó pelo texto). Reticências em ASCII (`...`).

| Região (`id` — `titulo`) | Entradas (`id`: texto) — na ordem do quadro | Escrita na etapa |
|---|---|---|
| `q-ancora` — Problema-âncora | `q-ancora-1`: `35 cabeças e 94 patas`; `q-ancora-2`: `galinha: 2 patas; coelho: 4 patas`; `q-ancora-3`: `23 galinhas e 12 coelhos`; `q-ancora-4`: `conferir: 23 × 2 + 12 × 4 = 94` | âncora (1, 2); exploração (3, 4) |
| `q-solucoes` — Quatro soluções | `q-sol-tabela`: `tabela: 70, 72, 74... cada troca +2`; `q-sol-suposicao`: `supor: 35 × 2 = 70; (94 − 70) ÷ 2 = 12`; `q-sol-sunzi`: `Sunzi: 94 ÷ 2 = 47; 47 − 35 = 12`; `q-sol-algebra`: `g + c = 35; 2g + 4c = 94 → 2c = 24` | exploração |
| `q-variacoes` — Variações | `q-var-inversao`: `inversão: 12 coelhos, 94 patas → 35 cabeças`; `q-var-historia`: `motos e carros: outra história, mesmo método`; `q-var-diferenca`: `divide-se pela diferença: 2, 1 ou 7`; `q-var-impossivel`: `patas ímpares ou fora de 70 a 140: impossível` | variação |
| `q-sintese` — Síntese | `q-sint-1`: `coelhos = (p − 2n) ÷ 2`; `q-sint-2`: `galinhas = n − coelhos`; `q-sint-3`: `só se p é par e 2n ≤ p ≤ 4n`; `q-sint-4`: `supor = eliminar na álgebra` | síntese |

### Regras de escrita do JSON
- **Falas** em palavras, sem símbolos (a voz lê a fala): "24 dividido por 2", não "24 ÷ 2". No máximo 120 caracteres.
- **Explicações** (`explicacao`): a legenda mostra `Isso mesmo! {explicacao}` no acerto, então `"Isso mesmo! "` +
  explicação ≤ 120 caracteres. Mesmo curta, a explicação tem a conta completa e a conferência (vai para o caderno).
- Enunciados e alternativas (painel, com rolagem) podem usar `×`, `÷`, `−` (U+2212), `→`, `≤`. Valores numéricos do
  gabarito (`valor`, `erros[].valor`) em ASCII: `"12"`, `"23,5"`, `"-5"`.
- Ids de perguntas: `r1`–`r3`, `a1`, `ex1`–`ex4`, `v1`, `v-inv`, `v2`–`v7`, `sv1`, `s1`–`s3`, `p1`–`p5`.

### Etapa 1 — `revisao` (4 min). Pré-requisito: ×2, diferença de patas por troca, (a − b) ÷ 2
1. fala: "Antes do problema de hoje, vamos aquecer com três contas rápidas."
2. `r1` (verificacao, numérica): "Quanto é 35 × 2?" → `70`. Explicação: "35 × 2 = 70: 30 × 2 = 60 e 5 × 2 = 10."
3. `r2` (verificacao, numérica): "Uma galinha tem 2 patas e um coelho tem 4. Se trocarmos uma galinha por um coelho,
   o total de patas aumenta quanto?" → `2`; erros: `4` → `e-diferenca-errada` (conta só as patas do coelho). Explicação: "Sai uma galinha
   (2 patas) e entra um coelho (4 patas): o total muda 4 − 2 = 2."
4. `r3` (verificacao, numérica): "Quanto é (94 − 70) ÷ 2?" → `12`; erros: `24` → `e-esquece-dividir`. Explicação:
   "Primeiro o parêntese: 94 − 70 = 24. Depois, 24 ÷ 2 = 12."
5. fala: "Guardem essas três contas: elas resolvem um problema de mais de 1.500 anos."

### Etapa 2 — `ancora` (4 min)
1. fala: "No Sunzi Suanjing, um livro chinês antigo, há este problema. Eram faisões; aqui, galinhas."
2. escrever `q-ancora-1`; 3. escrever `q-ancora-2`.
4. fala: "Numa gaiola há galinhas e coelhos: 35 cabeças e 94 patas. Tente descobrir quantos coelhos há."
5. `a1` (ancora, numérica, `referencia: ref-obm-2014-n1-q7`): "Numa gaiola há galinhas e coelhos. Contam-se
   35 cabeças e 94 patas. Quantos coelhos há na gaiola?" → `12`; erros: `23` → `e-outra-quantidade` (galinhas), `24` →
   `e-esquece-dividir` (94 − 70), `47` → `e-so-um-total` (94 ÷ 2), `23,5` → `e-so-um-total` (94 ÷ 4). Explicação: "Todas galinhas: 35 × 2 = 70
   patas. Faltam 94 − 70 = 24; cada coelho soma 2: 12 coelhos, 23 galinhas."
6. fala: "Acertando ou não, agora vamos ver quatro caminhos para a mesma resposta e como eles se ligam."

### Etapa 3 — `exploracao` (12 min): 4 soluções conectadas (一题多解)
Tabela →
1. fala: "Primeiro caminho, a tabela. Com 35 galinhas e nenhum coelho, são 70 patas."
2. fala: "Troque uma galinha por um coelho: 34 galinhas e 1 coelho dão 72 patas. Cada troca soma 2 patas."
3. escrever `q-sol-tabela`.
4. `ex1` (verificacao, numérica): "Na tabela, com 30 galinhas e 5 coelhos, quantas patas há?" → `80`. Explicação:
   "30 × 2 + 5 × 4 = 60 + 20 = 80. São 5 trocas a partir de 70: 70 + 5 × 2 = 80."
5. fala: "De 70 até 94 faltam 24 patas, ou seja, 12 trocas. Mas, com mil cabeças, a tabela ficaria enorme."

Suposição (*jiǎshè fǎ*) →
6. fala: "Segundo caminho, a suposição: finja que todos são galinhas e corrija a diferença de uma vez."
7. escrever `q-sol-suposicao`.
8. fala: "As 24 patas que faltam vêm dos coelhos, 2 a mais cada um. Por isso, 24 dividido por 2: 12 coelhos."
9. `ex2` (verificacao, numérica): "E se supusermos que os 35 animais são coelhos? Quantas patas sobram em relação às
   94?" → `46`. Explicação: "35 × 4 = 140; sobram 140 − 94 = 46. Cada galinha tem 2 patas a menos: 46 ÷ 2 = 23
   galinhas."

Método de Sunzi (metade das patas) →
10. fala: "Terceiro caminho, o do livro de Sunzi: imagine cada animal levantando metade das patas."
11. fala: "Ficam 47 patas no chão: 1 por galinha e 2 por coelho. Tirando 1 por cabeça, sobra 1 por coelho."
12. escrever `q-sol-sunzi`.
13. `ex3` (verificacao, múltipla escolha, correta **A**): "No método de Sunzi, depois de dividir as 94 patas por 2
    (47), por que 47 − 35 dá o número de coelhos?" A) "Com metade das patas, cada galinha conta 1 e cada coelho 2;
    tirando 1 por cabeça, sobra 1 por coelho" · B) "Porque 47 é o número de animais e 35, o de galinhas"
    (`e-so-um-total`) · C) "Porque 47 ÷ 4 é quase 12" · D) "Porque a diferença entre dois totais é sempre 12" ·
    E) "Porque metade dos animais são coelhos". Explicação: "Com metade das patas, galinha conta 1 e coelho conta 2.
    Tirando 1 por cabeça, sobra 1 por coelho."

Álgebra e a ligação suposição ↔ eliminação →
14. fala: "Quarto caminho, a álgebra: g galinhas e c coelhos. Duas informações, duas equações."
15. escrever `q-sol-algebra`.
16. fala: "Multiplique a primeira equação por 2 e subtraia da segunda: sobra 2c igual a 24, e c igual a 12."
17. `ex4` (verificacao, múltipla escolha, correta **A**): "Em g + c = 35 e 2g + 4c = 94, qual passo é o mesmo que
    supor que todos são galinhas?" A) "Multiplicar g + c = 35 por 2 e subtrair da outra equação" · B) "Multiplicar
    g + c = 35 por 4 e subtrair da outra equação" · C) "Dividir 94 por 4" (`e-so-um-total`) · D) "Somar as duas
    equações" · E) "Dividir 94 por 2". Explicação: "2 × (g + c) = 70 são as patas se todos fossem galinhas.
    Subtraindo de 94: 2c = 24, c = 12."
18. fala: "Multiplicar por 2 e subtrair é supor que todos são galinhas. A suposição é a álgebra sem letras."
19. escrever `q-ancora-3`.
20. fala: "Toda resposta se confere: 23 galinhas têm 46 patas, 12 coelhos têm 48, e 46 mais 48 dá 94."
21. escrever `q-ancora-4`.

### Etapa 4 — `variacao` (12 min): 8 itens (V1–V7 do mini-roteiro C + inversão)
Ordem: V1 → inversão → V2 → V3 → V4 → V5 → V6 → V7 (o formato exige terminar em generalização; a inversão vem logo
depois de V1 porque usa os mesmos animais e as mesmas 94 patas, e só troca a incógnita).

1. fala: "Agora vamos mudar uma coisa de cada vez. Em cada item, pense no que mudou e no que ficou igual."
2. `v1` — **V1, um dado** (numérica): "Na mesma gaiola continuam 35 cabeças, mas agora há 100 patas. Quantos coelhos
   há?" → `15`; erros: `20` → `e-outra-quantidade` (galinhas), `30` → `e-esquece-dividir` (100 − 70), `25` → `e-so-um-total`
   (100 ÷ 4). Explicação:
   "35 × 2 = 70; faltam 100 − 70 = 30; 30 ÷ 2 = 15 coelhos e 20 galinhas." `variacao`: funcao "Fixar a relação:
   cada 2 patas a mais é 1 coelho a mais"; muda "o total de patas (94 → 100)"; permanece "as 35 cabeças, os animais
   e o método"; categorias `[padrao]`; padrao `separacao`; formato `um_problema_muitas_variacoes`.
3. `v-inv` — **inversão** (numérica, `referencia: ref-obmep-2012-n1-q1`): "Numa gaiola com galinhas e coelhos há
   12 coelhos e, ao todo, 94 patas. Quantas cabeças há na gaiola?" → `35`; erros: `23` → `e-outra-quantidade`
   (respondeu galinhas), `58` → `e-esquece-dividir` (46 + 12), `23,5` → `e-so-um-total`. Explicação: "Coelhos:
   12 × 4 = 48 patas. Sobram 94 − 48 = 46, ou 23 galinhas. Cabeças: 23 + 12 = 35." `variacao`: funcao "Inverter:
   dada a resposta (12 coelhos), recuperar um dado (as cabeças)"; muda "o que se pede: as cabeças viram a
   incógnita"; permanece "os animais, as 94 patas e a relação entre cabeças e patas"; categorias `[inversao]`;
   padrao `separacao`; formato `um_problema_muitas_variacoes`.
4. escrever `q-var-inversao`.
5. `v2` — **V2, o contexto** (múltipla escolha, correta **B**): "Num estacionamento há motos e carros: 35 veículos e
   94 rodas. Quantos carros há?" A) `6` (`e-diferenca-errada`: 24 ÷ 4) · B) `12` · C) `23` (`e-outra-quantidade`) ·
   D) `24` (`e-esquece-dividir`) · E) `47` (`e-so-um-total`). Explicação: "Moto faz o papel da galinha e carro, o do
   coelho: os mesmos números dão 12 carros e 23 motos." `variacao`: funcao "Mostrar a mesma estrutura em outra
   história"; muda "o contexto: animais viram veículos"; permanece "os números 35 e 94, os pesos 2 e 4 e o método";
   categorias `[mudanca_de_contexto]`; padrao `generalizacao`; formato `muitos_problemas_uma_solucao`.
6. escrever `q-var-historia`.
7. `v3` — **V3, um coeficiente** (numérica): "Num estacionamento há triciclos e carros: 35 veículos e 120 rodas.
   Quantos carros há?" → `15`; erros: `7,5` → `e-diferenca-errada` (15 ÷ 2), `5` → `e-diferenca-errada` (15 ÷ 3),
   `20` → `e-outra-quantidade`, `30` → `e-so-um-total` (120 ÷ 4); `20` são os triciclos. Explicação: "Todos triciclos: 105 rodas. Faltam 15,
   e cada carro soma só 4 − 3 = 1: 15 carros e 20 triciclos." `variacao`: funcao "Mostrar que se divide pela
   diferença entre os pesos, que aqui é 1"; muda "um dos pesos: 3 rodas no lugar de 2"; permanece "a história de
   veículos e o método da suposição"; categorias `[nao_padrao]`; padrao `separacao`; formato
   `um_problema_muitas_variacoes`.
8. `v4` — **V4, o sinal** (múltipla escolha, correta **A**, `referencia: ref-obm-2023-n1-q1`): "Numa prova de
   20 questões, cada acerto vale 5 pontos e cada erro tira 2 pontos. Ana respondeu todas e fez 72 pontos. Quantas
   questões ela errou?" A) `4` · B) `6` · C) `14` (`e-diferenca-errada`: 28 ÷ 2) · D) `16` (`e-outra-quantidade`) ·
   E) `28` (`e-esquece-dividir`). Explicação: "Acertando todas: 100. Faltam 28; cada erro muda 5 − (−2) = 7:
   28 ÷ 7 = 4 erros e 16 acertos." `variacao`: funcao "Mostrar que a diferença unitária pode vir de um peso
   negativo: 5 − (−2) = 7"; muda "o contexto (prova) e o sinal de um dos pesos (−2)"; permanece "dois tipos, dois
   totais e a suposição"; categorias `[nao_padrao, mudanca_de_contexto]`; padrao `fusao`; formato
   `um_problema_muitas_variacoes`.
9. escrever `q-var-diferenca`.
10. fala: "E se os números não fecharem? Às vezes a resposta certa é: não existe."
11. `v5` — **V5, a viabilidade** (múltipla escolha, correta **E**): "Numa gaiola há galinhas e coelhos: 35 cabeças e
    95 patas. Quantos coelhos há?" A) `12` (`e-aceita-invalida`) · B) `12,5` (`e-aceita-invalida`) · C) `23,75`
    (`e-so-um-total`) · D) `25` (`e-esquece-dividir`) · E) "Nenhum número serve: com 35 cabeças, o total de patas é
    par". Explicação: "Galinhas e coelhos têm patas em número par, então o total é par. 95 é ímpar: não há
    resposta." `variacao`: funcao "Raciocinar sobre restrições: a paridade decide se há solução"; muda "o total de
    patas fica ímpar (95)"; permanece "as 35 cabeças, os animais e o método"; categorias `[impossibilidade]`; padrao
    `contraste`; formato `um_problema_muitas_variacoes`.
12. `v6` — **V6, os limites** (múltipla escolha, correta **E**): "Numa gaiola há galinhas e coelhos: 35 cabeças e
    60 patas. Quantos coelhos há?" A) `−5` (`e-aceita-invalida`) · B) `0` · C) `5` (`e-aceita-invalida`) · D) `15`
    (`e-so-um-total`) · E) "Nenhum: 35 animais têm pelo menos 70 patas". Explicação: "35 animais têm de 70 (todos
    galinhas) a 140 patas (todos coelhos). 60 é pouco: daria −5 coelhos." `variacao`: funcao "Achar o intervalo de
    validade do modelo: de 70 a 140 patas"; muda "o total de patas cai abaixo do mínimo (60)"; permanece "as 35
    cabeças, os animais e o método"; categorias `[caso_limite, impossibilidade]`; padrao `contraste`; formato
    `um_problema_muitas_variacoes`.
13. escrever `q-var-impossivel`.
14. fala: "Último item: troque os números por letras, n cabeças e p patas. Que conta dá os coelhos?"
15. `v7` — **V7, a generalidade** (múltipla escolha, correta **B**): "Numa gaiola há n cabeças e p patas, só de
    galinhas e coelhos. Qual expressão dá o número de coelhos?" A) `p ÷ 4` (`e-so-um-total`) · B) `(p − 2n) ÷ 2` ·
    C) `p − 2n` (`e-esquece-dividir`) · D) `(4n − p) ÷ 2` (`e-outra-quantidade`: são as galinhas) · E) `(p − n) ÷ 2`.
    Explicação: "Todas galinhas: 2n patas. Faltam p − 2n, 2 por coelho: (p − 2n) ÷ 2. E (4n − p) ÷ 2 dá as
    galinhas." `variacao`: funcao "Generalizar: do caso à fórmula e às condições em que ela vale"; muda "os números
    viram letras (n e p)"; permanece "a estrutura dois tipos, dois totais e a suposição"; categorias
    `[generalizacao]`; padrao `generalizacao`; formato `muitos_problemas_uma_solucao`.

Cobertura exigida pelo validador: não padrão (V3, V4), contraexemplo/impossibilidade (V5, V6), caso-limite (V6),
inversão (`v-inv`), generalização (V7, o último). Padrões de Marton: separação (V1, inversão, V3), generalização
(V2, V7), fusão (V4), contraste (V5, V6).

### Etapa 5 — `sintese` (3 min)
1. fala: "Resumindo: suponha todos de um tipo, veja quanto falta e divida pela diferença que cada troca faz."
2. escrever `q-sint-1`; 3. escrever `q-sint-2`.
4. fala: "A fórmula só vale se as patas forem pares e ficarem entre o dobro e o quádruplo das cabeças."
5. escrever `q-sint-3`.
6. `sv1` (verificacao, múltipla escolha, correta **C**): "Numa gaiola há 10 cabeças, só de galinhas e coelhos. Qual
   destes totais de patas é possível?" A) `18` · B) `25` · C) `30` · D) `41` · E) `42` — A, B, D e E apontam
   `e-aceita-invalida`. Explicação: "Com 10 cabeças, as patas são pares e vão de 20 a 40. Só 30 serve: 5 galinhas e
   5 coelhos."
7. fala: "E lembre: supor que todos são galinhas é o mesmo que eliminar uma letra na álgebra."
8. escrever `q-sint-4`.

### Etapa 6 — `pratica_individual` (8 min): 3 itens de saída + 5 problemas de prova
1. fala: "Agora é com você: três itens de saída, que valem só na primeira tentativa."
2. `s1` (saida, numérica): "Num estacionamento há motos e carros: 40 veículos e 130 rodas. Quantos carros há?" →
   `25`; erros: `15` → `e-outra-quantidade` (motos), `50` → `e-esquece-dividir` (130 − 80), `32,5` → `e-so-um-total`
   (130 ÷ 4), `65` → `e-so-um-total` (130 ÷ 2). Explicação: "Todas motos: 80 rodas. Faltam 130 − 80 = 50; cada carro soma 2: 25 carros e
   15 motos."
3. `s2` (saida, múltipla escolha, correta **E**): "Num sítio há patos e ovelhas: 30 cabeças e 130 patas. Quantas
   ovelhas há?" A) `25` · B) `32,5` (`e-so-um-total`) · C) `35` (`e-aceita-invalida`) · D) `70`
   (`e-esquece-dividir`) · E) "Nenhum número: 30 animais têm no máximo 120 patas". Explicação: "No máximo
   30 × 4 = 120 patas. 130 passa disso: daria 35 ovelhas, mais que os 30 animais." (testa o limite **superior**,
   que a aula só mostrou na fala de V6: transferência.)
4. `s3` (saida, numérica): "Numa prova de 25 questões, cada acerto vale 4 pontos e cada erro tira 1 ponto. Bruno
   respondeu todas e fez 60 pontos. Quantas questões ele acertou?" → `17`; erros: `8` → `e-outra-quantidade` (erros), `15` →
   `e-diferenca-errada` (25 − 40 ÷ 4). Explicação: "Acertando todas: 100. Faltam 40; cada erro muda 4 − (−1) = 5:
   8 erros e 17 acertos."
5. fala: "Agora, cinco problemas no estilo da OBMEP e da OBM. Use a suposição e confira cada resposta."
6. `p1` (pratica, nivel `base`, múltipla escolha, correta **B**, `ref-obm-2014-n1-q7`): "Júlia tem 18 moedas, algumas
   de 10 centavos e outras de 25 centavos, que somam R$ 3,00. Quantas moedas de 25 centavos ela tem?" A) `6` ·
   B) `8` · C) `10` (`e-outra-quantidade`) · D) `12` (`e-so-um-total`: 300 ÷ 25) · E) `60` (`e-diferenca-errada`:
   120 ÷ 2). Explicação: "Todas de 10: 180 centavos. Faltam 120; cada troca por uma de 25 soma 15: 8 moedas de 25."
7. `p2` (pratica, nivel `variacao`, numérica, `ref-obm-2023-n1-q1`): "Num jogo de 30 rodadas sem empates, Caio ganha
   3 figurinhas em cada rodada que vence e dá 2 figurinhas em cada rodada que perde. No fim, ele tinha 25 figurinhas
   a mais do que no início. Quantas rodadas ele venceu?" → `17`; erros: `13` → `e-outra-quantidade` (derrotas), `65` →
   `e-esquece-dividir` (90 − 25), `32,5` → `e-diferenca-errada` (65 ÷ 2). Explicação: "Vencendo todas: +90. Foi +25: faltam 65; cada
   derrota muda 3 − (−2) = 5: 13 derrotas, 17 vitórias."
8. `p3` (pratica, nivel `variacao`, múltipla escolha, correta **C**, `ref-obmep-2005-n1-q10`): "Num campeonato, vitória
   vale 3 pontos, empate vale 1 e derrota não vale ponto. Um time jogou 18 partidas, não perdeu nenhuma e fez
   40 pontos. Quantas partidas ele venceu?" A) `7` (`e-outra-quantidade`) · B) `9` · C) `11` · D) `14`
   (`e-esquece-dividir`) · E) "Nenhum número: 40 não é múltiplo de 3" (`e-so-um-total`; alternativa "não existe"
   **errada**, para o aluno não decorar que "nenhum" é sempre a certa). Explicação: "Vencendo as 18: 54 pontos.
   Sobram 14; cada empate tira 3 − 1 = 2: 7 empates e 11 vitórias."
9. `p4` (pratica, nivel `extensao`, múltipla escolha, correta **C**, `ref-obmep-2008-n1-q10`): "Numa garagem há
   bicicletas, triciclos e carros: 20 veículos e 62 rodas. Há tantas bicicletas quanto triciclos. Quantos carros
   há?" A) `4` · B) `6` (`e-outra-quantidade`: são as bicicletas) · C) `8` · D) `12` · E) `18` (`e-esquece-dividir`:
   80 − 62). Explicação: "Um par bicicleta+triciclo tem 5 rodas. Todos carros: 80, 18 a mais; cada par tira 3:
   6 pares e 8 carros." (ideia nova: juntar dois tipos num "par" de 2 veículos e 5 rodas; trocar 2 carros por um par
   tira 8 − 5 = 3 rodas.)
10. `p5` (pratica, nivel `extensao`, múltipla escolha, correta **C**, `ref-obmep-2025-n1-q1`): "Num cercado há
    galinhas e coelhos, pelo menos um de cada tipo, e 28 patas ao todo. Quantas são as possibilidades para o número
    de coelhos?" A) `4` · B) `5` · C) `6` · D) `7` (`e-ignora-condicao`) · E) `8` (`e-ignora-condicao`). Explicação:
    "Coelhos de 1 a 6 (com 7 não sobra galinha); as galinhas completam as 28 patas. São 6 casos." (remover uma
    condição, metodologia 6.2 item 4: sem as cabeças, há várias respostas.)
11. fala: "Fim da aula! Os erros de hoje vão para o caderno: revemos amanhã, em uma semana e em um mês."

Totais: 25 perguntas (8 verificação, 1 âncora, 8 variação, 3 saída, 5 prática: base 1, variação 2, extensão 2);
minutos 4 + 4 + 12 + 12 + 3 + 8 = **43**; 6 erros previstos, todos apontados; 6 referências, todas usadas;
16 entradas no quadro, todas escritas, nenhuma apagada.

### Contas conferidas pelo planejador (o teste do passo 2 refaz todas)
| Pergunta | Dados (n; total; pesos) | Suposição | Resposta |
|---|---|---|---|
| a1, v2 | 35; 94; 2 e 4 | 70; falta 24; ÷2 | 12 (e 23) |
| v1 | 35; 100; 2 e 4 | 70; falta 30; ÷2 | 15 (e 20) |
| v-inv | 12 coelhos; 94 patas | 94 − 48 = 46; ÷2 = 23 | 35 cabeças |
| v3 | 35; 120; 3 e 4 | 105; falta 15; ÷1 | 15 carros (20 triciclos) |
| v4 | 20; 72; 5 e −2 | 100; falta 28; ÷7 | 4 erros (16 acertos) |
| v5 | 35; 95; 2 e 4 | falta 25; 25 ÷ 2 = 12,5 | impossível |
| v6 | 35; 60; 2 e 4 | falta −10; −5 | impossível (mín. 70, máx. 140) |
| v7 | n; p | (p − 2n) ÷ 2 | confere com a enumeração para 1 ≤ n ≤ 50, p par em [2n, 4n] |
| sv1 | 10 cabeças | patas pares em [20, 40] | só 30 (5 e 5) |
| s1 | 40; 130; 2 e 4 | 80; falta 50; ÷2 | 25 (e 15) |
| s2 | 30; 130; 2 e 4 | falta 70; 35 > 30 | impossível (máx. 120) |
| s3 | 25; 60; 4 e −1 | 100; falta 40; ÷5 = 8 erros | 17 acertos |
| p1 | 18; 300; 10 e 25 | 180; falta 120; ÷15 | 8 (e 10) |
| p2 | 30; +25; 3 e −2 | +90; falta 65; ÷5 = 13 derrotas | 17 vitórias |
| p3 | 18; 40; 3 e 1 | 54; sobram 14; ÷2 = 7 empates | 11 vitórias |
| p4 | 20; 62; b = t; 2, 3 e 4 | única solução (6, 6, 8): 12 + 18 + 32 = 62 | 8 carros |
| p5 | 28 patas; ≥ 1 de cada | (g, c) = (12,1), (10,2), (8,3), (6,4), (4,5), (2,6) | 6 |
| r1, r2, r3, ex1, ex2 | 35 × 2; 4 − 2; (94 − 70) ÷ 2; 30×2 + 5×4; 35×4 − 94 | — | 70; 2; 12; 80; 46 |

## Passos
1. **Escrever a aula** — arquivos: `aulas/galinhas-e-coelhos.json` — conteúdo exatamente como no roteiro acima
   (textos podem ser encurtados só para caber na legenda/quadro, sem mudar números). Formatação igual à da mínima
   (2 espaços, um campo por linha). — teste: `validar-aula aulas/galinhas-e-coelhos.json` e
   `aulas_do_repositorio_sao_validas` (`crates/olimpic-core/tests/validar_aula.rs`); falham com qualquer violação das
   33 regras (ex.: sem `inversao`, `variacao-cobertura`; erro previsto sem uso, `erro-previsto-sem-uso`).
2. **Teste que recalcula a aula** — arquivos: `crates/olimpic-core/tests/aula_piloto.rs` (novo). Carrega
   `aulas/galinhas-e-coelhos.json` por caminho (`env!("CARGO_MANIFEST_DIR")` + `../../aulas/...`) com `carregar`.
   Testes:
   - `gabaritos_recalculados_a_partir_dos_dados`: uma tabela no teste, `CASOS: &[(&str, Caso)]`, com **toda**
     pergunta da aula. `Caso::DoisTipos { n, total, pesos: [i64; 2], suposto: usize, pede: usize }` (`suposto`: o tipo
     que a explicação supõe; `pede`: o tipo perguntado; galinhas e coelhos e todas as
     variantes de dois tipos: a1, v1, v2, v3, v4, v5, v6, s1, s2, s3, p1, p2, p3);
     `Caso::Inversao { conhecidos, peso_conhecido, total, peso_outro }` (v-inv); `Caso::Conta(i64)` com a conta
     escrita em Rust (`35 * 2`, `4 - 2`, `(94 - 70) / 2`, `30 * 2 + 5 * 4`, `35 * 4 - 94`) para r1–r3, ex1, ex2;
     `Caso::TresTiposPar` (p4: enumera b, t, c com b = t); `Caso::Contagem` (p5: conta os (g, c) com g, c ≥ 1);
     `Caso::Formula` (v7) e `Caso::PatasPossiveis { n: 10 }` (sv1); `Caso::Conceitual` (ex3, ex4: só a letra é
     conferida no teste; o texto, pelo crítico). Para `DoisTipos` o teste resolve **duas vezes**: pela suposição
     (`falta = total − n·pesos[suposto]`, divisível pela diferença dos pesos, contagens ≥ 0) e por enumeração
     (`(0..=n)` todas as divisões); as duas têm de concordar (0 ou 1 solução). Depois compara com o JSON:
     numérica → `resposta.aceita(&Numero::inteiro(esperado))`; múltipla escolha com solução → o texto da alternativa
     correta é `esperado.to_string()` e nenhuma outra alternativa tem esse texto; sem solução → a alternativa correta
     começa com `"Nenhum"`. `Formula`: a correta é `"(p − 2n) ÷ 2"` e `(p − 2n) / 2` bate com a enumeração para todo
     `1 ≤ n ≤ 50` e `p` par em `[2n, 4n]`. `PatasPossiveis`: das 5 alternativas só a correta é par e está em
     `[20, 40]`. Ao fim, `assert_eq!` entre o conjunto de ids da tabela e o de `aula.perguntas()` (nenhuma pergunta
     escapa da conferência).
   - `erros_numericos_recalculados`: em `DoisTipos` numéricos, o valor ligado a `e-outra-quantidade` é a contagem do
     outro tipo (o que não é `pede`) e o ligado a `e-esquece-dividir` é `|total − n·pesos[suposto]|` (o que falta, sem
     dividir: 24 em a1, 30 em v1, 50 em s1, 65 em p2). Os demais valores de erro (e os de `v-inv` e das múltiplas
     escolhas) são conferidos à mão pelo crítico com as derivações entre parênteses no roteiro.
   - `contagens_da_aula`: etapas na `ORDEM_ETAPAS`; minutos `[4, 4, 12, 12, 3, 8]`, soma 43 e dentro de
     `AULA_MINUTOS_MIN..=AULA_MINUTOS_MAX`; cada etapa dentro da faixa da metodologia 4.2 (revisão 3–5, âncora 3–5,
     exploração 10–12, variação 10–12, síntese 2–3, prática 5–8); variação = `VARIACAO_MAX` (8), saída 3, prática 5
     (base 1, variação 2, extensão 2), verificação 8, âncora 1; 6 erros previstos (≥ 3); 6 referências; 4 regiões e
     16 entradas.
   - `sequencia_de_variacao_segue_o_mini_roteiro_c`: ids na ordem `v1, v-inv, v2, v3, v4, v5, v6, v7` e as categorias
     e padrões de Marton da tabela do roteiro.
   - `catalogo_usa_a_piloto`: `catalogo::AULA_EM_USO_JSON == std::fs::read_to_string(<arquivo>)`.
   Sem o passo 1 o teste não acha o arquivo; com qualquer gabarito, contagem ou ordem errados, o `assert` aponta a
   pergunta.
3. **Trocar a aula em uso** — arquivos: `crates/olimpic-core/src/catalogo.rs` (`AULA_EM_USO_JSON =
   include_str!("../../../aulas/galinhas-e-coelhos.json")`; doc do módulo sem o "até a aula piloto existir"; teste
   `aula_em_uso_e_valida` passa a esperar `"Galinhas e coelhos: o método da suposição"`), `aulas/LEIA-ME.md` (seção
   "Qual aula a sala dá": a piloto; a mínima é só dos testes) — teste: `aula_em_uso_e_valida` (falha com a mínima) e
   `catalogo_usa_a_piloto` do passo 2.
4. **Textos da legenda num lugar só (core)** — arquivos: `crates/olimpic-core/src/motor/atendimento.rs`,
   `crates/olimpic-core/src/motor/mod.rs`. Extrair `pub fn fala_acerto(p: &Pergunta) -> String` (o
   `format!("Isso mesmo! {}", ...)` atual passa a chamá-la) e criar `pub fn textos_da_legenda(aula: &Aula) ->
   Vec<String>`: as falas dos passos, a `reacao` de cada erro previsto, `fala_acerto` de cada pergunta e
   `fala_erro_emergente()`; reexportar em `motor`. — teste (unitário, com a mínima): a lista tem
   `falas + erros + perguntas + 1` itens e contém `"Isso mesmo! 16 ÷ 2 = 8."` e a reação de `e-soma-metade`; o teste
   existente `legenda_mostra_a_fala_do_feedback` continua passando (prova que a extração não mudou a fala).
5. **Sala com a aula injetada (app)** — arquivos: `crates/olimpic-app/src/interacao.rs` (novo
   `pub fn com_aula(aula: Arc<AulaValida>, caderno: CadernoErros) -> Self`; `com_caderno(c)` vira
   `Self::com_aula(catalogo::aula_em_uso(), c)`), `crates/olimpic-app/tests/comum/mod.rs` (`aula_minima()` lê
   `../olimpic-core/tests/fixtures/aulas/minima.json` via `CARGO_MANIFEST_DIR`, um carregador só para os testes do
   app; `em_aula` e `em_aula_com` passam a montar a sala com `com_aula(aula_minima(), ...)`; novo
   `em_aula_em_uso(w, h)` com `EstadoCena::default()`), `crates/olimpic-app/tests/motor_aula.rs`
   (`quadro_final_cabe_nas_regioes` usa `em_aula_em_uso` e `catalogo::aula_em_uso()`; doc das constantes diz
   "fixture mínima") e o doc do topo de `crates/olimpic-app/tests/interacao_aluno.rs` se citar a aula em uso. —
   teste: os 13 testes de `motor_aula.rs` e os de `interacao_aluno.rs` continuam passando (sem este passo, a troca do
   passo 3 quebra `para_na_pergunta_e_pular_segue`, `escreve_na_regiao_planejada`, `mc_certa_mostra_correto_e_segue`,
   `caderno_persiste_ida_e_volta` etc., que dependem dos textos e tempos da mínima); `quadro_final_cabe_nas_regioes`
   passa a medir as 16 entradas da piloto nas 7 resoluções de referência.
6. **Testes de tela da piloto** — arquivos: `crates/olimpic-app/tests/aula_piloto.rs` (novo). Textos lidos de
   `catalogo::aula_em_uso()` (nada copiado do JSON além do título, que prova que é a piloto):
   - `sala_da_a_aula_piloto`: em `T0 + 8` a lousa mostra `"Galinhas e coelhos: o método da suposição"` e a legenda, a
     1ª fala da aula.
   - `piloto_percorre_as_25_perguntas_em_ordem`: com `pergunta_ativa` + "Pular pergunta" até `Situacao::Concluida`;
     a lista de ids visitados é igual a `aula.perguntas()` (25) e, parado em `v7`, aparece `"Variação 8 de 8"`.
   - `erro_previsto_na_ancora_mostra_diagnostico_e_reacao`: em `a1`, digitar `24` + Enter → nó
     `"Diagnóstico — Execução: {descricao de e-esquece-dividir}"` e a `reacao` dentro da faixa da aula.
   — falham com a mínima em uso (título, 25 perguntas, "de 8") e se um erro previsto da piloto não estiver ligado.
7. **Legenda cabe** — arquivos: `crates/olimpic-app/src/cena.rs`: extrair o recuo da faixa
   (`shrink2(egui::vec2(8.0, 1.0))` de `desenhar_faixa`) para `const RECUO_FAIXA: egui::Vec2` usado no desenho e no
   teste; teste unitário `textos_da_legenda_da_aula_em_uso_cabem`: para cada `(w, h)` de `RESOLUCOES_DE_REFERENCIA`
   e cada texto de `motor::textos_da_legenda(aula_em_uso)`, o galley em `FontId::proportional(FONTE_MINIMA_FAIXA)`
   na largura da legenda menos o recuo tem `rows ≤ l.legenda_linhas` e altura ≤ a da legenda menos o recuo. —
   falha com uma explicação de 200 caracteres (ex.: a explicação longa original de V4), passa com o roteiro.
8. **Portão e conferência** — `bash scripts/check.sh --quick` no worktree; rodar os comandos do aceite; anotar no
   commit as contagens obtidas.

## Paralelismo
Sequencial. O passo 3 (trocar a aula em uso) quebra os testes de tela que dependem da mínima até o passo 5 existir, e
os passos 6 e 7 dependem do JSON do passo 1; separar em worktrees exigiria mergear um branch com o portão vermelho.
O trabalho pesado é a escrita do JSON (passo 1), que não tem o que paralelizar.

## Ordem de merge
feat/aula-piloto

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin validar-aula -- aulas/galinhas-e-coelhos.json`
      → código 0 e `ok: aulas/galinhas-e-coelhos.json — Galinhas e coelhos: o método da suposição (6 etapas, <N> passos, 25 perguntas)`
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → código 0 (a pasta inteira)
- [ ] `cargo test -p olimpic-core --test aula_piloto` → 5 testes passam (`gabaritos_recalculados_a_partir_dos_dados`,
      `erros_numericos_recalculados`, `contagens_da_aula`, `sequencia_de_variacao_segue_o_mini_roteiro_c`,
      `catalogo_usa_a_piloto`)
- [ ] `jq '[.etapas[].passos[].pergunta | select(. != null) | .uso] | group_by(.) | map({(.[0]): length}) | add' aulas/galinhas-e-coelhos.json`
      → `{"ancora":1,"pratica":5,"saida":3,"variacao":8,"verificacao":8}`
- [ ] `jq '[.etapas[].minutos] | add' aulas/galinhas-e-coelhos.json` → `43`; `jq '[.etapas[].minutos]'` → `[4,4,12,12,3,8]`
- [ ] `jq '.erros_previstos | length' aulas/galinhas-e-coelhos.json` → `6`; `jq '.referencias | length'` → `6`;
      `jq '[.quadro.regioes[].entradas[]] | length'` → `16`
- [ ] `cargo test -p olimpic-core catalogo` → `aula_em_uso_e_valida` passa com o título da piloto
- [ ] `cargo test -p olimpic-app --test motor_aula` → todos passam, incluindo `quadro_final_cabe_nas_regioes` (piloto,
      7 resoluções) e `fontes_tem_glifo_de_todo_texto_da_aula_em_uso` (piloto)
- [ ] `cargo test -p olimpic-app --test aula_piloto` → 3 testes passam; `cargo test -p olimpic-app --test interacao_aluno` → todos passam (com a mínima)
- [ ] `cargo test -p olimpic-app --lib textos_da_legenda_da_aula_em_uso_cabem` → passa
- [ ] `grep -c 'aulas/galinhas-e-coelhos.json' crates/olimpic-core/src/catalogo.rs` → ≥ 1 e
      `grep -c 'minima.json' crates/olimpic-core/src/catalogo.rs` → `0`
- [ ] `scripts/check.sh` passa (portão completo: inclui clippy WASM, `trunk build` e o smoke headless)
- [ ] **Roteiro manual (para o usuário avaliar no item 9)** — `bash scripts/app.sh serve` e abrir
      `http://localhost:8080` no navegador do Windows (se não abrir: `bash scripts/app.sh serve -- --address 0.0.0.0`):
      1. Arraste Ana (ou Tab, Enter, Enter) para uma carteira; a contagem de 5 s termina e a lousa mostra
         "Galinhas e coelhos: o método da suposição".
      2. Revisão: responda 35 × 2 com `70`; em r2 responda `4` e veja o diagnóstico "Conceito" e a reação na legenda.
      3. Âncora: responda `24` → "Diagnóstico — Execução" e a fala "Cada troca de galinha por coelho dá só 2 patas a
         mais..."; depois `12` → "Correto!".
      4. Exploração: as 4 soluções entram na região "Quatro soluções"; a fala liga a suposição à álgebra; a âncora
         ganha a resposta e a conferência (23 × 2 + 12 × 4 = 94).
      5. Variação: 8 itens, o painel mostra "Variação 1 de 8" ... "Variação 8 de 8"; em V5 escolha `12,5` e veja a
         reação sobre "meio animal"; V7 pede a fórmula.
      6. Síntese: a lousa termina com as 4 regiões completas, sem nada apagado (use `A` para avançar etapa e `+` para
         acelerar, se quiser).
      7. Prática: 3 itens de saída (uma tentativa) e 5 problemas; o resumo diz se o domínio foi alcançado; `C` abre o
         caderno de erros com as questões erradas.
      O que avaliar: a ordem das etapas, se as 4 soluções ficam ligadas, se cada variação muda uma coisa só, a
      dificuldade dos 5 problemas (OBMEP N1), o tom das falas e reações e o quadro final.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Entrada do quadro não cabe na fatia em 1280×720 (coluna de ~160 px, 4 entradas de ~30 px) | média | Textos ≤ 45 caracteres já planejados; `quadro_final_cabe_nas_regioes` é o árbitro; encurtar o texto (nunca mudar o número) até passar |
| Fala, reação ou "Isso mesmo! + explicação" maior que 2 linhas da legenda | média | Todos os textos do roteiro foram contados (máx. 119 caracteres); teste do passo 7 mede na fonte mínima em todas as resoluções |
| Glifo ausente (pinyin, ideograma, aspas especiais) | baixa | Nada de pinyin nem ideograma no JSON; `fontes_tem_glifo_de_todo_texto_da_aula_em_uso` cobre o JSON inteiro |
| Gabarito ou alternativa errada passa despercebida | baixa | Teste do passo 2 resolve cada problema por suposição **e** por enumeração e exige que toda pergunta esteja na tabela; o crítico confere a coluna de derivação dos erros à mão |
| Referência inventada ou nível trocado | baixa | As 6 referências foram abertas nos PDFs oficiais (links acima); `referencia-prova` do validador confere prova e nível contra `PROVAS_ALVO` |
| Testes de mecânica do app quebram ao trocar a aula em uso | alta sem o passo 5 | Passo 5 injeta a mínima nesses testes; a piloto ganha testes próprios (passo 6) |
| A voz lê mal `×`, `÷`, `−` nas explicações faladas no acerto | média | Falas do roteiro sem símbolos; nas explicações o símbolo fica (o painel precisa dele). Registrar no relatório para o usuário julgar no item 9 |
| Problemas fáceis ou difíceis demais para o N1 | média | p1–p3 no nível das questões 1–10 da 1ª fase; p4 e p5 trazem uma ideia nova (par de tipos; condição removida), como as questões do meio da prova; o usuário avalia no item 9 |

## Ressalvas pendentes afetadas
Nenhuma. (A D9 de `interacao-aluno`, predicado de vencimento duplicado no caderno, não é tocada.)
