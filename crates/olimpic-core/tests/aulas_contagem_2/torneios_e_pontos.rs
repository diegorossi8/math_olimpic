//! `aulas/torneios-e-pontos.json`: torneios em que todos jogam contra todos. O gabarito sai da enumeração das partidas
//! (`combinacoes`) e dos resultados (`tuplas`, só até 5 times: 6 times já seriam 14 milhões de torneios) e do método da
//! aula: N × (N − 1) ÷ 2 partidas e soma dos pontos = 3 × partidas − empates. Para 6 e 8 times a regra é a provada na
//! enumeração, e torneios de exemplo montados à mão, somados por `pontos`, dão os valores da aula.

use crate::comum::aulas::Caso::{Alts, Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::i;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};
use std::collections::BTreeSet;

const ID: &str = "torneios-e-pontos";

const NAO_DIVIDE: &str = "e-nao-divide";
const A_SI_MESMO: &str = "e-conta-a-si-mesmo";
const EMPATE_TIRA_2: &str = "e-empate-tira-2";
const IGNORA: &str = "e-ignora-a-regra";

/// As partidas de um torneio de `n` times (todos contra todos, uma vez): cada par de times, na ordem dos índices.
fn partidas(n: usize) -> Vec<Vec<usize>> {
    combinacoes(&(0..n).collect::<Vec<_>>(), 2)
}

fn quantas(n: usize) -> i64 {
    partidas(n).len() as i64
}

/// Os pontos de cada time. `resultados[k]` é o resultado da k-ésima partida de `partidas(n)`: 0 = o 1º do par vence
/// (3 pontos), 1 = empate (1 ponto para cada), 2 = o 2º vence.
fn pontos(n: usize, resultados: &[usize]) -> Vec<i64> {
    let mut p = vec![0; n];
    for (jogo, r) in partidas(n).iter().zip(resultados) {
        match r {
            0 => p[jogo[0]] += 3,
            1 => {
                p[jogo[0]] += 1;
                p[jogo[1]] += 1;
            }
            _ => p[jogo[1]] += 3,
        }
    }
    p
}

/// Todos os resultados possíveis de um torneio de `n` times (só `n ≤ 5`).
fn torneios(n: usize) -> Vec<Vec<usize>> {
    assert!(n <= 5, "enumerar mais de 5 times é grande demais");
    tuplas(&vec![3; partidas(n).len()])
}

fn empates(resultados: &[usize]) -> i64 {
    resultados.iter().filter(|r| **r == 1).count() as i64
}

fn soma(n: usize, resultados: &[usize]) -> i64 {
    pontos(n, resultados).iter().sum()
}

/// Um torneio de exemplo: as primeiras `empates` partidas empatam e as outras têm vencedor (o 1º do par).
fn exemplo(n: usize, empates: usize) -> Vec<usize> {
    (0..partidas(n).len())
        .map(|k| usize::from(k < empates))
        .collect()
}

/// A soma dos pontos de `s-vitorias` (6 times).
const SOMA_VITORIAS: i64 = 37;

/// Os empates de um torneio de `n` times cuja soma dos pontos é `soma_pedida` (os do torneio de exemplo, `exemplo`).
fn empates_da_soma(n: usize, soma_pedida: i64) -> i64 {
    so_um(
        (0..=partidas(n).len())
            .filter(|e| soma(n, &exemplo(n, *e)) == soma_pedida)
            .map(i)
            .collect(),
    )
}

/// A regra dos pontos, provada por enumeração de 3 a 5 times: a soma é 3 × partidas − empates, e portanto vai de
/// 2 × partidas (todas empatadas) a 3 × partidas (nenhum empate).
fn confere_regra_dos_pontos() {
    for n in 3..=5 {
        let jogos = quantas(n);
        let somas: BTreeSet<i64> = torneios(n).iter().map(|t| soma(n, t)).collect();
        for t in torneios(n) {
            assert_eq!(soma(n, &t), 3 * jogos - empates(&t));
        }
        assert_eq!(somas.first(), Some(&(2 * jogos)));
        assert_eq!(somas.last(), Some(&(3 * jogos)));
    }
}

