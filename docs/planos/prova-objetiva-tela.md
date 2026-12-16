# Plano: prova-objetiva-tela

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 3 de `docs/planos/banco-e-simulados.md`): entrada
"Provas e simulados" na sala (DECISÃO 4), sala de prova com a folha, o relógio e a grade de questões, teclas 1–5,
entregar com confirmação, tempo esgotado, pausa registrada (DECISÃO 3) e resultado com a solução comentada e o
diagnóstico; teste de glifos do banco.
**Tipo de entrega:** ui (com uma parte pequena no core: a máquina da sala de prova e os textos)   **Data:** 2026-12-07

Depende da onda 2 no `main`: `prova-objetiva` (`olimpic_core::prova::{Prova, Resultado, nota, texto_do_tempo, …}`,
`catalogo::banco()`, `catalogo::BANCO_JSON`) e `banco-obmep-f1-1` (o 1º simulado). Antes de começar, o executor confere
os nomes reais da API da `prova-objetiva` mergeada e, se algum diferir deste plano, usa o real e registra no commit.

## Objetivo
Com a aula ainda não começada, o aluno clica "Provas e simulados", vê os simulados objetivos do banco (OBMEP 1ª fase e,
depois do merge de `banco-canguru-1`, Canguru), lê a capa (número de questões, tempo, valores e regra da nota, como o
fiscal diria), começa, responde com clique ou teclas 1–5, marca para revisar, limpa, pausa, entrega (com confirmação) ou
deixa o tempo acabar, e vê o resultado: nota pela regra oficial, acertos por tópico e, para cada questão, a resposta
dada, a certa, a solução comentada, a ideia-chave e o diagnóstico do erro previsto. "Voltar à sala" sempre existe.

## Fora do escopo
- Treino sorteado por estilo/tópico, histórico e a tela de escolha completa (`simulados-e-historico`, onda 7). Aqui a
  sala de prova lista **só os simulados objetivos** do banco embutido.
- Gravar erros no caderno (`caderno-provas`, onda 6): o resultado **mostra** o diagnóstico, nada é gravado.
- Prova discursiva (ondas 4 e 5): simulado discursivo não aparece na lista.
- Rascunho na prova (o quadro de rascunho é da aula; pode vir depois). Persistência da prova em andamento
  (DECISÃO 3: recarregar perde; a capa avisa).
- Mudar `crates/olimpic-core/src/prova/{mod.rs (além do `pub mod`), nota.rs, treino.rs, resultado.rs}`, o banco, o
  validador, `tests/comum` do core e qualquer arquivo de `banco/`.

## Decisões de tela (fixadas aqui)
- **Entrada (DECISÃO 4):** botão "Provas e simulados" na faixa da aula, no lugar da 1ª linha da grade de botões da aula
  (`LayoutSala::botao_provas()`, a união dos `BOTOES_AULA_COLUNAS` primeiros retângulos), **só** quando não há aula em
  andamento (`regencia().motor().is_none()`: a grade está vazia nesse momento). Nenhum retângulo novo no layout, então
  nada da sala se move.
- **Sala de prova = tela própria:** com ela aberta, `cena_sala` desenha só a sala de prova (fundo, cabeçalho com o
  "fiscal", folha) e não trata avatares, atalhos da aula nem o painel. A sessão e a regência continuam recebendo
  `avancar(agora)` (nada acontece sem aluno sentado).
