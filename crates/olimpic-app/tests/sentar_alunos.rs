//! Testes de tela de mover e sentar alunos (egui_kittest, sem GPU). Nomes e textos vêm do core.

use eframe::egui::{self, Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::{Destaque, EstadoCena};
use olimpic_core::alunos::alunos_padrao;
use olimpic_core::ocupacao::{Evento, Recusa, Situacao};
use olimpic_core::sala::{self, ROTULO_ESPERA};

mod comum;
use comum::*;

fn eventos(h: &mut Harness<'_, EstadoCena>) -> Vec<Evento> {
    h.state_mut().drenar_eventos()
}

#[test]
fn alunos_comecam_na_area_de_espera() {
    for (w, hh) in [(1280.0, 720.0), (720.0, 1280.0)] {
        let tela = cena(w, hh);
        let espera = retangulo(&tela, ROTULO_ESPERA);
        let rects: Vec<Rect> = alunos_padrao()
            .iter()
            .map(|a| aluno_rect(&tela, a.id))
            .collect();
        for (i, r) in rects.iter().enumerate() {
            assert!(
                espera.contains_rect(*r),
                "{w}x{hh}: {r:?} fora de {espera:?}"
            );
            for outro in &rects[i + 1..] {
                let area = r.intersect(*outro);
                assert!(area.width().max(0.0) * area.height().max(0.0) <= 0.5);
            }
        }
    }
}

#[test]
fn arrastar_ate_carteira_livre_senta() {
    let mut h = cena(1280.0, 720.0);
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, &c(7).rotulo()).center();
    arrastar(&mut h, de, para, |h| {
        assert_eq!(
            h.state().destaque(),
            Some(Destaque {
                carteira: c(7),
                livre: true
            })
        );
    });
    assert_eq!(situacao(&h, ANA), Some(Situacao::Sentado(c(7))));
    assert_eq!(
        eventos(&mut h),
        [Evento::Sentou {
            aluno: ANA,
            carteira: c(7)
        }]
    );
    assert!(retangulo(&h, &c(7).rotulo()).contains_rect(aluno_rect(&h, ANA)));
    assert_eq!(h.state().destaque(), None);
    let aviso = h.state().aviso().expect("há aviso").to_string();
    assert_eq!(
        aviso,
        h.state().ocupacao().descrever_evento(&Evento::Sentou {
            aluno: ANA,
            carteira: c(7)
        })
    );
    let _ = h.get_by_label(&aviso);
}

#[test]
fn arrastar_para_carteira_ocupada_recusa() {
    let mut h = cena_com(1280.0, 720.0, sentados(&[(BRUNO, 7)]));
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, &c(7).rotulo()).center();
    arrastar(&mut h, de, para, |h| {
        assert_eq!(
            h.state().destaque(),
            Some(Destaque {
                carteira: c(7),
                livre: false
            })
        );
    });
    assert_eq!(situacao(&h, ANA), Some(Situacao::EmPe));
    assert_eq!(situacao(&h, BRUNO), Some(Situacao::Sentado(c(7))));
    assert!(eventos(&mut h).is_empty());
    let esperado = h
        .state()
        .ocupacao()
        .descrever_recusa(&Recusa::CarteiraOcupada {
            carteira: c(7),
            por: BRUNO,
        });
    assert_eq!(h.state().aviso(), Some(esperado.as_str()));
}

#[test]
fn arrastar_sentado_para_fora_levanta() {
    let mut h = cena_com(1280.0, 720.0, sentados(&[(ANA, 7)]));
    let vaga_antes = {
        let outra = cena(1280.0, 720.0);
        aluno_rect(&outra, ANA)
    };
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, ROTULO_ESPERA).center();
    arrastar(&mut h, de, para, |_| {});
    assert_eq!(situacao(&h, ANA), Some(Situacao::EmPe));
    assert_eq!(
        eventos(&mut h),
        [Evento::Levantou {
            aluno: ANA,
            carteira: c(7)
        }]
    );
    let depois = aluno_rect(&h, ANA);
    assert!((depois.min - vaga_antes.min).length() < 0.5);
}

#[test]
fn soltar_fora_volta_para_a_vaga() {
    let mut h = cena(1280.0, 720.0);
    let antes = aluno_rect(&h, ANA);
    let para = retangulo(&h, sala::ROTULO_LOUSA).center();
    arrastar(&mut h, antes.center(), para, |_| {});
    assert_eq!(situacao(&h, ANA), Some(Situacao::EmPe));
    assert!(eventos(&mut h).is_empty());
    let depois = aluno_rect(&h, ANA);
    assert!((depois.min - antes.min).length() < 0.5);
    assert!((depois.max - antes.max).length() < 0.5);
}

#[test]
fn teclado_tab_enter_setas_enter_senta() {
    let mut h = cena(1280.0, 720.0);
    foco(&mut h, Key::Tab);
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
    foco(&mut h, Key::Enter);
    let escolha = h.state().escolha().expect("escolha ativa");
    assert_eq!((escolha.aluno, escolha.alvo), (ANA, c(1)));
    foco(&mut h, Key::ArrowRight);
    assert_eq!(h.state().escolha().map(|e| e.alvo), Some(c(2)));
    foco(&mut h, Key::ArrowDown);
    assert_eq!(h.state().escolha().map(|e| e.alvo), Some(c(8)));
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
    foco(&mut h, Key::Enter);
    assert_eq!(situacao(&h, ANA), Some(Situacao::Sentado(c(8))));
    assert_eq!(
        eventos(&mut h),
        [Evento::Sentou {
            aluno: ANA,
            carteira: c(8)
        }]
    );
    assert!(h.state().escolha().is_none());
    foco(&mut h, Key::Tab);
    assert!(h.get_by_label(&rotulo(&h, BRUNO)).is_focused());
}

