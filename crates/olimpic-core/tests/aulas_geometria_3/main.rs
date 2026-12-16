//! Testes das aulas do bloco 12 (`aulas-geometria-3`): `area-do-triangulo` e `cortar-e-completar` (tópico
//! `areas-por-decomposicao`), `pilhas-de-cubos` e `planificacoes-e-dados` (tópico `visao-espacial`). Cada aula tem o seu
//! módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito recalculado por força bruta (a área de
//! polígonos por contagem de pontos, cubos como conjuntos, o cubo rolando sobre a planificação), um segundo caminho (o
//! método da aula), os valores de erro refeitos a partir da regra de origem e as contas da exposição montadas com
//! `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`; a área de um polígono de vértices inteiros por
//! dois caminhos (que as duas aulas de área e os lotes do banco dividem) está em `tests/comum/poligonos.rs`.

#[path = "../comum/mod.rs"]
mod comum;

mod area_do_triangulo;
mod cortar_e_completar;
mod pilhas_de_cubos;
mod planificacoes_e_dados;

pub use comum::poligonos::{
    Ponto, area_do_poligono, area_dobrada, area_por_pontos, dentro_do_poligono, dobro_da_area,
};

#[test]
fn area_por_dois_caminhos() {
    // O triângulo de base 8 e altura 6, com o pé da altura a 3 da ponta esquerda.
    let triangulo = [(0, 0), (8, 0), (3, 6)];
    assert_eq!(area_do_poligono(&triangulo), 24);
    // Um L: o retângulo 8 por 6 sem o canto de cima à direita, 3 por 2.
    let ele = [(0, 0), (8, 0), (8, 4), (5, 4), (5, 6), (0, 6)];
    assert_eq!(area_do_poligono(&ele), 42);
    // O quadrado inclinado de lado 5 (um quadrado 7 por 7 com os pontos a 3 dos cantos).
    let inclinado = [(3, 0), (7, 3), (4, 7), (0, 4)];
    assert_eq!(area_do_poligono(&inclinado), 25);
    // Os dois caminhos concordam também na orientação contrária, e a contagem de pontos vê B e I de verdade.
    let contrario: Vec<Ponto> = inclinado.iter().rev().copied().collect();
    assert_eq!(area_do_poligono(&contrario), 25);
    assert_eq!(area_por_pontos(&triangulo), area_dobrada(&triangulo));
}

#[test]
#[should_panic(expected = "área não inteira")]
fn area_impar_nao_passa() {
    // O dobro da área é 1: a área é meio quadradinho.
    area_do_poligono(&[(0, 0), (1, 0), (0, 1)]);
}
