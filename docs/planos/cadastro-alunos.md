# Plano: cadastro-alunos

**Item do roadmap:** 16 — **Cadastro de alunos**: criar, renomear e remover alunos com nomes reais (no lugar dos 3
fixos), com avatar na sala e progresso preservado   **Tipo de entrega:** código (onda 1, `cadastro-core`) e ui
(onda 2, `cadastro-tela`)   **Data:** 2026-12-14

## Objetivo
O usuário monta a turma real: na aba **Turma** da tela de estudo ele adiciona alunos (até 8), renomeia e remove alunos
(a remoção pede confirmação). Cada aluno aparece na sala com avatar próprio, com cor e nome, e pode sentar. Renomear não
perde nada, porque o progresso segue um **id estável** e não o nome. Os guardados `v1` que já existem continuam valendo,
sem reescrita.

## Estado de hoje (conferido no código)
- A turma é a constante `ALUNOS_INICIAIS: [Aluno; 3]` (alunos.rs:38), e `Aluno { id, nome: &'static str, camiseta }` é
  `Copy`. Quem lê a lista fixa: `alunos::aluno`/`alunos::nome` (alunos.rs:56, 79), `Ocupacao::default` (ocupacao.rs:70),
  `turma.rs` (foco, seletor, `visao_da_turma`), `Regencia::reagir` (regencia.rs:260, que assina a aula pelo nome),
  `tema.rs:248` e os testes (`tests/comum/mod.rs:33-35`, `contagem_inicio.rs:217`, `sentar_alunos.rs:23`).
- Os três guardados `v1` gravam **só o nome** em cada registro: `EntradaCaderno::aluno` (caderno/mod.rs:117),
  `RegistroDeProva::aluno` (historico.rs:59) e `AulaFeita::aluno` (trilha/progresso.rs:24). O dono vem de
  `alunos::dono_do_registro(nome)`. Com o nome como chave, renomear "Ana" para "Marina" faria o progresso de Ana ir para
  o dono padrão, e um aluno novo chamado "Bruno" herdaria o progresso do Bruno antigo.
- As buscas de "o mesmo registro" também comparam o nome: `ProgressoDaTrilha::registrar` (progresso.rs:94) e
  `EntradaCaderno::tem_chave` (caderno/mod.rs:181).
- As telas mostram o nome gravado: o cabeçalho da página do caderno (caderno/mod.rs:408) e a linha "Aluno: {nome}" do
  histórico (historico.rs:272).
- A convenção dos guardados já é "**campo novo entra com `#[serde(default)]`, sem mudar a versão**" (caderno/mod.rs:9,
  historico.rs:13). `ler_versionado` (guardado.rs) não usa `deny_unknown_fields`.
- A área de espera divide os avatares numa **fila só** (`LayoutSala::vaga_espera`, sala.rs:349). Com 8 alunos em
  1280×720, cada avatar teria ~32 px de altura.
- `Fase::Aguardando` vale **se e somente se ninguém está sentado** (regra 5 de sessao.rs).

## Decisões de projeto (justificadas)
1. **Id estável gravado no registro, sem migração.** Os três registros e os portadores que os criam (`NovoErro`,
   `AulaConcluida`, `ProvaFeita`, `RegistroAula`, `ChaveCaderno`) ganham `aluno_id: Option<IdAluno>`, com
   `#[serde(default, skip_serializing_if = "Option::is_none")]`. O campo `aluno` (o nome do dia) continua sendo gravado.
   A chave e a versão `v1` ficam iguais, e nada é reescrito ao abrir o app. Uma página antiga, sem id, volta ao JSON
   **sem** a chave `aluno_id`.
2. **Regras da assinatura (fonte única: `//!` de `alunos.rs`)**:
   - **R1:** todo registro novo leva `aluno_id = Some(id)` e o nome de hoje.
   - **R2:** um registro sem `aluno_id` (os `v1` de hoje) é do aluno **padrão** de mesmo nome, por uma tabela
     **congelada**: Ana → 1, Bruno → 2, Clara → 3. Qualquer outro nome ("Aluno", "Aluno 9", "") é de Ana (1,
     `DONO_DOS_REGISTROS_SEM_ALUNO`). A tabela não olha os nomes atuais do cadastro. Assim, renomear Bruno para "Beto"
     mantém os registros antigos de "Bruno" com o id 2, e um aluno novo chamado "Bruno" (id 4) não os herda.
   - **R3:** há **uma página por aluno e questão** e **uma `AulaFeita` por aluno e aula**. Para achar o registro
     existente, a busca compara o **dono** (`mesmo_dono`) e não o nome, e o registro achado **mantém a assinatura** que
     já tinha. Por isso a chave exata de uma página (`ChaveCaderno`, que agora inclui `aluno_id`) nunca muda, e a revisão
     segue achando a página por igualdade exata.
   - **R4:** a tela mostra o **nome de hoje** (o do cadastro) e não o nome gravado.
3. **Ids nunca voltam.** O cadastro guarda `proximo_id`, que só cresce. Ao carregar, `proximo_id` sobe até passar do
   maior `aluno_id` de qualquer registro guardado (`Cadastro::reservar_ids`). Isso vale também se o cadastro estiver
   ilegível: um aluno novo nunca herda registros de um id antigo.
4. **Remover não apaga registros.** O aluno sai da lista ativa e vai para `removidos` (id, nome e cor). Os registros
   dele ficam guardados e deixam de aparecer. Ver **DECISÃO DO USUÁRIO 2**.
5. **Editar a turma só com a sessão em `Aguardando`**, ou seja, com todos de pé. Remover nunca encontra aluno sentado,
   e renomear nunca acontece no meio de uma aula.

## DECISÕES DO USUÁRIO (o plano segue a recomendação se o usuário não disser outra coisa)
1. **Limite da turma.** Recomendado: **8 alunos** (`MAX_ALUNOS = 8`). As 24 carteiras comportariam 24, mas o
   limite real é a área de espera. Com 8 alunos e as vagas em grade (passo 4), o avatar tem ≥ 40 px de altura em todas
   as resoluções de referência (~44,6 px em 1280×720). Mais que isso fica ilegível. O mínimo é **1** aluno.
2. **O que acontece com os registros de um aluno removido.** Recomendado: **ficam guardados e escondidos** (a
   confirmação diz isso, com as contagens), sem nada irreversível. A alternativa é apagá-los de vez, reescrevendo os
   três guardados `v1`. Restaurar um aluno removido fica fora do escopo, mas os dados permitem fazer isso depois.
3. **Primeiro uso.** Recomendado: **manter Ana, Bruno e Clara** (ids 1 a 3) como turma padrão quando não há cadastro
   guardado. Os registros antigos já pertencem a esses ids, então renomear "Ana" para o nome real do aluno mantém todo o
   progresso dele. A alternativa é começar com 1 aluno (Ana); Bruno e Clara ficariam de fora, com os registros
   escondidos.

## Fora do escopo
- Restaurar um aluno removido ou apagar de vez os registros dele (o formato guarda `removidos` para isso ser possível
  depois).
