//! `aulas/porcentagem.json`: porcentagem de um valor, aumentos e descontos, o caminho inverso e porcentagens seguidas. A
//! força bruta soma **1% de cada vez** (`aos_poucos`) e varre preços em centavos (`antes`, `todo_de_uma_parte`); o método
//! da aula é a conta com `Fr` (`valor × (100 ± X) ÷ 100`, ou a decomposição 10% + 5%). Cada erro previsto é uma função que
//! faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "porcentagem";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// `pct`% de `valor`, somando 1% do valor `pct` vezes (a força bruta: um por cento de cada vez).
fn porcento_de(valor: Fr, pct: i64) -> Fr {
    soma_de(valor / Fr::de(100), pct)
}

/// O valor depois de um aumento (`pct > 0`) ou um desconto (`pct < 0`) de `|pct|`%, um por cento de cada vez.
fn aos_poucos(valor: Fr, pct: i64) -> Fr {
    if pct >= 0 {
        valor + porcento_de(valor, pct)
    } else {
        valor - porcento_de(valor, -pct)
    }
}

/// O método da aula: `valor × (100 + pct) ÷ 100`.
fn metodo(valor: Fr, pct: i64) -> Fr {
    valor * Fr::novo(100 + pct, 100)
}

/// Porcentagens seguidas, uma depois da outra, cada uma sobre o valor novo.
fn seguidas(valor: Fr, pcts: &[i64]) -> Fr {
    pcts.iter().fold(valor, |v, pct| aos_poucos(v, *pct))
}

/// O maior preço, em centavos, que a varredura olha (R$ 1.000,00).
const CENTAVOS_ATE: i64 = 100_000;

/// O valor de que `parte` é `pct`%: o único, entre 1 e `ate` unidades de `passo` (`1/10` para décimos, `1/100` para
/// centavos), com `porcento_de(x, pct) == parte`. A busca para quando `x` já passou do que se procura (a parte cresce
/// com `x`).
fn todo_de_uma_parte(parte: Fr, pct: i64, passo: Fr, ate: i64) -> Fr {
    let mut achados = Vec::new();
    for k in 1..=ate {
        let x = passo * Fr::de(k);
        let achada = porcento_de(x, pct);
        if achada == parte {
            achados.push(x);
        }
        if achada > parte {
            break;
        }
    }
    so_um(achados)
}

/// O preço antigo, em centavos de 1 a 100.000, que depois de `pct`% dá `pago` (`aos_poucos(x, pct) == pago`).
fn antes(pago: Fr, pct: i64) -> Fr {
    let mut achados = Vec::new();
    for c in 1..=CENTAVOS_ATE {
        let x = Fr::novo(c, 100);
        let depois = aos_poucos(x, pct);
        if depois == pago {
            achados.push(x);
        }
        if depois > pago {
            break;
        }
    }
    so_um(achados)
}

/// O método do caminho inverso: `pago ÷ (100 + pct) × 100`, com os dois fatores reduzidos (`÷ 3 × 4` para −25%).
fn metodo_inverso(pago: Fr, pct: i64) -> Fr {
    let (a, b) = fatores_do_inverso(pct);
    pago / Fr::de(a) * Fr::de(b)
}

/// Os fatores reduzidos do caminho inverso: (100 + pct, 100) divididos pelo mdc (−25% dá (3, 4); +50% dá (3, 2)).
fn fatores_do_inverso(pct: i64) -> (i64, i64) {
    let g = mdc(100 + pct, 100);
    ((100 + pct) / g, 100 / g)
}

