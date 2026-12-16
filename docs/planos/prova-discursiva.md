# Plano: prova-discursiva

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 4 de `docs/planos/banco-e-simulados.md`): core da prova
discursiva (OBMEP 2ª fase, OBM, OPM) com correção por etapas — resposta final de cada item conferida sozinha,
autoavaliação critério a critério **depois** de ver a solução comentada (decisão 1 do plano-mestre, tomada pelo
orquestrador em 2026-12-07), nota pela regra oficial e erros dos critérios não cumpridos.
**Tipo de entrega:** codigo   **Data:** 2026-12-08

## Objetivo
O core passa a **aplicar e corrigir** uma prova discursiva: o aluno digita a resposta final de cada item (lida com o
mesmo leitor das aulas), entrega, vê o que a conferência automática deu, abre a solução comentada de cada questão e marca
cada critério de justificativa como cumprido ou não; ao concluir sai um resultado com os pontos de cada critério, item e
questão, a nota pela regra do estilo (soma; OPM: as 5 maiores) e a lista de erros previstos revelados, pronta para o
caderno (onda 6) e para a tela (onda 5).

## Fora do escopo
- **Relógio, pausa e tempo esgotado** da prova discursiva. A lógica de tempo hoje mora dentro de `Prova`
  (`src/prova/mod.rs`, que a onda 3 está editando); extraí-la agora seria mexer num arquivo dela. A extração para
  `src/prova/tempo.rs` e o uso na folha discursiva ficam em `prova-discursiva-tela` (onda 5; plano-mestre atualizado).
  Aqui `entregar()` é a transição que a tela chamará quando o aluno entregar ou o tempo acabar.
- Tela (onda 5), gravação no caderno de erros (onda 6, `caderno-provas`), treino discursivo sorteado e histórico
  (onda 7), placar por tópico (cada questão do resultado traz o `topico`; o item 13 agrega).
- Mudar o formato do banco, o validador, `banco/LEIA-ME.md` ou qualquer `banco/*.json` (o lote `banco-obmep-f2-1`, em
  paralelo, não precisa de extensão de formato).
- Arquivos da onda 3, em execução: `src/prova/{mod.rs,sala.rs,visao.rs}`, `src/sala.rs`, `crates/olimpic-app/**`,
  `banco/canguru-1.json`, `tests/banco_canguru_1/`. E todo `tests/comum/` (é do lote, em paralelo; aqui só se importa).
- Correção por LLM ou reconhecimento de escrita.

## Decisões de comportamento (fixadas aqui; fonte única: doc de `src/discursiva/mod.rs`)
- **Módulo:** `olimpic_core::discursiva` (pasta `src/discursiva/`), e não `prova::discursiva` como dizia o plano-mestre:
  declarar o submódulo exigiria editar `src/prova/mod.rs`, arquivo da onda 3. O módulo reusa `prova::{Modo, ErroProva,
  nota}` e é citado no doc de `src/prova/mod.rs` só quando a onda 5 mexer nele.
- **Etapas:** `Resolvendo` → (`entregar`) → `Autoavaliacao` → (`concluir`) → `Concluida`. Ação fora da sua etapa
  devolve `ErroDiscursiva::ForaDaEtapa { atual }`.
- **Resolvendo:** `responder(q, item, texto)` só em item com `resposta` numérica: lê com
  `avaliacao::ler_resposta_numerica(texto, unidade)`; texto inválido devolve `ErroDiscursiva::Entrada(ErroEntrada)` e
  **não** guarda nada (a tela mostra `ErroEntrada::mensagem`). `escolher(q, item, Letra)` só em item de múltipla
  escolha. Tipo trocado → `TipoDeResposta`; item sem `resposta` → `SemRespostaFinal` (a justificativa vai no papel).
  `limpar(q, item)` apaga.
- **Entregar:** trava as respostas e confere cada item com `resposta`: **cumprido** se `avaliacao::conferir` aceita;
  **não cumprido** se errou, com o erro previsto da resposta (`RespostaNumerica::erro_de` / alternativa) ou, se ela não
  apontar nenhum, o `erro` do critério `resposta`; **em branco** sem resposta (0 ponto, sem erro).
