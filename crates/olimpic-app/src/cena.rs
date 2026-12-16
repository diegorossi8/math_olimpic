//! Desenho da sala de aula. A geometria vem de `olimpic_core::sala::layout_sala`; aqui só se pinta.

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, StrokeKind,
};
use olimpic_core::alunos::{self, Aluno};
use olimpic_core::identidade;
use olimpic_core::motor::{Botao, Motor};
use olimpic_core::ocupacao::{self, Situacao};
use olimpic_core::rascunho::layout_rascunho;
use olimpic_core::sala::{self, Carteira, LayoutSala, Retangulo};
use olimpic_core::sessao::ConteudoLousa;
use olimpic_core::trilha;

use crate::componentes::{AspectoBotao, botao_no_retangulo};
use crate::interacao::{Destaque, EstadoCena};
use crate::painel;
use crate::tema;

/// Converte um retângulo do core em `egui::Rect`, somando a origem da área de desenho.
pub(crate) fn para_rect(origem: Pos2, r: &Retangulo) -> Rect {
    Rect::from_min_size(
        origem + egui::vec2(r.x, r.y),
        egui::vec2(r.largura, r.altura),
    )
}

/// Registra um nó de acessibilidade (só passar o mouse; sem clique nem arrasto).
pub(crate) fn rotular(ui: &mut egui::Ui, rect: Rect, rotulo: &str) {
    ui.interact(rect, ui.scope_id().with(rotulo), egui::Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, rotulo));
}

/// Desenha a sala inteira na área disponível do `ui` e trata a interação com os alunos.
pub fn cena_sala(ui: &mut egui::Ui, estado: &mut EstadoCena) {
    let agora = ui.input(|i| i.time);
    estado.avancar(agora);
    // A sala de prova é uma tela própria: com ela aberta, nada da sala de aula (avatares, atalhos, painel) age.
    if estado.sala_de_prova().is_some() {
        crate::prova::desenhar(ui, estado, agora);
        return;
    }
    // A tela de estudo também: cobre a sala, que segue andando por baixo (a sessão e a aula não param).
    if estado.tela_de_estudo().is_some() {
        crate::estudo::desenhar(ui, estado, agora);
        return;
    }
    estado.tratar_atalhos(ui);
    estado.tratar_teclas_alternativas(ui);
    let area = ui.max_rect();
    let l = sala::layout_sala(area.width(), area.height());
    let origem = area.min;
    let rect = |r: &Retangulo| para_rect(origem, r);

    rotular(ui, area, sala::ROTULO_SALA);
    desenhar_fundo(ui, &l, origem);
    desenhar_espera(ui, &l, origem);
    desenhar_lousa(ui, &l, origem);
    desenhar_professor(ui, &l, origem);
    rotular(ui, rect(&l.lousa), sala::ROTULO_LOUSA);
    rotular(ui, rect(&l.professor), sala::ROTULO_PROFESSOR);
    for c in &l.carteiras {
        desenhar_carteira(ui, c, origem);
        rotular(ui, rect(&c.area()), &c.id.rotulo());
    }

    // Os avatares são registrados depois das carteiras (ficam por cima) e em ordem de lista (ordem do Tab).
    let alunos: Vec<Aluno> = estado.ocupacao().alunos().to_vec();
    let total = alunos.len();
    let mut lugares = Vec::with_capacity(total);
    for (ordem, aluno) in alunos.iter().enumerate() {
        let vaga = l.vaga_espera(ordem, total);
        let sentado = match estado.ocupacao().situacao(aluno.id) {
            Some(Situacao::Sentado(c)) => l.carteira(c).map(Carteira::lugar_aluno),
            _ => None,
        };
        let Some(lugar) = sentado.or(vaga) else {
            continue;
        };
        let id = ui.scope_id().with(("aluno", aluno.id));
        let rotulo = estado.ocupacao().rotulo_aluno(aluno.id);
        let resp = ui
            .interact(rect(&lugar), id, egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Grab)
            .on_hover_text(ocupacao::AJUDA_ALUNO);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &rotulo));
        estado.tratar(ui, &resp, aluno.id, &l, origem);
        lugares.push((aluno, sentado.is_some(), lugar, vaga));
    }

    if let Some(d) = estado.destaque()
        && let Some(c) = l.carteira(d.carteira)
    {
        destacar(ui.painter(), rect(&c.area()), d);
    }
    let arrastado = estado.arrastado().map(|(a, _)| a);
    for (aluno, sentado, lugar, _) in &lugares {
        if !*sentado && Some(aluno.id) != arrastado {
            desenhar_aluno(ui.painter(), rect(lugar), aluno, false);
        }
    }
    for (aluno, sentado, lugar, _) in &lugares {
        if *sentado && Some(aluno.id) != arrastado {
            desenhar_aluno(ui.painter(), rect(lugar), aluno, true);
        }
    }
    // O botão do caderno e os da faixa vêm depois dos avatares (ordem do Tab) e antes do que depende do estado da
    // aula: um clique tratado aqui já aparece na lousa e na legenda no mesmo quadro. O do caderno existe sempre.
    desenhar_botao_do_caderno(ui, estado, &l, origem);
    desenhar_botoes_da_aula(ui, estado, &l, origem);
    // Sem aula em andamento a grade de botões da aula está vazia: a 1ª linha dela é a entrada da sala de prova e a 2ª,
    // com a trilha ligada, a da tela de estudo.
    if estado.regencia().motor().is_none() {
        crate::prova::desenhar_entrada(ui, estado, rect(&l.botao_provas()));
        if estado.estudo_disponivel() {
            crate::estudo::desenhar_entrada(ui, estado, rect(&l.botao_estudo()));
        }
    }
    // O painel (pergunta, resumo ou caderno) cobre as carteiras: depois dos botões e antes da lousa e da legenda,
    // para a resposta dada nele já aparecer na legenda no mesmo quadro.
    let lr = layout_rascunho(&l);
    painel::desenhar(ui, estado, rect(&l.painel), &lr, origem);
    // Depois dos avatares: um sentar ou levantar tratado neste quadro já aparece na lousa no mesmo quadro.
    match estado.regencia().motor() {
        Some(motor) if motor.mostra_quadro() => desenhar_quadro(ui, rect(&l.quadro), motor),
        _ => {
            let conteudo = estado.sessao().conteudo_lousa(agora, estado.ocupacao());
            escrever_na_lousa(ui, rect(&l.quadro), &conteudo);
        }
    }
    if let Some(motor) = estado.regencia().motor() {
        let legenda = estado.regencia().legenda();
        desenhar_faixa_da_aula(ui, &l, origem, motor, legenda);
    }
    // O rascunho vem depois da faixa: no modo "frente" a folha cobre a lousa e o professor, e em todos os modos fica
    // por cima da área de cliques do painel.
    crate::rascunho::desenhar(ui, estado, &lr, origem);

    // O aviso de voz (só com a voz ligada e sem voz pt-BR) vem antes do de ocupação: o "Ana sentou..." fica na faixa
    // até o próximo arraste, e escondê-lo atrás dele deixaria o aluno sem saber por que o professor não fala.
    if let Some(aviso) = estado.regencia().aviso_voz().or(estado.aviso()) {
        desenhar_aviso(ui, rect(&l.aviso), l.aviso_linhas, aviso);
    }
    // Por último: o aluno arrastado fica sobre a lousa e o aviso.
    if let Some((id, pos)) = estado.arrastado()
        && let Some((aluno, _, _, Some(vaga))) = lugares.iter().find(|(a, ..)| a.id == id)
    {
        let tamanho = egui::vec2(vaga.largura, vaga.altura);
        desenhar_aluno(
            ui.painter(),
            Rect::from_center_size(pos, tamanho),
            aluno,
            false,
        );
    }
    pedir_repaint_da_sala(ui, estado, agora);
}

