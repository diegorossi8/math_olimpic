//! Tema do app: paleta, tamanhos de desenho, fontes e o `Style` da egui (único lugar com cores e fórmulas de fonte).
//! O tema é **claro e fixo**, com a metáfora de papel e caneta: papel creme, tinta marrom-escura, caneta azul para a ação
//! principal e verde/vermelho de correção. A cor nunca vai sozinha (o estado também está em texto). Cada par de cores
//! que o usuário precisa distinguir tem teste de contraste (WCAG) em `mod tests`.

use eframe::egui::style::{ScrollStyle, Selection};
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, RichText, Stroke, Style, TextFormat, Theme,
    Visuals,
};
use olimpic_core::alunos::Aluno;

pub const PAREDE: Color32 = Color32::from_rgb(0xD9, 0xE2, 0xE8);
pub const PISO: Color32 = Color32::from_rgb(0xC9, 0xA9, 0x7C);
pub const LOUSA: Color32 = Color32::from_rgb(0x1F, 0x4D, 0x3A);
pub const MOLDURA: Color32 = Color32::from_rgb(0x7A, 0x52, 0x30);
pub const GIZ: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xEC);
pub const MESA: Color32 = Color32::from_rgb(0xF0, 0xD9, 0xA8);
pub const CADEIRA: Color32 = Color32::from_rgb(0x4A, 0x6F, 0x9C);
pub const CONTORNO: Color32 = Color32::from_rgb(0x4A, 0x36, 0x20);
pub const PROFESSOR_PELE: Color32 = Color32::from_rgb(0xE0, 0xAC, 0x82);
pub const PROFESSOR_ROUPA: Color32 = Color32::from_rgb(0xA8, 0x3A, 0x3A);
pub const PROFESSOR_CALCA: Color32 = Color32::from_rgb(0x2F, 0x3A, 0x55);
pub const NUMERO_CARTEIRA: Color32 = Color32::from_rgb(0x3B, 0x2A, 0x14);
pub const ESPERA: Color32 = Color32::from_rgb(0xE6, 0xD3, 0xB0);
pub const ALVO_LIVRE: Color32 = Color32::from_rgb(0x1B, 0x7A, 0x38);
pub const ALVO_OCUPADO: Color32 = Color32::from_rgb(0xC6, 0x28, 0x28);
/// Fundo e texto das faixas de texto sobre a sala (aviso e legenda).
pub const FAIXA_FUNDO: Color32 = Color32::from_rgb(0x26, 0x32, 0x38);
pub const FAIXA_TEXTO: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xEC);
pub const ESTADO_AULA_TEXTO: Color32 = Color32::from_rgb(0xFF, 0xD5, 0x4F);
/// Título de cada região do quadro (giz amarelo).
pub const TITULO_REGIAO: Color32 = Color32::from_rgb(0xFF, 0xE0, 0x82);
/// Linha fina entre as regiões do quadro.
pub const LINHA_REGIAO: Color32 = Color32::from_rgb(0x6F, 0x95, 0x84);
pub const TEXTO_CAMISETA: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// A tinta: texto sobre o papel e o nome dos alunos.
pub const TINTA: Color32 = Color32::from_rgb(0x2B, 0x1D, 0x0E);
pub const NOME_ALUNO: Color32 = TINTA;
pub const ALUNO_PELE: Color32 = PROFESSOR_PELE;
/// O papel: painel da aula (pergunta, resumo e caderno), folhas e cartões neutros, sobre o piso.
pub const PAPEL: Color32 = Color32::from_rgb(0xFF, 0xF8, 0xE7);
pub const PAINEL_FUNDO: Color32 = PAPEL;
pub const PAINEL_BORDA: Color32 = Color32::from_rgb(0x4A, 0x36, 0x20);
pub const PAINEL_TEXTO: Color32 = TINTA;
/// Título do feedback de uma resposta certa e de uma errada (sempre acompanhado do texto, nunca só a cor).
pub const CORRETA: Color32 = Color32::from_rgb(0x1B, 0x6B, 0x34);
pub const ERRADA: Color32 = Color32::from_rgb(0xB0, 0x2A, 0x1E);
pub const ALUNO_CALCA: Color32 = PROFESSOR_CALCA;
// --- Controles, papel e estados (o `Style` da egui sai destes tokens, em `estilo`) ---

