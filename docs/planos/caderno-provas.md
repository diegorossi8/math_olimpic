# Plano: caderno-provas

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 6 de `docs/planos/banco-e-simulados.md`): os erros das
provas objetiva e discursiva entram no caderno de erros (metodologia 6.2), com a origem (aula, simulado ou treino), o
diagnóstico do erro previsto (da alternativa marcada ou do critério não cumprido) e a ideia-chave da questão; os
cadernos v1 já guardados no navegador continuam legíveis.
**Tipo de entrega:** codigo (com uma parte pequena de app: a ligação na `interacao.rs` e uma linha no resultado,
testadas com `egui_kittest`)   **Data:** 2026-12-08

**Quando começar:** o worktree só é criado **depois do merge de `feat/prova-discursiva-tela`** (onda 5) no `main`. Não
há como evitar: a gravação acontece quando a sala de prova chega ao resultado, e a máquina da sala
(`src/prova/sala.rs`), as visões dos resultados (`src/prova/visao.rs`, `src/discursiva/visao.rs`) e a ligação no app
(`crates/olimpic-app/src/interacao.rs`) são arquivos que a onda 5 está mudando (a sala discursiva, `ProvaAberta`,
`Etapa::Correcao`, `conferir_fim`, `visao_resultado_discursivo` nascem lá). O plano é escrito contra a API dos planos
`docs/planos/prova-discursiva.md` (no `main`) e `docs/planos/prova-discursiva-tela.md` (onda 5). Antes de começar, o
executor lê a API mergeada; se um nome ou assinatura diferir deste plano, usa o real e registra no commit (antigo, real,
onde).

## Objetivo
Quando o aluno entrega um simulado objetivo (ou o tempo acaba) ou conclui a correção de um discursivo, cada questão
errada vira uma página do caderno de erros — enunciado, a resposta dele, a certa, o diagnóstico (todos os erros
previstos que a questão revelou), a solução comentada e a ideia-chave —, o resultado diz quantas questões foram para o
caderno, e o caderno é gravado no navegador como hoje; o botão "Caderno de erros (n)" da sala passa a contá-las.

## Fora do escopo
- **Revisão** das páginas vindas de prova (refazer a questão em +1 dia, +1 semana, +1 mês) e painel de prontidão: item
  13. Aqui a página só entra na agenda (como as das aulas) e guarda o id da questão do banco, que a revisão vai abrir.
- **Questão em branco** (objetiva sem alternativa; discursiva sem nenhum critério não cumprido, só em branco ou
  pendente) **não** entra: mesma regra do core discursivo (`prova-discursiva`: "pendente vale 0 e não gera erro") e da
  metodologia 6.2 ("só entram questões cujo erro revela algo"); na OPM o aluno escolhe 5 de 7 e deixa 2 em branco de
  propósito.
- A figura da questão na página do caderno (a tela do caderno é texto corrido; a revisão do item 13 abre a questão do
  banco pelo id) e uma "variação criada por mim" (item 6 do modelo da 6.2).
- Escolher o aluno na capa da prova, perfis e caderno por aluno: item 14 (Turma). Aqui vale a regra "Quem assina a
  página" abaixo.
- Treino na tela (onda 7, `simulados-e-historico`): o core aceita `Origem::Treino` e tem teste, mas nenhuma tela abre
  treino ainda.
- Mudar a versão do caderno (`VERSAO_CADERNO` continua 1, `CHAVE_CADERNO` continua `...v1`): os campos novos são
  aditivos, com `#[serde(default)]`.
- Arquivos do lote paralelo `banco-opm-1`: `banco/`, `crates/olimpic-core/tests/comum/banco.rs`,
  `crates/olimpic-core/tests/banco_*/`.

## Decisões de comportamento (fixadas aqui; fonte única: doc de `src/caderno/mod.rs` e de `src/caderno/provas.rs`)
- **Chave da questão do banco:** `ChaveCaderno { aluno, aula_id: ID_DO_BANCO ("banco"), pergunta_id: <id da questão> }`.
  O id da questão é único no banco inteiro (`banco::conferir_banco` confere), então a mesma questão errada num simulado
  e depois num treino é **a mesma página** (mais uma ocorrência, agenda reiniciada), como uma pergunta de aula errada de
  novo. Nenhuma aula pode ter id `banco` (teste).
