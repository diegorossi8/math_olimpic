//! `aulas/ciclos-e-calendario.json`: a posição N num padrão que se repete a cada P itens, e o dia da semana de uma data,
//! pelo resto da divisão. Todo gabarito sai de uma **simulação** que anda item a item (`posicao_no_ciclo`, em `main.rs`) e
//! o método da aula (blocos e resto) é o segundo caminho. As regras do calendário saem de `dia_do_mes` (dia a dia) e são
//! conferidas contra datas reais (`olimpic_core::data::Data`) em todos os meses de 2020 a 2030.

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{
    AlternativaOuNenhum, Rotulo, SEMANA, capitalizada, confere_com_nenhum, confere_rotulo, conta,
    erros_do_rotulo, posicao_no_ciclo,
};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};
use olimpic_core::data::Data;

const ID: &str = "ciclos-e-calendario";

const PRIMEIRO: &str = "e-conta-o-primeiro";
const ZERO: &str = "e-resto-zero-primeiro";
const QUOCIENTE: &str = "e-usa-o-quociente";
const BLOCOS: &str = "e-so-blocos-completos";
const MES: &str = "e-ignora-o-tamanho-do-mes";

// Os dias da semana como índices de `SEMANA` (0 = segunda).
const SEGUNDA: usize = 0;
const TERCA: usize = 1;
const QUARTA: usize = 2;
const QUINTA: usize = 3;
const SEXTA: usize = 4;
const SABADO: usize = 5;
const DOMINGO: usize = 6;

/// O ciclo de bandeirinhas da âncora.
const CORES: [&str; 5] = ["vermelha", "azul", "verde", "amarela", "branca"];
/// O ciclo de `s-cor-77`.
const CORES_4: [&str; 4] = ["roxa", "laranja", "rosa", "cinza"];
/// Os dias da semana do planeta Zil (`p-planeta`), na ordem em que se repetem.
const ZIL: [&str; 6] = ["Lum", "Mar", "Nir", "Pol", "Ras", "Tom"];
/// O ano de Zil de `p-planeta`: 3 meses de 50 dias, e o último dia foi o `ULTIMO_ZIL` (índice de `ZIL`).
const DIAS_DO_ANO_ZIL: usize = 3 * 50;
const ULTIMO_ZIL: usize = 3;
/// `p-calendario`: as casas de quinta-feira (coluna 3) das linhas 2, 3 e 4, e a soma dos dias delas.
const CASAS_QUINTA: [(i64, i64); 3] = [(2, 3), (3, 3), (4, 3)];
const SOMA_CASAS: i64 = 48;
/// `p-sextas-impares`: o mês tem 30 dias e a pergunta é o dia 25.
const DIAS_DO_MES: usize = 30;

/// O dia da semana (índice de `SEMANA`) do dia `n` de um mês cujo dia 1 caiu em `inicio`, **dia a dia**: o ciclo da
/// semana começa em `inicio` e o dia `n` é o item de posição `n`.
fn dia_do_mes(inicio: usize, n: usize) -> usize {
    let semana: Vec<usize> = (0..7).map(|i| (inicio + i) % 7).collect();
    posicao_no_ciclo(&semana, n)
}

/// O dia da semana `k` dias depois de `dia`, e `k` dias antes.
fn mais(dia: usize, k: usize) -> usize {
    (dia + k) % 7
}
fn menos(dia: usize, k: usize) -> usize {
    (dia + 7 - k % 7) % 7
}

/// Os dias de um mês de `tamanho` dias, com o dia 1 em `inicio`, que caem no dia da semana `dia`.
fn dias_que_caem(inicio: usize, tamanho: usize, dia: usize) -> Vec<i64> {
    (1..=tamanho)
        .filter(|n| dia_do_mes(inicio, *n) == dia)
        .map(|n| n as i64)
        .collect()
}

/// Quantos dias de um mês de `tamanho` dias, com o dia 1 em `inicio`, caem no dia da semana `dia`.
fn quantos_no_mes(inicio: usize, tamanho: usize, dia: usize) -> i64 {
    dias_que_caem(inicio, tamanho, dia).len() as i64
}

/// O dia da semana de verdade (índice de `SEMANA`) de uma data: 01/01/1970 foi quinta-feira.
fn dia_da_semana_real(data: Data) -> usize {
    (data.dias() + 3).rem_euclid(7) as usize
}

