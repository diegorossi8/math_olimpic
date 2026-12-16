# Plano: motor-aula

**Item do roadmap:** Motor da aula: o professor percorre as etapas, escreve na lousa progressivamente (quadro
planejado), fala (legenda e, opcionalmente, voz do navegador), pausa nas perguntas; controles pausar, continuar, voltar
etapa e velocidade.
**Tipo de entrega:** ui (toda a lógica no `olimpic-core`; os testes do core seguem a rubrica `codigo`)   **Data:** 2026-12-05

## Objetivo
Quando a sessão emite `AulaIniciada`, a sala passa a dar a aula carregada. O professor saúda o aluno por 3 s e depois
percorre as 6 etapas, passo a passo. A fala aparece como legenda numa faixa logo abaixo da lousa. A escrita aparece
letra a letra, na posição planejada de cada entrada do quadro (*bǎnshū*), sem nunca reorganizar o que já está
escrito. Nas perguntas o professor para e espera; até o item 7, o aluno segue com "Pular pergunta". O usuário pode
pausar, continuar, voltar etapa, avançar etapa, trocar a velocidade (0,5×, 1×, 1,5× e 2×) e ligar a voz do navegador,
tanto pelos botões quanto pelo teclado. Voltar ou avançar etapa recompõe o quadro exatamente como ele estaria naquele
ponto. Quando o aluno levanta (`AulaEncerrada`), a aula para. Toda regra fica num motor puro e determinístico no core,
com relógio injetado, e o app só desenha e repassa comandos.

## Regras do motor (decididas aqui; o doc-comment de `crates/olimpic-core/src/motor/mod.rs` é a referência)
1. **Relógio:** o motor recebe `agora: f64` em segundos, o mesmo relógio da sessão, sempre de fora. Ele usa o mesmo
   `Relogio` defensivo da sessão, extraído no passo 1: o relógio nunca recua, e NaN ou infinito são ignorados.
2. **Situações:** `Abertura` → `Andando` ⇄ `AguardandoResposta` → `Concluida`. A pausa é um campo à parte
   (`pausado: bool`), que vale em qualquer situação menos `Concluida`.
3. **Tempo de aula:** a cada `avancar(agora)`, `dt = agora − último`. Se o motor não está pausado e está em `Abertura`
   ou em `Andando`, `no_passo += dt × velocidade.fator()`. O tempo que sobra **atravessa os passos**: um salto grande
   de relógio percorre vários passos de uma vez e para na primeira pergunta.
4. **Durações (em segundos de aula, a 1×):**
   - `Abertura`: `ABERTURA_S = 3.0`. A lousa mostra a saudação da sessão ("Olá, Ana!" / "Vamos começar.").
   - `fala`: `max(FALA_MIN_S = 2.0, palavras × SEGUNDOS_POR_PALAVRA = 0.5)`, com
     `palavras = texto.split_whitespace().count()` (cerca de 120 palavras por minuto, ritmo de leitura confortável no
     6º ano).
   - `escrever`: `max(ESCREVER_MIN_S = 1.0, caracteres × SEGUNDOS_POR_CARACTERE = 0.125)`, com
     `caracteres = texto.chars().count()` da entrada.
   - `pausa`: os segundos do passo.
   - `apagar`: `APAGAR_S = 1.0`.
   - `pergunta`: sem duração. O motor entra em `AguardandoResposta` e o tempo não corre.
   Todas as constantes são diádicas, de modo que os testes comparam tempos exatos, sem tolerância.
   Os `minutos` das etapas no JSON (de 40 a 45 no total) são o tempo planejado da aula, com as respostas. O motor não
   os usa.
5. **Pergunta:** ao chegar numa pergunta, o motor para. `seguir(agora)` passa para o passo seguinte. É o gancho que o
   item 7 vai trocar por "responder → feedback → seguir".
6. **Velocidade:** `Velocidade::{Metade, Normal, UmEMeio, Dobro}`, com fatores 0,5, 1, 1,5 e 2 e rótulos "0,5×",
   "1×", "1,5×" e "2×". A velocidade inicial é `Normal`. `mais_rapido` e `mais_lento` param nas pontas. `proxima`
   (o botão) roda em ciclo: 0,5× → 1× → 1,5× → 2× → 0,5×. Todo comando primeiro chama `avancar(agora)`, de modo que o
   tempo até o comando conta na velocidade antiga.
7. **Voltar etapa:** se o motor está no 1º passo da etapa e com `no_passo < LIMIAR_VOLTAR_S = 2.0`, ele vai para o
   início da etapa anterior. Se já passou disso, recomeça a etapa atual. Na 1ª etapa, recomeça a 1ª. Em `Abertura`, o
   comando não faz nada. Em `Concluida`, recomeça a última etapa. "Início" quer dizer `no_passo = 0` no passo 0, com a
   situação recalculada: `AguardandoResposta` se esse passo for uma pergunta, senão `Andando`.
8. **Avançar etapa:** vai para o início da etapa seguinte. Da `Abertura` vai para o início da 1ª etapa. Da última
   etapa vai para `Concluida`. Em `Concluida`, o comando não faz nada.
9. **Pausa:** `pausar` e `continuar` não mexem na posição. Voltar, avançar e pular funcionam com o motor pausado, e ele
   **continua pausado** depois deles.
10. **Quadro:** `quadro_em(aula, posicao, progresso)` é uma função pura. Os passos anteriores a `posicao` já valem por
    inteiro: `escrever` revela a entrada inteira e `apagar` a remove. No passo em `posicao`, um `escrever` revela
    `ceil(caracteres × progresso)` caracteres e um `apagar` já remove a entrada. As entradas saem na **ordem
    planejada** (região, depois entrada), nunca na ordem em que foram escritas. Uma região só aparece, com o título,
    quando tem ao menos uma entrada visível. `Motor::quadro()` é sempre `quadro_em(posição atual)`, e por isso voltar
    ou avançar recompõe o quadro sem nenhum estado extra.