/// A simulação das duas jarras (OPM 2023 Q5, só a estrutura): começa com 1000 e 0; a cada minuto passa 10% da primeira
/// para a segunda e, depois, 10% da segunda para a primeira. Devolve (primeira, segunda).
fn jarras(minutos: u32) -> (Fr, Fr) {
    (0..minutos).fold((Fr::de(1000), Fr::de(0)), |(a, b), _| {
        let ida = porcento_de(a, 10);
        let (a, b) = (a - ida, b + ida);
        let volta = porcento_de(b, 10);
        (a + volta, b - volta)
    })
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-porcento-como-reais`: trata X% como X reais.
fn porcento_como_reais(valor: Fr, pct: i64) -> Fr {
    valor + Fr::de(pct)
}

/// `e-responde-a-parte`: dá só a parte que muda.
fn responde_a_parte(valor: Fr, pct: i64) -> Fr {
    porcento_de(valor, pct.abs())
}

/// `e-inverso-aplica`: no caminho inverso, aplica a porcentagem ao valor final (o dado), com o sinal contrário.
fn inverso_aplica(pago: Fr, pct: i64) -> Fr {
    aos_poucos(pago, -pct)
}

/// `e-inverso-aplica` quando o dado é a parte: tira `pct`% dela, em vez de achar o todo.
fn aplica_a_parte(parte: Fr, pct: i64) -> Fr {
    porcento_de(parte, pct)
}

/// `e-soma-porcentagens`: soma as porcentagens seguidas e aplica uma vez só.
fn soma_porcentagens(valor: Fr, pcts: &[i64]) -> Fr {
    aos_poucos(valor, pcts.iter().sum())
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-regra`: um preço que sobe X% e desce X%, como fórmula.
    Regra,
}
use Especifico::Regra;

/// `v-regra`: cada alternativa como função de (P, X).
type Formula = fn(Fr, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    ("P − X", |p, x| p - Fr::de(x), None),
    ("P", |p, _| p, Some("e-soma-porcentagens")),
    (
        "P − P × X × X ÷ 10.000",
        |p, x| p - p * Fr::de(x) * Fr::de(x) / Fr::de(10_000),
        None,
    ),
    ("P × X ÷ 100", |p, x| p * Fr::de(x) / Fr::de(100), None),
    (
        "P − P × X ÷ 100",
        |p, x| p - p * Fr::de(x) / Fr::de(100),
        None,
    ),
];

/// Um aumento ou desconto: `aos_poucos` contra o método, com os erros dados.
fn varia(valor: i64, pct: i64, erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    let v = Fr::de(valor);
    exato(aos_poucos(v, pct), metodo(v, pct), erros)
}

