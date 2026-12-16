//! `aulas/maior-e-menor-possivel.json`: o maior ou o menor valor possível, com um exemplo e o motivo de não haver
//! melhor. O gabarito sai da **enumeração** de todas as distribuições (`distribuicoes`), de todas as maneiras de pôr os
//! algarismos nas casas (`permutacoes`), de todos os pontos da ciclovia, de todos os conjuntos de traços da régua e de
//! todos os grupos de contas (`combinacoes`); o método da aula (as outras partes ficam com o mínimo da regra) é o
//! segundo caminho. Os erros saem da regra de origem de cada um.

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "maior-e-menor-possivel";

const ESQ: &str = "e-esquece-diferentes";
const COM: &str = "e-comeca-do-zero";
const CASA: &str = "e-casa-errada";
const CONF: &str = "e-confunde-extremos";
const PARA: &str = "e-para-no-exemplo";

// ---------------------------------------------------------------------------------------------------------------
// A enumeração
// ---------------------------------------------------------------------------------------------------------------

/// Todas as listas estritamente crescentes de `n` inteiros, cada um pelo menos `minimo`, com soma `total`: as
/// quantidades de `n` pessoas, todas diferentes. Recursão com corte: o menor valor `p` só serve se `p, p + 1, ...` não
/// passa do total.
fn distribuicoes(total: i64, n: usize, minimo: i64) -> Vec<Vec<i64>> {
    if n == 0 {
        return if total == 0 { vec![vec![]] } else { vec![] };
    }
    let mut todas = Vec::new();
    let mut primeiro = minimo;
    while n as i64 * primeiro + (n * (n - 1) / 2) as i64 <= total {
        for mut resto in distribuicoes(total - primeiro, n - 1, primeiro + 1) {
            resto.insert(0, primeiro);
            todas.push(resto);
        }
        primeiro += 1;
    }
    todas
}

/// O maior valor que uma pessoa pode ter (a maior parte de alguma distribuição), se houver distribuição.
fn maior_se_houver(total: i64, n: usize, minimo: i64) -> Option<i64> {
    distribuicoes(total, n, minimo)
        .iter()
        .map(|d| *d.last().expect("n > 0"))
        .max()
}

fn maior(total: i64, n: usize, minimo: i64) -> i64 {
    maior_se_houver(total, n, minimo).expect("há distribuição")
}

/// O menor valor que a maior parte pode ter (entre as distribuições com mínimo 1).
fn menor_maximo(total: i64, n: usize) -> i64 {
    distribuicoes(total, n, 1)
        .iter()
        .map(|d| *d.last().expect("n > 0"))
        .min()
        .expect("há distribuição")
}

/// Com os `algarismos` (cada um uma vez), forma dois números de `casas` algarismos e devolve a maior (`menor = false`) ou a
/// menor soma, olhando todas as permutações.
fn melhor_soma(algarismos: &[i64], casas: usize, menor: bool) -> i64 {
    let somas = permutacoes(algarismos)
        .into_iter()
        .map(|p| numero_de(&p[..casas]) + numero_de(&p[casas..]));
    if menor {
        somas.min().expect("permutação")
    } else {
        somas.max().expect("permutação")
    }
}

/// O método da aula: os algarismos que mais pesam vão para a casa de mais valor (os maiores, para a maior soma; os
/// menores, para a menor), de dois em dois, da casa mais alta para a mais baixa.
fn soma_por_posicao(algarismos: &[i64], menor: bool) -> i64 {
    let mut ordenados = algarismos.to_vec();
    ordenados.sort_unstable();
    if !menor {
        ordenados.reverse();
    }
    let casas = ordenados.len() / 2;
    ordenados
        .chunks(2)
        .enumerate()
        .map(|(i, par)| par.iter().sum::<i64>() * 10_i64.pow((casas - 1 - i) as u32))
        .sum()
}

/// A soma das distâncias de `ponto` a cada casa.
fn soma_das_distancias(casas: &[i64], ponto: i64) -> i64 {
    casas.iter().map(|c| (c - ponto).abs()).sum()
}

/// As marcas (as duas pontas contam) da menor régua de `comprimento` que mede, entre dois traços, todo inteiro de 1 a
/// `comprimento`: as pontas mais as combinações de traços internos, da menor quantidade para a maior.
fn menor_regua(comprimento: i64) -> Vec<i64> {
    let internos: Vec<i64> = (1..comprimento).collect();
    for tracos in 2.. {
        for escolha in combinacoes(&internos, tracos - 2) {
            let mut marcas = vec![0];
            marcas.extend(escolha);
            marcas.push(comprimento);
            let medidas: Vec<i64> = marcas
                .iter()
                .flat_map(|a| marcas.iter().map(move |b| b - a))
                .collect();
            if (1..=comprimento).all(|c| medidas.contains(&c)) {
                return marcas;
            }
        }
    }
    unreachable!("a régua com todos os traços serve")
}