- **Quando uma questão entra:** objetiva com `Acerto::Errado`; discursiva com ao menos um critério
  `SituacaoCriterio::NaoCumprido` (resposta final errada ou justificativa marcada "não cumpri"). Em branco e pendente não
  entram. A regra mora em `questoes_para_o_caderno_objetiva` e `questoes_para_o_caderno_discursiva`, usadas pela
  gravação **e** pela linha do resultado (uma regra, dois usos).
- **Diagnóstico:** objetiva — o erro previsto da alternativa marcada (`MultiplaEscolha::erro_de`), ou nenhum (não
  previsto). Discursiva — os erros da questão em `ResultadoDiscursivo::erros()` (ordem dos critérios, sem repetir): o
  1º é o `erro` da página e os outros vão em `outros_erros`; sem nenhum, a página é "não prevista".
- **"Não previsto pela questão":** a página (e o resultado da prova) diz "erro não previsto pela questão" quando vem de
  prova, e continua "pela aula" quando vem de aula. A contagem por tipo junta as duas em "Não previsto".
- **Contagem por tipo:** conta o tipo do `erro` principal de cada página ativa (como hoje); `outros_erros` aparecem na
  página e não mudam a contagem.
- **Resposta dada e certa:** objetiva — o rótulo da alternativa ("B) 84" e "A) 48"), com
  `RespostaDada::texto_de`/`resposta_certa_de`. Discursiva — só os itens com resposta final, juntos com " · " ("a) 36 ·
  c) em branco" e "a) 12 · c) 9/2"); questão sem nenhum item com resposta final: `SO_JUSTIFICATIVA` ("só justificativa,
  no papel") nos dois campos. Item em branco usa `SituacaoCriterio::EmBranco.rotulo()`.
- **Enunciado da página:** o da questão; na discursiva, seguido de cada item ("a) …"). **Solução:** os passos de
  `solucao` juntos com espaço. **Ideia-chave:** `ideia` da questão (campo novo; as páginas de aula não têm).
- **Título e tópico da página:** `aula_titulo` = título da lista do simulado (`Lista::titulo`) ou `titulo_do_treino(estilo)`
  ("Treino — OPM — 6º e 7º anos"); `aula_topico` = nome do tópico no mapa (`MapaValido::nome_do_topico`, que devolve o
  id se o mapa não o tem).
- **Erro de novo na mesma página:** além do que já muda hoje (resposta dada, erro, acertos, agenda, ocorrências,
  reativação), muda `outros_erros`, `origem` e `aula_titulo` (vale o último lugar onde errou).
- **Quem assina a página:** o primeiro aluno sentado, na ordem de `Ocupacao::alunos()`, quando a prova chega ao
  resultado; ninguém sentado → `ALUNO_SEM_CARTEIRA` ("Aluno"). (A sala de prova abre sem aluno sentado, decisão 4 do
  plano-mestre; perfis são do item 14.)
- **Uma vez só:** a sala de prova entrega os erros ao app **uma** vez por prova, ao entrar em `Etapa::Resultado`
  (entregue, tempo esgotado ou correção concluída). Sair da correção sem concluir não grava nada.
- **Linha do resultado:** `texto_do_caderno(n)`: "Nenhuma questão foi para o caderno de erros.", "1 questão foi para o
  caderno de erros.", "3 questões foram para o caderno de erros.", nas linhas dos dois resultados (objetivo e
  discursivo), depois das linhas do tempo.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `CadernoErros::registrar_erro`, `NovoErro`, `EntradaCaderno`, `visao`, `ler_guardado`, `para_json` | `crates/olimpic-core/src/caderno.rs` | Mesma agenda, mesma gravação; ganham os campos novos |
