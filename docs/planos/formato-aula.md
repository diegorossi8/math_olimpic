# Plano: formato-aula

**Item do roadmap:** Formato de aula (esquema): tipos e validador do JSON de uma aula (as 6 etapas, falas, conteúdo da
lousa, sequência de variação com função de cada item, erros previstos, perguntas com gabarito e explicação, itens de
saída, referência da prova inspiradora); testes que rejeitam aula malformada.
**Tipo de entrega:** codigo   **Data:** 2026-12-05

## Objetivo
Uma aula passa a ser um arquivo JSON que o `olimpic-core` carrega em tipos Rust (`aula::carregar`) e valida contra a
metodologia (seções 2.2, 2.4, 4.2, 6.2 e 6.3). O validador devolve **todas** as violações, em português, com o caminho do
campo (ex.: `etapas[3].passos[2].pergunta.variacao.funcao: ...`). Além disso, o binário
`cargo run -p olimpic-core --bin validar-aula -- <arquivo|pasta>...` valida aulas pelo terminal, e o `cargo test`
valida todas as aulas de `aulas/`, o que já põe essa validação dentro do portão. O formato serve ao motor (item 6), que
percorre `etapas → passos`, à interação (item 7), que confere respostas e liga cada resposta errada a um erro previsto,
e à aula piloto (item 8).

## Fora do escopo
- O motor da aula (item 6): percorrer os passos no tempo, desenhar o quadro, legenda, voz, controles. `sessao.rs` e
  `ConteudoLousa` **não mudam** (o motor é quem vai consumir `EventoSessao::AulaIniciada` e um `AulaValida`).
- A interação do aluno e o caderno de erros (item 7). Daqui sai só o que o validador já precisa para fazer seu trabalho
  e o item 7 vai reaproveitar: `Numero::ler` e `RespostaNumerica::aceita`.
- A aula piloto "Galinhas e coelhos" (item 8). Aqui entra só a fixture **mínima** de teste (tema "soma e diferença"),
  que não é conteúdo do curso.
- Carregar aulas no app (`include_str!` ou outro meio) e mexer em `crates/olimpic-app`.
- Figuras, tabelas, LaTeX ou imagens no quadro. A entrada do quadro é texto (com `\n`).
- Campo para o tipo de variação de Gu (conceitual ou procedimental). A sequência da etapa 4 é variação de problema por
  construção, e as `categorias` já marcam padrão, não padrão e contraexemplo.
- Conferir mecanicamente que "muda uma coisa por vez" ou que o enunciado é original. Isso é trabalho do crítico
  (rubrica `conteudo`) no item 8.
- Mudar `scripts/check.sh` ou `scripts/check.local.sh` (ver o passo 1).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `identidade::PROVAS_ALVO` (nomes "OBMEP", "Canguru de Matemática Brasil", "OBM", "OPM") | `crates/olimpic-core/src/identidade.rs` | É a **única** lista de provas: `referencia.prova` tem de ser igual ao `nome` de uma delas (regra `referencia-prova`). Nenhuma lista nova de provas |
| Checagem de arquitetura `olimpic_arquitetura_core` | `scripts/check.local.sh` | Continua igual: a regex proíbe só `egui|eframe|winit|web-sys|wasm-bindgen|glow`. `serde*`, `itoa`, `memchr` e `ryu`/`zmij` passam, e o caso `t_caminho_nao_conta` de `scripts/test-check-local.sh` já usa `serde` como dependência permitida |
| `[workspace.dependencies]` | `Cargo.toml` | As versões de `serde`, `serde_json` e `serde_path_to_error` entram só ali (regra 4) |
| Padrão `tests/comum/mod.rs` | `crates/olimpic-app/tests/comum/mod.rs` | O mesmo padrão em `crates/olimpic-core/tests/comum/mod.rs`, com os auxiliares compartilhados pelos dois testes de integração novos |
| `[lints] workspace = true` | `crates/olimpic-core/Cargo.toml` | Já vale para o binário novo (`unsafe` proibido, clippy) |

Não há código de JSON, número racional nem validação no repositório (`grep -rn "serde\|Deserialize" crates` não acha
nada). Tudo nasce aqui num único módulo, `aula`.

## O formato (decidido aqui; o doc-comment de `aula/mod.rs` é a referência para quem escreve aulas)

Enums **externamente marcados** (o padrão do serde), para o caminho do erro atravessar o enum. `deny_unknown_fields`
em todas as structs: um campo com erro de digitação, como `"funçao"`, é rejeitado. Os campos opcionais usam
`#[serde(default, skip_serializing_if = "Option::is_none")]`.