/// Texto secundário sobre o papel: cabeçalhos, contagens e a dica dos campos.
pub const TINTA_SUAVE: Color32 = Color32::from_rgb(0x5C, 0x4A, 0x36);
/// Botão secundário e fundo do campo de texto.
pub const BOTAO_FUNDO: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Contorno do botão e do campo (3:1 contra o papel, o piso e o fundo da prova).
pub const BOTAO_BORDA: Color32 = Color32::from_rgb(0x6B, 0x56, 0x40);
/// Espessura do contorno do botão e do campo.
pub const BOTAO_BORDA_LARGURA: f32 = 1.5;
pub const BOTAO_FUNDO_HOVER: Color32 = Color32::from_rgb(0xF5, 0xEC, 0xDA);
pub const BOTAO_FUNDO_ATIVO: Color32 = Color32::from_rgb(0xEA, 0xDC, 0xC0);
/// A ação principal da tela (a caneta azul): fundo, hover e texto.
pub const PRIMARIO_FUNDO: Color32 = Color32::from_rgb(0x1F, 0x4E, 0x8C);
pub const PRIMARIO_HOVER: Color32 = Color32::from_rgb(0x17, 0x3E, 0x70);
pub const PRIMARIO_TEXTO: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Aba, aluno, opção e critério escolhidos (com o contorno `FOCO` de [`SELECIONADO_BORDA_LARGURA`]).
pub const SELECIONADO_FUNDO: Color32 = Color32::from_rgb(0xDC, 0xE8, 0xF8);
pub const SELECIONADO_BORDA_LARGURA: f32 = 2.0;
/// O foco do teclado (o anel por fora do controle), o contorno do selecionado e o texto selecionado.
pub const FOCO: Color32 = Color32::from_rgb(0x1A, 0x2A, 0x6C);
pub const ANEL_FOCO_LARGURA: f32 = 2.5;
pub const ANEL_FOCO_FOLGA: f32 = 2.0;
/// Fundo dos cartões do acerto, do erro e do aviso (o neutro é o [`PAPEL`]).
pub const CORRETA_FUNDO: Color32 = Color32::from_rgb(0xE4, 0xF3, 0xE7);
pub const ERRADA_FUNDO: Color32 = Color32::from_rgb(0xFB, 0xE7, 0xE4);
pub const AVISO_FUNDO: Color32 = Color32::from_rgb(0xFF, 0xF0, 0xC7);
/// Selos da trilha: concluída, disponível e bloqueada.
pub const SELO_CONCLUIDO: Color32 = CORRETA;
pub const SELO_DISPONIVEL: Color32 = PRIMARIO_FUNDO;
pub const SELO_BLOQUEADO: Color32 = Color32::from_rgb(0x85, 0x75, 0x63);
/// O ✓ desenhado dentro do selo de concluída.
pub const SELO_MARCA: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
/// Quanto do controle desabilitado continua visível (a egui multiplica o alfa de tudo por isto).
pub const DESABILITADO_ALFA: f32 = 0.65;
/// Raio dos cantos de um controle (botão, campo) e do anel de foco, que o contorna por fora.
pub const RAIO_CONTROLE: u8 = 6;
pub const RAIO_ANEL: u8 = RAIO_CONTROLE + ANEL_FOCO_FOLGA as u8;
/// Margem interna, raio e contorno do papel (painel da aula, folhas das telas próprias e cartões).
pub const MARGEM_PAPEL: f32 = 10.0;
pub const RAIO_PAPEL: f32 = 8.0;
pub const BORDA_PAPEL: f32 = 2.0;
/// Largura da barra lateral dos cartões (na cor do título do tom).
pub const BARRA_DO_CARTAO: f32 = 4.0;

/// O que um cartão diz pela cor (nunca só pela cor: o título e as linhas dizem em texto).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tom {
    Neutro,
    Correta,
    Errada,
    Aviso,
}

/// O fundo, a borda e a cor do título (e da barra lateral) de um cartão do `tom`.
pub fn cores_do_tom(tom: Tom) -> (Color32, Color32, Color32) {
    match tom {
        Tom::Neutro => (PAPEL, BOTAO_BORDA, TINTA),
        Tom::Correta => (CORRETA_FUNDO, CORRETA, CORRETA),
        Tom::Errada => (ERRADA_FUNDO, ERRADA, ERRADA),
        Tom::Aviso => (AVISO_FUNDO, TINTA_SUAVE, TINTA),
    }
}

/// Nome da família de fonte em negrito (a egui não tem peso por texto: [`crate::fontes`] a registra).
pub const FAMILIA_FORTE: &str = "forte";

/// Nome da família do texto que se ajusta a uma altura e a linhas fixas: a Atkinson normal com os glifos em
/// [`ESCALA_DA_FAIXA`] do tamanho. Registrada por [`crate::fontes`]. Desvio registrado do tema: ela vale para tudo o que
/// passa por [`texto_ajustado`] (a faixa da aula, os avisos, a lousa e a dica da folha de rascunho), não só para a faixa;
/// o texto dos painéis e das telas próprias usa a família normal.
pub const FAMILIA_FAIXA: &str = "faixa";
/// A Atkinson é mais larga que a fonte padrão da egui; sem este ajuste algumas legendas das aulas passam das linhas que o
/// layout da sala reserva a elas (o tamanho nominal da fonte, `FONTE_MINIMA_FAIXA`, não muda).
pub const ESCALA_DA_FAIXA: f32 = 0.96;

