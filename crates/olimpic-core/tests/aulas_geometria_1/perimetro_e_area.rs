//! `aulas/perimetro-e-area.json`: perímetro e área de figuras de quadradinhos e de retângulos. Cada figura é um desenho
//! de texto (`#` é um quadradinho, `.` é vazio) lido por `casas`; o perímetro conta, casa por casa, os lados sem vizinha
//! (força bruta), e o segundo caminho é a regra da aula, `4 × Q − 2 × C`. O menor e o maior perímetro de `n` quadradinhos
//! saem de **todas** as figuras de `n` casas (`poliominos`). Os erros saem da regra de cada um: não tirar os colados, tirar
//! cada colagem uma vez, empurrar os degraus, trocar área e perímetro e tomar o lado como área.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, Pergunta,
};

const ID: &str = "perimetro-e-area";

const AREA_PERIMETRO: &str = "e-area-e-perimetro";
const SEM_TIRAR: &str = "e-sem-tirar-colados";
const UMA_VEZ: &str = "e-tira-uma-vez";
const EMPURRA: &str = "e-empurra-reentrancia";
const AREA_COM_LADO: &str = "e-area-com-lado";

// ---------------------------------------------------------------------------------------------------------------
// As figuras de quadradinhos
// ---------------------------------------------------------------------------------------------------------------

/// Uma casa da malha: (coluna, linha).
type Casa = (i32, i32);

/// As casas de um desenho de texto: `#` é um quadradinho, `.` é vazio; a primeira linha do desenho é a de cima.
fn casas(desenho: &[&str]) -> BTreeSet<Casa> {
    desenho
        .iter()
        .enumerate()
        .flat_map(|(linha, texto)| {
            texto
                .chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(coluna, _)| (coluna as i32, linha as i32))
        })
        .collect()
}

/// As casas do retângulo de `largura` por `altura` quadradinhos.
fn retangulo_de_casas(largura: i32, altura: i32) -> BTreeSet<Casa> {
    (0..largura)
        .flat_map(|x| (0..altura).map(move |y| (x, y)))
        .collect()
}