11. **Legenda:** em `Abertura` não há legenda, porque a saudação está na lousa. Num passo `fala`, a legenda é o texto da
    fala. Em `escrever`, `pausa` e `apagar`, continua a última fala anterior **da mesma etapa** (ou nenhuma, se não
    houver). Numa pergunta, a legenda é "Pergunta: {enunciado}". Em `Concluida`, é "Fim da aula. Bom trabalho!".
12. **Eventos:** `EventoMotor::{Passo(Posicao), Salto, Pausada, Retomada, Concluida}`. `Passo` sai sempre que um passo
    começa, seja andando, seja por um comando. `Salto` sai em voltar ou avançar etapa.
13. **Regência (sessão → motor):** `AulaIniciada` cria um motor novo com a aula em uso, `inicio = agora`.
    `AulaEncerrada` descarta o motor. O lote `[AulaIniciada, AulaEncerrada]` (levantar aos 5,5 s sem quadro
    intermediário) termina sem motor.
14. **Voz (pedidos, só com a voz ligada):** `Passo` de `fala` pede `Falar{texto, taxa = fator}`. `Passo` de `pergunta`
    pede `Falar{enunciado}`. `Salto`, `Pausada`, o encerramento da aula e o desligamento da voz pedem `Calar`.
    `Retomada` não pede nada, e a fala cortada não é retomada. A voz começa **desligada**, porque o navegador exige um
    gesto do usuário antes de falar. O executor do pedido no navegador cancela a fala anterior antes de cada `Falar`.

## Fora do escopo
- Responder perguntas, dar feedback, itens de saída e caderno de erros (item 7). Aqui a pergunta mostra só o
  enunciado. As alternativas e o campo de resposta são do item 7.
- A aula piloto (item 8). Até lá a sala usa a fixture mínima (decisão abaixo).
- Animação do professor, como apontar ou andar. O desenho do professor não muda.
- Retomar a voz no ponto em que foi cortada, escolher a voz ou o idioma (fixo em `pt-BR`) e sincronizar a voz com o
  tempo do motor. O motor manda no tempo, e a voz pode ser cortada.
- Guardar a posição da aula entre sessões (localStorage) e escolher entre várias aulas.
- Bloquear os atalhos quando um campo de texto tem o foco. Ainda não há campo de texto. Isso fica para o item 7,
  registrado em Riscos.
- As ressalvas D11 e D12 (`aula/erro.rs` e a fixture `pratica-niveis-2.json`, arquivos que este plano não toca).

## Decisão: qual aula a sala carrega (até o item 8)
A sala carrega a aula de `olimpic_core::catalogo::aula_em_uso()`, que embute a fixture com
`include_str!("../tests/fixtures/aulas/minima.json")`. **Não** é copiada para `aulas/` por três motivos: `aulas/` guarda
as aulas do curso, validadas no portão como conteúdo; o `LEIA-ME` e o doc do formato dizem que a fixture "não é
conteúdo do curso"; e uma cópia criaria duas fontes do mesmo JSON. No item 8 muda **uma** linha, a constante
`AULA_EM_USO_JSON`, que passa a apontar para `../../../aulas/<piloto>.json`. Até lá, a lousa mostra o título "Soma e
diferença (fixture mínima de teste)", o que é aceitável e honesto.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `Sessao::relogio` / `Sessao::instante` (relógio defensivo) | `crates/olimpic-core/src/sessao.rs` | **2º uso** → extrair para `crates/olimpic-core/src/relogio.rs` (`Relogio`); sessão e motor usam a mesma peça |
| `EventoSessao::{AulaIniciada, AulaEncerrada}` | `sessao.rs` | Entrada única da `Regencia::reagir` (regra 13) |
| `Aula::passos()` (percurso único) | `crates/olimpic-core/src/aula/tipos.rs` | `quadro_em`, legenda, próxima posição e a lista de passos do motor |
| `AulaValida`, `carregar` | `crates/olimpic-core/src/aula/mod.rs` | O motor só aceita `AulaValida`: 6 etapas, nenhuma vazia, `escrever`/`apagar` apontando para entradas que existem |
| `TipoEtapa::nome`, `ORDEM_ETAPAS` | `aula/tipos.rs` | Texto do estado ("Etapa 2 de 6: Problema-âncora") |
| `Retangulo`, `layout_sala`, `RESOLUCOES_DE_REFERENCIA`, `LARGURA_AVISO_UMA_LINHA` | `crates/olimpic-core/src/sala.rs` | Layout do quadro e da faixa da aula; o mesmo limiar largo/estreito do aviso |
| `Lcg` | `crates/olimpic-core/src/teste_aux.rs` | Sequência aleatória de comandos no teste de invariantes do motor |
| `desenhar_aviso` (laço que diminui a fonte até caber) | `crates/olimpic-app/src/cena.rs` | **2º uso** (legenda, estado, entradas e títulos do quadro) → extrair `fonte_que_cabe` |
| `escrever_em`, `texto_fixo`, `rotular`, `para_rect` | `cena.rs` | Desenho do quadro e da faixa; cada texto vira um nó acessível |
| `tema::tamanho_aviso`, `AVISO_FONTE_MINIMA` | `crates/olimpic-app/src/tema.rs` | Viram `tamanho_em_faixa` e `FONTE_MINIMA_FAIXA`, usados pelo aviso e pela legenda (mesma fórmula, um lugar só) |
| `tema::GIZ`, `LOUSA`, `tamanho_texto` | `tema.rs` | Entradas e título da aula no quadro |
| `EstadoCena::aplicar` / `avancar` | `crates/olimpic-app/src/interacao.rs` | Os dois pontos que já recebem `EventoSessao` passam a chamar `Regencia::reagir` |
| `sentar_pelo_teclado`, `na_lousa`, `sem_no` (hoje privados em `tests/contagem_inicio.rs`) e o cálculo de origem de `faixa_do_aviso` (`tests/sentar_alunos.rs`) | testes do app | **2º uso** → mover para `crates/olimpic-app/tests/comum/mod.rs` (`layout_na_tela(h) -> (LayoutSala, Pos2)`) |
| `comum::minima_texto` | `crates/olimpic-core/tests/comum/mod.rs` | Os testes de integração do motor usam a fixture, e não o catálogo (que muda no item 8) |