/// Pede o próximo quadro para quando a sessão ou a aula tiverem o que mudar (a sala de prova também o faz: o relógio
/// da sessão e da aula não param enquanto o aluno faz a prova).
pub(crate) fn pedir_repaint_da_sala(ui: &egui::Ui, estado: &EstadoCena, agora: f64) {
    let da_sessao = estado.sessao().ate_proxima_mudanca(agora);
    let da_aula = estado.regencia().ate_proxima_mudanca(agora);
    if let Some(s) = [da_sessao, da_aula].into_iter().flatten().reduce(f64::min) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(s));
    }
}

/// O botão de entrada de uma tela própria (a sala de prova, a tela de estudo), numa linha da grade de botões da aula:
/// desenha e diz se foi clicado. No clique pede mais um quadro: a tela própria substitui a sala no que vem.
pub(crate) fn botao_de_entrada(ui: &mut egui::Ui, rect: Rect, rotulo: &str, dica: &str) -> bool {
    let aspecto = AspectoBotao {
        rotulo,
        dica,
        habilitado: true,
        selecionado: None,
    };
    let tamanho = tema::tamanho_botao(rect.height());
    let clicado =
        botao_no_retangulo(ui, rect, aspecto, tamanho, egui::TextWrapMode::Truncate).clicked();
    if clicado {
        ui.ctx().request_repaint();
    }
    clicado
}

/// Um botão do core que é um comando: desenha e, no clique, manda o comando ao motor. É o único lugar em que um clique
/// vira comando.
pub(crate) fn botao_de_comando(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    rect: Rect,
    botao: &Botao,
    tamanho: f32,
    quebra: egui::TextWrapMode,
) {
    if botao_no_retangulo(ui, rect, botao.into(), tamanho, quebra).clicked() {
        estado.comandar(botao.comando);
        // O rótulo e o estado mudaram depois de o botão ser desenhado: pede mais um quadro.
        ui.ctx().request_repaint();
    }
}

/// Uma fileira de botões de comando do core nos retângulos do layout, com o rótulo cortado se passar da largura (os
/// testes garantem que nenhum rótulo passa) e a fonte que a altura de cada retângulo pede.
pub(crate) fn botoes_de_comando(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    botoes: &[Botao],
    retangulos: &[Retangulo],
    origem: Pos2,
) {
    for (botao, r) in botoes.iter().zip(retangulos) {
        let rect = para_rect(origem, r);
        let tamanho = tema::tamanho_botao(rect.height());
        botao_de_comando(
            ui,
            estado,
            rect,
            botao,
            tamanho,
            egui::TextWrapMode::Truncate,
        );
    }
}

/// Botões da faixa da aula (só com a aula em andamento).
fn desenhar_botoes_da_aula(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    l: &LayoutSala,
    origem: Pos2,
) {
    let botoes = estado.regencia().botoes();
    botoes_de_comando(ui, estado, &botoes, &l.botoes_aula, origem);
}

/// A fonte do botão do caderno é a dos botões da grade (ele é mais alto, para caber duas linhas, mas não pode ter
/// letra maior que os vizinhos).
fn tamanho_do_botao_do_caderno(l: &LayoutSala) -> f32 {
    tema::tamanho_botao(
        l.botoes_aula
            .first()
            .map_or(l.botao_caderno.altura, |b| b.altura),
    )
}

