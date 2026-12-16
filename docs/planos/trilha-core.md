# Plano: trilha-core

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada (feature A de `docs/planos/trilha-dominio-revisao.md`):
sequência de aulas pelo mapa e domínio por tópico, no core.
**Tipo de entrega:** codigo   **Data:** 2026-12-08

**Onda 1**, em paralelo com `revisao-core` (arquivos disjuntos). Não mexe em `motor/`, `caderno/` nem no app.

## Objetivo
O core passa a ter as 50 aulas embutidas (carregadas sob demanda pelo id) e o módulo `trilha`: o progresso das aulas
(guardado em JSON versionado), as regras de aula dominada, tópico dominado, aula liberada, próxima aula e aula da vez
(regras 1–6 do plano-mestre) e a visão da trilha em texto, pronta para a tela da feature D.

## Fora do escopo
- Ligar o motor à trilha (`AulaConcluida` saindo da regência, `definir_aula`): feature D. Aqui `AulaConcluida` é só o
  tipo que a trilha recebe, montado à mão nos testes.
- App, persistência no navegador, tela: feature D.
- Prontidão (feature C) e revisão (feature B).
- Progresso separado por aluno na visão (regra 8: soma todos).

## Decisões de comportamento (fonte única: doc de `src/trilha/mod.rs`)
- **Tipos novos (`src/trilha/mod.rs`):**
  - `pub struct AulaConcluida { pub aluno: String, pub aula_id: String, pub acertos: u32, pub total: u32,
    pub dominio: crate::motor::atendimento::Dominio, pub nova_tentativa: bool }` — o que a regência entregará (D).
  - `pub enum SituacaoDaAula { Dominada { em: Data }, Liberada { tentativas: u32, melhor: Option<(u32, u32)> },
    BloqueadaPorTopico { falta: Vec<String> /* ids dos pré-requisitos não dominados, na ordem do mapa */ },
    BloqueadaPelaAnterior { anterior: String /* id da aula anterior do tópico */ } }`.
  - `pub enum RecusaDaTrilha { Inexistente, Bloqueada(SituacaoDaAula) }`.
  - `pub struct Trilha { progresso: ProgressoDaTrilha, escolhida: Option<String>, mudou: bool }` com
    `nova(progresso)`, `progresso()`, `escolhida()`, `escolher(&mut self, mapa, aula_id) -> Result<(), RecusaDaTrilha>`
    (aceita liberada ou dominada; recusa inexistente e bloqueada; não liga `mudou`: a escolha não é guardada),
    `aula_da_vez(&self, mapa) -> Option<&str>` (escolhida, senão `progresso.proxima_aula(mapa)`),
    `registrar(&mut self, c: &AulaConcluida, hoje: Data)` (passa ao progresso, apaga a escolha se for a mesma aula,
    liga `mudou`) e `tomar_mudou(&mut self) -> bool`.
- **Progresso (`src/trilha/progresso.rs`):** `ProgressoDaTrilha { aulas: Vec<AulaFeita> }`, uma `AulaFeita` por
  `(aluno, aula)`: `aluno`, `aula`, `tentativas: u32`, `ultima_em: Data`, `melhor_acertos: u32`, `total_saida: u32`,
  `dominada_em: Option<Data>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`).
  - `registrar(&mut self, c, hoje)`: sem entrada → cria com `tentativas = 1`; com entrada → `tentativas +=
    nova_tentativa as u32`; sempre `ultima_em = hoje`; `melhor_*` troca se `acertos` é maior (ou se `total` mudou);
    `dominada_em = Some(hoje)` na 1ª conclusão `Alcancado` (depois não muda nem some — regra 2).
  - Consultas, **somando todos os alunos** (regra 8): `aula_dominada(id) -> bool`, `dominada_em(id) -> Option<Data>`
    (a mais antiga), `tentativas(id) -> u32` (soma), `melhor(id) -> Option<(u32, u32)>` (maior acerto),
    `topico_dominado(&Topico) -> bool` (regra 3), `situacao(mapa, aula_id) -> Option<SituacaoDaAula>` (regra 4; `None`
    se nenhum tópico lista a aula), `proxima_aula<'m>(mapa: &'m MapaValido) -> Option<&'m str>` (regra 5),
    `topicos_dominados<'m>(mapa: &'m MapaValido) -> Vec<&'m Topico>` (ordem de ensino; a feature C usa).
  - Guardado: `VERSAO_PROGRESSO = 1`, `CHAVE_PROGRESSO = "olimpic.progresso-da-trilha.v1"`,
    `CHAVE_PROGRESSO_ILEGIVEL = "olimpic.progresso-da-trilha.v1.ilegivel"`, `para_json()` →
    `{"versao":1,"aulas":[...]}` e `ler_guardado(Option<&str>) -> guardado::Leitura<ProgressoDaTrilha>` por
    `guardado::ler_versionado(texto, VERSAO_PROGRESSO, "progresso da trilha")`.
