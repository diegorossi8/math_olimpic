//! Desenho da folha de rascunho e tradução dos eventos do ponteiro em gestos. As regras (traços, borracha, desfazer)
//! e todos os textos moram em `olimpic_core::rascunho`; aqui só se pinta e se encaminha cada evento ao core.

use eframe::egui::{
    self, Align, CursorIcon, Event, Pos2, Role, Sense, Shape, Stroke, StrokeKind, WidgetInfo,
};
use olimpic_core::rascunho::{
    DICA_FOLHA_VAZIA, ESPESSURA_TRACO, Ferramenta, Gesto, LayoutRascunho, ModoRascunho, Ponto,
    RAIO_BORRACHA, posicoes_quadricula,
};
use olimpic_core::sala::Retangulo;

use crate::cena::{botoes_de_comando, escrever_ajustado, para_rect};
use crate::interacao::EstadoCena;
use crate::tema;

/// Linhas em que a dica da folha vazia cabe.
const LINHAS_DICA: u8 = 4;
/// Recuo da dica dentro da folha.
const RECUO_DICA: f32 = 8.0;

/// O que o desenho precisa do rascunho, copiado para soltar o empréstimo do estado antes de tratar os gestos.
struct Visao {
    formas: Vec<Shape>,
    rotulo: String,
    vazio: bool,
    ferramenta: Ferramenta,
}

/// Linhas do quadriculado e traços, já em coordenadas da tela.
fn formas(estado: &EstadoCena, lr: &LayoutRascunho, origem: Pos2) -> Option<Visao> {
    let rascunho = estado.regencia().rascunho_visivel()?;
    let folha = para_rect(origem, &lr.folha);
    let mut formas = Vec::new();
    let quadricula = Stroke::new(1.0, tema::RASCUNHO_QUADRICULA);
    for x in posicoes_quadricula(folha.width()) {
        formas.push(Shape::line_segment(
            [
                Pos2::new(folha.left() + x, folha.top()),
                Pos2::new(folha.left() + x, folha.bottom()),
            ],
            quadricula,
        ));
    }
    for y in posicoes_quadricula(folha.height()) {
        formas.push(Shape::line_segment(
            [
                Pos2::new(folha.left(), folha.top() + y),
                Pos2::new(folha.right(), folha.top() + y),
            ],
            quadricula,
        ));
    }
    let tinta = Stroke::new(ESPESSURA_TRACO, tema::RASCUNHO_TINTA);
    for traco in rascunho.tracos() {
        let pontos: Vec<Pos2> = traco
            .pontos
            .iter()
            .map(|p| {
                let (x, y) = p.na_tela(&lr.folha);
                origem + egui::vec2(x, y)
            })
            .collect();
        match pontos.as_slice() {
            [] => {}
            [unico] => formas.push(Shape::circle_filled(
                *unico,
                ESPESSURA_TRACO / 2.0,
                tema::RASCUNHO_TINTA,
            )),
            _ => formas.push(Shape::line(pontos, tinta)),
        }
    }
    Some(Visao {
        formas,
        rotulo: rascunho.rotulo(),
        vazio: rascunho.vazio(),
        ferramenta: rascunho.ferramenta(),
    })
}

/// Posição do ponteiro em ponto da folha (presa a ela).
fn ponto(pos: Pos2, origem: Pos2, folha: &Retangulo) -> Option<Ponto> {
    Ponto::da_tela(pos.x - origem.x, pos.y - origem.y, folha)
}

/// Desenha o rascunho (se está visível) e traduz o que o ponteiro faz na folha em gestos para o core.
pub(crate) fn desenhar(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    lr: &LayoutRascunho,
    origem: Pos2,
) {
    let Some(visao) = formas(estado, lr, origem) else {
        return;
    };
    let folha = para_rect(origem, &lr.folha);
    let painter = ui.painter().clone();
    if lr.modo == ModoRascunho::Frente {
        painter.rect_filled(para_rect(origem, &lr.regiao), 8.0, tema::PAINEL_FUNDO);
    }
    painter.rect_filled(folha, 0.0, tema::RASCUNHO_FOLHA);
    painter.with_clip_rect(folha).extend(visao.formas);
    painter.rect_stroke(
        folha,
        0.0,
        Stroke::new(1.0, tema::RASCUNHO_BORDA),
        StrokeKind::Inside,
    );
    if lr.modo == ModoRascunho::Frente {
        // A borda da região vem depois da folha: o layout recua a folha para ela não ficar coberta.
        painter.rect_stroke(
            para_rect(origem, &lr.regiao),
            8.0,
            Stroke::new(2.0, tema::PAINEL_BORDA),
            StrokeKind::Inside,
        );
    }
    if visao.vazio {
        let area = folha.shrink(RECUO_DICA);
        escrever_ajustado(
            ui,
            area,
            DICA_FOLHA_VAZIA,
            DICA_FOLHA_VAZIA,
            tema::RASCUNHO_DICA,
            LINHAS_DICA,
            area.height(),
            tema::tamanho_dica_rascunho(folha.height()),
            tema::FONTE_MINIMA_FAIXA,
            Align::Center,
        );
    }

    let id = ui.scope_id().with("folha-de-rascunho");
    let resposta = ui.interact(folha, id, Sense::drag());
    resposta.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, &visao.rotulo));
    let resposta = resposta.on_hover_cursor(CursorIcon::Crosshair);
    traduzir_gestos(ui, estado, &resposta, lr, origem);
    if visao.ferramenta == Ferramenta::Borracha
        && let Some(pos) = ui.input(|i| i.pointer.latest_pos())
        && (resposta.hovered() || resposta.dragged())
    {
        let pos = pos.clamp(folha.min, folha.max);
        painter.with_clip_rect(folha).circle_stroke(
            pos,
            RAIO_BORRACHA,
            Stroke::new(1.5, tema::RASCUNHO_BORRACHA),
        );
    }

    ferramentas(ui, estado, lr, origem);
}

