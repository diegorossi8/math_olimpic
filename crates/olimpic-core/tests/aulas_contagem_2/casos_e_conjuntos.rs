//! `aulas/casos-e-conjuntos.json`: dois (ou três) grupos que se cruzam. O gabarito sai da turma montada aluno por
//! aluno (`turma`, `multiplos`, `azulejos`, `tres_grupos`) e do método da aula: soma, tira o que se repete e, para quem
//! não está em nenhum, total menos os que estão em pelo menos um. Os erros saem da regra de origem de cada um.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::i;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "casos-e-conjuntos";

const CONTA_DUAS: &str = "e-conta-duas-vezes";
const TIRA_DUAS: &str = "e-tira-duas-vezes";
const SO_E_TODOS: &str = "e-so-e-todos";
const COMPLEMENTAR: &str = "e-esquece-o-complementar";

/// Um aluno: está no 1º grupo? está no 2º?
type Aluno = (bool, bool);

/// A turma montada aluno por aluno: `ambos` nos dois grupos, `a − ambos` só no 1º, `b − ambos` só no 2º e o resto em
/// nenhum. `None` se alguma parte der negativa (a turma não existe).
fn turma(total: usize, a: usize, b: usize, ambos: usize) -> Option<Vec<Aluno>> {
    let so_a = a.checked_sub(ambos)?;
    let so_b = b.checked_sub(ambos)?;
    let nenhum = total.checked_sub(ambos + so_a + so_b)?;
    let mut alunos = vec![(true, true); ambos];
    alunos.extend(vec![(true, false); so_a]);
    alunos.extend(vec![(false, true); so_b]);
    alunos.extend(vec![(false, false); nenhum]);
    Some(alunos)
}

/// Quantos alunos da turma têm exatamente esse par de respostas.
fn contando(turma: &[Aluno], par: Aluno) -> i64 {
    turma.iter().filter(|aluno| **aluno == par).count() as i64
}

/// Quantos estão em pelo menos um grupo.
fn em_algum(turma: &[Aluno]) -> i64 {
    turma.iter().filter(|(a, b)| *a || *b).count() as i64
}

/// Quantos estão em exatamente um grupo.
fn em_um_so(turma: &[Aluno]) -> i64 {
    turma.iter().filter(|(a, b)| a != b).count() as i64
}

/// Quantos números de 1 a `n` são múltiplos de `p` ou de `q` (contando um a um).
fn multiplos(n: i64, p: i64, q: i64) -> i64 {
    (1..=n).filter(|k| k % p == 0 || k % q == 0).count() as i64
}

/// Quantos quadradinhos de um quadriculado `linhas × colunas` ficam pintados se as `pl` primeiras linhas e as `pc`
/// primeiras colunas forem pintadas inteiras.
fn pintados(linhas: usize, colunas: usize, pl: usize, pc: usize) -> i64 {
    (0..linhas)
        .flat_map(|l| (0..colunas).map(move |c| (l, c)))
        .filter(|(l, c)| *l < pl || *c < pc)
        .count() as i64
}

/// Os três grupos de `p-tres-instrumentos`: tamanhos de cada grupo, de cada par (contando os dos três) e dos três.
struct Tres {
    total: usize,
    grupos: [usize; 3],
    pares: [usize; 3],
    todos: usize,
}

/// Os alunos da escola de música, montados pelas regiões do diagrama: [só A, só B, só C, só AB, só BC, só AC, os três].
/// `None` se o diagrama não fecha (alguma região negativa).
fn regioes(t: &Tres) -> Option<[usize; 7]> {
    let [a, b, c] = t.grupos;
    let [ab, bc, ac] = t.pares;
    let so_ab = ab.checked_sub(t.todos)?;
    let so_bc = bc.checked_sub(t.todos)?;
    let so_ac = ac.checked_sub(t.todos)?;
    let so_a = a.checked_sub(t.todos + so_ab + so_ac)?;
    let so_b = b.checked_sub(t.todos + so_ab + so_bc)?;
    let so_c = c.checked_sub(t.todos + so_bc + so_ac)?;
    Some([so_a, so_b, so_c, so_ab, so_bc, so_ac, t.todos])
}