/// A fonte de `tamanho` pontos: a Atkinson normal ou, com `forte`, a Atkinson em negrito.
pub fn fonte(tamanho: f32, forte: bool) -> FontId {
    if forte {
        FontId::new(tamanho, FontFamily::Name(FAMILIA_FORTE.into()))
    } else {
        FontId::proportional(tamanho)
    }
}

/// Fundo da sala de prova (tela própria; a folha é o papel do painel por cima).
pub const SALA_DE_PROVA_FUNDO: Color32 = Color32::from_rgb(0xC9, 0xD6, 0xDF);
/// Botões da grade de questões da folha: em branco, respondida e marcada para revisar (a cor nunca vai sozinha: o
/// estado também está no rótulo de acessibilidade e na contagem).
pub const GRADE_EM_BRANCO: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const GRADE_RESPONDIDA: Color32 = Color32::from_rgb(0xBF, 0xE3, 0xC6);
pub const GRADE_MARCADA: Color32 = Color32::from_rgb(0xFF, 0xD9, 0x8A);
/// Marcada para revisar e já respondida (outra cor que a marcada em branco; a letra e o "?" estão no texto do botão).
pub const GRADE_MARCADA_RESPONDIDA: Color32 = Color32::from_rgb(0xF2, 0xB2, 0x7D);
pub const GRADE_TEXTO: Color32 = NOME_ALUNO;

/// Contorno da questão que está na folha (escuro: contraste alto contra as cores da grade).
pub const GRADE_ATUAL: Color32 = FOCO;
/// Espessura do contorno da questão atual.
pub const GRADE_ATUAL_LARGURA: f32 = 3.0;

/// O aspecto do botão de uma questão na grade da folha: o preenchimento (pela situação) e o contorno, que só a questão
/// atual tem (`None` nos demais: o contorno de hover e de foco do teclado da egui continua valendo).
pub fn aspecto_da_celula(
    situacao: olimpic_core::prova::Situacao,
    atual: bool,
) -> (Color32, Option<Stroke>) {
    use olimpic_core::prova::Situacao;
    let fundo = match situacao {
        Situacao::EmBranco => GRADE_EM_BRANCO,
        Situacao::Respondida => GRADE_RESPONDIDA,
        Situacao::MarcadaEmBranco => GRADE_MARCADA,
        Situacao::MarcadaRespondida => GRADE_MARCADA_RESPONDIDA,
    };
    let contorno = atual.then(|| Stroke::new(GRADE_ATUAL_LARGURA, GRADE_ATUAL));
    (fundo, contorno)
}
/// Folha de rascunho: papel branco com tinta azul-escura e quadriculado claro (decorativo).
pub const RASCUNHO_FOLHA: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const RASCUNHO_TINTA: Color32 = Color32::from_rgb(0x1A, 0x2A, 0x6C);
pub const RASCUNHO_DICA: Color32 = Color32::from_rgb(0x5F, 0x5F, 0x5F);
pub const RASCUNHO_QUADRICULA: Color32 = Color32::from_rgb(0xD6, 0xE4, 0xF0);
pub const RASCUNHO_BORDA: Color32 = PAINEL_BORDA;
/// Anel da borracha sobre a folha.
pub const RASCUNHO_BORRACHA: Color32 = CONTORNO;

/// Cor da camiseta de um aluno (a identidade da cor vem do core).
pub fn cor_aluno(a: &Aluno) -> Color32 {
    let olimpic_core::alunos::Rgb(r, g, b) = a.camiseta();
    Color32::from_rgb(r, g, b)
}

/// Tamanho da fonte do nome do aluno, proporcional à altura da vaga.
pub fn tamanho_nome(altura_vaga: f32) -> f32 {
    (0.14 * altura_vaga).clamp(10.0, 16.0)
}

/// Menor fonte de uma faixa de texto (o aviso e a legenda): abaixo disso o texto é cortado em vez de diminuir.
pub const FONTE_MINIMA_FAIXA: f32 = 12.0;

/// Tamanho máximo da fonte de uma faixa de texto, proporcional à altura de uma linha da faixa.
pub fn tamanho_em_faixa(altura_faixa: f32, linhas: u8) -> f32 {
    (0.5 * altura_faixa / f32::from(linhas.max(1))).clamp(FONTE_MINIMA_FAIXA, 20.0)
}