/// As quatro casas vizinhas (por lado) de `(x, y)`.
fn vizinhas((x, y): Casa) -> [Casa; 4] {
    [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
}

/// O perímetro, em lados de quadradinho: cada lado de cada casa que não tem vizinha. Conta a borda de fora e a dos
/// buracos.
fn perimetro(figura: &BTreeSet<Casa>) -> i64 {
    figura
        .iter()
        .map(|c| vizinhas(*c).iter().filter(|v| !figura.contains(v)).count() as i64)
        .sum()
}

/// As colagens: os pares de casas vizinhas por lado (cada par uma vez).
fn colados(figura: &BTreeSet<Casa>) -> i64 {
    figura
        .iter()
        .map(|(x, y)| {
            i64::from(figura.contains(&(x + 1, *y))) + i64::from(figura.contains(&(*x, y + 1)))
        })
        .sum()
}

/// A área, em unidades de área: as casas, cada uma de `lado × lado`.
fn area(figura: &BTreeSet<Casa>, lado: i64) -> i64 {
    figura.len() as i64 * lado * lado
}

/// A largura e a altura, em casas, do menor retângulo que cobre a figura.
fn caixa(figura: &BTreeSet<Casa>) -> (i64, i64) {
    let (min_x, max_x) = (
        figura.iter().map(|c| c.0).min().expect("figura"),
        figura.iter().map(|c| c.0).max().expect("figura"),
    );
    let (min_y, max_y) = (
        figura.iter().map(|c| c.1).min().expect("figura"),
        figura.iter().map(|c| c.1).max().expect("figura"),
    );
    (i64::from(max_x - min_x + 1), i64::from(max_y - min_y + 1))
}

/// Toda linha e toda coluna da figura é uma fileira sem vãos: a borda não volta para dentro.
fn sem_reentrancia(figura: &BTreeSet<Casa>) -> bool {
    let sem_vao = |eixo: fn(&Casa) -> (i32, i32)| {
        let fileiras: BTreeSet<i32> = figura.iter().map(|c| eixo(c).0).collect();
        fileiras.iter().all(|f| {
            let posicoes: Vec<i32> = figura
                .iter()
                .filter(|c| eixo(c).0 == *f)
                .map(|c| eixo(c).1)
                .collect();
            let (menor, maior) = (posicoes.iter().min(), posicoes.iter().max());
            (maior.expect("fileira") - menor.expect("fileira") + 1) as usize == posicoes.len()
        })
    };
    sem_vao(|c| (c.1, c.0)) && sem_vao(|c| (c.0, c.1))
}

/// A figura com o canto de cima à esquerda em (0, 0), para comparar figuras iguais em lugares diferentes.
fn normalizada(figura: &BTreeSet<Casa>) -> BTreeSet<Casa> {
    let min_x = figura.iter().map(|c| c.0).min().expect("figura");
    let min_y = figura.iter().map(|c| c.1).min().expect("figura");
    figura.iter().map(|(x, y)| (x - min_x, y - min_y)).collect()
}

/// Todas as figuras de `n` quadradinhos ligados por lado (uma só peça), normalizadas: crescimento a partir de uma casa.
fn poliominos(n: usize) -> BTreeSet<BTreeSet<Casa>> {
    let mut atuais: BTreeSet<BTreeSet<Casa>> = BTreeSet::from([BTreeSet::from([(0, 0)])]);
    for _ in 1..n {
        let mut proximos = BTreeSet::new();
        for figura in &atuais {
            for casa in figura {
                for vizinha in vizinhas(*casa) {
                    if !figura.contains(&vizinha) {
                        let mut maior = figura.clone();
                        maior.insert(vizinha);
                        proximos.insert(normalizada(&maior));
                    }
                }
            }
        }
        atuais = proximos;
    }
    atuais
}

/// O menor e o maior perímetro entre as figuras de `n` quadradinhos.
fn extremos(n: usize) -> (i64, i64) {
    let perimetros: Vec<i64> = poliominos(n).iter().map(perimetro).collect();
    (
        *perimetros.iter().min().expect("figuras"),
        *perimetros.iter().max().expect("figuras"),
    )
}

/// Os pares (a, b), a ≤ b, de lados inteiros com `a × b = area`.
fn retangulos(area: i64) -> Vec<(i64, i64)> {
    divisores(area)
        .into_iter()
        .filter(|a| a * a <= area)
        .map(|a| (a, area / a))
        .collect()
}

/// O perímetro do retângulo que cobre a figura: o que dá "empurrar os degraus".
fn perimetro_da_caixa(figura: &BTreeSet<Casa>) -> i64 {
    perimetro_do_retangulo(caixa(figura))
}

#[test]
fn as_figuras_e_as_buscas_acham_o_que_se_espera() {
    let unico = casas(&["#"]);
    assert_eq!((perimetro(&unico), colados(&unico)), (4, 0));
    let domino = casas(&["##"]);
    assert_eq!((perimetro(&domino), colados(&domino)), (6, 1));
    assert_eq!(perimetro(&retangulo_de_casas(8, 6)), 28);
    // O anel tem a borda de fora e a do buraco.
    let anel = casas(&["###", "#.#", "###"]);
    assert_eq!(perimetro(&anel), 16);
    assert_eq!(caixa(&anel), (3, 3));
    // As figuras de n casas ligadas por lado: 1, 2, 6, 19, 63 e 216.
    let quantas: Vec<usize> = (1..=6).map(|n| poliominos(n).len()).collect();
    assert_eq!(quantas, [1, 2, 6, 19, 63, 216]);
    assert_eq!(retangulos(DOZE_QUADRADINHOS), [(1, 12), (2, 6), (3, 4)]);
    // Empurrar os degraus vale exatamente nas figuras sem reentrância (até 7 casas, onde não há buracos).
    for n in 1..=7 {
        for figura in poliominos(n) {
            assert_eq!(
                perimetro(&figura) == perimetro_da_caixa(&figura),
                sem_reentrancia(&figura),
                "{figura:?}"
            );
            // A regra da aula: 4 × Q − 2 × C.
            assert_eq!(
                perimetro(&figura),
                4 * figura.len() as i64 - 2 * colados(&figura)
            );
        }
    }
    // O anel (buraco) e o U (reentrância) não podem ser empurrados.
    let u = casas(&["#.#", "#.#", "###"]);
    assert!(!sem_reentrancia(&u) && !sem_reentrancia(&anel));
    assert_ne!(perimetro(&u), perimetro_da_caixa(&u));
}

// ---------------------------------------------------------------------------------------------------------------
// As figuras e os problemas das perguntas
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: três lado a lado e, em cima do do meio, mais dois, um sobre o outro (quadradinhos de 3 centímetros).
const ANCORA: [&str; 3] = [".#.", ".#.", "###"];
const LADO_ANCORA: i64 = 3;
/// A exploração: uma fileira de 4 e, em cima, encostada à esquerda, uma de 3 (quadradinhos de 2 centímetros).
const FILEIRAS: [&str; 2] = ["###.", "####"];
const LADO_FILEIRAS: i64 = 2;
/// A escada de 4, 3, 2 e 1 (quadradinhos de 1 metro).
const ESCADA: [&str; 4] = ["#...", "##..", "###.", "####"];
/// O L (quadradinhos de 5 centímetros), o anel (de 2 metros), o U e a fila (de 1 metro) e a cruz (de 5 centímetros).
const ELE: [&str; 3] = ["#.", "#.", "##"];
const LADO_ELE: i64 = 5;
const ANEL: [&str; 3] = ["###", "#.#", "###"];
const LADO_ANEL: i64 = 2;
const U: [&str; 3] = ["#.#", "#.#", "###"];
const FILA: [&str; 1] = ["##########"];
const CRUZ: [&str; 3] = [".#.", "###", ".#."];
const LADO_CRUZ: i64 = 5;
/// O bloco de 2 por 3 sem um canto, o menor perímetro de 5 quadradinhos.
const BLOCO_SEM_CANTO: [&str; 2] = ["##.", "###"];
/// O retângulo da exposição (7 por 3 metros) e o da síntese (8 por 6).
const RETANGULO_EXEMPLO: (i32, i32) = (7, 3);
const OITO_POR_SEIS: (i32, i32) = (8, 6);
const OITO_POR_CINCO: (i32, i32) = (8, 5);

/// As quantidades de quadradinhos de `ex-menor-seis` e `s-doze`.
const SEIS_QUADRADINHOS: i64 = 6;
const DOZE_QUADRADINHOS: i64 = 12;
/// `v-lado-maior`: área e perímetro dados.
const AREA_DADA: i64 = 36;
const PERIMETRO_DADO: i64 = 26;
/// `p-guardanapo`: o perímetro do guardanapo e o do dobrado.
const GUARDANAPO: i64 = 44;
const DOBRADO: i64 = 32;
/// `p-canteiros`: a horta (largura, altura) e o número de canteiros.
const CANTEIROS: (i64, i64, i64) = (18, 16, 4);

/// O perímetro em unidades de comprimento, para quadradinhos de `lado`.
fn perimetro_com_lado(figura: &BTreeSet<Casa>, lado: i64) -> i64 {
    perimetro(figura) * lado
}

/// O que a regra de origem de um erro dá para um **perímetro** de figura com quadradinhos de `lado`.
fn erro_de_perimetro(id: &str, figura: &BTreeSet<Casa>, lado: i64) -> i64 {
    let q = figura.len() as i64;
    match id {
        // Soma os lados de todas as peças.
        SEM_TIRAR => 4 * q * lado,
        // Tira cada colagem uma vez só.
        UMA_VEZ => (4 * q - colados(figura)) * lado,
        // Responde a área.
        AREA_PERIMETRO => area(figura, lado),
        // Empurra os degraus: o perímetro do retângulo que cobre a figura.
        EMPURRA => perimetro_da_caixa(figura) * lado,
        _ => panic!("erro de perímetro desconhecido: {id}"),
    }
}

/// Uma pergunta de perímetro de uma figura de quadradinhos de `lado`: o perímetro contado casa a casa e o método
/// `(4 × Q − 2 × C) × lado`.
fn caso_perimetro(desenho: &[&str], lado: i64, ids: &[&'static str]) -> Caso<Especifico> {
    let figura = casas(desenho);
    let q = figura.len() as i64;
    Num {
        valor: perimetro_com_lado(&figura, lado),
        metodo: (4 * q - 2 * colados(&figura)) * lado,
        erros: ids
            .iter()
            .map(|id| (*id, erro_de_perimetro(id, &figura, lado)))
            .collect(),
    }
}

/// Um retângulo de `(largura, altura)` quadradinhos de 1 unidade: o perímetro e o método `2 × (a + b)`.
fn caso_retangulo((largura, altura): (i32, i32), ids: &[&'static str]) -> Caso<Especifico> {
    let figura = retangulo_de_casas(largura, altura);
    Num {
        valor: perimetro(&figura),
        metodo: 2 * i64::from(largura + altura),
        erros: ids
            .iter()
            .map(|id| (*id, erro_de_perimetro(id, &figura, 1)))
            .collect(),
    }
}

/// Uma fila de `n` quadradinhos.
fn fila_de(n: i64) -> BTreeSet<Casa> {
    retangulo_de_casas(n as i32, 1)
}

/// O perímetro do menor e do maior retângulo de `n` quadradinhos, em casas.
fn perimetros_dos_retangulos(n: i64) -> Vec<i64> {
    retangulos(n)
        .iter()
        .map(|(a, b)| perimetro(&retangulo_de_casas(*a as i32, *b as i32)))
        .collect()
}

// `p-deslocados`: quadrados de 4 centímetros, cada um um bloco de 2 por 2 casas de 2 centímetros.

/// Os quadrados de `p-deslocados`, pelo canto de baixo à esquerda, em casas de 2 centímetros: três lado a lado e um em
/// cima, uma casa à direita do do meio.
const QUADRADOS: [(i32, i32); 4] = [(0, 0), (2, 0), (4, 0), (3, 2)];
/// O lado de cada quadrado, em casas, e o de cada casa, em centímetros.
const CASAS_POR_QUADRADO: i32 = 2;
const CENTIMETROS_POR_CASA: i64 = 2;

fn casas_dos_quadrados() -> BTreeSet<Casa> {
    QUADRADOS
        .iter()
        .flat_map(|(x, y)| {
            (0..CASAS_POR_QUADRADO)
                .flat_map(move |dx| (0..CASAS_POR_QUADRADO).map(move |dy| (x + dx, y + dy)))
        })
        .collect()
}

/// O trecho, em casas, em que os quadrados `a` e `b` se encostam (0 se não se encostam).
fn contato(a: (i32, i32), b: (i32, i32)) -> i32 {
    let lado = CASAS_POR_QUADRADO;
    let sobreposicao = |inicio_a: i32, inicio_b: i32| {
        (inicio_a.min(inicio_b) + lado - inicio_a.max(inicio_b)).max(0)
    };
    let lado_a_lado = a.0 + lado == b.0 || b.0 + lado == a.0;
    let um_em_cima = a.1 + lado == b.1 || b.1 + lado == a.1;
    (if lado_a_lado {
        sobreposicao(a.1, b.1)
    } else {
        0
    }) + (if um_em_cima {
        sobreposicao(a.0, b.0)
    } else {
        0
    })
}

/// Os trechos de colagem entre os quadrados, em centímetros, ordenados.
fn colagens_dos_quadrados() -> Vec<i64> {
    let mut trechos = Vec::new();
    for (i, a) in QUADRADOS.iter().enumerate() {
        for b in &QUADRADOS[i + 1..] {
            let c = contato(*a, *b);
            if c > 0 {
                trechos.push(i64::from(c) * CENTIMETROS_POR_CASA);
            }
        }
    }
    trechos.sort_unstable_by(|a, b| b.cmp(a));
    trechos
}

/// O perímetro de um quadrado de `p-deslocados`, em centímetros.
fn perimetro_do_quadrado() -> i64 {
    4 * i64::from(CASAS_POR_QUADRADO) * CENTIMETROS_POR_CASA
}

/// As peças somadas e as colagens de `p-deslocados`, em centímetros.
fn pecas_e_colagens() -> (i64, i64) {
    (
        QUADRADOS.len() as i64 * perimetro_do_quadrado(),
        colagens_dos_quadrados().iter().sum(),
    )
}

fn caso_deslocados() -> Caso<Especifico> {
    let (pecas, colagens) = pecas_e_colagens();
    Num {
        valor: perimetro_com_lado(&casas_dos_quadrados(), CENTIMETROS_POR_CASA),
        metodo: pecas - 2 * colagens,
        erros: vec![(SEM_TIRAR, pecas), (UMA_VEZ, pecas - colagens)],
    }
}

// `p-guardanapo`: os lados inteiros (a, b) com 2 × (a + b) = perímetro; dobrar o lado `a` ao meio dá um retângulo de
// perímetro `a + 2b` (2 × (a ÷ 2 + b), sem dividir) e dobrar o `b`, `2a + b`.

/// As soluções (a, b, perímetro do outro dobrado): `dobrado` é o perímetro de um dobrado.
fn guardanapos(perimetro: i64, dobrado: i64) -> Vec<(i64, i64, i64)> {
    let mut solucoes = Vec::new();
    for a in 1..perimetro / 2 {
        let b = perimetro / 2 - a;
        let (dobra_a, dobra_b) = (a + 2 * b, 2 * a + b);
        if dobra_a == dobrado {
            solucoes.push((a, b, dobra_b));
        }
        if dobra_b == dobrado {
            solucoes.push((a, b, dobra_a));
        }
    }
    solucoes
}

/// A área do guardanapo: todas as soluções dão a mesma.
fn area_do_guardanapo() -> i64 {
    let areas: BTreeSet<i64> = guardanapos(GUARDANAPO, DOBRADO)
        .iter()
        .map(|(a, b, _)| a * b)
        .collect();
    so_um(areas.into_iter().collect())
}

/// O perímetro do outro dobrado: todas as soluções dão o mesmo.
fn perimetro_do_outro_dobrado() -> i64 {
    let outros: BTreeSet<i64> = guardanapos(GUARDANAPO, DOBRADO)
        .iter()
        .map(|(_, _, outro)| *outro)
        .collect();
    so_um(outros.into_iter().collect())
}

// `p-canteiros`: a faixa deitada embaixo (altura `a`, toda a largura), a em pé à direita (largura `b`, toda a altura que
// sobrou) e o resto cortado em dois por um corte deitado, o de baixo com altura `c`.

/// As posições (a, b, c) dos cortes, inteiras, com as 4 áreas iguais.
fn cortes_dos_canteiros(largura: i64, altura: i64) -> Vec<(i64, i64, i64)> {
    let mut solucoes = Vec::new();
    for a in 1..altura {
        for b in 1..largura {
            for c in 1..altura - a {
                let areas = [
                    largura * a,
                    b * (altura - a),
                    (largura - b) * c,
                    (largura - b) * (altura - a - c),
                ];
                if areas.iter().all(|area| *area == areas[0]) {
                    solucoes.push((a, b, c));
                }
            }
        }
    }
    solucoes
}

/// Os cortes (a, b, c) de `p-canteiros`: há um só.
fn cortes_de_p_canteiros() -> (i64, i64, i64) {
    let (largura, altura, _) = CANTEIROS;
    so_um(cortes_dos_canteiros(largura, altura))
}

/// O canteiro em pé de `p-canteiros`, como (largura, altura).
fn canteiro_em_pe() -> (i64, i64) {
    let (_, altura, _) = CANTEIROS;
    let (a, b, _) = cortes_de_p_canteiros();
    (b, altura - a)
}

/// Os lados (menor, maior) de `v-lado-maior`: o único retângulo de área e perímetro dados.
fn lados_de_v_lado_maior() -> (i64, i64) {
    so_um(
        retangulos(AREA_DADA)
            .into_iter()
            .filter(|lados| perimetro_do_retangulo(*lados) == PERIMETRO_DADO)
            .collect(),
    )
}

/// O perímetro de um retângulo de lados `(a, b)`.
fn perimetro_do_retangulo((a, b): (i64, i64)) -> i64 {
    2 * (a + b)
}

/// O perímetro do último retângulo de um retângulo `largura × altura` cortado em `partes` de mesma área por faixas que
/// alternam em pé e deitadas (a OBM 2026 Q1). Confere que cada faixa tem a área de uma parte.
fn ultimo_perimetro_das_faixas_alternadas(largura: i64, altura: i64, partes: i64) -> i64 {
    assert_eq!((largura * altura) % partes, 0);
    let da_parte = largura * altura / partes;
    let (mut l, mut h) = (largura, altura);
    for corte in 0..partes - 1 {
        if corte % 2 == 0 {
            // Faixa em pé, de toda a altura que sobrou.
            assert_eq!(da_parte % h, 0);
            l -= da_parte / h;
        } else {
            // Faixa deitada, de toda a largura que sobrou.
            assert_eq!(da_parte % l, 0);
            h -= da_parte / l;
        }
    }
    assert_eq!(l * h, da_parte, "o que sobra é uma parte");
    perimetro_do_retangulo((l, h))
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: a múltipla escolha de fórmulas.
enum Especifico {
    /// `v-regra`: o perímetro de uma figura de Q quadradinhos e C colagens.
    Regra,
}
use Especifico::Regra;

/// A fórmula de uma alternativa de `v-regra`: o perímetro, dados `q` e `c`.
type FormulaDaFigura = fn(i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDaFigura, Option<&str>); 5] = [
    ("2 × Q + 2", |q, _| 2 * q + 2, None),
    ("4 × Q − 2 × C", |q, c| 4 * q - 2 * c, None),
    ("4 × Q − C", |q, c| 4 * q - c, Some(UMA_VEZ)),
    ("Q + C", |q, c| q + c, None),
    ("4 × Q", |q, _| 4 * q, Some(SEM_TIRAR)),
];

fn casos() -> Vec<Linha<Especifico>> {
    let ancora = casas(&ANCORA);
    let fileiras = casas(&FILEIRAS);
    let exemplo = retangulo_de_casas(RETANGULO_EXEMPLO.0, RETANGULO_EXEMPLO.1);
    let (menor_de_seis, _) = extremos(SEIS_QUADRADINHOS as usize);
    let (a, b) = (i64::from(OITO_POR_CINCO.0), i64::from(OITO_POR_CINCO.1));
    vec![
        // Revisão: as peças da exposição. O segundo caminho é uma contagem na figura da âncora ou no retângulo.
        (
            "r-5-vezes-4",
            vec!["5 × 4"],
            Caso::Conta {
                valor: 5 * 4,
                metodo: 4 * ancora.len() as i64,
            },
        ),
        (
            "r-20-menos-8",
            vec!["20 − 8"],
            Caso::Conta {
                valor: 20 - 8,
                metodo: perimetro(&ancora),
            },
        ),
        (
            "r-7-mais-3",
            vec!["7 + 3"],
            Caso::Conta {
                valor: 7 + 3,
                metodo: perimetro(&exemplo) / 2,
            },
        ),
        // Exploração: 7 quadradinhos de 2 centímetros.
        (
            "ex-area",
            vec!["Sete quadradinhos", "área"],
            Num {
                valor: area(&fileiras, LADO_FILEIRAS),
                metodo: fileiras.len() as i64 * LADO_FILEIRAS * LADO_FILEIRAS,
                erros: vec![
                    // O lado do quadradinho no lugar da área dele.
                    (AREA_COM_LADO, fileiras.len() as i64 * LADO_FILEIRAS),
                    // O perímetro no lugar da área.
                    (AREA_PERIMETRO, perimetro_com_lado(&fileiras, LADO_FILEIRAS)),
                ],
            },
        ),
        (
            "ex-perimetro",
            vec!["7 quadradinhos", "perímetro"],
            caso_perimetro(
                &FILEIRAS,
                LADO_FILEIRAS,
                &[SEM_TIRAR, UMA_VEZ, AREA_PERIMETRO],
            ),
        ),
        (
            "ex-escada",
            vec!["10 quadradinhos", "4 na fileira de baixo"],
            caso_perimetro(&ESCADA, 1, &[SEM_TIRAR, UMA_VEZ, AREA_PERIMETRO]),
        ),
        (
            "ex-menor-seis",
            vec!["6 quadradinhos", "menor perímetro"],
            Num {
                valor: menor_de_seis,
                // O método: o melhor é o retângulo mais "quadrado" de 6, o de 2 por 3.
                metodo: perimetros_dos_retangulos(SEIS_QUADRADINHOS)
                    .into_iter()
                    .min()
                    .expect("retângulo"),
                erros: vec![(
                    SEM_TIRAR,
                    erro_de_perimetro(SEM_TIRAR, &fila_de(SEIS_QUADRADINHOS), 1),
                )],
            },
        ),
        // Variação.
        (
            "v-ele",
            vec!["4 quadradinhos", "um L"],
            caso_perimetro(&ELE, LADO_ELE, &[SEM_TIRAR, UMA_VEZ, AREA_PERIMETRO]),
        ),
        (
            "v-anel",
            vec!["8 quadradinhos", "sem o do meio"],
            caso_perimetro(&ANEL, LADO_ANEL, &[EMPURRA, SEM_TIRAR]),
        ),
        (
            "v-u",
            vec!["7 quadradinhos", "um U"],
            caso_perimetro(&U, 1, &[EMPURRA, SEM_TIRAR, UMA_VEZ]),
        ),
        (
            "v-fila-dez",
            vec!["10 quadradinhos", "fileira só"],
            caso_perimetro(&FILA, 1, &[SEM_TIRAR, UMA_VEZ, AREA_PERIMETRO]),
        ),
        (
            "v-lado-maior",
            vec!["36 metros quadrados", "26 metros"],
            Num {
                valor: lados_de_v_lado_maior().1,
                // O método: os lados somam a metade do perímetro e multiplicam a área.
                metodo: (1..=PERIMETRO_DADO / 2)
                    .filter(|b| b * (PERIMETRO_DADO / 2 - b) == AREA_DADA)
                    .max()
                    .expect("lado"),
                erros: vec![],
            },
        ),
        (
            "v-regra",
            vec!["Q quadradinhos", "C colagens"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-oito-por-seis",
            vec!["8 por 6"],
            caso_retangulo(OITO_POR_SEIS, &[AREA_PERIMETRO]),
        ),
        // Saída.
        ("s-area", vec!["8 por 5"], {
            let figura = retangulo_de_casas(OITO_POR_CINCO.0, OITO_POR_CINCO.1);
            Num {
                valor: area(&figura, 1),
                metodo: a * b,
                erros: vec![(AREA_PERIMETRO, perimetro(&figura))],
            }
        }),
        (
            "s-cruz",
            vec!["Cinco quadradinhos", "uma cruz"],
            caso_perimetro(&CRUZ, LADO_CRUZ, &[SEM_TIRAR, UMA_VEZ, AREA_PERIMETRO]),
        ),
        (
            "s-doze",
            vec!["12 quadradinhos", "maior perímetro"],
            Num {
                valor: *perimetros_dos_retangulos(DOZE_QUADRADINHOS)
                    .iter()
                    .max()
                    .expect("retângulo"),
                // O método: o retângulo mais comprido, 1 por 12.
                metodo: perimetro_do_retangulo(retangulos(DOZE_QUADRADINHOS)[0]),
                erros: vec![(
                    SEM_TIRAR,
                    erro_de_perimetro(SEM_TIRAR, &fila_de(DOZE_QUADRADINHOS), 1),
                )],
            },
        ),
        // Prática.
        (
            "p-deslocados",
            vec![
                "Três quadrados de 4 centímetros",
                "metade sobre o quadrado do meio",
            ],
            caso_deslocados(),
        ),
        (
            "p-guardanapo",
            vec!["44 centímetros", "32 centímetros"],
            Num {
                valor: area_do_guardanapo(),
                // O método: os lados somam 22; dobrar tira metade de um lado, e 22 − 16 é essa metade.
                metodo: {
                    let soma = GUARDANAPO / 2;
                    let metade = soma - DOBRADO / 2;
                    let dobrado = 2 * metade;
                    dobrado * (soma - dobrado)
                },
                // O perímetro do outro dobrado no lugar da área.
                erros: vec![(AREA_PERIMETRO, perimetro_do_outro_dobrado())],
            },
        ),
        ("p-canteiros", vec!["18 por 16", "4 canteiros"], {
            let (largura, altura, partes) = CANTEIROS;
            let da_parte = largura * altura / partes;
            Num {
                valor: perimetro_do_retangulo(canteiro_em_pe()),
                // O método: a faixa deitada tem altura área ÷ largura; a em pé, largura área ÷ (altura que sobrou).
                metodo: {
                    let deitada = da_parte / largura;
                    let altura_em_pe = altura - deitada;
                    2 * (da_parte / altura_em_pe + altura_em_pe)
                },
                // A área de cada parte no lugar do perímetro.
                erros: vec![(AREA_PERIMETRO, da_parte)],
            }
        }),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

fn confere_regra(p: &Pergunta) {
    // Só a fórmula certa dá o perímetro de toda figura de 1 a 6 quadradinhos.
    let figuras: Vec<BTreeSet<Casa>> = (1..=6).flat_map(poliominos).collect();
    confere_formulas(p, &REGRA, |formula| {
        figuras
            .iter()
            .all(|f| formula(f.len() as i64, colados(f)) == perimetro(f))
    });
    // E cada fórmula errada é a regra do erro que ela representa, para toda figura de 1 a 6 quadradinhos.
    for (texto, formula, erro) in REGRA {
        let Some(erro) = erro else { continue };
        for f in &figuras {
            assert_eq!(
                formula(f.len() as i64, colados(f)),
                erro_de_perimetro(erro, f, 1),
                "`{texto}` não é a regra de {erro}"
            );
        }
    }
    // As duas fórmulas sem erro são derrubadas por figuras pequenas (o quadrado de 2 por 2 derruba `2 × Q + 2`).
    let quadrado = casas(&["##", "##"]);
    assert_ne!(2 * quadrado.len() as i64 + 2, perimetro(&quadrado));
    let unico = casas(&["#"]);
    assert_ne!(unico.len() as i64 + colados(&unico), perimetro(&unico));
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_regra(p),
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let fileiras = casas(&FILEIRAS);
    let q = fileiras.len() as i64;
    confere_explicacao(
        aula,
        "ex-area",
        format!(
            "{LADO_FILEIRAS} × {LADO_FILEIRAS} = {} centímetros quadrados, e {q} × {} = {}",
            LADO_FILEIRAS * LADO_FILEIRAS,
            LADO_FILEIRAS * LADO_FILEIRAS,
            area(&fileiras, LADO_FILEIRAS)
        ),
    );
    confere_explicacao(
        aula,
        "ex-perimetro",
        format!(
            "{q} × 4 = {} lados, menos 2 × {} = {} pelas {} colagens, dão {} lados, e {} × {LADO_FILEIRAS} = {}",
            4 * q,
            colados(&fileiras),
            2 * colados(&fileiras),
            colados(&fileiras),
            perimetro(&fileiras),
            perimetro(&fileiras),
            perimetro_com_lado(&fileiras, LADO_FILEIRAS)
        ),
    );
    let escada = casas(&ESCADA);
    let (largura, altura) = caixa(&escada);
    assert!(sem_reentrancia(&escada));
    confere_explicacao(
        aula,
        "ex-escada",
        format!(
            "quadrado de {largura} por {altura}, e 2 × ({largura} + {altura}) = {}",
            perimetro(&escada)
        ),
    );
    // O menor perímetro de 6 é o do retângulo mais "quadrado", o de 2 por 3.
    let (curto, longo) = *retangulos(SEIS_QUADRADINHOS).last().expect("retângulo");
    assert_eq!((curto, longo), (2, 3));
    assert_eq!(
        perimetro(&retangulo_de_casas(curto as i32, longo as i32)),
        extremos(SEIS_QUADRADINHOS as usize).0
    );
    confere_explicacao(
        aula,
        "ex-menor-seis",
        format!(
            "2 × ({curto} + {longo}) = {}",
            extremos(SEIS_QUADRADINHOS as usize).0
        ),
    );
    let ele = casas(&ELE);
    confere_explicacao(
        aula,
        "v-ele",
        format!(
            "{} × 4 = {} lados, menos 2 × {} = {} pelas {} colagens, dão {} lados, e {} × {LADO_ELE} = {}",
            ele.len(),
            4 * ele.len(),
            colados(&ele),
            2 * colados(&ele),
            colados(&ele),
            perimetro(&ele),
            perimetro(&ele),
            perimetro_com_lado(&ele, LADO_ELE)
        ),
    );
    // O anel: a borda de fora (o perímetro do retângulo que o cobre) e a de dentro (o buraco).
    let anel = casas(&ANEL);
    let fora = perimetro_da_caixa(&anel);
    let dentro = perimetro(&anel) - fora;
    confere_explicacao(
        aula,
        "v-anel",
        format!(
            "borda de fora tem {fora} lados e a de dentro, {dentro}; {fora} + {dentro} = {} lados, e {} × {LADO_ANEL} = {}",
            perimetro(&anel),
            perimetro(&anel),
            perimetro_com_lado(&anel, LADO_ANEL)
        ),
    );
    let u = casas(&U);
    confere_explicacao(
        aula,
        "v-u",
        format!(
            "{} × 4 = {} lados, menos 2 × {} = {} pelas {} colagens, dão {} metros; empurrar os degraus daria {}",
            u.len(),
            4 * u.len(),
            colados(&u),
            2 * colados(&u),
            colados(&u),
            perimetro(&u),
            erro_de_perimetro(EMPURRA, &u, 1)
        ),
    );
    let fila = casas(&FILA);
    confere_explicacao(
        aula,
        "v-fila-dez",
        format!(
            "{} × 4 = {} lados, menos 2 × {} = {} pelas {} colagens, dão {} metros; também 2 × ({} + 1) = {}",
            fila.len(),
            4 * fila.len(),
            colados(&fila),
            2 * colados(&fila),
            colados(&fila),
            perimetro(&fila),
            fila.len(),
            perimetro(&fila)
        ),
    );
    let (lado_menor, lado_maior) = lados_de_v_lado_maior();
    confere_explicacao(
        aula,
        "v-lado-maior",
        format!(
            "{PERIMETRO_DADO} ÷ 2 = {} e multiplicam {AREA_DADA}; {lado_menor} + {lado_maior} = {} e {lado_menor} × {lado_maior} = {}",
            PERIMETRO_DADO / 2,
            lado_menor + lado_maior,
            lado_menor * lado_maior
        ),
    );
    confere_explicacao(
        aula,
        "v-regra",
        "cada quadradinho traz 4 lados, e cada colagem esconde 2",
    );
    let (oito, seis) = (i64::from(OITO_POR_SEIS.0), i64::from(OITO_POR_SEIS.1));
    confere_explicacao(
        aula,
        "sv-oito-por-seis",
        format!(
            "2 × ({oito} + {seis}) = {}",
            perimetro(&retangulo_de_casas(OITO_POR_SEIS.0, OITO_POR_SEIS.1))
        ),
    );
    let (oito, cinco) = (i64::from(OITO_POR_CINCO.0), i64::from(OITO_POR_CINCO.1));
    confere_explicacao(
        aula,
        "s-area",
        format!(
            "{oito} × {cinco} = {}",
            area(&retangulo_de_casas(OITO_POR_CINCO.0, OITO_POR_CINCO.1), 1)
        ),
    );
    let cruz = casas(&CRUZ);
    confere_explicacao(
        aula,
        "s-cruz",
        format!(
            "{} × 4 = {} lados, menos 2 × {} = {} pelas {} colagens, dão {} lados, e {} × {LADO_CRUZ} = {}",
            cruz.len(),
            4 * cruz.len(),
            colados(&cruz),
            2 * colados(&cruz),
            colados(&cruz),
            perimetro(&cruz),
            perimetro(&cruz),
            perimetro_com_lado(&cruz, LADO_CRUZ)
        ),
    );
    // O retângulo de maior perímetro com 12 quadradinhos é o mais comprido, 1 por 12.
    let mais_comprido = retangulos(DOZE_QUADRADINHOS)
        .into_iter()
        .max_by_key(|r| perimetro_do_retangulo(*r))
        .expect("retângulo");
    assert_eq!(mais_comprido, (1, 12));
    confere_explicacao(
        aula,
        "s-doze",
        format!(
            "{} por {}, tem 2 × ({} + {}) = {}",
            mais_comprido.0,
            mais_comprido.1,
            mais_comprido.0,
            mais_comprido.1,
            perimetro_do_retangulo(mais_comprido)
        ),
    );
    let (pecas, colagens) = pecas_e_colagens();
    let trechos = colagens_dos_quadrados();
    confere_explicacao(
        aula,
        "p-deslocados",
        format!(
            "{} × {} = {pecas} centímetros; as colagens medem {} = {colagens}, e {pecas} − 2 × {colagens} = {}",
            QUADRADOS.len(),
            perimetro_do_quadrado(),
            unidos(&trechos, " + "),
            perimetro_com_lado(&casas_dos_quadrados(), CENTIMETROS_POR_CASA)
        ),
    );
    let soma = GUARDANAPO / 2;
    let soma_dobrado = DOBRADO / 2;
    let metade = soma - soma_dobrado;
    let (a_guardanapo, b_guardanapo, _) = guardanapos(GUARDANAPO, DOBRADO)[0];
    confere_explicacao(
        aula,
        "p-guardanapo",
        format!(
            "{GUARDANAPO} ÷ 2 = {soma} e {DOBRADO} ÷ 2 = {soma_dobrado}; a diferença, {metade}, é metade de um lado, que mede {}; o outro mede {soma} − {} = {}, e {} × {} = {}",
            2 * metade,
            2 * metade,
            soma - 2 * metade,
            2 * metade,
            soma - 2 * metade,
            area_do_guardanapo()
        ),
    );
    // Os lados achados são (12, 10) ou (10, 12), com a mesma área.
    assert_eq!(a_guardanapo * b_guardanapo, area_do_guardanapo());
    let (largura, altura, partes) = CANTEIROS;
    let da_parte = largura * altura / partes;
    let (a, b, _) = cortes_de_p_canteiros();
    let (largura_em_pe, altura_em_pe) = canteiro_em_pe();
    confere_explicacao(
        aula,
        "p-canteiros",
        format!(
            "cada canteiro tem área {} ÷ {partes} = {da_parte}; a faixa deitada tem altura {da_parte} ÷ {largura} = {a}, a em pé tem largura {da_parte} ÷ ({altura} − {a}) = {b} e altura {altura} − {a} = {altura_em_pe}: 2 × ({largura_em_pe} + {altura_em_pe}) = {}",
            largura * altura,
            perimetro_do_retangulo(canteiro_em_pe())
        ),
    );
}

#[test]
fn o_canteiro_em_pe_e_mais_alto_que_largo_e_o_gabarito_nao_repete_os_dados() {
    let (largura_horta, altura_horta, partes) = CANTEIROS;
    let (largura, altura) = canteiro_em_pe();
    assert!(altura > largura, "em pé: mais alto que largo");
    let resposta = perimetro_do_retangulo((largura, altura));
    let da_parte = largura_horta * altura_horta / partes;
    let (a, b, c) = cortes_de_p_canteiros();
    // Nem o perímetro nem o erro de área aparecem como número do enunciado ou dos cortes.
    for dado in [
        largura_horta,
        altura_horta,
        partes,
        a,
        b,
        c,
        largura,
        altura,
    ] {
        assert_ne!(resposta, dado);
        assert_ne!(da_parte, dado);
    }
    assert_ne!(resposta, da_parte);
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 32);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 12 lados na borda, 5 peças de 4 lados, 4 colagens que escondem 2 lados cada uma.
    let ancora = casas(&ANCORA);
    let lado = LADO_ANCORA;
    let lados_na_borda = perimetro(&ancora);
    let pecas = ancora.len() as i64;
    let colagens = colados(&ancora);
    assert_eq!((pecas, colagens), (5, 4));
    assert_eq!(pecas * 4 - colagens * 2, lados_na_borda);
    let centimetros = perimetro_com_lado(&ancora, lado);
    // Empurrar os degraus: a borda é a de um quadrado de 3 por 3, e a figura não tem reentrância.
    let (largura, altura) = caixa(&ancora);
    assert_eq!((largura, altura), (3, 3));
    assert!(sem_reentrancia(&ancora));
    assert_eq!(perimetro_da_caixa(&ancora), lados_na_borda);
    // Cuidado: a área do quadradinho e da figura.
    let um_quadradinho = lado * lado;
    let area_da_figura = area(&ancora, lado);
    assert_eq!(pecas * um_quadradinho, area_da_figura);
    // O outro extremo: o menor perímetro de 5 quadradinhos é o do bloco de 2 por 3 sem um canto; o maior é o da âncora.
    let (menor, maior) = extremos(5);
    let bloco = casas(&BLOCO_SEM_CANTO);
    assert!(poliominos(5).contains(&normalizada(&bloco)));
    assert_eq!(perimetro(&bloco), menor);
    assert_eq!(maior, lados_na_borda);
    // O segundo exemplo: o retângulo de 7 por 3 metros.
    let (comprimento, largura_do_retangulo) = (
        i64::from(RETANGULO_EXEMPLO.0),
        i64::from(RETANGULO_EXEMPLO.1),
    );
    let exemplo = retangulo_de_casas(RETANGULO_EXEMPLO.0, RETANGULO_EXEMPLO.1);

    confere_falas(
        &falas,
        &[
            format!("{lados_na_borda} lados de quadradinho"),
            format!("{lados_na_borda} × {lado} = {centimetros}"),
            format!("{pecas} × 4 = {}", pecas * 4),
            format!("{colagens} colagens"),
            format!("{colagens} × 2 = {}", colagens * 2),
            format!("{} − {} = {lados_na_borda}", pecas * 4, colagens * 2),
            format!(
                "2 × ({largura} + {altura}) = {}",
                perimetro_da_caixa(&ancora)
            ),
            format!("{lado} × {lado} = {um_quadradinho} centímetros quadrados"),
            format!("{pecas} × {um_quadradinho} = {area_da_figura} centímetros quadrados"),
            format!("{menor} lados: {menor} × {lado} = {}", menor * lado),
            format!("perímetro possível, {maior} lados"),
            format!(
                "{comprimento} × {largura_do_retangulo} = {} metros quadrados",
                area(&exemplo, 1)
            ),
            format!(
                "2 × ({comprimento} + {largura_do_retangulo}) = {} metros",
                perimetro(&exemplo)
            ),
            format!(
                "{} quadradinhos de {LADO_FILEIRAS} centímetros",
                casas(&FILEIRAS).len()
            ),
        ],
    );
    // A revisão guarda as peças: 5 × 4, 20 − 8 e 7 + 3 aparecem nas falas e no quadro da exposição.
    confere_falas(
        &falas,
        &[
            format!("{pecas} × 4 = {}", 5 * 4),
            format!("{} − {} = {}", 20, 8, 20 - 8),
            format!("({comprimento} + {largura_do_retangulo})"),
        ],
    );
    assert_eq!(comprimento + largura_do_retangulo, 7 + 3);

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{pecas} quadradinhos de {lado} cm: 3 na fileira, 2 em cima do meio"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("perímetro {centimetros} cm"));
    confere_quadro(
        aula,
        "q-extremos",
        &format!(
            "menor: bloco 2 × 3 sem canto, {menor} × {lado} = {}",
            menor * lado
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{comprimento} × {largura_do_retangulo}: área {}; 2 × ({comprimento} + {largura_do_retangulo}) = {}",
            area(&exemplo, 1),
            perimetro(&exemplo)
        ),
    );
    confere_quadro(
        aula,
        "q-borda",
        &format!("{lados_na_borda} lados × {lado} = {centimetros}"),
    );
    confere_quadro(
        aula,
        "q-pecas",
        &format!(
            "{pecas} × 4 = {}; {} − {} = {lados_na_borda}",
            pecas * 4,
            pecas * 4,
            colagens * 2
        ),
    );
    confere_quadro(
        aula,
        "q-degraus",
        &format!(
            "quadrado {largura} por {altura}: 2 × ({largura} + {altura}) = {}",
            perimetro_da_caixa(&ancora)
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("área: {pecas} × {um_quadradinho} = {area_da_figura} cm quadrados"),
    );
    // O anel: a borda de fora (12) e a de dentro (4); o U: empurrar daria 12, mas são 16.
    let anel = casas(&ANEL);
    let fora = perimetro_da_caixa(&anel);
    confere_quadro(
        aula,
        "q-var-anel",
        &format!(
            "buraco: borda de fora {fora} + de dentro {}",
            perimetro(&anel) - fora
        ),
    );
    let u = casas(&U);
    confere_quadro(
        aula,
        "q-var-u",
        &format!(
            "U: empurrar daria {}, mas são {}",
            erro_de_perimetro(EMPURRA, &u, 1),
            perimetro(&u)
        ),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "área: conte quadradinhos; retângulo: lado × lado",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "perímetro = 4 × peças − 2 × colagens; empurrar só sem reentrância",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-ele",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-anel",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-u",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fila-dez",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-lado-maior",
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
            ("p-deslocados", "ref-obmep-2024-n1-q16"),
            ("p-guardanapo", "ref-obmep-2025-n1-q9"),
            ("p-canteiros", "ref-obm-2026-n1-q1"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2025 Q9: folha de perímetro 50 e um dobrado de 35; o perímetro do outro dobrado é 40.
    let outros: BTreeSet<i64> = guardanapos(50, 35)
        .iter()
        .map(|(_, _, outro)| *outro)
        .collect();
    assert_eq!(outros, BTreeSet::from([40]));
    // OBM 2026 Q1: 48 por 15 em 6 partes de mesma área, com cortes alternados: o último perímetro é 46.
    assert_eq!(ultimo_perimetro_das_faixas_alternadas(48, 15, 6), 46);
}
