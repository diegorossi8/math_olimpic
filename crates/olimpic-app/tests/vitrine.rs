//! Testes da vitrine (egui_kittest, sem GPU): a lista de telas (`vitrine.txt`) e o enum batem, e cada roteiro leva a sala
//! ao estado em que a tela aparece, nos três tamanhos que o portão testa.

use eframe::egui::{self, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_app::vitrine::{Ancoras, TelaDaVitrine, ancoras, montar};
use olimpic_core::sessao::Fase;

mod comum;
use comum::*;

#[test]
fn vitrine_txt_e_o_enum_batem() {
    let do_arquivo = TelaDaVitrine::todas_do_arquivo();
    for id in &do_arquivo {
        assert!(
            TelaDaVitrine::de_id(id).is_some(),
            "a linha `{id}` de vitrine.txt não é uma tela"
        );
    }
    let do_enum: Vec<&str> = TelaDaVitrine::TODAS.iter().map(|t| t.id()).collect();
    assert_eq!(do_enum, do_arquivo, "vitrine.txt e TelaDaVitrine divergem");
    assert_eq!(do_arquivo.len(), 23);
}

/// Desenha a `tela` da vitrine em `largura` x `altura` (o relógio no instante do roteiro) e devolve o que a âncora
/// precisa: a cena e as âncoras da tela.
fn desenhar(
    tela: TelaDaVitrine,
    largura: f32,
    altura: f32,
) -> (Harness<'static, EstadoCena>, Ancoras) {
    let (estado, t) = montar(tela);
    let ancoras = ancoras(tela, &estado, t);
    // As fontes entram no 1º quadro: a sala vazia o gasta antes de a tela da vitrine (com "→") aparecer.
    let mut h = cena(largura, altura);
    *h.state_mut() = estado;
    no_instante(&mut h, t);
    (h, ancoras)
}

fn tem(h: &Harness<'_, EstadoCena>, texto: &str) -> bool {
    h.query_all_by_label_contains(texto).next().is_some()
}

#[test]
fn cada_tela_da_vitrine_desenha_as_ancoras() {
    for tela in TelaDaVitrine::TODAS {
        for (largura, altura) in [(1280.0, 720.0), (720.0, 1280.0), (320.0, 360.0)] {
            let (estado, _) = montar(tela);
            let contagem = matches!(estado.sessao().fase(), Fase::Contagem { .. });
            assert_eq!(
                contagem,
                tela == TelaDaVitrine::SalaContagem,
                "{}: a contagem só corre em sala-contagem",
                tela.id()
            );
            let (h, ancoras) = desenhar(tela, largura, altura);
            assert!(!ancoras.presentes.is_empty(), "{}: sem âncoras", tela.id());
            assert!(
                ancoras.reconhece(|t| tem(&h, t)),
                "{} em {largura}x{altura}: as âncoras {ancoras:?} não batem",
                tela.id()
            );
        }
    }
}

/// As âncoras de uma tela a distinguem das outras: nenhuma outra tela desenha todas elas (senão a âncora passaria
/// numa tela errada).
#[test]
fn as_ancoras_so_existem_na_propria_tela() {
    let telas: Vec<_> = TelaDaVitrine::TODAS
        .into_iter()
        .map(|tela| {
            let (h, ancoras) = desenhar(tela, 1280.0, 720.0);
            (tela, h, ancoras)
        })
        .collect();
    for (tela, _, ancoras) in &telas {
        for (outra, h, _) in &telas {
            if outra == tela {
                continue;
            }
            assert!(
                !ancoras.reconhece(|t| tem(h, t)),
                "{} também desenha as âncoras de {} ({ancoras:?})",
                outra.id(),
                tela.id()
            );
        }
    }
}

/// A opacidade (0 a 255) do texto `trecho` de um Modal mostrado com o relógio parado em `t`, como no modo vitrine, no
/// 3º quadro (o Modal entra no 1º). `predicted_dt` é o padrão da egui (1/60 s), o do navegador.
fn alfa_do_modal_no_relogio_parado(sem_animacao: bool) -> u8 {
    let ctx = egui::Context::default();
    if sem_animacao {
        olimpic_app::vitrine::sem_animacao(&ctx);
    }
    let mut alfa = None;
    for _ in 0..3 {
        let entrada = egui::RawInput {
            time: Some(1605.0),
            ..Default::default()
        };
        let mut saida = ctx.run_ui(entrada, |ui| {
            egui::Modal::new(egui::Id::unique("m")).show(ui.ctx(), |ui| {
                ui.label(egui::RichText::new("Voltar à prova").color(egui::Color32::WHITE));
            });
        });
        saida.textures_delta.clear();
        alfa = saida
            .shapes
            .iter()
            .find_map(|s| alfa_do_texto(&s.shape, "Voltar à prova"));
    }
    alfa.expect("o Modal desenhou o texto")
}

fn alfa_do_texto(forma: &Shape, trecho: &str) -> Option<u8> {
    match forma {
        Shape::Text(t) if t.galley.text().contains(trecho) => {
            // O texto tem cor própria (branco): a opacidade do Modal multiplica a do galley.
            t.galley
                .rows
                .iter()
                .flat_map(|r| r.row.visuals.mesh.vertices.iter())
                .map(|v| v.color.a())
                .max()
        }
        Shape::Vec(v) => v.iter().find_map(|f| alfa_do_texto(f, trecho)),
        _ => None,
    }
}

/// O Modal da confirmação da prova sai opaco no relógio parado: no modo vitrine a animação é desligada
/// (`sem_animacao`). Sem ela o fade-in do Modal congela quase transparente (era o que a captura mostrava).
#[test]
fn modal_sai_opaco_no_relogio_parado_so_sem_animacao() {
    assert_eq!(alfa_do_modal_no_relogio_parado(true), 255);
    assert!(
        alfa_do_modal_no_relogio_parado(false) < 128,
        "sem desligar a animação o Modal deveria estar no fade-in (o teste não discrimina)"
    );
}
