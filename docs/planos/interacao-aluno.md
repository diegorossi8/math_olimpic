# Plano: interacao-aluno

**Item do roadmap:** Interação do aluno na aula: responder (múltipla escolha e resposta numérica), feedback imediato com
a explicação do erro previsto correspondente, itens de saída, caderno de erros salvo no navegador (localStorage via
`eframe` storage).
**Tipo de entrega:** ui (toda a lógica no `olimpic-core`; os testes do core seguem a rubrica `codigo`)   **Data:** 2026-12-05

## Objetivo
Quando o professor para numa pergunta, um painel sobre a área das carteiras (sem cobrir a lousa nem a faixa da aula)
mostra o enunciado e deixa o aluno responder: 5 botões "A) …" a "E) …" (teclas 1 a 5) na múltipla escolha, ou um campo
de texto que aceita "8", "-3", "3/4" e "0,75" na numérica. O feedback é imediato: certo ou errado, o diagnóstico do
erro previsto ligado à resposta (tipo, descrição, origem), a reação planejada do professor na legenda (e na voz) e,
quando a pergunta se encerra, a resposta certa e a explicação; depois o aluno segue a aula. Toda pergunta com resposta
errada entra no caderno de erros, com agenda de revisões (+1 dia, +1 semana, +1 mês) e saída após 3 acertos seguidos.
O caderno fica salvo no `eframe::Storage` (localStorage no navegador, arquivo no nativo) e é aberto por um botão
sempre visível. No fim da aula, um resumo mostra os acertos por uso de pergunta e se os itens de saída indicam
domínio. Toda regra e todo texto ficam no core.

## Regras (decididas aqui; o doc-comment de `crates/olimpic-core/src/motor/atendimento.rs` é a referência)
1. **Tentativas:** itens de `saida` valem na 1ª tentativa (`TENTATIVAS_SAIDA = 1`); todos os outros usos (`verificacao`,
   `ancora`, `variacao`, `pratica`) têm `TENTATIVAS_PADRAO = 2`. Entre uma tentativa e outra o aluno vê o diagnóstico e
   a reação do professor, mas **não** a resposta certa. Entrada inválida (vazia, "abc", "1/0") e resposta repetida (a
   mesma letra ou o mesmo número já tentado) **não** gastam tentativa: mostram uma mensagem e o campo volta a ter o
   foco. Na múltipla escolha, a letra já tentada fica desabilitada.
2. **Avaliação:** múltipla escolha: certa se a letra é `correta`; errada liga ao `erro` da alternativa. Numérica: certa
   se `RespostaNumerica::aceita`; errada liga ao `erro` da `RespostaErrada` que **bate** com o número pela mesma regra
   de `aceita` (com tolerância, `perto_de`; sem, igualdade exata). Resposta errada sem erro ligado é um erro
   **emergente** (*shēngchéng*, metodologia 2.4): o feedback e o caderno dizem "erro não previsto pela aula".
3. **Feedback (textos no core):** título `"Correto!"`, `"Ainda não."` (errou e ainda tem tentativa; linguagem de
   esforço, 6.3) ou `"Não foi desta vez."` (errou e a pergunta se encerrou). Linhas, nesta ordem e só quando cabem:
   `"Sua resposta: {dada}"`; `"Diagnóstico — {TipoErro::nome}: {descricao}"` e `"Por quê: {origem}"` (erro previsto) ou
   `"Diagnóstico: erro não previsto pela aula. Em que passo o raciocínio deixou de valer?"`; `"Você tem mais 1
   tentativa."`; `"A resposta certa é {certa}."` (só encerrada e errada); a `explicacao` (só encerrada);
   `"Esta questão foi para o seu caderno de erros."` (depois de um erro); linha de revisão (regra 7). A **fala** do
   professor (legenda e voz) é `"Isso mesmo! {explicacao}"` no acerto, a `reacao` do erro previsto no erro previsto e
   `"Ainda não. Em que passo o raciocínio deixou de valer?"` no erro emergente.
4. **O erro e o quadro (2.4):** o quadro planejado **não** muda (regra 10 do motor e 4.2: nada se reorganiza nem se
   apaga no meio). O "erro vai para o quadro" vira: a reação do professor na legenda/voz, e o diagnóstico no painel.
   A aula de comentário (*jiǎngpíng kè*) é do item 13.
5. **Registro da aula:** a cada `AulaIniciada`, um `RegistroAula` novo. Para cada pergunta vale o **primeiro desfecho**
   (`Acertou { tentativa }`, `Errou`, `Pulada`); refazer depois de "Voltar etapa" mostra feedback de novo mas não muda
   o registro nem duplica o caderno. "Pular pergunta" registra `Pulada` (ou `Errou`, se já houve tentativa errada) e
   não cria entrada no caderno.
6. **Domínio (itens de saída, 2.1 e 6.3):** `Dominio::Alcancado` se `acertos_saida × 3 ≥ total_saida × 2` (com 3 itens:
   ≥ 2 certos; constantes `DOMINIO_NUM = 2`, `DOMINIO_DEN = 3`); `NaoAlcancado` se todos os itens de saída têm desfecho
   e a conta não fecha; `Incompleto` se algum item de saída ficou sem desfecho (ex.: "Avançar etapa" o pulou). Textos:
   `"Itens de saída: {a} de {n} certos — domínio alcançado."`, `"… — ainda não: revise o caderno de erros antes da
   próxima aula."`, `"Itens de saída incompletos: {r} de {n} respondidos."`, e uma linha por uso que aparece na aula:
   `"{UsoPergunta::nome}: {acertos} de {total}"`.
