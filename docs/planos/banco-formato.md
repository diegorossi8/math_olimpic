# Plano: banco-formato

**Item do roadmap:** 12 — Banco de problemas e simulados (feature 1 de `docs/planos/banco-e-simulados.md`): formato
JSON do banco, tabela dos formatos oficiais das provas e validador, com a conferência cruzada com o mapa curricular.
**Tipo de entrega:** codigo   **Data:** 2026-12-07

## Objetivo
O core passa a ler e validar **listas de questões** (`banco/<id>.json`) no estilo de cada prova-alvo, objetivas (1ª fase
e Canguru) e discursivas com critérios de correção por etapas (2ª fase, OBM, OPM), e a saber o formato oficial de cada
prova (número de questões, tempo, valor das questões, regra da nota). Uma lista marcada como `simulado` só é aceita se
tem o número, o estilo e a ordem de valores oficiais. Os lotes de conteúdo (ondas 2 a 8) passam a ter um formato
verificado por teste para escrever.

## Fora do escopo
- Questões de verdade em `banco/`: são os lotes (`banco-obmep-f1-1` etc.). Aqui `banco/` só ganha o `LEIA-ME.md`.
- Aplicar a prova, relógio, cálculo da nota, sorteio de treino, `build.rs` e `catalogo::banco()`: feature
  `prova-objetiva` (onda 2). Aqui o catálogo só ganha a constante `PASTA_BANCO` (para testes e ferramentas, como
  `PASTA_AULAS`).
- Correção discursiva (autoavaliação, nota): feature `prova-discursiva`. Aqui só o **formato** dos critérios.
- Caderno de erros com origem de prova: feature `caderno-provas`.
- Qualquer mudança em `crates/olimpic-app/`.
- Ferramenta de terminal `validar-banco`. O `cargo test -p olimpic-core --test banco` valida a pasta; se os lotes
  pedirem uma CLI, ela vira feature própria e reusa `validar-aula` (extração), em vez de copiá-la.
- Mudar comportamento, mensagens ou regras dos validadores de aula e de currículo: os passos 1 a 4 são extrações sem
  mudança visível, provadas pelos testes e fixtures que já existem (nenhuma fixture de aula ou currículo é editada).

## Formato do JSON (`banco/<id>.json`, uma lista por arquivo)

```json
{
  "versao_formato": 1,
  "id": "obmep-f1-1",
  "titulo": "Simulado 1 — OBMEP Nível 1, 1ª fase",
  "simulado": "obmep-f1",
  "questoes": [
    {
      "id": "obmep-f1-1-q01",
      "estilo": "obmep-f1",
      "topico": "operacoes-e-calculo-esperto",
      "valor": 1,
      "referencia": { "id": "ref", "prova": "OBMEP", "nivel": "Nível 1", "ano": 2024, "fase": 1, "questao": 2,
                      "observacao": "Só a estrutura: ..." },
      "enunciado": "...",
      "figura": "+---+---+\n| 1 | 2 |\n+---+---+",
      "erros_previstos": [{ "id": "e-ordem", "tipo": "execucao", "descricao": "...", "origem": "...", "reacao": "..." }],
      "gabarito": { "objetiva": { "alternativas": [{ "texto": "48" }, { "texto": "36", "erro": "e-ordem" },
                                                   { "texto": "42" }, { "texto": "54" }, { "texto": "60" }],
                                  "correta": "A" } },
      "solucao": ["Primeiro passo, curto.", "Segundo passo."],
      "ideia": "A ideia-chave em uma frase."
    },
    {
      "id": "obmep-f2-1-q1",
      "estilo": "obmep-f2",
      "valor": 20,
      "...": "mesmos campos comuns",
      "gabarito": { "discursiva": { "itens": [
        { "id": "a", "enunciado": "...", "resposta": { "numerica": { "valor": "12" } },
          "criterios": [
            { "id": "a-resposta", "tipo": "resposta", "descricao": "Responde 12", "pontos": 4 },
            { "id": "a-conta", "tipo": "justificativa", "descricao": "Mostra que ...", "pontos": 6, "erro": "e-x" } ] },
        { "id": "b", "enunciado": "...",
          "criterios": [ { "id": "b-prova", "tipo": "justificativa", "descricao": "Explica por que ...", "pontos": 10 } ] }
      ] } }
    }
  ]
}
```

