# Plano: revisao-ux-ui

**Item do roadmap:** 17 — **Revisão de UX/UI**: auditoria da interface inteira (sala, aula, provas, estudo, turma,
cadastro) por capturas nos tamanhos testados e melhorias de hierarquia visual, legibilidade, contraste, espaçamento,
feedback, fluxo e acessibilidade, com um tema único   **Tipo de entrega:** ferramenta (onda 0, `ux-vitrine`), ui (onda
1, `ux-tema`; onda 2a, `ux-sala-aula`; onda 2b, `ux-telas`, com código no core)   **Data:** 2026-12-14

## Objetivo
O app passa a ter **um tema só** (claro, igual em qualquer sistema), com fonte legível e negrito de verdade, botões e
campos visíveis sobre o papel e o piso, foco do teclado bem marcado, alvos maiores e uma ação principal destacada em
cada tela. O retorno das respostas, a trilha, a prontidão e a turma ficam mais fáceis de ler de relance. Antes de mexer,
a onda 0 cria uma **vitrine** que fotografa cada tela (23 estados × 3 tamanhos). Com ela, o crítico e as ondas seguintes
comparam o antes e o depois.

## Público e decisões de estilo (delegadas ao planejador, com justificativa)
- **Público:** alunos de 11–12 anos e o professor/responsável. O tom é **amigável e sóbrio**. A ilustração da sala
  (lousa, professor, carteiras, avatares) já dá o lado lúdico. A interface por cima dela segue a metáfora de
  **papel e caneta**: papel creme, tinta marrom-escura, caneta azul para as ações e verde/vermelho de correção, sempre
  com texto junto (nunca só a cor). Nada de fonte "infantil": para essa idade, letra legível conta mais que fonte
  divertida, e o adulto também usa a tela.
- **Tipografia:** **Atkinson Hyperlegible** Regular e Bold (Braille Institute, licença OFL; 54 KB cada). Ela foi
  desenhada para leitura difícil: distingue I/l/1 e 0/O e tem altura-x generosa. Hoje a fonte é a Ubuntu-Light, de peso
  300, fina em 12–15 px no canvas. A largura é quase a mesma (+1,6% medidos num texto de legenda). A Hack continua como
  reserva para →, ⇄ e os desenhos de caixa.
- **Sem modo escuro.** O pedido é "tema único". A sala é uma cena ilustrada de cores fixas, e um segundo tema dobraria
  a paleta e os testes de contraste. O tema é **claro e fixo**: o sistema em modo escuro não muda mais nada (hoje muda,
  ver G1).
- **Sem fonte de ícones.** O estado vai em texto, e os selos são formas desenhadas com o `Painter` (círculo cheio com
  ✓, anel, círculo cortado). Assim nenhum glifo pode faltar e a cor nunca vai sozinha.
- **Paleta (contrastes medidos; os testes do passo 1.2 conferem cada par):**

| Token (tema.rs) | Hex | Uso | Contraste conferido |
|---|---|---|---|
| `PAPEL` (= `PAINEL_FUNDO`) | #FFF8E7 | painel, folhas, cartões neutros | — |
| `TINTA` (= `NOME_ALUNO`/`PAINEL_TEXTO`) | #2B1D0E | texto | 15,4 papel · 16,3 branco |
| `TINTA_SUAVE` | #5C4A36 | cabeçalhos, contagens, dica do campo | 8,0 papel · 8,4 branco |
| `BOTAO_FUNDO` | #FFFFFF | botão secundário, fundo do campo | — |
| `BOTAO_BORDA` | #6B5640 | contorno de botão e campo (1,5 px) | 6,5 papel · 3,1 piso · 4,7 fundo da prova |
| `BOTAO_FUNDO_HOVER` / `BOTAO_FUNDO_ATIVO` | #F5ECDA / #EADCC0 | hover / clique | tinta 13,9 / 12,1 |
| `PRIMARIO_FUNDO` / `PRIMARIO_HOVER` / `PRIMARIO_TEXTO` | #1F4E8C / #173E70 / #FFFFFF | ação principal | texto 8,3 / 10,7 · fundo 3,7 piso |
| `SELECIONADO_FUNDO` | #DCE8F8 | aba, aluno, opção e critério escolhidos (+ borda 2 px `FOCO`) | tinta 13,2 · foco 10,6 |
| `FOCO` | #1A2A6C | anel de foco por fora (2,5 px, folga 2 px), borda do selecionado, texto selecionado | 12,5 papel · 5,9 piso · 8,9 fundo da prova · 13,2 branco |
| `CORRETA` / `CORRETA_FUNDO` | #1B6B34 / #E4F3E7 | título do acerto / cartão do acerto | 5,7 no fundo |
| `ERRADA` / `ERRADA_FUNDO` | #B02A1E / #FBE7E4 | título do erro, recusa, perigo / cartão do erro | 5,5 no fundo |
| `AVISO_FUNDO` | #FFF0C7 | cartão de aviso (pausa, aviso da prontidão) | tinta 14,4 |
| `SELO_CONCLUIDO` / `SELO_DISPONIVEL` / `SELO_BLOQUEADO` | = `CORRETA` / = `PRIMARIO_FUNDO` / #857563 | selos da trilha | ≥ 3 no papel (4,2 o bloqueado) |
| `DESABILITADO_ALFA` | 0,65 (`Visuals::disabled_alpha`) | texto esmaecido legível | 5,2 sobre papel (0,5 hoje dá 3,3) |

  As cores da sala (lousa, piso, parede, carteiras, avatares, faixa, rascunho, grade da prova) **ficam como estão**: já
  têm teste de contraste e são a identidade do produto.
- **Alvos:** altura mínima `alvo = (0,075 × altura da folha).clamp(24, 44)`, ou seja, 44 px em folha de 600 px ou mais
  (as telas de 1280×720 para cima) e nunca menos que 24 px (WCAG 2.5.8, AA) na tela mínima de 320×360. A grade de
  botões da sala continua com os retângulos do layout do core: o tamanho deles é requisito da sala e fica fora do
  escopo.

