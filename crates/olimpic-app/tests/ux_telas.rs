//! As telas próprias da revisão de UX (onda 2b), em egui_kittest (sem GPU): o cabeçalho único com as saídas à direita,
//! a trilha com a barra, a prontidão e a turma em cartões. As telas vêm da vitrine (`olimpic_app::vitrine`).

use eframe::egui::{Key, Rect, Role, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_app::vitrine::{TelaDaVitrine, montar};
use olimpic_core::identidade::PROVAS_ALVO;
use olimpic_core::prova::visao::{
    ROTULO_ENTREGAR, ROTULO_FOLHA_DE_PROVA, ROTULO_PAUSAR, ROTULO_VOLTAR_SALA,
};
use olimpic_core::trilha::tela::{ROTULO_FOLHA_DE_ESTUDO, ROTULO_SALA_DE_ESTUDO};

mod comum;
use comum::*;

/// A tela da vitrine em `largura` x `altura`, com o relógio no instante do roteiro.
fn tela(tela: TelaDaVitrine, largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let (estado, t) = montar(tela);
    let mut h = cena(largura, altura);
    *h.state_mut() = estado;
    no_instante(&mut h, t);
    h
}

/// Os nós `Role::Group` de uma tela de estudo que são cartões (a área e a folha, que também são grupos, ficam de fora).
/// O que rola para fora da folha continua na lista: só o rótulo decide.
fn cartoes_do_estudo(h: &Harness<'_, EstadoCena>) -> Vec<(String, Rect)> {
    h.query_all_by_role(Role::Group)
        .map(|g| {
            (
                g.accesskit_node().label().unwrap_or_default().to_string(),
                g.rect(),
            )
        })
        .filter(|(rotulo, _)| rotulo != ROTULO_SALA_DE_ESTUDO && rotulo != ROTULO_FOLHA_DE_ESTUDO)
        .collect()
}

fn indicadores_de_progresso(h: &Harness<'_, EstadoCena>) -> Vec<String> {
    h.query_all_by_role(Role::ProgressIndicator)
        .map(|n| n.accesskit_node().label().unwrap_or_default().to_string())
        .collect()
}

/// Em cada tela própria, "Voltar à sala" fica na linha do título (cruza na vertical o 1º texto da folha, o título) e na
/// ponta direita da folha (a borda direita a no máximo 24 px da borda da folha). Antes, ele ficava abaixo do título.
#[test]
fn saidas_na_linha_do_titulo() {
    let telas = [
        (TelaDaVitrine::ProvaEscolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::ProvaCapa, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::TreinoCapa, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::Historico, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::ProvaFolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::DiscursivaFolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::DiscursivaCorrecao, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::ProvaResultado, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::EstudoTrilha, ROTULO_FOLHA_DE_ESTUDO),
        (TelaDaVitrine::EstudoRevisao, ROTULO_FOLHA_DE_ESTUDO),
        (TelaDaVitrine::EstudoProntidao, ROTULO_FOLHA_DE_ESTUDO),
        (TelaDaVitrine::EstudoTurma, ROTULO_FOLHA_DE_ESTUDO),
    ];
    for (qual, rotulo_da_folha) in telas {
        let h = tela(qual, 1280.0, 720.0);
        let folha = retangulo(&h, rotulo_da_folha);
        let voltar = h
            .get_by_role_and_label(Role::Button, ROTULO_VOLTAR_SALA)
            .rect();
        // O título é o texto mais alto da folha (o 1º a ser desenhado), com o "Voltar" fora da conta.
        let titulo = h
            .query_all_by_role(Role::Label)
            .map(|n| n.rect())
            .filter(|r| folha.contains_rect(*r))
            .min_by(|a, b| {
                a.min
                    .y
                    .total_cmp(&b.min.y)
                    .then(a.min.x.total_cmp(&b.min.x))
            })
            .unwrap_or_else(|| panic!("{}: sem texto na folha", qual.id()));
        assert!(
            voltar.min.y < titulo.max.y && voltar.max.y > titulo.min.y,
            "{}: \"Voltar à sala\" ({voltar:?}) não cruza o título ({titulo:?}) na vertical",
            qual.id()
        );
        assert!(
            voltar.min.x > titulo.min.x,
            "{}: \"Voltar à sala\" deve ficar à direita do título",
            qual.id()
        );
        assert!(
            folha.max.x - voltar.max.x <= 24.0,
            "{}: \"Voltar à sala\" termina a {} px da borda direita da folha",
            qual.id(),
            folha.max.x - voltar.max.x
        );
    }
}

/// A trilha abre com uma barra de progresso rotulada com o resumo do core.
#[test]
fn trilha_tem_barra_com_o_resumo() {
    let h = tela(TelaDaVitrine::EstudoTrilha, 1280.0, 720.0);
    let barras = indicadores_de_progresso(&h);
    assert_eq!(barras.len(), 1, "uma barra na trilha: {barras:?}");
    assert!(
        barras[0].starts_with("Tópicos dominados: ") && barras[0].contains(" · Aulas dominadas: "),
        "a barra diz o resumo da trilha, não {:?}",
        barras[0]
    );
}

/// A prontidão tem um cartão e uma barra de cobertura por prova-alvo.
#[test]
fn prontidao_tem_um_cartao_e_uma_barra_por_prova() {
    let h = tela(TelaDaVitrine::EstudoProntidao, 1280.0, 720.0);
    let titulos: Vec<String> = cartoes_do_estudo(&h).into_iter().map(|(t, _)| t).collect();
    let esperados: Vec<String> = PROVAS_ALVO.iter().map(|p| p.rotulo()).collect();
    assert_eq!(titulos, esperados, "um cartão por prova, na ordem");
    let barras = indicadores_de_progresso(&h);
    assert_eq!(barras.len(), 4, "uma barra por prova: {barras:?}");
    assert!(
        barras.iter().all(|b| b.starts_with("Domínio:")),
        "{barras:?}"
    );
}

/// A turma tem um cartão e uma barra de progresso por aluno.
#[test]
fn turma_em_cartoes() {
    let h = tela(TelaDaVitrine::EstudoTurma, 1280.0, 720.0);
    let cartoes = cartoes_do_estudo(&h);
    assert_eq!(cartoes.len(), 3, "um cartão por aluno: {cartoes:?}");
    let barras = indicadores_de_progresso(&h);
    assert_eq!(barras.len(), 3, "uma barra por aluno: {barras:?}");
    // Cada barra está dentro de um cartão (e cada cartão tem uma).
    for (nome, r) in &cartoes {
        let dentro = h
            .query_all_by_role(Role::ProgressIndicator)
            .filter(|b| r.contains_rect(b.rect()))
            .count();
        assert_eq!(dentro, 1, "o cartão de {nome} tem uma barra");
    }
}

/// O título da tela é o texto mais alto da folha (o 1º a ser desenhado).
fn titulo_da_folha(h: &Harness<'_, EstadoCena>, folha: Rect) -> Rect {
    h.query_all_by_role(Role::Label)
        .map(|n| n.rect())
        .filter(|r| folha.contains_rect(*r))
        .min_by(|a, b| {
            a.min
                .y
                .total_cmp(&b.min.y)
                .then(a.min.x.total_cmp(&b.min.x))
        })
        .expect("a folha tem texto")
}

/// Na menor tela (320 x 360) os botões de saída quebram em linhas e o título continua legível: tem pelo menos 30% da
/// largura da folha (antes, uma letra por linha) e "Voltar à sala" fica dentro da folha.
#[test]
fn titulo_legivel_na_menor_tela() {
    let telas = [
        (TelaDaVitrine::ProvaFolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::DiscursivaCorrecao, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::EstudoTrilha, ROTULO_FOLHA_DE_ESTUDO),
    ];
    for (qual, rotulo_da_folha) in telas {
        let h = tela(qual, 320.0, 360.0);
        let folha = retangulo(&h, rotulo_da_folha);
        let titulo = titulo_da_folha(&h, folha);
        assert!(
            titulo.width() >= 0.3 * folha.width(),
            "{}: o título tem {} px de uma folha de {} px",
            qual.id(),
            titulo.width(),
            folha.width()
        );
        let voltar = h
            .get_by_role_and_label(Role::Button, ROTULO_VOLTAR_SALA)
            .rect();
        assert!(
            folha.contains_rect(voltar),
            "{}: \"Voltar à sala\" ({voltar:?}) fora da folha ({folha:?})",
            qual.id()
        );
    }
}

/// O Tab segue a ordem visual do cabeçalho da folha (esquerda para a direita): Pausar, Entregar e, por último, "Voltar
/// à sala", na ponta direita. Antes, os botões eram criados da direita para a esquerda e o Tab ia ao contrário.
#[test]
fn tab_segue_a_ordem_visual_do_cabecalho() {
    let mut h = tela(TelaDaVitrine::ProvaFolha, 1280.0, 720.0);
    let esperados = [ROTULO_PAUSAR, ROTULO_ENTREGAR, ROTULO_VOLTAR_SALA];
    let x = |h: &Harness<'_, EstadoCena>, r: &str| h.get_by_label(r).rect().min.x;
    assert!(x(&h, esperados[0]) < x(&h, esperados[1]) && x(&h, esperados[1]) < x(&h, esperados[2]));
    for rotulo in esperados {
        h.key_press(Key::Tab);
        h.run();
        assert!(
            h.get_by_label(rotulo).is_focused(),
            "o Tab deveria estar em {rotulo:?}"
        );
    }
}

/// Os círculos do quadro, abrindo os grupos de formas.
fn circulos(h: &Harness<'_, EstadoCena>) -> Vec<eframe::egui::Pos2> {
    fn abrir(forma: &Shape, destino: &mut Vec<eframe::egui::Pos2>) {
        match forma {
            Shape::Vec(filhas) => filhas.iter().for_each(|f| abrir(f, destino)),
            Shape::Circle(c) => destino.push(c.center),
            _ => {}
        }
    }
    let mut centros = Vec::new();
    for recortada in &h.output().shapes {
        abrir(&recortada.shape, &mut centros);
    }
    centros
}

/// Cada selo da trilha fica no meio (na vertical) do botão da aula da sua linha, quer o botão tenha uma linha de texto
/// (1280 x 720), quer quebre em duas (720 x 1280: o botão fica mais alto que o alvo e o selo acompanha o meio dele).
#[test]
fn selo_da_trilha_centrado_no_botao() {
    for (largura, altura) in [(1280.0, 720.0), (720.0, 1280.0)] {
        let h = tela(TelaDaVitrine::EstudoTrilha, largura, altura);
        let centros = circulos(&h);
        assert!(centros.len() >= 3, "selos na trilha: {centros:?}");
        let botoes: Vec<Rect> = h
            .query_all_by_role(Role::Button)
            .map(|b| b.rect())
            .collect();
        for centro in centros {
            let botao = botoes
                .iter()
                .find(|b| b.min.y <= centro.y && centro.y <= b.max.y && b.min.x > centro.x)
                .unwrap_or_else(|| panic!("selo em {centro:?} sem botão na linha"));
            assert!(
                (botao.center().y - centro.y).abs() < 1.0,
                "{largura}x{altura}: o selo ({}) deveria estar no meio do botão ({})",
                centro.y,
                botao.center().y
            );
        }
    }
}