- `simulado` é opcional. Presente, a lista é um simulado completo daquele estilo.
- `estilo`: `obmep-f1`, `obmep-f2`, `canguru`, `obm`, `opm` (kebab-case, enum `Estilo`).
- `referencia` usa **o mesmo tipo** `aula::Referencia`; `erros_previstos[]` usa `aula::ErroPrevisto`; o gabarito objetivo
  usa `aula::MultiplaEscolha`; a `resposta` de um item usa `aula::Resposta` (numérica ou múltipla escolha).
- `figura` (opcional): texto monoespaçado; cada linha com até `FIGURA_COLUNAS_MAX` = 40 caracteres.
- `solucao[]`: a solução comentada, um passo por texto. `ideia`: a ideia-chave (metodologia 6.2, item 5).
- Critério (`criterios[]` de um item): `id`, `tipo` (`resposta` ou `justificativa`), `descricao`, `pontos`, `erro?`
  (o erro previsto revelado quando o aluno **não** cumpre o critério).
- Espaços de id: a **lista** e suas **questões** num espaço (e, entre listas, na conferência cruzada); dentro de **cada
  questão**, a referência, os erros previstos, os itens e os critérios num espaço próprio (por isso `a`, `b`, `ref`
  repetem entre questões sem erro).

### Constantes e tipos do formato oficial (`banco/estilo.rs`)

`pub enum Estilo { ObmepF1, ObmepF2, Canguru, Obm, Opm }` com `TODOS`, `codigo()` e `formato() -> &'static
FormatoOficial`. `pub enum TipoQuestao { Objetiva, Discursiva }`. `pub struct FormatoOficial { estilo, prova: &'static
str (nome em PROVAS_ALVO), fase: Option<u8>, rotulo: &'static str, tipo: TipoQuestao, questoes: usize, minutos: u32,
valores: Valores, nota: RegraDaNota, calculadora: bool, fonte: &'static str }` e `pub const FORMATOS_OFICIAIS:
[FormatoOficial; 5]` com os números da tabela "Formato oficial das provas" de `docs/planos/banco-e-simulados.md`
(fonte e suposições no doc de cada entrada):

| Estilo | rotulo | tipo | questoes | minutos | valores | nota | calculadora |
|---|---|---|---|---|---|---|---|
| ObmepF1 | `"OBMEP Nível 1 — 1ª fase"` | Objetiva | 20 | 150 | `Fixo(1)` | `Soma` | false |
| ObmepF2 | `"OBMEP Nível 1 — 2ª fase"` | Discursiva | 6 | 180 | `Fixo(20)` | `Soma` | false |
| Canguru | `"Canguru — Nível E"` | Objetiva | 24 | 100 | `PorFaixa(&[(3, 8), (4, 8), (5, 8)])` | `ComDesconto { desconto_pct: 25, bonus: 24 }` | false |
| Obm | `"OBM — Nível 1"` | Discursiva | 5 | 270 | `Fixo(50)` | `Soma` | false |
| Opm | `"OPM — 6º e 7º anos"` | Discursiva | 7 | 270 | `Crescente { min: 2, max: 6 }` | `MelhoresN(5)` | true |

- `Valores::aceita(valor) -> bool` (uma questão solta) e `Valores::conferir_simulado(&[u32]) -> Result<(), String>`
  (a sequência inteira: `Fixo` todos iguais; `PorFaixa` exatamente as faixas em ordem; `Crescente` não decrescente e
  dentro da faixa).
- `FormatoOficial::duracao_rotulo() -> String`: `"2h30"`, `"3h"`, `"1h40"`, `"4h30"` (texto do domínio, usado pelas
  telas das ondas 3 e 7).
- `RegraDaNota` é só dado aqui; o cálculo é da feature `prova-objetiva`.

## Regras do validador (`RegraBanco`, 21)