/// A porcentagem de um valor: 1% de cada vez contra `valor × pct ÷ 100`.
fn de_um_valor(valor: i64, pct: i64) -> Caso<Especifico, Fr> {
    exato(
        porcento_de(Fr::de(valor), pct),
        Fr::de(valor) * Fr::novo(pct, 100),
        &[],
    )
}

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let ler = Fr::ler;
    // A âncora (o tênis) e os números da revisão.
    let tenis = de(80);
    // `p-barco`: a carga, em quilos (peixe e caixa).
    let carga = ler("12,5") + ler("3,5");
    vec![
        // Revisão: as peças da exposição.
        (
            "r-80-por-10",
            vec!["80 ÷ 10"],
            Conta {
                valor: tenis / de(10),
                metodo: porcento_de(tenis, 10),
            },
        ),
        (
            "r-8-por-2",
            vec!["8 ÷ 2"],
            Conta {
                valor: de(8) / de(2),
                metodo: porcento_de(tenis, 5),
            },
        ),
        (
            "r-8-mais-4",
            vec!["8 + 4"],
            Conta {
                valor: de(8) + de(4),
                metodo: porcento_de(tenis, 15),
            },
        ),
        // Exploração: uma bicicleta de 240 reais.
        (
            "ex-dez",
            vec!["240 reais", "10%"],
            exato(porcento_de(de(240), 10), de(240) / de(10), &[]),
        ),
        (
            "ex-desconto-35",
            vec!["240 reais", "35% de desconto"],
            varia(
                240,
                -35,
                &[
                    ("e-porcento-como-reais", porcento_como_reais(de(240), -35)),
                    ("e-responde-a-parte", responde_a_parte(de(240), -35)),
                ],
            ),
        ),
        (
            "ex-aumento-25",
            vec!["240 reais", "subir 25%"],
            exato(
                aos_poucos(de(240), 25),
                de(240) / de(4) + de(240),
                &[("e-responde-a-parte", responde_a_parte(de(240), 25))],
            ),
        ),
        (
            "ex-inverso",
            vec!["subiu 50%", "270 reais"],
            exato(
                antes(de(270), 50),
                metodo_inverso(de(270), 50),
                &[("e-inverso-aplica", inverso_aplica(de(270), 50))],
            ),
        ),
        // Variação.
        ("v-padrao", vec!["30% de 150"], de_um_valor(150, 30)),
        ("v-mais-de-cem", vec!["150% de 40"], {
            // O método: 100% mais 50%, isto é, 40 + 20.
            exato(porcento_de(de(40), 150), de(40) + de(40) / de(2), &[])
        }),
        (
            "v-dois-descontos",
            vec!["200 reais", "desconto de 10%", "mais 10%"],
            exato(
                seguidas(de(200), &[-10, -10]),
                de(200) * Fr::novo(9, 10) * Fr::novo(9, 10),
                &[(
                    "e-soma-porcentagens",
                    soma_porcentagens(de(200), &[-10, -10]),
                )],
            ),
        ),
        (
            "v-cem",
            vec!["35 reais", "aumento de 100%"],
            exato(
                aos_poucos(de(35), 100),
                de(2) * de(35),
                &[("e-porcento-como-reais", porcento_como_reais(de(35), 100))],
            ),
        ),
        (
            "v-inverso",
            vec!["36 é 45%"],
            exato(
                todo_de_uma_parte(de(36), 45, Fr::novo(1, 100), CENTAVOS_ATE),
                de(36) / de(45) * de(100),
                &[("e-inverso-aplica", aplica_a_parte(de(36), 45))],
            ),
        ),
        ("v-regra", vec!["Um preço P", "X%"], Proprio(Regra)),
        // Síntese.
        (
            "sv-desconto-20",
            vec!["20% de desconto", "45 reais"],
            varia(45, -20, &[]),
        ),
        // Saída.
        (
            "s-aumento",
            vec!["900 reais", "aumento de 10%"],
            varia(
                900,
                10,
                &[("e-porcento-como-reais", porcento_como_reais(de(900), 10))],
            ),
        ),
        (
            "s-desconto",
            vec!["64 reais", "desconto de 25%"],
            varia(
                64,
                -25,
                &[("e-responde-a-parte", responde_a_parte(de(64), -25))],
            ),
        ),
        (
            "s-inverso",
            vec!["10% de desconto", "81 reais"],
            exato(
                antes(de(81), -10),
                metodo_inverso(de(81), -10),
                &[("e-inverso-aplica", inverso_aplica(de(81), -10))],
            ),
        ),
        // Prática.
        (
            "p-barco",
            vec!["25% do próprio peso", "12,5 quilos", "3,5 quilos"],
            exato(
                todo_de_uma_parte(carga, 25, Fr::novo(1, 10), 10_000),
                carga * de(4),
                &[("e-inverso-aplica", aplica_a_parte(carga, 25))],
            ),
        ),
        (
            "p-preco",
            vec!["subiu 50%", "caiu 10%"],
            exato(
                seguidas(de(100), &[50, -10]) - de(100),
                (Fr::novo(3, 2) * Fr::novo(9, 10) - de(1)) * de(100),
                &[(
                    "e-soma-porcentagens",
                    soma_porcentagens(de(100), &[50, -10]) - de(100),
                )],
            ),
        ),
        (
            "p-tanque",
            vec!["800 litros", "10%", "2 horas"],
            exato(
                seguidas(de(800), &[-10, -10]),
                de(800) * Fr::novo(9, 10) * Fr::novo(9, 10),
                &[(
                    "e-soma-porcentagens",
                    soma_porcentagens(de(800), &[-10, -10]),
                )],
            ),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// Um por cento de cada vez dá o mesmo que a fração, e os auxiliares fazem o que dizem.
fn confere_as_contas() {
    for valor in [1, 40, 80, 150, 240] {
        for pct in [1, 5, 10, 15, 25, 35, 50, 99] {
            assert_eq!(
                porcento_de(Fr::de(valor), pct),
                Fr::de(valor) * Fr::novo(pct, 100)
            );
            assert_eq!(aos_poucos(Fr::de(valor), pct), metodo(Fr::de(valor), pct));
            assert_eq!(aos_poucos(Fr::de(valor), -pct), metodo(Fr::de(valor), -pct));
        }
    }
    // O caminho inverso desfaz o aumento e o desconto.
    assert_eq!(antes(Fr::de(270), 50), Fr::de(180));
    assert_eq!(fatores_do_inverso(-25), (3, 4));
    assert_eq!(fatores_do_inverso(50), (3, 2));
    // `jarras` confere com o exemplo do enunciado da questão real.
    assert_eq!(jarras(1), (Fr::de(910), Fr::de(90)));
}

#[test]
fn gabaritos_recalculados() {
    confere_as_contas();
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => {
            // Para P de 1 a 200 e X de 1 a 99: só a fórmula certa dá o preço de subir X% e depois descer X%.
            confere_formulas(p, &REGRA, |f| {
                (1..=200).all(|preco| {
                    (1..=99).all(|x| f(Fr::de(preco), x) == seguidas(Fr::de(preco), &[x, -x]))
                })
            });
        }
    });
}

