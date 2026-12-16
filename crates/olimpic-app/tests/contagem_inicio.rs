//! Testes de tela da contagem de 5 s e do início da aula, com relógio simulado (egui_kittest, sem GPU).
//! O tempo é fixado por `no_instante`; textos e regras vêm do core.

use std::time::Duration;

use eframe::egui::{Key, Modifiers, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_core::identidade;
use olimpic_core::sala::{self, ROTULO_ESPERA, ROTULO_LOUSA};
use olimpic_core::sessao::{self, CONVITE, EventoSessao, Fase};

mod comum;
use comum::*;

const T0: f64 = 100.0;

fn iniciada(aluno: olimpic_core::alunos::IdAluno, n: u8) -> EventoSessao {
    EventoSessao::ContagemIniciada {
        aluno,
        carteira: c(n),
    }
}

/// A cena com o relógio em `T0` e Ana sentada na carteira 1.
fn ana_sentada(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let mut h = cena(largura, altura);
    no_instante(&mut h, T0);
    sentar_pelo_teclado(&mut h);
    h
}

#[test]
fn contagem_aparece_e_conta_ate_a_aula() {
    let mut h = ana_sentada(1280.0, 720.0);
    assert_eq!(
        situacao(&h, ANA),
        Some(olimpic_core::ocupacao::Situacao::Sentado(c(1)))
    );
    assert!(na_lousa(&h, "Ana, a aula começa em"));
    assert!(na_lousa(&h, "5"));
    for (dt, numero) in [(1.0, "4"), (2.0, "3"), (3.0, "2"), (4.0, "1"), (4.99, "1")] {
        no_instante(&mut h, T0 + dt);
        assert!(na_lousa(&h, numero), "aos {dt} s: faltou o {numero}");
        assert!(na_lousa(&h, "Ana, a aula começa em"));
    }
    no_instante(&mut h, T0 + 5.0);
    assert!(sem_no(&h, "1"));
    assert!(sem_no(&h, "Ana, a aula começa em"));
    assert!(na_lousa(&h, "Olá, Ana!"));
    assert!(na_lousa(&h, CONVITE));
    assert_eq!(
        h.state_mut().drenar_eventos_sessao(),
        [
            iniciada(ANA, 1),
            EventoSessao::AulaIniciada {
                aluno: ANA,
                carteira: c(1)
            }
        ]
    );
}

#[test]
fn levantar_cancela_a_contagem() {
    let mut h = ana_sentada(1280.0, 720.0);
    no_instante(&mut h, T0 + 2.0);
    foco(&mut h, Key::L);
    for n in ["1", "2", "3", "4", "5"] {
        assert!(sem_no(&h, n), "sobrou o número {n}");
    }
    assert!(na_lousa(&h, identidade::NOME_APP));
    let esperado = sessao::aviso(
        &EventoSessao::ContagemCancelada {
            aluno: ANA,
            carteira: c(1),
        },
        h.state().ocupacao(),
    )
    .expect("cancelamento tem aviso");
    assert_eq!(esperado, "Ana levantou da carteira 1: contagem cancelada");
    assert_eq!(h.state().aviso(), Some(esperado.as_str()));
    no_instante(&mut h, T0 + 10.0);
    assert_eq!(h.state().sessao().fase(), Fase::Aguardando);
    let eventos = h.state_mut().drenar_eventos_sessao();
    assert!(
        !eventos
            .iter()
            .any(|e| matches!(e, EventoSessao::AulaIniciada { .. })),
        "{eventos:?}"
    );
}

#[test]
fn pede_repaint_na_contagem_e_na_aula() {
    let mut h = cena(1280.0, 720.0);
    no_instante(&mut h, T0);
    assert!(atraso_de_repaint(&h) > Duration::from_secs(1));
    sentar_pelo_teclado(&mut h);
    let durante = atraso_de_repaint(&h);
    assert!(
        durante > Duration::ZERO && durante <= Duration::from_secs(1),
        "{durante:?}"
    );
    no_instante(&mut h, T0 + 0.7);
    let meio = atraso_de_repaint(&h);
    assert!(
        meio > Duration::from_secs_f64(0.29) && meio < Duration::from_secs_f64(0.31),
        "{meio:?}"
    );
    // Na abertura da aula (o motor corre): o repaint continua a cada, no máximo, 1 s.
    no_instante(&mut h, T0 + 5.0);
    let na_aula = atraso_de_repaint(&h);
    assert!(
        na_aula > Duration::ZERO && na_aula <= Duration::from_secs(1),
        "{na_aula:?}"
    );
    // Depois de Ana levantar, a aula some e o repaint volta a ser raro.
    foco(&mut h, Key::L);
    assert!(atraso_de_repaint(&h) > Duration::from_secs(1));
}

#[test]
fn segundo_aluno_nao_reinicia_e_herda_ao_cancelar() {
    let mut h = ana_sentada(1280.0, 720.0);
    no_instante(&mut h, T0 + 1.0);
    sentar_pelo_teclado(&mut h);
    assert_eq!(
        situacao(&h, BRUNO),
        Some(olimpic_core::ocupacao::Situacao::Sentado(c(2)))
    );
    assert!(na_lousa(&h, "Ana, a aula começa em"));
    assert!(na_lousa(&h, "4"));

    no_instante(&mut h, T0 + 2.0);
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run();
    if h.get_by_label(&rotulo(&h, ANA)).is_focused() {
        foco(&mut h, Key::L);
    } else {
        let de = aluno_rect(&h, ANA).center();
        let para = retangulo(&h, ROTULO_ESPERA).center();
        arrastar(&mut h, de, para, |_| {});
    }
    assert_eq!(
        situacao(&h, ANA),
        Some(olimpic_core::ocupacao::Situacao::EmPe)
    );
    assert!(na_lousa(&h, "Bruno, a aula começa em"));
    assert!(na_lousa(&h, "5"));
    no_instante(&mut h, T0 + 6.99);
    assert!(na_lousa(&h, "Bruno, a aula começa em"));
    no_instante(&mut h, T0 + 7.0);
    assert!(na_lousa(&h, "Olá, Bruno!"));
    assert!(na_lousa(&h, CONVITE));
}

#[test]
fn contagem_e_saudacao_cabem_na_lousa() {
    for (w, hh) in sala::RESOLUCOES_DE_REFERENCIA {
        let mut h = ana_sentada(w, hh);
        let lousa: Rect = retangulo(&h, ROTULO_LOUSA);
        for texto in ["Ana, a aula começa em", "5"] {
            let r = retangulo(&h, texto);
            assert!(
                lousa.contains_rect(r),
                "{w}x{hh}: {texto:?} {r:?} fora de {lousa:?}"
            );
        }
        no_instante(&mut h, T0 + 5.0);
        for texto in ["Olá, Ana!", CONVITE] {
            let r = retangulo(&h, texto);
            assert!(
                lousa.contains_rect(r),
                "{w}x{hh}: {texto:?} {r:?} fora de {lousa:?}"
            );
        }
    }
}

#[test]
fn trocar_de_carteira_sozinha_avisa_reinicio() {
    let mut h = ana_sentada(1280.0, 720.0);
    no_instante(&mut h, T0 + 2.0);
    assert!(na_lousa(&h, "3"));
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, &c(9).rotulo()).center();
    arrastar(&mut h, de, para, |_| {});
    assert_eq!(
        situacao(&h, ANA),
        Some(olimpic_core::ocupacao::Situacao::Sentado(c(9)))
    );
    assert_eq!(
        h.state().aviso(),
        Some("Ana trocou para a carteira 9: contagem reiniciada")
    );
    assert!(na_lousa(&h, "Ana, a aula começa em"));
    assert!(na_lousa(&h, "5"));
    let eventos = h.state_mut().drenar_eventos_sessao();
    assert_eq!(
        eventos.last(),
        Some(&EventoSessao::ContagemIniciada {
            aluno: ANA,
            carteira: c(9)
        })
    );
}

#[test]
fn avatar_arrastado_fica_sobre_o_giz() {
    use eframe::egui::Shape;
    let mut h = cena(1280.0, 720.0);
    no_instante(&mut h, T0);
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, ROTULO_LOUSA).center();
    let inicial = olimpic_core::alunos::alunos_padrao()[0]
        .inicial()
        .to_string();
    arrastar(&mut h, de, para, |h| {
        let textos: Vec<(usize, String)> = h
            .output()
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(i, s)| match &s.shape {
                Shape::Text(t) => Some((i, t.galley.text().to_string())),
                _ => None,
            })
            .collect();
        let giz = textos
            .iter()
            .position(|(_, t)| t == identidade::NOME_APP)
            .expect("a lousa mostra a identidade");
        // Ana em pé na espera não é desenhada (está sendo arrastada): só o avatar arrastado tem a inicial depois do giz.
        assert!(
            textos[giz..].iter().any(|(_, t)| *t == inicial),
            "o avatar arrastado deve ser pintado depois do texto da lousa"
        );
    });
}
