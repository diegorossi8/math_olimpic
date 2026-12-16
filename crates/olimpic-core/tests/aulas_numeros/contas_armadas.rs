//! `aulas/contas-armadas.json`: algarismos escondidos em contas armadas, coluna por coluna e por valor posicional.
//! Os gabaritos saem da enumeração dos algarismos (com e sem a condição "letras diferentes") e do método da aula
//! (coluna por coluna, com o vai-um), e os erros, das regras de origem (`sem_emprestar`, o vai-um esquecido...).

// As contas da tabela mostram a estrutura (`2 × 8 + 3 × 3`, `5 × 1`), mesmo com fator 1.
#![allow(clippy::identity_op)]

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Alts, Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{
    CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, TipoEtapa,
};
use olimpic_core::motor::textos_falados;
use olimpic_core::voz::texto_falado;

const ID: &str = "contas-armadas";

/// A subtração "ao contrário": em cada coluna, o maior algarismo menos o menor, sem emprestar (`e-subtrai-ao-contrario`).
fn sem_emprestar(a: i64, b: i64) -> i64 {
    let (a, b) = (a.to_string(), b.to_string());
    let b = format!("{b:0>width$}", width = a.len());
    a.chars()
        .zip(b.chars())
        .map(|(x, y)| {
            let d = i64::from(x.to_digit(10).expect("dígito"))
                - i64::from(y.to_digit(10).expect("dígito"));
            d.abs().to_string()
        })
        .collect::<String>()
        .parse()
        .expect("inteiro")
}

/// Os pares de algarismos (B, C) que fazem `vale(B, C)` verdadeiro, B de `b_min` a 9 e C de `c_min` a 9.
fn pares(b_min: i64, c_min: i64, vale: impl Fn(i64, i64) -> bool) -> Vec<(i64, i64)> {
    (b_min..=9)
        .flat_map(|b| (c_min..=9).map(move |c| (b, c)))
        .filter(|(b, c)| vale(*b, *c))
        .collect()
}

/// B C + C B, com B C = 10 × B + C.
fn soma_espelho(b: i64, c: i64) -> i64 {
    (10 * b + c) + (10 * c + b)
}

