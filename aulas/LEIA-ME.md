# Aulas

Esta pasta guarda as aulas do curso: **um JSON por aula**. O `cargo test` valida todas (teste
`aulas_do_repositorio_sao_validas`, em `crates/olimpic-core/tests/validar_aula.rs`), então uma aula malformada
quebra o portão.

Validar à mão:

```bash
source scripts/cargo-env.sh
cargo run -q -p olimpic-core --bin validar-aula -- aulas            # a pasta inteira
cargo run -q -p olimpic-core --bin validar-aula -- aulas/x.json     # um arquivo
cargo run -q -p olimpic-core --bin validar-aula -- --regras         # as regras do validador
```

O formato (campos, passos, regras) está descrito no doc de `crates/olimpic-core/src/aula/mod.rs`. Uma aula mínima e
válida, para copiar, é `crates/olimpic-core/tests/fixtures/aulas/minima.json` (conteúdo de teste, não é do curso).
Como o aluno responde (tentativas, feedback, o que a `reacao` e o `erro` das alternativas fazem): seção "Como o aluno
responde" do mesmo doc.

**Qual aula a sala dá:** a que `olimpic_core::catalogo::aula_em_uso()` carrega (constante `AULA_EM_USO_JSON`): a aula
piloto, `aulas/galinhas-e-coelhos.json`. As demais aulas desta pasta já são validadas e testadas como as do curso, mas
**só aparecem na sala quando o item 13 do `ROADMAP.md` (a sala escolher a aula pelo mapa) estiver feito**. A fixture
mínima só serve aos testes de mecânica (motor, atendimento e telas). Os gabaritos da piloto são recalculados pelo teste
`crates/olimpic-core/tests/aula_piloto.rs`.

## Como escrever uma aula do curso

O procedimento completo (estrutura da aula, falas e voz, números nas respostas, contas conferidas, referências, marcar a
aula no mapa) está em `docs/planos/aulas-lotes.md`. Em resumo, uma aula do curso nasce com **três** coisas, no mesmo
commit:

1. o JSON em `aulas/` e o id dela em `topicos[].aulas` do mapa (à mão, no tópico certo);
2. o teste genérico, que já roda sobre toda aula da pasta, sem nada a acrescentar:
   `crates/olimpic-core/tests/aulas_do_curso.rs` (nome do arquivo, minutos da metodologia, âncora sem pergunta, exposição
   antes das perguntas, falas curtas e voz sem símbolo cru, letras e siglas na voz, gabaritos coerentes, referências
   reais e da amostra, variação no tamanho pedido). `cada_regra_acusa_o_defeito` prova que cada regra reclama do defeito
   certo;
3. o teste das contas **da aula**, no módulo dela, dentro da pasta de testes do bloco
   (`crates/olimpic-core/tests/aulas_<bloco>/<aula>.rs`, ligado em `main.rs`): uma tabela com os dados de cada
   pergunta, o gabarito refeito por força bruta e por um segundo caminho (o método da aula), os valores de erro
   refeitos a partir da regra de cada erro e as contas da exposição montadas com `format!`. O esqueleto é **comum**
   (`crates/olimpic-core/tests/comum/aulas.rs`); o módulo da aula só tem os dados e o que é só dela:
   - `Caso<E, V>`: `Conta`, `Num` e `Alts` (os casos numéricos comuns; `V` é `i64` ou `Numero`, para frações) e
     `Proprio(E)` para o caso da aula; `casos()` devolve `Vec<Linha<E>>` (id, trechos do enunciado, caso);
   - `confere_gabaritos(aula, &casos(), |p, id, e| ...)` refaz todos os gabaritos (o closure só cuida dos `Proprio`);
     `confere_formulas(p, &TABELA, |dado| ...)` serve às alternativas de texto (fórmulas, pares, contas): só a correta
     passa na conta refeita; `confere_alternativas_por(p, &alternativas, |valor| ...)` faz o mesmo para alternativas
     que dizem um número (confere a ordem, o erro de cada uma, que só a correta serve e o gabarito);
   - `confere_erros_da_aula(aula, &casos(), erros_do_proprio, previstos, conferidos)` confere os erros do JSON contra a
     tabela, sem truncar valores. No `erros_do_proprio` do bloco, use `erros_com_valor(&erros)` (erros numéricos),
     `erros_das_alternativas(&alternativas)` (alternativas numéricas com erro) e `erros_sem_valor(ids)` (alternativas de
     texto): nada de refazer esses mapeamentos à mão;
   - `confere_estrutura_padrao(aula, [práticas], erros_previstos)` confere minutos, usos, práticas, referências e quadro;
   - `confere_variacao`, `confere_quadro`, `falas_da_exposicao`, `permutacoes`... para o resto.
   Padrão que aparece pela segunda vez vai para lá.

