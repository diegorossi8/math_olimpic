//! `aulas/cortar-e-completar.json`: a área de figuras difíceis pelo retângulo (ou quadrado) em volta menos o que sobra,
//! por pedaços e com a sobreposição contada uma vez. A área sai de `area_do_poligono` (cadarço e contagem de pontos, em
//! `main.rs`) ou, nas peças que se sobrepõem, da contagem de casas unitárias cobertas (`coberta`); a placa que fecha a
//! tábua sai de uma busca com retrocesso (`cobre`). O segundo caminho é o método da aula. Os erros saem da regra de cada
//! um: triângulos de fora como retângulos, um triângulo esquecido, o lado inclinado como a diferença dos lados, a sobreposição contada
//! duas vezes e a placa escolhida só pela área.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use crate::{Ponto, area_do_poligono, area_dobrada, dentro_do_poligono};
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M, Pergunta,
};

const ID: &str = "cortar-e-completar";

const SEM_METADE: &str = "e-sem-metade";
const UM_TRIANGULO: &str = "e-esquece-um-triangulo";
const LADO_INCLINADO: &str = "e-lado-inclinado";
const DUAS_VEZES: &str = "e-conta-duas-vezes";
const SO_AREA: &str = "e-so-a-area";

// ---------------------------------------------------------------------------------------------------------------
// As figuras
// ---------------------------------------------------------------------------------------------------------------

/// O quadrado inclinado: num quadrado de lado `l`, um ponto a `d` de um canto em cada lado, sempre girando no mesmo
/// sentido (de baixo para a esquerda, depois subindo pela direita).
fn inclinado(l: i64, d: i64) -> [Ponto; 4] {
    [(d, 0), (l, d), (l - d, l), (0, l - d)]
}

/// O triângulo de fora do canto de baixo à esquerda: lados `d` e `l − d` junto ao ângulo reto.
fn triangulo_de_fora(l: i64, d: i64) -> [Ponto; 3] {
    [(0, 0), (d, 0), (0, l - d)]
}

/// O retângulo de `l` por `a` sem o canto de cima à direita, de `cl` por `ca`.
fn ele(l: i64, a: i64, cl: i64, ca: i64) -> Vec<Ponto> {
    vec![
        (0, 0),
        (l, 0),
        (l, a - ca),
        (l - cl, a - ca),
        (l - cl, a),
        (0, a),
    ]
}

/// Um retângulo pelos cantos (x0, y0, x1, y1), com x0 < x1 e y0 < y1.
type Retangulo = (i64, i64, i64, i64);

/// A quantidade de casas unitárias cobertas por ao menos um retângulo: a força bruta da sobreposição.
fn coberta(retangulos: &[Retangulo]) -> i64 {
    let casas: BTreeSet<(i64, i64)> = retangulos
        .iter()
        .flat_map(|&(x0, y0, x1, y1)| (x0..x1).flat_map(move |x| (y0..y1).map(move |y| (x, y))))
        .collect();
    casas.len() as i64
}

/// Tenta cobrir o quadrado de `lado` por `lado` com as `pecas` (largura, altura), cada uma uma vez, em pé ou deitada,
/// sem sobrar nem sobrepor: retrocesso na primeira casa vazia.
fn cobre(lado: i64, pecas: &[(i64, i64)]) -> bool {
    let n = lado as usize;
    let mut grade = Grade {
        n,
        ocupada: vec![false; n * n],
    };
    cobre_a_partir_de(&mut grade, pecas, &mut vec![false; pecas.len()])
}

/// O quadrado a cobrir: `n` por `n` casas, linha a linha.
struct Grade {
    n: usize,
    ocupada: Vec<bool>,
}

impl Grade {
    /// As casas da peça de `altura` por `largura` com o canto de cima à esquerda em (`linha`, `coluna`); `None` se ela
    /// sai do quadrado.
    fn casas(
        &self,
        linha: usize,
        coluna: usize,
        altura: usize,
        largura: usize,
    ) -> Option<Vec<usize>> {
        (linha + altura <= self.n && coluna + largura <= self.n).then(|| {
            (linha..linha + altura)
                .flat_map(|i| (coluna..coluna + largura).map(move |j| i * self.n + j))
                .collect()
        })
    }

    /// A primeira casa vazia, linha a linha.
    fn primeira_vazia(&self) -> Option<(usize, usize)> {
        self.ocupada
            .iter()
            .position(|o| !o)
            .map(|k| (k / self.n, k % self.n))
    }
}

