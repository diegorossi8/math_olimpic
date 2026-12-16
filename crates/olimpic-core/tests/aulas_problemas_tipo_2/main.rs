//! Testes das aulas do bloco 15 (`aulas-problemas-tipo-2`): `idades` e `encontro-e-perseguicao`. Cada aula tem o seu
//! módulo: uma tabela de casos com os **dados** de cada pergunta (valores `Fr` exatos, nunca `f64`), o gabarito
//! recalculado por força bruta (os anos somados um a um, os móveis andando passo a passo) e por um segundo caminho (o
//! método da aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição montadas com
//! `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`; o que as duas aulas dividem (`existe`,
//! `contando_ate`) fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

mod encontro_e_perseguicao;
mod idades;

use comum::aulas::Fr;

/// O resultado de uma conta que tem de existir (`anos_ate`, `alcance`...): o valor como `Fr`, ou erro de teste.
pub fn existe(achado: Option<i64>) -> Fr {
    Fr::de(achado.expect("a conta tem resposta"))
}

/// Quantos números há de `de` até `ate`, contando de 1 em 1 (a subtração feita à mão: `ate − de`).
pub fn contando_ate(de: i64, ate: i64) -> i64 {
    i64::try_from((de..ate).count()).expect("cabe")
}
