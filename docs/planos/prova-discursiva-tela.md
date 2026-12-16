# Plano: prova-discursiva-tela

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 5 de `docs/planos/banco-e-simulados.md`): tela da prova
discursiva (OBMEP 2ª fase, OBM, OPM) na sala de prova — capa, folha com relógio, pausa e tempo esgotado, resposta final
de cada item, correção por etapas (solução comentada e autoavaliação critério a critério, decisão 1 do plano-mestre) e
resultado com a nota oficial; no core, a extração do relógio de `Prova` para `src/prova/tempo.rs` e o 2º uso dele na
folha discursiva.
**Tipo de entrega:** ui (com parte `codigo` no core: `prova/tempo.rs`, a folha discursiva com relógio, as visões e a
máquina da sala)   **Data:** 2026-12-08

**Depende da onda 4 no `main`** (`banco-obmep-f2-1` e `prova-discursiva`): o worktree desta feature **só é criado
depois do merge da onda 4**. O plano é escrito contra a API de `docs/planos/prova-discursiva.md`
(`olimpic_core::discursiva::{ProvaDiscursiva, EtapaDiscursiva, Marca, ErroDiscursiva, RespostaConferida}`,
`discursiva::resultado::{ResultadoDiscursivo, ResultadoQuestaoDiscursiva, ResultadoItem, ResultadoCriterio,
SituacaoCriterio, ErroDaProva, AVISO_AUTOAVALIACAO, texto_dos_pendentes}`, `avaliacao::{conferir, resposta_certa_de,
RespostaDada::texto_de, dica_entrada}`, `Questao::{erro_previsto, discursiva}`, `Item::criterio`, `nota::leva_bonus`).
Antes de começar, o executor lê a API mergeada; se um nome ou assinatura diferir deste plano, usa o real e registra no
commit (antigo, real, onde).

## Objetivo
Na sala de prova, o aluno escolhe também os simulados discursivos (OBMEP 2ª fase e, depois do merge de `banco-obm-1`,
OBM), lê a capa (questões, 3h ou 4h30, valores, regra da nota e como a correção funciona), resolve no papel com o relógio
correndo (pausa registrada; tempo esgotado entrega sozinho), digita a resposta final de cada item, entrega com
confirmação, corrige questão a questão — vê a conferência automática de cada resposta final, abre a solução comentada e
marca cada critério de justificativa como "cumpri" ou "não cumpri" — conclui (com aviso dos critérios pendentes) e vê o
resultado: nota pela regra oficial, pontos por tópico e, por questão, cada critério com a situação e os pontos, o
diagnóstico dos erros e a solução.

## Fora do escopo
- Gravar os erros no caderno (`caderno-provas`, onda 6): o resultado **mostra** os diagnósticos; nada é gravado.
- Treino discursivo sorteado, histórico e tela de escolha completa (`simulados-e-historico`, onda 7).
- Item de discursiva com resposta de **múltipla escolha**: nenhum lote usa (o procedimento dos lotes discursivos manda
  resposta numérica ou nenhuma). A folha não o desenha; o teste-guarda `nenhum_item_discursivo_do_banco_e_de_alternativas`
  (passo 5) falha se um lote o trouxer, e aí vira feature própria.
- Rascunho na sala de prova, persistência da prova em andamento (DECISÃO 3: recarregar perde; a capa avisa), correção
  por LLM.
- Arquivos de `crates/olimpic-core/tests/` (inclusive `tests/comum/` e `tests/prova_discursiva.rs`) e de `banco/`: são do
  lote paralelo ou ficam como estão. Os testes de integração do core da onda 4 continuam passando sem mudança.

## Decisões de tela (fixadas aqui; fonte única: doc de `src/prova/sala.rs` e de `src/discursiva/folha.rs`)
- **Uma sala de prova só.** `SalaDeProva::nova` passa a listar **todos** os simulados do banco (objetivos e
  discursivos), na ordem do banco; a lista mínima continua fora. A prova aberta é `enum ProvaAberta { Objetiva(Prova),
  Discursiva(FolhaDiscursiva) }`, escolhida pelo `formato().tipo` do simulado em `comecar`.
- **Etapas:** `Escolha` → `Capa(i)` → `Folha` → (discursiva) `Correcao` → `Resultado`. A objetiva continua
  `Folha` → `Resultado`. `Etapa::Correcao` e `Confirmacao::Concluir` são novos.
- **Folha discursiva:** cabeçalho igual ao da objetiva (título, relógio, Pausar/Continuar, Entregar, Voltar à sala),
  grade de questões, título "Questão 2 · 50 pontos", enunciado, figura, e cada item: "a) · 10 pontos", o enunciado do
  item e, se o item tem `resposta`, o rótulo "Resposta final", o campo e a unidade; sem `resposta`, a linha
  `SO_NO_PAPEL`. **Cada mudança no campo vai ao core** (`digitar`): texto vazio limpa; número válido guarda; texto
  inválido guarda o texto, **apaga a resposta anterior** (vale o que está escrito) e deixa a mensagem
  `ErroEntrada::mensagem`, que a tela mostra quando o campo não tem o foco. Pausada, a folha some (`PROVA_PAUSADA`) e
  `digitar` é recusado.