7. **Caderno de erros (6.2):** uma entrada por (aluno, aula, pergunta), criada no **primeiro** erro da pergunta (mesmo
   que o aluno acerte na 2ª tentativa: "todo erro é registrado"). A entrada guarda cópias (a aula pode mudar depois):
   aluno, aula (id, título, tópico), pergunta (id, uso, enunciado), resposta dada, resposta certa, explicação, erro
   previsto (id, tipo, descrição, origem) ou `None` (emergente), `registrada_em`, `base_agenda`, `acertos_seguidos`,
   `ocorrencias` e `saiu_em`. **Agenda:** `REVISOES_DIAS = [1, 7, 30]` (+1 dia, +1 semana, +1 mês = 30 dias); a próxima
   revisão é `base_agenda + REVISOES_DIAS[acertos_seguidos]`. Revisão certa: `acertos_seguidos += 1`; ao chegar a
   `ACERTOS_PARA_SAIR = 3`, a entrada sai do ciclo (`saiu_em = hoje`; fica no arquivo, fora da lista ativa). Revisão
   errada ou novo erro na mesma pergunta: `acertos_seguidos = 0`, `base_agenda = hoje`, `ocorrencias += 1`, resposta
   dada atualizada (se tinha saído, volta a ficar ativa). **Neste item**, acertar na 1ª tentativa uma pergunta que está
   no caderno **e vencida** (`hoje ≥ próxima revisão`) conta como revisão certa (linha `"Revisão do caderno de erros:
   {k} de 3 acertos seguidos."` ou `"Esta questão saiu do caderno de erros (3 acertos seguidos)."`); acerto antes do
   vencimento não muda nada. A tela própria de revisão é do item 13.
8. **Data:** `Data` = dias desde 1970-01-01, injetada (regra 3 do CLAUDE.md). Exibida `"dd/mm/aaaa"`, serializada
   `"aaaa-mm-dd"`. O app lê a data local no navegador (`js_sys::Date`) e a data UTC no nativo (`SystemTime`).
9. **Persistência:** chave versionada `CHAVE_CADERNO = "olimpic.caderno-de-erros.v1"`, JSON
   `{"versao": 1, "entradas": [...]}`. Leitura: chave ausente → caderno vazio; JSON quebrado ou versão diferente →
   `Ilegivel`: o app copia o texto original para `CHAVE_CADERNO_ILEGIVEL = "olimpic.caderno-de-erros.v1.ilegivel"`,
   registra `log::warn!` e começa vazio (nunca apaga o dado do aluno sem cópia). Gravação: a cada mudança do caderno
   (no quadro seguinte, com `flush`) e no `App::save`.
10. **Teclado e foco:** atalhos do motor (P, V, A, +, −, S, F) e o novo C (caderno) são **ignorados enquanto um campo
    de texto tem o foco** (`ctx.text_edit_focused()`). Alternativas pelas teclas **1 a 5** (A a E), e não pelas letras,
    porque A já é "Avançar etapa". O campo numérico recebe o foco quando o motor chega à pergunta **andando** (fim do
    passo anterior, "Seguir a aula" ou "Pular pergunta"); num **salto** (voltar/avançar etapa) não, para os atalhos
    continuarem valendo. Enter no campo responde; Esc tira o foco. Quando a pergunta se encerra, o foco vai para "Seguir
    a aula" (Enter ou espaço seguem).
11. **Botões:** "Pular pergunta" fica habilitado só em `AguardandoResposta` com a pergunta **não** encerrada;
    encerrada, o aluno segue por "Seguir a aula" (no painel). O botão do caderno (`"Caderno de erros ({n})"` /
    `"Fechar caderno"`, atalho C) existe sempre, com ou sem aula. Abrir o caderno pausa a aula se ela está correndo
    (`Abertura`/`Andando`, não pausada); fechar retoma só se foi o caderno que pausou.
12. **Painel (prioridade):** caderno aberto → visão do caderno; senão, pergunta ativa → painel de resposta; senão,
    aula `Concluida` → resumo; senão, nada (as carteiras ficam livres). O painel absorve cliques e arrastes enquanto
    aparece.

## Fora do escopo
- Tela e trilha de revisão espaçada, domínio por tópico, painel de prontidão (item 13). Aqui só a agenda e a regra de
  saída, mais a revisão "de passagem" da regra 7.
- Aula de comentário, escrever o erro do aluno na lousa, contar erros por mês com alerta (6.2) — a visão mostra só a
  contagem por tipo.
- Campos que o aluno escreve na página do caderno (solução própria, ideia-chave em uma frase, variação criada — itens 4
  a 6 do modelo da 6.2), editar ou apagar entradas, exportar/importar.