- **Autoavaliação:** `ver_solucao(q)` libera os critérios da questão `q`; `marcar(q, criterio, Marca)` antes disso →
  `SolucaoNaoVista`. Critério `resposta` não se marca (`CriterioAutomatico`). Marcar de novo troca a marca;
  `desmarcar` volta a pendente.
- **Concluir:** permitido com critérios pendentes. Pendente vale 0 e **não** gera erro (o aluno não disse que errou;
  ex.: questão que não tentou); o resultado conta os pendentes e a tela avisa. **Não cumprido** vale 0 e gera o `erro`
  do critério, se houver.
- **Nota:** pontos da questão = soma dos critérios cumpridos (inteiros); `nota::total(regra, centésimos, leva_bonus)` e
  `nota::maxima` com a regra do estilo (`Soma` na OBMEP 2ª fase e na OBM; `MelhoresN(5)` na OPM). O bônus segue
  `nota::leva_bonus(modo)` (extraído: hoje é `modo == Modo::Simulado` em `prova/resultado.rs`); nenhuma regra
  discursiva tem bônus, mas a regra fica num lugar só.
- **Erros do resultado:** `ResultadoDiscursivo::erros()` = pares (questão, erro previsto) na ordem dos critérios, sem
  repetir o mesmo erro na mesma questão.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Modo`, `ErroProva` (`NaoESimulado`, `EstiloMisturado`, `SemQuestoes`, `ForaDaProva`) | `src/prova/mod.rs` (só leitura) | Modo da prova; erros de abertura embrulhados em `ErroDiscursiva::Prova` |
| `nota::{total, maxima, em_centesimos, texto_da_nota}` | `src/prova/nota.rs` | Nota e nota máxima pela regra do estilo (inclusive `MelhoresN` da OPM), sem conta nova |
| `ler_resposta_numerica`, `ErroEntrada`, `RespostaDada` e o miolo de `avaliar` | `src/avaliacao.rs` | Ler o número digitado; conferir a resposta do item. O miolo de `avaliar` (resposta × gabarito → certa e id do erro) é **extraído** para `conferir` (2º uso) |
| `resposta_certa`, `RespostaDada::texto` | `src/avaliacao.rs` | Só usam `p.resposta`: ganham as versões `resposta_certa_de(&Resposta)` e `RespostaDada::texto_de(&Resposta)`, que a tela da onda 5 usa no item; as antigas passam a chamá-las |
| `Aula::erro_previsto` | `src/aula/tipos.rs:466` | O `find` por id vira `aula::erro_por_id(&[ErroPrevisto], id)`, usado por `Aula::erro_previsto` e pelo novo `Questao::erro_previsto` (2º uso) |
| `banco::{ListaValida, Questao, Gabarito, Discursiva, Item, Criterio, TipoCriterio, Estilo, TipoQuestao}` | `src/banco/` | Entrada da prova; `formato().nota` dá a regra |
| `teste_aux::{banco_minima, simulado_de_teste}` | `src/teste_aux.rs` | Testes unitários; `simulado_de_teste` passa a montar simulados válidos de **todo** estilo discursivo (hoje só `ObmepF2`) |
| `comum::fixtures::{discursiva, lista, objetiva}`, `comum::banco_minima_valor` | `tests/comum/` (só leitura) | Testes de integração de OBM, OPM, OBMEP 2ª fase e da recusa de objetiva |
| `catalogo::banco()` | `src/catalogo.rs` | Abrir todo simulado discursivo embutido (depois do merge do lote, o `obmep-f2-1`) |

## Arquivos (lista fechada)
- `crates/olimpic-core/src/discursiva/mod.rs` (novo): doc (as decisões acima), `EtapaDiscursiva`, `Marca`,
  `ErroDiscursiva`, `RespostaConferida`, `ProvaDiscursiva` e testes unitários.
- `crates/olimpic-core/src/discursiva/resultado.rs` (novo): `ResultadoDiscursivo`, `ResultadoQuestaoDiscursiva`,
  `ResultadoItem`, `ResultadoCriterio`, `SituacaoCriterio`, `ErroDaProva`, textos e testes.
- `crates/olimpic-core/src/lib.rs` (só `pub mod discursiva;`).
- `crates/olimpic-core/src/avaliacao.rs` (`Conferencia`, `conferir`, `resposta_certa_de`, `RespostaDada::texto_de`).
- `crates/olimpic-core/src/aula/tipos.rs` (`erro_por_id`).
- `crates/olimpic-core/src/banco/tipos.rs` (`Questao::erro_previsto`, `Questao::discursiva`, `Item::criterio`).
- `crates/olimpic-core/src/prova/nota.rs` (`leva_bonus`) e `src/prova/resultado.rs` (passa a usá-la).
- `crates/olimpic-core/src/teste_aux.rs` (`simulado_de_teste` para OBM e OPM; ajuste de referência por estilo).
- `crates/olimpic-core/tests/prova_discursiva.rs` (novo).

Nada em `src/prova/mod.rs`, `src/sala.rs`, `crates/olimpic-app/`, `banco/`, `tests/comum/`.

## Passos

1. **Conferir resposta sem a aula** — arquivo: `src/avaliacao.rs`.
   - `pub struct Conferencia<'a> { pub correta: bool, pub erro: Option<&'a str> }` e
     `pub fn conferir<'a>(gabarito: &'a Resposta, dada: &RespostaDada) -> Result<Conferencia<'a>, Incompativel>` com o
     corpo do `match` de `avaliar` (linhas 186–205); `avaliar` passa a ser `conferir(&p.resposta, r)` +
     `aula.erro_previsto(id)`. `pub fn resposta_certa_de(r: &Resposta) -> String` e
     `RespostaDada::texto_de(&self, r: &Resposta) -> String` recebem os corpos; `resposta_certa(p)` e `texto(p)`
     delegam.
   - Testes novos: `conferir_numerica_com_erro_previsto` (gabarito 12 com erro 36 → `"36"` dá `correta: false,
     erro: Some(..)`; `"12/1"` aceita), `conferir_tipo_trocado_e_incompativel`, `resposta_certa_de_com_unidade`. Os
     testes atuais de `avaliacao` e do motor passam sem mudança (prova de que a extração não muda a regra).

