//! `aulas/angulos-dos-poligonos.json`: a soma dos ângulos de triângulos e polígonos, o polígono regular e o triângulo
//! isósceles. Os ângulos **saem de pontos no plano** (os vértices do polígono regular estão numa circunferência, e cada
//! ângulo é medido com `atan2`); a regra da aula (`(N − 2) × 180 ÷ N`, `180 − virada`, `(180 − topo) ÷ 2`) é o segundo
//! caminho. Os triângulos de ângulos inteiros são todos listados, e os erros saem da regra de cada um: cortar em N
//! triângulos, trocar o ângulo de dentro pela virada, não dividir a base do isósceles e somar 360 no triângulo.

use crate::comum::aulas::Caso::{Alts, Num, Proprio};
use crate::comum::aulas::*;
use crate::{ORIGEM, angulo, angulo_medido, inteiro_exato, ponto_da_volta};
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, Pergunta,
};

const ID: &str = "angulos-dos-poligonos";

const NTRI: &str = "e-n-triangulos";
const VIRADA: &str = "e-virada-e-angulo";
const BASE: &str = "e-base-isosceles";
const SOMA360: &str = "e-soma-360";

// ---------------------------------------------------------------------------------------------------------------
// As figuras, medidas no plano
// ---------------------------------------------------------------------------------------------------------------

/// Os vértices do polígono regular de `n` lados, a `360 × k ÷ n` graus numa circunferência de raio 1.
fn regular(n: i64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| ponto_da_volta(360.0 * k as f64 / n as f64))
        .collect()
}

/// O ângulo de dentro do polígono (dado pelos vértices, em ordem) no vértice `k`, sem arredondar.
fn canto(vertices: &[(f64, f64)], k: usize) -> f64 {
    let n = vertices.len();
    angulo_medido(
        vertices[(k + n - 1) % n],
        vertices[k],
        vertices[(k + 1) % n],
    )
}

/// O ângulo interno do polígono regular de `n` lados, sem arredondar (só é inteiro quando 360 é múltiplo de `n`).
fn interno_medido(n: i64) -> f64 {
    canto(&regular(n), 0)
}

/// O ângulo interno do polígono regular de `n` lados, inteiro.
fn interno(n: i64) -> i64 {
    inteiro_exato(interno_medido(n))
}

/// A soma dos ângulos internos do polígono regular de `n` lados: os `n` ângulos medidos, um a um.
fn soma_medida(n: i64) -> i64 {
    let vertices = regular(n);
    inteiro_exato((0..n as usize).map(|k| canto(&vertices, k)).sum())
}

/// Os triângulos (0, k, k + 1) de `regular(n)`, que cortam o polígono a partir do vértice 0. Cada um soma 180 graus e
/// todos juntos somam o mesmo que os ângulos do polígono. Devolve quantos são.
fn leque(n: i64) -> i64 {
    let vertices = regular(n);
    let mut total = 0.0;
    let mut quantos = 0;
    for k in 1..n as usize - 1 {
        let triangulo = [vertices[0], vertices[k], vertices[k + 1]];
        let soma: f64 = (0..3)
            .map(|i| angulo_medido(triangulo[(i + 2) % 3], triangulo[i], triangulo[(i + 1) % 3]))
            .sum();
        assert!((soma - 180.0).abs() < 1e-9, "o triângulo {k} soma {soma}");
        total += soma;
        quantos += 1;
    }
    assert_eq!(inteiro_exato(total), soma_medida(n));
    quantos
}

/// O vértice 0 do polígono regular de `n` lados e a ponta do quadrado construído sobre o lado (0, 1), para o lado do
/// centro: o quadrado tem o lado do polígono, e a ponta é a que sai do vértice 0.
fn quadrado_dentro_do_lado(n: i64) -> ((f64, f64), (f64, f64)) {
    let vertices = regular(n);
    let (p0, p1) = (vertices[0], vertices[1]);
    let lado = (p1.0 - p0.0, p1.1 - p0.1);
    let normal = (-lado.1, lado.0);
    let meio = ((p0.0 + p1.0) / 2.0, (p0.1 + p1.1) / 2.0);
    // Para o lado do centro (a origem): o produto da normal com (origem − meio) é positivo.
    let sinal = if normal.0 * (ORIGEM.0 - meio.0) + normal.1 * (ORIGEM.1 - meio.1) > 0.0 {
        1.0
    } else {
        -1.0
    };
    (p0, (p0.0 + sinal * normal.0, p0.1 + sinal * normal.1))
}

/// O ângulo, no vértice 0, entre o lado do quadrado construído dentro do polígono sobre o lado (0, 1) e o lado (0, n − 1).
fn quadrado_dentro(n: i64) -> i64 {
    let (p0, ponta) = quadrado_dentro_do_lado(n);
    angulo(ponta, p0, regular(n)[n as usize - 1])
}

