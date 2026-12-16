//! `aulas/encontro-e-perseguicao.json`: dois móveis em sentidos opostos (as velocidades se somam) e no mesmo sentido
//! (uma se tira da outra), o ponto de encontro, a vantagem de quem saiu antes e a pista circular. A força bruta **anda
//! passo a passo** (um minuto, um segundo ou uma hora de cada vez: `encontro`, `alcance`, `alcance_com_atraso`,
//! `na_pista`, `falta_na_chegada`); o método da aula é `distância ÷ (soma ou diferença das velocidades)`. Cada erro
//! previsto é uma função que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{contando_ate, existe};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "encontro-e-perseguicao";

/// Quantos passos a força bruta dá, no máximo, antes de desistir (a perseguição de quem é mais lento nunca acaba).
const LIMITE_DE_PASSOS: usize = 10_000;

/// Dois que se aproximam: (distância entre eles, velocidade da 1ª, velocidade da 2ª).
type Encontro = (i64, i64, i64);
/// Dois no mesmo sentido: (vantagem de quem está na frente, velocidade da frente, velocidade de trás).
type Perseguicao = (i64, i64, i64);
/// Quem sai depois: (tempo de espera, velocidade de quem saiu antes, velocidade de quem saiu depois).
type ComAtraso = (i64, i64, i64);
/// Numa pista circular: (comprimento da volta, velocidade do 1º, velocidade do 2º).
type Pista = (i64, i64, i64);

const CASAS: Encontro = (900, 70, 80); // âncora
const TRENS: Encontro = (360, 50, 70); // exploração
const CASAS_LONGE: Encontro = (1050, 70, 80); // v-padrao
const AMIGAS_IGUAIS: Encontro = (900, 75, 75); // v-meio
const AMIGAS_NO_ENCONTRO: (i64, i64) = (60, 75); // v-inversao: velocidades
const MINUTOS_DA_INVERSAO: i64 = 5;
const AMIGOS: Encontro = (840, 130, 150); // s-encontro
const IRMAO_DA_LIA: ComAtraso = (5, 70, 120); // segundo exemplo
const TREM_DE_CARGA: ComAtraso = (2, 50, 75); // ex-alcance
const LIA_E_O_IRMAO_LENTO: Perseguicao = (100, 70, 60); // v-nunca
const CICLISTAS: Perseguicao = (300, 150, 250); // sv-perseguicao
const GATO_E_CACHORRO: Perseguicao = (30, 6, 9); // s-alcance
const PISTA_DOS_CORREDORES: Pista = (400, 90, 110); // v-pista (sentidos opostos)
const PISTA_DOS_AMIGOS: Pista = (300, 70, 130); // s-pista (mesmo sentido)
const PISTA_DE_PATINACAO: Pista = (600, 80, 70); // p-patinacao (sentidos opostos)
/// `p-espera`: faltam 900 metros ao Davi, que anda 75 por minuto; o ponto de chegada não anda.
const FALTA_AO_DAVI: i64 = 900;
const VELOCIDADE_DO_DAVI: i64 = 75;
/// `p-corrida`: a prova tem 600 metros; quando a Lia chega, a Bia correu 480 e o Caio, 400.
const PROVA: i64 = 600;
const BIA_CORREU: i64 = 480;
const CAIO_CORREU: i64 = 400;

// ---------------------------------------------------------------------------------------------------------------
// Contas (a força bruta: um passo de cada vez)
// ---------------------------------------------------------------------------------------------------------------

/// As posições (da 1ª, da 2ª) a cada passo, começando na 0 e na `d`, até as duas coincidirem ou uma passar da outra.
fn posicoes_do_encontro(d: i64, v1: i64, v2: i64) -> Vec<(i64, i64)> {
    let (mut a, mut b) = (0, d);
    let mut passos = vec![(a, b)];
    while a < b && passos.len() < LIMITE_DE_PASSOS {
        a += v1;
        b -= v2;
        passos.push((a, b));
    }
    passos
}

/// Quantos passos até as duas se encontrarem e quantos metros a 1ª andou; `None` se uma passa da outra no meio de um
/// passo (o encontro não cai num passo inteiro) ou se nunca se encontram.
fn encontro(d: i64, v1: i64, v2: i64) -> Option<(i64, i64)> {
    let passos = posicoes_do_encontro(d, v1, v2);
    let (a, b) = *passos.last()?;
    (a == b).then(|| (i64::try_from(passos.len() - 1).expect("cabe"), a))
}

