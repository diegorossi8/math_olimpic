//! Painel da aula, sobre as carteiras: a pergunta ativa (enunciado, alternativas ou campo numérico, feedback), o
//! resumo ao fim da aula ou o caderno de erros. Toda regra e todo texto vêm do core (`olimpic_core::motor` e
//! `olimpic_core::caderno`); aqui só se desenha e se traduz cliques e teclas em chamadas ao core.

use eframe::egui::{
    self, Align, Align2, Key, Layout, Pos2, Rect, RichText, Role, Sense, TextEdit, UiBuilder,
    WidgetInfo, vec2,
};
use olimpic_core::aula::Letra;
use olimpic_core::caderno::{self, VisaoCaderno};
use olimpic_core::motor::{
    BotaoAlternativa, EntradaAluno, Foco, ROTULO_FECHAR_RESUMO, ResumoAula, SituacaoFeedback,
    TITULO_RESUMO, VisaoNumerica, VisaoPergunta,
};
use olimpic_core::rascunho::LayoutRascunho;
use olimpic_core::sala::{self, ROTULO_PAINEL};

use crate::cena::{botoes_de_comando, para_rect};
use crate::componentes::{
    self, anel_de_foco, botao_na_celula, botao_primario, cartao, rolavel, texto, titulo_do_cartao,
};
use crate::interacao::EstadoCena;
use crate::tema::{self, Tamanhos, Tom};

/// O que o painel mostra (regra 12 do atendimento: caderno, pergunta, resumo).
enum Conteudo {
    Caderno(VisaoCaderno),
    Pergunta(VisaoPergunta),
    Resumo(ResumoAula),
}

/// O que o aluno fez no painel neste quadro.
enum Acao {
    Responder(EntradaAluno),
    Seguir,
    FecharResumo,
}

fn escolher(estado: &EstadoCena) -> Option<Conteudo> {
    let regencia = estado.regencia();
    if regencia.atendimento().caderno_aberto() {
        return Some(Conteudo::Caderno(caderno::visao(
            &regencia
                .atendimento()
                .caderno()
                .do_aluno(estado.foco().id()),
            estado.hoje(),
            &estado.aluno_do_foco().nome,
        )));
    }
    regencia
        .visao_pergunta()
        .map(Conteudo::Pergunta)
        .or_else(|| regencia.resumo().map(Conteudo::Resumo))
}

/// Desenha o painel em `rect` (nada, se não há o que mostrar). Enquanto aparece, absorve cliques e arrastes: os
/// avatares embaixo dele não reagem. A pergunta ocupa a parte do painel que o layout do rascunho lhe dá (`lr`), e o
/// botão de abrir/fechar o rascunho vem depois do conteúdo (ordem do Tab: a resposta primeiro).
pub(crate) fn desenhar(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    rect: Rect,
    lr: &LayoutRascunho,
    origem: Pos2,
) {
    if !estado.regencia().atendimento().tem_pergunta() {
        estado.pedido_da_aula.limpar();
        estado.limpar_campo_sem_pergunta();
    }
    let Some(conteudo) = escolher(estado) else {
        return;
    };
    estado.absorver_foco();
    componentes::papel(ui.painter(), rect);
    ui.interact(
        rect,
        ui.scope_id().with(ROTULO_PAINEL),
        Sense::click_and_drag(),
    )
    .widget_info(|| WidgetInfo::labeled(Role::Group, true, ROTULO_PAINEL));

    let area = match conteudo {
        Conteudo::Pergunta(_) if estado.regencia().rascunho_visivel().is_some() => {
            para_rect(origem, &lr.pergunta_aberto)
        }
        Conteudo::Pergunta(_) => para_rect(origem, &lr.pergunta_fechado),
        _ => rect,
    };
    let interno = area.shrink(tema::MARGEM_PAPEL);
    let t = Tamanhos::da_folha(rect.height());
    let mut acao = None;
    let construtor = UiBuilder::new()
        .max_rect(interno)
        .layout(Layout::top_down(Align::Min));
    ui.scope_builder(construtor, |ui| {
        ui.set_clip_rect(interno);
        rolavel(ui, |ui| match &conteudo {
            Conteudo::Pergunta(v) => acao = pergunta(ui, estado, v, t),
            Conteudo::Resumo(r) => acao = resumo(ui, r, t),
            Conteudo::Caderno(v) => caderno(ui, v, t),
        });
    });
    if matches!(conteudo, Conteudo::Pergunta(_))
        && let Some(botao) = estado.regencia().botao_rascunho()
    {
        botoes_de_comando(ui, estado, &[botao], &[lr.alternar], origem);
    }
    match acao {
        Some(Acao::Responder(entrada)) => {
            estado.responder(entrada);
            // A pergunta, o foco e a legenda mudaram depois de o painel ser desenhado: pede mais um quadro.
            ui.ctx().request_repaint();
        }
        Some(Acao::Seguir) => {
            estado.seguir_aula();
            ui.ctx().request_repaint();
        }
        Some(Acao::FecharResumo) => {
            estado.fechar_resumo();
            ui.ctx().request_repaint();
        }
        None => {}
    }
}