- Foto, avatar escolhido pelo usuário, troca manual da cor ou reordenação da lista. A cor é dada pela regra C4.
- Senha ou perfis com acesso separado. Guardar o aluno em foco entre sessões (ao abrir, o foco segue no 1º da lista).
- Reescrever ou "canonizar" os registros `v1` (trocar o nome gravado, preencher `aluno_id` nos antigos) e criar `v2`.
- Juntar as páginas antigas duplicadas ("Aluno" e "Ana" na mesma questão), que o item 14 aceitou. Pela R3 a primeira
  recebe os erros novos, e as duas continuam revisáveis.
- Mudar `crates/olimpic-core/src/voz.rs`, `curriculo/validar.rs`, `crates/olimpic-app/src/rascunho.rs`,
  `crates/olimpic-app/tests/quadro_rascunho.rs`, `crates/olimpic-core/tests/comum/aulas.rs`, `tests/aulas_*`,
  `tests/aula_piloto.rs`, `tests/curriculo.rs` e `tests/banco_*` (são do item 15, `ressalvas-finais`, que roda em
  paralelo).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `dono_do_registro`, `do_aluno`, `DONO_DOS_REGISTROS_SEM_ALUNO` | alunos.rs:62-89 | Continuam como a regra única. `dono_do_registro` passa a receber `(Option<IdAluno>, &str)`, e `do_aluno` lê a assinatura pelo trait `Assinado` |
| `CadernoErros::do_aluno`, `HistoricoDeProvas::do_aluno`, `ProgressoDaTrilha::do_aluno` | caderno/mod.rs:241, historico.rs:217, progresso.rs:73 | Assinatura `(aluno: IdAluno)` intacta. Só o filtro interno muda |
| `ler_versionado`, `Leitura` | guardado.rs | Leitura do cadastro, com a mesma regra 9 (o ilegível nunca se apaga) |
| `ler`, `gravar`, `Ilegivel`, `ArmazemEmMemoria` | crates/olimpic-app/src/persistencia.rs | A 4ª chave (cadastro) entra pelas mesmas funções genéricas |
| `Mudou`, `Guardados`, `persistir` | crates/olimpic-app/src/lib.rs | Ganham o campo `cadastro` |
| `Ocupacao::com_alunos` (com a remoção de ids repetidos) | ocupacao.rs:76 | Base de `Ocupacao::atualizar_alunos` |
| `AlunoEmFoco`, `VisaoSeletor`, `visao_da_turma`, `CartaoDoAluno` | turma.rs | Recebem a lista do cadastro no lugar da constante. O cartão ganha os botões do cadastro |
| `ContextoDoEstudo`, `TelaDeEstudo::reabrir` | trilha/tela.rs:112, 252 | O contexto ganha `alunos` e `edicao`. `reabrir` remonta a aba Turma depois de cada mudança |
| `rotulo_acessivel` | trilha/tela.rs | Rótulos acessíveis do seletor (já usam) |
| `campo_numerico` + botão de `campo_com_responder` | crates/olimpic-app/src/painel.rs:152-205 | O campo do nome seria a 2ª linha "campo + botão": extrair `campo_com_botao` e fazer `campo_com_responder` delegar a ele |
| `botao`, `botao_se`, `selecionavel`, `Tamanhos` | crates/olimpic-app/src/prova.rs | Botões do cadastro (habilitados ou não) |
| `texto`, `tema::ERRADA` | painel.rs, tema.rs | Linhas e mensagem de erro do nome |
| `entrada_da_revisao` (buffer do campo em `EstadoCena`) | interacao.rs | Mesmo padrão para `nome_digitado` |
| `com_trilha_por_aluno`, `sentar`, `escolher_aluno`, `abrir_estudo`, `digitar`, `campos`, `clicar_rolando`, `desabilitado`, `arrastar` | crates/olimpic-app/tests/comum/mod.rs | Montagem dos testes de tela novos |
| `Lcg` | sorteio.rs / teste_aux.rs | Teste de partição com ids sorteados |

## Passos

### Onda 1 — `cadastro-core` (core inteiro; no app, só ajuste mecânico para compilar, sem comportamento novo)
Quando um passo muda uma assinatura, ele inclui o ajuste dos chamadores listados. A onda deve compilar e passar
`cargo test -p olimpic-core` ao fim de cada passo.

1. **Aluno dinâmico e paleta** (`crates/olimpic-core/src/alunos.rs`):
   - `Aluno { id: IdAluno, nome: String, cor: u8 }` com `#[derive(Debug, Clone, PartialEq, Eq)]` (deixa de ser `Copy`),
     `fn camiseta(&self) -> Rgb` (`PALETA_CAMISETAS[cor]`) e `inicial()`.
   - `pub const MAX_ALUNOS: usize = 8` e `pub const PALETA_CAMISETAS: [Rgb; MAX_ALUNOS]`, nesta ordem: `6A3FA0`, `9C4A1A`,
     `0F6670` (as cores de hoje de Ana, Bruno e Clara), `1F4E9C`, `2E6B2E`, `A0234A`, `6B5A00` e `3D4F5C`. Todas têm
     contraste ≥ 6 com o branco.
   - `pub const PADRAO: [(IdAluno, &str); 3] = [(IdAluno(1), "Ana"), (IdAluno(2), "Bruno"), (IdAluno(3), "Clara")]`
     e `pub fn alunos_padrao() -> Vec<Aluno>` (cor = índice). `pub const ID_ANA`, `ID_BRUNO`, `ID_CLARA` para os testes
     em contexto `const`.
   - `pub fn nome_em(alunos: &[Aluno], id) -> &str`, que devolve `NOME_DESCONHECIDO` se o id não existe, e
     `Ocupacao::nome` passa a delegar a ela.
   - `pub fn rotulo_curto(nome: &str) -> String`, o nome embaixo do avatar em pé: até 10 caracteres, o nome inteiro;
     senão, se a 1ª palavra tem até 8 caracteres e há uma 2ª palavra, `"{1ª} {inicial da 2ª}."`; senão, os 9 primeiros
     caracteres e `"…"`.
   - **Apagar** `ALUNOS_INICIAIS`, `alunos::aluno(id)` e `alunos::nome(id)`.
   - Chamadores: `ocupacao.rs` (`Default` = `com_alunos(&alunos_padrao())`; nova
     `pub fn atualizar_alunos(&mut self, alunos: &[Aluno])`, que troca a lista com a mesma remoção de ids repetidos e
     tira de `sentados` os ids que sumiram), `sessao.rs` (só os testes: `..ALUNOS_INICIAIS[i]` vira
     `..alunos_padrao()[i].clone()`) e `turma.rs`, onde a lista entra como parâmetro: `AlunoEmFoco::nome(&self, alunos)`,
     `escolher(id, fase, alunos)` e `seletor(fase, alunos)`, `dica_da_vez(de, alunos)`, `ItemDoSeletor::nome` e
     `CartaoDoAluno::titulo` passam a `String`, e há uma nova `AlunoEmFoco::garantir_em(&mut self, alunos)`, que volta ao
     1º se o id sumiu. Também `motor/regencia.rs`: `reagir(&mut self, eventos, agora, alunos: &[Aluno])` assina com
     `nome_em`, a reserva `"Aluno {id}"` some e os testes passam `&alunos_padrao()`.
   - No app, só o ajuste mecânico: `crates/olimpic-app/src/tema.rs` (`cor_aluno` usa `a.camiseta()`, e o teste de
     contraste percorre `PALETA_CAMISETAS`), `cena.rs` (`&aluno.nome`), `interacao.rs` (passa
     `self.ocupacao.alunos()` a `reagir`, `seletor`, `escolher` e `nome`), `turma.rs` (`&item.nome`, `&cartao.titulo`),
     `tests/comum/mod.rs` (`ANA = ID_ANA` …), `tests/contagem_inicio.rs`, `tests/sentar_alunos.rs` e `tests/turma.rs`.
   — arquivos: `crates/olimpic-core/src/{alunos.rs, ocupacao.rs, sessao.rs, turma.rs, motor/regencia.rs, teste_aux.rs}`,
   `crates/olimpic-core/tests/{turma.rs, interacao_aluno.rs}`, `crates/olimpic-app/src/{tema.rs, cena.rs, interacao.rs,
   turma.rs}`, `crates/olimpic-app/tests/{comum/mod.rs, contagem_inicio.rs, sentar_alunos.rs, turma.rs}` — testes:
   `alunos::tests::paleta_distinta_e_cheia` (8 cores distintas, `PALETA_CAMISETAS[..3]` iguais às de hoje),
   `alunos_padrao_ids_nomes_cores` (`[1,2,3]`, `["Ana","Bruno","Clara"]`, cores `0..3`), `rotulo_curto_casos`
   ("Ana" → "Ana", "Maria Eduarda" → "Maria E.", "Ana Beatriz Souza" → "Ana B.", "Maximiliano" → "Maximilia…",
   "Maximiliano Souza" → "Maximilia…", "João Pedro" → "João Pedro"), `nome_em_e_desconhecido`,
   `ocupacao::tests::atualizar_alunos_mantem_quem_fica` (Ana sentada na 3 e Bruno na 5; a lista sem Bruno e com Davi
   deixa Ana na 3, Bruno fora de `sentados`, Davi de pé e `pode_sentar(Davi, 5)` valendo) e
   `turma::tests::seletor_com_quatro_alunos` (com a lista padrão mais Davi (id 4), 4 itens na ordem e "Davi"
   habilitado em `Aguardando`), além de `garantir_em_volta_ao_primeiro`. Falham sem o passo, porque as funções não
   existem e `Ocupacao` não troca a lista. `tema::tests::contraste_alunos_e_aviso` passa a cobrir as 8 cores.

