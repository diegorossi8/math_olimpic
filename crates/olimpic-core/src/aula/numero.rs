//! Número racional exato para gabaritos: `4,5`, `4.5`, `9/2` e `45/10` são o mesmo número.
//!
//! No JSON da aula o número é **texto** (`"valor": "9/2"`), para nunca passar por `f64`.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer};
use serde::{Serialize, Serializer};

/// Maior valor absoluto aceito para numerador e denominador (depois de reduzir). Com esse limite, as contas de
/// comparação em `i128` não estouram.
pub const LIMITE: i64 = 1_000_000_000;

/// Racional normalizado: `den > 0` e `mdc(num, den) == 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numero {
    num: i64,
    den: i64,
}

fn mdc(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Por que um texto não é um [`Numero`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroNumero {
    /// Texto vazio (ou só espaços).
    Vazio,
    /// `parte` ("numerador", "denominador", "número" ou "parte decimal") tem algo além de dígitos.
    Invalido {
        parte: &'static str,
    },
    DenominadorZero,
    /// Passa de [`LIMITE`] (ou não cabe nas contas).
    GrandeDemais,
}

impl fmt::Display for ErroNumero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroNumero::Vazio => write!(f, "número vazio"),
            ErroNumero::Invalido { parte } => {
                write!(f, "{parte} inválido: só dígitos são aceitos")
            }
            ErroNumero::DenominadorZero => write!(f, "denominador zero"),
            ErroNumero::GrandeDemais => write!(
                f,
                "número grande demais (máximo {LIMITE} no numerador e no denominador)"
            ),
        }
    }
}

/// Lê só dígitos ASCII (sem sinal), até caber em `i128`.
fn digitos(s: &str, parte: &'static str) -> Result<i128, ErroNumero> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroNumero::Invalido { parte });
    }
    s.parse::<i128>().map_err(|_| ErroNumero::GrandeDemais)
}

impl Numero {
    /// O inteiro `n` (dentro do limite).
    pub fn inteiro(n: i64) -> Result<Self, ErroNumero> {
        Self::novo(i128::from(n), 1)
    }

    fn novo(num: i128, den: i128) -> Result<Self, ErroNumero> {
        if den == 0 {
            return Err(ErroNumero::DenominadorZero);
        }
        let g = mdc(num, den).max(1);
        let (mut num, mut den) = (num / g, den / g);
        if den < 0 {
            (num, den) = (-num, -den);
        }
        let limite = i128::from(LIMITE);
        if num.abs() > limite || den > limite {
            return Err(ErroNumero::GrandeDemais);
        }
        // Cabe em i64 pelo limite acima.
        Ok(Self {
            num: num as i64,
            den: den as i64,
        })
    }

    /// A fração `num/den`, reduzida (`fracao(141, 2)` é `70,5`). Erro se `den` é zero ou o resultado passa do limite.
    pub fn fracao(num: i64, den: i64) -> Result<Self, ErroNumero> {
        Self::novo(i128::from(num), i128::from(den))
    }

    /// Lê inteiro (`"12"`, `"-3"`), decimal com vírgula ou ponto (`"4,5"`, `"4.5"`) ou fração (`"7/2"`, `"-7/2"`),
    /// com espaços nas pontas. O sinal só vale na frente.
    pub fn ler(texto: &str) -> Result<Self, ErroNumero> {
        let t = texto.trim();
        if t.is_empty() {
            return Err(ErroNumero::Vazio);
        }
        let (negativo, corpo) = match t.strip_prefix('-') {
            Some(resto) => (true, resto),
            None => (false, t),
        };
        let sinal = if negativo { -1 } else { 1 };
        if let Some((n, d)) = corpo.split_once('/') {
            let num = digitos(n, "numerador")?;
            let den = digitos(d, "denominador")?;
            return Self::novo(sinal * num, den);
        }
        let (inteira, fracao) = match corpo.split_once([',', '.']) {
            Some((i, f)) => (i, Some(f)),
            None => (corpo, None),
        };
        let fracao_texto = fracao.unwrap_or("");
        let casas = u32::try_from(fracao_texto.len()).map_err(|_| ErroNumero::GrandeDemais)?;
        let escala = 10_i128.checked_pow(casas).ok_or(ErroNumero::GrandeDemais)?;
        let parte_inteira = digitos(inteira, "número")?;
        let parte_fracao = match fracao {
            Some(f) => digitos(f, "parte decimal")?,
            None => 0,
        };
        let num = parte_inteira
            .checked_mul(escala)
            .and_then(|v| v.checked_add(parte_fracao))
            .ok_or(ErroNumero::GrandeDemais)?;
        Self::novo(sinal * num, escala)
    }

