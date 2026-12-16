//! Testes das aulas do bloco 14 (`aulas-proporcao`): `razao-e-regra-de-tres`, `escala-e-velocidade`, `tabelas-e-media` e
//! `soma-e-razao`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta (valores `Fr`
//! exatos, nunca `f64`), o gabarito recalculado por contagem (centésimos varridos, quilômetros somados minuto a minuto,
//! pedaços passados de um valor a outro, partes varridas uma a uma) e por um segundo caminho (o método da aula), os valores
//! de erro refeitos a partir da regra de origem e as contas da exposição montadas com `format!`. Os auxiliares comuns,
//! inclusive a fração exata `Fr` e `soma_de`, estão em `tests/comum/aulas.rs`; nada é dividido só dentro do bloco.

#[path = "../comum/mod.rs"]
mod comum;

mod escala_e_velocidade;
mod razao_e_regra_de_tres;
mod soma_e_razao;
mod tabelas_e_media;