/// Tamanho máximo da fonte da dica da folha de rascunho vazia, proporcional à altura da folha.
pub fn tamanho_dica_rascunho(altura_folha: f32) -> f32 {
    (0.1 * altura_folha).clamp(FONTE_MINIMA_FAIXA, 18.0)
}

/// Menor fonte do que está escrito no quadro da aula.
pub const QUADRO_FONTE_MINIMA: f32 = 10.0;

/// Tamanho máximo da fonte de um botão da faixa da aula, proporcional à altura do botão.
pub fn tamanho_botao(altura_botao: f32) -> f32 {
    (0.45 * altura_botao).clamp(11.0, 18.0)
}

/// Tamanho da fonte do texto do painel da aula, proporcional à altura do painel.
pub fn tamanho_painel(altura_painel: f32) -> f32 {
    (0.05 * altura_painel).clamp(14.0, 20.0)
}

/// Tamanho da fonte do enunciado e dos títulos do painel da aula.
pub fn tamanho_titulo_painel(altura_painel: f32) -> f32 {
    (0.065 * altura_painel).clamp(16.0, 26.0)
}

/// Tamanho máximo da fonte de uma entrada do quadro: cabe duas linhas na fatia, limitado ao texto da lousa.
pub fn tamanho_entrada(altura_fatia: f32, altura_quadro: f32) -> f32 {
    (0.4 * altura_fatia).min(tamanho_texto(altura_quadro))
}

/// Tamanho máximo da fonte do título de uma região do quadro.
pub fn tamanho_titulo_regiao(altura: f32) -> f32 {
    (0.6 * altura).clamp(QUADRO_FONTE_MINIMA, 18.0)
}

/// Tamanho da fonte do título na lousa, proporcional à altura do quadro.
pub fn tamanho_titulo(altura_quadro: f32) -> f32 {
    (0.16 * altura_quadro).clamp(18.0, 48.0)
}

/// Tamanho da fonte do texto na lousa, proporcional à altura do quadro.
pub fn tamanho_texto(altura_quadro: f32) -> f32 {
    (0.075 * altura_quadro).clamp(11.0, 22.0)
}

/// Tamanho da fonte do número da contagem na lousa, proporcional à altura do quadro.
pub fn tamanho_contagem(altura_quadro: f32) -> f32 {
    (0.5 * altura_quadro).clamp(28.0, 200.0)
}

/// A fonte de `tamanho` pontos da família da faixa ([`FAMILIA_FAIXA`]).
pub fn fonte_da_faixa(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name(FAMILIA_FAIXA.into()))
}

/// A fonte do texto ajustado: o negrito do app (`forte`) ou a da faixa ([`fonte_da_faixa`]).
pub fn fonte_ajustada(tamanho: f32, forte: bool) -> FontId {
    if forte {
        fonte(tamanho, true)
    } else {
        fonte_da_faixa(tamanho)
    }
}

/// Altura de linha (em múltiplos do tamanho da fonte) do texto que se ajusta a uma altura fixa (faixa, lousa e avisos).
/// A Atkinson tem linha mais alta que a fonte padrão da egui (1,24 em), e a legenda precisa caber nas linhas do layout.
pub const ALTURA_DE_LINHA_AJUSTADA: f32 = 1.15;

/// O texto `texto` de `tamanho` e `cor` em linhas de `largura`, com a altura de linha de [`ALTURA_DE_LINHA_AJUSTADA`]:
/// o que se mede (cabe? quantas linhas?) e o que se desenha ([`linha_ajustada`]) saem da mesma conta.
pub fn texto_ajustado(
    texto: &str,
    tamanho: f32,
    forte: bool,
    cor: Color32,
    largura: f32,
) -> LayoutJob {
    let mut formato = TextFormat::simple(fonte_ajustada(tamanho, forte), cor);
    formato.line_height = Some(ALTURA_DE_LINHA_AJUSTADA * tamanho);
    let mut trabalho = LayoutJob::single_section(texto.to_owned(), formato);
    trabalho.wrap.max_width = largura;
    trabalho
}

/// O mesmo texto de [`texto_ajustado`], para desenhar num `Label`.
pub fn linha_ajustada(texto: &str, tamanho: f32, forte: bool, cor: Color32) -> RichText {
    RichText::new(texto)
        .font(fonte_ajustada(tamanho, forte))
        .color(cor)
        .line_height(Some(ALTURA_DE_LINHA_AJUSTADA * tamanho))
}

/// Altura mínima de um controle (botão, campo, célula da grade) de uma folha de `altura` px: 44 px a partir de 600 px de
/// folha e nunca menos que 24 px (WCAG 2.5.8, AA) na tela mínima.
pub fn altura_alvo(altura: f32) -> f32 {
    (0.075 * altura).clamp(24.0, 44.0)
}

