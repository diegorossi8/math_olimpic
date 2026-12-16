//! Testes do lote `banco-obmep-f2-2` (`banco/obmep-f2-2.json`, simulado 2 da OBMEP Nível 1, 2ª fase). Aqui ficam os
//! **dados** do simulado: 6 questões discursivas de 20 pontos, 3 itens cada, a distribuição de tópicos, as referências
//! e a rubrica (6, 7 e 7 pontos por item). As conferências gerais (simulado oficial, cobertura, tópicos, referências,
//! ordem de dificuldade, solução comentada por item, glifos, reações e banco com o mapa) vêm de
//! `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em `parte1.rs` (q1 a q3) e
//! `parte2.rs` (q4 a q6): o teste guarda os **dados** do enunciado (ou lê a figura do JSON), **monta o cenário** e
//! prova por força bruta que ele existe e que cada resposta é a única, refaz cada resposta por um segundo caminho,
//! calcula cada valor de erro pela regra do erro e confere os critérios de cada item. Os auxiliares comuns estão em
//! `tests/comum/{aulas,banco,figuras,poligonos}.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;

use comum::banco::{confere_rubrica, itens, lista_do_banco, questao_discursiva};
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "obmep-f2-2";

/// A questão `n` do lote.
pub fn questao(n: usize) -> Questao {
    questao_discursiva(ID, n)
}

/// As palavras de cada linha de uma figura em tabela (letras ou números separados por brancos). Serve a q1 (cartão de
/// carimbos com as somas na última linha) e a q6 (tabuleiro de letras): os dois testes comparam a figura do JSON com as
/// suas constantes.
pub fn celulas(figura: &str) -> Vec<Vec<&str>> {
    figura
        .lines()
        .map(|linha| linha.split_whitespace().collect())
        .collect()
}

/// Distribuição: as 30 questões da 2ª fase da OBMEP N1 na amostra do mapa (2021 a 2025) vezes 0,4, junto com o lote 1
/// (contagem 2, lógica 2, múltiplos 2, divisão 2, áreas 2, equações 1, paridade 1), na ordem da prova.
const TOPICOS: [(&str, usize); 6] = [
    ("logica-e-deducao", 1),
    ("divisao-e-restos", 1),
    ("multiplos-e-divisores", 1),
    ("areas-por-decomposicao", 1),
    ("paridade", 1),
    ("contagem-por-listagem", 1),
];

/// A referência de cada questão, `(ano, número)` da 2ª fase, na ordem do simulado (não decrescem).
const REFERENCIAS: [(u16, u16); 6] = [
    (2022, 1),
    (2022, 2),
    (2023, 3),
    (2025, 5),
    (2023, 6),
    (2022, 6),
];

// O simulado inteiro: 6 questões discursivas de 20 pontos (`Estilo::ObmepF2.formato()`), 3 itens cada.
testes_gerais_do_lote!(
    discursivo: ID,
    Estilo::ObmepF2,
    TOPICOS,
    itens = 3,
    referencias = REFERENCIAS
);

#[test]
fn rubrica_do_lote() {
    // Em toda questão os itens valem 6, 7 e 7 pontos, e todo critério `resposta` vale 2.
    let v = lista_do_banco(ID);
    let sem_resposta = confere_rubrica(v.lista(), &[6, 7, 7], &[2, 2, 2]);
    let itens_total: usize = v.lista().questoes.iter().map(|q| itens(q).len()).sum();
    assert_eq!(itens_total - sem_resposta.len(), 16);
    // Os dois itens sem resposta final conferida são explicações (q4 e q6, item b).
    assert_eq!(sem_resposta, [format!("{ID}-q4/b"), format!("{ID}-q6/b")]);
}
