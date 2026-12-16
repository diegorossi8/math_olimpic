# Plano: turma

**Item do roadmap:** 14 — **Turma**: vários alunos sentados (perfis separados), progresso por aluno e visão do professor
ou responsável   **Tipo de entrega:** código (onda 1, `turma-core`) e ui (onda 2, `turma-tela`)   **Data:** 2026-12-14

## Objetivo
Cada aluno da sala (Ana, Bruno, Clara) passa a ter **o seu** progresso na trilha, o seu caderno de erros, o seu histórico
de provas e a sua prontidão. Quem senta recebe a **sua** aula da vez, e a prova fica no nome do aluno escolhido. Na tela
de estudo, uma aba nova, **Turma**, mostra ao professor ou ao responsável um cartão por aluno. Os dados `v1` que já
estão no navegador continuam valendo, sem perda e sem reescrita.

## Estado de hoje (conferido no código)
- Os três guardados **já trazem o nome do aluno em cada registro**: `EntradaCaderno::aluno` (caderno/mod.rs:116),
  `RegistroDeProva::aluno` (historico.rs:58) e `AulaFeita::aluno` (trilha/progresso.rs:22). O que falta é separar as
  **consultas**, que hoje somam todos (regra 8 de trilha/mod.rs:21, decisão 1 de caderno/revisao.rs:9 e decisão 2 de
  prontidao.rs:14).
- A aula é assinada pelo protagonista da sessão (`Regencia::reagir`, regencia.rs:256-262, pelo nome de
  `alunos::aluno`). A prova é assinada por `caderno::aluno_da_prova` (caderno/provas.rs:85): é o primeiro aluno sentado
  ou, se ninguém está sentado, `ALUNO_SEM_CARTEIRA = "Aluno"`. Como o botão de provas só aparece sem aula em andamento,
  **quase toda prova feita até hoje está gravada como "Aluno"**.
- A sessão já cuida da vez quando há mais de um aluno sentado (sessao.rs, regras 2 a 8). Isso não muda.

## Decisão de migração (justificada)
1. **Os formatos e as chaves `v1` ficam como estão.** `olimpic.caderno-de-erros.v1`, `olimpic.historico-de-provas.v1`
   e `olimpic.progresso-da-trilha.v1` não mudam de versão nem de forma, e nada é reescrito ao abrir o app. A migração
   acontece **na leitura**: uma regra única, `alunos::dono_do_registro(nome) -> IdAluno`, diz de quem é cada registro.
   Como nada se reescreve, não há como perder dado, e trocar a regra depois não custa nada.
