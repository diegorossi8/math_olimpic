# Plano: simulados-e-historico

**Item do roadmap:** 12 — Banco de problemas e simulados (onda 7 de `docs/planos/banco-e-simulados.md`): tela de escolha
com os simulados completos (tempo e número oficiais) e o **treino** por estilo ou por tópico, com tempo proporcional
(objetivo e discursivo); **histórico** das provas feitas (nota, tempo usado, data injetada, pausa, tempo esgotado),
guardado no navegador em formato versionado no core e lido de volta; a tela do histórico na sala de prova.
**Tipo de entrega:** ui (com parte `codigo` no core: `historico.rs`, `guardado.rs`, treino e sala de prova)
**Data:** 2026-12-08

**Quando começar:** o worktree só é criado **depois do merge de `feat/caderno-provas`** (onda 6), que entra depois de
`feat/banco-opm-1`. Não há como antecipar: esta feature edita os mesmos arquivos que `caderno-provas` está mudando —
`src/prova/sala.rs` (a entrega única dos erros vira a conclusão única), `src/prova/visao.rs`, `src/discursiva/visao.rs`,
`src/caderno/{mod.rs,provas.rs}` (que nascem lá), `crates/olimpic-app/src/{interacao.rs,persistencia.rs}`. O
aceite do item ("cada simulado mostra o tempo oficial: 2h30, 3h, 1h40, 4h30, 4h30") também precisa do `opm-1`
embutido. O plano é escrito contra a API de `docs/planos/caderno-provas.md` (`ProvaFeita { aluno, origem, titulo }`,
`Origem::{Simulado, Treino}` com serde kebab-case, `aluno_da_prova`, `titulo_do_treino`, `ID_DO_BANCO`,
`SalaDeProva::tomar_erros_para_o_caderno`, o campo `caderno_pendente`, `EstadoCena::levar_erros_da_prova`,
`Regencia::registrar_no_caderno`, `MapaValido::nome_do_topico`). Antes de começar, o executor lê a API mergeada; se um
nome ou assinatura diferir deste plano, usa o real e registra no commit (antigo, real, onde).

## Objetivo
Na sala de prova, o aluno escolhe um simulado completo ou monta um treino (estilo, tópico opcional e 2 tamanhos, com o
tempo proporcional ao oficial), faz a prova como hoje, e cada prova que chega ao resultado entra no **histórico de
provas** — data, aluno, título, nota pela regra oficial, tempo usado, pausas, tempo esgotado, acertos ou pontos por
tópico —, gravado no navegador (`olimpic.historico-de-provas.v1`) e lido de volta ao recarregar; o botão "Histórico de
provas" da escolha mostra a lista, da mais recente para a mais antiga. As questões erradas do treino vão ao caderno com
a origem "treino" (o que `caderno-provas` deixou pronto no core).

## Fora do escopo
- Painel de prontidão por prova, domínio por tópico, revisão espaçada e sugestão de treino pelos erros: item 13. Aqui o
  histórico só **guarda** o que o item 13 vai ler (formato fixado por teste com o JSON literal).
- Perfis, escolher o aluno na capa, filtrar o histórico por aluno, apagar ou exportar o histórico: item 14. O histórico
  guarda o aluno pela regra de `caderno-provas` (o primeiro sentado, ou "Aluno").
- Guardar a prova em andamento (DECISÃO 3: recarregar perde; a capa avisa) e retomar uma correção discursiva.
- Treino que mistura estilos, treino "só o que errei" e treino sem relógio.
- Conteúdo: nenhum arquivo de `banco/`, `crates/olimpic-core/tests/comum/`, `crates/olimpic-core/tests/banco_*/`.
- Mudar a versão do caderno (`VERSAO_CADERNO` e `CHAVE_CADERNO` ficam): a leitura passa a usar a peça comum, com o mesmo
  comportamento e as mesmas mensagens.