## Passos
1. **Extrair o relógio.** Criar `crates/olimpic-core/src/relogio.rs` com
   `#[derive(Debug, Clone, Copy, PartialEq, Default)] pub(crate) struct Relogio { ultimo: f64 }`, com
   `pub(crate) fn marcar(&mut self, agora: f64) -> f64`, que é o corpo atual de `Sessao::relogio`, e
   `pub(crate) fn ver(&self, agora: f64) -> f64`, o corpo atual de `Sessao::instante`. Declarar
   `pub(crate) mod relogio;` em `lib.rs`. Em `Sessao`, trocar `ultimo: f64` por `relogio: Relogio` e apagar os dois
   métodos — arquivos: `crates/olimpic-core/src/{relogio.rs,lib.rs,sessao.rs}` — teste: os 21 testes de `sessao`
   passam sem mudar nenhuma asserção (é a prova da refatoração). Os testes novos `relogio::tests::nao_recua` e
   `ignora_nao_finito` cobrem a peça isolada e falhariam sem ela, porque o módulo não existiria.

2. **Ressalva D6 (aviso de troca de carteira).** Em `sessao::aviso_lote`, quando `ContagemCancelada` ou
   `AulaEncerrada` de X vem seguido de `ContagemIniciada` de Y e X continua sentado na carteira `n`
   (`ocupacao.situacao(X) == Some(Sentado(n))`), o aviso passa a ser
   `"{X} trocou para a carteira {n}: {desfecho}"`. O desfecho é `"contagem reiniciada"` se Y == X, ou
   `"a contagem passou para {Y}"` se Y ≠ X. Em `AulaEncerrada`, o desfecho ganha o prefixo `"aula encerrada, "`. O
   caso em que X levantou de verdade continua com o texto de `aviso`. Atualizar o doc de `aviso_lote` — arquivos:
   `crates/olimpic-core/src/sessao.rs` — teste: `aviso_de_troca_com_outro_sentado_nao_diz_levantou` (renomear para
   `aviso_de_troca_com_outro_sentado_diz_quem_herdou`) passa a esperar
   `Some("Ana trocou para a carteira 9: a contagem passou para Bruno")`, quando hoje recebe `None`.
   `aviso_de_troca_durante_a_aula` passa a esperar `"Ana trocou para a carteira 9: aula encerrada, contagem reiniciada"`,
   quando hoje recebe "...: contagem reiniciada". O teste novo `aviso_de_troca_com_outro_durante_a_aula` espera
   `"Ana trocou para a carteira 9: aula encerrada, a contagem passou para Bruno"`. Os três falham com o código de hoje.

