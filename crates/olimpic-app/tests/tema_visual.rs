//! O tema nas telas (egui_kittest, sem GPU): os controles têm o alvo mínimo, 44 px em folha de 600 px ou mais e 24 px
//! na menor tela. As telas vêm da vitrine (`olimpic_app::vitrine`).

use eframe::egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_app::vitrine::{TelaDaVitrine, montar};
use olimpic_core::prova::visao::ROTULO_FOLHA_DE_PROVA;
use olimpic_core::trilha::tela::ROTULO_FOLHA_DE_ESTUDO;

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

/// A altura de cada botão dentro da folha (rótulo e altura).
fn botoes_da_folha(h: &Harness<'_, EstadoCena>, folha: &str) -> Vec<(String, f32, f32)> {
    let folha = retangulo(h, folha);
    h.query_all_by_role(Role::Button)
        .filter(|b| folha.contains_rect(b.rect()))
        .map(|b| {
            let nome = b.accesskit_node().label().unwrap_or_default().to_string();
            (nome, b.rect().width(), b.rect().height())
        })
        .collect()
}

fn telas_proprias() -> [(TelaDaVitrine, &'static str); 7] {
    [
        (TelaDaVitrine::ProvaEscolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::ProvaCapa, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::ProvaFolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::DiscursivaFolha, ROTULO_FOLHA_DE_PROVA),
        (TelaDaVitrine::EstudoTrilha, ROTULO_FOLHA_DE_ESTUDO),
        (TelaDaVitrine::EstudoTurma, ROTULO_FOLHA_DE_ESTUDO),
        (TelaDaVitrine::TurmaRemover, ROTULO_FOLHA_DE_ESTUDO),
    ]
}

/// Todo botão das telas próprias tem a altura do alvo: 44 px em 1280x720 e 24 px na menor tela. Sem os componentes
/// os botões têm a altura do texto (~26 px) e o teste falha em 1280x720.
#[test]
fn botoes_das_telas_proprias_tem_o_alvo() {
    for (alvo, (largura, altura)) in [(43.5, (1280.0, 720.0)), (23.5, (320.0, 360.0))] {
        for (qual, folha) in telas_proprias() {
            let h = tela(qual, largura, altura);
            let botoes = botoes_da_folha(&h, folha);
            assert!(!botoes.is_empty(), "{}: sem botões", qual.id());
            for (nome, _, h_botao) in botoes {
                assert!(
                    h_botao >= alvo,
                    "{} em {largura}x{altura}: \"{nome}\" tem {h_botao} de altura (mínimo {alvo})",
                    qual.id()
                );
            }
        }
    }
}

/// Os campos de texto da revisão numérica e do "Novo aluno" têm a altura do alvo.
#[test]
fn campos_tem_o_alvo() {
    for qual in [TelaDaVitrine::EstudoRevisao, TelaDaVitrine::EstudoTurma] {
        let h = tela(qual, 1280.0, 720.0);
        let campos: Vec<_> = h.query_all_by_role(Role::TextInput).collect();
        assert!(!campos.is_empty(), "{}: sem campo", qual.id());
        for c in campos {
            assert!(
                c.rect().height() >= 43.5,
                "{}: campo com {} de altura",
                qual.id(),
                c.rect().height()
            );
        }
    }
}

/// Os botões da grade de questões da folha (52 px de largura) têm a altura do alvo.
#[test]
fn celulas_da_grade_tem_o_alvo() {
    for qual in [TelaDaVitrine::ProvaFolha, TelaDaVitrine::DiscursivaFolha] {
        let h = tela(qual, 1280.0, 720.0);
        let celulas: Vec<_> = botoes_da_folha(&h, ROTULO_FOLHA_DE_PROVA)
            .into_iter()
            .filter(|(_, largura, _)| (largura - 52.0).abs() < 0.5)
            .collect();
        assert!(celulas.len() >= 3, "{}: {celulas:?}", qual.id());
        for (nome, _, altura) in celulas {
            assert!(altura >= 43.5, "{}: \"{nome}\" tem {altura}", qual.id());
        }
    }
}