| Código | Rejeita | Caminho típico |
|---|---|---|
| `json` | sintaxe, campo ausente, desconhecido ou de tipo errado, número inválido, texto sobrando | do `serde` |
| `versao-formato` | `versao_formato` ≠ 1 | `versao_formato` |
| `id-invalido` | id fora do kebab-case | `id`, `questoes[i].id`, `questoes[i]...id` |
| `id-duplicado` | id repetido no espaço (ver acima); entre listas, só na conferência cruzada | 2ª ocorrência |
| `texto-vazio` | `titulo`, `enunciado`, `figura` presente, `ideia`, passo da `solucao`, campos do erro previsto, `nivel` e `observacao` da referência, enunciado do item, descrição do critério, texto de alternativa, `unidade` declarada | o campo |
| `referencia-inexistente` | `erro` de alternativa, de `resposta.numerica.erros[]` ou de critério que não está em `erros_previstos` | o `erro` |
| `referencia-prova` | `identidade::conferir_prova` (prova fora das provas-alvo, nível, ano) | `questoes[i].referencia.{prova,nivel,ano}` |
| `referencia-estilo` | referência de **outra prova** que não a do estilo (só se a prova é uma prova-alvo; sem cascata com `referencia-prova`), `fase` diferente da do estilo (OBMEP) ou presente em prova de fase única, `questao` ausente | `...referencia.prova`, `.fase`, `.questao` |
| `gabarito-do-estilo` | gabarito objetivo em estilo discursivo, ou o contrário | `questoes[i].gabarito` |
| `valor-do-estilo` | `valor` que `Valores::aceita` recusa | `questoes[i].valor` |
| `alternativas` | múltipla escolha sem 5 alternativas ou com texto repetido (mesma checagem das aulas) | `...alternativas` |
| `alternativa-correta-com-erro` | alternativa correta com `erro` (idem) | `...alternativas[k].erro` |
| `resposta-numerica` | tolerância negativa, erro que o gabarito aceita, valor de erro repetido (idem; na `resposta` dos itens) | `...numerica...` |
| `erros-previstos-quantidade` | menos de `ERROS_PREVISTOS_MIN` = 1 erro previsto na questão | `questoes[i].erros_previstos` |
| `erro-previsto-sem-uso` | erro previsto que nenhuma alternativa, valor numérico ou critério aponta | `questoes[i].erros_previstos[k]` |
| `solucao-ausente` | `solucao` sem nenhum passo | `questoes[i].solucao` |
| `rubrica` | discursiva sem itens; item sem critérios; critério com 0 ponto; item sem critério `justificativa`; critério `resposta` em item sem `resposta`, ou mais de um; item com `resposta` sem critério `resposta`; soma dos pontos da questão ≠ `valor` | o item, o critério ou `...gabarito.discursiva` |
| `figura-larga` | linha da `figura` com mais de `FIGURA_COLUNAS_MAX` caracteres (`chars().count()`) | `questoes[i].figura` |
| `lista-vazia` | lista sem questões | `questoes` |
| `simulado` | lista com `simulado`: questão de outro estilo, número de questões ≠ `formato().questoes`, ou valores que `Valores::conferir_simulado` recusa | `questoes[i].estilo`, `questoes`, `questoes[i].valor` |
| `topico-inexistente` | `topico` que não é id de tópico do mapa (**só** em `conferir_banco`) | `<lista>/questoes[i].topico` |

