//! `aulas/medidas-tempo-e-dinheiro.json`: somar e subtrair horas e minutos na base 60, converter unidades, troco e preço
//! por unidade. Todo horário vira minutos (`minutos(h, m) = 60 × h + m`); a resposta em "H horas e M minutos" vem de
//! `horario` (divisão por 60) e é comparada com o texto da alternativa. O erro de tratar os minutos como centésimos é
//! recalculado lendo "h,mm" como número decimal (`razao`), exatamente o que o aluno faz. O dinheiro é conta em centavos
//! (`i64`), e as respostas são comparadas como `Numero` exato.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{AlternativaOuNenhum, Rotulo, confere_com_nenhum, confere_rotulo, erros_do_rotulo};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M};

const ID: &str = "medidas-tempo-e-dinheiro";

const BASE_100: &str = "e-base-100";
const LEVAR: &str = "e-esquece-de-levar-a-hora";
const PASSA_24: &str = "e-passa-de-24";
const MULTIPLICA: &str = "e-esquece-de-multiplicar";
const MARCA: &str = "e-marca-e-minuto";

/// Minutos num dia.
const DIA: i64 = 24 * 60;

/// O horário `h` horas e `m` minutos em minutos desde a meia-noite.
fn minutos(h: i64, m: i64) -> i64 {
    60 * h + m
}

/// Um total de minutos como (horas, minutos, dias depois): a divisão por 60 (quociente = horas, resto = minutos), com a
/// volta ao zero depois das 24 horas.
fn horario(total: i64) -> (i64, i64, i64) {
    (total % DIA / 60, total % 60, total / DIA)
}

/// "17 horas e 23 minutos" (no singular, "1 hora" e "1 minuto").
fn texto_horario(h: i64, m: i64) -> String {
    format!(
        "{h} {} e {m} {}",
        if h == 1 { "hora" } else { "horas" },
        if m == 1 { "minuto" } else { "minutos" }
    )
}

/// O texto de um total de minutos como horário, com o aviso de dia seguinte.
fn texto_do_total(total: i64) -> String {
    let (h, m, dias) = horario(total);
    if dias > 0 {
        format!("{} do dia seguinte", texto_horario(h, m))
    } else {
        texto_horario(h, m)
    }
}

/// O horário `h` e `m` escrito como número decimal `h,mm` (a leitura de quem trata os minutos como centésimos).
fn decimal(h: i64, m: i64) -> Numero {
    razao(100 * h + m, 100)
}

/// O decimal `h,mm` em centésimos (14,45 → 1445).
fn centesimos(d: Numero) -> i64 {
    d.numerador() * 100 / d.denominador()
}

/// A diferença `depois − antes` feita como decimais (o erro), lida de volta como "h horas e mm minutos".
fn diferenca_em_base_100(antes: (i64, i64), depois: (i64, i64)) -> (i64, i64) {
    let resultado = razao(
        centesimos(decimal(depois.0, depois.1)) - centesimos(decimal(antes.0, antes.1)),
        100,
    );
    (centesimos(resultado) / 100, centesimos(resultado) % 100)
}

/// A mesma diferença em minutos, lendo o resultado decimal `h,mm` como h horas e mm minutos.
fn minutos_em_base_100(antes: (i64, i64), depois: (i64, i64)) -> i64 {
    let (h, m) = diferenca_em_base_100(antes, depois);
    minutos(h, m)
}

/// Dinheiro em centavos como [`Numero`] em reais (`2375` → 23,75).
fn reais(centavos: i64) -> Numero {
    razao(centavos, 100)
}

/// Centavos em reais com vírgula, como a aula escreve (`875` → `8,75`).
fn com_virgula(centavos: i64) -> String {
    format!("{},{:02}", centavos / 100, centavos % 100)
}

/// `R$ 2,75` como a aula escreve no quadro.
fn moeda(centavos: i64) -> String {
    format!("R$ {}", com_virgula(centavos))
}

// As regras de origem dos erros de horário: cada uma devolve o texto que a resposta errada diz.

/// `e-esquece-de-levar-a-hora`, na soma: as horas somam com as horas e os minutos com os minutos, sem trocar 60 por 1.
fn soma_sem_levar(a: (i64, i64), b: (i64, i64)) -> String {
    texto_horario(a.0 + b.0, a.1 + b.1)
}