3. **Tipos e durações do motor.** Criar `crates/olimpic-core/src/motor/mod.rs` com o doc-comment das regras 1 a 14,
   `mod quadro; mod regencia;`, os `pub use` e:
   - as constantes da regra 4 e `LIMIAR_VOLTAR_S = 2.0`;
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct Posicao { pub etapa: usize, pub passo: usize }`,
     com `Posicao::fim(aula: &Aula)`, que é `{ etapa: aula.etapas.len(), passo: 0 }`, e
     `fn seguinte(self, aula: &Aula) -> Posicao`;
   - `pub enum Situacao { Abertura, Andando, AguardandoResposta, Concluida }` e
     `pub enum Velocidade { Metade, Normal, UmEMeio, Dobro }`, com `TODAS`, `fator()`, `rotulo()`, `mais_rapida()`,
     `mais_lenta()` e `proxima()`;
   - `pub fn duracao(passo: &Passo, aula: &Aula) -> Option<f64>` (`None` para uma pergunta);
   - `pub enum EventoMotor { Passo(Posicao), Salto, Pausada, Retomada, Concluida }`;
   - `pub struct Motor { aula: Arc<AulaValida>, situacao, posicao, no_passo: f64, velocidade, pausado: bool, relogio: Relogio }`
     (`Debug, Clone, PartialEq`), com `Motor::novo(aula: Arc<AulaValida>, agora: f64)` em `Abertura` e
     `avancar(&mut self, agora) -> Vec<EventoMotor>` seguindo as regras 3 a 5, mais os getters `situacao()`,
     `posicao()`, `velocidade()`, `pausado()`, `aula()`, `etapa() -> TipoEtapa` e `progresso() -> f64` (0..=1 no
     passo atual).
   Declarar `pub mod motor;` em `lib.rs` e não usar `HashMap` em nada que seja iterado — arquivos:
   `crates/olimpic-core/src/motor/mod.rs`, `crates/olimpic-core/src/lib.rs`, `crates/olimpic-core/tests/motor_aula.rs`
   (novo, com `mod comum;`) — testes:
   - unitário `duracoes_dos_passos`: fala de 7 palavras = 3,5; de 1 palavra = 2,0 (o mínimo); `escrever` de
     "Soma 20, diferença 4" (20 caracteres) = 2,5; de 4 caracteres = 1,0; `pausa` 20 = 20,0; `apagar` = 1,0;
     pergunta = `None`;
   - unitário `velocidades_e_rotulos`: os fatores, os rótulos exatos, as pontas e o ciclo;
   - integração `abertura_dura_3s_e_comeca_na_primeira_fala`: com a mínima e T = 100, `avancar(102.999)` não emite
     nada e mantém `Abertura`; `avancar(103.0)` emite `[Passo(0,0)]`;
   - integração `para_na_pergunta`: `avancar(106.499)` mantém (0,0); `avancar(106.5)` emite `[Passo(0,1)]` com
     `AguardandoResposta`; `avancar(10_000.0)` emite `[]`;
   - integração `salto_grande_atravessa_passos_e_para_na_primeira_pergunta`: de `novo(…, 100)`, `avancar(500)` emite
     `[Passo(0,0), Passo(0,1)]`;
   - integração `relogio_defensivo`: um `agora` menor, NaN ou infinito não muda nada.
   Sem o passo, nada disso compila.

4. **Comandos.** Em `motor/mod.rs`, adicionar `pausar`, `continuar`, `alternar_pausa`, `voltar_etapa`,
   `avancar_etapa`, `seguir`, `mais_rapido`, `mais_lento` e `proxima_velocidade`, todos `(&mut self, agora: f64) -> Vec<EventoMotor>`
   e todos chamando `avancar(agora)` antes (regras 6 a 9). `seguir` fora de `AguardandoResposta` não faz nada. Chegar
   ao fim emite `Concluida` — arquivos: `motor/mod.rs`, `tests/motor_aula.rs` — testes de integração:
   - `pausa_congela_o_tempo`: pausar em 104,0 (1 s dentro da fala), `avancar(1000)` sem mudança, continuar em 1000 e
     a fala termina exatamente em 1002,5;
   - `velocidade_divide_o_tempo`: a 2× desde o início, a pergunta r1 chega em T + 1,5 + 1,75 = 103,25; trocar de 1×
     para 2× no meio da fala conta o tempo anterior a 1×;
   - `pular_pergunta_segue_para_o_passo_seguinte`: `seguir` em r1 emite `[Passo(1,0)]`, e a fala "Este é o problema
     de hoje." (6 palavras) dura 3,0;
   - `voltar_etapa_recomeca_ou_volta` (regra 7): os 5 casos (meio da etapa; 1º passo com menos de 2 s; 1ª etapa;
     `Abertura`; `Concluida`);
   - `avancar_etapa_ate_concluir` (regra 8): 7 avanços a partir da `Abertura` emitem `Concluida` uma vez só, e o 8º
     não emite nada;
   - `comandos_respeitam_a_pausa`: voltar e avançar com o motor pausado mantêm `pausado() == true`.
   Sem o passo, os métodos não existem.

5. **Quadro e legenda.** Criar `crates/olimpic-core/src/motor/quadro.rs` com
   `pub fn quadro_em(aula: &Aula, posicao: Posicao, progresso: f64) -> QuadroVisivel<'_>` (regra 10), onde
   `QuadroVisivel { pub regioes: Vec<RegiaoVisivel<'a>> }`, `RegiaoVisivel { pub indice: usize, pub titulo: &'a str, pub entradas: Vec<EntradaVisivel<'a>> }`
   e `EntradaVisivel { pub indice: usize, pub texto: &'a str /* prefixo visível */, pub completa: bool }`. O prefixo
   corta numa fronteira de caractere (`char_indices`). Em `Motor`, adicionar `quadro()`, `mostra_quadro()` (falso só em
   `Abertura`), `legenda() -> Option<String>` (regra 11), `estado() -> String` e as constantes de texto
   `PREFIXO_PERGUNTA = "Pergunta: "`, `FIM_DA_AULA = "Fim da aula. Bom trabalho!"`,
   `ESTADO_ABERTURA = "Abertura da aula"`, `ESTADO_CONCLUIDA = "Aula concluída"`, `SUFIXO_PAUSADA = " · Pausada"` e
   `SUFIXO_AGUARDANDO = " · Aguardando resposta"`, com o formato `"Etapa {i} de {n}: {nome}"` — arquivos:
   `crates/olimpic-core/src/motor/{quadro.rs,mod.rs}`, `tests/motor_aula.rs` — testes de integração:
   - `quadro_em_bate_com_a_simulacao`: para **toda** posição da mínima, `quadro_em(p, 0.0)` é igual ao resultado de uma
     implementação independente, escrita no teste: um `Vec` de ids aplicado passo a passo e depois ordenado pela ordem
     planejada;
   - `escrever_revela_aos_poucos`: em (1,1), com progresso 0,5, a entrada é "Soma 20, d" (10 caracteres) e não está
     completa; com 1,0 está completa; com 0,0 a região "Problema-âncora" ainda não aparece;
   - `voltar_recompoe_o_quadro_exatamente`: ande (pulando as perguntas) até 1 s depois de `q-metodo-2` terminar (já em (3,0)); voltar uma vez
     (início da exploração) mostra só "Soma 20, diferença 4"; voltar de novo (início da âncora) mostra o quadro vazio;
     e em cada ponto `motor.quadro() == quadro_em(posição, 0.0)`;
   - `avancar_etapa_recompoe_sem_ter_passado`: 4 avanços a partir da `Abertura` (início da variação) mostram
     `q-ancora-1`, `q-metodo-1` e `q-metodo-2` completos;
   - `legenda_e_estado`: os textos exatos em `Abertura` (sem legenda; "Abertura da aula"), na fala (0,0), em r1
     ("Pergunta: Quanto é metade de 16?" e "Etapa 1 de 6: Revisão · Aguardando resposta"), em `escrever` (1,1) (mantém
     "Este é o problema de hoje."), pausado ("… · Pausada") e em `Concluida`.
   Unitário em `quadro.rs`: `prefixo_respeita_utf8` ("diferença" cortado no "ç" não entra em pânico) e
   `apagar_remove_a_entrada` (com uma aula montada em código, com `apagar` no fim).

6. **Layout do quadro planejado (core).** Em `motor/quadro.rs`:
   `pub fn layout_quadro(area: &Retangulo, quadro: &Quadro) -> LayoutQuadro`, com
   `LayoutQuadro { pub titulo: Retangulo, pub regioes: Vec<LayoutRegiao> }` e
   `LayoutRegiao { pub area: Retangulo, pub titulo: Retangulo, pub entradas: Vec<Retangulo> }`, em paralelo a
   `quadro.regioes`. As regras são:
   - margem interna `0.03 × altura`;
   - faixa do título da aula no topo, com `PROPORCAO_TITULO_AULA = 0.15` da altura;
   - grade das regiões: `colunas_max = 4` se `largura ≥ 2 × altura`, senão 2;
     `linhas = ceil(n / colunas_max)`, `colunas = ceil(n / linhas)`; células iguais, preenchidas da esquerda para a
     direita e de cima para baixo, separadas pela margem;
   - em cada célula, o título ocupa `PROPORCAO_TITULO_REGIAO = 0.22` da altura, e as entradas dividem o resto em
     fatias iguais, na ordem declarada.
   As posições dependem só do plano do quadro, nunca do que já foi escrito. Exportar `Motor::layout_quadro(area)` como
   atalho — arquivos: `motor/quadro.rs` — testes unitários:
   - `regioes_dentro_e_disjuntas`: para n de 1 a 10 regiões, de 1 a 8 entradas cada, e o `layout_sala(w,h).quadro` de
     cada `RESOLUCOES_DE_REFERENCIA`, tudo fica dentro da área, as regiões não se sobrepõem, e as entradas ficam dentro
     da própria região e são disjuntas;
   - `ordem_de_leitura`: a entrada j fica acima da j+1, e a região i fica à esquerda da i+1, ou numa linha abaixo;
   - `colunas_conforme_a_razao`: 4 regiões ficam em 1×4 num quadro largo e em 2×2 num quadro com razão < 2;
   - `posicoes_fixas`: o layout não recebe a posição do motor (só depende do plano). O teste confere que é
     determinístico.