/// A distância entre as duas a cada passo, de `d` até 0 (a tabela minuto a minuto).
fn distancias(d: i64, v1: i64, v2: i64) -> Vec<i64> {
    posicoes_do_encontro(d, v1, v2)
        .iter()
        .map(|(a, b)| b - a)
        .collect()
}

/// Quantos passos até a de trás alcançar a da frente, que está `vantagem` na frente; `None` se a de trás passa da da
/// frente no meio de um passo ou nunca alcança.
fn alcance(vantagem: i64, v_frente: i64, v_tras: i64) -> Option<i64> {
    let (mut frente, mut tras) = (vantagem, 0);
    for passos in 0..LIMITE_DE_PASSOS {
        if tras == frente {
            return Some(i64::try_from(passos).expect("cabe"));
        }
        if tras > frente {
            return None;
        }
        frente += v_frente;
        tras += v_tras;
    }
    None
}

/// A vantagem de quem saiu antes: ele anda sozinho `atraso` passos.
fn vantagem_do_atraso(atraso: i64, v_frente: i64) -> i64 {
    let mut andou = 0;
    for _ in 0..atraso {
        andou += v_frente;
    }
    andou
}

/// Os passos, contados desde a saída da de trás, até ela alcançar a da frente, que saiu `atraso` passos antes.
fn alcance_com_atraso(atraso: i64, v_frente: i64, v_tras: i64) -> Option<i64> {
    alcance(vantagem_do_atraso(atraso, v_frente), v_frente, v_tras)
}

/// Os passos até o 1º encontro de dois que saem juntos do mesmo ponto de uma pista de `volta` metros: cada um anda a sua
/// velocidade por passo (em sentidos opostos, o 2º anda para trás) e se encontram quando estão no mesmo ponto da
/// pista, isto é, quando a diferença das posições é um número exato de voltas. Não usa a regra da aula (somar ou tirar
/// as velocidades): é o 1º caminho do gabarito, e `metodo_da_pista` é o 2º.
fn na_pista(volta: i64, v1: i64, v2: i64, opostos: bool) -> i64 {
    assert!(opostos || v1 != v2, "a distância entre os dois não muda");
    // Quantas voltas inteiras de distância já há entre os dois (a volta que fecha no ponto exato não conta).
    let voltas_entre = |p1: i64, p2: i64| ((p1 - p2).abs() - 1).max(0) / volta;
    let (mut p1, mut p2) = (0, 0);
    for passos in 1..=LIMITE_DE_PASSOS {
        let antes = voltas_entre(p1, p2);
        p1 += v1;
        p2 += if opostos { -v2 } else { v2 };
        let folga = (p1 - p2).rem_euclid(volta);
        if folga == 0 {
            return i64::try_from(passos).expect("cabe");
        }
        // Se a diferença passou por um número exato de voltas no meio do passo, um ultrapassou o outro sem se
        // encontrarem num passo inteiro: a conta da aula não vale.
        assert_eq!(
            antes,
            voltas_entre(p1, p2),
            "um passou o outro no meio de um passo"
        );
    }
    panic!("não se encontram em {LIMITE_DE_PASSOS} passos");
}

/// Numa corrida de `total` metros, cada um num ritmo só: quando o 1º chega, o B está `atras_b` e o C está `atras_c`
/// atrás dele. A B anda os `atras_b` metros que faltam, um a um; a cada metro, o C anda `(total − atras_c) ÷ (total −
/// atras_b)` metros. Devolve o que falta ao C quando a B chega.
fn falta_na_chegada(total: i64, atras_b: i64, atras_c: i64) -> Fr {
    let ritmo_do_c = Fr::novo(total - atras_c, total - atras_b);
    let mut c_andou = Fr::de(0);
    for _ in 0..atras_b {
        c_andou = c_andou + ritmo_do_c;
    }
    Fr::de(atras_c) - c_andou
}

// As regras de origem dos erros (os números de distrator saem daqui, nunca copiados do JSON).

/// `e-soma-ou-tira`, no encontro e na pista de sentidos opostos: tira as velocidades (`distância ÷ |v2 − v1|`).
fn tirando(distancia: i64, v1: i64, v2: i64) -> Fr {
    Fr::novo(distancia, (v2 - v1).abs())
}

/// `e-soma-ou-tira`, na perseguição e na pista de mesmo sentido: soma as velocidades (`distância ÷ (v1 + v2)`).
fn somando(distancia: i64, v1: i64, v2: i64) -> Fr {
    Fr::novo(distancia, v1 + v2)
}

