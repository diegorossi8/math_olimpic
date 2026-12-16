# Plano: revisao-core

**Item do roadmap:** 13 — Trilha, domínio e revisão espaçada (feature B de `docs/planos/trilha-dominio-revisao.md`):
revisão do caderno de erros em +1 dia, +1 semana e +1 mês, no core.
**Tipo de entrega:** codigo   **Data:** 2026-12-08

**Onda 1**, em paralelo com `trilha-core` (arquivos disjuntos). Não mexe em `catalogo.rs`, `lib.rs`, `curriculo/` nem
`trilha/`; não usa `catalogo::aula` (que nasce em `trilha-core`): o gabarito de aula vem por uma função passada de fora.

## Objetivo
O core ganha a **sessão de revisão** do caderno (metodologia 6.2, "refazer sem olhar"): a fila das páginas vencidas em
`hoje`, cada uma refeita com **uma** tentativa conferida pelo core (pergunta de aula ou questão objetiva do banco) ou por
autoavaliação depois da solução (discursiva, ou aula que não existe mais), com o resultado aplicado à agenda pela regra
que já existe (`CadernoErros::registrar_revisao`), pela regência, que avisa que o caderno mudou.

## Fora do escopo
- Tela, abas e ligação no app: feature E.
- Revisar antes do vencimento; escolher a página; mudar a agenda (+1/+7/+30 e 3 acertos ficam como estão).
- Separar por aluno (regra 8 do plano-mestre: a fila tem as vencidas de todos).
- Guardar a sessão em andamento (cada resposta já grava a página; fechar a tela perde só a posição na fila).
- Nome do tópico nas páginas do banco (hoje mostram o id; não é deste item).

## Decisões de comportamento (fonte única: doc de `src/caderno/revisao.rs`)
- **Fila:** `SessaoDeRevisao::nova(caderno: &CadernoErros, hoje: Data, gabarito: impl Fn(&EntradaCaderno) ->
  Option<GabaritoDaRevisao>) -> SessaoDeRevisao` copia as páginas de `caderno.vencidas(hoje)` ordenadas por
  `proxima_revisao()` (a mais atrasada primeiro; empate: ordem de registro). A fila não muda enquanto a sessão existe.
- **Gabarito da página:** `pub struct GabaritoDaRevisao { pub resposta: Resposta, pub erros_previstos:
  Vec<ErroPrevisto> }` e `pub fn gabarito_da_pagina(e: &EntradaCaderno, aula: impl Fn(&str) ->
  Option<Arc<AulaValida>>, banco: &[ListaValida]) -> Option<GabaritoDaRevisao>`: página de aula → a pergunta
  `e.pergunta_id` da aula `e.aula_id` (resposta e `erros_previstos` da aula); página do banco (`ID_DO_BANCO`) → a
  questão de id `e.pergunta_id` em qualquer lista; objetiva vira `Resposta::MultiplaEscolha(mc.clone())` com os
  `erros_previstos` da questão; discursiva → `None`. Não achou → `None`.
- **Modos:** com gabarito, **automático**: alternativas ou campo numérico (as mesmas peças da aula), **uma** tentativa;
  entrada inválida (vazia, "abc", "1/0") não gasta a tentativa e mostra a mensagem de `ErroEntrada::mensagem`. Sem
  gabarito, **autoavaliação**: a instrução, o botão "Ver a solução"; depois de ver, "Acertei sem consultar" e "Errei".
- **Resultado:** `responder` (automático) e `marcar` (autoavaliação, só depois de `ver_solucao`) devolvem
  `Revisada { chave: ChaveCaderno, acertou: bool }`. Quem a aplica é `Regencia::revisar(&Revisada, hoje) ->
  Option<Revisao>` (delegando a `Atendimento::revisar`, que chama `CadernoErros::registrar_revisao` e liga
  `caderno_mudou`). Depois, `sessao.anotar(Option<Revisao>)` acrescenta ao retorno a linha de
  `caderno::linha_da_revisao(rev)`. A sessão nunca muda o caderno sozinha.