7. **Faixa da aula no layout da sala.** Em `sala.rs`, adicionar `pub const BOTOES_AULA: usize = 6`,
   `BOTOES_AULA_COLUNAS = 3`, `ROTULO_FAIXA_AULA = "Faixa da aula"` e, em `LayoutSala`, os campos
   `faixa_aula`, `estado_aula`, `legenda: Retangulo`, `legenda_linhas: u8` e `botoes_aula: Vec<Retangulo>`. A faixa
   fica reservada **sempre** (as carteiras não pulam quando a aula começa), no topo de `area = piso.encolhido(margem)`,
   depois que o aviso já foi reservado e antes da espera e das carteiras. As medidas são:
   - `alt_botao = (0.045 × h).clamp(26, 40)` e `vao = margem / 2`;
   - botões numa grade de 2 linhas × 3 colunas;
   - **largo** (mesmo critério do aviso de 1 linha): o bloco de botões fica à direita, com
     `largura = min(0.42 × area.largura, 3 × 170 + 2 × vao)` e altura `2 × alt_botao + vao`. A legenda fica à
     esquerda, com o resto da largura menos a margem;
   - **estreito**: o bloco da legenda tem a largura toda e `(0.08 × h).clamp(48, 80)` de altura; abaixo dele, depois
     do `vao`, vem a grade de botões com a largura toda;
   - em ambos os casos, `estado_aula` = os 30% de cima do bloco da legenda, `legenda` = o resto e
     `legenda_linhas = 2`;
   - a área das carteiras perde `altura_faixa + margem`.
   Arquivos: `crates/olimpic-core/src/sala.rs`. Testes: `faixa_da_aula_livre` entra em `conferir_invariantes` e,
   portanto, roda em todas as resoluções e no mínimo 320×360. Ele confere: a faixa dentro do piso; sem sobrepor
   carteiras, espera, aviso, lousa nem professor; acima de todas as carteiras; e `estado_aula`, `legenda` e os 6
   botões dentro da faixa e disjuntos dois a dois. O teste novo `botoes_da_aula_em_grade` confere a ordem por linhas
   e a mesma largura para todos. Os testes existentes de `sala` passam sem mudar nenhuma asserção. Sem o passo, os
   campos não existem.

8. **Regência, comandos e catálogo.** Criar `crates/olimpic-core/src/motor/regencia.rs` com:
   - `pub enum Comando { AlternarPausa, VoltarEtapa, AvancarEtapa, MaisRapido, MaisLento, ProximaVelocidade, PularPergunta, AlternarVoz }`,
     com `atalho() -> Option<&'static str>` (P, V, A, "+", "-", nenhum, S e F) e
     `pub const BOTOES: [Comando; sala::BOTOES_AULA] = [VoltarEtapa, AlternarPausa, AvancarEtapa, ProximaVelocidade, PularPergunta, AlternarVoz]`;
   - `pub struct Botao { pub comando: Comando, pub rotulo: String, pub dica: String, pub habilitado: bool }`. Os
     rótulos são "Voltar etapa", "Pausar"/"Continuar", "Avançar etapa", "Velocidade {rótulo}", "Pular pergunta" e
     "Ligar voz"/"Desligar voz". A dica é `"{descrição}. Atalho: {atalho}"`; para a velocidade,
     `"… Atalhos: + e -"`. `PularPergunta` só fica habilitado em `AguardandoResposta`; `AlternarPausa` e
     `AvancarEtapa`, fora de `Concluida`; `VoltarEtapa`, fora de `Abertura`;
   - `pub enum PedidoVoz { Falar { texto: String, taxa: f32 }, Calar }` e `pub const VOZ_IDIOMA: &str = "pt-BR"`;
   - `pub struct Regencia { aula: Arc<AulaValida>, motor: Option<Motor>, voz_ligada: bool, pedidos_voz: Vec<PedidoVoz> }`,
     com `nova(aula)`, `motor()`, `voz_ligada()`, `reagir(&[EventoSessao], agora)` (regra 13), `avancar(agora)`,
     `executar(Comando, agora)`, `botoes() -> Vec<Botao>` (vazio sem motor), `ate_proxima_mudanca(agora) -> Option<f64>`
     (`None` sem motor, pausado, aguardando ou concluído; senão, o tempo real até o fim do passo ou até o próximo
     caractere de um `escrever`, limitado a `[1/60, 1.0]`) e `drenar_pedidos_voz()` (regra 14).
   Criar `crates/olimpic-core/src/catalogo.rs` com `AULA_EM_USO_JSON` (o `include_str!` da decisão acima) e
   `pub fn aula_em_uso() -> Arc<AulaValida>` (`expect` com mensagem que aponta para o teste). Declarar
   `pub mod catalogo;` em `lib.rs`. Atualizar o doc de `EventoSessao::AulaIniciada` para "inicia o motor
   (`motor::Regencia::reagir`)" — arquivos: `crates/olimpic-core/src/motor/{regencia.rs,mod.rs}`,
   `crates/olimpic-core/src/{catalogo.rs,lib.rs,sessao.rs}` — testes unitários:
   - `iniciada_cria_e_encerrada_descarta`;
   - `iniciada_e_encerrada_no_mesmo_lote_fica_sem_motor`;
   - `encerrada_seguida_de_nova_contagem_fica_sem_motor`;
   - `voz_desligada_nao_pede_nada`;
   - `voz_ligada_pede_falar_e_calar`: a fala (0,0) a 1× pede `Falar{"Antes de começar, vamos lembrar de metades.", 1.0}`;
     r1 pede `Falar{"Quanto é metade de 16?"}`; pausar, voltar etapa, o encerramento e o desligamento pedem `Calar`;
   - `botoes_rotulos_e_habilitados`: os 6 rótulos exatos, em ordem, em `Abertura`, em r1 e em `Concluida`;
   - `atalhos_unicos`: nenhum atalho repetido;
   - `repaint_so_quando_o_tempo_corre`;
   - `catalogo::tests::aula_em_uso_e_valida`: carrega, e o título é o da mínima.
   Sem o passo, o app não tem por onde ligar sessão e motor.