```jsonc
{
  "versao_formato": 1,
  "id": "soma-e-diferenca-minima",          // kebab-case
  "titulo": "…", "topico": "…",
  "plano": { "ponto_central": "…", "ponto_dificil": "…", "ponto_chave": "…", "pre_requisito": "…" }, // 重点/难点/关键 (2.4, 6.3)
  "referencias": [ { "id": "ref-…", "prova": "OBMEP", "nivel": "Nível 1", "ano": 2019,
                     "fase": 1, "questao": 5, "observacao": "o que foi aproveitado (estrutura, não o enunciado)" } ],
  "erros_previstos": [ { "id": "e-…", "tipo": "conceito", "descricao": "…", "origem": "…", "reacao": "…" } ],
  "quadro": { "regioes": [ { "id": "q-ancora", "titulo": "Problema-âncora",
                             "entradas": [ { "id": "q-ancora-1", "texto": "Soma 20, diferença 4" } ] } ] },
  "etapas": [
    { "etapa": "revisao", "minutos": 4, "passos": [
        { "fala": "Vamos lembrar…" },
        { "escrever": "q-ancora-1" },
        { "pausa": 20 },
        { "pergunta": {
            "id": "a1", "uso": "ancora", "enunciado": "…",
            "resposta": { "numerica": { "valor": "12", "tolerancia": "0", "unidade": "…",
                                        "erros": [ { "valor": "10", "erro": "e-soma-metade" } ] } },
            // ou: "resposta": { "multipla_escolha": { "alternativas": [ {"texto": "…", "erro": "e-…"}, …5 ], "correta": "C" } }
            "explicacao": "…",
            "referencia": "ref-…",               // obrigatória em uso ancora e pratica
            "variacao": { "funcao": "…", "muda": "…", "permanece": "…",
                          "categorias": ["impossibilidade"], "padrao": "contraste",
                          "formato": "um_problema_muitas_variacoes" },   // obrigatória se e só se uso = variacao
            "nivel": "base"                       // obrigatório se e só se uso = pratica
        } },
        { "apagar": "q-ancora-1" }                 // só aceito no fim da aula (regra quadro-apagado-no-meio)
    ] },
    … as 6 etapas, nesta ordem: revisao, ancora, exploracao, variacao, sintese, pratica_individual
  ]
}
```

Tipos Rust (`Debug, Clone, PartialEq, Serialize, Deserialize`; os enums sem dados também `Copy, Eq`):
- `Aula { versao_formato: u32, id, titulo, topico: String, plano: Plano, referencias: Vec<Referencia>, erros_previstos: Vec<ErroPrevisto>, quadro: Quadro, etapas: Vec<Etapa> }`.
- `Plano { ponto_central, ponto_dificil, ponto_chave, pre_requisito: String }`.
- `Referencia { id, prova, nivel: String, ano: u16, fase: Option<u8>, questao: Option<u16>, observacao: String }`.
- `ErroPrevisto { id, tipo: TipoErro, descricao, origem, reacao: String }`, com
  `TipoErro { Leitura, Conceito, Estrategia, Execucao, Verificacao }` (os tipos do caderno de erros da seção 6.2; o item
  7 reaproveita). `TipoErro::nome()` devolve "Leitura do enunciado", "Conceito", "Estratégia", "Execução" e
  "Verificação".
- `Quadro { regioes: Vec<Regiao> }`, `Regiao { id, titulo, entradas: Vec<EntradaQuadro> }`, `EntradaQuadro { id, texto }`.
  A posição de cada entrada no quadro final é a ordem declarada. O quadro é desenhado de antemão (6.3).
- `Etapa { etapa: TipoEtapa, minutos: u8, passos: Vec<Passo> }`, com
  `TipoEtapa { Revisao, Ancora, Exploracao, Variacao, Sintese, PraticaIndividual }`, mais
  `pub const ORDEM_ETAPAS: [TipoEtapa; 6]` e uma tabela única de propriedades em `impl TipoEtapa`:
  - `nome()`: "Revisão", "Problema-âncora", "Exploração guiada", "Prática com variação", "Síntese" e "Prática
    individual". O item 6 vai mostrar estes nomes;
  - `usos_permitidos() -> &'static [UsoPergunta]`: revisao, exploracao e sintese aceitam `[Verificacao]`; ancora aceita
    `[Ancora, Verificacao]`; variacao aceita `[Variacao, Verificacao]`; pratica_individual aceita `[Saida, Pratica]`;
  - `exige_escrita() -> bool`: `true` para exploracao e sintese (formalização e síntese no quadro, 4.2).
- `Passo { Fala(String), Escrever(String), Pausa(u16), Pergunta(Pergunta), Apagar(String) }`, serializado em snake_case.
  `Escrever` e `Apagar` levam o id de uma `EntradaQuadro`, e `Pausa` leva segundos. Só `Pergunta` tem id próprio.
- `Pergunta { id, uso: UsoPergunta, enunciado, resposta: Resposta, explicacao: String, referencia: Option<String>, variacao: Option<Variacao>, nivel: Option<NivelPratica> }`.
  `UsoPergunta { Verificacao, Ancora, Variacao, Saida, Pratica }`. `NivelPratica { Base, Variacao, Extensao }` (os
  três níveis da tarefa, 6.3).
- `Resposta { MultiplaEscolha(MultiplaEscolha), Numerica(RespostaNumerica) }`.
  `MultiplaEscolha { alternativas: Vec<Alternativa>, correta: Letra }`, `Alternativa { texto: String, erro: Option<String> }`,
  `Letra { A, B, C, D, E }` (a alternativa de índice i é a letra i).
  `RespostaNumerica { valor: Numero, tolerancia: Option<Numero>, unidade: Option<String>, erros: Vec<RespostaErrada> }`
  (`erros` com `#[serde(default)]`), `RespostaErrada { valor: Numero, erro: String }`.
- `Variacao { funcao, muda, permanece: String, categorias: Vec<CategoriaVariacao>, padrao: PadraoMarton, formato: FormatoVariacao }`:
  - `CategoriaVariacao { Padrao, NaoPadrao, Contraexemplo, Impossibilidade, CasoLimite, Inversao, MudancaDeContexto, Generalizacao }`;
  - `PadraoMarton { Contraste, Separacao, Generalizacao, Fusao }`;
  - `FormatoVariacao { UmProblemaMuitasVariacoes, UmProblemaMuitasSolucoes, MuitosProblemasUmaSolucao }` (一题多变,
    一题多解 e 多题一解).