/// O botão do caderno de erros: sempre visível, com ou sem aula; o rótulo quebra em até duas linhas.
fn desenhar_botao_do_caderno(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    l: &LayoutSala,
    origem: Pos2,
) {
    let botao = estado.botao_caderno();
    botao_de_comando(
        ui,
        estado,
        para_rect(origem, &l.botao_caderno),
        &botao,
        tamanho_do_botao_do_caderno(l),
        egui::TextWrapMode::Wrap,
    );
}

/// Recuo do texto dentro da faixa da aula (horizontal e vertical), no desenho e no teste de que a legenda cabe.
const RECUO_FAIXA: egui::Vec2 = egui::vec2(8.0, 1.0);

/// Faixa da aula: fundo, estado ("Etapa 2 de 6: ...") e legenda da fala do professor.
fn desenhar_faixa_da_aula(
    ui: &mut egui::Ui,
    l: &LayoutSala,
    origem: Pos2,
    motor: &Motor,
    legenda: Option<String>,
) {
    let rect = |r: &Retangulo| para_rect(origem, r);
    rotular(ui, rect(&l.faixa_aula), sala::ROTULO_FAIXA_AULA);
    let bloco = rect(&l.estado_aula.uniao(&l.legenda));
    ui.painter().rect_filled(bloco, 6.0, tema::FAIXA_FUNDO);
    let interno = |r: &Retangulo| rect(r).shrink2(RECUO_FAIXA);
    let estado = interno(&l.estado_aula);
    let tamanho = tema::tamanho_em_faixa(estado.height(), 1);
    escrever_ajustado(
        ui,
        estado,
        &motor.estado(),
        &motor.estado(),
        tema::ESTADO_AULA_TEXTO,
        1,
        estado.height(),
        tamanho,
        tema::FONTE_MINIMA_FAIXA,
        Align::Min,
    );
    if let Some(legenda) = legenda {
        let area = interno(&l.legenda);
        let tamanho = tema::tamanho_em_faixa(area.height(), l.legenda_linhas);
        escrever_ajustado(
            ui,
            area,
            &legenda,
            &legenda,
            tema::FAIXA_TEXTO,
            l.legenda_linhas,
            area.height(),
            tamanho,
            tema::FONTE_MINIMA_FAIXA,
            Align::Min,
        );
    }
}

/// O quadro planejado da aula: título, regiões visíveis (título e entradas) nas posições do `layout_quadro` do core.
/// O tamanho da fonte de cada entrada sai do texto **inteiro**, para não mudar enquanto ela é escrita.
fn desenhar_quadro(ui: &mut egui::Ui, quadro: Rect, motor: &Motor) {
    let area = Retangulo {
        x: 0.0,
        y: 0.0,
        largura: quadro.width(),
        altura: quadro.height(),
    };
    let layout = motor.layout_quadro(&area);
    let visivel = motor.quadro();
    let aula = motor.aula();
    let rect = |r: &Retangulo| para_rect(quadro.min, r);

    let titulo = rect(&layout.titulo);
    escrever_ajustado(
        ui,
        titulo,
        &aula.titulo,
        &aula.titulo,
        tema::GIZ,
        2,
        titulo.height(),
        tema::tamanho_titulo(quadro.height()),
        tema::QUADRO_FONTE_MINIMA,
        Align::Center,
    );
    let linha = Stroke::new(1.0, tema::LINHA_REGIAO);
    for regiao in &visivel.regioes {
        let plano = &layout.regioes[regiao.indice];
        let celula = rect(&plano.area);
        let titulo_regiao = rect(&plano.titulo);
        escrever_ajustado(
            ui,
            titulo_regiao,
            regiao.titulo,
            regiao.titulo,
            tema::TITULO_REGIAO,
            1,
            titulo_regiao.height(),
            tema::tamanho_titulo_regiao(titulo_regiao.height()),
            tema::QUADRO_FONTE_MINIMA,
            Align::Min,
        );
        let sob_o_titulo = titulo_regiao.bottom();
        ui.painter().line_segment(
            [
                egui::pos2(celula.left(), sob_o_titulo),
                egui::pos2(celula.right(), sob_o_titulo),
            ],
            linha,
        );
        // Divisória com a região ao lado, quando há uma na mesma fileira.
        if let Some(vizinha) = layout.regioes.get(regiao.indice + 1)
            && vizinha.linha == plano.linha
        {
            let x = (celula.right() + rect(&vizinha.area).left()) / 2.0;
            ui.painter().line_segment(
                [egui::pos2(x, celula.top()), egui::pos2(x, celula.bottom())],
                linha,
            );
        }
        for entrada in &regiao.entradas {
            let fatia = rect(&plano.entradas[entrada.indice]);
            let inteiro = &aula.quadro.regioes[regiao.indice].entradas[entrada.indice].texto;
            escrever_ajustado(
                ui,
                fatia,
                entrada.texto,
                inteiro,
                tema::GIZ,
                LINHAS_ENTRADA_MAX,
                fatia.height(),
                tema::tamanho_entrada(fatia.height(), quadro.height()),
                tema::QUADRO_FONTE_MINIMA,
                Align::Min,
            );
        }
    }
}

/// Linhas que uma entrada do quadro pode ocupar (a altura da fatia limita antes, se for menor).
const LINHAS_ENTRADA_MAX: u8 = 6;