/// Cada aluno como [no 1º, no 2º, no 3º], montado a partir das regiões; quem sobra do total não está em nenhum.
fn escola(t: &Tres) -> Option<Vec<[bool; 3]>> {
    let r = regioes(t)?;
    let formas = [
        [true, false, false],
        [false, true, false],
        [false, false, true],
        [true, true, false],
        [false, true, true],
        [true, false, true],
        [true, true, true],
    ];
    let mut alunos: Vec<[bool; 3]> = formas
        .iter()
        .zip(r)
        .flat_map(|(forma, n)| vec![*forma; n])
        .collect();
    let nenhum = t.total.checked_sub(alunos.len())?;
    alunos.extend(vec![[false; 3]; nenhum]);
    Some(alunos)
}

/// A união de três grupos por regiões: a soma das sete regiões (o método da aula).
fn algum_dos_tres(t: &Tres) -> i64 {
    regioes(t).expect("diagrama fecha").iter().sum::<usize>() as i64
}

// Os dados de cada problema.
/// A âncora: 30 alunos, 18 no futebol, 15 no vôlei e 7 nos dois.
const ANCORA: [usize; 4] = [30, 18, 15, 7];
/// A escola de idiomas: 40 alunos, 22 de inglês, 17 de espanhol e 9 nas duas.
const IDIOMAS: [usize; 4] = [40, 22, 17, 9];
/// Os dois grupos que se somam sem repetir, escritos como `(a, b, ambos)`.
const IDIOMAS_A_B: (i64, i64, i64) = (22, 17, 9);
/// `s-nenhum`: 32 alunos, 20 de pizza, 15 de lasanha e 8 das duas.
const PIZZA: [usize; 4] = [32, 20, 15, 8];
/// `s-so-um`: 40 convidados, 26 de bolo, 19 de torta e 11 dos dois.
const FESTA: [usize; 4] = [40, 26, 19, 11];
/// `p-creche`: 20 crianças, 12 nadam, 9 usam boné e 5 das que usam boné nadam.
const CRECHE: [usize; 4] = [20, 12, 9, 5];
/// `p-azulejos`: 5 fileiras de 8 azulejos, 2 fileiras e 3 colunas pintadas.
const PAREDE: [usize; 4] = [5, 8, 2, 3];
/// `p-tres-instrumentos`.
const MUSICA: Tres = Tres {
    total: 38,
    grupos: [18, 15, 12],
    pares: [7, 5, 6],
    todos: 3,
};

/// Alguém do `[total, a, b, ambos]` montado.
fn montada(d: [usize; 4]) -> Vec<Aluno> {
    turma(d[0], d[1], d[2], d[3]).expect("turma existe")
}

/// Quem não está em nenhum grupo na turma de `d`.
fn nenhum(d: [usize; 4]) -> i64 {
    contando(&montada(d), (false, false))
}

/// `v-regra`: quantos não estão em nenhum, segundo a alternativa, numa turma de T, com F, V e D.
type Conta4 = fn(i64, i64, i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Conta4, Option<&str>); 5] = [
    ("T − F − V", |t, f, v, _| t - f - v, Some(CONTA_DUAS)),
    (
        "T − (F + V − 2 × D)",
        |t, f, v, d| t - (f + v - 2 * d),
        Some(TIRA_DUAS),
    ),
    ("T − (F + V − D)", |t, f, v, d| t - (f + v - d), None),
    ("F + V − D", |_, f, v, d| f + v - d, Some(COMPLEMENTAR)),
    ("T − D", |t, _, _, d| t - d, None),
];