- `Numero`: racional exato, normalizado (`num: i64`, `den: i64 > 0`, mdc 1). `Numero::ler(&str)` aceita inteiro (`"12"`,
  `"-3"`), decimal com vírgula ou ponto (`"4,5"`, `"4.5"`) e fração (`"7/2"`, `"-7/2"`), com espaços nas pontas. Rejeita
  vazio, `"1/0"`, `"1e3"`, `"1,2,3"`, `"abc"` e numerador ou denominador maior que 10⁹ depois de reduzir. Com esse
  limite, as contas de comparação em `i128` não estouram. No JSON o número é **texto**: `Deserialize` lê uma string e
  dá um erro customizado em português; `Serialize` escreve `"9/2"` ou `"12"`.
  `RespostaNumerica::aceita(&self, n: &Numero) -> bool` dá `|n − valor| ≤ tolerancia` (sem tolerância, igualdade
  exata). Assim, `"4,5"`, `"9/2"` e `"45/10"` são a mesma resposta.
- `AulaValida(Aula)` (campo privado): só nasce por `carregar` ou por `AulaValida::nova(aula)`. Tem
  `pub fn aula(&self) -> &Aula`. O motor do item 6 vai receber `&AulaValida`.
- `Aula::passos(&self) -> impl Iterator<Item = (usize, usize, &Passo)>` (índice da etapa, índice do passo, passo).
  É o percurso único usado pelo validador e, depois, pelo motor.

### Regras do validador (cada uma com código kebab-case; caminho no formato do `serde_path_to_error`)

Constantes em `aula/mod.rs`: `VERSAO_FORMATO = 1`, `VARIACAO_MIN = 4`, `VARIACAO_MAX = 8`, `SAIDA_MIN = 3`,
`ERROS_PREVISTOS_MIN = 2`, `ALTERNATIVAS = 5`, `PAUSA_MAX_S = 600`, `ANO_MIN = 1950` e `ANO_MAX = 2100`. A faixa do ano é
só uma faixa de sanidade, sem pretensão de data histórica.

| # | Código | Rejeita | Base |
|---|---|---|---|
| 1 | `json` | Sintaxe quebrada, campo ausente (ex.: pergunta sem `resposta`, erro sem `reacao`), campo desconhecido, tipo errado, número inválido, texto sobrando depois do JSON | — |
| 2 | `versao-formato` | `versao_formato` ≠ 1 | — |
| 3 | `id-invalido` | Id fora de `^[a-z0-9]+(-[a-z0-9]+)*$` (aula, referências, erros, regiões, entradas e perguntas) | — |
| 4 | `id-duplicado` | Id repetido no espaço único (referências, erros, regiões, entradas e perguntas), apontado na **segunda** ocorrência | — |
| 5 | `referencia-inexistente` | `escrever`/`apagar` para entrada que não existe; `erro` de alternativa ou de resposta numérica que não existe; `referencia` que não existe | — |
| 6 | `texto-vazio` | Texto obrigatório vazio ou só com espaços: títulos, plano, falas, enunciado, explicação, `funcao`, `muda`, `permanece`, `descricao`, `origem`, `reacao`, `observacao`, `nivel`, texto de entrada, texto de alternativa, `unidade` presente | 2.2, 2.4 |
| 7 | `etapas-ordem` | `etapas` diferente de exatamente as 6 de `ORDEM_ETAPAS`, nesta ordem (faltando, sobrando, repetida ou trocada). A mensagem lista as esperadas e as encontradas pelos `nome()` | 4.2 |
| 8 | `etapa-vazia` | Etapa sem passos. Para essa etapa, as regras 10, 11 e 12 não são cobradas (o erro já está dito) | 4.2 |
| 9 | `etapa-minutos` | `minutos` = 0 | 4.2 |
| 10 | `revisao-sem-pergunta` | Revisão sem nenhuma pergunta (a revisão recupera o pré-requisito de forma ativa) | 4.2, 6.3 |
| 11 | `etapa-sem-quadro` | Exploração ou síntese sem nenhum `escrever` | 4.2 |
| 12 | `ancora-unica` | Etapa âncora sem exatamente 1 pergunta de uso `ancora` | 4.2 |
| 13 | `referencia-ausente` | Pergunta de uso `ancora` ou `pratica` sem `referencia` (a referência da prova inspiradora) | CLAUDE.md |
| 14 | `uso-fora-da-etapa` | Pergunta com `uso` fora de `TipoEtapa::usos_permitidos()` | 4.2 |
| 15 | `campo-do-uso` | `variacao` ausente com uso `variacao` (item sem função declarada) ou presente em outro uso; `categorias` vazia; `nivel` ausente com uso `pratica` ou presente em outro uso | 2.2, 6.3 |
| 16 | `variacao-quantidade` | Número de perguntas de uso `variacao` fora de 4..=8 | 6.3 |
| 17 | `variacao-cobertura` | Falta na sequência ao menos um `nao_padrao`, um `contraexemplo` **ou** `impossibilidade`, uma `inversao` ou uma `generalizacao`. Um erro por falta, com caminho `etapas[i]` | 2.2, 6.3 |
| 18 | `variacao-final` | O último item da sequência não tem `generalizacao` ("a sequência termina em generalização") | 2.2 |
| 19 | `alternativas` | Múltipla escolha sem exatamente 5 alternativas (um erro só; as demais checagens dessa pergunta são puladas), ou com textos repetidos (comparados depois de `trim`) | OBMEP/Canguru |
| 20 | `alternativa-correta-com-erro` | A alternativa correta aponta para um erro previsto | — |
| 21 | `resposta-numerica` | Tolerância negativa; valor de `erros` que o gabarito aceita; valores de `erros` repetidos | — |
| 22 | `erros-previstos-quantidade` | Menos de 2 erros previstos | 6.3 |
| 23 | `erro-previsto-sem-uso` | Erro previsto que nenhuma alternativa nem resposta numérica aponta (o erro previsto existe para ser detectado, item 7) | 2.4 |
| 24 | `saida-quantidade` | Menos de 3 perguntas de uso `saida` | 6.3 |
| 25 | `referencia-sem-uso` | Referência declarada que nenhuma pergunta usa | — |
| 26 | `referencia-prova` | `prova` fora dos nomes de `PROVAS_ALVO`, ou `ano` fora de `ANO_MIN..=ANO_MAX` | ROADMAP |
| 27 | `regiao-vazia` | `quadro.regioes` vazio, ou região sem entradas | 4.2 |
| 28 | `quadro-reescrito` | A mesma entrada escrita duas vezes (reescrever é apagar) | 4.2 |
| 29 | `quadro-incompleto` | Entrada planejada que não foi escrita antes do fim da aula ou antes do primeiro `apagar` (o quadro final mostra a estrutura inteira) | 4.2, 6.3 |
| 30 | `quadro-apagado-no-meio` | `apagar` seguido de qualquer passo que não seja `apagar` (o quadro não se apaga no meio da aula; limpar depois do último passo é aceito) | 4.2 |
| 31 | `pausa-duracao` | `pausa` fora de 1..=600 s | — |