/// Maior tamanho de fonte, de `maximo` até `minimo`, com que `texto` cabe em `linhas_max` linhas de `largura` e em
/// `altura_max` de altura. Se nem o mínimo cabe, devolve o mínimo (o texto é cortado, não encolhe mais).
#[allow(clippy::too_many_arguments)]
fn fonte_que_cabe(
    ui: &egui::Ui,
    texto: &str,
    largura: f32,
    altura_max: f32,
    linhas_max: u8,
    forte: bool,
    maximo: f32,
    minimo: f32,
) -> f32 {
    let cabe = |tamanho: f32| {
        let g = ui.painter().layout_job(tema::texto_ajustado(
            texto,
            tamanho,
            forte,
            Color32::PLACEHOLDER,
            largura,
        ));
        g.rows.len() <= usize::from(linhas_max) && g.size().y <= altura_max
    };
    let mut tamanho = maximo.max(minimo);
    while tamanho > minimo && !cabe(tamanho) {
        tamanho = (tamanho - 1.0).max(minimo);
    }
    tamanho
}

/// Escreve `texto` em `rect`, com a fonte que faz `para_medir` caber em `linhas_max` linhas e em `altura_max` de
/// altura (ver [`fonte_que_cabe`]) e centralizado na vertical. `para_medir` é o texto inteiro quando `texto` é só o
/// começo dele (escrita letra a letra).
#[allow(clippy::too_many_arguments)]
pub(crate) fn escrever_ajustado(
    ui: &mut egui::Ui,
    rect: Rect,
    texto: &str,
    para_medir: &str,
    cor: Color32,
    linhas_max: u8,
    altura_max: f32,
    maximo: f32,
    minimo: f32,
    alinhamento: Align,
) {
    let tamanho = fonte_que_cabe(
        ui,
        para_medir,
        rect.width(),
        altura_max,
        linhas_max,
        false,
        maximo,
        minimo,
    );
    let altura_texto = ui
        .painter()
        .layout_job(tema::texto_ajustado(
            texto,
            tamanho,
            false,
            cor,
            rect.width(),
        ))
        .size()
        .y;
    escrever_em(ui, rect, alinhamento, |ui| {
        ui.add_space(((rect.height() - altura_texto) / 2.0).max(0.0));
        texto_fixo(ui, tema::linha_ajustada(texto, tamanho, false, cor));
    });
}

/// Aviso na faixa reservada: a fonte diminui (até o mínimo) para o texto caber em `linhas` linhas;
/// o texto fica centralizado na faixa.
fn desenhar_aviso(ui: &mut egui::Ui, faixa: Rect, linhas: u8, texto: &str) {
    ui.painter().rect_filled(faixa, 6.0, tema::FAIXA_FUNDO);
    escrever_ajustado(
        ui,
        faixa.shrink2(egui::vec2(8.0, 2.0)),
        texto,
        texto,
        tema::FAIXA_TEXTO,
        linhas,
        f32::INFINITY,
        tema::tamanho_em_faixa(faixa.height(), linhas),
        tema::FONTE_MINIMA_FAIXA,
        Align::Center,
    );
}

/// Texto que não é selecionável (não rouba clique nem arraste dos alunos embaixo dele).
fn texto_fixo(ui: &mut egui::Ui, texto: RichText) {
    ui.add(egui::Label::new(texto).selectable(false));
}

/// Área de espera: piso mais claro onde os alunos de pé aguardam.
fn desenhar_espera(ui: &mut egui::Ui, l: &LayoutSala, origem: Pos2) {
    let espera = para_rect(origem, &l.espera);
    let arredondamento = 0.08 * espera.width().min(espera.height());
    ui.painter()
        .rect_filled(espera, arredondamento, tema::ESPERA);
    ui.painter().rect_stroke(
        espera,
        arredondamento,
        Stroke::new(1.5, tema::CONTORNO),
        StrokeKind::Inside,
    );
    rotular(ui, espera, sala::ROTULO_ESPERA);
}

/// Destaque de uma carteira (arraste ou teclado): verde se livre; vermelho com X se ocupada,
/// para a recusa não depender só da cor.
fn destacar(pintor: &egui::Painter, carteira: Rect, d: Destaque) {
    let cor = if d.livre {
        tema::ALVO_LIVRE
    } else {
        tema::ALVO_OCUPADO
    };
    pintor.rect_filled(carteira, 4.0, cor.gamma_multiply(0.35));
    pintor.rect_stroke(carteira, 4.0, Stroke::new(3.0, cor), StrokeKind::Inside);
    if !d.livre {
        let x = carteira.shrink(0.15 * carteira.width().min(carteira.height()));
        let traco = Stroke::new(3.0, cor);
        pintor.line_segment([x.left_top(), x.right_bottom()], traco);
        pintor.line_segment([x.right_top(), x.left_bottom()], traco);
    }
}

