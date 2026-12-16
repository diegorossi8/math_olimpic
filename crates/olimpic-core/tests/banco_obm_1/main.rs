//! Testes do lote `banco-obm-1` (`banco/obm-1.json`, simulado 1 da OBM Nível 1, fase única). Aqui ficam os **dados** do
//! simulado: 5 questões discursivas de 50 pontos, 3 itens cada, a distribuição de tópicos, a referência de cada questão
//! e a rubrica (10, 20 e 20 pontos por item). As conferências gerais (simulado oficial, cobertura, tópicos,
//! referências, ordem de dificuldade, solução comentada por item, glifos, reações e banco com o mapa) vêm de
//! `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em `parte1.rs` (q1 a q3) e
//! `parte2.rs` (q4 e q5): o teste guarda os **dados** do enunciado, percorre o espaço **inteiro** de casos (e afirma o
//! tamanho dele) para provar que o cenário existe e que cada resposta é a única, refaz cada resposta por um segundo
//! caminho, calcula cada valor de erro pela regra do erro e confere os critérios de cada item. Os auxiliares comuns
//! estão em `tests/comum/{aulas,banco}.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;

use comum::banco::{confere_rubrica, itens, lista_do_banco, questao_discursiva};
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "obm-1";

/// A questão `n` do lote.
pub fn questao(n: usize) -> Questao {
    questao_discursiva(ID, n)
}

/// Distribuição: as 25 questões da OBM N1 na amostra do mapa (2022 a 2026) vezes 0,2, maior resto; o empate em 0,4
/// entre `multiplos-e-divisores` e `maximos-e-minimos` vai para o segundo, porque as duas questões de
/// `multiplos-e-divisores` já são referência de aulas. Na ordem da prova.
const TOPICOS: [(&str, usize); 5] = [
    ("contagem-por-listagem", 1),
    ("figuras-e-angulos", 1),
    ("torneios-e-pontuacao", 1),
    ("maximos-e-minimos", 1),
    ("sistema-decimal-e-algarismos", 1),
];

/// A prova e a questão de referência de cada questão do lote (OBM, Nível 1, fase única), na ordem do simulado.
const REFERENCIAS: [(u16, u16); 5] = [(2024, 2), (2024, 3), (2022, 4), (2026, 4), (2022, 5)];

// O simulado inteiro: 5 questões discursivas de 50 pontos (`Estilo::Obm.formato()`), 3 itens cada.
testes_gerais_do_lote!(discursivo: ID, Estilo::Obm, TOPICOS, itens = 3, referencias = REFERENCIAS);

#[test]
fn rubrica_do_lote() {
    // Em toda questão os itens valem 10, 20 e 20 pontos, e o critério `resposta` vale 4, 5 e 5.
    let v = lista_do_banco(ID);
    let sem_resposta = confere_rubrica(v.lista(), &[10, 20, 20], &[4, 5, 5]);
    let itens_total: usize = v.lista().questoes.iter().map(|q| itens(q).len()).sum();
    assert_eq!(itens_total, 15);
    assert_eq!(itens_total - sem_resposta.len(), 14);
    // O único item sem resposta final conferida é uma prova (q3, item b).
    assert_eq!(sem_resposta, [format!("{ID}-q3/b")]);
}