- **Ordem das aulas (`src/curriculo/mod.rs`):** `MapaValido::aulas_em_ordem(&self) -> Vec<(&Topico, &str)>` — os
  tópicos de `ordem_de_ensino()` e, em cada um, `topico.aulas` (regra 1). É a única lista de ordem de aulas.
- **Visão (`src/trilha/visao.rs`):** `visao(trilha: &Trilha, mapa: &MapaValido, titulos: &BTreeMap<String, String>)
  -> VisaoTrilha` com `resumo`, `proxima`, `instrucao`, `blocos: Vec<BlocoDaTrilha { titulo, topicos:
  Vec<TopicoDaTrilha { cabecalho, aulas: Vec<AulaDaTrilha { id, rotulo, escolhivel, da_vez }> }> }>`. Textos (constantes
  ou funções únicas neste arquivo):
  - `resumo`: `"Tópicos dominados: {t} de {T} · Aulas dominadas: {a} de {A}"` (T = tópicos do mapa; A = aulas de
    `aulas_em_ordem`).
  - `proxima`: `"Próxima aula: {título}"`; com escolha: `"Aula escolhida: {título}"`; tudo dominado:
    `TRILHA_CONCLUIDA = "Todas as aulas da trilha foram dominadas. Continue com a revisão do caderno e os simulados."`.
  - `instrucao`: `COMO_COMECAR = "Para começar a aula, arraste um aluno até uma carteira."`.
  - bloco: `"{n}. {nome do bloco}"` (n a partir de 1).
  - tópico: `"{nome} — dominado"`, `"{nome} — liberado"` ou `"{nome} — bloqueado: domine antes {nomes}"` (nomes por
    `mapa.nome_do_topico`, separados por ", "). Bloqueado pela aula anterior não acontece no nível do tópico.
  - aula: `"{título} — dominada em {dd/mm/aaaa}"`; `"{título} — ainda não feita"`; `"{título} — melhor resultado: {a} de
    {t} nos itens de saída; refaça para dominar"`; `"{título} — bloqueada"`; a aula da vez ganha
    `" · próxima aula"` (ou `" · escolhida"`). `escolhivel` = dominada ou liberada. Título por `titulos`; sem título, o
    id.