/// Um aluno: de pé (cabeça, camiseta com inicial, pernas e nome) ou sentado (só cabeça e ombros).
/// As proporções são relativas ao `rect`.
fn desenhar_aluno(pintor: &egui::Painter, rect: Rect, aluno: &Aluno, sentado: bool) {
    let (w, h) = (rect.width(), rect.height());
    let cx = rect.center().x;
    let contorno = Stroke::new(1.0, tema::CONTORNO);
    let camiseta = tema::cor_aluno(aluno);
    let inicial = |tronco: Rect| {
        let tamanho = (0.55 * tronco.height()).min(0.6 * tronco.width()).max(8.0);
        pintor.text(
            tronco.center(),
            Align2::CENTER_CENTER,
            aluno.inicial(),
            FontId::proportional(tamanho),
            tema::TEXTO_CAMISETA,
        );
    };
    if sentado {
        let raio = (0.28 * h).min(0.3 * w);
        let cabeca = egui::pos2(cx, rect.top() + raio + 0.02 * h);
        pintor.circle_filled(cabeca, raio, tema::ALUNO_PELE);
        pintor.circle_stroke(cabeca, raio, contorno);
        let ombros = Rect::from_min_max(
            egui::pos2(rect.left(), rect.top() + 0.55 * h),
            rect.right_bottom(),
        );
        pintor.rect_filled(ombros, 0.3 * ombros.height(), camiseta);
        pintor.rect_stroke(ombros, 0.3 * ombros.height(), contorno, StrokeKind::Inside);
        inicial(ombros);
        return;
    }
    // Pernas.
    for lado in [-1.0_f32, 1.0] {
        let perna = Rect::from_center_size(
            egui::pos2(cx + lado * 0.15 * w, rect.top() + 0.66 * h),
            egui::vec2(0.24 * w, 0.26 * h),
        );
        pintor.rect_filled(perna, 2.0, tema::ALUNO_CALCA);
    }
    // Tronco com a inicial.
    let tronco = Rect::from_min_max(
        egui::pos2(cx - 0.4 * w, rect.top() + 0.22 * h),
        egui::pos2(cx + 0.4 * w, rect.top() + 0.55 * h),
    );
    pintor.rect_filled(tronco, 0.15 * w, camiseta);
    pintor.rect_stroke(tronco, 0.15 * w, contorno, StrokeKind::Inside);
    inicial(tronco);
    // Cabeça.
    let cabeca = egui::pos2(cx, rect.top() + 0.11 * h);
    pintor.circle_filled(cabeca, 0.1 * h, tema::ALUNO_PELE);
    pintor.circle_stroke(cabeca, 0.1 * h, contorno);
    // Nome.
    pintor.text(
        egui::pos2(cx, rect.top() + 0.92 * h),
        Align2::CENTER_CENTER,
        alunos::rotulo_curto(&aluno.nome),
        FontId::proportional(tema::tamanho_nome(h)),
        tema::NOME_ALUNO,
    );
}

fn desenhar_fundo(ui: &egui::Ui, l: &LayoutSala, origem: Pos2) {
    let pintor = ui.painter();
    pintor.rect_filled(para_rect(origem, &l.frente), 0.0, tema::PAREDE);
    pintor.rect_filled(para_rect(origem, &l.piso), 0.0, tema::PISO);
    pintor.line_segment(
        [
            origem + egui::vec2(l.piso.x, l.piso.y),
            origem + egui::vec2(l.piso.direita(), l.piso.y),
        ],
        Stroke::new(2.0, tema::CONTORNO),
    );
}

fn desenhar_lousa(ui: &egui::Ui, l: &LayoutSala, origem: Pos2) {
    let pintor = ui.painter();
    let moldura = para_rect(origem, &l.lousa);
    let quadro = para_rect(origem, &l.quadro);
    pintor.rect_filled(moldura, 0.04 * moldura.height(), tema::MOLDURA);
    pintor.rect_filled(quadro, 0.02 * moldura.height(), tema::LOUSA);
    // Bandeja de giz na base do quadro.
    let bandeja = Rect::from_min_max(
        egui::pos2(
            quadro.left() + 0.1 * quadro.width(),
            quadro.bottom() - 0.02 * quadro.height(),
        ),
        egui::pos2(quadro.left() + 0.4 * quadro.width(), quadro.bottom()),
    );
    pintor.rect_filled(bandeja, 1.0, tema::GIZ);
}

fn desenhar_professor(ui: &egui::Ui, l: &LayoutSala, origem: Pos2) {
    let pintor = ui.painter();
    let p = para_rect(origem, &l.professor);
    let (w, h) = (p.width(), p.height());
    let cx = p.center().x;
    let contorno = Stroke::new(1.0, tema::CONTORNO);

    // Pernas.
    for lado in [-1.0_f32, 1.0] {
        let perna = Rect::from_center_size(
            egui::pos2(cx + lado * 0.15 * w, p.top() + 0.8 * h),
            egui::vec2(0.24 * w, 0.4 * h),
        );
        pintor.rect_filled(perna, 2.0, tema::PROFESSOR_CALCA);
    }
    // Tronco.
    let tronco = Rect::from_min_max(
        egui::pos2(cx - 0.3 * w, p.top() + 0.24 * h),
        egui::pos2(cx + 0.3 * w, p.top() + 0.62 * h),
    );
    pintor.rect_filled(tronco, 0.1 * w, tema::PROFESSOR_ROUPA);
    // Braço estendido para a lousa, com o apontador tocando a borda direita dela.
    let ombro = egui::pos2(tronco.left(), p.top() + 0.30 * h);
    let mao = egui::pos2(
        p.left() - 0.5 * (p.left() - origem.x - l.lousa.direita()),
        p.top() + 0.36 * h,
    );
    let ponta = egui::pos2(origem.x + l.lousa.direita(), mao.y);
    pintor.line_segment([ombro, mao], Stroke::new(0.1 * w, tema::PROFESSOR_ROUPA));
    pintor.line_segment([mao, ponta], Stroke::new(2.0, tema::CONTORNO));
    pintor.circle_filled(mao, 0.06 * w, tema::PROFESSOR_PELE);
    // Braço relaxado.
    pintor.line_segment(
        [
            egui::pos2(tronco.right(), p.top() + 0.30 * h),
            egui::pos2(tronco.right() + 0.04 * w, p.top() + 0.56 * h),
        ],
        Stroke::new(0.1 * w, tema::PROFESSOR_ROUPA),
    );
    // Cabeça.
    let cabeca = egui::pos2(cx, p.top() + 0.12 * h);
    pintor.circle_filled(cabeca, 0.1 * h, tema::PROFESSOR_PELE);
    pintor.circle_stroke(cabeca, 0.1 * h, contorno);
}