| `texto_diagnostico`, `diagnostico_nao_previsto`, `PERGUNTA_ERRO_EMERGENTE` | `src/avaliacao.rs` | Ganham a versão com a fonte (`_por`); as atuais delegam com `FonteDoErro::Aula` |
| `RespostaDada::texto_de`, `resposta_certa_de`, `rotulo_alternativa` | `src/avaliacao.rs` | Resposta dada e certa da página, sem formatação nova |
| `prova::Resultado` (`questoes[i].acerto`, `resposta`, `erro`), `Modo` | `src/prova/{resultado.rs,mod.rs}` | Questões objetivas erradas e a origem (simulado ou treino) |
| `ResultadoDiscursivo` (`questoes[].itens[].{resposta,criterios[].situacao}`, `erros()`), `SituacaoCriterio::rotulo` | `src/discursiva/resultado.rs` | Questões discursivas com critério não cumprido, os diagnósticos e "em branco" |
| `Questao::{erro_previsto, discursiva}`, `Item::criterio`, `Gabarito::Objetiva(m)` + `m.erro_de` | `src/banco/tipos.rs`, `src/aula/` | Achar o `ErroPrevisto` pelo id e o rótulo de cada alternativa |
| O nome do tópico (`mapa.topico(id).map_or(id, nome)`) | hoje inline em `src/prova/visao.rs:527` (e, depois da onda 5, nos pontos por tópico discursivos) | **Extraído** para `MapaValido::nome_do_topico` (3º uso: a página do caderno), se a onda 5 ainda não o extraiu |
| `SalaDeProva` (etapas, `conferir_fim`, `ProvaAberta`, o simulado aberto) | `src/prova/sala.rs` (onda 5) | Saber quando a prova chegou ao resultado e qual lista/título/modo |
| `Atendimento::caderno_mudou` + `Regencia::tomar_caderno_mudou` + `lib.rs::persistir` | `src/motor/{atendimento.rs,regencia.rs}`, `crates/olimpic-app/src/lib.rs` | A gravação no navegador já sai sozinha quando o flag liga |
| `teste_aux::simulado_de_teste` (objetivo: correta A, B revela `e-ordem`; discursivo: `12` certa, `36` revela `e-x`) | `src/teste_aux.rs` (só leitura) | Números fixos dos testes unitários |
| `comum::fixtures::{lista, objetiva}`, `comum::banco_minima_valor` | `crates/olimpic-core/tests/comum/` (só leitura) | Teste de integração com dois erros numa questão |
| `sentados`, `na_sala_de_prova`, `abrir_simulado`, `clicar`, `no_instante`, `campo`/`campos`, `dia` e os auxiliares que a onda 5 extraiu | `crates/olimpic-app/tests/comum/mod.rs` | Testes de tela; auxiliar que só exista local em `tests/prova_discursiva.rs` e for preciso aqui é extraído para `comum` (2º uso) |

## Arquivos (lista fechada)
Core:
- `crates/olimpic-core/src/caderno.rs` → `crates/olimpic-core/src/caderno/mod.rs` (`git mv`; `Origem`, campos novos,
  `ROTULO_NAO_PREVISTO`, visão, testes). `src/lib.rs` não muda (`pub mod caderno;` serve à pasta).
- `crates/olimpic-core/src/caderno/provas.rs` (novo): `ID_DO_BANCO`, `ALUNO_SEM_CARTEIRA`, `SO_JUSTIFICATIVA`,
  `ProvaFeita`, `aluno_da_prova`, `titulo_do_treino`, `questoes_para_o_caderno_{objetiva,discursiva}`,
  `erros_da_prova_{objetiva,discursiva}`, `texto_do_caderno`, testes.
- `crates/olimpic-core/src/avaliacao.rs` (`FonteDoErro`, `diagnostico_nao_previsto_por`, `texto_diagnostico_por`).
- `crates/olimpic-core/src/ocupacao.rs` (`primeiro_sentado`).
- `crates/olimpic-core/src/curriculo/mod.rs` (`nome_do_topico`, se ainda não existir).
- `crates/olimpic-core/src/motor/atendimento.rs` (`novo_erro` com os campos novos; `registrar_erros`).
- `crates/olimpic-core/src/motor/regencia.rs` (`registrar_no_caderno`).
- `crates/olimpic-core/src/prova/sala.rs` (entrega única dos erros; o simulado aberto, se a sala não o guardar).
- `crates/olimpic-core/src/prova/visao.rs` (linha do caderno no resultado; diagnóstico "pela questão"; `nome_do_topico`).
- `crates/olimpic-core/src/discursiva/visao.rs` (o mesmo no resultado discursivo).
- `crates/olimpic-core/tests/caderno_provas.rs` (novo).

App:
- `crates/olimpic-app/src/interacao.rs` (leva os erros da sala de prova à regência).
- `crates/olimpic-app/src/persistencia.rs` (só o `NovoErro` do teste: `uso: Some(..)`, `..Default::default()`).
- `crates/olimpic-app/tests/caderno_provas.rs` (novo).
- Condicional: `crates/olimpic-app/tests/comum/mod.rs` e `crates/olimpic-app/tests/prova_discursiva.rs` (só extração de
  auxiliar de teste usado pela 2ª vez; nenhuma regra muda).