/// `e-ponto-trocado`: mede o ponto de encontro a partir do outro ponto de partida.
fn da_outra_ponta(d: i64, ponto: i64) -> i64 {
    d - ponto
}

/// `e-vantagem-errada`: a vantagem calculada com a velocidade de quem saiu depois, repartida pela diferença.
fn vantagem_errada(atraso: i64, v_frente: i64, v_tras: i64) -> Fr {
    Fr::de(vantagem_do_atraso(atraso, v_tras)) / Fr::de(v_tras - v_frente)
}

// O método da aula: distância ÷ (soma ou diferença das velocidades).

fn metodo_do_encontro((d, v1, v2): Encontro) -> Fr {
    Fr::novo(d, v1 + v2)
}

fn metodo_da_perseguicao((vantagem, v_frente, v_tras): Perseguicao) -> Fr {
    Fr::novo(vantagem, v_tras - v_frente)
}

fn metodo_da_pista((volta, v1, v2): Pista, opostos: bool) -> Fr {
    if opostos {
        Fr::novo(volta, v1 + v2)
    } else {
        Fr::novo(volta, (v2 - v1).abs())
    }
}

/// O encontro que tem de existir: (passos, metros andados pela 1ª).
fn encontra((d, v1, v2): Encontro) -> (i64, i64) {
    encontro(d, v1, v2).expect("tem encontro")
}

// ---------------------------------------------------------------------------------------------------------------
// Os casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-nunca`: o de trás é mais lento e nunca alcança (problema sem solução).
    Nunca,
    /// `v-regra`: a conta do tempo de encontro em letras.
    Regra,
}
use Especifico::{Nunca, Regra};

/// `v-nunca`: as alternativas na ordem do JSON, com o número que dizem (`None`: "Nenhum...") e o erro que representam.
const ALTERNATIVAS_NUNCA: [ItemSemSolucao; 5] = [
    ("10", Some(10), None),
    ("5", Some(5), None),
    ("Nenhum: ele é mais lento e nunca a alcança", None, None),
    ("20", Some(20), None),
    ("50", Some(50), None),
];

