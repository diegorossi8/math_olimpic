//! `aulas/mmc-e-mdc.json`: quando dois ou mais ciclos voltam a coincidir (menor múltiplo comum) e como repartir sem
//! sobra no maior grupo (maior divisor comum). O encontro sai da **busca** (`primeira_coincidencia`, em `main.rs`) e o
//! maior divisor comum, da interseção das listas de `divisores`. O segundo caminho é a fórmula (`mmc`, `mdc` de `comum`)
//! ou a fatoração (cada primo com a maior quantidade de vezes). Os ciclos de cores saem de `posicao_no_ciclo`.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{AlternativaOuNenhum, confere_com_nenhum, posicao_no_ciclo, primeira_coincidencia};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "mmc-e-mdc";

const MULTIPLICA: &str = "e-multiplica-os-periodos";
const TROCA: &str = "e-troca-mmc-mdc";
const COMECO: &str = "e-conta-o-comeco";
const UM_CICLO: &str = "e-um-ciclo-so";
const ATRASO: &str = "e-ignora-o-atraso";

/// O maior divisor comum de `a` e `b`: o maior elemento comum às listas de divisores.
fn maior_divisor_comum(a: i64, b: i64) -> i64 {
    let de_b = divisores(b);
    divisores(a)
        .into_iter()
        .filter(|d| de_b.contains(d))
        .max()
        .expect("o 1 é divisor de todos")
}

/// Os divisores comuns de `a` e `b`, em ordem crescente.
fn divisores_comuns(a: i64, b: i64) -> Vec<i64> {
    let de_b = divisores(b);
    divisores(a)
        .into_iter()
        .filter(|d| de_b.contains(d))
        .collect()
}

/// O menor múltiplo comum pela fatoração: cada primo com a maior quantidade de vezes que aparece em algum período.
fn pela_fatoracao(periodos: &[i64]) -> Vec<i64> {
    let fatoracoes: Vec<Vec<i64>> = periodos.iter().map(|p| fatoracao(*p)).collect();
    let mut primos: Vec<i64> = fatoracoes.iter().flatten().copied().collect();
    primos.sort_unstable();
    primos.dedup();
    let mut fatores = Vec::new();
    for primo in primos {
        let vezes = fatoracoes
            .iter()
            .map(|f| f.iter().filter(|x| **x == primo).count())
            .max()
            .expect("há períodos");
        fatores.extend(std::iter::repeat_n(primo, vezes));
    }
    fatores
}

/// Quantos `t` de 1 a `ultimo_dia` são múltiplos de todos os períodos (os encontros depois do dia 0).
fn juntos_ate(periodos: &[i64], ultimo_dia: i64) -> i64 {
    (1..=ultimo_dia)
        .filter(|t| periodos.iter().all(|p| t % p == 0))
        .count() as i64
}

/// Os múltiplos de `maior` até a primeira coincidência de `periodos` (inclusive): o método de listar da aula.
fn multiplos_ate_o_encontro(maior: i64, periodos: &[i64]) -> Vec<i64> {
    let encontro = primeira_coincidencia(periodos);
    (1..)
        .map(|k| k * maior)
        .take_while(|m| *m <= encontro)
        .collect()
}

/// Quantas regas (a cada `rega` dias) há de 1 até a primeira coincidência com a adubação (a cada `adubo` dias).
fn regas_ate_o_encontro(rega: i64, adubo: i64) -> i64 {
    let mut regas = 0;
    for dia in 1.. {
        if dia % rega == 0 {
            regas += 1;
        }
        if dia % rega == 0 && dia % adubo == 0 {
            return regas;
        }
    }
    unreachable!("o encontro existe")
}

// As regras de origem dos erros: cada uma devolve o número que a resposta errada diz.

/// `e-multiplica-os-periodos`: o produto dos períodos.
fn produto(periodos: &[i64]) -> i64 {
    periodos.iter().product()
}

/// Os fatores de um texto como `2 × 2 × 5` (ou `2`).
fn fatores_do_texto(texto: &str) -> Vec<i64> {
    texto
        .split(" × ")
        .map(|f| f.parse().expect("fator inteiro"))
        .collect()
}

