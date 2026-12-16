//! `aulas/pilhas-de-cubos.json`: contar os cubos de uma pilha por pilhas (soma das alturas), por andares e pelo bloco
//! menos o que falta; vistas de frente e de lado. Uma pilha é o **conjunto** dos cubos de um mapa de alturas, e as vistas
//! são projeções desse conjunto, nunca a regra "o máximo da coluna", que é o segundo caminho. Os erros saem da regra de
//! cada um: contar só o que se vê de cima, tomar a vista como o total, somar a coluna na vista, responder o que falta em
//! vez do total e achar que as vistas decidem a pilha.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M, Pergunta,
};

const ID: &str = "pilhas-de-cubos";

const ESQUECE_ESCONDIDOS: &str = "e-esquece-escondidos";
const VISTA_E_TOTAL: &str = "e-vista-e-total";
const SOMA_A_COLUNA: &str = "e-soma-a-coluna";
const FALTA_E_TOTAL: &str = "e-falta-e-total";
const VISTAS_DECIDEM: &str = "e-vistas-decidem";

// ---------------------------------------------------------------------------------------------------------------
// Os cubos como conjuntos
// ---------------------------------------------------------------------------------------------------------------

/// Um cubo: (coluna, fileira, andar). A coluna conta da esquerda para a direita, a fileira de trás para a frente
/// (a fileira 0 é a de trás) e o andar de baixo para cima, a partir de 1.
type Cubo = (i64, i64, i64);

/// Os cubos de um mapa de alturas: `alturas[fileira][coluna]`, com as fileiras de trás para a frente.
fn cubos(alturas: &[&[i64]]) -> BTreeSet<Cubo> {
    alturas
        .iter()
        .enumerate()
        .flat_map(|(fileira, linha)| {
            linha.iter().enumerate().flat_map(move |(coluna, altura)| {
                (1..=*altura).map(move |andar| (coluna as i64, fileira as i64, andar))
            })
        })
        .collect()
}

/// O mesmo mapa, como `Vec` de `Vec` (as varreduras o montam em tempo de execução).
fn cubos_do_mapa(mapa: &[Vec<i64>]) -> BTreeSet<Cubo> {
    let linhas: Vec<&[i64]> = mapa.iter().map(Vec::as_slice).collect();
    cubos(&linhas)
}

/// A vista de frente: os quadradinhos (coluna, andar) que alguém de frente enxerga, isto é, a projeção dos cubos.
fn projecao_de_frente(c: &BTreeSet<Cubo>) -> BTreeSet<(i64, i64)> {
    c.iter()
        .map(|&(coluna, _, andar)| (coluna, andar))
        .collect()
}

/// A vista de lado: os quadradinhos (fileira, andar), a projeção dos cubos.
fn projecao_de_lado(c: &BTreeSet<Cubo>) -> BTreeSet<(i64, i64)> {
    c.iter()
        .map(|&(_, fileira, andar)| (fileira, andar))
        .collect()
}

fn vista_de_frente(c: &BTreeSet<Cubo>) -> usize {
    projecao_de_frente(c).len()
}

/// Os cubos de cima: as casas ocupadas, vistas de cima (a projeção em (coluna, fileira)).
fn de_cima(c: &BTreeSet<Cubo>) -> usize {
    c.iter()
        .map(|&(coluna, fileira, _)| (coluna, fileira))
        .collect::<BTreeSet<_>>()
        .len()
}

/// Os cubos do andar `k`.
fn camada(c: &BTreeSet<Cubo>, k: i64) -> usize {
    c.iter().filter(|&&(_, _, andar)| andar == k).count()
}

/// O bloco cheio de `colunas` por `fileiras` por `andares`.
fn bloco(colunas: i64, fileiras: i64, andares: i64) -> BTreeSet<Cubo> {
    (0..colunas)
        .flat_map(|c| (0..fileiras).flat_map(move |f| (1..=andares).map(move |a| (c, f, a))))
        .collect()
}

/// Quantos cubos do bloco não estão na pilha.
fn faltam(c: &BTreeSet<Cubo>, colunas: i64, fileiras: i64, andares: i64) -> usize {
    bloco(colunas, fileiras, andares).difference(c).count()
}

/// Uma figura dada por andares: o andar `k` é um quadrado de `lados[k − 1]` por `lados[k − 1]` cubos, encostado no
/// canto de trás, à esquerda (coluna e fileira de 0 em diante).
fn por_andares(lados: &[i64]) -> BTreeSet<Cubo> {
    lados
        .iter()
        .enumerate()
        .flat_map(|(k, lado)| {
            (0..*lado).flat_map(move |c| (0..*lado).map(move |f| (c, f, k as i64 + 1)))
        })
        .collect()
}

