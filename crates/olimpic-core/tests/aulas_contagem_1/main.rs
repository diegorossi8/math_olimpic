//! Testes das aulas do bloco 7 (`aulas-contagem-1`): `listagem-organizada`, `arvores-e-caminhos`,
//! `escolhas-em-etapas` e `restricoes-primeiro`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de
//! cada pergunta, o gabarito recalculado por enumeração (força bruta) e por um segundo caminho (o método da aula), os
//! valores de erro refeitos a partir da regra de origem e as contas da exposição montadas com `format!`. Os auxiliares
//! comuns (`permutacoes`, `tuplas`, `combinacoes`, `so_um`, as alternativas com "Nenhum"...) estão em
//! `tests/comum/aulas.rs`; aqui fica só o que **este bloco** usa em mais de uma aula: `numeros` (monta números a partir
//! de `tuplas`).

#[path = "../comum/mod.rs"]
mod comum;

mod arvores_e_caminhos;
mod escolhas_em_etapas;
mod listagem_organizada;
mod restricoes_primeiro;

use comum::aulas::{ItemSemSolucao, confere_sem_solucao, numero_de, tuplas};
use olimpic_core::aula::Pergunta;

/// Os números de `casas` algarismos que se formam com `algarismos` (cada casa escolhe um deles), em ordem crescente.
/// `repete = false` proíbe usar o mesmo algarismo duas vezes; `zero_na_frente = false` proíbe começar com 0 (o número
/// tem de ter mesmo `casas` algarismos). `zero_na_frente = true` é a regra dos erros "deixa o 0 na frente".
pub fn numeros(algarismos: &[i64], casas: usize, repete: bool, zero_na_frente: bool) -> Vec<i64> {
    let mut achados: Vec<i64> = tuplas(&vec![algarismos.len(); casas])
        .into_iter()
        .map(|escolhas| {
            escolhas
                .iter()
                .map(|i| algarismos[*i])
                .collect::<Vec<i64>>()
        })
        .filter(|digitos| {
            let distintos = digitos
                .iter()
                .enumerate()
                .all(|(i, d)| digitos[..i].iter().all(|outro| outro != d));
            (repete || distintos) && (zero_na_frente || digitos[0] != 0)
        })
        .map(|digitos| numero_de(&digitos))
        .collect();
    achados.sort_unstable();
    achados
}

/// Quantas escolhas há, uma opção de cada etapa, em etapas com `opcoes` opções cada (enumeração por `tuplas`).
pub fn total(opcoes: &[usize]) -> i64 {
    tuplas(opcoes).len() as i64
}

/// A pergunta não tem solução e as alternativas numéricas dizem quantidades: `quantas` é o que a força bruta achou (zero
/// para "nenhum"); cada alternativa numérica **falha** por não ser `quantas`.
pub fn confere_nenhum(p: &Pergunta, itens: &[ItemSemSolucao], quantas: usize) {
    confere_sem_solucao(p, itens, quantas > 0, |n| n == quantas as i64);
}

#[test]
fn auxiliares_do_bloco() {
    assert_eq!(total(&[2, 3, 4]), 24);
    // Sem repetir e sem 0 na frente: 5 × 4 números terminados em 0 entre 0 e 5.
    assert_eq!(numeros(&[1, 2], 2, true, false), [11, 12, 21, 22]);
    assert_eq!(numeros(&[1, 2], 2, false, false), [12, 21]);
    assert_eq!(numeros(&[0, 1], 2, true, false), [10, 11]);
    assert_eq!(numeros(&[0, 1], 2, true, true), [0, 1, 10, 11]);
    assert_eq!(numeros(&[0, 1], 2, false, true), [1, 10]);
    assert_eq!(numeros(&[0, 1, 2], 3, false, false).len(), 4);
}