2. **Erro previsto por id em um lugar** — arquivos: `src/aula/tipos.rs`, `src/banco/tipos.rs`.
   - `pub fn erro_por_id<'a>(erros: &'a [ErroPrevisto], id: &str) -> Option<&'a ErroPrevisto>` (reexportada por
     `aula` via `pub use tipos::*`); `Aula::erro_previsto` chama.
   - `Questao::erro_previsto(&self, id) -> Option<&ErroPrevisto>` (chama `erro_por_id`),
     `Questao::discursiva(&self) -> Option<&Discursiva>` e `Item::criterio(&self, id) -> Option<&Criterio>`.
   - Testes (módulo novo em `banco/tipos.rs`, com `teste_aux::banco_minima`): `erro_previsto_da_questao` (`e-x` da 2ª
     questão da mínima; `nao-existe` → `None`), `discursiva_e_criterio` (objetiva → `None`; item `a` tem `a-conta`).
   - `grep -rn "erros_previstos.iter().find" crates/olimpic-core/src` → só `erro_por_id`.

3. **Bônus em um lugar** — arquivos: `src/prova/nota.rs`, `src/prova/resultado.rs`.
   - `pub fn leva_bonus(modo: Modo) -> bool` (`modo == Modo::Simulado`, doc: "o bônus é o piso da prova inteira, não de
     um treino"); `Resultado::de` usa.
   - Teste `bonus_so_no_simulado`; os testes de `prova::` passam sem mudança.

4. **Simulados discursivos de teste** — arquivo: `src/teste_aux.rs`.
   - `fn referencia_do_estilo(q: &mut Value, estilo)`: `prova` = `formato().prova`, `nivel` = o de
     `identidade::prova_alvo`, `fase` = `formato().fase` (remove se `None`); substitui o caso especial do Canguru.
   - `simulado_de_teste(estilo)` para estilo discursivo usa a 2ª questão da mínima com: `valor` do formato
     (`do_simulado`; na OPM, `VALORES_OPM_DE_TESTE = [3, 3, 4, 4, 5, 5, 6]`, dentro da faixa 2 a 6), critérios
     `a-resposta` 1, `a-conta` valor − 2 (erro `e-x`), `b-prova` 1, e `resposta.numerica.erros = [{"valor": "36",
     "erro": "e-x"}]` no item `a` (36 = 6 × 6, coerente com `e-x` "confunde dobro com quadrado"). Doc atualizado.
   - Teste: `prova::tests::simulado_discursivo_nao_abre_como_prova_objetiva` continua passando; os do passo 5 abrem
     `ObmepF2`, `Obm` e `Opm` (sem o passo, `Obm`/`Opm` entram em pânico: soma dos critérios ≠ valor).

5. **Aplicação e autoavaliação** — arquivos: `src/discursiva/mod.rs`, `src/lib.rs`.
   - Tipos: `pub enum EtapaDiscursiva { Resolvendo, Autoavaliacao, Concluida }`, `pub enum Marca { Cumprido,
     NaoCumprido }`, `pub struct RespostaConferida { pub situacao: SituacaoCriterio, pub erro: Option<String> }`,
     `pub enum ErroDiscursiva { Prova(ErroProva), NaoDiscursiva { questao: String }, ItemInexistente { questao: usize,
     item: String }, CriterioInexistente { questao: usize, criterio: String }, SemRespostaFinal { item: String },
     TipoDeResposta { item: String }, Entrada(ErroEntrada), CriterioAutomatico { criterio: String },
     SolucaoNaoVista { questao: usize }, ForaDaEtapa { atual: EtapaDiscursiva } }` com `Display` em português,
     `std::error::Error` e `From<ErroProva>`.
   - `ProvaDiscursiva::simulado(&ListaValida)` (lista com `simulado` de estilo discursivo; objetivo →
     `NaoDiscursiva` da 1ª questão; sem `simulado` → `Prova(NaoESimulado)`) e `ProvaDiscursiva::treino(Estilo,
     Vec<Questao>)` (todas discursivas e do estilo, ao menos uma).
   - Consultas: `modo`, `estilo`, `etapa`, `questoes`, `resposta(q, item) -> Option<&RespostaDada>`,
     `com_resposta_final() -> usize` (itens com `resposta`), `respondidos() -> usize`,
     `conferencia(q, item) -> Option<&RespostaConferida>` (depois de entregar), `solucao_vista(q)`,
     `marca(q, criterio) -> Option<Marca>`, `pendentes() -> usize`, `resultado() -> Option<&ResultadoDiscursivo>`.
   - Ações: `responder`, `escolher`, `limpar`, `entregar`, `ver_solucao`, `marcar`, `desmarcar`,
     `concluir() -> Result<ResultadoDiscursivo, ErroDiscursiva>` (regras em "Decisões de comportamento").
   - Testes unitários (com `simulado_de_teste`): `simulado_abre_com_o_formato_oficial` (OBMEP 2ª fase 6, OBM 5, OPM 7
     questões), `rejeita_objetiva_e_lista_comum` (`simulado_de_teste(ObmepF1)` → `NaoDiscursiva`; `banco_minima` →
     `Prova(NaoESimulado)`), `treino_rejeita_estilo_misturado_e_vazio`,
     `responder_le_o_numero_e_guarda_o_texto` (`" 12 "` guarda `Numero` 12 e o texto; `"abc"` →
     `Entrada(NaoENumero)` sem guardar; item `b` → `SemRespostaFinal`; item `z` → `ItemInexistente`; questão 6 →
     `Prova(ForaDaProva(6))`; `escolher` em item numérico → `TipoDeResposta`), `limpar_apaga`,
     `entregar_confere_as_respostas_finais` (`"12"` cumprido; `"36"` não cumprido com `e-x`; `"7"` não cumprido sem
     erro; em branco), `nada_muda_depois_de_entregar` (`responder` → `ForaDaEtapa { atual: Autoavaliacao }`),
     `marcar_exige_ver_a_solucao`, `criterio_de_resposta_nao_se_marca`, `marcar_trocar_e_desmarcar` (pendentes 12 → 11
     → 11 → 12 no simulado da OBMEP de teste: 6 questões × 2 critérios de justificativa), `concluir_so_uma_vez`.

6. **Resultado e textos** — arquivo: `src/discursiva/resultado.rs`.
   - `pub enum SituacaoCriterio { Cumprido, NaoCumprido, EmBranco, Pendente }` com `rotulo()` ("cumprido", "não
     cumprido", "em branco", "sem autoavaliação"); `ResultadoCriterio { id, tipo, valor, situacao, pontos, erro }`,
     `ResultadoItem { id, resposta: Option<RespostaDada>, criterios }`, `ResultadoQuestaoDiscursiva { id, topico, valor,
     pontos, itens }`, `ResultadoDiscursivo { modo, estilo, questoes, nota: Numero, nota_maxima: Numero, pendentes }`
     com `erros() -> Vec<ErroDaProva>` (`ErroDaProva { questao: String, erro: String }`).
   - Textos do domínio (regra 2): `pub const AVISO_AUTOAVALIACAO: &str = "Nota por autoavaliação: você marcou os
     critérios de justificativa depois de ler a solução comentada."` e `pub fn texto_dos_pendentes(n: usize) ->
     Option<String>` (`None` em 0; "1 critério ficou sem autoavaliação e valeu 0."; "3 critérios ficaram sem
     autoavaliação e valeram 0.").
   - Testes: `nota_por_criterios_com_numeros_fixos` — simulado da OBMEP de teste (questões de 20: `a-resposta` 1,
     `a-conta` 18, `b-prova` 1): q1 "12", tudo cumprido → 20; q2 "12", `a-conta` não, `b-prova` sim → 2; q3 "36",
     `a-conta` sim, `b-prova` pendente → 18; q4 "36", tudo não → 0; q5 em branco, nada marcado → 0; q6 "12/1", tudo
     cumprido → 20. **Nota 60 de 120**, `pendentes` 3, `erros()` = [(q2, e-x), (q3, e-x), (q4, e-x)] (na q4 o `e-x`
     vem da resposta e do `a-conta` e aparece **uma** vez; a q5, em branco e pendente, não gera erro).
     `opm_conta_as_cinco_maiores` — OPM de teste (valores 3, 3, 4, 4, 5, 5, 6), tudo certo → 24 de 24; com `a-conta`
     da de 6 pontos não cumprido → pontos 3, 3, 4, 4, 5, 5, 2 → **21**. `situacao_e_pontos_de_cada_criterio` (q2 do
     caso acima: `a-resposta` cumprido 1, `a-conta` não cumprido 0 com `e-x`, `b-prova` cumprido 1).
     `textos_do_resultado` (`texto_dos_pendentes` 0, 1, 3; `rotulo` de cada situação).

7. **Teste de integração** — arquivo: `tests/prova_discursiva.rs` (`mod comum;` como `tests/prova_objetiva.rs`).
   - `opm_soma_as_cinco_maiores`: 7 questões `fixtures::discursiva(.., "opm", "OPM", "Categoria do 6º ano", v)` com
     valores 2, 2, 3, 3, 4, 4, 6 (um critério de justificativa cada); tudo cumprido → `"20"` de `"20"`; a de 6 não
     cumprida → `"16"` e `erros()` = [(q7, e-x)].
   - `obm_cinco_problemas_de_50`: 5 × `fixtures::discursiva(.., "obm", "OBM", "Nível 1", 50)`, três cumpridos →
     `"150"` de `"250"`.
   - `obmep_f2_com_resposta_automatica`: 6 cópias da 2ª questão de `banco_minima_valor()` (ids trocados) como simulado
     `obmep-f2`; responde "12" em todas e cumpre tudo → `"120"`; responde "13" na 1ª → a 1ª perde os 4 do
     `a-resposta` → `"116"`.
   - `objetiva_nao_abre_como_discursiva`: simulado de 20 `fixtures::objetiva` → `NaoDiscursiva`.
   - `todo_simulado_discursivo_embutido_abre`: para cada lista de `catalogo::banco()` com `simulado` discursivo: abre,
     número de questões do formato, `entregar` em branco + `concluir` → nota `"0"`, nota máxima = `nota::maxima` do
     formato (`"120"` na OBMEP 2ª fase), `erros()` vazio. Sem mínimo de listas: antes do merge do lote o banco embutido não
     tem discursiva e o laço não roda (comentado no teste); depois do merge (o lote entra antes) ele exercita
     `obmep-f2-1` no `main`, como `todo_simulado_objetivo_embutido_abre` fez com o f1-1.

## Paralelismo
Roda em paralelo com `banco-obmep-f2-1` (onda 4), cada um no seu worktree. Arquivos disjuntos: esta feature só toca a
seção "Arquivos"; o lote toca `banco/obmep-f2-1.json`, `tests/banco_obmep_f2_1/`, `tests/comum/banco.rs` e
`tests/banco_obmep_f1_1/main.rs`. Esta feature **não** edita `tests/comum/` (só compila o que está lá). Nenhuma das duas
toca os arquivos da onda 3 (`src/prova/mod.rs` inclusive). Começa quando houver vaga de agente pesado (máximo 2).

## Ordem de merge
feat/banco-obmep-f2-1 → feat/prova-discursiva

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib discursiva::` → passa (≥ 15 testes dos passos 5 e 6).
- [ ] `cargo test -p olimpic-core --lib avaliacao:: prova:: banco::` → passa (os antigos sem mudança e os novos dos
      passos 1 a 3).
- [ ] `cargo test -p olimpic-core --test prova_discursiva` → 5 passed.
- [ ] `cargo test -p olimpic-core` → passa inteiro.
- [ ] `grep -rn "erros_previstos.iter().find" crates/olimpic-core/src` → só a linha de `erro_por_id`;
      `grep -rn "== Modo::Simulado" crates/olimpic-core/src` → só `leva_bonus` (e testes).
- [ ] `grep -rnE "egui|eframe|web_sys|wasm_bindgen|Instant::now|SystemTime|rand::" crates/olimpic-core/src/discursiva`
      → nada.
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `src/prova/mod.rs`, `src/sala.rs`,
      `crates/olimpic-app/`, `banco/`, `tests/comum/`.
- [ ] `bash scripts/check.sh --quick` passa (o completo, com clippy WASM e `trunk build`, roda na etapa 4).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Autoavaliação deixa o aluno "se dar" pontos | média | Só depois de ver a solução (`SolucaoNaoVista`); a resposta final é automática; o resultado traz `AVISO_AUTOAVALIACAO`; o responsável revisa no item 14 |
| Aluno foge do caderno deixando critérios pendentes | média | Pendente vale 0 e é contado (`texto_dos_pendentes`); a tela da onda 5 mostra o aviso antes de concluir |
| Módulo `discursiva` fora de `prova` parecer solto | baixa | Doc do módulo explica o motivo e a ligação com `prova::{nota, Modo, ErroProva}`; a onda 5 cita o módulo no doc de `prova` |
| Extração de `conferir` mudar o feedback das aulas | baixa | `avaliar` vira `conferir` + busca do erro; todos os testes de `avaliacao` e `motor` passam sem mudança |
| `simulado_de_teste` discursivo mudar e quebrar teste da onda 3 | baixa | A onda 3 só usa o caso objetivo; o caso `ObmepF2` continua só sendo recusado por `Prova::simulado` |
| A onda 3 criar a sua própria busca de erro previsto em `prova/visao.rs` | média | Depois do merge das duas, se houver o 3º `find` por id, o orquestrador registra ressalva (`engines`) para trocar por `Questao::erro_previsto` |
| Relógio ausente atrasar a onda 5 | baixa | Fora do escopo declarado; plano-mestre já passa a extração de `prova/tempo.rs` para a onda 5 |

## Ressalvas pendentes afetadas
Nenhuma. (Não toca `voz.rs`, `caderno.rs`, `curriculo/`, os testes das aulas nem `tests/comum/`.)
