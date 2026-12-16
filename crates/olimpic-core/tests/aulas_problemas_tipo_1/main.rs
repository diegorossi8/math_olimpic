//! Testes das aulas do bloco 3 (`aulas-problemas-tipo-1`) que não são a piloto: `soma-e-diferenca` e
//! `plantio-de-arvores`. (A piloto `galinhas-e-coelhos` tem o teste dela, `tests/aula_piloto.rs`.) Cada aula tem o seu
//! módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito recalculado por força bruta e por um segundo
//! caminho (o método da aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição montadas
//! com `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod plantio_de_arvores;
mod soma_e_diferenca;
