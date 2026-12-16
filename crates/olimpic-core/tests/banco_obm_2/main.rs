//! Testes do lote `banco-obm-2` (`banco/obm-2.json`, simulado 2 da OBM Nível 1, fase única). Aqui ficam os **dados** do
//! simulado: 5 questões discursivas de 50 pontos, 3 itens cada, a distribuição de tópicos, a referência de cada questão
//! e a rubrica (10, 20 e 20 pontos por item). As conferências gerais (simulado oficial, cobertura, tópicos,
//! referências, ordem de dificuldade, solução comentada por item, glifos, reações e banco com o mapa) vêm de
//! `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em `parte1.rs` (q1 a q3) e
//! `parte2.rs` (q4 e q5): o teste guarda os **dados** do enunciado, percorre o espaço **inteiro** de casos (e afirma o
//! tamanho dele) para provar que o cenário existe e que cada resposta é a única, refaz cada resposta por um segundo
//! caminho, calcula cada valor de erro pela regra do erro e confere os critérios de cada item. Os auxiliares comuns
//! estão em `tests/comum/{aulas,banco,figuras,poligonos}.rs`.
//!
//! As duas referências novas em relação ao `banco_obm_1` vêm da regra do plano comum: a união dos dois simulados fica
//! o mais perto possível do peso de cada tópico na OBM (10 vezes a fração das 45 questões da amostra). Fora do
//! `obm-1` e das três referências fixadas (2022 Q1, 2025 Q5 e 2026 Q5), os tópicos de maior peso empatam em 0,67:
//! perímetro e área, áreas por decomposição, primos e múltiplos. O desempate pelo peso geral do mapa (áreas 5,0%,
//! múltiplos 4,6%, perímetro 2,8%, primos 2,1%) deixaria múltiplos, mas a única questão livre dele (2021 Q2) tem a
//! estrutura de uma aula já existente; entram então áreas (2021 Q3) e perímetro (2018 Q1), que mantêm os números de
//! questão em ordem não decrescente.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;

use comum::banco::{confere_rubrica, itens, lista_do_banco, questao_discursiva};
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "obm-2";

/// A questão `n` do lote.
pub fn questao(n: usize) -> Questao {
    questao_discursiva(ID, n)
}

/// Distribuição: um tópico por questão, na ordem da prova (ver o doc do módulo).
const TOPICOS: [(&str, usize); 5] = [
    ("visao-espacial", 1),
    ("perimetro-e-area", 1),
    ("areas-por-decomposicao", 1),
    ("contagem-por-listagem", 1),
    ("paridade", 1),
];

/// A prova e a questão de referência de cada questão do lote (OBM, Nível 1, fase única), na ordem do simulado.
const REFERENCIAS: [(u16, u16); 5] = [(2022, 1), (2018, 1), (2021, 3), (2025, 5), (2026, 5)];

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
    // O único item sem resposta final conferida é uma prova (q5, item b).
    assert_eq!(sem_resposta, [format!("{ID}-q5/b")]);
}
