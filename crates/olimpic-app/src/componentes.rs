//! Os componentes do app, num lugar só: texto, botões (secundário, principal, de perigo, de escolha, largo, na grade e
//! na sala), cartões, selos, barra de progresso, cabeçalho de tela e rolagem. São os **únicos** lugares com `Button::new`
//! e com o anel de foco do teclado. As cores, os tamanhos e as fontes vêm de [`crate::tema`]; toda regra e todo texto
//! do domínio vêm do core. As telas só compõem estes componentes.
//!
//! Nenhum estado depende só do contorno da egui: o hover troca o **fundo**, o selecionado tem fundo e contorno próprios
//! e o foco do teclado é o anel de fora ([`anel_de_foco`]).

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, Frame, Layout, Margin, Painter, Pos2, Rect,
    Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextWrapMode, Ui, Vec2,
    Visuals, WidgetInfo, pos2, vec2,
};
use olimpic_core::motor::Botao;

use crate::cena::rotular;
use crate::tema::{self, Tamanhos, Tom};

/// Largura de uma célula da grade de questões (a altura é o alvo da folha).
pub(crate) const LARGURA_DA_CELULA: f32 = 52.0;

/// Texto do app, que não é selecionável (não rouba clique nem arraste do que está embaixo). `forte` usa a família em
/// negrito de verdade ([`tema::fonte`]): o `strong` da egui ignora o negrito quando o texto tem cor.
pub(crate) fn texto(
    ui: &mut Ui,
    conteudo: &str,
    tamanho: f32,
    cor: Color32,
    forte: bool,
) -> Response {
    let t = RichText::new(conteudo)
        .font(tema::fonte(tamanho, forte))
        .color(cor);
    ui.add(egui::Label::new(t).selectable(false))
}

/// Uma área que rola na vertical e ocupa o espaço que sobra.
pub(crate) fn rolavel(ui: &mut Ui, conteudo: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, conteudo);
}

/// Pinta o papel (fundo, raio e contorno do tema) em `rect`: o painel da aula e a folha das telas próprias.
pub(crate) fn papel(pintor: &Painter, rect: Rect) {
    pintor.rect_filled(rect, tema::RAIO_PAPEL, tema::PAPEL);
    pintor.rect_stroke(
        rect,
        tema::RAIO_PAPEL,
        Stroke::new(tema::BORDA_PAPEL, tema::PAINEL_BORDA),
        StrokeKind::Inside,
    );
}

/// A moldura do papel (a janela de confirmação): fundo, contorno e raio do tema, com a margem do papel.
pub(crate) fn moldura_do_papel() -> Frame {
    Frame::new()
        .fill(tema::PAPEL)
        .stroke(Stroke::new(tema::BORDA_PAPEL, tema::PAINEL_BORDA))
        .corner_radius(tema::RAIO_PAPEL)
        .inner_margin(tema::MARGEM_PAPEL)
}

// --- Foco do teclado -------------------------------------------------------------------------------------------

/// O recorte do anel: o anel passa um pouco do retângulo da área rolável que contém o controle, então o recorte cresce
/// o que ele ocupa, mas só quando o controle está inteiro dentro da área; com o controle cortado pela borda (quase
/// todo fora da vista) o recorte fica como está e o anel não vaza para fora da área.
fn recorte_do_anel(recorte: Rect, controle: Rect) -> Rect {
    if recorte.contains_rect(controle) {
        recorte.expand(tema::ANEL_FOCO_FOLGA + tema::ANEL_FOCO_LARGURA)
    } else {
        recorte
    }
}

/// O anel do foco do teclado, por fora do controle: `ANEL_FOCO_LARGURA` px na cor `FOCO`, com `ANEL_FOCO_FOLGA` de
/// folga. Todo botão e campo de texto criado pelo app passa por aqui, de modo que o foco nunca some (nem no botão
/// selecionado nem no campo, onde o contorno da egui se confunde com o do clique).
pub(crate) fn anel_de_foco(ui: &Ui, resposta: &Response) {
    if !resposta.has_focus() {
        return;
    }
    // (`with_clip_rect` só intersecta; `set_clip_rect` troca o recorte.)
    let mut pintor = ui.painter().clone();
    pintor.set_clip_rect(recorte_do_anel(ui.clip_rect(), resposta.rect));
    pintor.rect_stroke(
        resposta
            .rect
            .expand(tema::ANEL_FOCO_FOLGA + tema::ANEL_FOCO_LARGURA / 2.0),
        CornerRadius::same(tema::RAIO_ANEL),
        Stroke::new(tema::ANEL_FOCO_LARGURA, tema::FOCO),
        StrokeKind::Middle,
    );
}

// --- Botões ------------------------------------------------------------------------------------------------------

/// O botão com o rótulo na fonte do app; `selecionado` (`Some`) o põe no estado de escolha: fundo do tema e contorno de
/// `SELECIONADO_BORDA_LARGURA` px na cor `FOCO` (só quando está escolhido).
fn botao_base<'a>(
    rotulo: &str,
    tamanho: f32,
    forte: bool,
    selecionado: Option<bool>,
) -> Button<'a> {
    let desenho = Button::new(RichText::new(rotulo).font(tema::fonte(tamanho, forte)));
    match selecionado {
        Some(true) => desenho
            .selected(true)
            .stroke(Stroke::new(tema::SELECIONADO_BORDA_LARGURA, tema::FOCO)),
        Some(false) => desenho.selected(false),
        None => desenho,
    }
}

/// Põe o botão na `ui` (habilitado ou não) e desenha o anel de foco.
fn adicionar(ui: &mut Ui, habilitado: bool, desenho: Button<'_>) -> Response {
    let resposta = ui.add_enabled(habilitado, desenho);
    anel_de_foco(ui, &resposta);
    resposta
}

/// O fundo (parado, com o mouse em cima e apertado), o contorno e a cor do texto de um botão que foge do padrão do tema.
struct Cores {
    fundo: Color32,
    fundo_hover: Color32,
    borda: Color32,
    texto: Color32,
}