- A regra "deslize isolado de conta não entra" (6.2): o ROADMAP pede "toda questão errada vai para o caderno".
- Perfis de aluno (item 14): a entrada guarda o **nome** do aluno; a separação por perfil virá com migração de versão.
- Respostas discursivas, relógio de prova, sorteio de perguntas.
- A aula piloto (item 8). A fixture mínima continua em uso.
- Mudar o desenho do quadro, do professor ou a ordem dos 6 botões da faixa.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Numero::ler`, `perto_de`, `RespostaNumerica::aceita` | `crates/olimpic-core/src/aula/{numero.rs,tipos.rs}` | Parser da entrada do aluno (com normalização por cima) e a **mesma** regra de comparação para acerto e para achar o erro ligado (extrair `RespostaNumerica::bate`, usada por `aceita` e pelo novo `erro_de`) |
| `ErroPrevisto`, `TipoErro::nome`, `Alternativa.erro`, `RespostaErrada`, `UsoPergunta`, `NivelPratica` | `aula/tipos.rs` | Diagnóstico do feedback e da entrada do caderno; `UsoPergunta::nome()` e `NivelPratica::nome()` entram na mesma tabela de `impl` |
| `Aula::perguntas()` | `aula/tipos.rs` | Totais por uso no resumo e "Item de saída 2 de 3" |
| `Motor::seguir` (gancho "Pular pergunta") e `EventoMotor::{Passo, Salto, Concluida}` | `crates/olimpic-core/src/motor/mod.rs` | "Seguir a aula" e "Pular pergunta" chamam `seguir`; `Regencia::traduzir` passa os eventos ao atendimento (chegou/saiu da pergunta, salto ou não) |
| `Regencia` (`reagir`, `executar`, `botoes`, `pedir`, `Botao`, `Comando`, `atalho`) | `motor/regencia.rs` | Dona do `Atendimento`; novo `Comando::AlternarCaderno`; `botao_caderno()` reaproveita `Botao`; feedback pede voz por `pedir` |
| `nome_serde` e o padrão de serde do `Numero` (texto ↔ tipo, erro em português) | `aula/tipos.rs`, `aula/numero.rs` | `Data` serializada como `"aaaa-mm-dd"` no mesmo padrão |
| `layout_sala`, `faixa_da_aula`, `Retangulo`, `conferir_invariantes`, `RESOLUCOES_DE_REFERENCIA` | `crates/olimpic-core/src/sala.rs` | Novos `botao_caderno` (recortado do bloco da legenda) e `painel`; invariantes estendidos |
| `ATALHOS`, `tratar_atalhos`, `comandar`, `EstadoCena::avancar` | `crates/olimpic-app/src/interacao.rs` | Tecla C entra na tabela única; guarda de `text_edit_focused`; nova tabela `TECLAS_ALTERNATIVAS` no mesmo arquivo |
| `rotular`, `para_rect`, `escrever_ajustado`, `fonte_que_cabe`, `desenhar_botoes_da_aula` | `crates/olimpic-app/src/cena.rs` | Botão do caderno desenhado pelo mesmo laço de botões (extrair `desenhar_botao(ui, rect, &Botao) -> Response`, 2º uso) |
| `tema::tamanho_botao`, `razao_contraste` (teste) | `crates/olimpic-app/src/tema.rs` | Fonte do botão do caderno; contraste das cores novas |
| `comum::{cena, cena_com, no_instante, foco, sentar_pelo_teclado, layout_na_tela, na_tela, sem_no}` e `clicar`/`em_aula` (hoje privados em `tests/motor_aula.rs`) | `crates/olimpic-app/tests/` | **2º uso** de `clicar` e `em_aula` → mover para `tests/comum/mod.rs` |
| `teste_aux::minima` | `crates/olimpic-core/src/teste_aux.rs` | Testes unitários do atendimento e do caderno |

## Passos
1. **Peças do formato.** Em `aula/numero.rs`, trocar o erro `String` de `Numero::ler`/`inteiro` por
   `pub enum ErroNumero { Vazio, Invalido { parte: &'static str }, DenominadorZero, GrandeDemais }` com `Display`
   produzindo as mensagens de hoje ("número vazio", "{parte} inválido: só dígitos são aceitos", "denominador zero",
   "número grande demais (máximo …)"); o `Deserialize` continua com `"número inválido `{texto}`: {e}"`. Reexportar em
   `aula/mod.rs`. Em `aula/tipos.rs`: `Letra::TODAS`, `Letra::de_indice(usize) -> Option<Letra>`, `Letra::tecla()`
   ("1".."5"); `UsoPergunta::TODOS` e `UsoPergunta::nome()` ("Verificação", "Problema-âncora", "Variação", "Item de
   saída", "Prática"); `NivelPratica::nome()` ("base", "variação", "extensão"); `RespostaNumerica::bate(&self, alvo,
   n) -> bool` (usada por `aceita`) e `erro_de(&self, n) -> Option<&str>`; `MultiplaEscolha::erro_de(Letra)`;
   `Aula::erro_previsto(id) -> Option<&ErroPrevisto>` — arquivos: `crates/olimpic-core/src/aula/{numero.rs,tipos.rs,mod.rs}`
   — teste: `numero::tests::erros_tipados` (`"1/0"` → `DenominadorZero`, `"abc"` → `Invalido`, `""` → `Vazio`,
   `"10000000000"` → `GrandeDemais`); `aula::erro` linha 278 (mensagem `"número inválido `1/0`: denominador zero"`)
   passa sem mudança (prova de que o texto não mudou); `tipos::tests::erro_de_usa_a_regra_de_aceita` (com tolerância
   `"0,05"` e erro em `"10"`, `"10,04"` liga ao erro e `"10,1"` não; sem tolerância só `"10"`); `letras_e_nomes`
   (ordem, teclas, `de_indice(5) == None`). Falham sem o passo porque os itens não existem.

2. **Data.** Criar `crates/olimpic-core/src/data.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord,
   Hash)] pub struct Data { dias: i32 }`, `EPOCA`, `civil(ano: i32, mes: u8, dia: u8) -> Option<Data>` (rejeita mês 13,
   31/04, 29/02 de ano não bissexto), `de_dias(i64) -> Option<Data>`, `ano_mes_dia()`, `mais_dias(u16)`,
   `Display` `"dd/mm/aaaa"`, serde como `"aaaa-mm-dd"` (erro customizado em português). Algoritmo de dias civis puro
   (sem relógio). Declarar `pub mod data;` em `lib.rs` — arquivos: `crates/olimpic-core/src/{data.rs,lib.rs}` — teste:
   `data::tests::{epoca_e_datas_conhecidas (1970-01-01 = 0, 2000-03-01 = 11017, 2026-12-05 = 20792), bissextos,
   mais_dias_atravessa_mes_e_ano (31/12/2026 + 1 = 01/01/2027; 05/12/2026 + 30 = 04/01/2027), serde_ida_e_volta_e_rejeita}`.

3. **Avaliação e entrada do aluno.** Criar `crates/olimpic-core/src/avaliacao.rs`:
   - `pub enum ErroEntrada { Vazia, NaoENumero, DenominadorZero, GrandeDemais }` com `mensagem(&self, texto) -> String`
     (textos: "Digite a sua resposta.", "Não entendi “{texto}”. Escreva um número como 8, -3, 3/4 ou 0,75.",
     "Não existe fração com denominador 0.", "Esse número é grande demais. Confira a conta.") e
     `pub const DICA_ENTRADA: &str = "ex.: 8, -3, 3/4 ou 0,75"`;
   - `pub fn ler_resposta_numerica(texto: &str, unidade: Option<&str>) -> Result<Numero, ErroEntrada>`: tira espaços
     das pontas, tira a `unidade` do fim (sem diferenciar maiúsculas), troca "−" (U+2212) e "–" por "-", tira "+" da
     frente e os espaços internos, e chama `Numero::ler` mapeando `ErroNumero`;
   - `pub enum RespostaDada { Alternativa(Letra), Numero { valor: Numero, texto: String } }` com
     `texto(&Pergunta) -> String` ("A) 10" ou o texto digitado, com a unidade se houver);
   - `pub fn resposta_certa(&Pergunta) -> String` ("E) Não existem dois inteiros assim" ou "12", com unidade);
   - `pub struct Avaliacao<'a> { pub correta: bool, pub erro: Option<&'a ErroPrevisto> }` e
     `pub fn avaliar<'a>(aula: &'a Aula, p: &Pergunta, r: &RespostaDada) -> Result<Avaliacao<'a>, Incompativel>`
     (regra 2; letra numa numérica ou número numa múltipla escolha dá `Incompativel`);
   - `pub fn tentativas(uso: UsoPergunta) -> u8` (regra 1).
   Declarar `pub mod avaliacao;` — arquivos: `crates/olimpic-core/src/{avaliacao.rs,lib.rs}` — testes unitários com a
   mínima: `le_formatos_do_aluno` ("8", "-3", "−3", "3/4", "3 / 4", "0,75", "0.75", "+8", "12 cm" com unidade "cm"),
   `rejeita_com_mensagem_clara` (as 4 mensagens exatas), `mc_certa_e_errada_com_erro` (v2: E certa; A → `e-soma-metade`;
   B → sem erro), `numerica_liga_ao_erro` (a1: "12" certa, "10" → `e-soma-metade`, "24" → `e-esquece-dividir`, "11" →
   emergente, "24/2" certa), `incompativel`, `tentativas_por_uso`, `textos_de_resposta`.

