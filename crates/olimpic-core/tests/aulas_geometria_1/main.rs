//! Testes das aulas do bloco 10 (`aulas-geometria-1`): `angulos-numa-volta`, `angulos-dos-poligonos` e
//! `perimetro-e-area`. Cada aula tem o seu módulo: uma tabela de casos com os **dados** de cada pergunta, o gabarito
//! recalculado por medida (os ângulos saem de pontos no plano, nunca da regra da aula) ou por contagem casa a casa (o
//! perímetro), um segundo caminho (o método da aula), os valores de erro refeitos a partir da regra de origem e as contas
//! da exposição montadas com `format!`. Os auxiliares comuns estão em `tests/comum/aulas.rs`; o que as duas aulas de
//! ângulos dividem (pôr pontos na volta e medir o ângulo entre eles) fica aqui.

#[path = "../comum/mod.rs"]
mod comum;

mod angulos_dos_poligonos;
mod angulos_numa_volta;
mod perimetro_e_area;

/// O centro das figuras (o relógio, a roda, o polígono regular): a origem do plano.
pub const ORIGEM: (f64, f64) = (0.0, 0.0);

/// O ponto do plano a `graus` graus do eixo x, numa circunferência de raio 1 (sentido anti-horário).
pub fn ponto_da_volta(graus: f64) -> (f64, f64) {
    let radianos = graus.to_radians();
    (radianos.cos(), radianos.sin())
}

/// O menor ângulo, em graus, em `vertice` entre as semirretas que vão a `p` e a `q`: de 0 a 180, sem arredondar.
pub fn angulo_medido(p: (f64, f64), vertice: (f64, f64), q: (f64, f64)) -> f64 {
    let (ux, uy) = (p.0 - vertice.0, p.1 - vertice.1);
    let (vx, vy) = (q.0 - vertice.0, q.1 - vertice.1);
    let produto_vetorial = ux * vy - uy * vx;
    let produto_escalar = ux * vx + uy * vy;
    produto_vetorial.abs().atan2(produto_escalar).to_degrees()
}

/// Como [`angulo_medido`], mas inteiro: o valor tem de estar a menos de 1e-9 de um inteiro, senão o teste falha.
pub fn angulo(p: (f64, f64), vertice: (f64, f64), q: (f64, f64)) -> i64 {
    inteiro_exato(angulo_medido(p, vertice, q))
}

/// O valor `x` tem de estar a menos de 1e-9 de um inteiro, e vira `i64`; senão o teste falha.
pub fn inteiro_exato(x: f64) -> i64 {
    assert!((x - x.round()).abs() < 1e-9, "{x} não é inteiro");
    x.round() as i64
}

#[test]
fn angulo_mede_reto_raso_e_sessenta() {
    let origem = ORIGEM;
    // Reto: as semirretas para 0 e 90 graus.
    assert_eq!(
        angulo(ponto_da_volta(0.0), origem, ponto_da_volta(90.0)),
        90
    );
    // Raso: 0 e 180 graus, em linha reta.
    assert_eq!(
        angulo(ponto_da_volta(0.0), origem, ponto_da_volta(180.0)),
        180
    );
    // Sessenta: o menor ângulo, também quando o outro lado da volta é o que passa de 180.
    assert_eq!(
        angulo(ponto_da_volta(30.0), origem, ponto_da_volta(90.0)),
        60
    );
    assert_eq!(
        angulo(ponto_da_volta(-30.0), origem, ponto_da_volta(-90.0)),
        60
    );
    assert_eq!(
        angulo(ponto_da_volta(10.0), origem, ponto_da_volta(310.0)),
        60
    );
    // Um ângulo que não é inteiro sai de `angulo_medido`, com o valor exato.
    let sete_partes = angulo_medido(ponto_da_volta(0.0), origem, ponto_da_volta(360.0 / 7.0));
    assert!((sete_partes - 360.0 / 7.0).abs() < 1e-9);
    // E `angulo` recusa o que não é inteiro: o teste falharia em vez de arredondar.
    let recusa = std::panic::catch_unwind(|| {
        angulo(ponto_da_volta(0.0), (0.0, 0.0), ponto_da_volta(360.0 / 7.0))
    });
    assert!(recusa.is_err());
}
