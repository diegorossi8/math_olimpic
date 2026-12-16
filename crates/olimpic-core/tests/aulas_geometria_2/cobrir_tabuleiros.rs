//! `aulas/cobrir-tabuleiros.json`: cobrir tabuleiros com dominós (peças de 2 casas), peças retas de 3 casas e peças em L.
//! O gabarito sai da busca de coberturas (`jeitos`, `alguma`, `coberturas`) e das cores do xadrez (`cores`); o segundo
//! caminho é o método da aula: casas ÷ casas de cada peça, cores dos cantos e a divisão em casos pela primeira casa.
//! Os erros saem da regra de origem de cada um.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "cobrir-tabuleiros";

const OUTRA: &str = "e-outra-quantidade";
const SO_AREA: &str = "e-so-area";
const METADE: &str = "e-metade-das-casas";
const OCUPADAS: &str = "e-esquece-ocupadas";

/// Uma casa do tabuleiro: (linha, coluna), contando de 0 a partir do canto de cima, à esquerda.
type Casa = (i32, i32);
type Casas = BTreeSet<Casa>;
/// Uma orientação de peça: as casas que ela cobre, a partir de (0, 0).
type Peca = &'static [Casa];

/// O dominó, em pé e deitado.
const DOMINO: [Peca; 2] = [&[(0, 0), (0, 1)], &[(0, 0), (1, 0)]];
/// A peça reta de 3 casas, deitada e em pé.
const RETA3: [Peca; 2] = [&[(0, 0), (0, 1), (0, 2)], &[(0, 0), (1, 0), (2, 0)]];
/// A peça em L de 3 casas, nas 4 posições.
const ELE3: [Peca; 4] = [
    &[(0, 0), (0, 1), (1, 0)],
    &[(0, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (1, 1)],
    &[(0, 1), (1, 0), (1, 1)],
];

/// O tabuleiro de `l` linhas por `c` colunas, sem as casas de `tirar`.
fn tabuleiro(l: i32, c: i32, tirar: &[Casa]) -> Casas {
    (0..l)
        .flat_map(|i| (0..c).map(move |j| (i, j)))
        .filter(|casa| !tirar.contains(casa))
        .collect()
}

/// Quantas casas são (escuras, claras): a casa é escura quando linha + coluna é par, e o canto (0, 0) é escuro.
fn cores(casas: &Casas) -> (i64, i64) {
    let escuras = casas.iter().filter(|(l, c)| (l + c) % 2 == 0).count() as i64;
    (escuras, casas.len() as i64 - escuras)
}

/// As casas que `peca` cobre quando sua primeira casa (na ordem de linha e coluna) cai em `primeira`; `None` se alguma
/// não está livre.
fn encaixe(casas: &Casas, primeira: Casa, peca: Peca) -> Option<Vec<Casa>> {
    let ancora = *peca.iter().min().expect("peça com casas");
    let cobertas: Vec<Casa> = peca
        .iter()
        .map(|(l, c)| (primeira.0 + l - ancora.0, primeira.1 + c - ancora.1))
        .collect();
    cobertas
        .iter()
        .all(|x| casas.contains(x))
        .then_some(cobertas)
}

/// As casas que sobram depois de cobrir `cobertas`.
fn sem(casas: &Casas, cobertas: &[Casa]) -> Casas {
    casas
        .iter()
        .filter(|x| !cobertas.contains(x))
        .copied()
        .collect()
}

/// Quantas coberturas completas existem: cobre sempre a primeira casa livre com cada peça que caiba.
fn jeitos(casas: &Casas, pecas: &[Peca]) -> u64 {
    let Some(&primeira) = casas.iter().next() else {
        return 1;
    };
    pecas
        .iter()
        .filter_map(|p| encaixe(casas, primeira, p))
        .map(|cobertas| jeitos(&sem(casas, &cobertas), pecas))
        .sum()
}

/// Todas as coberturas completas, cada uma como a lista das casas de cada peça.
fn coberturas(casas: &Casas, pecas: &[Peca]) -> Vec<Vec<Vec<Casa>>> {
    let Some(&primeira) = casas.iter().next() else {
        return vec![vec![]];
    };
    let mut todas = Vec::new();
    for p in pecas {
        if let Some(cobertas) = encaixe(casas, primeira, p) {
            for mut cauda in coberturas(&sem(casas, &cobertas), pecas) {
                cauda.insert(0, cobertas.clone());
                todas.push(cauda);
            }
        }
    }
    todas
}

/// A primeira cobertura que a busca acha, parando nela. Se o número de casas não é múltiplo do tamanho das peças (todas
/// do mesmo tamanho), a conta das casas já diz que não existe, e a busca nem começa.
fn alguma(casas: &Casas, pecas: &[Peca]) -> Option<Vec<Vec<Casa>>> {
    if !casas.len().is_multiple_of(pecas[0].len()) {
        return None;
    }
    let Some(&primeira) = casas.iter().next() else {
        return Some(vec![]);
    };
    for p in pecas {
        if let Some(cobertas) = encaixe(casas, primeira, p)
            && let Some(mut cauda) = alguma(&sem(casas, &cobertas), pecas)
        {
            cauda.insert(0, cobertas);
            return Some(cauda);
        }
    }
    None
}

/// Quantas peças tem a cobertura que a busca acha para o tabuleiro cheio de `l` por `c`.
fn pecas(l: i32, c: i32, tipo: &[Peca]) -> i64 {
    alguma(&tabuleiro(l, c, &[]), tipo)
        .unwrap_or_else(|| panic!("o tabuleiro {l} por {c} tem cobertura"))
        .len() as i64
}

/// Quantas casas tem o tabuleiro cheio de `l` por `c`.
fn casas(l: i32, c: i32) -> i64 {
    tabuleiro(l, c, &[]).len() as i64
}

/// Quantos jeitos de cobrir a faixa de 2 por `n` com dominós.
fn faixa(n: i32) -> i64 {
    jeitos(&tabuleiro(2, n, &[]), &DOMINO) as i64
}

// ---------------------------------------------------------------------------------------------------------------
// Os problemas da aula
// ---------------------------------------------------------------------------------------------------------------

/// Os cantos escuros do tabuleiro de `l` por `c` (o de cima, à esquerda, é sempre escuro): em lados pares são só dois,
/// opostos; só em lados ímpares os quatro cantos são escuros.
fn cantos_escuros(l: i32, c: i32) -> Vec<Casa> {
    [(0, 0), (0, c - 1), (l - 1, 0), (l - 1, c - 1)]
        .into_iter()
        .filter(|(i, j)| (i + j) % 2 == 0)
        .fold(Vec::new(), |mut v, canto| {
            if !v.contains(&canto) {
                v.push(canto);
            }
            v
        })
}

/// O 4 por 4 sem os dois cantos escuros, que são opostos (a incógnita variada da exposição).
fn quatro_sem_cantos() -> Casas {
    tabuleiro(4, 4, &cantos_escuros(4, 4))
}

/// `v-sem-vizinha`: o 5 por 5 sem a casa ao lado de um canto.
fn sem_vizinha() -> Casas {
    tabuleiro(5, 5, &[(0, 1)])
}

/// `p-faltam`: as 5 peças já colocadas no 4 por 9: as 3 deitadas da fileira de cima e 2 deitadas no começo da segunda.
fn colocadas() -> Vec<Vec<Casa>> {
    let mut v: Vec<Vec<Casa>> = [0, 3, 6]
        .iter()
        .map(|j| vec![(0, *j), (0, j + 1), (0, j + 2)])
        .collect();
    v.extend([0, 3].iter().map(|j| vec![(1, *j), (1, j + 1), (1, j + 2)]));
    v
}

/// As casas do 4 por 9 que ainda estão livres em `p-faltam`.
fn livres_do_faltam() -> Casas {
    let ocupadas: Vec<Casa> = colocadas().into_iter().flatten().collect();
    tabuleiro(4, 9, &ocupadas)
}

/// O número da tabela de 3 por 4 na casa `(l, c)` (1 a 12, linha por linha).
fn numero_da_casa((l, c): Casa) -> i64 {
    i64::from(l * 4 + c + 1)
}

/// Os pares de números vizinhos de cada cobertura da tabela de 3 por 4 por dominós que contém os `fixos`.
fn pareamentos(fixos: &[(i64, i64)]) -> Vec<Vec<(i64, i64)>> {
    coberturas(&tabuleiro(3, 4, &[]), &DOMINO)
        .into_iter()
        .map(|cobertura| {
            cobertura
                .iter()
                .map(|par| {
                    let (a, b) = (numero_da_casa(par[0]), numero_da_casa(par[1]));
                    (a.min(b), a.max(b))
                })
                .collect::<Vec<_>>()
        })
        .filter(|pares| fixos.iter().all(|f| pares.contains(f)))
        .collect()
}

/// Os números vizinhos de `n` na tabela de 3 por 4 (lado a lado ou em cima e embaixo).
fn vizinhos(n: i64) -> Vec<i64> {
    let tabela = tabuleiro(3, 4, &[]);
    let casa = tabela
        .iter()
        .find(|c| numero_da_casa(**c) == n)
        .expect("n está na tabela");
    tabela
        .iter()
        .filter(|c| (c.0 - casa.0).abs() + (c.1 - casa.1).abs() == 1)
        .map(|c| numero_da_casa(*c))
        .collect()
}

/// Os pares já fixados de `p-pares`.
const FIXOS: [(i64, i64); 2] = [(1, 5), (7, 11)];

/// Com quem fica o 9 em `p-pares`: o parceiro dele na única cobertura que contém os pares fixados.
fn parceiro_do_nove() -> i64 {
    let unica = so_um(pareamentos(&FIXOS));
    unica
        .iter()
        .find_map(|(a, b)| match (*a == 9, *b == 9) {
            (true, _) => Some(*b),
            (_, true) => Some(*a),
            _ => None,
        })
        .expect("o 9 está em algum par")
}

/// A área, em meias casas, de `q` quadrados (uma casa cada) e `t` triângulos (meia casa cada).
fn area_em_meias(q: i64, t: i64) -> i64 {
    2 * q + t
}

/// Todos os (quadrados, triângulos) com `pecas` peças e área de `area` meias casas.
fn quadrados_e_triangulos_de(pecas: i64, area: i64) -> Vec<(i64, i64)> {
    (0..=pecas)
        .filter(|q| area_em_meias(*q, pecas - q) == area)
        .map(|q| (q, pecas - q))
        .collect()
}

/// `p-quadrados-e-triangulos`: (quadrados, triângulos) com 14 peças que juntas têm a área do 2 por 5.
fn quadrados_e_triangulos() -> (i64, i64) {
    so_um(quadrados_e_triangulos_de(14, 2 * casas(2, 5)))
}

/// `v-fileiras`: as larguras `c` de 1 a 30 em que o tabuleiro de 3 fileiras tem uma cobertura de 12 dominós.
fn larguras_com(dominos: i64) -> Vec<i64> {
    (1..=30)
        .filter(|c| {
            alguma(&tabuleiro(3, *c, &[]), &DOMINO).is_some_and(|x| x.len() as i64 == dominos)
        })
        .map(i64::from)
        .collect()
}

/// `v-regra`: uma conta de M e N (a alternativa) em `f64`, para comparar com as peças de cada cobertura.
type ContaMN = fn(f64, f64) -> f64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, ContaMN, Option<&str>); 5] = [
    ("M × N", |m, n| m * n, Some(OUTRA)),
    ("M + N", |m, n| m + n, None),
    ("M × N ÷ 2", |m, n| m * n / 2.0, None),
    ("(M + N) ÷ 2", |m, n| (m + n) / 2.0, None),
    ("M × N ÷ 4", |m, n| m * n / 4.0, None),
];