O validador devolve **todos** os erros, na ordem do documento (raiz, depois cada questão: id, estilo/gabarito/valor,
referência, textos, figura, erros previstos, gabarito, solução, uso dos erros; depois as regras da lista: vazia,
simulado). Conjuntos servem só para consulta; nunca para iterar a saída.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `regras!`, `ErroValidacao<R>`, `ler_json`, `id_valido` | `crates/olimpic-core/src/validacao.rs` | `RegraBanco`, `ErroBanco = ErroValidacao<RegraBanco>`, `banco::carregar` |
| `erro`, `texto`, `registrar_id`, checagem de versão — hoje copiados em `aula/validar.rs:74-118` e `curriculo/validar.rs:61-112` | idem | **Extraídos** (passo 1) para `validacao::Coletor` e `validacao::EspacoDeIds`; o banco seria a 3ª cópia |
| `multipla_escolha`, `numerica`, `usar_erro` | `aula/validar.rs:506-604` (métodos privados) | **Extraídos** (passo 2) para `aula/resposta.rs`, genéricos na regra; usados pelo validador de aula e pelo do banco |
| `invalidas()`/`invalidos()`, `Esperado`, `Invalida`, laço de `cada_invalida_da_exatamente_o_erro_esperado`, `cada_regra_tem_fixture`, `fixtures_com_a_regra_principal_no_nome` | copiados em `tests/formato_aula.rs:12-135` e `tests/curriculo.rs:15-152` | **Extraídos** (passo 3) para `tests/comum/fixtures.rs`; `tests/banco.rs` seria a 3ª cópia |
| `minima_texto`, `curriculo_minimo_texto` (mesmo corpo) | `tests/comum/mod.rs:24-45` | Passam a chamar `fixture_texto(subpasta, arquivo)` (passo 3); `banco_minima_texto` usa a mesma |
| `jsons_da_pasta`, laço de `aulas_da_pasta`, ramo `Err` de `descrever_resultado` | `aula/pasta.rs`, `aula/mod.rs:155-176` | **Extraídos** (passo 4) para `validacao::{jsons_da_pasta, carregar_pasta, descrever_erros}`; `banco::listas_da_pasta` é a 2ª chamada |
| `identidade::{conferir_prova, prova_alvo, PROVAS_ALVO, CampoProva}` | `src/identidade.rs` | Regras `referencia-prova` e `referencia-estilo`; ligação `Estilo` ↔ prova-alvo e fase |
| `aula::{Referencia, ErroPrevisto, MultiplaEscolha, Resposta, Letra, Numero}` | `src/aula/tipos.rs`, `numero.rs` | Tipos dos campos do banco (nenhum tipo paralelo) |
| `curriculo::MapaValido::topico` | `src/curriculo/mod.rs` | `conferir_banco` acusa `topico-inexistente` |
| `Remendo`, `aplicar_remendos`, `raiz_do_repositorio` | `tests/comum/mod.rs` | Fixtures inválidas do banco por remendos sobre `tests/fixtures/banco/minima.json` |
| Fixture `tests/fixtures/curriculo/minimo.json` (tópicos `topico-a`, `topico-b`, `topico-c`) | `tests/fixtures/curriculo/` | Mapa de teste de `conferir_banco`; a `minima.json` do banco usa esses tópicos |
| `PASTA_AULAS` | `src/catalogo.rs` | Modelo de `PASTA_BANCO` |

## Passos

1. **`validacao::Coletor` e `EspacoDeIds` (sem mudar comportamento)** — arquivos: `crates/olimpic-core/src/validacao.rs`,
   `src/aula/validar.rs`, `src/aula/erro.rs`, `src/curriculo/validar.rs`, `src/curriculo/erro.rs`.
   - `pub(crate) trait RegrasComuns: Copy { const VERSAO_FORMATO: Self; const ID_INVALIDO: Self; const ID_DUPLICADO:
     Self; const TEXTO_VAZIO: Self; }`, implementado à mão em `aula/erro.rs` (`Regra`) e `curriculo/erro.rs`
     (`RegraCurriculo`).
   - `pub(crate) struct Coletor<R> { erros: Vec<ErroValidacao<R>> }` com `erro(regra, caminho, mensagem)`,
     `texto(caminho, valor, mensagem)` (regra `TEXTO_VAZIO` se `trim()` vazio), `versao(atual, suportada)` (mensagem
     `"versão do formato {atual} não suportada; use {suportada}"`, a de hoje nos dois), `id(caminho, id, exemplo)`
     (só o `id-invalido`: `"id `{id}` inválido: use minúsculas, dígitos e hífens, como `{exemplo}`"`),
     `registrar_id(&mut EspacoDeIds<'a>, caminho, id, exemplo, repetido)` (`id-invalido` + `id-duplicado` com
     `"id `{id}` repetido: {repetido}"`, na 2ª ocorrência) e `terminar() -> Vec<ErroValidacao<R>>`.
     `pub(crate) struct EspacoDeIds<'a>(HashSet<&'a str>)` com `novo()`. O espaço fica fora do coletor para o banco
     abrir um espaço por questão.
   - Os dois validadores trocam os seus `erro`/`texto`/`registrar_id`/checagem de versão pelo `Coletor`, com as mesmas
     strings de exemplo e de repetição de hoje (`q-ancora-1` e "cada id aparece uma só vez na aula";
     `soma-e-diferenca` e "áreas, tópicos, blocos, fontes e evidências não repetem ids").
   - Teste: os testes de `tests/formato_aula.rs` (9), `tests/curriculo.rs` (17) e `tests/validar_aula.rs` (11) e as 77 +
     33 fixtures inválidas passam **sem mudança** (prova de que as mensagens e a ordem são as mesmas). Novos testes
     unitários em `validacao.rs` (`coletor_texto_vazio_so_com_espacos`, `registrar_id_acusa_invalido_e_repetido`,
     `espacos_de_ids_separados_nao_se_misturam`, `versao_com_a_mensagem_comum`), que não compilam sem o `Coletor`.

