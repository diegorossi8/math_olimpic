//! `aulas/idades.json`: a diferença entre duas idades não muda com o tempo; "N vezes a idade" no futuro e no passado, a
//! soma de idades e um dobro que nunca volta. A força bruta **soma 1 ano às idades, um ano de cada vez** (`anos_ate`,
//! `anos_atras`) e varre idades e anos de nascimento (`nascimentos`, `cadastro`); o método da aula é a diferença
//! repartida em partes (`diferença ÷ (N − 1)`). Cada erro previsto é uma função que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{contando_ate, existe};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "idades";

/// Até quantos anos a força bruta olha (para a frente e, nos nascimentos, para trás).
const ATE_ANOS: i64 = 120;

/// O dobro, o triplo e o quádruplo: 2, 3 e 4 vezes.
const DOBRO: i64 = 2;
const TRIPLO: i64 = 3;
const QUADRUPLO: i64 = 4;

/// Duas idades de hoje: (a mais velha, a mais nova).
type Par = (i64, i64);

const MAE_E_FILHO: Par = (36, 8); // âncora
const AVO_E_NETA: Par = (68, 8); // exploração
const PAI_E_FILHA: Par = (40, 10); // v-padrao
const LIA_E_IRMAO: Par = (11, 6); // v-nunca
const PAI_E_FILHO: Par = (44, 12); // sv-dobro
const TIA_E_SOBRINHO: Par = (51, 9); // s-futuro
const MAE_E_FILHA: Par = (38, 10); // s-passado
const MAE_E_FILHO_DE_12: Par = (36, 12); // s-vezes

/// A mãe tinha 30 anos quando o filho nasceu (`v-ao-nascer`): a diferença desde o nascimento.
const IDADE_AO_NASCER: i64 = 30;
/// `v-inversao`: a mãe é 27 anos mais velha e, daqui a 5 anos, terá o dobro.
const DIFERENCA_DA_INVERSAO: i64 = 27;
const ANOS_DA_INVERSAO: i64 = 5;
/// O passado da âncora: a mãe tinha 8 vezes a idade do filho; o do avô: 13 vezes.
const OITO_VEZES: i64 = 8;
const TREZE_VEZES: i64 = 13;
/// Somas de idades: os dois irmãos do segundo exemplo, o avô e a neta (5 anos), os três irmãos (4 anos).
const SOMA_DOS_IRMAOS: i64 = 20;
const ANOS_DO_EXEMPLO: i64 = 5;
const ANOS_DA_EXPLORACAO: i64 = 15;
const SOMA_DOS_TRES: i64 = 30;
const ANOS_DOS_TRES: i64 = 4;
/// `s-vezes`: daqui a 12 anos.
const ANOS_DE_S_VEZES: i64 = 12;
/// `p-nascimento`: ano da conta, vezes, soma dos anos de nascimento e o ano da pergunta.
const ANO_DA_CONTA: i64 = 2020;
const ANO_DA_PERGUNTA: i64 = 2026;
const SOMA_DOS_NASCIMENTOS: i64 = 4000;
/// `p-cadastro`: o ano do sistema e a idade que ele mostrou.
const ANO_DO_SISTEMA: i64 = 2026;
const IDADE_MOSTRADA: i64 = 5;
/// `p-soma-idades`: os dois pais somam 80, e os três filhos, 20.
const SOMA_DOS_PAIS: i64 = 80;
const SOMA_DOS_FILHOS: i64 = 20;
const PAIS: i64 = 2;
/// `ex-soma`: o segundo exemplo, com dois irmãos.
const IRMAOS: i64 = 2;
const FILHOS: i64 = 3;

// ---------------------------------------------------------------------------------------------------------------
// Contas (a força bruta: um ano de cada vez)
// ---------------------------------------------------------------------------------------------------------------

/// Daqui a quantos anos a idade `a` é `n` vezes a idade `b`: os dois ganham 1 ano de cada vez, de 0 a 120 anos.
/// `None` se isso não acontece daqui para a frente. Pânico se acontecesse duas vezes (não acontece com `a > b`).
fn anos_ate(a: i64, b: i64, n: i64) -> Option<i64> {
    let (mut x, mut y) = (a, b);
    let mut achados = Vec::new();
    for t in 0..=ATE_ANOS {
        if x == n * y {
            achados.push(t);
        }
        x += 1;
        y += 1;
    }
    assert!(achados.len() <= 1, "anos_ate({a}, {b}, {n}) = {achados:?}");
    achados.first().copied()
}