/// Os dois ângulos da base do triângulo isósceles que fecha o quadrado: vértice 0, ponta do quadrado e vértice n − 1
/// (os lados que saem do vértice 0 são iguais).
fn base_do_triangulo_do_quadrado(n: i64) -> (i64, i64) {
    let (p0, ponta) = quadrado_dentro_do_lado(n);
    let outro = regular(n)[n as usize - 1];
    (angulo(p0, ponta, outro), angulo(p0, outro, ponta))
}

/// Os triângulos de ângulos inteiros positivos (a ≤ b ≤ c, a + b + c = 180).
fn triangulos() -> Vec<[i64; 3]> {
    let mut todos = Vec::new();
    for a in 1..=60 {
        for b in a..=(180 - a) / 2 {
            todos.push([a, b, 180 - a - b]);
        }
    }
    assert!(todos.iter().all(|t| t[0] <= t[1] && t[1] <= t[2]));
    todos
}

/// Dois dos ângulos são iguais.
fn isosceles(t: &[i64; 3]) -> bool {
    t[0] == t[1] || t[1] == t[2]
}

/// Os maiores ângulos possíveis de um triângulo isósceles que tem um ângulo de `x` graus, em ordem crescente.
fn maiores_do_isosceles_com(x: i64) -> Vec<i64> {
    let mut maiores: Vec<i64> = triangulos()
        .iter()
        .filter(|t| isosceles(t) && t.contains(&x))
        .map(|t| t[2])
        .collect();
    maiores.sort_unstable();
    maiores.dedup();
    maiores
}

/// Os ângulos iguais de um triângulo isósceles cujo terceiro ângulo (o do topo, entre os lados iguais) mede `topo`.
fn bases_do_isosceles_com_topo(topo: i64) -> Vec<i64> {
    triangulos()
        .iter()
        .filter(|t| isosceles(t))
        .filter_map(|t| {
            let (par, outro) = if t[0] == t[1] {
                (t[0], t[2])
            } else {
                (t[1], t[0])
            };
            (outro == topo).then_some(par)
        })
        .collect()
}

/// O ângulo da ponta da casinha, medido: o quadrado (0, 0)–(1, 1), o triângulo equilátero sobre o lado de cima com a
/// ponta em (1/2, 1 + √3/2); o ângulo, em (0, 0), entre a ponta e o lado de baixo.
fn casinha() -> i64 {
    angulo(ponta_da_casinha(), (0.0, 0.0), (1.0, 0.0))
}

fn ponta_da_casinha() -> (f64, f64) {
    (0.5, 1.0 + 3.0_f64.sqrt() / 2.0)
}

#[test]
fn as_medidas_e_as_buscas_acham_o_que_se_espera() {
    assert_eq!((interno(3), interno(4), interno(6)), (60, 90, 120));
    assert_eq!(interno(10), 144);
    // O heptágono não tem ângulo inteiro, mas a soma sim.
    assert!((interno_medido(7) - 900.0 / 7.0).abs() < 1e-9);
    assert_eq!(soma_medida(7), 900);
    assert_eq!(leque(7), 5);
    assert_eq!(quadrado_dentro(6), 30);
    assert_eq!(triangulos().first(), Some(&[1, 1, 178]));
    assert_eq!(triangulos().last(), Some(&[60, 60, 60]));
    assert_eq!(maiores_do_isosceles_com(40), [70, 100]);
    assert_eq!(bases_do_isosceles_com_topo(50), [65]);
    assert_eq!(casinha(), 75);
}

// ---------------------------------------------------------------------------------------------------------------
// As regras de origem dos erros
// ---------------------------------------------------------------------------------------------------------------

/// `e-n-triangulos`: um triângulo por lado em vez de dois a menos: a soma que sai.
fn soma_com_n_triangulos(n: i64) -> i64 {
    n * 180
}

/// `e-n-triangulos`: o ângulo interno que sai dividindo essa soma pelos `n` ângulos.
fn interno_com_n_triangulos(n: i64) -> i64 {
    soma_com_n_triangulos(n) / n
}

/// `e-soma-360`: a soma que sai com 360 por triângulo (são `n − 2`, contados pelo leque).
fn soma_com_360(n: i64) -> i64 {
    leque(n) * 360
}

/// `e-virada-e-angulo`: o ângulo de dentro no lugar da virada, ou a virada no lugar do ângulo de dentro.
fn trocado(x: i64) -> i64 {
    180 - x
}

/// `e-virada-e-angulo`: a soma das `n` viradas (a volta), no lugar da soma dos ângulos internos.
fn soma_das_viradas(n: i64) -> i64 {
    n * (180 - interno(n))
}