4. **Caderno de erros.** Criar `crates/olimpic-core/src/caderno.rs` com `EntradaCaderno` (campos da regra 7, serde),
   `ChaveCaderno { aluno, aula_id, pergunta_id }`, `CadernoErros` (`Vec` em ordem de registro, nunca `HashMap`
   iterado) e:
   - `registrar_erro(&mut self, dados: NovoErro, hoje: Data) -> bool` (true se a entrada é nova);
   - `registrar_revisao(&mut self, chave, acertou: bool, hoje) -> Option<Revisao>` (`Revisao { acertos_seguidos, saiu }`);
   - `buscar(&ChaveCaderno)`, `ativas()`, `vencidas(hoje)`, `contagem_por_tipo()` (ordem de `TipoErro`, mais "não
     previsto"), `EntradaCaderno::proxima_revisao() -> Option<Data>`;
   - `REVISOES_DIAS`, `ROTULOS_REVISAO = ["+1 dia", "+1 semana", "+1 mês"]`, `ACERTOS_PARA_SAIR`, `VERSAO_CADERNO = 1`,
     `CHAVE_CADERNO`, `CHAVE_CADERNO_ILEGIVEL`;
   - `para_json(&self) -> String`, `pub enum Leitura { Vazio, Lido(CadernoErros), Ilegivel { motivo: String } }` e
     `pub fn ler_guardado(texto: Option<&str>) -> Leitura` (regra 9);
   - `pub fn visao(&CadernoErros, hoje) -> VisaoCaderno { titulo: "Caderno de erros", resumo, por_tipo, vazio:
     Option<&'static str>, itens: Vec<ItemCaderno { cabecalho, linhas }> }`: ativas ordenadas pela próxima revisão
     (vencidas primeiro); cabeçalho `"{aluno} · {aula_titulo} · {dd/mm/aaaa}"`; linhas "Enunciado: …", "Sua resposta: …
     · Resposta certa: …", o diagnóstico (mesmo texto do feedback, função única `avaliacao::texto_diagnostico`),
     "Solução: {explicacao}", `"Acertos seguidos: {k} de 3 · próxima revisão: {data} ({rótulo})"` com " — vencida"
     quando `hoje >` a data; vazio = `"Seu caderno de erros está vazio."`; resumo `"{a} ativa(s) · {d} dominada(s)"`.
   Declarar `pub mod caderno;` — arquivos: `crates/olimpic-core/src/{caderno.rs,lib.rs}` — testes unitários:
   `primeiro_erro_cria_e_agenda_mais_1_dia`, `agenda_1_7_30_a_partir_da_base`, `tres_acertos_seguidos_saem`,
   `erro_na_revisao_zera_e_reagenda`, `novo_erro_em_entrada_que_saiu_reativa`, `nao_duplica_a_mesma_chave`,
   `serde_ida_e_volta` (`ler_guardado(Some(&c.para_json())) == Lido(c)`), `ilegivel_por_json_e_por_versao`
   (`"{"`, `{"versao": 2, "entradas": []}`), `ausente_e_vazio`, `visao_textos_exatos` (vazio e com 2 entradas, uma
   vencida), `contagem_por_tipo`.

5. **Atendimento (pergunta ativa, feedback, registro, domínio).** Criar `crates/olimpic-core/src/motor/atendimento.rs`
   com o doc das regras 1 a 12 e:
   - `pub enum EntradaAluno { Letra(Letra), Texto(String) }`, `pub enum ErroResposta { SemPergunta, Encerrada,
     Incompativel, Entrada(ErroEntrada), Repetida, Descartada }`;
   - `PerguntaAtiva { posicao, tentativas_usadas, respostas_tentadas, ultima: Option<Feedback>, mensagem_entrada:
     Option<String>, encerrada: bool }`;
   - `pub enum SituacaoFeedback { Correta, TenteDeNovo, Encerrada }`, `pub struct Feedback { pub situacao, pub
     titulo: String, pub linhas: Vec<String>, pub fala: String, pub erro: Option<String> /* id */, pub tipo:
     Option<TipoErro>, pub tentativas_restantes: u8 }` (regra 3);
   - `pub enum Desfecho { Acertou { tentativa: u8 }, Errou, Pulada }`, `RegistroAula { aluno, resultados: Vec<(String,
     UsoPergunta, Desfecho)> }`, `pub enum Dominio { Alcancado, NaoAlcancado, Incompleto }`, `ResumoAula { pub linhas:
     Vec<String>, pub dominio }` (regra 6);
   - `pub enum Foco { Entrada, Seguir }`;
   - `pub struct Atendimento { caderno: CadernoErros, registro: Option<RegistroAula>, pergunta: Option<PerguntaAtiva>,
     caderno_aberto: bool, foco: Option<Foco>, caderno_mudou: bool }` com `novo(caderno)`, `iniciar_aula(aluno: &str)`,
     `encerrar_aula()`, `chegou(posicao, aula, por_salto: bool)` (cria a pergunta ativa; pede `Foco::Entrada` se
     numérica e `!por_salto`), `saiu()`, `responder(aula, entrada, hoje) -> Result<&Feedback, ErroResposta>` (regras 1,
     2, 3, 5 e 7; no erro chama `caderno.registrar_erro`; no acerto vencido, `registrar_revisao`; ao encerrar pede
     `Foco::Seguir`), `pular()`, `visao_pergunta(aula) -> Option<VisaoPergunta>` (`cabecalho` "Item de saída 2 de 3 ·
     vale só a 1ª tentativa" / "Variação 1 de 4" / "Prática (nível base)", `enunciado`, `tentativa` "Tentativa 1 de 2",
     `alternativas: Vec<BotaoAlternativa { letra, rotulo: "A) 10", dica: "Tecla 1", habilitado }>` ou
     `numerica: Some(VisaoNumerica { unidade, dica: DICA_ENTRADA, rotulo_responder: "Responder" })`, `mensagem_entrada`,
     `feedback`, `rotulo_seguir: Option<"Seguir a aula">`), `resumo(aula) -> Option<ResumoAula>`, `caderno()`,
     `tomar_foco()`, `tomar_caderno_mudou()`, `encerrada()`.
   Declarar `mod atendimento;` e `pub use` em `motor/mod.rs` — arquivos: `crates/olimpic-core/src/motor/{atendimento.rs,mod.rs}`
   — testes unitários (data fixa `2026-12-05`, aula mínima): `acerto_na_primeira` (r1 "8": "Correto!", fala "Isso
   mesmo! 16 ÷ 2 = 8.", encerrada, caderno vazio); `erro_previsto_e_segunda_tentativa` (a1 "10": "Ainda não.", linhas
   com "Diagnóstico — Conceito: Divide a soma por 2 e acha os dois números iguais" e "Por quê: Ignora a diferença",
   fala = a `reacao`, 1 entrada no caderno; depois "12": "Correto!", desfecho `Acertou { tentativa: 2 }`, entrada
   continua); `duas_erradas_encerram_e_mostram_a_certa` ("A resposta certa é 12." e a explicação);
   `saida_vale_na_primeira` (s2 "8": "Não foi desta vez." direto); `entrada_invalida_e_repetida_nao_gastam_tentativa`;
   `letra_tentada_fica_desabilitada`; `erro_emergente` (a1 "11"); `pular_registra_pulada_ou_errou`;
   `registro_guarda_o_primeiro_desfecho` (refazer depois de `saiu`/`chegou` não muda); `dominio_2_de_3_e_incompleto`
   (3/3 e 2/3 alcançado, 1/3 não, 2 respondidos incompleto; textos exatos); `revisao_de_passagem_so_quando_vencida`
   (erro em 05/12, acerto em 05/12 não conta, em 06/12 conta: "Revisão do caderno de erros: 1 de 3 acertos
   seguidos."); `foco_so_quando_chega_andando`.

6. **Regência.** Em `motor/regencia.rs`: `Regencia` ganha `atendimento: Atendimento` e `pausado_pelo_caderno: bool`;
   `nova(aula)` usa caderno vazio e `com_caderno(aula, caderno)` o recebido. `reagir`: `AulaIniciada` →
   `iniciar_aula(nome)` com `alunos::aluno(id)` (nova `pub fn aluno(id) -> Option<&'static Aluno>` em `alunos.rs`;
   sem aluno, `"Aluno {n}"`); `AulaEncerrada` → `encerrar_aula()`. `traduzir`: `Passo` de pergunta →
   `chegou(pos, houve_salto_no_lote)`, outro `Passo`/`Concluida` → `saiu()`. Novos `responder(entrada, agora, hoje)`
   (pede `Falar{fala}` com a voz ligada), `seguir_aula(agora)` (só com a pergunta encerrada → `motor.seguir`),
   `legenda() -> Option<String>` (fala do feedback, senão `motor.legenda()`), `resumo()`, `atendimento()`,
   `botao_caderno() -> Botao`. `Comando::AlternarCaderno` (atalho "C", descrição "Abre ou fecha o caderno de erros")
   entra em `TODOS`; `executar` trata com ou sem motor (regra 11). `PularPergunta`: com a pergunta encerrada age como
   `seguir_aula`; senão `pular()` e `seguir`. `botoes()`: "Pular pergunta" habilitado pela regra 11 — arquivos:
   `crates/olimpic-core/src/motor/{regencia.rs,mod.rs}`, `crates/olimpic-core/src/alunos.rs` — testes unitários novos:
   `responder_pede_voz_da_fala`, `pular_desabilita_com_pergunta_encerrada`, `seguir_aula_so_depois_de_encerrada`,
   `caderno_pausa_e_retoma_so_se_pausou`, `caderno_abre_sem_motor`, `legenda_mostra_a_fala_do_feedback`,
   `salto_nao_pede_foco`; `atalhos_unicos` e os testes de hoje passam sem mudar asserções. Integração nova
   `crates/olimpic-core/tests/interacao_aluno.rs` (com `mod comum;`): `aula_inteira_respondida` percorre a mínima com
   relógio simulado respondendo todas as perguntas (certo, exceto a1 "10" e s2 "8") e confere o resumo exato
   ("Itens de saída: 2 de 3 certos — domínio alcançado.", "Problema-âncora: 1 de 1", …) e 2 entradas no caderno;
   `avancar_etapa_deixa_saida_incompleta`; `caderno_sobrevive_a_nova_aula` (encerrar e iniciar de novo mantém as
   entradas e zera o registro).

7. **Layout: botão do caderno e painel.** Em `sala.rs`: `LayoutSala` ganha `botao_caderno: Retangulo` e
   `painel: Retangulo`. Em `faixa_da_aula`, nos dois modos, o botão do caderno é recortado da **direita do bloco da
   legenda**: `largura = largura de um botão da grade`, altura = a do bloco; estado e legenda passam a usar o bloco
   menos `largura + vao`. O painel é `{ x: area.x, y: faixa_aula.base() + margem, largura: area.largura, altura:
   aviso.y − margem − y }` (a área de espera + carteiras). Novos `ROTULO_PAINEL = "Painel da aula"`,
   `LARGURA_ALTERNATIVA_MIN = 180.0` e `pub fn colunas_alternativas(largura) -> usize` (`n = floor(largura/180)`:
   ≥ 5 → 5; 3 ou 4 → 3; 2 → 2; senão 1) — arquivos: `crates/olimpic-core/src/sala.rs` — testes: `faixa_da_aula_livre`
   passa a conferir `botao_caderno` dentro da faixa e disjunto de estado, legenda e dos 6 botões;
   `painel_livre` (em `conferir_invariantes`, todas as resoluções e o mínimo): dentro do piso, sem sobrepor lousa,
   professor, faixa e aviso, contendo todas as carteiras e a espera; `colunas_alternativas_por_largura`. Os testes de
   `sala` existentes passam sem mudar asserções.

8. **Persistência e data no app.** No `Cargo.toml` da raiz, acrescentar `"persistence"` às features do `eframe` em
   `[workspace.dependencies]` (sem ela o nativo não tem `Storage`; no navegador o `LocalStorage` existe sempre). Criar
   `crates/olimpic-app/src/persistencia.rs` com
   `pub struct Carregado { pub caderno: CadernoErros, pub ilegivel: Option<String> /* texto original a preservar */ }`,
   `pub fn carregar(storage: Option<&dyn eframe::Storage>) -> Carregado` (usa `caderno::ler_guardado`; em `Ilegivel`,
   caderno vazio, `ilegivel = Some(texto)` e `log::warn!`), `pub fn preservar_ilegivel(storage: &mut dyn eframe::Storage,
   texto: String)` (grava em `CHAVE_CADERNO_ILEGIVEL`) e `pub fn salvar(storage: &mut dyn eframe::Storage, caderno:
   &CadernoErros)` (grava `CHAVE_CADERNO` e `flush`). O `OlimpicApp` guarda o `ilegivel` pendente e o grava no 1º `ui`
   (pelo `frame.storage_mut()`, já que o `CreationContext` só dá `&dyn Storage`), **antes** de qualquer `salvar`. Criar
   `crates/olimpic-app/src/hoje.rs` com `pub fn hoje() -> Data` (wasm: `web_sys::js_sys::Date::new_0()` →
   `Data::civil(ano, mês + 1, dia)`; nativo: `SystemTime::now()` → `Data::de_dias(segundos / 86400)`; falha → `Data::EPOCA`
   com `log::warn!`). Em `lib.rs`: `OlimpicApp::novo` carrega o caderno de `cc.storage` (`EstadoCena::com_caderno`), `ui` chama
   `estado.definir_hoje(hoje::hoje())` antes da cena e, se `estado.tomar_caderno_mudou()`, `persistencia::salvar`;
   `fn save` salva sempre; `fn persist_egui_memory` devolve `false` (o app não restaura foco nem estado da egui).
   `pub mod persistencia;` (os testes de tela usam) — arquivos: `Cargo.toml`, `Cargo.lock`,
   `crates/olimpic-app/src/{persistencia.rs,hoje.rs,lib.rs}` — testes unitários em `persistencia.rs` com
   `struct StorageFalso(BTreeMap<String, String>)` que implementa `eframe::Storage`: `ida_e_volta`, `ausente_da_vazio`,
   `ilegivel_preserva_copia_e_comeca_vazio`, `chave_versionada` (grava exatamente em `"olimpic.caderno-de-erros.v1"`).

9. **App: estado e teclado.** Em `interacao.rs`: `EstadoCena` ganha `hoje: Data` (padrão `Data::EPOCA`),
   `entrada_numerica: String`, `com_caderno(caderno)`, `definir_hoje`, `caderno()`, `tomar_caderno_mudou()`,
   `responder(EntradaAluno)` (limpa `entrada_numerica` quando a resposta foi aceita como tentativa), `seguir_aula()`.
   `ATALHOS` passa a `[(Key, Comando); 9]` com `(Key::C, Comando::AlternarCaderno)`. `tratar_atalhos`: retorna se
   `ui.ctx().text_edit_focused()`; sem motor, só `AlternarCaderno` age. Nova `pub const TECLAS_ALTERNATIVAS: [(Key,
   Letra); 5]` (Num1..Num5) e `tratar_teclas_alternativas(ui)` (só com pergunta de múltipla escolha não encerrada,
   caderno fechado e sem campo de texto em foco). Atualizar o doc de `tratar_atalhos` (a pendência do item 6 está
   resolvida) — arquivos: `crates/olimpic-app/src/{interacao.rs,lib.rs}` (`pub use interacao::TECLAS_ALTERNATIVAS`)
   — teste: passo 11.

10. **App: tema, painel e cena.** Em `tema.rs`: `PAINEL_FUNDO`, `PAINEL_BORDA`, `PAINEL_TEXTO`, `CORRETA`, `ERRADA`
    e `tamanho_painel(altura_painel)` / `tamanho_titulo_painel(altura_painel)`; teste `contraste_do_painel` (≥ 4,5 para
    `PAINEL_TEXTO`, `CORRETA` e `ERRADA` sobre `PAINEL_FUNDO`). Criar `crates/olimpic-app/src/painel.rs` com
    `pub(crate) fn desenhar(ui, estado: &mut EstadoCena, rect: Rect)`: registra um `interact` do retângulo todo (absorve
    clique e arraste), `rotular(ROTULO_PAINEL)`, fundo e `ScrollArea::vertical`, e desenha pela regra 12:
    - pergunta: cabeçalho, enunciado, linha de tentativa; múltipla escolha em `egui::Grid` com
      `sala::colunas_alternativas(largura)` colunas de `Button` com `rotulo`, `dica` e `habilitado`; numérica com
      `TextEdit::singleline(&mut estado.entrada_numerica).hint_text(dica)`, a unidade e o botão "Responder" (Enter com
      o campo em foco também responde); `mensagem_entrada` em `ERRADA`; bloco de feedback (título em `CORRETA`/`ERRADA`,
      linhas em `PAINEL_TEXTO`); "Seguir a aula" quando encerrada. Os pedidos de `tomar_foco()` viram `request_focus`
      no campo ou no botão. Encerrada, as alternativas e o campo somem (a resposta dada e a certa estão nas linhas);
    - resumo: título "Resumo da aula" (constante no core, `motor::TITULO_RESUMO`) e as linhas;
    - caderno: `caderno::visao(…, estado.hoje)`.
    Em `cena.rs`: extrair `desenhar_botao(ui, rect, &Botao) -> Response` de `desenhar_botoes_da_aula` e usá-lo também
    para o botão do caderno (desenhado **sempre**, depois dos avatares e antes dos botões da faixa na ordem do Tab;
    rótulo com quebra em até 2 linhas); chamar `tratar_teclas_alternativas` logo depois de `tratar_atalhos`; desenhar o
    painel depois dos botões da faixa e antes da lousa (um clique tratado no painel já aparece na legenda no mesmo
    quadro); a faixa usa `regencia.legenda()` no lugar de `motor.legenda()`. Estender `rotulos_dos_botoes_cabem_sem_truncar`
    com `rotulo_do_caderno_cabe_em_duas_linhas` ("Caderno de erros (99)" e "Fechar caderno" no `botao_caderno` de cada
    resolução e no mínimo) — arquivos: `crates/olimpic-app/src/{tema.rs,painel.rs,cena.rs,lib.rs}`.

11. **Testes de tela.** Mover `clicar` e `em_aula` de `tests/motor_aula.rs` para `tests/comum/mod.rs` e acrescentar
    `DIA = Data::civil(2026, 12, 5)`, `StorageFalso` (implementa `eframe::Storage`), `ir_para_pergunta(h, id)` (anda
    o relógio e clica "Pular pergunta" até a pergunta ativa ser `id`) e `campo(h)` (`get_by_role(Role::TextInput)`).
    Criar `crates/olimpic-app/tests/interacao_aluno.rs`:
    - `mc_certa_mostra_correto_e_segue` (v2, clique em "E) Não existem dois inteiros assim" → "Correto!"; "Pular
      pergunta" desabilitado; "Seguir a aula" → painel da v3);
    - `mc_errada_mostra_diagnostico_e_reacao_na_legenda` (v2 "A) 10" → "Ainda não.", a linha de diagnóstico, a legenda
      é a `reacao` "Testar 10 e 10, cuja diferença é 0 e não 4, e voltar ao diagrama", "A) 10" desabilitado, botão
      "Caderno de erros (1)"; depois "B) 12,5" → "Não foi desta vez." e "A resposta certa é E) Não existem dois inteiros
      assim.");
    - `teclas_1_a_5_respondem` (v2 tecla 5 → "Correto!"; v4 tecla 2 → diagnóstico de `e-soma-metade`);
    - `numerica_formatos_e_entrada_invalida` (r1 alcançada andando: o campo tem o foco; "abc" + Enter → mensagem exata,
      "Tentativa 1 de 2" continua, o campo volta a ter o foco; Backspace ×3, "16/2" + Enter → "Correto!");
    - `atalhos_ignorados_com_foco_no_campo` (em r1 com foco no campo, P, S, A e C não mudam nada; Esc e depois P pausa);
    - `salto_nao_rouba_o_foco` (A até a prática individual: s1 numérica e o campo **sem** foco; A de novo avança);
    - `saida_vale_na_primeira_e_resumo_mostra_dominio` (s1 "18", s2 "8", s3 tecla 1, pula p1–p3 → "Resumo da aula" e
      "Itens de saída: 2 de 3 certos — domínio alcançado.");
    - `caderno_pelo_botao_e_pela_tecla_c` (sem aula: "Caderno de erros (0)" → "Seu caderno de erros está vazio." e
      "Fechar caderno"; com aula correndo, C pausa e C de novo retoma);
    - `caderno_persiste_ida_e_volta` (erra a1 com `DIA`, `persistencia::salvar` num `StorageFalso`, nova cena com
      `EstadoCena::com_caderno(persistencia::carregar(Some(&falso)))`, abre o caderno → "Sua resposta: 10 · Resposta
      certa: 12" e a próxima revisão "06/12/2026");
    - `painel_nao_cobre_lousa_nem_faixa` (todas as `RESOLUCOES_DE_REFERENCIA`, em r1: o nó `ROTULO_PAINEL` coincide com
      `l.painel`, não cruza lousa, faixa nem aviso; enunciado, campo e "Responder" dentro dele; o botão do caderno dentro
      de `l.botao_caderno`);
    - `teclas_alternativas_batem_com_o_core` (`Key::NumN.symbol_or_name() == Letra::tecla()`).
    Arquivos: `crates/olimpic-app/tests/{interacao_aluno.rs,comum/mod.rs,motor_aula.rs}`. Os testes de
    `motor_aula`, `contagem_inicio`, `sentar_alunos` e `cena_sala` passam **sem mudar asserções** (só a mudança de
    `clicar`/`em_aula` para `comum`). Cada teste novo falha sem os passos 5 a 10 (os nós não existiriam).

12. **Documentação e ressalvas.** Doc de `aula/mod.rs`: nova seção "Como o aluno responde" (tentativas por uso, a
    `reacao` aparece **como fala do professor** na legenda e na voz — escrever como fala dirigida ao aluno —, o `erro`
    das alternativas e de `erros` numéricos liga o diagnóstico, erro sem vínculo é emergente). Regra 5 do doc de
    `motor/mod.rs`: "responder → feedback → Seguir a aula (`Regencia::seguir_aula`) ou Pular pergunta". `aulas/LEIA-ME.md`:
    uma linha apontando a seção nova. Ressalva **D11**: em `aula/erro.rs`, a descrição de `ReferenciaProva` passa a
    `"prova fora das provas-alvo, nível diferente do da prova ou ano fora da faixa"`. Ressalva **D12**: em
    `tests/fixtures/aulas-invalidas/pratica-niveis-2.json`, `"descricao"` passa a `"as três práticas todas `base` (p1 e
    p3 passam a base): faltam variacao e extensao"` — arquivos: `crates/olimpic-core/src/aula/{mod.rs,erro.rs}`,
    `crates/olimpic-core/src/motor/mod.rs`, `aulas/LEIA-ME.md`,
    `crates/olimpic-core/tests/fixtures/aulas-invalidas/pratica-niveis-2.json` — teste: `cargo run -q -p olimpic-core
    --bin validar-aula -- --regras | grep referencia-prova` mostra o texto novo; `validar_aula` passa (a descrição da
    fixture não é conferida, só o código da regra).

13. **Portão.** `source scripts/cargo-env.sh && bash scripts/check.sh --quick`; corrigir fmt/clippy (inclusive o clippy
    WASM de `hoje.rs`); commit no branch `feat/interacao-aluno`.

## Paralelismo
Sequencial, num único worktree (`../Olimpic-wt/interacao-aluno`). O app (passos 8 a 11) depende da API dos passos 1 a
7; os passos 2, 3, 4 e 5 mexem em `lib.rs`/`motor/mod.rs` e encadeiam tipos (`Data` → `caderno` → `atendimento` →
`regencia`); o passo 7 (layout) poderia ir à parte, mas é pequeno e o passo 11 o testa junto com o painel. Dividir
custaria congelar a API antes de testá-la na tela, e no máximo 2 agentes pesados podem compilar ao mesmo tempo.

## Ordem de merge
feat/interacao-aluno

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core data::` → ≥ 4 passando, 0 falhas.
- [ ] `cargo test -p olimpic-core avaliacao::` → ≥ 7 passando, 0 falhas.
- [ ] `cargo test -p olimpic-core caderno::` → ≥ 11 passando, 0 falhas.
- [ ] `cargo test -p olimpic-core motor::atendimento` → ≥ 12 passando; `cargo test -p olimpic-core motor::regencia` →
      todos os de hoje + ≥ 7 novos, 0 falhas.
- [ ] `cargo test -p olimpic-core --test interacao_aluno` → 3 passando.
- [ ] `cargo test -p olimpic-core sala` → todos passando, com `painel_livre` em `conferir_invariantes`.
- [ ] `cargo test -p olimpic-core` → 0 falhas (inclui `aula::erro` com a mensagem `"número inválido `1/0`:
      denominador zero"` inalterada).
- [ ] `cargo test -p olimpic-app --test interacao_aluno` → 11 passando.
- [ ] `cargo test -p olimpic-app --lib` → inclui `persistencia::tests` (4), `tema::tests::contraste_do_painel` e
      `cena::tests::rotulo_do_caderno_cabe_em_duas_linhas`, 0 falhas.
- [ ] `cargo test -p olimpic-app --test motor_aula --test contagem_inicio --test sentar_alunos --test cena_sala` → todos
      passando; `git diff main -- crates/olimpic-app/tests/{contagem_inicio,sentar_alunos,cena_sala}.rs` vazio e, em
      `motor_aula.rs`, só a remoção de `clicar`/`em_aula`.
- [ ] `grep -rnE "Instant|SystemTime|chrono|std::time" crates/olimpic-core/src` → nenhuma linha.
- [ ] `grep -rn "Color32::from_rgb" crates/olimpic-app/src | grep -v tema.rs` → nenhuma linha.
- [ ] `grep -rnE '"[^"]*(Correto!|Ainda não|Não foi desta vez|Seguir a aula|Caderno de erros|Fechar caderno|Responder|Sua resposta|Resumo da aula|Itens de saída|caderno de erros está vazio)[^"]*"' crates/olimpic-app/src`
      → nenhuma linha (textos vêm do core).
- [ ] `grep -n 'persistence' Cargo.toml` → 1 linha, nas features do `eframe` em `[workspace.dependencies]`;
      `grep -n 'eframe' crates/olimpic-*/Cargo.toml | grep -v workspace` → nenhuma versão fora do workspace.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- --regras | grep referencia-prova` → contém "nível diferente
      do da prova" (D11).
- [ ] `bash scripts/check.sh` passa: portão completo, com arquitetura do core sem UI, clippy WASM, `trunk build` e
      `smoke web: OK`.
- [ ] Manual (`bash scripts/app.sh serve`): sentar Ana; em "Quanto é metade de 16?" o painel aparece sobre as
      carteiras com o campo já em foco; "abc" + Enter mostra a mensagem; "16/2" + Enter mostra "Correto!" e "Isso
      mesmo! 16 ÷ 2 = 8." na legenda; "Seguir a aula" segue. Na âncora, "10" mostra "Ainda não.", o diagnóstico e a
      reação na legenda, e o botão vira "Caderno de erros (1)". Recarregar a página (F5), clicar no botão do caderno: a
      entrada continua lá (localStorage), com a próxima revisão para amanhã.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O campo numérico com foco automático engole os atalhos e quebra testes antigos que avançam com A até uma pergunta numérica (`quadro_final_cabe_nas_regioes`) | alta se ignorado | Regra 10: foco só quando o motor chega **andando**; salto não pede foco. Teste `salto_nao_rouba_o_foco` e os testes antigos sem mudança |
| Painel sobre as carteiras e a espera esconde avatares e rouba cliques de testes antigos | média | O painel só existe com pergunta ativa, resumo ou caderno aberto; nos testes antigos isso só acontece em perguntas, onde eles usam teclado ou botões da faixa. Se um teste antigo quebrar, o executor reporta em vez de mudar a asserção |
| Painel baixo (≈ 285 pt a 1280×720; ≈ 50 pt no mínimo 320×360) corta o conteúdo | alta no mínimo | `ScrollArea::vertical`; alternativas em até 5 colunas (`colunas_alternativas`); encerrada, as alternativas somem. Testes de geometria nas resoluções de referência; no mínimo só a presença dos nós |
| `get_by_label` exige rótulo único: o painel e a legenda podem repetir o mesmo texto | média | A fala da legenda nunca é igual a uma linha do painel ("Isso mesmo! {explicação}" ≠ explicação; a `reacao` não entra nas linhas); o enunciado do painel não tem o prefixo "Pergunta: " da legenda |
| Feature `persistence` muda o comportamento da egui (restaura memória e janela) ou pesa no build | baixa | `persist_egui_memory() → false`; o smoke web confere que o app inicia; `ron` é pequeno |
| localStorage indisponível (modo privado) ou cheio | baixa | O `eframe` só registra `log::warn!`; o caderno segue em memória na sessão; nada entra em pânico |
| Dado antigo ilegível sobrescrito na 1ª gravação | média | Regra 9: cópia em `CHAVE_CADERNO_ILEGIVEL` antes de começar vazio; teste `ilegivel_preserva_copia_e_comeca_vazio` |
| Kittest `type_text`/Enter num `TextEdit` não dispara o "perdeu o foco com Enter" | média | O botão "Responder" é o caminho principal do teste de formatos; Enter é testado à parte, e o executor ajusta para `key_press(Enter)` + `run()` |
| Botão do caderno estreito no mínimo (≈ 100 pt) | média | Quebra em até 2 linhas na altura do bloco da legenda (≥ 48 pt); teste `rotulo_do_caderno_cabe_em_duas_linhas` |
| Regência cresce demais (regencia.rs já tem 600 linhas) | média | A lógica nova mora em `atendimento.rs`; a regência só delega |
| Data local x UTC no nativo | baixa | Documentado (regra 8); o produto roda no navegador, onde a data é local |

## Ressalvas pendentes afetadas
- **formato-aula D11 (minor)**: resolvida no passo 12 (descrição de `referencia-prova` cita a checagem de nível).
- **formato-aula D12 (nit)**: resolvida no passo 12 (descrição da fixture `pratica-niveis-2.json` fala em três práticas).
- Pendência registrada no item 6 (atalhos com campo de texto em foco): resolvida nos passos 9 e 11.