/// O torneio de `p-mesma-pontuacao` e a roda: cada time vence os 2 times seguintes (índices em círculo).
fn roda(n: usize) -> Vec<usize> {
    partidas(n)
        .iter()
        .map(|jogo| if (jogo[1] - jogo[0]) % n <= 2 { 0 } else { 2 })
        .collect()
}

/// Os pontos, em ordem decrescente, de cada torneio da lista sem empates e com pontuações todas diferentes.
fn diferentes(n: usize) -> Vec<Vec<i64>> {
    torneios(n)
        .iter()
        .filter(|t| empates(t) == 0)
        .map(|t| {
            let mut p = pontos(n, t);
            p.sort_unstable_by(|a, b| b.cmp(a));
            p
        })
        .filter(|p| p.windows(2).all(|w| w[0] != w[1]))
        .collect()
}

/// `v-regra`: o número de partidas segundo a alternativa, como fração (numerador, denominador) para `N × N ÷ 2`.
type Fracao = fn(i64) -> (i64, i64);

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Fracao, Option<&str>); 5] = [
    ("N × (N − 1)", |n| (n * (n - 1), 1), Some(NAO_DIVIDE)),
    ("N × N ÷ 2", |n| (n * n, 2), Some(A_SI_MESMO)),
    ("N × (N − 1) ÷ 2", |n| (n * (n - 1), 2), None),
    ("N × 3", |n| (n * 3, 1), None),
    ("N + N − 1", |n| (n + n - 1, 1), None),
];

