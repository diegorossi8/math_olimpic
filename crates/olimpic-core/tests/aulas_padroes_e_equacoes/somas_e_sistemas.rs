//! `aulas/somas-e-sistemas.json`: somas aos pares. Os valores de cada problema saem de uma busca completa (três pesos
//! de 0 a 500, duas figuras de 0 a 50, três figuras de um quadriculado de 0 a 30, quatro caixas de 0 a 30), e o método
//! da aula (somar tudo, dividir pelo número de vezes que cada um entra e tirar o par sem o objeto) é o segundo caminho.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use crate::{ComErro, emprestados, inteiros};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M};

const ID: &str = "somas-e-sistemas";

// ---------------------------------------------------------------------------------------------------------------
// Buscas completas
// ---------------------------------------------------------------------------------------------------------------

/// Todos os (a, b, c) de 0 a 500 com a + b = `s1`, b + c = `s2` e a + c = `s3`.
fn trios(s1: i64, s2: i64, s3: i64) -> Vec<(i64, i64, i64)> {
    let mut achados = vec![];
    for a in 0..=500 {
        for b in 0..=500 {
            if a + b != s1 {
                continue;
            }
            for c in 0..=500 {
                if b + c == s2 && a + c == s3 {
                    achados.push((a, b, c));
                }
            }
        }
    }
    achados
}

/// O único trio das três pesagens.
fn trio(s1: i64, s2: i64, s3: i64) -> (i64, i64, i64) {
    so_um(trios(s1, s2, s3))
}

/// Todos os (x, y) de 0 a 50 que cumprem duas equações `cx × x + cy × y = total`.
fn figuras(eq1: (i64, i64, i64), eq2: (i64, i64, i64)) -> Vec<(i64, i64)> {
    let vale = |(cx, cy, total): (i64, i64, i64), x, y| cx * x + cy * y == total;
    (0..=50)
        .flat_map(|x| (0..=50).map(move |y| (x, y)))
        .filter(|(x, y)| vale(eq1, *x, *y) && vale(eq2, *x, *y))
        .collect()
}

/// O número da casa do meio da cruz de `p-cruz-de-somas`: pequeno o bastante para enumerar a cruz inteira.
const CENTRO_DA_CRUZ: i64 = 28;

/// O quadriculado 3 × 3: em cada casa, o índice da figura (0 = círculo, 1 = quadrado, 2 = estrela).
const TABULEIRO: [[usize; 3]; 3] = [[1, 0, 1], [2, 1, 0], [0, 0, 1]];

/// Todos os valores (de 0 a 30) das três figuras que dão as somas das três linhas do tabuleiro.
fn tabuleiro(somas: [i64; 3]) -> Vec<[i64; 3]> {
    let mut achados = vec![];
    for c in 0..=30 {
        for q in 0..=30 {
            for e in 0..=30 {
                let valores = [c, q, e];
                let linhas = TABULEIRO.map(|l| l.iter().map(|f| valores[*f]).sum::<i64>());
                if linhas == somas {
                    achados.push(valores);
                }
            }
        }
    }
    achados
}

/// As somas de três em três que aparecem nas quatro pesagens, em ordem.
fn de_tres_em_tres(c: [i64; 4]) -> [i64; 4] {
    let total: i64 = c.iter().sum();
    let mut somas = c.map(|x| total - x);
    somas.sort_unstable();
    somas
}

/// O total de quatro caixas pesadas três a três: todos os (a, b, c, d) de 0 a 30 que dão essas somas.
fn totais_das_quatro(somas: [i64; 4]) -> BTreeSet<i64> {
    let mut totais = BTreeSet::new();
    for a in 0..=30 {
        for b in 0..=30 {
            for c in 0..=30 {
                for d in 0..=30 {
                    if de_tres_em_tres([a, b, c, d]) == somas {
                        totais.insert(a + b + c + d);
                    }
                }
            }
        }
    }
    totais
}

/// Os valores da cruz de 5 casas (cima, baixo, esquerda, direita) de 0 a `limite` cuja soma de fora, coluna do meio e
/// linha do meio são iguais, com `centro` no meio. Devolve a soma de fora de cada cruz.
fn cruzes(centro: i64, limite: i64) -> BTreeSet<i64> {
    let mut somas = BTreeSet::new();
    for cima in 0..=limite {
        for baixo in 0..=limite {
            for esq in 0..=limite {
                for dir in 0..=limite {
                    let fora = cima + baixo + esq + dir;
                    if fora == cima + centro + baixo && fora == esq + centro + dir {
                        somas.insert(fora);
                    }
                }
            }
        }
    }
    somas
}