/// O menor número de traços de uma régua de `comprimento` (ver [`menor_regua`]).
fn regua_minima(comprimento: i64) -> usize {
    menor_regua(comprimento).len()
}

/// O menor grupo de peças (cada peça diz se tem cada uma das 3 propriedades) com exatamente 2 peças de cada
/// propriedade, olhando todos os subconjuntos.
fn pecas_minimas(pecas: &[[bool; 3]]) -> usize {
    let indices: Vec<usize> = (0..pecas.len()).collect();
    (1..=pecas.len())
        .find(|k| {
            combinacoes(&indices, *k).iter().any(|grupo| {
                (0..3).all(|prop| grupo.iter().filter(|i| pecas[**i][prop]).count() == 2)
            })
        })
        .expect("algum grupo serve")
}

#[test]
fn a_enumeracao_acha_o_que_se_espera() {
    assert_eq!(distribuicoes(6, 3, 1), [[1, 2, 3]]);
    assert_eq!(distribuicoes(7, 3, 1), [[1, 2, 4]]);
    assert_eq!(
        distribuicoes(9, 3, 1),
        [vec![1, 2, 6], vec![1, 3, 5], vec![2, 3, 4]]
    );
    assert!(distribuicoes(5, 3, 1).is_empty());
    assert_eq!(maior(9, 3, 1), 6);
    assert_eq!(menor_maximo(9, 3), 4);
    // Dois números de dois algarismos com 1, 2, 3 e 4: a maior soma é 42 + 31 e a menor, 13 + 24.
    assert_eq!(melhor_soma(&[1, 2, 3, 4], 2, false), 73);
    assert_eq!(melhor_soma(&[1, 2, 3, 4], 2, true), 37);
    assert_eq!(soma_por_posicao(&[1, 2, 3, 4], false), 73);
    // Régua de 3: traços em 0, 1 e 3 medem 1, 2 e 3; régua de 1: só as duas pontas.
    assert_eq!(regua_minima(3), 3);
    assert_eq!(regua_minima(1), 2);
    // Uma peça vermelha e uma grande, e as duas têm a propriedade 2 (quadrada): nenhuma dá exatamente 2 só com uma.
    assert_eq!(
        pecas_minimas(&[
            [true, true, false],
            [true, false, true],
            [false, true, true]
        ]),
        3
    );
}

// ---------------------------------------------------------------------------------------------------------------
// Dados das perguntas
// ---------------------------------------------------------------------------------------------------------------

/// Um problema de dividir `total` objetos entre `n` pessoas, cada uma com pelo menos `minimo` e todas diferentes.
#[derive(Clone, Copy)]
struct Divisao {
    total: i64,
    n: usize,
    minimo: i64,
}

const fn divisao(total: i64, n: usize, minimo: i64) -> Divisao {
    Divisao { total, n, minimo }
}

/// A âncora: 25 balas para 6 crianças.
const ANCORA: Divisao = divisao(25, 6, 1);
/// O problema novo da exploração: 30 figurinhas para 5 amigos.
const NOVO: Divisao = divisao(30, 5, 1);
const QUARENTA: Divisao = divisao(40, 6, 1);
const QUINZE: Divisao = divisao(15, 6, 1);
/// O caso limite: 20 balas para 5 crianças, cada uma com pelo menos 2.
const LIMITE: Divisao = divisao(20, 5, 2);
const VINTE_E_DUAS: Divisao = divisao(22, 4, 1);
/// A saída: 35 figurinhas para 7 amigos.
const SAIDA: Divisao = divisao(35, 7, 1);
/// `v-total`: 5 amigos e o maior com no máximo 14.
const AMIGOS_DO_TOTAL: usize = 5;
const MAIOR_DO_TOTAL: i64 = 14;
/// Os algarismos de `v-maior-soma`, de `s-algarismos` e do segundo exemplo da exposição.
const ALGARISMOS_MAIOR: [i64; 4] = [1, 3, 5, 7];
const ALGARISMOS_MENOR: [i64; 4] = [2, 4, 6, 8];
const ALGARISMOS_EXEMPLO: [i64; 6] = [1, 2, 3, 4, 5, 6];
/// As escolas de `p-ciclovia`, em metros da entrada.
const ESCOLAS: [i64; 5] = [10, 40, 70, 150, 190];
/// O comprimento da régua de `p-regua`, em centímetros.
const REGUA: i64 = 6;
/// As contas de `p-contas`, na ordem do enunciado: (vermelha, grande, quadrada).
const CONTAS: [[bool; 3]; 6] = [
    [false, false, false],
    [false, false, true],
    [false, true, false],
    [false, true, true],
    [true, false, false],
    [true, false, true],
];
/// O que cada conta tem a exatamente 2 de cada.
const EXATAMENTE: usize = 2;

