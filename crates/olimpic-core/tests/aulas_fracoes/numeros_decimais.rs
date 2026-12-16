//! `aulas/numeros-decimais.json`: comparar, ordenar, somar e multiplicar decimais (completar com zeros, casa a casa,
//! frações decimais) e trocar de unidade. Os dados entram como texto ("3,125") e viram `Fr` por `Fr::ler`. A força bruta
//! trabalha com **milésimos** (`milesimos`: completa com zeros até 3 casas e lê como inteiro), com **quadradinhos** num
//! quadriculado (o produto) e com varreduras de centésimos e centavos; o método da aula é a conta com `Fr`. Cada erro
//! previsto é uma função que faz a conta do jeito errado.

use std::cmp::Ordering;

use crate::comum::aulas::Caso::{Alts, Conta, Proprio};
use crate::comum::aulas::*;
use crate::{Diz, Duas};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "numeros-decimais";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// O número como `Fr`, direto do texto da aula.
fn fr(texto: &str) -> Fr {
    Fr::ler(texto)
}

/// O número em milésimos, como inteiro: completa a parte depois da vírgula com zeros até 3 casas e lê tudo como um
/// inteiro (`"3,4"` dá 3400). Uma fração (`"2/5"`) vale o mesmo em milésimos (400).
fn milesimos(texto: &str) -> i64 {
    if texto.contains('/') {
        return (fr(texto) * Fr::de(1000)).inteiro();
    }
    let (inteira, decimal) = texto.split_once(',').unwrap_or((texto, ""));
    assert!(decimal.len() <= 3, "`{texto}` tem mais de 3 casas");
    let completa = format!("{decimal:0<3}");
    inteira.parse::<i64>().expect("parte inteira") * 1000
        + completa.parse::<i64>().expect("decimais")
}

/// Os milésimos de volta a um número exato.
fn de_milesimos(m: i64) -> Fr {
    Fr::novo(m, 1000)
}

/// O algarismo da `casa`-ésima casa depois da vírgula (1 = décimos, 2 = centésimos, 3 = milésimos).
fn algarismo(texto: &str, casa: u32) -> i64 {
    milesimos(texto) / 10_i64.pow(3 - casa) % 10
}

/// O texto com três casas depois da vírgula: `"0,7"` dá `"0,700"`.
fn com_tres_casas(texto: &str) -> String {
    let m = milesimos(texto);
    format!("{},{:03}", m / 1000, m % 1000)
}

/// Os números do texto, do menor para o maior, por milésimos (a força bruta da comparação).
fn em_ordem<'a>(textos: &[&'a str]) -> Vec<&'a str> {
    let mut v = textos.to_vec();
    v.sort_by_key(|t| milesimos(t));
    v
}

/// O produto contado num quadriculado: 10 por 10 (100 por 100 quando há centésimos). Conta os quadradinhos do retângulo
/// de `a` por `b` e divide pelo total.
fn quadradinhos(a: Fr, b: Fr) -> Fr {
    let lado = if (a * Fr::de(10)).d == 1 && (b * Fr::de(10)).d == 1 {
        10
    } else {
        100
    };
    let dentro = (0..lado)
        .flat_map(|x| (0..lado).map(move |y| (x, y)))
        .filter(|(x, y)| Fr::novo(x + 1, lado) <= a && Fr::novo(y + 1, lado) <= b)
        .count() as i64;
    Fr::novo(dentro, lado * lado)
}

/// A vírgula andando `casas` casas para a direita, no texto: `"3,08"` com 2 casas dá 308.
fn anda_a_virgula(texto: &str, casas: usize) -> Fr {
    let (inteira, decimal) = texto.split_once(',').unwrap_or((texto, ""));
    let decimal = format!("{decimal:0<casas$}");
    let (andou, resto) = decimal.split_at(casas);
    let novo_inteiro: i64 = format!("{inteira}{andou}").parse().expect("inteiro");
    if resto.is_empty() {
        Fr::de(novo_inteiro)
    } else {
        fr(&format!("{novo_inteiro},{resto}"))
    }
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de comparar ou calcular.

/// A parte depois da vírgula lida como inteiro, do jeito que está (`"3,125"` dá 125, `"3,08"` dá 8).
fn parte_como_inteiro(texto: &str) -> i64 {
    texto
        .split_once(',')
        .map_or(0, |(_, d)| d.parse().expect("decimais"))
}

/// `e-mais-algarismos-maior`: o maior entre os textos, comparando só as partes depois da vírgula como inteiros.
fn maior_sem_completar<'a>(textos: &[&'a str]) -> &'a str {
    textos
        .iter()
        .copied()
        .max_by_key(|t| parte_como_inteiro(t))
        .expect("há textos")
}