/// A posição `n` de um padrão de `p` itens guardada como número de 1 a `p` (a regra do resto, por simulação).
fn lugar_no_bloco(p: i64, n: i64) -> i64 {
    let bloco: Vec<i64> = (1..=p).collect();
    posicao_no_ciclo(&bloco, n as usize)
}

/// Os itens do ciclo `ciclo` (rotulados) deslocados para começar em `inicio`.
fn comecando_em<'a>(ciclo: &[&'a str], inicio: usize) -> Vec<&'a str> {
    (0..ciclo.len())
        .map(|i| ciclo[(inicio + i) % ciclo.len()])
        .collect()
}

/// O dia (de 1 em diante) da casa da linha `linha` e da coluna `coluna` (0 = segunda) numa folha de calendário cujo dia 1
/// está na coluna `inicio`. Pode sair menor que 1 (casa vazia no começo) ou maior que o mês.
fn dia_da_casa(linha: i64, coluna: i64, inicio: i64) -> i64 {
    7 * (linha - 1) + coluna - inicio + 1
}

/// Os começos de mês (coluna do dia 1) para os quais todas as `casas` (linha, coluna) têm dias dentro de algum mês de 28
/// a 31 dias e somam `soma`.
fn comecos_pela_soma(casas: &[(i64, i64)], soma: i64) -> Vec<usize> {
    let mut comecos = Vec::new();
    for inicio in 0..7_i64 {
        for tamanho in 28..=31_i64 {
            let dias: Vec<i64> = casas
                .iter()
                .map(|(linha, coluna)| dia_da_casa(*linha, *coluna, inicio))
                .collect();
            let dentro = dias.iter().all(|d| (1..=tamanho).contains(d));
            if dentro && dias.iter().sum::<i64>() == soma && !comecos.contains(&(inicio as usize)) {
                comecos.push(inicio as usize);
            }
        }
    }
    comecos
}

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    Rotulo(Rotulo),
    /// `v-quinta-sexta`: a quinta sexta-feira de um mês de 30 dias que começa num sábado.
    QuintaSexta,
    /// `v-regra`: a posição N num padrão de P itens.
    Regra,
}
use Especifico::{QuintaSexta, Regra};

/// Um rótulo de dia da semana para as alternativas.
fn d(dia: usize) -> String {
    SEMANA[dia].to_string()
}

