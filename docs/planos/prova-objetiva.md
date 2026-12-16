# Plano: prova-objetiva

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 2 de `docs/planos/banco-e-simulados.md`): core da
aplicação de prova objetiva (relógio, responder, marcar, entregar, nota oficial, resultado por questão e por tópico),
treino sorteado por semente e banco embutido no binário.
**Tipo de entrega:** codigo   **Data:** 2026-12-07

## Objetivo
O core passa a **aplicar** uma prova objetiva (simulado completo da OBMEP 1ª fase ou do Canguru, ou treino sorteado):
o aluno responde, limpa, marca para revisar, pausa (DECISÃO 3), entrega ou o tempo acaba e a prova se entrega sozinha;
sai um resultado com a nota pela regra oficial (Canguru exato, com desconto de 25% e bônus de 24), acertos por questão
e por tópico e o erro previsto de cada alternativa errada. O banco (`banco/*.json`) passa a ir embutido no binário,
sem lista à mão, por `catalogo::banco()`. A tela (`prova-objetiva-tela`, onda 3) só desenha isso.

## Fora do escopo
- Qualquer mudança em `crates/olimpic-app/` (tela: onda 3). O app não chama nada novo ainda.
- Prova discursiva e correção por critérios (`prova-discursiva`, onda 4). Aqui a regra `MelhoresN` só é calculada sobre
  pontos já dados (para a discursiva reusar), sem itens nem critérios.
- Caderno de erros com origem de prova (`caderno-provas`): o resultado **expõe** o erro previsto de cada questão errada,
  mas nada é gravado no caderno.
- Histórico de resultados e persistência (`simulados-e-historico`). Recarregar a página perde a prova (DECISÃO 3): nada
  a fazer no core.
- Conteúdo em `banco/` e qualquer arquivo de `tests/comum/` (são do lote `banco-obmep-f1-1`, em paralelo).
- Tempo especial (3h30) e "rasurada ou dupla" do Canguru (suposições do plano-mestre).

## Decisões de comportamento (fixadas aqui; DECISÃO 3 do plano-mestre já tomada: pausa permitida e registrada)
- **Relógio:** `agora: f64` em segundos (a unidade de `egui::InputState::time`), injetado em toda chamada; guardado
  num `relogio::Relogio` (nunca recua, ignora NaN/infinito). A prova nasce num `inicio`.
- **Duração:** simulado = `formato().minutos × 60`; treino = minutos proporcionais (abaixo).
- **Pausa:** `pausar(agora)` congela o tempo; enquanto pausada, `responder`, `limpar` e `marcar` devolvem
  `Err(ErroProva::Pausada)` (a folha fica escondida na tela). `retomar(agora)` volta a contar. O resultado registra o
  número de pausas (`pausas > 0` ⇒ "feito com pausa").
- **Tempo esgotado:** `atualizar(agora)` entrega sozinha quando o tempo usado (sem as pausas) chega à duração; o tempo
  usado registrado é a duração exata (não o `agora` atrasado). Depois de entregue, toda ação devolve
  `Err(ErroProva::Encerrada)` e `atualizar` não emite de novo.
- **Nota:** `Soma` → soma dos valores das certas. `ComDesconto { desconto_pct, bonus }` → certa +valor; errada
  −valor × pct/100; em branco 0; mais `bonus` **só no simulado completo** (no treino, sem bônus: o bônus é o piso da
  prova inteira). `MelhoresN(n)` → soma das `n` maiores pontuações. Tudo em centésimos `i64`, convertido para
  `aula::Numero` exato no fim (nada de `f64`).
- **Treino:** questões sorteadas de um estilo objetivo (e, se pedido, de um tópico), com semente injetada
  (Fisher–Yates com `sorteio::Lcg`), depois ordenadas por valor sem desfazer o sorteio dentro do mesmo valor (ordem
  estável: no Canguru o treino fica 3, 4, 5). Minutos = ⌈`minutos` × n ÷ `questoes`⌉, no mínimo 1 (OBMEP 5 questões →
  38 min; Canguru 6 → 25 min).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `relogio::Relogio` | `crates/olimpic-core/src/relogio.rs` | Tempo da prova (`marcar`, `ver`); nenhum relógio novo |