/// Há quantos anos a idade `a` era `n` vezes a idade `b`: os dois perdem 1 ano de cada vez, de 0 até `b` anos atrás.
fn anos_atras(a: i64, b: i64, n: i64) -> Option<i64> {
    let (mut x, mut y) = (a, b);
    let mut achados = Vec::new();
    for t in 0..=b {
        if x == n * y {
            achados.push(t);
        }
        x -= 1;
        y -= 1;
    }
    assert!(
        achados.len() <= 1,
        "anos_atras({a}, {b}, {n}) = {achados:?}"
    );
    achados.first().copied()
}

/// A diferença entre as idades daqui a `anos` anos: os dois ganham 1 ano de cada vez.
fn diferenca_daqui_a(par: Par, anos: i64) -> i64 {
    let (mut a, mut b) = par;
    for _ in 0..anos {
        a += 1;
        b += 1;
    }
    a - b
}

/// A única diferença que as idades têm em todo t de 0 a 120: ela não muda.
fn diferenca_constante(par: Par) -> i64 {
    let mut todas: Vec<i64> = (0..=ATE_ANOS).map(|t| diferenca_daqui_a(par, t)).collect();
    todas.dedup();
    so_um(todas)
}

/// A soma das `idades` daqui a `anos` anos: cada pessoa ganha 1 ano de cada vez.
fn soma_daqui_a(idades: &[i64], anos: i64) -> i64 {
    let mut idades = idades.to_vec();
    for _ in 0..anos {
        idades.iter_mut().for_each(|i| *i += 1);
    }
    idades.iter().sum()
}

/// As idades (menor, maior) de duas pessoas num `ano` em que a maior é `vezes` × a menor e os dois anos de nascimento
/// somam `soma_dos_anos`: varre a menor idade de 0 a 120 (e a idade é o ano menos o ano de nascimento).
fn nascimentos(ano: i64, vezes: i64, soma_dos_anos: i64) -> (i64, i64) {
    let achados: Vec<(i64, i64)> = (0..=ATE_ANOS)
        .map(|m| (m, vezes * m))
        .filter(|(m, maior)| (ano - m) + (ano - maior) == soma_dos_anos)
        .collect();
    so_um(achados)
}

/// O ano com os dois últimos algarismos trocados de lugar (2012 vira 2021).
fn troca_dos_dois_ultimos(ano: i64) -> i64 {
    let mut d = algarismos(ano);
    let n = d.len();
    d.swap(n - 2, n - 1);
    numero_de(&d)
}

/// A idade certa de quem nasceu num ano `y` de 1900 a `ano` tal que, lido com os dois últimos algarismos trocados, o
/// sistema calculou `mostrada` (idade = `ano` − ano de nascimento).
fn cadastro(ano: i64, mostrada: i64) -> i64 {
    let achados: Vec<i64> = (1900..=ano)
        .filter(|y| ano - troca_dos_dois_ultimos(*y) == mostrada)
        .collect();
    ano - so_um(achados)
}

/// A idade da mais nova de um par com a diferença `dif`, quando a mais velha tem `n` vezes a idade dela: varre as
/// idades de 0 a 120.
fn idade_da_mais_nova(dif: i64, n: i64) -> i64 {
    so_um(
        (0..=ATE_ANOS)
            .filter(|s| s + dif == n * s)
            .collect::<Vec<_>>(),
    )
}

// O método da aula: a diferença vale N − 1 partes, e uma parte é a idade da mais nova naquele dia.

fn diferenca(par: Par) -> i64 {
    par.0 - par.1
}

/// Quanto vale uma parte: `dif ÷ (n − 1)`.
fn uma_parte(par: Par, n: i64) -> Fr {
    Fr::novo(diferenca(par), n - 1)
}

/// Daqui a quantos anos (método): a parte menos a idade de hoje da mais nova.
fn metodo_futuro(par: Par, n: i64) -> Fr {
    uma_parte(par, n) - Fr::de(par.1)
}

/// Há quantos anos (método): a idade de hoje da mais nova menos a parte.
fn metodo_passado(par: Par, n: i64) -> Fr {
    Fr::de(par.1) - uma_parte(par, n)
}

// As regras de origem dos erros (os números de distrator saem daqui, nunca copiados do JSON).

/// `e-soma-so-a-um`, no futuro: passa o tempo só para a pessoa mais nova (`a ÷ n − b`): ela ganha os anos, e a mais
/// velha continua com a idade de hoje.
fn so_ao_mais_novo(par: Par, n: i64) -> Fr {
    Fr::de(par.0) / Fr::de(n) - Fr::de(par.1)
}

