//! `aulas/criterios-de-divisibilidade.json`: decidir se um número é múltiplo de 2, 3, 4, 5, 6, 9 ou 10 olhando os
//! algarismos e achar o algarismo que falta. Tudo sai de `servem`, que **divide** cada número do molde ("52B4") e vê
//! quais algarismos de 0 a 9 dão múltiplo, e do método da aula, `criterio`, que só olha os algarismos. Os dois têm de
//! dar a mesma lista, e `criterios_da_aula_valem` confere o método contra a divisão em milhares de números.

use std::collections::BTreeSet;

use crate::com_erros;
use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "criterios-de-divisibilidade";

/// O número do molde ("52B4") com o algarismo `b` no lugar da letra.
fn com_algarismo(molde: &str, b: i64) -> i64 {
    let escrito: String = molde
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                char::from(b'0' + b as u8)
            } else {
                c
            }
        })
        .collect();
    escrito.parse().expect("molde com algarismos")
}

/// O molde como a voz o lê: cada algarismo e cada letra separados por espaço ("5 2 B 4").
fn falado(molde: &str) -> String {
    molde
        .chars()
        .map(String::from)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Os algarismos conhecidos do molde, na ordem.
fn conhecidos(molde: &str) -> Vec<i64> {
    molde
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(i64::from)
        .collect()
}

/// Os algarismos de 0 a 9 que fazem o molde ser múltiplo de `k`, **dividindo** cada número.
fn servem(molde: &str, k: i64) -> Vec<i64> {
    (0..=9)
        .filter(|b| com_algarismo(molde, *b) % k == 0)
        .collect()
}

/// O critério da aula para `k`, olhando só os algarismos (nunca dividindo `n` por `k`).
fn criterio(n: i64, k: i64) -> bool {
    let ultimo = n % 10;
    let soma = soma_dos_algarismos(n);
    match k {
        2 => [0, 2, 4, 6, 8].contains(&ultimo),
        5 => [0, 5].contains(&ultimo),
        10 => ultimo == 0,
        4 => (n % 100) % 4 == 0,
        3 => soma % 3 == 0,
        9 => soma % 9 == 0,
        6 => criterio(n, 2) && criterio(n, 3),
        _ => panic!("a aula não tem critério para {k}"),
    }
}

/// Os algarismos de 0 a 9 que servem, pelo critério da aula.
fn servem_pelo_criterio(molde: &str, k: i64) -> Vec<i64> {
    (0..=9)
        .filter(|b| criterio(com_algarismo(molde, *b), k))
        .collect()
}

// As regras de origem dos erros: cada uma devolve (id do erro, o número que a resposta errada diz).

type RegraDeErro = fn(&str, i64) -> (&'static str, i64);

/// `e-multiplo-errado`: pedia 9 (ou 6) e ele serve ao 3: o primeiro algarismo que dá múltiplo de 3.
fn multiplo_trocado(molde: &str, _k: i64) -> (&'static str, i64) {
    ("e-multiplo-errado", servem(molde, 3)[0])
}

/// `e-esquece-um-caso`: para no primeiro algarismo que serve (conta 1).
fn para_no_primeiro(molde: &str, k: i64) -> (&'static str, i64) {
    (
        "e-esquece-um-caso",
        servem(molde, k).into_iter().take(1).count() as i64,
    )
}

/// `e-6-sem-o-2`: para o 6, confere só o critério do 3.
fn so_o_tres(molde: &str, _k: i64) -> (&'static str, i64) {
    ("e-6-sem-o-2", servem(molde, 3).len() as i64)
}

/// `e-soma-para-o-4`: usa a soma dos algarismos no lugar do critério do divisor.
fn usa_a_soma(molde: &str, k: i64) -> (&'static str, i64) {
    let n = (0..=9)
        .filter(|b| soma_dos_algarismos(com_algarismo(molde, *b)) % k == 0)
        .count();
    ("e-soma-para-o-4", n as i64)
}

/// `e-ultimo-algarismo` no resto por 9: o último algarismo no lugar do resto.
fn resto_pelo_ultimo(n: i64) -> (&'static str, i64) {
    ("e-ultimo-algarismo", n % 10)
}

/// `e-soma-para-o-4` e `e-ultimo-algarismo` nas alternativas de `s-multiplo-de-4`: o erro que a **regra** dá a cada
/// número que não é múltiplo de 4.
fn erro_do_multiplo_de_4(n: i64) -> Option<&'static str> {
    if n % 4 == 0 {
        None
    } else if soma_dos_algarismos(n) % 4 == 0 {
        Some("e-soma-para-o-4")
    } else if n % 10 == 4 {
        Some("e-ultimo-algarismo")
    } else {
        None
    }
}

#[derive(Clone, Copy)]
enum Pedido {
    /// Qual algarismo (a resposta é o único que serve).
    Qual,
    /// Quantos algarismos servem.
    Quantos,
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// Um molde com um algarismo escondido e o divisor `k`.
    Molde {
        molde: &'static str,
        k: i64,
        pedido: Pedido,
        erros: Erros,
    },
    /// O resto de um número na divisão por 9.
    Resto(i64),
    /// `v-termina-em-3`: números que terminam em 3, qual não é múltiplo de 3.
    Termina3,
    /// `s-multiplo-de-4`: qual alternativa é múltiplo de 4.
    Multiplo4,
    /// `p-repdigitos`: qual resultado a soma de três números de algarismos iguais não dá.
    Repdigitos,
    /// `v-regra`: o que a divisão por 9 faz com um número e a soma dos seus algarismos.
    Regra,
}
use Especifico::{Molde, Multiplo4, Regra, Repdigitos, Resto, Termina3};

fn molde(m: &'static str, k: i64, pedido: Pedido, regras: &[RegraDeErro]) -> Especifico {
    Molde {
        molde: m,
        k,
        pedido,
        erros: regras.iter().map(|r| r(m, k)).collect(),
    }
}

const TERMINA_EM_3: [i64; 5] = [33, 63, 123, 23, 93];
const MULTIPLOS_DE_4: [i64; 5] = [3126, 5314, 7218, 6132, 2250];
const REPDIGITOS: [i64; 5] = [1554, 1665, 1776, 1888, 1998];

/// Uma alternativa de `v-regra` é uma afirmação sobre um número `n` e a soma `s` dos seus algarismos.
type Afirmacao = fn(i64, i64) -> bool;

/// `v-regra`, na ordem do JSON, com o erro de cada uma.
const REGRA: [(&str, Afirmacao, Option<&str>); 5] = [
    ("O mesmo quociente", |n, s| n / 9 == s / 9, None),
    ("O mesmo resto", |n, s| n % 9 == s % 9, None),
    (
        "O resto que é o último algarismo",
        |n, _| n % 9 == n % 10,
        Some("e-ultimo-algarismo"),
    ),
    ("Restos que somam 9", |n, s| n % 9 + s % 9 == 9, None),
    ("Resto 0, sempre", |n, s| n % 9 == 0 && s % 9 == 0, None),
];

/// Todas as somas de três números de três algarismos iguais e diferentes entre si (111, 222, ..., 999).
fn somas_de_tres_repdigitos() -> BTreeSet<i64> {
    let repdigitos: Vec<i64> = (1..=9).map(|d| 111 * d).collect();
    let mut somas = BTreeSet::new();
    for (i, a) in repdigitos.iter().enumerate() {
        for (j, b) in repdigitos.iter().enumerate().skip(i + 1) {
            for c in repdigitos.iter().skip(j + 1) {
                somas.insert(a + b + c);
            }
        }
    }
    somas
}

fn casos() -> Vec<Linha<Especifico>> {
    use Pedido::{Qual, Quantos};
    vec![
        // Revisão: os números são as peças da exposição.
        (
            "r-3-mais-7-mais-2",
            vec!["3 + 7 + 2"],
            Conta {
                valor: soma_dos_algarismos(372),
                metodo: 3 + 7 + 2,
            },
        ),
        (
            "r-proximo-multiplo-de-9",
            vec!["9", "12"],
            Conta {
                valor: (13..).find(|n| n % 9 == 0).expect("existe"),
                metodo: (12 / 9 + 1) * 9,
            },
        ),
        (
            "r-18-menos-12",
            vec!["18", "12"],
            Conta {
                valor: (0..).find(|x| 12 + x == 18).expect("existe"),
                metodo: 18 - 12,
            },
        ),
        // Exploração: o número 1 8 B 6.
        (
            "ex-multiplo-de-9",
            vec![],
            Proprio(molde("18B6", 9, Qual, &[multiplo_trocado])),
        ),
        (
            "ex-quantos-de-3",
            vec![],
            Proprio(molde("18B6", 3, Quantos, &[para_no_primeiro])),
        ),
        ("ex-resto", vec![], Proprio(Resto(5284))),
        (
            "ex-multiplo-de-4",
            vec![],
            Proprio(molde("18B6", 4, Quantos, &[usa_a_soma, para_no_primeiro])),
        ),
        // Variação.
        (
            "v-multiplo-de-9",
            vec![],
            Proprio(molde("6B35", 9, Qual, &[multiplo_trocado])),
        ),
        (
            "v-multiplo-de-6",
            vec![],
            Proprio(molde("51B", 6, Quantos, &[so_o_tres])),
        ),
        ("v-termina-em-3", vec![], Proprio(Termina3)),
        (
            "v-zero-ou-nove",
            vec![],
            Proprio(molde("8B1", 9, Quantos, &[para_no_primeiro])),
        ),
        (
            "v-9-e-10",
            vec!["9", "10"],
            Num {
                valor: (100..=999)
                    .find(|n| n % 9 == 0 && n % 10 == 0)
                    .expect("existe"),
                // O menor múltiplo de 90 (9 e 10 não têm divisor comum) com três algarismos.
                metodo: (1..)
                    .map(|k| 9 * 10 * k)
                    .find(|n| *n >= 100)
                    .expect("existe"),
                // Pedia 9 e usou o 3: o menor de três algarismos que é múltiplo de 3 e de 10.
                erros: vec![(
                    "e-multiplo-errado",
                    (100..=999)
                        .find(|n| n % 3 == 0 && n % 10 == 0)
                        .expect("existe"),
                )],
            },
        ),
        ("v-regra", vec![], Proprio(Regra)),
        // Síntese.
        (
            "sv-multiplo-de-6",
            vec![],
            Proprio(molde("47B", 6, Quantos, &[so_o_tres])),
        ),
        // Saída.
        (
            "s-multiplo-de-9",
            vec![],
            Proprio(molde("3B46", 9, Qual, &[multiplo_trocado])),
        ),
        ("s-multiplo-de-4", vec![], Proprio(Multiplo4)),
        ("s-resto", vec![], Proprio(Resto(4444))),
        // Prática.
        ("p-resto", vec![], Proprio(Resto(20_262_026))),
        ("p-repdigitos", vec![], Proprio(Repdigitos)),
        (
            "p-soma-das-trocas",
            vec!["B C + C B"],
            Num {
                valor: pares_sem_zero()
                    .filter(|(b, c)| (10 * b + c + 10 * c + b) % DIVISOR_DAS_TROCAS == 0)
                    .count() as i64,
                metodo: pares_sem_zero()
                    .filter(|(b, c)| (b + c) % DIVISOR_DAS_TROCAS == 0)
                    .count() as i64,
                // Esquece a soma maior (18, o 99): só conta as somas até 12.
                erros: vec![(
                    "e-esquece-um-caso",
                    pares_sem_zero()
                        .filter(|(b, c)| (b + c) % DIVISOR_DAS_TROCAS == 0 && b + c <= 12)
                        .count() as i64,
                )],
            },
        ),
    ]
}

/// O divisor de `p-soma-das-trocas`: a soma das trocas é múltipla dele.
const DIVISOR_DAS_TROCAS: i64 = 6;

/// Os pares (B, C) de algarismos de 1 a 9.
fn pares_sem_zero() -> impl Iterator<Item = (i64, i64)> {
    (1..=9).flat_map(|b| (1..=9).map(move |c| (b, c)))
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Molde { erros, .. } => erros_com_valor(erros),
        Resto(n) => erros_com_valor(&[resto_pelo_ultimo(*n)]),
        Termina3 | Repdigitos => vec![],
        Multiplo4 => erros_das_alternativas(&com_erros(&MULTIPLOS_DE_4, erro_do_multiplo_de_4)),
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn criterios_da_aula_valem() {
    // O critério da aula, que só olha os algarismos, decide o mesmo que a divisão.
    for k in [2, 3, 4, 5, 6, 9, 10] {
        for n in 1..=20_000 {
            assert_eq!(criterio(n, k), n % k == 0, "critério do {k} falha em {n}");
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Molde {
            molde, k, pedido, ..
        } => {
            confere_enunciado(p, &[&falado(molde)]);
            let dividindo = servem(molde, *k);
            assert_eq!(
                dividindo,
                servem_pelo_criterio(molde, *k),
                "{}: dois caminhos",
                p.id
            );
            match pedido {
                Pedido::Qual => {
                    assert_eq!(dividindo.len(), 1, "{}: mais de um algarismo serve", p.id);
                    confere_gabarito(p, Some(inteiro(dividindo[0])));
                    // A explicação soma os algarismos conhecidos e confere dividindo o número inteiro.
                    let soma: i64 = conhecidos(molde).iter().sum();
                    let conta: Vec<String> =
                        conhecidos(molde).iter().map(ToString::to_string).collect();
                    let n = com_algarismo(molde, dividindo[0]);
                    for trecho in [
                        format!("{} = {soma}", conta.join(" + ")),
                        format!("{} ÷ {k} = {}", com_milhar(n), n / k),
                    ] {
                        confere_explicacao_da(p, &trecho);
                    }
                }
                Pedido::Quantos => confere_gabarito(p, Some(inteiro(dividindo.len() as i64))),
            }
        }
        Resto(n) => {
            confere_enunciado(p, &[&com_milhar(*n)]);
            // Dividindo e pela soma dos algarismos (tirar os noves).
            let soma = soma_dos_algarismos(*n);
            assert_eq!(n % 9, soma % 9, "{}: dois caminhos", p.id);
            confere_gabarito(p, Some(inteiro(n % 9)));
            let conta: Vec<String> = n.to_string().chars().map(String::from).collect();
            let trecho = format!("{} = {soma}", conta.join(" + "));
            confere_explicacao_da(p, &trecho);
        }
        Termina3 => {
            // Só a correta termina em 3 e não é múltipla de 3 (pelo critério da soma e dividindo).
            for n in TERMINA_EM_3 {
                assert_eq!(n % 10, 3);
                assert_eq!(criterio(n, 3), n % 3 == 0);
            }
            let alternativas = com_erros(&TERMINA_EM_3, |_| None);
            confere_alternativas_por(p, &alternativas, |n| n % 10 == 3 && n % 3 != 0);
        }
        Multiplo4 => {
            for n in MULTIPLOS_DE_4 {
                assert_eq!(criterio(n, 4), n % 4 == 0);
            }
            let alternativas = com_erros(&MULTIPLOS_DE_4, erro_do_multiplo_de_4);
            confere_alternativas_por(p, &alternativas, |n| n % 4 == 0);
        }
        Repdigitos => {
            let somas = somas_de_tres_repdigitos();
            // Toda soma é 111 vezes a soma de três algarismos diferentes (de 6 a 24).
            assert!(
                somas
                    .iter()
                    .all(|s| s % 111 == 0 && (6..=24).contains(&(s / 111)))
            );
            let alternativas = com_erros(&REPDIGITOS, |_| None);
            confere_alternativas_por(p, &alternativas, |n| !somas.contains(n));
            for n in REPDIGITOS {
                assert_eq!(somas.contains(&n), n % 111 == 0, "{n}");
            }
        }
        Regra => {
            // Vale para todo n de 1 a 5.000; cada errada falha em algum n.
            confere_formulas(p, &REGRA, |afirma| {
                (1..=5000).all(|n| afirma(n, soma_dos_algarismos(n)))
            });
        }
    });
    // `p-soma-das-trocas`: B C + C B = 11 × (B + C), para todo par, e 11 não tem divisor comum com o divisor pedido.
    assert!(pares_sem_zero().all(|(b, c)| 10 * b + c + 10 * c + b == 11 * (b + c)));
    assert_ne!(DIVISOR_DAS_TROCAS % 11, 0);
    let trocas = perguntas_por_id(valida.aula())["p-soma-das-trocas"];
    confere_enunciado(trocas, &[&format!("múltiplo de {DIVISOR_DAS_TROCAS}")]);
    // A explicação conta os pares de cada soma múltipla do divisor (de 2 a 18), e o total é o gabarito.
    let por_soma: Vec<(i64, i64)> = (2..=18)
        .filter(|soma| soma % DIVISOR_DAS_TROCAS == 0)
        .map(|soma| {
            (
                soma,
                pares_sem_zero().filter(|(b, c)| b + c == soma).count() as i64,
            )
        })
        .collect();
    assert_eq!(
        por_soma.iter().map(|(_, n)| n).sum::<i64>(),
        pares_sem_zero()
            .filter(|(b, c)| (10 * b + c + 10 * c + b) % DIVISOR_DAS_TROCAS == 0)
            .count() as i64
    );
    let contas = [
        format!("Soma {} dá {} números", por_soma[0].0, por_soma[0].1),
        format!("soma {} dá {}", por_soma[1].0, por_soma[1].1),
        format!("soma {} dá o 99", por_soma[2].0),
    ];
    assert_eq!(por_soma[2].1, 1);
    for conta in contas {
        confere_explicacao_da(trocas, &conta);
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 17);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 3 D 7 2 é múltiplo de 9.
    let molde = "3D72";
    let digitos = conhecidos(molde);
    let soma_conhecida: i64 = digitos.iter().sum();
    let parcelas = digitos
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" + ");
    let d = servem(molde, 9);
    assert_eq!(d.len(), 1);
    let d = d[0];
    let numero = com_algarismo(molde, d);
    let proximo = (soma_conhecida + 1..).find(|m| m % 9 == 0).expect("existe");
    assert_eq!(
        proximo - soma_conhecida,
        d,
        "o algarismo completa a soma até o múltiplo de 9"
    );
    // O múltiplo seguinte pediria um algarismo que não existe.
    let seguinte = proximo + 9;
    assert!(seguinte - soma_conhecida > 9);
    // A lista de somas com D de 0 a 9; só um múltiplo de 9 nela.
    let somas: Vec<i64> = (0..=9)
        .map(|b| soma_dos_algarismos(com_algarismo(molde, b)))
        .collect();
    assert_eq!((somas[0], somas[9]), (soma_conhecida, soma_conhecida + 9));
    assert_eq!(somas.iter().filter(|s| *s % 9 == 0).count(), 1);
    // Tirar os noves: n = d0 × 999 + d1 × 99 + d2 × 9 + soma dos algarismos.
    let algarismos: Vec<i64> = numero
        .to_string()
        .bytes()
        .map(|b| i64::from(b - b'0'))
        .collect();
    assert_eq!(algarismos.len(), 4);
    let soma_total = soma_dos_algarismos(numero);
    let noves = algarismos[0] * 999 + algarismos[1] * 99 + algarismos[2] * 9 + soma_total;
    assert_eq!(noves, numero);
    let expressao = format!(
        "{} = {} × 999 + {} × 99 + {} × 9 + {soma_total}",
        com_milhar(numero),
        algarismos[0],
        algarismos[1],
        algarismos[2]
    );
    assert_eq!(numero % 9, 0);
    let conferindo = format!("{} ÷ 9 = {}", com_milhar(numero), numero / 9);
    // O mesmo molde para o 3: servem 4 algarismos.
    let de_3 = servem(molde, 3);
    // O critério do 4: 100 é múltiplo de 4, e só os dois últimos algarismos contam.
    assert_eq!(100 % 4, 0);
    let molde_4 = "53B";
    let de_4 = servem(molde_4, 4);
    assert_eq!(de_4.len(), 2);
    let numeros_4: Vec<i64> = de_4.iter().map(|b| 30 + b).collect();
    assert!(numeros_4.iter().all(|n| n % 4 == 0));

    confere_falas(
        &falas,
        &[
            format!("{parcelas} = {soma_conhecida}"),
            format!("D = {proximo} − {soma_conhecida} = {d}"),
            format!("{seguinte}, pediria D = {}", seguinte - soma_conhecida),
            format!("de {} até {}", somas[0], somas[9]),
            expressao.clone(),
            conferindo.clone(),
            format!("Servem D = {}", lista(&de_3, "ou")),
            format!("são {} algarismos", de_3.len()),
            format!("{} e {} são múltiplos de 4", numeros_4[0], numeros_4[1]),
            format!("B = {} ou B = {}", de_4[0], de_4[1]),
            format!("o número {}", falado("18B6")),
        ],
    );
    // A revisão traz as peças: a soma, o múltiplo de 9 e a diferença.
    confere_pecas_da_revisao(aula, &format!("{soma_conhecida}, {proximo} e {d}"));

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{molde} é múltiplo de 9: D = ?"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{parcelas} = {soma_conhecida} → {proximo} → D = {d}"),
    );
    confere_quadro(
        aula,
        "q-de-3",
        &format!("múltiplo de 3: D = {}", lista(&de_3, "ou")),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{molde_4} múltiplo de 4: {} ou {} → B = {} ou {}",
            numeros_4[0], numeros_4[1], de_4[0], de_4[1]
        ),
    );
    confere_quadro(aula, "q-soma", &format!("{soma_conhecida} + D = {proximo}"));
    confere_quadro(
        aula,
        "q-lista",
        &format!(
            "D de 0 a 9: somas de {} a {}; só {proximo} serve",
            somas[0], somas[9]
        ),
    );
    confere_quadro(aula, "q-noves", &expressao);
    confere_quadro(aula, "q-conferir", &conferindo);
    // Variações: o 6 junta o 2 e o 3; 23 termina em 3 e não é múltiplo de 3.
    assert!(criterio(6, 6) && criterio(12, 6) && !criterio(9, 6));
    let contra = TERMINA_EM_3.iter().find(|n| *n % 3 != 0).expect("existe");
    confere_quadro(aula, "q-var-6", "6: par e múltiplo de 3");
    confere_quadro(
        aula,
        "q-var-23",
        &format!("{contra} termina em 3 e não é múltiplo de 3"),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "2, 5 e 10: o último algarismo; 4: os dois últimos",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "3 e 9: a soma dos algarismos; 6: par e múltiplo de 3",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-multiplo-de-9",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-multiplo-de-6",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-termina-em-3",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-zero-ou-nove",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-9-e-10",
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
            ("p-resto", "ref-opm-2023-q2"),
            ("p-repdigitos", "ref-obmep-2023-n1-f2-q4"),
            ("p-soma-das-trocas", "ref-obm-2025-n1-q4"),
        ],
        5,
    );
}