fn unico(conjunto: BTreeSet<i64>) -> i64 {
    so_um(conjunto.into_iter().collect())
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-testar`: o que dá errado com a Bia em 5.
    TestarBia,
    /// `v-so-duas-pesagens`: sem a terceira pesagem, não dá para saber.
    DuasPesagens,
    /// `v-regra`: a fórmula da caixa azul.
    Regra,
}
use Especifico::{DuasPesagens, Regra, TestarBia};

fn casos() -> Vec<Linha<Especifico, Numero>> {
    // A âncora: azul + verde = 13, verde + roxa = 17, azul + roxa = 16.
    let (azul, verde, roxa) = trio(13, 17, 16);
    let total_da_ancora = azul + verde + roxa;
    // O problema novo: Bia + Caio = 21, Caio + Davi = 25, Bia + Davi = 18.
    let (bia, _, davi) = trio(21, 25, 18);
    let total_figurinhas = bia + trio(21, 25, 18).1 + davi;
    // Variação.
    let sacolas = trio(8, 12, 14);
    let total_sacolas = sacolas.0 + sacolas.1 + sacolas.2;
    let (sol, nuvem) = so_um(figuras((2, 1, 19), (1, 2, 23)));
    let iguais = trio(14, 14, 14);
    let caixas = [4, 9, 11];
    let pesagens_das_caixas: i64 = (0..3)
        .flat_map(|a| (a + 1..3).map(move |b| (a, b)))
        .map(|(a, b)| caixas[a] + caixas[b])
        .sum();
    let pacotes = trio(10, 16, 14);
    let total_pacotes = pacotes.0 + pacotes.1 + pacotes.2;
    // Saída.
    let (_, _, bolo) = trio(9, 11, 12);
    let total_precos = {
        let (a, b, c) = trio(9, 11, 12);
        a + b + c
    };
    let (lua, sol_da_saida) = so_um(figuras((2, 1, 17), (1, 2, 22)));
    let quatro = unico(totais_das_quatro([15, 16, 18, 20]));
    // Prática.
    let brinquedos = trio(350, 270, 300);
    let [circulo, quadrado, estrela] = so_um(tabuleiro([17, 21, 19]));
    vec![
        // Revisão: as peças da exposição.
        (
            "r-13-17-16",
            vec!["13 + 17 + 16"],
            Conta {
                valor: inteiro(13 + 17 + 16),
                // Cada caixa entra em duas pesagens: o dobro do total.
                metodo: inteiro(2 * total_da_ancora),
            },
        ),
        (
            "r-46-por-2",
            vec!["46 ÷ 2"],
            Conta {
                valor: inteiro(46 / 2),
                metodo: inteiro(total_da_ancora),
            },
        ),
        (
            "r-23-menos-17",
            vec!["23 − 17"],
            Conta {
                valor: inteiro(23 - 17),
                metodo: inteiro(azul),
            },
        ),
        // Exploração: Bia, Caio e Davi.
        (
            "ex-total",
            vec!["21 figurinhas", "25", "18"],
            inteiros(
                total_figurinhas,
                (21 + 25 + 18) / 2,
                &[("e-esquece-de-dividir", 21 + 25 + 18)],
            ),
        ),
        (
            "ex-diferenca",
            vec!["Davi", "Bia"],
            inteiros(davi - bia, 25 - 21, &[]),
        ),
        (
            "ex-bia",
            vec!["Bia"],
            inteiros(
                bia,
                // O total menos o par que não tem a Bia (Caio e Davi, 25).
                total_figurinhas - 25,
                &[
                    // Tira do total o par que tem a Bia (Bia e Caio, 21).
                    ("e-tira-o-par-errado", total_figurinhas - 21),
                    ("e-responde-o-total", total_figurinhas),
                ],
            )
            .com_erro("e-divide-o-par-ao-meio", razao(21, 2)),
        ),
        ("ex-testar", vec!["Bia tivesse 5"], Proprio(TestarBia)),
        // Variação.
        (
            "v-sacolas",
            vec!["8, 12 e 14"],
            inteiros(
                sacolas.0.max(sacolas.1).max(sacolas.2),
                total_sacolas - 8,
                &[
                    ("e-responde-o-total", 14),
                    ("e-tira-o-par-errado", total_sacolas - 14),
                ],
            )
            .com_erro("e-divide-o-par-ao-meio", razao(14, 2)),
        ),
        (
            "v-sol-e-nuvem",
            vec!["sol + sol + nuvem = 19", "nuvem + nuvem + sol = 23"],
            inteiros(
                nuvem,
                23 - (19 + 23) / 3,
                &[("e-responde-o-total", sol + nuvem)],
            ),
        ),
        (
            "v-so-duas-pesagens",
            vec!["13 quilos", "17 quilos"],
            Proprio(DuasPesagens),
        ),
        (
            "v-tres-iguais",
            vec!["14, 14 e 14"],
            inteiros(
                iguais.0,
                (14 + 14 + 14) / 2 - 14,
                &[
                    ("e-responde-o-total", iguais.0 + iguais.1 + iguais.2),
                    ("e-esquece-de-dividir", 14 + 14 + 14),
                ],
            ),
        ),
        (
            "v-de-volta",
            vec!["4, 9 e 11"],
            inteiros(
                pesagens_das_caixas,
                2 * (4 + 9 + 11),
                &[("e-responde-o-total", 4 + 9 + 11)],
            ),
        ),
        ("v-regra", vec!["S", "T", "V", "azul"], Proprio(Regra)),
        // Síntese.
        (
            "sv-mais-leve",
            vec!["10, 14 e 16"],
            inteiros(
                pacotes.0.min(pacotes.1).min(pacotes.2),
                total_pacotes - 16,
                &[
                    ("e-tira-o-par-errado", total_pacotes - 10),
                    ("e-responde-o-total", total_pacotes),
                ],
            )
            .com_erro("e-divide-o-par-ao-meio", razao(10, 2)),
        ),
        // Saída.
        (
            "s-tres-precos",
            vec!["R$ 9,00", "R$ 11,00", "R$ 12,00"],
            inteiros(
                bolo,
                total_precos - 9,
                &[
                    ("e-responde-o-total", total_precos),
                    ("e-tira-o-par-errado", total_precos - 11),
                ],
            )
            .com_erro("e-divide-o-par-ao-meio", razao(12, 2)),
        ),
        (
            "s-lua-e-sol",
            vec!["lua + lua + sol = 17", "sol + sol + lua = 22"],
            inteiros(
                sol_da_saida,
                22 - (17 + 22) / 3,
                &[("e-responde-o-total", lua + sol_da_saida)],
            ),
        ),
        (
            "s-quatro-caixas",
            vec!["15, 16, 18 e 20"],
            inteiros(
                quatro,
                (15 + 16 + 18 + 20) / 3,
                &[("e-esquece-de-dividir", 15 + 16 + 18 + 20)],
            )
            .com_erro("e-esquece-de-dividir", razao(15 + 16 + 18 + 20, 2)),
        ),
        // Prática.
        (
            "p-brinquedos",
            vec!["350, 270 e 300"],
            inteiros(
                brinquedos.0 + brinquedos.1 + brinquedos.2,
                (350 + 270 + 300) / 2,
                &[("e-esquece-de-dividir", 350 + 270 + 300)],
            ),
        ),
        (
            "p-tabuleiro",
            vec!["17", "21", "19"],
            inteiros(
                estrela,
                21 - (17 + 19) / 3,
                &[("e-responde-o-total", circulo + quadrado)],
            ),
        ),
        (
            "p-cruz-de-somas",
            vec!["28"],
            inteiros(
                unico(cruzes(CENTRO_DA_CRUZ, 2 * CENTRO_DA_CRUZ)),
                // As duas somas que faltam valem o centro cada uma: esquerda + direita e cima + baixo.
                CENTRO_DA_CRUZ + CENTRO_DA_CRUZ,
                &[("e-responde-o-total", CENTRO_DA_CRUZ)],
            ),
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Casos próprios
// ---------------------------------------------------------------------------------------------------------------

/// `ex-testar`: uma alternativa é "o par X somaria `somaria`, e não `dado`" (ou "nada").
type Afirmacao = Option<(&'static str, i64, i64)>;

/// Os pares de pessoas e as somas dadas no problema novo.
const PARES_DA_BIA: [(&str, i64); 3] = [
    ("A Bia e o Caio", 21),
    ("O Caio e o Davi", 25),
    ("A Bia e o Davi", 18),
];

/// Os valores de cada pessoa se a Bia tem `bia`: o Caio é o que falta para 21 e o Davi o que falta para 25.
fn com_a_bia_em(bia: i64) -> (i64, i64, i64) {
    let caio = 21 - bia;
    (bia, caio, 25 - caio)
}

/// Quanto soma o par `nome` com a Bia em `bia`.
fn soma_do_par(nome: &str, bia: i64) -> i64 {
    let (b, c, d) = com_a_bia_em(bia);
    match nome {
        "A Bia e o Caio" => b + c,
        "O Caio e o Davi" => c + d,
        "A Bia e o Davi" => b + d,
        outro => panic!("par desconhecido {outro}"),
    }
}

/// O texto de uma afirmação, como a aula o escreve.
fn texto_da_afirmacao(a: &Afirmacao) -> String {
    match a {
        None => "Nada: daria certo".to_string(),
        Some((par, somaria, dado)) if somaria == dado => format!("{par} somariam {somaria}"),
        Some((par, somaria, dado)) => format!("{par} somariam {somaria}, e não {dado}"),
    }
}

/// As alternativas de `ex-testar`, na ordem do JSON.
fn afirmacoes() -> Vec<Afirmacao> {
    let dado = |par: &str| PARES_DA_BIA.iter().find(|(p, _)| *p == par).expect("par").1;
    let daria = |par: &'static str, somaria| Some((par, somaria, dado(par)));
    vec![
        None,
        daria("A Bia e o Davi", soma_do_par("A Bia e o Davi", 5)),
        daria("O Caio e o Davi", 21),
        daria("A Bia e o Caio", 19),
        daria("A Bia e o Davi", 18),
    ]
}

/// `v-so-duas-pesagens`: o que cada alternativa afirma sobre o peso da azul.
enum SobreAAzul {
    /// A azul sempre pesa `k`.
    Sempre(i64),
    /// Dá para ter mais de um valor.
    NaoDaParaSaber,
    /// Nenhum peso serve.
    Contradiz,
}
use SobreAAzul::{Contradiz, NaoDaParaSaber, Sempre};

const DUAS_PESAGENS: [(&str, SobreAAzul, Option<&str>); 5] = [
    ("6", Sempre(6), None),
    ("Nenhum: as pesagens se contradizem", Contradiz, None),
    ("4", Sempre(4), None),
    (
        "Não dá para saber: faltam informações",
        NaoDaParaSaber,
        None,
    ),
    ("15", Sempre(15), None),
];

/// Os pesos (de 1 a 20) da azul quando só se sabe azul + verde = 13 e verde + roxa = 17.
fn azuis_possiveis() -> Vec<i64> {
    let mut v = vec![];
    for azul in 1..=20 {
        for verde in 1..=20 {
            for roxa in 1..=20 {
                if azul + verde == 13 && verde + roxa == 17 {
                    v.push(azul);
                }
            }
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// `v-regra`: cada alternativa como o peso da azul em fração (numerador, denominador), em função de (S, T, V).
type Fracao = fn(i64, i64, i64) -> (i64, i64);
const REGRA: [(&str, Fracao, Option<&str>); 5] = [
    (
        "S + T + V − S",
        |s, t, v| (s + t + v - s, 1),
        Some("e-esquece-de-dividir"),
    ),
    (
        "(S + T + V) ÷ 2 − T",
        |s, t, v| (s + t + v - 2 * t, 2),
        Some("e-tira-o-par-errado"),
    ),
    ("S ÷ 2", |s, _, _| (s, 2), Some("e-divide-o-par-ao-meio")),
    (
        "(S + T + V) ÷ 2 − S",
        |s, t, v| (s + t + v - 2 * s, 2),
        None,
    ),
    (
        "(S + T + V) ÷ 2",
        |s, t, v| (s + t + v, 2),
        Some("e-responde-o-total"),
    ),
];

/// A regra de origem de cada erro de `v-regra`, em função de (S, T, V): o erro como o aluno o comete.
fn origem_do_erro(erro: &str, s: i64, t: i64, v: i64) -> (i64, i64) {
    let soma_das_pesagens = s + t + v;
    match erro {
        // Soma as pesagens, não divide por 2 e tira o par sem a azul.
        "e-esquece-de-dividir" => (soma_das_pesagens - s, 1),
        // Divide por 2 e tira o par que tem a azul (T).
        "e-tira-o-par-errado" => (soma_das_pesagens - 2 * t, 2),
        // Acha que o par sem a azul se divide ao meio.
        "e-divide-o-par-ao-meio" => (s, 2),
        // Dá o total (soma das pesagens ÷ 2).
        "e-responde-o-total" => (soma_das_pesagens, 2),
        outro => panic!("erro desconhecido {outro}"),
    }
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        TestarBia | DuasPesagens => vec![],
        Regra => erros_da_tabela(&REGRA),
    }
}

#[test]
fn os_erros_de_texto_vem_da_regra_de_origem() {
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        let erro = erro.expect("tem erro");
        for (a, v, r) in [(6, 7, 10), (1, 1, 1), (20, 3, 9)] {
            let (s, t, vv) = (v + r, a + v, a + r);
            let (n1, d1) = f(s, t, vv);
            let (n2, d2) = origem_do_erro(erro, s, t, vv);
            assert_eq!(n1 * d2, n2 * d1, "`{texto}` não vem de `{erro}`");
        }
    }
    // "Responde o total" é mesmo o total do trio, achado por busca.
    let (a, b, c) = trio(13, 17, 16);
    let (s, t, v) = (b + c, a + b, a + c);
    let (n, d) = origem_do_erro("e-responde-o-total", s, t, v);
    assert_eq!(n, (a + b + c) * d);
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        TestarBia => {
            // Com a Bia em 5, só a soma da Bia com o Davi muda (14); as outras duas somas continuam como no problema.
            let falhas: Vec<&str> = PARES_DA_BIA
                .iter()
                .filter(|(par, dado)| soma_do_par(par, 5) != *dado)
                .map(|(par, _)| *par)
                .collect();
            assert_eq!(falhas, ["A Bia e o Davi"]);
            let textos: Vec<(String, Afirmacao, Option<&str>)> = afirmacoes()
                .into_iter()
                .map(|a| (texto_da_afirmacao(&a), a, None))
                .collect();
            let itens = emprestados(&textos);
            // A afirmação é certa se o par soma o que ela diz e isso difere do dado; "nada" é certa se nada falha.
            confere_formulas(p, &itens, |a| match a {
                None => falhas.is_empty(),
                Some((par, somaria, dado)) => soma_do_par(par, 5) == *somaria && somaria != dado,
            });
        }
        DuasPesagens => {
            let azuis = azuis_possiveis();
            assert_eq!(azuis, (1..=12).collect::<Vec<_>>());
            confere_formulas(p, &DUAS_PESAGENS, |a| match a {
                Sempre(k) => azuis == [*k],
                NaoDaParaSaber => azuis.len() > 1,
                Contradiz => azuis.is_empty(),
            });
            // Os valores 6, 7 e 8 da fala da variação servem.
            assert!([6, 7, 8].iter().all(|k| azuis.contains(k)));
        }
        Regra => {
            // Para todo trio de caixas de 1 a 20, só a fórmula certa dá a azul.
            confere_formulas(p, &REGRA, |f| {
                (1..=20).all(|a| {
                    (1..=20).all(|v| {
                        (1..=20).all(|r| {
                            let (num, den) = f(v + r, a + v, a + r);
                            num == a * den
                        })
                    })
                })
            });
        }
    });
}

#[test]
fn as_buscas_batem_com_os_exemplos_da_aula() {
    // O quadriculado: a estrela e a soma círculo + quadrado de cada conjunto de somas, achadas por busca completa.
    assert_eq!(tabuleiro([17, 21, 19]), [[7, 5, 9]]);
    // A cruz: a soma de fora é o dobro do centro, para todos os centros pequenos e todas as cruzes possíveis
    // (enumerando as quatro casas de fora).
    for centro in 1..=6 {
        assert_eq!(cruzes(centro, 2 * centro), BTreeSet::from([2 * centro]));
    }
    assert_eq!(
        cruzes(CENTRO_DA_CRUZ, 2 * CENTRO_DA_CRUZ),
        BTreeSet::from([2 * CENTRO_DA_CRUZ])
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 27);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora.
    let (azul, verde, roxa) = trio(13, 17, 16);
    let (s_av, s_vr, s_ar) = (azul + verde, verde + roxa, azul + roxa);
    let soma = s_av + s_vr + s_ar;
    let total = soma / 2;
    assert_eq!(total, azul + verde + roxa);
    // Segundo jeito: a diferença entre duas pesagens.
    let roxa_a_mais = s_vr - s_av;
    assert_eq!(roxa_a_mais, roxa - azul);
    assert_eq!((s_ar - roxa_a_mais) / 2, azul);
    // Terceiro jeito: a azul em 5.
    let (v5, r5) = (s_av - 5, s_vr - (s_av - 5));
    let faltam = s_ar - (5 + r5);
    let por_quilo = (azul + (s_vr - (s_av - azul))) - (5 + r5);
    // Cada quilo a mais na azul dá `por_quilo` a mais na soma da azul com a roxa; faltam `faltam` quilos.
    assert_eq!(faltam / por_quilo, azul - 5);
    // Segundo exemplo: estrela + estrela + lua = 22 e lua + lua + estrela = 26.
    let (estrela, lua) = so_um(figuras((2, 1, 22), (1, 2, 26)));
    let (l1, l2) = (22, 26);
    assert_eq!(2 * estrela + lua, l1);
    assert_eq!(estrela + 2 * lua, l2);

    confere_falas(
        &falas,
        &[
            format!("{s_av} + {s_vr} + {s_ar} = {soma}"),
            format!("{soma} ÷ 2 = {total}"),
            format!("{total} − {s_vr} = {azul}"),
            format!("{total} − {s_ar} = {verde}"),
            format!("{total} − {s_av} = {roxa}"),
            format!("{s_vr} − {s_av} = {roxa_a_mais}"),
            format!("({s_ar} − {roxa_a_mais}) ÷ 2 = {azul}"),
            format!("a verde é {v5} e a roxa é {r5}"),
            format!("dão {}, e faltam {faltam}", 5 + r5),
            format!("dá {por_quilo} a mais nessa soma"),
            format!(
                "{azul} + {verde} = {s_av}, {verde} + {roxa} = {s_vr} e {azul} + {roxa} = {s_ar}"
            ),
            format!("{total} quilos"),
            format!("{l1} + {l2} = {}", l1 + l2),
            format!("{} ÷ 3 = {}", l1 + l2, estrela + lua),
            format!("{l1} − {} = {estrela}", estrela + lua),
            format!("{} − {estrela} = {lua}", estrela + lua),
        ],
    );

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("azul + verde = {s_av}; verde + roxa = {s_vr}; azul + roxa = {s_ar}"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("azul {azul}, verde {verde}, roxa {roxa}"),
    );
    confere_quadro(aula, "q-total", &format!("as três juntas: {total} quilos"));
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "3 estrelas + 3 luas = {} → estrela + lua = {} → estrela {estrela}, lua {lua}",
            l1 + l2,
            estrela + lua
        ),
    );
    confere_quadro(
        aula,
        "q-somar",
        &format!("{s_av} + {s_vr} + {s_ar} = {soma}; {soma} ÷ 2 = {total}"),
    );
    confere_quadro(
        aula,
        "q-tirar-o-par",
        &format!(
            "azul {total} − {s_vr} = {azul}; verde {total} − {s_ar} = {verde}; roxa {total} − {s_av} = {roxa}"
        ),
    );
    confere_quadro(
        aula,
        "q-comparar",
        &format!("{s_vr} − {s_av} = {roxa_a_mais}; ({s_ar} − {roxa_a_mais}) ÷ 2 = {azul}"),
    );
    confere_quadro(
        aula,
        "q-testar",
        &format!(
            "azul 5 → verde {v5} → roxa {r5} → {}: faltam {faltam}",
            5 + r5
        ),
    );
    let iguais = trio(14, 14, 14);
    confere_quadro(
        aula,
        "q-var-iguais",
        &format!("14, 14, 14 → cada uma {}", iguais.0),
    );
    confere_quadro(
        aula,
        "q-var-duas",
        "só duas pesagens: muitas respostas (azul 6, 7, 8",
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "cada caixa entra duas vezes; divida por 2",
    );
    confere_quadro(aula, "q-sint-2", "total menos a soma em que ela não entra");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-sacolas",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sol-e-nuvem",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-so-duas-pesagens",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tres-iguais",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-de-volta",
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
            ("p-brinquedos", "ref-canguru-2024-e-q18"),
            ("p-tabuleiro", "ref-canguru-2022-e-q24"),
            ("p-cruz-de-somas", "ref-obmep-2022-n1-q18"),
        ],
        4,
    );
}