/// Roda `adicionar_botao` com as cores de `cores` no lugar das do tema (o `Style` da `ui` volta ao que era). Mexe nos
/// `visuals` (e não no `fill` do botão) para o hover e o clique continuarem trocando o fundo.
fn com_cores<R>(ui: &mut Ui, cores: &Cores, adicionar_botao: impl FnOnce(&mut Ui) -> R) -> R {
    let antes = std::sync::Arc::clone(ui.style());
    let visuais: &mut Visuals = ui.visuals_mut();
    for (estado, fundo) in [
        (&mut visuais.widgets.inactive, cores.fundo),
        (&mut visuais.widgets.hovered, cores.fundo_hover),
        (&mut visuais.widgets.active, cores.fundo_hover),
    ] {
        estado.weak_bg_fill = fundo;
        estado.bg_fill = fundo;
        estado.bg_stroke = Stroke::new(tema::BOTAO_BORDA_LARGURA, cores.borda);
        estado.fg_stroke = Stroke::new(1.0, cores.texto);
    }
    let resultado = adicionar_botao(ui);
    ui.set_style(antes);
    resultado
}

/// Um botão de texto (secundário) com a altura mínima do alvo.
pub(crate) fn botao(ui: &mut Ui, rotulo: &str, t: Tamanhos) -> Response {
    botao_se(ui, true, rotulo, t)
}

/// Um botão de texto que pode estar desabilitado.
pub(crate) fn botao_se(ui: &mut Ui, valido: bool, rotulo: &str, t: Tamanhos) -> Response {
    let desenho = botao_base(rotulo, t.tamanho, false, None).min_size(vec2(0.0, t.alvo));
    adicionar(ui, valido, desenho)
}

/// O botão da ação principal da tela (a caneta azul), com o rótulo em negrito.
pub(crate) fn botao_primario(ui: &mut Ui, rotulo: &str, t: Tamanhos) -> Response {
    let cores = Cores {
        fundo: tema::PRIMARIO_FUNDO,
        fundo_hover: tema::PRIMARIO_HOVER,
        borda: tema::PRIMARIO_FUNDO,
        texto: tema::PRIMARIO_TEXTO,
    };
    let desenho = botao_base(rotulo, t.tamanho, true, None).min_size(vec2(0.0, t.alvo));
    com_cores(ui, &cores, |ui| adicionar(ui, true, desenho))
}

/// O botão de uma ação que apaga algo (remover): contorno e rótulo vermelhos, fundo vermelho claro com o mouse em cima.
pub(crate) fn botao_perigo(ui: &mut Ui, rotulo: &str, t: Tamanhos) -> Response {
    let cores = Cores {
        fundo: tema::BOTAO_FUNDO,
        fundo_hover: tema::ERRADA_FUNDO,
        borda: tema::ERRADA,
        texto: tema::ERRADA,
    };
    let desenho = botao_base(rotulo, t.tamanho, false, None).min_size(vec2(0.0, t.alvo));
    com_cores(ui, &cores, |ui| adicionar(ui, true, desenho))
}

/// Um botão de escolha (aba, aluno, opção de treino, critério): o realce de "selecionado" do tema (fundo e contorno
/// `FOCO`) e o rótulo acessível, que diz o estado em palavras. `habilitado` falso o desabilita.
pub(crate) fn selecionavel(
    ui: &mut Ui,
    rotulo: &str,
    t: Tamanhos,
    habilitado: bool,
    selecionado: bool,
    rotulo_acessivel: &str,
) -> Response {
    let desenho =
        botao_base(rotulo, t.tamanho, false, Some(selecionado)).min_size(vec2(0.0, t.alvo));
    let resposta = adicionar(ui, habilitado, desenho);
    informar_selecao(&resposta, habilitado, selecionado, rotulo_acessivel);
    resposta
}

/// Diz ao leitor de tela o estado de um botão de escolha: o rótulo acessível (que fala o estado em palavras) e o
/// "selecionado". Único lugar com `WidgetInfo::selected` das telas.
fn informar_selecao(
    resposta: &Response,
    habilitado: bool,
    selecionado: bool,
    rotulo_acessivel: &str,
) {
    resposta.widget_info(|| {
        WidgetInfo::selected(Role::Button, habilitado, selecionado, rotulo_acessivel)
    });
}

/// O [`selecionavel`] que ocupa a largura toda e quebra o texto em linhas (as opções da capa do treino).
pub(crate) fn selecionavel_largo(
    ui: &mut Ui,
    rotulo: &str,
    t: Tamanhos,
    selecionado: bool,
    rotulo_acessivel: &str,
) -> Response {
    let resposta = botao_largo(ui, rotulo, t, 0.0, Some(selecionado), true);
    informar_selecao(&resposta, true, selecionado, rotulo_acessivel);
    resposta
}

/// O botão que ocupa a largura toda e quebra o texto em linhas (itens da escolha, opções da capa do treino, itens do
/// resultado e do histórico, aulas da trilha). `altura_minima` 0 deixa a do alvo; `selecionado` é `Some(ligado)` num
/// botão que abre ou escolhe.
pub(crate) fn botao_largo(
    ui: &mut Ui,
    rotulo: &str,
    t: Tamanhos,
    altura_minima: f32,
    selecionado: Option<bool>,
    habilitado: bool,
) -> Response {
    let desenho = botao_base(rotulo, t.tamanho, false, selecionado)
        .wrap_mode(TextWrapMode::Wrap)
        .min_size(vec2(ui.available_width(), altura_minima.max(t.alvo)));
    adicionar(ui, habilitado, desenho)
}

/// O botão que preenche uma célula de `celula` px (as alternativas A a E, em grade), com o texto quebrando em linhas.
pub(crate) fn botao_na_celula(
    ui: &mut Ui,
    rotulo: &str,
    t: Tamanhos,
    celula: Vec2,
    selecionado: bool,
    habilitado: bool,
) -> Response {
    let desenho =
        botao_base(rotulo, t.tamanho, false, Some(selecionado)).wrap_mode(TextWrapMode::Wrap);
    let resposta = ui
        .add_enabled_ui(habilitado, |ui| ui.add_sized(celula, desenho))
        .inner;
    anel_de_foco(ui, &resposta);
    resposta
}

/// O que o desenho de um botão da faixa precisa saber: o botão do core ([`Botao`]) ou o da entrada de uma tela própria.
pub(crate) struct AspectoBotao<'a> {
    pub rotulo: &'a str,
    pub dica: &'a str,
    pub habilitado: bool,
    /// `Some(ligado)` num botão de liga/desliga.
    pub selecionado: Option<bool>,
}

