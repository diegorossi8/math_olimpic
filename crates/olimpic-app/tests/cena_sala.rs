//! Testes de tela da sala, sem GPU (egui_kittest): medem os retângulos na tela renderizada.

use eframe::egui::Rect;
use olimpic_core::identidade;
use olimpic_core::sala::{
    self, PROPORCAO_LOUSA, ROTULO_LOUSA, ROTULO_PROFESSOR, ROTULO_SALA, TOLERANCIA_LOUSA,
};

mod comum;
use comum::*;

#[test]
fn lousa_tem_um_terco_da_altura() {
    for (w, h) in sala::RESOLUCOES_DE_REFERENCIA {
        let tela = cena(w, h);
        let lousa = retangulo(&tela, ROTULO_LOUSA);
        let sala = retangulo(&tela, ROTULO_SALA);
        let da_sala = lousa.height() / sala.height();
        let da_tela = lousa.height() / h;
        assert!(
            (da_sala - PROPORCAO_LOUSA).abs() <= TOLERANCIA_LOUSA,
            "{w}x{h}: {da_sala}"
        );
        assert!(
            (da_tela - PROPORCAO_LOUSA).abs() <= TOLERANCIA_LOUSA,
            "{w}x{h}: {da_tela}"
        );
    }
}

#[test]
fn carteiras_atras_da_lousa_e_sem_sobreposicao() {
    for (w, h) in sala::RESOLUCOES_DE_REFERENCIA {
        let tela = cena(w, h);
        let lousa = retangulo(&tela, ROTULO_LOUSA);
        let sala = retangulo(&tela, ROTULO_SALA);
        let carteiras: Vec<Rect> = sala::ids_carteiras()
            .map(|id| retangulo(&tela, &id.rotulo()))
            .collect();
        assert_eq!(carteiras.len(), usize::from(sala::TOTAL_CARTEIRAS));
        for (i, a) in carteiras.iter().enumerate() {
            assert!(a.min.y >= lousa.max.y, "{w}x{h}: carteira {}", i + 1);
            assert!(a.max.y <= sala.max.y + 0.5, "{w}x{h}: carteira {}", i + 1);
            for b in &carteiras[i + 1..] {
                let area = a.intersect(*b);
                assert!(
                    area.width().max(0.0) * area.height().max(0.0) <= 0.5,
                    "{w}x{h}: {a:?} x {b:?}"
                );
            }
        }
    }
}

#[test]
fn professor_ao_lado_da_lousa() {
    for (w, h) in sala::RESOLUCOES_DE_REFERENCIA {
        let tela = cena(w, h);
        let lousa = retangulo(&tela, ROTULO_LOUSA);
        let sala = retangulo(&tela, ROTULO_SALA);
        let prof = retangulo(&tela, ROTULO_PROFESSOR);
        assert!(prof.min.x >= lousa.max.x - 0.5, "{w}x{h}");
        let area = prof.intersect(lousa);
        assert!(
            area.width().max(0.0) * area.height().max(0.0) <= 0.5,
            "{w}x{h}"
        );
        assert!(prof.max.y <= lousa.max.y + 0.5, "{w}x{h}");
        assert!(prof.min.x - lousa.max.x <= 0.05 * sala.width(), "{w}x{h}");
    }
}

#[test]
fn textos_da_identidade_na_lousa() {
    for (w, h) in sala::RESOLUCOES_DE_REFERENCIA {
        let tela = cena(w, h);
        let lousa = retangulo(&tela, ROTULO_LOUSA);
        let mut textos = vec![
            identidade::NOME_APP.to_string(),
            identidade::SUBTITULO.to_string(),
            identidade::rotulo_versao(),
        ];
        textos.extend(identidade::PROVAS_ALVO.iter().map(|p| p.rotulo()));
        for texto in textos {
            let r = retangulo(&tela, &texto);
            assert!(
                lousa.contains_rect(r),
                "{w}x{h}: {texto:?} fora da lousa: {r:?} em {lousa:?}"
            );
        }
    }
}