/// `v-regra`: cada alternativa como função de (D, P, Q), na ordem do JSON. `None`: a conta não existe (divisão por 0).
type Formula = fn(i64, i64, i64) -> Option<Fr>;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    (
        "D ÷ (P − Q)",
        |d, p, q| (p != q).then(|| Fr::novo(d, p - q)),
        Some("e-soma-ou-tira"),
    ),
    ("D × (P + Q)", |d, p, q| Some(Fr::de(d * (p + q))), None),
    ("(P + Q) ÷ D", |d, p, q| Some(Fr::novo(p + q, d)), None),
    ("D ÷ (P + Q)", |d, p, q| Some(Fr::novo(d, p + q)), None),
    (
        "D ÷ P + D ÷ Q",
        |d, p, q| Some(Fr::novo(d, p) + Fr::novo(d, q)),
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let (tempo_das_casas, lia_andou) = encontra(CASAS);
    vec![
        // Revisão: as peças da âncora (70 + 80, 6 × 70) e do segundo exemplo (120 − 70).
        (
            "r-70-mais-80",
            vec!["70", "80"],
            Conta {
                valor: Fr::de(CASAS.1 + CASAS.2),
                // Somando de 1 em 1 a partir de 70.
                metodo: Fr::de((0..CASAS.2).fold(CASAS.1, |soma, _| soma + 1)),
            },
        ),
        (
            "r-6-vezes-70",
            vec!["6", "70"],
            Conta {
                valor: Fr::de(lia_andou),
                // Somando 70 seis vezes.
                metodo: Fr::de((0..tempo_das_casas).fold(0, |soma, _| soma + CASAS.1)),
            },
        ),
        (
            "r-120-menos-70",
            vec!["120", "70"],
            Conta {
                valor: Fr::de(IRMAO_DA_LIA.2 - IRMAO_DA_LIA.1),
                // Contando de 70 até 120.
                metodo: Fr::de(contando_ate(IRMAO_DA_LIA.1, IRMAO_DA_LIA.2)),
            },
        ),
        // Exploração: duas estações a 360 quilômetros, trens a 50 e 70 quilômetros por hora.
        (
            "ex-por-hora",
            vec!["360", "50", "70"],
            Num {
                // Depois de 1 hora a distância é a 2ª da tabela: o quanto diminuiu em 1 hora.
                valor: Fr::de(TRENS.0 - distancias(TRENS.0, TRENS.1, TRENS.2)[1]),
                metodo: Fr::de(TRENS.1 + TRENS.2),
                erros: vec![],
            },
        ),
        (
            "ex-tempo",
            vec!["360", "50", "70"],
            Num {
                valor: Fr::de(encontra(TRENS).0),
                metodo: metodo_do_encontro(TRENS),
                erros: vec![("e-soma-ou-tira", tirando(TRENS.0, TRENS.1, TRENS.2))],
            },
        ),
        (
            "ex-ponto",
            vec!["360", "50", "70", "mais lento"],
            Num {
                valor: Fr::de(encontra(TRENS).1),
                metodo: Fr::de(TRENS.1) * metodo_do_encontro(TRENS),
                erros: vec![
                    (
                        "e-ponto-trocado",
                        Fr::de(da_outra_ponta(TRENS.0, encontra(TRENS).1)),
                    ),
                    ("e-da-o-tempo", Fr::de(encontra(TRENS).0)),
                ],
            },
        ),
        (
            "ex-alcance",
            vec!["50", "2 horas", "75"],
            Num {
                valor: existe(alcance_com_atraso(
                    TREM_DE_CARGA.0,
                    TREM_DE_CARGA.1,
                    TREM_DE_CARGA.2,
                )),
                metodo: metodo_da_perseguicao((
                    vantagem_do_atraso(TREM_DE_CARGA.0, TREM_DE_CARGA.1),
                    TREM_DE_CARGA.1,
                    TREM_DE_CARGA.2,
                )),
                erros: vec![
                    (
                        "e-soma-ou-tira",
                        somando(
                            vantagem_do_atraso(TREM_DE_CARGA.0, TREM_DE_CARGA.1),
                            TREM_DE_CARGA.1,
                            TREM_DE_CARGA.2,
                        ),
                    ),
                    (
                        "e-vantagem-errada",
                        vantagem_errada(TREM_DE_CARGA.0, TREM_DE_CARGA.1, TREM_DE_CARGA.2),
                    ),
                ],
            },
        ),
        // Variação.
        (
            "v-padrao",
            vec!["1.050", "70", "80"],
            Num {
                valor: Fr::de(encontra(CASAS_LONGE).0),
                metodo: metodo_do_encontro(CASAS_LONGE),
                erros: vec![(
                    "e-soma-ou-tira",
                    tirando(CASAS_LONGE.0, CASAS_LONGE.1, CASAS_LONGE.2),
                )],
            },
        ),
        (
            "v-pista",
            vec!["400", "90", "110", "sentidos opostos"],
            Num {
                valor: Fr::de(na_pista(
                    PISTA_DOS_CORREDORES.0,
                    PISTA_DOS_CORREDORES.1,
                    PISTA_DOS_CORREDORES.2,
                    true,
                )),
                metodo: metodo_da_pista(PISTA_DOS_CORREDORES, true),
                erros: vec![(
                    "e-soma-ou-tira",
                    tirando(
                        PISTA_DOS_CORREDORES.0,
                        PISTA_DOS_CORREDORES.1,
                        PISTA_DOS_CORREDORES.2,
                    ),
                )],
            },
        ),
        (
            "v-nunca",
            vec!["100", "70", "60", "mesmo sentido"],
            Proprio(Nunca),
        ),
        (
            "v-meio",
            vec!["900", "75"],
            Num {
                valor: Fr::de(encontra(AMIGAS_IGUAIS).1),
                metodo: Fr::novo(AMIGAS_IGUAIS.0, 2),
                erros: vec![("e-da-o-tempo", Fr::de(encontra(AMIGAS_IGUAIS).0))],
            },
        ),
        (
            "v-inversao",
            vec!["60", "75", "5 minutos"],
            Num {
                // As distâncias d de 1 a 999 em que o encontro cai exatamente no passo 5.
                valor: Fr::de(so_um(
                    (1..1000)
                        .filter(|d| {
                            encontro(*d, AMIGAS_NO_ENCONTRO.0, AMIGAS_NO_ENCONTRO.1)
                                .map(|(passos, _)| passos)
                                == Some(MINUTOS_DA_INVERSAO)
                        })
                        .collect(),
                )),
                metodo: Fr::de(MINUTOS_DA_INVERSAO * (AMIGAS_NO_ENCONTRO.0 + AMIGAS_NO_ENCONTRO.1)),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["D", "P", "Q"], Proprio(Regra)),
        // Síntese.
        (
            "sv-perseguicao",
            vec!["300", "150", "250"],
            Num {
                valor: existe(alcance(CICLISTAS.0, CICLISTAS.1, CICLISTAS.2)),
                metodo: metodo_da_perseguicao(CICLISTAS),
                erros: vec![(
                    "e-soma-ou-tira",
                    somando(CICLISTAS.0, CICLISTAS.1, CICLISTAS.2),
                )],
            },
        ),
        // Saída.
        (
            "s-encontro",
            vec!["840", "130", "150"],
            Num {
                valor: Fr::de(encontra(AMIGOS).0),
                metodo: metodo_do_encontro(AMIGOS),
                erros: vec![("e-soma-ou-tira", tirando(AMIGOS.0, AMIGOS.1, AMIGOS.2))],
            },
        ),
        (
            "s-alcance",
            vec!["30", "6", "9"],
            Num {
                valor: existe(alcance(
                    GATO_E_CACHORRO.0,
                    GATO_E_CACHORRO.1,
                    GATO_E_CACHORRO.2,
                )),
                metodo: metodo_da_perseguicao(GATO_E_CACHORRO),
                erros: vec![(
                    "e-soma-ou-tira",
                    somando(GATO_E_CACHORRO.0, GATO_E_CACHORRO.1, GATO_E_CACHORRO.2),
                )],
            },
        ),
        (
            "s-pista",
            vec!["300", "70", "130", "mesmo sentido"],
            Num {
                valor: Fr::de(na_pista(
                    PISTA_DOS_AMIGOS.0,
                    PISTA_DOS_AMIGOS.1,
                    PISTA_DOS_AMIGOS.2,
                    false,
                )),
                metodo: metodo_da_pista(PISTA_DOS_AMIGOS, false),
                erros: vec![(
                    "e-soma-ou-tira",
                    somando(PISTA_DOS_AMIGOS.0, PISTA_DOS_AMIGOS.1, PISTA_DOS_AMIGOS.2),
                )],
            },
        ),
        // Prática.
        (
            "p-patinacao",
            vec!["600", "80", "70", "sentidos opostos"],
            Num {
                // Os passos até o 1º encontro, vezes a velocidade da Bia (a 2ª).
                valor: Fr::de(
                    na_pista(
                        PISTA_DE_PATINACAO.0,
                        PISTA_DE_PATINACAO.1,
                        PISTA_DE_PATINACAO.2,
                        true,
                    ) * PISTA_DE_PATINACAO.2,
                ),
                metodo: metodo_da_pista(PISTA_DE_PATINACAO, true) * Fr::de(PISTA_DE_PATINACAO.2),
                erros: vec![],
            },
        ),
        (
            "p-espera",
            vec!["900", "75"],
            Num {
                // O ponto de chegada não anda (velocidade 0); o Davi o alcança.
                valor: existe(alcance(FALTA_AO_DAVI, 0, VELOCIDADE_DO_DAVI)),
                metodo: Fr::novo(FALTA_AO_DAVI, VELOCIDADE_DO_DAVI),
                erros: vec![],
            },
        ),
        (
            "p-corrida",
            vec!["600", "480", "400"],
            Num {
                valor: falta_na_chegada(PROVA, PROVA - BIA_CORREU, PROVA - CAIO_CORREU),
                // O C anda `atras_b × (400 ÷ 480)` enquanto a B anda o que falta: tira-se do que faltava a ele.
                metodo: Fr::de(PROVA - CAIO_CORREU)
                    - Fr::de(PROVA - BIA_CORREU) * Fr::novo(CAIO_CORREU, BIA_CORREU),
                erros: vec![],
            },
        ),
    ]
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

/// Os (D, P, Q) de `v-regra` em que o encontro cai num passo inteiro: P e Q de 1 a 12 e D múltiplo de P + Q até 600.
fn pares_da_regra() -> Vec<(i64, i64, i64)> {
    (1..=12)
        .flat_map(|p| (1..=12).map(move |q| (p, q)))
        .flat_map(|(p, q)| {
            (1..=600)
                .filter(move |d| d % (p + q) == 0)
                .map(move |d| (d, p, q))
        })
        .collect()
}

/// Os auxiliares de força bruta fazem o que dizem: `None` quando uma passa da outra no meio de um passo, e `Some` quando
/// o encontro cai num passo inteiro.
fn confere_os_ajudantes() {
    // Uma passa da outra no meio do passo (3 + 4 = 7 não divide 10) ou nunca se encontram.
    assert_eq!(encontro(10, 3, 4), None);
    assert_eq!(encontro(10, 0, 0), None);
    assert_eq!(alcance(10, 3, 6), None);
    assert_eq!(alcance(10, 3, 3), None);
    // A de trás só alcança se for mais rápida e a diferença dividir a vantagem.
    for frente in 1..=8 {
        for tras in 1..=8 {
            for vantagem in 1..=48 {
                let diferenca = tras - frente;
                let esperado =
                    (diferenca > 0 && vantagem % diferenca == 0).then(|| vantagem / diferenca);
                assert_eq!(alcance(vantagem, frente, tras), esperado);
            }
        }
    }
    // O encontro soma as velocidades; a tabela de distâncias vai até 0.
    assert_eq!(
        distancias(CASAS.0, CASAS.1, CASAS.2).last().copied(),
        Some(0)
    );
    // Na corrida: quando a B anda tudo o que falta, o C anda o mesmo que a razão das velocidades manda.
    assert_eq!(falta_na_chegada(100, 0, 40), Fr::de(40));
}

/// Dois que andam no mesmo sentido com a mesma velocidade nunca se encontram: `na_pista` recusa em vez de devolver 1.
#[test]
#[should_panic(expected = "a distância entre os dois não muda")]
fn na_pista_sem_velocidade_relativa() {
    na_pista(400, 3, 3, false);
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_os_ajudantes();
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Nunca => {
            let (vantagem, v_frente, v_tras) = LIA_E_O_IRMAO_LENTO;
            // O de trás é mais lento: a diferença entre eles cresce a cada minuto, e ele nunca alcança.
            let existe_solucao = alcance(vantagem, v_frente, v_tras).is_some();
            confere_sem_solucao(p, &ALTERNATIVAS_NUNCA, existe_solucao, |t| {
                v_tras * t == vantagem + v_frente * t
            });
            assert!(v_tras < v_frente, "o de trás é o mais lento");
            confere_explicacao(
                valida.aula(),
                "v-nunca",
                format!("{v_frente} − {v_tras} = {}", v_frente - v_tras),
            );
        }
        Regra => {
            // Para P e Q de 1 a 12 e D múltiplo de P + Q até 600: só D ÷ (P + Q) é o tempo do encontro andado passo
            // a passo; as outras falham em algum caso (ou a conta nem existe, com P = Q).
            confere_formulas(p, &REGRA, |f| {
                pares_da_regra().iter().all(|(d, p, q)| {
                    f(*d, *p, *q) == Some(Fr::de(encontro(*d, *p, *q).expect("exato").0))
                })
            });
            // A alternativa com erro é exatamente a conta de tirar as velocidades.
            let (_, tira, erro) = REGRA[0];
            assert_eq!(erro, Some("e-soma-ou-tira"));
            for (d, p, q) in pares_da_regra().into_iter().filter(|(_, p, q)| p != q) {
                assert_eq!(tira(d, p, q), Some(tirando(d, p, q) * sinal(p - q)));
            }
        }
    });
}