fn cobre_a_partir_de(grade: &mut Grade, pecas: &[(i64, i64)], usada: &mut [bool]) -> bool {
    // A próxima peça tem de ter o canto de cima à esquerda na primeira casa vazia.
    let Some((linha, coluna)) = grade.primeira_vazia() else {
        return usada.iter().all(|u| *u);
    };
    for (indice, &(a, b)) in pecas.iter().enumerate() {
        if usada[indice] {
            continue;
        }
        let posicoes: BTreeSet<(i64, i64)> = BTreeSet::from([(a, b), (b, a)]);
        for (largura, altura) in posicoes {
            let Some(casas) = grade.casas(linha, coluna, altura as usize, largura as usize) else {
                continue;
            };
            if casas.iter().any(|k| grade.ocupada[*k]) {
                continue;
            }
            casas.iter().for_each(|k| grade.ocupada[*k] = true);
            usada[indice] = true;
            if cobre_a_partir_de(grade, pecas, usada) {
                return true;
            }
            usada[indice] = false;
            casas.iter().for_each(|k| grade.ocupada[*k] = false);
        }
    }
    false
}

/// O salão quadrado dos tapetes: quatro triângulos de lados `a` e `b` junto ao ângulo reto, com o lado maior numa parede
/// e girando em volta do vão quadrado `[0, b − a]²`; os vértices do salão são as pontas dos lados maiores.
fn salao(a: i64, b: i64) -> [Ponto; 4] {
    [(0, -a), (b, 0), (b - a, b), (-a, b - a)]
}

/// Os quatro tapetes do salão, cada um com o ângulo reto num canto do vão.
fn tapetes(a: i64, b: i64) -> [[Ponto; 3]; 4] {
    let v = b - a;
    [
        [(0, -a), (0, 0), (b, 0)],
        [(b, 0), (v, 0), (v, b)],
        [(v, b), (v, v), (-a, v)],
        [(-a, v), (0, v), (0, -a)],
    ]
}

/// O vão do meio: o quadrado `[0, b − a]²`.
fn vao(a: i64, b: i64) -> [Ponto; 4] {
    let v = b - a;
    [(0, 0), (v, 0), (v, v), (0, v)]
}

/// Quantos tapetes cobrem a casa de canto de baixo à esquerda `(x, y)` (o centro dela, em coordenadas dobradas).
fn tapetes_sobre_a_casa(a: i64, b: i64, (x, y): Ponto) -> usize {
    let centro = (2 * x + 1, 2 * y + 1);
    tapetes(a, b)
        .iter()
        .filter(|t| {
            let dobrado: Vec<Ponto> = t.iter().map(|(px, py)| (2 * px, 2 * py)).collect();
            dentro_do_poligono(centro, &dobrado)
        })
        .count()
}

// ---------------------------------------------------------------------------------------------------------------
// Os erros: a regra de cada um, refeita do quadrado inclinado
// ---------------------------------------------------------------------------------------------------------------

/// O valor de cada erro do quadrado inclinado (lado `l`, pontos a `d`), refeito da regra do erro: nunca digitado.
fn valor_do_erro(erro: &str, l: i64, d: i64) -> Numero {
    // O dobro da área de um triângulo de fora: o retângulo de lados `d` e `l − d`.
    let retangulo_do_de_fora = area_dobrada(&triangulo_de_fora(l, d));
    match erro {
        // Cada triângulo contado como o retângulo inteiro.
        SEM_METADE => inteiro(l * l - 4 * retangulo_do_de_fora),
        // Só 3 triângulos tirados: 3 × (retângulo ÷ 2).
        UM_TRIANGULO => razao(2 * l * l - 3 * retangulo_do_de_fora, 2),
        // O lado inclinado tomado como a diferença dos lados do quadrado grande.
        LADO_INCLINADO => inteiro((l - d) * (l - d)),
        outro => panic!("`{outro}` não é erro do quadrado inclinado"),
    }
}

fn erro_inteiro(erro: &str, l: i64, d: i64) -> i64 {
    let n = valor_do_erro(erro, l, d);
    assert_eq!(n.denominador(), 1, "{erro}: valor não inteiro");
    n.numerador()
}

// ---------------------------------------------------------------------------------------------------------------
// Os dados do enunciado
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: quadrado de 7, pontos a 3.
const ANCORA: (i64, i64) = (7, 3);
/// O caminho inverso da exposição: o quadrado inclinado do quadrado de 7 tem 37.
const AREA_INVERSA: i64 = 37;
/// O segundo exemplo: retângulo 8 por 6 sem um pedaço de 3 por 2.
const EXEMPLO: (i64, i64, i64, i64) = (8, 6, 3, 2);
/// A exploração: quadrado de 10, pontos a 2.
const EXPLORACAO: (i64, i64) = (10, 2);
const V_ELE: (i64, i64, i64, i64) = (9, 5, 3, 2);
/// `v-tri`: retângulo de 6 por 4, ponta no lado direito a 2 do canto de baixo e no de cima a 2 da esquerda.
const V_TRI: (i64, i64, i64, i64) = (6, 4, 2, 2);
/// Dois quadrados de lado 5 com um quadrado de 2 por 2 em comum.
const V_SOBRE: (i64, i64) = (5, 2);
const V_MEIO: (i64, i64) = (8, 4);
/// `v-lado-tirado`: o quadrado de 9 ficou com 72.
const V_LADO_TIRADO: (i64, i64) = (9, 72);
const SV_ELE: (i64, i64, i64, i64) = (12, 5, 2, 2);
const S_INCLINADO: (i64, i64) = (6, 1);
const S_ELE: (i64, i64, i64, i64) = (10, 7, 4, 3);
/// Dois retângulos de 6 por 4 com um quadrado de 2 por 2 em comum.
const S_SOBRE: (i64, i64, i64) = (6, 4, 2);
/// Os tapetes: lados 5 e 12 junto ao ângulo reto; o vão do meio tem 7 por 7.
const TAPETES: (i64, i64) = (5, 12);
const VAO: i64 = 7;
/// A janela de 30 por 20 e as larguras: cortina da esquerda 8, da direita 7, persiana de cima 5.
const JANELA: (i64, i64) = (30, 20);
const CORTINAS: (i64, i64, i64) = (8, 7, 5);
/// A tábua de 7 por 7 e as três placas que a Bia já tem.
const TABUA: i64 = 7;
const PLACAS: [(i64, i64); 3] = [(7, 2), (6, 3), (5, 1)];

