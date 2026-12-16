//! `aulas/soma-dos-algarismos.json`: o menor e o maior número com uma soma de algarismos dada. Tudo sai de uma tabela
//! das somas de 0 a 99.999 (uma soma S ≤ 44 cabe em 5 algarismos), montada por recorrência, e do método da aula:
//! dividir S por 9 (o resto vai na frente, os 9 vão atrás).

use std::collections::BTreeSet;
use std::sync::OnceLock;

use crate::comum::aulas::Caso::{Alts, Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "soma-dos-algarismos";
const LIMITE: i64 = 100_000;

/// `SOMAS[n]` = soma dos algarismos de `n`, por recorrência (soma de `n ÷ 10` mais `n mod 10`): um segundo caminho.
fn somas() -> &'static [i64] {
    static SOMAS: OnceLock<Vec<i64>> = OnceLock::new();
    SOMAS.get_or_init(|| {
        let mut v = vec![0_i64; LIMITE as usize];
        for n in 1..LIMITE as usize {
            v[n] = v[n / 10] + (n % 10) as i64;
        }
        v
    })
}

/// O menor `n ≥ 1` com soma `s` que passa no `filtro`.
fn menor_com(s: i64, filtro: impl Fn(i64) -> bool) -> i64 {
    (1..LIMITE)
        .find(|n| somas()[*n as usize] == s && filtro(*n))
        .expect("existe")
}

/// O maior `n` com `k` algarismos, soma `s` e que passa no `filtro`.
fn maior_com(s: i64, k: u32, filtro: impl Fn(i64) -> bool) -> i64 {
    (10_i64.pow(k - 1)..10_i64.pow(k))
        .rev()
        .find(|n| somas()[*n as usize] == s && filtro(*n))
        .expect("existe")
}

fn menor(s: i64) -> i64 {
    menor_com(s, |_| true)
}

fn menor_de(s: i64, k: usize) -> i64 {
    menor_com(s, |n| quantidade_de_algarismos(n) == k)
}

fn maior(s: i64, k: u32) -> i64 {
    maior_com(s, k, |_| true)
}

/// O método da aula: S = 9 × q + r; o resto `r` (se houver) vai na frente e os `q` noves atrás.
fn por_divisao(s: i64) -> i64 {
    let (q, r) = (s / 9, s % 9);
    let frente = if r > 0 { r.to_string() } else { String::new() };
    format!("{frente}{}", "9".repeat(q as usize))
        .parse()
        .expect("inteiro")
}

