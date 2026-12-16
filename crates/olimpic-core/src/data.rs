//! Data civil (calendário gregoriano) como número de dias desde 1970-01-01. Sem relógio: quem usa a data a injeta
//! (regra 3 do CLAUDE.md). Exibida como `dd/mm/aaaa` e gravada como `aaaa-mm-dd`.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer};
use serde::{Serialize, Serializer};

/// Um dia do calendário. A ordem é a cronológica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Data {
    dias: i32,
}

/// Menor e maior ano aceitos (folga de sobra para o `i32` de dias).
const ANO_MIN: i32 = 1;
const ANO_MAX: i32 = 9999;

fn bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

fn dias_no_mes(ano: i32, mes: u8) -> u8 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if bissexto(ano) => 29,
        _ => 28,
    }
}

impl Data {
    /// 01/01/1970.
    pub const EPOCA: Data = Data { dias: 0 };

    /// A data de `ano`, `mes` (1 a 12) e `dia`; `None` se não existe (mês 13, 31/04, 29/02 de ano comum).
    pub fn civil(ano: i32, mes: u8, dia: u8) -> Option<Data> {
        if !(ANO_MIN..=ANO_MAX).contains(&ano) || !(1..=12).contains(&mes) {
            return None;
        }
        if dia == 0 || dia > dias_no_mes(ano, mes) {
            return None;
        }
        // Dias civis (Howard Hinnant): o ano começa em março, para o dia 29/02 ser o último.
        let a = if mes <= 2 { ano - 1 } else { ano };
        let era = a.div_euclid(400);
        let ano_da_era = a - era * 400;
        let mes_m = i32::from(mes);
        let dia_do_ano =
            (153 * (if mes_m > 2 { mes_m - 3 } else { mes_m + 9 }) + 2) / 5 + i32::from(dia) - 1;
        let dia_da_era = ano_da_era * 365 + ano_da_era / 4 - ano_da_era / 100 + dia_do_ano;
        Some(Data {
            dias: era * 146_097 + dia_da_era - 719_468,
        })
    }

    /// A data `dias` dias depois de 01/01/1970 (negativo, antes); `None` fora dos anos 1 a 9999.
    pub fn de_dias(dias: i64) -> Option<Data> {
        let dias = i32::try_from(dias).ok()?;
        let data = Data { dias };
        let (ano, ..) = data.ano_mes_dia();
        (ANO_MIN..=ANO_MAX).contains(&ano).then_some(data)
    }

    /// Dias desde 01/01/1970.
    pub fn dias(self) -> i32 {
        self.dias
    }

    /// `(ano, mês, dia)`.
    pub fn ano_mes_dia(self) -> (i32, u8, u8) {
        let z = self.dias + 719_468;
        let era = z.div_euclid(146_097);
        let dia_da_era = z - era * 146_097;
        let ano_da_era =
            (dia_da_era - dia_da_era / 1460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
        let dia_do_ano = dia_da_era - (365 * ano_da_era + ano_da_era / 4 - ano_da_era / 100);
        let mp = (5 * dia_do_ano + 2) / 153;
        let dia = (dia_do_ano - (153 * mp + 2) / 5 + 1) as u8;
        let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let ano = ano_da_era + era * 400 + i32::from(mes <= 2);
        (ano, mes, dia)
    }

    /// Esta data mais `n` dias.
    pub fn mais_dias(self, n: u16) -> Data {
        Data {
            dias: self.dias + i32::from(n),
        }
    }
}

impl fmt::Display for Data {
    /// `dd/mm/aaaa`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (ano, mes, dia) = self.ano_mes_dia();
        write!(f, "{dia:02}/{mes:02}/{ano:04}")
    }
}

impl Serialize for Data {
    /// `aaaa-mm-dd`.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (ano, mes, dia) = self.ano_mes_dia();
        s.collect_str(&format_args!("{ano:04}-{mes:02}-{dia:02}"))
    }
}