A ordem dos erros é determinística e segue a ordem do documento: raiz, plano, referências, erros previstos, quadro,
etapas (os passos em ordem) e, por fim, as regras globais (16 a 18, 23 a 25 e 29). Os mapas de ids servem só para
consulta; a saída **nunca** sai da iteração de um `HashMap`.

## Passos

1. **Dependências e arquitetura.** Em `Cargo.toml` (raiz), dentro de `[workspace.dependencies]`, acrescentar
   `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"` e `serde_path_to_error = "0.1"`. Em
   `crates/olimpic-core/Cargo.toml`, acrescentar `[dependencies]` com as três (`workspace = true`).

   Justificativa, para o doc de `crates/olimpic-core/src/lib.rs`: o ROADMAP põe "o esquema das aulas (serde +
   validação)" no core. As três crates são Rust puro, sem UI, compilam para `wasm32-unknown-unknown`, e o `serde_derive`
   já está no `Cargo.lock` pelo app. O `serde_path_to_error` dá o caminho do campo nos erros de estrutura.

   Atualizar o doc de `lib.rs`: "sem dependências de interface; serde/serde_json para o formato das aulas" e
   `pub mod aula;`. **Não** mexer em `check.local.sh`: a regex não proíbe serde.

   Arquivos: `Cargo.toml`, `Cargo.lock`, `crates/olimpic-core/Cargo.toml`, `crates/olimpic-core/src/lib.rs`. Teste:
   `bash scripts/test-check-local.sh` dá 4/4, e a etapa "arquitetura (olimpic-core sem UI)" do portão rápido passa com
   a árvore nova. Se alguma dependência de UI entrasse por engano, essa etapa falharia.

2. **`Numero` (racional exato).** Criar `crates/olimpic-core/src/aula/numero.rs` com `Numero`, `Numero::ler`, `Display`,
   `Serialize`/`Deserialize` como string e `RespostaNumerica::aceita` (ou uma função `dentro_da_tolerancia(a, b, tol)`
   que `aceita` usa). Testes unitários no próprio arquivo:
   - `le_inteiro_decimal_e_fracao`: `"4,5"`, `"4.5"`, `"9/2"`, `"45/10"` e `" 9/2 "` são iguais; `"-0"` é igual a `"0"`;
     `"7/-2"` é rejeitado (sinal só na frente).
   - `rejeita_invalidos`: `""`, `"1/0"`, `"abc"`, `"1e3"`, `"1,2,3"`, `"2/"` e `"10000000000"` (mais de 10⁹) dão `Err`.
   - `tolerancia`: com valor `"16,7"` e tolerância `"0,05"`, aceita `"50/3"` (diferença 1/30) e rejeita `"16,6"`
     (diferença 0,1). Sem tolerância, aceita `"12"` e rejeita `"12,0001"`. Os números são os do exemplo do trem da
     seção 3.1.
   - `serde_ida_e_volta`: `"4,5"` vira `"9/2"` ao serializar, e a leitura de `"9/2"` dá o mesmo `Numero`.

   Sem este passo os testes não compilam; uma implementação com `f64` falharia em `le_inteiro_decimal_e_fracao` só por
   sorte de arredondamento, por isso o teste fixa a igualdade exata entre as formas.

3. **Tipos do formato.** Criar `crates/olimpic-core/src/aula/tipos.rs` com todos os tipos da seção "O formato" (e suas
   tabelas `TipoEtapa::{nome, usos_permitidos, exige_escrita}`, `ORDEM_ETAPAS`, `TipoErro::nome`, `Aula::passos`).
   Criar `crates/olimpic-core/src/aula/mod.rs` com:
   - o doc-comment que descreve o formato para quem escreve aulas: campos, como o motor percorre (fala → legenda/voz;
     escrever → revela a entrada na posição planejada; pausa → espera; pergunta → para até a resposta; apagar → só no
     fim) e o apontamento para a fixture mínima e para `validar-aula --regras`;
   - as constantes;
   - os `pub use`.

   Arquivos: `aula/mod.rs`, `aula/tipos.rs`. Testes unitários em `tipos.rs`: `ordem_das_etapas` (`ORDEM_ETAPAS` e os 6
   `nome()` exatos), `usos_por_etapa` (a tabela acima, caso a caso) e `passos_percorre_em_ordem` (numa `Aula` montada
   em código com 2 etapas e 3 passos, o iterador dá `[(0,0),(0,1),(1,0)]`).

