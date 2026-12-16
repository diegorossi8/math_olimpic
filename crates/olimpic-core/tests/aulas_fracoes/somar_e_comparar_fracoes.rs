//! `aulas/somar-e-comparar-fracoes.json`: somar, subtrair e comparar frações pelo mesmo denominador. A força bruta
//! procura as **fatias comuns** (`fatias`: o menor número de fatias em que as duas frações são inteiras) e soma ou
//! compara fatias; o método da aula é a conta com `Fr` (`+`, `−`, `Ord`) e o denominador comum `mmc`. Cada erro previsto
//! é uma função que faz a conta do jeito errado.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use crate::{Diz, Duas, dita, por_extenso};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "somar-e-comparar-fracoes";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// As fatias comuns de `a` e `b`: varre k = 1, 2, … até `a × k` e `b × k` serem inteiros e devolve
/// (k, fatias de `a`, fatias de `b`).
fn fatias(a: Fr, b: Fr) -> (i64, i64, i64) {
    (1..)
        .find_map(|k| {
            let (fa, fb) = (a * Fr::de(k), b * Fr::de(k));
            (fa.d == 1 && fb.d == 1).then_some((k, fa.n, fb.n))
        })
        .expect("toda fração tem fatias comuns")
}

/// A soma contada em fatias: (fatias de `a` + fatias de `b`) em k fatias.
fn soma_por_fatias(a: Fr, b: Fr) -> Fr {
    let (k, fa, fb) = fatias(a, b);
    Fr::novo(fa + fb, k)
}

/// A diferença contada em fatias.
fn diferenca_por_fatias(a: Fr, b: Fr) -> Fr {
    let (k, fa, fb) = fatias(a, b);
    Fr::novo(fa - fb, k)
}

/// A comparação feita nas fatias comuns.
fn compara_por_fatias(a: Fr, b: Fr) -> Ordering {
    let (_, fa, fb) = fatias(a, b);
    fa.cmp(&fb)
}