/// O maior com `k` algarismos pelo método: 9 no começo enquanto der, o que sobrar no próximo, zeros no fim.
fn maior_pelo_metodo(s: i64, k: u32) -> i64 {
    let mut resta = s;
    let mut digitos = Vec::new();
    for _ in 0..k {
        let d = resta.min(9);
        digitos.push(d);
        resta -= d;
    }
    assert_eq!(resta, 0, "a soma {s} não cabe em {k} algarismos");
    numero_de(&digitos)
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-maior-com-soma-menor`: pares de números em texto.
    Pares,
    /// `v-regra`: expressões em q e r.
    Regra,
}
use Especifico::{Pares, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        (
            "r-7-9-9",
            vec!["7 + 9 + 9"],
            Conta {
                valor: 7 + 9 + 9,
                metodo: 25,
            },
        ),
        (
            "r-quantos-9",
            vec!["9 cabe inteiro em 25"],
            Conta {
                valor: (1..).take_while(|k| 9 * k <= 25).count() as i64,
                metodo: 25 / 9,
            },
        ),
        (
            "r-resto",
            vec!["25 ÷ 9"],
            Conta {
                valor: 25 % 9,
                metodo: 25 - 9 * 2,
            },
        ),
        // Exploração: soma 22.
        (
            "ex-quantos",
            vec!["22"],
            Num {
                valor: quantidade_de_algarismos(menor(22)) as i64,
                metodo: (22 + 8) / 9,
                erros: vec![("e-esquece-o-resto", 22 / 9)],
            },
        ),
        (
            "ex-menor",
            vec!["22"],
            Num {
                valor: menor(22),
                metodo: por_divisao(22),
                erros: vec![
                    ("e-ordem-das-casas", maior(22, 3)),
                    ("e-algarismos-demais", menor_de(22, 4)),
                ],
            },
        ),
        (
            "ex-maior",
            vec!["3 algarismos", "22"],
            Num {
                valor: maior(22, 3),
                metodo: maior_pelo_metodo(22, 3),
                erros: vec![("e-ordem-das-casas", menor(22))],
            },
        ),
        (
            "ex-inversa",
            vec!["599"],
            Num {
                valor: soma_dos_algarismos(599),
                metodo: 5 + 9 + 9,
                erros: vec![],
            },
        ),
        // Variação.
        (
            "v-soma-30",
            vec!["30"],
            Alts {
                valor: menor(30),
                metodo: por_divisao(30),
                alternativas: vec![
                    (399, None),
                    (3999, None),
                    (6699, None),
                    (maior(30, 4), Some("e-ordem-das-casas")),
                    (39999, None),
                ],
            },
        ),
        (
            "v-diferentes",
            vec!["25", "diferentes"],
            Alts {
                valor: menor_com(25, algarismos_diferentes),
                metodo: 1000 + 789,
                alternativas: vec![
                    (789, None),
                    (799, None),
                    (1699, None),
                    (1789, None),
                    (
                        maior_com(25, 4, algarismos_diferentes),
                        Some("e-ordem-das-casas"),
                    ),
                ],
            },
        ),
        ("v-maior-com-soma-menor", vec!["pares"], Proprio(Pares)),
        (
            "v-soma-18",
            vec!["18"],
            Num {
                valor: menor(18),
                metodo: por_divisao(18),
                erros: vec![
                    ("e-algarismos-demais", menor_de(18, 3)),
                    ("e-ordem-das-casas", maior(18, 3)),
                ],
            },
        ),
        (
            "v-de-993",
            vec!["993"],
            Num {
                valor: menor(soma_dos_algarismos(993)),
                metodo: por_divisao(9 + 9 + 3),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["9 × q + r"], Proprio(Regra)),
        // Síntese.
        (
            "sv-maior-4-algarismos",
            vec!["4 algarismos", "30"],
            Alts {
                valor: maior(30, 4),
                metodo: maior_pelo_metodo(30, 4),
                alternativas: vec![
                    (menor(30), Some("e-ordem-das-casas")),
                    (8994, None),
                    (9930, None),
                    (9990, None),
                    (9993, None),
                ],
            },
        ),
        // Saída.
        (
            "s-soma-26",
            vec!["26"],
            Num {
                valor: menor(26),
                metodo: por_divisao(26),
                erros: vec![("e-ordem-das-casas", maior(26, 3))],
            },
        ),
        (
            "s-maior-17",
            vec!["3 algarismos", "17"],
            Alts {
                valor: maior(17, 3),
                metodo: maior_pelo_metodo(17, 3),
                alternativas: vec![
                    (menor(17), Some("e-ordem-das-casas")),
                    (908, None),
                    (962, None),
                    (971, None),
                    (980, None),
                ],
            },
        ),
        (
            "s-soma-27",
            vec!["27"],
            Num {
                valor: menor(27),
                metodo: por_divisao(27),
                erros: vec![],
            },
        ),
        // Prática.
        (
            "p-depois-de-2030",
            vec!["2.030", "16"],
            Alts {
                valor: menor_com(16, |n| n > 2030),
                metodo: 2000 + 50 + 9,
                alternativas: vec![
                    (2036, None),
                    (2059, None),
                    (2068, None),
                    (2095, None),
                    (2149, None),
                ],
            },
        ),
        (
            "p-ate-2026",
            vec!["2.026"],
            Num {
                valor: (1..=2026)
                    .map(soma_dos_algarismos)
                    .max()
                    .expect("há números"),
                metodo: 1 + 9 + 9 + 9,
                erros: vec![],
            },
        ),
        (
            "p-quantos-25",
            vec!["3 algarismos", "25"],
            Num {
                valor: (100..1000)
                    .filter(|n| soma_dos_algarismos(*n) == 25)
                    .count() as i64,
                metodo: {
                    let por_digitos = |d: [i64; 3]| {
                        permutacoes(&d).into_iter().collect::<BTreeSet<_>>().len() as i64
                    };
                    por_digitos([9, 9, 7]) + por_digitos([9, 8, 8])
                },
                erros: vec![],
            },
        ),
    ]
}

/// Os erros dos casos próprios: só `v-regra` tem erro, numa alternativa que não diz número.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Pares => vec![],
        Regra => erros_da_tabela(&REGRA),
    }
}

/// `v-regra`: cada alternativa como função de (q, r) para o número que ela descreve, na ordem do JSON.
type Expressao = fn(usize, i64) -> i64;
const REGRA: [(&str, Expressao, Option<&str>); 5] = [
    (
        "q noves seguidos de r",
        |q, r| format!("{}{r}", "9".repeat(q)).parse().expect("inteiro"),
        Some("e-ordem-das-casas"),
    ),
    (
        "q seguido de r",
        |q, r| format!("{q}{r}").parse().expect("inteiro"),
        None,
    ),
    (
        "r seguido de q",
        |q, r| format!("{r}{q}").parse().expect("inteiro"),
        None,
    ),
    (
        "r seguido de q noves",
        |q, r| format!("{r}{}", "9".repeat(q)).parse().expect("inteiro"),
        None,
    ),
    (
        "q noves",
        |q, _| {
            if q == 0 {
                0
            } else {
                "9".repeat(q).parse().expect("inteiro")
            }
        },
        None,
    ),
];

/// `v-maior-com-soma-menor`: cada alternativa como o par (a, b) que ela diz.
const PARES: [(&str, (i64, i64), Option<&str>); 5] = [
    ("55 e 46", (55, 46), None),
    ("91 e 19", (91, 19), None),
    ("199 e 99", (199, 99), None),
    ("200 e 199", (200, 199), None),
    ("300 e 30", (300, 30), None),
];

#[test]
fn tabela_de_somas_confere() {
    // Os dois caminhos concordam em todo o intervalo.
    for n in 0..LIMITE {
        assert_eq!(somas()[n as usize], soma_dos_algarismos(n), "n = {n}");
    }
    // A maior soma em 5 algarismos é 45; S ≤ 44 sempre tem solução com até 5 algarismos.
    assert_eq!(*somas().iter().max().expect("há somas"), 45);
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Pares => {
            // O par serve se o primeiro é maior e a sua soma de algarismos é menor.
            confere_formulas(p, &PARES, |(a, b)| {
                a > b && soma_dos_algarismos(*a) < soma_dos_algarismos(*b)
            });
        }
        Regra => {
            // Para cada S (não múltiplo de 9) de 1 a 44, a expressão certa dá o menor número; cada errada falha em
            // algum S.
            let somas: Vec<i64> = (1..=44).filter(|s| s % 9 != 0).collect();
            confere_formulas(p, &REGRA, |f| {
                somas
                    .iter()
                    .all(|s| f((s / 9) as usize, s % 9) == menor(*s))
            });
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 3, 12);
}

#[test]
fn o_erro_da_ordem_das_casas_vem_do_maior_numero() {
    // 9 no começo: com S = 25, "q noves seguidos de r" dá 997, o maior de 3 algarismos.
    assert_eq!(REGRA[0].1(25 / 9, 25 % 9), maior(25, 3));
}

#[test]
fn v_diferentes_nenhum_de_3_algarismos_diferentes_chega_a_25() {
    // A explicação argumenta pelo máximo: 9 + 8 + 7 = 24 < 25 com 3 algarismos diferentes.
    let maxima = (100..1000)
        .filter(|n| algarismos_diferentes(*n))
        .map(soma_dos_algarismos)
        .max()
        .expect("há números");
    assert_eq!(maxima, 9 + 8 + 7);
    assert!(maxima < 25);
    // Com 4 algarismos, o menor é 1 789 (1 + 7 + 8 + 9).
    assert_eq!(
        menor_com(25, algarismos_diferentes),
        1000 + 7 * 100 + 8 * 10 + 9
    );
    let valida = aula_do_curso(ID);
    let p = perguntas_por_id(valida.aula())["v-diferentes"];
    for trecho in ["9 + 8 + 7 = 24", "1 + 7 + 8 + 9 = 25"] {
        confere_explicacao_da(p, trecho);
    }
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: soma 25.
    let s = 25;
    let (q, r) = (s / 9, s % 9);
    let max_dois = (10..100)
        .map(soma_dos_algarismos)
        .max()
        .expect("há números");
    assert_eq!(max_dois, 18);
    assert!(max_dois < s, "dois algarismos não bastam");
    assert_eq!(quantidade_de_algarismos(menor(s)), 3);
    let resposta = menor(s);
    assert_eq!(resposta, por_divisao(s));
    assert_eq!(resposta, 799);
    assert_eq!(s - max_dois, resposta / 100, "1º algarismo: 25 − 18");
    assert_eq!(s, q * 9 + r);
    // Com 1º algarismo de 1 a 6, nenhum de 3 algarismos chega a 25; com 7, só o 799.
    for d in 1..=6 {
        let maximo = (d * 100..(d + 1) * 100)
            .map(soma_dos_algarismos)
            .max()
            .expect("há números");
        assert_eq!(maximo, d + 18);
        assert!(maximo < s);
    }
    assert_eq!(6 + 9 + 9, 24);
    let com_sete: Vec<i64> = (700..800)
        .filter(|n| soma_dos_algarismos(*n) == s)
        .collect();
    assert_eq!(com_sete, [resposta]);

    // O outro extremo.
    let grande = maior(s, 3);
    assert_eq!(grande, 997);
    assert_eq!(grande, maior_pelo_metodo(s, 3));
    let quatro = menor_de(s, 4);
    assert_eq!(quatro, 1699);
    assert!(quatro > resposta);

    // Segundo exemplo: soma 20.
    let t = 20;
    assert_eq!((t / 9, t % 9), (2, 2));
    assert_eq!((menor(t), maior(t, 3)), (299, 992));

    confere_falas(
        &falas,
        &[
            "Dois algarismos somam no máximo 18".to_string(),
            format!("{s} − {max_dois} = {}", s - max_dois),
            format!("o número é {resposta}"),
            format!("{s} = {q} × 9 + {r}"),
            format!("9 + 9 = {max_dois}"),
            format!("6 + 9 + 9 = {}", 6 + 9 + 9),
            format!("9 + 9 + 7 = {s}"),
            format!("o número é {grande}"),
            format!("O número é {}", com_milhar(quatro)),
            format!("{t} = {} × 9 + {}", t / 9, t % 9),
            format!("o menor número é {}", menor(t)),
            format!("{}", maior(t, 3)),
        ],
    );
    // A âncora (fora da exposição) abre com o exemplo 358.
    assert_eq!(soma_dos_algarismos(358), 3 + 5 + 8);
    assert!(
        falas_da_etapa(aula, olimpic_core::aula::TipoEtapa::Ancora)
            .iter()
            .any(|f| f.contains("A de 358 é 3 + 5 + 8 = 16"))
    );
    assert_eq!(soma_dos_algarismos(358), 16);

    // A revisão traz as peças: 25, 2 e 7.
    assert_eq!([7 + 9 + 9, 25 / 9, 25 % 9], [25, 2, 7]);

    // Quadro.
    confere_quadro(aula, "q-ancora-1", &format!("soma dos algarismos {s}"));
    confere_quadro(aula, "q-ancora-2", &resposta.to_string());
    confere_quadro(aula, "q-maior", &format!("maior de 3 algarismos: {grande}"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("soma {t}: menor {}, maior {}", menor(t), maior(t, 3)),
    );
    confere_quadro(
        aula,
        "q-quantos",
        &format!("2 algarismos somam até {max_dois}: {s} pede 3"),
    );
    confere_quadro(
        aula,
        "q-primeiro",
        &format!("25 − {max_dois} = {}, logo {resposta}", s - max_dois),
    );
    confere_quadro(aula, "q-divisao", &format!("{s} = {q} × 9 + {r}"));
    confere_quadro(aula, "q-lista", &format!("6 + 9 + 9 = {}", 6 + 9 + 9));
    confere_quadro(
        aula,
        "q-var-diferentes",
        &format!(
            "soma 25, todos diferentes: {}",
            com_milhar(menor_com(25, algarismos_diferentes))
        ),
    );
    confere_quadro(
        aula,
        "q-var-resto-zero",
        &format!("soma 18 = 2 × 9: {}", menor(18)),
    );
    confere_quadro(aula, "q-sint-1", "9 no fim");
    confere_quadro(aula, "q-sint-2", "9 no começo");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-soma-30",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-diferentes",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-maior-com-soma-menor",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-soma-18",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-de-993",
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
            ("p-depois-de-2030", "ref-obm-2024-n1-q1"),
            ("p-ate-2026", "ref-obm-2026-n1-q2"),
            ("p-quantos-25", "ref-obm-2022-n1-q2"),
        ],
        3,
    );
}