## Decisões de comportamento (fonte única: doc de `src/historico.rs`, de `src/prova/treino.rs` e de `src/prova/sala.rs`)
- **Escolha:** três blocos na mesma tela, nesta ordem: "Simulados" (os itens de hoje, um por simulado, com número de
  questões e duração oficial), `TITULO_TREINOS` = "Treino por estilo ou tópico" (um botão por estilo que tem ao menos
  uma questão no banco, na ordem de `Estilo::TODOS`, com o texto `titulo_do_treino(estilo)`, ex.: "Treino — OBMEP
  Nível 1 — 1ª fase") e o botão `ROTULO_HISTORICO` = "Histórico de provas". "Voltar à sala" continua no alto.
- **Questões do treino:** as do estilo, do **tipo do estilo** (`estilo.formato().tipo`: objetivas na OBMEP 1ª fase e no
  Canguru, discursivas na OBMEP 2ª fase, OBM e OPM), de todas as listas do banco, sem repetir id; com tópico, só as do
  tópico. Sorteio por `treino::sortear` com a semente que o app passa (`semente_do_instante(agora, hoje)`); depois, em
  ordem de valor (Canguru 3, 4, 5; OPM crescente).
- **Tamanhos do treino:** `quantidades(formato, disponiveis)` = ⌈n/4⌉ e ⌈n/2⌉ do número oficial `n`, só os que cabem em
  `disponiveis`, sem repetir; se nenhum cabe e há questão, só `disponiveis`; sem questão, nenhum (o tópico nem aparece).
  Números: OBMEP 1ª fase 5 e 10 (38 e 75 min), Canguru 6 e 12 (25 e 50 min), OBMEP 2ª fase 2 e 3 (60 e 90 min), OBM 2 e
  3 (108 e 162 min), OPM 2 e 4 (78 e 155 min). Tempo: `minutos_proporcionais` (arredonda para cima).
- **Capa do treino:** título `titulo_do_treino(estilo)`; bloco "Tópico" com `ROTULO_TODOS_OS_TOPICOS` ("Todos os
  tópicos (20 questões)") e um botão por tópico com questão do estilo, na ordem da 1ª aparição no banco ("Frações (2
  questões)", nome pelo mapa); bloco "Quantas questões" com um botão por tamanho ("5 questões · 38 min"); a linha
  `"Escolhido: <tópico> · <n> questões · <duração>"` (o estado em texto, nunca só pelo `selected`); as linhas de
  `linhas_da_capa_do_treino`; "Começar o treino", "Outros simulados" e "Voltar à sala". Ao abrir: todos os tópicos e o
  menor tamanho. Trocar o tópico volta ao menor tamanho que cabe nele.
- **Linhas da capa do treino** (`linhas_da_capa_do_treino(estilo, n)`): "5 questões de múltipla escolha (A a E),
  sorteadas do banco" ou "2 questões discursivas, sorteadas do banco"; "Duração: 38 min (a prova oficial tem 2h30 para
  20 questões)"; a linha dos valores e a da regra **do treino** (Canguru: a regra do simulado e "no treino não se somam
  os 24 pontos de partida"; OPM com `n` ≤ 5: "Todas as questões contam (no simulado, só as 5 maiores notas)"; as outras,
  a do simulado); calculadora; `AVISO_DISCURSIVA` na discursiva; `AVISO_RECARREGAR`. Montadas pelas mesmas funções da
  capa do simulado (nada de frase duplicada).
- **Conclusão única:** a sala entra no resultado num ponto só (`conferir_fim`); ali o flag de `caderno-provas`
  (`caderno_pendente`) passa a se chamar `conclusao_pendente`, e `tomar_erros_para_o_caderno` vira
  `tomar_conclusao(aluno, hoje, mapa) -> Option<Conclusao { erros, registro }>`: os erros do caderno **e** o registro
  do histórico saem juntos, uma vez por prova. Sair da correção sem concluir não registra nada. Treino e simulado
  registram igual; o treino grava `origem = Treino`, sem `lista`, e com o `topico` se houve.
- **Registro (`RegistroDeProva`, serde, campos em snake_case como o caderno):** `aluno`, `data` (`Data`, "aaaa-mm-dd"),
  `origem` (`"simulado"` | `"treino"`), `estilo` (`"obmep-f1"`…), `lista` (id do simulado; ausente no treino), `titulo`,
  `topico` (ausente se todos), `questoes` (ids, na ordem da prova), `nota` e `nota_maxima` (`Numero`, ex.: `"141/2"`),
  `segundos_usados` (inteiro, arredondado), `motivo` (`"entregue"` | `"tempo-esgotado"`), `pausas`, `por_topico`
  (`[{topico, obtido, total}]`: acertos e questões na objetiva, pontos e valor na discursiva — a unidade sai do tipo do
  estilo), `pendentes` (critérios sem autoavaliação; 0 na objetiva; `#[serde(default)]`).
- **Arquivo guardado:** `{"versao": 1, "provas": [...]}` na chave `CHAVE_HISTORICO` = `"olimpic.historico-de-provas.v1"`;
  ilegível (JSON quebrado ou outra versão): começa vazio, a cópia vai para `"olimpic.historico-de-provas.v1.ilegivel"`
  e nada se apaga (mesma regra do caderno, pela mesma peça `guardado::ler_versionado`).
- **Tela do histórico:** título "Histórico de provas"; vazio: `HISTORICO_VAZIO` = "Nenhuma prova feita ainda."; um item
  por prova, **da mais recente para a mais antiga** (ordem inversa do registro), cabeçalho
  `"08/12/2026 · Simulado 1 – OBMEP Nível 1, 1ª fase · Nota: 14 de 20"` (treino com tópico: `"… · Treino — OBMEP Nível
  1 — 1ª fase · Frações · Nota: 3 de 5"`), e, aberto (clique, como no resultado), as linhas: `"Aluno: Bruno"`, as de
  `linhas_do_tempo`, `AVISO_AUTOAVALIACAO` e `texto_dos_pendentes` (só discursiva), `TITULO_POR_TOPICO` ou
  `TITULO_PONTOS_POR_TOPICO` e as linhas `linha_do_topico`. "Outros simulados" volta à escolha. A lista é montada quando
  o aluno abre a tela (o histórico não muda enquanto ele a lê).
- **Persistência no app:** o histórico mora no `EstadoCena` (como o caderno mora na regência); é gravado no fim do
  quadro em que mudou e no `save` do eframe; os dois guardados ilegíveis são copiados antes da 1ª gravação.
- **Semente:** `semente_do_instante(agora: f64, hoje: Data) -> u64` no core (mesma entrada → mesma semente; instantes
  diferentes → sementes diferentes). O app só passa `agora` e `hoje`; nenhum número aleatório é lido no core.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `treino::{PedidoTreino, questoes_disponiveis, sortear, minutos_proporcionais}`, `Prova::treino`, `ProvaDiscursiva::treino` | `src/prova/treino.rs`, `src/prova/mod.rs`, `src/discursiva/mod.rs` | O treino inteiro; muda só o filtro de tipo e entram `topicos_disponiveis`, `quantidades`, `semente_do_instante` |
| Leitura defensiva do caderno (`CabecalhoLido`, `ArquivoLido`, `Leitura`, `ler_guardado`) | `src/caderno/mod.rs` | **Extraída** (2º uso: histórico) para `src/guardado.rs` (`Leitura<T>`, `ler_versionado`); o caderno delega e as mensagens não mudam |
| Persistência do app (`carregar`, `preservar_ilegivel`, `salvar`, `ArmazemEmMemoria`, `persistir` de `lib.rs`) | `crates/olimpic-app/src/{persistencia.rs,lib.rs}` | **Generalizada** (2º guardado): uma leitura e uma gravação por chave, usadas pelo caderno e pelo histórico |
| `FormatoOficial::duracao_rotulo` | `src/banco/estilo.rs` | **Extraída** a conta para `rotulo_de_minutos(m)` (2º uso: "38 min", "1h15" do treino) |
| Duração do simulado (`minutos × 60`) em `Prova::simulado` e `FolhaDiscursiva::simulado`; a do treino em `Prova::treino` | `src/prova/mod.rs`, `src/discursiva/folha.rs` | **Extraída** para `treino::duracao(estilo, modo, n) -> f64` (3º uso: `FolhaDiscursiva::treino`) |
| `"{nome}: {obtido} de {total}"` por tópico | `src/prova/visao.rs` (`visao_resultado`) e `src/discursiva/visao.rs` (`visao_resultado_discursivo`) | **Extraída** para `linha_do_topico(mapa, topico, obtido, total)` (3º uso: histórico) |
| `por_topico_em_ordem` sobre `(topico, pontos, valor)` da discursiva | `src/discursiva/visao.rs` | Vira `ResultadoDiscursivo::por_topico()` (2º uso: registro do histórico) |
| `linhas_do_tempo`, `Encerramento`, `MotivoEntrega`, `texto_da_nota`, `titulo_e_nota_do_resultado`, `ItemResultado`, `quantas`, `linhas_da_capa`, `linha_dos_valores`, `linha_da_regra`, `AVISO_*`, `ROTULO_VOLTAR_LISTA` | `src/prova/{tempo.rs,nota.rs,visao.rs}` | Linhas da capa do treino e do histórico, sem texto novo para o que já existe |
| `AVISO_AUTOAVALIACAO`, `texto_dos_pendentes`, `TITULO_PONTOS_POR_TOPICO` | `src/discursiva/{resultado.rs,visao.rs}` | Linhas do histórico das discursivas |
| `ProvaFeita`, `Origem`, `aluno_da_prova`, `titulo_do_treino`, `erros_da_prova_{objetiva,discursiva}` | `src/caderno/provas.rs` (onda 6) | Identidade da prova concluída (ganha `lista` e `topico`), os erros da conclusão e o título do treino |
| `Data` (Display `dd/mm/aaaa`, serde `aaaa-mm-dd`), `Numero` (serde) | `src/data.rs`, `src/aula/numero.rs` | Data e nota do registro |
| `teste_aux::{simulado_de_teste, banco_minima}` | `src/teste_aux.rs` (só leitura) | Testes unitários do treino, da sala e do histórico |
| `rolavel`, `botao`, `botao_se`, `resultado` (itens que abrem), `Tamanhos`, `Acao`, `painel::texto`, `tema::*` | `crates/olimpic-app/src/{prova.rs,painel.rs,tema.rs}` | Desenho da escolha, da capa do treino e do histórico; nenhuma cor nova |
| `na_sala_de_prova`, `abrir_simulado`, `item_da_lista`, `lista_embutida`, `na_folha`, `existe_com`, `clicar`, `clicar_rolando`, `no_instante`, `sentados`, `dia`, `armazem` | `crates/olimpic-app/tests/comum/mod.rs` | Testes de tela |

## Arquivos (lista fechada)
Core:
- `crates/olimpic-core/src/guardado.rs` (novo): `Leitura<T>`, `ler_versionado`, testes.
- `crates/olimpic-core/src/historico.rs` (novo): `RegistroDeProva`, `PontosDoTopico`, `HistoricoDeProvas`, constantes,
  `ler_guardado`, `para_json`, `visao`, testes.
- `crates/olimpic-core/src/lib.rs` (`pub mod historico;`, `pub(crate) mod guardado;`).
- `crates/olimpic-core/src/caderno/mod.rs` (`Leitura` = `guardado::Leitura<CadernoErros>`; `ler_guardado` delega).
- `crates/olimpic-core/src/caderno/provas.rs` (`ProvaFeita` ganha `lista` e `topico`).
- `crates/olimpic-core/src/banco/estilo.rs` (`rotulo_de_minutos`).
- `crates/olimpic-core/src/prova/treino.rs` (tipo do estilo, `duracao`, `topicos_disponiveis`, `quantidades`,
  `semente_do_instante`).
- `crates/olimpic-core/src/prova/mod.rs` (`Prova::simulado`/`treino` usam `treino::duracao`).
- `crates/olimpic-core/src/prova/tempo.rs` (`MotivoEntrega` com serde kebab-case).
- `crates/olimpic-core/src/prova/sala.rs` (treino, histórico, conclusão única).
- `crates/olimpic-core/src/prova/visao.rs` (escolha com treinos e histórico, capa do treino, `linha_do_topico`).
- `crates/olimpic-core/src/discursiva/folha.rs` (`FolhaDiscursiva::treino`).
- `crates/olimpic-core/src/discursiva/resultado.rs` (`ResultadoDiscursivo::por_topico`).
- `crates/olimpic-core/src/discursiva/visao.rs` (usa `por_topico` e `linha_do_topico`).
- `crates/olimpic-core/tests/historico.rs` (novo).
- Condicional: `crates/olimpic-core/tests/caderno_provas.rs` (só a troca mecânica de `tomar_erros_para_o_caderno` por
  `tomar_conclusao`, se o teste da onda 6 a chamar; nenhuma asserção muda).

App:
- `crates/olimpic-app/src/simulados.rs` (novo): escolha (movida de `prova.rs`), capa do treino, histórico.
- `crates/olimpic-app/src/prova.rs` (desvio para as etapas novas; `escolha` sai daqui).
- `crates/olimpic-app/src/interacao.rs` (`AcaoProva` novas, histórico no estado, conclusão única).
- `crates/olimpic-app/src/persistencia.rs` (leitura e gravação por chave; histórico).
- `crates/olimpic-app/src/lib.rs` (`mod simulados;`, carrega e grava os dois guardados).
- `crates/olimpic-app/tests/simulados_e_historico.rs` (novo).
- Condicional: `crates/olimpic-app/tests/comum/mod.rs` (só auxiliar usado pela 2ª vez) e
  `crates/olimpic-app/tests/caderno_provas.rs` (troca mecânica do nome, como no core).

Nada em `banco/`, `crates/olimpic-core/tests/comum/`, `crates/olimpic-core/tests/banco_*/`, `src/banco/{mod.rs,tipos.rs,
validar.rs}`, `src/discursiva/mod.rs`, `src/prova/{nota.rs,resultado.rs}`, `src/motor/`, `cena.rs`, `tema.rs`,
`prova_discursiva.rs`.

## Passos

1. **Guardado versionado num lugar só** — arquivos: `src/guardado.rs`, `src/caderno/mod.rs`, `src/lib.rs`.
   - `pub enum Leitura<T> { Vazio, Lido(T), Ilegivel { motivo: String } }` e `pub(crate) fn ler_versionado<A:
     DeserializeOwned>(texto: Option<&str>, versao: u32, nome: &str) -> Leitura<A>`: o corpo de hoje de
     `caderno::ler_guardado` (cabeçalho, versão, arquivo), com a mensagem `"versão {v} do {nome}; este app lê a versão
     {versao}"` ("do caderno" continua igual). `Leitura::map`. Doc: a regra 9 do atendimento (nunca apagar o dado).
   - `caderno`: `pub type Leitura = crate::guardado::Leitura<CadernoErros>;` e `ler_guardado` delega (o app continua
     escrevendo `Leitura::Lido(c)`). `CabecalhoLido` sai do caderno.
   - Testes em `guardado.rs`: `vazio_quebrado_outra_versao_e_lido` (com um `struct` de teste de um campo). Os testes de
     `caderno::` passam **sem mudança** (inclusive o `le_caderno_v1_de_antes_das_provas` da onda 6).
     `grep -rn "struct CabecalhoLido" crates/olimpic-core/src` → só `guardado.rs`.

2. **Duração e rótulo de minutos num lugar só; folha discursiva de treino** — arquivos: `src/banco/estilo.rs`,
   `src/prova/treino.rs`, `src/prova/mod.rs`, `src/discursiva/folha.rs`.
   - `pub fn rotulo_de_minutos(m: u32) -> String` (o corpo de `duracao_rotulo`, que passa a chamá-la). Teste
     `rotulo_de_minutos_curto_e_longo` (38 → "38 min", 75 → "1h15", 180 → "3h", 155 → "2h35"); `duracao_rotulo` igual.
   - `pub fn duracao(estilo: Estilo, modo: Modo, n: usize) -> f64` (simulado: `minutos × 60`; treino:
     `minutos_proporcionais × 60`). `Prova::simulado`, `Prova::treino` e `FolhaDiscursiva::simulado` passam a usá-la;
     `pub fn FolhaDiscursiva::treino(estilo, questoes: Vec<Questao>, inicio) -> Result<_, ErroDiscursiva>` (sobre
     `ProvaDiscursiva::treino`), com a montagem dos campos num `fn nova(prova, inicio)` privado (um só lugar para as
     duas).
   - Testes: `treino_discursivo_dura_o_proporcional` (folha: OBM 2 questões → `restante(T0)` = 6480; OPM 2 → 4680);
     `duracao_de_simulado_e_treino` (ObmepF1 simulado 9000; treino 5 → 2280). Os testes atuais de `prova::` e
     `discursiva::` passam sem mudança. `grep -rn "minutos) \* 60" crates/olimpic-core/src` → só `treino.rs`.

3. **Treino por estilo e tópico** — arquivo: `src/prova/treino.rs`.
   - `questoes_disponiveis` filtra `q.tipo() == estilo.formato().tipo` (doc do módulo diz que o treino agora é dos dois
     tipos). `pub fn topicos_disponiveis(listas, estilo) -> Vec<(String, usize)>` (tópico e quantas, na ordem da 1ª
     aparição, sem repetir id de questão). `pub fn quantidades(formato: &FormatoOficial, disponiveis: usize) ->
     Vec<usize>` e `pub fn semente_do_instante(agora: f64, hoje: Data) -> u64` (regras em "Decisões").
   - Testes: `filtra_estilo_e_topico` muda **só** a linha "discursivas nunca entram": agora
     `questoes_disponiveis(&listas, ObmepF2, None)` sem a lista discursiva continua vazio, e um teste novo
     `discursivas_entram_no_treino_discursivo` (com `simulado_de_teste(Obm)`: 5 questões, todas discursivas; e a
     objetiva nunca entra num estilo discursivo); `topicos_disponiveis_em_ordem_com_contagem`;
     `quantidades_por_estilo` (os 5 pares de "Decisões" com `disponiveis` grande; ObmepF1 com 7 → `[5]`, com 3 → `[3]`,
     com 0 → `[]`); `semente_do_instante_muda_com_o_instante` (iguais para a mesma entrada; T0 e T0 + 0,001 diferentes;
     outro dia, diferente); `treino_discursivo_sorteado_em_ordem_de_valor` (OPM de teste, 4 questões: valores não
     decrescem).

4. **Histórico no core** — arquivos: `src/historico.rs`, `src/prova/tempo.rs`, `src/discursiva/resultado.rs`,
   `src/prova/visao.rs`, `src/discursiva/visao.rs`, `src/caderno/provas.rs`, `src/lib.rs`.
   - `MotivoEntrega`: `Serialize, Deserialize`, `rename_all = "kebab-case"`.
   - `ResultadoDiscursivo::por_topico(&self) -> Vec<(String, u32, u32)>`; `visao_resultado_discursivo` passa a usá-la.
     `pub(crate) fn linha_do_topico(mapa, topico: &str, obtido: u32, total: u32) -> String` em `prova/visao.rs`; os dois
     resultados passam a usá-la (`grep -rnE '"\{\}: \{\} de \{\}"|\{obtido\} de \{total\}' crates/olimpic-core/src` → uma linha,
     a de `linha_do_topico`).
   - `ProvaFeita` ganha `pub lista: Option<&'a str>` e `pub topico: Option<&'a str>` (o caderno não os lê; doc diz que
     a mesma identidade serve ao caderno e ao histórico).
   - `historico.rs`: `VERSAO_HISTORICO = 1`, `CHAVE_HISTORICO`, `CHAVE_HISTORICO_ILEGIVEL`, `TITULO_HISTORICO` ("Histórico
     de provas"), `HISTORICO_VAZIO`; `RegistroDeProva` e `PontosDoTopico` (campos de "Decisões");
     `RegistroDeProva::da_objetiva(r: &prova::Resultado, feita: &ProvaFeita, hoje: Data)` e
     `::da_discursiva(r: &ResultadoDiscursivo, e: &Encerramento, feita: &ProvaFeita, hoje: Data)`, as duas montando por
     um `fn novo(..)` privado; `HistoricoDeProvas { provas: Vec<RegistroDeProva> }` com `registrar`, `provas()`,
     `para_json()`, `pub fn ler_guardado(texto) -> Leitura<HistoricoDeProvas>` (via `ler_versionado(.., "histórico")`);
     `pub struct VisaoHistorico { titulo, vazio: Option<&'static str>, itens: Vec<ItemResultado> }` e `pub fn
     visao(h: &HistoricoDeProvas, mapa: &MapaValido) -> VisaoHistorico` (itens fechados; quem abre é a sala).
   - Testes em `historico.rs` (números de `simulado_de_teste`): `registro_da_objetiva_com_numeros_fixos` (o cenário de
     `caderno-provas`: q01 "B", q02 "C", q03 em branco, o resto "A", entregue em 4400 s com 1 pausa → nota, máxima,
     `segundos_usados` 4400, `pausas` 1, `motivo` Entregue, `por_topico` igual a `r.por_topico`, `questoes` = os 20 ids,
     `lista` `Some("sim-obmep-f1")`, `origem` Simulado); `registro_da_discursiva_com_pendentes` (o cenário de
     `nota_por_criterios_com_numeros_fixos`: nota 60 de 120, `pendentes` 3, `por_topico` em pontos);
     `json_v1_literal` — um `const` com o JSON exato de um registro de treino com tópico (todas as chaves de "Decisões")
     → `ler_guardado` o lê, `para_json` o reescreve igual (fixa o formato para o item 13); `ilegivel_e_outra_versao`
     (`"{"` e `{"versao": 2, "provas": []}` → `Ilegivel`; `None` → `Vazio`); `visao_mais_recente_primeiro` (3
     registros → cabeçalhos na ordem inversa); `visao_linhas_exatas` (cabeçalho e linhas de um simulado com pausa e
     tempo esgotado, e de um treino discursivo com tópico e pendentes); `vazio_diz_que_nao_ha_provas`.

5. **Sala de prova: treino, histórico e conclusão única** — arquivos: `src/prova/sala.rs`, `src/prova/visao.rs`.
   - `Etapa::CapaDoTreino` e `Etapa::Historico` (novas); campos `treino: Option<PedidoTreino>`, `aberta:
     Option<AbertaDe>` (`enum AbertaDe { Simulado(usize), Treino(PedidoTreino) }`: o que está aberto, guardado em
     `comecar` e `comecar_treino`), `historico: Option<VisaoHistorico>`, `conclusao_pendente: bool` (o `caderno_pendente` da onda
     6, renomeado).
   - Ações: `escolher_treino(i)` (índice em `treinos()`), `escolher_topico(Option<usize>)` (índice em
     `topicos_disponiveis`; volta ao menor tamanho), `escolher_quantidade(i)`, `comecar_treino(agora, semente)`
     (sorteia; objetiva → `Prova::treino`, discursiva → `FolhaDiscursiva::treino`; depois é a mesma folha), `abrir_historico(h,
     mapa)` (da escolha; guarda `historico::visao`), `voltar` (capa do treino e histórico → escolha), `abrir_item(i)`
     também no histórico (mesmo `aberto`), `pedir_saida` imediato nas duas etapas novas. Consulta `treinos() ->
     Vec<Estilo>`.
   - `tomar_conclusao(&mut self, aluno: &str, hoje: Data, mapa: &MapaValido) -> Option<Conclusao>` com `pub struct
     Conclusao { pub erros: Vec<NovoErro>, pub registro: RegistroDeProva }`: monta `ProvaFeita` a partir de `aberta`
     (título da lista ou `titulo_do_treino`, `Origem::de_modo`, `lista`, `topico`) e chama `erros_da_prova_*` e
     `RegistroDeProva::da_*`. `tomar_erros_para_o_caderno` sai (os testes da onda 6 passam a usar
     `tomar_conclusao(..).map(|c| c.erros)`, sem mudar asserção).
   - Visões em `prova/visao.rs`: `VisaoEscolha` ganha `titulo_treinos`, `treinos: Vec<String>` e `rotulo_historico`;
     `VisaoCapaDoTreino { titulo, topicos: Vec<OpcaoTreino { texto, escolhida, rotulo_acessivel }>, quantidades:
     Vec<OpcaoTreino>, escolhido: String, linhas: Vec<String> }`; `VisaoEtapa::{CapaDoTreino, Historico}`; constantes
     `TITULO_TREINOS`, `ROTULO_HISTORICO` (= `historico::TITULO_HISTORICO`, uma constante só), `ROTULO_TODOS_OS_TOPICOS`,
     `TITULO_TOPICO`, `TITULO_QUANTIDADE`, `ROTULO_COMECAR_TREINO` ("Começar o treino"); `linhas_da_capa_do_treino` e
     a regra do treino montadas com `linha_dos_valores`, `linha_da_regra` e o fim de `linhas_da_capa` extraído num
     `fn linhas_finais(f)` (calculadora, aviso discursivo, recarregar) usado pelas duas capas.
   - Testes (em `prova::sala::tests` e `prova::visao::tests`): `escolha_lista_simulados_treinos_e_historico` (banco de
     teste com ObmepF1, Canguru e ObmepF2: 3 treinos na ordem de `Estilo::TODOS`; sem questão de OBM, sem treino de
     OBM); `capa_do_treino_escolhe_topico_e_quantidade` (abre com todos e o menor; trocar o tópico volta ao menor;
     índice inválido não muda nada; `escolhido` em texto); `treino_objetivo_comeca_com_o_sorteio_da_semente` (as questões
     da prova = `sortear(.., semente)`; relógio = 38 min); `treino_discursivo_vai_a_correcao_e_ao_resultado`;
     `conclusao_sai_uma_vez_com_erros_e_registro` (simulado objetivo: os erros da onda 6 e o registro; 2ª chamada
     `None`; antes do resultado `None`); `treino_registra_origem_topico_e_sem_lista`;
     `sair_da_correcao_sem_concluir_nao_conclui`; `historico_abre_abre_item_e_volta`;
     `capa_do_treino_linhas_exatas` (ObmepF1 5 questões, Canguru 6 com a linha sem os 24 pontos, OPM 2 com "Todas as
     questões contam"). Os testes atuais de `prova::` passam, salvo a troca mecânica de nome do passo.

6. **Teste de integração do core** — arquivo: `crates/olimpic-core/tests/historico.rs` (sem `mod comum`).
   - `todo_simulado_embutido_vai_ao_historico`: para cada simulado de `catalogo::banco()`, pela `SalaDeProva` (objetiva:
     marca "A" em todas e entrega; discursiva: entrega em branco, vê as soluções, conclui) → `tomar_conclusao` dá um
     registro com `lista` = o id, `nota_maxima` = `nota::maxima` do formato, `questoes` = os ids da lista; registrados
     num `HistoricoDeProvas`, `ler_guardado(Some(&h.para_json()))` devolve `Lido` igual. Cobre os 5 estilos (afirma
     `assert_eq!(estilos_vistos.len(), 5)`).
   - `treino_de_cada_estilo_tem_o_tempo_proporcional`: para cada estilo com questão, o menor tamanho de `quantidades`
     começa com `restante` = `duracao(estilo, Treino, n)` e o registro sai com `origem` Treino e `lista` `None`.
   - Teste: `cargo test -p olimpic-core --test historico` → 2 passed.

7. **App: persistência dos dois guardados** — arquivos: `crates/olimpic-app/src/persistencia.rs`, `src/lib.rs`.
   - `Carregado { caderno, historico, ilegiveis: Vec<Ilegivel { chave_copia: &'static str, texto: String }> }`; uma
     função privada genérica lê uma chave com o `ler_guardado` de cada guardado (o `log::warn!` com o nome);
     `preservar_ilegivel(storage, Ilegivel)`; `salvar(storage, &CadernoErros)` e `salvar_historico(storage,
     &HistoricoDeProvas)` gravam por um `fn gravar(storage, chave, json)` só.
   - `lib.rs`: `OlimpicApp { estado, ilegiveis }`; `novo` monta `EstadoCena::com_guardados(caderno, historico)`;
     `persistir` copia os ilegíveis pendentes e grava cada guardado só se mudou (`tomar_caderno_mudou`,
     `tomar_historico_mudou`); `save` grava os dois.
   - Testes: os 4 de `persistencia` passam (ajustados ao `Carregado` novo, mesmas asserções) e ganham
     `historico_ida_e_volta` e `historico_ilegivel_preserva_copia`; `chave_versionada` vira as duas chaves
     (`["olimpic.caderno-de-erros.v1", "olimpic.historico-de-provas.v1"]` quando os dois são gravados); o de `lib.rs`
     vira `persistir_copia_os_ilegiveis_e_grava_so_o_que_mudou` (caderno mudou e histórico não → só a chave do caderno).

8. **App: estado e ações** — arquivo: `crates/olimpic-app/src/interacao.rs`.
   - `EstadoCena`: campos `historico: HistoricoDeProvas`, `historico_mudou: bool`; `com_guardados(caderno, historico)`
     (`com_caderno` delega com histórico vazio); `historico()`, `tomar_historico_mudou()`.
   - `AcaoProva`: `EscolherTreino(usize)`, `EscolherTopico(Option<usize>)`, `EscolherQuantidade(usize)`,
     `ComecarTreino`, `AbrirHistorico`; `acao_de_prova` repassa (`ComecarTreino` com
     `semente_do_instante(self.agora, self.hoje)`; `AbrirHistorico` com `&self.historico` e o mapa).
   - `levar_erros_da_prova` (onda 6) vira `levar_prova_concluida`: `tomar_conclusao(aluno_da_prova(&ocupacao),
     self.hoje, mapa)` → erros para `regencia.registrar_no_caderno`, registro para `historico.registrar` e
     `historico_mudou = true`. Chamada nos mesmos dois pontos de hoje. Nenhuma regra no app.

9. **App: telas** — arquivos: `crates/olimpic-app/src/simulados.rs` (novo), `src/prova.rs`, `src/lib.rs`.
   - `simulados::escolha` (movida de `prova.rs`, com os blocos de treino e o botão do histórico), `simulados::capa_do_treino`
     (opções como `Button::selectable`/`selected` com `widget_info` do `rotulo_acessivel`, a linha `escolhido` em texto,
     os botões) e `simulados::historico` (título, "Outros simulados", vazio ou os itens com o desenho dos itens do
     resultado, `prova::itens_que_abrem` extraído de `resultado` se ainda for inline). **Nenhum `.fill()`, `.stroke()`
     ou `RichText::color()` nas opções** (D1 e D6 de `prova-objetiva-tela`). `prova::desenhar` desvia as duas etapas
     novas.
   - Teste: os do passo 10 (sem este passo, nenhum nó "Começar o treino" nem "Histórico de provas" existe).
     `grep -rnE "\"(Histórico de provas|Começar o treino|Todos os tópicos|Treino por estilo ou tópico)\""
     crates/olimpic-app/src` → nada.

10. **Testes de tela** — arquivos: `crates/olimpic-app/tests/simulados_e_historico.rs`, condicional `tests/comum/mod.rs`.
    Relógio por `no_instante`, data `dia()`, banco embutido do `main`; questões, notas e textos esperados sempre do core
    (`sortear`, `quantidades`, `linhas_da_capa_do_treino`, `historico::visao`), nunca digitados.
    1. `cada_simulado_mostra_o_tempo_oficial` (aceite do item 12): na escolha, para cada `Estilo::TODOS` há ao menos um
       item com `duracao_rotulo()` do estilo; o conjunto visto é {"2h30", "3h", "1h40", "4h30"} e os 5 estilos estão.
    2. `escolha_tem_um_treino_por_estilo_e_o_historico`.
    3. `treino_objetivo_do_comeco_ao_historico`: "Treino — OBMEP Nível 1 — 1ª fase" → capa com "5 questões · 38 min" e
       "10 questões · 1h15" → começa em T0 → o cabeçalho diz "Questão 1 de 5" e o relógio `texto_do_tempo(2280)`; erra a
       1ª (1ª alternativa errada, lida do core), entrega → resultado; `historico().provas()` tem 1 registro (`origem`
       Treino, `questoes` = as do sorteio com `semente_do_instante(T0, dia())`); `tomar_historico_mudou()` true e depois
       false; o caderno tem a página com `origem` Treino e título "Treino — OBMEP Nível 1 — 1ª fase".
    4. `treino_por_topico_so_traz_o_topico`: escolhe o 1º tópico da capa → todas as questões da prova são dele e o
       registro tem `topico`.
    5. `treino_discursivo_tem_tempo_proporcional`: OBM, 2 questões → relógio `texto_do_tempo(6480)`; entrega, conclui → registro com
       `pendentes` > 0 e `AVISO_AUTOAVALIACAO` nas linhas do histórico.
    6. `simulado_vai_ao_historico_e_a_tela_mostra`: simulado da OBMEP 1ª fase com uma pausa, entrega; "Outros simulados" →
       "Histórico de provas" → o cabeçalho de `historico::visao` (com a data de `dia()`) e, aberto,
       "Feito com pausa (1)".
    7. `historico_vazio_diz_que_nao_ha_provas`.
    8. `historico_e_lido_de_volta`: depois do teste 6, `persistencia::salvar_historico` num `armazem()` e
       `persistencia::carregar` devolve o mesmo histórico; um `EstadoCena::com_guardados` com ele mostra o mesmo item.
    9. `sair_da_correcao_sem_concluir_nao_registra`.
    10. `tela_minima_da_capa_do_treino_e_do_historico`: em 320 × 360, opções, "Começar o treino" e os itens do
        histórico ficam dentro da folha (`ROTULO_FOLHA_DE_PROVA`) na horizontal.
    - Teste: `cargo test -p olimpic-app --test simulados_e_historico` → 10 passed; `--test prova_objetiva --test
      prova_discursiva --test caderno_provas --test interacao_aluno` passam (a escolha ganhou blocos; se um teste contar
      os itens da escolha, ele passa a contar só os simulados, e o commit diz qual).

## Paralelismo
**Sequencial por dentro** (um worktree; o app depende do core e os passos 5 a 10 dependem de 1 a 4). Roda em paralelo
com `banco-infra-lotes-2` (`docs/planos/banco-infra-lotes-2.md`, só testes de lote: `crates/olimpic-core/tests/comum/`,
`crates/olimpic-core/tests/banco_*/`, `crates/olimpic-core/tests/banco.rs`). Arquivos disjuntos: esta feature não toca
`crates/olimpic-core/tests/comum/` nem `tests/banco*`; a infra não toca `src/` nem o app. No máximo 2 agentes pesados.

## Ordem de merge
feat/banco-infra-lotes-2 → feat/simulados-e-historico (antes do portão desta, `git merge main` no worktree).

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --lib guardado:: historico:: prova:: discursiva:: caderno:: banco::` → passa (≥ 25
      testes novos dos passos 1 a 5; os de `caderno::` sem mudança de asserção).
- [ ] `cargo test -p olimpic-core --test historico` → 2 passed; `cargo test -p olimpic-core` → passa inteiro.
- [ ] `cargo test -p olimpic-app --test simulados_e_historico` → 10 passed; `cargo test -p olimpic-app` → passa inteiro.
- [ ] `grep -rn "struct CabecalhoLido" crates/olimpic-core/src` → só `src/guardado.rs`.
- [ ] `grep -rn "minutos) \* 60" crates/olimpic-core/src` → só `src/prova/treino.rs`.
- [ ] `grep -rn "caderno_pendente\|tomar_erros_para_o_caderno" crates` → nada.
- [ ] `grep -rnE "Instant::now|SystemTime|egui|eframe|web_sys" crates/olimpic-core/src/historico.rs
      crates/olimpic-core/src/guardado.rs crates/olimpic-core/src/prova` → nada.
- [ ] `grep -nE "\.fill\(|\.stroke\(|\.color\(" crates/olimpic-app/src/simulados.rs` → nada.
- [ ] `grep -rnE "\"(Histórico de provas|Começar o treino|Todos os tópicos|Treino por estilo ou tópico)\""
      crates/olimpic-app/src` → nada (textos vêm do core).
- [ ] `git diff --stat main...HEAD` → só os arquivos da seção "Arquivos".
- [ ] `bash scripts/check.sh --quick` passa (o completo, com clippy WASM, `trunk build` e o smoke, roda na etapa 4).
- [ ] Manual (`bash scripts/app.sh serve`): "Provas e simulados" mostra os 5 simulados com 2h30, 3h, 1h40, 4h30 e 4h30,
      os treinos e "Histórico de provas"; fazer um treino de 5 questões da OBMEP 1ª fase (38 min) e entregar; abrir o
      histórico → o treino está lá, com nota e tempo; **recarregar a página** → o histórico continua; o contorno de
      hover e de foco aparece nas opções da capa do treino.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| API da onda 6 diferente do plano dela (nomes do flag, de `ProvaFeita`, de `levar_erros_da_prova`) | média | Executor lê o `main` antes; registra no commit antigo/real; o comportamento pedido não depende do nome |
| Dois flags de "prova concluída" (caderno e histórico) disparando em quadros diferentes | média | Um flag e uma `Conclusao` só (passo 5); teste `conclusao_sai_uma_vez_com_erros_e_registro` |
| Histórico ilegível apagar o que o aluno fez | baixa | Mesma peça do caderno (`ler_versionado`), cópia na chave `.ilegivel` antes de gravar; teste `historico_ilegivel_preserva_copia` |
| Item 13 precisar de campo que não foi guardado | média | `json_v1_literal` fixa o formato; campos novos depois entram com `#[serde(default)]` sem mudar a versão |
| localStorage crescer com muitos registros | baixa | Registro pequeno (ids e placar por tópico, sem enunciado); ~1 KB por prova, 5 MB dão milhares |
| Tópico com poucas questões gerar treino trivial | média | `quantidades` corta no disponível; a capa mostra quantas há em cada tópico |
| Teste da onda 5/6 que conta os itens da escolha quebrar | baixa | Passo 10 permite ajustar a contagem, com o motivo no commit |
| `prova.rs` do app crescer de novo | média | Escolha, capa do treino e histórico vão para `simulados.rs`; `prova.rs` só desvia |

## Ressalvas pendentes afetadas
Nenhuma do ROADMAP. (Toca `caderno/mod.rs` só na leitura, extraída; nenhuma ressalva aberta é desses arquivos.)
