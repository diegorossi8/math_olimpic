//! Testes do lote `banco-obmep-f1-1` (`banco/obmep-f1-1.json`, simulado 1 da OBMEP Nível 1, 1ª fase). Aqui ficam os
//! **dados** do simulado: 20 questões objetivas de 1 ponto, a distribuição de tópicos e as letras do gabarito. As
//! conferências gerais (simulado oficial, cobertura em ordem, tópicos, referências da amostra e inéditas, ordem de
//! dificuldade, letras, glifos, reações e banco com o mapa) vêm de `testes_gerais_do_lote!`, em `tests/comum/banco.rs`.
//! Cada questão tem o seu `#[test]` em `parte1.rs` a `parte4.rs`: o teste guarda os **dados** do enunciado,
//! **recalcula** o gabarito por força bruta e por um segundo caminho, e calcula cada valor de erro previsto pela regra
//! do erro. Os auxiliares comuns estão em `tests/comum/{aulas,banco}.rs`; o que as quatro partes dividem fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;
mod parte3;
mod parte4;

pub use comum::banco::{confere_erros_ligados, sem_sufixo};
use olimpic_core::aula::Pergunta;
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "obmep-f1-1";

/// A questão `n` do lote e a mesma como [`Pergunta`] (para os `confere_*` das aulas).
pub fn questao(n: usize) -> (Questao, Pergunta) {
    comum::banco::questao(ID, n)
}

/// Os valores de enunciado de uma lista de nomes e números (`"Ana tem 25"`), para `confere_enunciado`.
pub fn frases(itens: &[(&str, i64)], meio: &str) -> Vec<String> {
    itens.iter().map(|(n, v)| format!("{n}{meio}{v}")).collect()
}

/// Distribuição: as 100 questões da 1ª fase da OBMEP N1 na amostra do mapa vezes 0,2, arredondado (as 5 de
/// `operacoes-e-calculo-esperto` já são referência de aulas, e a vaga foi para `equacoes-e-balancas`).
const TOPICOS: [(&str, usize); 15] = [
    ("logica-e-deducao", 3),
    ("equacoes-e-balancas", 3),
    ("fracoes", 2),
    ("quebra-cabecas-visuais", 1),
    ("areas-por-decomposicao", 1),
    ("visao-espacial", 1),
    ("divisao-e-restos", 1),
    ("perimetro-e-area", 1),
    ("principio-multiplicativo", 1),
    ("padroes-e-sequencias", 1),
    ("simetria-e-transformacoes", 1),
    ("contagem-por-listagem", 1),
    ("galinhas-e-coelhos", 1),
    ("tabelas-graficos-e-media", 1),
    ("paridade", 1),
];

// O simulado inteiro: 20 questões objetivas de 1 ponto, cada letra correta 4 vezes.
testes_gerais_do_lote!(objetivo: ID, Estilo::ObmepF1, TOPICOS, letras = [4; 5]);