9. **App: tema e auxiliar de texto.** Em `tema.rs`:
   - renomear `tamanho_aviso`/`AVISO_FONTE_MINIMA` para `tamanho_em_faixa`/`FONTE_MINIMA_FAIXA` (os usos são
     atualizados);
   - adicionar `LEGENDA_FUNDO`, `LEGENDA_TEXTO`, `ESTADO_AULA_TEXTO`, `TITULO_REGIAO` (giz amarelo), `LINHA_REGIAO` e
     as funções `tamanho_botao(altura_botao)`, `tamanho_entrada(altura_fatia, altura_quadro)` (com o teto em
     `tamanho_texto`) e `tamanho_titulo_regiao(altura)`, além de `QUADRO_FONTE_MINIMA = 10.0`.
   Em `cena.rs`, extrair de `desenhar_aviso` a função
   `fn fonte_que_cabe(ui, texto, largura, altura_max, linhas_max, maximo, minimo) -> f32`. O aviso passa
   `altura_max = f32::INFINITY` e mantém o comportamento atual. Extrair também
   `fn escrever_ajustado(ui, rect, texto, cor, linhas_max, maximo, minimo, alinhamento)`, que usa `escrever_em` e
   `texto_fixo` — arquivos: `crates/olimpic-app/src/{tema.rs,cena.rs}` — teste: `tema::tests::contraste_da_aula` exige
   ≥ 4,5 para `LEGENDA_TEXTO`/`LEGENDA_FUNDO`, `ESTADO_AULA_TEXTO`/`LEGENDA_FUNDO` e `TITULO_REGIAO`/`LOUSA`. Falha
   sem as cores. `sentar_alunos::aviso_cabe_na_faixa_e_nao_cobre_alunos_nem_carteiras` continua passando (prova de que
   a extração não mudou o aviso).

10. **App: integração e desenho.** Em `interacao.rs`:
    - `EstadoCena` ganha `regencia: Regencia` e deixa de ter `#[derive(Default)]`; o `impl Default` manual usa
      `Regencia::nova(catalogo::aula_em_uso())`;
    - `avancar(agora)` repassa os eventos da sessão a `regencia.reagir` e depois chama `regencia.avancar(agora)`;
      `aplicar` repassa `da_sessao` a `regencia.reagir(&da_sessao, self.agora)`;
    - novos `pub fn regencia(&self)`, `pub(crate) fn comandar(&mut self, c: Comando)` e
      `pub fn drenar_pedidos_voz(&mut self)`, mais `pub(crate) fn tratar_atalhos(&mut self, ui)`, que só age com motor
      e usa a tabela única `ATALHOS: [(Key, Comando); 8]` = P, V, A, Plus, Equals (→ `MaisRapido`), Minus, S e F,
      com `key_pressed`.
    Em `cena.rs`, a ordem em `cena_sala` é: `avancar` → `tratar_atalhos` → fundo, lousa, professor e carteiras →
    avatares → **botões da faixa**, que ficam depois dos avatares na ordem do Tab, cada um com
    `ui.add_enabled_ui(b.habilitado, |ui| ui.put(rect, Button::new(RichText(rotulo).size(tema::tamanho_botao(..)))))`,
    `.on_hover_text(dica)` e, ao ser clicado, `comandar` → conteúdo da lousa → estado e legenda → aviso → aluno
    arrastado. Detalhes:
    - lousa: se `motor.mostra_quadro()`, chama a nova `desenhar_quadro(ui, quadro_rect, motor)`, que desenha o título
      da aula, os títulos das regiões visíveis (em `TITULO_REGIAO`), uma linha fina entre as regiões e as entradas
      visíveis alinhadas à esquerda na fatia do `layout_quadro` do core, com `escrever_ajustado`; senão, chama
      `escrever_na_lousa` com o conteúdo da sessão, como hoje;
    - faixa: só com motor. Desenha `LEGENDA_FUNDO` em `l.faixa_aula` menos os botões, faz
      `rotular(ROTULO_FAIXA_AULA)`, escreve `motor.estado()` em `estado_aula` e `motor.legenda()` em `legenda`, com até
      `legenda_linhas` linhas;
    - repaint: o menor entre `sessao.ate_proxima_mudanca` e `regencia.ate_proxima_mudanca`.
    Em `lib.rs`, trocar o comentário "item 6" por `voz::executar(self.estado.drenar_pedidos_voz())` (passo 12) —
    arquivos: `crates/olimpic-app/src/{interacao.rs,cena.rs,lib.rs}`, `crates/olimpic-app/tests/contagem_inicio.rs`
    — teste: em `contagem_inicio.rs`, `pede_repaint_so_durante_a_contagem` vira `pede_repaint_na_contagem_e_na_aula`:
    em T0+5 (abertura) o atraso fica entre 0 e 1 s, e depois de Ana levantar (L) volta a ser maior que 1 s. Os demais
    testes de `contagem_inicio` passam sem mudança, porque a abertura mantém "Olá, Ana!" e "Vamos começar." na lousa
    por 3 s.

