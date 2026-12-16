//! Testes das aulas do bloco 8 (`aulas-contagem-2`): `casos-e-conjuntos`, `torneios-e-pontos` e `casa-dos-pombos`. Cada
//! aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito recalculado por enumeração
//! (força bruta) e por um segundo caminho (o método da aula), os valores de erro refeitos a partir da regra de origem e
//! as contas da exposição montadas com `format!`. Os auxiliares comuns (`tuplas`, `combinacoes`, `so_um`...) estão em
//! `tests/comum/aulas.rs`; o que é de uma aula só fica no módulo dela.

#[path = "../comum/mod.rs"]
mod comum;

mod casa_dos_pombos;
mod casos_e_conjuntos;
mod torneios_e_pontos;

/// Uma contagem (`usize`) como número de resposta (`i64`): usada pelos três módulos.
fn i(n: usize) -> i64 {
    n as i64
}