impl<'a> From<&'a Botao> for AspectoBotao<'a> {
    fn from(b: &'a Botao) -> Self {
        Self {
            rotulo: &b.rotulo,
            dica: &b.dica,
            habilitado: b.habilitado,
            selecionado: b.selecionado,
        }
    }
}

/// Desenha um botão da faixa da sala em `rect`, com a fonte `tamanho`; `quebra` diz o que fazer com um rótulo mais largo
/// que o botão (cortar ou quebrar em linhas). O tamanho do retângulo é o do layout do core.
pub(crate) fn botao_no_retangulo(
    ui: &mut Ui,
    rect: Rect,
    botao: AspectoBotao<'_>,
    tamanho: f32,
    quebra: TextWrapMode,
) -> Response {
    let desenho = botao_base(botao.rotulo, tamanho, false, botao.selecionado)
        .min_size(rect.size())
        .wrap_mode(quebra);
    let resposta = ui
        .add_enabled_ui(botao.habilitado, |ui| ui.put(rect, desenho))
        .inner;
    anel_de_foco(ui, &resposta);
    resposta.on_hover_text(botao.dica)
}

/// O botão de uma questão na grade da folha: `tamanho` é a fonte, `alvo` a altura e `(fundo, contorno)` o aspecto dado
/// por [`tema::aspecto_da_celula`] (o contorno só a questão atual tem). O estado vai no rótulo acessível, na dica, no
/// texto do botão (3C?) e na cor.
pub(crate) fn celula_da_grade(
    ui: &mut Ui,
    tamanho: f32,
    alvo: f32,
    (fundo, contorno): (Color32, Option<Stroke>),
    texto_do_botao: &str,
    rotulo_acessivel: &str,
    atual: bool,
) -> Response {
    let desenho = Button::new(
        RichText::new(texto_do_botao)
            .font(tema::fonte(tamanho, false))
            .color(tema::GRADE_TEXTO),
    )
    .fill(fundo);
    let desenho = match contorno {
        Some(contorno) => desenho.stroke(contorno),
        None => desenho,
    };
    let resposta = ui
        .add_sized(vec2(LARGURA_DA_CELULA, alvo), desenho)
        .on_hover_text(rotulo_acessivel);
    informar_selecao(&resposta, true, atual, rotulo_acessivel);
    anel_de_foco(ui, &resposta);
    resposta
}

// --- Cartões, selos, barra e cabeçalho -----------------------------------------------------------------------------

/// O título forte de um cartão, desenhado **sem** nó de acessibilidade próprio: o nó do cartão (`Role::Group`) já leva
/// o título como rótulo, e um `Label` igual duplicaria o nome para o leitor de tela. É o único jeito de titular um
/// cartão: quem chama escolhe `tamanho` e `cor`. Devolve o retângulo do título (para rolar até ele, por exemplo).
pub(crate) fn titulo_do_cartao(ui: &mut Ui, conteudo: &str, tamanho: f32, cor: Color32) -> Rect {
    let galley = ui.painter().layout(
        conteudo.to_owned(),
        tema::fonte(tamanho, true),
        cor,
        ui.available_width(),
    );
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, cor);
    rect
}

/// Um cartão do `tom`: fundo e contorno do tom, `RAIO_PAPEL`, barra lateral de `BARRA_DO_CARTAO` px na cor do título e,
/// com `rotulo`, um nó `Role::Group` rotulado com ele (o leitor de tela anuncia o bloco). O título visível é desenhado
/// por `conteudo`, com `titulo_do_cartao`, para o nome aparecer uma vez só. O cartão ocupa a largura toda e devolve o
/// que `conteudo` devolve.
pub(crate) fn cartao<R>(
    ui: &mut Ui,
    tom: Tom,
    rotulo: Option<&str>,
    conteudo: impl FnOnce(&mut Ui) -> R,
) -> R {
    let (fundo, borda, cor_da_barra) = tema::cores_do_tom(tom);
    let margem = tema::MARGEM_PAPEL as i8;
    let resposta = Frame::new()
        .fill(fundo)
        .stroke(Stroke::new(tema::BOTAO_BORDA_LARGURA, borda))
        .corner_radius(tema::RAIO_PAPEL)
        .inner_margin(Margin {
            left: margem + tema::BARRA_DO_CARTAO as i8,
            right: margem,
            top: margem,
            bottom: margem,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            conteudo(ui)
        });
    let rect = resposta.response.rect;
    let raio = CornerRadius {
        nw: tema::RAIO_PAPEL as u8,
        sw: tema::RAIO_PAPEL as u8,
        ne: 0,
        se: 0,
    };
    let barra = Rect::from_min_max(
        rect.min,
        pos2(rect.min.x + tema::BARRA_DO_CARTAO, rect.max.y),
    );
    ui.painter().rect_filled(barra, raio, cor_da_barra);
    if let Some(rotulo) = rotulo {
        rotular(ui, rect, rotulo);
    }
    resposta.inner
}

/// A situação de uma aula da trilha, desenhada no selo (o estado também está em texto, ao lado).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FormaDoSelo {
    Concluido,
    Disponivel,
    Bloqueado,
}

/// Reserva o espaço de um selo de `tamanho` px, desenha o botão que `botao` cria (à direita do selo) e só então pinta o
/// selo: círculo cheio com ✓ em dois traços (concluída), anel (disponível) ou círculo cortado (bloqueada), nas cores
/// `SELO_*`. O centro do selo fica no **meio vertical do botão**, também quando ele quebra em duas linhas e fica mais
/// alto que o alvo. Sem nó de acessibilidade: quem lê o estado é o texto do botão.
pub(crate) fn selo_ao_lado(
    ui: &mut Ui,
    forma: FormaDoSelo,
    tamanho: f32,
    botao: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let (reserva, _) = ui.allocate_exact_size(vec2(tamanho, tamanho), Sense::hover());
    let resposta = botao(ui);
    pintar_selo(
        ui.painter(),
        pos2(reserva.center().x, resposta.rect.center().y),
        forma,
        tamanho,
    );
    resposta
}

