//! `aulas/padroes-e-sequencias.json`: achar a regra de uma sequência que cresce sempre o mesmo tanto e pular para um
//! termo distante. As figuras de palitos e de bolinhas são conjuntos de segmentos e de pontos, contados de verdade;
//! as filas de triângulos, casinhas e hexágonos usam "lados × n − (n − 1)" (cada figura nova divide 1 palito com a
//! anterior). O método da aula (primeiro mais n − 1 passos; peça inicial separada) é o segundo caminho.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use crate::{ComErro, inteiros};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M};

const ID: &str = "padroes-e-sequencias";

type Seg = ((i64, i64), (i64, i64));

// ---------------------------------------------------------------------------------------------------------------
// Figuras
// ---------------------------------------------------------------------------------------------------------------

/// Uma fila de `n` quadrados lado a lado, como conjunto de palitos (segmentos unitários).
fn quadrados(n: i64) -> BTreeSet<Seg> {
    let mut s = BTreeSet::new();
    for x in 0..n {
        s.insert(((x, 0), (x + 1, 0)));
        s.insert(((x, 1), (x + 1, 1)));
    }
    for x in 0..=n {
        s.insert(((x, 0), (x, 1)));
    }
    s
}

/// Uma grade quadrada de `n × n` quadradinhos, como conjunto de palitos.
fn grade(n: i64) -> BTreeSet<Seg> {
    let mut s = BTreeSet::new();
    for y in 0..=n {
        for x in 0..n {
            s.insert(((x, y), (x + 1, y)));
        }
    }
    for x in 0..=n {
        for y in 0..n {
            s.insert(((x, y), (x, y + 1)));
        }
    }
    s
}

/// A cruz de bolinhas: uma no meio e quatro braços de `n` bolinhas.
fn cruz(n: i64) -> BTreeSet<(i64, i64)> {
    let mut s = BTreeSet::from([(0, 0)]);
    for k in 1..=n {
        s.extend([(k, 0), (-k, 0), (0, k), (0, -k)]);
    }
    s
}

fn palitos(figura: &BTreeSet<Seg>) -> i64 {
    figura.len() as i64
}

fn deitados(figura: &BTreeSet<Seg>) -> i64 {
    figura.iter().filter(|((_, y1), (_, y2))| y1 == y2).count() as i64
}

/// Filas de `n` figuras de `lados` palitos cada uma, em que figuras vizinhas dividem 1 palito.
fn fila(lados: i64, n: i64) -> i64 {
    lados * n - (n - 1)
}

/// Quanto cada figura nova põe, medido nas duas primeiras figuras da fila.
fn passo(lados: i64) -> i64 {
    fila(lados, 2) - fila(lados, 1)
}

// ---------------------------------------------------------------------------------------------------------------
// Sequências
// ---------------------------------------------------------------------------------------------------------------

/// O termo da posição `n` por soma repetida (o primeiro termo e `n − 1` somas da diferença): o caminho "força bruta".
fn termo(primeiro: i64, diferenca: i64, n: i64) -> i64 {
    (1..n).fold(primeiro, |t, _| t + diferenca)
}

/// O método da aula: primeiro + (posição − 1) × diferença.
fn pela_regra(primeiro: i64, diferenca: i64, n: i64) -> i64 {
    primeiro + (n - 1) * diferenca
}

/// O segundo jeito da exposição: separar a peça que aparece uma vez só (`lados − passo`) das que se repetem.
fn separando(lados: i64, n: i64) -> i64 {
    (lados - passo(lados)) + passo(lados) * n
}

/// As posições (de 1 a 1000) em que `f` dá `alvo`.
fn posicoes(f: impl Fn(i64) -> i64, alvo: i64) -> Vec<i64> {
    (1..=1000).filter(|n| f(*n) == alvo).collect()
}