/// Quantos copos cheios enchem a jarra: varre o volume da jarra de 1 a 999 e fica com o menor em que a garrafa
/// (`garrafa_na_jarra` da jarra) e o copo (`copo_na_garrafa` da garrafa) são inteiros.
fn encher(copo_na_garrafa: Fr, garrafa_na_jarra: Fr) -> i64 {
    (1..=999)
        .find_map(|jarra| {
            let garrafa = Fr::de(jarra) * garrafa_na_jarra;
            let copo = garrafa * copo_na_garrafa;
            (garrafa.d == 1 && copo.d == 1).then(|| (Fr::de(jarra) / copo).inteiro())
        })
        .expect("a jarra de 1 a 999 tem volume que serve")
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de somar ou comparar.

/// `e-soma-em-cima-e-embaixo`: soma os numeradores e os denominadores.
fn soma_em_cima_e_embaixo(a: Fr, b: Fr) -> Fr {
    Fr::novo(a.n + b.n, a.d + b.d)
}

/// `e-so-o-de-baixo`: troca o denominador pelo comum (o `mmc`) e soma os numeradores **sem** trocá-los.
fn so_o_de_baixo(a: Fr, b: Fr) -> Fr {
    Fr::novo(a.n + b.n, mmc(a.d, b.d))
}

/// `e-denominador-maior`: acha maior a fração de maior denominador.
fn escolhe_o_denominador_maior(a: Fr, b: Fr) -> Diz {
    if a.d > b.d {
        Diz::Primeiro
    } else {
        Diz::Segundo
    }
}

/// `e-sobra-errada`: dá a parte usada (a soma) em vez do que sobra.
fn parte_usada(a: Fr, b: Fr) -> Fr {
    a + b
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-mais`, `s-comparar` e `p-livro`: qual de duas frações é maior.
    Comparar(Duas),
    /// `v-numerador-igual`: a maior de cinco frações de mesmo numerador, na ordem do JSON.
    NumeradorIgual([Fr; 5]),
    /// `v-regra`: 1 ÷ N + 1 ÷ M como fórmula.
    Regra,
}
use Especifico::{Comparar, NumeradorIgual, Regra};

/// `ex-mais`: a Bia gastou dois quintos de manhã e três oitavos à tarde. A última alternativa diz que não gastou à tarde.
fn nao_gastou_a_tarde(_manha: Fr, tarde: Fr) -> bool {
    tarde == Fr::de(0)
}

/// `p-livro`: nenhum dos dois passou da metade do livro.
fn nenhum_passou_da_metade(a: Fr, b: Fr) -> bool {
    let metade = Fr::novo(1, 2);
    a <= metade && b <= metade
}

/// As cinco alternativas de `v-regra`, como função de (N, M).
type Formula = fn(i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    (
        "2 ÷ (N + M)",
        |n, m| Fr::de(2) / Fr::de(n + m),
        Some("e-soma-em-cima-e-embaixo"),
    ),
    ("(N + M) ÷ 2", |n, m| Fr::de(n + m) / Fr::de(2), None),
    (
        "2 ÷ (N × M)",
        |n, m| Fr::de(2) / Fr::de(n * m),
        Some("e-so-o-de-baixo"),
    ),
    ("1 ÷ (N + M)", |n, m| Fr::de(1) / Fr::de(n + m), None),
    (
        "(N + M) ÷ (N × M)",
        |n, m| Fr::de(n + m) / Fr::de(n * m),
        None,
    ),
];

/// Uma soma de frações em contagem e pelo método, com os erros dados.
fn soma(a: Fr, b: Fr, erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    exato(soma_por_fatias(a, b), a + b, erros)
}

/// Os dois erros de somar do jeito errado, para a soma de `a` e `b`.
fn erros_de_somar(a: Fr, b: Fr) -> [(&'static str, Fr); 2] {
    [
        ("e-soma-em-cima-e-embaixo", soma_em_cima_e_embaixo(a, b)),
        ("e-so-o-de-baixo", so_o_de_baixo(a, b)),
    ]
}

/// A lata da Bia: dois quintos de manhã e três oitavos à tarde.
fn lata() -> (Fr, Fr) {
    (Fr::novo(2, 5), Fr::novo(3, 8))
}

/// `p-tortas`: (pratos, fração de torta em cada prato).
fn pratos() -> [(i64, Fr); 2] {
    [(8, Fr::novo(3, 4)), (2, Fr::novo(1, 2))]
}

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (manha, tarde) = lata();
    let (k_lata, partes_manha, partes_tarde) = fatias(manha, tarde);
    let gasto = partes_manha + partes_tarde;
    // A âncora (a pizza) e os números da revisão.
    let (terco, quarto) = (Fr::novo(1, 3), Fr::novo(1, 4));
    let (k_pizza, fatias_terco, fatias_quarto) = fatias(terco, quarto);
    // `v-falta`: as frações x (de denominador até 24) tais que um quarto mais x dá cinco sextos.
    let falta: BTreeSet<Fr> = (1..=24)
        .flat_map(|d| (0..=d).map(move |n| Fr::novo(n, d)))
        .filter(|x| soma_por_fatias(Fr::novo(1, 4), *x) == Fr::novo(5, 6))
        .collect();
    // `p-tortas`: os quartos de torta contados um a um nos pratos.
    let (k_tortas, ..) = fatias(Fr::novo(3, 4), Fr::novo(1, 2));
    let quartos_de_torta: Fr = pratos()
        .iter()
        .map(|(n, f)| de(*n) * *f * de(k_tortas))
        .fold(de(0), |a, b| a + b);
    let tortas = pratos()
        .iter()
        .map(|(n, f)| de(*n) * *f)
        .fold(de(0), |a, b| a + b);
    // `v-numerador-igual`: cinco frações de numerador 5, na ordem do JSON.
    let cinco = [11, 8, 7, 12, 9].map(|d| Fr::novo(5, d));
    // `s-comparar` e `p-livro`.
    let (quatro_setimos, cinco_nonos) = (Fr::novo(4, 7), Fr::novo(5, 9));
    let (lia, davi) = (Fr::novo(2, 3), Fr::novo(5, 8));
    vec![
        // Revisão: as peças da exposição.
        (
            "r-mmc-3-e-4",
            vec!["múltiplo de 3 e de 4"],
            Conta {
                valor: de((1..=12).find(|k| k % 3 == 0 && k % 4 == 0).expect("existe")),
                metodo: de(mmc(3, 4)),
            },
        ),
        (
            "r-12-por-3",
            vec!["12 ÷ 3"],
            Conta {
                valor: de(k_pizza) / de(3),
                metodo: de(fatias_terco),
            },
        ),
        (
            "r-12-por-4",
            vec!["12 ÷ 4"],
            Conta {
                valor: de(k_pizza) / de(4),
                metodo: de(fatias_quarto),
            },
        ),
        // Exploração: a lata de tinta, dois quintos de manhã e três oitavos à tarde.
        (
            "ex-partes",
            vec!["dois quintos", "três oitavos", "40 partes"],
            exato(de(gasto), (manha + tarde) * de(k_lata), &[]),
        ),
        (
            "ex-soma",
            vec!["dois quintos", "três oitavos", "Que fração"],
            soma(manha, tarde, &erros_de_somar(manha, tarde)),
        ),
        (
            "ex-sobra",
            vec!["dois quintos", "três oitavos", "sobrou"],
            exato(
                Fr::novo(k_lata - gasto, k_lata),
                de(1) - (manha + tarde),
                &[("e-sobra-errada", parte_usada(manha, tarde))],
            ),
        ),
        (
            "ex-mais",
            vec!["dois quintos", "três oitavos", "gastou mais tinta"],
            Proprio(Comparar(Duas {
                a: manha,
                b: tarde,
                alternativas: vec![
                    ("À tarde", Diz::Segundo, Some("e-denominador-maior")),
                    (
                        "Não dá para saber sem o tamanho da lata",
                        Diz::NaoSeSabe,
                        None,
                    ),
                    ("De manhã", Diz::Primeiro, None),
                    ("Gastou o mesmo nas duas", Diz::Iguais, None),
                    (
                        "Não gastou tinta à tarde",
                        Diz::Outra(nao_gastou_a_tarde),
                        None,
                    ),
                ],
            })),
        ),
        // Variação.
        (
            "v-padrao",
            vec!["um meio", "um sexto"],
            soma(
                Fr::novo(1, 2),
                Fr::novo(1, 6),
                &erros_de_somar(Fr::novo(1, 2), Fr::novo(1, 6)),
            ),
        ),
        (
            "v-numerador-igual",
            vec!["maior"],
            Proprio(NumeradorIgual(cinco)),
        ),
        (
            "v-dois-quintos",
            vec!["um meio mais um terço", "dois quintos"],
            soma(
                Fr::novo(1, 2),
                Fr::novo(1, 3),
                &[(
                    "e-soma-em-cima-e-embaixo",
                    soma_em_cima_e_embaixo(Fr::novo(1, 2), Fr::novo(1, 3)),
                )],
            ),
        ),
        (
            "v-inteiro",
            vec!["três quartos mais um quarto"],
            soma(
                Fr::novo(3, 4),
                Fr::novo(1, 4),
                &[(
                    "e-soma-em-cima-e-embaixo",
                    soma_em_cima_e_embaixo(Fr::novo(3, 4), Fr::novo(1, 4)),
                )],
            ),
        ),
        (
            "v-falta",
            vec!["um quarto", "cinco sextos"],
            exato(
                so_um(falta.into_iter().collect()),
                Fr::novo(5, 6) - Fr::novo(1, 4),
                &[],
            ),
        ),
        ("v-regra", vec!["N", "M", "1 ÷ N + 1 ÷ M"], Proprio(Regra)),
        // Síntese.
        (
            "sv-dois-tercos-e-um-quinto",
            vec!["dois terços mais um quinto"],
            soma(
                Fr::novo(2, 3),
                Fr::novo(1, 5),
                &[(
                    "e-soma-em-cima-e-embaixo",
                    soma_em_cima_e_embaixo(Fr::novo(2, 3), Fr::novo(1, 5)),
                )],
            ),
        ),
        // Saída.
        (
            "s-soma",
            vec!["um sexto mais três oitavos"],
            soma(
                Fr::novo(1, 6),
                Fr::novo(3, 8),
                &[(
                    "e-soma-em-cima-e-embaixo",
                    soma_em_cima_e_embaixo(Fr::novo(1, 6), Fr::novo(3, 8)),
                )],
            ),
        ),
        (
            "s-comparar",
            vec!["quatro sétimos", "cinco nonos"],
            Proprio(Comparar(Duas {
                a: quatro_setimos,
                b: cinco_nonos,
                alternativas: vec![
                    ("São iguais", Diz::Iguais, None),
                    ("Depende do tamanho do inteiro", Diz::NaoSeSabe, None),
                    (
                        "Não dá para saber sem fazer a divisão",
                        Diz::NaoSeSabe,
                        None,
                    ),
                    ("Quatro sétimos", Diz::Primeiro, None),
                    ("Cinco nonos", Diz::Segundo, Some("e-denominador-maior")),
                ],
            })),
        ),
        (
            "s-diferenca",
            vec!["três quartos menos dois terços"],
            exato(
                diferenca_por_fatias(Fr::novo(3, 4), Fr::novo(2, 3)),
                Fr::novo(3, 4) - Fr::novo(2, 3),
                &[],
            ),
        ),
        // Prática.
        (
            "p-livro",
            vec!["dois terços", "cinco oitavos", "Quem leu mais"],
            Proprio(Comparar(Duas {
                a: lia,
                b: davi,
                alternativas: vec![
                    ("O Davi", Diz::Segundo, Some("e-denominador-maior")),
                    ("A Lia", Diz::Primeiro, None),
                    ("Leram o mesmo número de páginas", Diz::Iguais, None),
                    (
                        "Nenhum dos dois passou da metade",
                        Diz::Outra(nenhum_passou_da_metade),
                        None,
                    ),
                    (
                        "Não dá para saber sem o número de páginas",
                        Diz::NaoSeSabe,
                        None,
                    ),
                ],
            })),
        ),
        (
            "p-tortas",
            vec!["8 pratos", "três quartos", "2 pratos", "meia torta"],
            exato(quartos_de_torta / de(k_tortas), tortas, &[]),
        ),
        (
            "p-copos",
            vec!["três oitavos", "dois terços"],
            exato(
                de(encher(Fr::novo(2, 3), Fr::novo(3, 8))),
                de(1) / (Fr::novo(2, 3) * Fr::novo(3, 8)),
                &[],
            ),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Comparar(c) => erros_da_tabela(&c.alternativas),
        NumeradorIgual(_) => erros_sem_valor(["e-denominador-maior"]),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// As fatias comuns e a comparação por fatias batem com as contas de `Fr`.
fn confere_as_fatias() {
    for (a, b) in [
        (Fr::novo(1, 3), Fr::novo(1, 4)),
        (Fr::novo(2, 5), Fr::novo(3, 8)),
        (Fr::novo(3, 4), Fr::novo(1, 4)),
        (Fr::novo(5, 6), Fr::novo(1, 4)),
    ] {
        let (k, fa, fb) = fatias(a, b);
        assert_eq!(Fr::novo(fa, k), a);
        assert_eq!(Fr::novo(fb, k), b);
        assert_eq!(k % mmc(a.d, b.d), 0, "o k das fatias é múltiplo do mmc");
        assert_eq!(soma_por_fatias(a, b), a + b);
        assert_eq!(diferenca_por_fatias(a, b), a - b);
        assert_eq!(compara_por_fatias(a, b), a.cmp(&b));
    }
    assert_eq!(fatias(Fr::novo(1, 3), Fr::novo(1, 4)), (12, 4, 3));
}

#[test]
fn gabaritos_recalculados() {
    confere_as_fatias();
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Comparar(c) => {
            // A força bruta (as fatias) e o método (`Ord`) dão a mesma ordem, e só a alternativa certa a afirma.
            assert_eq!(compara_por_fatias(c.a, c.b), c.a.cmp(&c.b));
            confere_formulas(p, &c.alternativas, |dito| dito.vale(c.a, c.b));
            // O erro é a escolha do maior denominador.
            let (_, dito, _) = c
                .alternativas
                .iter()
                .find(|(.., e)| *e == Some("e-denominador-maior"))
                .expect("a comparação tem o erro do denominador maior");
            assert!(dito.mesmo_tipo(escolhe_o_denominador_maior(c.a, c.b)));
        }
        NumeradorIgual(fracoes) => {
            let textos: Vec<String> = fracoes.iter().map(|f| dita(*f)).collect();
            let maior_denominador = fracoes.iter().map(|f| f.d).max().expect("há frações");
            let itens: Vec<(&str, Fr, Option<&str>)> = textos
                .iter()
                .zip(fracoes)
                .map(|(t, f)| {
                    let erro = (f.d == maior_denominador).then_some("e-denominador-maior");
                    (t.as_str(), *f, erro)
                })
                .collect();
            // Só a maior de todas, comparada por fatias, serve.
            confere_formulas(p, &itens, |f| {
                fracoes
                    .iter()
                    .all(|o| o == f || compara_por_fatias(*f, *o) == Ordering::Greater)
            });
            // O erro é a de maior denominador: é a menor de todas, e não a maior.
            assert!(
                fracoes
                    .iter()
                    .filter(|f| f.d == maior_denominador)
                    .all(|f| fracoes.iter().all(|o| o == f || *f < *o))
            );
        }
        Regra => {
            // Para N e M de 2 a 12, só a fórmula certa dá a soma contada em fatias.
            confere_formulas(p, &REGRA, |f| {
                (2..=12).all(|n| {
                    (2..=12).all(|m| f(n, m) == soma_por_fatias(Fr::novo(1, n), Fr::novo(1, m)))
                })
            });
        }
    });
}

/// Cada alternativa errada de texto de `v-regra` é o resultado do jeito errado de somar.
fn confere_os_erros_de_texto() {
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        for n in 2..=12 {
            for m in 2..=12 {
                let (a, b) = (Fr::novo(1, n), Fr::novo(1, m));
                match erro.expect("tem erro") {
                    "e-soma-em-cima-e-embaixo" => {
                        assert_eq!(f(n, m), soma_em_cima_e_embaixo(a, b), "`{texto}`")
                    }
                    // Com denominadores primos entre si, o denominador comum é N × M.
                    "e-so-o-de-baixo" if mdc(n, m) == 1 => {
                        assert_eq!(f(n, m), so_o_de_baixo(a, b), "`{texto}`")
                    }
                    "e-so-o-de-baixo" => {}
                    outro => panic!("erro desconhecido {outro}"),
                }
            }
        }
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 15);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: um terço mais um quarto da pizza, por três jeitos.
    let (terco, quarto) = (Fr::novo(1, 3), Fr::novo(1, 4));
    let (k, fatias_terco, fatias_quarto) = fatias(terco, quarto);
    let juntas = fatias_terco + fatias_quarto;
    let resposta = soma_por_fatias(terco, quarto);
    assert_eq!(resposta, terco + quarto);
    assert_eq!(k, mmc(3, 4), "as fatias são o denominador comum");
    // Terceiro jeito: uma pizza de 24 pedaços.
    let pedacos = 24;
    let (pedacos_terco, pedacos_quarto) = (
        (terco * Fr::de(pedacos)).inteiro(),
        (quarto * Fr::de(pedacos)).inteiro(),
    );
    let pedacos_juntos = pedacos_terco + pedacos_quarto;
    assert_eq!(Fr::novo(pedacos_juntos, pedacos), resposta);
    // O que sobra, e o erro de somar em cima e embaixo (dois sétimos).
    let sobraram = k - juntas;
    let sobra = Fr::novo(sobraram, k);
    assert_eq!(sobra, Fr::de(1) - resposta);
    let em_cima_e_embaixo = soma_em_cima_e_embaixo(terco, quarto);
    assert!(
        em_cima_e_embaixo < terco,
        "a conta errada fica menor que o um terço da Lia"
    );
    // Segundo exemplo: dois terços ou três quintos.
    let (dois_tercos, tres_quintos) = (Fr::novo(2, 3), Fr::novo(3, 5));
    let (k2, f_dois_tercos, f_tres_quintos) = fatias(dois_tercos, tres_quintos);
    assert_eq!(
        compara_por_fatias(dois_tercos, tres_quintos),
        Ordering::Greater
    );

    let esperadas = [
        format!("{k} ÷ {} = {fatias_terco}", terco.d),
        format!("{k} ÷ {} = {fatias_quarto}", quarto.d),
        format!("{fatias_terco} + {fatias_quarto} = {juntas}"),
        por_extenso(resposta),
        format!("{} = {fatias_terco}/{k}", terco.texto()),
        format!("{} = {fatias_quarto}/{k}", quarto.texto()),
        format!(
            "{fatias_terco}/{k} + {fatias_quarto}/{k} = {}",
            resposta.texto()
        ),
        format!("{pedacos} ÷ {} = {pedacos_terco}", terco.d),
        format!("{pedacos} ÷ {} = {pedacos_quarto}", quarto.d),
        format!("{pedacos_terco} + {pedacos_quarto} = {pedacos_juntos}"),
        format!("{pedacos_juntos}/{pedacos} = {}", resposta.texto()),
        por_extenso(em_cima_e_embaixo),
        format!("{k} − {juntas} = {sobraram}"),
        por_extenso(sobra),
        por_extenso(dois_tercos),
        por_extenso(tres_quintos),
        format!("{} = {f_dois_tercos}/{k2}", dois_tercos.texto()),
        format!("{} = {f_tres_quintos}/{k2}", tres_quintos.texto()),
        format!("denominador comum {k2}"),
        // Os termos são definidos antes de serem usados.
        "o denominador diz".to_string(),
        "o numerador, quantas se pegam".to_string(),
        "é o denominador comum".to_string(),
        "frações equivalentes".to_string(),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "numa pizza");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{} + {} da pizza", terco.texto(), quarto.texto()),
    );
    confere_quadro(aula, "q-ancora-2", &resposta.texto());
    confere_quadro(
        aula,
        "q-inverso",
        &format!("sobrou {k} − {juntas} = {sobraram}: {}", sobra.texto()),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{} = {f_dois_tercos}/{k2} > {f_tres_quintos}/{k2} = {}",
            dois_tercos.texto(),
            tres_quintos.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-fatias",
        &format!("{k} fatias: {fatias_terco} + {fatias_quarto} = {juntas}"),
    );
    confere_quadro(
        aula,
        "q-equivalentes",
        &format!(
            "{fatias_terco}/{k} + {fatias_quarto}/{k} = {}",
            resposta.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-quantidade",
        &format!(
            "de {pedacos}: {pedacos_terco} + {pedacos_quarto} = {pedacos_juntos}; {pedacos_juntos}/{pedacos} = {}",
            resposta.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "{} não: é menos que {}",
            em_cima_e_embaixo.texto(),
            terco.texto()
        ),
    );
    // Variações: de mesmo numerador, o menor denominador dá a maior; um meio mais um terço dá cinco sextos.
    let (meio, um_terco) = (Fr::novo(1, 2), Fr::novo(1, 3));
    confere_quadro(
        aula,
        "q-var-quintos",
        &format!(
            "{} + {} = {}, não {}",
            meio.texto(),
            um_terco.texto(),
            soma_por_fatias(meio, um_terco).texto(),
            soma_em_cima_e_embaixo(meio, um_terco).texto()
        ),
    );
    confere_quadro(
        aula,
        "q-var-numerador",
        "mesmo numerador: menor denominador, maior",
    );
    confere_quadro(aula, "q-sint-1", "mesmo denominador: some os numeradores");
    confere_quadro(aula, "q-sint-2", "compare com o mesmo denominador");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-padrao",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-numerador-igual",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dois-quintos",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-inteiro",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-falta",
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
            ("p-livro", "ref-obmep-2023-n1-q10"),
            ("p-tortas", "ref-obmep-2019-n1-q2"),
            ("p-copos", "ref-obmep-2019-n1-q17"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2023 Q10 (só a estrutura): um amigo tem as figurinhas de referência e os outros, quatro quintos e três
    // quartos delas; o maior é o de referência e o menor, o de três quartos (`Ord` de `Fr`).
    let amigos = [
        ("Benedito", Fr::de(1)),
        ("Antônio", Fr::novo(4, 5)),
        ("Carlos", Fr::novo(3, 4)),
    ];
    let maior = amigos.iter().max_by_key(|(_, f)| *f).expect("há amigos");
    let menor = amigos.iter().min_by_key(|(_, f)| *f).expect("há amigos");
    assert_eq!((maior.0, menor.0), ("Benedito", "Carlos"));
    // OBMEP 2019 Q17: três quintos vezes cinco oitavos mais cinco oitavos dá exatamente 1.
    let (tres_quintos, cinco_oitavos) = (Fr::novo(3, 5), Fr::novo(5, 8));
    assert_eq!(tres_quintos * cinco_oitavos + cinco_oitavos, Fr::de(1));
}