/// Os mapas de alturas (de 0 a `max`) de `fileiras` por `colunas` casas cujas vistas de frente e de lado são as dadas:
/// `frente[coluna]` e `lado[fileira]` dizem a altura de cada coluna e de cada fileira na vista. A força bruta varre todos
/// os mapas e compara a projeção dos cubos com a vista pedida.
fn mapas_com_vistas(
    fileiras: usize,
    colunas: usize,
    max: usize,
    frente: &[i64],
    lado: &[i64],
) -> Vec<Vec<Vec<i64>>> {
    let vista = |alturas: &[i64]| -> BTreeSet<(i64, i64)> {
        alturas
            .iter()
            .enumerate()
            .flat_map(|(posicao, altura)| (1..=*altura).map(move |a| (posicao as i64, a)))
            .collect()
    };
    tuplas(&vec![max + 1; fileiras * colunas])
        .into_iter()
        .map(|t| {
            t.chunks(colunas)
                .map(|linha| linha.iter().map(|h| *h as i64).collect::<Vec<i64>>())
                .collect::<Vec<_>>()
        })
        .filter(|mapa| {
            let c = cubos_do_mapa(mapa);
            projecao_de_frente(&c) == vista(frente) && projecao_de_lado(&c) == vista(lado)
        })
        .collect()
}

/// Os totais de cubos possíveis para as vistas dadas.
fn com_vistas(
    fileiras: usize,
    colunas: usize,
    max: usize,
    frente: &[i64],
    lado: &[i64],
) -> BTreeSet<usize> {
    mapas_com_vistas(fileiras, colunas, max, frente, lado)
        .iter()
        .map(|mapa| cubos_do_mapa(mapa).len())
        .collect()
}

/// Os prédios escondidos olhando pelo lado direito: um prédio (coluna, fileira) está escondido se **cada** cubo dele tem,
/// na mesma fileira e no mesmo andar, um cubo mais à direita. Força bruta nos cubos.
fn escondidos(alturas: &[&[i64]]) -> usize {
    let c = cubos(alturas);
    alturas
        .iter()
        .enumerate()
        .flat_map(|(fileira, linha)| {
            (0..linha.len()).map(move |coluna| (coluna as i64, fileira as i64))
        })
        .filter(|&(coluna, fileira)| {
            let andares: Vec<i64> = c
                .iter()
                .filter(|&&(x, y, _)| (x, y) == (coluna, fileira))
                .map(|&(_, _, a)| a)
                .collect();
            !andares.is_empty()
                && andares.iter().all(|&a| {
                    c.iter()
                        .any(|&(x, y, z)| y == fileira && z == a && x > coluna)
                })
        })
        .count()
}

/// Os cubinhos de um cubo de `n` por `n` por `n` sem nenhuma coordenada na borda (0 ou `n − 1`): os que não têm tinta.
fn sem_tinta(n: i64) -> usize {
    bloco(n, n, n)
        .iter()
        .filter(|&&(x, y, z)| [x, y, z - 1].iter().all(|v| (1..n - 1).contains(v)))
        .count()
}

// ---------------------------------------------------------------------------------------------------------------
// Os dados do enunciado
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: 3 por 3, de trás para a frente.
const ANCORA: &[&[i64]] = &[&[3, 2, 1], &[2, 2, 1], &[1, 1, 0]];
/// A escada: quatro degraus de alturas 1, 2, 3 e 4, com 2 cubos de fundo.
const ESCADA: &[&[i64]] = &[&[1, 2, 3, 4], &[1, 2, 3, 4]];
/// A exploração: 2 fileiras de 3 casas, atrás 4, 3 e 1, na frente 2, 0 e 1.
const EXPLORACAO: &[&[i64]] = &[&[4, 3, 1], &[2, 0, 1]];
/// O bloco de 2 por 3 por 4 (colunas, fileiras, andares) de `ex-faltam`.
const BLOCO_DA_EXPLORACAO: (i64, i64, i64) = (3, 2, 4);
const V_PADRAO: &[&[i64]] = &[&[5, 3], &[2, 6]];
/// `v-piramide`: uma camada de 3 por 3, uma de 2 por 2 e um cubo.
const PIRAMIDE: [i64; 3] = [3, 2, 1];
/// `v-vistas-nao-bastam`: tabuleiro de 2 por 2, vistas de frente e de lado com duas colunas de altura 2.
const VISTAS_2X2: (usize, usize, usize, [i64; 2], [i64; 2]) = (2, 2, 2, [2, 2], [2, 2]);
/// `v-cheio`: 3 fileiras de 4 casas, todas as pilhas com 2.
const CHEIO: (usize, usize, i64) = (3, 4, 2);
/// `v-altura`: 2 fileiras de 3 casas, todas as pilhas iguais, 24 cubos.
const ALTURA_IGUAL: (usize, usize, usize) = (2, 3, 24);
/// `sv-bloco`: um bloco de 3 por 3 por 3 de que tiraram 4 cubos.
const BLOCO_TIRADO: (i64, usize) = (3, 4);
const S_COLUNAS: &[&[i64]] = &[&[1, 4, 2], &[3, 0, 5]];
const S_ANDARES: &[&[i64]] = &[&[4, 2, 5, 1]];
const S_VISTA: &[&[i64]] = &[&[1, 4], &[3, 2]];
/// `p-tres-vistas`: 2 fileiras de 3 casas, todas ocupadas; de frente 2, 3 e 1; de lado 1 (frente) e 3 (trás).
const TRES_VISTAS: (usize, usize, usize, [i64; 3], [i64; 2]) = (2, 3, 3, [2, 3, 1], [3, 1]);
const MAQUETE: &[&[i64]] = &[&[2, 7, 3, 1], &[4, 1, 8, 2], &[3, 8, 2, 6]];
const LADO_DO_CUBO: i64 = 5;

