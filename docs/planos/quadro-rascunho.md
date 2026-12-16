# Plano: quadro-rascunho

**Item do roadmap:** 8c. Quadro de rascunho do aluno (pedido do usuário em 2026-12-06: *"gostaria que tivesse um
quadro branco aonde o aluno pudesse montar a conta e fazer ela antes de enviar, como se fosse um rascunho mesmo."*).
É uma folha em branco onde o aluno desenha à mão livre com mouse, caneta ou dedo e apaga com a borracha ou com
"limpar tudo". O rascunho fica disponível enquanto a pergunta está aberta e não é corrigido. Os traços são dados puros
no core, com testes, e o app só desenha e traduz os eventos. A folha tem de caber em todas as telas testadas, inclusive
na mínima.
**Tipo de entrega:** ui (+ codigo). O crítico usa a rubrica `ui` e os critérios obrigatórios. A parte do core
(modelo, layout, regência) também é avaliada pelos critérios `tests`, `invariants` e `determinism` da rubrica `codigo`.
**Data:** 2026-12-06

**Ponto de partida:** os itens 8a (`fala-fluida`) e 8b (explicar os métodos) entram no `main` **antes** deste.
O worktree é criado (`scripts/wt.sh new quadro-rascunho`) **a partir do `main` já com os dois mergeados**. O 8a mexe em
`motor/regencia.rs`/`motor/mod.rs`/`voz.rs`. Se ele tiver acrescentado variantes a `Comando` ou métodos à `Regencia`,
o executor soma as variantes deste plano às que encontrar e não reverte nada do 8a.

## Objetivo
Durante uma pergunta, o aluno abre um **rascunho**: uma folha branca quadriculada onde ele monta e faz a conta à mão
livre (mouse, caneta ou toque), troca a caneta pela borracha, desfaz e limpa tudo. O rascunho nasce vazio em cada
pergunta, continua lá entre as tentativas, não vale nota e some quando a pergunta acaba.

## Fora do escopo
- Guardar o rascunho (localStorage) ou mandá-lo junto com a resposta. `persistencia.rs`, `caderno.rs` e o JSON do
  caderno **não mudam**.
- Reconhecer a escrita (OCR), corrigir ou comentar o rascunho.
- Borracha parcial, que corta um pedaço do traço. A borracha deste item apaga o **traço inteiro** que ela toca
  (borracha de traço). O "Desfazer" cobre o erro de apagar demais.
- Escolher cor ou espessura, dar zoom ou rolar a folha, e gestos de dois dedos (pinça).
- Desenhar pelo teclado. O rascunho é opcional e a resposta continua 100% acessível pelo teclado (ver Acessibilidade).
- Rascunho fora de pergunta: nas falas, nos exemplos resolvidos, no resumo ou no caderno.
- Mudar o `LayoutSala` (faixa, painel, carteiras). Só entram as duas mudanças do passo 2: `LARGURA_BOTAO_AULA_MAX`
  passa a `pub(crate)` e nasce a função `telas_testadas`.
- O painel de ~33 px de altura na tela de 320×360, que já existe e foi aceito no FEITO. Este item não piora nem resolve
  isso.

## Decisões de projeto (tomadas pelo planejador; o usuário pode revê-las no portão do item 9)
1. **Vida do rascunho:** ele mora na pergunta ativa do `Atendimento` (`PerguntaAtiva`). Nasce vazio em `chegou` e
   morre em `saiu`, ou seja, ao seguir a aula, pular, voltar ou avançar etapa, ao fim da aula e quando o aluno levanta.
   Sobrevive às tentativas erradas e à pergunta encerrada, até "Seguir a aula". Assim "dura enquanto a pergunta está
   aberta" vale **por construção**.
2. **Aberto/fechado:** é uma preferência da aula, guardada no `Atendimento`. Começa fechado. Se o aluno o deixar
   aberto, a próxima pergunta já chega com o rascunho aberto (e vazio). Uma aula nova volta a fechá-lo.
3. **Onde aparece**, decidido por uma regra pura no core (`rascunho::layout_rascunho`), escolhida pelo tamanho da tela:
   - **Lado a lado** (painel largo): o painel da pergunta se divide em pergunta à esquerda (45%) e folha à direita.
   - **Empilhado** (painel alto e estreito): a pergunta fica em cima (40%) e a folha embaixo.
   - **Frente** (painel baixo demais, como na tela mínima): a folha cobre a faixa da parede, onde ficam a lousa e o
     professor. A pergunta continua no painel. Fechar o rascunho mostra a lousa de novo.
   - O botão **"Abrir rascunho"/"Fechar rascunho"** fica **sempre no mesmo lugar**: no canto superior direito do
     painel, numa coluna com a largura de um botão da faixa (no máximo 170 pt). Nos modos lado a lado e empilhado, as
     outras ferramentas (borracha/caneta, desfazer, limpar tudo) ficam na mesma coluna, logo abaixo. No modo frente,
     elas ficam numa coluna à direita da folha.
4. **"Limpar tudo" pode ser desfeito.** O "Desfazer" volta a última mudança: um traço, uma passada de borracha ou a
   limpeza. Desfazer é a forma de "confirmar ação destrutiva" sem caixa de diálogo, numa tela que já é apertada.
5. **Coordenadas:** os traços guardam pontos lógicos relativos ao canto da folha. Se a janela muda de tamanho, o
   desenho não estica: o que cair fora da folha nova fica cortado, e "Limpar tudo" apaga.
6. **Quadriculado claro** na folha, a cada 24 pt, para alinhar os algarismos da conta armada ("montar a conta").

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `PerguntaAtiva`, `Atendimento::chegou`/`saiu`/`iniciar_aula`/`caderno_aberto` | `crates/olimpic-core/src/motor/atendimento.rs` | O rascunho entra como campo da pergunta ativa. A vida dele segue `chegou`/`saiu` sem código novo de limpeza, e a visibilidade usa `caderno_aberto` |
| `Comando`, `Comando::TODOS`, `Comando::atalho`, `descricao`, `dica_do`, `Botao` | `crates/olimpic-core/src/motor/regencia.rs` | 4 comandos novos com rótulo, dica e atalho no mesmo formato dos botões da faixa. O app os desenha com o mesmo desenhista de botão |
| Padrão "rótulo muda com o estado" (`botao_caderno`: "Caderno de erros (n)"/"Fechar caderno") | `regencia.rs` | `botao_rascunho`: "Abrir rascunho"/"Fechar rascunho"; borracha: "Usar borracha"/"Usar caneta" |
| `LayoutSala` (`painel`, `frente`, `lousa`, `margem()`, `botoes_aula[0]` para a altura e a largura do botão), `Retangulo` (`contem`, `sobrepoe`, `encolhido`), `LARGURA_ALTERNATIVA_MIN`, `LARGURA_BOTAO_AULA_MAX` | `crates/olimpic-core/src/sala.rs` | Base da geometria do rascunho. Os botões têm o tamanho dos da faixa (uma regra só), e a largura mínima da pergunta é `LARGURA_ALTERNATIVA_MIN` |
| Lista "referências + tela mínima", hoje repetida em `sala.rs` (`tamanhos()` dos testes) e 3 vezes nos testes de `cena.rs` | `sala.rs`, `crates/olimpic-app/src/cena.rs` | Extraída para `pub fn telas_testadas() -> Vec<(f32, f32)>` em `sala.rs`, usada pelos testes antigos e pelos novos (5º uso, então tem de ir para um lugar único) |
| `para_rect`, `desenhar_botao`, `escrever_ajustado` | `crates/olimpic-app/src/cena.rs` (hoje privados) | Passam a `pub(crate)`. O painel e o novo `rascunho.rs` do app os usam em vez de copiar |
| `tema::tamanho_botao`, `tema::FONTE_MINIMA_FAIXA`, `tema::tamanho_painel`, `PAINEL_FUNDO`, `PAINEL_BORDA` e o teste `razao_contraste` | `crates/olimpic-app/src/tema.rs` | As fontes dos botões e da dica e o fundo da área do modo frente. O contraste das cores novas é conferido pelo mesmo teste |
| `EstadoCena::comandar`, `ATALHOS`, `tratar_atalhos` (ignora atalhos com campo de texto em foco) | `crates/olimpic-app/src/interacao.rs` | Botões e atalhos do rascunho passam pelo mesmo caminho. Digitar "d" na resposta não desfaz nada |
| Teste `rotulos_dos_botoes_cabem_sem_truncar` | `cena.rs` (tests) | Modelo do teste de que os rótulos do rascunho cabem |
| Auxiliares de tela `em_aula`, `em_aula_com`, `ir_para_pergunta`, `campo`, `clicar`, `foco`, `no_instante`, `layout_na_tela`, `na_tela`, `retangulo`, `situacao`, `sem_no` | `crates/olimpic-app/tests/comum/mod.rs` | Os testes de tela novos usam esses auxiliares sem alterar `comum/mod.rs` |
| `em_r1()`, `HOJE`, `texto()` nos testes da regência | `regencia.rs` (`mod tests`) | Os testes de regência do rascunho reaproveitam a regência parada em r1 |

## Especificação

### Core: `crates/olimpic-core/src/rascunho/mod.rs` (modelo, regras e textos)
Tipos (todos `Debug, Clone, PartialEq`):
- `Ponto { x: f32, y: f32 }`: pontos lógicos relativos ao canto superior esquerdo da folha.
  - `Ponto::da_tela(x: f32, y: f32, folha: &Retangulo) -> Option<Ponto>` recebe coordenadas relativas à sala e
    devolve o ponto relativo à folha, **preso** a `[0, largura] × [0, altura]`. Devolve `None` se `x` ou `y` não for
    finito.
  - `Ponto::na_tela(&self, folha: &Retangulo) -> (f32, f32)` faz o inverso.
- `Traco { pontos: Vec<Ponto> }`. Um traço de 1 ponto é um pingo, desenhado como um círculo.
- `Ferramenta { Caneta, Borracha }`.
- `Gesto { Pressionar(Ponto), Arrastar(Ponto), Soltar }`.
- `Rascunho` com campos privados: `tracos: Vec<Traco>`, `em_curso: Option<Traco>`, `ferramenta`,
  `ultimo_da_borracha: Option<Ponto>`, `historico: Vec<Vec<Traco>>` e um marcador de gesto de borracha que já apagou
  algo. Métodos públicos:
  - `aplicar(&mut self, g: Gesto)`, `alternar_ferramenta()`, `desfazer() -> bool`, `limpar_tudo()`;
  - `tracos() -> impl Iterator<Item = &Traco>` (os guardados e, por último, o em curso), `ferramenta()`, `vazio()`,
    `pode_desfazer()`, `total_pontos()`, `rotulo() -> String`.
- `posicoes_quadricula(comprimento: f32) -> impl Iterator<Item = f32>`: `LADO_QUADRICULA`, `2×LADO_QUADRICULA`, …,
  sempre menores que `comprimento`.

Constantes: `ESPESSURA_TRACO = 3.0`, `RAIO_BORRACHA = 12.0`, `DISTANCIA_MIN_PONTOS = 1.5`,
`MAX_PONTOS_RASCUNHO = 20_000`, `HISTORICO_MAX = 50`, `LADO_QUADRICULA = 24.0`.

Textos (fonte única):
| Constante | Texto |
|---|---|
| `ROTULO_ABRIR_RASCUNHO` | `Abrir rascunho` |
| `ROTULO_FECHAR_RASCUNHO` | `Fechar rascunho` |
| `ROTULO_USAR_BORRACHA` | `Usar borracha` |
| `ROTULO_USAR_CANETA` | `Usar caneta` |
| `ROTULO_DESFAZER` | `Desfazer` |
| `ROTULO_LIMPAR_TUDO` | `Limpar tudo` |
| `ROTULO_FOLHA` | `Folha de rascunho`. `rotulo()` devolve `Folha de rascunho (vazia)`, `(1 traço)` ou `(N traços)` |
| `DICA_FOLHA_VAZIA` | `Faça aqui suas contas. O rascunho não vale nota e é apagado quando a pergunta acaba.` |

Regras, numeradas no `//!` do módulo e cada uma com teste:
1. **Caneta:** `Pressionar(p)` começa `em_curso` com `[p]`. `Arrastar(p)` acrescenta `p` se ele estiver a
   `≥ DISTANCIA_MIN_PONTOS` do último ponto. `Soltar` guarda o traço (antes, empilha uma cópia de `tracos` no
   histórico). Toque sem arraste vira um traço de 1 ponto. `Arrastar` e `Soltar` sem `Pressionar` não fazem nada.
2. **Teto:** com `total_pontos() == MAX_PONTOS_RASCUNHO`, pontos novos são ignorados, inclusive o `Pressionar`.
3. **Borracha:** apaga **cada traço inteiro** que tenha algum segmento a uma distância
   `≤ RAIO_BORRACHA + ESPESSURA_TRACO / 2` do ponto da borracha (distância ponto–segmento; para o pingo, distância
   ponto–ponto). Entre o último ponto da borracha e o novo, o caminho é amostrado em passos de no máximo
   `RAIO_BORRACHA / 2`, então um arraste rápido não pula traços. Um gesto de borracha que apagou algo vira **uma**
   mudança no histórico. Um gesto que não apagou nada não entra no histórico.
4. **Desfazer:** volta à cópia mais recente do histórico (`false` se ele está vazio). O histórico guarda no máximo
   `HISTORICO_MAX` cópias e descarta a mais antiga.
5. **Limpar tudo:** sem traços, não faz nada e não entra no histórico. Com traços, empilha uma cópia e esvazia.
6. **Gesto em curso:** `alternar_ferramenta`, `desfazer` e `limpar_tudo` primeiro encerram o gesto em curso, como um
   `Soltar`, e depois agem.

### Core: `crates/olimpic-core/src/rascunho/layout.rs` (onde aparece)
`pub enum ModoRascunho { LadoALado, Empilhado, Frente }` e:
```rust
pub struct LayoutRascunho {
    pub modo: ModoRascunho,
    pub alternar: Retangulo,          // "Abrir/Fechar rascunho": sempre no canto superior direito do painel
    pub pergunta_fechado: Retangulo,  // a pergunta com o rascunho fechado (o painel sem a coluna)
    pub pergunta_aberto: Retangulo,   // a pergunta com o rascunho aberto
    pub regiao: Retangulo,            // folha + ferramentas (no modo Frente, a área que cobre a parede)
    pub folha: Retangulo,
    pub ferramentas: [Retangulo; FERRAMENTAS], // FERRAMENTAS = 3: borracha/caneta, desfazer, limpar tudo
}
pub fn layout_rascunho(l: &LayoutSala) -> LayoutRascunho
```
A função é pura e depende só do tamanho da tela. Regras, com `vao = l.margem() / 2`,
`alt = l.botoes_aula[0].altura` e `col = l.botoes_aula[0].largura.min(LARGURA_BOTAO_AULA_MAX)`:
- **Coluna** à direita do painel: `x = painel.direita() − vao − col`.
- **Alternar:** largura `col`, altura `alt.min(painel.altura)`,
  `y = painel.y + ((painel.altura − altura) / 2).clamp(0, vao)`. Com isso o botão cabe até no painel de 27,6 pt.
- **`pergunta_fechado`** = `{x: painel.x, y: painel.y, largura: coluna.x − vao − painel.x, altura: painel.altura}`
  (a "esquerda" do painel).
- **Cabem as ferramentas no painel** se `4·alt + 3·vao ≤ painel.altura − 2·vao`.
- **Lado a lado é possível** se as ferramentas cabem no painel, `0,45·esq.largura ≥ LARGURA_ALTERNATIVA_MIN`,
  `0,55·esq.largura − vao ≥ FOLHA_LARGURA_MIN` e `painel.altura − 2·vao ≥ FOLHA_ALTURA_MIN`. Nesse modo, a pergunta é
  a esquerda com `0,45·esq.largura` e a folha fica no resto da esquerda, com `y = painel.y + vao` e altura
  `painel.altura − 2·vao`.
- **Empilhado é possível** se as ferramentas cabem no painel,
  `esq.largura ≥ max(LARGURA_ALTERNATIVA_MIN, FOLHA_LARGURA_MIN)` e
  `painel.altura − 2·vao ≥ PERGUNTA_ALTURA_MIN + vao + FOLHA_ALTURA_MIN`. Nesse modo, a pergunta é a esquerda com
  altura `max(PERGUNTA_ALTURA_MIN, 0,4·(painel.altura − 2·vao))` e a folha fica embaixo dela, com a largura da esquerda.
- **Escolha:** se `esq.largura ≥ esq.altura`, tenta Lado a lado, depois Empilhado. Senão, tenta Empilhado, depois
  Lado a lado. Se nenhum for possível, usa **Frente**.
- Nos modos Lado a lado e Empilhado, as 3 ferramentas ficam empilhadas na coluna, abaixo de `alternar`, separadas por
  `vao`. A `regiao` é a união da folha com a coluna.
- No modo **Frente**: `regiao = {x: margem, y: lousa.y, largura: tela.largura − 2·margem, altura: lousa.altura}`. As 3
  ferramentas ficam empilhadas no topo de uma coluna de largura `col` à direita da região, e a folha fica no resto da
  região (menos `vao`). `pergunta_aberto = pergunta_fechado`.
- Constantes: `FOLHA_LARGURA_MIN = 200.0`, `FOLHA_ALTURA_MIN = 100.0`, `PERGUNTA_ALTURA_MIN = 80.0`,
  `PROPORCAO_PERGUNTA_LADO = 0.45`, `PROPORCAO_PERGUNTA_EMPILHADO = 0.4`. A largura mínima da pergunta é a
  `sala::LARGURA_ALTERNATIVA_MIN`, sem constante nova.

Modos esperados (simulados pelo planejador com as fórmulas de `layout_sala`; o teste do passo 2 é a fonte da verdade):
| Tela | Modo | Folha aprox. (L×A) |
|---|---|---|
| 1280×720, 1366×768, 1920×1080, 2560×1440, 1280×1024, 3840×1080 | LadoALado | 580×271 … 1972×434 |
| 720×1280 | Empilhado | 507×301 |
| 320×360 (mínima) | Frente | 204×120 |
| extras: 800×600 / 1024×600 | LadoALado | 321×158 / 463×226 |
| extras: 412×915 / 360×640 | Empilhado | 258×192 / 226×117 |
| extras: 640×360 / 1000×360 | Frente | 452×120 / 846×120 |

Se uma linha das 8 telas de referência e da mínima der outro modo, o executor **não** muda as constantes para forçar o
resultado. Ele confere a conta, registra os números no relatório e ajusta só a tabela do teste. As linhas "extras"
podem ser corrigidas pelo número real.

### Core: `Atendimento` e `Regencia`
- `atendimento.rs`: `PerguntaAtiva` ganha `rascunho: Rascunho` (vazio em `chegou`) e o `Atendimento` ganha
  `rascunho_aberto: bool` (`false` em `novo` e em `iniciar_aula`). Métodos novos:
  - `rascunho(&self) -> Option<&Rascunho>`, que é `Some` com pergunta ativa;
  - `rascunho_aberto(&self) -> bool`;
  - `rascunho_visivel(&self) -> Option<&Rascunho>`: só com o rascunho aberto, pergunta ativa e caderno fechado;
  - `alternar_rascunho(&mut self)`: só age com pergunta ativa e caderno fechado;
  - `pub(crate) fn rascunho_em_uso(&mut self) -> Option<&mut Rascunho>`: `Some` só quando o rascunho está visível.
  - Nova regra no `//!`: "14. **Rascunho:** ver `crate::rascunho`. Nasce em `chegou`, morre em `saiu`, nunca entra em
    `avaliar`, no feedback, no registro nem no caderno."
- `regencia.rs`:
  - Novos `Comando::{AlternarRascunho, AlternarBorracha, DesfazerRascunho, LimparRascunho}`, incluídos em
    `Comando::TODOS`.
  - Atalhos: `"R"`, `"B"`, `"D"` e `None` ("Limpar tudo" não tem atalho, para não ser apertado sem querer).
  - Descrições: "Abre ou fecha o rascunho da pergunta"; "Troca entre a caneta e a borracha do rascunho"; "Desfaz a
    última mudança no rascunho"; "Apaga o rascunho inteiro (dá para desfazer)".
  - `executar` trata os 4 comandos antes do `let Some(motor)`: alternar vai para `atendimento.alternar_rascunho()` e os
    outros três agem em `rascunho_em_uso()`. Sem pergunta, com o caderno aberto ou com o rascunho fechado, nada
    acontece.
  - Métodos novos:
    - `botao_rascunho(&self) -> Option<Botao>`: `None` sem pergunta ou com o caderno aberto; rótulo
      Abrir/Fechar conforme o estado.
    - `botoes_rascunho(&self) -> Vec<Botao>`: vazio se o rascunho não está visível. Senão traz 3 botões, na ordem de
      `ferramentas`. A borracha mostra "Usar borracha" com a caneta ativa e "Usar caneta" com a borracha ativa.
      "Desfazer" fica habilitado com `pode_desfazer()` e "Limpar tudo" com `!vazio()`.
    - `rascunho_visivel(&self) -> Option<&Rascunho>`.
    - `no_rascunho(&mut self, g: Gesto)`, que delega a `rascunho_em_uso()`.
  - O braço `unreachable!` de `botoes()` passa a listar as 4 variantes novas.

### App
- `crates/olimpic-app/src/rascunho.rs` (novo): `pub(crate) fn desenhar(ui, estado: &mut EstadoCena, lr: &LayoutRascunho, origem: Pos2)`.
  Com `estado.regencia().rascunho_visivel()`:
  1. No modo Frente, pinta a `regiao` com `PAINEL_FUNDO` e `PAINEL_BORDA`, como o painel.
  2. Pinta a folha (`RASCUNHO_FOLHA`), o quadriculado (`posicoes_quadricula`, `RASCUNHO_QUADRICULA`) e a borda.
  3. Pinta os traços com `painter.with_clip_rect(folha)`: `Shape::line` com `Stroke::new(ESPESSURA_TRACO, RASCUNHO_TINTA)`,
     e `circle_filled` de raio `ESPESSURA_TRACO / 2` para o traço de 1 ponto.
  4. Com o rascunho vazio, escreve `DICA_FOLHA_VAZIA` centralizada (`escrever_ajustado`, até 4 linhas,
     `RASCUNHO_DICA`).
  5. Registra a folha com `ui.interact(folha, id, Sense::drag())` e
     `widget_info(WidgetInfo::labeled(Role::Canvas, true, rascunho.rotulo()))`. O cursor é `Crosshair`. Com a
     borracha, desenha um anel de raio `RAIO_BORRACHA` (`RASCUNHO_BORRACHA`) na posição do ponteiro.
  6. Traduz a resposta da folha em gestos:
     - `drag_started` → `Pressionar(interact_pointer_pos)`;
     - `dragged` (fora do quadro de início) → um `Arrastar` para **cada** `Event::PointerMoved` do quadro, em ordem
       (fidelidade com caneta e dedo). Sem nenhum, usa `interact_pointer_pos`;
     - `drag_stopped` → os `PointerMoved` do quadro e depois `Soltar`.
     - A conversão é `Ponto::da_tela(pos − origem, &lr.folha)`, e cada gesto chama `estado.gesto_rascunho(g)`.
  7. Desenha os botões de `botoes_rascunho()` em `lr.ferramentas` com `cena::desenhar_botao`
     (`tema::tamanho_botao`, `TextWrapMode::Truncate`). Cada clique chama `estado.comandar(b.comando)` e
     `request_repaint`.
- `cena.rs`: calcula `let lr = rascunho::layout_rascunho(&l)` (do core). Passa `&lr` a `painel::desenhar` e chama
  `crate::rascunho::desenhar(ui, estado, &lr, origem)` **depois** de `desenhar_faixa_da_aula` e antes do aviso. Assim,
  no modo Frente a folha fica por cima da lousa, e em todos os modos ela fica por cima da área de cliques do painel.
  `para_rect`, `desenhar_botao` e `escrever_ajustado` passam a `pub(crate)`. Os 3 `telas` dos testes usam
  `sala::telas_testadas()`.
- `painel.rs`: a assinatura passa a ser `desenhar(ui, estado, painel: Rect, lr: &LayoutRascunho, origem: Pos2)`.
  - Fundo e borda continuam no painel inteiro.
  - Com `Conteudo::Pergunta`, o conteúdo vai para `pergunta_aberto` (com o rascunho visível) ou para
    `pergunta_fechado`, menos `MARGEM`. Caderno e resumo continuam no painel inteiro.
  - Depois do conteúdo (ordem do Tab: a resposta vem antes), desenha `regencia.botao_rascunho()` em `lr.alternar` com
    `cena::desenhar_botao`. O clique chama `comandar`.
- `interacao.rs`: `ATALHOS` passa de 9 para 12 entradas, com `(Key::R, AlternarRascunho)`, `(Key::B, AlternarBorracha)`
  e `(Key::D, DesfazerRascunho)`. Ganha `pub(crate) fn gesto_rascunho(&mut self, g: Gesto)`, que chama
  `self.regencia.no_rascunho(g)`.
- `tema.rs`: `RASCUNHO_FOLHA` (#FFFFFF), `RASCUNHO_TINTA` (#1A2A6C), `RASCUNHO_DICA` (#5F5F5F), `RASCUNHO_QUADRICULA`
  (#D6E4F0, decorativa), `RASCUNHO_BORDA = PAINEL_BORDA` e `RASCUNHO_BORRACHA = CONTORNO`. O teste
  `contraste_do_rascunho` exige TINTA/FOLHA ≥ 4,5, DICA/FOLHA ≥ 4,5 e BORDA/FOLHA ≥ 3,0.
- `index.html`: a regra CSS `canvas` ganha `touch-action: none;`, para o dedo desenhar em vez de rolar ou dar zoom na
  página.

### Acessibilidade mínima
- O botão de abrir/fechar e as 3 ferramentas são `Button` com rótulo e dica (com o atalho). Chega-se a eles pelo Tab,
  depois dos controles da resposta, e Enter ou Espaço os acionam.
- Atalhos: R abre/fecha, B troca caneta/borracha e D desfaz. Nenhum deles age com o campo de resposta em foco, regra
  que já existe em `tratar_atalhos`.
- A folha é um nó `Role::Canvas` cujo rótulo diz quantos traços há, por exemplo "Folha de rascunho (2 traços)".
- Com a folha vazia, a dica diz que o rascunho não vale nota e quando ele some.
- Desenhar exige ponteiro. Quem usa só o teclado continua respondendo normalmente, porque o rascunho é opcional.

## Passos
1. **Modelo do rascunho no core.** Arquivos: `crates/olimpic-core/src/rascunho/mod.rs` (novo) e
   `crates/olimpic-core/src/lib.rs` (`pub mod rascunho;`). Testes (`rascunho::tests`), que falham sem o modelo:
   - `caneta_guarda_traco_com_pontos_espacados`: Pressionar (0,0), Arrastar (1,0), (2,0) e (10,0), Soltar → 1 traço
     com 3 pontos, porque (1,0) cai abaixo de 1,5.
   - `toque_vira_pingo`.
   - `arrastar_e_soltar_sem_pressionar_nao_fazem_nada`.
   - `teto_de_pontos`: com `MAX_PONTOS_RASCUNHO` atingido, nada entra.
   - `borracha_apaga_traco_inteiro_pelo_segmento`: segmento de (0,50) a (200,50) e borracha em (100,60) → apagado.
     Borracha em (100, 50 + RAIO + ESPESSURA/2 + 1) → fica.
   - `borracha_rapida_nao_pula_traco`: borracha de (0,0) a (300,0) num só `Arrastar`, sobre um pingo em (150,5) →
     apagado.
   - `borracha_sem_efeito_nao_entra_no_historico`.
   - `desfazer_volta_traco_borracha_e_limpeza_em_ordem`.
   - `historico_limitado`: `HISTORICO_MAX + 5` traços → desfazer funciona exatamente `HISTORICO_MAX` vezes.
   - `limpar_vazio_nao_faz_nada`.
   - `trocar_ferramenta_no_meio_encerra_o_traco`.
   - `ponto_preso_na_folha_e_nao_finito_ignorado`, com `da_tela`/`na_tela` de ida e volta.
   - `rotulo_singular_plural_vazia`.
   - `quadricula_menor_que_o_comprimento`: `posicoes_quadricula(50)` dá `[24, 48]`.
2. **Layout do rascunho.** Arquivos: `crates/olimpic-core/src/rascunho/layout.rs` (novo) e
   `crates/olimpic-core/src/sala.rs`:
   - `LARGURA_BOTAO_AULA_MAX` passa a `pub(crate)`;
   - nova `pub fn telas_testadas() -> Vec<(f32, f32)>` (referências + mínima), usada pela `tamanhos()` dos testes de
     `sala.rs`.

   Testes (`rascunho::layout::tests`), que falham sem `layout_rascunho`:
   - `modo_por_tela`: a tabela acima, com as 8 telas de `telas_testadas()` e os extras.
   - `invariantes_em_varredura`: `w` de 320 a 3840 de 40 em 40 e `h` de 360 a 1440 de 40 em 40, mais
     `telas_testadas()`. Confere que:
     - `alternar` está dentro do painel e não cobre `pergunta_fechado` nem `pergunta_aberto`;
     - folha e ferramentas estão dentro da `regiao`, são disjuntas duas a duas e as ferramentas têm o tamanho do
       `alternar`;
     - a folha tem pelo menos `FOLHA_LARGURA_MIN × FOLHA_ALTURA_MIN` e a pergunta pelo menos
       `LARGURA_ALTERNATIVA_MIN` de largura;
     - nos modos Lado a lado e Empilhado, a `regiao` fica dentro do painel e não cobre `pergunta_aberto`;
     - no modo Frente, a `regiao` fica dentro de `frente` e não cobre `faixa_aula`, `painel`, `aviso` nem
       `botao_caderno`;
     - tudo fica dentro da tela.
   - `layout_deterministico`.
3. **Rascunho na pergunta ativa e na regência.** Arquivos: `crates/olimpic-core/src/motor/atendimento.rs` e
   `crates/olimpic-core/src/motor/regencia.rs`. Testes em `regencia.rs` `mod tests`, reaproveitando `em_r1`, `HOJE` e
   `texto`. Falham sem o passo.
   - `rascunho_so_existe_com_pergunta`: sem pergunta, `R` não abre nada e `botao_rascunho()` é `None`.
   - `rascunho_nasce_vazio_e_morre_com_a_pergunta`: desenhar em r1, errar ("7") → o traço continua. Acertar ("8") →
     continua (encerrada). Seguir a aula → na próxima pergunta o rascunho está vazio e ainda aberto. Repetir com Pular,
     Voltar etapa e `AulaEncerrada` (este dá `rascunho()` `None`).
   - `rascunho_nao_e_corrigido`: duas regências em r1, uma com 3 traços. A mesma resposta dá `Feedback`, `registro()`
     e `caderno().para_json()` iguais.
   - `caderno_aberto_esconde_e_bloqueia_o_rascunho`: com o caderno aberto, `rascunho_visivel()` é `None`, `R`, `B` e
     `D` não fazem nada e `no_rascunho` é ignorado. Ao fechar o caderno, o rascunho volta com os traços.
   - `aula_nova_comeca_com_rascunho_fechado`.
   - `botoes_do_rascunho`: rótulos, `habilitado` de Desfazer/Limpar e dicas terminando em "Atalho: R", "B", "D" e
     "nenhum".
   - O `atalhos_unicos` é atualizado: os comandos sem atalho são exatamente `{ProximaVelocidade, LimparRascunho}`.
4. **Desenho e tradução de eventos no app.** Arquivos:
   - `crates/olimpic-app/src/rascunho.rs` (novo);
   - `crates/olimpic-app/src/lib.rs` (`mod rascunho;`);
   - `crates/olimpic-app/src/cena.rs`, `crates/olimpic-app/src/painel.rs`, `crates/olimpic-app/src/interacao.rs` e
     `crates/olimpic-app/src/tema.rs`;
   - `crates/olimpic-app/index.html`.

   Testes de unidade no app (`rascunho.rs`/`tema.rs`), que falham sem o passo:
   - `rotulos_do_rascunho_cabem_sem_truncar`: os 6 rótulos possíveis (Abrir/Fechar, Usar borracha/caneta, Desfazer,
     Limpar tudo) cabem em `alternar`/`ferramentas` com `tamanho_botao(alt)` e o `button_padding`, em
     `telas_testadas()`. Se "Fechar rascunho" não couber na tela mínima, o executor encurta os rótulos no core, para
     "Rascunho"/"Fechar" com a dica completa, e explica no relatório. Ele não mexe no layout.
   - `dica_da_folha_vazia_cabe`: a dica cabe em 4 linhas na menor folha de `telas_testadas()`, na
     `FONTE_MINIMA_FAIXA`.
   - `contraste_do_rascunho`.
5. **Testes de tela.** Arquivo: `crates/olimpic-app/tests/quadro_rascunho.rs` (novo, egui_kittest, fixture mínima,
   relógio simulado). Auxiliares locais `abrir(h)`, `folha(h) -> Rect` (`get_by_role(Role::Canvas)`) e
   `riscar(h, de, para)`, que faz `hover_at(de)`, `drag_at(de)`, `run`, `hover_at(meio)`, `hover_at(para)`, `run`,
   `drop_at(para)` e `run`. Testes, que falham sem os passos 3 e 4:
   - `abre_e_fecha_pelo_botao_e_pela_tecla_r`: em r1, "Abrir rascunho" → nó "Folha de rascunho (vazia)", e o botão vira
     "Fechar rascunho" **no mesmo retângulo**. R fecha e o nó some.
   - `sem_pergunta_nao_ha_rascunho`: durante uma fala, R não cria nó e não existe botão "Abrir rascunho".
   - `riscar_desenha_um_traco_com_todos_os_pontos`: o rótulo vira "(1 traço)". Dois `hover_at` no mesmo quadro dão 3
     pontos, conferidos por `h.state().regencia().rascunho_visivel()`.
   - `toque_faz_um_pingo`.
   - `borracha_pelo_botao_e_pela_tecla_b`: riscar com a borracha sobre o traço → "(vazia)". O rótulo do botão alterna
     entre "Usar borracha" e "Usar caneta".
   - `desfazer_e_limpar_tudo`: "Desfazer" e "Limpar tudo" começam desabilitados. Riscar 2, Limpar tudo → "(vazia)".
     D → "(2 traços)". Desfazer → "(1 traço)".
   - `riscar_sobre_as_carteiras_nao_mexe_nos_alunos` (1280×720, modo Lado a lado, folha sobre as carteiras): depois de
     riscar, `situacao(ANA)` não muda e `destaque()` é `None`.
   - `errar_mantem_e_seguir_apaga`: riscar e digitar "7" + Enter → "Ainda não." e o traço continua. "8" → "Correto!"
     e o traço continua. "Seguir a aula" e `ir_para_pergunta` até a pergunta seguinte da fixture → o rascunho
     continua aberto e com "(vazia)".
   - `teclas_no_campo_nao_mexem_no_rascunho`: com o campo em foco, digitar "rbd" não fecha, não troca a ferramenta e não
     desfaz, e o campo contém "rbd".
   - `caderno_esconde_e_devolve_o_rascunho`: C → nó some. C → volta com "(1 traço)".
   - `folha_no_lugar_do_layout_em_todas_as_telas`: para cada tela de `telas_testadas()`, com o rascunho aberto em r1:
     - o retângulo do nó da folha é igual a `na_tela(origem, &layout_rascunho(&l).folha)` com tolerância de 0,5;
     - os botões ficam em `alternar`/`ferramentas`;
     - no modo Frente, a folha fica dentro de `frente` e fora de `faixa_aula`;
     - riscar no centro da folha dá "(1 traço)" (inclusive em 320×360).
6. **Portão e registro do comportamento.** Rodar `bash scripts/check.sh --quick` a cada passo e `bash scripts/check.sh`
   no fim. Arquivos: nenhum novo.

## Paralelismo
- **Sequencial**, num único worktree `../Olimpic-wt/quadro-rascunho` (`feat/quadro-rascunho`). O app (passos 4 e 5)
  depende da API do core (passos 1 a 3), e `regencia.rs` é tocado pelo passo 3 e lido por todos os outros. A máquina
  aceita no máximo 2 agentes pesados, e este item é M. Dividir criaria um contrato de API provisório sem ganho real.

## Ordem de merge
`feat/fala-fluida` (8a) → `feat/<feature do 8b>` → `feat/quadro-rascunho`. Este branch nasce do `main` já com os dois
primeiros.

## Aceite verificável
- [ ] `source scripts/cargo-env.sh && cargo test -p olimpic-core rascunho` → todos passam, ≥ 20 testes (14 do passo 1
  + ≥ 3 do passo 2 + ≥ 6 do passo 3 com `rascunho` no nome).
- [ ] `cargo test -p olimpic-core --lib sala::` → passa: os invariantes antigos do layout ficam intactos, agora com
  `telas_testadas()`.
- [ ] `cargo test -p olimpic-app --test quadro_rascunho` → ≥ 11 testes, todos passam.
- [ ] `cargo test -p olimpic-app --test motor_aula atalhos_batem_com_o_core` → passa com 12 entradas em `ATALHOS`
  (R, B e D conferidos contra `Comando::atalho`).
- [ ] `cargo test -p olimpic-app --lib rascunho` e `cargo test -p olimpic-app --lib contraste_do_rascunho` → passam.
- [ ] Modos conferidos pelo teste `modo_por_tela`: LadoALado nas 6 telas paisagem de referência, Empilhado em
  720×1280 e Frente em 320×360.
- [ ] `grep -rn "Color32::from_rgb" crates/olimpic-app/src --include=*.rs | grep -v tema.rs` → nenhuma linha.
- [ ] `grep -rn "\"Abrir rascunho\"\|\"Limpar tudo\"\|\"Usar borracha\"" crates/olimpic-app/src` → nenhuma linha (os
  textos só existem no core).
- [ ] `grep -c "touch-action: none" crates/olimpic-app/index.html` → `1`.
- [ ] `git diff main...HEAD --stat -- crates/olimpic-app/src/persistencia.rs crates/olimpic-core/src/caderno.rs aulas/`
  → vazio (nada é guardado e a aula não muda).
- [ ] `bash scripts/check.sh` passa: formato, clippy nativo e WASM sem warnings, testes, `trunk build` e smoke
  headless ("smoke web: OK").
- [ ] Comportamento observável (conferido pelos testes de tela): numa pergunta, "Abrir rascunho" mostra uma folha
  quadriculada com a dica. Riscar desenha. A borracha apaga o traço tocado. Desfazer e Limpar tudo funcionam. Errar não
  apaga o rascunho, e "Seguir a aula" o apaga. Na tela de 320×360, a folha aparece sobre a lousa e recebe traços.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| O 8a ou o 8b mexem em `regencia.rs`/`Comando` e o código não bate com este plano | média | O executor parte do `main` atualizado e soma as variantes. Os testes contam comandos por conjunto (`atalhos_unicos`), não por um número fixo |
| A simulação de modos do planejador diverge do `layout_sala` real em alguma tela | baixa | O teste `modo_por_tela` é a fonte da verdade. As constantes não mudam para forçar o resultado (ver Especificação) |
| "Fechar rascunho" não cabe no botão de ~100 pt da tela mínima | baixa | O teste `rotulos_do_rascunho_cabem_sem_truncar` detecta. A saída prevista é encurtar o rótulo no core, sem mexer no layout |
| No navegador, o dedo rola ou dá zoom na página em vez de desenhar | média | `touch-action: none` no canvas. Não dá para testar no headless, então a conferência manual entra no portão do item 9 (desenhar com o dedo num celular ou tablet) |
| Traço "quebrado" com caneta ou dedo rápidos (só 1 ponto por quadro) | média | Um `Arrastar` por `Event::PointerMoved` do quadro, conferido por um teste com 2 movimentos no mesmo quadro |
| Riscar sobre as carteiras arrasta um aluno ou escolhe uma carteira | baixa | A folha é registrada depois do painel e dos avatares (fica por cima). O teste `riscar_sobre_as_carteiras_nao_mexe_nos_alunos` confere |
| No modo Frente, a folha esconde a lousa (só em telas baixas) | certa nesse modo | É uma decisão consciente: o painel é baixo demais. Fechar o rascunho mostra a lousa, e o botão fica sempre no mesmo lugar |
| Memória com rascunhos enormes | baixa | Teto de `MAX_PONTOS_RASCUNHO`, descarte de pontos próximos e no máximo `HISTORICO_MAX` cópias |
| A janela muda de tamanho e parte do desenho fica fora da folha | baixa | Decisão 5: corta em vez de esticar. "Limpar tudo" resolve, e o rascunho é descartável |

## Ressalvas pendentes afetadas
Nenhuma. A D9 de `interacao-aluno` (predicado de vencimento duplicado em `caderno.rs`) não é tocada, porque este item
não muda `caderno.rs`.

## Registro da execução

- Rótulos: por D2 da rodada 1 (`out/critic/quadro-rascunho-1.json`), o botão usa **"Rascunho" nos dois estados**, marcado
  como selecionado (`Botao::selecionado`) quando aberto; `ROTULO_ABRIR_RASCUNHO`/`ROTULO_FECHAR_RASCUNHO` viraram
  `ROTULO_RASCUNHO`. Onde este plano diz "Abrir rascunho"/"Fechar rascunho", vale "Rascunho" + estado selecionado.
- Modo Frente: a folha recua `RECUO_BORDA_FRENTE` (3 pt) da região (D6).
