//! `aulas/soma-e-diferenca.json`: dadas a soma e a diferença de duas quantidades, achar cada uma (tirar a diferença e
//! repartir) e igualar (passar metade da diferença). Tudo sai de `par`, uma busca pelos pares inteiros (a, b) com
//! a + b = soma e b − a = diferença, e do método da aula: (soma − diferença) ÷ 2.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "soma-e-diferenca";

/// Os pares inteiros (a, b), com a e b de 0 até a soma, tais que a + b = soma e b − a = dif (a é a menor quantidade).
fn par(soma: i64, dif: i64) -> Vec<(i64, i64)> {
    let mut pares = Vec::new();
    for a in 0..=soma {
        for b in 0..=soma {
            if a + b == soma && b - a == dif {
                pares.push((a, b));
            }
        }
    }
    pares
}

/// O único par da soma e da diferença (o problema tem solução e ela é única).
fn unico(soma: i64, dif: i64) -> (i64, i64) {
    so_um(par(soma, dif))
}

fn menor(soma: i64, dif: i64) -> i64 {
    unico(soma, dif).0
}

fn maior(soma: i64, dif: i64) -> i64 {
    unico(soma, dif).1
}

/// Quantos o que tem `a` passa ao que tem `b` (a > b) para ficarem iguais, por busca.
fn igualar(a: i64, b: i64) -> i64 {
    let passos: Vec<i64> = (0..=a).filter(|k| a - k == b + k).collect();
    assert_eq!(passos.len(), 1, "igualar({a}, {b}) = {passos:?}");
    passos[0]
}

// As regras de origem dos erros (os números de distrator saem daqui, nunca copiados do JSON).

/// `e-divide-sem-tirar`: divide a soma por 2 e para.
fn divide_sem_tirar(soma: i64) -> i64 {
    soma / 2
}

/// `e-tira-a-diferenca-depois`: divide a soma por 2 e depois tira (menor) ou soma (maior) a diferença inteira.
fn tira_depois(soma: i64, dif: i64, maior: bool) -> i64 {
    if maior {
        soma / 2 + dif
    } else {
        soma / 2 - dif
    }
}

/// `e-esquece-de-dividir`: tira (menor) ou soma (maior) a diferença da soma e não divide por 2.
fn esquece_de_dividir(soma: i64, dif: i64, maior: bool) -> i64 {
    if maior { soma + dif } else { soma - dif }
}