| `teste_aux::Lcg` | `src/teste_aux.rs` (hoje só de teste) | **Movido** para `src/sorteio.rs` (`pub(crate)`), usado pelo treino; `teste_aux` reexporta (`pub(crate) use crate::sorteio::Lcg;`) e os testes de `ocupacao`, `sessao` e `motor` não mudam |
| `banco::{ListaValida, Lista, Questao, Gabarito, Estilo, FormatoOficial, RegraDaNota, TipoQuestao, carregar, conferir_banco}` | `src/banco/` (feature `banco-formato`) | Entrada da prova; regra da nota e duração vêm de `Estilo::formato()` |
| `aula::{MultiplaEscolha, Letra, Numero}`, `MultiplaEscolha::erro_de` | `src/aula/tipos.rs`, `numero.rs` | Gabarito; erro previsto da alternativa marcada; nota exata |
| `validacao::jsons_da_pasta` | `src/validacao.rs:174` | **Movida** para `src/pasta_json.rs` (só `std`), para o `build.rs` e o crate usarem a mesma função; `validacao` reexporta e `aula` continua reexportando |
| `catalogo::{PASTA_BANCO, mapa_curricular}` e o padrão de `aula_em_uso` (pânico com instrução) | `src/catalogo.rs` | `BANCO_JSON` e `banco()` |
| `teste_aux::minima_texto` (padrão) | `src/teste_aux.rs` | Modelo de `banco_minima()` e `simulado_de_teste` |
| Fixture `tests/fixtures/banco/minima.json` | `banco-formato` | Questão objetiva de base dos testes |

## Arquivos (lista fechada)
`crates/olimpic-core/build.rs` (novo), `src/pasta_json.rs` (novo), `src/sorteio.rs` (novo),
`src/prova/{mod.rs,nota.rs,treino.rs,resultado.rs}` (novos), `src/validacao.rs`, `src/teste_aux.rs`,
`src/catalogo.rs`, `src/lib.rs`, `src/aula/numero.rs` (só `Numero::fracao`), `tests/prova_objetiva.rs` (novo),
`tests/fixtures/banco-embutido/{a.json,b.json,leia.txt,sub/c.json}` (novos). Nada em `tests/comum/`.

## Passos

1. **`Lcg` em `src/sorteio.rs`** — arquivos: `src/sorteio.rs`, `src/teste_aux.rs`, `src/lib.rs`.
   - `pub(crate) struct Lcg(pub u64)` com `proximo(limite)` (código movido) e `embaralhar<T>(&mut self, &mut [T])`
     (Fisher–Yates de trás para a frente). Doc: semente sempre injetada (regra 3 do `CLAUDE.md`).
   - Testes unitários: `mesma_semente_mesma_sequencia`, `embaralhar_e_permutacao` (mesmos elementos),
     `embaralhar_muda_com_a_semente`. Os testes que usam `teste_aux::Lcg` passam sem mudança.

2. **Pasta de JSON sem dependências e fonte embutida** — arquivos: `src/pasta_json.rs`, `src/validacao.rs`,
   `src/lib.rs`, `build.rs`, `tests/fixtures/banco-embutido/*`.
   - `pasta_json.rs` (só `std`, para ser incluído pelo `build.rs` com `#[path = "src/pasta_json.rs"] mod pasta_json;`):
     `pub fn jsons_da_pasta(&Path) -> Result<Vec<PathBuf>, String>` (movida de `validacao.rs`, mesma mensagem) e
     `pub fn fonte_embutida(arquivos: &[PathBuf]) -> String`, que gera
     `pub const BANCO_JSON: &[(&str, &str)] = &[("<nome sem .json>", include_str!(<caminho absoluto em literal Rust>)), ...];`
     (caminho com `{:?}`, que escapa como literal). `validacao.rs` passa a `pub use crate::pasta_json::jsons_da_pasta;`.
     No crate, `fonte_embutida` só é usada em teste: `#[cfg_attr(not(test), allow(dead_code))]` com comentário do porquê.
   - `build.rs`: pasta = `CARGO_MANIFEST_DIR/../../banco`; `cargo:rerun-if-changed=<pasta>` e um por arquivo; escreve
     `$OUT_DIR/banco_embutido.rs` com `fonte_embutida(&jsons_da_pasta(&pasta)?)`; se a pasta não existir, falha com
     mensagem clara. Sem dependências novas (nada em `Cargo.toml`).
   - Fixture `tests/fixtures/banco-embutido/`: `a.json`, `b.json` (conteúdo qualquer, curto), `leia.txt` e
     `sub/c.json` (não entram).
   - Testes unitários em `pasta_json.rs`: `fonte_embutida_so_os_json_diretos_em_ordem` (na fixture: nomes `a` e `b`,
     nessa ordem, cada um com `include_str!`), `fonte_embutida_de_pasta_vazia_e_lista_vazia`. Os testes de
     `aula/pasta.rs` e `tests/validar_aula.rs` passam sem mudança.

