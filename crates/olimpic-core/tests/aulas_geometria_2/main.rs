//! Testes das aulas do bloco 11 (`aulas-geometria-2`): `cobrir-tabuleiros`, `pilhas-e-camadas` e `girar-e-espelhar`.
//! Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito recalculado por força
//! bruta (tabuleiros por busca de coberturas, pilhas por subconjuntos, folhas por matrizes) e por um segundo caminho (o
//! método da aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição montadas com
//! `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`; o que é de uma aula só fica no módulo dela.

#[path = "../comum/mod.rs"]
mod comum;

mod cobrir_tabuleiros;
mod girar_e_espelhar;
mod pilhas_e_camadas;