/// Um caso de dia da semana: o certo (da simulação) e as alternativas `(dia, erro)`.
fn dias(correto: usize, alternativas: &[(usize, Option<&'static str>)]) -> Caso<Especifico> {
    Proprio(Especifico::Rotulo(Rotulo {
        correta: d(correto),
        alternativas: alternativas.iter().map(|(x, e)| (d(*x), *e)).collect(),
    }))
}

/// Um caso de rótulos de cor ou de nome: o certo (da simulação) e as alternativas `(rótulo, erro)`.
fn rotulos(correta: &str, alternativas: &[(&str, Option<&'static str>)]) -> Caso<Especifico> {
    Proprio(Especifico::Rotulo(Rotulo {
        correta: capitalizada(correta),
        alternativas: alternativas
            .iter()
            .map(|(x, e)| (capitalizada(x), *e))
            .collect(),
    }))
}

/// `v-quinta-sexta`: as alternativas numéricas, na ordem do JSON (`None` = "Nenhum...").
const QUINTAS_SEXTAS: [AlternativaOuNenhum; 5] = [
    ("28", Some(28), None),
    ("29", Some(29), None),
    (
        "Nenhum: esse mês só tem 4 sextas-feiras (7, 14, 21 e 28)",
        None,
        None,
    ),
    ("31", Some(31), None),
    ("35", Some(35), Some(MES)),
];

/// Uma alternativa de `v-regra` diz em que posição do bloco de 1 a P cai o item N.
type Posicao = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: texto, a posição que a alternativa diz para (N, P) e o erro dela.
const REGRA: [(&str, Posicao, Option<&str>); 5] = [
    (
        "R, o resto de N por P (e 1 quando o resto é 0)",
        |n, p| if n % p == 0 { 1 } else { n % p },
        Some(ZERO),
    ),
    ("N − 1", |n, _| n - 1, None),
    ("O quociente de N por P", |n, p| n / p, Some(QUOCIENTE)),
    ("O resto de P por N", |n, p| p % n, None),
    (
        "R, o resto de N por P (e P quando o resto é 0)",
        |n, p| if n % p == 0 { p } else { n % p },
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico>> {
    let c134 = posicao_no_ciclo(&CORES, 134);
    let c200 = posicao_no_ciclo(&CORES, 200);
    let c77 = posicao_no_ciclo(&CORES_4, 77);
    // `p-planeta`: o primeiro dia do ano é o único cujo ciclo de 150 dias termina no último dia dado.
    let primeiro_zil = so_um(
        (0..ZIL.len())
            .filter(|c| {
                posicao_no_ciclo(&comecando_em(&ZIL, *c), DIAS_DO_ANO_ZIL) == ZIL[ULTIMO_ZIL]
            })
            .collect(),
    );
    // `p-sextas-impares`: o começo do mês em que a primeira e a última sexta-feira são ímpares.
    let comeco_sextas = comeco_com_sextas_impares(DIAS_DO_MES);
    // `p-calendario`: o começo do mês pela soma das três casas.
    let comeco_folha = so_um(comecos_pela_soma(&CASAS_QUINTA, SOMA_CASAS));
    // `v-dia-1`: o único começo em que o dia 25 é sábado.
    let comeco_dia_25 = so_um(
        (0..7)
            .filter(|inicio| dia_do_mes(*inicio, 25) == SABADO)
            .collect(),
    );
    vec![
        // Revisão.
        (
            "r-16-vezes-5",
            vec!["16 × 5"],
            Conta {
                valor: (0..5).map(|_| 16).sum(),
                metodo: 16 * 5,
            },
        ),
        (
            "r-83-menos-80",
            vec!["83 − 80"],
            Conta {
                valor: (0..).find(|k| 80 + k == 83).expect("existe"),
                metodo: 83 - 80,
            },
        ),
        (
            "r-resto-100-por-7",
            vec!["100", "divisão por 7"],
            Conta {
                // O resto: o que sobra tirando 7 enquanto der.
                valor: (0..).map(|k| 100 - 7 * k).find(|r| *r < 7).expect("existe"),
                metodo: 100 % 7,
            },
        ),
        // Exploração: um mês de 31 dias com o dia 1 numa segunda-feira.
        (
            "ex-dia-26",
            vec!["31 dias", "segunda-feira", "dia 26"],
            dias(
                dia_do_mes(SEGUNDA, 26),
                &[
                    // Usa o resto de 26 e não de 25.
                    (mais(SEGUNDA, 26 % 7), Some(PRIMEIRO)),
                    (SEXTA, None),
                    // Usa o quociente de 26 por 7.
                    (mais(SEGUNDA, 26 / 7), Some(QUOCIENTE)),
                    (DOMINGO, None),
                    (SEGUNDA, None),
                ],
            ),
        ),
        (
            "ex-segundas",
            vec!["31 dias", "segunda-feira", "segundas-feiras"],
            Num {
                valor: quantos_no_mes(SEGUNDA, 31, SEGUNDA),
                // Os dias 1, 8, 15, … até 31: de 7 em 7 a partir do dia 1.
                metodo: (1..=31).step_by(7).count() as i64,
                // Conta só as semanas inteiras.
                erros: vec![(BLOCOS, 31 / 7)],
            },
        ),
        (
            "ex-quintas",
            vec!["31 dias", "segunda-feira", "quintas-feiras"],
            Num {
                valor: quantos_no_mes(SEGUNDA, 31, QUINTA),
                // A primeira quinta é o dia 4 (3 dias depois da segunda do dia 1); de 7 em 7.
                metodo: (1 + (QUINTA - SEGUNDA)..=31).step_by(7).count() as i64,
                // Acha que todo dia da semana aparece como a segunda.
                erros: vec![(BLOCOS, quantos_no_mes(SEGUNDA, 31, SEGUNDA))],
            },
        ),
        (
            "ex-proximo-mes",
            vec!["31 dias", "segunda-feira", "mês seguinte"],
            dias(
                dia_do_mes(SEGUNDA, 32),
                &[
                    // Usa 32 dias e não 31.
                    (mais(SEGUNDA, 32 % 7), Some(PRIMEIRO)),
                    // Só as 4 semanas inteiras: volta à segunda.
                    (mais(SEGUNDA, 4 * 7), Some(BLOCOS)),
                    (QUARTA, None),
                    (QUINTA, None),
                    (DOMINGO, None),
                ],
            ),
        ),
        // Variação.
        (
            "v-cor-134",
            vec!["134"],
            rotulos(
                c134,
                &[
                    // Usa o quociente: a cor da posição 134 ÷ 5.
                    (posicao_no_ciclo(&CORES, 134 / 5), Some(QUOCIENTE)),
                    ("azul", None),
                    ("verde", None),
                    ("amarela", None),
                    ("branca", None),
                ],
            ),
        ),
        (
            "v-maio",
            vec!["dia 1 de março", "domingo", "dia 1 de maio"],
            dias(
                // 31 dias de março e 30 de abril: o dia 1 de maio é o dia 62 contando de 1 de março.
                dia_do_mes(DOMINGO, 31 + 30 + 1),
                &[
                    // Só as semanas inteiras de 61 dias.
                    (mais(DOMINGO, 8 * 7), Some(BLOCOS)),
                    // Março com 30 dias: passam 30 + 30 dias.
                    (mais(DOMINGO, (30 + 30) % 7), Some(MES)),
                    (SEXTA, None),
                    // Conta 62 dias e não 61.
                    (mais(DOMINGO, (31 + 30 + 1) % 7), Some(PRIMEIRO)),
                    (SEGUNDA, None),
                ],
            ),
        ),
        (
            "v-quinta-sexta",
            vec!["30 dias", "sábado"],
            Proprio(QuintaSexta),
        ),
        (
            "v-cor-200",
            vec!["200"],
            rotulos(
                c200,
                &[
                    // Trata o resto 0 como a primeira cor.
                    (CORES[200 % 5], Some(ZERO)),
                    ("azul", None),
                    ("verde", None),
                    ("amarela", None),
                    ("branca", None),
                ],
            ),
        ),
        (
            "v-dia-1",
            vec!["dia 25", "sábado"],
            dias(
                comeco_dia_25,
                &[
                    // Volta 25 dias e não 24.
                    (menos(SABADO, 25 % 7), Some(PRIMEIRO)),
                    // Só as semanas inteiras: volta ao sábado.
                    (SABADO, Some(BLOCOS)),
                    (QUARTA, None),
                    (QUINTA, None),
                    (DOMINGO, None),
                ],
            ),
        ),
        ("v-regra", vec!["P itens", "posição N"], Proprio(Regra)),
        // Síntese.
        (
            "sv-50-dias",
            vec!["sábado", "50 dias"],
            dias(
                // Hoje (sábado) é o dia 0: daqui a 50 dias é o item 51 do ciclo que começa no sábado.
                dia_do_mes(SABADO, 51),
                &[
                    // Só as 7 semanas inteiras.
                    (mais(SABADO, 7 * 7), Some(BLOCOS)),
                    (SEGUNDA, None),
                    (SEXTA, None),
                    (DOMINGO, None),
                    (TERCA, None),
                ],
            ),
        ),
        // Saída.
        (
            "s-cor-77",
            vec!["roxa, laranja, rosa e cinza", "77"],
            rotulos(
                c77,
                &[
                    // Usa o quociente: a cor da posição 77 ÷ 4.
                    (posicao_no_ciclo(&CORES_4, 77 / 4), Some(QUOCIENTE)),
                    ("cinza", None),
                    ("roxa", None),
                    ("laranja", None),
                    ("branca", None),
                ],
            ),
        ),
        (
            "s-dia-23",
            vec!["quinta-feira", "dia 23"],
            dias(
                dia_do_mes(QUINTA, 23),
                &[
                    // Usa o resto de 23 e não de 22.
                    (mais(QUINTA, 23 % 7), Some(PRIMEIRO)),
                    (SEXTA, None),
                    // Só as 3 semanas inteiras: volta à quinta.
                    (mais(QUINTA, 3 * 7), Some(BLOCOS)),
                    (DOMINGO, None),
                    (QUARTA, None),
                ],
            ),
        ),
        (
            "s-sabados",
            vec!["31 dias", "sábado"],
            Num {
                valor: quantos_no_mes(SABADO, 31, SABADO),
                metodo: (1..=31).step_by(7).count() as i64,
                erros: vec![(BLOCOS, 31 / 7)],
            },
        ),
        // Prática.
        (
            "p-planeta",
            vec![
                "Lum, Mar, Nir, Pol, Ras e Tom",
                "3 meses de 50 dias",
                "último dia",
                "Pol",
            ],
            rotulos(
                ZIL[primeiro_zil],
                &[
                    ("Tom", None),
                    ("Lum", None),
                    // Volta 150 dias e não 149: o resto de 150 por 6 e não o de 149.
                    (
                        ZIL[(ULTIMO_ZIL + ZIL.len() - DIAS_DO_ANO_ZIL % ZIL.len()) % ZIL.len()],
                        Some(PRIMEIRO),
                    ),
                    ("Ras", None),
                    ("Nir", None),
                ],
            ),
        ),
        (
            "p-sextas-impares",
            vec!["30 dias", "primeira e a última sexta-feira", "dia 25"],
            dias(
                dia_do_mes(comeco_sextas, 25),
                &[
                    // Usa o resto de 25 e não de 24.
                    (mais(SEXTA, 25 % 7), Some(PRIMEIRO)),
                    (SEGUNDA, None),
                    (QUINTA, None),
                    (DOMINGO, None),
                    (SABADO, None),
                ],
            ),
        ),
        (
            "p-calendario",
            vec!["segunda a domingo", "quinta-feira", "48"],
            dias(
                comeco_folha,
                &[
                    (SABADO, None),
                    (SEXTA, None),
                    (TERCA, None),
                    (QUINTA, None),
                    (QUARTA, None),
                ],
            ),
        ),
    ]
}

/// O começo do mês (índice de `SEMANA` do dia 1) de `tamanho` dias em que a primeira e a última sexta-feira caem em dias
/// de número ímpar; é um só.
fn comeco_com_sextas_impares(tamanho: usize) -> usize {
    so_um(comecos_com_sextas_impares(tamanho))
}

/// Todos os começos de mês de `tamanho` dias em que a primeira e a última sexta-feira têm dia ímpar.
fn comecos_com_sextas_impares(tamanho: usize) -> Vec<usize> {
    (0..7)
        .filter(|inicio| {
            let sextas = dias_que_caem(*inicio, tamanho, SEXTA);
            let (primeira, ultima) = (sextas[0], sextas[sextas.len() - 1]);
            primeira % 2 == 1 && ultima % 2 == 1
        })
        .collect()
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        // Os rótulos não são números: só o id do erro.
        Especifico::Rotulo(r) => erros_do_rotulo(r),
        // A quinta sexta-feira seria o dia 7 + 4 × 7.
        QuintaSexta => vec![(MES.to_string(), Some(inteiro(primeira_sexta() + 4 * 7)))],
        Regra => erros_sem_valor([ZERO, QUOCIENTE]),
    }
}

/// O dia do mês da primeira sexta-feira de um mês de 30 dias que começa num sábado.
fn primeira_sexta() -> i64 {
    dias_que_caem(SABADO, 30, SEXTA)[0]
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Especifico::Rotulo(r) => confere_rotulo(p, r),
        QuintaSexta => {
            // Num mês de 30 dias que começa num sábado, as sextas são 7, 14, 21 e 28: não há quinta sexta-feira.
            let sextas = dias_que_caem(SABADO, 30, SEXTA);
            assert_eq!(sextas, [7, 14, 21, 28]);
            assert!(sextas.len() < 5);
            // O dia `k` seria a quinta sexta-feira: a quinta sexta dentro do mês.
            confere_com_nenhum(
                p,
                &QUINTAS_SEXTAS,
                |k| sextas.get(4) == Some(&k),
                sextas.len() < 5,
            );
        }
        Regra => {
            // Só a correta cai no mesmo lugar do bloco que N para todo P de 2 a 9 e N de 1 a 100.
            confere_formulas(p, &REGRA, |posicao| {
                (2..=9).all(|p| {
                    (1..=100).all(|n| {
                        let onde = posicao(n, p);
                        onde >= 1 && lugar_no_bloco(p, onde) == lugar_no_bloco(p, n)
                    })
                })
            });
        }
    });

    // As explicações citam a conta de blocos e resto que o teste monta dos dados.
    let aula = valida.aula();
    confere_explicacao(
        aula,
        "ex-dia-26",
        format!("do dia 1 ao dia 26 passam 25 dias, {}", conta(26 - 1, 7)),
    );
    confere_explicacao(
        aula,
        "ex-segundas",
        format!(
            "nos dias {}",
            lista(&dias_que_caem(SEGUNDA, 31, SEGUNDA), "e")
        ),
    );
    confere_explicacao(
        aula,
        "ex-quintas",
        format!(
            "nos dias {}",
            lista(&dias_que_caem(SEGUNDA, 31, QUINTA), "e")
        ),
    );
    confere_explicacao(
        aula,
        "ex-proximo-mes",
        format!("passam 31 dias, {}", conta(31, 7)),
    );
    confere_explicacao(aula, "v-cor-134", conta(134, 5));
    confere_explicacao(
        aula,
        "v-maio",
        format!(
            "março tem 31 dias e abril tem 30: de 1 de março a 1 de maio passam {} dias, {}",
            31 + 30,
            conta(31 + 30, 7)
        ),
    );
    confere_explicacao(
        aula,
        "v-quinta-sexta",
        format!(
            "({}), e a quinta cairia no dia {}, que passa de 30",
            lista(&dias_que_caem(SABADO, 30, SEXTA), "e"),
            primeira_sexta() + 4 * 7
        ),
    );
    confere_explicacao(aula, "v-cor-200", conta(200, 5));
    confere_explicacao(
        aula,
        "v-dia-1",
        format!("passam 24 dias, {}", conta(25 - 1, 7)),
    );
    confere_explicacao(aula, "sv-50-dias", conta(50, 7));
    confere_explicacao(aula, "s-cor-77", conta(77, 4));
    confere_explicacao(
        aula,
        "s-dia-23",
        format!("passam 22 dias, {}", conta(23 - 1, 7)),
    );
    confere_explicacao(
        aula,
        "s-sabados",
        format!(
            "nos dias {}",
            lista(&dias_que_caem(SABADO, 31, SABADO), "e")
        ),
    );
    // `p-planeta`: do dia 1 ao dia 150 passam 149 dias; o último dia vem `resto` dias depois do primeiro, e voltar
    // `resto` dias a partir do último passa por `volta` até o primeiro.
    let passam = DIAS_DO_ANO_ZIL - 1;
    let resto = passam % ZIL.len();
    let volta: Vec<&str> = (1..=resto)
        .map(|k| ZIL[(ULTIMO_ZIL + ZIL.len() - k % ZIL.len()) % ZIL.len()])
        .collect();
    confere_explicacao(
        aula,
        "p-planeta",
        format!(
            "o ano tem 3 × 50 = {DIAS_DO_ANO_ZIL} dias, do dia 1 ao {DIAS_DO_ANO_ZIL} passam {}",
            conta(passam as i64, ZIL.len() as i64)
        ),
    );
    assert_eq!(DIAS_DO_ANO_ZIL, 3 * 50);
    confere_explicacao(
        aula,
        "p-planeta",
        format!(
            "{resto} dias antes de {} ({}) é {}",
            ZIL[ULTIMO_ZIL],
            virgulas(&volta),
            volta[resto - 1]
        ),
    );
    // `p-sextas-impares`: com 4 sextas a primeira e a última distam 21 dias, então uma é par (em todo começo de mês
    // com 4 sextas); com 5 (sextas 1, 8, …, 29 ou 2, 9, …, 30), só o dia 1 deixa as duas ímpares.
    for inicio in 0..7 {
        let sextas = dias_que_caem(inicio, DIAS_DO_MES, SEXTA);
        let (primeira, ultima) = (sextas[0], sextas[sextas.len() - 1]);
        if sextas.len() == 4 {
            assert_eq!(ultima - primeira, 21);
            assert_ne!(primeira % 2, ultima % 2);
        }
    }
    let sextas = dias_que_caem(SEXTA, DIAS_DO_MES, SEXTA);
    assert_eq!(sextas, [1, 8, 15, 22, 29]);
    confere_explicacao(
        aula,
        "p-sextas-impares",
        format!(
            "com 4 sextas a primeira e a última distam {} dias e uma é par; com {}, só o dia {} serve",
            3 * 7,
            sextas.len(),
            sextas[0]
        ),
    );
    confere_explicacao(
        aula,
        "p-sextas-impares",
        format!("25 − 1 = {}", conta(25 - 1, 7)),
    );
    // `p-calendario`: as casas são d, d + 7 e d + 14, e a soma dá 3 × d + 21.
    let dias_das_casas: Vec<i64> = CASAS_QUINTA
        .iter()
        .map(|(linha, coluna)| dia_da_casa(*linha, *coluna, QUARTA as i64))
        .collect();
    let primeira_casa = dias_das_casas[0];
    let (mais_7, mais_14) = (
        dias_das_casas[1] - primeira_casa,
        dias_das_casas[2] - primeira_casa,
    );
    assert_eq!((mais_7, mais_14), (7, 14));
    confere_explicacao(
        aula,
        "p-calendario",
        format!(
            "{SOMA_CASAS} − {mais_7} − {mais_14} = {} e {} ÷ 3 = {primeira_casa}, então {}",
            3 * primeira_casa,
            3 * primeira_casa,
            lista(&dias_das_casas, "e")
        ),
    );
    // O dia da primeira casa é quinta-feira, o dia 2 também, e o dia 1 é quarta-feira.
    assert_eq!(dia_do_mes(QUARTA, primeira_casa as usize), QUINTA);
    assert_eq!(dia_do_mes(QUARTA, 2), QUINTA);
    // `p-sextas-impares`: o único começo possível é a sexta-feira (com 31 dias, haveria dois: o mês fixa o resultado).
    assert_eq!(comecos_com_sextas_impares(DIAS_DO_MES), [SEXTA]);
    assert_eq!(comecos_com_sextas_impares(31).len(), 2);
    // `p-calendario`: as três casas somam 48 só começando numa quarta-feira.
    assert_eq!(comecos_pela_soma(&CASAS_QUINTA, SOMA_CASAS), [QUARTA]);
    // `v-maio` em datas reais: 1 de março de 2026 foi domingo e 1 de maio de 2026, sexta-feira, 61 dias depois.
    let marco = Data::civil(2026, 3, 1).expect("data");
    let maio = Data::civil(2026, 5, 1).expect("data");
    assert_eq!(dia_da_semana_real(marco), DOMINGO);
    assert_eq!(dia_da_semana_real(maio), SEXTA);
    assert_eq!(maio.dias() - marco.dias(), 31 + 30);
    // As questões reais (que a aula não cita no enunciado): OBMEP 2019 F1 Q10 (semana de 5 dias, ano de 6 meses de 27
    // dias, o dia 1 foi o 2º dia da semana → o último foi o 3º), OBMEP 2023 F1 Q12 (domingos em dias pares e o dia 10) e
    // Canguru 2025 Q20 (quinta da 2ª linha e quarta da 4ª, soma 29 → quinta).
    let semana_5: Vec<i64> = (1..=5).collect();
    let comecando_no_2: Vec<i64> = (0..5).map(|i| semana_5[(1 + i) % 5]).collect();
    assert_eq!(posicao_no_ciclo(&comecando_no_2, 6 * 27), 3);
    assert_eq!(comecos_pela_soma(&[(2, 3), (4, 2)], 29), [QUINTA]);
}

#[test]
fn regra_do_calendario_bate_com_datas_reais() {
    // O dia N está N − 1 dias depois do dia 1: a simulação dia a dia (`dia_do_mes`) e o resto de (N − 1) por 7 dão o
    // dia da semana de toda data real de 2020 a 2030.
    let mut meses = 0;
    for ano in 2020..=2030 {
        for mes in 1..=12_u8 {
            let primeiro = Data::civil(ano, mes, 1).expect("data");
            let inicio = dia_da_semana_real(primeiro);
            for n in (1..=31_u8).map_while(|n| Data::civil(ano, mes, n).map(|data| (n, data))) {
                let (n, data) = n;
                assert_eq!(
                    dia_do_mes(inicio, usize::from(n)),
                    dia_da_semana_real(data),
                    "{ano}-{mes}-{n}"
                );
                assert_eq!(
                    (inicio + usize::from(n) - 1) % 7,
                    dia_da_semana_real(data),
                    "o resto de (N − 1) por 7 em {ano}-{mes}-{n}"
                );
            }
            meses += 1;
        }
    }
    assert_eq!(meses, 132);
    // O dia 8 é o mesmo dia da semana que o dia 1 (o caso pequeno que a aula manda conferir).
    assert!((0..7).all(|inicio| dia_do_mes(inicio, 8) == inicio));
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 23);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: a bandeirinha 83 numa ordem de 5 cores.
    let (n, p) = (83_i64, CORES.len() as i64);
    assert_eq!(posicao_no_ciclo(&CORES, n as usize), "verde");
    let ultimo_bloco = n - n % p;
    assert_eq!(ultimo_bloco, 80);
    assert_eq!(posicao_no_ciclo(&CORES, ultimo_bloco as usize), "branca");
    let verdes: Vec<i64> = (1..=100)
        .filter(|k| posicao_no_ciclo(&CORES, *k as usize) == "verde")
        .collect();
    assert_eq!(verdes[..3], [3, 8, 13]);
    let vigesima = verdes[19];
    assert_eq!(vigesima, verdes[0] + 19 * p);
    // Segundo exemplo: terça-feira e 100 dias.
    let (hoje, dias_depois) = (TERCA, 100_usize);
    let chega = dia_do_mes(hoje, dias_depois + 1);
    assert_eq!(chega, QUINTA);
    // O caso pequeno: do dia 1 ao dia 8 passam 7 dias (o mesmo dia da semana).
    assert_eq!(dia_do_mes(SEGUNDA, 8), SEGUNDA);

    confere_falas(
        &falas,
        &[
            format!(
                "{}. São {} blocos inteiros, e sobram {} bandeirinhas",
                conta(n, p),
                n / p,
                n % p
            ),
            "a terceira cor da ordem: verde".to_string(),
            format!("A bandeirinha {ultimo_bloco} é múltiplo de {p}"),
            format!("A {ultimo_bloco} é branca"),
            "a 81, vermelha, a 82, azul, e a 83, verde".to_string(),
            format!("as de número {}", virgulas(&verdes[..3])),
            format!("Como {n} = {} + {} × {p}", verdes[0], (n - verdes[0]) / p),
            format!("a vigésima é a {} + 19 × {p} = {vigesima}", verdes[0]),
            format!(
                "{}: são {} semanas inteiras e mais {} dias",
                conta(100, 7),
                100 / 7,
                100 % 7
            ),
            "voltam à terça-feira, e mais 2 dias dão quinta-feira".to_string(),
            "Do dia 1 ao dia 8 passam 7 dias".to_string(),
            "num mês de 31 dias, o dia 1 caiu numa segunda-feira".to_string(),
        ],
    );
    // A revisão guarda as peças: 16 × 5 = 80, 83 − 80 = 3 e o resto de 100 por 7 = 2.
    assert_eq!((16 * 5, n - 16 * 5, 100 % 7), (80, 3, 2));
    confere_pecas_da_revisao(aula, "Guarde 80, 3 e 2");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{}, de novo → número {n}?", virgulas(&CORES)),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{} → verde", conta(n, p)));
    confere_quadro(
        aula,
        "q-vigesima",
        &format!("verde número 20: {} + 19 × {p} = {vigesima}", verdes[0]),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("terça + 100 dias: {} → quinta", conta(100, 7)),
    );
    confere_quadro(aula, "q-resto", &format!("resto {} → terceira cor", n % p));
    confere_quadro(
        aula,
        "q-ultimo",
        &format!("{ultimo_bloco} fecha o bloco (branca) → 81, 82, {n}: verde"),
    );
    confere_quadro(
        aula,
        "q-posicoes",
        &format!(
            "verdes: {}, ... = {} + múltiplo de {p}",
            virgulas(&verdes[..3]),
            verdes[0]
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        "resto 0 → último do bloco, e não o primeiro",
    );
    // Variações: de 1 de março a 1 de maio e a bandeirinha 200.
    confere_quadro(
        aula,
        "q-var-maio",
        &format!(
            "31 + 30 = {} = {} × 7 + {} → domingo + {} = sexta",
            31 + 30,
            (31 + 30) / 7,
            (31 + 30) % 7,
            (31 + 30) % 7
        ),
    );
    assert_eq!(dia_do_mes(DOMINGO, 31 + 30 + 1), SEXTA);
    confere_quadro(
        aula,
        "q-var-200",
        &format!(
            "200 = {} × 5, resto {} → último do bloco: branca",
            200 / 5,
            200 % 5
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "posição N num ciclo de P: o resto de N por P; resto 0 é o último do bloco",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "calendário: o dia N está N − 1 dias depois do dia 1; andar D dias é andar o resto de D por 7",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-cor-134",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-maio",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quinta-sexta",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cor-200",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dia-1",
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
            ("p-planeta", "ref-obmep-2019-n1-q10"),
            ("p-sextas-impares", "ref-obmep-2023-n1-q12"),
            ("p-calendario", "ref-canguru-2025-e-q20"),
        ],
        5,
    );
}