3. **Catálogo do banco** — arquivo: `src/catalogo.rs`.
   - `include!(concat!(env!("OUT_DIR"), "/banco_embutido.rs"));` (dá `BANCO_JSON`), doc dizendo que vem do `build.rs` e
     que acrescentar um lote é só criar `banco/<id>.json`.
   - `pub fn banco() -> Arc<[ListaValida]>`: carrega cada texto (`banco::carregar`), confere que o nome é o `id` e roda
     `conferir_banco` com `mapa_curricular()`; pânico com instrução ("rode `cargo test -p olimpic-core --test banco`").
   - Testes unitários: `banco_embutido_e_a_pasta` (nomes de `BANCO_JSON` = arquivos de `jsons_da_pasta(PASTA_BANCO)` e
     cada texto = `read_to_string` do arquivo: pega `build.rs` desatualizado), `banco_embutido_e_valido` (`banco()` não
     entra em pânico; `len()` = número de arquivos).

4. **Nota exata** — arquivos: `src/aula/numero.rs`, `src/prova/nota.rs`.
   - `Numero::fracao(num: i64, den: i64) -> Result<Numero, ErroNumero>` (público, chama `novo`); teste
     `fracao_reduz_e_confere_limites` (`fracao(141, 2)` = `ler("70,5")`; denominador 0 → `DenominadorZero`).
   - `nota.rs`: `pub enum Acerto { Certo, Errado, EmBranco }`; `pub fn pontos(regra: RegraDaNota, valor: u32, acerto)
     -> i64` (centésimos); `pub fn total(regra, pontos: &[i64], com_bonus: bool) -> Numero`; `pub fn maxima(regra,
     valores: &[u32], com_bonus) -> Numero`; `pub fn texto_da_nota(&Numero) -> String` com vírgula (`"70,5"`, `"17,25"`,
     `"120"`, `"-0,75"`; denominadores só 1, 2, 4, 5, 10, 20, 25, 50, 100 — os que saem de centésimos).
   - Testes unitários: `canguru_vinte_e_quatro_respostas_conhecidas` (3 pontos: 6 certas, 1 errada, 1 em branco; 4
     pontos: 5, 2, 1; 5 pontos: 3, 3, 2 → 17,25 + 18 + 11,25 + 24 = **70,5**), `canguru_tudo_certo_120_tudo_errado_0_
     em_branco_24`, `obmep_soma_das_certas` (13 certas de 20 → 13), `melhores_n_soma_as_maiores` (OPM `[2,0,3,5,1,4,6]`,
     5 maiores → 20), `treino_sem_bonus` (Canguru com `com_bonus = false`: uma errada de 3 → −0,75), `maxima_por_estilo`
     (OBMEP 20, Canguru 120), `texto_da_nota_com_virgula`.