/// Dois retângulos de lados `a` por `b` colados com a parte comum de `comum` por `comum` nos cantos opostos.
fn sobrepostos(a: i64, b: i64, comum: i64) -> [Retangulo; 2] {
    [
        (0, 0, a, b),
        (a - comum, b - comum, 2 * a - comum, 2 * b - comum),
    ]
}

/// Os retângulos que cobrem a janela: cortina da esquerda, da direita e persiana de cima.
fn cortinas() -> [Retangulo; 3] {
    let (largura, altura) = JANELA;
    let (esquerda, direita, persiana) = CORTINAS;
    [
        (0, 0, esquerda, altura),
        (largura - direita, 0, largura, altura),
        (0, altura - persiana, largura, altura),
    ]
}

/// Os lados `c` de 1 a 8 do quadrado tirado do canto, em `v-lado-tirado`, que deixam a figura com a área dada.
fn lados_do_quadrado_tirado(l: i64, area: i64) -> Vec<i64> {
    (1..l)
        .filter(|c| area_do_poligono(&ele(l, l, *c, *c)) == area)
        .collect()
}

/// As quartas placas, (a, b) com a ≥ b e lados de 1 a `TABUA`, que fecham a tábua com as três que a Bia já tem.
fn quartas_placas() -> Vec<(i64, i64)> {
    (1..=TABUA)
        .flat_map(|a| (1..=a).map(move |b| (a, b)))
        .filter(|&par| cobre(TABUA, &[PLACAS[0], PLACAS[1], PLACAS[2], par]))
        .collect()
}

/// A área que falta na tábua depois das três placas.
fn area_que_falta() -> i64 {
    TABUA * TABUA - PLACAS.iter().map(|(a, b)| a * b).sum::<i64>()
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: as múltiplas escolhas de fórmula e de placa.
enum Especifico {
    /// `v-regra`: a área do quadrado inclinado, de lado L e pontos a D.
    Regra,
    /// `p-tabua`: a quarta placa.
    Tabua,
}
use Especifico::{Regra, Tabua};

/// A fórmula de uma alternativa de `v-regra`: o valor dela, dados L e D.
type FormulaDoInclinado = fn(i64, i64) -> Numero;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDoInclinado, Option<&str>); 5] = [
    (
        "L × L − 4 × D × (L − D)",
        |l, d| inteiro(l * l - 4 * d * (l - d)),
        Some(SEM_METADE),
    ),
    (
        "(L − D) × (L − D)",
        |l, d| inteiro((l - d) * (l - d)),
        Some(LADO_INCLINADO),
    ),
    (
        "L × L − 2 × D × (L − D)",
        |l, d| inteiro(l * l - 2 * d * (l - d)),
        None,
    ),
    (
        "L × L − 3 × D × (L − D) ÷ 2",
        |l, d| razao(2 * l * l - 3 * d * (l - d), 2),
        Some(UM_TRIANGULO),
    ),
    ("L × L − 4 × D × D", |l, d| inteiro(l * l - 4 * d * d), None),
];

/// `p-tabua`, na ordem do JSON: (texto, a placa, erro).
const PLACA_ALTERNATIVAS: [(&str, (i64, i64), Option<&str>); 5] = [
    ("5 por 2", (5, 2), None),
    ("4 por 3", (4, 3), Some(SO_AREA)),
    ("6 por 2", (6, 2), None),
    ("12 por 1", (12, 1), Some(SO_AREA)),
    ("7 por 1", (7, 1), None),
];