/// O valor que `f` dá a todos os pares (e só um valor).
fn valor_unico(achados: impl Iterator<Item = i64>) -> i64 {
    let conjunto: BTreeSet<i64> = achados.collect();
    assert_eq!(conjunto.len(), 1, "o valor não é único: {conjunto:?}");
    *conjunto.iter().next().expect("há um valor")
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-150`: não existe solução; o erro está numa alternativa numérica entre as que não são.
    Nenhum { erros: Erros },
    /// `v-sempre-11`: expressões em B e C.
    Expressoes,
}
use Especifico::{Expressoes, Nenhum};

fn casos() -> Vec<Linha<Especifico>> {
    let ex = pares(0, 1, |b, c| 40 + b + 10 * c + 6 == 103);
    let v5 = pares(0, 1, |b, c| 50 + b + 10 * c + 8 == 121);
    let vsub = pares(0, 1, |b, c| 70 + b - (10 * c + 6) == 29);
    let s3 = pares(0, 1, |b, c| 30 + b + 10 * c + 4 == 81);
    let de_154 = pares(1, 1, |b, c| soma_espelho(b, c) == 154);
    let de_176 = pares(1, 1, |b, c| soma_espelho(b, c) == 176);
    let de_143 = pares(1, 1, |b, c| soma_espelho(b, c) == 143 && c == 4);
    let (ex_b, ex_c) = so_um(ex);
    let (v5_c, vsub_c, s3_b) = (so_um(v5).1, so_um(vsub).1, so_um(s3).0);
    let (s143_b, s143_c) = so_um(de_143);
    vec![
        (
            "r-8-mais-7",
            vec!["8 + 7"],
            Conta {
                valor: 8 + 7,
                metodo: 5 + 10 * 1,
            },
        ),
        (
            "r-1-6-9",
            vec!["1 + 6 + 9"],
            Conta {
                valor: 1 + 6 + 9,
                metodo: 9 + 6 + 1,
            },
        ),
        (
            "r-quarenta-e-sete",
            vec!["10 × 4 + 7"],
            Conta {
                valor: 10 * 4 + 7,
                metodo: "47".parse().expect("inteiro"),
            },
        ),
        // Exploração: 4B + C6 = 103.
        (
            "ex-unidades",
            vec!["4 B + C 6 = 103"],
            Num {
                valor: ex_b,
                metodo: (0..=9).find(|b| (b + 6) % 10 == 3).expect("existe"),
                erros: vec![("e-subtrai-ao-contrario", 6 - 3)],
            },
        ),
        (
            "ex-dezenas",
            vec!["4 B + C 6 = 103"],
            Num {
                valor: ex_c,
                metodo: (1..=9).find(|c| (4 + c + 1) % 10 == 0).expect("existe"),
                erros: vec![("e-esquece-vai-um", 10 - 4)],
            },
        ),
        (
            "ex-valor",
            vec!["B C + C B = 154"],
            Alts {
                valor: valor_unico(de_154.iter().map(|(b, c)| b + c)),
                metodo: 154 / 11,
                alternativas: vec![
                    (7, None),
                    (10, None),
                    (14, None),
                    (15, None),
                    (154 / 2, Some("e-valor-da-casa")),
                ],
            },
        ),
        (
            "ex-inversa",
            vec!["38", "105"],
            Num {
                valor: (1..105).find(|n| n + 38 == 105).expect("existe"),
                metodo: 105 - 38,
                erros: vec![
                    ("e-desfaz-errado", 105 + 38),
                    ("e-subtrai-ao-contrario", sem_emprestar(105, 38)),
                ],
            },
        ),
        // Variação.
        (
            "v-5b-c8",
            vec!["5 B + C 8 = 121"],
            Num {
                valor: v5_c,
                metodo: {
                    let b = (0..=9).find(|b| (b + 8) % 10 == 1).expect("existe");
                    (1..=9)
                        .find(|c| (5 + c + 1) % 10 == 2 && b == 3)
                        .expect("existe")
                },
                erros: vec![("e-esquece-vai-um", 12 - 5)],
            },
        ),
        (
            "v-subtracao",
            vec!["7 B − C 6 = 29"],
            Num {
                valor: vsub_c,
                metodo: {
                    // Unidades: falta emprestar, 10 + B − 6 = 9. Dezenas: 7 − 1 − C = 2.
                    let b = (0..=9).find(|b| 10 + b - 6 == 9).expect("existe");
                    (1..=9).find(|c| 7 - 1 - c == 2 && b == 5).expect("existe")
                },
                erros: vec![("e-esquece-vai-um", 7 - 2)],
            },
        ),
        (
            "v-150",
            vec!["B C + C B = 150"],
            Proprio(Nenhum {
                erros: vec![("e-valor-da-casa", 150 / 2)],
            }),
        ),
        (
            "v-maior-soma",
            vec!["algarismos diferentes"],
            Num {
                valor: pares(1, 1, |b, c| b != c)
                    .iter()
                    .map(|(b, c)| soma_espelho(*b, *c))
                    .max()
                    .expect("há pares"),
                metodo: 11 * (9 + 8),
                erros: vec![(
                    "e-ignora-condicao",
                    pares(1, 1, |_, _| true)
                        .iter()
                        .map(|(b, c)| soma_espelho(*b, *c))
                        .max()
                        .expect("há pares"),
                )],
            },
        ),
        (
            "v-de-13",
            vec!["B + C = 13"],
            Num {
                valor: valor_unico(
                    pares(1, 1, |b, c| b + c == 13)
                        .iter()
                        .map(|(b, c)| soma_espelho(*b, *c)),
                ),
                metodo: 11 * 13,
                erros: vec![("e-valor-da-casa", 2 * 13)],
            },
        ),
        (
            "v-sempre-11",
            vec!["quaisquer algarismos"],
            Proprio(Expressoes),
        ),
        // Síntese.
        (
            "sv-176",
            vec!["B C + C B = 176"],
            Num {
                valor: valor_unico(de_176.iter().map(|(b, c)| b + c)),
                metodo: 176 / 11,
                erros: vec![("e-valor-da-casa", 176 / 2)],
            },
        ),
        // Saída.
        (
            "s-3b-c4",
            vec!["3 B + C 4 = 81"],
            Num {
                valor: s3_b,
                metodo: (0..=9).find(|b| (b + 4) % 10 == 1).expect("existe"),
                erros: vec![("e-subtrai-ao-contrario", 4 - 1)],
            },
        ),
        (
            "s-143",
            vec!["B C + C B = 143", "C = 4"],
            Alts {
                valor: 10 * s143_b + s143_c,
                metodo: 10 * (143 / 11 - 4) + 4,
                alternativas: vec![(49, None), (13, None), (94, None), (71, None), (104, None)],
            },
        ),
        (
            "s-mais-58",
            vec!["58", "123"],
            Num {
                valor: (1..123).find(|n| n + 58 == 123).expect("existe"),
                metodo: 123 - 58,
                erros: vec![
                    ("e-desfaz-errado", 123 + 58),
                    ("e-subtrai-ao-contrario", sem_emprestar(123, 58)),
                ],
            },
        ),
        // Prática.
        ("p-cartoes", vec!["3 B, C 5 e D 2", "150"], {
            // 3B + C5 + D2 = 150, com e sem "algarismos diferentes".
            let todas: Vec<(i64, i64, i64)> = (0..=9)
                .flat_map(|b| (1..=9).flat_map(move |c| (1..=9).map(move |d| (b, c, d))))
                .filter(|(b, c, d)| 30 + b + 10 * c + 5 + 10 * d + 2 == 150)
                .collect();
            let diferentes: Vec<_> = todas
                .iter()
                .filter(|(b, c, d)| b != c && b != d && c != d)
                .collect();
            assert_eq!((todas.len(), diferentes.len()), (8, 6));
            let valor = valor_unico(todas.iter().map(|(b, c, d)| b + c + d));
            assert_eq!(
                valor,
                valor_unico(diferentes.iter().map(|(b, c, d)| b + c + d))
            );
            Num {
                valor,
                // Unidades: B + 7 = 10, B = 3, vai 1; dezenas: 3 + C + D + 1 = 15, C + D = 11.
                metodo: 3 + (15 - 3 - 1),
                // Sem o vai-um: 3 + C + D = 15, C + D = 12.
                erros: vec![("e-esquece-vai-um", 3 + (15 - 3))],
            }
        }),
        (
            "p-cinco-letras",
            vec!["B C D + F G = 1.040", "nenhum é zero"],
            {
                let solucoes = cinco_letras();
                assert_eq!(solucoes.len(), 12);
                Num {
                    valor: valor_unico(solucoes.iter().map(|s| s.iter().sum())),
                    // D + G = 10 (vai 1); C + F + 1 = 14; B + 1 = 10.
                    metodo: 9 + (14 - 1) + 10,
                    // Sem o vai-um: C + F = 14.
                    erros: vec![("e-esquece-vai-um", 9 + 14 + 10)],
                }
            },
        ),
        ("p-divisao", vec!["1, 3, 5, 7 e 9"], {
            let divisoes = divisoes_exatas();
            assert_eq!(divisoes, [(57, 19, 3)]);
            Num {
                valor: divisoes[0].2,
                metodo: 57 / 19,
                erros: vec![],
            }
        }),
    ]
}

/// B C D + F G = 1040, cinco algarismos de 1 a 9 diferentes entre si: todas as soluções (B, C, D, F, G).
fn cinco_letras() -> Vec<[i64; 5]> {
    let mut achadas = Vec::new();
    for mascara in 0_u32..(1 << 9) {
        if mascara.count_ones() != 5 {
            continue;
        }
        let escolhidos: Vec<i64> = (0..9)
            .filter(|i| mascara >> i & 1 == 1)
            .map(|i| i + 1)
            .collect();
        for p in permutacoes(&escolhidos) {
            let [b, c, d, f, g] = [p[0], p[1], p[2], p[3], p[4]];
            if 100 * b + 10 * c + d + 10 * f + g == 1040 {
                achadas.push([b, c, d, f, g]);
            }
        }
    }
    achadas
}

/// Os cinco algarismos 1, 3, 5, 7, 9, cada um uma vez: (dividendo, divisor, quociente) de toda divisão exata.
fn divisoes_exatas() -> Vec<(i64, i64, i64)> {
    permutacoes(&[1, 3, 5, 7, 9])
        .into_iter()
        .filter_map(|p| {
            let (a, b, q) = (10 * p[0] + p[1], 10 * p[2] + p[3], p[4]);
            (a == b * q).then_some((a, b, q))
        })
        .collect()
}

/// Os erros dos casos próprios: `v-150` (valor numa alternativa) e `v-sempre-11` (alternativas que não dizem número).
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Nenhum { erros } => erros_com_valor(erros),
        Expressoes => erros_da_tabela(&EXPRESSOES),
    }
}

/// `v-sempre-11`: cada alternativa como função de (B, C), na ordem do JSON.
type Expressao = fn(i64, i64) -> i64;
const EXPRESSOES: [(&str, Expressao, Option<&str>); 5] = [
    ("2 × (B + C)", |b, c| 2 * (b + c), Some("e-valor-da-casa")),
    ("10 × (B + C)", |b, c| 10 * (b + c), None),
    ("11 × (B + C)", |b, c| 11 * (b + c), None),
    ("11 × B + C", |b, c| 11 * b + c, None),
    ("B × C + C × B", |b, c| b * c + c * b, None),
];

#[test]
fn sem_emprestar_e_a_subtracao_ao_contrario() {
    assert_eq!(sem_emprestar(105, 38), 133);
    assert_eq!(sem_emprestar(123, 58), 135);
    assert_eq!(sem_emprestar(81, 44), 43);
}

#[test]
fn a_condicao_de_algarismos_diferentes_nao_muda_a_solucao() {
    // Âncora: B C + C B = D B D, com e sem "letras diferentes".
    let todas: Vec<(i64, i64, i64)> = (1..=9)
        .flat_map(|b| (1..=9).flat_map(move |c| (1..=9).map(move |d| (b, c, d))))
        .filter(|(b, c, d)| soma_espelho(*b, *c) == 100 * d + 10 * b + d)
        .collect();
    assert_eq!(todas, [(2, 9, 1)]);
    // 4 B + C 6 = 103 (B de 0 a 9, C de 1 a 9): a solução (7, 5) já tem algarismos diferentes.
    let (b, c) = so_um(pares(0, 1, |b, c| 40 + b + 10 * c + 6 == 103));
    assert!(b != c);
    // Segundo exemplo: 6 B + C 7 = 145.
    let (b, c) = so_um(pares(0, 1, |b, c| 60 + b + 10 * c + 7 == 145));
    assert_eq!((b, c), (8, 7));
    assert_eq!((68 + 77, 29 + 92, 121 - 92), (145, 121, 29));
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, id, caso| match caso {
        Nenhum { .. } => {
            assert!(pares(1, 1, |b, c| soma_espelho(b, c) == 150).is_empty());
            assert_ne!(150 % 11, 0, "{id}: 150 não é múltiplo de 11");
            // Nenhum valor dito nas alternativas resolve a conta.
            confere_distratores(p, |x| {
                !pares(1, 1, |b, c| {
                    soma_espelho(b, c) == 150 && inteiro(b + c) == *x
                })
                .is_empty()
            });
            confere_gabarito(p, None);
        }
        Expressoes => {
            // Só uma expressão vale para todo par B, C de 1 a 9; cada errada falha em algum par.
            confere_formulas(p, &EXPRESSOES, |f| {
                pares(1, 1, |_, _| true)
                    .iter()
                    .all(|(b, c)| f(*b, *c) == soma_espelho(*b, *c))
            });
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 17);
}

#[test]
fn o_erro_do_valor_da_casa_le_bc_como_b_mais_c() {
    // B C lido como B + C: (B + C) + (C + B).
    for (b, c) in pares(1, 1, |_, _| true) {
        assert_eq!(EXPRESSOES[0].1(b, c), (b + c) + (c + b));
    }
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: B C + C B = D B D.
    let (b, c, d) = (2, 9, 1);
    assert_eq!(soma_espelho(b, c), 100 * d + 10 * b + d);
    let conta = (10 * b + c, 10 * c + b, soma_espelho(b, c));
    assert_eq!(conta, (29, 92, 121));
    // Duas parcelas de 2 algarismos somam menos de 200: a maior soma possível é 99 + 99 = 198.
    let maior_soma = (10..100).max().expect("há números") * 2;
    assert!(maior_soma < 200);
    // Unidades: C + B termina em 1 e dois algarismos somam no máximo 18: C + B = 11, vai 1.
    assert_eq!(c + b, 11);
    assert!((1..=18).filter(|s| s % 10 == 1).eq([1, 11]));
    // Dezenas: B + C + 1 = 12: escreve 2 (B) e vai 1 (D).
    assert_eq!((b + c + 1) % 10, b);
    assert_eq!((b + c + 1) / 10, d);
    assert_eq!(c, 11 - b);
    // Valor posicional: 11 × (B + C) = 121.
    assert_eq!(11 * (b + c), 121);
    assert_eq!(121 / 11, 11);
    // Conta inversa.
    assert_eq!(121 - conta.1, conta.0);

    // Segundo exemplo: 6 B + C 7 = 145.
    let (b2, c2) = so_um(pares(0, 1, |b, c| 60 + b + 10 * c + 7 == 145));
    assert_eq!((b2, c2), (8, 7));
    assert_eq!((b2 + 7) % 10, 5);
    assert_eq!((b2 + 7) / 10, 1);
    assert_eq!(6 + c2 + 1, 14);
    assert_eq!(10 * 6 + b2 + 10 * c2 + 7, 145);

    // Exploração: 4 B + C 6 = 103, resolvida na tela com B = 7 e C = 5.
    let (eb, ec) = so_um(pares(0, 1, |b, c| 40 + b + 10 * c + 6 == 103));
    assert_eq!(40 + eb + 10 * ec + 6, 47 + 56);

    confere_falas(
        &falas,
        &[
            "duas parcelas de 2 algarismos somam menos de 200".to_string(),
            format!("D = {d}"),
            "dois algarismos somam no máximo 18".to_string(),
            format!("C + B = {}", c + b),
            format!("B + C + 1 = {} + 1 = {}", b + c, b + c + 1),
            format!("B = {b}"),
            format!("C = {} − {b} = {c}", c + b),
            format!("{} + {} = {}", conta.0, conta.1, conta.2),
            "10 × B + C".to_string(),
            "10 × C + B".to_string(),
            "11 × B + 11 × C = 11 × (B + C)".to_string(),
            format!("11 × 11 = {}", conta.2),
            format!("{} − {} = {}", conta.2, conta.1, conta.0),
            format!("B = {b2} e vai 1"),
            format!("6 + C + 1 = {}", 6 + c2 + 1),
            format!("C = {c2}"),
            format!("6 + {c2} + 1 = {}", 6 + c2 + 1),
            format!("{} + {} = 145", 60 + b2, 10 * c2 + 7),
        ],
    );

    // A revisão traz as peças: 8 + 7 = 15 (o vai-um) e 10 × 4 + 7 = 47.
    assert_eq!([8 + 7, 1 + 6 + 9, 10 * 4 + 7], [15, 16, 47]);

    // Quadro.
    confere_quadro(aula, "q-ancora-1", "BC + CB = DBD");
    confere_quadro(aula, "q-ancora-2", "letras diferentes");
    confere_quadro(
        aula,
        "q-conferir",
        &format!("{} − {} = {}", conta.2, conta.1, conta.0),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("6B + C7 = 145: B = {b2}, C = {c2}"),
    );
    confere_quadro(aula, "q-maior-ordem", &format!("menos de 200: D = {d}"));
    confere_quadro(aula, "q-unidades", &format!("C + B = {}, vai 1", c + b));
    confere_quadro(
        aula,
        "q-dezenas",
        &format!("{} + 1 = {}: B = {b}, C = {c}", b + c, b + c + 1),
    );
    confere_quadro(aula, "q-valor", "BC + CB = 11 × (B + C)");
    confere_quadro(
        aula,
        "q-var-impossivel",
        &format!("{} não é múltiplo de 11", 150),
    );
    assert_ne!(150 % 11, 0);
    confere_quadro(aula, "q-sint-1", "BC = 10 × B + C");
    confere_quadro(aula, "q-sint-2", "no máximo 1");
}

#[test]
fn letras_na_voz() {
    // A voz lê letra por letra só quando as consoantes estão separadas por espaço.
    assert_eq!(
        texto_falado("B C + C B = D B D"),
        "bê cê mais cê bê é igual a dê bê dê"
    );
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let mut conferidos = 0;
    for texto in textos_falados(aula) {
        // Nenhum par de maiúsculas coladas ("BC", "DBD", "FG") em texto falado: a voz diria "bece".
        let chars: Vec<char> = texto.chars().collect();
        for par in chars.windows(2) {
            assert!(
                !(par[0].is_ascii_uppercase() && par[1].is_ascii_uppercase()),
                "letras coladas em texto falado: `{texto}`"
            );
        }
        conferidos += 1;
    }
    assert!(conferidos > 50);
    // No quadro (que não é falado) a forma compacta fica.
    assert!(
        textos_do_quadro(aula)
            .values()
            .any(|t| t.contains("BC + CB = DBD"))
    );
    // Toda letra de algarismo escondido é uma destas consoantes; as vogais soltas são só as palavras A, E e O.
    for texto in textos_falados(aula) {
        for palavra in texto.split(|c: char| !c.is_alphabetic()) {
            if palavra.len() == 1 {
                let ch = palavra.chars().next().expect("uma letra");
                if ch.is_ascii_uppercase() {
                    assert!(
                        "BCDFG".contains(ch) || "AEO".contains(ch),
                        "letra inesperada `{ch}` em `{texto}`"
                    );
                }
            }
        }
    }
    // O primeiro texto falado da âncora com letras usa o mesmo problema do quadro.
    assert!(
        falas_da_etapa(aula, TipoEtapa::Ancora)
            .iter()
            .any(|f| f.contains("B C + C B = D B D"))
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-5b-c8",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-subtracao",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-150",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-maior-soma",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-de-13",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sempre-11",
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
            ("p-cartoes", "ref-canguru-2024-e-q17"),
            ("p-cinco-letras", "ref-obmep-2025-n1-q14"),
            ("p-divisao", "ref-obmep-2024-n1-q10"),
        ],
        5,
    );
}