/// Os tamanhos de uma folha de texto (o painel da aula e as telas próprias): o do texto, o dos títulos e o alvo mínimo
/// dos controles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tamanhos {
    pub(crate) tamanho: f32,
    pub(crate) titulo: f32,
    pub(crate) alvo: f32,
}

impl Tamanhos {
    /// Os tamanhos de uma folha de `altura` px.
    pub(crate) fn da_folha(altura: f32) -> Self {
        Self {
            tamanho: tamanho_painel(altura),
            titulo: tamanho_titulo_painel(altura),
            alvo: altura_alvo(altura),
        }
    }

    /// O tamanho dos títulos de bloco (a meio caminho entre o texto e o título da tela).
    pub(crate) fn subtitulo(self) -> f32 {
        0.5 * (self.tamanho + self.titulo)
    }

    /// O vão entre blocos: meia linha de texto.
    pub(crate) fn vao(self) -> f32 {
        0.5 * self.tamanho
    }
}

/// O `Style` do app, igual nos dois temas da egui: visuais claros, controles com contorno, o foco e o selecionado do
/// tema, a dica dos campos legível, rolagem sólida e vão entre itens. O `button_padding` é o padrão da egui (as telas
/// da sala medem os rótulos com ele).
pub fn estilo() -> Style {
    let mut estilo = Theme::Light.default_style();
    let v: &mut Visuals = &mut estilo.visuals;
    v.weak_text_color = Some(TINTA_SUAVE);
    v.extreme_bg_color = BOTAO_FUNDO;
    v.disabled_alpha = DESABILITADO_ALFA;
    v.panel_fill = PAPEL;
    v.window_fill = PAPEL;
    v.selection = Selection {
        bg_fill: SELECIONADO_FUNDO,
        stroke: Stroke::new(SELECIONADO_BORDA_LARGURA, FOCO),
    };
    let contorno = Stroke::new(BOTAO_BORDA_LARGURA, BOTAO_BORDA);
    let texto = Stroke::new(1.0, TINTA);
    v.widgets.noninteractive.fg_stroke = texto;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BOTAO_BORDA);
    for (estado, fundo) in [
        (&mut v.widgets.inactive, BOTAO_FUNDO),
        (&mut v.widgets.hovered, BOTAO_FUNDO_HOVER),
        (&mut v.widgets.active, BOTAO_FUNDO_ATIVO),
    ] {
        estado.weak_bg_fill = fundo;
        estado.bg_fill = fundo;
        estado.bg_stroke = contorno;
        estado.fg_stroke = texto;
        estado.corner_radius = CornerRadius::same(RAIO_CONTROLE);
    }
    estilo.spacing.item_spacing = eframe::egui::vec2(ITEM_VAO_X, ITEM_VAO_Y);
    estilo.spacing.scroll = ScrollStyle::solid();
    // A alça usa a cor do texto (a egui a pinta com o fundo do controle, branco como o trilho, e a barra sumia).
    estilo.spacing.scroll.foreground_color = true;
    estilo
}

/// O vão entre itens, na horizontal e na vertical. O vertical é 4 px (não 6) para a revisão em 320x360 mostrar a 1ª linha
/// do retorno e o botão que segue juntos.
pub const ITEM_VAO_X: f32 = 8.0;
pub const ITEM_VAO_Y: f32 = 4.0;