/// Um caso numérico sobre o quadrado inclinado: o gabarito sai de `area_do_poligono`, e os erros de `valor_do_erro`.
fn caso_do_inclinado((l, d): (i64, i64), metodo: i64, erros: &[&'static str]) -> Caso<Especifico> {
    Num {
        valor: area_do_poligono(&inclinado(l, d)),
        metodo,
        erros: erros.iter().map(|e| (*e, erro_inteiro(e, l, d))).collect(),
    }
}

/// Um caso numérico sobre um polígono, sem erros.
fn caso_do_poligono(poligono: &[Ponto], metodo: i64) -> Caso<Especifico> {
    Num {
        valor: area_do_poligono(poligono),
        metodo,
        erros: vec![],
    }
}

/// O que `v-sobreposicao` e `s-sobrepostos` erram: somar as duas peças sem tirar a parte comum.
fn soma_das_pecas(retangulos: &[Retangulo]) -> i64 {
    retangulos.iter().map(|r| coberta(&[*r])).sum()
}

fn casos() -> Vec<Linha<Especifico>> {
    let (l, d) = ANCORA;
    let (le, de) = EXPLORACAO;
    let (ele_l, ele_a, ele_cl, ele_ca) = V_ELE;
    let (tri_l, tri_a, tri_dir, tri_cima) = V_TRI;
    let (sobre_lado, sobre_comum) = V_SOBRE;
    let (lm, dm) = V_MEIO;
    let (lc, area_c) = V_LADO_TIRADO;
    let (sv_l, sv_a, sv_cl, sv_ca) = SV_ELE;
    let (si_l, si_d) = S_INCLINADO;
    let (se_l, se_a, se_cl, se_ca) = S_ELE;
    let (ss_a, ss_b, ss_comum) = S_SOBRE;
    let (pa, pb) = TAPETES;
    let (largura, altura) = JANELA;
    let (c_esq, c_dir, persiana) = CORTINAS;
    let sobre = sobrepostos(sobre_lado, sobre_lado, sobre_comum);
    let sobre_s = sobrepostos(ss_a, ss_b, ss_comum);
    vec![
        // Revisão: as peças da exposição, cada uma com um segundo caminho tirado do quadrado da âncora.
        (
            "r-7-vezes-7",
            vec!["7 × 7"],
            Caso::Conta {
                valor: l * l,
                metodo: area_do_poligono(&[(0, 0), (l, 0), (l, l), (0, l)]),
            },
        ),
        (
            "r-3-vezes-4",
            vec!["3 × 4"],
            Caso::Conta {
                valor: d * (l - d),
                metodo: area_dobrada(&triangulo_de_fora(l, d)),
            },
        ),
        (
            "r-4-vezes-6",
            vec!["4 × 6"],
            Caso::Conta {
                valor: 4 * (d * (l - d) / 2),
                metodo: l * l - area_do_poligono(&inclinado(l, d)),
            },
        ),
        // Exploração: quadrado de 10, pontos a 2.
        (
            "ex-um-triangulo",
            vec!["10 por 10 metros", "a 2 metros", "triângulos de fora"],
            Num {
                valor: area_do_poligono(&triangulo_de_fora(le, de)),
                metodo: de * (le - de) / 2,
                erros: vec![(SEM_METADE, area_dobrada(&triangulo_de_fora(le, de)))],
            },
        ),
        (
            "ex-inclinado",
            vec!["10 por 10 metros", "a 2 metros", "quadrado inclinado"],
            caso_do_inclinado(
                EXPLORACAO,
                le * le - 4 * (de * (le - de) / 2),
                &[SEM_METADE, UM_TRIANGULO, LADO_INCLINADO],
            ),
        ),
        (
            "ex-dois-triangulos",
            vec!["10 por 10 metros", "lados 2 e 8", "retângulo"],
            Num {
                // Dois triângulos, encostados pelo lado inclinado, formam o retângulo dos lados do triângulo.
                valor: area_do_poligono(&[(0, 0), (de, 0), (de, le - de), (0, le - de)]),
                metodo: 2 * area_do_poligono(&triangulo_de_fora(le, de)),
                erros: vec![],
            },
        ),
        (
            "ex-meio",
            vec!["68 metros quadrados", "lados 2 e 8", "quadrado do meio"],
            Num {
                valor: area_do_poligono(&inclinado(le, de))
                    - 4 * area_do_poligono(&triangulo_de_fora(le, de)),
                // O método: o lado do quadrado do meio é a diferença dos lados do triângulo.
                metodo: (le - de - de) * (le - de - de),
                erros: vec![],
            },
        ),
        // Variação.
        (
            "v-ele",
            vec!["9 por 5 metros", "3 por 2 metros"],
            caso_do_poligono(
                &ele(ele_l, ele_a, ele_cl, ele_ca),
                ele_l * ele_a - ele_cl * ele_ca,
            ),
        ),
        (
            "v-tri",
            vec![
                "6 por 4 metros",
                "2 metros do canto de baixo",
                "2 metros do canto da esquerda",
            ],
            caso_do_poligono(
                &[(0, 0), (tri_l, tri_dir), (tri_cima, tri_a)],
                // O método: o retângulo menos os três pedaços de fora.
                tri_l * tri_a
                    - tri_l * tri_dir / 2
                    - (tri_a - tri_dir) * (tri_l - tri_cima) / 2
                    - tri_cima * tri_a / 2,
            ),
        ),
        (
            "v-sobreposicao",
            vec!["5 por 5 centímetros", "2 por 2 centímetros"],
            Num {
                valor: coberta(&sobre),
                metodo: sobre_lado * sobre_lado + sobre_lado * sobre_lado
                    - sobre_comum * sobre_comum,
                erros: vec![(DUAS_VEZES, soma_das_pecas(&sobre))],
            },
        ),
        (
            "v-meio",
            vec!["8 por 8 centímetros", "meio de cada lado"],
            caso_do_inclinado(
                V_MEIO,
                lm * lm - 4 * (dm * (lm - dm) / 2),
                &[SEM_METADE, UM_TRIANGULO, LADO_INCLINADO],
            ),
        ),
        (
            "v-lado-tirado",
            vec!["9 por 9 metros", "72 metros quadrados"],
            Num {
                valor: so_um(lados_do_quadrado_tirado(lc, area_c)),
                // O método: o que foi tirado, 81 − 72, é um quadrado; o lado dele é a raiz.
                metodo: (1..lc)
                    .find(|c| c * c == lc * lc - area_c)
                    .expect("o pedaço tirado é um quadrado"),
                erros: vec![],
            },
        ),
        ("v-regra", vec!["lado L", "a D do canto"], Proprio(Regra)),
        // Síntese.
        (
            "sv-ele",
            vec!["12 por 5 metros", "2 por 2 metros"],
            caso_do_poligono(&ele(sv_l, sv_a, sv_cl, sv_ca), sv_l * sv_a - sv_cl * sv_ca),
        ),
        // Saída.
        (
            "s-inclinado",
            vec!["6 por 6 metros", "a 1 metro", "quadrado inclinado"],
            caso_do_inclinado(
                S_INCLINADO,
                si_l * si_l - 4 * si_d * (si_l - si_d) / 2,
                &[SEM_METADE, LADO_INCLINADO],
            ),
        ),
        (
            "s-ele",
            vec!["10 por 7 metros", "4 por 3 metros"],
            caso_do_poligono(&ele(se_l, se_a, se_cl, se_ca), se_l * se_a - se_cl * se_ca),
        ),
        (
            "s-sobrepostos",
            vec!["6 por 4 centímetros", "2 por 2 centímetros"],
            Num {
                valor: coberta(&sobre_s),
                metodo: ss_a * ss_b + ss_a * ss_b - ss_comum * ss_comum,
                erros: vec![(DUAS_VEZES, soma_das_pecas(&sobre_s))],
            },
        ),
        // Prática.
        (
            "p-tapetes",
            vec!["5 e 12 metros", "7 por 7 metros"],
            Num {
                valor: area_do_poligono(&salao(pa, pb)),
                // O método: quatro tapetes de lados 5 e 12, mais o vão do meio.
                metodo: 4 * (pa * pb / 2) + VAO * VAO,
                // Cada tapete contado como o retângulo de lados 5 e 12.
                erros: vec![(
                    SEM_METADE,
                    4 * area_dobrada(&tapetes(pa, pb)[0]) + VAO * VAO,
                )],
            },
        ),
        (
            "p-cortinas",
            vec!["30 centímetros", "8 centímetros", "7", "5 centímetros"],
            Num {
                valor: largura * altura - coberta(&cortinas()),
                // O método: tira cada faixa e devolve os cruzamentos da persiana com as cortinas.
                metodo: largura * altura - c_esq * altura - c_dir * altura - persiana * largura
                    + c_esq * persiana
                    + c_dir * persiana,
                // As três faixas tiradas inteiras, sem devolver os cruzamentos.
                erros: vec![(DUAS_VEZES, largura * altura - soma_das_pecas(&cortinas()))],
            },
        ),
        (
            "p-tabua",
            vec!["7 por 7", "7 por 2", "6 por 3", "5 por 1"],
            Proprio(Tabua),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
        Tabua => erros_da_tabela(&PLACA_ALTERNATIVAS),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

fn confere_regra(p: &Pergunta) {
    // Só a fórmula certa dá a área do quadrado inclinado, para todo L de 3 a 12 e todo D de 1 a L − 1.
    let figuras: Vec<(i64, i64, i64)> = (3..=12)
        .flat_map(|l| (1..l).map(move |d| (l, d)))
        .map(|(l, d)| (l, d, area_do_poligono(&inclinado(l, d))))
        .collect();
    confere_formulas(p, &REGRA, |formula| {
        figuras
            .iter()
            .all(|(l, d, area)| formula(*l, *d) == inteiro(*area))
    });
    // E cada fórmula errada com erro é a regra do erro que ela representa, para todas as figuras.
    for (texto, formula, erro) in REGRA {
        let Some(erro) = erro else { continue };
        for (l, d, _) in &figuras {
            assert_eq!(
                formula(*l, *d),
                valor_do_erro(erro, *l, *d),
                "`{texto}` não é a regra de {erro}"
            );
        }
    }
}

fn confere_tabua(p: &Pergunta) {
    // Só a placa que cabe fecha a tábua com as três que já existem.
    confere_formulas(p, &PLACA_ALTERNATIVAS, |placa| {
        cobre(TABUA, &[PLACAS[0], PLACAS[1], PLACAS[2], *placa])
    });
    // Entre todas as placas de 1 a 7, só (6, 2) fecha a tábua.
    assert_eq!(quartas_placas(), vec![(6, 2)]);
    // Os erros `e-so-a-area`: a área é a que falta, e mesmo assim a placa não fecha a tábua.
    for (texto, (a, b), erro) in PLACA_ALTERNATIVAS {
        if erro == Some(SO_AREA) {
            assert_eq!(a * b, area_que_falta(), "`{texto}` tem a área que falta");
            assert!(!cobre(TABUA, &[PLACAS[0], PLACAS[1], PLACAS[2], (a, b)]));
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_regra(p),
        Tabua => confere_tabua(p),
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let (le, de) = EXPLORACAO;
    let fora_da_exploracao = area_do_poligono(&triangulo_de_fora(le, de));
    let retangulo = de * (le - de);
    confere_explicacao(
        aula,
        "ex-um-triangulo",
        format!(
            "{de} × {} = {retangulo} e {retangulo} ÷ 2 = {fora_da_exploracao}",
            le - de
        ),
    );
    confere_explicacao(
        aula,
        "ex-inclinado",
        format!(
            "os 4 triângulos de fora têm 4 × {fora_da_exploracao} = {}, e {} − {} = {}",
            4 * fora_da_exploracao,
            le * le,
            4 * fora_da_exploracao,
            area_do_poligono(&inclinado(le, de))
        ),
    );
    confere_explicacao(
        aula,
        "ex-dois-triangulos",
        format!(
            "lados {de} e {}, e {de} × {} = {retangulo}",
            le - de,
            le - de
        ),
    );
    let meio = le - de - de;
    confere_explicacao(
        aula,
        "ex-meio",
        format!(
            "{} − {de} = {meio}, e {meio} × {meio} = {}; confere: 4 × {fora_da_exploracao} + {} = {}",
            le - de,
            meio * meio,
            meio * meio,
            area_do_poligono(&inclinado(le, de))
        ),
    );
    let (l, a, cl, ca) = V_ELE;
    confere_explicacao(
        aula,
        "v-ele",
        format!(
            "{l} × {a} = {} e o pedaço tirado tem {cl} × {ca} = {}; {} − {} = {}",
            l * a,
            cl * ca,
            l * a,
            cl * ca,
            area_do_poligono(&ele(l, a, cl, ca))
        ),
    );
    let (tl, ta, td, tc) = V_TRI;
    confere_explicacao(
        aula,
        "v-tri",
        format!(
            "{tl} × {ta} = {}; os três pedaços de fora têm {}, {} e {}",
            tl * ta,
            tl * td / 2,
            (ta - td) * (tl - tc) / 2,
            tc * ta / 2
        ),
    );
    let (lado, comum) = V_SOBRE;
    let duas = lado * lado + lado * lado;
    confere_explicacao(
        aula,
        "v-sobreposicao",
        format!(
            "{lado} × {lado} = {}; somando, {} + {} = {duas}, mas a parte comum de {comum} × {comum} = {} foi contada duas vezes; {duas} − {} = {}",
            lado * lado,
            lado * lado,
            lado * lado,
            comum * comum,
            comum * comum,
            coberta(&sobrepostos(lado, lado, comum))
        ),
    );
    let (lm, dm) = V_MEIO;
    confere_explicacao(
        aula,
        "v-meio",
        format!(
            "lados {dm} e {}, com {dm} × {} ÷ 2 = {}; {} − 4 × {} = {}",
            lm - dm,
            lm - dm,
            area_do_poligono(&triangulo_de_fora(lm, dm)),
            lm * lm,
            area_do_poligono(&triangulo_de_fora(lm, dm)),
            area_do_poligono(&inclinado(lm, dm))
        ),
    );
    let (lc, area_c) = V_LADO_TIRADO;
    let c = so_um(lados_do_quadrado_tirado(lc, area_c));
    confere_explicacao(
        aula,
        "v-lado-tirado",
        format!(
            "{} − {area_c} = {} metros quadrados, e {c} × {c} = {}",
            lc * lc,
            lc * lc - area_c,
            c * c
        ),
    );
    let (si_l, si_d) = S_INCLINADO;
    confere_explicacao(
        aula,
        "s-inclinado",
        format!(
            "um retângulo de {si_d} por {}, com {}; os quatro triângulos têm 2 × {} = {}, e {} − {} = {}",
            si_l - si_d,
            si_d * (si_l - si_d),
            si_d * (si_l - si_d),
            2 * si_d * (si_l - si_d),
            si_l * si_l,
            2 * si_d * (si_l - si_d),
            area_do_poligono(&inclinado(si_l, si_d))
        ),
    );
    let (pa, pb) = TAPETES;
    confere_explicacao(
        aula,
        "p-tapetes",
        format!(
            "cada tapete tem {pa} × {pb} ÷ 2 = {}, os quatro têm 4 × {} = {}, e com o quadrado do meio, {} + {} = {}",
            pa * pb / 2,
            pa * pb / 2,
            4 * (pa * pb / 2),
            4 * (pa * pb / 2),
            VAO * VAO,
            area_do_poligono(&salao(pa, pb))
        ),
    );
    let (largura, altura) = JANELA;
    let (esquerda, direita, persiana) = CORTINAS;
    let tiradas = largura * altura - esquerda * altura - direita * altura - persiana * largura;
    confere_explicacao(
        aula,
        "p-cortinas",
        format!(
            "{} − {} − {} − {} = {tiradas}, mas os cruzamentos, {} e {}, foram tirados duas vezes; {tiradas} + {} + {} = {}",
            largura * altura,
            esquerda * altura,
            direita * altura,
            persiana * largura,
            esquerda * persiana,
            direita * persiana,
            esquerda * persiana,
            direita * persiana,
            largura * altura - coberta(&cortinas())
        ),
    );
    let faltam = area_que_falta();
    confere_explicacao(
        aula,
        "p-tabua",
        format!(
            "faltam {} − {} − {} − {} = {faltam}",
            TABUA * TABUA,
            PLACAS[0].0 * PLACAS[0].1,
            PLACAS[1].0 * PLACAS[1].1,
            PLACAS[2].0 * PLACAS[2].1
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 18);
}

#[test]
fn os_tapetes_cobrem_o_salao_menos_o_vao_uma_vez_so() {
    let (a, b) = TAPETES;
    assert_eq!(b - a, VAO, "o vão do meio é a diferença dos lados");
    // Cada tapete é metade do retângulo de lados `a` e `b`.
    for (i, t) in tapetes(a, b).iter().enumerate() {
        assert_eq!(area_do_poligono(t), a * b / 2, "tapete {i}");
    }
    // Casa por casa: as casas do vão não têm tapete, e as outras do salão têm exatamente um.
    let vao_do_meio = vao(a, b);
    let (min_x, max_x) = (-a, b);
    let (min_y, max_y) = (-a, b);
    for x in min_x..max_x {
        for y in min_y..max_y {
            let centro = (2 * x + 1, 2 * y + 1);
            let dobrado = |poligono: &[Ponto]| -> Vec<Ponto> {
                poligono.iter().map(|(px, py)| (2 * px, 2 * py)).collect()
            };
            let no_salao = dentro_do_poligono(centro, &dobrado(&salao(a, b)));
            let no_vao = dentro_do_poligono(centro, &dobrado(&vao_do_meio));
            let cobertas = tapetes_sobre_a_casa(a, b, (x, y));
            let esperado = usize::from(no_salao && !no_vao);
            assert_eq!(cobertas, esperado, "casa ({x}, {y})");
        }
    }
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let (l, d) = ANCORA;
    let area = area_do_poligono(&inclinado(l, d));

    // Jeito 1: o quadrado grande menos os 4 triângulos de fora, cada um metade de um retângulo de lados 3 e 4.
    let retangulo = d * (l - d);
    let area_de_fora = area_do_poligono(&triangulo_de_fora(l, d));
    assert_eq!(retangulo, 2 * area_de_fora);
    let quatro = 4 * area_de_fora;
    assert_eq!(l * l - quatro, area);
    // Jeito 2: dois triângulos formam um retângulo de 3 por 4, e os quatro dão dois retângulos.
    let dois_retangulos = 2 * retangulo;
    assert_eq!(dois_retangulos, quatro);
    // Jeito 3: por dentro, 4 triângulos iguais aos de fora e um quadrado no meio, de lado (l − d) − d.
    let lado_do_meio = (l - d) - d;
    assert_eq!(quatro + lado_do_meio * lado_do_meio, area);
    // Cuidado: o lado inclinado não é l − d.
    assert_eq!(
        valor_do_erro(LADO_INCLINADO, l, d),
        inteiro((l - d) * (l - d))
    );
    assert_ne!((l - d) * (l - d), area);
    // O caminho inverso: os d de 1 a l − 1 com a área dada são 1 e 6; os triângulos somam l × l − 37.
    let ds: Vec<i64> = (1..l)
        .filter(|d| area_do_poligono(&inclinado(l, *d)) == AREA_INVERSA)
        .collect();
    assert_eq!(ds, vec![1, 6]);
    let soma_fora = l * l - AREA_INVERSA;
    let cada = soma_fora / 4;
    assert!(
        ds.iter()
            .all(|d| area_do_poligono(&triangulo_de_fora(l, *d)) == cada)
    );
    let (menor, maior) = (ds[0], ds[1]);
    // O segundo exemplo: o retângulo 8 por 6 sem o canto de 3 por 2, completado e cortado em dois.
    let (el, ea, ecl, eca) = EXEMPLO;
    let em_l = area_do_poligono(&ele(el, ea, ecl, eca));
    let de_baixo = el * (ea - eca);
    let de_cima = (el - ecl) * eca;
    assert_eq!(de_baixo + de_cima, em_l);
    assert_eq!(el * ea - ecl * eca, em_l);

    confere_falas(
        &falas,
        &[
            format!("{l} × {l} = {}", l * l),
            format!("{d} × {} ÷ 2 = {area_de_fora}", l - d),
            format!("4 × {area_de_fora} = {quatro}"),
            format!("{} − {quatro} = {area}", l * l),
            format!("{d} × {} = {retangulo}", l - d),
            format!("2 × {retangulo} = {dois_retangulos}"),
            format!("{} − {d} = {lado_do_meio}", l - d),
            format!("{quatro} + {} = {area}", lado_do_meio * lado_do_meio),
            format!("{l} − {d} = {}", l - d),
            format!("{} × {} = {}", l - d, l - d, (l - d) * (l - d)),
            format!("{} − {AREA_INVERSA} = {soma_fora}", l * l),
            format!("{soma_fora} ÷ 4 = {cada}"),
            format!("{menor} × {} ÷ 2 = {cada}", l - menor),
            format!("{maior}"),
            format!("{el} × {ea} = {}", el * ea),
            format!("{ecl} × {eca} = {}", ecl * eca),
            format!("{} − {} = {em_l}", el * ea, ecl * eca),
            format!("{el} × {} = {de_baixo}", ea - eca),
            format!("{} × {eca} = {de_cima}", el - ecl),
            format!("{de_baixo} + {de_cima} = {em_l}"),
        ],
    );
    assert_eq!(maior, l - menor, "os dois pontos são simétricos");

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("quadrado {l} × {l}, pontos a {d}"),
    );
    confere_quadro(aula, "q-ancora-2", &area.to_string());
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{} − {AREA_INVERSA} = {soma_fora}; {soma_fora} ÷ 4 = {cada} → a {menor} do canto",
            l * l
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{} − {} = {em_l}; {de_baixo} + {de_cima} = {em_l}",
            el * ea,
            ecl * eca
        ),
    );
    confere_quadro(
        aula,
        "q-tirar",
        &format!(
            "{d} × {} ÷ 2 = {area_de_fora}; {} − {quatro} = {area}",
            l - d,
            l * l
        ),
    );
    confere_quadro(
        aula,
        "q-juntar",
        &format!(
            "2 × {retangulo} = {dois_retangulos}; {} − {dois_retangulos} = {area}",
            l * l
        ),
    );
    confere_quadro(
        aula,
        "q-dentro",
        &format!(
            "4 × {area_de_fora} + {} = {area}",
            lado_do_meio * lado_do_meio
        ),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("lado ≠ {l} − {d}: {} não", (l - d) * (l - d)),
    );
    // A variação: a sobreposição soma duas peças e tira a parte comum; os pontos no meio tiram metade do quadrado.
    let (lado, comum) = V_SOBRE;
    confere_quadro(
        aula,
        "q-var-sobre",
        &format!(
            "{} + {} − {} = {}",
            lado * lado,
            lado * lado,
            comum * comum,
            coberta(&sobrepostos(lado, lado, comum))
        ),
    );
    let (lm, dm) = V_MEIO;
    assert_eq!(2 * dm, lm, "os pontos ficam no meio dos lados");
    assert_eq!(
        2 * area_do_poligono(&inclinado(lm, dm)),
        lm * lm,
        "metade do quadrado"
    );
    confere_quadro(
        aula,
        "q-var-meio",
        &format!(
            "pontos no meio: metade, {}",
            area_do_poligono(&inclinado(lm, dm))
        ),
    );
    confere_quadro(aula, "q-sint-1", "área = figura em volta − pedaços de fora");
    confere_quadro(aula, "q-sint-2", "cada pedaço conta uma vez");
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
            "v-tri",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sobreposicao",
            &[C::Contraexemplo],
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
            "v-lado-tirado",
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
            ("p-tapetes", "ref-obmep-2022-n1-f2-q4"),
            ("p-cortinas", "ref-obmep-2022-n1-q13"),
            ("p-tabua", "ref-canguru-2025-e-q16"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // OBMEP 2022 F2 Q4: os triângulos de lados 8 e 6 montam o quadrado de área 100 (lado 10) com o buraco de 4.
    let (a, b) = (6, 8);
    assert_eq!(area_do_poligono(&salao(a, b)), 100);
    assert_eq!(salao(a, b), [(0, -6), (8, 0), (2, 8), (-6, 2)]);
    assert_eq!((b - a) * (b - a), 4);
    // Canguru 2025 Q16: no quadrado de 6, com peças de 4 por 2, 5 por 2 e 6 por 1, só a peça de 3 por 4 fecha.
    let fecham: Vec<(i64, i64)> = (1..=6)
        .flat_map(|a| (1..=a).map(move |b| (a, b)))
        .filter(|&par| cobre(6, &[(4, 2), (5, 2), (6, 1), par]))
        .collect();
    assert_eq!(fecham, vec![(4, 3)]);
}