/// As alternativas de `v-impossivel`, na ordem do JSON (o `None` é a "Nenhum valor").
const IMPOSSIVEL: [(&str, Option<i64>, Option<&str>); 5] = [
    ("0", Some(0), None),
    ("2", Some(2), None),
    ("5", Some(5), None),
    ("7", Some(7), None),
    (
        "Nenhum valor: 18 + 14 − 5 = 27 passa dos 25 alunos",
        None,
        None,
    ),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-impossivel`: a turma de 25 com 18, 14 e 5 não existe.
    Impossivel,
    /// `v-regra`: o total menos quem está em pelo menos um.
    Regra,
    /// `p-tres-instrumentos`: três grupos pelas regiões do diagrama.
    TresInstrumentos,
}
use Especifico::{Impossivel, Regra, TresInstrumentos};

fn casos() -> Vec<Linha<Especifico>> {
    let [_, fut, vol, ambos] = ANCORA;
    let (ing, esp, dois) = IDIOMAS_A_B;
    vec![
        // Revisão: as peças da exposição.
        (
            "r-18-mais-15",
            vec!["18 + 15"],
            Conta {
                valor: (1..=fut).chain(1..=vol).count() as i64,
                metodo: i(fut + vol),
            },
        ),
        (
            "r-33-menos-7",
            vec!["33 − 7"],
            Conta {
                valor: (1..=fut + vol).filter(|n| *n > ambos).count() as i64,
                metodo: i(fut + vol - ambos),
            },
        ),
        (
            "r-15-menos-7",
            vec!["15 − 7"],
            Conta {
                valor: (1..=vol).filter(|n| *n > ambos).count() as i64,
                metodo: i(vol - ambos),
            },
        ),
        // Exploração: a escola de idiomas.
        (
            "ex-so-ingles",
            vec!["só inglês"],
            Num {
                valor: contando(&montada(IDIOMAS), (true, false)),
                metodo: ing - dois,
                erros: vec![(SO_E_TODOS, ing)],
            },
        ),
        (
            "ex-pelo-menos-um",
            vec!["pelo menos uma das duas línguas"],
            Num {
                valor: em_algum(&montada(IDIOMAS)),
                metodo: ing + esp - dois,
                erros: vec![(CONTA_DUAS, ing + esp), (TIRA_DUAS, ing + esp - 2 * dois)],
            },
        ),
        (
            "ex-nenhum",
            vec!["nenhuma das duas línguas"],
            Num {
                valor: nenhum(IDIOMAS),
                metodo: i(IDIOMAS[0]) - (ing + esp - dois),
                erros: vec![
                    (COMPLEMENTAR, ing + esp - dois),
                    (CONTA_DUAS, i(IDIOMAS[0]) - (ing + esp)),
                    (TIRA_DUAS, i(IDIOMAS[0]) - (ing + esp - 2 * dois)),
                ],
            },
        ),
        (
            "ex-os-dois",
            vec![
                "40 alunos",
                "22 fazem inglês",
                "17 fazem espanhol",
                "6 não fazem",
            ],
            Num {
                // Os `d` possíveis: só um deixa 6 em nenhum.
                valor: so_um(
                    (0..=17)
                        .filter(|d| {
                            turma(40, 22, 17, *d).is_some_and(|t| contando(&t, (false, false)) == 6)
                        })
                        .map(|x| x as i64)
                        .collect(),
                ),
                metodo: ing + esp - (40 - 6),
                erros: vec![],
            },
        ),
        // Variação.
        (
            "v-multiplos-2-ou-5",
            vec!["1 a 50", "múltiplos de 2 ou de 5"],
            Num {
                valor: multiplos(50, 2, 5),
                metodo: 50 / 2 + 50 / 5 - 50 / (2 * 5),
                erros: vec![(CONTA_DUAS, 50 / 2 + 50 / 5)],
            },
        ),
        (
            "v-dentro",
            vec![
                "30 alunos",
                "19 jogam futebol",
                "8 jogam vôlei",
                "também joga futebol",
            ],
            Num {
                // Todo mundo do vôlei está no futebol: os 8 do vôlei são os que jogam os dois.
                valor: contando(&turma(30, 19, 8, 8).expect("turma existe"), (false, false)),
                metodo: 30 - 19,
                erros: vec![(CONTA_DUAS, 30 - 19 - 8)],
            },
        ),
        (
            "v-impossivel",
            vec![
                "25 alunos",
                "18 leem gibi",
                "14 leem livro",
                "5 leem os dois",
            ],
            Proprio(Impossivel),
        ),
        (
            "v-todos-jogam",
            vec!["30 alunos", "18 jogam futebol", "15 jogam vôlei"],
            Num {
                valor: so_um(
                    (0..=15)
                        .filter(|d| {
                            turma(30, 18, 15, *d).is_some_and(|t| contando(&t, (false, false)) == 0)
                        })
                        .map(|x| x as i64)
                        .collect(),
                ),
                metodo: 18 + 15 - 30,
                erros: vec![(CONTA_DUAS, 18 + 15)],
            },
        ),
        (
            "v-total",
            vec![
                "14 alunos fazem natação",
                "11 fazem judô",
                "4 fazem os dois",
                "6 não fazem nenhum",
            ],
            Num {
                valor: so_um(
                    (10..=60)
                        .filter(|t| {
                            turma(*t, 14, 11, 4).is_some_and(|x| contando(&x, (false, false)) == 6)
                        })
                        .map(|x| x as i64)
                        .collect(),
                ),
                metodo: 14 + 11 - 4 + 6,
                erros: vec![(CONTA_DUAS, 14 + 11 + 6), (TIRA_DUAS, 14 + 11 - 2 * 4 + 6)],
            },
        ),
        (
            "v-regra",
            vec![
                "T alunos",
                "F estão num grupo",
                "V estão no outro",
                "D estão nos dois",
            ],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-2-ou-3-ate-20",
            vec!["1 a 20", "múltiplos de 2 ou de 3"],
            Num {
                valor: multiplos(20, 2, 3),
                metodo: 20 / 2 + 20 / 3 - 20 / (2 * 3),
                erros: vec![(CONTA_DUAS, 20 / 2 + 20 / 3)],
            },
        ),
        // Saída.
        (
            "s-nenhum",
            vec![
                "32 alunos",
                "20 gostam de pizza",
                "15 gostam de lasanha",
                "8 gostam das duas",
            ],
            Num {
                valor: nenhum(PIZZA),
                metodo: i(PIZZA[0]) - (i(PIZZA[1] + PIZZA[2] - PIZZA[3])),
                erros: vec![
                    (
                        TIRA_DUAS,
                        i(PIZZA[0]) - i(PIZZA[1] + PIZZA[2] - 2 * PIZZA[3]),
                    ),
                    (COMPLEMENTAR, i(PIZZA[1] + PIZZA[2] - PIZZA[3])),
                ],
            },
        ),
        (
            "s-so-um",
            vec![
                "40 convidados",
                "26 comeram bolo",
                "19 comeram torta",
                "11 comeram os dois",
            ],
            Num {
                valor: em_um_so(&montada(FESTA)),
                metodo: i(FESTA[1] - FESTA[3]) + i(FESTA[2] - FESTA[3]),
                erros: vec![(SO_E_TODOS, em_algum(&montada(FESTA)))],
            },
        ),
        (
            "s-multiplos-3-ou-4",
            vec!["1 a 48", "múltiplos de 3 ou de 4"],
            Num {
                valor: multiplos(48, 3, 4),
                metodo: 48 / 3 + 48 / 4 - 48 / (3 * 4),
                erros: vec![(CONTA_DUAS, 48 / 3 + 48 / 4)],
            },
        ),
        // Prática.
        (
            "p-creche",
            vec![
                "20 crianças",
                "12 sabem nadar",
                "9 usam boné",
                "5 sabem nadar",
            ],
            Num {
                valor: nenhum(CRECHE),
                metodo: i(CRECHE[0]) - i(CRECHE[1] + CRECHE[2] - CRECHE[3]),
                erros: vec![(COMPLEMENTAR, i(CRECHE[1] + CRECHE[2] - CRECHE[3]))],
            },
        ),
        (
            "p-azulejos",
            vec![
                "5 fileiras",
                "8 azulejos",
                "2 fileiras inteiras",
                "3 colunas inteiras",
            ],
            Num {
                valor: pintados(PAREDE[0], PAREDE[1], PAREDE[2], PAREDE[3]),
                // O método: as fileiras, mais as colunas, menos o cruzamento (contado nos dois).
                metodo: i(PAREDE[2] * PAREDE[1] + PAREDE[3] * PAREDE[0] - PAREDE[2] * PAREDE[3]),
                erros: vec![
                    (CONTA_DUAS, i(PAREDE[2] * PAREDE[1] + PAREDE[3] * PAREDE[0])),
                    (
                        TIRA_DUAS,
                        i(PAREDE[2] * PAREDE[1] + PAREDE[3] * PAREDE[0])
                            - 2 * i(PAREDE[2] * PAREDE[3]),
                    ),
                ],
            },
        ),
        (
            "p-tres-instrumentos",
            vec![
                "38 alunos",
                "18 tocam violão",
                "15 tocam flauta",
                "12 tocam teclado",
                "7 tocam violão e flauta",
                "5 tocam flauta e teclado",
                "6 tocam violão e teclado",
                "3 alunos tocam os três",
            ],
            Proprio(TresInstrumentos),
        ),
    ]
}

/// O diagrama de `p-tres-instrumentos` bate com os dados e a conta por regiões dá o mesmo que a conta dos alunos.
fn nenhum_dos_tres(t: &Tres) -> i64 {
    let alunos = escola(t).expect("diagrama fecha");
    // Os tamanhos de cada grupo, de cada par e dos três saem da turma montada.
    let no = |f: &dyn Fn(&[bool; 3]) -> bool| alunos.iter().filter(|a| f(a)).count();
    for g in 0..3 {
        assert_eq!(no(&|a| a[g]), t.grupos[g], "grupo {g}");
    }
    for (k, (x, y)) in [(0, 1), (1, 2), (0, 2)].into_iter().enumerate() {
        assert_eq!(no(&|a| a[x] && a[y]), t.pares[k], "par {k}");
    }
    assert_eq!(no(&|a| a.iter().all(|v| *v)), t.todos);
    assert_eq!(alunos.len(), t.total);
    alunos.iter().filter(|a| a.iter().all(|v| !*v)).count() as i64
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Impossivel => erros_da_tabela(&IMPOSSIVEL),
        Regra => erros_da_tabela(&REGRA),
        TresInstrumentos => vec![],
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Impossivel => {
            // 18 + 14 − 5 = 27 passa dos 25: a turma não existe, e nenhum número serve.
            assert!(turma(25, 18, 14, 5).is_none());
            confere_gabarito(p, None);
            confere_formulas(p, &IMPOSSIVEL, |dito| dito.is_none());
        }
        Regra => {
            // Só a correta acerta em toda turma de até 12 alunos, com F, V e D possíveis.
            confere_formulas(p, &REGRA, |conta| {
                (0..=12).all(|t| {
                    (0..=t).all(|f| {
                        (0..=t).all(|v| {
                            (0..=f.min(v)).all(|d| {
                                turma(t as usize, f as usize, v as usize, d as usize).is_none_or(
                                    |alunos| contando(&alunos, (false, false)) == conta(t, f, v, d),
                                )
                            })
                        })
                    })
                })
            });
        }
        TresInstrumentos => {
            let por_alunos = nenhum_dos_tres(&MUSICA);
            let por_regioes = i(MUSICA.total) - algum_dos_tres(&MUSICA);
            assert_eq!(por_alunos, por_regioes);
            confere_gabarito(p, Some(inteiro(por_alunos)));
            confere_distratores(p, |x| *x == inteiro(por_alunos));
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let (ing, esp, dois) = IDIOMAS_A_B;
    confere_explicacao(
        aula,
        "ex-so-ingles",
        format!("{ing} − {dois} = {}", ing - dois),
    );
    confere_explicacao(
        aula,
        "ex-pelo-menos-um",
        format!("{ing} + {esp} − {dois} = {}", ing + esp - dois),
    );
    confere_explicacao(
        aula,
        "ex-nenhum",
        format!(
            "{} − {} = {}",
            IDIOMAS[0],
            ing + esp - dois,
            nenhum(IDIOMAS)
        ),
    );
    confere_explicacao(
        aula,
        "ex-os-dois",
        format!(
            "{} − 6 = {} fazem pelo menos uma, e {ing} + {esp} − {} = {}",
            IDIOMAS[0],
            IDIOMAS[0] - 6,
            IDIOMAS[0] - 6,
            ing + esp - (i(IDIOMAS[0]) - 6)
        ),
    );
    confere_explicacao(
        aula,
        "v-multiplos-2-ou-5",
        format!(
            "{} múltiplos de 2 e {} de 5, e os {} de 10 estão nos dois: {} + {} − {} = {}",
            50 / 2,
            50 / 5,
            50 / 10,
            50 / 2,
            50 / 5,
            50 / 10,
            multiplos(50, 2, 5)
        ),
    );
    confere_explicacao(
        aula,
        "v-dentro",
        format!("{} ficam de fora", nenhum([30, 19, 8, 8])),
    );
    confere_explicacao(
        aula,
        "v-todos-jogam",
        format!("18 + 15 = {} passa dos 30 por {}", 18 + 15, 18 + 15 - 30),
    );
    confere_explicacao(
        aula,
        "v-total",
        format!(
            "14 + 11 − 4 = {} fazem algum esporte, e {} + 6 = 27",
            14 + 11 - 4,
            14 + 11 - 4
        ),
    );
    confere_explicacao(
        aula,
        "sv-2-ou-3-ate-20",
        format!(
            "{} múltiplos de 2 e {} de 3, e os {} de 6 estão nos dois: {} + {} − {} = {}",
            20 / 2,
            20 / 3,
            20 / 6,
            20 / 2,
            20 / 3,
            20 / 6,
            multiplos(20, 2, 3)
        ),
    );
    let [total, a, b, d] = PIZZA;
    confere_explicacao(
        aula,
        "s-nenhum",
        format!(
            "{a} + {b} − {d} = {} gostam de alguma, e {total} − {} = {}",
            a + b - d,
            a + b - d,
            nenhum(PIZZA)
        ),
    );
    let [_, bolo, torta, os_dois] = FESTA;
    confere_explicacao(
        aula,
        "s-so-um",
        format!(
            "só bolo são {bolo} − {os_dois} = {}, só torta são {torta} − {os_dois} = {}, e {} + {} = {}",
            bolo - os_dois,
            torta - os_dois,
            bolo - os_dois,
            torta - os_dois,
            em_um_so(&montada(FESTA))
        ),
    );
    confere_explicacao(
        aula,
        "s-multiplos-3-ou-4",
        format!(
            "{} múltiplos de 3 e {} de 4, e os {} de 12 estão nos dois: {} + {} − {} = {}",
            48 / 3,
            48 / 4,
            48 / 12,
            48 / 3,
            48 / 4,
            48 / 12,
            multiplos(48, 3, 4)
        ),
    );
    let [total, nadam, bone, ambos] = CRECHE;
    confere_explicacao(
        aula,
        "p-creche",
        format!(
            "{nadam} + {bone} − {ambos} = {} sabem nadar ou usam boné, e {total} − {} = {}",
            nadam + bone - ambos,
            nadam + bone - ambos,
            nenhum(CRECHE)
        ),
    );
    let [linhas, colunas, pl, pc] = PAREDE;
    confere_explicacao(
        aula,
        "p-azulejos",
        format!(
            "as fileiras cobrem {pl} × {colunas} = {}, as colunas {pc} × {linhas} = {}, e os {pl} × {pc} = {} do cruzamento contam uma vez: {} + {} − {} = {}",
            pl * colunas,
            pc * linhas,
            pl * pc,
            pl * colunas,
            pc * linhas,
            pl * pc,
            pintados(linhas, colunas, pl, pc)
        ),
    );
    let r = regioes(&MUSICA).expect("diagrama fecha");
    confere_explicacao(
        aula,
        "p-tres-instrumentos",
        format!(
            "{} = {} tocam algum, e {} − {} = {}",
            unidos(&r, " + "),
            algum_dos_tres(&MUSICA),
            MUSICA.total,
            algum_dos_tres(&MUSICA),
            nenhum_dos_tres(&MUSICA)
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 22);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 30 alunos, 18 no futebol, 15 no vôlei e 7 nos dois.
    let [total, fut, vol, ambos] = ANCORA;
    let alunos = montada(ANCORA);
    let so_fut = contando(&alunos, (true, false));
    let so_vol = contando(&alunos, (false, true));
    let algum = em_algum(&alunos);
    let nenhum_ = contando(&alunos, (false, false));
    assert_eq!(algum, so_fut + i(ambos) + so_vol);
    assert_eq!(algum, i(fut + vol - ambos));
    let soma = fut + vol;
    // O segundo exemplo: de 1 a 30, múltiplos de 2 ou de 3.
    let (m2, m3, m6) = (30 / 2, 30 / 3, 30 / 6);
    let juntos = multiplos(30, 2, 3);
    assert_eq!(juntos, m2 + m3 - m6);

    confere_falas(
        &falas,
        &[
            format!("onde ficam os {ambos} que jogam os dois"),
            format!(
                "Só futebol: {fut} − {ambos} = {so_fut}. Só vôlei: {vol} − {ambos} = {so_vol}. Em pelo menos um: {so_fut} + {ambos} + {so_vol} = {algum}"
            ),
            format!("Os {ambos} dos dois entram duas vezes em {fut} + {vol}"),
            format!(
                "Então {fut} + {vol} − {ambos} = {algum} jogam algum esporte. Os outros são {total} − {algum} = {nenhum_}"
            ),
            format!("Sim e sim: {ambos}. Futebol sem vôlei: {so_fut}. Vôlei sem futebol: {so_vol}"),
            format!(
                "A coluna do vôlei não tem {total} − {vol} = {} alunos, e {} = {so_fut} + {nenhum_}. A casa que falta vale {nenhum_}",
                total - vol,
                total - vol
            ),
            format!(
                "Cuidado: {fut} + {vol} = {soma} passa de {total}, porque os {ambos} foram contados duas vezes"
            ),
            format!(
                "Em pelo menos um esporte estão {total} − {nenhum_} = {algum}. Como {fut} + {vol} − {algum} = {ambos}, são {ambos} nos dois"
            ),
            format!(
                "Os múltiplos de 2 são {m2} e os de 3 são {m3}. Os de 6 estão nos dois grupos: são {m6}"
            ),
            format!(
                "Então {m2} + {m3} − {m6} = {juntos} são múltiplos de 2 ou de 3. Nenhum dos dois: 30 − {juntos} = {}",
                30 - juntos
            ),
            format!(
                "A escola tem {} alunos. {} fazem inglês, {} fazem espanhol e {} fazem as duas línguas",
                IDIOMAS[0], IDIOMAS[1], IDIOMAS[2], IDIOMAS[3]
            ),
        ],
    );
    // A revisão guarda as peças: 33, 26 e 8.
    confere_pecas_da_revisao(
        aula,
        &format!("Guarde {soma}, {algum} e {so_vol}: esses números aparecem"),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{total} alunos: {fut} futebol, {vol} vôlei, {ambos} os dois"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("nenhum dos dois: {nenhum_}"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("{nenhum_} em nenhum → os dois: {fut} + {vol} − {algum} = {ambos}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("1 a 30, múltiplos de 2 ou de 3: {m2} + {m3} − {m6} = {juntos}"),
    );
    confere_quadro(
        aula,
        "q-diagrama",
        &format!("só futebol {so_fut} + os dois {ambos} + só vôlei {so_vol} = {algum}"),
    );
    confere_quadro(
        aula,
        "q-soma",
        &format!("{fut} + {vol} − {ambos} = {algum}; {total} − {algum} = {nenhum_}"),
    );
    confere_quadro(
        aula,
        "q-tabela",
        &format!(
            "vôlei não: {total} − {vol} = {} = {so_fut} + {nenhum_}",
            total - vol
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{fut} + {vol} = {soma} conta os {ambos} duas vezes"),
    );
    // v-dentro: o vôlei (8) inteiro dentro do futebol (19).
    confere_quadro(
        aula,
        "q-var-dentro",
        &format!(
            "vôlei dentro do futebol: 30 − 19 = {}",
            nenhum([30, 19, 8, 8])
        ),
    );
    assert!(turma(25, 18, 14, 5).is_none());
    confere_quadro(
        aula,
        "q-var-impossivel",
        &format!("18 + 14 − 5 = {} passa de 25: impossível", 18 + 14 - 5),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "comece pelo meio: quem está nos dois entra uma vez só",
    );
    confere_quadro(aula, "q-sint-2", "nenhum = total − pelo menos um");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-multiplos-2-ou-5",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dentro",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-impossivel",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-todos-jogam",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-total",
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
            ("p-creche", "ref-canguru-2023-e-q12"),
            ("p-azulejos", "ref-canguru-2024-e-q3"),
            ("p-tres-instrumentos", "ref-obmep-2022-n1-q6"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // Só para conferir a estrutura citada nas observações (nada disso aparece na aula).
    // Canguru 2023 Q12: 7 casas ao norte e 5 ao sul de uma rodovia, 8 a leste de outra: 4 a oeste, qualquer que seja o
    // jeito de as 8 do leste se dividirem entre o norte e o sul.
    let casas: Vec<usize> = (0..7 + 5).collect();
    for leste in combinacoes(&casas, 8) {
        assert_eq!(casas.iter().filter(|c| !leste.contains(c)).count(), 4);
    }
    // Canguru 2024 Q3: 4 por 7, 2 linhas e 1 coluna pintadas: sobram 12 sem tinta.
    assert_eq!(4 * 7 - pintados(4, 7, 2, 1), 12);
    // OBMEP 2022 Q6: 3 listas de 20, 3 itens nas três e 2 em só duas de cada vez: 50 questões diferentes.
    let provas = Tres {
        total: 50,
        grupos: [20, 20, 20],
        pares: [2 + 3, 2 + 3, 3],
        todos: 3,
    };
    assert_eq!(algum_dos_tres(&provas), 50);
}