/// `e-soma-so-a-um`, na pergunta de problema sem solução: passa o tempo só para a pessoa mais velha, e ela tem de
/// chegar a `n` vezes a idade de hoje da mais nova (`n × b − a`).
fn so_ao_mais_velho(par: Par, n: i64) -> i64 {
    n * par.1 - par.0
}

/// `e-soma-so-a-um`, na pergunta da diferença: só a pessoa mais velha ganha os anos.
fn diferenca_so_do_mais_velho(par: Par, anos: i64) -> i64 {
    (par.0 + anos) - par.1
}

/// `e-partes-erradas`: reparte a diferença em `partes` partes iguais (o certo é `n − 1`; o erro é contar `n` ou `n + 1`).
fn reparte_em(dif: i64, partes: i64) -> Fr {
    Fr::novo(dif, partes)
}

/// `e-partes-erradas` em "daqui a quantos anos" (`futuro`) ou "há quantos anos": conta `n` partes na diferença, acha a
/// idade da mais nova assim e a compara com a de hoje.
fn partes_erradas(par: Par, n: i64, futuro: bool) -> Fr {
    let nova = reparte_em(diferenca(par), n);
    if futuro {
        nova - Fr::de(par.1)
    } else {
        Fr::de(par.1) - nova
    }
}

/// `e-soma-uma-vez`: soma os anos uma vez só numa soma de idades.
fn soma_uma_vez(soma: i64, anos: i64) -> i64 {
    soma + anos
}

/// `e-razao-fixa`: acha que o número de vezes de hoje não muda.
fn razao_de_hoje(par: Par) -> Fr {
    Fr::novo(par.0, par.1)
}

// ---------------------------------------------------------------------------------------------------------------
// Os casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-nunca`: o dobro já aconteceu e não volta (problema sem solução).
    Nunca,
    /// `v-regra`: a conta da idade da mais nova em letras.
    Regra,
}
use Especifico::{Nunca, Regra};

/// `v-nunca`: as alternativas na ordem do JSON, com o número que dizem (`None`: "Nenhum...") e o erro que representam.
const ALTERNATIVAS_NUNCA: [ItemSemSolucao; 5] = [
    ("5", Some(5), None),
    ("Nenhum: isso aconteceu há 1 ano e não volta", None, None),
    ("1", Some(1), Some("e-soma-so-a-um")),
    ("7", Some(7), None),
    ("3", Some(3), None),
];