/// Os `k` menores valores permitidos, em ordem crescente.
fn minimos(minimo: i64, k: usize) -> Vec<i64> {
    (0..k as i64).map(|i| minimo + i).collect()
}

/// A soma dos `k` menores valores permitidos, `minimo`, `minimo + 1`, ...: o mínimo que `k` pessoas diferentes levam.
fn soma_minima(minimo: i64, k: usize) -> i64 {
    minimos(minimo, k).iter().sum()
}

/// O método da aula: as outras `n − 1` pessoas ficam com o mínimo da regra, e o resto é da maior.
fn pelo_metodo(d: Divisao) -> i64 {
    d.total - soma_minima(d.minimo, d.n - 1)
}

/// O erro `e-esquece-diferentes`: dá o mínimo a cada um dos outros, sem diferenciar.
fn erro_esquece(d: Divisao) -> i64 {
    d.total - (d.n as i64 - 1) * d.minimo
}

/// O erro `e-comeca-do-zero`: começa a lista dos outros um abaixo do mínimo da regra.
fn erro_comeca(d: Divisao) -> i64 {
    maior(d.total, d.n, d.minimo - 1)
}

/// O erro `e-confunde-extremos`: dá o maior quando se pede o menor.
fn erro_confunde(d: Divisao) -> i64 {
    maior(d.total, d.n, d.minimo)
}

/// O método do menor máximo: o menor `m` tal que `m + (m − 1) + ... + (m − n + 1)` chega ao total.
fn menor_pelo_metodo(d: Divisao) -> i64 {
    (d.minimo..)
        .find(|m| (0..d.n as i64).map(|i| m - i).sum::<i64>() >= d.total)
        .expect("existe")
}

/// O único valor da busca (sobre `distribuicoes`) e confere que a distribuição é única.
fn maior_unico(d: Divisao) -> i64 {
    assert_eq!(
        distribuicoes(d.total, d.n, d.minimo).len(),
        1,
        "distribuição única"
    );
    maior(d.total, d.n, d.minimo)
}

/// Um caso numérico de "o maior valor": a busca, o método e os erros que valem.
fn caso_maior(d: Divisao, erros: Vec<(&'static str, i64)>) -> Caso<Especifico> {
    Num {
        valor: maior(d.total, d.n, d.minimo),
        metodo: pelo_metodo(d),
        erros,
    }
}

/// O mínimo da soma dos `k` menores de cada distribuição (a busca de `ex-minimo-dos-outros`).
fn menor_soma_dos_menores(minimo: i64) -> i64 {
    distribuicoes(NOVO.total, NOVO.n, minimo)
        .iter()
        .map(|d| d[..d.len() - 1].iter().sum::<i64>())
        .min()
        .expect("há distribuição")
}

/// O ponto da ciclovia (inteiro de 0 a 200) com a menor soma das distâncias, e essa soma; confere que o ponto é único.
fn melhor_ponto(casas: &[i64]) -> (i64, i64) {
    let menor = (0..=200)
        .map(|p| soma_das_distancias(casas, p))
        .min()
        .expect("ponto");
    let pontos: Vec<i64> = (0..=200)
        .filter(|p| soma_das_distancias(casas, *p) == menor)
        .collect();
    (so_um(pontos), menor)
}

/// A casa do meio (a mediana): o método da aula para a menor soma das distâncias.
fn casa_do_meio(casas: &[i64]) -> i64 {
    let mut ordenadas = casas.to_vec();
    ordenadas.sort_unstable();
    ordenadas[ordenadas.len() / 2]
}

/// O menor número de traços que o limite dos pares permite: o menor `k` com `k (k − 1) / 2` pares chegando ao comprimento.
fn tracos_pelos_pares(comprimento: i64) -> usize {
    (2..)
        .find(|k: &usize| (k * (k - 1) / 2) as i64 >= comprimento)
        .expect("existe")
}

/// As contas que o grupo é obrigado a levar: para cada propriedade que só **exatamente 2** contas têm, as duas entram.
fn contas_obrigatorias(pecas: &[[bool; 3]]) -> Vec<usize> {
    let mut obrigatorias = Vec::new();
    for prop in 0..3 {
        let com: Vec<usize> = (0..pecas.len()).filter(|i| pecas[*i][prop]).collect();
        if com.len() == EXATAMENTE {
            obrigatorias.extend(com);
        }
    }
    obrigatorias.sort_unstable();
    obrigatorias.dedup();
    obrigatorias
}

/// `v-quinze`, na ordem do JSON: (texto, a quantidade que diz ou `None` para "Nenhum...", erro).
fn alternativas_de_quinze() -> Vec<ItemSemSolucao> {
    let numero = |x: i64, texto: &'static str| {
        let erro = if x == erro_comeca(QUINZE) {
            Some(COM)
        } else if x == erro_esquece(QUINZE) {
            Some(ESQ)
        } else {
            None
        };
        (texto, Some(x), erro)
    };
    vec![
        numero(0, "0"),
        numero(5, "5"),
        (
            "Nenhum: 6 quantidades diferentes somam pelo menos 21",
            None,
            None,
        ),
        numero(10, "10"),
        numero(15, "15"),
    ]
}