/// O método da aula para a menor quantidade.
fn pelo_metodo(soma: i64, dif: i64) -> i64 {
    (soma - dif) / 2
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-conta-das-meninas`: contas (alternativas) para a maior quantidade, com soma 34 e diferença 6.
    Meninas,
    /// `s-conta-do-maior`: contas para a maior quantidade, com soma 58 e diferença 14.
    DoMaior,
    /// `v-total-impar`: soma 85 e diferença 18, sem solução inteira.
    Impar,
    /// `v-regra`: a conta da menor quantidade em letras.
    Regra,
}
use Especifico::{DoMaior, Impar, Meninas, Regra};

/// Uma conta em (soma, diferença) que dá uma quantidade.
type Expressao = fn(i64, i64) -> i64;

const MENINAS: (i64, i64) = (34, 6);
const DO_MAIOR: (i64, i64) = (58, 14);
const IMPAR: (i64, i64) = (85, 18);

/// `ex-conta-das-meninas`: cada alternativa como conta, na ordem do JSON. A maior quantidade é a conta certa.
const CONTAS_DAS_MENINAS: [(&str, Expressao, Option<&str>); 5] = [
    (
        "(34 − 6) ÷ 2",
        |s, d| (s - d) / 2,
        Some("e-troca-maior-menor"),
    ),
    ("(34 + 6) ÷ 2", |s, d| (s + d) / 2, None),
    (
        "34 ÷ 2 + 6",
        |s, d| s / 2 + d,
        Some("e-tira-a-diferenca-depois"),
    ),
    ("34 + 6 ÷ 2", |s, d| s + d / 2, None),
    ("(34 + 6) × 2", |s, d| (s + d) * 2, None),
];

/// `s-conta-do-maior`: idem, na ordem do JSON.
const CONTAS_DO_MAIOR: [(&str, Expressao, Option<&str>); 5] = [
    ("58 ÷ 2", |s, _| s / 2, Some("e-divide-sem-tirar")),
    (
        "58 ÷ 2 + 14",
        |s, d| s / 2 + d,
        Some("e-tira-a-diferenca-depois"),
    ),
    ("58 + 14", |s, d| s + d, Some("e-esquece-de-dividir")),
    ("(58 + 14) ÷ 2", |s, d| (s + d) / 2, None),
    (
        "(58 − 14) ÷ 2",
        |s, d| (s - d) / 2,
        Some("e-troca-maior-menor"),
    ),
];

/// `v-regra`: cada alternativa como o **dobro** da quantidade que ela descreve (assim a divisão por 2 fica exata
/// mesmo quando a soma é ímpar), na ordem do JSON.
const REGRA: [(&str, Expressao, Option<&str>); 5] = [
    ("S ÷ 2", |s, _| s, Some("e-divide-sem-tirar")),
    (
        "S ÷ 2 − D",
        |s, d| s - 2 * d,
        Some("e-tira-a-diferenca-depois"),
    ),
    ("S − D", |s, d| 2 * (s - d), Some("e-esquece-de-dividir")),
    ("(S + D) ÷ 2", |s, d| s + d, Some("e-troca-maior-menor")),
    ("(S − D) ÷ 2", |s, d| s - d, None),
];

/// `v-total-impar`: as alternativas na ordem do JSON, com o erro de cada uma.
const ALTERNATIVAS_IMPAR: [(&str, Option<&str>); 5] = [
    ("42,5", Some("e-divide-sem-tirar")),
    ("33,5", None),
    ("Nenhum: 85 − 18 = 67 é ímpar e não dá para repartir", None),
    ("33", None),
    ("34", None),
];

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-86-menos-18",
            vec!["86", "18"],
            Conta {
                valor: 86 - 18,
                metodo: 86 - 20 + 2,
            },
        ),
        (
            "r-metade-de-68",
            vec!["68"],
            Conta {
                valor: (1..=68).find(|h| 2 * h == 68).expect("metade"),
                metodo: 68 / 2,
            },
        ),
        (
            "r-86-mais-18",
            vec!["86", "18"],
            Conta {
                valor: 86 + 18,
                metodo: 86 + 14 + 4,
            },
        ),
        // Exploração: 34 alunos, 6 meninas a mais.
        (
            "ex-meninos",
            vec!["34", "6"],
            Num {
                valor: menor(34, 6),
                metodo: pelo_metodo(34, 6),
                erros: vec![
                    ("e-divide-sem-tirar", divide_sem_tirar(34)),
                    ("e-tira-a-diferenca-depois", tira_depois(34, 6, false)),
                    ("e-esquece-de-dividir", esquece_de_dividir(34, 6, false)),
                ],
            },
        ),
        ("ex-conta-das-meninas", vec!["34", "6"], Proprio(Meninas)),
        (
            "ex-igualar",
            vec!["50", "32"],
            Num {
                valor: igualar(50, 32),
                metodo: (50 - 32) / 2,
                erros: vec![("e-da-a-diferenca-inteira", 50 - 32)],
            },
        ),
        (
            "ex-outro-par",
            vec!["100", "30"],
            Num {
                valor: maior(100, 30),
                metodo: (100 + 30) / 2,
                erros: vec![
                    ("e-tira-a-diferenca-depois", tira_depois(100, 30, true)),
                    ("e-troca-maior-menor", menor(100, 30)),
                    ("e-esquece-de-dividir", esquece_de_dividir(100, 30, true)),
                ],
            },
        ),
        // Variação.
        (
            "v-diferenca-24",
            vec!["86", "24"],
            Num {
                valor: menor(86, 24),
                metodo: pelo_metodo(86, 24),
                erros: vec![
                    ("e-tira-a-diferenca-depois", tira_depois(86, 24, false)),
                    ("e-esquece-de-dividir", esquece_de_dividir(86, 24, false)),
                    ("e-troca-maior-menor", maior(86, 24)),
                ],
            },
        ),
        (
            "v-tres-irmaos",
            vec!["96", "6"],
            Num {
                // O cacula a, o do meio a + 6 e o mais velho a + 12.
                valor: (0..=96)
                    .find(|a| a + (a + 6) + (a + 12) == 96)
                    .expect("existe"),
                metodo: (96 - 6 - 12) / 3,
                erros: vec![("e-divide-sem-tirar", 96 / 3)],
            },
        ),
        ("v-total-impar", vec!["85", "18"], Proprio(Impar)),
        (
            "v-diferenca-igual-a-soma",
            vec!["86"],
            Num {
                valor: menor(86, 86),
                metodo: pelo_metodo(86, 86),
                erros: vec![
                    ("e-divide-sem-tirar", divide_sem_tirar(86)),
                    ("e-troca-maior-menor", maior(86, 86)),
                ],
            },
        ),
        (
            "v-quanto-era-a-diferenca",
            vec!["9"],
            Num {
                // O mais velho (a + d) dá 9 e fica igual ao mais novo (a) com 9 a mais, para qualquer a.
                valor: unica_diferenca(),
                metodo: 9 + 9,
                erros: vec![("e-da-a-diferenca-inteira", 9)],
            },
        ),
        ("v-regra", vec!["S", "D"], Proprio(Regra)),
        // Síntese.
        (
            "sv-duas-caixas",
            vec!["70", "12"],
            Num {
                valor: maior(70, 12),
                metodo: (70 + 12) / 2,
                erros: vec![
                    ("e-tira-a-diferenca-depois", tira_depois(70, 12, true)),
                    ("e-troca-maior-menor", menor(70, 12)),
                ],
            },
        ),
        // Saída.
        (
            "s-menor",
            vec!["120", "28"],
            Num {
                valor: menor(120, 28),
                metodo: pelo_metodo(120, 28),
                erros: vec![
                    ("e-tira-a-diferenca-depois", tira_depois(120, 28, false)),
                    ("e-troca-maior-menor", maior(120, 28)),
                    ("e-esquece-de-dividir", esquece_de_dividir(120, 28, false)),
                ],
            },
        ),
        (
            "s-lapis",
            vec!["35", "19"],
            Num {
                valor: igualar(35, 19),
                metodo: (35 - 19) / 2,
                erros: vec![("e-da-a-diferenca-inteira", 35 - 19)],
            },
        ),
        ("s-conta-do-maior", vec!["58", "14"], Proprio(DoMaior)),
        // Prática.
        (
            "p-piquenique",
            vec!["31,00", "17,00"],
            Num {
                valor: igualar(31, 17),
                metodo: (31 - 17) / 2,
                erros: vec![("e-da-a-diferenca-inteira", 31 - 17)],
            },
        ),
        (
            "p-bolinhas",
            vec!["44", "4"],
            Num {
                valor: sol_das_bolinhas(),
                metodo: (44 - (4 + 4)) / 2 + (4 + 4),
                erros: vec![
                    ("e-divide-sem-tirar", divide_sem_tirar(44)),
                    // Lê a diferença como 4 (o que foi dado) e não como 8.
                    ("e-da-a-diferenca-inteira", (44 + 4) / 2),
                ],
            },
        ),
        (
            "p-somou-o-mesmo",
            vec!["50", "20", "23", "31"],
            Num {
                // Somou k a cada um dos três números escolhidos, que somam 50.
                valor: (0..=30)
                    .find(|k| (20 - k) + (23 - k) + (31 - k) == 50)
                    .expect("existe"),
                metodo: (20 + 23 + 31 - 50) / 3,
                erros: vec![("e-esquece-de-dividir", 20 + 23 + 31 - 50)],
            },
        ),
    ]
}

/// `v-quanto-era-a-diferenca`: a diferença `d` tal que, depois de o mais velho (a + d) dar 9 ao mais novo (a), os dois
/// ficam iguais, para qualquer `a` de 0 a 40. É única.
fn unica_diferenca() -> i64 {
    so_um(
        (0..=100)
            .filter(|d| (0..=40).all(|a| (a + d) - 9 == a + 9))
            .collect(),
    )
}

/// `p-bolinhas`: Rui e Sol somam 44; se a Sol dá 4 ao Rui, ficam iguais. A busca devolve as bolinhas da Sol.
fn sol_das_bolinhas() -> i64 {
    let pares: Vec<(i64, i64)> = (0..=44)
        .flat_map(|rui| (0..=44).map(move |sol| (rui, sol)))
        .filter(|(rui, sol)| rui + sol == 44 && rui + 4 == sol - 4)
        .collect();
    assert_eq!(pares, [(18, 26)]);
    pares[0].1
}

/// Os erros dos casos próprios: todos em alternativas, com ou sem valor numérico.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Meninas => erros_da_tabela(&CONTAS_DAS_MENINAS),
        DoMaior => erros_da_tabela(&CONTAS_DO_MAIOR),
        Regra => erros_da_tabela(&REGRA),
        // Só "42,5" (= 85 ÷ 2, exato) diz um número e tem erro.
        Impar => vec![("e-divide-sem-tirar".to_string(), Some(razao(IMPAR.0, 2)))],
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Meninas | DoMaior => {
            // Só a conta certa dá a maior quantidade do par.
            let (soma, dif) = if matches!(caso, Meninas) {
                MENINAS
            } else {
                DO_MAIOR
            };
            let tabela = if matches!(caso, Meninas) {
                &CONTAS_DAS_MENINAS
            } else {
                &CONTAS_DO_MAIOR
            };
            let alvo = maior(soma, dif);
            confere_formulas(p, tabela, |f| f(soma, dif) == alvo);
        }
        Impar => {
            let (soma, dif) = IMPAR;
            assert!(par(soma, dif).is_empty(), "85 e 18 não têm par inteiro");
            // O texto das alternativas é exatamente o da tabela, com os erros dela.
            let textos: Vec<&str> = ALTERNATIVAS_IMPAR.iter().map(|(t, _)| *t).collect();
            let (alts, _) = textos_das_alternativas(p, &textos);
            for (a, (texto, erro)) in alts.iter().zip(ALTERNATIVAS_IMPAR) {
                assert_eq!(a.erro.as_deref(), erro, "erro de `{texto}`");
            }
            confere_gabarito(p, None);
            // Nenhuma alternativa que diz número é um par possível: ou não é inteira (33,5 e 42,5, que não contam
            // figurinhas), ou não fecha a conta (33 + 51 = 84).
            confere_distratores(p, |x| {
                x.denominador() == 1 && par(soma, dif).iter().any(|(a, _)| inteiro(*a) == *x)
            });
            confere_explicacao_da(p, "85 − 18 = 67");
        }
        Regra => {
            // Para toda soma S de 0 a 60 e diferença D de 0 a S com S − D par, a conta certa dá o dobro da menor
            // quantidade; cada errada falha em algum par.
            let somas_e_difs: Vec<(i64, i64)> = (0..=60)
                .flat_map(|s| (0..=s).map(move |d| (s, d)))
                .filter(|(s, d)| (s - d) % 2 == 0)
                .collect();
            confere_formulas(p, &REGRA, |f| {
                somas_e_difs
                    .iter()
                    .all(|(s, d)| f(*s, *d) == 2 * menor(*s, *d))
            });
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 35);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 86 figurinhas, o mais velho tem 18 a mais.
    let (soma, dif) = (86, 18);
    let (novo, velho) = unico(soma, dif);
    assert_eq!((novo, velho), (34, 52));
    let sem_dif = soma - dif;
    let com_dif = soma + dif;
    let meio = soma / 2;
    let passa = dif / 2;
    // Os três jeitos dão a mesma resposta.
    assert_eq!(sem_dif / 2, novo, "tirar a diferença");
    assert_eq!(novo + dif, velho);
    assert_eq!(com_dif / 2, velho, "somar a diferença");
    assert_eq!(velho - dif, novo);
    assert_eq!(
        (meio - passa, meio + passa),
        (novo, velho),
        "partir do meio"
    );
    assert_eq!(novo + velho, soma, "conferindo a soma");
    assert_eq!(velho - novo, dif, "conferindo a diferença");
    // Igualar: passar metade; passar a diferença inteira só troca os dois.
    assert_eq!(igualar(velho, novo), passa);
    assert_eq!((velho - dif, novo + dif), (novo, velho));

    // Segundo exemplo: caneta e caderno, R$ 23,00 e R$ 7,00 a mais.
    let (total, a_mais) = (23, 7);
    let (caneta, caderno) = unico(total, a_mais);
    assert_eq!((caneta, caderno), (8, 15));
    assert_eq!(total - a_mais, 16);
    assert_eq!(16 / 2, caneta);

    confere_falas(
        &falas,
        &[
            format!("{soma} − {dif} = {sem_dif}"),
            format!("{sem_dif} ÷ 2 = {novo}"),
            format!("{novo} + {dif} = {velho}"),
            format!("{soma} + {dif} = {com_dif}"),
            format!("{com_dif} ÷ 2 = {velho}"),
            format!("{velho} − {dif} = {novo}"),
            format!("{soma} ÷ 2 = {meio}"),
            format!("{dif} ÷ 2 = {passa}"),
            format!("{meio} − {passa} = {novo} e {meio} + {passa} = {velho}"),
            format!("{novo} + {velho} = {soma}"),
            format!("{velho} − {novo} = {dif}"),
            format!("{total} − {a_mais} = {}", total - a_mais),
            format!("{} ÷ 2 = {caneta}", total - a_mais),
            format!("R$ {caneta},00"),
            format!("R$ {a_mais},00"),
            format!("R$ {caderno},00"),
        ],
    );
    // A revisão traz as peças: 68, 34 e 104.
    assert_eq!([sem_dif, sem_dif / 2, com_dif], [68, 34, 104]);

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{soma} figurinhas; o mais velho tem {dif} a mais"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("mais novo: {novo}; mais velho: {velho}"),
    );
    confere_quadro(aula, "q-igualar", &format!("igualar: {dif} ÷ 2 = {passa}"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("R$ {total},00; caderno R$ {a_mais},00 a mais → caneta R$ {caneta},00"),
    );
    confere_quadro(
        aula,
        "q-tirar",
        &format!("({soma} − {dif}) ÷ 2 = {sem_dif} ÷ 2 = {novo}"),
    );
    confere_quadro(
        aula,
        "q-somar",
        &format!("({soma} + {dif}) ÷ 2 = {com_dif} ÷ 2 = {velho}"),
    );
    confere_quadro(
        aula,
        "q-meio",
        &format!("{soma} ÷ 2 = {meio}; {meio} − {passa} = {novo} e {meio} + {passa} = {velho}"),
    );
    confere_quadro(
        aula,
        "q-conferir",
        &format!("{novo} + {velho} = {soma} e {velho} − {novo} = {dif}"),
    );
    // Variações: soma ímpar sem solução, e três irmãos.
    let (soma_impar, dif_impar) = IMPAR;
    assert_eq!((soma_impar - dif_impar) % 2, 1);
    confere_quadro(
        aula,
        "q-var-impar",
        &format!(
            "{soma_impar} − {dif_impar} = {}: ímpar, não dá",
            soma_impar - dif_impar
        ),
    );
    let cacula = (96 - 6 - 12) / 3;
    assert_eq!(cacula, 26);
    confere_quadro(
        aula,
        "q-var-tres",
        &format!(
            "96 − 6 − 12 = {}; {} ÷ 3 = {cacula}",
            96 - 6 - 12,
            96 - 6 - 12
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "menor = (soma − diferença) ÷ 2; maior = menor + diferença",
    );
    confere_quadro(aula, "q-sint-2", "para igualar, passe metade da diferença");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-diferenca-24",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tres-irmaos",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-total-impar",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-diferenca-igual-a-soma",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quanto-era-a-diferenca",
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
            ("p-piquenique", "ref-obmep-2023-n1-q8"),
            ("p-bolinhas", "ref-canguru-2026-e-q18"),
            ("p-somou-o-mesmo", "ref-obmep-2024-n1-q15"),
        ],
        5,
    );
}