/// As alternativas de `v-pontos-demais`, na ordem do JSON (o `None` é a "Nenhum valor").
const PONTOS_DEMAIS: [(&str, Option<i64>, Option<&str>); 5] = [
    ("1", Some(1), None),
    ("2", Some(2), None),
    (
        "Nenhum valor: 6 partidas dão no máximo 6 × 3 = 18 pontos",
        None,
        None,
    ),
    ("4", Some(4), None),
    ("6", Some(6), None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-pontos-demais`: nenhum torneio de 4 times soma 20 pontos.
    PontosDemais,
    /// `v-regra`: N × (N − 1) ÷ 2.
    Regra,
}
use Especifico::{PontosDemais, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let oito = quantas(8);
    // O 1º torneio de 4 times cuja tabela é a de `p-tabela`: os empates de todos os que dão esses pontos.
    let tabela: BTreeSet<i64> = torneios(4)
        .iter()
        .filter(|t| pontos(4, t) == [7, 5, 4, 0])
        .map(|t| empates(t))
        .collect();
    let mesma: BTreeSet<i64> = torneios(5)
        .iter()
        .filter(|t| empates(t) == 0)
        .map(|t| pontos(5, t))
        .filter(|p| p.iter().all(|x| *x == p[0]))
        .map(|p| p[0])
        .collect();
    let segundo: BTreeSet<i64> = diferentes(5).iter().map(|p| p[1]).collect();
    vec![
        // Revisão: as peças da exposição.
        (
            "r-6-vezes-5",
            vec!["6 × 5"],
            Conta {
                valor: (0..6).flat_map(|_| 0..5).count() as i64,
                metodo: 6 * 5,
            },
        ),
        (
            "r-15-vezes-3",
            vec!["15 × 3"],
            Conta {
                valor: (0..15).flat_map(|_| 0..3).count() as i64,
                metodo: 15 * 3,
            },
        ),
        (
            "r-45-menos-41",
            vec!["45 − 41"],
            Conta {
                valor: (42..=45).count() as i64,
                metodo: 45 - 41,
            },
        ),
        // Exploração: 8 times.
        (
            "ex-cada-time",
            vec!["8 times", "cada time"],
            Num {
                valor: partidas(8).iter().filter(|p| p.contains(&0)).count() as i64,
                metodo: 8 - 1,
                // O erro: contar o próprio time entre os adversários, ou seja, um por time do torneio.
                erros: vec![(A_SI_MESMO, i(8))],
            },
        ),
        (
            "ex-partidas",
            vec!["8 times", "ao todo"],
            Num {
                valor: oito,
                // O método da lista em ordem: 7 + 6 + … + 1.
                metodo: (1..8).sum(),
                erros: vec![(NAO_DIVIDE, 8 * 7), (A_SI_MESMO, 8 * 8 / 2)],
            },
        ),
        (
            "ex-maximo-de-pontos",
            vec!["8 times", "maior soma possível"],
            Num {
                // Sem empates, todas as 28 partidas dão 3 pontos.
                valor: soma(8, &exemplo(8, 0)),
                metodo: oito * 3,
                erros: vec![(NAO_DIVIDE, 8 * 7 * 3)],
            },
        ),
        (
            "ex-empates",
            vec!["8 times", "78"],
            Num {
                // Os empates E tais que o torneio de exemplo com E empates soma 78.
                valor: so_um(
                    (0..=28)
                        .filter(|e| soma(8, &exemplo(8, *e)) == 78)
                        .map(i)
                        .collect(),
                ),
                metodo: oito * 3 - 78,
                erros: vec![(EMPATE_TIRA_2, (oito * 3 - 78) / 2)],
            },
        ),
        // Variação.
        (
            "v-dez-times",
            vec!["10 times"],
            Num {
                valor: quantas(10),
                metodo: 10 * 9 / 2,
                erros: vec![(NAO_DIVIDE, 10 * 9), (A_SI_MESMO, 10 * 10 / 2)],
            },
        ),
        (
            "v-ida-e-volta",
            vec!["5 times", "duas vezes", "ida", "volta"],
            Num {
                // Pares ordenados (mandante, visitante) de times diferentes.
                valor: tuplas(&[5, 5]).iter().filter(|t| t[0] != t[1]).count() as i64,
                metodo: 2 * quantas(5),
                erros: vec![(IGNORA, quantas(5))],
            },
        ),
        (
            "v-pontos-demais",
            vec!["4 times", "20"],
            Proprio(PontosDemais),
        ),
        (
            "v-tudo-empate",
            vec!["6 times", "todas as partidas empataram"],
            Num {
                valor: so_um(
                    pontos(6, &[1; 15])
                        .into_iter()
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect(),
                ),
                // Cada time joga 6 − 1 partidas e faz 1 ponto em cada empate.
                metodo: 6 - 1,
                // O erro: contar o próprio time entre os adversários, um ponto por time do torneio.
                erros: vec![(A_SI_MESMO, i(6))],
            },
        ),
        (
            "v-quantos-times",
            vec!["36 partidas"],
            Num {
                valor: so_um((2..=30).filter(|n| quantas(*n) == 36).map(i).collect()),
                // O método: N × (N − 1) = 2 × 36.
                metodo: so_um((2..=30).filter(|n| n * (n - 1) == 2 * 36).map(i).collect()),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["N times"], Proprio(Regra)),
        // Síntese.
        (
            "sv-doze-times",
            vec!["12 times"],
            Num {
                valor: quantas(12),
                metodo: 12 * 11 / 2,
                erros: vec![(NAO_DIVIDE, 12 * 11)],
            },
        ),
        // Saída.
        (
            "s-sete-times",
            vec!["7 times"],
            Num {
                valor: quantas(7),
                metodo: 7 * 6 / 2,
                erros: vec![(NAO_DIVIDE, 7 * 6)],
            },
        ),
        (
            "s-soma-com-empates",
            vec!["5 times", "3 empates"],
            Num {
                valor: so_um(
                    torneios(5)
                        .iter()
                        .filter(|t| empates(t) == 3)
                        .map(|t| soma(5, t))
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect(),
                ),
                metodo: 3 * quantas(5) - 3,
                erros: vec![(EMPATE_TIRA_2, 3 * quantas(5) - 2 * 3)],
            },
        ),
        (
            "s-vitorias",
            vec!["6 times", "37"],
            Num {
                // Os empates E do torneio de exemplo que soma 37; o resto das partidas tem vencedor.
                valor: quantas(6) - empates_da_soma(6, SOMA_VITORIAS),
                metodo: quantas(6) - (3 * quantas(6) - SOMA_VITORIAS),
                erros: vec![
                    // O empate tirou 2 pontos (e não 1): a conta dos empates sai pela metade.
                    (
                        EMPATE_TIRA_2,
                        quantas(6) - (3 * quantas(6) - SOMA_VITORIAS) / 2,
                    ),
                    // Responde os empates, e não as partidas com vencedor.
                    (IGNORA, empates_da_soma(6, SOMA_VITORIAS)),
                ],
            },
        ),
        // Prática.
        (
            "p-tabela",
            vec!["4 times", "7 pontos", "5", "4", "0", "empatadas"],
            Alts {
                valor: so_um(tabela.iter().copied().collect()),
                metodo: 3 * quantas(4) - (7 + 5 + 4),
                alternativas: vec![
                    (quantas(4), None),
                    // O empate tirou 2 pontos (e não 1): metade dos empates.
                    ((3 * quantas(4) - (7 + 5 + 4)) / 2, Some(EMPATE_TIRA_2)),
                    // Responde as partidas com vencedor, e não as empatadas.
                    (quantas(4) - (3 * quantas(4) - (7 + 5 + 4)), Some(IGNORA)),
                    (2, None),
                    (3, None),
                ],
            },
        ),
        (
            "p-mesma-pontuacao",
            vec!["5 times", "não houve empates", "mesma pontuação"],
            Num {
                valor: so_um(mesma.iter().copied().collect()),
                metodo: 3 * quantas(5) / 5,
                erros: vec![],
            },
        ),
        (
            "p-segundo-colocado",
            vec![
                "5 times",
                "não houve empates",
                "pontuações diferentes",
                "segundo colocado",
            ],
            Num {
                valor: so_um(segundo.iter().copied().collect()),
                // O método: sem empates há 10 vitórias, e 5 números diferentes de 0 a 4 que somam 10 são 0, 1, 2, 3 e
                // 4: o segundo colocado tem 3 vitórias.
                metodo: {
                    let vitorias: Vec<i64> = (0..=4).rev().collect();
                    assert_eq!(vitorias.iter().sum::<i64>(), quantas(5));
                    3 * vitorias[1]
                },
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        PontosDemais => vec![],
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_regra_dos_pontos();
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        PontosDemais => {
            // Nenhum dos 729 torneios de 4 times soma 20, e nenhuma quantidade de empates serve.
            assert_eq!(torneios(4).len(), 729);
            assert!(torneios(4).iter().all(|t| soma(4, t) != 20));
            confere_gabarito(p, None);
            confere_formulas(p, &PONTOS_DEMAIS, |dito| dito.is_none());
        }
        Regra => {
            // Só a correta dá o número de partidas de 2 a 12 times (comparando como fração).
            confere_formulas(p, &REGRA, |conta| {
                (2..=12).all(|n| {
                    let (num, den) = conta(n as i64);
                    num == den * quantas(n)
                })
            });
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// A explicação de "N × (N − 1) conta cada partida duas vezes": o produto e a metade dele, montados dos dados.
fn confere_metade(aula: &Aula, id: &str, n: usize) {
    let dobro = i(n) * i(n - 1);
    confere_explicacao(
        aula,
        id,
        format!(
            "{n} × {} = {dobro} conta cada partida duas vezes, e {dobro} ÷ 2 = {}",
            n - 1,
            quantas(n)
        ),
    );
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let oito = quantas(8);
    confere_explicacao(
        aula,
        "ex-cada-time",
        format!(
            "8 − 1 = {}",
            partidas(8).iter().filter(|p| p.contains(&0)).count()
        ),
    );
    confere_metade(aula, "ex-partidas", 8);
    confere_explicacao(
        aula,
        "ex-maximo-de-pontos",
        format!("{oito} × 3 = {}", soma(8, &exemplo(8, 0))),
    );
    confere_explicacao(
        aula,
        "ex-empates",
        format!("84 − 78 = {}", soma(8, &exemplo(8, 0)) - 78),
    );
    confere_metade(aula, "v-dez-times", 10);
    confere_explicacao(
        aula,
        "v-ida-e-volta",
        format!(
            "5 × 4 ÷ 2 = {} partidas de ida, e a volta repete todas: {} × 2 = {}",
            quantas(5),
            quantas(5),
            2 * quantas(5)
        ),
    );
    confere_explicacao(
        aula,
        "v-pontos-demais",
        format!(
            "{} partidas dão no máximo {} × 3 = {} pontos",
            quantas(4),
            quantas(4),
            3 * quantas(4)
        ),
    );
    confere_explicacao(aula, "v-tudo-empate", format!("6 − 1 = {} partidas", 6 - 1));
    confere_explicacao(
        aula,
        "v-quantos-times",
        format!("9 × 8 ÷ 2 = {}", quantas(9)),
    );
    confere_metade(aula, "sv-doze-times", 12);
    confere_metade(aula, "s-sete-times", 7);
    confere_explicacao(
        aula,
        "s-soma-com-empates",
        format!(
            "são {} partidas, que dariam {} pontos, e cada empate tira 1: {} − 3 = {}",
            quantas(5),
            3 * quantas(5),
            3 * quantas(5),
            soma(5, &exemplo(5, 3))
        ),
    );
    let seis = quantas(6);
    let empatadas = empates_da_soma(6, SOMA_VITORIAS);
    confere_explicacao(
        aula,
        "s-vitorias",
        format!(
            "{seis} partidas dariam {} pontos, faltam {}, então {empatadas} empates e {seis} − {empatadas} = {} com vencedor",
            3 * seis,
            3 * seis - SOMA_VITORIAS,
            seis - empatadas
        ),
    );
    confere_explicacao(
        aula,
        "p-tabela",
        format!(
            "as {} partidas dariam {} pontos e a soma foi 7 + 5 + 4 + 0 = {}, então {} − {} = {} partidas empataram",
            quantas(4),
            3 * quantas(4),
            7 + 5 + 4,
            3 * quantas(4),
            7 + 5 + 4,
            3 * quantas(4) - (7 + 5 + 4)
        ),
    );
    // p-mesma-pontuacao: a roda, em que cada time vence 2, dá 6 para todos.
    assert_eq!(pontos(5, &roda(5)), [6; 5]);
    confere_explicacao(
        aula,
        "p-mesma-pontuacao",
        format!(
            "são {} partidas e {} × 3 = {} pontos para 5 times, e {} ÷ 5 = {} pontos cada",
            quantas(5),
            quantas(5),
            3 * quantas(5),
            3 * quantas(5),
            3 * quantas(5) / 5
        ),
    );
    // p-segundo-colocado: cada time tem de 0 a 4 vitórias; 5 números diferentes nessa faixa só podem ser 0, 1, 2, 3, 4.
    let maximo = 5 - 1;
    confere_explicacao(
        aula,
        "p-segundo-colocado",
        format!(
            "cada time tem de 0 a {maximo} vitórias, e 5 números diferentes de 0 a {maximo} só podem ser {}, então o segundo tem 3 vitórias: {} pontos",
            lista(&[0, 1, 2, 3, 4], "e"),
            3 * 3
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 18);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    confere_regra_dos_pontos();

    // Âncora: 6 times.
    let n = 6;
    let jogos = quantas(n);
    let casas = i(n * n);
    let sem_diagonal = casas - i(n);
    assert_eq!(sem_diagonal / 2, jogos);
    // A lista em ordem: os novos adversários de cada time, do 1º ao penúltimo.
    let novos: Vec<usize> = (0..n - 1)
        .map(|t| partidas(n).iter().filter(|p| p[0] == t).count())
        .collect();
    assert_eq!(novos.iter().sum::<usize>() as i64, jogos);
    let pontas = i(n) * i(n - 1);
    // Os extremos da soma dos pontos, conferidos por torneios de exemplo de 6 times: todas empatadas e nenhuma.
    let minimo = soma(n, &exemplo(n, jogos as usize));
    let maximo = soma(n, &exemplo(n, 0));
    assert_eq!((minimo, maximo), (jogos * 2, jogos * 3));
    // O segundo exemplo: soma 41, com 4 empates.
    let quatro = soma(n, &exemplo(n, 4));
    assert_eq!(quatro, 41);

    confere_falas(
        &falas,
        &[
            format!("{n} × {n} = {casas} casas"),
            format!("{casas} − {n} = {sem_diagonal} casas"),
            format!("Então {sem_diagonal} ÷ 2 = {jogos} partidas"),
            format!(
                "{} = {jogos}",
                unidos(
                    &novos.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
                    " + "
                )
            ),
            format!(
                "Cada time joga {} partidas: {n} × {} = {pontas} pontas de partida",
                n - 1,
                n - 1
            ),
            format!(
                "Cuidado: {n} × {} = {pontas} conta cada partida duas vezes",
                n - 1
            ),
            format!("E {n} × {n} = {casas} inclui o time contra ele mesmo"),
            "saem 1 + 1 = 2 pontos".to_string(),
            format!(
                "a soma dos pontos dos {n} times vai de {jogos} × 2 = {minimo} até {jogos} × 3 = {maximo}"
            ),
            format!("Cada empate tira 1 ponto dos {maximo} possíveis"),
            format!(
                "Então houve {maximo} − {quatro} = {} empates",
                maximo - quatro
            ),
            "8 times, todos contra todos".to_string(),
        ],
    );
    // A revisão guarda as peças: 30 (as pontas), 45 (o máximo de pontos) e 4 (os empates).
    confere_pecas_da_revisao(
        aula,
        &format!(
            "Guarde {pontas}, {maximo} e {}: esses números aparecem",
            maximo - quatro
        ),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{n} times, todos contra todos: quantas partidas?"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{jogos} partidas"));
    confere_quadro(
        aula,
        "q-pontos",
        &format!("soma dos pontos: de {jogos} × 2 = {minimo} a {jogos} × 3 = {maximo}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "soma {quatro} → {maximo} − {quatro} = {} empates",
            maximo - quatro
        ),
    );
    confere_quadro(
        aula,
        "q-tabela",
        &format!(
            "{n} × {n} = {casas}; sem a diagonal, {sem_diagonal}; {sem_diagonal} ÷ 2 = {jogos}"
        ),
    );
    confere_quadro(
        aula,
        "q-lista",
        &format!(
            "{} = {jogos}",
            unidos(
                &novos.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
                " + "
            )
        ),
    );
    confere_quadro(
        aula,
        "q-pontas",
        &format!(
            "cada time joga {}: {n} × {} = {pontas} pontas; {pontas} ÷ 2 = {jogos}",
            n - 1,
            n - 1
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        "vitória: 3 pontos na partida; empate: 1 + 1 = 2",
    );
    // v-ida-e-volta: 5 times, cada um joga 4 partidas de ida e 4 de volta, e cada jogo tem 2 times.
    confere_quadro(
        aula,
        "q-var-ida-e-volta",
        &format!("ida e volta: 5 × 4 = {}", quantas(5) * 2),
    );
    confere_quadro(
        aula,
        "q-var-pontos-demais",
        &format!(
            "4 times: {} partidas, no máximo {} pontos",
            quantas(4),
            3 * quantas(4)
        ),
    );
    confere_quadro(aula, "q-sint-1", "partidas: N × (N − 1) ÷ 2");
    confere_quadro(aula, "q-sint-2", "soma dos pontos = 3 × partidas − empates");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-dez-times",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-ida-e-volta",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-pontos-demais",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tudo-empate",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantos-times",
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
            ("p-tabela", "ref-obmep-2014-n1-q17"),
            ("p-mesma-pontuacao", "ref-obm-2026-n1-q3"),
            ("p-segundo-colocado", "ref-obm-2024-n1-q5"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2014 Q17: no torneio de 6 seleções, a soma da tabela (10 + 8 + 7 + 6 + 4 + 4 = 39) e a regra dão
    // 45 − 39 = 6 empates; as 15 partidas têm 9 vitórias (3 + 2 + 2 + 1 + 1 + 0), e 15 − 6 = 9.
    let tabela = [10, 8, 7, 6, 4, 4];
    let vitorias = [3, 2, 2, 1, 1, 0];
    let empatadas = 3 * quantas(6) - tabela.iter().sum::<i64>();
    assert_eq!(empatadas, 6);
    assert_eq!(quantas(6) - empatadas, vitorias.iter().sum::<i64>());
    assert_eq!(soma(6, &exemplo(6, 6)), tabela.iter().sum::<i64>());
    // OBM 2026 Q3 e OBM 2024 Q5 (2026 e 6 times): só as contas baratas, sem enumerar.
    assert_eq!(quantas(6), 6 * 5 / 2);
    assert_eq!(i(2026) * 2025 / 2, 2_051_325);
    // Com 6 times e sem empates há 15 vitórias: 6 números diferentes de 0 a 5 somam 15, então 0, 1, 2, 3, 4 e 5.
    assert_eq!((0..=5).sum::<i64>(), quantas(6));
}