/// O campo de texto de uma linha (a resposta numérica da aula, de cada item da folha discursiva e da revisão; o nome na
/// aba Turma): o `TextEdit` com a dica, a fonte, a altura do alvo e a largura `(0,5 × largura)` entre 120 e 320, a
/// unidade ao lado, o anel de foco e o Esc que solta o foco. Devolve a resposta do campo (quem chama trata o foco pedido e o Enter).
pub(crate) fn campo_de_texto(
    ui: &mut egui::Ui,
    texto_do_campo: &mut String,
    id: impl std::hash::Hash + std::fmt::Debug,
    dica: &str,
    unidade: Option<&str>,
    t: Tamanhos,
    largura: f32,
) -> egui::Response {
    let campo = ui.add(
        TextEdit::singleline(texto_do_campo)
            .id_salt(id)
            // A dica na fonte do campo (a da egui é a padrão, menor) e no meio da altura do alvo, como o texto digitado.
            .hint_text(RichText::new(dica).font(tema::fonte(t.tamanho, false)))
            .align(Align2::LEFT_CENTER)
            .font(tema::fonte(t.tamanho, false))
            .min_size(vec2(0.0, t.alvo))
            .desired_width((0.5 * largura).clamp(120.0, 320.0)),
    );
    anel_de_foco(ui, &campo);
    if campo.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
        campo.surrender_focus();
    }
    if let Some(unidade) = unidade {
        texto(ui, unidade, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    campo
}

/// Pede o foco do teclado para o campo `campo` e deixa o texto dele todo selecionado: quem digita troca o texto, em vez
/// de acrescentar a ele.
pub(crate) fn focar_e_selecionar(ui: &egui::Ui, campo: &egui::Response, texto_do_campo: &str) {
    campo.request_focus();
    let mut estado = TextEdit::load_state(ui.ctx(), campo.id).unwrap_or_default();
    estado
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(texto_do_campo.chars().count()),
        )));
    TextEdit::store_state(ui.ctx(), campo.id, estado);
}

/// Um campo de texto com um botão ao lado, na mesma linha: o [`campo_de_texto`] e o botão `rotulo_botao`. Devolve a
/// resposta do campo (quem chama trata o foco pedido) e se o aluno confirmou neste quadro (Enter com o foco no campo ou
/// clique no botão).
#[allow(clippy::too_many_arguments)]
pub(crate) fn campo_com_botao(
    ui: &mut egui::Ui,
    texto_do_campo: &mut String,
    id: impl std::hash::Hash + std::fmt::Debug,
    dica: &str,
    unidade: Option<&str>,
    rotulo_botao: &str,
    t: Tamanhos,
    largura: f32,
) -> (egui::Response, bool) {
    ui.horizontal(|ui| {
        let campo = campo_de_texto(ui, texto_do_campo, id, dica, unidade, t, largura);
        let enter = campo.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let confirmar = botao_primario(ui, rotulo_botao, t);
        (campo, enter || confirmar.clicked())
    })
    .inner
}