fn desenhar_carteira(ui: &egui::Ui, c: &Carteira, origem: Pos2) {
    let pintor = ui.painter();
    let mesa = para_rect(origem, &c.mesa);
    let cadeira = para_rect(origem, &c.cadeira);
    let contorno = Stroke::new(1.0, tema::CONTORNO);

    // Cadeira atrás da mesa: assento e, do lado de trás, o encosto.
    pintor.rect_filled(cadeira, 0.15 * cadeira.height(), tema::CADEIRA);
    pintor.rect_stroke(
        cadeira,
        0.15 * cadeira.height(),
        contorno,
        StrokeKind::Inside,
    );
    pintor.line_segment(
        [cadeira.left_bottom(), cadeira.right_bottom()],
        Stroke::new(0.25 * cadeira.height(), tema::CONTORNO),
    );
    // Mesa e número.
    pintor.rect_filled(mesa, 0.12 * mesa.height(), tema::MESA);
    pintor.rect_stroke(mesa, 0.12 * mesa.height(), contorno, StrokeKind::Inside);
    pintor.text(
        mesa.center(),
        Align2::CENTER_CENTER,
        c.id.0,
        FontId::proportional((0.5 * mesa.height()).max(9.0)),
        tema::NUMERO_CARTEIRA,
    );
}

/// Roda `conteudo` num `ui` limitado a `rect`, alinhado na horizontal por `alinhamento` e cortado nas bordas dele.
fn escrever_em(
    ui: &mut egui::Ui,
    rect: Rect,
    alinhamento: Align,
    conteudo: impl FnOnce(&mut egui::Ui),
) {
    let construtor = egui::UiBuilder::new()
        .max_rect(rect)
        .layout(egui::Layout::top_down(alinhamento));
    ui.scope_builder(construtor, |ui| {
        ui.set_clip_rect(rect);
        conteudo(ui);
    });
}

/// Uma linha da lousa ociosa, já com a fonte que cabe.
struct LinhaDaLousa {
    texto: String,
    tamanho: f32,
    forte: bool,
    cor: Color32,
    espaco_antes: f32,
}

impl LinhaDaLousa {
    /// O texto da linha em linhas de `largura`: o que se mede ([`fonte_que_cabe`], altura da lousa) e o que se
    /// desenha ([`Self::linha`]) saem da mesma conta ([`tema::texto_ajustado`]).
    fn job(&self, largura: f32) -> egui::text::LayoutJob {
        tema::texto_ajustado(&self.texto, self.tamanho, self.forte, self.cor, largura)
    }

    /// A linha para desenhar num `Label`, com a mesma fonte de [`Self::job`].
    fn linha(&self) -> RichText {
        tema::linha_ajustada(&self.texto, self.tamanho, self.forte, self.cor)
    }
}

/// As linhas da lousa ociosa: o nome, o subtítulo, as provas-alvo (uma linha cada: a fonte encolhe em vez de deixar
/// uma palavra órfã embaixo), o convite para começar (o texto da aba Trilha, até duas linhas) e a versão. Os tamanhos
/// partem dos da lousa e encolhem juntos (até o mínimo do quadro) até tudo caber na altura; se nem assim cabe, saem a versão e,
/// por fim, as provas (o convite fica sempre).
fn linhas_da_identidade(ui: &egui::Ui, quadro: Rect) -> Vec<LinhaDaLousa> {
    let titulo = tema::tamanho_titulo(quadro.height());
    let texto = tema::tamanho_texto(quadro.height());
    let largura = quadro.width();
    let altura = quadro.height();
    let minimo = tema::QUADRO_FONTE_MINIMA;
    let montar = |escala: f32, com_versao: bool, com_provas: bool| {
        let uma_linha = |s: &str, maximo: f32, forte: bool, cor: Color32, espaco_antes: f32| {
            let linhas = if forte { 2 } else { 1 };
            let maximo = (maximo * escala).max(minimo);
            LinhaDaLousa {
                texto: s.to_owned(),
                tamanho: fonte_que_cabe(ui, s, largura, altura, linhas, forte, maximo, minimo),
                forte,
                cor,
                espaco_antes,
            }
        };
        let mut v = vec![LinhaDaLousa {
            texto: identidade::NOME_APP.to_owned(),
            tamanho: (titulo * escala).max(minimo),
            forte: true,
            cor: tema::GIZ,
            espaco_antes: 0.0,
        }];
        v.push(uma_linha(
            identidade::SUBTITULO,
            texto,
            false,
            tema::GIZ,
            0.0,
        ));
        if com_provas {
            for prova in identidade::PROVAS_ALVO {
                v.push(uma_linha(&prova.rotulo(), texto, false, tema::GIZ, 0.0));
            }
        }
        v.push(uma_linha(
            trilha::COMO_COMECAR,
            texto,
            true,
            tema::TITULO_REGIAO,
            0.03 * altura,
        ));
        if com_versao {
            v.push(uma_linha(
                &identidade::rotulo_versao(),
                0.8 * texto,
                false,
                tema::GIZ,
                0.0,
            ));
        }
        v
    };
    let altura_de = |linhas: &[LinhaDaLousa]| {
        linhas
            .iter()
            .map(|l| l.espaco_antes + ui.painter().layout_job(l.job(largura)).size().y)
            .sum::<f32>()
    };
    // Sobra a folga de cima (0,03 da altura) e a de baixo.
    let cabe = |linhas: &[LinhaDaLousa]| altura_de(linhas) <= 0.94 * altura;
    for passo in 0..=10 {
        let linhas = montar(1.0 - 0.05 * passo as f32, true, true);
        if cabe(&linhas) {
            return linhas;
        }
    }
    let sem_versao = montar(0.5, false, true);
    if cabe(&sem_versao) {
        return sem_versao;
    }
    montar(0.5, false, false)
}