## Auditoria (o que foi visto)
Fontes: código das telas (`cena.rs`, `painel.rs`, `prova.rs`, `prova_discursiva.rs`, `simulados.rs`, `estudo.rs`,
`turma.rs`, `tema.rs`, `fontes.rs`), fonte da egui 0.38 no registro do cargo, e capturas reais da sala feitas com
`bash scripts/smoke-web.sh --capturas` (1280×720, 1920×1080, 720×1280). Também se fez uma captura de 1280×720 com
`--force-dark-mode`: nela os botões da sala saem cinza-escuro (#303030) sobre o piso. Hoje as telas de aula, prova e
estudo não têm captura possível, e é isso que a onda 0 resolve.

| # | Tela | Problema | Sev. | Correção | Onda |
|---|---|---|---|---|---|
| G1 | todas | O tema segue o sistema: nada chama `set_theme`/`set_style` (grep vazio) e a egui usa `ThemePreference::System`. Com o Windows ou o navegador em modo escuro, botões, campos, rolagem e modal ficam escuros sobre o papel creme e o piso (captura conferida). Os testes kittest rodam no escuro e o navegador do smoke roda no claro. | major | `tema::instalar(ctx)`: `set_theme(Theme::Light)` e o mesmo `Style` nos dois temas | 1 |
| G2 | todas | Não existe negrito. `RichText::color(c).strong()` ignora o `strong` quando há cor explícita (egui `widget_text.rs:517-521`), e `painel::texto` sempre passa a cor. Nenhum título, aviso ou enunciado "em negrito" sai em negrito, e a hierarquia vive só do tamanho. | major | família `FontFamily::Name("forte")` com a Atkinson Bold, usada por `texto(.., forte = true)` e pela lousa | 1 |
| G3 | todas | A Ubuntu-Light (peso 300) fica fina em 12–15 px, e I/l/1 se parecem. | major | Atkinson Hyperlegible Regular como fonte proporcional | 1 |
| G4 | todas | Os botões não têm contorno: o cinza 230 do tema claro da egui fica a ≈1,2:1 do papel e a ≈1,8:1 do piso (WCAG 1.4.11 pede 3:1). | major | fundo branco e borda `BOTAO_BORDA` de 1,5 px (`widgets.inactive.bg_stroke`) | 1 |
| G5 | aula, revisão, discursiva, turma | O campo de texto também não tem borda: branco sobre creme dá 1,07:1, e o campo da resposta quase some. | major | mesma borda (a egui usa `bg_stroke` no `TextEdit`) | 1 |
| G6 | os mesmos | A dica do campo (o que digitar) sai na cor fraca da egui, cinza com alfa, a ≈2–3:1. | major | `weak_text_color = Some(TINTA_SUAVE)` | 1 |
| G7 | todas | O foco do teclado usa o estilo "ativo" da egui (contorno de 1 px, igual ao do clique). Ele some no botão selecionado e no campo, porque o `selection.stroke` também colore o texto selecionado. | major | anel por fora desenhado pelos componentes (2,5 px `FOCO`, folga 2 px); `selection.stroke = 2 px FOCO` | 1 |
| G8 | trilha, prova | Desabilitado com alfa 0,5 deixa o rótulo da aula bloqueada (que diz o que falta), "Anterior" e "Próxima" a 3,3:1. | major | `disabled_alpha = 0,65` (5,2:1), com teste | 1 |
| G9 | telas próprias | Os alvos são pequenos: botões com a altura do texto (~26 px) e células da grade de 52×30 (`prova.rs:29`). | major | `Tamanhos::alvo` como altura mínima de botão, campo e célula | 1 |
| G10 | todas | Não há ação principal: Responder, Seguir, Começar, Entregar e Concluir têm a mesma cara de Voltar e Limpar. | minor | `botao_primario` (caneta azul) para a ação principal de cada tela; `botao_perigo` para remover | 2a/2b |
| G11 | código | Há a mesma regra em vários lugares: `MARGEM = 10.0` em `painel.rs:37` e `prova.rs:27`; raio 8 e borda 2 do papel em `painel.rs:75-80`, `prova.rs:59-65` e `prova.rs:421-425`; `0.5 * t.tamanho` ~40 vezes; `Button::new` em 7 arquivos (11 lugares); `Tamanhos` em `prova.rs`. | minor | tokens em `tema.rs` e componentes num só arquivo, `componentes.rs` | 1 |
| G12 | painel, listas | A barra de rolagem é flutuante e some: a criança não percebe que o painel ou a lista rola. | minor | `spacing.scroll = ScrollStyle::solid()` | 1 |
| G13 | todas | O vão vertical entre itens é de 3 px e os parágrafos ficam colados. | minor | `item_spacing = (8, 6)` | 1 |
| G14 | carregamento | "Carregando…" aparece pequeno, num clarão branco, antes da sala. | minor | `index.html` com o fundo da parede e texto maior; teste que liga o CSS a `tema::PAREDE` | 2a |
| S1 | sala ociosa | Nada diz como começar: a lousa mostra só a identidade. A instrução existe (`trilha::COMO_COMECAR`), mas só aparece na aba Trilha. | major | a lousa em `Identidade` escreve o convite em giz amarelo | 2a |
| S2 | sala 720×1280 | O subtítulo da lousa quebra em "…do 6º / ano" (linha órfã), porque `escrever_na_lousa` não ajusta a fonte à largura. | minor | cada linha da identidade com `fonte_que_cabe` (uma linha) | 2a |
| P1 | aula: retorno | O retorno é só um título colorido e linhas soltas, sem bloco que o separe da pergunta. | major | `cartao(Tom::Correta/Errada)` com o título forte e as linhas dentro | 2a |
| P2 | aula | "Responder", "Seguir" e "Fechar resumo" não têm destaque. | minor | primário | 2a |
| P3 | aula, revisão | A recusa da entrada ("não é número") é uma linha vermelha solta. | minor | cartão `Tom::Errada` compacto logo abaixo do campo | 2a |
| P4 | aula | O cabeçalho da pergunta e a tentativa têm o mesmo tom do enunciado. | minor | `TINTA_SUAVE`; enunciado forte | 2a |
| P5 | caderno aberto | As páginas do caderno ficam separadas só por um traço. | minor | um cartão neutro por página | 2a |
| O1 | folhas, resultado, correção, escolha, capas, histórico, estudo | Cada tela própria põe "Voltar à sala" num lugar: abaixo do título, no meio da fila de botões da folha ou antes do seletor. "Entregar" tem a cara de "Pausar". | minor | `cabecalho_de_tela`: título à esquerda e saídas à direita, sempre na mesma ordem; Entregar, Concluir, Começar e Começar treino primários | 2b |
| O2 | folhas | O relógio não avisa que o tempo está acabando. | minor | core: `relogio_acabando` (≤ 5 min); o relógio passa a `ERRADA` forte, e o texto continua | 2b |
| O3 | folha pausada | Pausada, a folha mostra só uma linha. | minor | cartão `Tom::Aviso` | 2b |
| O4 | confirmação | "Entregar" e "Sair" (o confirmar) têm a cara de "Voltar à prova". | minor | confirmar primário; o foco segue no "Voltar" | 2b |
| R1 | resultado | A nota fica solta entre o título e a lista. | minor | cartão neutro com a nota no tamanho do título | 2b |
| D1 | correção discursiva | A solução é texto corrido, misturado às conferências. | minor | solução num cartão neutro | 2b |
| T1 | estudo | As abas são botões soltos, e a selecionada é só um azul claro. | minor | barra de abas com o selecionado do tema (borda 2 px `FOCO`) e uma linha de base | 2b |
| T2 | trilha | 50 aulas em botões iguais; a situação aparece só no fim do texto ("— bloqueada"). | minor | core: `AulaDaTrilha::situacao`; selo à esquerda de cada aula | 2b |
| T3 | trilha | O resumo é só texto. | minor | core: `VisaoTrilha::progresso`; barra de progresso com o texto do resumo como rótulo | 2b |
| T4 | prontidão | Os cartões são texto corrido, e o aviso "em negrito" não sai em negrito (G2). | minor | um cartão por prova com barra de cobertura (core: `CartaoDaProva::cobertura`); aviso em `Tom::Aviso` | 2b |
| T5 | turma | Os blocos dos alunos não têm moldura, e "Remover" tem a cara de "Renomear". | minor | cartão por aluno com barra (core: `CartaoDoAluno::progresso`); Remover e Confirmar remoção com `botao_perigo` | 2b |

## Fora do escopo
- Modo escuro, troca de tema pelo usuário, sons, animações e confete.
- Geometria da sala no core (`sala::layout_sala`: lousa em 1/3, faixa, grade de botões, painel, espera), o tamanho dos
  botões da faixa e as fontes mínimas da lousa (`QUADRO_FONTE_MINIMA`) e da faixa (`FONTE_MINIMA_FAIXA`).
- Reescrever textos do domínio: os textos do core continuam os mesmos. Entra só a reutilização de `COMO_COMECAR` na
  lousa (S1).
- Botões, atalhos, regras ou fluxos novos. Nenhuma tela ganha ou perde ação.
- Dicas que só aparecem no hover (`on_hover_text`) e o uso por toque.
- Rascunho (`rascunho.rs`), que só recebe ajustes mecânicos na onda 1, e voz (`voz.rs`).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Teste de contraste WCAG `razao_contraste` | `crates/olimpic-app/src/tema.rs:153` (`mod tests`) | Fica no módulo de testes e confere cada token novo |
| `Tamanhos` (texto/título/subtítulo) | `crates/olimpic-app/src/prova.rs:129-141` | Vai para `tema.rs`, com `alvo` e `vao()` |
| `painel::texto`, `prova::{botao, botao_se, selecionavel, desenho_largo, rolavel}`, `cena::{AspectoBotao, desenhar_botao}`, a célula de `prova::grade` | `painel.rs:137`, `prova.rs:145-180, 305-375`, `cena.rs:169-207` | Vão para `componentes.rs`, os únicos lugares com `Button::new` e com o anel de foco |
| `tela_propria` | `prova.rs:46` | Moldura das telas próprias; usa os tokens de papel |
| `fonte_que_cabe` / `escrever_ajustado` | `cena.rs:440-504` | S2 (cada linha da lousa cabe na largura) |
| `trilha::COMO_COMECAR` | `crates/olimpic-core/src/trilha/visao.rs:13` | Convite da lousa ociosa (S1) |
| `linha_do_resumo`, `Cobertura { questoes, total }` | `trilha/visao.rs:87`, `prontidao.rs:310-319` | Números das barras: mesma conta do texto, sem conta nova |
| `tema::aspecto_da_celula` | `tema.rs:58` | Continua dando cor e contorno à célula da grade |
| Auxiliares de teste (`cena_com`, `na_folha`, `abrir_estudo`, `com_trilha_de`, `caderno_com_vencidas`, `cadastro_com`, `dia`) | `crates/olimpic-app/tests/comum/mod.rs` | A vitrine **copia o roteiro** destes auxiliares em código de produção (não dá para importar de `tests/`). Os testes da vitrine usam os auxiliares |
| `smoke-web.sh` (servidor, Chrome headless, `--capturas`) | `scripts/smoke-web.sh` | Ganha as telas da vitrine; a lista vem de um arquivo só |
| `RawInput.time`, `eframe::App::raw_input_hook`, `IntegrationInfo::web_info.location.query_map` | eframe 0.38 (`epi.rs:294`, `epi.rs:1084`) | Relógio congelado e leitura de `?vitrine=` sem feature nova do web-sys |

## Passos

### Onda 0 — `ux-vitrine` (ferramenta; nenhuma tela muda)
0.1. **Lista única das telas** — arquivos: `crates/olimpic-app/vitrine.txt` (novo) — um id por linha (linhas com `#`
são comentário), nesta ordem: `sala-inicio`, `sala-contagem`, `aula-quadro`, `aula-alternativas`,
`aula-numerica-erro`, `aula-acerto`, `aula-rascunho`, `aula-caderno`, `aula-resumo`, `prova-escolha`, `prova-capa`,
`prova-folha`, `prova-confirmacao`, `prova-resultado`, `discursiva-folha`, `discursiva-correcao`, `treino-capa`,
`historico`, `estudo-trilha`, `estudo-revisao`, `estudo-prontidao`, `estudo-turma`, `turma-remover` (23). — teste:
`vitrine_txt_e_o_enum_batem` (passo 0.3), que falha se uma linha não vira variante ou se uma variante falta no arquivo.

0.2. **Sentar pela vitrine** — arquivos: `crates/olimpic-app/src/interacao.rs` — `pub(crate) fn
sentar_na_vitrine(&mut self, aluno: IdAluno, carteira: IdCarteira)`, que passa pelo mesmo `aplicar(self.ocupacao.sentar(..))`
do arraste. Assim a sessão recebe o evento e a contagem começa. — teste: coberto por `cada_tela_da_vitrine_desenha_a_ancora`
(`sala-contagem` precisa da contagem na lousa).

0.3. **Roteiros da vitrine** — arquivos: `crates/olimpic-app/src/vitrine.rs` (novo, `#[doc(hidden)] pub mod
vitrine` em `lib.rs`), `crates/olimpic-app/tests/vitrine.rs` (novo).
- `pub enum TelaDaVitrine` com `TODAS: [TelaDaVitrine; 23]`, `id()`, `de_id(&str) -> Option<Self>` e `todas_do_arquivo()`,
  que lê `include_str!("../vitrine.txt")`.
- `pub fn montar(tela) -> (EstadoCena, f64)`: o estado pronto e o instante em que o relógio fica parado. O estado é
  montado com chamadas ao `EstadoCena` (`com_aula`, `com_guardados`, `com_cadastro`, `com_trilha`, `definir_hoje(DATA_DA_VITRINE
  = 2026-12-05)`, `sentar_na_vitrine`, `avancar(t)`, `comandar(Comando::…)`, `responder(..)`, `abrir_provas`,
  `acao_de_prova(..)`, `abrir_estudo`, `acao_de_estudo(..)`) em instantes de 0 a T. Os roteiros são os dos auxiliares
  de teste citados acima. A voz começa desligada (`Comando::AlternarVoz` se ligada), para a faixa de aviso não depender
  das vozes do navegador. Pergunta de múltipla escolha: a 1ª da aula em uso, ou da 1ª aula do curso que tenha uma.
- `pub fn ancora(tela) -> &'static str`: um rótulo do core que só existe naquela tela, como `ROTULO_FOLHA_DE_PROVA` +
  `ROTULO_ENTREGAR` na folha, `ROTULO_PAINEL` na pergunta e o título do resumo em `aula-resumo`.
- Testes: `vitrine_txt_e_o_enum_batem`; `cada_tela_da_vitrine_desenha_a_ancora`, que para cada tela em 1280×720,
  720×1280 e 320×360 faz `cena_com(w, h, estado)` + `no_instante(h, t)` e exige o nó da âncora (`existe_com`), sem pânico.
  Sem o roteiro certo, a âncora não aparece.

0.4. **Modo vitrine no app** — arquivos: `crates/olimpic-app/src/lib.rs` — `OlimpicApp` ganha `vitrine: Option<f64>`
(o instante parado). Em `novo(cc)`, só em `wasm32`, `cc.integration_info.web_info.location.query_map["vitrine"][0]`
válido monta o estado pela vitrine e **não** chama `persistencia::carregar`. Id inválido é ignorado e registrado com
`log::warn!`. `raw_input_hook` põe `raw_input.time = Some(instante)` e congela o relógio, de modo que a captura é
determinística. `ui` não chama `definir_hoje(hoje())` nem `persistir`, e `save` volta sem gravar. Para testar,
`fn grava(&self) -> bool` decide as duas coisas. — teste (unitário, em `lib.rs`): `vitrine_nao_grava_nem_le`, com
`OlimpicApp::da_vitrine(tela)` (construtor sem `cc`, usado também por `novo`), que dá `grava() == false` e o relógio de
`raw_input_hook` igual ao instante. Ele falharia se o modo gravasse no localStorage do usuário.

0.5. **Capturas de todas as telas** — arquivos: `scripts/smoke-web.sh`, `scripts/test-smoke-web.sh`.
- Uso novo: `bash scripts/smoke-web.sh [--capturas DIR [--telas id1,id2]] [dist]`. A lista vem de
  `crates/olimpic-app/vitrine.txt`, sem cópia no script. Cada tela × tamanho (`1280,720 1920,1080 720,1280`) vira
  `DIR/<id>-<L>x<A>.png`, de `http://127.0.0.1:PORTA/?vitrine=<id>`, e a saída imprime `capturas: N em DIR`.
- `--telas` com id fora da lista sai com "smoke web: FALHOU — tela desconhecida: X (válidas: …)".
- Sem `--capturas`, o smoke também abre `?vitrine=aula-alternativas` com `--dump-dom` e exige `#olimpic_canvas`, nenhum
  `#carregando` e nenhum "panicked". O portão completo passa a exercitar o caminho da vitrine.
- Atualizar o cabeçalho de uso do script.
- Casos novos em `test-smoke-web.sh` (com a dist falsa):
  - `--capturas DIR --telas sala-inicio,prova-folha` gera 6 PNG e imprime `capturas: 6`;
  - `--telas nao-existe` sai ≠ 0 e cita "tela desconhecida";
  - `grep -c` dos ids em `smoke-web.sh` dá 0 (a lista não foi copiada).

### Onda 1 — `ux-tema` (tema, fontes e componentes; a disposição das telas não muda)
1.1. **Fontes** — arquivos: `crates/olimpic-app/fontes/AtkinsonHyperlegible-Regular.ttf`,
`crates/olimpic-app/fontes/AtkinsonHyperlegible-Bold.ttf`, `crates/olimpic-app/fontes/OFL.txt` (novos), `.gitattributes`
(`*.ttf binary`), `crates/olimpic-app/src/fontes.rs`.
- Baixar de `https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegible/<arquivo>` e conferir com
  `sha256sum` antes do commit:

  | Arquivo | SHA-256 |
  |---|---|
  | Regular | `7fb917c89019896d0b52ee84b7cbb3304c18cb90b19a62f5e32712bd23e97669` |
  | Bold | `5a3b0c8cc8ca545155150b4512a1fa248298df121c50d6557e651e61fbdab92f` |
  | OFL.txt | `f32d22b3908fcad2c86a74000614ec22e6a7f66ea7e867e616026a27aebdc143` |

- `fontes.rs` registra `include_bytes!` das duas. A família proporcional fica `[atkinson, Hack, …emoji]`, sem a
  Ubuntu-Light. A família `FontFamily::Name(tema::FAMILIA_FORTE)` fica `[atkinson-forte, Hack, …emoji]`.
- Testes:
  - `fontes_tem_os_simbolos_do_feedback_e_do_caderno` passa a percorrer as **duas** famílias com
    `"çãõêíóúÁÉºª“”—·–−×÷→²≠≤≥≈π"`;
  - `reserva_entra_uma_vez_depois_da_fonte_principal` é ajustado à nova ordem;
  - `familia_forte_usa_a_bold`, novo, exige que o 1º nome da família forte seja a Bold.

  Sem o passo, a família forte não existe e o teste falha.

1.2. **Tokens, estilo e instalação** — arquivos: `crates/olimpic-app/src/tema.rs`.
- Os tokens da tabela de estilo. `MARGEM_PAPEL = 10.0`, `RAIO_PAPEL = 8.0`, `BORDA_PAPEL = 2.0`,
  `ANEL_FOCO_LARGURA = 2.5`, `ANEL_FOCO_FOLGA = 2.0` e `DESABILITADO_ALFA = 0.65`. A `enum Tom { Neutro, Correta, Errada,
  Aviso }` com `cores_do_tom(Tom) -> (fundo, borda, título)`.
- `fn fonte(tamanho, forte) -> FontId`.
- `Tamanhos` (vem de `prova.rs`), com `alvo`, `vao() = 0.5 × tamanho` e `Tamanhos::da_folha(altura)`.
  `fn altura_alvo(altura) = (0.075 × altura).clamp(24, 44)`. `tamanho_painel` passa a `clamp(14, 20)` e
  `tamanho_titulo_painel` a `clamp(16, 26)`.
- `fn estilo() -> egui::Style`:
  - visuals claros, com `inactive`/`hovered`/`active` pelos tokens e borda de 1,5 px em todos;
  - `selection = (SELECIONADO_FUNDO, 2 px FOCO)`, `weak_text_color = Some(TINTA_SUAVE)`,
    `extreme_bg_color = BOTAO_FUNDO` e `disabled_alpha`;
  - `item_spacing = (8, 6)`, `scroll = ScrollStyle::solid()` e `button_padding` **igual ao padrão da egui** (não muda o
    "cabe" da sala).
- `pub fn instalar(ctx)`: `fontes::instalar`, `set_theme(Theme::Light)` e `set_style_of(Light, estilo())` e
  `set_style_of(Dark, estilo())`.
- Testes novos no `mod tests`:
  - `contraste_dos_controles`: botão, borda contra papel, piso, fundo da prova e branco ≥ 3; primário e hover ≥ 4,5;
    selecionado ≥ 4,5; `FOCO` contra papel, piso, fundo da prova e folha do rascunho ≥ 3; `TINTA_SUAVE` contra papel e
    branco ≥ 4,5;
  - `contraste_dos_tons`: tinta e título de cada tom no fundo do tom ≥ 4,5; borda do tom contra o papel ≥ 3;
  - `contraste_do_desabilitado`: texto e fundo misturados com `DESABILITADO_ALFA` sobre papel e piso ≥ 4,5, com o
    `misturar` do teste no espaço gama, como o `gamma_multiply` da egui;
  - `contraste_dos_selos` ≥ 3 no papel;
  - `estilo_usa_os_tokens`: compara campo a campo, incluindo `dark_mode == false` e `scroll.floating == false`;
  - `altura_alvo_fica_entre_24_e_44`;
  - `tema_claro_mesmo_com_o_sistema_escuro`: um `Context` com `fallback_theme = Dark` e um quadro com
    `RawInput { system_theme: Some(Theme::Dark) }` depois de `instalar` dá `ctx.theme() == Light` e `style().visuals ==
    estilo().visuals`. Sem o passo, a egui cai no escuro e o teste falha.

1.3. **Componentes num lugar só** — arquivos: `crates/olimpic-app/src/componentes.rs` (novo). Funções `pub(crate)`:
- `texto(ui, conteudo, tamanho, cor, forte)`, que vem de `painel.rs` com a mesma assinatura; `forte` usa
  `tema::fonte(.., true)`.
- `botao(ui, rotulo, t)`, `botao_se(ui, valido, rotulo, t)`, `botao_primario(ui, rotulo, t)` e
  `botao_perigo(ui, rotulo, t)`.
- `selecionavel(ui, rotulo, t, habilitado, selecionado, rotulo_acessivel)`: borda 2 px `FOCO` quando selecionado.
- `botao_largo(ui, rotulo, t, altura_minima, selecionado: Option<bool>, habilitado)`, no lugar de `desenho_largo`.
- `botao_no_retangulo(ui, rect, AspectoBotao, tamanho, quebra)`, que vem de `cena::desenhar_botao` junto com
  `AspectoBotao`.
- `celula_da_grade(ui, tamanho, alvo, (fundo, contorno), texto, rotulo_acessivel, atual)`.
- `rolavel` e `campo_de_texto`. Este **fica** em `painel.rs` (ver 1.4), mas com `min_size` de altura `alvo`.
- `cartao(ui, Tom, rotulo_acessivel: Option<&str>, conteudo)`: `Frame` com fundo e borda do tom, `RAIO_PAPEL`, barra
  lateral de 4 px na cor do título e nó `Role::Group` com o rótulo.
- `selo(ui, FormaDoSelo { Concluido, Disponivel, Bloqueado }, tamanho)`: círculo cheio com ✓ em dois traços, anel e
  círculo cortado, nas cores `SELO_*`, sem nó de acessibilidade porque o estado está no texto.
- `barra_de_progresso(ui, fracao, rotulo, t)`: `egui::ProgressBar` com as cores do tema, nó `ProgressIndicator`
  rotulado e texto visível ao lado.
- `cabecalho_de_tela(ui, titulo, t, saidas: impl FnOnce(&mut Ui))`: título forte à esquerda e saídas alinhadas à
  direita na mesma linha, que quebram se não couber.
- `anel_de_foco(ui, &Response)` (privada): todo botão e campo criado aqui a chama; com `has_focus()`, pinta
  `rect.expand(ANEL_FOCO_FOLGA + ANEL_FOCO_LARGURA/2)` em `FOCO`.

Teste: no passo 1.5.

1.4. **Migração mecânica** — arquivos: `crates/olimpic-app/src/{lib.rs, painel.rs, prova.rs, prova_discursiva.rs,
simulados.rs, estudo.rs, turma.rs, cena.rs, rascunho.rs}`, `crates/olimpic-app/tests/comum/mod.rs`.
- `lib.rs`: `mod componentes;`; `pub use tema::instalar as instalar_tema;` no lugar de `instalar_fontes`; `novo` chama
  `instalar_tema`.
- Os chamadores importam de `componentes` e de `tema::Tamanhos`. `botao(.., tamanho)` vira `botao(.., t)`. O painel da
  aula monta `Tamanhos::da_folha(rect.height())`. A lousa troca `.strong()` por `tema::fonte(.., true)`.
- `MARGEM`, raio 8 e borda 2 viram os tokens. `Color32::WHITE` das medidas de texto (`cena.rs:453,784,857,915`,
  `rascunho.rs:377`) vira `Color32::PLACEHOLDER`.
- `CELULA_GRADE` usa `t.alvo` na altura. `assert_cabe_no_botao` e `rotulo_do_caderno_cabe_em_duas_linhas` leem o
  `button_padding` de `tema::estilo()`, e os testes de `cena.rs` e `rascunho.rs` chamam `crate::tema::instalar`.
- `tests/comum/mod.rs::cena_com` chama `olimpic_app::instalar_tema`.
- Nenhuma tela muda a ordem dos widgets, para os testes de tela existentes valerem como estão.

Teste: os 196 testes do app (164 de tela em `tests/` + 32 de unidade em `src/`, contados por `#[test]` em
2026-12-14) continuam passando. Eles falhariam se a migração trocasse ordem, rótulo
ou foco.

1.5. **Testes de tela do tema** — arquivos: `crates/olimpic-app/tests/tema_visual.rs` (novo).
- `botoes_das_telas_proprias_tem_o_alvo`: em 1280×720, na escolha, na capa, na folha objetiva, na folha discursiva, na
  trilha e na turma, todo nó `Role::Button` dentro da folha tem altura ≥ 43,5. Em 320×360, ≥ 23,5.
- `campos_tem_o_alvo`: na revisão numérica e no "Novo aluno", nó `TextInput` com altura ≥ 43,5 em 1280×720.
- `celulas_da_grade_tem_o_alvo`: os botões da grade, em 1280×720, têm altura ≥ 43,5.

Sem o passo 1.3, os botões ficam com ~26 px e os testes falham.

### Onda 2a — `ux-sala-aula` (sala, lousa, painel da aula, carregamento)
2a.1. **Lousa ociosa com o convite e linhas que cabem** — arquivos: `crates/olimpic-app/src/cena.rs`.
`ConteudoLousa::Identidade` desenha, depois das provas e antes da versão, `olimpic_core::trilha::COMO_COMECAR` em
`TITULO_REGIAO` e forte. Cada linha da identidade usa `fonte_que_cabe` (uma linha, máximo o tamanho de hoje).
- Teste em `crates/olimpic-app/tests/ux_sala_aula.rs` (novo): `lousa_ociosa_diz_como_comecar`, em todas as
  `sala::telas_testadas()`, com o nó `COMO_COMECAR` presente e `na_lousa`.
- Teste `subtitulo_da_lousa_cabe_numa_linha`: em 720×1280, a altura do nó `identidade::SUBTITULO` é < 1,6 × a do nó
  `"OBMEP — Nível 1"`. Hoje ela tem duas linhas.

2a.2. **Painel da aula** — arquivos: `crates/olimpic-app/src/painel.rs`.
- Cabeçalho e tentativa em `TINTA_SUAVE`; enunciado forte.
- O feedback vai dentro de `cartao(Tom::Correta | Tom::Errada, Some(&feedback.titulo), …)`, com o título forte e as
  linhas. `mensagem_entrada` vai num `cartao(Tom::Errada, None, …)` compacto.
- `campo_com_botao` usa `botao_primario`. A **assinatura não muda**, porque a revisão e a turma (onda 2b) também a usam.
  "Seguir" e "Fechar resumo" também ficam primários.
- O caderno usa um `cartao(Tom::Neutro, Some(&item.cabecalho), …)` por página.
- **Não** mudar a assinatura de `alternativas`, `campo_de_texto`, `campo_com_botao`, `campo_com_responder` nem
  `focar_e_selecionar`.
- Testes em `ux_sala_aula.rs`:
  - `retorno_da_resposta_vem_num_cartao`: errar r1 da fixture mínima dá um nó `Role::Group` com rótulo igual ao título
    do feedback cujo retângulo contém o nó da 1ª linha do feedback;
  - `paginas_do_caderno_em_cartoes`: com 2 erros, há 2 nós `Group` com os cabeçalhos das páginas;
  - `responder_tem_o_alvo_do_painel`: a altura do botão "Responder" é ≥ a de `Tamanhos::da_folha(painel)`, que o teste
    calcula com a fórmula `(0.075·h).clamp(24, 44)` sobre o painel do layout.

  Todos falham sem o passo.

2a.3. **Carregamento** — arquivos: `crates/olimpic-app/index.html`, `crates/olimpic-app/src/cena.rs` (teste).
`body { background: #D9E2E8 }` (`tema::PAREDE`) e `#carregando` com `font-size: 1.5rem; color: #2B1D0E` (`tema::TINTA`),
com fonte do sistema. — teste em `cena.rs` (`mod tests`): `index_html_usa_as_cores_do_tema` lê
`include_str!("../index.html")` e exige os hex formatados de `tema::PAREDE` e `tema::TINTA`. Mudar a cor no tema sem
mudar o HTML quebra o teste.

### Onda 2b — `ux-telas` (telas próprias: provas, estudo, turma; números novos no core)
2b.1. **Core: números para selos, barras e relógio** — arquivos: `crates/olimpic-core/src/trilha/visao.rs`,
`crates/olimpic-core/src/trilha/mod.rs`, `crates/olimpic-core/src/prontidao.rs`, `crates/olimpic-core/src/turma.rs`,
`crates/olimpic-core/src/prova/tempo.rs`, `crates/olimpic-core/src/prova/visao.rs`, `crates/olimpic-core/src/prova/sala.rs`,
`crates/olimpic-core/src/discursiva/visao.rs`.
- `pub struct Progresso { pub feitos: u32, pub total: u32 }` com `fracao() -> f32` (0 se `total` é 0), em
  `trilha/visao.rs` e reexportado. `linha_do_resumo` e `progresso_do_resumo` saem da mesma contagem: extrair
  `fn contagem(progresso, mapa) -> (topicos, aulas)` e usar nas duas.
- `VisaoTrilha::progresso` (aulas dominadas/total), `AulaDaTrilha::situacao: SituacaoNaLista { Dominada, Liberada,
  Bloqueada }` (da `SituacaoDaAula` já calculada), `CartaoDaProva::cobertura` (de `p.cobertura`) e
  `CartaoDoAluno::progresso`.
- `prova::tempo::ALERTA_FIM_DA_PROVA_S: f64 = 300.0` e `relogio_acabando: bool` em `VisaoFolha` e
  `VisaoFolhaDiscursiva`: restante ≤ alerta e não pausada.
- Testes unitários:
  - `progresso_bate_com_a_linha_do_resumo` (2 de 50 ↔ "Aulas dominadas: 2 de 50");
  - `situacao_na_lista_de_cada_situacao`;
  - `cobertura_do_cartao_e_a_da_prontidao`;
  - `progresso_do_cartao_do_aluno`;
  - `relogio_acabando_so_nos_ultimos_5_minutos` (em `prova/sala.rs`: T0 + duração − 301 dá falso, − 299 dá verdadeiro,
    e pausada dá falso).
- Ajustar os literais em `crates/olimpic-app/tests/trilha_tela.rs` e nos testes do core que montam essas structs.

2b.2. **Cabeçalho único e ação principal** — arquivos: `crates/olimpic-app/src/{prova.rs, prova_discursiva.rs,
simulados.rs, estudo.rs}`.
- Toda tela própria abre com `cabecalho_de_tela`: escolha, capa, capa do treino, histórico, folha objetiva, folha
  discursiva, correção, resultado e estudo. "Voltar à sala" é sempre a última saída, à direita, e "Outros simulados" vem
  antes dela.
- Primários: Começar, Começar treino, Entregar, Concluir correção e o confirmar da modal. O foco inicial da modal
  continua no "Voltar".
- O relógio usa `ERRADA` e fica forte com `relogio_acabando`. A folha pausada e o aviso da correção vão em
  `cartao(Tom::Aviso)`, a nota do resultado num `cartao(Tom::Neutro)` com o tamanho do título, e a solução da correção
  num `cartao(Tom::Neutro)`.
- Teste em `crates/olimpic-app/tests/ux_telas.rs` (novo): `saidas_na_linha_do_titulo`. Em 1280×720, em cada uma dessas
  telas, o nó "Voltar à sala" cruza na vertical o nó do título e tem a borda direita a ≤ 24 px da borda direita da
  folha. Hoje ele fica abaixo do título.

2b.3. **Estudo: abas, trilha, prontidão** — arquivos: `crates/olimpic-app/src/estudo.rs`.
- Abas com `selecionavel`, com um `ui.separator()` de linha de base.
- Trilha: `barra_de_progresso(v.progresso.fracao(), &v.resumo, t)` no alto. Cada aula vira uma linha `selo(forma da
  situação)` + `botao_largo`, com o mapeamento `SituacaoNaLista → FormaDoSelo` numa função só de `estudo.rs`.
- Prontidão: aviso em `cartao(Tom::Aviso)` e um `cartao(Tom::Neutro, Some(&cartao.titulo))` por prova, com a
  `barra_de_progresso` da cobertura e as linhas.
- Testes em `ux_telas.rs`:
  - `trilha_tem_barra_com_o_resumo`: um nó `ProgressIndicator` rotulado com `v.resumo`;
  - `prontidao_tem_um_cartao_e_uma_barra_por_prova`: 4 nós `Group` com os títulos de `PROVAS_ALVO` e 4
    `ProgressIndicator`.

2b.4. **Turma e seletor** — arquivos: `crates/olimpic-app/src/turma.rs`.
- Cada aluno vai num `cartao(Tom::Neutro, Some(&cartao.titulo))` com a barra de `cartao.progresso`.
- "Remover X" e o confirmar da remoção usam `botao_perigo`, e o "Cancelar" usa `botao`.
- O seletor continua com `selecionavel`.
- Teste em `ux_telas.rs`: `turma_em_cartoes`, com 3 nós `Group` na turma padrão e um `ProgressIndicator` por aluno.
  Os testes de `cadastro_alunos.rs` e `turma.rs` continuam passando.

## Paralelismo
- **Onda 0 → onda 1: sequencial.** A onda 1 precisa das capturas da onda 0 para o crítico comparar, e as duas mexem em
  `lib.rs`.
- **Onda 1 sozinha.** Ela toca todos os arquivos de tela do app (a migração para `componentes.rs`).
- **Onda 2: 2a ∥ 2b, em dois worktrees** (no máximo 2 executores), com listas disjuntas:
  - `ux-sala-aula`: `crates/olimpic-app/src/cena.rs`, `crates/olimpic-app/src/painel.rs`,
    `crates/olimpic-app/index.html`, `crates/olimpic-app/tests/ux_sala_aula.rs`.
  - `ux-telas`: `crates/olimpic-app/src/{prova.rs, prova_discursiva.rs, simulados.rs, estudo.rs, turma.rs}`,
    `crates/olimpic-app/tests/ux_telas.rs`, `crates/olimpic-app/tests/trilha_tela.rs`, core:
    `crates/olimpic-core/src/{trilha/visao.rs, trilha/mod.rs, prontidao.rs, turma.rs, prova/tempo.rs, prova/visao.rs,
    prova/sala.rs, discursiva/visao.rs}` e os testes do core que montarem essas structs
    (`crates/olimpic-core/tests/{trilha.rs, prontidao.rs, turma.rs, prova_objetiva.rs, prova_discursiva.rs}`, só se
    precisarem).
  - **Congelados na onda 2** (nenhum dos dois edita): `tema.rs`, `componentes.rs`, `fontes.rs`, `lib.rs`,
    `interacao.rs`, `vitrine.rs`, `vitrine.txt`, `tests/comum/mod.rs`. Se faltar um token ou um componente, o executor
    para e reporta, sem criar outro lugar.

## Ordem de merge
feat/ux-vitrine → feat/ux-tema → feat/ux-sala-aula → feat/ux-telas

## Aceite verificável
**Onda 0 (`ux-vitrine`)**
- [ ] `bash scripts/app.sh build && bash scripts/smoke-web.sh --capturas out/capturas/ux-vitrine` → `smoke web: OK` e
  `capturas: 69 em out/capturas/ux-vitrine`; `ls out/capturas/ux-vitrine/*.png | wc -l` → 69. O crítico abre ao menos
  `aula-alternativas-1280x720.png`, `prova-folha-1280x720.png`, `estudo-trilha-720x1280.png` e
  `turma-remover-1920x1080.png`, e cada uma mostra a tela do nome.
- [ ] `bash scripts/smoke-web.sh --capturas out/x --telas nao-existe` → sai ≠ 0 com "tela desconhecida".
- [ ] `cargo test -p olimpic-app --test vitrine` → 2 testes, 0 falhas (23 telas × 3 tamanhos dentro do 2º).
- [ ] `bash scripts/test-smoke-web.sh` → `test-smoke-web: 8/8 ok`.
- [ ] `scripts/check.sh` passa.

**Onda 1 (`ux-tema`)**
- [ ] `grep -rn "Button::new" crates/olimpic-app/src | grep -v componentes.rs` → vazio.
- [ ] `grep -rnE "Color32::(from_rgb|from_gray|WHITE|BLACK)" crates/olimpic-app/src | grep -v "src/tema.rs"` → vazio.
- [ ] `grep -rn "\.strong()" crates/olimpic-app/src` → vazio.
- [ ] `grep -rnE "MARGEM: f32|struct Tamanhos" crates/olimpic-app/src | grep -v tema.rs` → vazio.
- [ ] `cargo test -p olimpic-app` → 0 falhas: todos os testes de tela de antes, mais os novos de `tema.rs`, `fontes.rs`
  e `tests/tema_visual.rs`.
- [ ] Capturas em `out/capturas/ux-tema` (69). Em `sala-inicio-1280x720.png`, os botões têm contorno visível sobre o
  piso. Em `prova-folha-1280x720.png`, os títulos aparecem em negrito e a grade tem células mais altas que as da onda 0.
- [ ] `scripts/check.sh` e `scripts/wt.sh gate ux-tema` (completo, com clippy WASM, trunk e smoke) passam.

**Onda 2a (`ux-sala-aula`)**
- [ ] `cargo test -p olimpic-app --test ux_sala_aula` → 5 testes, 0 falhas; `cargo test -p olimpic-app` → 0 falhas.
- [ ] `sala-inicio-720x1280.png` mostra o subtítulo numa linha e o convite "Para começar a aula, arraste um aluno até uma
  carteira." na lousa. `aula-numerica-erro-1280x720.png` e `aula-acerto-1280x720.png` mostram o retorno num cartão
  vermelho ou verde. `aula-caderno-1280x720.png` mostra um cartão por página.
- [ ] `scripts/check.sh` passa.

**Onda 2b (`ux-telas`)**
- [ ] `cargo test -p olimpic-core` e `cargo test -p olimpic-app --test ux_telas` → 0 falhas, com os 5 testes novos do
  core e os 4 de `ux_telas.rs`.
- [ ] Em `prova-folha-1280x720.png`, `estudo-trilha-1280x720.png`, `estudo-prontidao-1280x720.png`,
  `estudo-turma-1280x720.png` e `prova-confirmacao-1280x720.png`: "Voltar à sala" na linha do título, à direita; selos
  e barra na trilha; um cartão e uma barra por prova; Remover em vermelho; Entregar e confirmar em azul.
- [ ] `scripts/check.sh` passa; depois do merge, `scripts/check.sh --quick` no `main` passa.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A Atkinson tem linha 8% mais alta (1,24 em × 1,15 em) e quebra `textos_da_legenda_das_aulas_cabem` ou o "cabe" dos botões da sala | média | No passo 1.1 rodar `cargo test -p olimpic-app` **antes** do resto. Se a legenda não couber, a faixa passa a desenhar com `RichText::line_height(Some(1.15 × tamanho))`, e o teste mede igual (os dois pela mesma função de `tema`). Se ainda faltar largura, usar uma família `faixa` com `FontTweak { scale: 0.96 }` só na faixa e registrar o desvio. **Nunca** baixar `FONTE_MINIMA_FAIXA` nem mudar o layout do core |
| `item_spacing` 6, alvos e fonte maior empurram conteúdo e quebram `painel_nao_cobre_lousa_nem_faixa` ou `tela_minima_da_folha_e_da_correcao` | média | O alvo do painel sai da altura do painel (24 px em 720p). Se quebrar, reduzir `item_spacing.y` para 4 antes de tocar no teste. Teste só muda se a asserção codificava o tema padrão da egui (ex.: `Style::default()`) |
| A vitrine em produção (`?vitrine=`) mostra dados de mentira a quem digitar o parâmetro | baixa | Ela não lê nem grava o armazenamento (teste 0.4) e não aparece em nenhum link. O id inválido é ignorado |
| As capturas da vitrine demoram (69 aberturas de Chrome, ~4 a 6 min) | alta | `--capturas` só sob pedido; o portão usa uma rota só. `--telas` filtra |
| Roteiro da vitrine e auxiliares de teste divergem com o tempo | média | `cada_tela_da_vitrine_desenha_a_ancora` roda no portão: um roteiro quebrado falha o `cargo test` |
| 2a e 2b precisam do mesmo token ou componente novo | baixa | Tokens e componentes da onda 2 já estão listados na onda 1. Os arquivos congelados não são editados; faltou → reportar |
| Download das fontes falha ou o arquivo muda na origem | baixa | O SHA-256 está no plano. Se não bater, parar e reportar, sem commitar outro arquivo |
| `.selected()` + borda própria apaga o hover da egui (o aviso de `prova_discursiva.rs:5-6`) | média | O hover troca o **fundo** (`BOTAO_FUNDO_HOVER`) e o foco é o anel por fora, então nenhum estado depende só do contorno da egui. Os componentes são os únicos que pintam borda |

## Ressalvas pendentes afetadas
Nenhuma (a tabela do ROADMAP está vazia).