/// O campo numérico com o botão de responder ao lado (a aula e a revisão do caderno). Devolve a resposta do campo (quem
/// chama trata o foco pedido) e se o aluno quis responder neste quadro.
pub(crate) fn campo_com_responder(
    ui: &mut egui::Ui,
    texto_do_campo: &mut String,
    id: impl std::hash::Hash + std::fmt::Debug,
    numerica: &VisaoNumerica,
    t: Tamanhos,
    largura: f32,
) -> (egui::Response, bool) {
    campo_com_botao(
        ui,
        texto_do_campo,
        id,
        &numerica.dica,
        numerica.unidade.as_deref(),
        numerica.rotulo_responder,
        t,
        largura,
    )
}

/// Os botões A a E da múltipla escolha, em tantas colunas quantas a largura comporta (a aula e a sala de prova usam
/// esta grade). Devolve a letra clicada neste quadro; `marcada` fica com o botão selecionado.
pub(crate) fn alternativas(
    ui: &mut egui::Ui,
    botoes: &[BotaoAlternativa],
    marcada: Option<Letra>,
    t: Tamanhos,
) -> Option<Letra> {
    if botoes.is_empty() {
        return None;
    }
    let mut clicada = None;
    let largura = ui.available_width();
    let colunas = sala::colunas_alternativas(largura);
    let vao = ui.spacing().item_spacing.x;
    let celula = vec2(
        ((largura - vao * (colunas - 1) as f32) / colunas as f32).floor(),
        (2.6 * t.tamanho).max(t.alvo),
    );
    egui::Grid::new("alternativas")
        .num_columns(colunas)
        .spacing(vec2(vao, vao))
        .show(ui, |ui| {
            for (i, alternativa) in botoes.iter().enumerate() {
                let resposta = botao_na_celula(
                    ui,
                    &alternativa.rotulo,
                    t,
                    celula,
                    marcada == Some(alternativa.letra),
                    alternativa.habilitado,
                )
                .on_hover_text(&alternativa.dica);
                if resposta.clicked() {
                    clicada = Some(alternativa.letra);
                }
                if (i + 1) % colunas == 0 {
                    ui.end_row();
                }
            }
        });
    clicada
}

fn pergunta(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    v: &VisaoPergunta,
    t: Tamanhos,
) -> Option<Acao> {
    let mut acao = None;
    texto(ui, &v.cabecalho, 0.9 * t.tamanho, tema::TINTA_SUAVE, false);
    texto(ui, &v.enunciado, t.titulo, tema::PAINEL_TEXTO, true);
    if let Some(tentativa) = &v.tentativa {
        texto(ui, tentativa, 0.9 * t.tamanho, tema::TINTA_SUAVE, false);
    }
    let largura = ui.available_width();
    if let Some(letra) = alternativas(ui, &v.alternativas, None, t) {
        acao = Some(Acao::Responder(EntradaAluno::Letra(letra)));
    }
    if let Some(numerica) = &v.numerica {
        let (campo, responder) = campo_com_responder(
            ui,
            &mut estado.entrada_numerica,
            "campo-resposta",
            numerica,
            t,
            largura,
        );
        if estado.pedido_da_aula.tomar_foco(Foco::Entrada) {
            campo.request_focus();
        }
        if responder {
            acao = Some(Acao::Responder(EntradaAluno::Texto(
                estado.entrada_numerica.clone(),
            )));
        }
    }
    if let Some(mensagem) = &v.mensagem_entrada {
        // A recusa da entrada ("não é número") num cartão compacto logo abaixo do campo.
        cartao(ui, Tom::Errada, None, |ui| {
            texto(ui, mensagem, t.tamanho, tema::ERRADA, true);
        });
    }
    if let Some(feedback) = &v.feedback {
        ui.add_space(t.vao());
        let (tom, cor) = if feedback.situacao == SituacaoFeedback::Correta {
            (Tom::Correta, tema::CORRETA)
        } else {
            (Tom::Errada, tema::ERRADA)
        };
        cartao(ui, tom, Some(&feedback.titulo), |ui| {
            let rect = titulo_do_cartao(ui, &feedback.titulo, t.titulo, cor);
            if estado.pedido_da_aula.tomar_rolagem() {
                // A egui deixa `item_spacing` entre o topo da área e o alvo; o título vai rente ao topo (o painel
                // da menor tela só tem ~13 px de altura útil).
                let rente_ao_topo = rect.translate(vec2(0.0, ui.spacing().item_spacing.y));
                ui.scroll_to_rect(rente_ao_topo, Some(Align::Min));
            }
            for linha in &feedback.linhas {
                texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
            }
        });
    }
    if let Some(rotulo) = v.rotulo_seguir {
        ui.add_space(t.vao());
        let seguir = botao_primario(ui, rotulo, t);
        if estado.pedido_da_aula.tomar_foco(Foco::Seguir) {
            seguir.request_focus();
        }
        if seguir.clicked() {
            acao = Some(Acao::Seguir);
        }
    }
    acao
}