- **Grade da folha discursiva:** reusa `CelulaGrade` e o desenho da grade da objetiva. Estado em texto, nunca só cor:
  rótulo acessível "Questão 2: respostas finais 1 de 3" (ou "Questão 4: sem resposta final, só justificativa") e texto
  visível "2" / "2 1/3"; `situacao` = `EmBranco` sem nenhuma resposta, `Respondida` com ao menos uma. A atual tem o
  contorno de `tema::aspecto_da_celula` (já corrigido para não apagar hover e foco).
- **Entregar:** sempre com confirmação: "Entregar a prova? 9 de 17 respostas finais em branco · 1 com texto que não é
  número (vale como em branco). Depois de entregue, você corrige a sua solução com a solução comentada." Tempo esgotado:
  entrega sozinho e vai à correção, descartando a confirmação aberta.
- **Correção:** sem relógio. Grade (rótulo "Questão 2: 3 critérios sem autoavaliação" / "Questão 2: corrigida"; texto
  "2 (3)" / "2 ok"), a questão atual com o enunciado e, por item, a linha da conferência automática ("a) Sua resposta:
  12 · Resposta certa: 12 · cumprido: +4", "em branco: 0" ou "não cumprido: 0"). Os critérios de justificativa e a
  solução só aparecem depois de "Ver a solução comentada" (`ver_solucao`). Cada critério: uma linha com o item, a
  descrição, os pontos e a situação **em texto** ("sem autoavaliação", "cumprido", "não cumprido") e dois botões,
  "Cumpri" e "Não cumpri", com `selected` na marca atual; clicar na marca que já está escolhida a desfaz (volta a
  pendente). Os botões têm rótulo acessível próprio ("Cumpri o critério 2 do item a"). **Nenhum `.fill()`, `.stroke()`
  ou `RichText::color()` nesses botões** (D1 e D6 de `prova-objetiva-tela`: sobrescrevem `selected`, hover e foco).
- **Concluir:** "Concluir a correção" sempre pede confirmação com `texto_dos_pendentes` (ou "Todos os critérios foram
  marcados."); confirmar leva ao resultado. "Voltar à sala" na correção pede confirmação ("Sair sem concluir? A correção
  em andamento será perdida.", botão "Sair sem concluir"). Cancelar das confirmações da correção: "Voltar à correção".
- **Resultado discursivo:** reusa `VisaoResultado` e o desenho do resultado da objetiva (saídas fixas no alto). Linhas:
  as do tempo (`linhas_do_tempo`), `AVISO_AUTOAVALIACAO` e `texto_dos_pendentes`; "Pontos por tópico" (soma dos pontos
  e do valor por tópico, na ordem da prova); cada questão: cabeçalho "Questão 2 · 32 de 50 pontos" e, aberta, a linha da
  conferência de cada item, cada critério ("a) <descrição>: cumprido, +6"), o diagnóstico de cada erro da questão
  (`texto_diagnostico`) e a solução com a ideia (`linhas_da_solucao`).
- **Teclado:** ←/→ (`TECLAS_NAVEGACAO_PROVA`) navegam na folha e na correção; com um campo de texto com foco nada
  dispara (guarda de `teclas_apertadas`); Esc no campo solta o foco; Esc com confirmação aberta a fecha. As teclas 1–5
  não fazem nada na discursiva (não há alternativa).
- **Relógio:** `request_repaint_after(1 s)` com a folha (objetiva ou discursiva) aberta e não pausada.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `ProvaDiscursiva` e o resultado discursivo (onda 4) | `crates/olimpic-core/src/discursiva/` | A folha discursiva embrulha a prova; correção e nota são dela, sem conta nova |
| Relógio de `Prova` (`relogio`, `inicio`, `duracao`, `pausada_desde`, `pausado`, `pausas`, `usado`, `relogio_vivo`) | `src/prova/mod.rs` | **Extraído** para `prova::tempo::TempoDeProva` (2º uso: `FolhaDiscursiva`) |
| `MotivoEntrega`, `texto_do_tempo`, `AVISO_TEMPO_ESGOTADO`, as linhas "Tempo usado"/"Feito com pausa" de `visao_resultado` | `src/prova/{mod.rs,visao.rs}` | Movidos para `prova/tempo.rs` (reexportados nos caminhos antigos); as linhas viram `linhas_do_tempo(&Encerramento)`, usada pelos dois resultados |
| "Solução:" + passos numerados + "Ideia:" e "Sua resposta: … · Resposta certa: …" de `item_do_resultado` | `src/prova/visao.rs` | **Extraídos** para `linhas_da_solucao(&Questao)` e `sua_resposta(dada, certa)` (usados pela objetiva, pela correção e pelo resultado discursivo) |
| Agrupar por tópico na ordem da 1ª aparição (`Resultado::de`) | `src/prova/resultado.rs` | **Extraído** para `por_topico_em_ordem` (acertos na objetiva, pontos na discursiva) |
| `pontos`, `quantas`, `texto_dos_pontos`, `linhas_da_capa`, `VisaoResultado`, `ItemResultado`, `CelulaGrade`, `VisaoConfirmacao`, rótulos `ROTULO_*` | `src/prova/visao.rs` | Folha, correção e resultado discursivos (passam a `pub(crate)` os que eram privados) |
| `avaliacao::{dica_entrada, texto_diagnostico, resposta_certa_de, RespostaDada::texto_de, ErroEntrada::mensagem}` | `src/avaliacao.rs` | Dica e mensagem do campo; linhas da conferência e do diagnóstico |
| `nota::texto_da_nota` | `src/prova/nota.rs` | Nota e pontos no texto do aluno |
| `catalogo::{banco, mapa_curricular}` | `src/catalogo.rs` | Lista de simulados; nome dos tópicos |
| `teste_aux::{simulado_de_teste, banco_minima}` (discursivos de teste de todo estilo, onda 4) | `src/teste_aux.rs` (só leitura) | Testes unitários da folha, das visões e da sala |
| `grade`, `rolavel`, `botao`, `botao_se`, `figura_monoespacada`, `resultado`, `confirmacao`, `Tamanhos` | `crates/olimpic-app/src/prova.rs` | Desenho da folha e da correção discursivas (passam a `pub(crate)`); o cabeçalho da folha é **extraído** para `cabecalho_da_folha` (2º uso) |
| Campo numérico da aula (`TextEdit` com dica, fonte, largura, unidade e Esc que solta o foco) | `crates/olimpic-app/src/painel.rs:207-225` | **Extraído** para `painel::campo_numerico` (2º uso: cada item da folha) |
| `painel::texto`, `tema::{PAINEL_*, ERRADA, aspecto_da_celula, tamanho_painel, tamanho_titulo_painel}` | `crates/olimpic-app/src/{painel.rs,tema.rs}` | Mesmo papel, cores e fontes; nenhuma cor nova |
| `teclas_apertadas`, `TECLAS_NAVEGACAO_PROVA` | `crates/olimpic-app/src/interacao.rs` | Setas na folha e na correção, com a mesma guarda |
| `lista`, `item_da_lista`, `na_folha`, `existe_com` | hoje locais em `crates/olimpic-app/tests/prova_objetiva.rs` | **Extraídos** (2º uso) para `crates/olimpic-app/tests/comum/mod.rs`; `prova_objetiva.rs` passa a importá-los |
| `na_sala_de_prova`, `abrir_simulado`, `no_instante`, `clicar`, `foco`, `retangulo`, `sem_no`, `campo`, `glifos_ausentes` | `crates/olimpic-app/tests/comum/mod.rs` | Todos os testes de tela |

## Arquivos (lista fechada)
Core:
- `crates/olimpic-core/src/prova/tempo.rs` (novo): `TempoDeProva`, `Encerramento`, `MotivoEntrega` (movido),
  `texto_do_tempo` (movido), `AVISO_TEMPO_ESGOTADO` (movido), `linhas_do_tempo`, testes.
- `crates/olimpic-core/src/prova/mod.rs` (`Prova` usa `TempoDeProva`; `pub mod tempo;` e reexports; doc cita
  `discursiva`). **O módulo `tests` dele não muda.**
- `crates/olimpic-core/src/prova/resultado.rs` (`Resultado::de` recebe `Encerramento`; `Resultado::encerramento()`;
  `por_topico_em_ordem`).
- `crates/olimpic-core/src/prova/visao.rs` (capa e escolha discursivas, extrações, `VisaoEtapa` novos, campo
  `titulo_por_topico` em `VisaoResultado`).
- `crates/olimpic-core/src/prova/sala.rs` (`ProvaAberta`, `Etapa::Correcao`, `Confirmacao::Concluir`, ações novas).
- `crates/olimpic-core/src/discursiva/folha.rs` (novo): `FolhaDiscursiva`.
- `crates/olimpic-core/src/discursiva/visao.rs` (novo): visões e textos discursivos.
- `crates/olimpic-core/src/discursiva/mod.rs` (só `pub mod folha; pub mod visao;`, reexports e uma linha no doc).

App:
- `crates/olimpic-app/src/prova_discursiva.rs` (novo): folha e correção discursivas.
- `crates/olimpic-app/src/prova.rs` (desvio para as etapas novas, `cabecalho_da_folha`, auxiliares `pub(crate)`,
  repaint).
- `crates/olimpic-app/src/interacao.rs` (variantes novas de `AcaoProva`).
- `crates/olimpic-app/src/painel.rs` (`campo_numerico` extraído).
- `crates/olimpic-app/src/lib.rs` (`mod prova_discursiva;`).
- `crates/olimpic-app/tests/prova_discursiva.rs` (novo).
- `crates/olimpic-app/tests/comum/mod.rs` (auxiliares extraídos de `prova_objetiva.rs`; `campos(h)`).
- `crates/olimpic-app/tests/prova_objetiva.rs` (só passa a importar os auxiliares de `comum`).

Nada em `crates/olimpic-core/tests/`, `banco/`, `src/discursiva/{mod.rs (além do citado),resultado.rs}`,
`src/avaliacao.rs`, `src/banco/`, `tema.rs`, `cena.rs`.

## Passos

1. **Relógio da prova num lugar só** — arquivos: `src/prova/tempo.rs`, `src/prova/mod.rs`, `src/prova/resultado.rs`.
   - `pub struct Encerramento { pub segundos_usados: f64, pub motivo: MotivoEntrega, pub pausas: u32 }` com
     `com_pausa()`; `MotivoEntrega` e `texto_do_tempo` movidos para cá (reexportados por `prova`).
   - `pub struct TempoDeProva` com `novo(duracao, inicio)`, `duracao()`, `pausada()`, `pausas()`, `restante(agora)`,
     `avancar(agora) -> Result<f64, Encerramento>` (marca o relógio; `Err` com `TempoEsgotado` e usado = duração quando
     o tempo acabou), `pausar(t)` (pausar pausada não conta outra pausa), `retomar(t)`, `entrega(t) -> Encerramento`
     (`Entregue`, tempo usado sem as pausas). Doc: as regras de tempo que hoje estão no doc de `prova/mod.rs`.
   - `Prova` troca os seis campos de tempo por `tempo: TempoDeProva`; `relogio_vivo` e `agir` usam `avancar`;
     `Resultado::de(prova, Encerramento)` (as pausas vêm do encerramento); `Resultado::encerramento()` devolve os três
     campos (que continuam no `Resultado`, para não mexer em quem os lê).
   - Testes novos em `tempo.rs`: `pausa_congela_e_conta_uma_vez`, `esgota_sem_contar_as_pausas`,
     `relogio_que_recua_ou_nan_nao_estraga`, `entrega_mede_o_tempo_usado`. Os testes de `prova::tests` (em
     `mod.rs`) e os de `tests/prova_objetiva.rs` passam **sem mudança** (prova de que a extração não muda a regra).
   - `grep -rn "pausada_desde\|fn usado" crates/olimpic-core/src` → só `prova/tempo.rs`.

2. **Peças do resultado num lugar só** — arquivos: `src/prova/tempo.rs`, `src/prova/visao.rs`,
   `src/prova/resultado.rs`.
   - `pub fn linhas_do_tempo(e: &Encerramento) -> Vec<String>` ("Tempo usado: 1:13:20", `AVISO_TEMPO_ESGOTADO` se for o
     caso, "Feito com pausa (n)" se houve), com `AVISO_TEMPO_ESGOTADO` movido para `tempo.rs` e reexportado por
     `prova::visao` (os testes do app o importam de lá).
   - Em `visao.rs`: `pub(crate) fn linhas_da_solucao(q: &Questao) -> Vec<String>` ("Solução:", passos numerados,
     "Ideia: …") e `pub(crate) fn sua_resposta(dada: &str, certa: &str) -> String`; `item_do_resultado` e
     `visao_resultado` passam a usá-las e `linhas_do_tempo`. `pontos`, `quantas`, `texto_dos_pontos` → `pub(crate)`.
     `VisaoResultado` ganha `titulo_por_topico: &'static str` (`TITULO_POR_TOPICO` na objetiva).
   - Em `resultado.rs`: `pub(crate) fn por_topico_em_ordem<'a>(itens: impl IntoIterator<Item = (&'a str, u32, u32)>)
     -> Vec<(String, u32, u32)>` (soma obtido e total por tópico, na ordem da 1ª aparição); `Resultado::de` usa.
   - Teste: os testes de `prova::visao::tests` passam sem mudança (`nota_e_tempo_do_resultado`,
     `tempo_esgotado_tem_a_linha_propria_e_sem_pausa_nao_diz_pausa`, `resultado_tem_solucao_ideia_e_diagnostico`);
     novos `linhas_do_tempo_dos_tres_casos` e `por_topico_em_ordem_soma_e_mantem_a_ordem`.
     `grep -rn '"Solução:"\|"Tempo usado' crates/olimpic-core/src --include=*.rs | grep -v assert` → uma linha de cada.

3. **Capa e escolha com as discursivas** — arquivo: `src/prova/visao.rs`.
   - `linha_da_regra` olha o tipo: discursiva com `Soma` → "A nota é a soma dos pontos dos critérios cumpridos em todas
     as questões"; `MelhoresN` continua "Valem só as 5 maiores notas". `linhas_da_capa` acrescenta, só na discursiva,
     `AVISO_DISCURSIVA` = "Resolva no papel e digite só a resposta final de cada item; depois de entregar, você corrige
     a sua solução, critério a critério, com a solução comentada." (antes de `AVISO_RECARREGAR`).
     `SEM_SIMULADOS` = "Ainda não há simulado no banco.".
   - Testes: `capa_das_discursivas` (linhas exatas de `ObmepF2`, `Obm` e `Opm`, saídas da tabela: "6 questões
     discursivas", "Duração: 3h", "Cada questão vale 20 pontos" …; OPM com "As questões valem de 2 a 6 pontos", "Valem só
     as 5 maiores notas", "Calculadora: permitida"); `capa_do_canguru_e_da_obmep` passa sem mudança.

4. **Folha discursiva com relógio** — arquivos: `src/discursiva/folha.rs`, `src/discursiva/mod.rs`.
   - `pub struct FolhaDiscursiva { prova: ProvaDiscursiva, tempo: TempoDeProva, textos: Vec<Vec<String>>, mensagens:
     Vec<Vec<Option<String>>>, encerramento: Option<Encerramento> }` com `simulado(&ListaValida, inicio)` (duração =
     `formato().minutos × 60`), consultas `prova()`, `restante(agora)`, `pausada()`, `encerramento()`, `texto(q, item)`,
     `mensagem(q, item)`, `invalidos() -> usize` (itens com texto que não é número), e ações `digitar(q, item, texto,
     agora)`, `pausar(agora)`, `retomar(agora)`, `entregar(agora)`, `atualizar(agora) -> bool` (true na vez em que o tempo
     acaba e a prova se entrega), e, depois de entregue, `ver_solucao`, `marcar`, `desmarcar`, `concluir` (delegam à
     `ProvaDiscursiva`). Erros: os da `ProvaDiscursiva`; pausada → `ErroDiscursiva::Prova(ErroProva::Pausada)`; depois
     do prazo → a folha se entrega e devolve `ErroDiscursiva::Prova(ErroProva::Encerrada)` (como a `Prova`).
   - Doc do módulo: as regras de "Decisões de tela" sobre o campo (vazio limpa; válido guarda; inválido guarda o texto,
     apaga a resposta e deixa a mensagem).
   - Testes unitários (com `simulado_de_teste`): `simulado_dura_o_tempo_oficial` (ObmepF2 10800 s, Obm e Opm 16200 s),
     `digitar_le_guarda_e_limpa` (`" 12 "` → resposta 12; `"abc"` → mensagem `ErroEntrada::NaoENumero.mensagem("abc")`
     e resposta apagada; `""` → sem resposta e sem mensagem; item sem `resposta` → `SemRespostaFinal`),
     `pausada_recusa_digitar`, `tempo_esgotado_entrega_e_abre_a_autoavaliacao` (`atualizar(T0 + 10800)` → true uma vez;
     etapa `Autoavaliacao`; encerramento `TempoEsgotado` com 10800 s usados), `entregar_registra_tempo_e_pausas`,
     `depois_de_entregar_nao_digita`. Sem o passo, nada disso compila.

5. **Visões e textos discursivos** — arquivo: `src/discursiva/visao.rs`.
   - Constantes (fonte única; os testes da tela as importam): `ROTULO_RESPOSTA_FINAL` ("Resposta final"),
     `SO_NO_PAPEL` ("Sem resposta final: a justificativa vai no papel."), `ROTULO_VER_SOLUCAO` ("Ver a solução
     comentada"), `ROTULO_CUMPRI` ("Cumpri"), `ROTULO_NAO_CUMPRI` ("Não cumpri"), `ROTULO_CONCLUIR` ("Concluir a
     correção"), `ROTULO_CONFIRMAR_CONCLUSAO` ("Concluir"), `ROTULO_VOLTAR_A_CORRECAO` ("Voltar à correção"),
     `AVISO_CORRECAO` ("Confira a sua solução com a solução comentada e marque, critério a critério, o que ela tem."),
     `TEXTO_CONFIRMAR_SAIDA_CORRECAO`, `ROTULO_CONFIRMAR_SAIDA_CORRECAO` ("Sair sem concluir"), `TITULO_PONTOS_POR_TOPICO` ("Pontos por tópico"), `TODOS_MARCADOS`.
   - Visões: `VisaoFolhaDiscursiva { cabecalho, relogio, contagem ("Respostas finais: 8 de 17"), grade: Vec<CelulaGrade>,
     titulo_questao, enunciado, figura, itens: Vec<VisaoItemFolha { titulo ("a) · 10 pontos"), enunciado, campo:
     Option<VisaoCampo { texto, dica, unidade, mensagem, rotulo_acessivel ("Resposta final do item a") }> }>,
     rotulo_pausa, pausada, tem_anterior, tem_proxima }`; `VisaoCorrecao { titulo ("Correção — OBM — Nível 1"), aviso,
     contagem (`texto_dos_pendentes` ou `TODOS_MARCADOS`), grade, titulo_questao, enunciado, figura, conferencias:
     Vec<String>, solucao_vista, solucao: Vec<String> (vazia até ver; `linhas_da_solucao`), criterios:
     Vec<VisaoCriterio { texto ("a) Mostra que … · 6 pontos: sem autoavaliação"), marca: Option<Marca>, rotulo_cumpri,
     rotulo_nao_cumpri }>, tem_anterior, tem_proxima }`; `pub(crate) fn visao_resultado_discursivo(folha, resultado,
     aberto, mapa) -> VisaoResultado` (com `TITULO_PONTOS_POR_TOPICO` e `por_topico_em_ordem` sobre pontos e valor);
     `confirmacao_de_entrega_discursiva(folha)`, `confirmacao_de_conclusao(folha)`, `confirmacao_de_saida_da_correcao()`.
   - Testes: `folha_mostra_itens_campos_e_grade` (`simulado_de_teste(ObmepF2)`: item `a` com campo, `b` sem; rótulos da
     grade "Questão 1: respostas finais 1 de 1" e "Questão 2: respostas finais 0 de 1"; texto visível "1 1/1" e "2"),
     `correcao_esconde_criterios_ate_ver_a_solucao`, `criterio_diz_a_situacao_em_texto` (as três situações),
     `resultado_discursivo_com_numeros_fixos` (o caso de `docs/planos/prova-discursiva.md`, passo 6: "Nota: 60 de 120",
     linhas com `AVISO_AUTOAVALIACAO` e "3 critérios ficaram sem autoavaliação e valeram 0.", cabeçalho "Questão 2 · 2
     de 20 pontos", a linha do critério `a-conta` "não cumprido" e o diagnóstico de `e-x`), `confirmacoes_discursivas`,
     e o guarda `nenhum_item_discursivo_do_banco_e_de_alternativas` (todo item de `catalogo::banco()` tem resposta
     numérica ou nenhuma).

6. **Sala de prova com as duas provas** — arquivo: `src/prova/sala.rs`.
   - `ProvaAberta`, `Etapa::Correcao`, `Confirmacao::Concluir`; `nova` guarda todo simulado; `prova()` continua
     `Option<&Prova>` (objetiva) e `folha_discursiva() -> Option<&FolhaDiscursiva>` é novo; `comecar` escolhe pelo tipo.
   - Ações novas (índices da questão atual): `digitar(item: usize, texto: &str, agora)`, `ver_solucao()`,
     `marcar_criterio(criterio: usize, marca: Marca)` (mesma marca de novo → desmarca), `pedir_conclusao()`. As
     existentes passam a valer na discursiva: `ir_para`/`anterior`/`proxima` (folha não pausada e correção), `pausar`,
     `retomar`, `pedir_entrega`, `pedir_saida` (folha e correção pedem confirmação), `confirmar` (entrega → correção;
     conclusão → resultado), `atualizar` (tempo esgotado → correção), `abrir_item`. `responder`/`limpar`/`marcar` só
     agem na objetiva. `conferir_fim` cobre folha discursiva entregue → `Correcao` e concluída → `Resultado`.
   - `visao`: `VisaoEtapa::FolhaDiscursiva`, `VisaoEtapa::Correcao` e `Resultado` (com `visao_resultado_discursivo`).
   - Testes: `escolha_lista_todos_os_simulados` (substitui `escolha_lista_so_simulados_objetivos`: a mínima fica fora,
     o discursivo entra), `discursiva_da_folha_ao_resultado`, `entregar_discursiva_pede_confirmacao`,
     `tempo_esgotado_discursivo_vai_a_correcao_e_fecha_a_confirmacao`, `sair_da_correcao_pede_confirmacao`,
     `marcar_de_novo_desfaz`, `teclas_de_letra_nao_agem_na_discursiva`. Os outros testes de `prova::sala::tests` passam
     sem mudança.

7. **App: peças comuns e ações** — arquivos: `crates/olimpic-app/src/painel.rs`, `src/prova.rs`, `src/interacao.rs`,
   `src/lib.rs`.
   - `painel::campo_numerico(ui, texto: &mut String, id: impl Hash, dica: &str, unidade: Option<&str>, tamanho, largura)
     -> egui::Response`: o `TextEdit` da aula (fonte, largura `(0.5 × largura).clamp(120, 320)`), a unidade e o Esc que
     solta o foco; `pergunta` da aula passa a usá-lo (comportamento igual).
   - `prova.rs`: `cabecalho_da_folha(ui, cabecalho, relogio, rotulo_pausa, pausada, t, acao)` extraído de
     `folha_aberta`; `Tamanhos`, `Acao`, `rolavel`, `botao`, `botao_se`, `figura_monoespacada`, `grade`, `resultado`
     passam a `pub(crate)`; `desenhar` desvia `FolhaDiscursiva` e `Correcao` para `prova_discursiva`; o resultado usa
     `v.titulo_por_topico`; repaint de 1 s também na folha discursiva não pausada.
   - `AcaoProva` deixa de ser `Copy` (fica `Clone`) e ganha `Digitar { item: usize, texto: String }`, `VerSolucao`,
     `MarcarCriterio { criterio: usize, marca: Marca }`, `PedirConclusao`; `acao_de_prova` as repassa.
   - Teste: `cargo test -p olimpic-app --test interacao_aluno --test aula_piloto --test quadro_rascunho --test
     prova_objetiva` passa sem mudança de asserção (campo da aula e prova objetiva iguais).
     `grep -rn "TextEdit::singleline" crates/olimpic-app/src` → 1 (em `campo_numerico`).

8. **Desenho da folha e da correção** — arquivo: `crates/olimpic-app/src/prova_discursiva.rs`.
   - `pub(crate) fn folha(ui, v: &VisaoFolhaDiscursiva, t, acao)`: `cabecalho_da_folha`, contagem, separador; pausada →
     `PROVA_PAUSADA` e mais nada; senão, em `rolavel`: `grade`, título, enunciado, `figura_monoespacada`, cada item (título
     forte, enunciado, e `ROTULO_RESPOSTA_FINAL` + `campo_numerico` com cópia local do `texto` — mudou → `Digitar`; o
     rótulo visível é ligado ao campo por `Response::labelled_by`; mensagem em `tema::ERRADA` **com texto**, só sem foco;
     ou `SO_NO_PAPEL`), e Anterior/Próxima.
   - `pub(crate) fn correcao(ui, v: &VisaoCorrecao, t, acao)`: título, "Voltar à sala", `ROTULO_CONCLUIR`, aviso e
     contagem fixos; em `rolavel`: `grade`, título, enunciado, figura, conferências, e `ROTULO_VER_SOLUCAO` ou a solução
     + os critérios (linha de texto; `Cumpri`/`Não cumpri` com `selected` e `widget_info` com o rótulo acessível),
     Anterior/Próxima.
   - Nenhuma cor ou contorno novo; estado sempre também em texto.
   - Teste: os do passo 9 (sem este passo, nenhum nó `ROTULO_RESPOSTA_FINAL` nem `ROTULO_VER_SOLUCAO` existe).

9. **Testes de tela** — arquivos: `crates/olimpic-app/tests/prova_discursiva.rs`, `tests/comum/mod.rs`,
   `tests/prova_objetiva.rs`.
   - `comum`: `lista_embutida(id) -> Option<ListaValida>`, `item_da_lista(id)` (mensagem: "não é um simulado do
     banco"), `na_folha(id, largura, altura)`, `existe_com(h, trecho)` movidos de `prova_objetiva.rs`;
     `campos(h) -> Vec<Node>` (os campos de texto, na ordem).
   - Testes (relógio fixo por `no_instante`; banco embutido do `main`: `obmep-f2-1` e, depois do merge do lote paralelo,
     `obm-1`; o que depende da OBM pula com mensagem se ela não estiver embutida; respostas e critérios lidos do JSON,
     nunca digitados):
     1. `lista_e_capa_das_discursivas`: a escolha mostra `item_da_lista("obmep-f2-1")` (e o da OBM); a capa mostra as
        linhas de `linhas_da_capa(Estilo::ObmepF2.formato())` (e as da OBM, com "Duração: 4h30").
     2. `folha_tem_um_campo_por_resposta_final`: na questão 1, nós "Resposta final do item a" … (tantos quantos itens com
        `resposta`); na 1ª questão com item sem `resposta`, a linha `SO_NO_PAPEL`; relógio
        `texto_do_tempo(10800 − 61)` em `T0 + 61`.
     3. `digitar_guarda_e_texto_invalido_avisa`: digita `resposta_certa_de` do item a → `folha_discursiva().prova()
        .resposta(0, "a")` guardada; digita "abc" no item b e tira o foco (Tab) → aparece `ErroEntrada::NaoENumero
        .mensagem("abc")` e a resposta do b é `None`.
     4. `pausa_esconde_os_campos_e_congela_o_relogio`: Pausar → `PROVA_PAUSADA`, nenhum campo de texto, relógio igual
        600 s depois; Continuar volta.
     5. `teclado_navega_sem_roubar_o_campo`: com o campo em foco, → não muda a questão e "3" vira texto do campo; sem
        foco, → vai à questão 2.
     6. `entregar_pede_confirmacao_e_abre_a_correcao`: o texto da confirmação é o de `confirmacao_de_entrega_discursiva`
        (contagem de brancas); "Voltar à prova" fecha; "Entregar a prova" → título da correção e a linha da conferência
        do item a (cumprido, com os pontos do critério `resposta` lidos do JSON).
     7. `criterios_so_depois_da_solucao_e_marcar_de_novo_desfaz`: antes de `ROTULO_VER_SOLUCAO` não há nó "Cumpri o
        critério 1 do item a"; depois, o 1º passo da solução aparece; "Cumpri" → a linha diz "cumprido" e `marca` é
        `Cumprido`; "Cumpri" de novo → "sem autoavaliação".
     8. `concluir_mostra_a_nota_do_core`: cumpre todos os critérios da questão 1, conclui (a confirmação traz
        `texto_dos_pendentes(n)` com n do core) → "Nota: X de 120" com X = `texto_da_nota` do resultado da folha e igual
        à soma, calculada do JSON, dos critérios cumpridos; `AVISO_AUTOAVALIACAO` na tela; o item 1 aberto mostra a linha
        de um critério e a solução.
     9. `tempo_esgotado_vai_a_correcao`: em `T0 + 10800`, com a confirmação de entrega aberta, aparece a correção; o
        resultado depois de concluir tem `AVISO_TEMPO_ESGOTADO`.
     10. `sair_da_correcao_pede_confirmacao`: "Voltar à sala" na correção não fecha e abre a confirmação com
         `TEXTO_CONFIRMAR_SAIDA_CORRECAO`; `ROTULO_CONFIRMAR_SAIDA_CORRECAO` volta à sala (nó `ROTULO_LOUSA`).
     11. `tela_minima_da_folha_e_da_correcao`: em 320 × 360, campos, botões, grade, "Cumpri"/"Não cumpri" e
         `ROTULO_CONCLUIR` ficam dentro da **folha** (`ROTULO_FOLHA_DE_PROVA`, não a área toda — D4 de
         `prova-objetiva-tela`) na horizontal.
   - Se `get_by_label` não achar o campo pelo rótulo ligado por `labelled_by`, o teste usa `campos(h)` na ordem dos itens
     e o executor registra no commit.
   - Teste: `cargo test -p olimpic-app --test prova_discursiva` → 11 passed; `--test prova_objetiva` → 12 passed (mesmo
     número de antes).

## Paralelismo
Esta feature é **sequencial por dentro** (um worktree: os passos 4 a 6 dependem de 1 a 3 e o app depende do core). Roda
em paralelo com `banco-obm-1` (onda 5), os dois criados **depois do merge da onda 4** no `main`. Arquivos disjuntos:
esta feature toca só a seção "Arquivos" (`crates/olimpic-core/src/{prova,discursiva}/` e `crates/olimpic-app/`); o lote
toca `banco/obm-1.json`, `crates/olimpic-core/tests/banco_obm_1/`, `crates/olimpic-core/tests/comum/banco.rs` e
`crates/olimpic-core/tests/banco_obmep_f2_1/main.rs`. Nenhuma das duas toca os arquivos da outra. O lote entra primeiro;
antes da etapa 4 desta feature, o orquestrador traz o `main` para o branch (`git merge main` no worktree), e os testes
1 e 9 passam a cobrir a OBM também.

## Ordem de merge
feat/banco-obm-1 → feat/prova-discursiva-tela

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib prova:: discursiva::` → passa (≥ 25 testes novos dos passos 1 a 6; os antigos de
      `prova::tests` iguais).
- [ ] `git diff main...HEAD -- crates/olimpic-core/src/prova/mod.rs` → nada dentro de `mod tests` (a extração do relógio
      não muda nenhuma asserção).
- [ ] `cargo test -p olimpic-core` → passa inteiro (`tests/prova_objetiva.rs` e `tests/prova_discursiva.rs` sem mudança).
- [ ] `cargo test -p olimpic-app --test prova_discursiva` → 11 passed (com `obm-1` no `main` trazido ao branch; antes
      disso, as partes da OBM relatam que pularam).
- [ ] `cargo test -p olimpic-app` → passa inteiro (`prova_objetiva` com 12 testes, aula e rascunho sem mudança de
      asserção).
- [ ] `grep -rn "pausada_desde\|fn usado" crates/olimpic-core/src` → só `src/prova/tempo.rs`.
- [ ] `grep -rn "TextEdit::singleline" crates/olimpic-app/src` → 1 linha (`painel::campo_numerico`).
- [ ] `grep -nE "\.fill\(|\.stroke\(|\.color\(" crates/olimpic-app/src/prova_discursiva.rs` → nada.
- [ ] `grep -rnE "\"(Cumpri|Não cumpri|Ver a solução comentada|Concluir a correção|Resposta final)\"" crates/olimpic-app/src`
      → nada (os rótulos vêm de `olimpic_core::discursiva::visao`).
- [ ] `grep -rnE "Instant::now|SystemTime|egui|eframe" crates/olimpic-core/src/prova crates/olimpic-core/src/discursiva`
      → nada.
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `crates/olimpic-core/tests/` nem em
      `banco/`.
- [ ] `bash scripts/check.sh --quick` passa; o completo (etapa 4) inclui clippy WASM, `trunk build` e o smoke headless.
- [ ] Manual (`bash scripts/app.sh serve`): "Provas e simulados" → "Simulado 1 — OBMEP Nível 1, 2ª fase" → capa →
      começar; digitar respostas, pausar, entregar; na correção ver a solução, marcar critérios, concluir; o resultado
      mostra nota, pontos por tópico, critérios, diagnóstico e solução; ←/→ não roubam o campo com foco; o contorno de
      hover e de foco do teclado aparece nos botões "Cumpri"/"Não cumpri".

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| API da onda 4 diferente do plano dela | média | O executor lê a API mergeada antes; diferença registrada no commit; `discursiva/{mod.rs,resultado.rs}` não são reescritos |
| Extração do relógio mudar a regra da prova objetiva | média | Os testes de `prova::tests` e `tests/prova_objetiva.rs` não mudam (aceite com `git diff` do `mod tests`) |
| Campo com texto não lido perder a resposta na entrega | média | Cada mudança vai ao core; a confirmação conta os textos que não são número; a regra "inválido apaga a resposta" está no doc e em teste |
| Botões de marca perderem hover/foco ou destaque só por cor | média | Só `selected`; situação em texto na linha; `grep` do aceite; checagem manual |
| `labelled_by` não ser achado pelo kittest | média | Plano B `campos(h)` na ordem, registrado no commit |
| Tela mínima (320 × 360) apertada com campos e critérios | alta | Tudo em `rolavel`; campos com largura mínima de 120; teste 11 contra a folha |
| `sala.rs` crescer demais | média | Textos e visões ficam em `discursiva/visao.rs`; a regra do campo em `discursiva/folha.rs`; a sala só despacha |
| Teste depender do conteúdo do banco | média | Tudo lido do JSON embutido; OBM pula com mensagem se o lote não estiver no branch |

## Ressalvas pendentes afetadas
Nenhuma do ROADMAP. Fecha o risco "busca de erro previsto repetida em `prova/visao.rs`" do plano `prova-discursiva` (a
onda 4 já trocou o corpo por `Questao::erro_previsto`; aqui os resultados das duas provas passam pelas mesmas
`linhas_da_solucao`, `sua_resposta` e `linhas_do_tempo`).