/// Lê `aaaa-mm-dd` (só dígitos nas três partes).
fn ler_iso(texto: &str) -> Result<Data, String> {
    let partes: Vec<&str> = texto.split('-').collect();
    let [ano, mes, dia] = partes[..] else {
        return Err("esperado aaaa-mm-dd".to_string());
    };
    let so_digitos = |p: &str, n: usize| p.len() == n && p.bytes().all(|b| b.is_ascii_digit());
    if !so_digitos(ano, 4) || !so_digitos(mes, 2) || !so_digitos(dia, 2) {
        return Err("esperado aaaa-mm-dd".to_string());
    }
    let (ano, mes, dia) = (
        ano.parse::<i32>().map_err(|e| e.to_string())?,
        mes.parse::<u8>().map_err(|e| e.to_string())?,
        dia.parse::<u8>().map_err(|e| e.to_string())?,
    );
    Data::civil(ano, mes, dia).ok_or_else(|| "essa data não existe".to_string())
}

impl<'de> Deserialize<'de> for Data {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let texto = String::deserialize(d)?;
        ler_iso(&texto).map_err(|e| de::Error::custom(format!("data inválida `{texto}`: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(ano: i32, mes: u8, dia: u8) -> Data {
        Data::civil(ano, mes, dia).unwrap_or_else(|| panic!("{dia}/{mes}/{ano} deveria existir"))
    }

    #[test]
    fn epoca_e_datas_conhecidas() {
        assert_eq!(d(1970, 1, 1), Data::EPOCA);
        assert_eq!(d(1970, 1, 1).dias(), 0);
        assert_eq!(d(2000, 3, 1).dias(), 11_017);
        assert_eq!(d(2026, 12, 5).dias(), 20_792);
        assert_eq!(d(1969, 12, 31).dias(), -1);
        assert_eq!(Data::de_dias(20_792), Some(d(2026, 12, 5)));
        assert_eq!(d(2026, 12, 5).ano_mes_dia(), (2026, 12, 5));
        assert_eq!(d(2026, 12, 5).to_string(), "05/12/2026");
        assert_eq!(Data::de_dias(i64::MAX), None);
        // Ida e volta em todos os dias de 1969 a 2101.
        for dias in -366..47_500 {
            let data = Data::de_dias(dias).unwrap();
            let (a, m, di) = data.ano_mes_dia();
            assert_eq!(Data::civil(a, m, di), Some(data), "{dias}");
        }
    }

    #[test]
    fn bissextos() {
        assert!(Data::civil(2024, 2, 29).is_some());
        assert!(Data::civil(2000, 2, 29).is_some());
        assert!(Data::civil(2026, 2, 29).is_none());
        assert!(Data::civil(1900, 2, 29).is_none());
        assert!(Data::civil(2026, 4, 31).is_none());
        assert!(Data::civil(2026, 13, 1).is_none());
        assert!(Data::civil(2026, 0, 1).is_none());
        assert!(Data::civil(2026, 1, 0).is_none());
        assert_eq!(d(2024, 2, 29).mais_dias(1), d(2024, 3, 1));
    }

    #[test]
    fn mais_dias_atravessa_mes_e_ano() {
        assert_eq!(d(2026, 12, 31).mais_dias(1).to_string(), "01/01/2027");
        assert_eq!(d(2026, 12, 5).mais_dias(30).to_string(), "04/01/2027");
        assert_eq!(d(2026, 12, 5).mais_dias(0), d(2026, 12, 5));
        assert!(d(2026, 12, 5) < d(2026, 12, 6));
    }

    #[test]
    fn serde_ida_e_volta_e_rejeita() {
        let texto = serde_json::to_string(&d(2026, 12, 5)).unwrap();
        assert_eq!(texto, "\"2026-12-05\"");
        assert_eq!(
            serde_json::from_str::<Data>(&texto).unwrap(),
            d(2026, 12, 5)
        );
        assert_eq!(
            serde_json::to_string(&d(987, 1, 2)).unwrap(),
            "\"0987-01-02\""
        );
        for ruim in [
            "\"2026-02-30\"",
            "\"2026-13-01\"",
            "\"26-12-05\"",
            "\"2026/12/05\"",
            "\"2026-1-5\"",
            "\"abc\"",
            "\"\"",
            "20261205",
        ] {
            assert!(serde_json::from_str::<Data>(ruim).is_err(), "{ruim}");
        }
        let e = serde_json::from_str::<Data>("\"2026-02-30\"")
            .unwrap_err()
            .to_string();
        assert!(e.contains("data inválida `2026-02-30`"), "{e}");
    }
}