fn resumo(ui: &mut egui::Ui, r: &ResumoAula, t: Tamanhos) -> Option<Acao> {
    texto(ui, TITULO_RESUMO, t.titulo, tema::PAINEL_TEXTO, true);
    for linha in &r.linhas {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    ui.add_space(t.vao());
    botao_primario(ui, ROTULO_FECHAR_RESUMO, t)
        .clicked()
        .then_some(Acao::FecharResumo)
}

fn caderno(ui: &mut egui::Ui, v: &VisaoCaderno, t: Tamanhos) {
    texto(ui, v.titulo, t.titulo, tema::PAINEL_TEXTO, true);
    texto(ui, &v.resumo, t.tamanho, tema::PAINEL_TEXTO, false);
    if !v.por_tipo.is_empty() {
        texto(
            ui,
            &v.por_tipo.join(" · "),
            t.tamanho,
            tema::PAINEL_TEXTO,
            false,
        );
    }
    if let Some(vazio) = v.vazio {
        texto(ui, vazio, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    for item in &v.itens {
        // Uma página do caderno por cartão neutro, com o cabeçalho dela como título.
        cartao(ui, Tom::Neutro, Some(&item.cabecalho), |ui| {
            titulo_do_cartao(ui, &item.cabecalho, t.tamanho, tema::PAINEL_TEXTO);
            for linha in &item.linhas {
                texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Shape;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;

    /// A dica do campo vazio tem o tamanho da letra do campo e fica no meio da altura do alvo (de 44 px), não no topo.
    #[test]
    fn dica_do_campo_na_fonte_do_campo_e_centralizada() {
        let t = Tamanhos::da_folha(720.0);
        let mut texto_do_campo = String::new();
        let mut h = Harness::builder()
            .with_size(vec2(500.0, 200.0))
            .with_context_setup(tema::instalar)
            .build_ui(|ui| {
                campo_de_texto(
                    ui,
                    &mut texto_do_campo,
                    "campo",
                    "Sua resposta",
                    None,
                    t,
                    500.0,
                );
            });
        h.run();
        let campo = h.get_by_role(Role::TextInput).rect();
        let dica = h
            .output()
            .shapes
            .iter()
            .find_map(|r| match &r.shape {
                Shape::Text(f) if f.galley.text() == "Sua resposta" => Some(f.clone()),
                _ => None,
            })
            .expect("a dica foi desenhada");
        let tamanho = dica.galley.job.sections[0].format.font_id.size;
        assert_eq!(tamanho, t.tamanho, "a dica na fonte do campo");
        let meio = dica.pos.y + dica.galley.rect.center().y;
        assert!(
            (meio - campo.center().y).abs() <= 2.0,
            "a dica ({meio}) deveria estar no meio do campo ({:?})",
            campo
        );
    }
}