/// O método da vista: em cada coluna, a pilha mais alta, somadas.
fn vista_pelas_maiores(alturas: &[&[i64]]) -> i64 {
    (0..alturas[0].len())
        .map(|k| {
            alturas
                .iter()
                .map(|linha| linha[k])
                .max()
                .expect("fileiras")
        })
        .sum()
}

/// O método do andar `k`: as pilhas de altura `k` ou mais, uma por cubo daquele andar.
fn pilhas_que_chegam(alturas: &[&[i64]], k: i64) -> i64 {
    alturas
        .iter()
        .flat_map(|linha| linha.iter())
        .filter(|h| **h >= k)
        .count() as i64
}

fn total(alturas: &[&[i64]]) -> i64 {
    cubos(alturas).len() as i64
}

/// O mapa de `p-tres-vistas`: o único com todas as casas ocupadas e as vistas dadas.
fn mapa_das_tres_vistas() -> Vec<Vec<i64>> {
    let (fileiras, colunas, max, frente, lado) = TRES_VISTAS;
    let achados: Vec<Vec<Vec<i64>>> = mapas_com_vistas(fileiras, colunas, max, &frente, &lado)
        .into_iter()
        .filter(|mapa| mapa.iter().flatten().all(|h| *h >= 1))
        .collect();
    so_um(achados)
}

/// O valor de cada erro que parte de um mapa de alturas, refeito da regra do erro (nunca digitado).
fn valor_do_erro(erro: &str, alturas: &[&[i64]]) -> i64 {
    let c = cubos(alturas);
    match erro {
        // Um cubo por casa ocupada: só o que se vê de cima.
        ESQUECE_ESCONDIDOS => de_cima(&c) as i64,
        // A vista de frente no lugar do total.
        VISTA_E_TOTAL => vista_de_frente(&c) as i64,
        // Na vista, a soma dos cubos de cada coluna no lugar da pilha mais alta.
        SOMA_A_COLUNA => {
            let colunas: BTreeSet<i64> = c.iter().map(|&(coluna, _, _)| coluna).collect();
            colunas
                .iter()
                .map(|k| c.iter().filter(|&&(coluna, _, _)| coluna == *k).count() as i64)
                .sum()
        }
        outro => panic!("`{outro}` não parte de um mapa de alturas"),
    }
}