5. **Aplicação da prova** — arquivos: `src/prova/mod.rs`, `src/prova/resultado.rs`, `src/lib.rs` (`pub mod prova;`),
   `src/teste_aux.rs`.
   - `mod.rs`: doc da máquina de estados (as "Decisões de comportamento" acima, fonte única). Tipos:
     `pub enum Modo { Simulado, Treino }`, `pub enum Situacao { EmBranco, Respondida, MarcadaEmBranco,
     MarcadaRespondida }`, `pub enum MotivoEntrega { Entregue, TempoEsgotado }`, `pub enum ErroProva { NaoESimulado,
     NaoObjetiva { questao: String }, EstiloMisturado { questao: String }, SemQuestoes, PoucasQuestoes { pedidas,
     disponiveis }, ForaDaProva(usize), Pausada, Encerrada }` (com `Display` em português) e `pub struct Prova`.
   - `Prova::simulado(&ListaValida, inicio) -> Result<Prova, ErroProva>` (lista com `simulado` de estilo objetivo);
     `Prova::treino(estilo, Vec<Questao>, inicio)` (todas do estilo e objetivas, ao menos uma).
   - Ações (todas com `agora`): `responder(i, Letra)`, `limpar(i)`, `marcar(i)` (alterna), `pausar`, `retomar`,
     `entregar -> Resultado`, `atualizar -> Option<Resultado>` (só na transição para tempo esgotado). Consultas:
     `questoes()`, `resposta(i)`, `situacao(i)`, `respondidas()`, `restante(agora) -> f64`, `pausada()`, `estilo()`,
     `modo()`, `duracao()`, `resultado() -> Option<&Resultado>`.
   - `pub fn texto_do_tempo(segundos: f64) -> String` (`"2:30:00"`, `"0:00:01"` até zerar, arredondando para cima;
     `"0:00:00"` no fim). Texto do domínio no core (regra 2).
   - `resultado.rs`: `pub struct Resultado { modo, estilo, questoes: Vec<ResultadoQuestao>, por_topico: Vec<PorTopico>,
     nota: Numero, nota_maxima: Numero, segundos_usados: f64, motivo: MotivoEntrega, pausas: u32 }` com
     `acertos()` e `com_pausa()`; `ResultadoQuestao { id, topico, resposta: Option<Letra>, correta: Letra, acerto:
     Acerto, pontos: Numero, erro: Option<String> }` (`erro` = `MultiplaEscolha::erro_de(resposta)` se errada);
     `PorTopico { topico, certas, total }` na ordem da 1ª aparição.
   - `teste_aux`: `banco_minima() -> ListaValida` (lê `tests/fixtures/banco/minima.json`) e
     `simulado_de_teste(estilo: Estilo) -> ListaValida` (copia a questão objetiva da mínima `formato().questoes` vezes
     com ids `sim-q01`…, ajusta `estilo`, referência e valores — `[1; 20]` ou faixas 3/4/5 — e marca `simulado`).
   - Testes unitários em `mod.rs`: `simulado_dura_o_tempo_oficial` (OBMEP 9000 s, Canguru 6000 s),
     `rejeita_lista_que_nao_e_simulado` (mínima → `NaoESimulado`), `rejeita_discursiva_no_treino`,
     `responder_limpar_e_marcar_mudam_a_situacao`, `fora_da_prova` (índice 20 → `ForaDaProva(20)`),
     `pausa_congela_o_relogio_e_bloqueia_respostas` (pausa de 600 s não conta; `responder` → `Pausada`; resultado com
     `pausas = 1`), `tempo_esgotado_entrega_sozinha_uma_vez` (`atualizar(inicio + 9000.0)` devolve o resultado com
     `TempoEsgotado` e 9000 s; a 2ª chamada devolve `None`; `responder` → `Encerrada`),
     `relogio_que_recua_ou_nan_nao_estraga` (`agora` menor ou NaN não muda `restante`), `texto_do_tempo_arredonda_para_cima`,
     `resultado_por_questao_e_por_topico` (simulado de teste com respostas fixas: acertos, pontos, `erro` da alternativa
     marcada, `por_topico`), `canguru_aplicado_da_a_nota_da_regra` (as 24 respostas do passo 4 marcadas na prova →
     70,5).

6. **Treino sorteado** — arquivo: `src/prova/treino.rs`.
   - `pub struct PedidoTreino { estilo: Estilo, topico: Option<String>, quantidade: usize }`;
     `pub fn questoes_disponiveis(listas: &[ListaValida], estilo, topico) -> Vec<&Questao>` (objetivas do estilo, sem
     repetir id, na ordem das listas); `pub fn sortear(listas, &PedidoTreino, semente: u64) -> Result<Vec<Questao>,
     ErroProva>`; `pub fn minutos_proporcionais(formato: &FormatoOficial, n: usize) -> u32`.
   - Testes unitários: `mesma_semente_mesmo_treino`, `sementes_diferentes_mudam_a_ordem`, `filtra_estilo_e_topico`,
     `pede_mais_do_que_tem` (`PoucasQuestoes { pedidas: 21, disponiveis: 20 }`), `canguru_fica_em_ordem_de_valor`,
     `minutos_proporcionais` (OBMEP 5 → 38, 20 → 150; Canguru 6 → 25, 24 → 100; 1 questão → ≥ 1).

7. **Teste de integração** — arquivo: `tests/prova_objetiva.rs` (só API pública; sem `mod comum`).
   - `nota_do_canguru_com_numeros_fixos` (via `prova::nota`, as 24 respostas do passo 4 → `"70,5"` em `texto_da_nota`;
     é o aceite do plano-mestre), `todo_simulado_objetivo_embutido_abre` (para cada lista de `catalogo::banco()` com
     `simulado` objetivo: `Prova::simulado` abre, número de questões e duração oficiais; entregar em branco dá 0 na
     OBMEP e 24 no Canguru), `treino_do_banco_embutido_e_deterministico` (se houver ao menos 5 questões `obmep-f1` no
     banco: duas chamadas com a mesma semente dão os mesmos ids; senão o teste confere `PoucasQuestoes`),
     `prova_inteira_com_relogio` (treino de 1 questão da fixture mínima carregada com `banco::carregar`: responder certo,
     entregar → 1 acerto, `segundos_usados` = diferença dos instantes).
   - Antes do merge do lote, o banco embutido tem 0 listas e os dois testes do banco cobrem o caso vazio; depois do
     merge do lote (que vem antes, na ordem), eles exercitam `obmep-f1-1` no `main`.

