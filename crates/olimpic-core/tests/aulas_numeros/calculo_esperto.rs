//! `aulas/calculo-esperto.json`: agrupar, distribuir e compensar. Toda conta é refeita em Rust a partir dos dados.

// As contas da tabela mostram a estrutura (`2 × 8 + 3 × 3`, `5 × 1`), mesmo com fator 1.
#![allow(clippy::identity_op)]

use crate::comum::aulas::Caso::{Alts, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "calculo-esperto";

/// Os números da âncora e da exposição: 25 caixas de 36 lápis; 36 = 4 × 9; 36 = 30 + 6; 36 = 40 − 4.
const A: i64 = 25;
const B: i64 = 36;
const SEGUNDO_EXEMPLO: i64 = 8;

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `fixo × n = total`: achar n por busca em 0..=1000 (e por `total ÷ 100 × 4`).
    Fator { fixo: i64, total: i64, erros: Erros },
    /// Qual conta é igual a `alvo`? Cada alternativa é (texto, valor da conta, erro).
    Equivale {
        alvo: i64,
        alternativas: &'static [(&'static str, i64, Option<&'static str>)],
    },
    /// `99 × n` em função de n (alternativas como contas em n, ver [`FORMULAS`]).
    Formula,
    /// Seis idades; quatro somam `soma`; quais as outras duas?
    Idades { idades: [i64; 6], soma: i64 },
    /// Estantes de `por_estante` livros; sai uma estante inteira e um livro de cada estante que ficou (`tirados`).
    Estantes { por_estante: i64, tirados: i64 },
}
use Especifico::{Equivale, Estantes, Fator, Formula, Idades};