- **Retorno ao aluno (linhas, nesta ordem):** automático — `"Correto!"` ou `"Não foi desta vez."` (as constantes
  `TITULO_CORRETO`/`TITULO_ENCERRADA` do atendimento), `"Sua resposta: …"`, o diagnóstico (`texto_diagnostico_por` com
  `FonteDoErro` da origem da página; o erro vem do id que `avaliacao::conferir` aponta, buscado nos `erros_previstos`
  do gabarito), `"A resposta certa é …"` (só errada), `"Solução: {explicacao}"`, `"Ideia-chave: …"` (se há) e a linha da
  revisão. Autoavaliação — depois de "Ver a solução": `"Resposta certa: {resposta_certa}"`, `"Solução: …"`,
  `"Ideia-chave: …"`; depois de marcar, a linha da revisão.
- **Linha da revisão (extraída, uma fonte só):** `caderno::linha_da_revisao(r: Revisao) -> String` = `"Revisão do
  caderno de erros: {n} de 3 acertos seguidos."` ou `"Esta questão saiu do caderno de erros (3 acertos seguidos)."`
  (os textos de hoje em `atendimento.rs`, que passa a chamar esta função); errou na revisão (`n = 0`): `"Revisão do
  caderno de erros: a contagem voltou a 0; nova revisão em +1 dia."`.
- **Navegação:** `proxima()` só depois do resultado; depois da última, a sessão termina. Visão:
  `visao(&self) -> VisaoRevisao { titulo: TITULO_REVISAO, progresso: Option<String> ("Questão 2 de 5"), vazio:
  Option<String>, cabecalho: Option<String>, instrucao: Option<&'static str>, enunciado: Option<String>,
  alternativas: Vec<BotaoAlternativa>, numerica: Option<VisaoNumerica>, mensagem_entrada: Option<String>, linhas:
  Vec<String>, botoes: Vec<(AcaoDaRevisao, &'static str)> }` com `AcaoDaRevisao::{VerSolucao, Acertei, Errei,
  Proxima}`.
- **Textos:** `TITULO_REVISAO = "Revisão do caderno de erros"`; vazio `"Nenhuma questão do caderno para revisar
  hoje."` e, se há página ativa com revisão futura, `" Próxima revisão: {dd/mm/aaaa}."`; fim `"Revisão concluída: {c}
  de {n} certas."`; cabeçalho `"{aula_titulo} · revisão de {ROTULOS_REVISAO[acertos_seguidos]} · prevista para
  {dd/mm/aaaa}"`; instrução automática `"Responda sem consultar: vale a 1ª tentativa."`; instrução da autoavaliação
  `"Resolva no papel ou no rascunho, sem olhar a solução. Depois abra a solução e diga se acertou."`; botões
  `ROTULO_VER_SOLUCAO = "Ver a solução"`, `ROTULO_ACERTEI = "Acertei sem consultar"`, `ROTULO_ERREI = "Errei"`,
  `ROTULO_PROXIMA_QUESTAO = "Próxima questão"` (último item: `ROTULO_CONCLUIR_REVISAO = "Concluir a revisão"`).