/// Pinta o selo de `forma` e `tamanho` px com o centro em `centro`.
fn pintar_selo(pintor: &Painter, centro: Pos2, forma: FormaDoSelo, tamanho: f32) {
    let raio = 0.5 * tamanho - 1.0;
    let espessura = (0.14 * tamanho).max(2.0);
    match forma {
        FormaDoSelo::Concluido => {
            pintor.circle_filled(centro, raio, tema::SELO_CONCLUIDO);
            let traco = Stroke::new(espessura, tema::SELO_MARCA);
            let ponta = centro + vec2(-0.34 * raio, 0.02 * raio);
            let vertice = centro + vec2(-0.06 * raio, 0.32 * raio);
            let fim = centro + vec2(0.38 * raio, -0.28 * raio);
            pintor.line_segment([ponta, vertice], traco);
            pintor.line_segment([vertice, fim], traco);
        }
        FormaDoSelo::Disponivel => {
            pintor.circle_stroke(
                centro,
                raio - espessura / 2.0,
                Stroke::new(espessura, tema::SELO_DISPONIVEL),
            );
        }
        FormaDoSelo::Bloqueado => {
            let traco = Stroke::new(espessura, tema::SELO_BLOQUEADO);
            pintor.circle_stroke(centro, raio - espessura / 2.0, traco);
            let d = 0.7 * (raio - espessura / 2.0) * std::f32::consts::FRAC_1_SQRT_2 * 1.4;
            pintor.line_segment([centro + vec2(-d, d), centro + vec2(d, -d)], traco);
        }
    }
}

/// A barra de progresso do tema (`fracao` de 0 a 1) com o `rotulo` visível ao lado. A barra é um nó
/// `Role::ProgressIndicator` rotulado com o mesmo texto e com o valor em porcentagem: o leitor de tela diz o que ela mede.
/// É pintada à mão (o trilho e, só com `fracao > 0`, o preenchimento): a `ProgressBar` da egui sempre pinta um
/// preenchimento de pelo menos o diâmetro, e 0% pareceria 6%.
pub(crate) fn barra_de_progresso(ui: &mut Ui, fracao: f32, rotulo: &str, t: Tamanhos) {
    let fracao = fracao.clamp(0.0, 1.0);
    let altura = (0.7 * t.tamanho).max(10.0);
    let fonte = tema::fonte(t.tamanho, false);
    let linha = ui
        .painter()
        .layout_no_wrap("A".to_owned(), fonte.clone(), Color32::PLACEHOLDER)
        .size()
        .y;
    // Alinhada ao topo: com o rótulo em várias linhas a barra fica no meio da 1ª, não no meio do bloco.
    ui.horizontal_top(|ui| {
        let largura = (0.3 * ui.available_width()).clamp(96.0, 240.0);
        let (rect, barra) = ui
            .vertical(|ui| {
                ui.add_space(((linha - altura) / 2.0).max(0.0));
                ui.allocate_exact_size(vec2(largura, altura), Sense::hover())
            })
            .inner;
        let raio = 0.5 * altura;
        let pintor = ui.painter();
        pintor.rect_filled(rect, raio, ui.visuals().extreme_bg_color);
        if fracao > 0.0 {
            let cheio = Rect::from_min_size(rect.min, vec2(fracao * rect.width(), rect.height()));
            pintor.rect_filled(cheio, raio, tema::PRIMARIO_FUNDO);
        }
        pintor.rect_stroke(
            rect,
            raio,
            Stroke::new(tema::BOTAO_BORDA_LARGURA, tema::BOTAO_BORDA),
            StrokeKind::Inside,
        );
        barra.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ProgressIndicator, true, rotulo);
            info.value = Some((f64::from(fracao) * 100.0).floor());
            info
        });
        // O rótulo ocupa a largura que sobra ao lado da barra (quebra ali, não debaixo dela).
        ui.allocate_ui(vec2(ui.available_width(), 0.0), |ui| {
            let letra = RichText::new(rotulo).font(fonte).color(tema::TINTA);
            ui.add(egui::Label::new(letra).wrap().selectable(false));
        });
    });
}

/// A barra de progresso (`fracao`) com a **1ª** das `linhas` do core como rótulo e as demais linhas de texto abaixo dela:
/// o bloco que a aba Turma (um cartão por aluno) e a Prontidão (um por prova) repetiam.
pub(crate) fn barra_e_linhas(ui: &mut Ui, fracao: f32, linhas: &[String], t: Tamanhos) {
    let (rotulo, resto) = linhas
        .split_first()
        .map_or(("", &[][..]), |(a, b)| (a.as_str(), b));
    barra_de_progresso(ui, fracao, rotulo, t);
    for linha in resto {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
}

/// Uma saída do cabeçalho de uma tela (um botão) e a ação que ela dispara.
pub(crate) struct SaidaDoCabecalho<'a, A> {
    pub rotulo: &'a str,
    /// A ação principal da tela: o botão azul, com o rótulo em negrito.
    pub principal: bool,
    pub acao: A,
}

/// Quanto da largura do cabeçalho os botões de saída podem ocupar antes de quebrar em outra linha.
const FRACAO_DAS_SAIDAS: f32 = 0.6;

/// Quantos botões de largura `larguras` (separados por `vao`) cabem em cada linha de no máximo `limite` px, na ordem:
/// uma linha só leva mais um botão se ele cabe; um botão mais largo que o limite fica sozinho na sua linha.
fn botoes_por_linha(larguras: &[f32], vao: f32, limite: f32) -> Vec<usize> {
    let mut linhas: Vec<usize> = Vec::new();
    let mut largura_da_linha = 0.0;
    for &largura in larguras {
        match linhas.last_mut() {
            Some(quantos) if largura_da_linha + vao + largura <= limite => {
                *quantos += 1;
                largura_da_linha += vao + largura;
            }
            _ => {
                linhas.push(1);
                largura_da_linha = largura;
            }
        }
    }
    linhas
}

/// A largura que um botão de texto ocupa: o texto mais o enchimento do botão (nunca menos que o alvo mínimo da egui).
fn largura_do_botao(ui: &Ui, rotulo: &str, t: Tamanhos, forte: bool) -> f32 {
    let texto = ui.painter().layout_no_wrap(
        rotulo.to_owned(),
        tema::fonte(t.tamanho, forte),
        Color32::PLACEHOLDER,
    );
    (texto.size().x + 2.0 * ui.spacing().button_padding.x).max(ui.spacing().interact_size.x)
}

