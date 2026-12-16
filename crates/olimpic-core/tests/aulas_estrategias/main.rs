//! Testes das aulas do bloco 9 (`aulas-estrategias`): `jogos-de-estrategia` e `maior-e-menor-possivel`. Cada aula tem
//! o seu módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito recalculado por busca (no jogo) ou
//! por enumeração (nas distribuições, nos números formados, nos pontos da rua) e por um segundo caminho (o método da
//! aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição montadas com `format!`. Os
//! auxiliares (`permutacoes`, `combinacoes`, `so_um`, `lista`, as alternativas de problema sem solução...) estão em
//! `tests/comum/aulas.rs`; este bloco não tem auxiliar próprio além dos testes abaixo.

#[path = "../comum/mod.rs"]
mod comum;

mod jogos_de_estrategia;
mod maior_e_menor_possivel;

use comum::aulas::{ItemSemSolucao, erros_dos_itens_sem_solucao, inteiro, numero_de};

#[test]
fn auxiliares_comuns_usados_pelo_bloco() {
    let itens: [ItemSemSolucao; 2] = [("3", Some(3), Some("e-x")), ("Nenhum", None, None)];
    assert_eq!(
        erros_dos_itens_sem_solucao(&itens),
        [("e-x".to_string(), Some(inteiro(3)))]
    );
    assert_eq!(numero_de(&[4, 0, 7]), 407);
}
