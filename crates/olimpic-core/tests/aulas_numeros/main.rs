//! Testes das aulas do bloco 1 (`aulas-numeros`): `calculo-esperto`, `estimativa-e-limites`, `soma-dos-algarismos` e
//! `contas-armadas`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito
//! recalculado por força bruta e por um segundo caminho (o método da aula), os valores de erro refeitos a partir da
//! regra de origem e as contas da exposição montadas com `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod calculo_esperto;
mod contas_armadas;
mod estimativa_e_limites;
mod soma_dos_algarismos;