11. **Testes de tela do motor.** Mover `sentar_pelo_teclado`, `na_lousa` e `sem_no` de `contagem_inicio.rs` para
    `tests/comum/mod.rs` e criar `layout_na_tela(h) -> (LayoutSala, Pos2)`, a partir do retângulo de `ROTULO_SALA`, em
    `comum`; `faixa_do_aviso` em `sentar_alunos.rs` passa a usá-la. Criar `crates/olimpic-app/tests/motor_aula.rs`
    com `T0 = 100`, a aula iniciada em T0+5 e a 1ª fala em T0+8, e com os testes:
    - `aula_comeca_com_saudacao_e_segue_para_a_fala`: em T0+7,9 a lousa tem "Olá, Ana!"; em T0+8 a faixa tem "Antes
      de começar, vamos lembrar de metades." e a lousa tem o título da aula;
    - `para_na_pergunta_e_pular_segue`: em T0+200, a legenda é "Pergunta: Quanto é metade de 16?" e o estado termina
      em "Aguardando resposta"; um clique em "Pular pergunta" mostra "Este é o problema de hoje.";
    - `escreve_na_regiao_planejada`: depois de pular r1, aos +3,0 + 2,5 s o nó "Soma 20, diferença 4" está dentro da
      fatia da entrada 0 da região 0 de `layout_quadro` (convertida pela origem, com tolerância de 0,5) e "Problema-âncora"
      está visível; "Método" não existe;
    - `pausar_pelo_botao_e_pelo_teclado`: "Pausar" → o rótulo vira "Continuar" e a legenda não muda depois de +100 s;
      P continua;
    - `velocidade_pelo_botao_e_teclado`: "Velocidade 1×" → "Velocidade 1,5×"; a tecla Minus → "Velocidade 1×"; a tecla
      Plus duas vezes → "Velocidade 2×";
    - `voltar_e_avancar_etapa_recompoem_a_lousa`: A leva à exploração; anda até "maior = 8 + 4 = 12"; V uma vez →
      só "Soma 20, diferença 4"; V de novo (menos de 2 s depois) → nenhuma entrada;
    - `levantar_encerra_a_aula_e_esvazia_a_faixa`: L em Ana → nenhum nó "Pausar" nem `ROTULO_FAIXA_AULA`, e a lousa
      volta à identidade;
    - `controles_e_legenda_dentro_da_faixa`: em todas as `RESOLUCOES_DE_REFERENCIA`, os 6 botões existem pelo rótulo,
      estão dentro de `faixa_aula` e não cobrem nenhuma carteira; a legenda está dentro de `legenda`;
    - `quadro_final_cabe_nas_regioes`: em todas as resoluções, 7 × A (a partir da abertura) até `Concluida`, e cada entrada da mínima fica
      dentro da sua fatia (tolerância de 0,5) e dentro da lousa. É o teste que vai proteger o conteúdo do item 8;
    - `voz_liga_e_pede_fala`: sem ligar, `drenar_pedidos_voz()` vem vazio; depois de "Ligar voz" o rótulo vira
      "Desligar voz", e a próxima fala gera `Falar`; "Pausar" gera `Calar`;
    - `atalhos_batem_com_o_core`: para cada `(key, comando)` de uma cópia pública da tabela
      (`olimpic_app::ATALHOS`, reexportada), `comando.atalho() == Some(key.symbol_or_name())`, exceto `Equals`
      (alternativa de `Plus`), e todo `Comando` com atalho tem tecla;
    - `tab_chega_aos_avatares_antes_dos_botoes`: com a aula rodando, o 1º Tab foca Ana.
    Arquivos: `crates/olimpic-app/tests/{motor_aula.rs,comum/mod.rs,contagem_inicio.rs,sentar_alunos.rs}`,
    `crates/olimpic-app/src/lib.rs` (`pub use interacao::ATALHOS`). Cada teste falha sem os passos 8 a 10, porque os
    nós e rótulos não existiriam.

12. **Voz do navegador.** Criar `crates/olimpic-app/src/voz.rs` com `pub fn executar(pedidos: Vec<PedidoVoz>)`.
    No `#[cfg(target_arch = "wasm32")]`, usa `web_sys::window()?.speech_synthesis()`: `Calar` → `cancel()`;
    `Falar` → `cancel()` + `SpeechSynthesisUtterance::new_with_text`, `set_lang(VOZ_IDIOMA)`, `set_rate(taxa)` e
    `speak`. Os erros vão para `log::warn!` e nunca causam pânico. No nativo, o corpo é vazio (`let _ = pedidos;`). Em
    `crates/olimpic-app/Cargo.toml`, acrescentar as features `"SpeechSynthesis"` e `"SpeechSynthesisUtterance"` ao
    `web-sys` do alvo wasm (a versão continua só no workspace) — arquivos: `crates/olimpic-app/src/{voz.rs,lib.rs}`,
    `crates/olimpic-app/Cargo.toml` — teste: o clippy WASM e o `trunk build` do portão completo compilam o ramo wasm;
    `voz_liga_e_pede_fala` (passo 11) cobre os pedidos. O smoke headless continua OK, porque a voz começa desligada.

13. **Documentação e portão.** Atualizar a tabela "Passos (como o motor os percorre)" do doc de
    `crates/olimpic-core/src/aula/mod.rs`, citando as constantes de `motor` e a regra de que `pergunta` espera
    `seguir`. Acrescentar a `aulas/LEIA-ME.md` uma linha sobre qual aula a sala carrega (`olimpic_core::catalogo`).
    Rodar `source scripts/cargo-env.sh && bash scripts/check.sh --quick`, corrigir o fmt e o clippy e fazer o commit no
    branch `feat/motor-aula` — arquivos: `crates/olimpic-core/src/aula/mod.rs`, `aulas/LEIA-ME.md` — teste: o portão
    rápido.

## Paralelismo
Sequencial, num único worktree (`../Olimpic-wt/motor-aula`). Os passos 9 a 12 do app dependem da API do core dos
passos 3 a 8. O passo 8 depende de `sala::BOTOES_AULA`, definido no passo 7. Os passos 1, 2, 3 e 8 mexem em
`sessao.rs` e `lib.rs`. Separar em dois worktrees (core e app) obrigaria a congelar a API antes de testá-la na tela, e
um merge do app sem o core não compila.