2. **Checagem de resposta compartilhada (sem mudar comportamento)** — arquivos: `crates/olimpic-core/src/aula/resposta.rs`
   (novo), `src/aula/mod.rs` (`mod resposta;`), `src/aula/validar.rs`, `src/aula/erro.rs`.
   - `pub(crate) trait RegrasDeResposta: RegrasComuns { const REFERENCIA_INEXISTENTE: Self; const ALTERNATIVAS: Self;
     const ALTERNATIVA_CORRETA_COM_ERRO: Self; const RESPOSTA_NUMERICA: Self; }` (impl para `Regra` em `aula/erro.rs`).
   - `pub(crate) struct ErrosApontados<'a> { declarados: HashSet<&'a str>, usados: HashSet<&'a str> }` com
     `novo(ids)`, `usar(&mut Coletor<R>, caminho, id)` (hoje `usar_erro`) e `usado(id) -> bool`.
   - `pub(crate) fn conferir_resposta<'a, R: RegrasDeResposta>(c: &mut Coletor<R>, erros: &mut ErrosApontados<'a>,
     base: &str, r: &'a Resposta)`, que chama `conferir_multipla_escolha` e `conferir_numerica`: o código de
     `aula/validar.rs:518-604` **movido**, com as mesmas mensagens e a mesma ordem (texto vazio, repetida, erro, por
     alternativa; o caso de quantidade errada ainda marca os erros apontados como usados).
   - Teste: as fixtures de aula `alternativas-*`, `alternativa-correta-com-erro-1`, `resposta-numerica-*`,
     `referencia-inexistente-*` e `erro-previsto-sem-uso-*` continuam dando exatamente os mesmos erros; o uso pelo banco
     é provado pelas fixtures `alternativas-1`, `alternativa-correta-com-erro-1` e `resposta-numerica-1` do banco
     (passo 6), que falham sem a função genérica.

3. **Auxiliares de fixture dos testes num lugar só** — arquivos: `crates/olimpic-core/tests/comum/fixtures.rs` (novo),
   `tests/comum/mod.rs`, `tests/formato_aula.rs`, `tests/curriculo.rs`.
   - `fixtures.rs`: `Esperado`, `Invalida { descricao, remendos, esperado }`, `invalidas(subpasta) -> Vec<(String,
     Invalida)>` (ordem de nome), `conferir_invalidas(subpasta, minimo: Value, carregar: impl Fn(&str) ->
     Vec<(String, String)>) -> usize` (o laço de comparação, com a mesma mensagem de falha), `regras_cobertas(subpasta)
     -> BTreeSet<String>` e `conferir_nomes_das_fixtures(subpasta)` (a regra do nome `<regra>-<n>.json`).
   - `mod.rs`: `pub mod fixtures;` e `pub fn fixture_texto(subpasta, arquivo) -> String`; `minima_texto` e
     `curriculo_minimo_texto` passam a chamá-la (nomes mantidos: `motor_aula.rs` e `interacao_aluno.rs` os usam);
     novas `banco_minima_texto()`/`banco_minima_valor()`.
   - `formato_aula.rs` e `curriculo.rs` usam os auxiliares; **os nomes dos testes e as contagens não mudam** (9 e 17).
   - Teste: os mesmos 9 + 17 testes passam; `grep -n "fn invalid" tests/formato_aula.rs tests/curriculo.rs` não acha
     nada.