/// `e-base-isosceles`: o que sobra depois do topo, sem dividir entre os dois ângulos iguais.
fn base_sem_dividir(topo: i64) -> i64 {
    180 - topo
}

/// `e-soma-360`: a base do isósceles com a soma 360 no lugar de 180.
fn base_com_360(topo: i64) -> i64 {
    (360 - topo) / 2
}

/// `e-soma-360`: o terceiro ângulo com a soma 360 no lugar de 180.
fn terceiro_com_360(a: i64, b: i64) -> i64 {
    360 - a - b
}

/// A regra de origem de um erro, para o polígono regular de `n` lados (`v-regra`), em `f64`.
fn erro_de(id: &str, n: i64) -> f64 {
    match id {
        VIRADA => 180.0 - interno_medido(n),
        SOMA360 => soma_com_360(n) as f64 / n as f64,
        NTRI => interno_com_n_triangulos(n) as f64,
        _ => panic!("erro desconhecido: {id}"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Dados das perguntas
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: o hexágono regular.
const HEXAGONO: i64 = 6;
/// O problema novo da exploração: o decágono regular.
const DECAGONO: i64 = 10;
/// O pentágono do segundo exemplo.
const PENTAGONO: i64 = 5;
/// O caminho inverso da exposição: ângulos de 140 graus.
const ANGULO_INVERSO: i64 = 140;
/// `ex-lados`: ângulos de 156 graus.
const ANGULO_EX_LADOS: i64 = 156;
/// `v-isosceles-40`: o ângulo dado.
const ISOSCELES: i64 = 40;
/// `v-onze-lados`: a soma dada.
const SOMA_DADA: i64 = 1620;
/// `s-isosceles-50`: o ângulo entre os lados iguais.
const TOPO: i64 = 50;
/// `s-terceiro`: os dois ângulos dados.
const DOIS_ANGULOS: (i64, i64) = (35, 85);
/// `p-quatro-vertices`: o polígono de 12 lados.
const DOZE: i64 = 12;

/// Uma alternativa de `v-isosceles-40`: o texto, os maiores ângulos que ela diz e o erro.
type ItemDosMaiores = (&'static str, &'static [i64], Option<&'static str>);

/// `v-isosceles-40`, na ordem do JSON.
const ALTERNATIVAS_DO_ISOSCELES: [ItemDosMaiores; 5] = [
    ("Só 70 graus", &[70], None),
    ("Só 140 graus", &[140], Some(BASE)),
    ("Só 100 graus", &[100], None),
    ("Só 160 graus", &[160], Some(SOMA360)),
    ("Pode ser 70 ou 100 graus", &[70, 100], None),
];

/// `v-dois-retos`, na ordem do JSON: (texto, o ângulo que diz ou `None` para "Nenhum...", erro).
const ALTERNATIVAS_DOS_RETOS: [ItemSemSolucao; 5] = [
    ("30", Some(30), None),
    ("45", Some(45), None),
    ("90", Some(90), None),
    ("Nenhum valor: 90 + 90 já dá 180", None, None),
    ("180", Some(180), Some(SOMA360)),
];

/// A fórmula de uma alternativa de `v-regra`: o ângulo, dado `n`.
type FormulaDoPoligono = fn(f64) -> f64;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDoPoligono, Option<&str>); 5] = [
    ("360 ÷ N", |n| 360.0 / n, Some(VIRADA)),
    (
        "(N − 2) × 360 ÷ N",
        |n| (n - 2.0) * 360.0 / n,
        Some(SOMA360),
    ),
    ("(N − 2) × 180 ÷ N", |n| (n - 2.0) * 180.0 / n, None),
    ("N × 180 ÷ N", |n| n * 180.0 / n, Some(NTRI)),
    ("(N − 2) × 180", |n| (n - 2.0) * 180.0, None),
];

/// O único `n` de 3 a 60 com o ângulo interno igual a `graus`.
fn lados_do_angulo(graus: i64) -> i64 {
    so_um(
        (3..=60)
            .filter(|n| (interno_medido(*n) - graus as f64).abs() < 1e-9)
            .collect(),
    )
}

/// O único `n` de 3 a 30 com a soma dos ângulos internos igual a `soma`.
fn lados_da_soma(soma: i64) -> i64 {
    so_um((3..=30).filter(|n| soma_medida(*n) == soma).collect())
}

/// O terceiro ângulo do triângulo de ângulos inteiros que tem `a` e `b`.
fn terceiro_angulo(a: i64, b: i64) -> i64 {
    so_um(
        triangulos()
            .iter()
            .filter(|t| t.contains(&a) && t.contains(&b))
            .map(|t| {
                let mut resto = t.to_vec();
                resto.remove(resto.iter().position(|x| *x == a).expect("a"));
                resto.remove(resto.iter().position(|x| *x == b).expect("b"));
                resto[0]
            })
            .collect(),
    )
}

/// O ângulo de cada vértice do triângulo equilátero, o único triângulo da lista com os três iguais.
fn angulo_do_equilatero() -> i64 {
    so_um(
        triangulos()
            .iter()
            .filter(|t| t[0] == t[2])
            .map(|t| t[0])
            .collect(),
    )
}

/// O ângulo do vértice 0 do quadrilátero de vértices seguidos 0, 1, 2 e `3` de `regular(n)`.
fn angulo_do_quadrilatero(n: i64) -> i64 {
    let v = regular(n);
    angulo(v[3], v[0], v[1])
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: as múltiplas escolhas de texto.
enum Especifico {
    /// `v-isosceles-40`: os maiores ângulos possíveis.
    Isosceles,
    /// `v-dois-retos`: nenhum triângulo tem dois ângulos retos.
    DoisRetos,
    /// `v-regra`: o ângulo interno do polígono regular de N lados.
    Regra,
}
use Especifico::{DoisRetos, Isosceles, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let (a, b) = DOIS_ANGULOS;
    vec![
        // Revisão: as peças da exposição. O segundo caminho é uma medida.
        (
            "r-4-vezes-180",
            vec!["4 × 180"],
            Caso::Conta {
                valor: 4 * 180,
                metodo: soma_medida(HEXAGONO),
            },
        ),
        (
            "r-360-por-6",
            vec!["360 ÷ 6"],
            Caso::Conta {
                valor: 360 / 6,
                metodo: trocado(interno(HEXAGONO)),
            },
        ),
        (
            "r-108-menos-90",
            vec!["108 − 90"],
            Caso::Conta {
                valor: 108 - 90,
                metodo: quadrado_dentro(PENTAGONO),
            },
        ),
        // Exploração: o decágono regular.
        (
            "ex-soma",
            vec!["10 ângulos internos"],
            Alts {
                valor: soma_medida(DECAGONO),
                metodo: (DECAGONO - 2) * 180,
                alternativas: vec![
                    (soma_com_n_triangulos(DECAGONO), Some(NTRI)),
                    (soma_das_viradas(DECAGONO), Some(VIRADA)),
                    (soma_com_360(DECAGONO), Some(SOMA360)),
                    (soma_medida(DECAGONO), None),
                    ((DECAGONO - 3) * 180, None),
                ],
            },
        ),
        ("ex-virada", vec!["quanto você vira"], {
            let virada = trocado(interno(DECAGONO));
            Num {
                valor: virada,
                metodo: 360 / DECAGONO,
                // Responde o ângulo de dentro, que é 180 menos a virada.
                erros: vec![(VIRADA, trocado(virada))],
            }
        }),
        (
            "ex-base-centro",
            vec!["centro do decágono", "10 vértices"],
            {
                let v = regular(DECAGONO);
                let no_centro = angulo(v[0], ORIGEM, v[1]);
                Num {
                    valor: angulo(ORIGEM, v[0], v[1]),
                    metodo: (180 - 360 / DECAGONO) / 2,
                    erros: vec![
                        (BASE, base_sem_dividir(no_centro)),
                        (SOMA360, base_com_360(no_centro)),
                    ],
                }
            },
        ),
        (
            "ex-lados",
            vec!["156 graus"],
            Num {
                valor: lados_do_angulo(ANGULO_EX_LADOS),
                metodo: 360 / (180 - ANGULO_EX_LADOS),
                erros: vec![],
            },
        ),
        // Variação.
        (
            "v-doze-lados",
            vec!["12 lados"],
            Num {
                valor: interno(DOZE),
                metodo: (DOZE - 2) * 180 / DOZE,
                erros: vec![
                    (VIRADA, trocado(interno(DOZE))),
                    (NTRI, interno_com_n_triangulos(DOZE)),
                ],
            },
        ),
        (
            "v-isosceles-40",
            vec!["isósceles", "40 graus"],
            Proprio(Isosceles),
        ),
        (
            "v-dois-retos",
            vec!["dois ângulos retos"],
            Proprio(DoisRetos),
        ),
        (
            "v-equilatero",
            vec!["triângulo equilátero"],
            Num {
                valor: angulo_do_equilatero(),
                metodo: 180 / 3,
                erros: vec![(SOMA360, 360 / 3)],
            },
        ),
        (
            "v-onze-lados",
            vec!["1.620 graus"],
            Num {
                valor: lados_da_soma(SOMA_DADA),
                metodo: SOMA_DADA / 180 + 2,
                // Toma o número de triângulos como o de lados.
                erros: vec![(NTRI, SOMA_DADA / 180)],
            },
        ),
        ("v-regra", vec!["N lados"], Proprio(Regra)),
        // Síntese.
        (
            "sv-vinte-lados",
            vec!["20 lados"],
            Num {
                valor: interno(20),
                metodo: 180 - 360 / 20,
                erros: vec![(VIRADA, trocado(interno(20)))],
            },
        ),
        // Saída.
        (
            "s-isosceles-50",
            vec!["50 graus"],
            Num {
                valor: so_um(bases_do_isosceles_com_topo(TOPO)),
                metodo: (180 - TOPO) / 2,
                erros: vec![
                    (BASE, base_sem_dividir(TOPO)),
                    (SOMA360, base_com_360(TOPO)),
                ],
            },
        ),
        (
            "s-vinte-e-quatro",
            vec!["24 lados"],
            Num {
                valor: interno(24),
                metodo: (24 - 2) * 180 / 24,
                erros: vec![
                    (VIRADA, trocado(interno(24))),
                    (NTRI, interno_com_n_triangulos(24)),
                ],
            },
        ),
        (
            "s-terceiro",
            vec!["35 graus", "85 graus"],
            Num {
                valor: terceiro_angulo(a, b),
                metodo: 180 - a - b,
                erros: vec![(SOMA360, terceiro_com_360(a, b))],
            },
        ),
        // Prática.
        (
            "p-decagono-e-quadrado",
            vec!["decágono regular", "quadrado"],
            Num {
                valor: quadrado_dentro(DECAGONO),
                metodo: interno(DECAGONO) - 90,
                // Com N triângulos, o ângulo de dentro seria raso, 180, e sobrariam 180 − 90.
                erros: vec![(NTRI, interno_com_n_triangulos(DECAGONO) - 90)],
            },
        ),
        (
            "p-quatro-vertices",
            vec!["12 lados", "terceiro vértice"],
            Num {
                valor: angulo_do_quadrilatero(DOZE),
                metodo: (360 - 2 * interno(DOZE)) / 2,
                erros: vec![(BASE, 360 - 2 * interno(DOZE))],
            },
        ),
        (
            "p-casinha",
            vec!["quadrado", "equilátero"],
            Num {
                valor: casinha(),
                // Em cima, à esquerda, o ângulo é o do quadrado mais o do equilátero; o triângulo de dois lados iguais
                // tem base (180 − esse) ÷ 2, e o pedido é o ângulo do quadrado menos a base.
                metodo: interno(4) - (180 - (interno(4) + interno(3))) / 2,
                erros: vec![(BASE, interno(4) - (180 - (interno(4) + interno(3))))],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Isosceles => erros_da_tabela(&ALTERNATIVAS_DO_ISOSCELES),
        DoisRetos => erros_dos_itens_sem_solucao(&ALTERNATIVAS_DOS_RETOS),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

fn confere_isosceles(p: &Pergunta) {
    let certos = maiores_do_isosceles_com(ISOSCELES);
    assert_eq!(certos, [70, 100]);
    confere_formulas(p, &ALTERNATIVAS_DO_ISOSCELES, |maiores| {
        *maiores == certos.as_slice()
    });
    for (texto, maiores, erro) in ALTERNATIVAS_DO_ISOSCELES {
        // O texto de cada alternativa diz os ângulos do dado.
        assert_eq!(numeros_do_texto(texto), maiores, "{texto}");
        // Cada erro é o valor da regra de origem: a base sem dividir, ou a base com a soma 360.
        let da_regra = match erro {
            Some(BASE) => Some(base_sem_dividir(ISOSCELES)),
            Some(SOMA360) => Some(base_com_360(ISOSCELES)),
            _ => None,
        };
        if let Some(valor) = da_regra {
            assert_eq!(maiores, [valor], "{texto}");
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Isosceles => confere_isosceles(p),
        DoisRetos => {
            let existe = triangulos()
                .iter()
                .any(|t| t.iter().filter(|a| **a == 90).count() >= 2);
            // O terceiro ângulo `x` serve se existe um triângulo com os ângulos 90, 90 e `x`.
            confere_sem_solucao(p, &ALTERNATIVAS_DOS_RETOS, existe, |x| {
                triangulos().contains(&[x.min(90), 90, x.max(90)])
            });
            // O erro de "180" é a soma 360 no lugar de 180: o terceiro ângulo de dois retos.
            for (texto, valor, erro) in ALTERNATIVAS_DOS_RETOS {
                if erro == Some(SOMA360) {
                    assert_eq!(valor, Some(terceiro_com_360(90, 90)), "{texto}");
                }
            }
        }
        Regra => {
            // Só a fórmula certa dá o ângulo medido em todo polígono regular de 3 a 12 lados.
            confere_formulas(p, &REGRA, |formula| {
                (3..=12).all(|n| (formula(n as f64) - interno_medido(n)).abs() < 1e-9)
            });
            // E cada fórmula errada é a regra do erro que ela representa.
            for (texto, formula, erro) in REGRA {
                let Some(erro) = erro else { continue };
                for n in 3..=12 {
                    assert!(
                        (formula(n as f64) - erro_de(erro, n)).abs() < 1e-9,
                        "`{texto}` não é a regra de {erro} para n = {n}"
                    );
                }
            }
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    // ex-soma: de um vértice saem 10 − 2 = 8 triângulos, e 8 × 180 = 1.440.
    let triangulos_do_decagono = leque(DECAGONO);
    confere_explicacao(
        aula,
        "ex-soma",
        format!(
            "{DECAGONO} − 2 = {triangulos_do_decagono} triângulos, e {triangulos_do_decagono} × 180 = {}",
            com_milhar(soma_medida(DECAGONO))
        ),
    );
    confere_explicacao(
        aula,
        "ex-virada",
        format!(
            "{DECAGONO} viradas dão uma volta, e 360 ÷ {DECAGONO} = {}",
            trocado(interno(DECAGONO))
        ),
    );
    let v = regular(DECAGONO);
    let no_centro = angulo(v[0], ORIGEM, v[1]);
    confere_explicacao(
        aula,
        "ex-base-centro",
        format!(
            "360 ÷ {DECAGONO} = {no_centro}, e (180 − {no_centro}) ÷ 2 = {}",
            angulo(ORIGEM, v[0], v[1])
        ),
    );
    confere_explicacao(
        aula,
        "ex-lados",
        format!(
            "180 − {ANGULO_EX_LADOS} = {}, e 360 ÷ {} = {}",
            trocado(ANGULO_EX_LADOS),
            trocado(ANGULO_EX_LADOS),
            lados_do_angulo(ANGULO_EX_LADOS)
        ),
    );
    confere_explicacao(
        aula,
        "v-doze-lados",
        format!(
            "{DOZE} − 2 = {} triângulos, {} × 180 = {}, e {} ÷ {DOZE} = {}",
            leque(DOZE),
            leque(DOZE),
            com_milhar(soma_medida(DOZE)),
            com_milhar(soma_medida(DOZE)),
            interno(DOZE)
        ),
    );
    confere_explicacao(
        aula,
        "v-isosceles-40",
        format!(
            "(180 − {ISOSCELES}) ÷ 2 = {}; com 40 na base, o topo mede 180 − {ISOSCELES} − {ISOSCELES} = {}",
            (180 - ISOSCELES) / 2,
            180 - 2 * ISOSCELES
        ),
    );
    // As duas formas do isósceles com 40 são as da lista: [40, 70, 70] e [40, 40, 100].
    assert!(triangulos().contains(&[40, 70, 70]) && triangulos().contains(&[40, 40, 100]));
    confere_explicacao(
        aula,
        "v-dois-retos",
        "os três ângulos do triângulo somam 180 graus",
    );
    confere_explicacao(
        aula,
        "v-equilatero",
        format!("180 ÷ 3 = {}", angulo_do_equilatero()),
    );
    confere_explicacao(
        aula,
        "v-onze-lados",
        format!(
            "{} ÷ 180 = {} triângulos, que são 2 a menos que os lados, e {} + 2 = {}",
            com_milhar(SOMA_DADA),
            SOMA_DADA / 180,
            SOMA_DADA / 180,
            lados_da_soma(SOMA_DADA)
        ),
    );
    confere_explicacao(
        aula,
        "v-regra",
        "são N − 2 triângulos de 180 graus, repartidos entre os N ângulos iguais",
    );
    confere_explicacao(
        aula,
        "sv-vinte-lados",
        format!(
            "360 ÷ 20 = {}, e o ângulo de dentro é 180 − {} = {}",
            trocado(interno(20)),
            trocado(interno(20)),
            interno(20)
        ),
    );
    confere_explicacao(
        aula,
        "s-isosceles-50",
        format!(
            "180 − {TOPO} = {} graus, divididos entre os dois ângulos iguais: {} ÷ 2 = {}",
            base_sem_dividir(TOPO),
            base_sem_dividir(TOPO),
            so_um(bases_do_isosceles_com_topo(TOPO))
        ),
    );
    confere_explicacao(
        aula,
        "s-vinte-e-quatro",
        format!(
            "360 ÷ 24 = {}, e 180 − {} = {}",
            trocado(interno(24)),
            trocado(interno(24)),
            interno(24)
        ),
    );
    let (a, b) = DOIS_ANGULOS;
    confere_explicacao(
        aula,
        "s-terceiro",
        format!(
            "{a} + {b} = {}, e 180 − {} = {}",
            a + b,
            a + b,
            terceiro_angulo(a, b)
        ),
    );
    confere_explicacao(
        aula,
        "p-decagono-e-quadrado",
        format!(
            "ângulo do decágono mede {} graus, e {} − 90 = {}",
            interno(DECAGONO),
            interno(DECAGONO),
            quadrado_dentro(DECAGONO)
        ),
    );
    confere_explicacao(
        aula,
        "p-quatro-vertices",
        format!(
            "somam 2 × 180 = {}; dois medem {} e os outros dois, iguais, medem (360 − 2 × {}) ÷ 2 = {}",
            leque(4) * 180,
            interno(DOZE),
            interno(DOZE),
            angulo_do_quadrilatero(DOZE)
        ),
    );
    // O quadrilátero de 4 vértices seguidos soma 360: os ângulos medidos nos 4 vértices.
    let v = regular(DOZE);
    let soma_do_quadrilatero: f64 = [
        angulo_medido(v[3], v[0], v[1]),
        angulo_medido(v[0], v[1], v[2]),
        angulo_medido(v[1], v[2], v[3]),
        angulo_medido(v[2], v[3], v[0]),
    ]
    .iter()
    .sum();
    assert_eq!(inteiro_exato(soma_do_quadrilatero), 360);
    // A casinha: o ângulo em cima, à esquerda, mede 90 + 60; os dois lados do triângulo formado são iguais; e a base mede 15.
    let ponta = ponta_da_casinha();
    let em_cima = angulo((0.0, 0.0), (0.0, 1.0), ponta);
    let base = angulo((0.0, 1.0), (0.0, 0.0), ponta);
    assert_eq!((em_cima, base), (90 + 60, (180 - 150) / 2));
    confere_explicacao(
        aula,
        "p-casinha",
        format!(
            "o ângulo mede 90 + 60 = {em_cima}; no triângulo com dois lados iguais, a base mede (180 − {em_cima}) ÷ 2 = {base}, e 90 − {base} = {}",
            casinha()
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 25);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: o hexágono regular, pelos três jeitos.
    let n = HEXAGONO;
    let triangulos_do_leque = leque(n);
    let soma = soma_medida(n);
    let angulo_do_hexagono = interno(n);
    assert_eq!(triangulos_do_leque, n - 2);
    assert_eq!(soma, triangulos_do_leque * 180);
    assert_eq!(soma / n, angulo_do_hexagono);
    let virada = trocado(angulo_do_hexagono);
    assert_eq!(virada, 360 / n);
    // Pelo centro: o ângulo no centro, os dois ângulos da base e o ângulo do hexágono, que junta dois deles.
    let v = regular(n);
    let no_centro = angulo(v[0], ORIGEM, v[1]);
    let base = angulo(ORIGEM, v[0], v[1]);
    assert_eq!(no_centro, 360 / n);
    assert_eq!(base, (180 - no_centro) / 2);
    assert_eq!(angulo(ORIGEM, v[0], v[n as usize - 1]), base);
    assert_eq!(2 * base, angulo_do_hexagono);
    // O cuidado: n triângulos dariam n × 180, e a divisão por n dá 180, um ângulo raso.
    let seis_triangulos = soma_com_n_triangulos(n);
    assert_eq!(interno_com_n_triangulos(n), 180);
    // O caminho inverso: ângulos de 140 graus.
    let lados_inverso = lados_do_angulo(ANGULO_INVERSO);
    let virada_inversa = trocado(ANGULO_INVERSO);
    assert_eq!(360 / virada_inversa, lados_inverso);
    // O pentágono: a soma, o ângulo, o que sobra do quadrado e o triângulo isósceles.
    let soma_pentagono = soma_medida(PENTAGONO);
    let angulo_pentagono = interno(PENTAGONO);
    assert_eq!(soma_pentagono, leque(PENTAGONO) * 180);
    assert_eq!(soma_pentagono / PENTAGONO, angulo_pentagono);
    let sobra = quadrado_dentro(PENTAGONO);
    assert_eq!(sobra, angulo_pentagono - 90);
    let (base_a, base_b) = base_do_triangulo_do_quadrado(PENTAGONO);
    assert_eq!(base_a, base_b);
    assert_eq!(base_a, (180 - sobra) / 2);

    confere_falas(
        &falas,
        &[
            format!("{n} − 2 = {triangulos_do_leque} triângulos"),
            format!("{triangulos_do_leque} × 180 = {soma}"),
            format!("{soma} ÷ {n} = {angulo_do_hexagono}"),
            format!("{n} viradas dão uma volta, 360 graus: 360 ÷ {n} = {virada}"),
            format!("180 − {virada} = {angulo_do_hexagono}"),
            format!("360 ÷ {n} = {no_centro} graus"),
            format!("(180 − {no_centro}) ÷ 2 = {base}"),
            format!("{base} + {base} = {angulo_do_hexagono}"),
            format!(
                "{n} × 180 = {}, e {} ÷ {n} = {}",
                com_milhar(seis_triangulos),
                com_milhar(seis_triangulos),
                interno_com_n_triangulos(n)
            ),
            format!("{angulo_do_hexagono} graus"),
            format!("ângulos de {ANGULO_INVERSO} graus"),
            format!("180 − {ANGULO_INVERSO} = {virada_inversa}"),
            format!("360 ÷ {virada_inversa} = {lados_inverso} lados"),
            format!(
                "os ângulos somam {} × 180 = {soma_pentagono}",
                PENTAGONO - 2
            ),
            format!("{soma_pentagono} ÷ {PENTAGONO} = {angulo_pentagono}"),
            format!("{angulo_pentagono} − 90 = {sobra}"),
            format!("(180 − {sobra}) ÷ 2 = {base_a}"),
            format!("decágono regular, com {DECAGONO} lados"),
        ],
    );
    // A revisão guarda as peças: 4 × 180, 360 ÷ 6 e 108 − 90 aparecem nas falas da exposição.
    confere_falas(
        &falas,
        &[
            format!("{triangulos_do_leque} × 180 = {}", 4 * 180),
            format!("360 ÷ {n} = {}", 360 / 6),
            format!("{angulo_pentagono} − 90 = {}", 108 - 90),
        ],
    );

    confere_quadro(aula, "q-ancora-2", &format!("{angulo_do_hexagono}°"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{ANGULO_INVERSO}° → virada {virada_inversa}°; 360 ÷ {virada_inversa} = {lados_inverso} lados"
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "pentágono {angulo_pentagono}°; {angulo_pentagono} − 90 = {sobra}; (180 − {sobra}) ÷ 2 = {base_a}"
        ),
    );
    confere_quadro(
        aula,
        "q-triangulos",
        &format!(
            "{n} − 2 = {triangulos_do_leque} triângulos; {triangulos_do_leque} × 180 = {soma}; {soma} ÷ {n} = {angulo_do_hexagono}"
        ),
    );
    confere_quadro(
        aula,
        "q-viradas",
        &format!("360 ÷ {n} = {virada}; 180 − {virada} = {angulo_do_hexagono}"),
    );
    confere_quadro(
        aula,
        "q-centro",
        &format!("(180 − {no_centro}) ÷ 2 = {base}; {base} + {base} = {angulo_do_hexagono}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "{n} triângulos? {} ÷ {n} = {}: não",
            com_milhar(seis_triangulos),
            interno_com_n_triangulos(n)
        ),
    );
    confere_quadro(
        aula,
        "q-var-isosceles",
        &format!(
            "{ISOSCELES}° no topo ou na base: {} ou {}",
            maiores_do_isosceles_com(ISOSCELES)[0],
            maiores_do_isosceles_com(ISOSCELES)[1]
        ),
    );
    confere_quadro(aula, "q-var-retos", "90 + 90 = 180: não sobra ângulo");
    confere_quadro(
        aula,
        "q-sint-1",
        "triângulo: 180°; N lados: N − 2 triângulos, (N − 2) × 180",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "viradas somam 360°; dentro = 180 − virada",
    );
    // O quadro da âncora pede o ângulo interno do hexágono.
    confere_quadro(aula, "q-ancora-1", "hexágono regular");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-doze-lados",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-isosceles-40",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dois-retos",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-equilatero",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-onze-lados",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-regra",
            &[C::Generalizacao],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
    ];
    confere_variacao(valida.aula(), &esperado);
}

#[test]
fn contagens() {
    let valida = aula_do_curso(ID);
    confere_estrutura_padrao(
        valida.aula(),
        [
            ("p-decagono-e-quadrado", "ref-obm-2023-n1-q3"),
            ("p-quatro-vertices", "ref-obm-2022-n1-q3"),
            ("p-casinha", "ref-opm-2020-q2"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBM 2022 Q3: no octógono regular, os ângulos do quadrilátero de 4 vértices seguidos medem 135, 135, 45 e 45.
    let v = regular(8);
    let angulos = [
        angulo(v[3], v[0], v[1]),
        angulo(v[0], v[1], v[2]),
        angulo(v[1], v[2], v[3]),
        angulo(v[2], v[3], v[0]),
    ];
    assert_eq!(angulos, [45, 135, 135, 45]);
    // OBM 2023 Q3: no hexágono regular, o quadrado construído dentro sobre um lado deixa 120 − 90 = 30.
    assert_eq!(quadrado_dentro(6), 30);
}