2. **Assinatura por id nos registros (R1 a R4).**
   - `IdAluno` ganha `Serialize, Deserialize` com `#[serde(transparent)]`.
   - Em alunos.rs: `pub trait Assinado { fn assinatura(&self) -> (Option<IdAluno>, &str); }`,
     `pub fn dono_do_registro(id: Option<IdAluno>, nome: &str) -> IdAluno` (o `Some` vence; com `None` vale a R2 pela
     tabela `PADRAO`), `pub fn mesmo_dono(a: &impl Assinado, b: &impl Assinado) -> bool` e
     `do_aluno<T: Assinado + Clone>(itens: &[T], aluno: IdAluno) -> Vec<T>`. O `//!` do módulo passa a trazer R1 a R4.
   - `aluno_id: Option<IdAluno>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`) entra em `EntradaCaderno`,
     `RegistroDeProva` e `AulaFeita`, e entra sem serde em `NovoErro` (que tem `Default`), `ChaveCaderno`,
     `AulaConcluida`, `RegistroAula` e `ProvaFeita`. Os seis com nome implementam `Assinado`.
   - R3: `CadernoErros::pagina_de(&self, aluno: IdAluno, aula_id, pergunta_id) -> Option<&EntradaCaderno>` acha a 1ª
     página do dono. `registrar_erro` a usa no lugar de `tem_chave` e **não** muda a assinatura da página achada.
     `motor/atendimento.rs` (a revisão de passagem, perto da linha 657) monta a chave exata com
     `pagina_de(...).map(EntradaCaderno::chave)`. `tem_chave` continua sendo a igualdade exata, agora também com
     `aluno_id`. `ProgressoDaTrilha::registrar` busca com `mesmo_dono(f, c) && f.aula == c.aula_id` e mantém a assinatura
     da `AulaFeita` achada. `TrilhaDaTurma::registrar` limpa a escolha de `dono_do_registro(c.aluno_id, &c.aluno)`.
   - R1: `Atendimento::iniciar_aula(&mut self, aluno: IdAluno, nome: &str)`. `novo_erro`, `conclusao` e a chave da
     linha 642 levam `Some(aluno)`. `Regencia::reagir` passa o id. `SalaDeProva::tomar_conclusao(&mut self, aluno: &Aluno,
     hoje, mapa)` e `ProvaFeita::nova(aluno: &'a Aluno, modo, titulo)` preenchem `aluno` e `aluno_id`, e
     `historico.rs:142` e `caderno/provas.rs:216` copiam os dois.
   - R4: `caderno::visao(caderno, hoje, nome_do_aluno: &str)` usa `nome_do_aluno` no cabeçalho da página no lugar de
     `e.aluno`. `historico::visao(h, mapa, nome_do_aluno)` e `item_do_historico` escrevem `"Aluno: {nome_do_aluno}"`.
     `SalaDeProva::abrir_historico(h, nome_do_aluno, mapa)`.
   - No app, só o ajuste mecânico: `interacao.rs` (`tomar_conclusao(aluno_do_foco, …)` e
     `abrir_historico(…, nome do foco, …)`, com uma nova `fn aluno_do_foco(&self) -> &Aluno`, que busca o aluno em
     `ocupacao` e cai no 1º da lista se não achar), `painel.rs` (`caderno::visao(…, nome do foco)`) e
     `persistencia.rs` (só os literais dos testes ganham `aluno_id: None`).
   — arquivos: `crates/olimpic-core/src/{alunos.rs, caderno/mod.rs, caderno/provas.rs, caderno/revisao.rs (testes),
   historico.rs, trilha/mod.rs, trilha/progresso.rs, trilha/turma.rs, trilha/tela.rs (testes), turma.rs (testes),
   prontidao.rs (testes), teste_aux.rs, motor/atendimento.rs, motor/regencia.rs, prova/sala.rs}`,
   `discursiva/mod.rs` (só se o compilador exigir), `crates/olimpic-core/tests/{caderno_provas.rs, historico.rs,
   interacao_aluno.rs, prontidao.rs, revisao_caderno.rs, trilha.rs, turma.rs}` (só literais), `crates/olimpic-app/src/
   {interacao.rs, painel.rs, persistencia.rs (testes)}`, `crates/olimpic-app/tests/{revisao_prontidao.rs,
   simulados_e_historico.rs, caderno_provas.rs, interacao_aluno.rs}` (só se o compilador exigir) — testes:
   - `alunos::tests::dono_do_registro_com_e_sem_id`: `(Some(7), "Ana")` → 7; `(None, "Bruno")` → 2; `(None, "Aluno")`
     → 1; `(None, "Davi")` → 1. O antigo `dono_do_registro_pelo_nome` vira o caso `None`.
   - `do_aluno_particiona_sem_perder`: 200 itens sorteados com `Lcg(7)`, com ids em {None, Some(1..=5)} e nomes em
     {Ana, Bruno, Clara, Aluno, Zé}. Em ids 1..=5, a soma dá 200, cada item cai em exatamente um aluno e a ordem se
     mantém.
   - `caderno::tests::pagina_nova_leva_o_id_e_a_antiga_nao`: o `para_json` de uma página `NovoErro { aluno: "Davi",
     aluno_id: Some(IdAluno(4)) }` contém `"aluno_id":4`. Um caderno lido de `CADERNO_V1_ANTIGO` volta pelo `para_json`
     **sem** `aluno_id`.
   - `caderno::tests::registrar_erro_junta_pelo_dono`: uma página `v1` de "Ana" (sem id), mais um erro na mesma
     questão de `{ aluno: "Marina", aluno_id: Some(ID_ANA) }`, dão 1 página com 2 ocorrências, e a página mantém
     `aluno == "Ana"` e `aluno_id == None`. O mesmo erro com `aluno_id: Some(IdAluno(4))` cria uma 2ª página.
   - `caderno::tests::visao_mostra_o_nome_de_hoje`: o cabeçalho começa com `"Marina · "` quando a página está gravada
     como "Ana".
   - `progresso::tests::registrar_junta_pelo_dono`: uma `AulaFeita` "Ana" sem id, mais a conclusão de "Marina"
     (`Some(1)`) na mesma aula, dão 1 registro com `tentativas == 2`.
   - `atendimento::tests::aula_assinada_com_o_id`: com `iniciar_aula(IdAluno(4), "Davi")`, o `NovoErro` e o
     `AulaConcluida` levam `aluno_id == Some(IdAluno(4))`.
   - `regencia::tests::aula_iniciada_assina_pelo_cadastro`: `reagir([AulaIniciada { aluno: IdAluno(7) }], t,
     &[Aluno { id: 7, nome: "Davi", cor: 3 }])` faz o registro levar "Davi" e `Some(7)`.
   - `sala::tests::prova_assinada_pelo_aluno` (o `RegistroDeProva` e os `NovoErro` levam nome e id) e
     `historico::tests::visao_mostra_o_nome_de_hoje`.

   Todos falham sem o passo: o campo não existe e a busca usa o nome.

