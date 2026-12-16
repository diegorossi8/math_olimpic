//! Testes do lote `banco-obmep-f1-2` (`banco/obmep-f1-2.json`, simulado 2 da OBMEP Nível 1, 1ª fase). Aqui ficam os
//! **dados** do simulado: 20 questões objetivas de 1 ponto, a distribuição de tópicos, as referências (todas inéditas)
//! e as letras do gabarito. As conferências gerais (simulado oficial, cobertura em ordem, tópicos, referências da
//! amostra e inéditas, ordem de dificuldade, letras, glifos, reações e banco com o mapa) vêm de
//! `testes_gerais_do_lote!`, em `tests/comum/banco.rs`. Cada questão tem o seu `#[test]` em `parte1.rs` a `parte4.rs`:
//! o teste guarda os **dados** do enunciado (ou lê a figura do próprio JSON), **recalcula** o gabarito por força bruta
//! e por um segundo caminho, afirma o tamanho do espaço percorrido e calcula cada valor de erro previsto pela regra do
//! erro. Os auxiliares comuns estão em `tests/comum/{aulas,banco,figuras}.rs`; o que mais de uma parte divide fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

mod parte1;
mod parte2;
mod parte3;
mod parte4;

use comum::aulas::Fr;
pub use comum::banco::confere_erros_ligados;
use olimpic_core::aula::Pergunta;
use olimpic_core::banco::{Estilo, Questao};

const ID: &str = "obmep-f1-2";

/// A questão `n` do lote e a mesma como [`Pergunta`] (para os `confere_*` das aulas).
pub fn questao(n: usize) -> (Questao, Pergunta) {
    comum::banco::questao(ID, n)
}

/// Distribuição do simulado 2: a união com o simulado 1 fica perto do peso de cada tópico na amostra da OBMEP N1
/// (as frações e a contagem já estão no lote 1 ou nas aulas; ver `docs/planos/banco-lotes-2.md`).
const TOPICOS: [(&str, usize); 8] = [
    ("logica-e-deducao", 5),
    ("equacoes-e-balancas", 3),
    ("divisao-e-restos", 3),
    ("quebra-cabecas-visuais", 3),
    ("areas-por-decomposicao", 2),
    ("perimetro-e-area", 2),
    ("visao-espacial", 1),
    ("simetria-e-transformacoes", 1),
];

/// A referência de cada questão, `(ano, número)` na OBMEP N1 1ª fase, na ordem do simulado (número não decrescente).
const REFERENCIAS: [(u16, u16); 20] = [
    (2019, 1),
    (2025, 2),
    (2024, 2),
    (2023, 3),
    (2022, 4),
    (2022, 5),
    (2024, 7),
    (2022, 8),
    (2022, 9),
    (2022, 11),
    (2023, 11),
    (2022, 12),
    (2024, 13),
    (2022, 14),
    (2023, 15),
    (2025, 15),
    (2019, 16),
    (2025, 18),
    (2024, 19),
    (2019, 20),
];

// O simulado inteiro: 20 questões objetivas de 1 ponto, cada letra correta 4 vezes.
testes_gerais_do_lote!(
    objetivo: ID,
    Estilo::ObmepF1,
    TOPICOS,
    letras = [4; 5],
    referencias = REFERENCIAS
);

pub use comum::poligonos::{Ponto, area_do_poligono};

/// A área de um polígono de vértices na malha como [`Fr`] (a de `comum::poligonos`: o cadarço e a contagem de pontos
/// de Pick têm de concordar, e o dobro da área tem de ser par). Serve às questões de área (q08, q16, q20).
pub fn area_em_fr(poligono: &[Ponto]) -> Fr {
    Fr::de(area_do_poligono(poligono))
}

/// O ponto médio do segmento de `u` a `v`; os dois pontos têm de dar um ponto da malha (soma das coordenadas par).
/// Serve às questões de área (q08 e q16), cujos pontos médios caem todos na malha.
pub fn ponto_medio(u: Ponto, v: Ponto) -> Ponto {
    assert!(
        (u.0 + v.0).rem_euclid(2) == 0 && (u.1 + v.1).rem_euclid(2) == 0,
        "ponto médio fora da malha"
    );
    ((u.0 + v.0) / 2, (u.1 + v.1) / 2)
}
