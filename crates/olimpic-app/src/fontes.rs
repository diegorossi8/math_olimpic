//! Fontes do app: a **Atkinson Hyperlegible** (Braille Institute, licença OFL, em `fontes/`) em dois pesos, o normal na
//! família proporcional e o negrito na família [`FAMILIA_FORTE`] (a egui só tem um peso por fonte, e o `strong`
//! dela ignora o negrito quando o texto tem cor). A Hack, já embutida na egui, entra logo depois como reserva: ela tem
//! as setas e os símbolos de matemática que a lousa usa (→, ≠, ≤...) e que a Atkinson não tem. Depois dela ficam os
//! emojis da egui.

use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontTweak};

use crate::tema::{ESCALA_DA_FAIXA, FAMILIA_FAIXA, FAMILIA_FORTE};

/// Nome da Atkinson normal e da Atkinson em negrito, dentro das definições.
const ATKINSON: &str = "atkinson";
const ATKINSON_FORTE: &str = "atkinson-forte";
const ATKINSON_FAIXA: &str = "atkinson-faixa";
/// Nome da fonte de reserva (uma das embutidas na egui).
const RESERVA: &str = "Hack";
/// A fonte padrão da egui para a família proporcional, que a Atkinson substitui (fina demais em corpo pequeno).
const PADRAO_SUBSTITUIDA: &str = "Ubuntu-Light";

static ATKINSON_REGULAR: &[u8] = include_bytes!("../fontes/AtkinsonHyperlegible-Regular.ttf");
static ATKINSON_BOLD: &[u8] = include_bytes!("../fontes/AtkinsonHyperlegible-Bold.ttf");

/// Instala as fontes do app (a Atkinson nas duas famílias, a Hack de reserva). Chamada uma vez, na criação do app
/// (nativo e navegador), por [`crate::tema::instalar`].
pub fn instalar(ctx: &Context) {
    ctx.set_fonts(com_atkinson(FontDefinitions::default()));
}

/// As definições com a família proporcional `[atkinson, Hack, ...emojis]`, a forte e a da faixa
/// `[atkinson-forte, Hack, ...emojis]`. Aplicar de novo sobre o resultado não muda nada.
fn com_atkinson(mut definicoes: FontDefinitions) -> FontDefinitions {
    definicoes.font_data.insert(
        ATKINSON.to_owned(),
        Arc::new(FontData::from_static(ATKINSON_REGULAR)),
    );
    definicoes.font_data.insert(
        ATKINSON_FORTE.to_owned(),
        Arc::new(FontData::from_static(ATKINSON_BOLD)),
    );
    definicoes.font_data.insert(
        ATKINSON_FAIXA.to_owned(),
        Arc::new(FontData::from_static(ATKINSON_REGULAR).tweak(FontTweak {
            scale: ESCALA_DA_FAIXA,
            ..FontTweak::default()
        })),
    );
    let emojis: Vec<String> = definicoes
        .families
        .get(&FontFamily::Proportional)
        .into_iter()
        .flatten()
        .filter(|f| {
            ![
                PADRAO_SUBSTITUIDA,
                ATKINSON,
                ATKINSON_FORTE,
                ATKINSON_FAIXA,
                RESERVA,
            ]
            .contains(&f.as_str())
        })
        .cloned()
        .collect();
    let familia = |principal: &str| -> Vec<String> {
        [principal, RESERVA]
            .into_iter()
            .map(str::to_owned)
            .chain(emojis.iter().cloned())
            .collect()
    };
    definicoes
        .families
        .insert(FontFamily::Proportional, familia(ATKINSON));
    definicoes.families.insert(
        FontFamily::Name(FAMILIA_FORTE.into()),
        familia(ATKINSON_FORTE),
    );
    definicoes.families.insert(
        FontFamily::Name(FAMILIA_FAIXA.into()),
        familia(ATKINSON_FAIXA),
    );
    definicoes
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::FontId;

    /// Os símbolos que o feedback, o caderno e o resumo escrevem (aspas curvas, travessão, ponto médio, ordinal e os
    /// operadores das explicações) e as letras com acento têm glifo nas duas famílias com a reserva instalada.
    #[test]
    fn fontes_tem_os_simbolos_do_feedback_e_do_caderno() {
        let ctx = Context::default();
        instalar(&ctx);
        for familia in [
            FontFamily::Proportional,
            FontFamily::Name(FAMILIA_FORTE.into()),
            FontFamily::Name(FAMILIA_FAIXA.into()),
        ] {
            for c in "çãõêíóúÁÉºª“”—·–−×÷→²≠≤≥≈π".chars() {
                assert!(
                    ctx.fonts_mut(|f| f.has_glyph(&FontId::new(14.0, familia.clone()), c)),
                    "sem glifo para {c} em {familia:?}"
                );
            }
        }
    }

    #[test]
    fn reserva_entra_uma_vez_depois_da_fonte_principal() {
        let uma = com_atkinson(FontDefinitions::default());
        let duas = com_atkinson(uma.clone());
        let familia = &uma.families[&FontFamily::Proportional];
        assert_eq!(familia[0], ATKINSON);
        assert_eq!(familia[1], RESERVA);
        assert_eq!(familia.iter().filter(|f| *f == RESERVA).count(), 1);
        assert!(!familia.iter().any(|f| f == PADRAO_SUBSTITUIDA));
        assert_eq!(duas.families, uma.families);
        assert!(uma.font_data.contains_key(RESERVA));
    }

    /// A família forte começa pela Bold (e não repete a normal): sem ela o negrito some.
    #[test]
    fn familia_forte_usa_a_bold() {
        let d = com_atkinson(FontDefinitions::default());
        let forte = &d.families[&FontFamily::Name(FAMILIA_FORTE.into())];
        assert_eq!(forte[0], ATKINSON_FORTE);
        assert_eq!(forte[1], RESERVA);
        assert!(!forte.iter().any(|f| f == ATKINSON));
        assert_ne!(
            d.font_data[ATKINSON_FORTE], d.font_data[ATKINSON],
            "a Bold e a Regular são arquivos diferentes"
        );
    }
}
