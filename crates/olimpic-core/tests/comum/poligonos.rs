//! Polígonos de vértices inteiros: a área por dois caminhos (o cadarço e a contagem de pontos de Pick) e o teste de
//! "ponto dentro do polígono". Usado pelas aulas de área (`aulas_geometria_3`) e pelos lotes do banco que calculam a
//! área de figuras desenhadas numa malha (`banco_obmep_f1_2`); o que é de uma aula ou de um lote não mora aqui.

/// Um ponto do plano, de coordenadas inteiras (os vértices dos polígonos).
pub type Ponto = (i64, i64);

/// O dobro da área pela fórmula do cadarço (soma dos produtos cruzados dos vértices vizinhos), sempre positivo.
pub fn area_dobrada(vertices: &[Ponto]) -> i64 {
    let n = vertices.len();
    let soma: i64 = (0..n)
        .map(|i| {
            let (x1, y1) = vertices[i];
            let (x2, y2) = vertices[(i + 1) % n];
            x1 * y2 - x2 * y1
        })
        .sum();
    soma.abs()
}

/// O ponto `p` está no segmento de `a` a `b` (colinear por produto cruzado e entre as pontas).
fn no_segmento(p: Ponto, a: Ponto, b: Ponto) -> bool {
    let cruzado = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    cruzado == 0
        && p.0 >= a.0.min(b.0)
        && p.0 <= a.0.max(b.0)
        && p.1 >= a.1.min(b.1)
        && p.1 <= a.1.max(b.1)
}

/// O ponto `p` está dentro do polígono (fora da borda): o raio para a direita cruza um número ímpar de lados. Só
/// inteiros, com comparação por produto cruzado.
fn dentro(p: Ponto, vertices: &[Ponto]) -> bool {
    let n = vertices.len();
    let mut impar = false;
    for i in 0..n {
        let (a, b) = (vertices[i], vertices[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) {
            // A abscissa do cruzamento é maior que `p.0`?
            let lado_a_lado = (b.0 - a.0) * (p.1 - a.1);
            let ate_o_ponto = (p.0 - a.0) * (b.1 - a.1);
            let cruza = if b.1 > a.1 {
                lado_a_lado > ate_o_ponto
            } else {
                lado_a_lado < ate_o_ponto
            };
            if cruza {
                impar = !impar;
            }
        }
    }
    impar
}

/// O ponto `p` está estritamente dentro do polígono: nem na borda nem fora.
pub fn dentro_do_poligono(p: Ponto, vertices: &[Ponto]) -> bool {
    let n = vertices.len();
    !(0..n).any(|i| no_segmento(p, vertices[i], vertices[(i + 1) % n])) && dentro(p, vertices)
}

/// O dobro da área por **contagem de pontos** (a força bruta): varre a caixa em volta, conta os pontos da borda `B` e os
/// de dentro `I`, e devolve `2 × I + B − 2`.
pub fn area_por_pontos(vertices: &[Ponto]) -> i64 {
    let n = vertices.len();
    let (x0, x1) = (
        vertices.iter().map(|v| v.0).min().expect("vértices"),
        vertices.iter().map(|v| v.0).max().expect("vértices"),
    );
    let (y0, y1) = (
        vertices.iter().map(|v| v.1).min().expect("vértices"),
        vertices.iter().map(|v| v.1).max().expect("vértices"),
    );
    let (mut borda, mut interior) = (0, 0);
    for x in x0..=x1 {
        for y in y0..=y1 {
            let p = (x, y);
            if (0..n).any(|i| no_segmento(p, vertices[i], vertices[(i + 1) % n])) {
                borda += 1;
            } else if dentro(p, vertices) {
                interior += 1;
            }
        }
    }
    2 * interior + borda - 2
}

/// O dobro da área, conferido: o cadarço e a contagem de pontos têm de dar o mesmo número.
pub fn dobro_da_area(vertices: &[Ponto]) -> i64 {
    let (cadarco, pontos) = (area_dobrada(vertices), area_por_pontos(vertices));
    assert_eq!(cadarco, pontos, "os dois caminhos divergem: {vertices:?}");
    cadarco
}

/// A área do polígono de vértices inteiros. Os dois caminhos têm de concordar e o dobro tem de ser par (área inteira).
pub fn area_do_poligono(vertices: &[Ponto]) -> i64 {
    let dobro = dobro_da_area(vertices);
    assert_eq!(
        dobro % 2,
        0,
        "área não inteira (dobro {dobro}): {vertices:?}"
    );
    dobro / 2
}