4. **Erros em português.** Criar `crates/olimpic-core/src/aula/erro.rs`:
   - `macro_rules! regras` que declara, numa lista única, `enum Regra`, `Regra::TODAS: &[Regra]`,
     `Regra::codigo() -> &'static str`, `Regra::descricao() -> &'static str` (o texto da coluna "Rejeita", curto) e
     `Regra::de_codigo(&str) -> Option<Regra>`, com os 31 códigos da tabela;
   - `pub struct ErroAula { pub caminho: String, pub regra: Regra, pub mensagem: String }` com
     `Display = "{caminho}: {mensagem}"` (caminho vazio aparece como `(raiz)`);
   - `fn de_serde(e: serde_path_to_error::Error<serde_json::Error>) -> ErroAula`. Usa o caminho de `e.path()` (`"."`
     vira `""`), tira o sufixo `" at line L column C"` e põe `(linha L, coluna C)` no fim. Erro de sintaxe ou fim
     inesperado dá `"JSON malformado: …"`. Para os demais aplica `traduzir_serde`, que troca os prefixos:
     - `missing field \`x\`` → `falta o campo \`x\``;
     - `unknown field \`x\`, expected one of …` → `campo desconhecido \`x\`; aceitos: …`;
     - `unknown variant \`x\`, expected one of …` → `valor desconhecido \`x\`; aceitos: …`;
     - `invalid type: A, expected B` → `tipo inválido: A; esperado: B`;
     - `invalid length` → `tamanho inválido`;
     - `invalid value` → `valor inválido`;
     - `duplicate field \`x\`` → `campo repetido \`x\``.

     Mensagem desconhecida passa como veio. A mensagem customizada do `Numero`, que já está em português, passa intacta.

   Testes unitários: `traduz_cada_prefixo` (um caso por linha acima, mais o fallback), `codigos_unicos_e_ida_e_volta`
   (31 códigos distintos, `de_codigo(codigo(r)) == Some(r)` para todo `r` em `TODAS`) e `display_com_caminho`.

5. **Validador e `carregar`.** Criar `crates/olimpic-core/src/aula/validar.rs` com
   `pub fn validar(aula: &Aula) -> Vec<ErroAula>`, que implementa as regras 2 a 31 na ordem descrita, e, em `mod.rs`:
   - `pub fn carregar(texto: &str) -> Result<AulaValida, Vec<ErroAula>>`: um `serde_json::Deserializer::from_str`,
     depois `serde_path_to_error::deserialize`, depois `de.end()` (texto sobrando dá `json`), depois `validar`;
   - `AulaValida::nova`.

   As mensagens citam a seção da metodologia quando a regra vem dela. Exemplos de mensagem exata, conferida em teste:
   - `variacao-cobertura`: `"a sequência de variação não tem nenhum item de inversão (metodologia 2.2 e 6.3)"`;
   - `quadro-apagado-no-meio`: `"o quadro planejado não se apaga no meio da aula; só depois do último passo (metodologia 4.2)"`;
   - `etapas-ordem`: `"esperadas 6 etapas nesta ordem: Revisão, Problema-âncora, Exploração guiada, Prática com variação, Síntese, Prática individual; encontradas: Revisão, Exploração guiada, …"`.

   Os ids usam `BTreeMap`/`HashSet` só para consulta.

   Arquivos: `aula/validar.rs`, `aula/mod.rs`. Teste: passo 6. Testes unitários aqui:
   - `mensagens_exatas` (os três textos acima);
   - `mesma_entrada_mesmos_erros` (`validar` duas vezes numa aula com 5 erros dá a mesma lista, na mesma ordem);
   - `varios_erros_de_uma_vez` (uma aula com `reacao` vazia **e** só 2 itens de saída devolve os dois erros, e não só o
     primeiro).

6. **Fixtures e teste de integração do formato.**
   - `crates/olimpic-core/tests/fixtures/aulas/minima.json`: a aula mínima válida descrita no apêndice A.
   - `crates/olimpic-core/tests/fixtures/aulas-invalidas/<codigo>[-n].json`: **uma ou mais por regra**, cada uma um
     remendo da mínima, no formato
     `{ "descricao": "…", "remendos": [ { "op": "trocar"|"remover"|"inserir", "caminho": "/etapas/3/passos/1", "valor": … } ], "esperado": [ { "regra": "…", "caminho": "…" } ] }`.
     O `caminho` dos remendos é um JSON Pointer; `inserir` com índice de array insere nessa posição, e `-` acrescenta no
     fim. Remendos, e não cópias inteiras da aula, para não duplicar 35 vezes uma aula de ~200 linhas: mudar o formato
     exige mexer só na mínima. O apêndice B lista os casos obrigatórios.
   - `crates/olimpic-core/tests/comum/mod.rs`: `pasta_fixtures()`, `minima_texto()`, `minima_valor()` e
     `aplicar_remendos(valor, &[Remendo])` (~30 linhas, com `serde_json::Value::pointer_mut`). Panics com mensagem clara
     se o caminho do remendo não existir (fixture quebrada).
   - `crates/olimpic-core/tests/formato_aula.rs`:
     - `minima_e_valida`: `carregar(minima)` dá `Ok`, com 6 etapas e 4 perguntas de uso `variacao`;
     - `minima_ida_e_volta`: serializar a `Aula` e carregar de novo dá uma `Aula` igual (`PartialEq`);
     - `cada_invalida_da_exatamente_o_erro_esperado`: para cada arquivo de `aulas-invalidas/` (ordenado por nome),
       aplica os remendos, carrega e compara a lista `(regra, caminho)` com `esperado`, por **igualdade exata** (inclui os
       erros colaterais, se houver). A falha diz o nome do arquivo e as duas listas;
     - `cada_regra_tem_fixture`: o conjunto das regras que aparecem em algum `esperado` inclui todas as de
       `Regra::TODAS` (31). Uma regra nova sem fixture quebra o teste;
     - `sintaxe_quebrada`: o texto `{"versao_formato": 1,` dá um único erro `json` cuja mensagem começa com
       `"JSON malformado"` e contém `"linha 1"`;
     - `texto_sobrando`: a mínima seguida de `" {}"` dá `json`;
     - `apagar_no_fim_e_aceito`: na mínima, acrescentar `{ "apagar": "q-ancora-1" }` como último passo da última etapa
       continua `Ok`. É o contraponto da fixture `quadro-apagado-no-meio`.

   Cada fixture falharia sem a sua regra, porque a aula remendada seria aceita e `esperado` não bateria.
   `cada_regra_tem_fixture` impede que uma regra fique sem teste.