/// Um caso numérico sobre um mapa de alturas: o gabarito é o número de cubos, e o método, a soma das alturas.
fn caso_do_total(alturas: &[&[i64]], erros: &[&'static str]) -> Caso<Especifico> {
    Num {
        valor: total(alturas),
        metodo: alturas.iter().flat_map(|linha| linha.iter()).sum(),
        erros: erros
            .iter()
            .map(|e| (*e, valor_do_erro(e, alturas)))
            .collect(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: as múltiplas escolhas de afirmação sobre vistas e de fórmula.
enum Especifico {
    /// `v-vistas-nao-bastam`: o que se pode dizer do total conhecendo as duas vistas.
    Vistas,
    /// `v-regra`: o total de uma pilha que cabe num bloco de L por C por H e a que faltam F cubos.
    Regra,
}
use Especifico::{Regra, Vistas};

/// `v-vistas-nao-bastam`, na ordem do JSON: (texto, o que a alternativa afirma, erro): os totais possíveis que ela diz,
/// do menor ao maior (`Sim: 8` diz só o 8).
const AFIRMACOES: [(&str, (usize, usize), Option<&str>); 5] = [
    ("Sim: 8 cubos", (8, 8), Some(VISTAS_DECIDEM)),
    ("Não: pode ter de 4 a 8 cubos", (4, 8), None),
    ("Sim: 6 cubos", (6, 6), None),
    ("Sim: 4 cubos", (4, 4), Some(VISTAS_DECIDEM)),
    ("Não: pode ter de 2 a 4 cubos", (2, 4), None),
];

/// A fórmula de uma alternativa de `v-regra`: o valor dela, dados L, C, H e F.
type FormulaDoBloco = fn(i64, i64, i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDoBloco, Option<&str>); 5] = [
    ("L × C × H + F", |l, c, h, f| l * c * h + f, None),
    ("L × C × H − F", |l, c, h, f| l * c * h - f, None),
    ("L × C − F", |l, c, _, f| l * c - f, None),
    ("L × C × H", |l, c, h, _| l * c * h, None),
    ("(L + C) × H − F", |l, c, h, f| (l + c) * h - f, None),
];

fn casos() -> Vec<Linha<Especifico>> {
    let ancora = cubos(ANCORA);
    let (colunas_b, fileiras_b, andares_b) = BLOCO_DA_EXPLORACAO;
    let exploracao = cubos(EXPLORACAO);
    let (fileiras_c, colunas_c, altura_c) = CHEIO;
    let (fileiras_a, colunas_a, total_a) = ALTURA_IGUAL;
    let (lado_do_bloco, tirados) = BLOCO_TIRADO;
    let mapa_tres_vistas = mapa_das_tres_vistas();
    let tres_vistas: Vec<&[i64]> = mapa_tres_vistas.iter().map(Vec::as_slice).collect();
    vec![
        // Revisão: as peças da exposição, cada uma com um segundo caminho tirado da âncora.
        (
            "r-3-mais-2-mais-1",
            vec!["3 + 2 + 1"],
            Caso::Conta {
                valor: 3 + 2 + 1,
                metodo: ancora.iter().filter(|c| c.1 == 0).count() as i64,
            },
        ),
        (
            "r-2-mais-2-mais-1",
            vec!["2 + 2 + 1"],
            Caso::Conta {
                valor: 2 + 2 + 1,
                metodo: ancora.iter().filter(|c| c.1 == 1).count() as i64,
            },
        ),
        (
            "r-3-vezes-3-vezes-3",
            vec!["3 × 3 × 3"],
            Caso::Conta {
                valor: 3 * 3 * 3,
                metodo: bloco(3, 3, 3).len() as i64,
            },
        ),
        // Exploração: 2 fileiras de 3 casas.
        (
            "ex-total",
            vec![
                "2 fileiras de 3 casas",
                "4, 3 e 1",
                "2, 0 e 1",
                "Quantos cubos há",
            ],
            caso_do_total(EXPLORACAO, &[ESQUECE_ESCONDIDOS, VISTA_E_TOTAL]),
        ),
        (
            "ex-acima-do-primeiro",
            vec!["4, 3 e 1", "2, 0 e 1", "acima do primeiro andar"],
            Num {
                valor: exploracao.iter().filter(|c| c.2 >= 2).count() as i64,
                // O método: as pilhas que chegam ao 2º, ao 3º e ao 4º andar.
                metodo: (2..=4).map(|k| pilhas_que_chegam(EXPLORACAO, k)).sum(),
                erros: vec![],
            },
        ),
        (
            "ex-faltam",
            vec!["4, 3 e 1", "2, 0 e 1", "bloco de 2 por 3 por 4"],
            Num {
                valor: faltam(&exploracao, colunas_b, fileiras_b, andares_b) as i64,
                metodo: colunas_b * fileiras_b * andares_b - total(EXPLORACAO),
                // Responder o total, e não o que falta.
                erros: vec![(FALTA_E_TOTAL, exploracao.len() as i64)],
            },
        ),
        (
            "ex-vista-de-frente",
            vec!["4, 3 e 1", "2, 0 e 1", "vista de frente"],
            Num {
                valor: vista_de_frente(&exploracao) as i64,
                // O método: em cada coluna, a pilha mais alta.
                metodo: vista_pelas_maiores(EXPLORACAO),
                erros: vec![(SOMA_A_COLUNA, valor_do_erro(SOMA_A_COLUNA, EXPLORACAO))],
            },
        ),
        // Variação.
        (
            "v-padrao",
            vec!["2 fileiras de 2 casas", "5 e 3", "2 e 6"],
            caso_do_total(V_PADRAO, &[ESQUECE_ESCONDIDOS]),
        ),
        (
            "v-piramide",
            vec!["3 por 3", "2 por 2", "mais um cubo"],
            Num {
                valor: por_andares(&PIRAMIDE).len() as i64,
                // O método: um quadrado por andar, 9 + 4 + 1.
                metodo: PIRAMIDE.iter().map(|l| l * l).sum(),
                // Só as casas do chão: um cubo por casa ocupada.
                erros: vec![(ESQUECE_ESCONDIDOS, de_cima(&por_andares(&PIRAMIDE)) as i64)],
            },
        ),
        (
            "v-vistas-nao-bastam",
            vec![
                "2 por 2",
                "duas colunas de altura 2",
                "duas fileiras de altura 2",
            ],
            Proprio(Vistas),
        ),
        (
            "v-cheio",
            vec!["3 fileiras de 4 casas", "2 cubos"],
            Num {
                valor: cubos_do_mapa(&vec![vec![altura_c; colunas_c]; fileiras_c]).len() as i64,
                metodo: fileiras_c as i64 * colunas_c as i64 * altura_c,
                erros: vec![],
            },
        ),
        (
            "v-altura",
            vec!["2 fileiras de 3 casas", "24 cubos"],
            Num {
                valor: so_um(
                    (1..=total_a as i64)
                        .filter(|h| {
                            cubos_do_mapa(&vec![vec![*h; colunas_a]; fileiras_a]).len() == total_a
                        })
                        .collect(),
                ),
                metodo: total_a as i64 / (fileiras_a * colunas_a) as i64,
                erros: vec![],
            },
        ),
        ("v-regra", vec!["L por C por H", "F cubos"], Proprio(Regra)),
        // Síntese.
        (
            "sv-bloco",
            vec!["3 por 3 por 3", "4 cubos"],
            Num {
                valor: {
                    let b = bloco(lado_do_bloco, lado_do_bloco, lado_do_bloco);
                    // Tira `tirados` cubos de cima: os de maior andar.
                    let tirar: BTreeSet<Cubo> = b.iter().rev().take(tirados).copied().collect();
                    b.difference(&tirar).count() as i64
                },
                metodo: lado_do_bloco.pow(3) - tirados as i64,
                // Responder os que foram tirados, e não os que sobraram.
                erros: vec![(FALTA_E_TOTAL, tirados as i64)],
            },
        ),
        // Saída.
        (
            "s-colunas",
            vec!["2 fileiras de 3 casas", "1, 4 e 2", "3, 0 e 5"],
            caso_do_total(S_COLUNAS, &[ESQUECE_ESCONDIDOS, VISTA_E_TOTAL]),
        ),
        (
            "s-andares",
            vec!["4, 2, 5 e 1", "segundo andar"],
            Num {
                valor: camada(&cubos(S_ANDARES), 2) as i64,
                metodo: pilhas_que_chegam(S_ANDARES, 2),
                erros: vec![],
            },
        ),
        (
            "s-vista",
            vec!["2 fileiras de 2 casas", "1 e 4", "3 e 2", "vista de frente"],
            Num {
                valor: vista_de_frente(&cubos(S_VISTA)) as i64,
                metodo: vista_pelas_maiores(S_VISTA),
                erros: vec![(SOMA_A_COLUNA, valor_do_erro(SOMA_A_COLUNA, S_VISTA))],
            },
        ),
        // Prática.
        (
            "p-tres-vistas",
            vec!["2 fileiras de 3 casas", "2, 3 e 1", "altura 1", "altura 3"],
            Num {
                valor: total(&tres_vistas),
                // O método: a fileira da frente toda com 1, a de trás com as alturas da vista de frente.
                metodo: {
                    let (_, colunas, _, frente, lado) = TRES_VISTAS;
                    colunas as i64 * lado[1] + frente.iter().sum::<i64>()
                },
                erros: vec![(
                    ESQUECE_ESCONDIDOS,
                    valor_do_erro(ESQUECE_ESCONDIDOS, &tres_vistas),
                )],
            },
        ),
        (
            "p-maquete",
            vec![
                "3 fileiras de 4 prédios",
                "2, 7, 3 e 1",
                "4, 1, 8 e 2",
                "3, 8, 2 e 6",
            ],
            Num {
                valor: escondidos(MAQUETE) as i64,
                // O método: um prédio some se algum à direita é tão alto quanto ele ou mais.
                metodo: MAQUETE
                    .iter()
                    .map(|linha| {
                        (0..linha.len())
                            .filter(|&k| linha[k + 1..].iter().any(|h| *h >= linha[k]))
                            .count() as i64
                    })
                    .sum(),
                erros: vec![],
            },
        ),
        (
            "p-sem-tinta",
            vec!["5 por 5 por 5"],
            Num {
                valor: sem_tinta(LADO_DO_CUBO) as i64,
                metodo: (LADO_DO_CUBO - 2).pow(3),
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Vistas => erros_da_tabela(&AFIRMACOES),
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

/// Os totais possíveis de `v-vistas-nao-bastam`, pela varredura de todos os mapas.
fn totais_das_vistas() -> BTreeSet<usize> {
    let (fileiras, colunas, max, frente, lado) = VISTAS_2X2;
    com_vistas(fileiras, colunas, max, &frente, &lado)
}

fn confere_vistas(p: &Pergunta) {
    let totais = totais_das_vistas();
    let (fileiras, colunas, max, ..) = VISTAS_2X2;
    // O método: o menor total tem uma pilha alta por coluna e por fileira; o maior, todas as pilhas na altura da vista.
    let (menor, maior) = (fileiras.max(colunas) * max, fileiras * colunas * max);
    assert_eq!(totais, (menor..=maior).collect::<BTreeSet<_>>());
    // Só a alternativa que diz exatamente os totais possíveis é a correta.
    confere_formulas(p, &AFIRMACOES, |&(de, ate)| {
        totais == (de..=ate).collect::<BTreeSet<_>>()
    });
    // Os erros `e-vistas-decidem` dizem um total só, que aparece entre os possíveis (a vista serve a essa pilha).
    for (texto, (de, ate), erro) in AFIRMACOES {
        if erro == Some(VISTAS_DECIDEM) {
            assert_eq!(de, ate, "`{texto}` diz um total só");
            assert!(totais.contains(&de), "`{texto}` é um total possível");
        }
    }
}

fn confere_regra(p: &Pergunta) {
    // Toda pilha de 2 por 2, 2 por 3 e 3 por 2 casas (L fileiras, C colunas) com alturas de 0 a 3, em todo bloco de
    // altura `h` que a contém.
    let mut pilhas: Vec<(i64, i64, i64, i64, i64)> = Vec::new();
    for (l, c) in [(2, 2), (2, 3), (3, 2)] {
        for t in tuplas(&vec![4; l * c]) {
            let mapa: Vec<Vec<i64>> = t
                .chunks(c)
                .map(|linha| linha.iter().map(|h| *h as i64).collect())
                .collect();
            let cubos_da_pilha = cubos_do_mapa(&mapa);
            let mais_alta = mapa.iter().flatten().copied().max().expect("casas");
            for h in mais_alta.max(1)..=3 {
                let faltam = faltam(&cubos_da_pilha, c as i64, l as i64, h) as i64;
                pilhas.push((l as i64, c as i64, h, faltam, cubos_da_pilha.len() as i64));
            }
        }
    }
    confere_formulas(p, &REGRA, |formula| {
        pilhas
            .iter()
            .all(|(l, c, h, f, total)| formula(*l, *c, *h, *f) == *total)
    });
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Vistas => confere_vistas(p),
        Regra => confere_regra(p),
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let soma = |linha: &[i64]| linha.iter().sum::<i64>();
    let (atras, frente) = (EXPLORACAO[0], EXPLORACAO[1]);
    confere_explicacao(
        aula,
        "ex-total",
        format!(
            "{} + {} + {} = {} na fileira de trás e {} + {} + {} = {} na da frente; {} + {} = {}",
            atras[0],
            atras[1],
            atras[2],
            soma(atras),
            frente[0],
            frente[1],
            frente[2],
            soma(frente),
            soma(atras),
            soma(frente),
            total(EXPLORACAO)
        ),
    );
    let chegam = |k| pilhas_que_chegam(EXPLORACAO, k);
    confere_explicacao(
        aula,
        "ex-acima-do-primeiro",
        format!(
            "no 2º andar chegam {} pilhas, no 3º, {} e no 4º, {}; {} + {} + {} = {}",
            chegam(2),
            chegam(3),
            chegam(4),
            chegam(2),
            chegam(3),
            chegam(4),
            chegam(2) + chegam(3) + chegam(4)
        ),
    );
    let (colunas, fileiras, andares) = BLOCO_DA_EXPLORACAO;
    confere_explicacao(
        aula,
        "ex-faltam",
        format!(
            "{fileiras} × {colunas} × {andares} = {} cubos, e como há {}, faltam {} − {} = {}",
            fileiras * colunas * andares,
            total(EXPLORACAO),
            fileiras * colunas * andares,
            total(EXPLORACAO),
            faltam(&cubos(EXPLORACAO), colunas, fileiras, andares)
        ),
    );
    confere_explicacao(
        aula,
        "ex-vista-de-frente",
        format!(
            "{} + {} + {} = {}",
            atras[0],
            atras[1],
            atras[2],
            vista_de_frente(&cubos(EXPLORACAO))
        ),
    );
    let (a, b) = (V_PADRAO[0], V_PADRAO[1]);
    confere_explicacao(
        aula,
        "v-padrao",
        format!(
            "{} + {} = {} atrás e {} + {} = {} na frente; {} + {} = {}",
            a[0],
            a[1],
            soma(a),
            b[0],
            b[1],
            soma(b),
            soma(a),
            soma(b),
            total(V_PADRAO)
        ),
    );
    let andares_da_piramide: Vec<i64> = PIRAMIDE.iter().map(|l| l * l).collect();
    confere_explicacao(
        aula,
        "v-piramide",
        format!(
            "{} × {} = {} no 1º andar, {} × {} = {} no 2º e 1 no 3º; {} + {} + {} = {}",
            PIRAMIDE[0],
            PIRAMIDE[0],
            andares_da_piramide[0],
            PIRAMIDE[1],
            PIRAMIDE[1],
            andares_da_piramide[1],
            andares_da_piramide[0],
            andares_da_piramide[1],
            andares_da_piramide[2],
            por_andares(&PIRAMIDE).len()
        ),
    );
    let (fileiras_c, colunas_c, altura_c) = CHEIO;
    confere_explicacao(
        aula,
        "v-cheio",
        format!(
            "são {fileiras_c} × {colunas_c} = {} pilhas de {altura_c} cubos, e {} × {altura_c} = {}",
            fileiras_c * colunas_c,
            fileiras_c * colunas_c,
            cubos_do_mapa(&vec![vec![altura_c; colunas_c]; fileiras_c]).len()
        ),
    );
    let (fileiras_a, colunas_a, total_a) = ALTURA_IGUAL;
    confere_explicacao(
        aula,
        "v-altura",
        format!(
            "são {fileiras_a} × {colunas_a} = {} pilhas iguais, e {total_a} ÷ {} = {}",
            fileiras_a * colunas_a,
            fileiras_a * colunas_a,
            total_a / (fileiras_a * colunas_a)
        ),
    );
    let (lado, tirados) = BLOCO_TIRADO;
    confere_explicacao(
        aula,
        "sv-bloco",
        format!(
            "{lado} × {lado} × {lado} = {} cubos, e {} − {tirados} = {}",
            lado.pow(3),
            lado.pow(3),
            lado.pow(3) - tirados as i64
        ),
    );
    let (atras, frente) = (S_COLUNAS[0], S_COLUNAS[1]);
    confere_explicacao(
        aula,
        "s-colunas",
        format!(
            "{} + {} + {} = {} atrás e {} + {} + {} = {} na frente; {} + {} = {}",
            atras[0],
            atras[1],
            atras[2],
            soma(atras),
            frente[0],
            frente[1],
            frente[2],
            soma(frente),
            soma(atras),
            soma(frente),
            total(S_COLUNAS)
        ),
    );
    let vista = vista_de_frente(&cubos(S_VISTA));
    confere_explicacao(
        aula,
        "s-vista",
        format!(
            "{} + {} = {vista}",
            S_VISTA[1][0].max(S_VISTA[0][0]),
            S_VISTA[0][1].max(S_VISTA[1][1])
        ),
    );
    let (_, colunas, _, frente_3, lado_3) = TRES_VISTAS;
    let da_frente = colunas as i64 * lado_3[1];
    let de_tras: i64 = frente_3.iter().sum();
    confere_explicacao(
        aula,
        "p-tres-vistas",
        format!(
            "{da_frente} cubos; atrás ficam {}, {} e {}, {de_tras} cubos; {da_frente} + {de_tras} = {}",
            frente_3[0],
            frente_3[1],
            frente_3[2],
            da_frente + de_tras
        ),
    );
    let escondidos_por_fileira: Vec<usize> =
        MAQUETE.iter().map(|linha| escondidos(&[linha])).collect();
    confere_explicacao(
        aula,
        "p-maquete",
        format!(
            "{} + {} + {} = {}",
            escondidos_por_fileira[0],
            escondidos_por_fileira[1],
            escondidos_por_fileira[2],
            escondidos(MAQUETE)
        ),
    );
    confere_explicacao(
        aula,
        "p-sem-tinta",
        format!(
            "{LADO_DO_CUBO} − 2 = {} cubinhos de lado, e {} × {} × {} = {}",
            LADO_DO_CUBO - 2,
            LADO_DO_CUBO - 2,
            LADO_DO_CUBO - 2,
            LADO_DO_CUBO - 2,
            sem_tinta(LADO_DO_CUBO)
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 13);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let c = cubos(ANCORA);
    let total_da_ancora = c.len();

    // Jeito 1: pilha por pilha. Cada fileira soma as alturas das pilhas, e o número de cubos dela sai do conjunto.
    let por_fileira: Vec<usize> = (0..3)
        .map(|f| c.iter().filter(|&&(_, fileira, _)| fileira == f).count())
        .collect();
    for (linha, cubos_da_fileira) in ANCORA.iter().zip(&por_fileira) {
        assert_eq!(linha.iter().sum::<i64>() as usize, *cubos_da_fileira);
    }
    assert_eq!(por_fileira.iter().sum::<usize>(), total_da_ancora);
    // Jeito 2: andar por andar; o 1º andar tem um cubo em cada casa ocupada.
    let andares: Vec<usize> = (1..=3).map(|k| camada(&c, k)).collect();
    assert_eq!(andares.iter().sum::<usize>(), total_da_ancora);
    assert_eq!(andares[0], de_cima(&c));
    // Jeito 3: o bloco de 3 por 3 por 3 menos o que falta.
    let cheio = bloco(3, 3, 3).len();
    let falta = faltam(&c, 3, 3, 3);
    assert_eq!(cheio - falta, total_da_ancora);
    // A vista de frente: em cada coluna, os andares que aparecem.
    let projecao = projecao_de_frente(&c);
    let por_coluna: Vec<usize> = (0..3)
        .map(|k| projecao.iter().filter(|&&(coluna, _)| coluna == k).count())
        .collect();
    assert_eq!(por_coluna.iter().sum::<usize>(), vista_de_frente(&c));
    // A escada: andar por andar.
    let escada = cubos(ESCADA);
    let da_escada: Vec<usize> = (1..=4).map(|k| camada(&escada, k)).collect();

    let (atras, meio, frente) = (ANCORA[0], ANCORA[1], ANCORA[2]);
    confere_falas(
        &falas,
        &[
            format!(
                "{} + {} + {} = {}",
                atras[0], atras[1], atras[2], por_fileira[0]
            ),
            format!(
                "{} + {} + {} = {}",
                meio[0], meio[1], meio[2], por_fileira[1]
            ),
            format!(
                "{} + {} + {} = {}",
                frente[0], frente[1], frente[2], por_fileira[2]
            ),
            format!(
                "{} + {} + {} = {total_da_ancora}",
                por_fileira[0], por_fileira[1], por_fileira[2]
            ),
            format!("cubos em {} casas: são {} cubos", andares[0], andares[0]),
            format!("{} cubos", andares[1]),
            format!(
                "{} + {} + {} = {total_da_ancora}",
                andares[0], andares[1], andares[2]
            ),
            format!("3 × 3 × 3 = {cheio}"),
            format!("faltam {falta}"),
            format!("{cheio} − {falta} = {total_da_ancora}"),
            format!(
                "as colunas mostram {}, {} e {}",
                por_coluna[0], por_coluna[1], por_coluna[2]
            ),
            format!(
                "{} + {} + {} = {} quadradinhos",
                por_coluna[0],
                por_coluna[1],
                por_coluna[2],
                vista_de_frente(&c)
            ),
            format!(
                "no 1º andar há {} cubos, no 2º, {}, no 3º, {}, e no 4º, {}",
                da_escada[0], da_escada[1], da_escada[2], da_escada[3]
            ),
            format!(
                "{} + {} + {} + {} = {}",
                da_escada[0],
                da_escada[1],
                da_escada[2],
                da_escada[3],
                escada.len()
            ),
        ],
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "trás {} / meio {} / frente {}",
            alturas_do_quadro(atras),
            alturas_do_quadro(meio),
            alturas_do_quadro(frente)
        ),
    );
    confere_quadro(aula, "q-ancora-2", &total_da_ancora.to_string());
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "vista: {} + {} + {} = {}",
            por_coluna[0],
            por_coluna[1],
            por_coluna[2],
            vista_de_frente(&c)
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "escada: {} + {} + {} + {} = {}",
            da_escada[0],
            da_escada[1],
            da_escada[2],
            da_escada[3],
            escada.len()
        ),
    );
    confere_quadro(
        aula,
        "q-colunas",
        &format!(
            "{} + {} + {} = {total_da_ancora}",
            por_fileira[0], por_fileira[1], por_fileira[2]
        ),
    );
    confere_quadro(
        aula,
        "q-camadas",
        &format!(
            "{} + {} + {} = {total_da_ancora}",
            andares[0], andares[1], andares[2]
        ),
    );
    confere_quadro(
        aula,
        "q-bloco",
        &format!("{cheio} − {falta} = {total_da_ancora}"),
    );
    confere_quadro(aula, "q-cuidado", "escondidos contam");
    // As variações: as mesmas vistas dão de 4 a 8 cubos; o bloco cheio de 3 por 4 por 2.
    let totais = totais_das_vistas();
    confere_quadro(
        aula,
        "q-var-vistas",
        &format!(
            "mesmas vistas: de {} a {}",
            totais.first().expect("totais"),
            totais.last().expect("totais")
        ),
    );
    let (fileiras_c, colunas_c, altura_c) = CHEIO;
    confere_quadro(
        aula,
        "q-var-cheio",
        &format!("bloco cheio: {fileiras_c} × {colunas_c} × {altura_c}"),
    );
    confere_quadro(
        aula,
        "q-sint-1",
        "total = soma das alturas = soma dos andares",
    );
    confere_quadro(aula, "q-sint-2", "vista: a mais alta de cada coluna");
}

/// As alturas de uma fileira escritas como no quadro: `3 2 1`.
fn alturas_do_quadro(alturas: &[i64]) -> String {
    unidos(alturas, " ")
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-padrao",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-piramide",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-vistas-nao-bastam",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cheio",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-altura",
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
            ("p-tres-vistas", "ref-obmep-2024-n1-q20"),
            ("p-maquete", "ref-canguru-2026-e-q17"),
            ("p-sem-tinta", "ref-opm-2021-q7"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // OPM 2021 Q7: no cubo de 4 por 4 por 4, os cubinhos com 0, 1, 2 e 3 faces de fora são 8, 24, 24 e 8, e a moldura
    // (com 2 ou 3 faces de fora) tem 12 × 4 − 16 = 32.
    let n = 4;
    let faces_de_fora = |&(x, y, z): &Cubo| {
        [x, y, z - 1]
            .iter()
            .map(|v| usize::from(*v == 0 || *v == n - 1))
            .sum::<usize>()
    };
    let por_faces: Vec<usize> = (0..=3)
        .map(|k| {
            bloco(n, n, n)
                .iter()
                .filter(|c| faces_de_fora(c) == k)
                .count()
        })
        .collect();
    assert_eq!(por_faces, vec![8, 24, 24, 8]);
    assert_eq!(por_faces[2] + por_faces[3], 12 * 4 - 16);
    assert_eq!(por_faces[0], sem_tinta(n));
}