/// Texto da lousa (identidade, contagem ou saudação), centralizado no quadro e cortado nas bordas dele.
fn escrever_na_lousa(ui: &mut egui::Ui, quadro: Rect, conteudo: &ConteudoLousa) {
    let titulo = tema::tamanho_titulo(quadro.height());
    let texto = tema::tamanho_texto(quadro.height());
    let giz = |s: &str, tamanho: f32, forte: bool| {
        RichText::new(s)
            .font(tema::fonte(tamanho, forte))
            .color(tema::GIZ)
    };
    escrever_em(ui, quadro, Align::Center, |ui| {
        ui.add_space(0.03 * quadro.height());
        match conteudo {
            ConteudoLousa::Identidade => {
                ui.spacing_mut().item_spacing.y = 0.0;
                for linha in linhas_da_identidade(ui, quadro) {
                    ui.add_space(linha.espaco_antes);
                    texto_fixo(ui, linha.linha());
                }
            }
            ConteudoLousa::Contagem { chamada, numero } => {
                texto_fixo(ui, giz(chamada, texto, false));
                let grande = tema::tamanho_contagem(quadro.height());
                texto_fixo(ui, giz(&numero.to_string(), grande, true));
            }
            ConteudoLousa::Inicio { saudacao, convite } => {
                texto_fixo(ui, giz(saudacao, titulo, true));
                texto_fixo(ui, giz(convite, texto, false));
            }
        }
    });
}

