//! `aulas/fracao-de-quantidade.json`: a fração de uma quantidade (barras, conta direta, pelo resto), o todo a partir da
//! parte e a fração de uma fração. A força bruta **conta**: `fracao_de` distribui os objetos um a um em `d` grupos e soma
//! `n` grupos; o método da aula é a conta com `Fr`. Cada erro previsto é uma função que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use crate::por_extenso;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "fracao-de-quantidade";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// A fração `n/d` de `q` objetos, por força bruta: distribui os objetos um a um em `d` grupos, em rodízio; `None` se os
/// grupos ficam desiguais (o todo não se divide em `d` partes iguais) e, senão, o total de `n` grupos.
fn fracao_de(q: i64, n: i64, d: i64) -> Option<i64> {
    let mut grupos = vec![0_i64; d as usize];
    for objeto in 0..q {
        grupos[(objeto % d) as usize] += 1;
    }
    grupos
        .iter()
        .all(|g| *g == grupos[0])
        .then(|| grupos.iter().take(n as usize).sum())
}

/// Como [`fracao_de`], mas a quantidade tem de ser exata (a aula só propõe contas exatas).
fn exata(q: i64, n: i64, d: i64) -> i64 {
    fracao_de(q, n, d).unwrap_or_else(|| panic!("{q} não se divide em {d} partes iguais"))
}

/// O todo de que `parte` é a fração `n/d`: o único `q` de 1 a 999 com `fracao_de(q, n, d) == Some(parte)`.
fn todo_de(parte: i64, n: i64, d: i64) -> i64 {
    so_um(
        (1..=999)
            .filter(|q| fracao_de(*q, n, d) == Some(parte))
            .collect(),
    )
}

/// O método da aula: `q ÷ d × n`.
fn metodo(q: i64, n: i64, d: i64) -> Fr {
    Fr::de(q) / Fr::de(d) * Fr::de(n)
}

/// O método do caminho inverso: `parte ÷ n × d`.
fn metodo_inverso(parte: i64, n: i64, d: i64) -> Fr {
    Fr::de(parte) / Fr::de(n) * Fr::de(d)
}

/// Come metade do que há, `vezes` vezes; `None` se em algum passo o que há não é par. Devolve o que sobra.
fn metades(t: i64, vezes: u32) -> Option<i64> {
    let mut resto = t;
    for _ in 0..vezes {
        if resto % 2 != 0 {
            return None;
        }
        resto -= resto / 2;
    }
    Some(resto)
}

/// Corta cada um dos `bolos` em `criancas` pedaços iguais, distribui os pedaços em rodízio e devolve a parte de uma
/// criança, como fração de um bolo.
fn repartir(bolos: i64, criancas: i64) -> Fr {
    let da_primeira = (0..bolos * criancas)
        .filter(|pedaco| pedaco % criancas == 0)
        .count() as i64;
    Fr::novo(da_primeira, criancas)
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-divide-pelo-numerador`: usa o método do caminho inverso (`q ÷ n × d`) numa fração de quantidade.
fn divide_pelo_numerador(q: i64, n: i64, d: i64) -> Fr {
    metodo_inverso(q, n, d)
}

/// `e-pega-o-resto`: o que sobra, `q − resposta certa`.
fn pega_o_resto(q: i64, certa: i64) -> Fr {
    Fr::de(q) - Fr::de(certa)
}

/// `e-inverso-multiplica`: no caminho inverso, aplica a fração ao número dado (o método da fração de quantidade).
fn inverso_multiplica(parte: i64, n: i64, d: i64) -> Fr {
    metodo(parte, n, d)
}

/// `e-fracao-do-todo`: na fração de fração, aplica a segunda fração ao todo.
fn fracao_do_todo(q: i64, segunda: (i64, i64)) -> i64 {
    exata(q, segunda.0, segunda.1)
}

// Os dados dos problemas (quantidade, numerador, denominador), na ordem da aula.
/// A âncora: 24 lápis, três oitavos vermelhos.
const ANCORA: (i64, i64, i64) = (24, 3, 8);
/// O caminho inverso da exposição: 10 lápis são dois quintos da caixa.
const INVERSO: (i64, i64, i64) = (10, 2, 5);
/// O segundo exemplo: dois terços dos 9 vermelhos.
const EXEMPLO_2: (i64, i64) = (2, 3);
/// O álbum da exploração: 40 figurinhas, três quintos coladas.
const ALBUM: (i64, i64, i64) = (40, 3, 5);
/// O outro álbum: 24 coladas são três quartos dele.
const OUTRO_ALBUM: (i64, i64, i64) = (24, 3, 4);

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-um-terco-de-25`: nenhum número de balas inteiras serve.
    UmTercoDe25,
    /// `v-regra`: a fração de uma quantidade como fórmula.
    Regra,
}
use Especifico::{Regra, UmTercoDe25};