4. **Pasta de JSON e descrição de erros em comum** — arquivos: `crates/olimpic-core/src/validacao.rs`, `src/aula/pasta.rs`,
   `src/aula/mod.rs`.
   - Movidos para `validacao`: `pub fn jsons_da_pasta` (reexportada em `aula` para o `validar-aula`),
     `pub fn descrever_erros<R>(arquivo, &[ErroValidacao<R>]) -> String` (o ramo `Err` de `descrever_resultado`:
     `"ERRO: {arquivo} — {n} problema(s)"` + uma linha por erro) e `pub fn carregar_pasta<T, R>(pasta, carregar: impl
     Fn(&str) -> Result<T, Vec<ErroValidacao<R>>>) -> Result<Vec<(PathBuf, T)>, String>`. `aulas_da_pasta` vira uma
     chamada de `carregar_pasta`.
   - Teste: `tests/validar_aula.rs` (11, inclusive `pasta_valida_so_os_json_diretos_em_ordem_de_nome` e
     `rejeita_invalida_com_caminho`) e os testes de `aula/pasta.rs` passam sem mudança.

5. **Módulo `banco`: formato oficial, tipos, regras, validador e carga** — arquivos:
   `crates/olimpic-core/src/banco/{mod.rs,estilo.rs,tipos.rs,erro.rs,validar.rs}` (novos), `src/lib.rs`
   (`pub mod banco;`), `src/catalogo.rs` (`pub const PASTA_BANCO: &str = concat!(env!("CARGO_MANIFEST_DIR"),
   "/../../banco");`, só para testes e ferramentas).
   - `mod.rs`: o **único** doc do formato (campos, espaços de id, tabela das regras, formatos oficiais com as fontes e
     as suposições), `VERSAO_FORMATO = 1`, `ERROS_PREVISTOS_MIN = 1`, `FIGURA_COLUNAS_MAX = 40`,
     `ListaValida` (só nasce validada: `nova`, `lista()`), `carregar(texto) -> Result<ListaValida, Vec<ErroBanco>>`,
     `listas_da_pasta(pasta)` (via `validacao::carregar_pasta`) e `conferir_banco(listas: &[ListaValida], mapa:
     &MapaValido) -> Vec<ErroBanco>` (`id-duplicado` de lista e de questão entre listas, na 2ª ocorrência, e
     `topico-inexistente`; caminho `<id da lista>/<campo>`, ex.: `obmep-f1-1/questoes[3].topico`).
   - `tipos.rs` (`#[serde(deny_unknown_fields)]` em tudo): `Lista`, `Questao`, `Gabarito { Objetiva(MultiplaEscolha),
     Discursiva(Discursiva) }` (`snake_case`, como `aula::Resposta`), `Discursiva { itens }`, `Item { id, enunciado,
     resposta: Option<Resposta>, criterios }`, `Criterio { id, tipo, descricao, pontos, erro: Option<String> }`,
     `TipoCriterio { Resposta, Justificativa }`. `Questao::tipo() -> TipoQuestao` (do gabarito).
   - `estilo.rs`: a tabela "Constantes e tipos do formato oficial" acima.
   - `erro.rs`: `regras! { RegraBanco; … }` com as 21 regras, descrições que citam as constantes
     (`ERROS_PREVISTOS_MIN`, `FIGURA_COLUNAS_MAX`, `VERSAO_FORMATO`), `impl RegrasComuns` e `impl RegrasDeResposta`,
     `pub type ErroBanco = ErroValidacao<RegraBanco>`.
   - `validar.rs`: `pub fn validar(&Lista) -> Vec<ErroBanco>` com `Coletor`, um `EspacoDeIds` para a lista e um novo por
     questão, `ErrosApontados` por questão e `conferir_resposta` para o gabarito objetivo e a `resposta` dos itens.
   - Testes unitários: em `estilo.rs`, `formatos_oficiais_tem_os_numeros_das_fontes` (20/150, 6/180, 24/100, 5/270,
     7/270; valores; nota; só a OPM com calculadora), `cada_prova_e_fase_tem_um_estilo` (cada `(prova, fase)` de
     `PROVAS_ALVO` — OBMEP 1 e 2, as outras sem fase — tem exatamente um estilo, e a prova de cada estilo existe),
     `faixas_do_canguru_somam_24`, `valores_aceita_e_confere_simulado` (Canguru `[3;8]+[4;8]+[5;8]` ok e trocado não;
     OPM `2,3,3,3,3,4,4` ok, `2,4,3,…` não, `7` não; OBMEP F2 `20` ok e `19` não), `duracao_rotulo` (`"2h30"`, `"3h"`,
     `"1h40"`, `"4h30"`); em `erro.rs`, `codigos_unicos_e_ida_e_volta` (21) e `descricoes_usam_as_constantes`.

