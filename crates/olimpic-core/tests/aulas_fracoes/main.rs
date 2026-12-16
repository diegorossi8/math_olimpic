//! Testes das aulas do bloco 13 (`aulas-fracoes`): `fracao-de-quantidade`, `somar-e-comparar-fracoes`,
//! `numeros-decimais` e `porcentagem`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta
//! (valores `Fr` exatos, nunca `f64`), o gabarito recalculado por contagem (objetos distribuídos um a um, fatias,
//! quadradinhos, centavos, 1% somado aos poucos) e por um segundo caminho (o método da aula), os valores de erro refeitos
//! a partir da regra de origem e as contas da exposição montadas com `format!`. Os auxiliares comuns, inclusive a
//! fração exata `Fr`, estão em `tests/comum/aulas.rs`; o que as aulas do bloco dividem fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

use comum::aulas::Fr;

mod fracao_de_quantidade;
mod numeros_decimais;
mod porcentagem;
mod somar_e_comparar_fracoes;

/// Como a voz fala uma fração (decisão 3 do plano: falas, enunciados e alternativas escrevem frações por extenso; "3/8"
/// só no quadro e nas contas). Numeradores de 1 a 12 por nome (masculino), denominadores 2 a 12, 20, 100 e 1000; o plural
/// leva "s" quando o numerador passa de 1, menos em "avos". Pânico fora disso.
pub fn por_extenso(f: Fr) -> String {
    const NUMERADORES: [&str; 12] = [
        "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze",
        "doze",
    ];
    let nome = |d: i64| -> (&'static str, bool) {
        match d {
            2 => ("meio", false),
            3 => ("terço", false),
            4 => ("quarto", false),
            5 => ("quinto", false),
            6 => ("sexto", false),
            7 => ("sétimo", false),
            8 => ("oitavo", false),
            9 => ("nono", false),
            10 => ("décimo", false),
            11 => ("onze avos", true),
            12 => ("doze avos", true),
            20 => ("vinte avos", true),
            100 => ("centésimo", false),
            1000 => ("milésimo", false),
            _ => panic!("denominador {d} sem nome falado"),
        }
    };
    assert!((1..=12).contains(&f.n), "numerador {} sem nome falado", f.n);
    let (denominador, avos) = nome(f.d);
    let plural = if f.n > 1 && !avos { "s" } else { "" };
    format!("{} {denominador}{plural}", NUMERADORES[(f.n - 1) as usize])
}

/// A fração dita por extenso com a inicial maiúscula, como as alternativas a escrevem ("Cinco sétimos").
pub fn dita(f: Fr) -> String {
    let texto = por_extenso(f);
    let mut letras = texto.chars();
    match letras.next() {
        Some(inicial) => inicial.to_uppercase().chain(letras).collect(),
        None => texto,
    }
}

/// O que uma alternativa de comparação afirma sobre duas grandezas `(a, b)`. Cada afirmação é verdadeira ou falsa
/// nos números do problema; só a alternativa correta tem de ser verdadeira. Serve às aulas 2 e 3 (comparar frações e
/// decimais).
#[derive(Clone, Copy, Debug)]
pub enum Diz {
    /// "a é a maior".
    Primeiro,
    /// "b é a maior".
    Segundo,
    /// "são iguais".
    Iguais,
    /// "não dá para saber sem...", "depende do tamanho do inteiro": duas grandezas dadas sempre se comparam pelos
    /// números, então a afirmação é falsa.
    NaoSeSabe,
    /// Qualquer outra afirmação sobre `(a, b)`.
    Outra(fn(Fr, Fr) -> bool),
}

impl Diz {
    /// A afirmação é verdadeira para `(a, b)`.
    pub fn vale(self, a: Fr, b: Fr) -> bool {
        match self {
            Diz::Primeiro => a > b,
            Diz::Segundo => a < b,
            Diz::Iguais => a == b,
            Diz::NaoSeSabe => false,
            Diz::Outra(afirma) => afirma(a, b),
        }
    }

    /// As duas afirmações são do mesmo tipo (`Outra` só se compara a si mesma pelo tipo, não pela função).
    pub fn mesmo_tipo(self, outra: Diz) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&outra)
    }
}

/// A alternativa de comparação de uma pergunta: o texto, o que ela afirma e o erro previsto que ela representa.
pub type Alternativa = (&'static str, Diz, Option<&'static str>);

/// Uma comparação entre duas grandezas `a` e `b`, com as cinco alternativas na ordem do JSON.
pub struct Duas {
    pub a: Fr,
    pub b: Fr,
    pub alternativas: Vec<Alternativa>,
}

#[test]
fn fracoes_por_extenso() {
    for (f, dito) in [
        (Fr::novo(3, 8), "três oitavos"),
        (Fr::novo(2, 3), "dois terços"),
        (Fr::novo(1, 4), "um quarto"),
        (Fr::novo(1, 2), "um meio"),
        (Fr::novo(5, 12), "cinco doze avos"),
        (Fr::novo(3, 20), "três vinte avos"),
        (Fr::novo(7, 10), "sete décimos"),
        (Fr::novo(9, 100), "nove centésimos"),
        (Fr::novo(1, 1000), "um milésimo"),
        (Fr::novo(1, 12), "um doze avos"),
    ] {
        assert_eq!(por_extenso(f), dito);
    }
    // O plural do meio e a recusa do que não tem nome (uma fração que se reduz a outro denominador).
    assert_eq!(por_extenso(Fr::novo(3, 2)), "três meios");
    assert!(std::panic::catch_unwind(|| por_extenso(Fr::novo(1, 13))).is_err());
    assert!(std::panic::catch_unwind(|| por_extenso(Fr::novo(13, 20))).is_err());
}