- **Catálogo (`src/catalogo.rs`, `build.rs`, `src/pasta_json.rs`):** o `build.rs` gera também
  `$OUT_DIR/aulas_embutidas.rs` com `AULAS_JSON: &[(&str, &str)]` (id = nome do arquivo, texto) a partir de `aulas/`,
  com `rerun-if-changed`. `pasta_json::fonte_embutida(constante: &str, arquivos)` passa a receber o nome da constante
  (`"BANCO_JSON"` e `"AULAS_JSON"`; uma função só). Em `catalogo`:
  `aula(id: &str) -> Option<Arc<AulaValida>>` (procura em `AULAS_JSON`, valida com `aula::carregar`; aula embutida
  inválida é pânico com a mesma ajuda do banco: rode `cargo test -p olimpic-core catalogo`), `ids_das_aulas() ->
  Vec<&'static str>` e `titulos_das_aulas() -> Arc<BTreeMap<String, String>>` (leitura leve: `#[derive(Deserialize)]
  struct Cabecalho { id: String, titulo: String }`, sem validar o resto). `AULA_EM_USO_JSON` e `aula_em_uso()` não mudam.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Dominio` | `src/motor/atendimento.rs` (só leitura) | Campo de `AulaConcluida`; `Alcancado` dá o domínio |
| `MapaValido::{ordem_de_ensino, topico, topico_da_aula, nome_do_topico}`, `Topico::{aulas, pre_requisitos}` | `src/curriculo/mod.rs`, `tipos.rs` | Regras 1, 3, 4 e 5; nomes na visão |
| `guardado::{Leitura, ler_versionado}` | `src/guardado.rs` | Leitura defensiva do progresso (3º guardado) |
| `Data` (serde `aaaa-mm-dd`, Display `dd/mm/aaaa`) | `src/data.rs` | `ultima_em`, `dominada_em` e o texto "dominada em" |
| `pasta_json::{jsons_da_pasta, fonte_embutida}`, padrão de `catalogo::banco()` | `src/pasta_json.rs`, `src/catalogo.rs` | Embutir `aulas/` como o banco; `fonte_embutida` ganha o nome da constante (2º uso) |
| `aula::carregar`, `curriculo::conferir_aulas` | `src/aula/mod.rs`, `src/curriculo/mod.rs` | Validar a aula sob demanda; conferir que o embutido casa com o mapa |
| Fixture `tests/fixtures/curriculo/minimo.json` (tópicos A→B→C, `topico-a` com `aula-a`, B e C sem aula) | `crates/olimpic-core/tests/fixtures/` (só leitura) | Testes exatos das regras |

## Arquivos (lista fechada)
- `crates/olimpic-core/build.rs`
- `crates/olimpic-core/src/pasta_json.rs`
- `crates/olimpic-core/src/catalogo.rs`
- `crates/olimpic-core/src/lib.rs` (só `pub mod trilha;`)
- `crates/olimpic-core/src/curriculo/mod.rs` (só `aulas_em_ordem` e o teste dela)
- `crates/olimpic-core/src/trilha/mod.rs` (novo)
- `crates/olimpic-core/src/trilha/progresso.rs` (novo)
- `crates/olimpic-core/src/trilha/visao.rs` (novo)
- `crates/olimpic-core/tests/trilha.rs` (novo)

## Passos
1. **Embutir as aulas** — arquivos: `build.rs`, `src/pasta_json.rs`, `src/catalogo.rs` — testes (em `catalogo.rs` e
   `pasta_json.rs`): `aulas_embutidas_sao_a_pasta` (mesma contagem e textos de `PASTA_AULAS`, como
   `banco_embutido_e_a_pasta`; falha sem o `build.rs` novo), `toda_aula_embutida_e_valida_com_o_id_do_arquivo`
   (`aula(id)` é `Some` e `aula.id == id` para os 50), `aula_inexistente_e_none`, `embutidas_casam_com_o_mapa`
   (`curriculo::conferir_aulas(&mapa, &ids_das_aulas())` vazio), `titulos_leves_iguais_aos_da_aula`
   (`titulos_das_aulas()[id] == aula(id).titulo` para os 50) e `fonte_embutida_usa_o_nome_da_constante` (gera
   `pub const AULAS_JSON` e `pub const BANCO_JSON`; o teste antigo de pasta vazia passa a dar o nome).
2. **Ordem das aulas** — arquivo: `src/curriculo/mod.rs` — teste `aulas_em_ordem_segue_blocos_e_topicos`: no mapa
   real tem 50 itens, o 1º é `("operacoes-e-calculo-esperto", "calculo-esperto")`, o 2º `estimativa-e-limites`, o 3º
   `soma-dos-algarismos`; na fixture mínima, só `aula-a`.
3. **Progresso e guardado** — arquivos: `src/trilha/progresso.rs`, `src/trilha/mod.rs`, `src/lib.rs` — testes
   unitários: `primeira_conclusao_cria_com_uma_tentativa`, `nova_tentativa_falsa_nao_conta`,
   `melhor_resultado_so_sobe`, `dominio_fica_na_primeira_vez_e_nao_some` (Alcancado em 05/12, NaoAlcancado em 06/12 →
   `dominada_em` continua 05/12), `soma_os_alunos` (Ana não domina, Bruno domina → aula dominada; tentativas somadas),
   `serde_ida_e_volta_com_json_literal` (fixa o JSON: `{"versao":1,"aulas":[{"aluno":"Ana","aula":"aula-a",
   "tentativas":1,"ultima_em":"2026-12-05","melhor_acertos":2,"total_saida":3,"dominada_em":"2026-12-05"}]}`; sem
   domínio, a chave `dominada_em` não aparece), `ilegivel_por_json_e_por_versao` (motivo `"versão 2 do progresso da
   trilha; este app lê a versão 1"`) e `ausente_e_vazio`.
4. **Regras de liberação e aula da vez** — arquivos: `src/trilha/mod.rs`, `src/trilha/progresso.rs` — testes com a
   fixture mínima (unitários): `sem_progresso_so_a_aula_a_liberada` (`situacao("aula-a")` = `Liberada{0, None}`;
   `proxima_aula` = `aula-a`), `topico_sem_aula_nunca_dominado_e_bloqueia` (com `aula-a` dominada: `topico-a`
   dominado, `topico-b` não, `proxima_aula` = `None`), `escolher_recusa_inexistente_e_bloqueada`,
   `escolha_vale_ate_concluir_aquela_aula` (escolhe, `aula_da_vez` = escolhida; registrar **outra** aula mantém;
   registrar a escolhida apaga), `registrar_liga_mudou_e_escolher_nao`.
   Testes no mapa real (`tests/trilha.rs`, com `catalogo::mapa_curricular()`): `mapa_real_no_comeco_libera_4_aulas`
   (escolhíveis, na ordem: `calculo-esperto`, `verdade-e-mentira`, `listagem-organizada`, `angulos-numa-volta`;
   próxima `calculo-esperto`), `aula_seguinte_do_topico_espera_a_anterior` (com `calculo-esperto` dominada: 5
   escolhíveis, `estimativa-e-limites` liberada, `soma-dos-algarismos` `BloqueadaPorTopico{falta:
   ["operacoes-e-calculo-esperto"]}`, próxima `estimativa-e-limites`), `primeiro_topico_dominado_libera_14_aulas`
   (com as duas aulas de "Operações e cálculo esperto": 1 tópico dominado, 14 escolhíveis, próxima
   `soma-dos-algarismos`; comentário "números do mapa de 2026-12-08: atualizar se o mapa mudar") e
   `proxima_aula_sempre_liberada_no_mapa_real` (dominando as aulas uma a uma na ordem de `aulas_em_ordem`, a cada
   passo `situacao(proxima)` é `Liberada`; no fim `proxima_aula` é `None`). Todos falham sem as regras 4 e 5.