/// Toda pergunta da aula, com os trechos que o enunciado tem de citar e o caso.
fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão: as peças da exposição.
        (
            "r-25-vezes-4",
            vec!["25", "4"],
            Num {
                valor: 25 * 4,
                metodo: 25 + 25 + 25 + 25,
                erros: vec![],
            },
        ),
        (
            "r-100-vezes-9",
            vec!["100", "9"],
            Num {
                valor: 100 * 9,
                metodo: 9 * 100,
                erros: vec![],
            },
        ),
        (
            "r-25-vezes-6",
            vec!["25", "6"],
            Num {
                valor: 25 * 6,
                metodo: 25 * 4 + 25 * 2,
                erros: vec![],
            },
        ),
        // Exploração: 25 × 28, uma pergunta por método.
        (
            "ex-agrupar",
            vec!["25 caixas", "28 canetas", "4 × 7"],
            Num {
                valor: 25 * 28,
                metodo: 25 * 4 * 7,
                erros: vec![("e-agrupa-somando", 25 * 4 + 7)],
            },
        ),
        (
            "ex-distribuir",
            vec!["25 × 28"],
            Proprio(Equivale {
                alvo: 25 * 28,
                alternativas: &[
                    ("25 × 20 + 8", 25 * 20 + 8, Some("e-distribui-so-um")),
                    ("20 × 28 + 5", 20 * 28 + 5, Some("e-distribui-so-um")),
                    ("25 × 2 + 25 × 8", 25 * 2 + 25 * 8, Some("e-valor-da-casa")),
                    ("25 × 20 + 25 × 8", 25 * 20 + 25 * 8, None),
                    ("25 × 20 × 8", 25 * 20 * 8, None),
                ],
            }),
        ),
        (
            "ex-compensar",
            vec!["25 × 28", "25 × 30 = 750"],
            Num {
                valor: 25 * 28,
                metodo: 25 * 30 - 25 * 2,
                erros: vec![("e-compensa-errado", 25 * 30 - 2)],
            },
        ),
        (
            "ex-inversa",
            vec!["25 vezes", "700"],
            Proprio(Fator {
                fixo: 25,
                total: 700,
                erros: vec![
                    ("e-desfaz-errado", 700 - 25),
                    ("e-desfaz-errado", 700 / 100),
                ],
            }),
        ),
        // Variação.
        (
            "v-25-vezes-16",
            vec!["25 caixas", "16 gizes"],
            Num {
                valor: 25 * 16,
                metodo: 25 * 4 * 4,
                erros: vec![("e-agrupa-somando", 25 * 4 + 4)],
            },
        ),
        (
            "v-125-vezes-24",
            vec!["125 × 24", "125 × 8 = 1.000"],
            Alts {
                valor: 125 * 24,
                metodo: 125 * 8 * 3,
                alternativas: vec![
                    (125 * 2 + 125 * 4, Some("e-valor-da-casa")),
                    (125 * 8 + 3, Some("e-agrupa-somando")),
                    (125 * 20 + 4, Some("e-distribui-so-um")),
                    (125 * 24, None),
                    (125 * 25, None),
                ],
            },
        ),
        (
            "v-conta-da-bia",
            vec!["25 × 43", "25 × 40 + 3 = 1.003"],
            Alts {
                valor: 25 * 43,
                metodo: 25 * 40 + 25 * 3,
                alternativas: vec![
                    (25 * 4 + 25 * 3, Some("e-valor-da-casa")),
                    (25 * 40 + 3, Some("e-distribui-so-um")),
                    (25 * 40 + 43, Some("e-distribui-so-um")),
                    (25 * 43, None),
                    (25 * 44, None),
                ],
            },
        ),
        (
            "v-compensacao-some",
            vec!["99 × 8 + 8"],
            Num {
                valor: 99 * 8 + 8,
                metodo: 100 * 8,
                erros: vec![("e-compensa-errado", (100 * 8 - 1) + 8)],
            },
        ),
        (
            "v-fator-que-falta",
            vec!["25 vezes", "800"],
            Proprio(Fator {
                fixo: 25,
                total: 800,
                erros: vec![
                    ("e-desfaz-errado", 800 - 25),
                    ("e-desfaz-errado", 800 / 100),
                ],
            }),
        ),
        ("v-99-vezes-n", vec!["99 × n"], Proprio(Formula)),
        // Síntese.
        (
            "sv-4-3-25",
            vec!["4 × 3 × 25"],
            Num {
                valor: 4 * 3 * 25,
                metodo: 3 * (4 * 25),
                erros: vec![],
            },
        ),
        // Saída.
        (
            "s-25-vezes-24",
            vec!["25 × 24"],
            Num {
                valor: 25 * 24,
                metodo: 25 * 4 * 6,
                erros: vec![("e-agrupa-somando", 25 * 4 + 6)],
            },
        ),
        (
            "s-99-vezes-7",
            vec!["99 × 7"],
            Alts {
                valor: 99 * 7,
                metodo: 100 * 7 - 7,
                alternativas: vec![
                    (90 * 7, None),
                    (99 * 7, None),
                    (100 * 7 - 1, Some("e-compensa-errado")),
                    (100 * 7 + 7, None),
                    (99 * 8, None),
                ],
            },
        ),
        (
            "s-junta-os-25",
            vec!["12 × 25", "8 × 25"],
            Num {
                valor: 12 * 25 + 8 * 25,
                metodo: (12 + 8) * 25,
                erros: vec![("e-distribui-so-um", 12 * 25 + 8)],
            },
        ),
        // Prática.
        (
            "p-mil-vezes-mil-e-um",
            vec!["1.000 setores", "1.001 lugares"],
            Alts {
                valor: 1000 * 1001,
                metodo: 1000 * 1000 + 1000 * 1,
                alternativas: vec![
                    (101 * 1000, None),
                    (1000 * 1000 + 1, Some("e-compensa-errado")),
                    (1000 * 1001, None),
                    (1100 * 1000, None),
                    (10_001 * 1000, None),
                ],
            },
        ),
        (
            "p-idades",
            vec!["2, 4, 7, 9, 11 e 13", "30"],
            Proprio(Idades {
                idades: [2, 4, 7, 9, 11, 13],
                soma: 30,
            }),
        ),
        (
            "p-estantes",
            vec!["25 livros", "12 livros", "tiraram 1 livro"],
            Proprio(Estantes {
                por_estante: 25,
                tirados: 12,
            }),
        ),
    ]
}

/// As alternativas de `v-99-vezes-n` como contas em n.
type ContaEmN = fn(i64) -> i64;
const FORMULAS: [(&str, ContaEmN, Option<&str>); 5] = [
    ("100 × n − 1", |n| 100 * n - 1, Some("e-compensa-errado")),
    ("100 × n − n", |n| 100 * n - n, None),
    ("100 × n − 99", |n| 100 * n - 99, None),
    ("99 × 100 − n", |n| 99 * 100 - n, None),
    ("100 × n + n", |n| 100 * n + n, None),
];