7. **Ferramenta de terminal e validação de `aulas/` no portão.**
   - Em `aula/mod.rs`, textos no core (regra 2):
     - `pub const USO_VALIDAR: &str`, o texto de ajuda: uso, códigos de saída 0, 1 e 2, `--regras`;
     - `pub fn descrever_resultado(arquivo: &str, r: &Result<AulaValida, Vec<ErroAula>>) -> String`:
       `"ok: {arquivo} — {titulo} (6 etapas, {p} passos, {q} perguntas)"`, ou `"ERRO: {arquivo} — {n} problema(s)"`
       seguido de uma linha `"  {erro}"` por erro;
     - `pub fn listar_regras() -> String`: uma linha `"{codigo}  {descricao}"` por regra de `Regra::TODAS`.

     Teste unitário `descrever_resultado_ok_e_erro` com os dois formatos exatos.
   - `crates/olimpic-core/src/bin/validar-aula.rs` (fino):
     - argumentos `--help`/`-h` (imprime `USO_VALIDAR`, sai 0), `--regras` (sai 0) e caminhos;
     - cada pasta vira os seus `*.json` **diretos**, ordenados por nome;
     - lê, chama `carregar` e imprime `descrever_resultado`;
     - uma pasta sem `.json` imprime `"nenhuma aula (.json) em {pasta}"`;
     - saída 0 se tudo for válido, 1 se alguma aula for inválida, 2 sem argumentos, com opção desconhecida ou com
       caminho que não existe ou não pode ser lido (mensagem em português no stderr).

     Binário, e não `example`, para o teste poder chamá-lo por `env!("CARGO_BIN_EXE_validar-aula")`. Ele não entra no
     build WASM: o `trunk` e o clippy WASM compilam só o `olimpic-app`, e este só usa a lib.
   - `aulas/LEIA-ME.md` (curto): a pasta guarda as aulas do curso, um JSON por aula, validadas pelo `cargo test`. Diz
     como validar à mão e aponta para o doc de `crates/olimpic-core/src/aula/mod.rs` e para a fixture mínima. A pasta
     passa a existir no git; o item 8 põe aqui a aula piloto.
   - `crates/olimpic-core/tests/validar_aula.rs` (usa `tests/comum`):
     - `valida_a_minima`: saída 0, e o stdout começa com `"ok: "`;
     - `rejeita_invalida_com_caminho`: grava em `env!("CARGO_TARGET_TMPDIR")` a mínima com
       `erros_previstos[0].reacao = ""`; dá saída 1, e o stdout contém `erros_previstos[0].reacao`;
     - `json_quebrado`: saída 1 e `"JSON malformado"`;
     - `sem_argumentos`: saída 2, e o stderr contém `"uso"`;
     - `caminho_inexistente`: saída 2;
     - `regras_lista_31`: `--regras` imprime 31 linhas;
     - `aulas_do_repositorio_sao_validas`: roda o binário em `<CARGO_MANIFEST_DIR>/../../aulas` e exige saída 0.
       Antes confere que a pasta existe (`aulas/LEIA-ME.md`), para não passar em silêncio apontando para o lugar errado.
       **É este teste que põe a validação das aulas no portão**, rápido e completo, via `cargo test`, sem mudar
       `check.sh` nem `check.local.sh`.

8. **Portão.** `source scripts/cargo-env.sh && bash scripts/check.sh --quick`, depois `cargo fmt`, sem nenhum warning
   do clippy (`--all-targets` cobre o binário e os testes novos). Commit no `feat/formato-aula`.

### Apêndice A — conteúdo da fixture mínima (`minima.json`, tema "soma e diferença", 和差问题; contas conferidas)
- `id` `"soma-e-diferenca-minima"`. `titulo` `"Soma e diferença (fixture mínima de teste)"`. `topico`
  `"Problemas-tipo: soma e diferença"`.
- `plano`:
  - ponto central: "Com a soma S e a diferença D de dois números, o maior é (S + D) ÷ 2 e o menor é (S − D) ÷ 2";
  - ponto difícil: "Perceber que, tirando a diferença, sobram duas partes iguais";
  - ponto-chave: "Diagrama de segmentos: igualar as duas barras";
  - pré-requisito: "Metade de um número par; somar e subtrair até 100".
- `referencias`: `[{ "id": "ref-teste", "prova": "OBMEP", "nivel": "Nível 1", "ano": 2019, "observacao": "Dado de teste: só a estrutura soma e diferença; não é conteúdo do curso" }]`
  (sem `fase`/`questao`, para não inventar uma questão).
- `erros_previstos`:
  - `e-soma-metade` (conceito): divide a soma por 2 e acha os dois números iguais; origem: ignora a diferença; reação:
    testar 10 e 10, cuja diferença é 0, e não 4, e voltar ao diagrama;
  - `e-esquece-dividir` (execucao): responde S + D sem dividir por 2; origem: esquece que as duas barras foram somadas;
    reação: conferir que o "maior" passou da soma.