/// A fração `n/d` de `q`: contagem contra o método, com os erros dados.
fn da_quantidade(q: i64, n: i64, d: i64, erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    exato(Fr::de(exata(q, n, d)), metodo(q, n, d), erros)
}

/// O todo de que `parte` é `n/d`: varredura contra o método inverso, com os erros dados.
fn do_todo(parte: i64, n: i64, d: i64, erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    exato(
        Fr::de(todo_de(parte, n, d)),
        metodo_inverso(parte, n, d),
        erros,
    )
}

/// As cinco alternativas de `v-um-terco-de-25`, na ordem do JSON: o número que dizem (`None`: "Nenhum") e o erro.
const UM_TERCO_DE_25: [ItemSemSolucao; 5] = [
    ("75", Some(75), Some("e-divide-pelo-numerador")),
    ("8", Some(8), None),
    (
        "Nenhum número: 25 não se divide em 3 grupos iguais",
        None,
        None,
    ),
    ("22", Some(22), None),
    ("9", Some(9), None),
];
/// O todo e o denominador de `v-um-terco-de-25`.
const BALAS: (i64, i64) = (25, 3);

/// `v-regra`: cada alternativa como função de (Q, N, D).
type Formula = fn(i64, i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    (
        "Q ÷ N × D",
        |q, n, d| Fr::de(q) / Fr::de(n) * Fr::de(d),
        Some("e-divide-pelo-numerador"),
    ),
    ("Q × N − D", |q, n, d| Fr::de(q * n - d), None),
    (
        "Q − N ÷ D",
        |q, n, d| Fr::de(q) - Fr::de(n) / Fr::de(d),
        None,
    ),
    ("Q ÷ D × N", |q, n, d| metodo(q, n, d), None),
    (
        "Q ÷ D + N",
        |q, n, d| Fr::de(q) / Fr::de(d) + Fr::de(n),
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (lapis, vermelhos, oitavos) = ANCORA;
    let por_parte = exata(lapis, 1, oitavos);
    let (figurinhas, coladas, quintos) = ALBUM;
    let coladas_de_40 = exata(figurinhas, coladas, quintos);
    let faltam = exata(figurinhas, quintos - coladas, quintos);
    let (so_coladas, tres, quartos) = OUTRO_ALBUM;
    // `p-esporte`: dois quintos de 600 fazem esporte e, desses, três quartos jogam futebol.
    let esporte = exata(600, 2, 5);
    let futebol = exata(esporte, 3, 4);
    // `v-fracao-de-fracao`: três quartos de 48 e, desses, dois terços.
    let chocolate = exata(48, 3, 4);
    // `s-sobra`: o gasto e o que sobra.
    let sobra = exata(32, 5, 8);
    vec![
        // Revisão: as peças da exposição.
        (
            "r-24-por-8",
            vec!["24 ÷ 8"],
            Conta {
                valor: de(lapis) / de(oitavos),
                metodo: de(por_parte),
            },
        ),
        (
            "r-24-vezes-3",
            vec!["24 × 3"],
            Conta {
                valor: de(lapis) * de(vermelhos),
                metodo: (0..vermelhos).map(|_| de(lapis)).fold(de(0), |a, b| a + b),
            },
        ),
        (
            "r-5-vezes-3",
            vec!["5 × 3"],
            Conta {
                valor: de(oitavos - vermelhos) * de(vermelhos),
                metodo: (0..oitavos - vermelhos)
                    .map(|_| de(vermelhos))
                    .fold(de(0), |a, b| a + b),
            },
        ),
        // Exploração: um álbum de 40 figurinhas, três quintos coladas.
        (
            "ex-um-quinto",
            vec!["40 figurinhas", "três quintos", "um quinto do álbum"],
            da_quantidade(figurinhas, 1, quintos, &[]),
        ),
        (
            "ex-coladas",
            vec!["40 figurinhas", "três quintos", "estão coladas"],
            da_quantidade(
                figurinhas,
                coladas,
                quintos,
                &[("e-pega-o-resto", pega_o_resto(figurinhas, coladas_de_40))],
            ),
        ),
        (
            "ex-faltam",
            vec!["40 figurinhas", "três quintos", "faltam colar"],
            exato(
                de(faltam),
                de(figurinhas) - metodo(figurinhas, coladas, quintos),
                &[("e-pega-o-resto", pega_o_resto(figurinhas, faltam))],
            ),
        ),
        (
            "ex-todo",
            vec!["Noutro álbum", "24 figurinhas coladas", "três quartos"],
            do_todo(
                so_coladas,
                tres,
                quartos,
                &[(
                    "e-inverso-multiplica",
                    inverso_multiplica(so_coladas, tres, quartos),
                )],
            ),
        ),
        // Variação.
        (
            "v-dois-tercos",
            vec!["dois terços", "30"],
            da_quantidade(
                30,
                2,
                3,
                &[("e-divide-pelo-numerador", divide_pelo_numerador(30, 2, 3))],
            ),
        ),
        (
            "v-fracao-de-fracao",
            vec!["48 bombons", "Três quartos", "dois terços"],
            exato(
                de(exata(chocolate, 2, 3)),
                de(48) * Fr::novo(3, 4) * Fr::novo(2, 3),
                &[("e-fracao-do-todo", de(fracao_do_todo(48, (2, 3))))],
            ),
        ),
        (
            "v-um-terco-de-25",
            vec!["25 balas", "um terço"],
            Proprio(UmTercoDe25),
        ),
        (
            "v-um-de-doze",
            vec!["um doze avos", "12 ovos"],
            da_quantidade(12, 1, 12, &[]),
        ),
        (
            "v-todo",
            vec!["30 alunos", "cinco sextos"],
            do_todo(
                30,
                5,
                6,
                &[("e-inverso-multiplica", inverso_multiplica(30, 5, 6))],
            ),
        ),
        (
            "v-regra",
            vec!["numerador N", "denominador D", "Q"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-tres-quartos",
            vec!["três quartos", "36"],
            da_quantidade(
                36,
                3,
                4,
                &[("e-divide-pelo-numerador", divide_pelo_numerador(36, 3, 4))],
            ),
        ),
        // Saída.
        (
            "s-dois-quintos",
            vec!["dois quintos", "30"],
            da_quantidade(
                30,
                2,
                5,
                &[("e-divide-pelo-numerador", divide_pelo_numerador(30, 2, 5))],
            ),
        ),
        (
            "s-sobra",
            vec!["32 reais", "três oitavos"],
            exato(
                de(sobra),
                de(32) - metodo(32, 3, 8),
                &[("e-pega-o-resto", pega_o_resto(32, sobra))],
            ),
        ),
        (
            "s-todo",
            vec!["14 páginas", "dois sétimos"],
            do_todo(
                14,
                2,
                7,
                &[("e-inverso-multiplica", inverso_multiplica(14, 2, 7))],
            ),
        ),
        // Prática.
        (
            "p-chocolate",
            vec!["metade", "Sobraram 4 quadradinhos"],
            exato(
                de(so_um(
                    (1..=999).filter(|t| metades(*t, 3) == Some(4)).collect(),
                )),
                de(4) * de(2) * de(2) * de(2),
                &[],
            ),
        ),
        (
            "p-esporte",
            vec!["600 alunos", "dois quintos", "três quartos"],
            exato(
                de(esporte - futebol),
                de(600) * Fr::novo(2, 5) * Fr::novo(1, 4),
                &[],
            ),
        ),
        (
            "p-bolos",
            vec!["5 bolos", "3 crianças"],
            exato(repartir(5, 3), de(5) / de(3), &[]),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        UmTercoDe25 => erros_dos_itens_sem_solucao(&UM_TERCO_DE_25),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// A contagem um a um confere com a conta, e os auxiliares (`todo_de`, `metades`, `repartir`) fazem o que dizem.
fn confere_a_contagem() {
    // A distribuição um a um dá o mesmo que `q ÷ d × n` quando a divisão é exata, e `None` quando não é.
    for d in 2..=12 {
        for n in 1..d {
            for q in 1..=120 {
                let esperado = (q % d == 0).then(|| metodo(q, n, d).inteiro());
                assert_eq!(fracao_de(q, n, d), esperado, "{n}/{d} de {q}");
            }
        }
    }
    // `todo_de` desfaz `fracao_de`; a barra comida metade a metade; os bolos repartidos dão `bolos ÷ crianças`.
    assert_eq!(todo_de(24, 3, 4), 32);
    assert_eq!(metades(32, 3), Some(4));
    assert_eq!(metades(30, 3), None);
    for (bolos, criancas) in [(5, 3), (7, 4), (4, 4), (1, 6)] {
        assert_eq!(repartir(bolos, criancas), Fr::novo(bolos, criancas));
    }
}

#[test]
fn gabaritos_recalculados() {
    confere_a_contagem();
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        UmTercoDe25 => {
            let (balas, grupos) = BALAS;
            // A busca não acha número de balas inteiras para um terço de 25.
            let existe = (0..=balas).any(|k| fracao_de(balas, 1, grupos) == Some(k));
            // As alternativas que dizem número vêm do todo e do denominador: o arredondamento para baixo e para cima,
            // o todo menos o denominador e a regra do erro.
            let dizem: Vec<i64> = UM_TERCO_DE_25.iter().filter_map(|(_, n, _)| *n).collect();
            assert_eq!(
                dizem,
                [
                    divide_pelo_numerador(balas, 1, grupos).inteiro(),
                    balas / grupos,
                    balas - grupos,
                    balas / grupos + 1,
                ]
            );
            confere_sem_solucao(p, &UM_TERCO_DE_25, existe, |k| k * grupos == balas);
            confere_explicacao(
                valida.aula(),
                "v-um-terco-de-25",
                format!("{balas} ÷ {grupos} não é exato"),
            );
        }
        Regra => {
            // Para d de 2 a 12, n de 1 a d − 1 e q múltiplo de d até 120: só a fórmula certa acerta todas.
            confere_formulas(p, &REGRA, |f| {
                (2..=12).all(|d| {
                    (1..d).all(|n| {
                        (1..=120 / d).all(|k| f(k * d, n, d) == Fr::de(exata(k * d, n, d)))
                    })
                })
            });
        }
    });
}

/// Cada alternativa errada de texto de `v-regra` é exatamente o resultado do jeito errado de fazer a conta.
fn confere_os_erros_de_texto() {
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        assert_eq!(
            erro.expect("tem erro"),
            "e-divide-pelo-numerador",
            "`{texto}`"
        );
        for (q, n, d) in [(24, 3, 8), (120, 11, 12), (6, 1, 2)] {
            assert_eq!(f(q, n, d), divide_pelo_numerador(q, n, d), "`{texto}`");
        }
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 12);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: três oitavos de 24, por três jeitos.
    let (q, n, d) = ANCORA;
    let por_parte = exata(q, 1, d);
    let vermelhos = exata(q, n, d);
    let vezes_numerador = (Fr::de(q) * Fr::de(n)).inteiro();
    let outros = d - n;
    let outros_lapis = exata(q, outros, d);
    let errada = divide_pelo_numerador(q, n, d).inteiro();
    assert_eq!(vermelhos, por_parte * n);
    assert_eq!(vezes_numerador / d, vermelhos);
    assert_eq!(q - outros_lapis, vermelhos);
    assert!(errada > q, "a conta errada passa da caixa inteira");
    // Caminho inverso: 10 lápis são dois quintos da caixa.
    let (parte, np, dp) = INVERSO;
    let um_quinto = parte / np;
    let caixa = todo_de(parte, np, dp);
    assert_eq!(um_quinto * dp, caixa);
    // Segundo exemplo: dois terços dos 9 vermelhos são 6, que é um quarto dos 24.
    let (n2, d2) = EXEMPLO_2;
    let apontados = exata(vermelhos, n2, d2);
    assert_eq!(exata(q, 1, 4), apontados);

    let esperadas = [
        format!("{q} ÷ {d} = {por_parte}"),
        format!("{por_parte} × {n} = {vermelhos}"),
        format!("{q} × {n} = {vezes_numerador}"),
        format!("{vezes_numerador} ÷ {d} = {vermelhos}"),
        format!("{outros} × {por_parte} = {outros_lapis}"),
        format!("{q} − {outros_lapis} = {vermelhos}"),
        format!("{q} ÷ {n} × {d} daria {errada}"),
        format!("{parte} ÷ {np} = {um_quinto}"),
        format!("{dp} × {um_quinto} = {caixa}"),
        format!("{vermelhos} ÷ {d2} × {n2} = {apontados}"),
        format!("{q} ÷ 4 = {apontados}"),
        // As frações faladas, por extenso (decisão 3 do plano).
        por_extenso(Fr::novo(n, d)),
        por_extenso(Fr::novo(outros, d)),
        por_extenso(Fr::novo(np, dp)),
        por_extenso(Fr::novo(n2, d2)),
        // Os termos são definidos antes de serem usados nas perguntas.
        "é o denominador".to_string(),
        "é o numerador".to_string(),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "caixa de lápis");

    // Quadro.
    confere_quadro(aula, "q-ancora-1", &format!("{q} lápis; {n}/{d} vermelhos"));
    confere_quadro(aula, "q-ancora-2", &vermelhos.to_string());
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{parte} = {np}/{dp} → {parte} ÷ {np} = {um_quinto}; {um_quinto} × {dp} = {caixa}"
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{n2}/{d2} de {vermelhos} = {apontados} = 1/4 de {q}"),
    );
    confere_quadro(
        aula,
        "q-barras",
        &format!("{q} ÷ {d} = {por_parte}; {por_parte} × {n} = {vermelhos}"),
    );
    confere_quadro(
        aula,
        "q-direta",
        &format!("{q} × {n} = {vezes_numerador}; {vezes_numerador} ÷ {d} = {vermelhos}"),
    );
    confere_quadro(
        aula,
        "q-resto",
        &format!("{outros} × {por_parte} = {outros_lapis}; {q} − {outros_lapis} = {vermelhos}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{q} ÷ {n} × {d} = {errada}: não"),
    );
    // Variações: 25 balas não se dividem em 3 grupos; dois terços de três quartos de 48.
    let (balas, grupos) = BALAS;
    confere_quadro(aula, "q-var-25", &format!("{balas} ÷ {grupos} não é exato"));
    confere_quadro(aula, "q-var-fracao", "2/3 de 3/4 de 48");
    confere_quadro(aula, "q-sint-1", "Q ÷ denominador × numerador");
    confere_quadro(aula, "q-sint-2", "÷ numerador × denominador");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-dois-tercos",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fracao-de-fracao",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-terco-de-25",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-de-doze",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-todo",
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
            ("p-chocolate", "ref-obmep-2025-n1-q6"),
            ("p-esporte", "ref-obmep-2023-n1-q16"),
            ("p-bolos", "ref-opm-2024-q5"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2023 Q16 (só a estrutura): um quarto da população e, dos que não têm a outra propriedade, dois terços: um
    // quarto vezes (1 − um terço) dá 1/6, e numa cidade de 120 pessoas a contagem em duas etapas dá 120 × 1/6.
    let fracao = Fr::novo(1, 4) * (Fr::de(1) - Fr::novo(1, 3));
    assert_eq!(fracao, Fr::novo(1, 6));
    let pessoas = 120;
    let em_duas_etapas = exata(exata(pessoas, 1, 4), 2, 3);
    assert_eq!(em_duas_etapas, 20);
    assert_eq!(Fr::de(pessoas) * fracao, Fr::de(em_duas_etapas));
    // OPM 2024 Q5: 7 bolinhos para 4 pessoas dão 7/4 para cada, e os pedaços 7/12 e 5/12 do exemplo somam 1.
    assert_eq!(repartir(7, 4), Fr::novo(7, 4));
    assert_eq!(Fr::novo(7, 12) + Fr::novo(5, 12), Fr::de(1));
}