/// As alternativas de `v-sem-vizinha`, na ordem do JSON (o `None` é a "Nenhum número").
const SEM_VIZINHA: [ItemSemSolucao; 5] = [
    ("12", Some(12), Some(SO_AREA)),
    ("24", Some(24), Some(OUTRA)),
    (
        "Nenhum número: sobram 13 casas escuras e 11 claras",
        None,
        None,
    ),
    ("11", Some(11), None),
    ("13", Some(13), None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-sem-vizinha`: as cores do 5 por 5 sem a vizinha do canto não fecham.
    SemVizinha,
    /// `v-regra`: a conta do número de dominós de um tabuleiro de M por N.
    Regra,
}
use Especifico::{Regra, SemVizinha};

fn casos() -> Vec<Linha<Especifico>> {
    let cheio = |l, c| tabuleiro(l, c, &[]);
    let sem_cantos = tabuleiro(6, 6, &cantos_escuros(6, 6));
    vec![
        // Revisão: as peças da exposição.
        (
            "r-4-vezes-6",
            vec!["4 × 6"],
            Conta {
                valor: casas(4, 6),
                metodo: 4 * 6,
            },
        ),
        (
            "r-6-por-2",
            vec!["6 ÷ 2"],
            Conta {
                valor: pecas(1, 6, &DOMINO),
                metodo: 6 / 2,
            },
        ),
        (
            "r-3-mais-2",
            vec!["3 + 2"],
            Conta {
                valor: faixa(4),
                metodo: faixa(3) + faixa(2),
            },
        ),
        // Exploração.
        (
            "ex-dominos",
            vec!["6 por 7"],
            Num {
                valor: pecas(6, 7, &DOMINO),
                metodo: 6 * 7 / 2,
                erros: vec![(OUTRA, casas(6, 7))],
            },
        ),
        (
            "ex-escuras",
            vec!["5 por 5", "cantos escuros"],
            Num {
                valor: cores(&cheio(5, 5)).0,
                // Três fileiras com 3 escuras e duas com 2.
                metodo: 3 * 3 + 2 * 2,
                erros: vec![(METADE, casas(5, 5) / 2)],
            },
        ),
        (
            "ex-sem-cantos",
            vec![
                "6 por 6",
                "com o canto de cima, à esquerda, escuro",
                "tiram-se os dois cantos escuros",
            ],
            Num {
                valor: cores(&sem_cantos).0,
                metodo: cores(&cheio(6, 6)).0 - 2,
                erros: vec![
                    (OCUPADAS, cores(&cheio(6, 6)).0),
                    (METADE, sem_cantos.len() as i64 / 2),
                ],
            },
        ),
        (
            "ex-maneiras",
            vec!["faixa de 2 por 5"],
            Num {
                valor: faixa(5),
                metodo: faixa(4) + faixa(3),
                erros: vec![(OUTRA, pecas(2, 5, &DOMINO))],
            },
        ),
        // Variação.
        (
            "v-oito",
            vec!["8 por 8"],
            Num {
                valor: pecas(8, 8, &DOMINO),
                metodo: 8 * 8 / 2,
                erros: vec![(OUTRA, casas(8, 8))],
            },
        ),
        (
            "v-pecas-em-l",
            vec!["em forma de L", "3 casas", "faixa de 2 por 6"],
            Num {
                // Toda cobertura por L da faixa tem o mesmo número de peças.
                valor: {
                    let todas = coberturas(&cheio(2, 6), &ELE3);
                    assert!(!todas.is_empty());
                    so_um(
                        todas
                            .iter()
                            .map(|c| c.len() as i64)
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .collect(),
                    )
                },
                metodo: 2 * 6 / 3,
                erros: vec![(OUTRA, casas(2, 6))],
            },
        ),
        (
            "v-sem-vizinha",
            vec!["5 por 5", "cantos escuros", "ao lado de um canto"],
            Proprio(SemVizinha),
        ),
        (
            "v-uma-fileira",
            vec!["uma fileira só", "10 casas"],
            Num {
                valor: jeitos(&cheio(1, 10), &DOMINO) as i64,
                // Numa fileira só, o dominó só cabe deitado.
                metodo: jeitos(&cheio(1, 10), &DOMINO[..1]) as i64,
                erros: vec![(OUTRA, pecas(1, 10, &DOMINO))],
            },
        ),
        (
            "v-fileiras",
            vec!["3 fileiras iguais", "12 dominós"],
            Num {
                valor: so_um(larguras_com(12)),
                metodo: 12 * 2 / 3,
                erros: vec![(OUTRA, 12 / 3)],
            },
        ),
        (
            "v-regra",
            vec!["M por N casas", "M × N par"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-sete-por-quatro",
            vec!["7 por 4"],
            Num {
                valor: pecas(7, 4, &DOMINO),
                metodo: 7 * 4 / 2,
                erros: vec![(OUTRA, casas(7, 4))],
            },
        ),
        // Saída.
        (
            "s-tres-por-dez",
            vec!["3 por 10"],
            Num {
                valor: pecas(3, 10, &DOMINO),
                metodo: 3 * 10 / 2,
                erros: vec![(OUTRA, casas(3, 10))],
            },
        ),
        (
            "s-escuras",
            vec!["7 por 7", "cantos escuros"],
            Num {
                valor: cores(&cheio(7, 7)).0,
                // Quatro fileiras com 4 escuras e três com 3.
                metodo: 4 * 4 + 3 * 3,
                erros: vec![(METADE, casas(7, 7) / 2)],
            },
        ),
        (
            "s-maneiras",
            vec!["faixa de 2 por 6"],
            Num {
                valor: faixa(6),
                metodo: faixa(5) + faixa(4),
                erros: vec![(OUTRA, pecas(2, 6, &DOMINO))],
            },
        ),
        // Prática.
        (
            "p-faltam",
            vec!["4 por 9", "peças retas de 3 casas", "5 peças"],
            Num {
                valor: alguma(&livres_do_faltam(), &RETA3)
                    .expect("dá para completar")
                    .len() as i64,
                metodo: (casas(4, 9) - 5 * 3) / 3,
                erros: vec![
                    (OCUPADAS, casas(4, 9) / 3),
                    (OUTRA, livres_do_faltam().len() as i64),
                ],
            },
        ),
        (
            "p-pares",
            vec![
                "1 a 12",
                "3 fileiras de 4",
                "O 1 já está com o 5",
                "o 7 com o 11",
            ],
            Num {
                valor: parceiro_do_nove(),
                // Dos vizinhos do 9, só o 10 não está num par fixado.
                metodo: so_um(
                    vizinhos(9)
                        .into_iter()
                        .filter(|v| !FIXOS.iter().any(|(a, b)| a == v || b == v))
                        .collect(),
                ),
                erros: vec![(
                    OCUPADAS,
                    so_um(
                        vizinhos(9)
                            .into_iter()
                            .filter(|v| FIXOS.iter().any(|(a, b)| a == v || b == v))
                            .collect(),
                    ),
                )],
            },
        ),
        (
            "p-quadrados-e-triangulos",
            vec!["14 peças", "2 por 5"],
            Num {
                valor: quadrados_e_triangulos().1,
                // Se as 14 fossem quadrados, sobrariam 14 − 10 casas; cada triângulo no lugar de um quadrado tira meia.
                metodo: (14 - casas(2, 5)) * 2,
                erros: vec![(OUTRA, quadrados_e_triangulos().0)],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        SemVizinha => erros_dos_itens_sem_solucao(&SEM_VIZINHA),
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    confere_gabaritos(aula, &casos(), |p, _, caso| match caso {
        SemVizinha => {
            // As cores não fecham (13 escuras e 11 claras) e a busca não acha cobertura nenhuma.
            let tab = sem_vizinha();
            assert_eq!(cores(&tab), (13, 11));
            assert_eq!(jeitos(&tab, &DOMINO), 0);
            confere_sem_solucao(p, &SEM_VIZINHA, alguma(&tab, &DOMINO).is_some(), |n| {
                alguma(&tab, &DOMINO).is_some_and(|c| c.len() as i64 == n)
            });
        }
        Regra => {
            // Só a correta acerta em todo tabuleiro de M por N (de 1 a 6) com M × N par.
            confere_formulas(p, &REGRA, |conta| {
                (1..=6).all(|m| {
                    (1..=6)
                        .filter(|n| (m * n) % 2 == 0)
                        .all(|n| conta(f64::from(m), f64::from(n)) == pecas(m, n, &DOMINO) as f64)
                })
            });
        }
    });
    explicacoes_das_contas(aula);
}

/// As explicações das contas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &olimpic_core::aula::Aula) {
    let ex = |id: &str, trecho: String| confere_explicacao(aula, id, trecho);
    ex(
        "r-4-vezes-6",
        format!("4 × 5 = {} e {} + 4 = {}", 4 * 5, 4 * 5, casas(4, 6)),
    );
    ex(
        "r-6-por-2",
        format!("2 + 2 + 2 = 6, então 6 ÷ 2 = {}", pecas(1, 6, &DOMINO)),
    );
    ex("r-3-mais-2", format!("3 + 2 = {}", faixa(4)));
    ex(
        "ex-dominos",
        format!(
            "6 × 7 = {} casas, e {} ÷ 2 = {}",
            casas(6, 7),
            casas(6, 7),
            pecas(6, 7, &DOMINO)
        ),
    );
    ex(
        "ex-escuras",
        format!("{} + {} = {}", 3 * 3, 2 * 2, cores(&tabuleiro(5, 5, &[])).0),
    );
    let sem_cantos = tabuleiro(6, 6, &cantos_escuros(6, 6));
    // Tirar o outro par de cantos (claros) deixaria as 18 escuras: por isso o enunciado diz qual par sai.
    assert_eq!(
        cores(&tabuleiro(6, 6, &[(0, 5), (5, 0)])).0,
        cores(&tabuleiro(6, 6, &[])).0
    );
    ex(
        "ex-sem-cantos",
        format!(
            "{} casas escuras, e os dois cantos tirados são escuros: {} − 2 = {}",
            cores(&tabuleiro(6, 6, &[])).0,
            cores(&tabuleiro(6, 6, &[])).0,
            cores(&sem_cantos).0
        ),
    );
    ex(
        "ex-maneiras",
        format!(
            "a faixa de 2 por 4 tem {} jeitos e a de 2 por 3 tem {} jeitos, e {} + {} = {}",
            faixa(4),
            faixa(3),
            faixa(4),
            faixa(3),
            faixa(5)
        ),
    );
    ex(
        "v-oito",
        format!(
            "8 × 8 = {} casas, e {} ÷ 2 = {}",
            casas(8, 8),
            casas(8, 8),
            pecas(8, 8, &DOMINO)
        ),
    );
    ex(
        "v-pecas-em-l",
        format!(
            "2 × 6 = {} casas, e {} ÷ 3 = {}",
            casas(2, 6),
            casas(2, 6),
            pecas(2, 6, &ELE3)
        ),
    );
    ex(
        "v-sem-vizinha",
        "Nenhum número: sobram 13 casas escuras e 11 claras".to_string(),
    );
    ex(
        "v-uma-fileira",
        format!("os {} dominós ficam todos deitados", pecas(1, 10, &DOMINO)),
    );
    ex(
        "v-fileiras",
        format!(
            "12 × 2 = {} casas, e {} ÷ 3 = {}",
            12 * 2,
            12 * 2,
            so_um(larguras_com(12))
        ),
    );
    ex(
        "v-regra",
        "o tabuleiro tem M × N casas, e cada dominó cobre 2".to_string(),
    );
    ex(
        "sv-sete-por-quatro",
        format!(
            "7 × 4 = {} casas, e {} ÷ 2 = {}",
            casas(7, 4),
            casas(7, 4),
            pecas(7, 4, &DOMINO)
        ),
    );
    ex(
        "s-tres-por-dez",
        format!(
            "3 × 10 = {} casas, e {} ÷ 2 = {}",
            casas(3, 10),
            casas(3, 10),
            pecas(3, 10, &DOMINO)
        ),
    );
    ex(
        "s-escuras",
        format!("{} + {} = {}", 4 * 4, 3 * 3, cores(&tabuleiro(7, 7, &[])).0),
    );
    ex(
        "s-maneiras",
        format!(
            "a faixa de 2 por 5 tem {} jeitos e a de 2 por 4 tem {} jeitos, e {} + {} = {}",
            faixa(5),
            faixa(4),
            faixa(5),
            faixa(4),
            faixa(6)
        ),
    );
    ex(
        "p-faltam",
        format!(
            "4 × 9 = {} casas, as 5 peças cobrem {} e sobram {}, e {} ÷ 3 = {} peças",
            casas(4, 9),
            5 * 3,
            livres_do_faltam().len(),
            livres_do_faltam().len(),
            alguma(&livres_do_faltam(), &RETA3).expect("dá").len()
        ),
    );
    ex(
        "p-pares",
        format!(
            "os vizinhos do 9 são o {} e o {}",
            vizinhos(9)[0],
            vizinhos(9)[1]
        ),
    );
    let (q, t) = quadrados_e_triangulos();
    ex(
        "p-quadrados-e-triangulos",
        format!(
            "{} quadrados cobririam {} casas, {} a mais que as {} do tabuleiro, e cada triângulo no lugar de um quadrado tira meia casa, então {} × 2 = {} triângulos",
            q + t,
            q + t,
            q + t - casas(2, 5),
            casas(2, 5),
            q + t - casas(2, 5),
            t
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 20);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: o 4 por 6 com dominós.
    let tab = tabuleiro(4, 6, &[]);
    let area = tab.len() as i64;
    let dominos = pecas(4, 6, &DOMINO);
    assert_eq!(area, 4 * 6);
    assert_eq!(dominos, area / 2);
    let por_fileira = pecas(1, 6, &DOMINO);
    assert_eq!(dominos, 4 * por_fileira);
    let (escuras, claras) = cores(&tab);
    assert_eq!(escuras, claras);
    assert_eq!(escuras, dominos);
    // Quando não dá: o 4 por 4 sem os dois cantos escuros (só dois cantos opostos são escuros em lado par; os outros
    // dois são claros, e sem eles as cores se desfazem de outro jeito).
    assert_eq!(cantos_escuros(4, 4), [(0, 0), (3, 3)]);
    assert_eq!(cantos_escuros(6, 6), [(0, 0), (5, 5)]);
    assert_eq!(cantos_escuros(5, 5).len(), 4);
    assert_eq!(cantos_escuros(7, 7).len(), 4);
    let sem = quatro_sem_cantos();
    let (sem_escuras, sem_claras) = cores(&sem);
    assert_eq!(jeitos(&sem, &DOMINO), 0);
    assert!(alguma(&sem, &DOMINO).is_none());
    let (inteiro_escuras, _) = cores(&tabuleiro(4, 4, &[]));
    assert_eq!(sem_escuras, inteiro_escuras - 2);
    assert_ne!(sem_escuras, sem_claras);
    // O par claro de cantos daria 8 escuras e 6 claras: a ordem das cores muda, então a aula diz qual par sai.
    assert_eq!(cores(&tabuleiro(4, 4, &[(0, 3), (3, 0)])), (8, 6));
    assert_eq!(cores(&sem), (6, 8));
    let pela_area = sem.len() as i64 / 2;
    // Segundo exemplo: a faixa de 2 por 4.
    let (j4, j3, j2) = (faixa(4), faixa(3), faixa(2));
    // Em cada caso, a primeira coluna leva um dominó em pé ou dois deitados (a divisão da primeira casa).
    let primeira = *tabuleiro(2, 4, &[]).iter().next().expect("tem casas");
    let tab24 = tabuleiro(2, 4, &[]);
    let casos_da_primeira: Vec<_> = DOMINO
        .iter()
        .filter_map(|p| encaixe(&tab24, primeira, p))
        .collect();
    assert_eq!(casos_da_primeira.len(), 2);
    assert_eq!(j4, j3 + j2);

    confere_falas(
        &falas,
        &[
            format!("O tabuleiro tem 4 × 6 = {area} casas"),
            format!("então são {area} ÷ 2 = {dominos} dominós"),
            format!("cabem 6 ÷ 2 = {por_fileira} dominós deitados"),
            format!("São 4 fileiras, então 4 × {por_fileira} = {dominos} dominós"),
            format!("Ficam {escuras} escuras e {claras} claras"),
            format!("são {dominos} dominós"),
            format!(
                "Sobram 16 − 2 = {} casas, e pela área seriam {} ÷ 2 = {pela_area} dominós",
                sem.len(),
                sem.len()
            ),
            format!("sobram {inteiro_escuras} − 2 = {sem_escuras} escuras e {sem_claras} claras"),
            format!("precisariam de {pela_area} casas de cada cor"),
            format!("sobra uma faixa de 2 por 3, que tem {j3} jeitos"),
            format!("sobra uma faixa de 2 por 2, com {j2} jeitos. Então {j3} + {j2} = {j4} jeitos"),
        ],
    );
    // A revisão guarda as peças: 4 × 6, 6 ÷ 2 e 3 + 2.
    confere_pecas_da_revisao(aula, "Essas contas aparecem já, já, num tabuleiro");

    confere_quadro(aula, "q-ancora-1", "4 por 6 com dominós: quantos?");
    confere_quadro(aula, "q-ancora-2", &format!("{dominos} dominós"));
    confere_quadro(
        aula,
        "q-sem-cantos",
        &format!("4 por 4 sem os cantos escuros: {sem_escuras} escuras e {sem_claras} claras"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("2 por 4: {j3} + {j2} = {j4} jeitos"),
    );
    confere_quadro(
        aula,
        "q-area",
        &format!("4 × 6 = {area}; {area} ÷ 2 = {dominos}"),
    );
    confere_quadro(
        aula,
        "q-fileiras",
        &format!("6 ÷ 2 = {por_fileira} por fileira; 4 × {por_fileira} = {dominos}"),
    );
    confere_quadro(
        aula,
        "q-cores",
        &format!("{escuras} escuras e {claras} claras: 1 de cada por dominó"),
    );
    confere_quadro(aula, "q-cuidado", "área certa não basta: veja as cores");
    // v-sem-vizinha: o 5 por 5 sem a vizinha do canto.
    let (v_escuras, v_claras) = cores(&sem_vizinha());
    confere_quadro(
        aula,
        "q-var-vizinha",
        &format!("5 por 5 sem a vizinha do canto: {v_escuras} e {v_claras}"),
    );
    // v-pecas-em-l: 12 casas, 3 por peça.
    confere_quadro(
        aula,
        "q-var-l",
        &format!("peças em L: {} ÷ 3 = {}", casas(2, 6), pecas(2, 6, &ELE3)),
    );
    confere_quadro(aula, "q-sint-1", "peças = casas ÷ casas de cada peça");
    confere_quadro(
        aula,
        "q-sint-2",
        "dominó: 1 escura e 1 clara; cores diferentes, não dá",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-oito",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pecas-em-l",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sem-vizinha",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-uma-fileira",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fileiras",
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
            ("p-faltam", "ref-obm-2023-n1-q2"),
            ("p-pares", "ref-opm-2022-q6"),
            ("p-quadrados-e-triangulos", "ref-obmep-2023-n1-q9"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // Só para conferir a estrutura citada nas observações (nada disso aparece na aula).
    // OBM 2023 Q2: o 6 por 9 tem 18 peças retas de 3 casas e, com 6 colocadas, faltam 12.
    let todas = pecas(6, 9, &RETA3);
    assert_eq!(todas, 18);
    assert_eq!(todas - 6, 12);
    // OBMEP 2023 Q9: com 8 quadrados e 9 triângulos (dois triângulos formam um quadrado), a área é 8 + 9 ÷ 2 casas,
    // ou 25 meias casas, e só 8 e 9 fecham 17 peças com essa área: o método da prática (peças e área) é o da questão.
    let area = area_em_meias(8, 9);
    assert_eq!(area, 25);
    assert_eq!(quadrados_e_triangulos_de(17, area), [(8, 9)]);
    // Com 9 triângulos (número ímpar) a área não é um número inteiro de casas: nenhum tabuleiro de lados inteiros com
    // essa área, ao contrário da prática, cujo 2 por 5 tem 10 casas e dá um número par de triângulos.
    assert_eq!(area % 2, 1);
    let (_, triangulos_da_pratica) = quadrados_e_triangulos();
    assert_eq!(triangulos_da_pratica % 2, 0);
}
