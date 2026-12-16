//! Testes das aulas do bloco 5 (`aulas-divisibilidade`): `criterios-de-divisibilidade`, `divisores-e-multiplos`,
//! `primos-e-fatoracao` e `paridade`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta,
//! o gabarito recalculado por força bruta e por um segundo caminho (o método da aula), os valores de erro refeitos a
//! partir da regra de origem e as contas da exposição montadas com `format!`. Os auxiliares comuns estão em
//! `tests/comum/aulas.rs`; aqui ficam só os que **este bloco** usa em mais de uma aula (quadrado
//! perfeito e alternativas com erro por regra).

#[path = "../comum/mod.rs"]
mod comum;

mod criterios_de_divisibilidade;
mod divisores_e_multiplos;
mod paridade;
mod primos_e_fatoracao;

use comum::aulas::{AlternativaNumerica, Caso, divisores, fatoracao};

/// `n` é um quadrado perfeito: outro inteiro vezes ele mesmo.
pub fn e_quadrado(n: i64) -> bool {
    (0..).take_while(|k| k * k <= n).any(|k| k * k == n)
}

/// Uma regra de origem de erro: dado o número do problema, o id do erro e o número que a resposta errada diz.
pub type RegraDeErro = fn(i64) -> (&'static str, i64);

/// A pergunta "quantos divisores tem `n`" como caso numérico: o gabarito sai de `divisores` (testa cada número), `metodo`
/// é o do método da aula (pares, ou expoentes) e os erros saem das regras de origem.
pub fn contagem_de_divisores<E>(n: i64, metodo: i64, regras: &[RegraDeErro]) -> Caso<E> {
    Caso::Num {
        valor: divisores(n).len() as i64,
        metodo,
        erros: regras.iter().map(|regra| regra(n)).collect(),
    }
}

/// As alternativas numéricas de uma múltipla escolha, cada uma com o erro que a **regra** lhe atribui (`None`: nenhum).
pub fn com_erros(
    valores: &[i64],
    regra: impl Fn(i64) -> Option<&'static str>,
) -> Vec<AlternativaNumerica> {
    valores.iter().map(|v| (*v, regra(*v))).collect()
}

#[test]
fn auxiliares_do_bloco() {
    assert_eq!(divisores(36), [1, 2, 3, 4, 6, 9, 12, 18, 36]);
    assert_eq!(fatoracao(360), [2, 2, 2, 3, 3, 5]);
    assert_eq!(fatoracao(97), [97]);
    assert!(e_quadrado(0) && e_quadrado(144) && !e_quadrado(143));
    assert_eq!(
        com_erros(&[1, 2], |v| (v == 2).then_some("e-x")),
        [(1, None), (2, Some("e-x"))]
    );
}