## Ordem de merge
feat/motor-aula

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core --test motor_aula` → ≥ 15 testes passando, 0 falhas
      (passos 3, 4 e 5).
- [ ] `cargo test -p olimpic-core motor::` → os unitários de `motor` (durações, velocidades, quadro, layout e
      regência), ≥ 15 passando.
- [ ] `cargo test -p olimpic-core sessao` → os 21 testes atuais (com os 2 de D6 atualizados) mais
      `aviso_de_troca_com_outro_durante_a_aula`, 0 falhas.
- [ ] `cargo test -p olimpic-core sala` → todos passando, com `faixa_da_aula_livre` dentro de `conferir_invariantes`.
- [ ] `cargo test -p olimpic-app --test motor_aula` → 12 passando.
- [ ] `cargo test -p olimpic-app --test contagem_inicio`, `--test sentar_alunos` e `--test cena_sala` → todos passando.
      A única asserção alterada é a de `pede_repaint_na_contagem_e_na_aula`.
- [ ] `grep -rnE "Instant|SystemTime|chrono|std::time" crates/olimpic-core/src` → nenhuma linha.
- [ ] `grep -rn "fn relogio\|fn instante" crates/olimpic-core/src/sessao.rs` → nenhuma linha (o relógio está em
      `relogio.rs`).
- [ ] `grep -rn "Color32::from_rgb" crates/olimpic-app/src | grep -v tema.rs` → nenhuma linha.
- [ ] `grep -rnE '"[^"]*(Pausar|Continuar|Voltar etapa|Avançar etapa|Velocidade|Pergunta:|Pular pergunta|Ligar voz|Desligar voz)[^"]*"' crates/olimpic-app/src`
      → nenhuma linha (os textos vêm do core).
- [ ] `grep -rn 'include_str!.*minima.json' crates/olimpic-core/src crates/olimpic-app/src` → exatamente 2 linhas:
      `catalogo.rs` (produção) e o teste que já existe em `aula/mod.rs`.
- [ ] `bash scripts/check.sh` passa: o portão completo, com arquitetura do core sem UI, clippy WASM, `trunk build` e
      `smoke web: OK`.
- [ ] Manual (`bash scripts/app.sh serve`): ao sentar Ana, a contagem vai de 5 a 1; aparecem "Olá, Ana!" por 3 s e
      depois a legenda "Antes de começar, vamos lembrar de metades." na faixa abaixo da lousa, com o título da aula no
      topo do quadro. A aula para em "Pergunta: Quanto é metade de 16?". "Pular pergunta" segue, e "Soma 20, diferença
      4" aparece letra a letra na coluna "Problema-âncora". P pausa e continua, V e A voltam e avançam etapa (o quadro
      se recompõe), "+" e "-" trocam a velocidade, e "Ligar voz" faz o navegador ler as falas. Ao levantar Ana, a aula
      some.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| `Harness::run` roda um quadro só quando o repaint tem atraso, e um clique não aparece no mesmo quadro | alta se ignorado | Ordem fixa no passo 10: atalhos no início, botões antes do conteúdo da lousa e da legenda |
| Atraso de repaint muito curto faz o `run` estourar `max_steps` | média | `ate_proxima_mudanca` limitado a `[1/60, 1.0]`, com teste no core (`repaint_so_quando_o_tempo_corre`) |
| O relógio implícito do kittest (0,25 s por passo) inicia a aula em algum teste antigo de `sentar_alunos`, e os botões entram no Tab | baixa | Os botões ficam depois dos avatares na ordem do Tab (teste `tab_chega_aos_avatares_antes_dos_botoes`). Se um teste antigo quebrar, congelar o tempo com `no_instante(T0)` no início dele, sem mudar asserções |
| `Key::symbol_or_name()` de Minus ou Plus não é "-" ou "+" | média | `atalhos_batem_com_o_core` é a fonte: o texto do atalho no core segue o símbolo da egui, ajustado num lugar só |
| `web_sys::SpeechSynthesis` exige `web_sys_unstable_apis` ou quebra o clippy WASM | baixa | O passo 12 é isolado. Se não compilar sem flags instáveis, `voz::executar` fica vazio também no wasm, o botão "Ligar voz" sai de `BOTOES` (e `BOTOES_AULA` passa a 5), e o executor registra isso no relatório como pendência para o orquestrador |
| A faixa reservada encolhe as carteiras (cerca de 20% a 1280×720; no mínimo de 320×360 sobra uma faixa estreita) | média | Os invariantes de `sala` (dentro, sem sobreposição, 2/3 de baixo) rodam também no mínimo. As capturas de `smoke-web.sh --capturas` mostram o resultado nas 3 resoluções |
| O quadro da aula piloto (item 8) não cabe nas regiões | média | `quadro_final_cabe_nas_regioes` roda com a aula em uso: no item 8 ele passa a testar a piloto e falha se o conteúdo não couber |
| Botão com rótulo longo ("Velocidade 1,5×") cortado em tela estreita | média | Grade 2 × 3 (cerca de 170 pt por botão a 1280×720) e `tamanho_botao` limitado. O teste confere a presença e a posição dos 6 rótulos em todas as resoluções |
| O item 7 vai pôr campos de texto, e P, V, A, S e F passam a disparar enquanto o aluno digita | certa no item 7 | Fica fora do escopo e documentado no doc de `tratar_atalhos`: o item 7 precisa ignorar os atalhos enquanto um `TextEdit` tem o foco |
| Ponto flutuante nos tempos | baixa | Constantes diádicas (0,5, 0,125, 1, 2, 3) e fatores 0,5, 1, 1,5 e 2 tornam exatas as somas dos testes |

## Ressalvas pendentes afetadas
- **contagem-inicio D6 (minor)**: **resolvida** no passo 2. A troca com outros sentados passa a avisar quem herdou a
  contagem, e a troca durante a aula diz "aula encerrada". Isso importa agora, porque o motor torna visível o
  encerramento da aula.
- formato-aula D11 e D12: não afetadas (arquivos fora deste plano).