    pub fn numerador(&self) -> i64 {
        self.num
    }

    pub fn denominador(&self) -> i64 {
        self.den
    }

    /// `|self − outro| ≤ tolerancia` (sem erros de arredondamento).
    pub fn perto_de(&self, outro: &Numero, tolerancia: &Numero) -> bool {
        let (a, b) = (i128::from(self.num), i128::from(self.den));
        let (c, d) = (i128::from(outro.num), i128::from(outro.den));
        let diferenca = (a * d - c * b).abs();
        diferenca * i128::from(tolerancia.den) <= i128::from(tolerancia.num) * (b * d)
    }
}

impl fmt::Display for Numero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

impl Serialize for Numero {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Numero {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let texto = String::deserialize(d)?;
        Numero::ler(&texto)
            .map_err(|e| de::Error::custom(format!("número inválido `{texto}`: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Numero {
        Numero::ler(s).unwrap_or_else(|e| panic!("`{s}` deveria ser número: {e}"))
    }

    #[test]
    fn le_inteiro_decimal_e_fracao() {
        let metade = n("9/2");
        for s in ["4,5", "4.5", "9/2", "45/10", " 9/2 "] {
            assert_eq!(n(s), metade, "{s}");
        }
        assert_eq!(n("-0"), n("0"));
        assert_eq!(n("-3"), Numero::inteiro(-3).unwrap());
        assert_eq!(n("-7/2").numerador(), -7);
        assert_eq!(n("-7/2").denominador(), 2);
        assert!(Numero::ler("7/-2").is_err());
    }

    #[test]
    fn fracao_reduz_e_confere_limites() {
        assert_eq!(Numero::fracao(141, 2).unwrap(), n("70,5"));
        assert_eq!(Numero::fracao(-75, 100).unwrap(), n("-3/4"));
        assert_eq!(Numero::fracao(2400, 100).unwrap(), n("24"));
        assert_eq!(Numero::fracao(1, 0), Err(ErroNumero::DenominadorZero));
        assert_eq!(Numero::fracao(LIMITE + 1, 1), Err(ErroNumero::GrandeDemais));
    }

    #[test]
    fn rejeita_invalidos() {
        for s in [
            "",
            "   ",
            "1/0",
            "abc",
            "1e3",
            "1,2,3",
            "2/",
            "/2",
            "10000000000",
            "--1",
            "1/2/3",
            "4,",
            ",5",
        ] {
            assert!(Numero::ler(s).is_err(), "`{s}` deveria ser rejeitado");
        }
        assert!(Numero::ler("1000000000").is_ok());
        // Grande demais antes de reduzir, mas pequeno depois: aceito.
        assert_eq!(n("10000000000/10000000000"), n("1"));
    }

    #[test]
    fn erros_tipados() {
        assert_eq!(Numero::ler("1/0"), Err(ErroNumero::DenominadorZero));
        assert_eq!(
            Numero::ler("abc"),
            Err(ErroNumero::Invalido { parte: "número" })
        );
        assert_eq!(
            Numero::ler("2/x"),
            Err(ErroNumero::Invalido {
                parte: "denominador"
            })
        );
        assert_eq!(Numero::ler(""), Err(ErroNumero::Vazio));
        assert_eq!(Numero::ler("10000000000"), Err(ErroNumero::GrandeDemais));
        assert_eq!(
            ErroNumero::Invalido { parte: "número" }.to_string(),
            "número inválido: só dígitos são aceitos"
        );
        assert_eq!(ErroNumero::DenominadorZero.to_string(), "denominador zero");
    }

    #[test]
    fn tolerancia() {
        let valor = n("16,7");
        let tol = n("0,05");
        assert!(valor.perto_de(&n("50/3"), &tol));
        assert!(!valor.perto_de(&n("16,6"), &tol));
        let zero = n("0");
        assert!(n("12").perto_de(&n("12"), &zero));
        assert!(!n("12").perto_de(&n("12,0001"), &zero));
    }

    #[test]
    fn serde_ida_e_volta() {
        let texto = serde_json::to_string(&n("4,5")).unwrap();
        assert_eq!(texto, "\"9/2\"");
        assert_eq!(serde_json::to_string(&n("12")).unwrap(), "\"12\"");
        let de: Numero = serde_json::from_str(&texto).unwrap();
        assert_eq!(de, n("9/2"));
    }

    #[test]
    fn serde_rejeita_numero_json_e_texto_ruim() {
        assert!(serde_json::from_str::<Numero>("12").is_err());
        let e = serde_json::from_str::<Numero>("\"1/0\"")
            .unwrap_err()
            .to_string();
        assert!(e.contains("número inválido"), "{e}");
    }
}