/// `e-mais-algarismos-maior`: o menor entre os textos, pela mesma regra.
fn menor_sem_completar<'a>(textos: &[&'a str]) -> &'a str {
    textos
        .iter()
        .copied()
        .min_by_key(|t| parte_como_inteiro(t))
        .expect("há textos")
}

/// `e-produto-como-soma`: multiplica os algarismos e deixa as casas de **um** fator só (como na soma).
fn produto_como_soma(a: Fr, b: Fr) -> Fr {
    let casas = if (a * Fr::de(10)).d == 1 && (b * Fr::de(10)).d == 1 {
        10
    } else {
        100
    };
    Fr::novo(
        (a * Fr::de(casas)).inteiro() * (b * Fr::de(casas)).inteiro(),
        casas,
    )
}

/// `e-fracao-pelos-algarismos`: lê `n/d` como "0,nd".
fn lida_pelos_algarismos(f: Fr) -> Fr {
    fr(&format!("0,{}{}", f.n, f.d))
}

/// `e-casas-erradas`: multiplica por 10 onde era por 100.
fn casas_erradas(x: Fr) -> Fr {
    x * Fr::de(10)
}

// ---------------------------------------------------------------------------------------------------------------
// Dados
// ---------------------------------------------------------------------------------------------------------------

/// A âncora, como a aula a escreve (decimais com 1 a 3 casas).
const ANCORA: [&str; 4] = ["0,7", "0,65", "0,605", "0,07"];
/// Os saltos do campeonato.
const SALTOS: [&str; 4] = ["3,4", "3,08", "3,35", "3,125"];
/// `ex-maior`: (texto da alternativa, o número que ela diz, erro), na ordem do JSON.
const EX_MAIOR: [(&str, Option<&str>, Option<&str>); 5] = [
    ("3,35 metros", Some("3,35"), None),
    ("3,4 metros", Some("3,4"), None),
    ("Os quatro têm o mesmo tamanho", None, None),
    (
        "3,125 metros",
        Some("3,125"),
        Some("e-mais-algarismos-maior"),
    ),
    ("3,08 metros", Some("3,08"), None),
];
/// `v-menor` e `s-menor`: as cinco alternativas, na ordem do JSON.
const V_MENOR: [&str; 5] = ["3,9", "3,405", "3,45", "3,5", "3,41"];
const S_MENOR: [&str; 5] = ["0,06", "0,45", "0,054", "0,405", "0,5"];
/// `p-pacote`: o limite e (texto, medida, erro) das alternativas, na ordem do JSON.
const LIMITE_DO_PACOTE: &str = "0,45";
const PACOTES: [(&str, &str, Option<&str>); 5] = [
    ("O de 0,46 metro", "0,46", None),
    ("O de 0,405 metro", "0,405", None),
    ("O de 0,6 metro", "0,6", Some("e-mais-algarismos-maior")),
    ("O de 0,451 metro", "0,451", None),
    ("O de 0,5 metro", "0,5", Some("e-mais-algarismos-maior")),
];
/// `p-ordem`: os números a ordenar (uma fração e quatro decimais).
const ORDEM: [&str; 5] = ["2/5", "0,38", "0,41", "0,401", "0,04"];

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-maior`: qual salto é o mais longo (as alternativas dizem um número ou que são iguais).
    ExMaior,
    /// `v-fracao-ou-decimal`: três quintos ou 0,35.
    FracaoOuDecimal(Duas),
    /// `v-regra`: como comparar dois decimais.
    Regra,
    /// `p-pacote`: qual pacote cabe na caixa de correio.
    Pacote,
}
use Especifico::{ExMaior, FracaoOuDecimal, Pacote, Regra};

/// Uma regra de comparação de dois decimais escritos como texto.
type Comparacao = fn(&str, &str) -> Ordering;

fn por_menos_algarismos(a: &str, b: &str) -> Ordering {
    // "Escolher o que tem menos algarismos": o que tem menos algarismos depois da vírgula é o maior.
    b.len().cmp(&a.len())
}
fn completando_com_zeros(a: &str, b: &str) -> Ordering {
    milesimos(a).cmp(&milesimos(b))
}
fn sem_completar(a: &str, b: &str) -> Ordering {
    parte_como_inteiro(a).cmp(&parte_como_inteiro(b))
}
fn pelo_ultimo_algarismo(a: &str, b: &str) -> Ordering {
    a.chars().last().cmp(&b.chars().last())
}
fn arredondando(a: &str, b: &str) -> Ordering {
    let arredonda = |t: &str| (milesimos(t) + 500) / 1000;
    arredonda(a).cmp(&arredonda(b))
}

/// `v-regra`: (texto, regra, erro), na ordem do JSON.
const REGRA: [(&str, Comparacao, Option<&str>); 5] = [
    (
        "Escolher o que tem menos algarismos depois da vírgula",
        por_menos_algarismos,
        None,
    ),
    (
        "Completar com zeros até as mesmas casas e comparar como números inteiros",
        completando_com_zeros,
        None,
    ),
    (
        "Comparar as partes depois da vírgula como números inteiros, do jeito que estão",
        sem_completar,
        Some("e-mais-algarismos-maior"),
    ),
    (
        "Comparar só o último algarismo",
        pelo_ultimo_algarismo,
        None,
    ),
    ("Arredondar para inteiro e comparar", arredondando, None),
];

/// A soma de dois decimais: milésimos contra `Fr`.
fn soma(a: &str, b: &str) -> Caso<Especifico, Fr> {
    exato(
        de_milesimos(milesimos(a) + milesimos(b)),
        fr(a) + fr(b),
        &[],
    )
}

/// O produto de dois decimais: quadradinhos contra `Fr`, com o erro de deixar uma casa só.
fn produto(a: &str, b: &str) -> Caso<Especifico, Fr> {
    let (x, y) = (fr(a), fr(b));
    exato(
        quadradinhos(x, y),
        x * y,
        &[("e-produto-como-soma", produto_como_soma(x, y))],
    )
}

/// O maior e o menor dos textos, por milésimos (a força bruta).
fn maior_e_menor<'a>(textos: &[&'a str]) -> (&'a str, &'a str) {
    let por_milesimos = |t: &&&str| milesimos(t);
    (
        textos.iter().max_by_key(por_milesimos).expect("há textos"),
        textos.iter().min_by_key(por_milesimos).expect("há textos"),
    )
}

/// O maior e o menor dos textos, por `Ord` de `Fr` (o método da aula).
fn maior_e_menor_por_ord(textos: &[&str]) -> (Fr, Fr) {
    let todos: Vec<Fr> = textos.iter().map(|t| fr(t)).collect();
    (
        *todos.iter().max().expect("há textos"),
        *todos.iter().min().expect("há textos"),
    )
}

/// "Qual é o menor?": o menor entre os textos em milésimos e por `Ord`, com as alternativas na ordem do JSON; o erro vai
/// para a que a regra de `e-mais-algarismos-maior` escolheria.
fn o_menor(textos: &[&'static str; 5]) -> Caso<Especifico, Fr> {
    let (_, menor) = maior_e_menor(textos);
    let (_, menor_por_ord) = maior_e_menor_por_ord(textos);
    let errado = menor_sem_completar(textos);
    Alts {
        valor: de_milesimos(milesimos(menor)),
        metodo: menor_por_ord,
        alternativas: textos
            .iter()
            .map(|t| (fr(t), (*t == errado).then_some("e-mais-algarismos-maior")))
            .collect(),
    }
}

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (maior_salto, menor_salto) = maior_e_menor(&SALTOS);
    let (maior_ord, menor_ord) = maior_e_menor_por_ord(&SALTOS);
    let (maior_da_ordem, menor_da_ordem) = maior_e_menor(&ORDEM);
    let (maior_da_ordem_ord, menor_da_ordem_ord) = maior_e_menor_por_ord(&ORDEM);
    // `p-lapis`: 30 lápis em vez de 6 custam R$ 13,20 a mais; o preço de um, em centavos, de 1 a 1000.
    let centavos = so_um((1..=1000).filter(|p| 30 * p - 6 * p == 1320).collect());
    // `v-quanto-falta`: os centésimos c de 0 a 400 com 275 + c = 400.
    let falta = so_um((0..=400).filter(|c| 275 + c == 400).collect());
    vec![
        // Revisão: as peças da exposição.
        (
            "r-4-vezes-25",
            vec!["4 × 25"],
            Conta {
                valor: de(4) * de(25),
                metodo: (0..4).fold(de(0), |a, _| a + de(25)),
            },
        ),
        (
            "r-3-vezes-25",
            vec!["3 × 25"],
            Conta {
                valor: de(3) * de(25),
                metodo: (0..3).fold(de(0), |a, _| a + de(25)),
            },
        ),
        (
            "r-650-menos-605",
            vec!["650 − 605"],
            Conta {
                valor: de(650) - de(605),
                // 605 mais a diferença dá 650: a busca da diferença.
                metodo: de(so_um((0..=650).filter(|d| 605 + d == 650).collect())),
            },
        ),
        // Exploração: os saltos do campeonato.
        (
            "ex-maior",
            vec![
                "3,4 metros; 3,08 metros; 3,35 metros e 3,125 metros",
                "salto mais longo",
            ],
            Proprio(ExMaior),
        ),
        (
            "ex-diferenca",
            vec![
                "3,4 metros; 3,08 metros; 3,35 metros e 3,125 metros",
                "mais curto",
            ],
            exato(
                de_milesimos(milesimos(maior_salto) - milesimos(menor_salto)),
                maior_ord - menor_ord,
                &[],
            ),
        ),
        (
            "ex-centimetros",
            vec![
                "3,4 metros; 3,08 metros; 3,35 metros e 3,125 metros",
                "centímetros",
                "3,08 metros",
            ],
            exato(
                anda_a_virgula("3,08", 2),
                fr("3,08") * de(100),
                &[("e-casas-erradas", casas_erradas(fr("3,08")))],
            ),
        ),
        (
            "ex-soma",
            vec![
                "3,4 metros; 3,08 metros; 3,35 metros e 3,125 metros",
                "3,35 e de 3,125",
            ],
            soma("3,35", "3,125"),
        ),
        // Variação.
        (
            "v-menor",
            vec!["3,9; 3,45; 3,405; 3,5 ou 3,41"],
            o_menor(&V_MENOR),
        ),
        (
            "v-fracao-ou-decimal",
            vec!["três quintos", "0,35"],
            Proprio(FracaoOuDecimal(Duas {
                a: Fr::novo(3, 5),
                b: fr("0,35"),
                alternativas: vec![
                    ("Depende do tamanho do inteiro", Diz::NaoSeSabe, None),
                    ("São iguais", Diz::Iguais, Some("e-fracao-pelos-algarismos")),
                    (
                        "Não dá para comparar fração com decimal",
                        Diz::NaoSeSabe,
                        None,
                    ),
                    ("0,35", Diz::Segundo, None),
                    ("Três quintos", Diz::Primeiro, None),
                ],
            })),
        ),
        ("v-produto", vec!["0,3 × 0,2 = 0,6"], produto("0,3", "0,2")),
        ("v-vira-inteiro", vec!["0,9 + 0,1"], soma("0,9", "0,1")),
        (
            "v-quanto-falta",
            vec!["2,75", "4"],
            exato(Fr::novo(falta, 100), fr("4") - fr("2,75"), &[]),
        ),
        ("v-regra", vec!["mesma parte inteira"], Proprio(Regra)),
        // Síntese.
        ("sv-soma", vec!["1,5 + 0,75"], soma("1,5", "0,75")),
        // Saída.
        (
            "s-menor",
            vec!["0,5; 0,45; 0,405; 0,054 ou 0,06"],
            o_menor(&S_MENOR),
        ),
        ("s-soma", vec!["2,4 + 0,65"], soma("2,4", "0,65")),
        ("s-produto", vec!["0,4 × 0,3"], produto("0,4", "0,3")),
        // Prática.
        ("p-pacote", vec!["até 0,45 metro", "cabe"], Proprio(Pacote)),
        (
            "p-ordem",
            vec!["dois quintos, 0,38, 0,41, 0,401 e 0,04", "diferença"],
            exato(
                de_milesimos(milesimos(maior_da_ordem) - milesimos(menor_da_ordem)),
                maior_da_ordem_ord - menor_da_ordem_ord,
                &[],
            ),
        ),
        (
            "p-lapis",
            vec!["30 lápis", "R$ 13,20", "em vez de 6"],
            exato(Fr::novo(centavos, 100), fr("13,20") / de(30 - 6), &[]),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        // As alternativas de `ex-maior` dizem "3,125 metros": com unidade, não são lidas como número.
        ExMaior => erros_da_tabela(&EX_MAIOR),
        FracaoOuDecimal(c) => erros_da_tabela(&c.alternativas),
        Regra => erros_da_tabela(&REGRA),
        Pacote => erros_da_tabela(&PACOTES),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// Os decimais de 0,001 a 0,999 escritos com 1 a 3 casas (inclusive com zeros no fim), cada um com o seu valor exato.
fn decimais_de_uma_a_tres_casas() -> Vec<(String, Fr)> {
    (1..=3_u32)
        .flat_map(|casas| {
            (1..10_i64.pow(casas)).map(move |v| format!("0,{v:0>width$}", width = casas as usize))
        })
        .map(|t| {
            let valor = fr(&t);
            (t, valor)
        })
        .collect()
}

/// A força bruta (milésimos, quadradinhos, a vírgula andando) confere com as contas de `Fr`.
fn confere_as_contas() {
    for (texto, esperado) in [
        ("3,4", 3400),
        ("3,08", 3080),
        ("3,125", 3125),
        ("0,07", 70),
        ("2/5", 400),
        ("7", 7000),
    ] {
        assert_eq!(milesimos(texto), esperado, "`{texto}`");
        assert_eq!(de_milesimos(milesimos(texto)), fr(texto));
    }
    assert_eq!(com_tres_casas("0,7"), "0,700");
    assert_eq!(algarismo("0,605", 2), 0);
    assert_eq!(algarismo("0,65", 2), 5);
    // O produto contado em quadradinhos é o produto exato.
    for (a, b) in [
        ("0,3", "0,2"),
        ("0,4", "0,3"),
        ("0,25", "0,4"),
        ("0,7", "0,9"),
    ] {
        assert_eq!(quadradinhos(fr(a), fr(b)), fr(a) * fr(b), "{a} × {b}");
    }
    // A vírgula andando dá o mesmo que multiplicar por 10^casas.
    for texto in ["3,08", "0,5", "12,125", "4"] {
        assert_eq!(
            anda_a_virgula(texto, 2),
            fr(texto) * Fr::de(100),
            "`{texto}`"
        );
        assert_eq!(
            anda_a_virgula(texto, 1),
            casas_erradas(fr(texto)),
            "`{texto}`"
        );
    }
}

#[test]
fn gabaritos_recalculados() {
    confere_as_contas();
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        ExMaior => {
            // As alternativas, como (texto, o número que dizem): o texto é o número e " metros".
            let itens: Vec<(&str, Option<Fr>, Option<&str>)> = EX_MAIOR
                .iter()
                .map(|(texto, numero, erro)| {
                    if let Some(n) = numero {
                        assert_eq!(*texto, format!("{n} metros"));
                    }
                    (*texto, numero.map(fr), *erro)
                })
                .collect();
            let (maior, _) = maior_e_menor(&SALTOS);
            // Só o salto mais longo serve; "os quatro têm o mesmo tamanho" é falso porque os saltos diferem.
            confere_formulas(p, &itens, |dito| match dito {
                Some(v) => *v == fr(maior),
                None => SALTOS.iter().all(|t| milesimos(t) == milesimos(SALTOS[0])),
            });
            // O erro é o salto que a regra de `e-mais-algarismos-maior` escolheria.
            let escolhido = maior_sem_completar(&SALTOS);
            assert_ne!(escolhido, maior);
            assert!(EX_MAIOR
                .iter()
                .any(|(_, n, e)| *n == Some(escolhido) && *e == Some("e-mais-algarismos-maior")));
        }
        FracaoOuDecimal(c) => {
            // Em milésimos: três quintos são 600 e 0,35 são 350.
            let (a, b) = ("3/5", "0,35");
            assert_eq!(milesimos(a).cmp(&milesimos(b)), c.a.cmp(&c.b));
            confere_formulas(p, &c.alternativas, |dito| dito.vale(c.a, c.b));
            // O erro lê a fração pelos algarismos: "0,35" é o próprio decimal, então "são iguais".
            assert!(Diz::Iguais.vale(lida_pelos_algarismos(c.a), c.b));
        }
        Regra => {
            // Em todos os pares de decimais de 0,001 a 0,999 com 1 a 3 casas escritas: só a regra certa acerta.
            let todos = decimais_de_uma_a_tres_casas();
            confere_formulas(p, &REGRA, |regra| {
                todos
                    .iter()
                    .all(|(a, fa)| todos.iter().all(|(b, fb)| regra(a, b) == fa.cmp(fb)))
            });
            // A regra errada de `e-mais-algarismos-maior` falha num par concreto: 0,605 contra 0,65.
            assert_eq!(sem_completar("0,605", "0,65"), Ordering::Greater);
            assert_eq!(fr("0,605").cmp(&fr("0,65")), Ordering::Less);
        }
        Pacote => {
            let limite = milesimos(LIMITE_DO_PACOTE);
            let itens: Vec<(&str, Fr, Option<&str>)> = PACOTES
                .iter()
                .map(|(texto, medida, erro)| {
                    assert_eq!(*texto, format!("O de {medida} metro"));
                    (*texto, fr(medida), *erro)
                })
                .collect();
            // Só o pacote que não passa de 0,45 metro cabe (milésimos e `Ord`).
            confere_formulas(p, &itens, |medida| {
                assert_eq!(
                    milesimos_de(medida) <= limite,
                    *medida <= fr(LIMITE_DO_PACOTE)
                );
                milesimos_de(medida) <= limite
            });
            // Os erros são os pacotes que a regra errada deixaria caber (a parte depois da vírgula, como inteiro,
            // não passa de 45), mas que não cabem de verdade.
            for (_, medida, erro) in &PACOTES {
                let cabe_na_regra_errada =
                    parte_como_inteiro(medida) <= parte_como_inteiro(LIMITE_DO_PACOTE);
                let cabe_de_verdade = milesimos(medida) <= limite;
                assert_eq!(
                    erro.is_some(),
                    cabe_na_regra_errada && !cabe_de_verdade,
                    "{medida}"
                );
            }
        }
    });
}

/// Os milésimos de um `Fr` que vale um número de até 3 casas.
fn milesimos_de(f: &Fr) -> i64 {
    (*f * Fr::de(1000)).inteiro()
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 10);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 0,7; 0,65; 0,605 e 0,07, do menor para o maior.
    let ordem = em_ordem(&ANCORA);
    let [menor, segundo, terceiro, maior] = [ordem[0], ordem[1], ordem[2], ordem[3]];
    let com_zeros: Vec<String> = ANCORA.iter().map(|t| com_tres_casas(t)).collect();
    let inteiros: Vec<i64> = ANCORA.iter().map(|t| milesimos(t)).collect();
    // A ordem por `Ord` é a mesma que por milésimos.
    let mut por_ord: Vec<Fr> = ANCORA.iter().map(|t| fr(t)).collect();
    por_ord.sort();
    assert_eq!(por_ord, ordem.iter().map(|t| fr(t)).collect::<Vec<_>>());
    // Casa a casa: décimos e centésimos dos dois que empatam nos décimos.
    let (sete_centesimos, sessenta_e_cinco, seiscentos_e_cinco, sete_decimos) =
        ("0,07", "0,65", "0,605", "0,7");
    assert_eq!(
        algarismo(sessenta_e_cinco, 1),
        algarismo(seiscentos_e_cinco, 1)
    );
    // Quanto passa de 0,6, em milésimos.
    let passa = |t: &str| milesimos(t) - milesimos("0,6");
    // Segundo exemplo: três quartos em centésimos.
    let tres_quartos = Fr::novo(3, 4);
    let centesimos = 100 / tres_quartos.d;
    let setenta_e_cinco = tres_quartos.n * centesimos;
    assert_eq!(Fr::novo(setenta_e_cinco, 100), tres_quartos);
    let decimal = tres_quartos
        .decimal()
        .expect("três quartos é um decimal exato");
    assert!(tres_quartos > fr(sete_decimos));

    // Produto da exposição, fora das perguntas: como inteiros, depois as casas (uma de cada, duas no produto).
    let (cinco_decimos, tres_decimos) = ("0,5", "0,3");
    let como_inteiros = anda_a_virgula(cinco_decimos, 1) * anda_a_virgula(tres_decimos, 1);
    let produto_da_exposicao = quadradinhos(fr(cinco_decimos), fr(tres_decimos));
    assert_eq!(produto_da_exposicao, fr(cinco_decimos) * fr(tres_decimos));
    assert_eq!(produto_da_exposicao * Fr::de(100), como_inteiros);
    let produto_texto = produto_da_exposicao.decimal().expect("decimal");
    assert_eq!(produto_texto.split_once(',').expect("vírgula").1.len(), 2);

    let esperadas = [
        format!(
            "{} × {} = {}",
            anda_a_virgula(cinco_decimos, 1).texto(),
            anda_a_virgula(tres_decimos, 1).texto(),
            como_inteiros.texto()
        ),
        format!(
            "Cada fator tem uma casa, então o produto tem duas: {cinco_decimos} × {tres_decimos} = {produto_texto}"
        ),
        "Na soma, vírgula embaixo de vírgula".to_string(),
        format!("{} × {centesimos} = {setenta_e_cinco}", tres_quartos.n),
        format!(
            "{} × {centesimos} = {}",
            tres_quartos.d,
            tres_quartos.d * centesimos
        ),
        format!(
            "Com três casas: {}; {}; {} e {}",
            com_zeros[0], com_zeros[1], com_zeros[2], com_zeros[3]
        ),
        format!(
            "são os inteiros {}, {}, {} e {}",
            inteiros[0], inteiros[1], inteiros[2], inteiros[3]
        ),
        format!("Em ordem: {menor}; {segundo}; {terceiro} e {maior}"),
        format!("O segundo lugar é o {segundo}"),
        format!(
            "{} no {sete_centesimos}, {} no {sessenta_e_cinco} e no {seiscentos_e_cinco}, e {} no {sete_decimos}",
            algarismo(sete_centesimos, 1),
            algarismo(sessenta_e_cinco, 1),
            algarismo(sete_decimos, 1)
        ),
        format!(
            "O {sessenta_e_cinco} tem {} e o {seiscentos_e_cinco} tem {}",
            algarismo(sessenta_e_cinco, 2),
            algarismo(seiscentos_e_cinco, 2)
        ),
        format!(
            "O {seiscentos_e_cinco} passa {} milésimos e o {sessenta_e_cinco} passa {} milésimos",
            passa(seiscentos_e_cinco),
            passa(sessenta_e_cinco)
        ),
        format!(
            "{sessenta_e_cinco_m} − {seiscentos_e_cinco_m} = {} milésimos",
            milesimos(sessenta_e_cinco) - milesimos(seiscentos_e_cinco),
            sessenta_e_cinco_m = milesimos(sessenta_e_cinco),
            seiscentos_e_cinco_m = milesimos(seiscentos_e_cinco)
        ),
        format!(
            "{} = {setenta_e_cinco}/100 = {decimal}",
            tres_quartos.texto()
        ),
        "os décimos, os centésimos e os milésimos".to_string(),
        format!(
            "{sete_decimos} é {} décimos e {sete_centesimos} é só {} centésimos",
            algarismo(sete_decimos, 1),
            algarismo(sete_centesimos, 2)
        ),
        format!("É o {maior}, que tem só um algarismo depois da vírgula"),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "comparando decimais");

    // Quadro.
    confere_quadro(aula, "q-ancora-1", &unidos(&ANCORA, "; "));
    confere_quadro(aula, "q-ancora-2", &format!("2º: {segundo}"));
    confere_quadro(aula, "q-inverso", &format!("maior: {maior}"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{} = {setenta_e_cinco}/100 = {decimal} > {sete_decimos}",
            tres_quartos.texto()
        ),
    );
    confere_quadro(aula, "q-zeros", &unidos(&inteiros, ", "));
    confere_quadro(
        aula,
        "q-casas",
        &format!(
            "décimos: {} < {} = {} < {}; centésimos: {} < {}",
            algarismo(sete_centesimos, 1),
            algarismo(seiscentos_e_cinco, 1),
            algarismo(sessenta_e_cinco, 1),
            algarismo(sete_decimos, 1),
            algarismo(seiscentos_e_cinco, 2),
            algarismo(sessenta_e_cinco, 2)
        ),
    );
    confere_quadro(
        aula,
        "q-passa",
        &format!(
            "{seiscentos_e_cinco}: {} milésimos; {sessenta_e_cinco}: {}",
            passa(seiscentos_e_cinco),
            passa(sessenta_e_cinco)
        ),
    );
    confere_quadro(aula, "q-cuidado", "mais algarismos ≠ maior");
    // O 0,605 tem mais algarismos e é menor que o 0,65.
    assert!(seiscentos_e_cinco.len() > sessenta_e_cinco.len());
    assert!(fr(seiscentos_e_cinco) < fr(sessenta_e_cinco));
    // Variações: o produto e a fração contra o decimal.
    let (a, b) = (fr("0,3"), fr("0,2"));
    confere_quadro(
        aula,
        "q-var-produto",
        &format!("0,3 × 0,2 = {}", (a * b).decimal().expect("decimal")),
    );
    let tres_quintos = Fr::novo(3, 5);
    confere_quadro(
        aula,
        "q-var-fracao",
        &format!(
            "{} = {} > 0,35",
            tres_quintos.texto(),
            tres_quintos.decimal().expect("decimal")
        ),
    );
    confere_quadro(aula, "q-sint-1", "complete com zeros e compare");
    confere_quadro(aula, "q-sint-2", "produto: as casas se somam");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-menor",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fracao-ou-decimal",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-produto",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-vira-inteiro",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quanto-falta",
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
            ("p-pacote", "ref-obmep-2022-n1-q3"),
            ("p-ordem", "ref-obmep-2023-n1-q6"),
            ("p-lapis", "ref-obmep-2025-n1-q12"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2022 Q3 (só a estrutura): limites de 4300 quilos e 3,25 metros; só o caminhão de 4290 quilos e 3,2 metros
    // passa, e o de 3,3 metros passaria pela regra de `e-mais-algarismos-maior`, pois 3 é menos que 25.
    let (limite_de_largura, passa, nao_passa) = ("3,25", "3,2", "3,3");
    assert!(milesimos(passa) <= milesimos(limite_de_largura));
    assert!(milesimos(nao_passa) > milesimos(limite_de_largura));
    assert!(parte_como_inteiro(nao_passa) < parte_como_inteiro(limite_de_largura));
    // OBMEP 2023 Q6: em ordem crescente, 1/6, 6/10, 16/100, 0,06 e 0,166 põem o 0,166 em terceiro.
    let mut numeros: Vec<Fr> = ["1/6", "6/10", "16/100", "0,06", "0,166"].map(fr).into();
    numeros.sort();
    assert_eq!(numeros[2], fr("0,166"));
    // OBMEP 2025 Q12: 45 pirulitos custam R$ 20,25, e 50 custam R$ 22,50.
    let preco_de_um = fr("20,25") / Fr::de(45);
    assert_eq!(preco_de_um * Fr::de(50), fr("22,50"));
}