/// `e-esquece-de-levar-a-hora`, na subtração: empresta 60 minutos e não tira a hora emprestada.
fn subtracao_sem_tirar_a_hora(maior: (i64, i64), menor: (i64, i64)) -> String {
    texto_horario(maior.0 - menor.0, maior.1 + 60 - menor.1)
}

/// `e-passa-de-24`: o total, sem voltar ao zero depois das 24 horas.
fn sem_virar_o_dia(total: i64) -> String {
    texto_horario(total / 60, total % 60)
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// Múltipla escolha cujas alternativas são horários.
    Horario(Rotulo),
    /// `v-moedas`: quantas moedas de 25 e de 50 centavos formam R$ 3,10.
    Moedas,
    /// `v-regra`: a soma de P h M min com R h N min quando M + N passa de 59.
    Regra,
}
use Especifico::{Horario, Moedas, Regra};

/// Um horário para as alternativas, a partir da conta: o certo e as alternativas `(texto, erro)`, na ordem do JSON.
fn horarios(
    correta: String,
    alternativas: Vec<(String, Option<&'static str>)>,
) -> Caso<Especifico, Numero> {
    Proprio(Horario(Rotulo {
        correta,
        alternativas,
    }))
}

/// `v-moedas`, na ordem do JSON: `Some(k)` diz "k moedas", `None` diz que não existe.
const MOEDAS: [AlternativaOuNenhum; 5] = [
    ("6", Some(6), None),
    ("7", Some(7), None),
    (
        "Nenhum: com moedas de 25 e de 50 centavos, o total é sempre um múltiplo de 25 centavos",
        None,
        None,
    ),
    ("11", Some(11), None),
    ("12", Some(12), None),
];

/// O resultado de somar `P h M min` com `R h N min` como a alternativa o diz: (horas, minutos).
type Soma = fn(i64, i64, i64, i64) -> (i64, i64);

/// `v-regra`, na ordem do JSON (P, M, R, N), com o erro de cada uma.
const REGRA: [(&str, Soma, Option<&str>); 5] = [
    (
        "P + R horas e M + N minutos",
        |p, m, r, n| (p + r, m + n),
        Some(LEVAR),
    ),
    (
        "P + R horas e M + N − 60 minutos",
        |p, m, r, n| (p + r, m + n - 60),
        Some(LEVAR),
    ),
    (
        "P + R + 1 horas e M + N − 100 minutos",
        |p, m, r, n| (p + r + 1, m + n - 100),
        Some(BASE_100),
    ),
    (
        "P × R horas e M + N minutos",
        |p, m, r, n| (p * r, m + n),
        None,
    ),
    (
        "P + R + 1 horas e M + N − 60 minutos",
        |p, m, r, n| (p + r + 1, m + n - 60),
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico, Numero>> {
    // A âncora e o problema novo da exploração.
    let onibus = ((9, 50), (13, 15));
    vec![
        // Revisão.
        (
            "r-14-vezes-60",
            vec!["14 × 60"],
            Conta {
                valor: inteiro((0..14).map(|_| 60).sum()),
                metodo: inteiro(14 * 60),
            },
        ),
        (
            "r-45-mais-38",
            vec!["45 + 38"],
            Conta {
                valor: inteiro((0..38).fold(45, |soma, _| soma + 1)),
                metodo: inteiro(45 + 38),
            },
        ),
        (
            "r-83-menos-60",
            vec!["83 − 60"],
            Conta {
                valor: inteiro((0..60).fold(83, |resto, _| resto - 1)),
                metodo: inteiro(83 - 60),
            },
        ),
        // Exploração: o ônibus de 9h50 a 13h15.
        (
            "ex-minutos",
            vec!["9 horas e 50 minutos", "13 horas e 15 minutos"],
            Num {
                // Minuto a minuto, de 9h50 até 13h15.
                valor: inteiro((minutos(9, 50)..minutos(13, 15)).count() as i64),
                metodo: inteiro(minutos(13, 15) - minutos(9, 50)),
                // 13,15 − 9,50 = 3,65, lido como 3 horas e 65 minutos.
                erros: vec![(BASE_100, inteiro(minutos_em_base_100(onibus.0, onibus.1)))],
            },
        ),
        (
            "ex-horas-e-minutos",
            vec!["9 horas e 50 minutos", "13 horas e 15 minutos"],
            horarios(
                {
                    let (h, m, _) = horario(minutos(13, 15) - minutos(9, 50));
                    texto_horario(h, m)
                },
                {
                    let (h, m) = diferenca_em_base_100(onibus.0, onibus.1);
                    vec![
                        (texto_horario(h, m), Some(BASE_100)),
                        (texto_horario(4, 25), None),
                        (texto_horario(3, 25), None),
                        (texto_horario(3, 35), None),
                        (texto_horario(2, 25), None),
                    ]
                },
            ),
        ),
        (
            "ex-faltam",
            vec!["9 horas e 50 minutos"],
            Num {
                // Minuto a minuto até a próxima hora cheia.
                valor: inteiro(
                    (0..)
                        .find(|k| (minutos(9, 50) + k) % 60 == 0)
                        .expect("existe"),
                ),
                metodo: inteiro(60 - 50),
                // 10,00 − 9,50 = 0,50: 50 minutos.
                erros: vec![(BASE_100, inteiro(minutos_em_base_100((9, 50), (10, 0))))],
            },
        ),
        (
            "ex-volta",
            vec!["3 horas e 40 minutos", "20 horas e 10 minutos"],
            horarios(
                {
                    let (h, m, _) = horario(minutos(20, 10) - minutos(3, 40));
                    texto_horario(h, m)
                },
                {
                    let (h, m) = diferenca_em_base_100((3, 40), (20, 10));
                    vec![
                        (texto_horario(h, m), Some(BASE_100)),
                        (subtracao_sem_tirar_a_hora((20, 10), (3, 40)), Some(LEVAR)),
                        (texto_horario(16, 30), None),
                        // Soma em vez de subtrair.
                        (texto_do_total(minutos(20, 10) + minutos(3, 40)), None),
                        (texto_horario(16, 50), None),
                    ]
                },
            ),
        ),
        // Variação.
        (
            "v-episodios",
            vec!["Três episódios de 48 minutos", "19 horas e 30 minutos"],
            horarios(
                {
                    let (h, m, _) = horario(minutos(19, 30) + 3 * 48);
                    texto_horario(h, m)
                },
                {
                    let (h1, m1, _) = horario(minutos(19, 30) + 48);
                    vec![
                        // Um episódio só.
                        (texto_horario(h1, m1), Some(MULTIPLICA)),
                        // Soma os 144 minutos só aos minutos.
                        (texto_horario(19, 30 + 3 * 48), Some(LEVAR)),
                        (texto_horario(21, 54), None),
                        (texto_horario(22, 14), None),
                        (texto_horario(21, 44), None),
                    ]
                },
            ),
        ),
        (
            "v-troco",
            vec!["3 cadernos", "R$ 8,75", "R$ 50,00"],
            Num {
                valor: reais(5000 - 3 * 875),
                // Tira um caderno por vez da nota.
                metodo: reais((0..3).fold(5000, |resto, _| resto - 875)),
                // Tira o preço de um só caderno.
                erros: vec![(MULTIPLICA, reais(5000 - 875))],
            },
        ),
        (
            "v-moedas",
            vec!["25 centavos", "50 centavos", "R$ 3,10"],
            Proprio(Moedas),
        ),
        (
            "v-meia-noite",
            vec!["22 horas e 40 minutos", "3 horas e 35 minutos"],
            horarios(
                texto_do_total(minutos(22, 40) + minutos(3, 35)),
                vec![
                    (texto_horario(1, 15) + " do dia seguinte", None),
                    // Sem voltar ao zero depois das 24 horas.
                    (
                        sem_virar_o_dia(minutos(22, 40) + minutos(3, 35)),
                        Some(PASSA_24),
                    ),
                    (texto_horario(2, 15) + " do dia seguinte", None),
                    // Soma horas e minutos sem trocar 60 por 1.
                    (soma_sem_levar((22, 40), (3, 35)), Some(LEVAR)),
                    (texto_horario(3, 15) + " do dia seguinte", None),
                ],
            ),
        ),
        (
            "v-comecou",
            vec!["1 hora e 55 minutos", "21 horas e 10 minutos"],
            horarios(
                {
                    let (h, m, _) = horario(minutos(21, 10) - minutos(1, 55));
                    texto_horario(h, m)
                },
                {
                    let (h, m) = diferenca_em_base_100((1, 55), (21, 10));
                    vec![
                        (texto_horario(h, m), Some(BASE_100)),
                        // Soma em vez de subtrair.
                        (texto_do_total(minutos(21, 10) + minutos(1, 55)), None),
                        (texto_horario(19, 15), None),
                        (subtracao_sem_tirar_a_hora((21, 10), (1, 55)), Some(LEVAR)),
                        (texto_horario(19, 5), None),
                    ]
                },
            ),
        ),
        (
            "v-regra",
            vec!["P horas e M minutos", "R horas e N minutos"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-minutos",
            vec!["3 horas e 20 minutos"],
            Num {
                // Minuto a minuto, de 0 até 3 horas e 20 minutos.
                valor: inteiro((0..minutos(3, 20)).count() as i64),
                metodo: inteiro(3 * 60 + 20),
                // 3,20 lido como 320 (a hora com 100 minutos).
                erros: vec![(BASE_100, inteiro(centesimos(decimal(3, 20))))],
            },
        ),
        // Saída.
        (
            "s-aula",
            vec!["7 horas e 25 minutos", "4 horas e 50 minutos"],
            horarios(
                {
                    let (h, m, _) = horario(minutos(7, 25) + minutos(4, 50));
                    texto_horario(h, m)
                },
                vec![
                    (soma_sem_levar((7, 25), (4, 50)), Some(LEVAR)),
                    (texto_horario(11, 15), None),
                    (texto_horario(12, 15), None),
                    (texto_horario(12, 35), None),
                    (texto_horario(12, 75), None),
                ],
            ),
        ),
        (
            "s-picoles",
            vec!["R$ 2,50", "6 picolés", "R$ 20,00"],
            Num {
                valor: reais(2000 - 6 * 250),
                metodo: reais((0..6).fold(2000, |resto, _| resto - 250)),
                // Tira o preço de um só picolé.
                erros: vec![(MULTIPLICA, reais(2000 - 250))],
            },
        ),
        (
            "s-fora",
            vec!["10 horas e 35 minutos", "13 horas e 5 minutos"],
            Num {
                valor: inteiro((minutos(10, 35)..minutos(13, 5)).count() as i64),
                metodo: inteiro(minutos(13, 5) - minutos(10, 35)),
                // 13,05 − 10,35 = 2,70, lido como 2 horas e 70 minutos.
                erros: vec![(BASE_100, inteiro(minutos_em_base_100((10, 35), (13, 5))))],
            },
        ),
        // Prática.
        (
            "p-relogio",
            vec![
                "60 marcas",
                "12 minutos",
                "marca 44",
                "4 horas e 36 minutos",
            ],
            Num {
                // Minuto a minuto: o ponteiro anda uma marca a cada 12 minutos fora.
                valor: inteiro(marca_depois(44, minutos(4, 36))),
                metodo: inteiro((44 + minutos(4, 36) / MINUTOS_POR_MARCA) % 60),
                // Conta os minutos como se fossem marcas: soma 276 marcas.
                erros: vec![(MARCA, inteiro((44 + minutos(4, 36)) % 60))],
            },
        ),
        (
            "p-episodios",
            vec!["150 episódios", "26 minutos", "2 minutos"],
            Num {
                valor: inteiro((0..150).map(|_| 26 - 2).sum::<i64>() / 60),
                metodo: inteiro(150 * (26 - 2) / 60),
                // 3.600 minutos divididos por 100.
                erros: vec![(BASE_100, inteiro(150 * (26 - 2) / 100))],
            },
        ),
        (
            "p-notas",
            vec!["R$ 37", "R$ 5", "R$ 1"],
            Num {
                // O menor número de peças: notas de 0 a 7, o resto em moedas de R$ 1.
                valor: inteiro(
                    (0..=37 / 5)
                        .map(|notas| notas + (37 - 5 * notas))
                        .min()
                        .expect("existe"),
                ),
                // O máximo de notas e o resto em moedas.
                metodo: inteiro(37 / 5 + 37 % 5),
                erros: vec![],
            },
        ),
    ]
}

/// Quantos minutos leva o ponteiro das horas de uma marca à seguinte no relógio de `p-relogio`.
const MINUTOS_POR_MARCA: i64 = 12;

/// A marca (de 0 a 59) onde o ponteiro está depois de `fora` minutos, partindo da marca `de`, minuto a minuto: a cada
/// `MINUTOS_POR_MARCA` minutos ele passa para a marca seguinte, voltando ao 0 depois do 59.
fn marca_depois(de: i64, fora: i64) -> i64 {
    let mut marca = de;
    for minuto in 1..=fora {
        if minuto % MINUTOS_POR_MARCA == 0 {
            marca = (marca + 1) % 60;
        }
    }
    marca
}

/// Quantas marcas anda o ponteiro de `de` até `ate` (de 0 a 59), marca a marca, passando pelo 60 (= 0).
fn anda_marcas(de: i64, ate: i64) -> i64 {
    let (mut marca, mut andou) = (de, 0);
    while marca != ate {
        marca = (marca + 1) % 60;
        andou += 1;
    }
    andou
}

/// Há `a` moedas de 25 centavos e `b` de 50 que somam `total` centavos e são `k` moedas ao todo.
fn moedas_que_formam(total: i64, k: i64) -> bool {
    (0..=k).any(|a| 25 * a + 50 * (k - a) == total)
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Horario(r) => erros_do_rotulo(r),
        Moedas => vec![],
        Regra => erros_sem_valor([LEVAR, LEVAR, BASE_100]),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Horario(r) => confere_rotulo(p, r),
        Moedas => {
            // Nenhum par (moedas de 25, moedas de 50) de 0 a 100 soma 310 centavos: 310 não é múltiplo de 25.
            assert_ne!(310 % 25, 0);
            let sem_solucao = (0..=100).all(|a| (0..=100).all(|b| 25 * a + 50 * b != 310));
            confere_com_nenhum(p, &MOEDAS, |k| moedas_que_formam(310, k), sem_solucao);
            // O erro numérico mais tentador: 12 moedas de 25 centavos dão R$ 3,00, e não R$ 3,10.
            assert_eq!(25 * 12, 300);
        }
        Regra => {
            // Só a correta soma certo para P e R de 0 a 9 e M, N de 0 a 59 com M + N passando de 59.
            confere_formulas(p, &REGRA, |soma| {
                (0..=9).all(|pp| {
                    (0..=9).all(|rr| {
                        (0..60).all(|mm| {
                            (0..60).filter(|nn| mm + nn >= 60).all(|nn| {
                                let (h, m, _) = horario(minutos(pp, mm) + minutos(rr, nn));
                                soma(pp, mm, rr, nn) == (h, m)
                            })
                        })
                    })
                })
            });
        }
    });

    // As explicações citam as contas que o teste monta dos dados.
    let aula = valida.aula();
    // Revisão: 83 − 60 passo a passo, tirando primeiro as dezenas.
    let (dezenas, unidades) = (83 / 10 * 10, 83 % 10);
    confere_explicacao(
        aula,
        "r-83-menos-60",
        format!(
            "83 − 60 = {}, porque {dezenas} − 60 = {} e {} + {unidades} = {}",
            83 - 60,
            dezenas - 60,
            dezenas - 60,
            83 - 60
        ),
    );
    let (ida, volta) = (minutos(9, 50), minutos(13, 15));
    confere_explicacao(
        aula,
        "ex-minutos",
        format!(
            "13 horas e 15 minutos são {volta} minutos, 9 horas e 50 minutos são {ida} minutos, e {volta} − {ida} = {}",
            volta - ida
        ),
    );
    confere_explicacao(
        aula,
        "ex-horas-e-minutos",
        format!(
            "a viagem durou {} minutos, e {} ÷ 60 = {}, resto {}",
            volta - ida,
            volta - ida,
            (volta - ida) / 60,
            (volta - ida) % 60
        ),
    );
    confere_explicacao(aula, "ex-faltam", format!("60 − 50 = {}", 60 - 50));
    let (chegou, durou) = (minutos(20, 10), minutos(3, 40));
    let (h, m, _) = horario(chegou - durou);
    confere_explicacao(
        aula,
        "ex-volta",
        format!(
            "{} são {} minutos, 3 horas e 40 são {durou}, e {} − {durou} = {}, que dá {h} horas e {m}",
            texto_horario(20, 10),
            com_milhar(chegou),
            com_milhar(chegou),
            chegou - durou
        ),
    );
    confere_explicacao(
        aula,
        "v-episodios",
        format!(
            "3 × 48 = {} minutos, que são {} a somar às 19 horas e 30 minutos",
            3 * 48,
            texto_horario(3 * 48 / 60, 3 * 48 % 60)
        ),
    );
    confere_explicacao(
        aula,
        "v-troco",
        format!(
            "3 × 8,75 = {} reais, e 50 − {} = {} reais de troco",
            com_virgula(3 * 875),
            com_virgula(3 * 875),
            com_virgula(5000 - 3 * 875)
        ),
    );
    confere_explicacao(aula, "v-moedas", format!("e {} centavos não é", 310));
    confere_explicacao(
        aula,
        "v-meia-noite",
        format!(
            "22 horas e 40 minutos mais 3 horas e 35 minutos dão {}, e 26 − 24 = 2",
            sem_virar_o_dia(minutos(22, 40) + minutos(3, 35))
        ),
    );
    let (fim, filme) = (minutos(21, 10), minutos(1, 55));
    let (h, m, _) = horario(fim - filme);
    confere_explicacao(
        aula,
        "v-comecou",
        format!(
            "{} são {} minutos, 1 hora e 55 são {filme}, e {} − {filme} = {}, que dá {h} horas e {m}",
            texto_horario(21, 10),
            com_milhar(fim),
            com_milhar(fim),
            com_milhar(fim - filme)
        ),
    );
    confere_explicacao(
        aula,
        "sv-minutos",
        format!(
            "3 × 60 = {} minutos, e {} + 20 = {} minutos",
            3 * 60,
            3 * 60,
            minutos(3, 20)
        ),
    );
    let (h, m, _) = horario(minutos(7, 25) + minutos(4, 50));
    confere_explicacao(
        aula,
        "s-aula",
        format!(
            "{} são {} minutos, 4 horas e 50 são {}, e {} + {} = {}, que dá {h} horas e {m}",
            texto_horario(7, 25),
            minutos(7, 25),
            minutos(4, 50),
            minutos(7, 25),
            minutos(4, 50),
            minutos(7, 25) + minutos(4, 50)
        ),
    );
    confere_explicacao(
        aula,
        "s-picoles",
        format!(
            "6 × 2,50 = {} reais, e 20 − {} = {} reais de troco",
            6 * 250 / 100,
            6 * 250 / 100,
            (2000 - 6 * 250) / 100
        ),
    );
    confere_explicacao(
        aula,
        "s-fora",
        format!(
            "13 horas e 5 minutos são {} minutos, 10 horas e 35 minutos são {} minutos, e {} − {} = {}",
            minutos(13, 5),
            minutos(10, 35),
            minutos(13, 5),
            minutos(10, 35),
            minutos(13, 5) - minutos(10, 35)
        ),
    );
    // `p-relogio`: 4 horas e 36 minutos são 276 minutos, 276 ÷ 12 = 23 marcas, 44 + 23 = 67 e 67 − 60 = 7.
    let fora = minutos(4, 36);
    let marcas = fora / MINUTOS_POR_MARCA;
    assert_eq!(fora % MINUTOS_POR_MARCA, 0);
    confere_explicacao(
        aula,
        "p-relogio",
        format!(
            "{} são {fora} minutos, {fora} ÷ {MINUTOS_POR_MARCA} = {marcas} marcas, e 44 + {marcas} = {}, que passa do 60 e volta: {} − 60 = {}",
            texto_horario(4, 36),
            44 + marcas,
            44 + marcas,
            marca_depois(44, fora)
        ),
    );
    confere_explicacao(
        aula,
        "p-episodios",
        format!(
            "26 − 2 = {} minutos, 150 × {} = {} minutos, e {} ÷ 60 = {} horas",
            26 - 2,
            26 - 2,
            com_milhar(150 * 24),
            com_milhar(150 * 24),
            150 * 24 / 60
        ),
    );
    // `p-notas`: o máximo de notas de R$ 5 e o resto em moedas de R$ 1.
    confere_explicacao(
        aula,
        "p-notas",
        format!(
            "o melhor é usar o máximo de notas: {} notas valem R$ {}, e faltam R$ {}, que são {} moedas; {} + {} = {} peças",
            37 / 5,
            5 * (37 / 5),
            37 - 5 * (37 / 5),
            37 % 5,
            37 / 5,
            37 % 5,
            37 / 5 + 37 % 5
        ),
    );
    // A questão real que a aula não cita no enunciado: OBMEP 2023 F1 Q17 (relógio com 12 minutos por marca, das marcas
    // 32 a 11 → 7 horas e 48 minutos).
    let real = anda_marcas(32, 11) * 12;
    assert_eq!(horario(real).0, 7);
    assert_eq!(horario(real).1, 48);
    // Com 12 minutos por marca, o mostrador de 60 marcas dá a volta em 12 horas, como o ponteiro das horas.
    assert_eq!(horario(60 * 12), (12, 0, 0));
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 21);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 14 horas e 45 minutos mais 2 horas e 38 minutos.
    let (inicio, duracao) = ((14, 45), (2, 38));
    let (a, b) = (minutos(inicio.0, inicio.1), minutos(duracao.0, duracao.1));
    let total = a + b;
    let (h, m, dias) = horario(total);
    assert_eq!((a, b, total, h, m, dias), (885, 158, 1043, 17, 23, 0));
    // Os três jeitos dão o mesmo horário: tudo em minutos; horas com horas e minutos com minutos; hora cheia.
    let (horas, soma_min) = (inicio.0 + duracao.0, inicio.1 + duracao.1);
    assert_eq!((horas, soma_min), (16, 83));
    assert_eq!((horas + soma_min / 60, soma_min % 60), (h, m));
    let falta_hora_cheia = 60 - inicio.1;
    let sobra = b - falta_hora_cheia;
    assert_eq!(
        minutos(inicio.0 + 1, 0) + sobra,
        total,
        "a hora cheia e o que sobra levam ao mesmo horário"
    );
    assert_eq!((sobra / 60, sobra % 60), (2, 23));
    // O cuidado: 14,45 + 2,38 como decimais dá 16,83 (16 horas e 83 minutos, que não existe).
    assert_eq!(razao(1445, 100), razao(centesimos(decimal(14, 45)), 100));
    let decimais =
        centesimos(decimal(inicio.0, inicio.1)) + centesimos(decimal(duracao.0, duracao.1));
    assert_eq!(decimais, 1683);
    assert_eq!(razao(1445 + 238, 100), razao(1683, 100));
    // A duração: 17h23 − 14h45 pede emprestar 1 hora: 83 − 45 = 38 e 16 − 14 = 2.
    assert_eq!((23 + 60 - 45, 17 - 1 - 14), (38, 2));
    assert_eq!(horario(minutos(17, 23) - minutos(14, 45)), (2, 38, 0));
    // O segundo exemplo: 4 lápis de R$ 2,75; troco de R$ 20,00.
    let (lapis, preco) = (4, 275);
    assert_eq!(lapis * preco, 1100);
    assert_eq!(2000 - lapis * preco, 900);
    assert_eq!((lapis * 200, lapis * 75), (800, 300));

    confere_falas(
        &falas,
        &[
            format!("14 horas e 45 minutos são 14 × 60 + 45 = {a} minutos"),
            format!(
                "2 horas e 38 minutos são 2 × 60 + 38 = {b} minutos. Juntos: {a} + {b} = {} minutos",
                com_milhar(total)
            ),
            format!(
                "{} ÷ 60 = {h}, e o resto é {m}. São {h} horas e {m} minutos",
                com_milhar(total)
            ),
            format!(
                "{} + {} = {horas} horas, e {} + {} = {soma_min} minutos",
                inicio.0, duracao.0, inicio.1, duracao.1
            ),
            format!(
                "{soma_min} minutos são 1 hora e {} minutos. Então {horas} + 1 = {h} horas e {m} minutos",
                soma_min - 60
            ),
            format!("Das 14 horas e 45 minutos até as 15 horas, faltam {falta_hora_cheia} minutos"),
            format!("sobram 2 horas e {} minutos", sobra % 60),
            format!(
                "Então 15 horas mais 2 horas e {} minutos dão {h} horas e {m} minutos",
                sobra % 60
            ),
            format!(
                "14,45 + 2,38 = {},{}, daria {horas} horas e {soma_min} minutos",
                decimais / 100,
                decimais % 100
            ),
            "o filme começou às 14 horas e 45 minutos".to_string(),
            "Ele terminou às 17 horas e 23 minutos".to_string(),
            format!(
                "23 − 45 não dá, troco 1 hora por 60 minutos: {} − 45 = {} minutos",
                23 + 60,
                23 + 60 - 45
            ),
            format!(
                "Sobram {} horas, e {} − 14 = {}. O filme durou 2 horas e 38 minutos",
                17 - 1,
                17 - 1,
                17 - 1 - 14
            ),
            "4 lápis de R$ 2,75 cada".to_string(),
            format!(
                "4 × 2,75 = {} reais, porque 4 × 2 = {} e 4 × 0,75 = {}",
                lapis * preco / 100,
                lapis * 200 / 100,
                lapis * 75 / 100
            ),
            format!(
                "o troco é 20 − {} = {} reais",
                lapis * preco / 100,
                (2000 - lapis * preco) / 100
            ),
            "um ônibus saiu às 9 horas e 50 minutos".to_string(),
            "Ele chegou às 13 horas e 15 minutos".to_string(),
        ],
    );
    // A revisão guarda as peças: 14 × 60 = 840, 45 + 38 = 83 e 83 − 60 = 23.
    assert_eq!((14 * 60, 45 + 38, 45 + 38 - 60), (840, 83, 23));
    confere_pecas_da_revisao(aula, "Guarde 840, 83 e 23");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "{}h{} + {}h{} = ?",
            inicio.0, inicio.1, duracao.0, duracao.1
        ),
    );
    confere_quadro(aula, "q-ancora-2", &format!("terminou às {h}h{m}"));
    confere_quadro(
        aula,
        "q-duracao",
        &format!(
            "{h}h{m} − {}h{}: {} − 45 = {}; {} − 14 = {} → 2h38",
            inicio.0,
            inicio.1,
            23 + 60,
            23 + 60 - 45,
            17 - 1,
            17 - 1 - 14
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{lapis} × {} = R$ {},00; troco 20 − {} = R$ {},00",
            moeda(preco),
            lapis * preco / 100,
            lapis * preco / 100,
            (2000 - lapis * preco) / 100
        ),
    );
    confere_quadro(
        aula,
        "q-minutos",
        &format!(
            "{a} + {b} = {} min; {} ÷ 60 = {h}, resto {m}",
            com_milhar(total),
            com_milhar(total)
        ),
    );
    confere_quadro(
        aula,
        "q-separado",
        &format!("{horas} h e {soma_min} min = {h} h e {m} min"),
    );
    confere_quadro(
        aula,
        "q-hora-cheia",
        &format!(
            "14h45 + {falta_hora_cheia} min = 15h; + 2h{} = {h}h{m}",
            sobra % 60
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "14,45 + 2,38 = {},{}: {horas} h e {soma_min} min não existe",
            decimais / 100,
            decimais % 100
        ),
    );
    // Variações: a meia-noite e as moedas.
    let plantao = minutos(22, 40) + minutos(3, 35);
    assert_eq!(
        (plantao / 60, plantao % 60, horario(plantao)),
        (26, 15, (2, 15, 1))
    );
    confere_quadro(
        aula,
        "q-var-meia-noite",
        &format!(
            "22h40 + 3h35 = {}h{} → 2h15 do dia seguinte",
            plantao / 60,
            plantao % 60
        ),
    );
    confere_quadro(
        aula,
        "q-var-moedas",
        &format!(
            "25 e 50 centavos: só múltiplos de 25 → {} não dá",
            moeda(310)
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "1 hora = 60 minutos: passe para minutos ou complete a hora cheia; nunca use vírgula nas horas",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "dinheiro: preço × quantidade; troco = pago − gasto; confira com a conta de volta",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-episodios",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-troco",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-moedas",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-meia-noite",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-comecou",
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
            ("p-relogio", "ref-obmep-2023-n1-q17"),
            ("p-episodios", "ref-opm-2023-q1"),
            ("p-notas", "ref-canguru-2025-e-q9"),
        ],
        5,
    );
}