/// `v-regra`: cada alternativa como função de (D, N), na ordem do JSON.
type Formula = fn(i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    ("D ÷ N", |d, n| Fr::novo(d, n), Some("e-partes-erradas")),
    ("D × N", |d, n| Fr::de(d * n), None),
    ("D ÷ (N − 1)", |d, n| Fr::novo(d, n - 1), None),
    (
        "D ÷ (N + 1)",
        |d, n| Fr::novo(d, n + 1),
        Some("e-partes-erradas"),
    ),
    ("D − N", |d, n| Fr::de(d - n), None),
];

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let uma_parte_da_ancora = uma_parte(MAE_E_FILHO, TRIPLO);
    vec![
        // Revisão: as peças da âncora (36 − 8, a metade e 14 × 3).
        (
            "r-36-menos-8",
            vec!["36", "8"],
            Conta {
                valor: Fr::de(MAE_E_FILHO.0 - MAE_E_FILHO.1),
                // Contando de 8 até 36.
                metodo: Fr::de(contando_ate(MAE_E_FILHO.1, MAE_E_FILHO.0)),
            },
        ),
        (
            "r-28-por-2",
            vec!["28"],
            Conta {
                valor: Fr::de(
                    (1..=diferenca(MAE_E_FILHO))
                        .find(|h| (TRIPLO - 1) * h == diferenca(MAE_E_FILHO))
                        .expect("metade"),
                ),
                metodo: uma_parte_da_ancora,
            },
        ),
        (
            "r-14-vezes-3",
            vec!["14"],
            Conta {
                valor: uma_parte_da_ancora * Fr::de(TRIPLO),
                metodo: uma_parte_da_ancora + uma_parte_da_ancora + uma_parte_da_ancora,
            },
        ),
        // Exploração: o avô de 68 anos e a neta de 8.
        (
            "ex-diferenca",
            vec!["68", "8", "15"],
            Num {
                valor: Fr::de(diferenca_constante(AVO_E_NETA)),
                metodo: Fr::de(diferenca(AVO_E_NETA)),
                erros: vec![(
                    "e-soma-so-a-um",
                    Fr::de(diferenca_so_do_mais_velho(AVO_E_NETA, ANOS_DA_EXPLORACAO)),
                )],
            },
        ),
        (
            "ex-quadruplo",
            vec!["68", "8", "quádruplo"],
            Num {
                valor: existe(anos_ate(AVO_E_NETA.0, AVO_E_NETA.1, QUADRUPLO)),
                metodo: metodo_futuro(AVO_E_NETA, QUADRUPLO),
                erros: vec![
                    ("e-soma-so-a-um", so_ao_mais_novo(AVO_E_NETA, QUADRUPLO)),
                    (
                        "e-partes-erradas",
                        partes_erradas(AVO_E_NETA, QUADRUPLO, true),
                    ),
                ],
            },
        ),
        (
            "ex-13-vezes",
            vec!["68", "8", "13 vezes"],
            Num {
                valor: existe(anos_atras(AVO_E_NETA.0, AVO_E_NETA.1, TREZE_VEZES)),
                metodo: metodo_passado(AVO_E_NETA, TREZE_VEZES),
                erros: vec![],
            },
        ),
        (
            "ex-soma",
            vec!["68", "8", "5 anos"],
            Num {
                valor: Fr::de(soma_daqui_a(&[AVO_E_NETA.0, AVO_E_NETA.1], ANOS_DO_EXEMPLO)),
                metodo: Fr::de(AVO_E_NETA.0 + AVO_E_NETA.1 + 2 * ANOS_DO_EXEMPLO),
                erros: vec![(
                    "e-soma-uma-vez",
                    Fr::de(soma_uma_vez(AVO_E_NETA.0 + AVO_E_NETA.1, ANOS_DO_EXEMPLO)),
                )],
            },
        ),
        // Variação.
        (
            "v-padrao",
            vec!["40", "10", "dobro"],
            Num {
                valor: existe(anos_ate(PAI_E_FILHA.0, PAI_E_FILHA.1, DOBRO)),
                metodo: metodo_futuro(PAI_E_FILHA, DOBRO),
                erros: vec![
                    ("e-soma-so-a-um", so_ao_mais_novo(PAI_E_FILHA, DOBRO)),
                    ("e-partes-erradas", partes_erradas(PAI_E_FILHA, DOBRO, true)),
                ],
            },
        ),
        (
            "v-tres-irmaos",
            vec!["30", "4 anos"],
            Num {
                // Para toda tripla de idades de 0 a 30 que soma 30, a soma daqui a 4 anos é a mesma.
                valor: Fr::de(so_um({
                    let mut somas: Vec<i64> = tuplas(&[31; 3])
                        .iter()
                        .map(|t| t.iter().map(|i| *i as i64).collect::<Vec<_>>())
                        .filter(|idades| idades.iter().sum::<i64>() == SOMA_DOS_TRES)
                        .map(|idades| soma_daqui_a(&idades, ANOS_DOS_TRES))
                        .collect();
                    somas.sort_unstable();
                    somas.dedup();
                    somas
                })),
                metodo: Fr::de(SOMA_DOS_TRES + 3 * ANOS_DOS_TRES),
                erros: vec![(
                    "e-soma-uma-vez",
                    Fr::de(soma_uma_vez(SOMA_DOS_TRES, ANOS_DOS_TRES)),
                )],
            },
        ),
        ("v-nunca", vec!["11", "6", "dobro"], Proprio(Nunca)),
        (
            "v-ao-nascer",
            vec!["30", "quádruplo"],
            Num {
                // O filho tem s anos, e a mãe, s + 30: quádruplo hoje.
                valor: Fr::de(idade_da_mais_nova(IDADE_AO_NASCER, QUADRUPLO)),
                metodo: uma_parte((IDADE_AO_NASCER, 0), QUADRUPLO),
                erros: vec![(
                    "e-partes-erradas",
                    partes_erradas((IDADE_AO_NASCER, 0), QUADRUPLO, true),
                )],
            },
        ),
        (
            "v-inversao",
            vec!["27", "5 anos", "dobro"],
            Num {
                // As idades s de hoje com a diferença 27: daqui a 5 anos, a mãe tem o dobro.
                valor: Fr::de(so_um(
                    (0..=ATE_ANOS)
                        .filter(|s| {
                            anos_ate(s + DIFERENCA_DA_INVERSAO, *s, DOBRO) == Some(ANOS_DA_INVERSAO)
                        })
                        .collect(),
                )),
                // Daqui a 5 anos o filho tem uma parte (a diferença); hoje, 5 anos a menos.
                metodo: uma_parte((DIFERENCA_DA_INVERSAO, 0), DOBRO) - Fr::de(ANOS_DA_INVERSAO),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["D", "N"], Proprio(Regra)),
        // Síntese.
        (
            "sv-dobro",
            vec!["44", "12", "dobro"],
            Num {
                valor: existe(anos_ate(PAI_E_FILHO.0, PAI_E_FILHO.1, DOBRO)),
                metodo: metodo_futuro(PAI_E_FILHO, DOBRO),
                erros: vec![("e-soma-so-a-um", so_ao_mais_novo(PAI_E_FILHO, DOBRO))],
            },
        ),
        // Saída.
        (
            "s-futuro",
            vec!["51", "9", "triplo"],
            Num {
                valor: existe(anos_ate(TIA_E_SOBRINHO.0, TIA_E_SOBRINHO.1, TRIPLO)),
                metodo: metodo_futuro(TIA_E_SOBRINHO, TRIPLO),
                erros: vec![
                    ("e-soma-so-a-um", so_ao_mais_novo(TIA_E_SOBRINHO, TRIPLO)),
                    (
                        "e-partes-erradas",
                        partes_erradas(TIA_E_SOBRINHO, TRIPLO, true),
                    ),
                ],
            },
        ),
        (
            "s-passado",
            vec!["38", "10", "8 vezes"],
            Num {
                valor: existe(anos_atras(MAE_E_FILHA.0, MAE_E_FILHA.1, OITO_VEZES)),
                metodo: metodo_passado(MAE_E_FILHA, OITO_VEZES),
                erros: vec![(
                    "e-partes-erradas",
                    partes_erradas(MAE_E_FILHA, OITO_VEZES, false),
                )],
            },
        ),
        (
            "s-vezes",
            vec!["36", "12", "12 anos"],
            Num {
                // Os k de 1 a 99 com (36 + 12) = k × (12 + 12).
                valor: Fr::de(so_um(
                    (1..100)
                        .filter(|k| {
                            MAE_E_FILHO_DE_12.0 + ANOS_DE_S_VEZES
                                == k * (MAE_E_FILHO_DE_12.1 + ANOS_DE_S_VEZES)
                        })
                        .collect(),
                )),
                metodo: Fr::novo(
                    MAE_E_FILHO_DE_12.0 + ANOS_DE_S_VEZES,
                    MAE_E_FILHO_DE_12.1 + ANOS_DE_S_VEZES,
                ),
                erros: vec![("e-razao-fixa", razao_de_hoje(MAE_E_FILHO_DE_12))],
            },
        ),
        // Prática.
        (
            "p-nascimento",
            vec!["2020", "4000", "2026", "quádruplo"],
            Num {
                valor: Fr::de(idade_do_pai_na_pergunta()),
                metodo: Fr::de(
                    QUADRUPLO * (2 * ANO_DA_CONTA - SOMA_DOS_NASCIMENTOS) / (QUADRUPLO + 1)
                        + (ANO_DA_PERGUNTA - ANO_DA_CONTA),
                ),
                erros: vec![],
            },
        ),
        (
            "p-cadastro",
            vec!["2026", "5 anos"],
            Num {
                valor: Fr::de(cadastro(ANO_DO_SISTEMA, IDADE_MOSTRADA)),
                metodo: Fr::de(
                    ANO_DO_SISTEMA - troca_dos_dois_ultimos(ANO_DO_SISTEMA - IDADE_MOSTRADA),
                ),
                erros: vec![],
            },
        ),
        (
            "p-soma-idades",
            vec!["80", "20", "dobro"],
            Num {
                // Os t de 0 a 120 em que a soma dos pais é o dobro da soma dos filhos.
                valor: Fr::de(so_um(
                    (0..=ATE_ANOS)
                        .filter(|t| {
                            SOMA_DOS_PAIS + PAIS * t == DOBRO * (SOMA_DOS_FILHOS + FILHOS * t)
                        })
                        .collect(),
                )),
                // A folga de hoje cai (DOBRO × FILHOS − PAIS) por ano.
                metodo: Fr::novo(
                    SOMA_DOS_PAIS - DOBRO * SOMA_DOS_FILHOS,
                    DOBRO * FILHOS - PAIS,
                ),
                erros: vec![],
            },
        ),
    ]
}