#[test]
fn setas_voltam_a_mover_o_foco_depois_de_sentar() {
    let mut h = cena(1280.0, 720.0);
    foco(&mut h, Key::Tab);
    foco(&mut h, Key::Enter);
    foco(&mut h, Key::Enter);
    assert_eq!(situacao(&h, ANA), Some(Situacao::Sentado(c(1))));
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
    foco(&mut h, Key::ArrowDown);
    assert!(!h.get_by_label(&rotulo(&h, ANA)).is_focused());
    assert!(
        [BRUNO, CLARA]
            .iter()
            .any(|a| h.get_by_label(&rotulo(&h, *a)).is_focused())
    );
}

fn area_do_rect(a: Rect, b: Rect) -> f32 {
    let i = a.intersect(b);
    i.width().max(0.0) * i.height().max(0.0)
}

#[test]
fn aviso_cabe_na_faixa_e_nao_cobre_alunos_nem_carteiras() {
    for (w, hh) in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (720.0, 1280.0),
        (320.0, 360.0),
    ] {
        // Bruno na carteira 1: a escolha de Ana começa na 2 (livre); a seta para a esquerda a leva
        // à 1 (ocupada), que dá a frase mais longa.
        let mut h = cena_com(w, hh, sentados(&[(BRUNO, 1)]));
        foco(&mut h, Key::Tab);
        foco(&mut h, Key::Enter);
        for passo in 0..2 {
            if passo == 1 {
                foco(&mut h, Key::ArrowLeft);
            }
            let faixa = faixa_do_aviso(&h);
            let aviso = h.state().aviso().expect("há aviso").to_string();
            let texto = h.get_by_label(&aviso).rect();
            assert!(
                faixa.expand(0.5).contains_rect(texto),
                "{w}x{hh} passo {passo}: {texto:?} fora de {faixa:?}"
            );
            for aluno in [ANA, BRUNO, CLARA] {
                assert!(
                    area_do_rect(faixa, aluno_rect(&h, aluno)) <= 0.5,
                    "{w}x{hh}"
                );
            }
            for n in 1..=24 {
                assert!(
                    area_do_rect(faixa, retangulo(&h, &c(n).rotulo())) <= 0.5,
                    "{w}x{hh} carteira {n}"
                );
            }
        }
        let d = h.state().destaque().expect("há destaque");
        assert_eq!(d.carteira, c(1));
        assert!(!d.livre);
        assert!(h.state().aviso().is_some(), "{w}x{hh}: aviso presente");
    }
}

#[test]
fn teclado_recusa_e_esc_cancela() {
    let mut h = cena_com(1280.0, 720.0, sentados(&[(BRUNO, 1)]));
    foco(&mut h, Key::Tab);
    foco(&mut h, Key::Enter);
    assert_eq!(h.state().escolha().map(|e| e.alvo), Some(c(2)));
    foco(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().escolha().map(|e| e.alvo), Some(c(1)));
    assert_eq!(
        h.state().destaque(),
        Some(Destaque {
            carteira: c(1),
            livre: false
        })
    );
    foco(&mut h, Key::Enter);
    assert_eq!(situacao(&h, ANA), Some(Situacao::EmPe));
    assert!(eventos(&mut h).is_empty());
    let esperado = h
        .state()
        .ocupacao()
        .descrever_recusa(&Recusa::CarteiraOcupada {
            carteira: c(1),
            por: BRUNO,
        });
    assert_eq!(h.state().aviso(), Some(esperado.as_str()));
    assert!(h.state().escolha().is_some());
    foco(&mut h, Key::Escape);
    assert!(h.state().escolha().is_none());
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
}

#[test]
fn teclado_l_levanta() {
    let mut h = cena_com(1280.0, 720.0, sentados(&[(ANA, 5)]));
    foco(&mut h, Key::Tab);
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
    foco(&mut h, Key::L);
    assert_eq!(situacao(&h, ANA), Some(Situacao::EmPe));
    assert_eq!(
        eventos(&mut h),
        [Evento::Levantou {
            aluno: ANA,
            carteira: c(5)
        }]
    );
    foco(&mut h, Key::L);
    let esperado = h
        .state()
        .ocupacao()
        .descrever_recusa(&Recusa::JaEstaEmPe(ANA));
    assert_eq!(h.state().aviso(), Some(esperado.as_str()));
    assert!(eventos(&mut h).is_empty());

    let mut h = cena_com(1280.0, 720.0, sentados(&[(CLARA, 3)]));
    foco(&mut h, Key::Tab);
    foco(&mut h, Key::Tab);
    foco(&mut h, Key::Tab);
    assert!(h.get_by_label(&rotulo(&h, CLARA)).is_focused());
    foco(&mut h, Key::Backspace);
    assert_eq!(situacao(&h, CLARA), Some(Situacao::EmPe));
}

#[test]
fn sentado_acompanha_o_redimensionamento() {
    let mut h = cena_com(1280.0, 720.0, sentados(&[(ANA, 7)]));
    h.run();
    assert!(retangulo(&h, &c(7).rotulo()).contains_rect(aluno_rect(&h, ANA)));
    h.set_size(egui::vec2(720.0, 1280.0));
    h.run();
    assert!(retangulo(&h, &c(7).rotulo()).contains_rect(aluno_rect(&h, ANA)));
}