/// A alternativa errada de `v-regra` é o preço sem a mudança: somar +X e −X dá zero.
fn confere_os_erros_de_texto() {
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        assert_eq!(erro.expect("tem erro"), "e-soma-porcentagens", "`{texto}`");
        for (preco, x) in [(100, 10), (80, 50), (200, 99)] {
            let p = Fr::de(preco);
            assert_eq!(f(p, x), soma_porcentagens(p, &[x, -x]), "`{texto}`");
        }
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 14);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: um tênis de 80 reais com 15% de desconto.
    let (preco, pct) = (Fr::de(80), 15);
    let dez = porcento_de(preco, 10);
    let cinco = porcento_de(preco, 5);
    let desconto = porcento_de(preco, pct);
    assert_eq!(dez + cinco, desconto);
    assert_eq!(cinco, dez / Fr::de(2), "5% é a metade de 10%");
    let pago = aos_poucos(preco, -pct);
    assert_eq!(preco - desconto, pago);
    // A fração e o que fica.
    let fracao = Fr::novo(pct, 100);
    assert_eq!(preco / Fr::de(fracao.d) * Fr::de(fracao.n), desconto);
    let fica = Fr::novo(100 - pct, 100);
    assert_eq!(preco * fica, pago);
    let errada = preco - Fr::de(pct);
    assert_ne!(errada, pago);
    // Caminho inverso: com 25% de desconto, o Davi pagou 45.
    let (pago2, pct2) = (Fr::de(45), -25);
    let (a, b) = fatores_do_inverso(pct2);
    let um_quarto = pago2 / Fr::de(a);
    let antigo = antes(pago2, pct2);
    assert_eq!(um_quarto * Fr::de(b), antigo);
    // Segundo exemplo: 50 reais sobem 20% e depois descem 20%.
    let (inicio, p3) = (Fr::de(50), 20);
    let sobe = aos_poucos(inicio, p3);
    let volta = aos_poucos(sobe, -p3);
    assert_ne!(volta, inicio, "não voltam a 50");
    assert_eq!(volta, seguidas(inicio, &[p3, -p3]));

    let esperadas = [
        format!("{pct}% são {pct} partes de cada 100"),
        format!(
            "{preco} ÷ 10 = {dez}",
            preco = preco.texto(),
            dez = dez.texto()
        ),
        format!("{} ÷ 2 = {}", dez.texto(), cinco.texto()),
        format!("{} + {} = {}", dez.texto(), cinco.texto(), desconto.texto()),
        format!(
            "{} − {} = {}",
            preco.texto(),
            desconto.texto(),
            pago.texto()
        ),
        format!("{pct}/100 = {}", fracao.texto()),
        format!(
            "{} ÷ {} × {} = {}",
            preco.texto(),
            fracao.d,
            fracao.n,
            desconto.texto()
        ),
        format!("paga-se {}% do preço", 100 - pct),
        format!(
            "{}% é {}, e {} × {} = {}",
            100 - pct,
            fica.decimal().expect("decimal"),
            preco.texto(),
            fica.decimal().expect("decimal"),
            pago.texto()
        ),
        format!("{pct}% não são {pct} reais"),
        format!("{} − {pct} = {}", preco.texto(), errada.texto()),
        format!("{}% do preço", 100 + pct2),
        format!("{} ÷ {a} = {}", pago2.texto(), um_quarto.texto()),
        format!("{} × {b} = {}", um_quarto.texto(), antigo.texto()),
        format!(
            "{}% de {} é {}, e {} + {} = {}",
            p3,
            inicio.texto(),
            porcento_de(inicio, p3).texto(),
            inicio.texto(),
            porcento_de(inicio, p3).texto(),
            sobe.texto()
        ),
        format!(
            "{}% de {} é {}, e {} − {} = {}",
            p3,
            sobe.texto(),
            porcento_de(sobe, p3).texto(),
            sobe.texto(),
            porcento_de(sobe, p3).texto(),
            volta.texto()
        ),
        // Os termos são definidos antes de serem usados.
        "Por cento quer dizer por cem".to_string(),
        "Desconto é o que se tira do preço".to_string(),
        "aumento é o que se soma a ele".to_string(),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "numa loja");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("tênis {}; {pct}% de desconto", preco.texto()),
    );
    confere_quadro(aula, "q-ancora-2", &pago.texto());
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{}% = {} → {}% = {} → {}",
            100 + pct2,
            pago2.texto(),
            -pct2,
            um_quarto.texto(),
            antigo.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{} → {} → {}", inicio.texto(), sobe.texto(), volta.texto()),
    );
    confere_quadro(
        aula,
        "q-dez",
        &format!(
            "10% = {}; 5% = {}; {} − {} = {}",
            dez.texto(),
            cinco.texto(),
            preco.texto(),
            desconto.texto(),
            pago.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-fracao",
        &format!(
            "{pct}/100 = {}; {} ÷ {} × {} = {}",
            fracao.texto(),
            preco.texto(),
            fracao.d,
            fracao.n,
            desconto.texto()
        ),
    );
    confere_quadro(
        aula,
        "q-fica",
        &format!(
            "{} × {} = {}",
            preco.texto(),
            fica.decimal().expect("decimal"),
            pago.texto()
        ),
    );
    confere_quadro(aula, "q-cuidado", &format!("{pct}% ≠ {pct} reais"));
    // Variações: dois descontos de 10% sobre 200 e o aumento de 100%.
    let dois = [
        Fr::de(200),
        aos_poucos(Fr::de(200), -10),
        seguidas(Fr::de(200), &[-10, -10]),
    ];
    confere_quadro(
        aula,
        "q-var-dois",
        &format!(
            "{} → {} → {}",
            dois[0].texto(),
            dois[1].texto(),
            dois[2].texto()
        ),
    );
    assert_eq!(aos_poucos(Fr::de(35), 100), Fr::de(35) * Fr::de(2));
    confere_quadro(aula, "q-var-cem", "+100% = dobro");
    confere_quadro(aula, "q-sint-1", "X% = X/100; 10% = ÷ 10");
    confere_quadro(
        aula,
        "q-sint-2",
        "seguidas: uma depois da outra, sobre o valor novo",
    );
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
            "v-mais-de-cem",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dois-descontos",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cem",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-inverso",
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
            ("p-barco", "ref-obmep-2025-n1-q8"),
            ("p-preco", "ref-opm-2021-q2"),
            ("p-tanque", "ref-opm-2023-q5"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OPM 2023 Q5 (só a estrutura): a cada minuto passa 10% da primeira jarra para a segunda e, depois, 10% da segunda
    // para a primeira. Depois de 1 minuto, 910 e 90 (o exemplo do enunciado); depois de 2, 837,1 e 162,9 (o item a).
    assert_eq!(jarras(1), (Fr::de(910), Fr::de(90)));
    assert_eq!(jarras(2), (Fr::ler("837,1"), Fr::ler("162,9")));
    // Nenhuma jarra ganha nem perde suco no total.
    let (a, b) = jarras(5);
    assert_eq!(a + b, Fr::de(1000));
    // OPM 2021 Q2: o aumento de um ciclo não depende do preço de partida.
    for preco in [1, 50, 100, 360] {
        let p = Fr::de(preco);
        assert_eq!(seguidas(p, &[50, -10]), p * Fr::novo(135, 100));
    }
}