- `quadro.regioes`:
  - `q-ancora`: `q-ancora-1` "Soma 20, diferença 4";
  - `q-metodo`: `q-metodo-1` "20 − 4 = 16; 16 ÷ 2 = 8 (menor)" e `q-metodo-2` "maior = 8 + 4 = 12";
  - `q-variacoes`: `q-var-1` "S = 21, D = 5 → 13 e 8";
  - `q-sintese`: `q-sintese-1` "maior = (S + D) ÷ 2; menor = (S − D) ÷ 2".
- Etapas (4 + 5 + 10 + 12 + 3 + 6 = 40 min):
  1. `revisao` (4): fala; pergunta `r1` (verificacao, numérica) "Quanto é metade de 16?" → `"8"`.
  2. `ancora` (5): fala; escrever `q-ancora-1`; pergunta `a1` (ancora, `referencia` `ref-teste`, numérica) "Dois
     números somam 20 e a diferença entre eles é 4. Qual é o maior?" → `"12"`, com
     `erros: [{"10","e-soma-metade"},{"24","e-esquece-dividir"}]`.
  3. `exploracao` (10): fala; pausa 20; escrever `q-metodo-1`; escrever `q-metodo-2`.
  4. `variacao` (12), quatro perguntas:
     - `v1`: `nao_padrao`, separação, um problema muitas variações; muda "a soma e a diferença ficam ímpares"; permanece
       "a estrutura soma e diferença". "Soma 21, diferença 5: qual é o menor?" → `"8"`. Depois, escrever `q-var-1`.
     - `v2`: `impossibilidade`, contraste. "Dois números inteiros somam 20 e a diferença entre eles é 5. Qual é o maior?"
       Alternativas: A "10" (erro `e-soma-metade`), B "12,5", C "13", D "15" e E "Não existem dois inteiros assim";
       `correta` E.
     - `v3`: `inversao`, separação. "O maior de dois números é 15 e a soma é 24. Qual é a diferença?" → `"6"` (o menor
       é 9).
     - `v4`: `generalizacao`, generalização, muitos problemas uma solução. "Soma S e diferença D: qual expressão dá o
       maior?" Alternativas: A "(S + D) ÷ 2" (`correta`), B "S ÷ 2" (`e-soma-metade`), C "S + D"
       (`e-esquece-dividir`), D "(S − D) ÷ 2" e E "S − D".
  5. `sintese` (3): fala; escrever `q-sintese-1`.
  6. `pratica_individual` (6):
     - `s1` (saida): "Soma 30, diferença 6: qual é o maior?" → `"18"`;
     - `s2` (saida): "Soma 17, diferença 3: qual é o menor?" → `"7"`;
     - `s3` (saida, múltipla escolha): "Soma 50, diferença 10: os números são" — A "30 e 20" (`correta`), B "25 e 25"
       (`e-soma-metade`), C "60 e 40" (`e-esquece-dividir`), D "35 e 15" e E "40 e 10";
     - `p1` (pratica, nível `extensao`, `referencia` `ref-teste`): "Três números somam 30; o segundo é 2 a mais que o
       primeiro e o terceiro é 2 a mais que o segundo. Qual é o maior?" → `"12"`.
- Todas as perguntas têm `explicacao` com a conta.

### Apêndice B — fixtures inválidas obrigatórias (o executor pode acrescentar outras)
- **`json`:** remover `resposta` de `a1` (pergunta sem gabarito); remover `reacao` de `e-soma-metade`; campo
  desconhecido `"funçao"` em `v1.variacao`; `valor` `"1/0"` em `r1`.
- **`versao-formato`:** 2.
- **`id-invalido`:** id de pergunta `"Q 1"`.
- **`id-duplicado`:** `v2` com id `"e-soma-metade"` (colide com o erro previsto: espaço único).
- **`referencia-inexistente`:** `escrever` `"q-nao-existe"`; alternativa com erro `"e-x"`.
- **`texto-vazio`:** `v1.variacao.funcao` = `""` (sequência sem função declarada); `reacao` = `"  "` (erro previsto
  sem reação); `explicacao` de `s1` = `""` (pergunta sem explicação).
- **`etapas-ordem`:** trocar `ancora` com `exploracao`; remover a etapa `sintese` (aqui entram como colaterais o
  `quadro-incompleto` de `q-sintese-1`, ou então a fixture remove também a entrada); etapas duplicadas.
- **`etapa-vazia`:** `sintese.passos = []` (com a entrada `q-sintese-1` removida no mesmo remendo).
- **`etapa-minutos`:** 0.
- **`revisao-sem-pergunta`:** trocar `r1` por uma fala.
- **`etapa-sem-quadro`:** mover os `escrever` da exploração para a âncora.
- **`ancora-unica`:** trocar o uso de `a1` para `verificacao` (a `referencia` continua permitida e `p1` também usa
  `ref-teste`, então não há colateral).
- **`referencia-ausente`:** remover `referencia` de `a1`; `referencias: []` (com `referencia` removida de `a1` e de `p1`).
- **`uso-fora-da-etapa`:** `r1.uso = "saida"`.
- **`campo-do-uso`:** remover `v3.variacao`; `v1.variacao.categorias = []`; remover `p1.nivel`; pôr `nivel` em `s1`.
- **`variacao-quantidade`:** inserir 5 cópias de `v1` (ids `v1b`…`v1f`), o que dá 9. Também uma fixture com 3 itens,
  com os colaterais de cobertura listados.
- **`variacao-cobertura`:** uma fixture por falta: `v1` só `padrao`; `v2` só `caso_limite`; `v3` só `padrao`; `v4` só
  `padrao` (esta com o colateral `variacao-final`).