/// Instala o tema: as fontes ([`crate::fontes`]), o tema **claro** (o modo escuro do sistema não muda nada) e o mesmo
/// [`estilo`] nos dois temas da egui. Chamada uma vez, na criação do app (nativo e navegador) e nos testes de tela.
pub fn instalar(ctx: &Context) {
    crate::fontes::instalar(ctx);
    ctx.set_theme(Theme::Light);
    ctx.set_style_of(Theme::Light, estilo());
    ctx.set_style_of(Theme::Dark, estilo());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Razão de contraste WCAG entre duas cores opacas.
    fn razao_contraste(a: Color32, b: Color32) -> f32 {
        fn luminancia(c: Color32) -> f32 {
            let canal = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
        }
        let (la, lb) = (luminancia(a), luminancia(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn contraste_giz_na_lousa_e_numero_na_mesa() {
        assert!(razao_contraste(GIZ, LOUSA) >= 4.5);
        assert!(razao_contraste(NUMERO_CARTEIRA, MESA) >= 4.5);
    }

    #[test]
    fn contraste_da_aula() {
        assert!(razao_contraste(FAIXA_TEXTO, FAIXA_FUNDO) >= 4.5);
        assert!(razao_contraste(ESTADO_AULA_TEXTO, FAIXA_FUNDO) >= 4.5);
        assert!(razao_contraste(TITULO_REGIAO, LOUSA) >= 4.5);
    }

    #[test]
    fn contraste_do_painel() {
        assert!(razao_contraste(PAINEL_TEXTO, PAINEL_FUNDO) >= 4.5);
        assert!(razao_contraste(CORRETA, PAINEL_FUNDO) >= 4.5);
        assert!(razao_contraste(ERRADA, PAINEL_FUNDO) >= 4.5);
    }

    #[test]
    fn contraste_da_sala_de_prova() {
        let fundos = [
            GRADE_EM_BRANCO,
            GRADE_RESPONDIDA,
            GRADE_MARCADA,
            GRADE_MARCADA_RESPONDIDA,
        ];
        for fundo in fundos {
            assert!(razao_contraste(GRADE_TEXTO, fundo) >= 4.5);
            // O contorno da questão atual se destaca de cada cor da grade e do papel em volta.
            assert!(razao_contraste(GRADE_ATUAL, fundo) >= 3.0);
        }
        assert!(razao_contraste(GRADE_ATUAL, PAINEL_FUNDO) >= 3.0);
        assert!(razao_contraste(PAINEL_BORDA, SALA_DE_PROVA_FUNDO) >= 3.0);
        assert!(razao_contraste(PAINEL_TEXTO, PAINEL_FUNDO) >= 4.5);
    }

    #[test]
    fn aspecto_da_celula_destaca_so_a_atual_e_separa_as_situacoes() {
        use olimpic_core::prova::Situacao::{
            EmBranco, MarcadaEmBranco, MarcadaRespondida, Respondida,
        };
        let situacoes = [EmBranco, Respondida, MarcadaEmBranco, MarcadaRespondida];
        let mut cores: Vec<Color32> = situacoes
            .iter()
            .map(|s| aspecto_da_celula(*s, false).0)
            .collect();
        cores.dedup();
        assert_eq!(cores.len(), 4, "cada situação tem a sua cor");
        for s in situacoes {
            let (fundo_atual, contorno) = aspecto_da_celula(s, true);
            let (fundo, sem_contorno) = aspecto_da_celula(s, false);
            assert_eq!(fundo_atual, fundo, "o contorno não troca a cor");
            assert_eq!(
                contorno,
                Some(Stroke::new(GRADE_ATUAL_LARGURA, GRADE_ATUAL))
            );
            assert_eq!(sem_contorno, None);
        }
    }

    #[test]
    fn contraste_do_rascunho() {
        assert!(razao_contraste(RASCUNHO_TINTA, RASCUNHO_FOLHA) >= 4.5);
        assert!(razao_contraste(RASCUNHO_DICA, RASCUNHO_FOLHA) >= 4.5);
        assert!(razao_contraste(RASCUNHO_BORDA, RASCUNHO_FOLHA) >= 3.0);
        assert!(razao_contraste(RASCUNHO_BORRACHA, RASCUNHO_FOLHA) >= 3.0);
    }

    #[test]
    fn fontes_do_painel_crescem_com_a_altura() {
        assert_eq!(tamanho_painel(0.0), 14.0);
        assert_eq!(tamanho_painel(10_000.0), 20.0);
        assert_eq!(tamanho_titulo_painel(0.0), 16.0);
        assert_eq!(tamanho_titulo_painel(10_000.0), 26.0);
        assert!(tamanho_titulo_painel(300.0) > tamanho_painel(300.0));
    }

    #[test]
    fn contraste_alunos_e_aviso() {
        for (i, c) in olimpic_core::alunos::PALETA_CAMISETAS.iter().enumerate() {
            let cor = Color32::from_rgb(c.0, c.1, c.2);
            assert!(razao_contraste(TEXTO_CAMISETA, cor) >= 4.5, "cor {i}");
        }
        assert!(razao_contraste(FAIXA_TEXTO, FAIXA_FUNDO) >= 4.5);
        assert!(razao_contraste(NOME_ALUNO, ESPERA) >= 4.5);
        assert!(razao_contraste(ALVO_LIVRE, MESA) >= 3.0);
        assert!(razao_contraste(ALVO_OCUPADO, MESA) >= 3.0);
    }

    /// Mistura `frente` com `fundo` no espaço gama, como o `gamma_multiply` da egui faz com o alfa do desabilitado
    /// (o resultado é opaco: é o que se vê sobre `fundo`).
    fn misturar(frente: Color32, fundo: Color32, alfa: f32) -> Color32 {
        let canal =
            |f: u8, b: u8| (f32::from(f) * alfa + f32::from(b) * (1.0 - alfa)).round() as u8;
        Color32::from_rgb(
            canal(frente.r(), fundo.r()),
            canal(frente.g(), fundo.g()),
            canal(frente.b(), fundo.b()),
        )
    }

    #[test]
    fn contraste_dos_controles() {
        // O contorno do botão e do campo (1.4.11) contra tudo em que eles aparecem, e o fundo do botão.
        for fundo in [
            PAPEL,
            PISO,
            SALA_DE_PROVA_FUNDO,
            BOTAO_FUNDO,
            BOTAO_FUNDO_HOVER,
        ] {
            assert!(razao_contraste(BOTAO_BORDA, fundo) >= 3.0, "{fundo:?}");
        }
        for fundo in [BOTAO_FUNDO, BOTAO_FUNDO_HOVER, BOTAO_FUNDO_ATIVO, PAPEL] {
            assert!(razao_contraste(TINTA, fundo) >= 4.5, "{fundo:?}");
        }
        // A ação principal: o texto no fundo e no hover, e o botão contra o piso e o papel.
        assert!(razao_contraste(PRIMARIO_TEXTO, PRIMARIO_FUNDO) >= 4.5);
        assert!(razao_contraste(PRIMARIO_TEXTO, PRIMARIO_HOVER) >= 4.5);
        assert!(razao_contraste(PRIMARIO_FUNDO, PISO) >= 3.0);
        assert!(razao_contraste(PRIMARIO_FUNDO, PAPEL) >= 3.0);
        // O selecionado: o texto (na cor do foco) e a tinta no fundo dele.
        assert!(razao_contraste(FOCO, SELECIONADO_FUNDO) >= 4.5);
        assert!(razao_contraste(TINTA, SELECIONADO_FUNDO) >= 4.5);
        // O foco do teclado aparece contra o papel, o piso, o fundo da prova e a folha do rascunho.
        for fundo in [
            PAPEL,
            PISO,
            SALA_DE_PROVA_FUNDO,
            RASCUNHO_FOLHA,
            BOTAO_FUNDO,
        ] {
            assert!(razao_contraste(FOCO, fundo) >= 3.0, "{fundo:?}");
        }
        // O texto secundário e a dica do campo.
        for fundo in [PAPEL, BOTAO_FUNDO] {
            assert!(razao_contraste(TINTA_SUAVE, fundo) >= 4.5, "{fundo:?}");
        }
    }

    #[test]
    fn contraste_dos_tons() {
        for tom in [Tom::Neutro, Tom::Correta, Tom::Errada, Tom::Aviso] {
            let (fundo, borda, titulo) = cores_do_tom(tom);
            assert!(razao_contraste(TINTA, fundo) >= 4.5, "{tom:?}: tinta");
            assert!(razao_contraste(titulo, fundo) >= 4.5, "{tom:?}: título");
            assert!(razao_contraste(borda, PAPEL) >= 3.0, "{tom:?}: borda");
        }
        let tons = [Tom::Correta, Tom::Errada, Tom::Aviso, Tom::Neutro];
        let mut fundos: Vec<Color32> = tons.iter().map(|t| cores_do_tom(*t).0).collect();
        fundos.sort_by_key(|c| c.to_array());
        fundos.dedup();
        assert!(fundos.len() >= 3, "os tons se distinguem pelo fundo");
    }

    /// O desabilitado ainda se lê: o texto e o fundo do botão, misturados com o alfa sobre o papel e sobre o piso
    /// (o texto é pintado sobre o fundo já esmaecido).
    #[test]
    fn contraste_do_desabilitado() {
        for base in [PAPEL, PISO] {
            let fundo = misturar(BOTAO_FUNDO, base, DESABILITADO_ALFA);
            let texto = misturar(TINTA, fundo, DESABILITADO_ALFA);
            assert!(
                razao_contraste(texto, fundo) >= 4.5,
                "botão desabilitado sobre {base:?}"
            );
        }
        // Rótulo solto (sem botão), direto sobre o papel.
        let solto = misturar(TINTA, PAPEL, DESABILITADO_ALFA);
        assert!(razao_contraste(solto, PAPEL) >= 4.5);
        // O padrão da egui (0,5) não passava: o teste pega a volta dele.
        let antes = misturar(TINTA, PAPEL, 0.5);
        assert!(razao_contraste(antes, PAPEL) < 4.5);
    }

    #[test]
    fn contraste_dos_selos() {
        for selo in [SELO_CONCLUIDO, SELO_DISPONIVEL, SELO_BLOQUEADO] {
            assert!(razao_contraste(selo, PAPEL) >= 3.0, "{selo:?}");
        }
        assert!(razao_contraste(SELO_MARCA, SELO_CONCLUIDO) >= 3.0);
        assert_ne!(SELO_CONCLUIDO, SELO_DISPONIVEL);
        assert_ne!(SELO_DISPONIVEL, SELO_BLOQUEADO);
    }

    /// O `Style` do app sai dos tokens, campo a campo (e é o claro, com rolagem que ocupa espaço).
    #[test]
    fn estilo_usa_os_tokens() {
        let e = estilo();
        let v = &e.visuals;
        assert!(!v.dark_mode);
        assert_eq!(v.weak_text_color, Some(TINTA_SUAVE));
        assert_eq!(v.weak_text_color(), TINTA_SUAVE);
        assert_eq!(v.extreme_bg_color, BOTAO_FUNDO);
        assert_eq!(v.disabled_alpha, DESABILITADO_ALFA);
        assert_eq!(v.selection.bg_fill, SELECIONADO_FUNDO);
        assert_eq!(
            v.selection.stroke,
            Stroke::new(SELECIONADO_BORDA_LARGURA, FOCO)
        );
        let contorno = Stroke::new(BOTAO_BORDA_LARGURA, BOTAO_BORDA);
        for (estado, fundo) in [
            (v.widgets.inactive, BOTAO_FUNDO),
            (v.widgets.hovered, BOTAO_FUNDO_HOVER),
            (v.widgets.active, BOTAO_FUNDO_ATIVO),
        ] {
            assert_eq!(estado.weak_bg_fill, fundo);
            assert_eq!(estado.bg_fill, fundo);
            assert_eq!(estado.bg_stroke, contorno);
            assert_eq!(estado.fg_stroke.color, TINTA);
        }
        assert_eq!(v.widgets.noninteractive.fg_stroke.color, TINTA);
        assert_eq!(e.spacing.item_spacing, eframe::egui::vec2(8.0, 4.0));
        assert!(!e.spacing.scroll.floating);
        // A alça da barra de rolagem é a cor do texto e o trilho é o fundo extremo: os dois se distinguem.
        assert!(e.spacing.scroll.foreground_color);
        assert!(
            razao_contraste(v.widgets.inactive.fg_stroke.color, v.extreme_bg_color) >= 3.0,
            "alça e trilho da barra de rolagem"
        );
        // O padrão da egui para o espaço do botão (a sala mede os rótulos com ele).
        assert_eq!(
            e.spacing.button_padding,
            Theme::Light.default_style().spacing.button_padding
        );
    }

    #[test]
    fn altura_alvo_fica_entre_24_e_44() {
        assert_eq!(altura_alvo(0.0), 24.0);
        assert!((altura_alvo(360.0) - 27.0).abs() < 1e-3);
        assert_eq!(altura_alvo(600.0), 44.0);
        assert_eq!(altura_alvo(10_000.0), 44.0);
        let t = Tamanhos::da_folha(700.0);
        assert_eq!(t.alvo, 44.0);
        assert_eq!(t.tamanho, tamanho_painel(700.0));
        assert_eq!(t.titulo, tamanho_titulo_painel(700.0));
        assert_eq!(t.vao(), 0.5 * t.tamanho);
        assert!(t.tamanho < t.subtitulo() && t.subtitulo() < t.titulo);
    }

    /// Com o sistema em modo escuro (e a egui caindo no escuro sem preferência), o app segue claro e com o `Style` dele.
    /// Sem `set_theme(Light)` a egui escolheria o escuro.
    #[test]
    fn tema_claro_mesmo_com_o_sistema_escuro() {
        let ctx = Context::default();
        ctx.options_mut(|o| o.fallback_theme = Theme::Dark);
        instalar(&ctx);
        let entrada = eframe::egui::RawInput {
            system_theme: Some(Theme::Dark),
            ..Default::default()
        };
        ctx.run_ui(entrada, |_| {}).textures_delta.clear();
        assert_eq!(ctx.theme(), Theme::Light);
        assert_eq!(ctx.global_style().visuals, estilo().visuals);
        assert_eq!(ctx.style_of(Theme::Dark).visuals, estilo().visuals);
    }

    /// A família forte existe e é outra fonte: o texto em negrito de verdade, não só maior.
    #[test]
    fn fonte_forte_usa_a_familia_forte() {
        assert_eq!(fonte(14.0, false), FontId::proportional(14.0));
        let forte = fonte(14.0, true);
        assert_eq!(forte.family, FontFamily::Name(FAMILIA_FORTE.into()));
        let ctx = Context::default();
        instalar(&ctx);
        let largura = |f: FontId| {
            ctx.fonts_mut(|fontes| {
                fontes
                    .layout_no_wrap("Aulas dominadas".to_owned(), f, Color32::PLACEHOLDER)
                    .size()
                    .x
            })
        };
        assert!(
            largura(forte) > largura(fonte(14.0, false)),
            "a Bold é mais larga que a Regular"
        );
    }
}