/// `p-nascimento`: a idade do pai em 2026, a partir das idades de 2020 (`nascimentos`).
fn idade_do_pai_na_pergunta() -> i64 {
    let (_, pai) = nascimentos(ANO_DA_CONTA, QUADRUPLO, SOMA_DOS_NASCIMENTOS);
    pai + (ANO_DA_PERGUNTA - ANO_DA_CONTA)
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Nunca => erros_dos_itens_sem_solucao(&ALTERNATIVAS_NUNCA),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

/// As idades do problema de `v-regra` (D, N) em que a conta tem sentido: N de 2 a 6 e D múltiplo de N − 1 até 120.
fn pares_da_regra() -> Vec<(i64, i64)> {
    (2..=6)
        .flat_map(|n| {
            (1..=ATE_ANOS)
                .filter(move |d| d % (n - 1) == 0)
                .map(move |d| (d, n))
        })
        .collect()
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Nunca => {
            let (mais_velha, mais_nova) = LIA_E_IRMAO;
            // O dobro não vem daqui para a frente, e já aconteceu 1 ano atrás.
            let futuro = anos_ate(mais_velha, mais_nova, DOBRO);
            let atras = anos_atras(mais_velha, mais_nova, DOBRO).expect("já aconteceu");
            // Nenhuma alternativa que diz um número serve: o número de anos não leva a Lia ao dobro.
            confere_sem_solucao(p, &ALTERNATIVAS_NUNCA, futuro.is_some(), |t| {
                mais_velha + t == DOBRO * (mais_nova + t)
            });
            // A correta diz há quantos anos foi, e a alternativa com erro é o tempo passado só para a Lia.
            assert!(
                ALTERNATIVAS_NUNCA[1].0.contains(&format!("há {atras} ano")),
                "a correta diz há quanto tempo foi"
            );
            for (texto, dito, erro) in ALTERNATIVAS_NUNCA {
                if let Some(n) = dito {
                    assert_eq!(texto, n.to_string());
                }
                if erro.is_some() {
                    assert_eq!(dito, Some(so_ao_mais_velho(LIA_E_IRMAO, DOBRO)));
                }
            }
            // Há 1 ano eram 10 e 5: o dobro valia, e a conta do método diz o mesmo (a diferença é 1 parte).
            assert_eq!(Fr::de(atras), metodo_passado(LIA_E_IRMAO, DOBRO));
            confere_explicacao(
                valida.aula(),
                "v-nunca",
                format!(
                    "eram {} e {}, e {} = {DOBRO} × {}",
                    mais_velha - atras,
                    mais_nova - atras,
                    mais_velha - atras,
                    mais_nova - atras
                ),
            );
        }
        Regra => {
            // Para N de 2 a 6 e D múltiplo de N − 1: só D ÷ (N − 1) é a idade da mais nova, achada por varredura.
            confere_formulas(p, &REGRA, |f| {
                pares_da_regra()
                    .iter()
                    .all(|(d, n)| f(*d, *n) == Fr::de(idade_da_mais_nova(*d, *n)))
            });
        }
    });
}