3. **Módulo `cadastro`** (novo, `crates/olimpic-core/src/cadastro.rs`, registrado em `lib.rs`). O `//!` traz as regras:
   - **C1:** de 1 a `MAX_ALUNOS` alunos ativos, na ordem de cadastro, cada um com id estável. `proximo_id` só cresce,
     e o id de um removido nunca volta.
   - **C2:** sem guardado, a turma é `alunos_padrao()`, com `proximo_id = 4`.
   - **C3:** o nome é normalizado assim: tira os espaços das pontas e junta os espaços seguidos num só. Depois disso,
     tem de 1 a `MAX_LETRAS_NOME = 20` caracteres, começa com letra e só tem letras (`char::is_alphabetic`, com acentos),
     espaço, `-`, `'` e `.`. Não pode repetir o nome de outro aluno ativo, sem diferenciar maiúsculas (`to_lowercase`).
   - **C4:** a cor é a 1ª da paleta que nenhum ativo usa. Ela não muda quando o aluno é renomeado nem quando outro aluno
     é removido.
   - **C5:** renomear troca só o nome no cadastro (nenhum registro muda). Renomear para o mesmo nome não é mudança.
   - **C6:** remover pede confirmação, recusa o último aluno e põe o removido em `removidos`. Os registros ficam
     guardados (decisão 4).
   - **C7:** incluir, renomear e remover só valem com `Fase::Aguardando`.
   - **C8:** se o aluno em foco é removido, o foco vai para o 1º da lista (`AlunoEmFoco::garantir_em`).

   O conteúdo do módulo:
   - `pub struct Cadastro { alunos: Vec<Aluno>, removidos: Vec<Aluno>, proximo_id: u8 }` com `Default` (C2), `alunos()`,
     `aluno(id)`, `removidos()`, `incluir(&mut self, texto, fase) -> Result<IdAluno, RecusaDoCadastro>`,
     `renomear(&mut self, id, texto, fase) -> Result<bool, RecusaDoCadastro>` (o `bool` diz se mudou),
     `remover(&mut self, id, fase) -> Result<(), RecusaDoCadastro>` e `reservar_ids(&mut self, maior: Option<IdAluno>)`.
     Também `pub fn maior_id_assinado<T: Assinado>(itens: &[T]) -> Option<IdAluno>`.
   - `pub fn normalizar_nome(texto: &str) -> Result<String, ErroDoNome>` e
     `ErroDoNome { Vazio, Longo, ComecaSemLetra, Caractere(char) }`.
     `RecusaDoCadastro { Nome(ErroDoNome), Repetido(String), TurmaCheia, UltimoAluno, AlunoDesconhecido,
     AulaEmAndamento, SemIds }` (`SemIds` quando `proximo_id == u8::MAX`), com `fn texto(&self) -> String`. Os textos
     exatos são:
     - `"Digite o nome do aluno."`
     - `"Use até 20 letras."`
     - `"O nome começa com uma letra."`
     - `"O nome só pode ter letras, espaço, hífen, apóstrofo e ponto: \"{c}\" não vale."`
     - `"Já há um aluno chamado {nome}."`
     - `"A turma está completa: a sala comporta 8 alunos."`
     - `"A turma precisa de pelo menos um aluno."`
     - `NOME_DESCONHECIDO`
     - `DICA_EDITAR_DEPOIS_DA_AULA = "Cadastre, renomeie ou remova alunos depois que a aula acabar."`
     - `"Não há mais ids livres para alunos novos."`
   - O guardado: `VERSAO_CADASTRO = 1`, `CHAVE_CADASTRO = "olimpic.cadastro-de-alunos.v1"`,
     `CHAVE_CADASTRO_ILEGIVEL = "olimpic.cadastro-de-alunos.v1.ilegivel"`, `para_json` no formato
     `{"versao":1,"proximo_id":4,"alunos":[{"id":1,"nome":"Ana","cor":0},…],"removidos":[]}` e
     `pub fn ler_guardado(Option<&str>) -> Leitura<Cadastro>`, por `ler_versionado` mais uma validação. A leitura dá
     `Ilegivel` com motivo quando há lista vazia, mais que `MAX_ALUNOS` alunos, id repetido entre ativos e removidos,
     nome que não passa em C3 (inclusive repetido), cor fora da paleta ou repetida entre ativos, ou
     `proximo_id <= maior id`.
   - A edição da aba: `pub enum ModoDaEdicao { Nenhum, Renomeando(IdAluno), Removendo(IdAluno) }` e
     `pub struct EdicaoDaTurma { modo, mensagem: Option<String> }`, com `pedir_renomear(id)`, `pedir_remover(id)`,
     `cancelar()` e os três atos que fazem a operação, guardam a mensagem em caso de recusa e voltam a `Nenhum` em caso
     de sucesso: `incluir(&mut self, cad, texto, fase) -> bool`, `salvar_nome(&mut self, cad, texto, fase) -> bool` e
     `confirmar_remocao(&mut self, cad, fase) -> bool`. O `bool` diz se o cadastro mudou.
   - Os rótulos: `ROTULO_NOVO_ALUNO = "Novo aluno:"`, `DICA_NOME = "Nome do aluno"`,
     `ROTULO_INCLUIR = "Adicionar aluno"`, `ROTULO_SALVAR_NOME = "Salvar nome"`, `ROTULO_CANCELAR = "Cancelar"`, e as
     funções `rotulo_renomear(nome)` ("Renomear Ana"), `rotulo_remover(nome)` ("Remover Ana"), `rotulo_campo_novo()`
     ("Nome do novo aluno"), `rotulo_campo_renomear(nome)` ("Novo nome de Ana"), `pergunta_remover(nome)`
     ("Remover Bruno da turma?"), `rotulo_confirmar_remocao(nome)` ("Sim, remover Bruno") e
     `linha_do_que_fica(nome, aulas, provas, paginas)` ("Bruno tem 2 aula(s) feita(s), 1 prova(s) e 3 página(s) no
     caderno de erros. Esses registros deixam de aparecer, mas continuam guardados neste navegador.").

   — arquivos: `crates/olimpic-core/src/cadastro.rs` (novo), `crates/olimpic-core/src/lib.rs` — testes (unitários em
   cadastro.rs):
   - `normalizar_nome_casos`: `"  maria   eduarda "` → `"maria eduarda"`; `""` e `"   "` → `Vazio`; 21 letras → `Longo`;
     `"-Ana"` → `ComecaSemLetra`; `"Ana2"` → `Caractere('2')`; `"D'Ávila"`, `"Ana-Clara"` e `"Ana B."` passam.
   - `incluir_ate_o_limite`: a partir do padrão, entram 5 alunos com ids 4 a 8 e cores 3 a 7, e o 9º dá `TurmaCheia`.
   - `repetido_sem_diferenciar_maiusculas` (`"ana"` dá `Repetido("ana")`).
   - `ids_nunca_voltam`: incluir Davi (4), remover Davi e incluir Eva dá Eva com o id 5, e `removidos` tem Davi.
   - `cor_livre_e_estavel`: remover Bruno (cor 1) e incluir Davi dá a Davi a cor 1. A cor de Clara continua 2.
   - `renomear_mantem_id_cor_e_posicao`, `renomear_para_o_mesmo_nome_nao_muda` e
     `renomear_para_o_nome_de_outro_e_recusado`.
   - `remover_o_ultimo_e_recusado`.
   - `fora_de_aguardando_tudo_recusado`: com `Fase::Contagem`, os três atos dão `AulaEmAndamento` e o cadastro fica
     igual.
   - `reservar_ids_pula_os_dos_registros`: `reservar_ids(Some(IdAluno(9)))` faz o próximo incluir dar o id 10.
   - `json_ida_e_volta` e `ler_guardado_vazio_e_ilegiveis` (um caso para cada motivo de `Ilegivel` e a versão 2).
   - `edicao_fluxo` (pedir_renomear, salvar com nome inválido guarda a mensagem e fica em `Renomeando`, salvar válido
     volta a `Nenhum`; `cancelar` limpa a mensagem).
   - `textos_exatos` (cada texto acima, comparado inteiro).

   Falham sem o passo, porque o módulo não existe.

4. **Vagas de espera em grade** (`crates/olimpic-core/src/sala.rs`). `vaga_espera(ordem, total)` escolhe entre as
   grades `colunas × fileiras` (com `colunas × fileiras ≥ total`, ao longo do lado maior da espera) a que dá o **avatar
   mais alto**. No empate fica a de menos colunas. O preenchimento é por fileira. Para `total ≤ 3` nas resoluções de
   referência, o resultado é o de hoje (1 coluna). — arquivos: `crates/olimpic-core/src/sala.rs` — testes:
   `vagas_de_espera_dentro_e_disjuntas` passa a percorrer `1..=MAX_ALUNOS` (antes, `1..=6`), e o teste novo
   `vaga_legivel_com_a_turma_cheia` exige, em cada uma das `RESOLUCOES_DE_REFERENCIA`, com `total = MAX_ALUNOS`, que
   toda vaga tenha `altura >= 40.0`. Esse teste falha sem o passo: com a fila única, 1280×720 dá ~32 px. Também
   `vagas_ate_3_iguais_as_de_hoje`, que compara com a fórmula da fila única em 1280×720.

5. **A aba Turma com o cadastro, no core.**
   - `ContextoDoEstudo` ganha `alunos: &'a [Aluno]` e `edicao: &'a EdicaoDaTurma`.
   - `visao_da_turma(mapa, trilha, titulos, ctx: &ContextoDoEstudo<'_>) -> VisaoTurma`. Os 8 parâmetros de hoje viram 4,
     e `#[allow(clippy::too_many_arguments)]` sai. A função faz um cartão por aluno de `ctx.alunos`.
   - `CartaoDoAluno` ganha `edicao: EdicaoDoCartao`, que é um destes três:
     - `Botoes { renomear: BotaoDaTurma, remover: BotaoDaTurma }`, com
       `BotaoDaTurma { rotulo: String, habilitado: bool }`. O botão de remover fica desabilitado quando há um aluno só.
     - `Renomeando(CampoDoNome)`.
     - `Removendo { pergunta, linha, confirmar: String, cancelar: &'static str }`. A linha vem de `linha_do_que_fica`,
       com as contagens de `do_aluno`: `aulas().len()`, `provas().len()` e `entradas().len()`.
   - `CampoDoNome { rotulo_acessivel: String, dica: &'static str, rotulo_botao: &'static str, cancelar:
     Option<&'static str>, mensagem: Option<String> }`.
   - `VisaoTurma` ganha `novo: Option<CampoDoNome>` e `aviso: Option<String>`:
     - o campo `novo` só aparece com o modo `Nenhum` e menos de `MAX_ALUNOS` alunos;
     - o `aviso` diz a turma cheia, ou `DICA_EDITAR_DEPOIS_DA_AULA` fora de `Aguardando`;
     - fora de `Aguardando`, todos os botões do cadastro ficam desabilitados e não há campo novo.

   Atualizar F1 e F3 no `//!` de turma.rs ("o 1º do cadastro", "um aluno do cadastro") e o `//!` de trilha/tela.rs. No
   app, só o ajuste mecânico: `interacao.rs` (`contexto_do_estudo` passa `self.ocupacao.alunos()` e uma
   `EdicaoDaTurma::default()` guardada num campo novo, `edicao`) e `tests/turma.rs` (a nova assinatura de
   `visao_da_turma`). — arquivos: `crates/olimpic-core/src/{turma.rs, trilha/tela.rs}`,
   `crates/olimpic-app/src/interacao.rs`, `crates/olimpic-app/tests/turma.rs` — testes em turma.rs:
   - `cartoes_com_botoes_do_cadastro`: com 3 alunos, cada cartão tem "Renomear Ana" / "Remover Ana" habilitados, e o
     campo `novo` tem "Nome do novo aluno".
   - `um_aluno_so_nao_remove`.
   - `renomeando_mostra_o_campo`: o cartão de Bruno vira `Renomeando` com "Novo nome de Bruno", e os outros cartões
     mantêm os botões.
   - `removendo_textos_exatos`: Bruno com 1 aula, 1 prova e 2 páginas dá a linha exata de `linha_do_que_fica`.
   - `turma_cheia_sem_campo_novo`: com 8 alunos, `novo == None` e o aviso exato.
   - `fora_de_aguardando_trava_o_cadastro`.
   - `visao_da_turma_textos_exatos`, que já existe, adaptado ao contexto.

   Falham sem o passo, porque os campos não existem.

6. **Teste de integração do cadastro** (novo, `crates/olimpic-core/tests/cadastro.rs`), com textos `v1` escritos à mão
   no formato que `tests/turma.rs` já usa:
   - `renomear_nao_perde_progresso`: progresso, caderno e histórico `v1` de "Ana" e "Bruno", sem id. Renomear Ana para
     "Marina" deixa `do_aluno(ID_ANA)` com as mesmas contagens de antes, e os três `para_json` iguais aos de antes.
   - `aluno_novo_com_nome_antigo_nao_herda`: remover Bruno e incluir "Bruno" dá o id 4, e `do_aluno(IdAluno(4))` vem
     vazio nos três. `do_aluno(ID_BRUNO)` segue com os registros dele.
   - `remover_esconde_sem_apagar`: depois de remover, os três `para_json` são iguais aos de antes, e o JSON do cadastro
     tem Bruno em `removidos`.
   - `registro_novo_vai_para_o_id`: a conclusão de "Davi" (`Some(4)`) aparece só em `do_aluno(IdAluno(4))`, e
     `maior_id_assinado` dá 4.
   - `v1_sem_aluno_id_volta_sem_a_chave`: o JSON relido de cada guardado `v1` não contém `aluno_id`.

   — arquivos: `crates/olimpic-core/tests/cadastro.rs` (novo) — falha sem os passos 2 e 3.

7. **Fechar a onda:** `bash scripts/check.sh --quick` passa. Commit:
   `feat(cadastro-core): alunos com id estável, cadastro validado e assinatura por id nos registros`. O diff no app só
   pode ter os arquivos listados nos passos 1, 2 e 5, e só com ajuste mecânico. `persistencia.rs` só muda nos testes, e
   `lib.rs` não muda.

### Onda 2 — `cadastro-tela` (app; o core não muda)

8. **Persistência do cadastro.** `Carregado` ganha `cadastro: Cadastro`, lido por `ler` com
   `(CHAVE_CADASTRO, CHAVE_CADASTRO_ILEGIVEL, "cadastro de alunos")` e `cadastro::ler_guardado`. Nova função
   `salvar_cadastro(storage, &Cadastro)`. O `//!` passa a citar 4 guardados. — arquivos:
   `crates/olimpic-app/src/persistencia.rs` — testes (em persistencia.rs): `cadastro_ida_e_volta` (gravar e carregar dá
   o mesmo cadastro), `sem_cadastro_e_o_padrao` (Ana, Bruno e Clara) e `cadastro_ilegivel_preservado` (o texto quebrado
   vai para `ilegiveis` com a chave da cópia). Falham sem o passo.

9. **Gravação por quadro.** Em `crates/olimpic-app/src/lib.rs`:
   - `Mudou` e `Guardados` ganham `cadastro`, e `persistir` grava a chave do cadastro quando ela mudou;
   - `save` grava os 4 guardados;
   - `novo` monta `EstadoCena::com_guardados(c, h).com_cadastro(cadastro).com_trilha(p)`, nesta ordem, para a aula da
     vez já ser a do 1º aluno do cadastro;
   - o doc de `persist_egui_memory` cita o cadastro.

   — arquivos: `crates/olimpic-app/src/lib.rs` — teste: `persistir_copia_os_ilegiveis_e_grava_so_o_que_mudou`, ampliado
   com o caso `so_o_cadastro`, falha sem o passo.

10. **Estado da cena com o cadastro** (`crates/olimpic-app/src/interacao.rs`):
    - Campos: `cadastro: Cadastro`, `edicao: EdicaoDaTurma` (já existe desde o passo 5), `nome_digitado: String` e
      `cadastro_mudou: bool`.
    - `pub fn com_cadastro(mut self, cadastro) -> Self`. Ela chama `cadastro.reservar_ids` com o maior id assinado nos
      três guardados, faz `ocupacao.atualizar_alunos(cadastro.alunos())` e `foco.garantir_em(...)`, e depois
      `dar_a_aula_da_vez()`.
    - `pub fn cadastro(&self)` e `pub fn tomar_cadastro_mudou(&mut self) -> bool`.
    - Novas variantes de `AcaoEstudo`: `IncluirAluno`, `PedirRenomear(IdAluno)` (que copia o nome atual para
      `nome_digitado`), `SalvarNome`, `PedirRemover(IdAluno)`, `ConfirmarRemocao` e `CancelarEdicao` (que limpa
      `nome_digitado`). Cada uma chama o ato de `EdicaoDaTurma`.
    - Quando o ato devolve `true`, roda uma única `fn aplicar_cadastro(&mut self)`, que faz
      `ocupacao.atualizar_alunos`, `foco.garantir_em` (C8), `cadastro_mudou = true`, limpa `nome_digitado`, chama
      `dar_a_aula_da_vez` se o foco mudou e por fim `tela.reabrir`. Quando o ato devolve `false`, só `tela.reabrir`
      (para a mensagem aparecer).
    - A fonte da lista é o cadastro. A ocupação só recebe a cópia em `aplicar_cadastro` e em `com_cadastro`, e o
      `EstadoCena::default` segue com a lista padrão, que é a mesma de `Cadastro::default`. Documentar isso no doc do
      campo `ocupacao`.

    — arquivos: `crates/olimpic-app/src/interacao.rs` — testes: os do passo 13.

11. **Desenho.**
    - `painel.rs`: extrair `pub(crate) fn campo_com_botao(ui, texto, id, dica, unidade: Option<&str>, rotulo_botao,
      tamanho, largura) -> (Response, bool)` do corpo de `campo_com_responder`, que passa a ser uma chamada a ela.
    - `turma.rs` (app): a função `turma` recebe `&mut String` (o `nome_digitado`). Depois das linhas e do
      "Ver a trilha de X" de cada cartão, desenha a `EdicaoDoCartao`:
      - `Botoes`: dois `botao_se`;
      - `Renomeando`: `campo_com_botao` com o rótulo acessível, mais "Cancelar" e a mensagem em `tema::ERRADA`;
      - `Removendo`: a pergunta em negrito, a linha, "Sim, remover X" e "Cancelar".

      Depois dos cartões vem o campo `novo` ("Novo aluno:", campo e "Adicionar aluno", com a mensagem) e o `aviso`.
    - `estudo.rs`: passa `&mut estado.nome_digitado` ao ramo `ConteudoDoEstudo::Turma`.
    - `cena.rs::desenhar_aluno`: o nome embaixo do avatar em pé passa a ser `alunos::rotulo_curto(&aluno.nome)`. O nó
      acessível segue com o nome inteiro (`rotulo_aluno`).

    — arquivos: `crates/olimpic-app/src/{painel.rs, turma.rs, estudo.rs, cena.rs}` — testes: os do passo 13. Os testes
    de aula e de revisão que já usam `campo_com_responder` (`aula_piloto.rs`, `revisao_prontidao.rs`) seguem verdes sem
    mudança.

12. **Auxiliares dos testes do app** (`crates/olimpic-app/tests/comum/mod.rs`): `com_turma(nomes: &[&str]) ->
    EstadoCena` (um cadastro com esses nomes, pelo `Cadastro::incluir` do core, aplicado por `com_cadastro`),
    `abrir_turma(h)` (abre a tela de estudo e a aba "Turma") e `cadastrar(h, nome)` (digita no campo "Nome do novo
    aluno" e clica "Adicionar aluno", rolando se for preciso). — arquivos: `crates/olimpic-app/tests/comum/mod.rs`.

13. **Testes de tela do cadastro** (novo, `crates/olimpic-app/tests/cadastro_alunos.rs`, egui_kittest, 1280×720 salvo
    indicação). Os textos vêm do core (`cadastro::*`, `turma::visao_da_turma`):
    - `adicionar_aluno_aparece_na_sala_e_senta`: cadastrar "Davi" dá 4 cartões e grava `"nome":"Davi"` em
      `cadastro().para_json()`. Depois, ao voltar à sala, existe o nó "Davi, em pé" dentro de `ROTULO_ESPERA`. Arrastar
      Davi até a carteira 7 faz a lousa mostrar "Davi, a aula começa em", e o foco passa a ser o id 4.
    - `nome_invalido_mostra_a_mensagem`: "Ana" dá "Já há um aluno chamado Ana.", e "" dá "Digite o nome do aluno.". O
      número de cartões não muda e `tomar_cadastro_mudou() == false`.
    - `renomear_preserva_o_progresso`: com `com_trilha_por_aluno` (Ana dominou 2 aulas), renomear Ana para "Marina".
      O cartão "Marina" mostra "Tópicos dominados: 1 de 36 · Aulas dominadas: 2 de 50", o seletor mostra "Marina" e
      `progresso().para_json()` é igual ao de antes.
    - `renomear_e_recarregar`: renomear, `persistir`/`salvar_cadastro` num `ArmazemEmMemoria`, carregar de novo e montar
      com `com_cadastro`. O cartão "Marina" segue com o mesmo resumo.
    - `remover_pede_confirmacao`: clicar "Remover Bruno" mostra a pergunta e a linha exata. "Cancelar" mantém 3
      cartões. Remover de novo e clicar "Sim, remover Bruno" dá 2 cartões e nenhum nó "Bruno, em pé" na sala, e o
      progresso de Bruno continua em `progresso().aulas()`.
    - `remover_o_aluno_em_foco_leva_o_foco_ao_primeiro`: com Clara em foco, remover Clara deixa o foco em Ana e a aula
      da sala igual à aula da vez de Ana.
    - `aluno_novo_com_nome_antigo_comeca_do_zero`: remover Bruno (que tinha 1 aula dominada) e cadastrar "Bruno". O
      cartão mostra "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50".
    - `cadastro_trava_durante_a_aula`: Ana senta e, na contagem, abre a aba Turma. "Adicionar aluno" não existe,
      "Renomear Bruno" está desabilitado e a dica é `DICA_EDITAR_DEPOIS_DA_AULA`.
    - `turma_cheia`: com 8 alunos não há o campo novo e aparece "A turma está completa: a sala comporta 8 alunos.". Na
      sala, os 8 avatares ficam dentro de `ROTULO_ESPERA`, sem sobreposição, e cada um tem altura ≥ 40 px.
    - `nome_longo_na_sala`: com "Maria Eduarda" cadastrada, o nó acessível "Maria Eduarda, em pé" existe dentro de
      `ROTULO_ESPERA`. O texto pintado embaixo do avatar ("Maria E.") vem de `rotulo_curto`, coberto no core
      (`rotulo_curto_casos`), porque o egui_kittest não lê o texto do pintor.
    - `cadastro_cabe_na_menor_tela` (320×360): rolando, "Adicionar aluno" e o 3º "Remover" ficam alcançáveis
      (`clicar_rolando`).

    Todos falham sem os passos 8 a 12: não há campo, botões nem gravação, e a sala não muda de lista.

14. **Fechar a onda:** `bash scripts/check.sh --quick` passa. Commit:
    `feat(cadastro-tela): adicionar, renomear e remover alunos na aba Turma`. O diff do core tem de vir vazio.

## Paralelismo
- **Entre as ondas: sequencial.** A onda 2 usa as APIs da onda 1 (`Cadastro`, `EdicaoDaTurma`, `ContextoDoEstudo` novo,
  `rotulo_curto`). Dentro de cada onda os arquivos se cruzam: no core, `alunos.rs`, `turma.rs` e `regencia.rs` mudam nos
  passos 1, 2 e 5; no app, tudo passa por `interacao.rs`. Por isso é **um executor por vez**.
- **Com o item 15 (`ressalvas-finais`): pode rodar em paralelo**, em worktrees separados. As listas são disjuntas:
  - **Onda 1 (`cadastro-core`):**
    - core, src: `crates/olimpic-core/src/{alunos.rs, cadastro.rs (novo), lib.rs, ocupacao.rs, sessao.rs, sala.rs,
      turma.rs, teste_aux.rs, historico.rs, prontidao.rs, caderno/mod.rs, caderno/provas.rs, caderno/revisao.rs,
      trilha/mod.rs, trilha/progresso.rs, trilha/turma.rs, trilha/tela.rs, motor/atendimento.rs, motor/regencia.rs,
      prova/sala.rs}` e `discursiva/mod.rs` só se o compilador exigir;
    - core, testes: `crates/olimpic-core/tests/{cadastro.rs (novo), turma.rs, interacao_aluno.rs, caderno_provas.rs,
      historico.rs, prontidao.rs, revisao_caderno.rs, trilha.rs}`;
    - app, src: `crates/olimpic-app/src/{tema.rs, cena.rs, interacao.rs, turma.rs, painel.rs, persistencia.rs (só os
      testes)}`;
    - app, testes: `crates/olimpic-app/tests/{comum/mod.rs, contagem_inicio.rs, sentar_alunos.rs, turma.rs}`, e
      `revisao_prontidao.rs`, `simulados_e_historico.rs`, `caderno_provas.rs` e `interacao_aluno.rs` só se o compilador
      exigir.
  - **Onda 2 (`cadastro-tela`):** `crates/olimpic-app/src/{persistencia.rs, lib.rs, interacao.rs, painel.rs, turma.rs,
    estudo.rs, cena.rs}` e `crates/olimpic-app/tests/{comum/mod.rs, cadastro_alunos.rs (novo)}`.
  - O item 15 toca `crates/olimpic-core/src/{voz.rs, curriculo/validar.rs}`, `crates/olimpic-core/tests/{comum/aulas.rs,
    aulas_do_curso.rs, aula_piloto.rs, curriculo.rs, aulas_*/…, banco_obmep_f1_*/…}` e
    `crates/olimpic-app/tests/quadro_rascunho.rs`. Não há nenhum arquivo em comum. A conferência é que
    `git diff main --name-only` dos dois branches não se cruza.
  - Limite de máquina: com o item 15 rodando, no máximo 2 agentes pesados. A onda 2 só começa depois do merge da onda 1.

## Ordem de merge
feat/ressalvas-finais (se terminar antes) → feat/cadastro-core → feat/cadastro-tela

Se `cadastro-core` terminar antes, ele entra primeiro e o item 15 é mergeado depois, sem conflito, porque os arquivos são
disjuntos. O worktree `cadastro-tela` é criado **depois** do merge de `cadastro-core` no `main`.

## Aceite verificável
Antes de rodar cargo à mão, rodar `source scripts/cargo-env.sh`.
- [ ] Onda 1: `cargo test -p olimpic-core --lib cadastro::` → passam os 15 testes do passo 3.
- [ ] Onda 1: `cargo test -p olimpic-core --lib alunos::` → passam `paleta_distinta_e_cheia`,
      `alunos_padrao_ids_nomes_cores`, `rotulo_curto_casos`, `nome_em_e_desconhecido`, `dono_do_registro_com_e_sem_id`
      e `do_aluno_particiona_sem_perder`.
- [ ] Onda 1: `cargo test -p olimpic-core --lib sala::tests::vaga` → passam `vagas_de_espera_dentro_e_disjuntas`,
      `vaga_legivel_com_a_turma_cheia` e `vagas_ate_3_iguais_as_de_hoje`.
- [ ] Onda 1: `cargo test -p olimpic-core --test cadastro` → 5 testes passam. `cargo test -p olimpic-core --test turma`
      → os 3 de hoje seguem passando, sem mudar as asserções.
- [ ] Onda 1: `grep -rn "ALUNOS_INICIAIS\|alunos::aluno(\|alunos::nome(" crates/` → nada.
- [ ] Onda 1: `grep -c "aluno_id" crates/olimpic-core/src/caderno/mod.rs crates/olimpic-core/src/historico.rs
      crates/olimpic-core/src/trilha/progresso.rs` → ≥ 1 em cada um.
- [ ] Onda 1: `git diff main --stat -- crates/olimpic-app/src/lib.rs` → vazio, e `git diff main --
      crates/olimpic-app/src/persistencia.rs` só mexe em `mod tests`.
- [ ] Onda 2: `cargo test -p olimpic-app --test cadastro_alunos` → 11 testes passam.
- [ ] Onda 2: `cargo test -p olimpic-app --test turma --test trilha_tela --test revisao_prontidao --test caderno_provas
      --test simulados_e_historico --test sentar_alunos --test contagem_inicio` → todos passam.
- [ ] Onda 2: `cargo test -p olimpic-app --lib persistencia` e `cargo test -p olimpic-app --lib tests::persistir` →
      passam, incluindo `cadastro_ida_e_volta` e `cadastro_ilegivel_preservado`.
- [ ] Onda 2: `git diff main --stat -- crates/olimpic-core` → vazio.
- [ ] As duas ondas: `CHAVE_CADERNO`, `CHAVE_HISTORICO` e `CHAVE_PROGRESSO` seguem com `.v1`, e as `VERSAO_*`, em 1
      (`chaves_e_versao_iguais` passa sem mudança).
- [ ] `bash scripts/check.sh` passa em cada worktree (`scripts/wt.sh gate cadastro-core`, depois
      `scripts/wt.sh gate cadastro-tela`), o que inclui o clippy WASM, o `trunk build` e o smoke headless.
- [ ] Observável no navegador (`bash scripts/app.sh serve`):
  - em "Trilha de estudo" → "Turma", adicionar "Davi" põe um 4º avatar na área de espera;
  - renomear "Ana" para outro nome mantém "Tópicos dominados" do cartão;
  - recarregar a página (F5) mantém a turma;
  - "Remover Bruno" pede confirmação antes de tirar o avatar.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A onda 1 mexe em muitos arquivos (literais de teste com o campo novo) e o diff fica barulhento | alta | `NovoErro` tem `Default` (os literais com `..Default::default()` não mudam). As listas de arquivos estão fechadas por passo, e o aceite prende `lib.rs` e o código de `persistencia.rs` na onda 1 |
| Colisão de páginas antigas duplicadas ("Aluno" e "Ana" na mesma questão) com a busca por dono | baixa | R3: a busca por dono só serve para **achar** onde somar o erro. A revisão segue pela chave exata (com `aluno_id`), que nunca muda. Cada página antiga continua revisável. Teste `registrar_erro_junta_pelo_dono` |
| Voltar a uma versão antiga do app, que ignora `aluno_id` | baixa | O campo é aditivo e o `v1` segue legível nas duas direções. Nesse caso os registros de alunos novos (nome fora da tabela) iriam para Ana na versão antiga, sem perda de dado |
| Cadastro ilegível faz um aluno novo herdar registros de um id antigo | baixa | `reservar_ids` pelo maior `aluno_id` dos guardados, a cada carga (decisão 3). A cópia do ilegível é preservada pela regra 9 |
| Nome longo ou iniciais iguais confundem os avatares | média | `rotulo_curto` embaixo do avatar e cor única por aluno ativo (C4, paleta de 8 = `MAX_ALUNOS`). O nó acessível tem o nome inteiro |
| Avatares pequenos demais com 8 alunos | média | Vagas em grade (passo 4), com o teste de altura ≥ 40 px nas resoluções de referência. Na menor tela (320×360) só se garante dentro e sem sobreposição |
| O foco aponta para um aluno removido, ou a aula da sala é de quem saiu | média | `garantir_em` em `aplicar_cadastro` e em `com_cadastro`, mais `dar_a_aula_da_vez`. Teste `remover_o_aluno_em_foco_leva_o_foco_ao_primeiro` |
| Duas listas em memória (cadastro e ocupação) divergem | média | A ocupação só recebe a lista em `aplicar_cadastro`/`com_cadastro`, que são o único caminho de mudança, e há teste de tela para cada ato |
| Editar durante a aula quebra a sessão ou a assinatura | baixa | C7 no core (`AulaEmAndamento`) e botões desabilitados na tela. Teste `cadastro_trava_durante_a_aula` |
| Conflito com o item 15 rodando ao mesmo tempo | baixa | Listas de arquivos disjuntas (ver Paralelismo). Conferir com `git diff main --name-only` antes do merge |

## Ressalvas pendentes afetadas
Nenhuma. O plano não resolve nem piora nenhuma linha de "Ressalvas pendentes". As 13 são do item 15, que roda em
paralelo em arquivos disjuntos.

## Decisões do usuário (2026-12-14)

- **Limite da turma:** 8 alunos (área de espera em grade, avatar ≥ 40 px em 1280×720).
- **Remover aluno com registros:** os registros ficam guardados e escondidos; a confirmação mostra quantos são. Nada é apagado nem reescrito.
- **Primeiro uso:** a turma padrão continua Ana, Bruno e Clara; renomear mantém o progresso.

## Desvios

- **`PROPORCAO_ESPERA` 0,16 → 0,20** (`crates/olimpic-core/src/sala.rs`, onda 1, `cadastro-core`). O plano pedia avatar ≥ 40 px
  com a turma cheia (8 alunos, grade de 2 colunas), mas com 0,16 a vaga ficava com 34,3 px de altura em 1280×720 (espera de
  45,7 px de largura). Com 0,20 a espera tem 57,1 px de largura e a vaga 42,8 px (em 720×1280: espera de 105,7 px de altura,
  vaga de 95,1 px; antes 84,6 e 76,1). A constante vale para todas as telas, então o layout da sala muda em todas as
  resoluções; a espera também fica mais larga com até 3 alunos. Travado pelos testes
  `espessura_da_espera_fixada` e `vaga_legivel_com_a_turma_cheia`.