5. **Visão da trilha** — arquivo: `src/trilha/visao.rs` — testes de texto exato com a fixture mínima e títulos
   montados à mão: `visao_vazia_textos_exatos` (`"Tópicos dominados: 0 de 3 · Aulas dominadas: 0 de 1"`,
   `"Próxima aula: Aula A"`, blocos `"1. Primeiro bloco"` e `"2. Segundo bloco"`, tópico `"Tópico A — liberado"`,
   `"Tópico B — bloqueado: domine antes Tópico A"`, aula `"Aula A — ainda não feita · próxima aula"`, escolhível),
   `visao_com_tentativa_e_com_dominio` (`"Aula A — melhor resultado: 1 de 3 nos itens de saída; refaça para dominar"`;
   depois `"Aula A — dominada em 05/12/2026"`, `"Tópico A — dominado"` e a próxima vira `TRILHA_CONCLUIDA`),
   `visao_com_escolha` (`"Aula escolhida: …"` e o sufixo `" · escolhida"`), `titulo_ausente_usa_o_id`.
   No mapa real (`tests/trilha.rs`): `visao_real_no_comeco` (resumo `"Tópicos dominados: 0 de 36 · Aulas dominadas: 0
   de 50"`, próxima `"Próxima aula: Cálculo esperto: agrupar, distribuir e compensar"`, 15 blocos, 4 aulas com
   `escolhivel`).
6. **Doc do módulo** — arquivo: `src/trilha/mod.rs` — o `//!` traz as regras 1–8 do plano-mestre numeradas e o formato
   do guardado (como `historico.rs`); `cargo doc` sem aviso (o portão já roda clippy; links `[`…`]` válidos).

## Paralelismo
Sequencial dentro da feature. Roda em paralelo com `revisao-core` (onda 1): nenhuma das duas toca os arquivos da outra
(esta não toca `motor/` nem `caderno/`; a outra não toca `catalogo.rs`, `build.rs`, `lib.rs`, `curriculo/` nem
`trilha/`).

## Ordem de merge
feat/trilha-core → feat/revisao-core (ver o plano-mestre)

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --lib trilha::` → ao menos 17 testes, todos passando
      (os 8 do passo 3, os 5 do passo 4 e os 4 do passo 5).
- [ ] `cargo test -p olimpic-core --test trilha` → 5 testes, todos passando (`mapa_real_no_comeco_libera_4_aulas`,
      `aula_seguinte_do_topico_espera_a_anterior`, `primeiro_topico_dominado_libera_14_aulas`,
      `proxima_aula_sempre_liberada_no_mapa_real`, `visao_real_no_comeco`).
- [ ] `cargo test -p olimpic-core --lib catalogo::` → passa, com `toda_aula_embutida_e_valida_com_o_id_do_arquivo`
      e `aulas_embutidas_sao_a_pasta` conferindo 50 aulas.
- [ ] `cargo test -p olimpic-core --lib curriculo::` → passa, com `aulas_em_ordem_segue_blocos_e_topicos`.
- [ ] `bash scripts/check.sh --quick` passa no worktree.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Validar as 50 aulas a cada chamada de `aula(id)` custa tempo | baixa | Só a aula pedida é validada; o app (D) guarda o `Arc` e só pede outra quando a aula da vez muda |
| `Cabecalho` leve divergir do formato | baixa | Teste `titulos_leves_iguais_aos_da_aula` para as 50 |
| Literais do mapa real envelhecem com mudanças do mapa | média | Só 3 literais de sanidade, comentados; o resto é derivado do próprio mapa |
| `fonte_embutida` mudar quebra o `build.rs` do banco | baixa | O teste `banco_embutido_e_a_pasta` continua; o `build.rs` gera os dois arquivos |

## Ressalvas pendentes afetadas
Nenhuma.
