//! Testes das aulas do bloco 4 (`aulas-padroes-e-equacoes`): `padroes-e-sequencias`, `balancas-e-comparacao`,
//! `somas-e-sistemas` e `de-tras-para-frente`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada
//! pergunta, o gabarito recalculado por força bruta e por um segundo caminho (o método da aula), os valores de erro
//! refeitos a partir da regra de origem e as contas da exposição montadas com `format!`. Os auxiliares comuns estão em
//! `tests/comum/aulas.rs`.

#[path = "../comum/mod.rs"]
mod comum;

use comum::aulas::{Caso, Erros, inteiro};
use olimpic_core::aula::Numero;

mod balancas_e_comparacao;
mod de_tras_para_frente;
mod padroes_e_sequencias;
mod somas_e_sistemas;

/// Erros cujos valores são inteiros.
fn ints(erros: &[(&'static str, i64)]) -> Erros<Numero> {
    erros.iter().map(|(e, v)| (*e, inteiro(*v))).collect()
}

/// Um caso numérico em que a conta e o método são inteiros e os erros também.
pub fn inteiros<E>(valor: i64, metodo: i64, erros: &[(&'static str, i64)]) -> Caso<E, Numero> {
    Caso::Num {
        valor: inteiro(valor),
        metodo: inteiro(metodo),
        erros: ints(erros),
    }
}

/// As alternativas de texto que o próprio teste gera, `(texto, dado, erro)`, emprestadas como `&str` para
/// `confere_formulas`.
pub fn emprestados<'a, T: Clone>(
    donos: &'a [(String, T, Option<&'static str>)],
) -> Vec<(&'a str, T, Option<&'static str>)> {
    donos
        .iter()
        .map(|(texto, dado, erro)| (texto.as_str(), dado.clone(), *erro))
        .collect()
}

/// Acrescenta um erro com valor qualquer (decimal, por exemplo) a um caso numérico: a única forma de ligar um erro de
/// valor não inteiro nas aulas do bloco.
pub trait ComErro {
    fn com_erro(self, erro: &'static str, valor: Numero) -> Self;
}

impl<E> ComErro for Caso<E, Numero> {
    fn com_erro(mut self, erro: &'static str, valor: Numero) -> Self {
        match &mut self {
            Caso::Num { erros, .. } => erros.push((erro, valor)),
            _ => panic!("só um caso numérico recebe erro"),
        }
        self
    }
}