/// A única posição em que `f` dá `alvo`.
fn unica(f: impl Fn(i64) -> i64, alvo: i64) -> i64 {
    so_um(posicoes(f, alvo))
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de contar, escrito em Rust.

/// `e-n-em-vez-de-n-menos-1`: soma a diferença `n` vezes.
fn n_em_vez_de_n_menos_1(primeiro: i64, diferenca: i64, n: i64) -> i64 {
    primeiro + n * diferenca
}

/// `e-esquece-o-inicio`: só a diferença vezes `n`.
fn esquece_o_inicio(diferenca: i64, n: i64) -> i64 {
    diferenca * n
}

/// `e-figuras-separadas`: cada figura como se estivesse sozinha.
fn figuras_separadas(lados: i64, n: i64) -> i64 {
    lados * n
}

/// `e-proporcional`: dobrar a figura dobra os palitos (parte da metade).
fn proporcional(lados: i64, n: i64) -> i64 {
    2 * fila(lados, n / 2)
}

/// `e-inverso-sem-tirar`: divide o total sem tirar a peça inicial (não inteiro: um [`Numero`] exato).
fn inverso_sem_tirar(total: i64, diferenca: i64) -> Numero {
    razao(total, diferenca)
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-conta`: qual conta dá os palitos de `n` triângulos.
    ContaDeTriangulos,
    /// `v-pulos`: o sapo que pula 3, 1 e 1.
    Pulos,
    /// `v-50-palitos`: não existe fila com exatamente 50 palitos.
    CinquentaPalitos,
    /// `v-regra`: a regra geral da sequência.
    Regra,
}
use Especifico::{CinquentaPalitos, ContaDeTriangulos, Pulos, Regra};

fn casos() -> Vec<Linha<Especifico, Numero>> {
    let (triangulo, hexagono, casinha) = (3, 6, 6);
    let bruto = |ls: i64| fila(ls, 1);
    vec![
        // Revisão: as três peças da exposição.
        (
            "r-19-vezes-3",
            vec!["19 × 3"],
            Conta {
                valor: inteiro(19 * 3),
                metodo: inteiro((0..19).map(|_| 3).sum()),
            },
        ),
        (
            "r-4-mais-57",
            vec!["4 + 57"],
            Conta {
                valor: inteiro(4 + 57),
                metodo: inteiro(palitos(&quadrados(1)) + 19 * passo(4)),
            },
        ),
        (
            "r-90-por-3",
            vec!["90 ÷ 3"],
            Conta {
                valor: inteiro(90 / 3),
                metodo: inteiro((1..=90).filter(|k| 3 * k <= 90).count() as i64),
            },
        ),
        // Exploração: fila de triângulos.
        (
            "ex-diferenca",
            vec!["3 palitos", "5", "7"],
            inteiros(
                passo(triangulo),
                triangulo - 1,
                &[("e-figuras-separadas", figuras_separadas(triangulo, 1))],
            ),
        ),
        (
            "ex-triangulos-15",
            vec!["15 triângulos"],
            inteiros(
                fila(triangulo, 15),
                separando(triangulo, 15),
                &[
                    ("e-esquece-o-inicio", esquece_o_inicio(passo(triangulo), 15)),
                    ("e-figuras-separadas", figuras_separadas(triangulo, 15)),
                    (
                        "e-n-em-vez-de-n-menos-1",
                        n_em_vez_de_n_menos_1(bruto(triangulo), passo(triangulo), 15),
                    ),
                ],
            ),
        ),
        ("ex-conta", vec!["n triângulos"], Proprio(ContaDeTriangulos)),
        (
            "ex-inversa",
            vec!["51 palitos"],
            inteiros(
                unica(|n| fila(triangulo, n), 51),
                (51 - separando(triangulo, 0)) / passo(triangulo),
                &[("e-figuras-separadas", 51 / triangulo)],
            )
            .com_erro(
                "e-inverso-sem-tirar",
                inverso_sem_tirar(51, passo(triangulo)),
            ),
        ),
        // Variação.
        (
            "v-casinhas",
            vec!["6 palitos", "11", "16", "10 casinhas"],
            inteiros(
                fila(casinha, 10),
                pela_regra(bruto(casinha), passo(casinha), 10),
                &[
                    ("e-figuras-separadas", figuras_separadas(casinha, 10)),
                    (
                        "e-n-em-vez-de-n-menos-1",
                        n_em_vez_de_n_menos_1(bruto(casinha), passo(casinha), 10),
                    ),
                    ("e-esquece-o-inicio", esquece_o_inicio(passo(casinha), 10)),
                    ("e-proporcional", proporcional(casinha, 10)),
                ],
            ),
        ),
        ("v-pulos", vec!["25"], Proprio(Pulos)),
        (
            "v-50-palitos",
            vec!["50 palitos"],
            Proprio(CinquentaPalitos),
        ),
        (
            "v-ultimo-antes-de-mil",
            vec!["7, 12, 17, 22", "1.000"],
            inteiros(
                (1..=300)
                    .map(|n| termo(7, 5, n))
                    .filter(|t| *t < 1000)
                    .max()
                    .expect("há termos"),
                pela_regra(7, 5, (1000 - 1 - 7) / 5 + 1),
                &[("e-esquece-o-inicio", (1000 - 1) / 5 * 5)],
            ),
        ),
        (
            "v-posicao-do-152",
            vec!["152"],
            inteiros(
                unica(|n| termo(7, 5, n), 152),
                (152 - 7) / 5 + 1,
                &[("e-passos-em-vez-de-posicao", (152 - 7) / 5)],
            )
            .com_erro("e-inverso-sem-tirar", inverso_sem_tirar(152, 5)),
        ),
        ("v-regra", vec!["P", "D", "n"], Proprio(Regra)),
        // Síntese.
        (
            "sv-posicao-10",
            vec!["4, 11, 18, 25", "posição 10"],
            inteiros(
                termo(4, 7, 10),
                pela_regra(4, 7, 10),
                &[
                    ("e-n-em-vez-de-n-menos-1", n_em_vez_de_n_menos_1(4, 7, 10)),
                    ("e-esquece-o-inicio", esquece_o_inicio(7, 10)),
                ],
            ),
        ),
        // Saída.
        (
            "s-hexagonos",
            vec!["6 palitos", "11", "14 hexágonos"],
            inteiros(
                fila(hexagono, 14),
                pela_regra(bruto(hexagono), passo(hexagono), 14),
                &[
                    ("e-figuras-separadas", figuras_separadas(hexagono, 14)),
                    ("e-esquece-o-inicio", esquece_o_inicio(passo(hexagono), 14)),
                    (
                        "e-n-em-vez-de-n-menos-1",
                        n_em_vez_de_n_menos_1(bruto(hexagono), passo(hexagono), 14),
                    ),
                    ("e-proporcional", proporcional(hexagono, 14)),
                ],
            ),
        ),
        (
            "s-posicao-25",
            vec!["9, 13, 17", "posição 25"],
            inteiros(
                termo(9, 4, 25),
                pela_regra(9, 4, 25),
                &[
                    ("e-n-em-vez-de-n-menos-1", n_em_vez_de_n_menos_1(9, 4, 25)),
                    ("e-esquece-o-inicio", esquece_o_inicio(4, 25)),
                ],
            ),
        ),
        (
            "s-com-76",
            vec!["76 palitos"],
            inteiros(
                unica(|n| palitos(&quadrados(n)), 76),
                (76 - separando(4, 0)) / passo(4),
                &[("e-figuras-separadas", 76 / 4)],
            ),
        ),
        // Prática.
        (
            "p-cruz",
            vec!["5 bolinhas", "9", "13", "figura 18"],
            inteiros(
                cruz(18).len() as i64,
                pela_regra(
                    cruz(1).len() as i64,
                    cruz(2).len() as i64 - cruz(1).len() as i64,
                    18,
                ),
                &[
                    (
                        "e-figuras-separadas",
                        figuras_separadas(cruz(1).len() as i64, 18),
                    ),
                    (
                        "e-esquece-o-inicio",
                        esquece_o_inicio(cruz(2).len() as i64 - cruz(1).len() as i64, 18),
                    ),
                    (
                        "e-n-em-vez-de-n-menos-1",
                        n_em_vez_de_n_menos_1(
                            cruz(1).len() as i64,
                            cruz(2).len() as i64 - cruz(1).len() as i64,
                            18,
                        ),
                    ),
                ],
            ),
        ),
        (
            "p-grade",
            vec!["1 × 1", "4 palitos", "2 × 2", "12", "7 × 7"],
            inteiros(
                palitos(&grade(7)),
                2 * (7 + 1) * 7,
                &[(
                    "e-figuras-separadas",
                    figuras_separadas(palitos(&grade(1)), 7 * 7),
                )],
            ),
        ),
        (
            "p-impares-menos-pares",
            vec!["301", "300"],
            inteiros(
                (1..=301).filter(|n| n % 2 == 1).sum::<i64>()
                    - (1..=300).filter(|n| n % 2 == 0).sum::<i64>(),
                1 + (301 - 1) / 2,
                &[("e-esquece-o-inicio", (301 - 1) / 2)],
            ),
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Casos próprios
// ---------------------------------------------------------------------------------------------------------------

/// `ex-conta`: cada alternativa como função de `n`, na ordem do JSON.
type DeN = fn(i64) -> i64;
const CONTA_DE_TRIANGULOS: [(&str, DeN, Option<&str>); 5] = [
    ("3 × n", |n| 3 * n, Some("e-figuras-separadas")),
    ("2 × n", |n| 2 * n, Some("e-esquece-o-inicio")),
    ("2 × n + 1", |n| 2 * n + 1, None),
    ("3 + 2 × n", |n| 3 + 2 * n, Some("e-n-em-vez-de-n-menos-1")),
    ("n + 2", |n| n + 2, None),
];

/// `v-regra`: cada alternativa como função de (P, D, n), na ordem do JSON.
type DePDn = fn(i64, i64, i64) -> i64;
const REGRA: [(&str, DePDn, Option<&str>); 5] = [
    ("P × D × n", |p, d, n| p * d * n, None),
    ("P + (n − 1) × D", |p, d, n| p + (n - 1) * d, None),
    ("n × D", |_, d, n| n * d, Some("e-esquece-o-inicio")),
    (
        "P + n × D",
        |p, d, n| p + n * d,
        Some("e-n-em-vez-de-n-menos-1"),
    ),
    ("n × P", |p, _, n| n * p, Some("e-figuras-separadas")),
];

/// `v-50-palitos`: cada alternativa como o número de quadrados que ela afirma (`None`: "Nenhum").
const CINQUENTA: [(&str, Option<i64>, Option<&str>); 5] = [
    ("12", Some(12), Some("e-figuras-separadas")),
    ("16", Some(16), Some("e-inverso-sem-tirar")),
    ("17", Some(17), None),
    ("Nenhum: 50 − 1 = 49 não é múltiplo de 3", None, None),
    ("49", Some(49), None),
];

/// Posições do sapo depois de cada pulo, repetindo os pulos 3, 1 e 1.
fn sapo(pulos: usize) -> Vec<i64> {
    let ordem = [3, 1, 1];
    (0..pulos)
        .scan(0, |pos, k| {
            *pos += ordem[k % ordem.len()];
            Some(*pos)
        })
        .collect()
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        ContaDeTriangulos => erros_da_tabela(&CONTA_DE_TRIANGULOS),
        Regra => erros_da_tabela(&REGRA),
        Pulos => vec![],
        CinquentaPalitos => erros_com_valor(&[
            // 50 palitos: o erro divide 50 por 4 (cada quadrado sozinho) ou por 3 (sem tirar o palito do começo).
            ("e-figuras-separadas", 50 / 4),
            ("e-inverso-sem-tirar", 50 / 3),
        ]),
    }
}

#[test]
fn as_figuras_batem_com_as_contagens_do_enunciado() {
    // A fila de quadrados da âncora e a de triângulos do exercício, nos três primeiros termos.
    assert_eq!(
        (1..=3).map(|n| palitos(&quadrados(n))).collect::<Vec<_>>(),
        [4, 7, 10]
    );
    assert_eq!((1..=3).map(|n| fila(3, n)).collect::<Vec<_>>(), [3, 5, 7]);
    assert_eq!((1..=2).map(|n| fila(6, n)).collect::<Vec<_>>(), [6, 11]);
    assert_eq!((1..=3).map(|n| fila(6, n)).collect::<Vec<_>>(), [6, 11, 16]);
    assert_eq!(
        (1..=3).map(|n| cruz(n).len()).collect::<Vec<_>>(),
        [5, 9, 13]
    );
    assert_eq!(
        (1..=2).map(|n| palitos(&grade(n))).collect::<Vec<_>>(),
        [4, 12]
    );
    // O caso da questão real (sem citá-lo na aula): grade 5 × 5.
    assert_eq!(palitos(&grade(5)), 60);
}

#[test]
fn os_jeitos_da_aula_concordam_com_a_contagem_dos_palitos() {
    for n in 1..=60 {
        let contados = palitos(&quadrados(n));
        assert_eq!(contados, fila(4, n), "n = {n}");
        assert_eq!(contados, pela_regra(4, passo(4), n), "n = {n}: pela regra");
        assert_eq!(contados, termo(4, passo(4), n), "n = {n}: soma repetida");
        assert_eq!(contados, separando(4, n), "n = {n}: peça separada");
        // Terceiro jeito: deitados (2 por quadrado) mais em pé (um a mais que os quadrados).
        assert_eq!(deitados(&quadrados(n)), 2 * n);
        assert_eq!(contados - deitados(&quadrados(n)), n + 1);
    }
    // Dobrar a figura não dobra os palitos.
    assert_ne!(palitos(&quadrados(20)), 2 * palitos(&quadrados(10)));
}

#[test]
fn os_erros_de_texto_vem_da_regra_de_origem() {
    // Cada alternativa errada de `ex-conta` e de `v-regra` é a conta do erro que ela representa.
    let origem_conta = |erro: &str| -> DeN {
        match erro {
            "e-figuras-separadas" => |n| figuras_separadas(3, n),
            "e-esquece-o-inicio" => |n| esquece_o_inicio(passo(3), n),
            "e-n-em-vez-de-n-menos-1" => |n| n_em_vez_de_n_menos_1(fila(3, 1), passo(3), n),
            outro => panic!("erro desconhecido {outro}"),
        }
    };
    for (texto, f, erro) in CONTA_DE_TRIANGULOS.iter().filter(|(.., e)| e.is_some()) {
        let regra = origem_conta(erro.expect("tem erro"));
        assert!((1..=30).all(|n| f(n) == regra(n)), "`{texto}`");
    }
    let origem_regra = |erro: &str| -> DePDn {
        match erro {
            "e-figuras-separadas" => |p, _, n| figuras_separadas(p, n),
            "e-esquece-o-inicio" => |_, d, n| esquece_o_inicio(d, n),
            "e-n-em-vez-de-n-menos-1" => |p, d, n| n_em_vez_de_n_menos_1(p, d, n),
            outro => panic!("erro desconhecido {outro}"),
        }
    };
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        let regra = origem_regra(erro.expect("tem erro"));
        for (p, d, n) in [(1, 1, 1), (3, 4, 7), (10, 9, 20)] {
            assert_eq!(f(p, d, n), regra(p, d, n), "`{texto}`");
        }
    }
    // As duas alternativas numéricas de `v-50-palitos` com erro são as divisões de 50.
    for (texto, k, erro) in CINQUENTA.iter().filter(|(.., e)| e.is_some()) {
        let esperado = match erro.expect("tem erro") {
            "e-figuras-separadas" => 50 / 4,
            "e-inverso-sem-tirar" => 50 / 3,
            outro => panic!("erro desconhecido {outro}"),
        };
        assert_eq!(*k, Some(esperado), "`{texto}`");
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        ContaDeTriangulos => {
            // Só a conta certa dá os palitos de n triângulos para todo n de 1 a 30.
            confere_formulas(p, &CONTA_DE_TRIANGULOS, |f| {
                (1..=30).all(|n| f(n) == fila(3, n))
            });
        }
        Regra => {
            // Contra a sequência gerada somando D, para P e D de 1 a 10 e n de 1 a 20.
            confere_formulas(p, &REGRA, |f| {
                (1..=10).all(|primeiro| {
                    (1..=10).all(|d| (1..=20).all(|n| f(primeiro, d, n) == termo(primeiro, d, n)))
                })
            });
        }
        Pulos => {
            // Simula os pulos e conta até parar exatamente no 25 (passa por ele uma vez só).
            let posicoes = sapo(60);
            let chegadas: Vec<usize> = posicoes
                .iter()
                .enumerate()
                .filter(|(_, pos)| **pos == 25)
                .map(|(k, _)| k + 1)
                .collect();
            assert_eq!(chegadas.len(), 1);
            // O método: cada bloco de 3 pulos avança 3 + 1 + 1.
            let avanco: i64 = [3, 1, 1].iter().sum();
            assert_eq!((25 / avanco) * 3, chegadas[0] as i64);
            confere_gabarito(p, Some(inteiro(chegadas[0] as i64)));
        }
        CinquentaPalitos => {
            // Nenhuma fila tem exatamente 50 palitos, e nenhum número de quadrados das alternativas serve.
            assert!((1..=100).all(|n| palitos(&quadrados(n)) != 50));
            confere_gabarito(p, None);
            confere_formulas(p, &CINQUENTA, |dado| match dado {
                Some(k) => palitos(&quadrados(*k)) == 50,
                None => (1..=100).all(|n| palitos(&quadrados(n)) != 50),
            });
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 6, 35);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 20 quadrados.
    let q = |n: i64| palitos(&quadrados(n));
    let d = passo(4);
    let inicial = q(1) - d;
    let (passos, total) = (20 - 1, q(20));
    assert_eq!(total, termo(q(1), d, 20));
    // Três jeitos.
    let em_pe = q(20) - deitados(&quadrados(20));
    // Cuidado: dobrar a figura.
    let (dez, dobro) = (q(10), 2 * q(10));
    assert_eq!(dez, 31);
    assert_ne!(dobro, total);
    // Caminho inverso: 91 palitos.
    let inversa = unica(q, 91);
    assert_eq!(inversa, (91 - inicial) / d);
    // Segundo exemplo: 7, 12, 17, 22 ...
    let exemplo = termo(7, 5, 40);
    assert_eq!(exemplo, pela_regra(7, 5, 40));

    confere_falas(
        &falas,
        &[
            format!("os palitos são {}, {} e {}", q(1), q(2), q(3)),
            format!(
                "{passos} passos de {d} palitos: {passos} × {d} = {}",
                passos * d
            ),
            format!("{} + {} = {total}", q(1), passos * d),
            format!("{} + {passos} × {d} = {total}", q(1)),
            format!("{inicial} + {d} × 20 = {total}"),
            format!("2 × 20 = {}", deitados(&quadrados(20))),
            format!("{} + {em_pe} = {total}", deitados(&quadrados(20))),
            format!("{dez} palitos, mas 20 quadrados não usam 2 × {dez} = {dobro}"),
            format!("({} − {inicial}) ÷ {d} = {inversa}", 91),
            format!("{} ÷ {d} = {inversa}", 91 - inicial),
            format!("7 + 39 × 5 = {exemplo}"),
        ],
    );
    // A revisão (19 × 3, 4 + 57 e 90 ÷ 3) é conferida em `casos()` e aparece nas falas acima.

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("1 → {}, 2 → {}, 3 → {}", q(1), q(2), q(3)),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("20 quadrados: {total} palitos"),
    );
    confere_quadro(
        aula,
        "q-inversa",
        &format!("({} − {inicial}) ÷ {d} = {inversa}", 91),
    );
    confere_quadro(aula, "q-exemplo-2", &format!("7 + 39 × 5 = {exemplo}"));
    confere_quadro(
        aula,
        "q-tabela",
        &format!("{} + {passos} × {d} = {total}", q(1)),
    );
    confere_quadro(
        aula,
        "q-separar",
        &format!("{inicial} + {d} × 20 = {total}"),
    );
    confere_quadro(
        aula,
        "q-direcoes",
        &format!(
            "deitados 2 × 20 = {}; em pé {em_pe}; {} + {em_pe} = {total}",
            deitados(&quadrados(20)),
            deitados(&quadrados(20))
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{dez} palitos; 2 × {dez} = {dobro}"),
    );
    let avanco: i64 = [3, 1, 1].iter().sum();
    confere_quadro(
        aula,
        "q-var-pulos",
        &format!(
            "cada bloco avança {avanco} → 25 em {} pulos",
            (25 / avanco) * 3
        ),
    );
    confere_quadro(
        aula,
        "q-var-50",
        &format!("50 − {inicial} = {}", 50 - inicial),
    );
    confere_quadro(aula, "q-sint-1", "primeiro + (posição − 1) × diferença");
    confere_quadro(aula, "q-sint-2", "confira a regra nas primeiras figuras");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-casinhas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pulos",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-50-palitos",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ultimo-antes-de-mil",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-posicao-do-152",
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
            ("p-cruz", "ref-obmep-2019-n1-q15"),
            ("p-grade", "ref-obmep-2022-n1-q2"),
            ("p-impares-menos-pares", "ref-obmep-2019-n1-q14"),
        ],
        6,
    );
}