## Paralelismo
Roda em paralelo com `banco-obmep-f1-1` (onda 2), cada um no seu worktree. Arquivos disjuntos: esta feature só toca a
lista da seção "Arquivos"; o lote toca `banco/obmep-f1-1.json`, `tests/banco_obmep_f1_1/`, `tests/comum/{banco.rs,
mod.rs}` e `tests/aulas_do_curso.rs`. Por isso esta feature **não** usa nem edita `tests/comum/`.

## Ordem de merge
feat/banco-obmep-f1-1 → feat/prova-objetiva

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib prova::` → passa (≥ 24 testes dos passos 4 a 6).
- [ ] `cargo test -p olimpic-core --lib sorteio:: pasta_json:: catalogo::` → passa.
- [ ] `cargo test -p olimpic-core --test prova_objetiva` → 4 passed.
- [ ] `cargo test -p olimpic-core` → passa inteiro (os testes que usam `teste_aux::Lcg` e `jsons_da_pasta` sem mudança).
- [ ] `grep -rn "struct Lcg" crates/olimpic-core/src` → só `src/sorteio.rs`; `grep -rn "fn jsons_da_pasta" crates/olimpic-core`
      → só `src/pasta_json.rs`.
- [ ] `grep -rnE "egui|eframe|web_sys|wasm_bindgen|Instant::now|SystemTime" crates/olimpic-core/src/prova crates/olimpic-core/build.rs`
      → nada (relógio e semente injetados).
- [ ] Banco embutido sem lista à mão: criar um `banco/zz-teste.json` copiado de `tests/fixtures/banco/minima.json` (com
      `id` `zz-teste`), rodar `cargo test -p olimpic-core --lib catalogo::` → passa com uma lista a mais; apagar o arquivo.
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `crates/olimpic-app/`, `banco/`,
      `tests/comum/`.
- [ ] `bash scripts/check.sh --quick` passa; o portão completo (etapa 4) inclui clippy WASM e `trunk build` (o
      `build.rs` roda no host e o `include_str!` absoluto funciona no WASM).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `build.rs` não perceber arquivo novo ou mudado (relógio do Windows atrás da VM) | baixa | `rerun-if-changed` na pasta e em cada arquivo; `banco_embutido_e_a_pasta` compara nomes **e** textos e falha se o embutido envelhecer |
| Clippy reclamar de função não usada em `pasta_json.rs` (compilado no crate e no `build.rs`) | média | Ambas as funções usadas no `build.rs`; no crate, `fonte_embutida` com `allow(dead_code)` só fora de teste, comentado |
| Erro de arredondamento na nota do Canguru | baixa | Centésimos inteiros e `Numero` exato; teste com 70,5, 120, 0 e 24 |
| Montar simulado de teste duplicar o `canguru()` de `tests/banco.rs` | média | O teste de integração não monta simulado (usa `prova::nota` e o banco embutido); a montagem fica só em `src/teste_aux.rs` (testes unitários, que não alcançam `tests/`). Se o crítico cobrar, a extração para `tests/comum` vira feature de infraestrutura depois da onda 2 (esta onda não pode tocar `tests/comum`) |
| Pausa virar "trapaça" (pensar com a folha escondida) | baixa | Fica registrada no resultado (`pausas`); a tela (onda 3) diz "feito com pausa" |
| Tempo esgotado perdido se a tela não chamar `atualizar` | média | Toda ação confere o prazo antes (responder depois do prazo entrega e devolve `Encerrada`); a tela da onda 3 chama `atualizar` a cada quadro |

## Ressalvas pendentes afetadas
Nenhuma. (Não toca `voz.rs`, `caderno.rs`, `curriculo/` nem os testes das aulas.)

## Ajuste do orquestrador (antes da execução)

Os montadores de teste `objetiva`, `lista` e `canguru` saem de `tests/banco.rs` e vão para `tests/comum/fixtures.rs`
na correção da rodada 1 de `banco-formato` (antes do merge dela). Os testes de integração desta feature
(`tests/prova_objetiva.rs`) usam esses montadores de `comum::fixtures` em vez de criar uma segunda cópia; só o que
precisar estar dentro do crate (testes unitários em `src/`) fica em `src/teste_aux.rs`, sem repetir o que os testes de
integração já montam. Esta feature continua sem editar `tests/comum/`.