6. **Fixtures e testes de integração do banco** — arquivos: `crates/olimpic-core/tests/banco.rs` (novo),
   `tests/fixtures/banco/minima.json` (novo), `tests/fixtures/banco-invalidas/<regra>-<n>.json` (novos), `banco/LEIA-ME.md`
   (novo).
   - `minima.json`: lista sem `simulado`, 2 questões, tópicos `topico-a` e `topico-b`: (1) objetiva `obmep-f1`, valor 1,
     1 erro previsto apontado por uma alternativa errada, 2 passos de solução; (2) discursiva `obmep-f2`, valor 20, item
     `a` com `resposta` numérica (critério `resposta` 4 + `justificativa` 6 com `erro`) e item `b` só com justificativa
     (10), 1 erro previsto, figura de 3 linhas. Conteúdo de teste, marcado no `titulo` como fixture.
   - Fixtures inválidas (≥ 28): ao menos uma por regra do `validar` (20 regras; `topico-inexistente` só no cruzamento),
     entre elas: `referencia-estilo-1` (prova Canguru num `obmep-f1`), `-2` (fase 2 num `obmep-f1`), `-3` (sem
     `questao`); `rubrica-1` (soma 19), `-2` (item só com `resposta`), `-3` (critério `resposta` em item sem
     `resposta`), `-4` (critério com 0 ponto), `-5` (discursiva sem itens); `valor-do-estilo-1` (2 num `obmep-f1`);
     `simulado-1` (`simulado: "obmep-f1"` na mínima: a questão 2 é de outro estilo e são 2 questões, não 20);
     `referencia-prova-1` (prova `"Canguru"`: só `referencia-prova`, sem cascata de `referencia-estilo`);
     `figura-larga-1` (linha de 41 caracteres); `json-1` (campo `"gabarito"` com variante desconhecida).
   - `tests/banco.rs`: `minima_e_valida` (2 questões, tipos objetiva e discursiva, valores 1 e 20);
     `minima_ida_e_volta`; `cada_invalida_da_exatamente_o_erro_esperado`, `cada_regra_tem_fixture` (cobre as 20;
     `assert_eq!(RegraBanco::TODAS.len(), 21)`) e `fixtures_com_a_regra_principal_no_nome`, pelos auxiliares do passo 3;
     `simulado_completo_e_valido` (monta em código, a partir da questão 1 da mínima, um `obmep-f1` de 20 questões com ids
     distintos → válido; com 19 → `simulado` em `questoes`; um `canguru` de 24 com valores 3/4/5 em faixas → válido, e com
     as questões 8 e 9 trocadas → `simulado` em `questoes[7].valor`); `opm_aceita_valores_crescentes_de_2_a_6`;
     `conferir_banco_acusa_topico_e_ids_repetidos` (mapa da fixture `curriculo/minimo.json`: a mínima passa; a mínima com
     `topico` `"nao-existe"` dá `topico-inexistente`; duas listas com o mesmo id e a mesma questão dão `id-duplicado`
     com o caminho `<lista>/...`); `banco_do_repositorio_e_valido` (`listas_da_pasta(PASTA_BANCO)` sem erro, nome do
     arquivo = `id`, `conferir_banco` com `catalogo::mapa_curricular()` vazio; hoje 0 listas, e passa a valer para os
     lotes); `sintaxe_quebrada_e_texto_sobrando`.
   - `banco/LEIA-ME.md`: o que é a pasta, como validar (`cargo test -p olimpic-core --test banco`), onde está o formato
     (doc de `crates/olimpic-core/src/banco/mod.rs`), a fixture para copiar e o procedimento dos lotes
     (`docs/planos/banco-e-simulados.md`). Sem repetir a tabela de regras nem os números oficiais (fonte única: o doc
     do módulo).