/// O sinal de `n` (1 ou −1), para comparar `D ÷ (P − Q)` com `D ÷ |P − Q|`.
fn sinal(n: i64) -> Fr {
    Fr::de(n.signum())
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 13);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let todas = falas_da_aula(aula);

    // Âncora: casas a 900 metros, Lia a 70 e Bia a 80, saindo juntas uma na direção da outra.
    let (d, v1, v2) = CASAS;
    let (t, lia) = encontra(CASAS);
    let soma = v1 + v2;
    let bia = v2 * t;
    assert_eq!(Fr::de(t), metodo_do_encontro(CASAS));
    assert_eq!(lia + bia, d, "as duas distâncias fecham a distância");
    // Termos definidos antes da 1ª pergunta.
    confere_falas(
        &todas,
        &[
            format!("ficam a {d} metros uma da outra"),
            format!("A Lia anda {v1} metros por minuto, e a Bia, {v2}"),
            "Velocidade é quanto se anda a cada minuto, hora ou segundo".to_string(),
            format!("a da Lia é {v1} metros por minuto"),
            "elas andam em sentidos opostos".to_string(),
            "Isso é andar no mesmo sentido".to_string(),
            "a vantagem dela é".to_string(),
            "Alcançar é chegar ao ponto onde a outra está".to_string(),
            "Na pista circular, o caminho fecha".to_string(),
            "Cada giro é uma volta".to_string(),
        ],
    );
    // A pista circular, explicada na exposição.
    confere_falas(
        &falas,
        &[
            "Em sentidos opostos, os dois se encontram quando, juntos, completam uma volta"
                .to_string(),
            "No mesmo sentido, o mais rápido alcança o outro quando está uma volta à frente"
                .to_string(),
        ],
    );
    // Tabela: a distância depois de cada minuto, até 0.
    let tabela = distancias(d, v1, v2);
    assert_eq!(tabela.len(), usize::try_from(t).expect("cabe") + 1);
    let minuto = |k: i64| if k == 1 { "minuto" } else { "minutos" };
    let mut trechos: Vec<String> = (1..=t)
        .map(|k| {
            format!(
                "{k} {}, {}",
                minuto(k),
                tabela[usize::try_from(k).expect("cabe")]
            )
        })
        .collect();
    trechos.push(format!("São {t} minutos"));
    trechos.push(format!("No começo, a distância entre elas é {d}"));
    confere_falas(&falas, &trechos);
    // Soma das velocidades.
    confere_falas(
        &falas,
        &[
            format!("{v1} + {v2} = {soma}"),
            format!("{d} ÷ {soma} = {t}"),
        ],
    );
    // Razão das velocidades: 70 e 80 são 7 para 8.
    let g = mdc(v1, v2);
    let (r1, r2) = (v1 / g, v2 / g);
    let em_cada = r1 + r2;
    let vezes = d / em_cada;
    assert_eq!(r1 * vezes, lia, "a Lia anda r1 em cada r1 + r2");
    confere_falas(
        &falas,
        &[
            format!("{v1} e {v2} são {r1} para {r2}"),
            format!("{r1} + {r2} = {em_cada}"),
            format!("{d} ÷ {em_cada} = {vezes}"),
            format!("{r1} × {vezes} = {lia}"),
            format!("{lia} ÷ {v1} = {t}"),
        ],
    );
    // Cuidado: tirar as velocidades no encontro dá 900 ÷ 10 = 90.
    let tira = tirando(d, v1, v2).inteiro();
    assert_ne!(tira, t);
    confere_falas(&falas, &[format!("{d} ÷ {} = {tira}", (v2 - v1).abs())]);
    // O ponto de encontro.
    confere_falas(
        &falas,
        &[
            format!("{t} × {v1} = {lia}"),
            format!("{t} × {v2} = {bia}"),
            format!("{lia} + {bia} = {d}"),
        ],
    );
    // Segundo exemplo (perseguição): o irmão sai 5 minutos depois, a 120; a Lia anda 70.
    let (atraso, vf, vt) = IRMAO_DA_LIA;
    let vantagem = vantagem_do_atraso(atraso, vf);
    let por_minuto = vt - vf;
    let m = alcance_com_atraso(atraso, vf, vt).expect("alcança");
    assert_eq!(Fr::de(m), metodo_da_perseguicao((vantagem, vf, vt)));
    confere_falas(
        &falas,
        &[
            format!("A Lia sai de casa a {vf} metros por minuto"),
            format!("O irmão sai {atraso} minutos depois, pelo mesmo caminho, a {vt}"),
            format!("{atraso} × {vf} = {vantagem}"),
            format!("{vt} − {vf} = {por_minuto}"),
            format!("{vantagem} ÷ {por_minuto} = {m}"),
            format!("Esses {m} minutos contam desde a saída do irmão"),
        ],
    );
    // A revisão traz as peças da exposição: 70 + 80, 6 × 70 e 120 − 70.
    let revisao = perguntas_por_id(aula);
    confere_enunciado(revisao["r-70-mais-80"], &[&format!("{v1} + {v2}")]);
    confere_enunciado(revisao["r-6-vezes-70"], &[&format!("{t} × {v1}")]);
    confere_enunciado(revisao["r-120-menos-70"], &[&format!("{vt} − {vf}")]);
    // Depois das perguntas da exploração: os trens se cruzam depois de 3 horas, a 150 quilômetros.
    let (horas, km) = encontra(TRENS);
    confere_falas(
        &todas,
        &[
            format!("os trens se cruzam depois de {horas} horas"),
            format!("a {km} quilômetros da estação do trem mais lento"),
        ],
    );

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{d} m; {v1} e {v2} m/min, uma na direção da outra"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{t} minutos"));
    confere_quadro(aula, "q-inverso", &format!("Lia: {t} × {v1} = {lia} m"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("vantagem {atraso} × {vf} = {vantagem}; {vantagem} ÷ {por_minuto} = {m}"),
    );
    confere_quadro(aula, "q-tabela", &virgulas(&tabela));
    confere_quadro(
        aula,
        "q-soma",
        &format!("{v1} + {v2} = {soma}; {d} ÷ {soma} = {t}"),
    );
    confere_quadro(
        aula,
        "q-razao",
        &format!(
            "{r1} para {r2}: {d} ÷ {em_cada} = {vezes}; {r1} × {vezes} = {lia}; {lia} ÷ {v1} = {t}"
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{d} ÷ {} = {tira}: não; opostos somam", (v2 - v1).abs()),
    );
    let (volta, p1, p2) = PISTA_DOS_CORREDORES;
    let juntos = p1 + p2;
    confere_quadro(
        aula,
        "q-var-pista",
        &format!(
            "pista {volta}: {p1} + {p2} = {juntos}; {volta} ÷ {juntos} = {}",
            na_pista(volta, p1, p2, true)
        ),
    );
    confere_quadro(aula, "q-var-nunca", "o mais lento atrás: nunca alcança");
    confere_quadro(
        aula,
        "q-sint-1",
        "sentidos opostos: some as velocidades; mesmo sentido: tire uma da outra",
    );
    confere_quadro(aula, "q-sint-2", "tempo = distância ÷ (soma ou diferença)");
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
            "v-pista",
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
            "v-meio",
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
            ("p-patinacao", "ref-obm-2006-n1-q9"),
            ("p-espera", "ref-obm-2012-n1-q5"),
            ("p-corrida", "ref-obm-2008-n1-q20"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBM 2006 Q9 (só a estrutura): ciclovia de 45 quilômetros, dois amigos a 20 e 25 por hora em sentidos opostos, que
    // trocam as velocidades no 1º encontro. Eles se cruzam depois de 1 hora; depois da troca, cada um tem de andar o
    // que o outro andou, na velocidade do outro: 25 ÷ 25 e 20 ÷ 20 são 1 hora, e a espera é 0 (alternativa "nada").
    let (volta, va, vb) = (45, 20, 25);
    let horas = na_pista(volta, va, vb, true);
    assert_eq!(horas, 1);
    let (a_andou, b_andou) = (va * horas, vb * horas);
    let (falta_a, falta_b) = (volta - a_andou, volta - b_andou);
    assert_eq!((falta_a, falta_b), (b_andou, a_andou));
    // Depois da troca, o 1º anda a velocidade do 2º, e vice-versa.
    let (tempo_a, tempo_b) = (Fr::novo(falta_a, vb), Fr::novo(falta_b, va));
    assert_eq!(tempo_a, tempo_b);
    assert_eq!((tempo_a - tempo_b).inteiro(), 0);
    // OBM 2012 Q5: a 18 quilômetros por hora, são 18 000 ÷ 60 = 300 metros por minuto; em 20 minutos, 6000 metros, ou
    // 6 quilômetros (alternativa A).
    let metros_por_minuto = Fr::novo(18 * 1000, 60);
    assert_eq!(metros_por_minuto, Fr::de(300));
    assert_eq!((metros_por_minuto * Fr::de(20)).inteiro() / 1000, 6);
    // OBM 2008 Q20: carros de 100 quilômetros; quando o A chega, o B está 20 atrás e o C, 50. Quando o B chega, falta
    // ao C 37,5 (o B está 37,5 à frente dele).
    assert_eq!(falta_na_chegada(100, 20, 50), Fr::ler("37,5"));
}

#[test]
fn explicacao_da_corrida() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falta_a_bia = PROVA - BIA_CORREU;
    assert_eq!(BIA_CORREU % falta_a_bia, 0, "a falta é uma parte inteira");
    let partes = BIA_CORREU / falta_a_bia;
    let caio_corre = CAIO_CORREU / partes;
    assert_eq!(caio_corre * partes, CAIO_CORREU);
    let caio_chega = CAIO_CORREU + caio_corre;
    let falta = PROVA - caio_chega;
    assert_eq!(
        Fr::de(falta),
        falta_na_chegada(PROVA, PROVA - BIA_CORREU, PROVA - CAIO_CORREU)
    );
    for trecho in [
        format!("{PROVA} − {BIA_CORREU} = {falta_a_bia}"),
        format!("{falta_a_bia}, que é {BIA_CORREU} ÷ {partes}"),
        format!("{CAIO_CORREU} ÷ {partes} = {caio_corre}"),
        format!("{CAIO_CORREU} + {caio_corre} = {caio_chega}"),
        format!("{PROVA} − {caio_chega} = {falta}"),
    ] {
        confere_explicacao(aula, "p-corrida", trecho);
    }
}