## Peças reaproveitadas (e extraídas)
| O quê | Onde | Como será usado |
|---|---|---|
| `CadernoErros::{vencidas, registrar_revisao, buscar}`, `EntradaCaderno::proxima_revisao`, `ROTULOS_REVISAO`, `ACERTOS_PARA_SAIR`, `Revisao`, `ID_DO_BANCO`, `Origem::fonte` | `src/caderno/mod.rs`, `provas.rs` | Fila, agenda, rótulo "+1 semana", fonte do diagnóstico |
| `avaliacao::{conferir, texto_diagnostico_por, resposta_certa_de, RespostaDada}` | `src/avaliacao.rs` (só leitura) | Conferir a resposta e montar o retorno |
| Leitura da entrada do aluno (`match (&p.resposta, entrada)` + `ler_resposta_numerica`) | `src/motor/atendimento.rs` (`tentar`) | **Extraída** para `pub fn ler_entrada(r: &Resposta, entrada: EntradaAluno) -> Result<RespostaDada, ErroResposta>` no mesmo arquivo; `tentar` e a revisão a usam |
| Botões das alternativas e o campo numérico (`visao_pergunta`) | `src/motor/atendimento.rs` | **Extraídos** para `pub fn controles_da_resposta(r: &Resposta, tentadas: &[RespostaDada]) -> (Vec<BotaoAlternativa>, Option<VisaoNumerica>)`; `visao_pergunta` e a revisão a usam |
| Linhas de revisão do caderno (`format!` em `tentar`) | `src/motor/atendimento.rs` | **Extraídas** para `caderno::linha_da_revisao` |
| `TITULO_CORRETO`, `TITULO_ENCERRADA`, `EntradaAluno`, `ErroResposta`, `BotaoAlternativa`, `VisaoNumerica` | `src/motor/atendimento.rs` | Mesmos títulos, tipos e erros na revisão |
| `teste_aux::{minima, minima_aula, banco_minima}` | `src/teste_aux.rs` (só leitura) | Testes unitários (aula mínima: pergunta numérica e de múltipla escolha; banco mínimo: objetiva e discursiva) |
| `catalogo::{aula_em_uso, banco}` | `src/catalogo.rs` (só leitura) | Teste de integração com a piloto e o banco embutido |

## Arquivos (lista fechada)
- `crates/olimpic-core/src/caderno/revisao.rs` (novo)
- `crates/olimpic-core/src/caderno/mod.rs` (`mod revisao; pub use revisao::*;`, `linha_da_revisao`, teste dela)
- `crates/olimpic-core/src/motor/atendimento.rs` (`ler_entrada`, `controles_da_resposta`, uso de `linha_da_revisao`,
  `Atendimento::revisar`, testes)
- `crates/olimpic-core/src/motor/regencia.rs` (`Regencia::revisar`, teste)
- `crates/olimpic-core/tests/revisao_caderno.rs` (novo)