/// Uma alternativa de `v-regra`: o maior valor de uma pessoa com `t` objetos e `n` pessoas, segundo ela.
type Conta2 = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Conta2, Option<&str>); 5] = [
    ("T menos (N − 1)", |t, n| t - (n - 1), Some(ESQ)),
    (
        "T menos a soma de 0 até N − 2",
        |t, n| t - (0..n - 1).sum::<i64>(),
        Some(COM),
    ),
    (
        "T menos a soma de 1 até N − 1",
        |t, n| t - (1..n).sum::<i64>(),
        None,
    ),
    ("T dividido por N", |t, n| t / n, None),
    ("A soma de 1 até N", |_, n| (1..=n).sum::<i64>(), None),
];

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-quinze`: nenhuma distribuição.
    Quinze,
    /// `v-regra`: o total menos a soma de 1 até N − 1.
    Regra,
}
use Especifico::{Quinze, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let total_do_maximo = so_um(
        (1..=80)
            .filter(|t| maior_se_houver(*t, AMIGOS_DO_TOTAL, 1) == Some(MAIOR_DO_TOTAL))
            .collect(),
    );
    let quinta = soma_minima(1, 5) - soma_minima(1, 4);
    vec![
        // Revisão: as peças da exposição.
        (
            "r-soma-1-a-5",
            vec!["1 + 2 + 3 + 4 + 5"],
            Caso::Conta {
                valor: (1..=5).sum(),
                metodo: 5 * (5 + 1) / 2,
            },
        ),
        (
            "r-soma-1-a-6",
            vec!["1 + 2 + 3 + 4 + 5 + 6"],
            Caso::Conta {
                valor: (1..=6).sum(),
                metodo: 6 * (6 + 1) / 2,
            },
        ),
        (
            "r-25-menos-21",
            vec!["25 − 21"],
            Caso::Conta {
                valor: ANCORA.total - (1..=6).sum::<i64>(),
                metodo: ANCORA.total - soma_minima(1, 6),
            },
        ),
        // Exploração: 30 figurinhas para 5 amigos.
        (
            "ex-minimo-dos-outros",
            vec!["4 que ganharam menos"],
            Num {
                valor: menor_soma_dos_menores(1),
                metodo: soma_minima(1, 4),
                erros: vec![(COM, menor_soma_dos_menores(0))],
            },
        ),
        (
            "ex-maior",
            vec!["maior número de figurinhas", "ganhou mais"],
            caso_maior(
                NOVO,
                vec![(ESQ, erro_esquece(NOVO)), (COM, erro_comeca(NOVO))],
            ),
        ),
        (
            "ex-sobram",
            vec!["1, 2, 3, 4 e 5", "30"],
            Num {
                valor: NOVO.total - (1..=5).sum::<i64>(),
                // O método: dando tudo ao quinto, ele chega ao maior valor.
                metodo: maior(NOVO.total, NOVO.n, NOVO.minimo) - quinta,
                erros: vec![],
            },
        ),
        (
            "ex-menor-maximo",
            vec!["menor número de figurinhas"],
            Num {
                valor: menor_maximo(NOVO.total, NOVO.n),
                metodo: menor_pelo_metodo(NOVO),
                erros: vec![
                    (ESQ, NOVO.total / NOVO.n as i64),
                    (CONF, erro_confunde(NOVO)),
                ],
            },
        ),
        // Variação.
        (
            "v-quarenta",
            vec!["40 balas", "6 crianças"],
            caso_maior(
                QUARENTA,
                vec![(ESQ, erro_esquece(QUARENTA)), (COM, erro_comeca(QUARENTA))],
            ),
        ),
        (
            "v-maior-soma",
            vec!["1, 3, 5 e 7", "maior soma"],
            Num {
                valor: melhor_soma(&ALGARISMOS_MAIOR, 2, false),
                metodo: soma_por_posicao(&ALGARISMOS_MAIOR, false),
                // Os menores nas dezenas, quando se quer a maior soma.
                erros: vec![(CASA, soma_por_posicao(&ALGARISMOS_MAIOR, true))],
            },
        ),
        ("v-quinze", vec!["15 balas", "6 crianças"], Proprio(Quinze)),
        (
            "v-limite",
            vec!["20 balas", "5 crianças", "pelo menos 2"],
            Num {
                valor: maior_unico(LIMITE),
                metodo: pelo_metodo(LIMITE),
                erros: vec![(ESQ, erro_esquece(LIMITE)), (COM, erro_comeca(LIMITE))],
            },
        ),
        (
            "v-total",
            vec!["5 amigos", "no máximo 14"],
            Num {
                valor: total_do_maximo,
                // O método: os outros ficam com o mínimo, e o total é o maior mais esse mínimo.
                metodo: MAIOR_DO_TOTAL + soma_minima(1, AMIGOS_DO_TOTAL - 1),
                erros: vec![
                    (ESQ, MAIOR_DO_TOTAL + AMIGOS_DO_TOTAL as i64 - 1),
                    (COM, MAIOR_DO_TOTAL + soma_minima(0, AMIGOS_DO_TOTAL - 1)),
                ],
            },
        ),
        ("v-regra", vec!["T objetos", "N pessoas"], Proprio(Regra)),
        // Síntese.
        (
            "sv-vinte-e-duas",
            vec!["22 balas", "4 crianças"],
            caso_maior(VINTE_E_DUAS, vec![(ESQ, erro_esquece(VINTE_E_DUAS))]),
        ),
        // Saída.
        (
            "s-maior",
            vec!["35 figurinhas", "7 amigos", "maior número"],
            caso_maior(
                SAIDA,
                vec![(ESQ, erro_esquece(SAIDA)), (COM, erro_comeca(SAIDA))],
            ),
        ),
        (
            "s-menor-maximo",
            vec!["35 figurinhas", "7 amigos", "menor número"],
            Num {
                valor: menor_maximo(SAIDA.total, SAIDA.n),
                metodo: menor_pelo_metodo(SAIDA),
                erros: vec![
                    (ESQ, SAIDA.total / SAIDA.n as i64),
                    (CONF, erro_confunde(SAIDA)),
                ],
            },
        ),
        (
            "s-algarismos",
            vec!["2, 4, 6 e 8", "menor soma"],
            Num {
                valor: melhor_soma(&ALGARISMOS_MENOR, 2, true),
                metodo: soma_por_posicao(&ALGARISMOS_MENOR, true),
                erros: vec![(CASA, soma_por_posicao(&ALGARISMOS_MENOR, false))],
            },
        ),
        // Prática.
        (
            "p-ciclovia",
            vec!["10, 40, 70, 150 e 190 metros", "bebedouro"],
            Num {
                valor: melhor_ponto(&ESCOLAS).1,
                // O método: o ponto é a casa do meio, e a soma sai das distâncias dela.
                metodo: soma_das_distancias(&ESCOLAS, casa_do_meio(&ESCOLAS)),
                erros: vec![],
            },
        ),
        (
            "p-regua",
            vec!["6 centímetros", "de 1 a 6"],
            Num {
                valor: regua_minima(REGUA) as i64,
                // O método: os pares de traços limitam as medidas; o resto é achar a construção.
                metodo: tracos_pelos_pares(REGUA) as i64,
                // Um traço por centímetro (as duas pontas incluídas) serve, mas não é o menor.
                erros: vec![(PARA, REGUA + 1)],
            },
        ),
        (
            "p-contas",
            vec!["6 contas", "2 vermelhas, 2 grandes e 2 quadradas"],
            Num {
                valor: pecas_minimas(&CONTAS) as i64,
                metodo: contas_obrigatorias(&CONTAS).len() as i64,
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Quinze => erros_dos_itens_sem_solucao(&alternativas_de_quinze()),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Quinze => {
            // O método: 6 quantidades diferentes somam pelo menos 1 + 2 + ... + 6, mais que as 15 balas.
            assert!(soma_minima(QUINZE.minimo, QUINZE.n) > QUINZE.total);
            let existe = maior_se_houver(QUINZE.total, QUINZE.n, QUINZE.minimo);
            confere_sem_solucao(p, &alternativas_de_quinze(), existe.is_some(), |x| {
                distribuicoes(QUINZE.total, QUINZE.n, QUINZE.minimo)
                    .iter()
                    .any(|d| d.last() == Some(&x))
            });
        }
        Regra => {
            // Só a alternativa correta dá o maior valor para todo N de 1 a 5 e todo total possível até 40.
            confere_formulas(p, &REGRA, |conta| {
                (1..=5).all(|n| {
                    (soma_minima(1, n as usize)..=40)
                        .all(|t| conta(t, n) == maior(t, n as usize, 1))
                })
            });
        }
    });
    explicacoes_das_contas(valida.aula());
}

/// "a + b + c" para os valores de uma lista.
fn somando(valores: &[i64]) -> String {
    unidos(valores, " + ")
}

/// Uma lista de `n` valores a partir de `topo`, em ordem decrescente (a distribuição com o maior valor `topo`).
fn de_cima(topo: i64, n: usize) -> Vec<i64> {
    (0..n as i64).map(|i| topo - i).collect()
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let outros = |d: Divisao| somando(&minimos(d.minimo, d.n - 1));
    let soma_outros = |d: Divisao| soma_minima(d.minimo, d.n - 1);
    confere_explicacao(
        aula,
        "ex-minimo-dos-outros",
        format!(
            "{} = {}",
            somando(&minimos(1, NOVO.n - 1)),
            menor_soma_dos_menores(1)
        ),
    );
    confere_explicacao(
        aula,
        "ex-maior",
        format!(
            "{} − {} = {}",
            NOVO.total,
            soma_outros(NOVO),
            maior(NOVO.total, NOVO.n, 1)
        ),
    );
    confere_explicacao(
        aula,
        "ex-sobram",
        format!(
            "{} = {} e {} − {} = {} sobram; dando tudo ao quinto, 5 + {} = {}",
            somando(&minimos(1, 5)),
            soma_minima(1, 5),
            NOVO.total,
            soma_minima(1, 5),
            NOVO.total - soma_minima(1, 5),
            NOVO.total - soma_minima(1, 5),
            maior(NOVO.total, NOVO.n, 1)
        ),
    );
    let m = menor_maximo(NOVO.total, NOVO.n);
    confere_explicacao(
        aula,
        "ex-menor-maximo",
        format!(
            "com {} somam-se {}; com {}, o total seria no máximo {} = {}",
            lista(&de_cima(m, NOVO.n), "e"),
            NOVO.total,
            m - 1,
            somando(&de_cima(m - 1, NOVO.n)),
            de_cima(m - 1, NOVO.n).iter().sum::<i64>()
        ),
    );
    confere_explicacao(
        aula,
        "v-quarenta",
        format!(
            "{} = {}, e {} − {} = {}",
            outros(QUARENTA),
            soma_outros(QUARENTA),
            QUARENTA.total,
            soma_outros(QUARENTA),
            maior(QUARENTA.total, QUARENTA.n, 1)
        ),
    );
    let mut maiores = ALGARISMOS_MAIOR.to_vec();
    maiores.sort_unstable_by(|a, b| b.cmp(a));
    confere_explicacao(
        aula,
        "v-maior-soma",
        format!(
            "({} + {}) × 10 + {} + {} = {}",
            maiores[0],
            maiores[1],
            maiores[2],
            maiores[3],
            melhor_soma(&ALGARISMOS_MAIOR, 2, false)
        ),
    );
    confere_explicacao(
        aula,
        "v-quinze",
        format!(
            "{} quantidades diferentes somam pelo menos {}",
            QUINZE.n,
            soma_minima(1, QUINZE.n)
        ),
    );
    confere_explicacao(
        aula,
        "v-limite",
        format!(
            "{} = {}",
            somando(&minimos(LIMITE.minimo, LIMITE.n)),
            LIMITE.total
        ),
    );
    confere_explicacao(
        aula,
        "v-total",
        format!(
            "{} = {}, e {MAIOR_DO_TOTAL} + {} = {}",
            somando(&minimos(1, AMIGOS_DO_TOTAL - 1)),
            soma_minima(1, AMIGOS_DO_TOTAL - 1),
            soma_minima(1, AMIGOS_DO_TOTAL - 1),
            MAIOR_DO_TOTAL + soma_minima(1, AMIGOS_DO_TOTAL - 1)
        ),
    );
    confere_explicacao(
        aula,
        "sv-vinte-e-duas",
        format!(
            "{} = {}, e {} − {} = {}",
            outros(VINTE_E_DUAS),
            soma_outros(VINTE_E_DUAS),
            VINTE_E_DUAS.total,
            soma_outros(VINTE_E_DUAS),
            maior(VINTE_E_DUAS.total, VINTE_E_DUAS.n, 1)
        ),
    );
    confere_explicacao(
        aula,
        "s-maior",
        format!(
            "{} = {}, e {} − {} = {}",
            outros(SAIDA),
            soma_outros(SAIDA),
            SAIDA.total,
            soma_outros(SAIDA),
            maior(SAIDA.total, SAIDA.n, 1)
        ),
    );
    let m = menor_maximo(SAIDA.total, SAIDA.n);
    confere_explicacao(
        aula,
        "s-menor-maximo",
        format!(
            "com {} somam-se {}; com {}, o total seria no máximo {} = {}",
            lista(&de_cima(m, SAIDA.n), "e"),
            SAIDA.total,
            m - 1,
            somando(&de_cima(m - 1, SAIDA.n)),
            de_cima(m - 1, SAIDA.n).iter().sum::<i64>()
        ),
    );
    let mut menores = ALGARISMOS_MENOR.to_vec();
    menores.sort_unstable();
    confere_explicacao(
        aula,
        "s-algarismos",
        format!(
            "({} + {}) × 10 + {} + {} = {}",
            menores[0],
            menores[1],
            menores[2],
            menores[3],
            melhor_soma(&ALGARISMOS_MENOR, 2, true)
        ),
    );
    // p-ciclovia: a soma das distâncias a partir da casa do meio.
    let meio = casa_do_meio(&ESCOLAS);
    let distancias: Vec<i64> = ESCOLAS.iter().map(|c| (c - meio).abs()).collect();
    confere_explicacao(
        aula,
        "p-ciclovia",
        format!(
            "a {meio} metros, e as distâncias somam {} = {}",
            somando(&distancias),
            melhor_ponto(&ESCOLAS).1
        ),
    );
    // p-regua: as marcas do exemplo e o limite dos pares.
    let marcas = menor_regua(REGUA);
    let sem_um = marcas.len() - 1;
    confere_explicacao(
        aula,
        "p-regua",
        format!(
            "com traços em {} saem os comprimentos de 1 a {REGUA}; com {sem_um} traços há só {} pares, menos que os {REGUA} comprimentos",
            lista(&marcas, "e"),
            sem_um * (sem_um - 1) / 2
        ),
    );
    // p-contas: as vermelhas são pequenas, as grandes são as outras, e o grupo tem 2 quadradas.
    let obrigatorias = contas_obrigatorias(&CONTAS);
    assert!(
        obrigatorias
            .iter()
            .filter(|i| CONTAS[**i][0])
            .all(|i| !CONTAS[*i][1])
    );
    assert_eq!(
        obrigatorias.iter().filter(|i| CONTAS[**i][2]).count(),
        EXATAMENTE
    );
    confere_explicacao(
        aula,
        "p-contas",
        format!(
            "são {} contas, e entre elas há {EXATAMENTE} quadradas",
            obrigatorias.len()
        ),
    );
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
    let n_outros = ANCORA.n - 1;

    // Exemplo (construção): as outras 5 ficam com 1, 2, 3, 4 e 5.
    let soma_outros = soma_minima(1, n_outros);
    let maior_ancora = maior(ANCORA.total, ANCORA.n, 1);
    assert_eq!(ANCORA.total - soma_outros, maior_ancora);
    // Prova: com 11 para a maior, as outras 5 teriam pelo menos 15, e 11 + 15 passa do total.
    let onze = maior_ancora + 1;
    assert!(onze + soma_outros > ANCORA.total);
    assert!(
        distribuicoes(ANCORA.total, ANCORA.n, 1)
            .iter()
            .all(|d| *d.last().expect("n") <= maior_ancora)
    );
    // Ajuste: 1 a 6 somam 21, sobram 4, e 6 + 4 = 10.
    let a_seis = soma_minima(1, ANCORA.n);
    let sobra = ANCORA.total - a_seis;
    assert_eq!(ANCORA.n as i64 + sobra, maior_ancora);
    // O outro extremo: o menor máximo e a distribuição que o atinge.
    let menor = menor_maximo(ANCORA.total, ANCORA.n);
    let mut dessa = so_um(
        distribuicoes(ANCORA.total, ANCORA.n, 1)
            .into_iter()
            .filter(|d| d.last() == Some(&menor))
            .collect(),
    );
    dessa.reverse();
    // Com o maior valor um a menos, o total máximo é a soma de 6, 5, ..., 1.
    assert!(
        distribuicoes(ANCORA.total, ANCORA.n, 1)
            .iter()
            .all(|d| d.last() != Some(&(menor - 1)))
    );
    let total_maximo = de_cima(menor - 1, ANCORA.n).iter().sum::<i64>();
    assert_eq!(total_maximo, a_seis);
    // O segundo exemplo: os menores nas centenas, os do meio nas dezenas, os maiores nas unidades.
    let primeiro = numero_de(
        &ALGARISMOS_EXEMPLO
            .iter()
            .copied()
            .step_by(2)
            .collect::<Vec<_>>(),
    );
    let segundo = numero_de(
        &ALGARISMOS_EXEMPLO
            .iter()
            .copied()
            .skip(1)
            .step_by(2)
            .collect::<Vec<_>>(),
    );
    let melhor = melhor_soma(&ALGARISMOS_EXEMPLO, 3, true);
    assert_eq!(primeiro + segundo, melhor);
    assert_eq!(soma_por_posicao(&ALGARISMOS_EXEMPLO, true), melhor);

    confere_falas(
        &falas,
        &[
            format!("as outras {n_outros} ficam com o mínimo"),
            format!("{} = {soma_outros}", somando(&minimos(1, n_outros))),
            format!(
                "Sobram {} − {soma_outros} = {maior_ancora} balas",
                ANCORA.total
            ),
            format!("{onze} + {soma_outros} = {}", onze + soma_outros),
            format!("só há {} balas", ANCORA.total),
            format!(
                "Com {}, são {a_seis} balas",
                lista(&minimos(1, ANCORA.n), "e")
            ),
            format!("Sobram {} − {a_seis} = {sobra}", ANCORA.total),
            format!("{} + {sobra} = {maior_ancora}", ANCORA.n),
            format!("O menor número possível para quem ganhou mais é {menor}"),
            format!("{} = {}", somando(&dessa), ANCORA.total),
            format!("o total seria no máximo {total_maximo}"),
            format!("{primeiro} + {segundo} = {melhor}"),
            format!("{} figurinhas para {} amigos", NOVO.total, NOVO.n),
        ],
    );
    // A revisão guarda as peças: 15, 21 e 4.
    confere_pecas_da_revisao(
        aula,
        &format!("Guarde {}", lista(&[soma_outros, a_seis, sobra], "e")),
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "{} balas, {} crianças: pelo menos 1, todas diferentes",
            ANCORA.total, ANCORA.n
        ),
    );
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("quem ganhou mais: no máximo {maior_ancora}"),
    );
    confere_quadro(
        aula,
        "q-outro-extremo",
        &format!("no mínimo {menor}: {} = {}", somando(&dessa), ANCORA.total),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("1 a 6, menor soma: {primeiro} + {segundo} = {melhor}"),
    );
    confere_quadro(
        aula,
        "q-construcao",
        &format!(
            "{} = {soma_outros}; {} − {soma_outros} = {maior_ancora}",
            somando(&minimos(1, n_outros)),
            ANCORA.total
        ),
    );
    confere_quadro(
        aula,
        "q-prova",
        &format!(
            "com {onze}: {onze} + {soma_outros} = {} > {}",
            onze + soma_outros,
            ANCORA.total
        ),
    );
    confere_quadro(
        aula,
        "q-ajuste",
        &format!(
            "1 a 6 = {a_seis}; sobram {sobra}; {} + {sobra} = {maior_ancora}",
            ANCORA.n
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        "resposta = exemplo que chega lá + motivo de não dar mais",
    );
    confere_quadro(
        aula,
        "q-var-quinze",
        &format!(
            "{} balas: {} diferentes pedem pelo menos {}",
            QUINZE.total,
            QUINZE.n,
            soma_minima(1, QUINZE.n)
        ),
    );
    assert_eq!(
        distribuicoes(LIMITE.total, LIMITE.n, LIMITE.minimo).len(),
        1
    );
    confere_quadro(
        aula,
        "q-var-limite",
        &format!(
            "{} balas, mínimo {}: só {}",
            LIMITE.total,
            LIMITE.minimo,
            virgulas(&distribuicoes(LIMITE.total, LIMITE.n, LIMITE.minimo)[0])
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "máximo ou mínimo = um exemplo que chega lá + o motivo de não dar mais",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "para uma parte ficar grande, as outras ficam com o mínimo da regra",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-quarenta",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-maior-soma",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quinze",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-limite",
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
            ("p-ciclovia", "ref-obmep-2022-n1-f2-q3"),
            ("p-regua", "ref-obm-2023-n1-q5"),
            ("p-contas", "ref-canguru-2022-e-q17"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2022 F2 Q3: casas em 0, 80 e 200 metros; a menor soma é 200, no ponto 80 (a casa do meio).
    assert_eq!(melhor_ponto(&[0, 80, 200]), (80, 200));
    // Canguru 2022 Q17: as 6 figuras (escura, grande, redonda); com 2 de cada propriedade, bastam 3 figuras.
    let figuras = [
        [false, false, false],
        [true, true, false],
        [true, false, false],
        [false, true, false],
        [false, true, true],
        [true, false, true],
    ];
    assert_eq!(pecas_minimas(&figuras), 3);
}