Regras de escrita que o teste cobra:

- **Números:** resposta numérica **abaixo de 1000** (o ponto do milhar seria lido como decimal); número maior só em
  múltipla escolha, escrito com o ponto do milhar (`1.075`).
- **Letras:** só consoantes, e nos textos falados **separadas por espaço** ("B C + C B = D B D"); o quadro, que não é
  falado, pode usar a forma compacta ("BC + CB = DBD"). Letra colada num dígito (`C7`) ou duas maiúsculas coladas
  seriam soletradas errado.
- **Referências:** a observação começa com "Só a estrutura:" e ao menos uma referência é questão da amostra do tópico no
  mapa. Nunca se copia enunciado nem PDF.

Para ver o que falta, `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` mostra as aulas feitas por
bloco do item 11.

## Mapa curricular

Toda aula nova entra em `topicos[].aulas` de `curriculo/mapa-curricular.json`, no tópico certo (o mapa diz o que o
curso ensina, em que ordem e quantas aulas cada tópico prevê; ver `docs/mapa-curricular.md`). O teste
`aulas_do_repositorio_estao_no_mapa` (em `crates/olimpic-core/tests/curriculo.rs`) confere que toda aula desta pasta
está no mapa e que todo id do mapa tem um arquivo aqui. Escrever um bloco `aulas-…` do item 11 é escrever as aulas dos
tópicos desse bloco, na ordem dele.

## Perguntas

Mudou o enunciado ou o gabarito de uma pergunta? Dê a ela um id novo: o caderno de erros guarda cada erro por
(aula, pergunta), e com o mesmo id o erro antigo ficaria com o enunciado velho e a resposta nova.

## Falas e voz

O professor fala as `fala` de cada passo e o enunciado de cada pergunta (com a voz ligada, `texto_falado` e `trechos`,
em `crates/olimpic-core/src/voz.rs`). Para a fala soar como conversa:

- cada `fala` tem **até 100 caracteres** e é escrita **como se fala** ("O primeiro caminho é a tabela.", não
  "Primeiro caminho, a tabela."), falando com **você** (a sala tem um aluno), não com a turma;
- **unidades por extenso** ("metros", "reais", não "m"): uma letra solta é lida como variável (`g` vira
  "gê", `2c` vira "2 cê"), e por isso "5 m" seria lido "5 eme";
- os símbolos `× ÷ − = + ≈ < >`, `1/2`, `x²`, `f(x)`, os parênteses, o real (`R$ 10`, `R$ 3,00`, `R$ 1.500,00`) e
  números como `1.500` **podem ficar**: `texto_falado` os lê por extenso ("35 × 2 = 70" → "35 vezes 2 é igual a 70";
  "R$ 10,50" → "10 reais e 50 centavos"; "1/2" → "1 sobre 2"; "x²" → "xis ao quadrado"). O `/` só é lido como
  "sobre" entre dígitos;
- os testes `falas_de_toda_aula_curtas_e_voz_sem_simbolo_cru` e `letras_e_siglas_de_toda_aula_na_voz` (core, sobre
  **todas** as aulas), `textos_da_legenda_das_aulas_cabem` (app, `src/cena.rs`), `quadro_final_de_cada_aula_cabe_nas_regioes`
  e `fontes_tem_glifo_de_todo_texto_das_aulas` (app, `tests/motor_aula.rs`) conferem os textos de cada aula: nenhum símbolo
  cru chega à voz, tudo cabe na legenda e no quadro, e a fonte tem glifo de todo caractere.