Nada em `banco/`, `crates/olimpic-core/tests/comum/`, `crates/olimpic-core/tests/banco_*/`, `src/banco/`,
`src/discursiva/{mod.rs,resultado.rs,folha.rs}`, `src/prova/{mod.rs,resultado.rs,tempo.rs,nota.rs}`, `cena.rs`,
`prova.rs` e `prova_discursiva.rs` do app (a linha nova do resultado já é desenhada por quem desenha as linhas).

## Passos

1. **Diagnóstico "não previsto" com a fonte** — arquivos: `src/avaliacao.rs`, `src/prova/visao.rs`,
   `src/discursiva/visao.rs`.
   - `pub enum FonteDoErro { Aula, Questao }` com `pub fn nome(self) -> &'static str` ("aula", "questão");
     `pub fn diagnostico_nao_previsto_por(fonte) -> String` ("Diagnóstico: erro não previsto pela {nome}.
     {PERGUNTA_ERRO_EMERGENTE}") e `pub fn texto_diagnostico_por(erro: Option<&ErroPrevisto>, fonte) -> Vec<String>`;
     `diagnostico_nao_previsto()` e `texto_diagnostico(erro)` passam a delegar com `FonteDoErro::Aula` (as aulas não
     mudam). O resultado objetivo (`item_do_resultado`) e o discursivo usam `FonteDoErro::Questao`.
   - Testes: `nao_previsto_pela_questao` em `avaliacao` (`texto_diagnostico_por(None, Questao)` = `["Diagnóstico: erro
     não previsto pela questão. Em que passo o raciocínio deixou de valer?"]`; com `Some(e)`, igual a
     `texto_diagnostico(Some(e))`); os testes atuais de `avaliacao`, `motor` e `prova::visao` passam sem mudança (sem
     o passo, `nao_previsto_pela_questao` não compila).
   - `grep -rn "não previsto pela" crates/olimpic-core/src --include=*.rs | grep -v "^.*//"` → só a linha do `format!`
     em `avaliacao.rs` (e os testes).

2. **Caderno com origem, ideia e diagnósticos extras** — arquivos: `src/caderno.rs` → `src/caderno/mod.rs`,
   `src/motor/atendimento.rs`, `crates/olimpic-app/src/persistencia.rs`.
   - `git mv crates/olimpic-core/src/caderno.rs crates/olimpic-core/src/caderno/mod.rs` (o histórico segue o arquivo);
     `mod provas; pub use provas::*;` no topo.
   - `#[derive(Default, Serialize, Deserialize)] #[serde(rename_all = "kebab-case")] pub enum Origem { #[default] Aula,
     Simulado, Treino }` com `pub fn fonte(self) -> FonteDoErro` (Aula → Aula; as outras → Questao).
   - `NovoErro` e `EntradaCaderno` ganham `#[serde(default)] origem: Origem`, `#[serde(default)] ideia: Option<String>`,
     `#[serde(default, skip_serializing_if = "Vec::is_empty")] outros_erros: Vec<ErroPrevisto>`; `uso` vira
     `#[serde(default)] uso: Option<UsoPergunta>` (questão de prova não tem uso de aula). `NovoErro` deriva `Default`,
     para as aulas escreverem `..Default::default()` em vez de repetir os campos novos.
   - `registrar_erro`: no erro de novo, atualiza também `outros_erros`, `origem` e `aula_titulo`.
   - `visao`/`item`: diagnóstico com `texto_diagnostico_por(e.erro, e.origem.fonte())`; uma linha `texto_diagnostico_por`
     por erro de `outros_erros`, logo depois; "Ideia-chave: {ideia}" depois da "Solução:" quando há ideia (as páginas de
     aula não mudam nenhuma linha). `ROTULO_NAO_PREVISTO` passa a "Não previsto" (soma aulas e provas). Doc do módulo:
     a chave das questões do banco e as regras de "Decisões de comportamento" que são do caderno.
   - `motor/atendimento.rs::novo_erro`: `uso: Some(p.uso), ..Default::default()`; app `persistencia.rs` (teste): o mesmo.
   - Testes (em `caderno/mod.rs`): `le_caderno_v1_de_antes_das_provas` — o JSON literal que o `main` de hoje grava para
     uma página de aula (`"uso": "ancora"`, sem os campos novos) → `Leitura::Lido` com `origem == Aula`, `ideia == None`,
     `outros_erros` vazio, `uso == Some(Ancora)`; `serde_ida_e_volta` ganha uma página de simulado com dois
     diagnósticos e ideia (ida e volta igual; o JSON tem `"origem":"simulado"` e `"outros_erros"`); a página de aula não
     escreve `outros_erros`; `erro_de_novo_atualiza_origem_titulo_e_diagnosticos` (simulado → treino: `origem`,
     `aula_titulo`, `outros_erros` novos, `ocorrencias` 2); `visao_de_pagina_de_prova` com as linhas exatas (cabeçalho
     "Aluno · Simulado de teste · topico-a · 05/12/2026", "Enunciado: …", "Sua resposta: a) 36 · Resposta certa: a) 12",
     os dois diagnósticos, "Solução: …", "Ideia-chave: …", agenda) e página de prova sem erro previsto dizendo "pela
     questão"; `visao_textos_exatos` (atual) só troca "Não previsto pela aula: 1" por "Não previsto: 1";
     `contagem_por_tipo` conta só o principal (página com `erro` Conceito e `outros_erros` [Execução] conta 1 em Conceito
     e 0 em Execução). Os outros testes atuais passam sem mudança.

3. **Nome do tópico num lugar só** — arquivos: `src/curriculo/mod.rs`, `src/prova/visao.rs` (e `src/discursiva/visao.rs`).
   - Se o `main` (depois da onda 5) ainda tiver o `mapa.topico(..).map_or(id, |t| t.nome)` inline: `pub fn
     nome_do_topico<'a>(&'a self, id: &'a str) -> &'a str` em `MapaValido` (o nome, ou o próprio id se o mapa não o
     tem) e os usos passam a chamá-la. Se a onda 5 já extraiu com outro nome, usar o existente.
   - Teste: `nome_do_topico_ou_o_id` em `curriculo` (um id do mapa mínimo → nome; `"nao-existe"` → `"nao-existe"`).
     `grep -rn "\.topico(&" crates/olimpic-core/src/prova crates/olimpic-core/src/discursiva crates/olimpic-core/src/caderno`
     → nada.

4. **Erros das provas para o caderno** — arquivos: `src/caderno/provas.rs` (novo), `src/ocupacao.rs`.
   - `Ocupacao::primeiro_sentado(&self) -> Option<&Aluno>` (na ordem de `alunos()`).
   - Em `provas.rs`: `pub const ID_DO_BANCO: &str = "banco"`, `pub const ALUNO_SEM_CARTEIRA: &str = "Aluno"`,
     `pub const SO_JUSTIFICATIVA: &str = "só justificativa, no papel"`; `pub fn aluno_da_prova(o: &Ocupacao) -> String`;
     `pub fn titulo_do_treino(estilo: Estilo) -> String` ("Treino — {formato().rotulo}"); `impl Origem { pub fn
     de_modo(m: prova::Modo) -> Origem }`; `pub struct ProvaFeita<'a> { pub aluno: &'a str, pub origem: Origem, pub
     titulo: &'a str }`.
   - `pub fn questoes_para_o_caderno_objetiva(r: &prova::Resultado) -> Vec<usize>` e
     `pub fn questoes_para_o_caderno_discursiva(r: &ResultadoDiscursivo) -> Vec<usize>` (índices, na ordem da prova).
   - `pub fn erros_da_prova_objetiva(r, questoes: &[Questao], feita: &ProvaFeita, mapa: &MapaValido) -> Vec<NovoErro>` e
     `pub fn erros_da_prova_discursiva(r, questoes, feita, mapa) -> Vec<NovoErro>`; os dois montam a página por uma só
     função privada `pagina(q: &Questao, feita, mapa, resposta_dada, resposta_certa, erros: Vec<ErroPrevisto>) ->
     NovoErro` (o único `NovoErro { .. }` fora das aulas).
   - `pub fn texto_do_caderno(n: usize) -> String` (os três textos de "Decisões").
   - Testes (números de `teste_aux::simulado_de_teste`): `objetiva_errada_vai_com_o_erro_da_alternativa` (OBMEP 1ª fase
     de teste: q01 "B", q02 "C", q03 em branco, o resto "A" → índices `[0, 1]`; página 1: chave `("Aluno", "banco",
     "sim-obmep-f1-q01")`, `resposta_dada` "B) 84", `resposta_certa` "A) 48", erro `e-ordem`, `ideia` "A multiplicação é
     feita antes da soma.", `origem` Simulado; página 2 sem erro); `discursiva_com_criterio_nao_cumprido`
     (OBMEP 2ª fase de teste, o cenário de `nota_por_criterios_com_numeros_fixos` da `prova-discursiva`: q1 tudo
     cumprido, q2 `a-conta` não, q3 "36" e `b-prova` pendente, q4 "36" e tudo não, q5 em branco, q6 "12/1" → índices
     `[1, 2, 3]`, cada uma com erro `e-x` e `outros_erros` vazio; `resposta_dada` da q4 "a) 36", da q5 nada porque não
     entra); `aluno_da_prova_e_o_primeiro_sentado` (ninguém → "Aluno"; Clara e Bruno sentados → "Bruno", que vem antes
     na lista); `titulo_e_origem_do_treino` (`Modo::Treino` → `Origem::Treino`; título "Treino — OPM — 6º e 7º anos");
     `texto_do_caderno_0_1_3`. (Que nenhuma aula tem o id `banco` fica no teste de integração do passo 7, que lê a
     pasta `aulas/`.)

5. **A regência recebe os erros** — arquivos: `src/motor/atendimento.rs`, `src/motor/regencia.rs`.
   - `Atendimento::registrar_erros(&mut self, erros: Vec<NovoErro>, hoje: Data) -> usize` (registra cada um com
     `registrar_erro`; liga `caderno_mudou` se a lista não é vazia; devolve quantas) e
     `Regencia::registrar_no_caderno(&mut self, erros, hoje) -> usize` (delega). Doc da regra 7 do atendimento cita as
     provas.
   - Testes: `registrar_erros_liga_o_flag` (2 erros → 2, `tomar_caderno_mudou` true e depois false; lista vazia → 0 e
     flag desligado) e, na regência, `erros_de_prova_contam_no_botao` (`botao_caderno().rotulo` "Caderno de erros (2)").

6. **A sala de prova entrega os erros uma vez e o resultado diz quantos** — arquivos: `src/prova/sala.rs`,
   `src/prova/visao.rs`, `src/discursiva/visao.rs`.
   - `SalaDeProva`: campo `caderno_pendente: bool`, ligado no ponto único em que a sala entra em `Etapa::Resultado`
     (`conferir_fim` e `confirmar`, objetiva e discursiva); se a sala não guardar qual simulado está aberto depois de
     `comecar`, guarda (`aberto: Option<usize>`). `pub fn tomar_erros_para_o_caderno(&mut self, aluno: &str, mapa:
     &MapaValido) -> Vec<NovoErro>`: fora do resultado ou depois da 1ª chamada, vazio; senão monta `ProvaFeita` (título
     da lista aberta, `Origem::de_modo(modo)`) e chama `erros_da_prova_objetiva` ou `_discursiva`.
   - Visões: os dois resultados ganham a linha `texto_do_caderno(questoes_para_o_caderno_*(resultado).len())`, depois
     das linhas do tempo.
   - Testes (em `prova::sala`, com `simulado_de_teste` num banco de teste): `objetiva_entrega_os_erros_uma_vez`
     (2 erradas, entrega e confirma → 2 erros; 2ª chamada → vazio; antes de entregar → vazio);
     `tempo_esgotado_tambem_entrega` (`atualizar` depois do fim → os erros saem); `discursiva_so_depois_de_concluir`
     (entregue, na correção → vazio; concluída → 3 erros, o cenário do passo 4); `sair_sem_concluir_nao_entrega`
     (correção → pedir saída → confirmar: a sala fecha e nada sai); visão: `resultado_diz_quantas_foram_ao_caderno`
     (objetivo "2 questões foram para o caderno de erros."; discursivo "3 questões …"; tudo certo "Nenhuma questão …").

7. **Teste de integração do core** — arquivo: `tests/caderno_provas.rs` (novo; `mod comum;` como
   `tests/prova_discursiva.rs`, sem usar `comum::banco`).
   - `dois_diagnosticos_na_mesma_pagina`: 6 cópias da 2ª questão de `banco_minima_valor()` (ids trocados) como simulado
     `obmep-f2`, com um 2º erro previsto `e-y` (tipo `estrategia`) apontado pelo critério `b-prova` (na mínima crua o
     "36" não é valor de erro previsto, então o `a-resposta` errado não traz erro): q1 "36", `a-conta` e
     `b-prova` não → página com erro `e-x` e `outros_erros` `[e-y]`; q2 tudo certo → fora; q3 em branco, nada marcado →
     fora; q4 "12", `a-conta` cumprido e `b-prova` não → erro `e-y`, `outros_erros` vazio; q5 "7" (errado, sem valor de erro previsto) e
     justificativas cumpridas → erro `None`; q6 tudo certo → fora. **3 páginas** (q1, q4, q5); registradas num
     `CadernoErros` → `visao(..).por_tipo` = `["Conceito: 1", "Estratégia: 1", "Não previsto: 1"]` (com o nome real de
     `TipoErro::nome`).
   - `todo_simulado_embutido_manda_as_erradas`: para cada lista de `catalogo::banco()` com `simulado`: objetiva — marca
     em cada questão a 1ª alternativa que não é a correta, entrega → uma página por questão, cada uma com o erro
     `m.erro_de(letra)`; discursiva — entrega em branco, vê todas as soluções, marca todo critério de justificativa "não
     cumpri", conclui → uma página por questão, com os erros de `erros()` daquela questão. Todas as chaves com
     `ID_DO_BANCO` e ids distintos. (Depois do merge do `banco-opm-1`, que entra antes, cobre os 5 estilos.)
   - `nenhuma_aula_tem_o_id_do_banco`: `aula::aulas_da_pasta(Path::new(catalogo::PASTA_AULAS))` não tem aula de id
     `ID_DO_BANCO` (senão uma página de aula e uma de prova dividiriam a chave).
   - Teste: `cargo test -p olimpic-core --test caderno_provas` → 3 passed.

8. **App: os erros da prova vão para o caderno** — arquivos: `crates/olimpic-app/src/interacao.rs`,
   `crates/olimpic-app/tests/caderno_provas.rs` (novo), condicional `tests/comum/mod.rs`.
   - `EstadoCena::levar_erros_da_prova(&mut self)` (privada): se há sala de prova, `aluno_da_prova(&self.ocupacao)`, o
     mapa (`self.mapa.get_or_insert_with(catalogo::mapa_curricular)`), `sala.tomar_erros_para_o_caderno(..)` e
     `self.regencia.registrar_no_caderno(erros, self.hoje)`. Chamada no fim de `acao_de_prova` (antes de fechar a sala,
     quando a ação fecha) e de `atualizar_prova`. Nenhuma regra no app: só liga core a core.
   - Testes de tela (`egui_kittest`, 1280 × 720, `dia()` como hoje):
     1. `simulado_objetivo_manda_a_errada_ao_caderno`: abre o simulado da OBMEP 1ª fase, marca na q01 a 1ª alternativa
        errada (lida de `lista_embutida("obmep-f1-1")`), entrega e confirma → o resultado mostra "1 questão foi para o
        caderno de erros."; `estado.caderno().entradas()` tem 1 página: aluno "Aluno", `aula_id` "banco",
        `pergunta_id` "obmep-f1-1-q01", `origem` Simulado, erro = o da alternativa; `tomar_caderno_mudou()` true e
        depois false; volta à sala → o botão "Caderno de erros (1)" existe; abre o caderno → há um rótulo com
        "Enunciado: " + o enunciado da q01 e um com "Ideia-chave: ".
     2. `aluno_sentado_assina_a_pagina`: o mesmo partindo de `sentados(&[(IdAluno(2), 1)])` → a página é de "Bruno".
     3. `correcao_discursiva_manda_a_questao_ao_caderno`: abre o simulado da OBMEP 2ª fase, digita na q1 item a um número
        diferente da resposta (o valor do gabarito + 1), entrega, confirma, conclui, confirma → "1 questão foi para o
        caderno de erros." e a página `obmep-f2-1-q1` com `origem` Simulado.
     4. `sair_da_correcao_sem_concluir_nao_grava`: entrega a discursiva, "Voltar à sala" e "Sair sem concluir" →
        caderno vazio e `tomar_caderno_mudou()` false.
   - Se faltar um auxiliar (ex.: abrir a sala de prova com um `EstadoCena` dado, digitar num item) que exista local em
     `tests/prova_discursiva.rs` do app, extrair para `tests/comum/mod.rs` e trocar lá (2º uso).
   - Teste: `cargo test -p olimpic-app --test caderno_provas` → 4 passed; `--test prova_objetiva --test
     prova_discursiva --test interacao_aluno` passam (a linha nova do resultado não quebra os rótulos procurados; se um
     teste da onda 5 contar as linhas do resultado, ele passa a contar a linha nova e o commit diz qual).

## Paralelismo
Roda em paralelo com `banco-opm-1` (onda 6), cada um no seu worktree, os dois criados depois do merge da onda 5 (este,
depois do merge de `prova-discursiva-tela`; o lote pode começar já depois do de `banco-obm-1`). Arquivos disjuntos: esta
feature só toca a seção "Arquivos"; o lote toca `banco/opm-1.json`, `crates/olimpic-core/tests/banco_opm_1/`,
`crates/olimpic-core/tests/comum/banco.rs`, `tests/banco_obmep_f2_1/main.rs` e `tests/banco_obm_1/main.rs`. Esta feature
não edita nada em `crates/olimpic-core/tests/comum/` (só compila o que está lá). No máximo 2 agentes pesados.

## Ordem de merge
feat/banco-opm-1 → feat/caderno-provas

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib caderno::` → passa (os 11 atuais e ≥ 11 novos dos passos 2 e 4).
- [ ] `cargo test -p olimpic-core --lib avaliacao:: curriculo:: motor:: prova:: discursiva::` → passa (os atuais sem
      mudança de regra e os novos dos passos 1, 3, 5 e 6).
- [ ] `cargo test -p olimpic-core --test caderno_provas` → 3 passed; `--test interacao_aluno --test prova_discursiva
      --test prova_objetiva` → passam sem mudança.
- [ ] `cargo test -p olimpic-app --test caderno_provas` → 4 passed; `cargo test -p olimpic-app` → passa inteiro.
- [ ] `grep -rn "NovoErro {" crates --include=*.rs` → só `caderno/provas.rs` (a função `pagina`), `motor/atendimento.rs`
      (`novo_erro`) e testes.
- [ ] `grep -rnE "egui|eframe|web_sys|wasm_bindgen|Instant::now|SystemTime" crates/olimpic-core/src/caderno` → nada.
- [ ] `git log --follow --oneline crates/olimpic-core/src/caderno/mod.rs | tail -1` → o commit que criou `caderno.rs`
      (o `git mv` preservou o histórico).
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos"; nada em `banco/`,
      `crates/olimpic-core/tests/comum/`, `crates/olimpic-core/tests/banco_*/`.
- [ ] `bash scripts/check.sh --quick` passa (o completo, com clippy WASM, `trunk build` e o smoke, roda na etapa 4).
- [ ] Comportamento observável (`bash scripts/app.sh serve`): fazer o simulado da OBMEP 1ª fase errando uma questão →
      o resultado diz "1 questão foi para o caderno de erros."; voltar à sala → "Caderno de erros (1)"; recarregar a
      página → o caderno continua com a página (gravado no navegador).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Caderno v1 guardado no navegador do usuário deixar de ser lido (ilegível → começa vazio) | média | Campos novos com `#[serde(default)]`, `uso` como `Option` lê o valor antigo; teste `le_caderno_v1_de_antes_das_provas` com o JSON literal de hoje |
| Registrar duas vezes a mesma prova (ação e `atualizar` no mesmo quadro) | média | `caderno_pendente` desliga na 1ª `tomar_erros_para_o_caderno`; teste `objetiva_entrega_os_erros_uma_vez` |
| API da onda 5 diferente do plano (nomes de `conferir_fim`, `ProvaAberta`, visões) | média | Executor lê o `main` antes e registra no commit cada nome real; o comportamento pedido não depende do nome |
| Teste de tela da onda 5 que conta as linhas do resultado quebrar com a linha nova | baixa | Passo 8 permite ajustar a contagem, com o motivo no commit |
| Página do caderno de discursiva comprida demais (enunciado + itens + solução inteira) | média | Mesmo painel rolável das aulas; a figura fica fora (item 13 abre a questão pelo id) |
| "Aluno" como dono das páginas quando ninguém está sentado confundir com perfis | baixa | Regra documentada no core; perfis e escolha do aluno são do item 14, que migra as páginas |
| Diagnóstico "pela questão" mudar texto visto nos testes da onda 5 | baixa | Só muda o caso **sem** erro previsto; o passo 1 roda todos os testes de `prova::visao` e do app |

## Ressalvas pendentes afetadas
Nenhuma. (Toca `caderno.rs` e `avaliacao.rs`, mas nenhuma ressalva aberta é desses arquivos; a ressalva `ressalvas-core-1`
D3 é de `voz.rs`.)