/// Cada alternativa errada de `v-regra` conta o número de partes errado: N ou N + 1 em vez de N − 1.
fn confere_as_partes_da_regra() {
    for (d, n) in pares_da_regra() {
        let (_, certa, _) = REGRA[2];
        assert_eq!(certa(d, n), reparte_em(d, n - 1), "N − 1 partes");
        let (_, por_n, erro_n) = REGRA[0];
        assert_eq!(por_n(d, n), reparte_em(d, n), "N partes");
        let (_, por_n_mais_1, erro_n_mais_1) = REGRA[3];
        assert_eq!(por_n_mais_1(d, n), reparte_em(d, n + 1), "N + 1 partes");
        assert_eq!(erro_n, Some("e-partes-erradas"));
        assert_eq!(erro_n_mais_1, Some("e-partes-erradas"));
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 16);
    confere_as_partes_da_regra();
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let todas = falas_da_aula(aula);

    // Âncora: a mãe tem 36, e o filho, 8; o triplo vem daqui a 6 anos.
    let (a, b) = MAE_E_FILHO;
    let t = anos_ate(a, b, TRIPLO).expect("tem resposta");
    let dif = diferenca_constante(MAE_E_FILHO);
    let partes = TRIPLO - 1;
    let parte = uma_parte(MAE_E_FILHO, TRIPLO).inteiro();
    assert_eq!((t, dif, parte), (parte - b, a - b, dif / partes));
    // Os três jeitos dão a mesma resposta: tabela, partes e balança.
    assert_eq!(Fr::de(t), metodo_futuro(MAE_E_FILHO, TRIPLO));
    let sem_os_anos = a - TRIPLO * b;
    assert_eq!(sem_os_anos / (TRIPLO - 1), t, "balança");

    // Termos definidos antes da 1ª pergunta.
    confere_falas(
        &todas,
        &[
            format!("Triplo é {TRIPLO} vezes"),
            format!("O dobro é {DOBRO} vezes"),
            format!("o quádruplo é {QUADRUPLO} vezes"),
            "Uma parte é a idade do filho".to_string(),
            format!("A diferença é quanto a mãe passa o filho: {a} − {b} = {dif}"),
        ],
    );
    // Tabela de anos.
    confere_falas(
        &falas,
        &[
            format!("Hoje são {a} e {b}"),
            format!("Daqui a 1 ano, {} e {}", a + 1, b + 1),
            format!("Daqui a 2 anos, {} e {}", a + 2, b + 2),
            format!("Daqui a {t} anos, são {} e {}", a + t, b + t),
            format!("{} × {TRIPLO} = {}", b + t, a + t),
        ],
    );
    // Partes.
    confere_falas(
        &falas,
        &[
            format!("{TRIPLO} partes − 1 parte = {partes} partes"),
            format!("{partes} partes valem {dif}"),
            format!("{dif} ÷ {partes} = {parte}"),
            format!("{parte} − {b} = {t}"),
        ],
    );
    // Balança: 36 + anos = 3 × (8 + anos); tirando 24 e os anos de cada lado, 12 = 2 × anos.
    confere_falas(
        &falas,
        &[
            format!(
                "{TRIPLO} vezes a idade que o filho terá: {b} mais esses anos, tudo vezes {TRIPLO}"
            ),
            format!("{TRIPLO} × {b} = {}", TRIPLO * b),
            format!("{a} − {} = {sem_os_anos}", TRIPLO * b),
            format!("{sem_os_anos} ÷ {partes} = {t}"),
        ],
    );
    // Cuidado: o tempo passado só para a mãe (36 ÷ 3 = 12 e 12 − 8 = 4) dá 40 daqui a 4 anos, e não 36.
    let so_a_mae = so_ao_mais_novo(MAE_E_FILHO, TRIPLO).inteiro();
    assert_ne!(so_a_mae, t);
    confere_falas(
        &falas,
        &[
            format!("{a} ÷ {TRIPLO} = {}", a / TRIPLO),
            format!("{} − {b} = {so_a_mae}", a / TRIPLO),
            format!("{a} + {so_a_mae} = {}", a + so_a_mae),
        ],
    );
    // O passado: há quantos anos a mãe tinha 8 vezes a idade do filho (4).
    let x = anos_atras(a, b, OITO_VEZES).expect("tem resposta");
    let filho_entao = diferenca(MAE_E_FILHO) / (OITO_VEZES - 1);
    assert_eq!(Fr::de(x), metodo_passado(MAE_E_FILHO, OITO_VEZES));
    confere_falas(
        &falas,
        &[
            format!("há quantos anos a mãe tinha {OITO_VEZES} vezes"),
            format!("{OITO_VEZES} − 1 = {}", OITO_VEZES - 1),
            format!("{dif} ÷ {} = {filho_entao}", OITO_VEZES - 1),
            format!("{b} − {filho_entao} = {x}"),
            format!("{a} − {x} = {}", a - x),
            format!(
                "{OITO_VEZES} × {filho_entao} = {}",
                OITO_VEZES * filho_entao
            ),
            format!("Há {x} anos eram {OITO_VEZES} vezes; daqui a {t}, serão {TRIPLO} vezes"),
        ],
    );
    // Segundo exemplo: dois irmãos somam 20; daqui a 5 anos, 20 + 2 × 5 = 30 (e 25 é a soma de uma vez só).
    let irmaos = soma_daqui_a(
        &[SOMA_DOS_IRMAOS / IRMAOS, SOMA_DOS_IRMAOS / IRMAOS],
        ANOS_DO_EXEMPLO,
    );
    assert_eq!(irmaos, SOMA_DOS_IRMAOS + IRMAOS * ANOS_DO_EXEMPLO);
    confere_falas(
        &falas,
        &[
            format!("somam {SOMA_DOS_IRMAOS} anos"),
            format!(
                "{IRMAOS} × {ANOS_DO_EXEMPLO} = {}",
                IRMAOS * ANOS_DO_EXEMPLO
            ),
            format!(
                "{SOMA_DOS_IRMAOS} + {} = {irmaos}",
                IRMAOS * ANOS_DO_EXEMPLO
            ),
            format!("daria {}", soma_uma_vez(SOMA_DOS_IRMAOS, ANOS_DO_EXEMPLO)),
        ],
    );
    // A revisão traz as peças da exposição: 36 − 8, 28 ÷ 2 e 14 × 3.
    let revisao = perguntas_por_id(aula);
    confere_enunciado(revisao["r-36-menos-8"], &[&format!("{a} − {b}")]);
    confere_enunciado(revisao["r-28-por-2"], &[&format!("{dif} ÷ {partes}")]);
    confere_enunciado(revisao["r-14-vezes-3"], &[&format!("{parte} × {TRIPLO}")]);
    confere_falas(
        &falas,
        &[
            format!("{a} − {b} = {dif}"),
            format!("{dif} ÷ {partes} = {parte}"),
            format!("{parte} × {TRIPLO} = {}", a + t),
        ],
    );
    // Depois das perguntas da exploração: daqui a 12 anos, o avô tem 80 e a neta, 20 (80 = 4 × 20).
    let (avo, neta) = AVO_E_NETA;
    let q = anos_ate(avo, neta, QUADRUPLO).expect("tem resposta");
    confere_falas(
        &todas,
        &[format!(
            "daqui a {q} anos, o avô terá {} anos, e a neta, {}. E {} = {QUADRUPLO} × {}",
            avo + q,
            neta + q,
            avo + q,
            neta + q
        )],
    );

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("mãe {a}, filho {b}; triplo quando?"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("daqui a {t} anos: {} e {}", a + t, b + t),
    );
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{OITO_VEZES} vezes: {dif} ÷ {} = {filho_entao} → há {x} anos",
            OITO_VEZES - 1
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "soma {SOMA_DOS_IRMAOS} → daqui a {ANOS_DO_EXEMPLO}: {SOMA_DOS_IRMAOS} + {} = {irmaos}",
            IRMAOS * ANOS_DO_EXEMPLO
        ),
    );
    confere_quadro(
        aula,
        "q-tabela",
        &format!(
            "{a} e {b}; {} e {}; ... {} e {}",
            a + 1,
            b + 1,
            a + t,
            b + t
        ),
    );
    confere_quadro(
        aula,
        "q-partes",
        &format!("{dif} = {partes} partes; 1 parte = {parte}; {parte} − {b} = {t}"),
    );
    confere_quadro(
        aula,
        "q-balanca",
        &format!("{a} + N = {TRIPLO} × ({b} + N) → {sem_os_anos} = {partes} × N → N = {t}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{a} ÷ {TRIPLO} − {b} = {so_a_mae}: não"),
    );
    // Variações: a Lia que já passou do dobro e o filho recém-nascido.
    let (lia, irmao) = LIA_E_IRMAO;
    let atras = anos_atras(lia, irmao, DOBRO).expect("já aconteceu");
    confere_quadro(
        aula,
        "q-var-nunca",
        &format!("Lia {lia}, irmão {irmao}: o dobro foi há {atras} ano"),
    );
    let partes_ao_nascer = QUADRUPLO - 1;
    confere_quadro(
        aula,
        "q-var-nascer",
        &format!(
            "diferença {IDADE_AO_NASCER} = {partes_ao_nascer} partes → {}",
            idade_da_mais_nova(IDADE_AO_NASCER, QUADRUPLO)
        ),
    );
    confere_quadro(aula, "q-sint-1", "a diferença das idades nunca muda");
    confere_quadro(aula, "q-sint-2", "N vezes: a diferença vale N − 1 partes");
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
            "v-tres-irmaos",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-nunca",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ao-nascer",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-inversao",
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
            ("p-nascimento", "ref-obm-2006-n1-q17"),
            ("p-cadastro", "ref-obmep-2005-n1-q20"),
            ("p-soma-idades", "ref-obmep-2005-n1-q18"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBM 2006 Q17 (só a estrutura): neto com a metade da idade da avó no fim de 1994 e anos de nascimento somando
    // 3844. O neto tem 48 em 1994, a avó 96, e o neto completa 48 + 12 = 60 em 2006.
    assert_eq!(nascimentos(1994, 2, 3844), (48, 96));
    assert_eq!(48 + (2006 - 1994), 60);
    // OBMEP 2005 Q20: o ano escrito com os dois últimos algarismos trocados dá 56 anos em 2005; a idade certa é 11
    // (nasceu em 1994 e escreveu 1949).
    assert_eq!(troca_dos_dois_ultimos(1994), 1949);
    assert_eq!(cadastro(2005, 56), 11);
    // OBMEP 2005 Q18: Caio guarda 20 moedas por mês até junho (6 meses), e Sueli, 30 por mês; o único mês m de 1 a
    // 12 em que Sueli tem o triplo do que Caio guardou é o 12 (dezembro).
    let caio = 6 * 20;
    let mes = so_um(
        (1..=12)
            .filter(|m| 30 * m == 3 * caio)
            .collect::<Vec<i64>>(),
    );
    assert_eq!(mes, 12);
}