## Passos
1. **Extrações no atendimento** — arquivos: `src/motor/atendimento.rs`, `src/caderno/mod.rs` — testes: os testes
   existentes do atendimento (tentativas, entrada inválida, repetida, revisão de passagem com o texto exato "Revisão do
   caderno de erros: 1 de 3 acertos seguidos." e "Esta questão saiu do caderno de erros (3 acertos seguidos).")
   continuam passando sem mudar o esperado; novos: `ler_entrada_por_tipo` (letra em múltipla escolha, texto em
   numérica com unidade, `Incompativel` cruzado, `Entrada(Vazia)`), `controles_da_resposta_desabilita_as_tentadas` e
   `linha_da_revisao_tres_casos` (1 de 3; saiu; voltou a 0). Sem a extração, a revisão do passo 3 duplicaria ~30
   linhas (o crítico cobra `engines`).
2. **Revisar pela regência** — arquivos: `src/motor/atendimento.rs`, `src/motor/regencia.rs` — testes:
   `revisar_aplica_e_avisa_que_mudou` (página vencida: `revisar(acertou=true)` devolve `Revisao{1,false}` e
   `tomar_caderno_mudou()` passa a `true` uma vez), `revisar_pagina_inexistente_e_none_sem_mudar` e, na regência,
   `regencia_revisar_delega` (com ou sem aula em andamento).
3. **Gabarito e sessão** — arquivo: `src/caderno/revisao.rs` — testes unitários:
   `gabarito_de_pagina_de_aula` (pergunta da `minima_aula`: resposta e erros da aula), `gabarito_do_banco_objetiva`
   (`banco_minima`, a 1ª questão: `Resposta::MultiplaEscolha` igual ao gabarito), `discursiva_e_aula_sumida_sem_gabarito`,
   `fila_so_vencidas_da_mais_atrasada` (3 páginas: registradas em 01/12, 03/12 e 05/12, hoje 05/12 → 2 na fila, a de
   01/12 primeiro), `automatica_uma_tentativa` (errada → `Revisada{acertou:false}`; responder de novo é
   `Err(Encerrada)`), `entrada_invalida_nao_gasta` (`"abc"` → `Err(Entrada(NaoENumero))`, mensagem na visão, depois
   `"12"` conta), `autoavaliacao_so_depois_da_solucao` (`marcar` antes de `ver_solucao` é `None`; depois dá `Revisada`),
   `retorno_textos_exatos_automatico` e `retorno_textos_exatos_autoavaliacao` (linhas exatas, na ordem das decisões),
   `anotar_poe_a_linha_da_revisao`, `navegacao_e_fim` ("Questão 1 de 2" → "Questão 2 de 2" → `"Revisão concluída: 1 de
   2 certas."`), `vazia_com_proxima_data` (`"Nenhuma questão do caderno para revisar hoje. Próxima revisão:
   06/12/2026."`).
4. **Integração com conteúdo real** — arquivo: `tests/revisao_caderno.rs` — testes: `revisa_pergunta_da_piloto` (uma
   página de `galinhas-e-coelhos` registrada em 05/12 pela regência; `SessaoDeRevisao::nova` em 06/12 com
   `gabarito_da_pagina(e, |id| (id == piloto.id).then(catalogo::aula_em_uso), &catalogo::banco())`; responder certo →
   `Regencia::revisar` → a página fica com 1 acerto e próxima revisão em 12/12/2026), `revisa_questao_objetiva_do_banco`
   (página do banco de uma questão objetiva real de `obmep-f1-1`; letra errada → acertos voltam a 0 e a revisão vai a
   07/12/2026 se hoje é 06/12) e `discursiva_do_banco_e_autoavaliacao` (página de `obmep-f2-1` → instrução de
   autoavaliação, botão "Ver a solução").
5. **Doc** — arquivo: `src/caderno/revisao.rs` — `//!` com as decisões acima numeradas; o `//!` de `caderno/mod.rs`
   ganha uma linha apontando para `revisao`; a regra 7 do `//!` de `atendimento.rs` troca "A tela de revisão é do item
   13" por "A tela de revisão usa `caderno::revisao` e `Regencia::revisar`".

## Paralelismo
Sequencial dentro da feature. Roda em paralelo com `trilha-core` (onda 1), com arquivos disjuntos (ver o
plano-mestre). Cuidado: `src/caderno/mod.rs` e `src/motor/*` são **desta** feature na onda 1; `trilha-core` não os toca.

## Ordem de merge
feat/trilha-core → feat/revisao-core

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --lib caderno::revisao` → ao menos 12 testes, todos
      passando.
- [ ] `cargo test -p olimpic-core --lib motor::` → passa, incluindo `ler_entrada_por_tipo`,
      `controles_da_resposta_desabilita_as_tentadas` e os 3 do passo 2, e os textos antigos da revisão de passagem sem
      mudança.
- [ ] `cargo test -p olimpic-core --lib caderno::tests::linha_da_revisao_tres_casos` → passa.
- [ ] `cargo test -p olimpic-core --test revisao_caderno` → 3 testes passando.
- [ ] `grep -n 'acertos seguidos' crates/olimpic-core/src/motor/atendimento.rs` → só comentários/doc (o texto mora em
      `caderno/mod.rs`).
- [ ] `bash scripts/check.sh --quick` passa no worktree.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Extração em `atendimento.rs` mudar o comportamento da aula | média | Os testes de `motor::` e do app (`interacao_aluno`, `aula_piloto`) ficam com o mesmo esperado; rodar `cargo test -p olimpic-app` no portão rápido |
| Página de aula cujo id de pergunta mudou depois do erro | baixa | `gabarito_da_pagina` devolve `None` → autoavaliação com o texto guardado na página (a cópia do caderno existe para isso) |
| Questão de id repetido entre listas | baixa | O banco já garante id único (`conferir_banco`); a busca pega a 1ª |
| Dependência circular `caderno` ↔ `motor` | baixa | É entre módulos do mesmo crate (Rust aceita); os tipos usados são só `pub` |

## Ressalvas pendentes afetadas
Nenhuma.