- **`variacao-final`:** trocar `v3` com `v4` de lugar.
- **`alternativas`:** `v2` com 4 alternativas; `s3` com duas alternativas `"30 e 20"`.
- **`alternativa-correta-com-erro`:** `v4` alternativa A com `erro` `e-soma-metade`.
- **`resposta-numerica`:** `tolerancia` `"-1"` em `r1`; um erro de `a1` com valor `"12"`; valores de erro repetidos.
- **`erros-previstos-quantidade`:** remover `e-esquece-dividir` e todos os apontamentos para ele.
- **`erro-previsto-sem-uso`:** acrescentar `e-sinal` (verificacao) sem apontamento.
- **`saida-quantidade`:** remover `s3`.
- **`referencia-sem-uso`:** acrescentar `ref-sobra`.
- **`referencia-prova`:** `prova` `"ENEM"`; `ano` 1900.
- **`regiao-vazia`:** acrescentar a região `q-vazia` sem entradas.
- **`quadro-reescrito`:** repetir `escrever q-metodo-1` na síntese.
- **`quadro-incompleto`:** acrescentar a entrada `q-metodo-3` sem `escrever`.
- **`quadro-apagado-no-meio`:** inserir `{ "apagar": "q-ancora-1" }` na exploração.
- **`pausa-duracao`:** `pausa` 0; `pausa` 601.

## Paralelismo
Sequencial. É um único crate, e `aula/mod.rs`, `Cargo.toml` e `Cargo.lock` são tocados por quase todos os passos. Os
testes do passo 6 dependem dos tipos (3), dos erros (4) e do validador (5). O único pedaço independente, `numero.rs`
(passo 2), é pequeno demais para justificar um worktree e um merge a mais.

## Ordem de merge
feat/formato-aula

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core` → todos passam, incluindo `--test formato_aula` e
      `--test validar_aula`; os testes de `sessao`, `ocupacao` etc. continuam passando sem mudança.
- [ ] `cargo test -p olimpic-core --test formato_aula cada_regra_tem_fixture` → passa com as 33 regras de
      `Regra::TODAS` cobertas; `ls crates/olimpic-core/tests/fixtures/aulas-invalidas/*.json | wc -l` → ≥ 50 (o apêndice B
      lista 52).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- crates/olimpic-core/tests/fixtures/aulas/minima.json; echo $?`
      → uma linha `ok: … — Soma e diferença (fixture mínima de teste) (6 etapas, …)` e `0`.
- [ ] `T=$(mktemp -d); jq '.erros_previstos[0].reacao = ""' crates/olimpic-core/tests/fixtures/aulas/minima.json > $T/x.json; cargo run -q -p olimpic-core --bin validar-aula -- $T/x.json; echo $?`
      → `ERRO: … — 1 problema(s)`, a linha `  erros_previstos[0].reacao: …` em português, e `1`.
- [ ] `jq '.etapas |= [.[0], .[2], .[1], .[3], .[4], .[5]]' crates/olimpic-core/tests/fixtures/aulas/minima.json > $T/y.json; cargo run -q -p olimpic-core --bin validar-aula -- $T/y.json; echo $?`
      → a linha `  etapas: esperadas 6 etapas nesta ordem: Revisão, Problema-âncora, …` (único erro) e `1`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas; echo $?` → `nenhuma aula (.json) em aulas` e `0`;
      sem argumentos → `2`; `--regras | wc -l` → `33`.
- [ ] `cargo tree -p olimpic-core -e normal --prefix none --format '{p}' | awk '{print $1}' | grep -Ex '(egui|eframe|winit|web-sys|wasm-bindgen|glow)([-_].*)?'`
      → nenhuma linha (o core continua sem UI) e `grep -c serde_json` na mesma árvore → ≥ 1.
- [ ] `git diff main --stat -- scripts/ crates/olimpic-app/ crates/olimpic-core/src/sessao.rs` → vazio.
- [ ] `scripts/check.sh` passa (completo: inclui o clippy WASM e o `trunk build`, que provam que o serde no core não
      quebra o app no navegador).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `serde_path_to_error` não dá o caminho dentro de algum enum, ou dá num formato diferente de `a[0].b` | média | Os enums são externamente marcados de propósito (sem buffer de conteúdo). As fixtures `json` comparam o caminho **real** produzido; se algum ficar mais curto, a fixture registra o caminho real e o doc de `mod.rs` diz o limite |
| Os textos do serde mudam numa versão nova e a tradução para de casar | baixa | O `Cargo.lock` fixa a versão. Prefixo desconhecido passa sem tradução (nunca some), e `traduz_cada_prefixo` acusa a mudança |
| Regras estritas demais para o item 8: o mini-roteiro C (2.2) **não tem inversão**, e o roadmap pede 7 variações | alta | O validador exige inversão (6.3, pedido explícito) e aceita até 8 itens. O plano do item 8 deve trocar uma das V1 a V7 por uma inversão (ex.: "12 coelhos e 94 patas: quantas cabeças?") ou usar 8 itens. Registrar isto no relatório |
| Fixtures com colaterais frágeis (um remendo dispara duas regras) | média | `esperado` lista a lista **exata**, e os remendos do apêndice B foram escolhidos para evitar colaterais. Quando há colateral, ele fica documentado na própria fixture |
| `HashMap` dar ordem não determinística nas mensagens | baixa | Mapas só para consulta; a saída segue a ordem do documento. Teste `mesma_entrada_mesmos_erros` |
| O binário no core ser compilado para WASM | baixa | O `trunk` e o clippy WASM compilam só o `olimpic-app`; o portão completo prova isso |
| Rede indisponível para baixar `serde_json`/`serde_path_to_error` | baixa | Hoje o índice responde (HTTP 200). Se cair, o executor para e relata, sem trocar de crate |

## Ressalvas pendentes afetadas
Nenhuma. A D6 de contagem-inicio (troca de carteira durante a aula) fica em `sessao.rs`/app, que este item não toca.