/// Posições dos `PointerMoved` do quadro, em ordem: caneta e dedo rápidos movem mais de uma vez por quadro.
/// Com `depois_do_toque`, só os que vêm depois do último toque do quadro (os de antes não são do traço).
fn movimentos(eventos: &[Event], depois_do_toque: bool) -> Vec<Pos2> {
    let inicio = if depois_do_toque {
        eventos
            .iter()
            .rposition(|e| matches!(e, Event::PointerButton { pressed: true, .. }))
            .map_or(0, |k| k + 1)
    } else {
        0
    };
    eventos[inicio..]
        .iter()
        .filter_map(|e| match e {
            Event::PointerMoved(pos) => Some(*pos),
            _ => None,
        })
        .collect()
}

/// O que a folha disse neste quadro (vem da `Response` do egui).
#[derive(Debug, Clone, Copy)]
struct FaseDoArrasto {
    comecou: bool,
    em_curso: bool,
    terminou: bool,
    /// Onde o toque começou (`press_origin`), ou a posição do ponteiro se o egui não a tiver.
    toque: Option<Pos2>,
    /// Última posição do ponteiro sobre a folha (`interact_pointer_pos`).
    ultima: Option<Pos2>,
}

/// Eventos do quadro + fase do arrasto -> gestos para o core, e se o quadro pede outro (só o que vem de um evento:
/// arrastar parado, sem `PointerMoved`, repetiria o quadro sem fim). O `Pressionar` usa a posição do toque, não a do
/// fim do quadro; os `Arrastar` vêm dos movimentos que aconteceram depois do toque.
fn gestos_do_quadro(
    eventos: &[Event],
    fase: FaseDoArrasto,
    origem: Pos2,
    folha: &Retangulo,
) -> (Vec<Gesto>, bool) {
    let arrastar = |pontos: Vec<Pos2>| {
        pontos
            .into_iter()
            .filter_map(|p| ponto(p, origem, folha))
            .map(Gesto::Arrastar)
            .collect::<Vec<_>>()
    };
    let mut gestos = Vec::new();
    let mut novidade = false;
    if fase.comecou {
        if let Some(p) = fase.toque.and_then(|p| ponto(p, origem, folha)) {
            gestos.push(Gesto::Pressionar(p));
            gestos.extend(arrastar(movimentos(eventos, true)));
            novidade = true;
        }
    } else if fase.em_curso || fase.terminou {
        let mut pontos = movimentos(eventos, false);
        novidade = !pontos.is_empty();
        if pontos.is_empty()
            && fase.em_curso
            && let Some(p) = fase.ultima
        {
            pontos.push(p);
        }
        gestos.extend(arrastar(pontos));
    }
    if fase.terminou {
        gestos.push(Gesto::Soltar);
        novidade = true;
    }
    (gestos, novidade)
}

fn traduzir_gestos(
    ui: &egui::Ui,
    estado: &mut EstadoCena,
    resposta: &egui::Response,
    lr: &LayoutRascunho,
    origem: Pos2,
) {
    let ultima = resposta.interact_pointer_pos();
    let fase = FaseDoArrasto {
        comecou: resposta.drag_started(),
        em_curso: resposta.dragged(),
        terminou: resposta.drag_stopped(),
        toque: ui.input(|i| i.pointer.press_origin()).or(ultima),
        ultima,
    };
    let (gestos, novidade) = ui.input(|i| gestos_do_quadro(&i.events, fase, origem, &lr.folha));
    for g in gestos {
        estado.gesto_rascunho(g);
    }
    if novidade {
        ui.ctx().request_repaint();
    }
}