/// O ciclo de bonés e o de camisetas de `p-bones`.
const BONES: [&str; 4] = ["azul", "branco", "cinza", "preto"];
const CAMISETAS: [&str; 6] = ["verde", "amarela", "vermelha", "roxa", "laranja", "rosa"];
/// Qual criança com a combinação `p-bones` pergunta.
const ORDEM_DA_CRIANCA: usize = 4;
/// O ciclo das lâmpadas dos postes de `p-postes`: uma amarela e três brancas; os múltiplos de 3 têm câmera.
const POSTES: [&str; 4] = ["amarela", "branca", "branca", "branca"];
const PASSO_DA_CAMERA: i64 = 3;
/// Qual poste amarelo com câmera `p-postes` pergunta.
const ORDEM_DO_POSTE: usize = 20;

/// Os postes de 1 em diante com lâmpada amarela e câmera, **por busca** (poste a poste).
fn postes_amarelos_com_camera() -> impl Iterator<Item = i64> {
    (1_i64..)
        .filter(|n| posicao_no_ciclo(&POSTES, *n as usize) == "amarela" && n % PASSO_DA_CAMERA == 0)
}

/// Os postes de 1 em diante com lâmpada amarela (com ou sem câmera).
fn postes_amarelos() -> impl Iterator<Item = i64> {
    (1_i64..).filter(|n| posicao_no_ciclo(&POSTES, *n as usize) == "amarela")
}