- **Etapas** (máquina no core, `prova::sala::SalaDeProva`): `Escolha` (lista de simulados) → `Capa(i)` → `Folha`
  (prova em andamento, questão atual, `Confirmacao` opcional: entregar ou sair) → `Resultado` (questão aberta opcional).
  "Voltar à sala" na escolha, na capa e no resultado fecha direto; **na folha pede confirmação** ("A prova em andamento
  será perdida."). Entregar sempre pede confirmação, com o número de questões em branco e marcadas.
- **Pausa:** "Pausar" esconde a folha e mostra "Prova pausada" + "Continuar" (a `Prova` recusa respostas pausada); o
  resultado diz "Feito com pausa (n)".
- **Tempo esgotado:** a cada quadro a sala chama `Prova::atualizar(agora)`; ao esgotar, vai ao resultado com a linha
  "Tempo esgotado: a prova foi entregue sozinha."; confirmação aberta é descartada.
- **Teclado:** 1–5 marcam A–E na questão atual (reusa `TECLAS_ALTERNATIVAS`, a mesma tabela da aula); ← e → vão à
  questão anterior e à próxima (fonte única: `TECLAS_NAVEGACAO_PROVA` em `interacao.rs`); Esc fecha a confirmação. Sem
  Ctrl/Alt/Cmd e sem campo de texto com foco (as mesmas guardas de `tratar_teclas_alternativas`).
- **Relógio:** `texto_do_tempo(restante)` no cabeçalho; repaint pedido a cada 1 s enquanto a folha está aberta e não
  pausada (`request_repaint_after`), além do que sessão e aula pedem.
- **Grade de questões:** um botão por questão ("1" … "24"), estado em **texto e cor** (nunca só cor): rótulo de
  acessibilidade "Questão 3: respondida (C), marcada para revisar"; a cor vem de `tema` (em branco, respondida,
  marcada); a atual fica `selected`.
- **Figura:** `RichText::monospace` num `ScrollArea::horizontal` (se as 40 colunas não couberem na largura, a figura rola;
  o teste da tela mínima confere que nada sai da folha).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Prova`, `Resultado`, `ResultadoQuestao`, `PorTopico`, `MotivoEntrega`, `Situacao`, `ErroProva`, `texto_do_tempo`, `nota::texto_da_nota` | `crates/olimpic-core/src/prova/` (onda 2) | Estado e regra da prova; a sala de prova só os chama |
| `catalogo::banco()`, `catalogo::BANCO_JSON`, `catalogo::mapa_curricular()` | `src/catalogo.rs` | Lista de simulados; textos do teste de glifos; nome do tópico (`MapaValido::topico(id).nome`) |
| `FormatoOficial::{rotulo, questoes, duracao_rotulo, valores, nota, calculadora}` | `src/banco/estilo.rs` | Capa (texto do fiscal) e linha de cada simulado |
| `avaliacao::{rotulo_alternativa, texto_diagnostico}` | `src/avaliacao.rs` | "A) 12" nos botões e no resultado; "Diagnóstico — Tipo: …" + "Por quê: …" do erro previsto (o mesmo texto do feedback da aula e do caderno) |
| `motor::BotaoAlternativa` (letra, rótulo, dica "Tecla 1", habilitado) | `src/motor/atendimento.rs` | Botões A–E da folha (mesmo tipo da aula; `habilitado` = não pausada) |
| `Letra::{TODAS, tecla, indice}` | `src/aula/tipos.rs` | Dica de tecla e índice da alternativa |
| `TECLAS_ALTERNATIVAS`, guardas de `tratar_teclas_alternativas` | `crates/olimpic-app/src/interacao.rs` | Teclas 1–5 da folha. A guarda (texto com foco, Ctrl/Alt/Cmd) é **extraída** para `fn teclas_apertadas<T: Copy>(ui, &[(Key, T)]) -> Vec<T>` e usada pela aula, pela prova e pelos atalhos (hoje está copiada em `tratar_atalhos` e `tratar_teclas_alternativas`; a prova seria a 3ª cópia) |
| `painel::texto`, `tema::{PAINEL_FUNDO, PAINEL_BORDA, PAINEL_TEXTO, CORRETA, ERRADA, tamanho_painel, tamanho_titulo_painel}` | `crates/olimpic-app/src/{painel.rs,tema.rs}` | A folha e o resultado usam o mesmo papel, cores e fontes do painel (`texto` passa a `pub(crate)`) |
| `cena::{botao_de_comando}` (padrão) e `desenhar_botao` | `src/cena.rs` | O botão "Provas e simulados" é desenhado como os da faixa (`desenhar_botao` passa a `pub(crate)`; `tema::tamanho_botao`) |
| `glifos_ausentes` | hoje só em `crates/olimpic-app/tests/motor_aula.rs:428` | **Extraída** (2ª ocorrência) para `crates/olimpic-app/tests/comum/mod.rs` como `glifos_ausentes(ctx, textos: impl IntoIterator<Item = (String, String)>, familia: FontId)`; `motor_aula.rs` passa a chamá-la com os arquivos de `aulas/` |
| Montagem de teste (`cena_com`, `no_instante`, `clicar`, `foco`, `sem_no`) | `crates/olimpic-app/tests/comum/mod.rs` | Todos os testes da tela |

## Arquivos (lista fechada)
Core:
- `crates/olimpic-core/src/prova/sala.rs` (novo): `SalaDeProva` (máquina das etapas) e testes unitários.
- `crates/olimpic-core/src/prova/visao.rs` (novo): textos e visões (`VisaoSalaDeProva`, `VisaoEscolha`, `VisaoCapa`,
  `VisaoFolha`, `CelulaGrade`, `VisaoConfirmacao`, `VisaoResultado`, `ItemResultado`) e as constantes de rótulo.
- `crates/olimpic-core/src/prova/mod.rs` (só `pub mod sala; pub mod visao;` e reexports).
- `crates/olimpic-core/src/sala.rs` (só `LayoutSala::botao_provas()` e o teste dele).

App:
- `crates/olimpic-app/src/prova.rs` (novo): desenho da sala de prova.
- `crates/olimpic-app/src/interacao.rs` (campo `sala_de_prova: Option<SalaDeProva>` no `EstadoCena`, `abrir_provas`,
  `acao_de_prova`, `TECLAS_NAVEGACAO_PROVA`, `teclas_apertadas`).
- `crates/olimpic-app/src/cena.rs` (botão de entrada; desvio para `prova::desenhar`; `desenhar_botao` `pub(crate)`).
- `crates/olimpic-app/src/painel.rs` (só `texto` → `pub(crate)`).
- `crates/olimpic-app/src/tema.rs` (cores da grade e da sala de prova + teste de contraste).
- `crates/olimpic-app/src/lib.rs` (`mod prova;`, reexport de `TECLAS_NAVEGACAO_PROVA`).
- `crates/olimpic-app/tests/prova_objetiva.rs` (novo).
- `crates/olimpic-app/tests/comum/mod.rs` (`glifos_ausentes` extraída; `na_sala_de_prova`, `abrir_simulado`).
- `crates/olimpic-app/tests/motor_aula.rs` (só passa a usar `comum::glifos_ausentes`).

Nada em `banco/`, `crates/olimpic-core/tests/` nem nos outros arquivos de `src/prova/`.

## Passos

1. **Botão de entrada no layout** — arquivo: `crates/olimpic-core/src/sala.rs`.
   - `impl LayoutSala { pub fn botao_provas(&self) -> Retangulo }`: união de `botoes_aula[..BOTOES_AULA_COLUNAS]`
     (doc: "ocupa a 1ª linha da grade da aula, que fica vazia sem aula; nada da sala se move").
   - Teste `botao_provas_na_faixa_sem_sobrepor` (em `em_todos`): dentro da `faixa_aula`, não sobrepõe `legenda`,
     `estado_aula` nem `botao_caderno`, largura = soma das colunas + vãos. Falharia sem o método (não compila) ou com a
     união errada.

2. **Textos e visões no core** — arquivo: `crates/olimpic-core/src/prova/visao.rs`.
   - Constantes (fonte única dos rótulos; os testes da tela as importam): `ROTULO_PROVAS = "Provas e simulados"`,
     `ROTULO_SALA_DE_PROVA = "Sala de prova"` (nó de acessibilidade), `ROTULO_VOLTAR_SALA = "Voltar à sala"`,
     `ROTULO_COMECAR = "Começar a prova"`, `ROTULO_ENTREGAR = "Entregar"`, `ROTULO_PAUSAR = "Pausar"`,
     `ROTULO_CONTINUAR = "Continuar"`, `ROTULO_LIMPAR = "Limpar resposta"`, `ROTULO_MARCAR = "Marcar para revisar"`,
     `ROTULO_DESMARCAR = "Desmarcar"`, `ROTULO_ANTERIOR = "Anterior"`, `ROTULO_PROXIMA = "Próxima"`,
     `ROTULO_CONFIRMAR_ENTREGA = "Entregar a prova"`, `ROTULO_CONFIRMAR_SAIDA = "Sair sem entregar"`,
     `ROTULO_VOLTAR_A_PROVA = "Voltar à prova"`, `TITULO_ESCOLHA = "Simulados"`, `SEM_SIMULADOS` (texto do vazio),
     `PROVA_PAUSADA = "Prova pausada"`, `AVISO_RECARREGAR` ("Recarregar a página perde a prova em andamento.").
   - `pub fn linhas_da_capa(f: &FormatoOficial) -> Vec<String>` (o "fiscal"): "24 questões de múltipla escolha (A a E),
     uma certa"; "Duração: 1h40" (`duracao_rotulo`); valores ("Questões 1 a 8 valem 3 pontos, 9 a 16 valem 4, 17 a 24
     valem 5" a partir de `Valores::PorFaixa`; "Cada questão vale 1 ponto" de `Fixo`); regra ("Resposta errada perde
     25% do valor; em branco vale 0; somam-se 24 pontos" de `ComDesconto`; "A nota é o número de acertos" de `Soma`);
     "Calculadora: não permitida"/"permitida"; `AVISO_RECARREGAR`. Tudo derivado da tabela, nada digitado por estilo.
   - Visões (structs só de texto, como `VisaoCaderno`): `VisaoEscolha { titulo, itens: Vec<String> ("Simulado 1 — OBMEP
     Nível 1, 1ª fase · 20 questões · 2h30"), vazio: Option<&str> }`; `VisaoCapa { titulo, linhas }`; `VisaoFolha {
     cabecalho ("OBMEP Nível 1 — 1ª fase · Questão 3 de 20"), relogio, contagem ("18 de 24 respondidas · 2 marcadas"),
     grade: Vec<CelulaGrade { numero, rotulo_acessivel, situacao: prova::Situacao, atual: bool }>, titulo_questao
     ("Questão 3 · 3 pontos"), enunciado, figura: Option<String>, alternativas: Vec<BotaoAlternativa>, marcada:
     Option<Letra>, rotulo_marcar, pausada: bool }`; `VisaoConfirmacao { texto, confirmar, voltar }`;
     `VisaoResultado { titulo, nota ("Nota: 70,5 de 120"), linhas (acertos, "Tempo usado: 1:12:05", "Tempo esgotado:
     …" se for o caso, "Feito com pausa (2)" se houve), por_topico: Vec<String> ("Lógica e dedução: 3 de 5"), itens:
     Vec<ItemResultado { cabecalho ("Questão 3 · errada · −0,75"), linhas: ["Sua resposta: B) 14 · Resposta certa:
     C) 11", texto_diagnostico…, "Solução: …" passo a passo, "Ideia: …"] }> }`. Questão em branco: "Sua resposta: em
     branco"; diagnóstico só nas erradas (`ResultadoQuestao::erro` → `ErroPrevisto` da questão; `None` numa errada →
     `texto_diagnostico(None)`, o texto de erro não previsto das aulas).
   - Testes unitários: `capa_do_canguru_e_da_obmep` (linhas exatas de `Estilo::Canguru` e `Estilo::ObmepF1`, saídas da
     tabela: mudar `FORMATOS_OFICIAIS` muda o texto), `grade_diz_o_estado_em_texto` (rótulos das 4 situações),
     `resultado_tem_solucao_ideia_e_diagnostico` (simulado de teste de `teste_aux::simulado_de_teste`: errada com erro
     previsto mostra "Diagnóstico — …"; em branco não mostra; certa mostra a solução), `nota_e_tempo_do_resultado`
     ("Nota: 70,5 de 120" com as 24 respostas fixas da `prova-objetiva`; "Feito com pausa (1)").

3. **Máquina da sala de prova** — arquivos: `crates/olimpic-core/src/prova/sala.rs`, `src/prova/mod.rs`.
   - `pub enum Etapa { Escolha, Capa(usize), Folha, Resultado }` (consulta) e `pub struct SalaDeProva` com
     `nova(listas: Arc<[ListaValida]>)` (guarda só os simulados objetivos, na ordem do banco), e as ações, todas com
     `agora: f64` quando mexem no relógio: `escolher(i)`, `voltar()` (capa → escolha), `comecar(agora)` (cria
     `Prova::simulado`), `ir_para(i)`, `anterior()`, `proxima()`, `responder(Letra, agora)`, `limpar(agora)`,
     `marcar(agora)`, `pausar(agora)`, `retomar(agora)`, `pedir_entrega()`, `pedir_saida() -> bool` (true = pode
     fechar já; na folha abre a confirmação), `confirmar(agora) -> Option<Saida>` (entrega → resultado; saída →
     `Some(Saida::Fechar)`), `cancelar()`, `atualizar(agora)` (tempo esgotado → resultado, descarta confirmação),
     `abrir_item(i)` (resultado: alterna a questão aberta), `visao(agora, &MapaValido) -> VisaoSalaDeProva` (enum com
     uma visão por etapa, mais `confirmacao: Option<VisaoConfirmacao>`). Erros da `Prova` (`Pausada`, `Encerrada`)
     viram "nada acontece" (a tela já esconde o que não vale), documentado.
   - Testes unitários: `escolha_lista_so_simulados_objetivos` (banco com a mínima + simulados de teste: a mínima e um
     discursivo ficam fora), `capa_comecar_e_voltar`, `navegar_nao_passa_das_pontas`, `entregar_pede_confirmacao`
     (sem confirmar, continua na folha; confirmar → resultado), `sair_da_folha_pede_confirmacao_e_fora_dela_nao`,
     `tempo_esgotado_vai_ao_resultado_e_fecha_a_confirmacao`, `pausada_nao_responde`, `relogio_da_visao`
     (`relogio` = `texto_do_tempo` do restante).

4. **Teclas sem cópia** — arquivo: `crates/olimpic-app/src/interacao.rs`.
   - `fn teclas_apertadas<T: Copy>(ui: &egui::Ui, tabela: &[(Key, T)]) -> Vec<T>` com as guardas (campo com foco,
     Ctrl/Cmd/Alt); `tratar_atalhos` e `tratar_teclas_alternativas` passam a usá-la (comportamento igual).
   - `pub const TECLAS_NAVEGACAO_PROVA: [(Key, Navegacao); 2] = [(Key::ArrowLeft, Anterior), (Key::ArrowRight,
     Proxima)]`.
   - `EstadoCena`: `sala_de_prova: Option<SalaDeProva>`, `pub fn sala_de_prova(&self) -> Option<&SalaDeProva>`,
     `abrir_provas()` (só sem aula em andamento: `SalaDeProva::nova(catalogo::banco())`), `fechar_provas()`,
     `tratar_teclas_prova(ui)` (1–5 → `responder`; ←/→; Esc → `cancelar`), e os construtores de teste existentes ficam
     iguais (o campo nasce `None`).
   - Teste: os de `interacao_aluno.rs` e `motor_aula.rs` passam sem mudança (teclas 1–5 e atalhos da aula iguais).

5. **Entrada e desvio na cena** — arquivos: `crates/olimpic-app/src/cena.rs`, `src/lib.rs`.
   - Em `cena_sala`: depois de `estado.avancar(agora)`, se `estado.sala_de_prova()` existe → `prova::desenhar(ui,
     estado, agora)` e retorna (sem atalhos da aula, sem avatares). Senão, como hoje, e com `motor().is_none()` desenha
     o botão `ROTULO_PROVAS` em `l.botao_provas()` por `prova::desenhar_entrada(ui, estado, rect)`, que usa
     `cena::desenhar_botao` (o botão não é um `Comando` da aula, por isso não passa por `botao_de_comando`) e chama
     `abrir_provas` no clique. Ordem do Tab: depois do botão do caderno.
   - `lib.rs`: `mod prova;` e `pub use interacao::TECLAS_NAVEGACAO_PROVA`.

6. **Desenho da sala de prova** — arquivos: `crates/olimpic-app/src/prova.rs`, `src/painel.rs`, `src/tema.rs`.
   - `pub(crate) fn desenhar(ui, estado, agora)`: chama `atualizar(agora)`, trata teclas, pinta o fundo
     (`tema::SALA_DE_PROVA_FUNDO`) e uma folha (`PAINEL_FUNDO`/`PAINEL_BORDA`) com `ScrollArea::vertical`, nó de
     acessibilidade `ROTULO_SALA_DE_PROVA`, e desenha a visão da etapa: escolha (um botão por simulado + "Voltar à
     sala"), capa (título, linhas, "Começar a prova", "Voltar"), folha (cabeçalho com relógio e "Pausar"/"Entregar"/
     "Voltar à sala"; grade em `egui::Grid` com `min(8, largura ÷ 44 px)` colunas; enunciado; figura monoespaçada num `ScrollArea::horizontal`; alternativas como na aula — `Button` com
     `selected` na marcada; "Limpar resposta", "Marcar para revisar", "Anterior", "Próxima"), confirmação (janela
     modal `egui::Modal` com o texto e os dois botões; foco inicial em "Voltar à prova", o não destrutivo) e resultado
     (nota, linhas, por tópico, cada item abre e fecha por um botão com o cabeçalho, via `abrir_item`, "Voltar à sala").
   - Cores (fonte única, `tema.rs`): `SALA_DE_PROVA_FUNDO`, `GRADE_EM_BRANCO`, `GRADE_RESPONDIDA`, `GRADE_MARCADA`,
     `GRADE_TEXTO`; teste `contraste_da_sala_de_prova` (texto ≥ 4,5 sobre cada cor da grade; borda da folha ≥ 3 sobre
     o fundo).
   - `painel::texto` passa a `pub(crate)` (o mesmo rótulo não selecionável).
   - Repaint: `request_repaint_after(1 s)` com a folha aberta e não pausada.

7. **Testes de tela** — arquivos: `crates/olimpic-app/tests/prova_objetiva.rs`, `tests/comum/mod.rs`,
   `tests/motor_aula.rs`.
   - `comum`: `glifos_ausentes` extraída (passo de reuso) e `na_sala_de_prova(largura, altura) -> Harness` (sala
     vazia em `T0`, clica `ROTULO_PROVAS`), `abrir_simulado(h, rotulo_do_item, t)` (escolhe e começa em `t`).
   - Testes (todos com relógio fixo por `no_instante`; o banco é o embutido do `main`, com `obmep-f1-1` e, depois do
     merge do lote paralelo, `canguru-1`; os que dependem do Canguru pulam com mensagem se ele não estiver embutido):
     1. `botao_de_provas_so_sem_aula`: sala vazia mostra `ROTULO_PROVAS`; com a aula em andamento (`em_aula`) não há
        o nó.
     2. `abre_lista_e_capa_e_volta`: lista mostra "Simulado 1 — OBMEP Nível 1, 1ª fase · 20 questões · 2h30"; a capa
        mostra as linhas de `linhas_da_capa` (comparadas com a função do core, não digitadas); "Voltar à sala" volta à
        sala (nó `ROTULO_LOUSA` de novo).
     3. `relogio_corre_e_pausa_congela`: começa em `T0`; em `T0 + 61` o relógio mostra `texto_do_tempo(9000 − 61)`;
        pausa, avança 600 s, o texto não muda e a folha mostra `PROVA_PAUSADA` sem alternativas; continua.
     4. `responder_marcar_limpar_pela_grade_e_teclado`: tecla 3 marca C na questão 1 (`Prova::resposta(0)`), → vai à
        2, clique na alternativa B, "Marcar para revisar"; a grade diz "Questão 1: respondida (C)" e "Questão 2:
        respondida (B), marcada para revisar"; "Limpar resposta" volta a "em branco". Com Ctrl, a tecla não responde.
     5. `entregar_pede_confirmacao`: "Entregar" abre a confirmação com "19 questões em branco"; "Voltar à prova"
        fecha sem entregar; Esc também; "Entregar a prova" mostra o resultado.
     6. `sair_da_folha_pede_confirmacao`: "Voltar à sala" na folha não fecha; "Sair sem entregar" fecha.
     7. `tempo_esgotado_entrega_sozinho`: em `T0 + 9000` o resultado aparece com a linha de tempo esgotado, mesmo com a
        confirmação aberta.
     8. `resultado_mostra_solucao_e_diagnostico`: responde a questão 1 do `obmep-f1-1` com uma alternativa ligada a um
        erro previsto (lida do JSON pelo teste: a 1ª alternativa com `erro`), entrega; abre o item 1: aparecem
        `texto_diagnostico(Some(erro))`, "Solução:" e "Ideia:"; a nota é "Nota: 0 de 20" (ou 1, se a marcada for a
        certa — o teste escolhe a errada).
     9. `canguru_da_a_nota_da_regra_na_tela`: abre `canguru-1`, marca as 24 respostas da regra de 70,5 (certas/erradas
        tiradas do gabarito do JSON), entrega: "Nota: 70,5 de 120".
     10. `figura_monoespacada_e_tela_minima`: na questão com `figura` (1ª do `obmep-f1-1` que tiver), a figura está num
         nó de texto; em 320 × 360 a folha, a grade, as alternativas e os botões ficam dentro da janela (retângulos de
         `get_by_label`).
     11. `fontes_tem_glifo_de_todo_o_banco`: `glifos_ausentes` sobre `catalogo::BANCO_JSON` com a fonte proporcional
         **e** sobre os campos `figura` com a monoespaçada → listas vazias. É o "teste de glifos do banco" que libera os
         lotes do limite "só glifos das aulas" (ver Ressalvas).
   - `motor_aula.rs`: `fontes_tem_glifo_de_todo_texto_das_aulas` usa `comum::glifos_ausentes` com os arquivos de
     `aulas/` (mesma asserção).
   - Teste: `cargo test -p olimpic-app --test prova_objetiva` → 11 passed; sem os passos 5 e 6, nenhum nó
     `ROTULO_PROVAS` existe e todos falham.

## Paralelismo
Roda em paralelo com `banco-canguru-1` (onda 3), cada um no seu worktree, depois do merge da onda 2. Arquivos
disjuntos: esta feature toca só a lista "Arquivos" (core: `src/prova/{sala.rs,visao.rs,mod.rs}`, `src/sala.rs`; app);
o lote toca só `banco/canguru-1.json` e `crates/olimpic-core/tests/banco_canguru_1/`. Nenhum dos dois toca
`crates/olimpic-core/tests/comum/`. Os testes 9 e 11 ganham o Canguru quando o lote estiver no `main`: por isso o lote
entra primeiro e o portão da tela roda depois de o orquestrador trazer o `main` para o branch (`git merge main` no
worktree antes da etapa 4).

## Ordem de merge
feat/banco-canguru-1 → feat/prova-objetiva-tela

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib prova::sala:: prova::visao:: sala::` → passa (≥ 12 testes novos dos passos 1–3).
- [ ] `cargo test -p olimpic-app --test prova_objetiva` → 11 passed (com `canguru-1` no `main` trazido ao branch;
      antes disso, o teste 9 relata que pulou).
- [ ] `cargo test -p olimpic-app` → passa inteiro (`interacao_aluno`, `motor_aula` e demais sem mudança de asserção).
- [ ] `grep -rn "text_edit_focused" crates/olimpic-app/src/interacao.rs` → 1 ocorrência (em `teclas_apertadas`).
- [ ] `grep -rn "fn glifos_ausentes" crates/olimpic-app/tests` → só `tests/comum/mod.rs`.
- [ ] `grep -rnE "\"(Provas e simulados|Entregar|Começar a prova|Voltar à sala)\"" crates/olimpic-app/src` → nada (os
      rótulos vêm de `olimpic_core::prova::visao`).
- [ ] `grep -rnE "Instant::now|SystemTime|egui|eframe" crates/olimpic-core/src/prova` → nada.
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos".
- [ ] `bash scripts/check.sh --quick` passa; o completo (etapa 4) inclui clippy WASM, `trunk build` e o smoke headless.
- [ ] Manual (`bash scripts/app.sh serve`): na sala vazia, "Provas e simulados" → simulado da OBMEP → capa → começar;
      teclas 1–5 e ←/→ funcionam; "Entregar" pede confirmação; o resultado mostra nota, tópicos, solução e diagnóstico;
      "Voltar à sala" volta.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Nomes da API da `prova-objetiva` diferirem do plano dela | média | O executor lê a API mergeada antes; diferença registrada no commit; nada da onda 2 é editado |
| Teclas 1–5 dispararem na aula e na prova ao mesmo tempo | média | Com a sala de prova aberta, `cena_sala` retorna antes de `tratar_teclas_alternativas`; teste 4 confere que a aula não recebe |
| Tela mínima (320 × 360) apertada para grade + figura + alternativas | alta | Grade em várias linhas, figura com rolagem horizontal, folha com rolagem vertical; teste 10 |
| Relógio parado sem repaint (navegador não redesenha) | média | `request_repaint_after(1 s)` com a folha aberta; teste 3 lê o relógio em instantes fixos |
| Ação destrutiva sem querer (sair perde a prova) | média | Confirmação para entregar e para sair da folha, foco inicial no botão não destrutivo; testes 5 e 6 |
| Botão de entrada cobrir algo da faixa | baixa | `botao_provas` é a 1ª linha da grade existente, só sem aula; teste do passo 1 em todos os tamanhos |
| Testes dependerem do conteúdo do banco | média | Valores lidos do JSON embutido (gabarito, alternativa com erro), nunca digitados; teste do Canguru pula com mensagem se o lote não estiver no branch |

## Ressalvas pendentes afetadas
- Nenhuma do ROADMAP. Efeito no procedimento dos lotes: com o teste 11 (`fontes_tem_glifo_de_todo_o_banco`) no `main`,
  os lotes **a partir da onda 4** podem usar glifo fora das aulas se a fonte o desenhar; a troca de `confere_glifos`
  (de `tests/comum/banco.rs`) para essa regra é uma feature de infraestrutura pequena, a decidir pelo orquestrador
  depois desta onda (esta feature não toca `tests/comum` do core).