2. **O registro com o nome de um aluno da lista** (`"Ana"`, `"Bruno"`, `"Clara"`) é desse aluno.
3. **O registro com outro nome** é de **Ana** (`DONO_DOS_REGISTROS_SEM_ALUNO = IdAluno(1)`). Entram aqui o
   `"Aluno"` das provas feitas sem ninguém sentado e o `"Aluno {id}"`, que só aparece como reserva em
   regencia.rs:261. Por que Ana:
   - antes deste item o app era declaradamente de um aluno só (regra 8 da trilha: "um aluno só… separar por perfil é
     do item 14"), então essas provas são do mesmo usuário;
   - Ana é a 1ª da lista e é o aluno em foco ao abrir o app (regra F1 abaixo), então as páginas e provas antigas
     continuam onde o usuário as via;
   - a atribuição vive numa constante: se o usuário preferir outro aluno, muda-se uma linha e nenhum dado se perde.
4. **Daqui em diante nenhuma gravação nova usa "Aluno".** A prova é assinada pelo aluno em foco.
   `ALUNO_SEM_CARTEIRA` fica no código só como a assinatura antiga, documentada e usada nos testes de legado.

## Regras novas (fonte única: `crates/olimpic-core/src/turma.rs`, no `//!`)
- **F1 — Aluno em foco:** é de quem são a trilha, a revisão, a prontidão, o histórico, o caderno da sala e a prova.
  Ao abrir o app, é o 1º de `ALUNOS_INICIAIS` (Ana).
- **F2 — A vez manda:** `ContagemIniciada { aluno }` e `AulaIniciada { aluno }` fazem `aluno` virar o foco. Por isso,
  com a fase da sessão diferente de `Aguardando`, o foco é sempre o protagonista.
- **F3 — Trocar o foco:** só com a sessão em `Aguardando` e só para um aluno de `ALUNOS_INICIAIS`. Fora disso a troca
  é recusada e o seletor mostra os outros alunos desabilitados, com a dica
  `"{nome} está na vez da aula: troque de aluno depois que a aula acabar."`.
- **F4 — A aula de quem senta:** no `ContagemIniciada { aluno }`, a sala passa a dar a aula da vez **desse aluno**
  (`TrilhaDaTurma::aula_da_vez(mapa, aluno)`). Isso vale também quando a vez passa de um aluno a outro. Sem aula em
  andamento, a sala mostra a aula da vez do aluno em foco. A aula de agora continua sem trocar do início da contagem
  até o fim (decisão da onda trilha-tela).
- **F5 — A escolha da aula é por aluno:** escolher uma aula na trilha de Bruno não muda a aula da vez de Ana.
  Concluir uma aula limpa só a escolha do dono da conclusão.

## Fora do escopo
- Cadastrar, renomear ou remover alunos (nomes reais, foto, mais de 3). A turma é a de `ALUNOS_INICIAIS`.
- Senha ou separação de acesso entre a visão do responsável e a do aluno.
- Guardar o aluno em foco entre sessões (ao abrir é sempre Ana).
- Reescrever os guardados `v1` ou criar `v2`. `crates/olimpic-app/src/persistencia.rs` **não muda**.
- Juntar a página antiga `"Aluno"` com uma página nova de Ana para a mesma questão do banco: as duas convivem no
  caderno de Ana, cada uma com a sua agenda.
- Mostrar a fila de espera na lousa e mudar os avisos de sentar ou levantar (os textos de ocupacao.rs e sessao.rs ficam
  como estão).
- Ressalvas pendentes que não sejam a `trilha-core D3`.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Campo `aluno` nos três guardados | caderno/mod.rs:116, historico.rs:58, trilha/progresso.rs:22 | Chave da separação por aluno. Formato intocado |
| `ALUNOS_INICIAIS`, `alunos::aluno` | alunos.rs | A lista da turma e o nome de cada um (fonte única) |
| `Trilha`, `visao`, `prontidao` | trilha/mod.rs, trilha/visao.rs, prontidao.rs | Seguem recebendo `&Trilha`: a trilha de **um** aluno é uma `Trilha` montada por `TrilhaDaTurma::do_aluno` (assinaturas intactas) |
| Texto do resumo e da próxima aula | trilha/visao.rs:96-108 | Extraídos para `pub fn linha_do_resumo(progresso, mapa)` e `pub fn linha_da_proxima(trilha, mapa, titulos)`, usados pela trilha e pelo cartão da Turma |
| Cabeçalho do item do histórico | historico.rs:248 (`item_do_historico`) | Extraído para `pub fn cabecalho_do_registro(r, mapa) -> String` ("08/12/2026 · Simulado 1 · Nota: 14 de 20"), usado pelo histórico e pela linha "Última prova" do cartão |
| `ItemDaBarra::rotulo_acessivel` | trilha/tela.rs:82 | Vira a função livre `pub fn rotulo_acessivel(rotulo, selecionado) -> String`, usada pela barra de abas e pelo seletor de aluno |
| `Sessao::fase`, `EventoSessao` | sessao.rs | Entrada das regras F2 e F3 |
| `Regencia::revisar` por `ChaveCaderno` | regencia.rs:480 | A revisão de um aluno age no caderno da turma pela chave (que traz o nome): a gravação não muda |
| `tela_propria`, `botao`, `desenho_largo`, `rolavel` | crates/olimpic-app/src/prova.rs | Moldura e botões da aba Turma e do seletor |
| Botão "selecionado" com `WidgetInfo::selected` | estudo.rs:58-72 (abas) e simulados.rs:57-62 (`opcao`) | O seletor seria a 3ª cópia: extrair `pub(crate) fn selecionavel(ui, botao: Button, selecionado, rotulo_acessivel) -> Response` em prova.rs e usar nos três lugares |
| `com_trilha_de`, `arrastar`, `sentar_pelo_teclado`, `no_estudo_com` | crates/olimpic-app/tests/comum/mod.rs | Montagem dos testes de tela. `com_trilha_de` ganha a variante `com_trilha_por_aluno(&[(&str, &[&str])])` |
| Laço "aperta A até Concluida" | crates/olimpic-app/tests/trilha_tela.rs:143-150 | Vai ser usado pela 2ª vez: extrair `pub fn concluir_a_aula(h)` para comum/mod.rs |
| `mapa_minimo`, `dia`, `concluida` | trilha/mod.rs:166-189 (e `dia` repetido em caderno/mod.rs:449, caderno/revisao.rs:402, historico.rs:295, motor/atendimento.rs:951) | Movidos para `teste_aux.rs` (resolve trilha-core D3). Os testes novos de turma os usam de lá |

## Passos

### Onda 1 — `turma-core` (só o core; o app compila e se comporta igual, sem tocar em nenhum arquivo do app)

1. **Auxiliares de teste num lugar só (ressalva trilha-core D3).** Mover `mapa_minimo`, `dia` e `concluida` de
   `trilha::apoio` para `crate::teste_aux`, apagar o módulo `apoio` e trocar os `use`. Apagar as cópias locais de
   `fn dia` e importar de `teste_aux`. — arquivos: `crates/olimpic-core/src/teste_aux.rs`,
   `crates/olimpic-core/src/trilha/mod.rs`, `trilha/progresso.rs`, `trilha/tela.rs`, `trilha/visao.rs`, `prontidao.rs`,
   `curriculo/mod.rs`, `caderno/mod.rs`, `caderno/revisao.rs`, `historico.rs`, `motor/atendimento.rs` (nos 7 últimos,
   só o módulo de testes) — teste: os testes existentes desses módulos continuam passando, e
   `grep -rn "fn dia(\|fn mapa_minimo(" crates/olimpic-core/src` devolve só `teste_aux.rs`. Sem o passo há 5 cópias de
   `dia`.

2. **Dono do registro.** Em `alunos.rs`: `pub const DONO_DOS_REGISTROS_SEM_ALUNO: IdAluno = IdAluno(1)`,
   `pub fn dono_do_registro(nome: &str) -> IdAluno` (decisões 2 e 3), `pub fn nome(id) -> &'static str` (o nome da
   lista, com reserva `"Aluno desconhecido"`, o mesmo texto de `Ocupacao::nome`) e o filtro genérico único
   `pub fn do_aluno<T: Clone>(itens: &[T], aluno: IdAluno, nome_de: impl Fn(&T) -> &str) -> Vec<T>`, que preserva a
   ordem. O doc do módulo cita a decisão de migração. — arquivos: `crates/olimpic-core/src/alunos.rs` — testes:
   `dono_do_registro_pelo_nome` ("Ana"→1, "Bruno"→2, "Clara"→3, "Aluno"→1, "Aluno 9"→1, ""→1, "ana"→1) e
   `do_aluno_particiona_sem_perder` (200 nomes sorteados com `Lcg(7)` em {Ana, Bruno, Clara, Aluno, Zé}: a soma dos
   tamanhos nos 3 alunos é 200, cada item cai em exatamente um aluno e a ordem relativa se mantém). Os dois falham
   sem o passo porque as funções não existem.

3. **Visões por aluno dos três guardados**, todas pelo filtro do passo 2:
   `CadernoErros::do_aluno(&self, aluno) -> CadernoErros`, `HistoricoDeProvas::do_aluno(&self, aluno) ->
   HistoricoDeProvas` e `ProgressoDaTrilha::do_aluno(&self, aluno) -> ProgressoDaTrilha`. Nenhuma muda o guardado
   original. — arquivos: `caderno/mod.rs`, `historico.rs`, `trilha/progresso.rs` — testes:
   `caderno::tests::do_aluno_separa_as_paginas` (Ana 2, Bruno 1 e "Aluno" 1 dão Ana 3, Bruno 1 e Clara 0; `vencidas`
   da visão de Bruno conta só a dele; o `para_json` do caderno inteiro é igual antes e depois),
   `historico::tests::do_aluno_separa_as_provas` (mesmo desenho) e
   `progresso::tests::do_aluno_separa_as_aulas` (Ana dominou `aula-a`: o progresso inteiro diz dominada, a visão de
   Bruno diz não dominada e a de Ana diz dominada). Falham sem o passo, porque hoje só há a soma.

4. **`TrilhaDaTurma`** num arquivo novo, `crates/olimpic-core/src/trilha/turma.rs`, com
   `{ progresso: ProgressoDaTrilha, escolhidas: BTreeMap<IdAluno, String>, mudou: bool }` e:
   `nova(progresso)`, `progresso()` (o de todos, para gravar), `do_aluno(aluno) -> Trilha` (o progresso do aluno e a
   escolha dele), `escolher(mapa, aluno, aula_id) -> Result<(), RecusaDaTrilha>` (julga pela trilha do aluno: regra
   F5), `aula_da_vez(mapa, aluno) -> Option<String>`, `registrar(c, hoje)` (grava no progresso de todos e limpa só a
   escolha de `dono_do_registro(&c.aluno)`) e `tomar_mudou()`. Em `trilha/mod.rs`: `pub mod turma;`, reexportar
   `TrilhaDaTurma`, criar `pub(super) fn com_escolhida(self, Option<String>) -> Trilha` e reescrever a regra 8 ("Por
   aluno: cada consulta vale para um aluno; `TrilhaDaTurma` guarda todos e entrega a `Trilha` de cada um, pela regra de
   `alunos::dono_do_registro`"). Atualizar também o `//!` de `trilha/progresso.rs:2`. — arquivos: `trilha/turma.rs`
   (novo), `trilha/mod.rs`, `trilha/progresso.rs` — testes em `trilha/turma.rs` com `mapa_minimo`:
   `cada_aluno_tem_a_sua_aula_da_vez` (Ana dominou a aula de `topico-a`: a dela é `None` e a de Bruno é a de
   `topico-a`), `escolha_e_por_aluno` (escolher para Bruno não muda a de Ana; escolher para Bruno uma aula que só Ana
   liberou é recusada com `Bloqueada`), `registrar_limpa_so_a_escolha_do_dono`,
   `registro_sem_aluno_conta_para_ana` (uma conclusão de "Aluno" domina a aula para Ana e não para Bruno) e
   `mudou_so_ao_registrar`. Falham sem o passo, porque o tipo não existe.

5. **Linhas reaproveitáveis.** Extrair de `trilha/visao.rs` as funções `linha_do_resumo(progresso, mapa) -> String` e
   `linha_da_proxima(trilha, mapa, titulos) -> String`, e de `historico.rs` a `cabecalho_do_registro(r, mapa) ->
   String`. Extrair de `trilha/tela.rs` a função livre `rotulo_acessivel(rotulo, selecionado) -> String`, a que
   `ItemDaBarra::rotulo_acessivel` delega. Nenhum texto muda. — arquivos: `trilha/visao.rs`, `historico.rs`,
   `trilha/tela.rs` — teste: os testes de texto exato que já existem (`trilha/visao.rs`, `historico.rs`,
   `trilha/tela.rs`, `tests/trilha.rs`, `tests/historico.rs`) passam sem nenhuma mudança. É refatoração, então o que
   prova o passo é o reuso no passo 6.

6. **Módulo `turma`** (novo, `crates/olimpic-core/src/turma.rs`, registrado em `lib.rs`). O `//!` traz a decisão de
   migração e as regras F1 a F5. Conteúdo:
   - `pub struct AlunoEmFoco` (`Default` = 1º de `ALUNOS_INICIAIS`) com `id()`, `nome()`,
     `reagir(&mut self, eventos: &[EventoSessao])` (F2),
     `escolher(&mut self, aluno, fase: Fase) -> Result<(), RecusaDoFoco>` (F3; `RecusaDoFoco::AulaEmAndamento { de }`
     e `RecusaDoFoco::AlunoDesconhecido`) e `seletor(&self, fase) -> VisaoSeletor`.
   - `VisaoSeletor { rotulo: ROTULO_SELETOR ("Aluno:"), itens: Vec<ItemDoSeletor { id, nome, selecionado,
     habilitado, rotulo_acessivel }>, dica: Option<String> }`. `rotulo_acessivel` vem de `trilha::tela::rotulo_acessivel`
     ("Ana, selecionada").
   - `pub fn visao_da_turma(mapa, trilha: &TrilhaDaTurma, caderno, historico, titulos, hoje, foco: &AlunoEmFoco,
     fase) -> VisaoTurma`, com `VisaoTurma { titulo: TITULO_TURMA ("Progresso da turma"), cartoes: Vec<CartaoDoAluno> }`
     e `CartaoDoAluno { id, titulo (o nome), linhas, rotulo_botao ("Ver a trilha de Ana"), habilitado (F3) }`. As
     linhas, nesta ordem (fixadas como decisão no `//!`):
     1. `linha_do_resumo` do aluno ("Tópicos dominados: … · Aulas dominadas: …");
     2. `linha_da_proxima` do aluno ("Próxima aula: …" / "Aula escolhida: …" / `TRILHA_CONCLUIDA`);
     3. `"Caderno de erros: {a} ativa(s) · {v} para revisar hoje"`;
     4. `"Provas feitas: {s} simulado(s) e {t} treino(s)"`;
     5. `"Última prova: " + cabecalho_do_registro(última)`, ou `"Última prova: nenhuma ainda."`;
     6. `"Última atividade: {dd/mm/aaaa}"`, a maior data entre `AulaFeita::ultima_em`, `RegistroDeProva::data` e
        `EntradaCaderno::base_agenda` do aluno; sem nenhuma, `"Última atividade: nenhuma ainda."`.
   — arquivos: `crates/olimpic-core/src/turma.rs` (novo), `crates/olimpic-core/src/lib.rs` — testes (unitários, em
   turma.rs): `foco_comeca_em_ana`, `contagem_e_aula_puxam_o_foco` (ContagemIniciada{Bruno} dá Bruno,
   AulaIniciada{Clara} dá Clara, ContagemCancelada não muda), `trocar_so_em_aguardando` (em `Contagem` a troca é
   recusada com `AulaEmAndamento { de: Bruno }` e o foco fica; `IdAluno(9)` é recusado), `seletor_textos_exatos`
   (3 itens; em `Aguardando` todos habilitados e `dica` `None`; em `Contagem` de Bruno só Bruno habilitado e a dica
   exata) e `visao_da_turma_textos_exatos` (com `mapa_minimo`: Ana dominou a aula, tem 1 página vencida e 1 simulado;
   Bruno não tem nada; uma página "Aluno" conta para Ana; as 6 linhas de cada cartão comparadas como texto inteiro).
   Falham sem o passo, porque o módulo não existe.

7. **Teste de integração da migração** (o aceite principal da onda): `crates/olimpic-core/tests/turma.rs`, com três
   textos `v1` escritos à mão no teste. O caderno tem páginas de Ana, Bruno e "Aluno"; o histórico, provas de "Aluno"
   e Bruno; o progresso, aulas de Ana e Clara. Os textos seguem o formato que os testes de hoje já fixam
   (`CADERNO_V1_ANTIGO`, caderno/mod.rs:769; historico.rs:399; trilha/progresso.rs:296). — arquivos:
   `crates/olimpic-core/tests/turma.rs` (novo) — testes:
   - `v1_le_sem_perda`: `ler_guardado` dá `Leitura::Lido`, e `para_json` do lido é igual a `para_json` de uma segunda
     leitura do mesmo texto (ida e volta estável). Os nomes gravados não mudam: "Aluno" continua "Aluno".
   - `v1_se_reparte_entre_os_alunos`: para cada guardado, a soma de `do_aluno` nos 3 alunos dá o total. As provas
     "Aluno" aparecem em `do_aluno(Ana)`, e a aula de Clara só em `TrilhaDaTurma::do_aluno(Clara)`.
   - `chaves_e_versao_iguais`: `CHAVE_CADERNO`, `CHAVE_HISTORICO` e `CHAVE_PROGRESSO` seguem com `.v1`, e as três
     `VERSAO_*` seguem em 1.

   Falha sem os passos 2 a 4, porque `do_aluno` e `TrilhaDaTurma` não existem.

8. **Fechar a onda:** `bash scripts/check.sh --quick` passa e se faz um commit
   `feat(turma-core): perfis por aluno no core, aluno em foco e visão da turma`. Conferir que o diff não tem nenhum
   arquivo em `crates/olimpic-app/`.

### Onda 2 — `turma-tela` (app, mais a cola do core que muda assinaturas usadas pelo app)

9. **Tela de estudo por aluno, no core.** Em `trilha/tela.rs`:
   - `ContextoDoEstudo` ganha `aluno: IdAluno`, e `trilha: &Trilha` vira `&TrilhaDaTurma` em `escolher_aula`
     (que passa a receber `aluno`), `abrir_aba` e `visao`.
   - A tela usa só os dados do aluno: `TrilhaDaTurma::do_aluno(ctx.aluno)` para a Trilha e a Prontidão, e
     `caderno.do_aluno` e `historico.do_aluno` para a Revisão, o rótulo "Revisão (n)" e a Prontidão.
   - Nova `Aba::Turma`, a 4ª em `Aba::TODAS`, com rótulo `"Turma"`. Nova variante `ConteudoDoEstudo::Turma(VisaoTurma)`,
     calculada ao abrir a aba, como a Prontidão.
   - `pub fn reabrir(&mut self, trilha, mapa, titulos, ctx)` remonta a aba aberta para o aluno novo.
   - `DICA_ESTUDO` passa a ser "A trilha das aulas, a revisão do caderno de erros, a prontidão por prova e o progresso
     da turma.".

   Atualizar os docs da decisão 1 de `caderno/revisao.rs` ("as páginas do aluno em foco") e da decisão 2 de
   `prontidao.rs` ("só os registros do aluno em foco"). — arquivos: `trilha/tela.rs`, `caderno/revisao.rs` (só doc),
   `prontidao.rs` (só doc) — testes em `trilha/tela.rs`: `revisao_e_prontidao_so_do_aluno` (caderno com 2 páginas
   vencidas de Ana e 1 de Bruno: com `aluno = Bruno` o rótulo é "Revisão (1)" e a fila tem 1 página),
   `abas_com_turma` (4 itens, nesta ordem: Trilha, Revisão (n), Prontidão, Turma), `reabrir_troca_a_fila` e
   `escolher_aula_e_por_aluno`. Falham sem o passo, porque hoje a tela soma todos e não tem a aba Turma.

10. **A prova e o caderno da sala no nome do aluno em foco, no core.**
    - Apagar `caderno::aluno_da_prova` e o teste dele, e reescrever o item "Quem assina" do `//!` de
      `caderno/provas.rs`: "o aluno em foco (`turma::AlunoEmFoco`); `ALUNO_SEM_CARTEIRA` é a assinatura antiga, de
      antes do item 14".
    - Criar `SalaDeProva::aceita_trocar_aluno(&self) -> bool` (só na etapa `Escolha`).
    - `Regencia::botao_caderno(&self, aluno: IdAluno)` passa a contar `caderno.do_aluno(aluno).quantidade_ativas()`.

    — arquivos: `caderno/provas.rs`, `prova/sala.rs`, `motor/regencia.rs` — testes:
    `regencia::tests::botao_do_caderno_conta_so_o_aluno` ("Caderno de erros (2)" para Ana e "(1)" para Bruno; o teste
    `erros_de_prova_contam_no_botao` passa a usar `IdAluno(1)` e segue verde porque "Aluno" é de Ana) e
    `sala::tests::troca_de_aluno_so_na_escolha`. Falham sem o passo.

11. **Estado da cena com o aluno em foco** (`crates/olimpic-app/src/interacao.rs`):
    - campos `foco: AlunoEmFoco` e `trilha: TrilhaDaTurma` (no lugar de `Trilha`). `com_trilha(progresso)` mantém a
      assinatura, e `progresso()` devolve o de todos, então a gravação em lib.rs não muda;
    - um único `fn reagir_a_sessao(&mut self, eventos: &[EventoSessao])`, chamado de `aplicar` e de `avancar` (hoje os
      dois chamam `regencia.reagir`: é a 2ª ocorrência, então extrair). Para cada evento, na ordem:
      `regencia.reagir(slice::from_ref(e))`, depois `foco.reagir`, e, se o evento é `ContagemIniciada`, dar a aula da
      vez desse aluno (F4; só sem motor);
    - `dar_a_aula_da_vez` usa `trilha.aula_da_vez(mapa, foco.id())`;
    - prova: `tomar_conclusao(foco.nome(), …)` no lugar de `aluno_da_prova`, e `AbrirHistorico` com
      `historico.do_aluno(foco.id())`;
    - novas ações `AcaoEstudo::EscolherAluno(IdAluno)` (o seletor: `foco.escolher(id, sessao.fase())`, depois
      `tela.reabrir` e `dar_a_aula_da_vez`), `AcaoEstudo::VerAluno(IdAluno)` (o botão do cartão: o mesmo e mais
      `abrir_aba(Aba::Trilha)`) e `AcaoProva::EscolherAluno(IdAluno)` (só se `sala.aceita_trocar_aluno()`);
    - `pub fn foco(&self) -> &AlunoEmFoco`, `pub(crate) fn visao_do_seletor(&self) -> VisaoSeletor` e
      `pub(crate) fn botao_caderno(&self) -> Botao`, que repassa `foco.id()`;
    - `ContextoDoEstudo { aluno: foco.id(), … }` nos dois lugares em que é montado (`acao_de_estudo` e
      `visao_do_estudo`): extrair `fn contexto_do_estudo(&self, banco) -> ContextoDoEstudo`.

    — arquivos: `crates/olimpic-app/src/interacao.rs` — testes: os do passo 14.

12. **Desenho.**
    - Novo `crates/olimpic-app/src/turma.rs` com `pub(crate) fn seletor(ui, v: &VisaoSeletor, t: Tamanhos) ->
      Option<IdAluno>`, que desenha uma linha horizontal "Aluno:" com um botão por aluno via `selecionavel`, e a dica
      se houver. Também traz `pub(crate) fn turma(ui, v: &VisaoTurma, t, acoes)`, que desenha um bloco por cartão:
      título em negrito, linhas e botão "Ver a trilha de X" (desabilitado quando `!habilitado`).
    - `prova.rs`: criar `selecionavel`.
    - `estudo.rs`: o seletor fica fixo no alto, entre "Voltar à sala" e a barra de abas, e a barra passa a usar
      `selecionavel`. O ramo `ConteudoDoEstudo::Turma` chama `turma::turma`, e o `//!` ganha a aba Turma.
    - `simulados.rs`: na `escolha`, o seletor vem logo depois dos botões de saída (antes da rolagem), e `opcao` passa
      a usar `selecionavel`.
    - `prova.rs::desenhar`: passa `estado.visao_do_seletor()` à `escolha`.
    - `painel.rs`: o caderno da sala com `caderno::visao(&caderno.do_aluno(estado.foco().id()), hoje)`.
    - `cena.rs`: o botão do caderno com `estado.botao_caderno()`.
    - `lib.rs`: `mod turma;` e o doc de `OlimpicApp` (os guardados são da turma inteira).

    — arquivos: `crates/olimpic-app/src/turma.rs` (novo), `prova.rs`, `estudo.rs`, `simulados.rs`, `painel.rs`,
    `cena.rs`, `lib.rs` — testes: os do passo 14. O teste já existente de rótulos que cabem (`cena.rs`,
    `rotulos_dos_botoes_cabem_sem_truncar`) segue verde: o rótulo do caderno mantém o mesmo formato.

13. **Auxiliares dos testes do app.** Em `tests/comum/mod.rs`:
    - `com_trilha_por_aluno(&[("Ana", &[...]), ("Bruno", &[...])]) -> EstadoCena`, do qual `com_trilha_de` passa a ser
      o caso só com Ana;
    - `concluir_a_aula(h)`, extraído de trilha_tela.rs:143-150 (que passa a usá-lo);
    - `sentar(h, aluno, carteira)`, por arraste, com `arrastar` e `aluno_rect`;
    - `escolher_aluno(h, nome)`, que clica no botão do seletor.

    Ajustar os testes que leem a assinatura "Aluno" das provas feitas sem ninguém sentado (`caderno_provas.rs`,
    `simulados_e_historico.rs`): agora a assinatura é "Ana". **Só a troca do nome esperado**, explicada no commit.
    — arquivos: `crates/olimpic-app/tests/comum/mod.rs`, `tests/trilha_tela.rs`, `tests/caderno_provas.rs`,
    `tests/simulados_e_historico.rs`, e `tests/revisao_prontidao.rs` e `tests/interacao_aluno.rs` só se o compilador
    ou o nome assinado exigir (troca mecânica, listada no commit).

14. **Testes de tela da turma** (novo `crates/olimpic-app/tests/turma.rs`, egui_kittest, 1280×720 salvo indicação). Os
    textos esperados são lidos do core (`turma::visao_da_turma`, `trilha::visao`); só os números do mapa real são
    digitados:
    - `aba_turma_mostra_um_cartao_por_aluno`: Ana com `calculo-esperto` e `estimativa-e-limites` dominadas, Bruno e
      Clara sem nada. A aba "Turma" mostra os 3 títulos, e o cartão de Ana tem
      "Tópicos dominados: 2 de 36 · Aulas dominadas: 2 de 50"; o de Bruno,
      "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50".
    - `seletor_troca_a_trilha_e_a_aula_da_sala`: mesma montagem. Clicar "Bruno" faz o resumo da Trilha mostrar
      "… 0 de 36 · … 0 de 50" e `regencia().aula_id() == "calculo-esperto"`. Voltar para "Ana" faz o resumo mostrar
      "2 de 36" e o `aula_id` ser `TrilhaDaTurma::aula_da_vez(mapa, Ana)`, diferente de `calculo-esperto`.
    - `quem_senta_tem_a_sua_aula`: com o foco em Ana, Bruno senta por arraste. O foco vira Bruno, a lousa mostra
      "Bruno, a aula começa em" e `aula_id == "calculo-esperto"`.
    - `a_vez_passa_e_a_aula_troca`: Ana senta (`T0`), Bruno senta e em `T0+5` a aula é a de Ana. Ana levanta (L), e a
      contagem passa para Bruno: o foco é Bruno e `aula_id` é a aula da vez de Bruno.
    - `conclusao_vai_para_quem_teve_a_aula`: Bruno senta e conclui (`concluir_a_aula`). O progresso ganha uma
      `AulaFeita` com `aluno == "Bruno"`, e a visão da trilha de Ana segue com as mesmas contagens.
    - `na_contagem_o_seletor_trava`: Ana senta e, durante a contagem, abre a trilha. O botão "Bruno" está desabilitado
      e a dica é "Ana está na vez da aula: troque de aluno depois que a aula acabar.".
    - `prova_fica_no_nome_do_escolhido`: na sala de prova, clicar "Clara" no seletor e fazer um simulado com uma
      errada (`abrir_simulado`, `primeira_errada`). O caderno ganha uma página com `aluno == "Clara"` e o histórico um
      registro de Clara; o botão do caderno mostra "(1)" com Clara em foco e "(0)" com Ana.
    - `legado_aluno_aparece_para_ana`: um `ArmazemEmMemoria` com um caderno `v1` de 2 páginas vencidas assinadas
      "Aluno" (`caderno_com_vencidas` com o nome trocado) é lido por `persistencia::carregar`. Com Ana em foco a aba
      mostra "Revisão (2)"; com Bruno, "Revisão (0)". Depois de um quadro sem mudança, `tomar_caderno_mudou()` é
      `false`, ou seja, nada foi regravado.
    - `turma_cabe_na_menor_tela` (320×360): a folha contém o seletor e o 3º cartão, rolado até ele.

    Todos falham sem os passos 9 a 13: sem aba, sem seletor, e a aula e a prova não dependem de quem está em foco.

15. **Fechar a onda:** `bash scripts/check.sh --quick` passa e se faz um commit
    `feat(turma-tela): seletor de aluno, aba Turma e aula/prova por aluno`.

## Paralelismo
**Sequencial.** A onda 2 usa as APIs da onda 1 (`AlunoEmFoco`, `TrilhaDaTurma`, `do_aluno`, `visao_da_turma`). Dentro
de cada onda os arquivos se cruzam:
- na onda 1, o passo 1 mexe nos módulos de teste de `caderno/mod.rs`, `historico.rs` e `trilha/*`, que os passos 3 a 5
  também mudam;
- na onda 2, todas as mudanças do app passam por `interacao.rs`.

Nenhuma divisão dá listas de arquivos disjuntas, então fica **um executor por vez** (dentro do limite de 2 agentes
pesados).

Arquivos de cada onda:
- `turma-core`: `crates/olimpic-core/src/{alunos.rs, turma.rs (novo), lib.rs, teste_aux.rs, historico.rs, prontidao.rs,
  curriculo/mod.rs, caderno/mod.rs, caderno/revisao.rs, motor/atendimento.rs, trilha/mod.rs, trilha/turma.rs (novo),
  trilha/progresso.rs, trilha/visao.rs, trilha/tela.rs}` e `crates/olimpic-core/tests/turma.rs` (novo).
- `turma-tela`: `crates/olimpic-core/src/{trilha/tela.rs, caderno/provas.rs, caderno/revisao.rs, prontidao.rs,
  prova/sala.rs, motor/regencia.rs}`, `crates/olimpic-app/src/{interacao.rs, turma.rs (novo), estudo.rs, prova.rs,
  simulados.rs, painel.rs, cena.rs, lib.rs}`, `crates/olimpic-app/tests/{turma.rs (novo), comum/mod.rs,
  trilha_tela.rs, caderno_provas.rs, simulados_e_historico.rs}` e, só por troca mecânica, `revisao_prontidao.rs` e
  `interacao_aluno.rs`.

## Ordem de merge
feat/turma-core → feat/turma-tela

O worktree `turma-tela` é criado **depois** do merge de `turma-core` no `main`.

## Aceite verificável
Antes de rodar cargo à mão, rodar `source scripts/cargo-env.sh`.
- [ ] Onda 1: `cargo test -p olimpic-core --lib alunos::` → passa, incluindo `dono_do_registro_pelo_nome` e
      `do_aluno_particiona_sem_perder`.
- [ ] Onda 1: `cargo test -p olimpic-core --lib turma` → passam os 5 testes de `trilha::turma` e os 5 de `turma`.
- [ ] Onda 1: `cargo test -p olimpic-core --test turma` → 3 testes passam (`v1_le_sem_perda`,
      `v1_se_reparte_entre_os_alunos`, `chaves_e_versao_iguais`).
- [ ] Onda 1: `grep -rn "fn dia(\|fn mapa_minimo(" crates/olimpic-core/src` → só linhas de `teste_aux.rs` (2 linhas).
- [ ] Onda 1: `git diff main --stat -- crates/olimpic-app` → vazio.
- [ ] Onda 2: `cargo test -p olimpic-app --test turma` → 9 testes passam.
- [ ] Onda 2: `cargo test -p olimpic-app --test trilha_tela --test revisao_prontidao --test caderno_provas --test
      simulados_e_historico` → todos passam.
- [ ] Onda 2: `grep -rn "aluno_da_prova" crates/` → nada.
- [ ] As duas ondas: `git diff main --stat -- crates/olimpic-app/src/persistencia.rs` → vazio (chaves e formato `v1`
      intocados), e o teste `persistencia::tests::chave_versionada` passa sem mudança.
- [ ] `bash scripts/check.sh` passa em cada worktree (`scripts/wt.sh gate turma-core`, depois `scripts/wt.sh gate
      turma-tela`), o que inclui o clippy WASM, o `trunk build` e o smoke headless.
- [ ] Observável no navegador (`bash scripts/app.sh serve`):
  - a "Trilha de estudo" mostra "Aluno: Ana Bruno Clara" e a aba "Turma" com 3 cartões;
  - ao trocar para Bruno, a trilha volta a "0 de 36 · 0 de 50";
  - quando Bruno senta, a lousa diz "Bruno, a aula começa em".

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O usuário alternou avatares quando o app era de "um aluno só", e agora o progresso aparece repartido | média | Nada se perde: a aba Turma mostra onde está cada registro. Informar ao usuário no fim (não bloqueia) |
| A página antiga "Aluno" e uma nova de Ana para a mesma questão do banco convivem | média | Documentado em Fora do escopo. As duas são revisáveis e cada uma sai sozinha depois de 3 acertos |
| `do_aluno` clona dados a cada quadro na tela de estudo | baixa | Os volumes são pequenos (no máximo 150 aulas feitas e algumas centenas de páginas). A Prontidão e a Turma são calculadas ao abrir a aba, como hoje |
| A ordem dos eventos num mesmo lote (`AulaEncerrada` de Ana seguido de `ContagemIniciada` de Bruno) define a aula errada | média | `reagir_a_sessao` trata evento a evento e na ordem: o teste `a_vez_passa_e_a_aula_troca` cobre isso |
| O seletor na menor tela empurra o conteúdo para fora | baixa | É uma linha `horizontal_wrapped` fixa no alto, e o teste `turma_cabe_na_menor_tela` cobre isso |
| A troca de assinatura em `trilha/tela.rs` e `Regencia::botao_caderno` quebra muitos testes | média | Ficam na onda 2, junto com o app. A onda 1 é só aditiva e não toca no app (aceite com o `git diff` vazio) |
| O executor reescreve os guardados para "migrar" | baixa | Proibido em Fora do escopo. O aceite exige `persistencia.rs` intocado e `tomar_caderno_mudou() == false` no teste de legado |

## Ressalvas pendentes afetadas
- **trilha-core D3** (minor): é **resolvida** no passo 1, porque `mapa_minimo`, `dia` e `concluida` vão para
  `teste_aux.rs`. Sem isso o plano criaria a 6ª cópia.
- Nenhuma outra é resolvida ou piorada.