/// O rótulo cabe, sem cortar, no botão `r` (na fonte que o app dá a um botão dessa altura), na tela `tela`.
#[cfg(test)]
pub(crate) fn assert_cabe_no_botao(
    ctx: &egui::Context,
    tela: (f32, f32),
    rotulo: &str,
    r: &Retangulo,
) {
    let padding = 2.0 * tema::estilo().spacing.button_padding.x;
    let fonte = FontId::proportional(tema::tamanho_botao(r.altura));
    let largura = ctx
        .fonts_mut(|f| f.layout_no_wrap(rotulo.to_string(), fonte, Color32::PLACEHOLDER))
        .size()
        .x;
    assert!(
        largura + padding <= r.largura,
        "{}x{}: \"{rotulo}\" tem {largura} + {padding} e o botão {}",
        tela.0,
        tela.1,
        r.largura
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    use olimpic_core::alunos::{IdAluno, alunos_padrao};
    use olimpic_core::catalogo;
    use olimpic_core::motor::{Comando, Regencia};
    use olimpic_core::sala::IdCarteira;
    use olimpic_core::sessao::EventoSessao;

    /// O `#rrggbb` de uma cor do tema.
    fn hex(cor: Color32) -> String {
        format!("#{:02x}{:02x}{:02x}", cor.r(), cor.g(), cor.b())
    }

    /// A página de carregamento usa a parede e a tinta do tema (sem isso, aparece um clarão branco antes da sala):
    /// mudar a cor no tema sem mudar o HTML quebra este teste.
    #[test]
    fn index_html_usa_as_cores_do_tema() {
        let html = include_str!("../index.html").to_lowercase();
        for (nome, cor) in [("PAREDE", tema::PAREDE), ("TINTA", tema::TINTA)] {
            assert!(
                html.contains(&hex(cor)),
                "index.html não tem {} ({nome})",
                hex(cor)
            );
        }
    }

    /// Os rótulos que cada botão da faixa pode ter, por posição na grade (pausa, velocidade e voz mudam o rótulo).
    fn rotulos_possiveis() -> Vec<Vec<String>> {
        let mut regencia = Regencia::nova(catalogo::aula_em_uso());
        let aluno = IdAluno(1);
        let carteira = IdCarteira(1);
        regencia.reagir(
            &[EventoSessao::AulaIniciada { aluno, carteira }],
            0.0,
            &alunos_padrao(),
        );
        let mut por_botao: Vec<Vec<String>> = vec![Vec::new(); sala::BOTOES_AULA];
        let mut anotar = |regencia: &Regencia| {
            for (lista, botao) in por_botao.iter_mut().zip(regencia.botoes()) {
                if !lista.contains(&botao.rotulo) {
                    lista.push(botao.rotulo);
                }
            }
        };
        for _ in 0..4 {
            for _ in 0..2 {
                anotar(&regencia);
                regencia.executar(Comando::AlternarPausa, 0.0);
                anotar(&regencia);
                regencia.executar(Comando::AlternarVoz, 0.0);
            }
            regencia.executar(Comando::ProximaVelocidade, 0.0);
        }
        por_botao
    }

    /// O rótulo do botão do caderno, com até 99 erros ativos ou aberto, cabe em duas linhas na largura e na altura do
    /// `botao_caderno`, na fonte que o app usa, nas telas de referência e na menor tela.
    #[test]
    fn rotulo_do_caderno_cabe_em_duas_linhas() {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        let estilo = tema::estilo().spacing.button_padding;
        // Fechado (com 99 erros ativos, o pior caso) e aberto: os dois rótulos que o core dá ao botão.
        let fechado = format!("{} (99)", olimpic_core::caderno::TITULO_CADERNO);
        let rotulos = vec![
            fechado,
            olimpic_core::motor::ROTULO_FECHAR_CADERNO.to_string(),
        ];
        for (w, h) in sala::telas_testadas() {
            let l = sala::layout_sala(w, h);
            let fonte = FontId::proportional(tamanho_do_botao_do_caderno(&l));
            for rotulo in &rotulos {
                let galley = ctx.fonts_mut(|f| {
                    f.layout(
                        rotulo.clone(),
                        fonte.clone(),
                        Color32::PLACEHOLDER,
                        l.botao_caderno.largura - 2.0 * estilo.x,
                    )
                });
                assert!(
                    galley.rows.len() <= 2,
                    "{w}x{h}: \"{rotulo}\" ocupa {} linhas",
                    galley.rows.len()
                );
                assert!(
                    galley.size().y + 2.0 * estilo.y <= l.botao_caderno.altura,
                    "{w}x{h}: \"{rotulo}\" tem {} de altura e o botão {}",
                    galley.size().y + 2.0 * estilo.y,
                    l.botao_caderno.altura
                );
            }
        }
    }

    /// Todo texto que a legenda de cada aula de `aulas/` pode mostrar (falas, reações dos erros previstos, "Isso mesmo! ..." de cada
    /// pergunta e a fala do erro emergente) cabe, na fonte mínima da faixa, nas linhas e na altura da legenda, nas telas de
    /// referência. Na menor tela (legenda de 3 linhas) isso vale para tudo, menos para o "Isso mesmo! ..." de cada
    /// pergunta: a explicação dele aparece inteira no painel (o acerto encerra a pergunta e o painel mostra a explicação),
    /// então a legenda pode cortá-la ali. Se não coubesse, o app diminuiria a fonte abaixo do mínimo ou cortaria o texto.
    #[test]
    fn textos_da_legenda_das_aulas_cabem() {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        let aulas = olimpic_core::aula::aulas_da_pasta(std::path::Path::new(
            olimpic_core::catalogo::PASTA_AULAS,
        ))
        .unwrap_or_else(|e| panic!("{e}"));
        let arquivos = olimpic_core::aula::jsons_da_pasta(std::path::Path::new(
            olimpic_core::catalogo::PASTA_AULAS,
        ))
        .expect("pasta de aulas");
        assert_eq!(aulas.len(), arquivos.len());
        assert!(!aulas.is_empty());
        for (_, aula) in &aulas {
            let id = &aula.aula().id;
            let textos = olimpic_core::motor::textos_da_legenda(aula.aula());
            assert!(textos.len() > 40, "{id}: poucos textos: {}", textos.len());
            let acertos: std::collections::HashSet<String> = aula
                .aula()
                .perguntas()
                .map(|(.., p)| olimpic_core::motor::fala_acerto(p))
                .collect();
            for (w, h) in sala::telas_testadas() {
                let l = sala::layout_sala(w, h);
                let largura = l.legenda.largura - 2.0 * RECUO_FAIXA.x;
                let altura = l.legenda.altura - 2.0 * RECUO_FAIXA.y;
                let menor_tela = (w, h) == (sala::LARGURA_MINIMA, sala::ALTURA_MINIMA);
                for texto in &textos {
                    if menor_tela && acertos.contains(texto) {
                        continue;
                    }
                    let galley = ctx.fonts_mut(|f| {
                        f.layout_job(tema::texto_ajustado(
                            texto,
                            tema::FONTE_MINIMA_FAIXA,
                            false,
                            Color32::PLACEHOLDER,
                            largura,
                        ))
                    });
                    assert!(
                        galley.rows.len() <= usize::from(l.legenda_linhas),
                        "{id} {w}x{h}: \"{texto}\" ocupa {} linhas (cabem {})",
                        galley.rows.len(),
                        l.legenda_linhas
                    );
                    assert!(
                        galley.size().y <= altura,
                        "{id} {w}x{h}: \"{texto}\" tem {} de altura e a legenda {altura}",
                        galley.size().y
                    );
                }
            }
        }
    }

    /// Nas telas de referência e na menor tela, o rótulo mais largo de cada botão cabe na largura do botão (menos o
    /// espaço interno), na fonte que o app usa: nenhum rótulo é cortado pelo `Truncate`.
    #[test]
    fn rotulos_dos_botoes_cabem_sem_truncar() {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        let rotulos = rotulos_possiveis();
        assert!(rotulos.iter().all(|r| !r.is_empty()));
        assert!(rotulos[1].len() >= 2 && rotulos[3].len() >= 4 && rotulos[5].len() >= 2);
        for (w, h) in sala::telas_testadas() {
            let l = sala::layout_sala(w, h);
            for (r, lista) in l.botoes_aula.iter().zip(&rotulos) {
                for rotulo in lista {
                    assert_cabe_no_botao(&ctx, (w, h), rotulo, r);
                }
            }
        }
    }

    /// O botão de entrada das provas (a 1ª linha da grade, sem aula) também não corta o rótulo.
    #[test]
    fn rotulo_do_botao_de_provas_cabe_sem_truncar() {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        for (w, h) in sala::telas_testadas() {
            let l = sala::layout_sala(w, h);
            assert_cabe_no_botao(
                &ctx,
                (w, h),
                olimpic_core::prova::visao::ROTULO_PROVAS,
                &l.botao_provas(),
            );
        }
    }

    /// O botão de entrada da trilha de estudo (a 2ª linha da grade, sem aula) também não corta o rótulo.
    #[test]
    fn rotulo_do_botao_de_estudo_cabe_sem_truncar() {
        let ctx = egui::Context::default();
        crate::tema::instalar(&ctx);
        for (w, h) in sala::telas_testadas() {
            let l = sala::layout_sala(w, h);
            assert_cabe_no_botao(
                &ctx,
                (w, h),
                olimpic_core::trilha::tela::ROTULO_ESTUDO,
                &l.botao_estudo(),
            );
        }
    }
}