/// As crianças de 1 em diante cujo boné e cuja camiseta (ciclos de tamanhos diferentes) são os pedidos, **por busca**
/// (criança a criança).
fn criancas_com(bone: &'static str, camiseta: &'static str) -> impl Iterator<Item = i64> {
    (1_usize..)
        .filter(move |n| {
            posicao_no_ciclo(&BONES, *n) == bone && posicao_no_ciclo(&CAMISETAS, *n) == camiseta
        })
        .map(|n| n as i64)
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-fatoracao`: qual produto de fatores dá o menor múltiplo comum de 4 e 10.
    Fatoracao,
    /// `v-atraso`: dois faróis, um começando no segundo 1.
    Atraso,
    /// `v-regra`: o primeiro encontro de dois ciclos de P e R dias.
    Regra,
}
use Especifico::{Atraso, Fatoracao, Regra};

/// `ex-fatoracao`, na ordem do JSON: o texto de cada alternativa e o erro que ela representa.
const FATORACAO: [(&str, Option<&str>); 5] = [
    ("2 × 5", None),
    ("2 × 2 × 2 × 5", Some(MULTIPLICA)),
    ("2", Some(TROCA)),
    ("2 × 2 × 5", None),
    ("2 × 2 × 5 × 5", None),
];

/// `v-atraso`, na ordem do JSON: `Some(s)` diz "no segundo s", `None` diz que não existe.
const ATRASOS: [AlternativaOuNenhum; 5] = [
    ("24", Some(24), Some(ATRASO)),
    ("25", Some(25), None),
    ("48", Some(48), None),
    (
        "Nenhum: um pisca só nos segundos pares e o outro só nos ímpares",
        None,
        None,
    ),
    ("49", Some(49), None),
];

/// Uma alternativa de `v-regra` é uma fórmula do primeiro encontro de P e R dias.
type Formula = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON, com o erro de cada uma. A correta usa a **fatoração** (o método da aula) e é comparada
/// com a busca.
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    ("P × R dias", |p, r| p * r, Some(MULTIPLICA)),
    (
        "O maior divisor comum de P e R dias",
        maior_divisor_comum,
        Some(TROCA),
    ),
    (
        "O menor múltiplo comum de P e R dias",
        |p, r| pela_fatoracao(&[p, r]).iter().product(),
        None,
    ),
    ("P + R dias", |p, r| p + r, None),
    ("O maior entre P e R dias", |p, r| p.max(r), None),
];

fn casos() -> Vec<Linha<Especifico>> {
    vec![
        // Revisão.
        (
            "r-24-por-6",
            vec!["24 ÷ 6"],
            Conta {
                valor: (1..=24).find(|q| 6 * q == 24).expect("existe"),
                metodo: 24 / 6,
            },
        ),
        (
            "r-24-por-8",
            vec!["24 ÷ 8"],
            Conta {
                valor: (1..=24).find(|q| 8 * q == 24).expect("existe"),
                metodo: 24 / 8,
            },
        ),
        (
            "r-120-por-24",
            vec!["120 ÷ 24"],
            Conta {
                valor: (1..=120).find(|q| 24 * q == 120).expect("existe"),
                metodo: 120 / 24,
            },
        ),
        // Exploração: a Lia (4 dias) e o Caio (10 dias).
        (
            "ex-multiplos",
            vec!["4 dias", "10 dias"],
            Num {
                // O primeiro múltiplo de 10 que também é múltiplo de 4.
                valor: (1..).map(|k| 10 * k).find(|m| m % 4 == 0).expect("existe"),
                metodo: primeira_coincidencia(&[4, 10]),
                erros: vec![
                    (MULTIPLICA, produto(&[4, 10])),
                    (TROCA, maior_divisor_comum(4, 10)),
                ],
            },
        ),
        (
            "ex-fatoracao",
            vec!["4 = 2 × 2", "10 = 2 × 5"],
            Proprio(Fatoracao),
        ),
        (
            "ex-vezes-juntos",
            vec!["4 dias", "10 dias", "dia 60"],
            Num {
                valor: juntos_ate(&[4, 10], 60),
                // Um encontro a cada mmc dias: o quociente da divisão.
                metodo: 60 / mmc(4, 10),
                erros: vec![
                    (COMECO, juntos_ate(&[4, 10], 60) + 1),
                    (MULTIPLICA, 60 / produto(&[4, 10])),
                ],
            },
        ),
        (
            "ex-pacotes",
            vec!["24 figurinhas", "40 adesivos"],
            Num {
                valor: maior_divisor_comum(24, 40),
                metodo: mdc(24, 40),
                erros: vec![(TROCA, primeira_coincidencia(&[24, 40]))],
            },
        ),
        // Variação.
        (
            "v-onibus",
            vec!["12 minutos", "18 minutos"],
            Num {
                valor: primeira_coincidencia(&[12, 18]),
                metodo: mmc(12, 18),
                erros: vec![
                    (MULTIPLICA, produto(&[12, 18])),
                    (TROCA, maior_divisor_comum(12, 18)),
                ],
            },
        ),
        (
            "v-tres-sinos",
            vec!["4", "6", "10 minutos"],
            Num {
                valor: primeira_coincidencia(&[4, 6, 10]),
                metodo: pela_fatoracao(&[4, 6, 10]).iter().product(),
                erros: vec![
                    (MULTIPLICA, produto(&[4, 6, 10])),
                    // Esquece o terceiro sino.
                    (UM_CICLO, primeira_coincidencia(&[4, 6])),
                ],
            },
        ),
        ("v-atraso", vec!["6 em 6", "8 em 8"], Proprio(Atraso)),
        (
            "v-5-e-15",
            vec!["5 dias", "15 dias"],
            Num {
                // As regas (de 5 em 5 dias) até o primeiro dia em que a planta também é adubada (de 15 em 15).
                valor: regas_ate_o_encontro(5, 15),
                metodo: primeira_coincidencia(&[5, 15]) / 5,
                erros: vec![
                    // Multiplica os períodos: o encontro cai no dia 75, com 15 regas.
                    (MULTIPLICA, produto(&[5, 15]) / 5),
                    // Usa o maior divisor comum como se fosse o intervalo do encontro: 1 rega.
                    (TROCA, maior_divisor_comum(5, 15) / 5),
                ],
            },
        ),
        (
            "v-qual-periodo",
            vec!["segundo 40", "8 segundos"],
            Num {
                // Os períodos K de 9 a 14 com o primeiro encontro com o 8 no segundo 40.
                valor: so_um(
                    (9..15)
                        .filter(|k| primeira_coincidencia(&[8, *k]) == 40)
                        .collect(),
                ),
                // Os divisores de 40 nessa faixa.
                metodo: so_um(
                    divisores(40)
                        .into_iter()
                        .filter(|d| (9..15).contains(d))
                        .collect(),
                ),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["P dias", "R dias"], Proprio(Regra)),
        // Síntese.
        (
            "sv-pratos",
            vec!["30 pães de queijo", "45 coxinhas"],
            Num {
                valor: maior_divisor_comum(30, 45),
                metodo: mdc(30, 45),
                erros: vec![(TROCA, primeira_coincidencia(&[30, 45]))],
            },
        ),
        // Saída.
        (
            "s-luzes",
            vec!["10", "15 segundos"],
            Num {
                valor: primeira_coincidencia(&[10, 15]),
                metodo: mmc(10, 15),
                erros: vec![
                    (MULTIPLICA, produto(&[10, 15])),
                    (TROCA, maior_divisor_comum(10, 15)),
                ],
            },
        ),
        (
            "s-buques",
            vec!["42 rosas", "56 margaridas"],
            Num {
                valor: maior_divisor_comum(42, 56),
                metodo: mdc(42, 56),
                erros: vec![(TROCA, primeira_coincidencia(&[42, 56]))],
            },
        ),
        (
            "s-treinos",
            vec!["6 dias", "9 dias", "dia 100"],
            Num {
                valor: juntos_ate(&[6, 9], 100),
                metodo: 100 / mmc(6, 9),
                erros: vec![
                    (COMECO, juntos_ate(&[6, 9], 100) + 1),
                    (MULTIPLICA, 100 / produto(&[6, 9])),
                ],
            },
        ),
        // Prática.
        (
            "p-pistas",
            vec![
                "36 metros de volta",
                "24 metros",
                "ponto de partida",
                "pela primeira vez",
            ],
            Num {
                // Os dois andam metro a metro até estarem os dois no ponto de partida; metros andados até lá.
                valor: metros_do_primeiro(PISTA, CORREDOR),
                metodo: mmc(PISTA, CORREDOR),
                // Multiplica os períodos: 36 × 48 metros.
                erros: vec![(MULTIPLICA, produto(&[PISTA, CORREDOR]))],
            },
        ),
        (
            "p-bones",
            vec!["quarta criança", "boné branco", "camiseta roxa"],
            Num {
                valor: criancas_com("branco", "roxa")
                    .nth(ORDEM_DA_CRIANCA - 1)
                    .expect("a fila não acaba"),
                // A primeira com a combinação e, daí em diante, uma a cada mmc(4, 6) crianças.
                metodo: criancas_com("branco", "roxa").next().expect("existe")
                    + (ORDEM_DA_CRIANCA as i64 - 1)
                        * mmc(BONES.len() as i64, CAMISETAS.len() as i64),
                erros: vec![
                    // Só o boné branco: a quarta criança de boné branco.
                    (
                        UM_CICLO,
                        (1_usize..)
                            .filter(|n| posicao_no_ciclo(&BONES, *n) == "branco")
                            .nth(ORDEM_DA_CRIANCA - 1)
                            .expect("a fila não acaba") as i64,
                    ),
                    // Só a camiseta roxa: a quarta criança de camiseta roxa.
                    (
                        UM_CICLO,
                        (1_usize..)
                            .filter(|n| posicao_no_ciclo(&CAMISETAS, *n) == "roxa")
                            .nth(ORDEM_DA_CRIANCA - 1)
                            .expect("a fila não acaba") as i64,
                    ),
                ],
            },
        ),
        (
            "p-postes",
            vec!["vigésimo", "múltiplo de 3", "amarela"],
            Num {
                // O vigésimo da busca poste a poste.
                valor: postes_amarelos_com_camera()
                    .nth(ORDEM_DO_POSTE - 1)
                    .expect("infinito"),
                // O primeiro vem da busca; os seguintes vêm de mmc(4, 3) em mmc(4, 3).
                metodo: postes_amarelos_com_camera().next().expect("infinito")
                    + (ORDEM_DO_POSTE as i64 - 1) * mmc(POSTES.len() as i64, PASSO_DA_CAMERA),
                erros: vec![
                    // Só a lâmpada: o vigésimo poste amarelo.
                    (
                        UM_CICLO,
                        postes_amarelos().nth(ORDEM_DO_POSTE - 1).expect("infinito"),
                    ),
                    // Só a câmera: o vigésimo múltiplo de 3.
                    (UM_CICLO, PASSO_DA_CAMERA * ORDEM_DO_POSTE as i64),
                ],
            },
        ),
    ]
}

/// A volta da pista de `p-pistas` (36 metros) e a ida e volta do corredor reto de 24 metros (2 × 24), em metros.
const PISTA: i64 = 36;
const LADO_DO_CORREDOR: i64 = 24;
const CORREDOR: i64 = 2 * LADO_DO_CORREDOR;

/// Quantos metros cada um anda até estarem os dois de novo no ponto de partida: um repete um percurso de `a` metros e o
/// outro de `b` metros (os dois saem juntos e andam metro a metro).
fn metros_do_primeiro(a: i64, b: i64) -> i64 {
    (1..)
        .find(|t| t % a == 0 && t % b == 0)
        .expect("o encontro existe")
}

/// O segundo `s` está nos dois ciclos: o primeiro farol (0, 6, 12, …) e o segundo (1, 9, 17, …).
fn pisca_nos_dois(s: i64) -> bool {
    s % 6 == 0 && s % 8 == 1
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        // As alternativas que dizem número guardam o número; as outras, só o id do erro.
        Fatoracao => vec![
            (MULTIPLICA.to_string(), None),
            (TROCA.to_string(), Some(inteiro(maior_divisor_comum(4, 10)))),
        ],
        // O farol que começa no segundo 0 e o que começa no 1 piscam juntos em 24 se o atraso for ignorado.
        Atraso => vec![(
            ATRASO.to_string(),
            Some(inteiro(primeira_coincidencia(&[6, 8]))),
        )],
        Regra => erros_sem_valor([MULTIPLICA, TROCA]),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Fatoracao => {
            // O produto da correta é o menor múltiplo comum (busca) e os fatores são os da fatoração.
            let itens: Vec<(&str, Vec<i64>, Option<&str>)> = FATORACAO
                .iter()
                .map(|(texto, erro)| (*texto, fatores_do_texto(texto), *erro))
                .collect();
            let esperados = pela_fatoracao(&[4, 10]);
            confere_formulas(p, &itens, |fatores| {
                fatores.iter().product::<i64>() == primeira_coincidencia(&[4, 10])
                    && *fatores == esperados
            });
            // O erro de multiplicar é o produto dos períodos (40); o do outro conceito é o divisor comum (2).
            assert_eq!(itens[1].1.iter().product::<i64>(), produto(&[4, 10]));
            assert_eq!(itens[2].1, [maior_divisor_comum(4, 10)]);
        }
        Atraso => {
            // Os segundos de cada farol até 10.000 não se cruzam: não existe resposta.
            let primeiro: Vec<i64> = (0..=10_000).filter(|s| s % 6 == 0).collect();
            let segundo: Vec<i64> = (0..=10_000).filter(|s| s % 8 == 1).collect();
            assert!(primeiro.iter().all(|s| !segundo.contains(s)));
            // O motivo: um só pisca em segundos pares e o outro só em ímpares.
            assert!(primeiro.iter().all(|s| s % 2 == 0));
            assert!(segundo.iter().all(|s| s % 2 == 1));
            confere_com_nenhum(
                p,
                &ATRASOS,
                pisca_nos_dois,
                (0..=10_000).all(|s| !pisca_nos_dois(s)),
            );
        }
        Regra => {
            // Só a correta acerta todos os pares de 1 a 30; cada errada falha em algum.
            confere_formulas(p, &REGRA, |formula| {
                (1..=30).all(|a| (1..=30).all(|b| formula(a, b) == primeira_coincidencia(&[a, b])))
            });
            let formulas: Vec<(&str, Formula, Option<&str>)> = REGRA.to_vec();
            for (texto, formula, _) in &formulas {
                let acertos = (1..=30)
                    .flat_map(|a| (1..=30).map(move |b| (a, b)))
                    .filter(|(a, b)| formula(*a, *b) == primeira_coincidencia(&[*a, *b]))
                    .count();
                if texto.starts_with("O menor") {
                    assert_eq!(acertos, 900);
                } else {
                    assert!(acertos < 900, "`{texto}` também acerta tudo");
                }
            }
        }
    });

    // As explicações citam as listas que o teste monta dos dados.
    let aula = valida.aula();
    confere_explicacao(
        aula,
        "ex-multiplos",
        format!(
            "os múltiplos de 10 são {}, e o {} é múltiplo de 4, porque 4 × {} = {}",
            lista(&multiplos_ate_o_encontro(10, &[4, 10]), "e"),
            primeira_coincidencia(&[4, 10]),
            primeira_coincidencia(&[4, 10]) / 4,
            primeira_coincidencia(&[4, 10])
        ),
    );
    confere_explicacao(
        aula,
        "ex-fatoracao",
        format!(
            "que dá {}: o 2 entra duas vezes",
            primeira_coincidencia(&[4, 10])
        ),
    );
    let encontros: Vec<i64> = (1..=60).filter(|t| t % 4 == 0 && t % 10 == 0).collect();
    confere_explicacao(
        aula,
        "ex-vezes-juntos",
        format!(
            "de {} em {} dias, nos dias {}",
            mmc(4, 10),
            mmc(4, 10),
            lista(&encontros, "e")
        ),
    );
    confere_explicacao(
        aula,
        "ex-pacotes",
        format!(
            "são {}, e o maior é {}, com {} figurinhas e {} adesivos em cada",
            lista(&divisores_comuns(24, 40), "e"),
            maior_divisor_comum(24, 40),
            24 / maior_divisor_comum(24, 40),
            40 / maior_divisor_comum(24, 40)
        ),
    );
    confere_explicacao(
        aula,
        "v-onibus",
        format!(
            "os múltiplos de 18 são {}, e o {} é múltiplo de 12, porque 12 × {} = {}",
            lista(&multiplos_ate_o_encontro(18, &[12, 18]), "e"),
            primeira_coincidencia(&[12, 18]),
            primeira_coincidencia(&[12, 18]) / 12,
            primeira_coincidencia(&[12, 18])
        ),
    );
    confere_explicacao(
        aula,
        "v-tres-sinos",
        format!(
            "{} = {}",
            unidos(&pela_fatoracao(&[4, 6, 10]), " × "),
            primeira_coincidencia(&[4, 6, 10])
        ),
    );
    confere_explicacao(
        aula,
        "v-5-e-15",
        format!(
            "voltam juntas em {} dias, porque 15 já é múltiplo de 5, e {} ÷ 5 = {}",
            primeira_coincidencia(&[5, 15]),
            primeira_coincidencia(&[5, 15]),
            regas_ate_o_encontro(5, 15)
        ),
    );
    confere_explicacao(
        aula,
        "v-qual-periodo",
        format!(
            "o menor múltiplo comum de 8 e de 10 é {}",
            primeira_coincidencia(&[8, 10])
        ),
    );
    confere_explicacao(
        aula,
        "sv-pratos",
        format!(
            "são {}, e o maior é {}",
            lista(&divisores_comuns(30, 45), "e"),
            maior_divisor_comum(30, 45)
        ),
    );
    confere_explicacao(
        aula,
        "s-luzes",
        format!(
            "os múltiplos de 15 são {}, e o {} é múltiplo de 10, porque 10 × {} = {}",
            lista(&multiplos_ate_o_encontro(15, &[10, 15]), "e"),
            primeira_coincidencia(&[10, 15]),
            primeira_coincidencia(&[10, 15]) / 10,
            primeira_coincidencia(&[10, 15])
        ),
    );
    confere_explicacao(
        aula,
        "s-buques",
        format!(
            "com {} rosas e {} margaridas em cada",
            42 / maior_divisor_comum(42, 56),
            56 / maior_divisor_comum(42, 56)
        ),
    );
    let treinos: Vec<i64> = (1..=100).filter(|t| t % 6 == 0 && t % 9 == 0).collect();
    confere_explicacao(
        aula,
        "s-treinos",
        format!(
            "de {} em {} dias, nos dias {}",
            mmc(6, 9),
            mmc(6, 9),
            lista(&treinos, "e")
        ),
    );
    confere_explicacao(
        aula,
        "p-pistas",
        format!(
            "a pista tem {PISTA} e a ida e volta do corredor, 2 × {LADO_DO_CORREDOR} = {CORREDOR}; o menor múltiplo comum de {PISTA} e de {CORREDOR} é {}",
            metros_do_primeiro(PISTA, CORREDOR)
        ),
    );
    let primeira = criancas_com("branco", "roxa").next().expect("existe");
    confere_explicacao(
        aula,
        "p-bones",
        format!(
            "a combinação se repete a cada {}, o menor múltiplo comum de 4 e de 6; a primeira é a {primeira} e a quarta, {primeira} + {} × {} = {}",
            mmc(4, 6),
            ORDEM_DA_CRIANCA - 1,
            mmc(4, 6),
            criancas_com("branco", "roxa")
                .nth(ORDEM_DA_CRIANCA - 1)
                .expect("existe")
        ),
    );
    // Os postes amarelos com câmera: o primeiro (busca), o passo mmc(4, 3) e o vigésimo.
    let com_camera: Vec<i64> = postes_amarelos_com_camera().take(ORDEM_DO_POSTE).collect();
    let passo = mmc(POSTES.len() as i64, PASSO_DA_CAMERA);
    assert!(com_camera.windows(2).all(|w| w[1] - w[0] == passo));
    confere_explicacao(
        aula,
        "p-postes",
        format!(
            "os postes amarelos com câmera são {} e assim por diante, de {passo} em {passo}; o vigésimo é {} + {} × {passo} = {}",
            virgulas(&com_camera[..3]),
            com_camera[0],
            ORDEM_DO_POSTE - 1,
            com_camera[ORDEM_DO_POSTE - 1]
        ),
    );
    // v-qual-periodo: entre 9 e 40 haveria três períodos que dão 40 (10, 20 e 40); a faixa de 9 a 14 deixa só o 10.
    let ate_40: Vec<i64> = (9..=40)
        .filter(|k| primeira_coincidencia(&[8, *k]) == 40)
        .collect();
    assert_eq!(ate_40, [10, 20, 40]);
    // As questões reais (que a aula não cita no enunciado): Canguru 2022 Q21 (percursos de 20 e 30 metros → 3 voltas)
    // e Canguru 2024 Q19 (padrões de 2 e 3 cores em 60 pessoas → 10 com a 1ª cor do primeiro padrão e a 3ª do segundo).
    assert_eq!(metros_do_primeiro(20, 30) / 20, 3);
    let (dois, tres) = (["x", "y"], ["a", "b", "c"]);
    let combinacao = (1..=60)
        .filter(|n| posicao_no_ciclo(&dois, *n) == "x" && posicao_no_ciclo(&tres, *n) == "c")
        .count();
    assert_eq!(combinacao, 10);
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 27);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: faróis de 6 e de 8 segundos.
    let (a, b) = (6, 8);
    let encontro = primeira_coincidencia(&[a, b]);
    assert_eq!(encontro, mmc(a, b));
    let multiplos = multiplos_ate_o_encontro(b, &[a, b]);
    let fatores = pela_fatoracao(&[a, b]);
    assert_eq!(fatores.iter().product::<i64>(), encontro);
    let piscadas_a = encontro / a;
    let piscadas_b = encontro / b;
    assert_eq!(a * piscadas_a, b * piscadas_b);
    // 6 × 8 também é um encontro (os dois dividem o produto), mas não o primeiro.
    assert!(produto(&[a, b]) % a == 0 && produto(&[a, b]) % b == 0 && produto(&[a, b]) > encontro);
    // Incógnita variada: encontros em 2 minutos (120 segundos), sem contar o começo.
    let ate = 120;
    assert_eq!(juntos_ate(&[a, b], ate), ate / encontro);
    // Segundo exemplo: 36 balas e 48 pirulitos.
    let (balas, pirulitos) = (36, 48);
    let comum = maior_divisor_comum(balas, pirulitos);
    assert_eq!(comum, mdc(balas, pirulitos));

    confere_falas(
        &falas,
        &[
            format!("Os múltiplos de {b} são {}", lista(&multiplos, "e")),
            format!(
                "O {encontro} é o primeiro que também é múltiplo de {a}, porque {a} × {} = {encontro}",
                encontro / a
            ),
            format!("Daqui a {encontro} segundos"),
            format!(
                "{a} = {} e {b} = {}",
                unidos(&fatoracao(a), " × "),
                unidos(&fatoracao(b), " × ")
            ),
            format!("{} = {encontro}", unidos(&fatores, " × ")),
            format!("{encontro} ÷ {a} = {piscadas_a} vezes"),
            format!("{encontro} ÷ {b} = {piscadas_b} vezes"),
            format!(
                "{a} × {b} = {} também é um encontro, mas não é o primeiro",
                produto(&[a, b])
            ),
            format!("{ate} segundos"),
            format!("{ate} ÷ {encontro} = {}", ate / encontro),
            format!("{balas} balas e {pirulitos} pirulitos"),
            format!(
                "Os divisores de {balas} são {}",
                lista(&divisores(balas), "e")
            ),
            format!(
                "Os de {pirulitos} são {}",
                lista(&divisores(pirulitos), "e")
            ),
            format!("O maior que está nas duas listas é {comum}"),
            format!(
                "São {comum} saquinhos, com {balas} ÷ {comum} = {} balas e {pirulitos} ÷ {comum} = {} pirulitos",
                balas / comum,
                pirulitos / comum
            ),
            "a Lia treina a cada 4 dias, e o Caio, a cada 10 dias".to_string(),
        ],
    );
    // A revisão guarda as peças: 24 ÷ 6 = 4, 24 ÷ 8 = 3 e 120 ÷ 24 = 5 (as contas da exposição).
    assert_eq!((piscadas_a, piscadas_b, ate / encontro), (4, 3, 5));
    confere_pecas_da_revisao(aula, "vão contar piscadas e encontros");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("faróis: a cada {a} s e a cada {b} s → juntos de novo?"),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("MMC({a}, {b}) = {encontro} segundos"),
    );
    confere_quadro(
        aula,
        "q-encontros",
        &format!(
            "em {ate} s: {ate} ÷ {encontro} = {} encontros",
            ate / encontro
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{balas} balas e {pirulitos} pirulitos: MDC = {comum} → {} balas e {} pirulitos",
            balas / comum,
            pirulitos / comum
        ),
    );
    confere_quadro(
        aula,
        "q-listar",
        &format!("{}: o {encontro} é múltiplo de {a}", virgulas(&multiplos)),
    );
    confere_quadro(
        aula,
        "q-fatorar",
        &format!(
            "{a} = {}; {b} = {} → {} = {encontro}",
            unidos(&fatoracao(a), " × "),
            unidos(&fatoracao(b), " × "),
            unidos(&fatores, " × ")
        ),
    );
    confere_quadro(
        aula,
        "q-piscadas",
        &format!("{encontro} ÷ {a} = {piscadas_a} e {encontro} ÷ {b} = {piscadas_b}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "{a} × {b} = {} também é encontro, mas não o primeiro",
            produto(&[a, b])
        ),
    );
    // Variações: o atraso (pares e ímpares) e o período que cabe no outro.
    confere_quadro(
        aula,
        "q-var-atraso",
        "0, 6, 12, ...: pares; 1, 9, 17, ...: ímpares → nunca",
    );
    confere_quadro(
        aula,
        "q-var-5-15",
        &format!(
            "15 é múltiplo de 5 → em {} dias, {} regas",
            primeira_coincidencia(&[5, 15]),
            regas_ate_o_encontro(5, 15)
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "encontro de ciclos: MMC (o menor múltiplo comum); nem sempre é o produto",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "repartir sem sobra no maior número de grupos: MDC (o maior divisor comum)",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-onibus",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tres-sinos",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-atraso",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-5-e-15",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-periodo",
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
            ("p-pistas", "ref-canguru-2022-e-q21"),
            ("p-bones", "ref-canguru-2024-e-q19"),
            ("p-postes", "ref-obmep-2023-n1-f2-q1"),
        ],
        5,
    );
}