## Paralelismo
Sequencial: feature única da onda 1. Os passos 1 a 4 mexem nos validadores de aula e de currículo e em `tests/comum`,
que todo o resto usa; os passos 5 e 6 dependem deles.

## Ordem de merge
feat/banco-formato (sozinha; depois dela, a onda 2 de `docs/planos/banco-e-simulados.md`)

## Aceite verificável
- [ ] `cargo test -p olimpic-core --test formato_aula` → 9 passed; `--test curriculo` → 17 passed; `--test validar_aula` →
      11 passed (os mesmos números de antes).
- [ ] `git diff --stat main...HEAD -- crates/olimpic-core/tests/fixtures/aulas crates/olimpic-core/tests/fixtures/aulas-invalidas crates/olimpic-core/tests/fixtures/curriculo crates/olimpic-core/tests/fixtures/curriculos-invalidos aulas curriculo`
      → vazio (nenhuma fixture, aula ou mapa mudou).
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas | grep -c '^ok:'` → 50, com saída 0.
- [ ] `cargo test -p olimpic-core --test banco` → ao menos 11 passed, 0 failed.
- [ ] `cargo test -p olimpic-core --lib banco::` e `--lib validacao::` → passam (testes novos dos passos 1 e 5).
- [ ] `ls crates/olimpic-core/tests/fixtures/banco-invalidas/*.json | wc -l` → ≥ 28.
- [ ] `grep -nE "fn (registrar_id|texto|multipla_escolha|numerica|usar_erro)\b" crates/olimpic-core/src/aula/validar.rs crates/olimpic-core/src/curriculo/validar.rs crates/olimpic-core/src/banco/validar.rs`
      → nada (as peças moram em `validacao.rs` e `aula/resposta.rs`).
- [ ] `grep -nE "fn invalid(a|o)s" crates/olimpic-core/tests/*.rs` → nada (mora em `tests/comum/fixtures.rs`).
- [ ] `git diff --stat main...HEAD` lista só os arquivos dos passos 1 a 6; nada em `crates/olimpic-app/`.
- [ ] `bash scripts/check.sh --quick` passa.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A extração (passos 1 e 2) muda a ordem ou o texto de algum erro de aula ou de currículo | média | Código **movido**, não reescrito; as 77 + 33 fixtures comparam (regra, caminho) em ordem; o executor roda as três suítes antes do passo 5 |
| Trait com constantes associadas parecer engenharia demais | baixa | São 4 + 4 constantes por enum, sem macro nova; é o que permite um só `Coletor` e uma só checagem de resposta para três validadores |
| Formato não servir à decisão da 2ª fase (DECISÃO 1 do plano-mestre) | baixa | Os critérios `resposta` servem à correção 100% automática e os `justificativa` à autoavaliação; o formato atende às duas |
| Números oficiais mudarem numa edição futura | média | Uma tabela só (`FORMATOS_OFICIAIS`), com fonte e data no doc; mudar um número é mexer num lugar |
| Regra `simulado` dura demais para a OPM (valores observados, não publicados) | baixa | Suposição escrita no doc; se um lote precisar, a faixa muda na constante |

## Ressalvas pendentes afetadas
- **aulas-infra-textos D1** (`juntar` com lista vazia): não afeta (tests/comum/aulas.rs não muda).
- Nenhuma outra é resolvida ou piorada. Os passos 1 a 4 removem duplicação que o crítico cobraria na 3ª cópia, sem
  tocar os arquivos das ressalvas abertas (`curriculo/validar.rs` muda, mas a mensagem de edição repetida do
  `mapa-curricular` D9 não é tocada).