/// Os erros dos casos próprios: só os de alternativas de texto (as contas e fórmulas) e os de `Fator`.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Fator { erros, .. } => erros_com_valor(erros),
        Equivale { alternativas, .. } => erros_da_tabela(alternativas),
        Formula => erros_da_tabela(&FORMULAS),
        Idades { .. } | Estantes { .. } => vec![],
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, id, caso| match caso {
        Fator { fixo, total, .. } => {
            let solucoes: Vec<i64> = (0..=1000).filter(|n| fixo * n == *total).collect();
            assert_eq!(solucoes.len(), 1, "{id}: uma só solução");
            // O caminho da aula: dividir por 25 é dividir por 100 e multiplicar por 4.
            assert_eq!(*fixo, 25);
            assert_eq!(total / 100 * 4, solucoes[0], "{id}");
            confere_gabarito(p, Some(inteiro(solucoes[0])));
        }
        Equivale { alvo, alternativas } => {
            confere_formulas(p, alternativas, |v| v == alvo);
        }
        Formula => confere_formulas(p, &FORMULAS, |f| (0..=200).all(|n| f(n) == 99 * n)),
        Idades { idades, soma } => {
            let total: i64 = idades.iter().sum();
            // Por enumeração: os pares que, tirados, deixam quatro idades somando `soma`.
            let mut pares = Vec::new();
            for i in 0..6 {
                for j in i + 1..6 {
                    let quatro: i64 = (0..6)
                        .filter(|k| *k != i && *k != j)
                        .map(|k| idades[k])
                        .sum();
                    if quatro == *soma {
                        pares.push((idades[i], idades[j]));
                    }
                }
            }
            assert_eq!(pares.len(), 1, "{id}: um só par");
            let (a, b) = pares[0];
            // O caminho da aula: o par que sobra soma o total menos a parte.
            assert_eq!(a + b, total - soma);
            let (alts, correta) = alternativas(p);
            assert_eq!(alts[correta.indice()].texto, format!("{a} e {b}"), "{id}");
            for (i, alt) in alts.iter().enumerate() {
                let (x, y) = alt.texto.split_once(" e ").expect("par");
                let par = (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap());
                assert!(
                    idades.contains(&par.0) && idades.contains(&par.1),
                    "{id}: idade fora da lista"
                );
                assert_eq!(
                    pares.contains(&par),
                    i == correta.indice(),
                    "{id}: `{}`",
                    alt.texto
                );
            }
            // A explicação agrupa em pares de soma 15 (2 + 13 e 4 + 11) e o que sobra é o par.
            let agrupados = [(idades[0], idades[5]), (idades[1], idades[4])];
            assert!(agrupados.iter().all(|(x, y)| x + y == soma / 2));
            for (x, y) in agrupados {
                let trecho = format!("{x} + {y} = {}", x + y);
                confere_explicacao_da(p, &trecho);
            }
            confere_gabarito_texto(p, &format!("{a} e {b}"));
        }
        Estantes {
            por_estante,
            tirados,
        } => {
            // Tirou 1 livro de cada estante que ficou: ficaram `tirados` estantes, e havia uma a mais.
            let estantes_iniciais = tirados + 1;
            let direto = estantes_iniciais * por_estante - por_estante - tirados;
            let por_estante_que_ficou = tirados * (por_estante - 1);
            assert_eq!(direto, por_estante_que_ficou);
            confere_gabarito(p, Some(inteiro(direto)));
            confere_distratores(p, |x| *x == inteiro(direto));
            assert!(valores_de_erro(p).is_empty(), "{id}: sem erro previsto");
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 22);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let (a, b) = (A, B);
    let total = a * b;
    // Agrupar: 36 = 4 × 9 e 25 × 4 = 100.
    let (c, d) = (4, 9);
    assert_eq!(c * d, b);
    let (cem, cento_e_pouco) = (a * c, 125 * 8);
    // Distribuir: 36 = 30 + 6.
    let (p, q) = (30, 6);
    assert_eq!(p + q, b);
    // Compensar: 36 = 40 − 4.
    let (maior, tirar) = (40, 4);
    assert_eq!(maior - tirar, b);
    // Dobro e metade: 25 × 36 = 50 × 18 = 100 × 9.
    assert_eq!(2 * a * (b / 2), total);
    assert_eq!(4 * a * (b / 4), total);

    let trechos = [
        format!("O {b} é {c} × {d}, então {a} × {b} é igual a {a} × {c} × {d}"),
        format!("{a} × {c} × {d} = {cem} × {d} = {total}"),
        format!(
            "{a} × {c} = {cem} e 125 × 8 = {}",
            com_milhar(cento_e_pouco)
        ),
        format!("{a} × {p} + {a} × {q} = {} + {} = {total}", a * p, a * q),
        format!("{a} × {p} + {q} daria {}", a * p + q),
        format!("{a} × {maior} = {}", com_milhar(a * maior)),
        format!("Tiro {tirar} grupos de {a}, que são {}", a * tirar),
        format!(
            "{a} × {maior} − {a} × {tirar} = {} − {} = {total}",
            com_milhar(a * maior),
            a * tirar
        ),
        format!("{} × {} = {} × {} = {total}", 2 * a, b / 2, 4 * a, b / 4),
        format!("{total} lápis"),
        // Do contrário: 25 vezes n dá 900.
        format!(
            "{total} ÷ 100 = {} e {} × 4 = {b}",
            total / 100,
            total / 100
        ),
        format!("100 tem quatro {a}"),
    ];
    confere_falas(&falas, &trechos);
    assert_eq!(100 / a, 4, "100 tem quatro 25");
    assert_eq!(total / 100 * 4, b);

    // Segundo exemplo: 99 × 8 de dois jeitos.
    let s = SEGUNDO_EXEMPLO;
    let exemplo = 99 * s;
    assert_eq!(exemplo, 100 * s - s);
    assert_eq!(exemplo, 90 * s + 9 * s);
    confere_falas(
        &falas,
        &[
            format!("100 × {s} = {}", 100 * s),
            format!("{} − {s} = {exemplo}", 100 * s),
            format!(
                "99 × {s} = 90 × {s} + 9 × {s} = {} + {} = {exemplo}",
                90 * s,
                9 * s
            ),
        ],
    );

    // A revisão traz as peças: 25 × 4, 100 × 9 e 25 × 6 aparecem na exposição.
    let revisao = [a * c, 100 * d, a * 6];
    assert_eq!(revisao, [100, 900, 150]);
    for peca in revisao {
        assert!(
            falas.iter().any(|f| f.contains(&peca.to_string())),
            "a exposição não usa {peca}, que a revisão recupera"
        );
    }
    // O fim da exposição apresenta o problema novo, de 25 × 28.
    assert!(
        falas
            .last()
            .is_some_and(|f| f.contains("25 caixas com 28 canetas"))
    );

    // Quadro.
    confere_quadro(aula, "q-ancora-1", &format!("{a} × {b}"));
    confere_quadro(aula, "q-ancora-2", &format!("{total} lápis"));
    confere_quadro(aula, "q-inversa", &format!("{a} × n = {total} → n = {b}"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("99 × {s} = {} − {s} = {exemplo}", 100 * s),
    );
    confere_quadro(
        aula,
        "q-agrupar",
        &format!("{a} × {c} × {d} = {cem} × {d} = {total}"),
    );
    confere_quadro(
        aula,
        "q-distribuir",
        &format!("{a} × {p} + {a} × {q} = {} + {} = {total}", a * p, a * q),
    );
    confere_quadro(
        aula,
        "q-compensar",
        &format!(
            "{a} × {maior} − {a} × {tirar} = {} − {} = {total}",
            com_milhar(a * maior),
            a * tirar
        ),
    );
    confere_quadro(
        aula,
        "q-dobro-metade",
        &format!("{} × {} = {} × {} = {total}", 2 * a, b / 2, 4 * a, b / 4),
    );
    confere_quadro(
        aula,
        "q-var-cuidado",
        &format!("{a} × 43 = {a} × 40 + {a} × 3"),
    );
    confere_quadro(aula, "q-var-geral", "99 × n = 100 × n − n");
    confere_quadro(
        aula,
        "q-sint-1",
        &format!(
            "{a} × {c} = {cem} e 125 × 8 = {}",
            com_milhar(cento_e_pouco)
        ),
    );
    assert_eq!(25 * 43, 25 * 40 + 25 * 3);
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-25-vezes-16",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-125-vezes-24",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-conta-da-bia",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-compensacao-some",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fator-que-falta",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-99-vezes-n",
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
    // A prática cobre os três níveis, uma pergunta em cada, e cada uma cita uma referência diferente.
    confere_estrutura_padrao(
        valida.aula(),
        [
            ("p-mil-vezes-mil-e-um", "ref-obmep-2022-n1-q1"),
            ("p-idades", "ref-canguru-2022-e-q10"),
            ("p-estantes", "ref-obmep-2024-n1-q6"),
        ],
        5,
    );
}