/// O cabeçalho de uma tela própria: o título em negrito à esquerda e as `saidas` à direita, na linha do título. As
/// `saidas` vêm **na ordem visual**, da esquerda para a direita (a última, "Voltar à sala", fica na ponta direita): é
/// também a ordem do Tab e do leitor de tela. Os botões ocupam no máximo [`FRACAO_DAS_SAIDAS`] da largura; passando
/// disso eles quebram em outra linha (na menor tela caberiam lado a lado, mas deixariam ao título uma largura quase
/// nula, uma letra por linha) e o título fica com o que sobra ao lado da coluna de botões. Devolve a ação da saída
/// clicada.
pub(crate) fn cabecalho_de_tela<A>(
    ui: &mut Ui,
    titulo: &str,
    t: Tamanhos,
    saidas: Vec<SaidaDoCabecalho<'_, A>>,
) -> Option<A> {
    let vao = ui.spacing().item_spacing.x;
    let larguras: Vec<f32> = saidas
        .iter()
        .map(|s| largura_do_botao(ui, s.rotulo, t, s.principal))
        .collect();
    let por_linha = botoes_por_linha(&larguras, vao, FRACAO_DAS_SAIDAS * ui.available_width());
    let mut linhas = Vec::with_capacity(por_linha.len());
    let mut a_partir_de = 0;
    for quantos in por_linha {
        let fatia = &larguras[a_partir_de..a_partir_de + quantos];
        linhas.push((
            quantos,
            fatia.iter().sum::<f32>() + vao * (quantos - 1) as f32,
        ));
        a_partir_de += quantos;
    }
    let largura_das_saidas = linhas.iter().map(|&(_, l)| l).fold(0.0, f32::max);
    let largura_do_titulo = (ui.available_width() - largura_das_saidas - vao).max(0.0);
    let altura_do_titulo = ui
        .painter()
        .layout_no_wrap(
            titulo.to_owned(),
            tema::fonte(t.titulo, true),
            Color32::PLACEHOLDER,
        )
        .size()
        .y;
    let mut clicada = None;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(largura_do_titulo, t.alvo),
            Layout::top_down(Align::Min),
            |ui| {
                // A coluna do título tem a largura que sobra (a `ui` só ocupa o que o conteúdo usou).
                ui.set_min_width(largura_do_titulo);
                // O título de uma linha fica no meio da linha dos botões.
                ui.add_space(0.5 * (t.alvo - altura_do_titulo).max(0.0));
                texto(ui, titulo, t.titulo, tema::TINTA, true);
            },
        );
        ui.allocate_ui_with_layout(
            vec2(largura_das_saidas, t.alvo),
            Layout::top_down(Align::Max),
            |ui| {
                ui.set_min_width(largura_das_saidas);
                let mut saidas = saidas.into_iter();
                for (quantos, largura) in linhas {
                    ui.allocate_ui_with_layout(
                        vec2(largura, t.alvo),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            for saida in saidas.by_ref().take(quantos) {
                                let resposta = if saida.principal {
                                    botao_primario(ui, saida.rotulo, t)
                                } else {
                                    botao(ui, saida.rotulo, t)
                                };
                                if resposta.clicked() {
                                    clicada = Some(saida.acao);
                                }
                            }
                        },
                    );
                }
            },
        );
    });
    clicada
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    use eframe::egui::{FullOutput, Key, Shape};

    /// Todas as formas pintadas no quadro, abrindo os grupos (`Shape::Vec`).
    fn formas(saida: &FullOutput) -> Vec<Shape> {
        fn abrir(forma: &Shape, destino: &mut Vec<Shape>) {
            match forma {
                Shape::Vec(filhas) => filhas.iter().for_each(|f| abrir(f, destino)),
                outra => destino.push(outra.clone()),
            }
        }
        let mut todas = Vec::new();
        for recortada in &saida.shapes {
            abrir(&recortada.shape, &mut todas);
        }
        todas
    }

    fn retangulo_com_fundo(formas: &[Shape], cor: Color32) -> bool {
        formas
            .iter()
            .any(|f| matches!(f, Shape::Rect(r) if r.fill == cor))
    }

    fn harness<'a>(
        largura: f32,
        altura: f32,
        desenho: impl FnMut(&mut Ui) + 'a,
    ) -> Harness<'a, ()> {
        Harness::builder()
            .with_size(vec2(largura, altura))
            .with_context_setup(tema::instalar)
            .build_ui(desenho)
    }

    fn t() -> Tamanhos {
        Tamanhos::da_folha(720.0)
    }

    /// O primário e o de perigo têm as cores próprias; o secundário, as do tema. Sem `com_cores`, os três seriam brancos.
    #[test]
    fn primario_e_perigo_tem_as_cores_proprias() {
        let h = harness(400.0, 200.0, |ui| {
            botao(ui, "Comum", t());
            botao_primario(ui, "Principal", t());
            botao_perigo(ui, "Remover", t());
            // Depois dos coloridos, o próximo botão volta ao tema: o `Style` foi restaurado.
            botao(ui, "Outro", t());
        });
        let f = formas(h.output());
        assert!(retangulo_com_fundo(&f, tema::PRIMARIO_FUNDO));
        assert!(retangulo_com_fundo(&f, tema::BOTAO_FUNDO));
        let brancos = f
            .iter()
            .filter(|f| matches!(f, Shape::Rect(r) if r.fill == tema::BOTAO_FUNDO))
            .count();
        assert_eq!(brancos, 3, "Comum, Remover (fundo branco) e Outro");
        let contorno_vermelho = f.iter().any(|f| {
            matches!(f, Shape::Rect(r) if r.stroke.color == tema::ERRADA
                && r.stroke.width == tema::BOTAO_BORDA_LARGURA)
        });
        assert!(contorno_vermelho, "o perigo tem contorno vermelho");
        let contorno_comum = f.iter().any(|f| {
            matches!(f, Shape::Rect(r) if r.stroke.color == tema::BOTAO_BORDA
                && r.stroke.width == tema::BOTAO_BORDA_LARGURA)
        });
        assert!(contorno_comum, "o botão comum tem o contorno do tema");
    }

    /// Todo botão tem a altura do alvo: sem `min_size` os botões ficariam com a altura do texto.
    #[test]
    fn botoes_tem_a_altura_do_alvo() {
        let h = harness(500.0, 400.0, |ui| {
            botao(ui, "Comum", t());
            botao_primario(ui, "Principal", t());
            botao_perigo(ui, "Remover", t());
            botao_largo(ui, "Largo", t(), 0.0, None, true);
            selecionavel(ui, "Escolha", t(), true, true, "Escolha, selecionada");
        });
        for rotulo in [
            "Comum",
            "Principal",
            "Remover",
            "Largo",
            "Escolha, selecionada",
        ] {
            let altura = h.get_by_label(rotulo).rect().height();
            assert!(altura >= 43.5, "{rotulo}: {altura}");
        }
    }

    /// O botão escolhido tem o contorno `FOCO` de 2 px; o não escolhido, o do tema.
    #[test]
    fn selecionado_tem_o_contorno_do_foco() {
        let h = harness(500.0, 200.0, |ui| {
            selecionavel(ui, "Sim", t(), true, true, "Sim, selecionada");
            selecionavel(ui, "Não", t(), true, false, "Não");
        });
        let f = formas(h.output());
        let com = |cor: Color32, largura: f32| {
            f.iter().any(|f| {
                matches!(f, Shape::Rect(r) if r.stroke.color == cor && r.stroke.width == largura)
            })
        };
        assert!(com(tema::FOCO, tema::SELECIONADO_BORDA_LARGURA));
        assert!(retangulo_com_fundo(&f, tema::SELECIONADO_FUNDO));
        assert!(com(tema::BOTAO_BORDA, tema::BOTAO_BORDA_LARGURA));
        h.get_by_role_and_label(Role::Button, "Sim, selecionada");
    }

    /// Com o foco do teclado (Tab) o botão ganha o anel de fora; sem o foco, não. O anel é um contorno de
    /// `ANEL_FOCO_LARGURA` px na cor `FOCO`, maior que o botão.
    #[test]
    fn anel_de_foco_so_com_o_foco_do_teclado() {
        let mut h = harness(400.0, 200.0, |ui| {
            botao(ui, "Foco", t());
        });
        let anel = |h: &Harness<'_, ()>| {
            formas(h.output()).iter().any(|f| {
                matches!(f, Shape::Rect(r) if r.stroke.color == tema::FOCO
                    && r.stroke.width == tema::ANEL_FOCO_LARGURA)
            })
        };
        assert!(!anel(&h), "sem foco, sem anel");
        h.key_press(Key::Tab);
        h.run();
        assert!(anel(&h), "com foco, o anel");
        let botao = h.get_by_label("Foco").rect();
        let maior = formas(h.output()).iter().any(|f| {
            matches!(f, Shape::Rect(r) if r.stroke.color == tema::FOCO
                && r.rect.contains_rect(botao))
        });
        assert!(maior, "o anel fica por fora do botão");
    }

    /// O botão de escolha largo fala o estado em palavras (o rótulo acessível) e marca "selecionado" para o leitor de tela.
    #[test]
    fn selecionavel_largo_informa_o_estado_ao_leitor_de_tela() {
        let h = harness(400.0, 200.0, |ui| {
            selecionavel_largo(ui, "Opção A", t(), true, "Opção A, escolhida");
            selecionavel_largo(ui, "Opção B", t(), false, "Opção B");
        });
        let a = h.get_by_role_and_label(Role::Button, "Opção A, escolhida");
        assert_eq!(format!("{:?}", a.accesskit_node().toggled()), "Some(True)");
        let b = h.get_by_role_and_label(Role::Button, "Opção B");
        assert_eq!(format!("{:?}", b.accesskit_node().toggled()), "Some(False)");
    }

    /// Dentro de uma área rolável o anel do botão no topo da área não é cortado: o recorte da forma do anel contém o anel
    /// inteiro (o `with_clip_rect` só intersectava, e a metade de fora sumia).
    #[test]
    fn anel_de_foco_nao_e_cortado_na_area_rolavel() {
        let mut h = harness(400.0, 200.0, |ui| {
            rolavel(ui, |ui| {
                botao(ui, "Topo", t());
            });
        });
        h.key_press(Key::Tab);
        h.run();
        let anel = h
            .output()
            .shapes
            .iter()
            .find_map(|r| match &r.shape {
                Shape::Rect(f)
                    if f.stroke.color == tema::FOCO
                        && f.stroke.width == tema::ANEL_FOCO_LARGURA =>
                {
                    Some((f.rect, r.clip_rect))
                }
                _ => None,
            })
            .expect("o anel de foco foi desenhado");
        assert!(
            anel.1.contains_rect(anel.0),
            "o recorte {:?} deveria conter o anel {:?}",
            anel.1,
            anel.0
        );
    }

    /// O recorte do anel só cresce quando o controle está inteiro dentro da área; cortado pela borda, não vaza.
    #[test]
    fn recorte_do_anel_so_cresce_com_o_controle_inteiro_na_area() {
        let area = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(100.0, 100.0));
        let dentro = Rect::from_min_max(egui::pos2(10.0, 0.0), egui::pos2(50.0, 30.0));
        let sobra = tema::ANEL_FOCO_FOLGA + tema::ANEL_FOCO_LARGURA;
        assert_eq!(recorte_do_anel(area, dentro), area.expand(sobra));
        let quase_fora = Rect::from_min_max(egui::pos2(10.0, 95.0), egui::pos2(50.0, 130.0));
        assert_eq!(recorte_do_anel(area, quase_fora), area);
    }

    /// O cartão é um nó de grupo com o rótulo, contém o conteúdo, tem o fundo do tom e a barra lateral.
    #[test]
    fn cartao_e_um_grupo_rotulado_com_o_conteudo() {
        let h = harness(500.0, 300.0, |ui| {
            cartao(ui, Tom::Errada, Some("Quase lá"), |ui| {
                titulo_do_cartao(ui, "Quase lá", 16.0, tema::ERRADA);
                texto(ui, "Primeira linha", 14.0, tema::TINTA, false);
            });
            cartao(ui, Tom::Neutro, None, |ui| {
                texto(ui, "Sem rótulo", 14.0, tema::TINTA, false);
            });
        });
        let grupo = h.get_by_role_and_label(Role::Group, "Quase lá").rect();
        let linha = h.get_by_label("Primeira linha").rect();
        assert!(
            grupo.contains_rect(linha),
            "{grupo:?} deveria conter {linha:?}"
        );
        assert!(grupo.width() > 400.0, "o cartão ocupa a largura");
        assert!(
            h.query_by_role_and_label(Role::Group, "Sem rótulo")
                .is_none()
        );
        let f = formas(h.output());
        assert!(retangulo_com_fundo(&f, tema::ERRADA_FUNDO));
        let barra = f.iter().any(|f| {
            matches!(f, Shape::Rect(r) if r.fill == tema::ERRADA
                && (r.rect.width() - tema::BARRA_DO_CARTAO).abs() < 0.5)
        });
        assert!(barra, "a barra lateral na cor do título");
    }

    /// Cada forma de selo é desenhada com a sua cor e ocupa o tamanho pedido.
    #[test]
    fn selos_de_cada_forma() {
        let h = harness(200.0, 100.0, |ui| {
            ui.horizontal(|ui| {
                for forma in [
                    FormaDoSelo::Concluido,
                    FormaDoSelo::Disponivel,
                    FormaDoSelo::Bloqueado,
                ] {
                    let antes = ui.cursor().min.x;
                    let botao = selo_ao_lado(ui, forma, 20.0, |ui| ui.label("x"));
                    let largura = botao.rect.min.x - antes - ui.spacing().item_spacing.x;
                    assert!((largura - 20.0).abs() < 0.01, "{forma:?}: {largura}");
                }
            });
        });
        let f = formas(h.output());
        let circulo_cheio = f
            .iter()
            .any(|f| matches!(f, Shape::Circle(c) if c.fill == tema::SELO_CONCLUIDO));
        let anel = |cor: Color32| {
            f.iter()
                .any(|f| matches!(f, Shape::Circle(c) if c.fill == Color32::TRANSPARENT && c.stroke.color == cor))
        };
        let tracos = |cor: Color32| {
            f.iter()
                .filter(|f| matches!(f, Shape::LineSegment { stroke, .. } if stroke.color == cor))
                .count()
        };
        assert!(circulo_cheio, "concluída: círculo cheio");
        assert_eq!(tracos(tema::SELO_MARCA), 2, "concluída: ✓ em dois traços");
        assert!(anel(tema::SELO_DISPONIVEL), "disponível: anel");
        assert_eq!(tracos(tema::SELO_DISPONIVEL), 0, "disponível: sem traço");
        assert!(anel(tema::SELO_BLOQUEADO), "bloqueada: anel");
        assert_eq!(tracos(tema::SELO_BLOQUEADO), 1, "bloqueada: cortado");
    }

    /// A barra de progresso é um nó `ProgressIndicator` rotulado, e o rótulo também aparece como texto.
    #[test]
    fn barra_de_progresso_tem_no_rotulado_e_texto() {
        let h = harness(500.0, 100.0, |ui| {
            barra_de_progresso(ui, 0.25, "Aulas dominadas: 2 de 8", t());
        });
        let barra = h.get_by_role_and_label(Role::ProgressIndicator, "Aulas dominadas: 2 de 8");
        let texto_visivel = h.get_by_role_and_label(Role::Label, "Aulas dominadas: 2 de 8");
        assert!(
            barra.rect().right() <= texto_visivel.rect().left() + 1.0,
            "o texto fica ao lado"
        );
        let f = formas(h.output());
        let largura_cheia = f
            .iter()
            .filter(|f| matches!(f, Shape::Rect(r) if r.fill == tema::PRIMARIO_FUNDO))
            .map(|f| {
                if let Shape::Rect(r) = f {
                    r.rect.width()
                } else {
                    0.0
                }
            })
            .fold(0.0, f32::max);
        assert!(
            (largura_cheia - 0.25 * barra.rect().width()).abs() < 2.0,
            "a parte cheia é 1/4 da barra: {largura_cheia} de {}",
            barra.rect().width()
        );
    }

    /// Com um rótulo comprido, ele quebra ao lado da barra (na largura que sobra), nunca por baixo dela.
    #[test]
    fn rotulo_longo_da_barra_quebra_ao_lado() {
        let rotulo =
            "Aulas dominadas: 12 de 40 e mais algumas palavras para o rótulo quebrar de linha";
        let h = harness(420.0, 300.0, |ui| {
            barra_de_progresso(ui, 0.3, rotulo, t());
        });
        let barra = h
            .get_by_role_and_label(Role::ProgressIndicator, rotulo)
            .rect();
        let texto_visivel = h.get_by_role_and_label(Role::Label, rotulo).rect();
        assert!(
            texto_visivel.height() > 1.5 * t().tamanho,
            "o rótulo deveria quebrar: {texto_visivel:?}"
        );
        assert!(
            texto_visivel.left() >= barra.right(),
            "{texto_visivel:?} ao lado de {barra:?}"
        );
        assert!(
            texto_visivel.top() < barra.bottom(),
            "o rótulo não desce para baixo da barra: {texto_visivel:?} / {barra:?}"
        );
    }

    /// A barra fica no meio da **1ª linha** do rótulo (com o rótulo em uma ou em várias linhas), não no meio do bloco.
    #[test]
    fn barra_fica_no_meio_da_primeira_linha_do_rotulo() {
        let comprido =
            "Aulas dominadas: 12 de 40 e mais algumas palavras para o rótulo quebrar de linha";
        let meio_da_primeira_linha = |rotulo: &'static str| {
            let h = harness(420.0, 300.0, move |ui| {
                barra_de_progresso(ui, 0.3, rotulo, t());
            });
            let barra = h
                .get_by_role_and_label(Role::ProgressIndicator, rotulo)
                .rect();
            let texto_visivel = h.get_by_role_and_label(Role::Label, rotulo).rect();
            (
                barra.center().y,
                texto_visivel.top(),
                texto_visivel.height(),
            )
        };
        // Uma linha só: o meio do rótulo é o meio da 1ª linha; dá a altura de uma linha.
        let (barra_curta, topo_curto, linha) = meio_da_primeira_linha("Aulas");
        assert!(
            (barra_curta - (topo_curto + linha / 2.0)).abs() < 2.0,
            "uma linha: barra y={barra_curta}, rótulo topo={topo_curto} altura={linha}"
        );
        let (barra, topo, altura) = meio_da_primeira_linha(comprido);
        assert!(altura > 1.5 * linha, "o rótulo deveria quebrar: {altura}");
        let meio = topo + linha / 2.0;
        assert!(
            (barra - meio).abs() < 2.0,
            "a barra (y={barra}) deveria estar no meio da 1ª linha (y={meio})"
        );
    }

    /// As saídas ficam na linha do título, à direita, na ordem em que vêm (a última, na ponta direita).
    #[test]
    fn cabecalho_poe_as_saidas_na_linha_do_titulo() {
        let borda = std::cell::Cell::new(0.0);
        let h = harness(800.0, 200.0, |ui| {
            borda.set(ui.max_rect().right());
            cabecalho_de_tela(ui, "Escolha da prova", t(), saidas_de_teste());
        });
        let titulo = h.get_by_label("Escolha da prova").rect();
        let voltar = h.get_by_label("Voltar à sala").rect();
        let outros = h.get_by_label("Outros simulados").rect();
        assert!(voltar.top() < titulo.bottom() && titulo.top() < voltar.bottom());
        assert!(
            (0.0..=4.0).contains(&(borda.get() - voltar.right())),
            "Voltar na ponta direita (a largura dos botões é estimada por cima: sobram poucos px) ({}): {voltar:?}",
            borda.get()
        );
        assert!(
            outros.right() <= voltar.left(),
            "Outros fica antes de Voltar"
        );
        assert!(titulo.right() <= outros.left());
    }

    fn saidas_de_teste() -> Vec<SaidaDoCabecalho<'static, u8>> {
        vec![
            SaidaDoCabecalho {
                rotulo: "Outros simulados",
                principal: false,
                acao: 1,
            },
            SaidaDoCabecalho {
                rotulo: "Voltar à sala",
                principal: false,
                acao: 2,
            },
        ]
    }

    /// O Tab segue a ordem visual (esquerda para a direita): "Voltar à sala", na ponta direita, é o último.
    #[test]
    fn cabecalho_cria_as_saidas_na_ordem_visual() {
        let mut h = harness(800.0, 200.0, |ui| {
            cabecalho_de_tela(ui, "Escolha da prova", t(), saidas_de_teste());
        });
        h.key_press(Key::Tab);
        h.run();
        assert!(
            h.get_by_label("Outros simulados").is_focused(),
            "o 1º Tab vai ao botão da esquerda"
        );
        h.key_press(Key::Tab);
        h.run();
        assert!(h.get_by_label("Voltar à sala").is_focused());
    }

    /// O clique devolve a ação da saída clicada.
    #[test]
    fn cabecalho_devolve_a_acao_clicada() {
        let clicada = std::cell::Cell::new(None);
        let mut h = harness(800.0, 200.0, |ui| {
            if let Some(a) = cabecalho_de_tela(ui, "Escolha da prova", t(), saidas_de_teste()) {
                clicada.set(Some(a));
            }
        });
        h.get_by_label("Outros simulados").click();
        h.run();
        assert_eq!(clicada.get(), Some(1));
    }

    /// Na menor tela os botões quebram em linhas (passando de 60% da largura) e o título fica com o que sobra, ao lado.
    #[test]
    fn cabecalho_quebra_as_saidas_na_menor_tela() {
        let h = harness(320.0, 360.0, |ui| {
            cabecalho_de_tela(ui, "Escolha da prova", t(), saidas_de_teste());
        });
        let titulo = h.get_by_label("Escolha da prova").rect();
        let outros = h.get_by_label("Outros simulados").rect();
        let voltar = h.get_by_label("Voltar à sala").rect();
        assert!(outros.bottom() <= voltar.top() + 0.5, "em linhas, na ordem");
        assert!(titulo.right() <= outros.left().min(voltar.left()));
        assert!(voltar.right() <= 320.0, "{voltar:?}");
    }

    #[test]
    fn botoes_por_linha_enche_cada_linha_ate_o_limite() {
        assert_eq!(botoes_por_linha(&[], 8.0, 100.0), Vec::<usize>::new());
        assert_eq!(botoes_por_linha(&[40.0, 40.0], 8.0, 100.0), vec![2]);
        assert_eq!(
            botoes_por_linha(&[40.0, 40.0, 40.0], 8.0, 100.0),
            vec![2, 1]
        );
        assert_eq!(botoes_por_linha(&[120.0, 40.0], 8.0, 100.0), vec![1, 1]);
        assert_eq!(botoes_por_linha(&[40.0, 52.0], 8.0, 100.0), vec![2]);
        assert_eq!(botoes_por_linha(&[40.0, 53.0], 8.0, 100.0), vec![1, 1]);
    }

    /// Com 0% a barra tem só o trilho (sem preenchimento: antes a `ProgressBar` pintava 6%); com 100% o preenchimento
    /// ocupa a barra toda.
    #[test]
    fn barra_de_progresso_sem_progresso_nao_pinta_preenchimento() {
        let largura_do_cheio = |fracao: f32| {
            let h = harness(500.0, 100.0, move |ui| {
                barra_de_progresso(ui, fracao, "Aulas", t());
            });
            let barra = h.get_by_role_and_label(Role::ProgressIndicator, "Aulas");
            let cheios: Vec<f32> = formas(h.output())
                .iter()
                .filter_map(|f| match f {
                    Shape::Rect(r) if r.fill == tema::PRIMARIO_FUNDO => Some(r.rect.width()),
                    _ => None,
                })
                .collect();
            (cheios, barra.rect().width())
        };
        let (cheios, _) = largura_do_cheio(0.0);
        assert!(cheios.is_empty(), "0%: sem preenchimento, não {cheios:?}");
        let (cheios, largura) = largura_do_cheio(1.0);
        assert_eq!(cheios.len(), 1);
        assert!((cheios[0] - largura).abs() < 0.5, "{cheios:?} de {largura}");
    }
}