/// As ferramentas (borracha/caneta, desfazer, limpar tudo) nos retângulos do layout. Cada clique é um comando.
fn ferramentas(ui: &mut egui::Ui, estado: &mut EstadoCena, lr: &LayoutRascunho, origem: Pos2) {
    let botoes = estado.regencia().botoes_rascunho();
    botoes_de_comando(ui, estado, &botoes, &lr.ferramentas, origem);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cena::assert_cabe_no_botao;
    use eframe::egui::Color32;
    use olimpic_core::rascunho::{
        ROTULO_DESFAZER, ROTULO_LIMPAR_TUDO, ROTULO_RASCUNHO, ROTULO_USAR_BORRACHA,
        ROTULO_USAR_CANETA, layout_rascunho,
    };
    use olimpic_core::sala::{self, layout_sala};

    fn contexto() -> egui::Context {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        ctx
    }

    /// Os rótulos possíveis cabem, sem cortar, nos botões do rascunho, na fonte que o app usa.
    #[test]
    fn rotulos_do_rascunho_cabem_sem_truncar() {
        let ctx = contexto();
        for (w, h) in sala::telas_testadas() {
            let lr = layout_rascunho(&layout_sala(w, h));
            let casos: [(&Retangulo, &[&str]); 4] = [
                (&lr.alternar, &[ROTULO_RASCUNHO]),
                (
                    &lr.ferramentas[0],
                    &[ROTULO_USAR_BORRACHA, ROTULO_USAR_CANETA],
                ),
                (&lr.ferramentas[1], &[ROTULO_DESFAZER]),
                (&lr.ferramentas[2], &[ROTULO_LIMPAR_TUDO]),
            ];
            for (r, rotulos) in casos {
                for rotulo in rotulos {
                    assert_cabe_no_botao(&ctx, (w, h), rotulo, r);
                }
            }
        }
    }

    fn eventos_do_toque(a: Pos2, b: Pos2, c: Pos2) -> Vec<Event> {
        vec![
            Event::PointerMoved(a),
            Event::PointerButton {
                pos: a,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            Event::PointerMoved(b),
            Event::PointerMoved(c),
        ]
    }

    /// Com o toque e vários movimentos no mesmo quadro, só os movimentos depois do toque entram no traço.
    #[test]
    fn movimentos_depois_do_toque_do_mesmo_quadro() {
        let (a, b, c) = (
            Pos2::new(1.0, 1.0),
            Pos2::new(5.0, 5.0),
            Pos2::new(9.0, 9.0),
        );
        let eventos = eventos_do_toque(a, b, c);
        assert_eq!(movimentos(&eventos, false), vec![a, b, c]);
        assert_eq!(movimentos(&eventos, true), vec![b, c]);
    }

    /// Toque e movimentos no mesmo quadro: o traço começa em `a` (onde tocou), não em `c` (onde o quadro terminou).
    /// Com o `Pressionar` na última posição do ponteiro, o traço viraria [c, b, c] e perderia o ponto `a`.
    #[test]
    fn pressionar_usa_a_posicao_do_toque_e_nao_a_do_fim_do_quadro() {
        let folha = Retangulo {
            x: 0.0,
            y: 0.0,
            largura: 100.0,
            altura: 100.0,
        };
        let (a, b, c) = (
            Pos2::new(1.0, 1.0),
            Pos2::new(5.0, 5.0),
            Pos2::new(9.0, 9.0),
        );
        let p = |q: Pos2| Ponto::da_tela(q.x, q.y, &folha).unwrap();
        let fase = FaseDoArrasto {
            comecou: true,
            em_curso: true,
            terminou: false,
            toque: Some(a),
            ultima: Some(c),
        };
        let (gestos, novidade) =
            gestos_do_quadro(&eventos_do_toque(a, b, c), fase, Pos2::ZERO, &folha);
        assert_eq!(
            gestos,
            vec![
                Gesto::Pressionar(p(a)),
                Gesto::Arrastar(p(b)),
                Gesto::Arrastar(p(c))
            ]
        );
        assert!(novidade);
    }

    /// A dica da folha vazia cabe em 4 linhas, na fonte mínima, na menor folha das telas testadas.
    #[test]
    fn dica_da_folha_vazia_cabe() {
        let ctx = contexto();
        let menor = sala::telas_testadas()
            .into_iter()
            .map(|(w, h)| layout_rascunho(&layout_sala(w, h)).folha)
            .min_by(|a, b| a.largura.total_cmp(&b.largura))
            .unwrap();
        let largura = menor.largura - 2.0 * RECUO_DICA;
        let altura = menor.altura - 2.0 * RECUO_DICA;
        // Mede como se desenha: a família da faixa e a altura de linha do texto ajustado, na fonte mínima.
        let galley = ctx.fonts_mut(|f| {
            f.layout_job(tema::texto_ajustado(
                DICA_FOLHA_VAZIA,
                tema::FONTE_MINIMA_FAIXA,
                false,
                Color32::PLACEHOLDER,
                largura,
            ))
        });
        assert!(
            galley.rows.len() <= usize::from(LINHAS_DICA),
            "{} linhas na folha {menor:?}",
            galley.rows.len()
        );
        assert!(galley.size().y <= altura, "{} > {altura}", galley.size().y);
    }
}
