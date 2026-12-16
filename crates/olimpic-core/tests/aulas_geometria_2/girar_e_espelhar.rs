//! `aulas/girar-e-espelhar.json`: o que acontece com as casas numeradas de um quadriculado na meia-volta, no quarto de
//! volta, no espelho e na dobra. A folha é uma matriz de números (`folha`), e `meia_volta`, `espelho_lados`,
//! `espelho_cima` e `quarto_horario` a transformam casa por casa; `dobrar` empilha as camadas e `maquinas` gira um
//! cartão de 2 por 2. O segundo caminho é o método da aula: a meia-volta troca o K pelo total + 1 − K, o espelho
//! troca só a coluna, o quarto de volta traz uma casa de canto, e a dobra espelha pela linha da dobra.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "girar-e-espelhar";

const ESPELHO: &str = "e-espelho-por-giro";
const SENTIDO: &str = "e-sentido-trocado";
const SEM_MAIS_UM: &str = "e-sem-o-mais-um";
const GIRO_DESFAZ: &str = "e-giro-desfaz";
const UMA_CAMADA: &str = "e-uma-camada";

/// Uma folha quadriculada: cada linha, da de cima para a de baixo, com os números das casas da esquerda para a direita.
type Folha = Vec<Vec<i64>>;

/// A folha de `l` linhas e `c` colunas numerada de 1 a l × c, linha por linha, a partir da de cima.
fn folha(l: usize, c: usize) -> Folha {
    (0..l)
        .map(|i| (0..c).map(|j| (i * c + j + 1) as i64).collect())
        .collect()
}

/// A folha depois de uma meia-volta: a primeira linha vira a última e a primeira coluna vira a última.
fn meia_volta(f: &Folha) -> Folha {
    f.iter()
        .rev()
        .map(|linha| linha.iter().rev().copied().collect())
        .collect()
}

/// O espelho da esquerda para a direita: cada linha é lida ao contrário.
fn espelho_lados(f: &Folha) -> Folha {
    f.iter()
        .map(|linha| linha.iter().rev().copied().collect())
        .collect()
}

/// O espelho de cima para baixo: a ordem das linhas se inverte.
fn espelho_cima(f: &Folha) -> Folha {
    f.iter().rev().cloned().collect()
}

/// Um quarto de volta no sentido dos ponteiros: a linha de cima vira a coluna da direita, de cima para baixo. A folha de
/// `l` linhas e `c` colunas vira uma de `c` linhas e `l` colunas.
fn quarto_horario(f: &Folha) -> Folha {
    let (l, c) = (f.len(), f[0].len());
    let mut nova = vec![vec![0; l]; c];
    for (i, linha) in f.iter().enumerate() {
        for (j, x) in linha.iter().enumerate() {
            nova[j][l - 1 - i] = *x;
        }
    }
    nova
}

/// Um quarto de volta no sentido contrário: três quartos no sentido dos ponteiros.
fn quarto_anti(f: &Folha) -> Folha {
    quarto_horario(&quarto_horario(&quarto_horario(f)))
}

/// A casa (linha, coluna), contando de 0, em que está o número `x`.
fn onde_fica(f: &Folha, x: i64) -> (usize, usize) {
    f.iter()
        .enumerate()
        .find_map(|(i, linha)| linha.iter().position(|y| *y == x).map(|j| (i, j)))
        .expect("o número está na folha")
}

/// Que número ficou na casa onde estava `x`.
fn no_lugar(antes: &Folha, depois: &Folha, x: i64) -> i64 {
    let (i, j) = onde_fica(antes, x);
    depois[i][j]
}

/// A folha de `l` por `c` e a meia-volta dela.
fn par_da_meia_volta(l: usize, c: usize) -> (Folha, Folha) {
    let f = folha(l, c);
    let depois = meia_volta(&f);
    (f, depois)
}

/// O número que fica no lugar de `k` na meia-volta da folha de `l` por `c`.
fn depois_da_meia_volta(l: usize, c: usize, k: i64) -> i64 {
    let (f, depois) = par_da_meia_volta(l, c);
    no_lugar(&f, &depois, k)
}

/// Os erros de uma pergunta de meia-volta com o número `k` numa folha de `l` por `c`: o total menos `k` (sem o mais 1) e
/// o espelho da esquerda para a direita no lugar da meia-volta.
fn erros_da_meia_volta(l: usize, c: usize, k: i64) -> Erros {
    let f = folha(l, c);
    vec![
        (SEM_MAIS_UM, (l * c) as i64 - k),
        (ESPELHO, no_lugar(&f, &espelho_lados(&f), k)),
    ]
}

/// A classe da casa de `x`: 0 é a primeira linha (ou coluna), 1 a última e 2 uma do meio. (linha, coluna).
fn lugar(f: &Folha, x: i64) -> (u8, u8) {
    let (i, j) = onde_fica(f, x);
    let classe = |k: usize, n: usize| match k {
        0 => 0,
        k if k == n - 1 => 1,
        _ => 2,
    };
    (classe(i, f.len()), classe(j, f[0].len()))
}

// ---------------------------------------------------------------------------------------------------------------
// Máquinas e dobras
// ---------------------------------------------------------------------------------------------------------------

/// As casas com ponto no cartão de 2 por 2 depois de passar pelas máquinas de `sequencia`: `C` carimba um ponto no canto
/// de cima, à esquerda, e `G` gira o cartão um quarto de volta (no sentido dos ponteiros se `horario`).
fn maquinas(sequencia: &str, horario: bool) -> BTreeSet<(usize, usize)> {
    let mut cartao: Folha = vec![vec![0; 2]; 2];
    for maquina in sequencia.chars() {
        match maquina {
            'C' => cartao[0][0] = 1,
            'G' => {
                cartao = if horario {
                    quarto_horario(&cartao)
                } else {
                    quarto_anti(&cartao)
                }
            }
            outra => panic!("máquina desconhecida: {outra}"),
        }
    }
    (0..2)
        .flat_map(|i| (0..2).map(move |j| (i, j)))
        .filter(|(i, j)| cartao[*i][*j] == 1)
        .collect()
}

/// As casas marcadas de um cartão de 2 por 2.
type Casas = Vec<(usize, usize)>;

/// Só para a conferência de originalidade (Canguru 2023 Q22, nunca na aula): o cartão de 2 por 2 com a marca no canto
/// de baixo, à esquerda; `R` gira um quarto de volta no sentido dos ponteiros e `S` carimba o trevo, que fica de pé
/// (representado por uma casa marcada no canto de baixo, à esquerda, e gira junto com o cartão). Devolve as casas da
/// marca e, se houve carimbo, as do trevo.
fn maquinas_oficiais(sequencia: &str) -> (Casas, Option<Casas>) {
    let mut marca: Folha = vec![vec![0, 0], vec![1, 0]];
    let mut trevo: Option<Folha> = None;
    for maquina in sequencia.chars() {
        match maquina {
            'R' => {
                marca = quarto_horario(&marca);
                trevo = trevo.map(|t| quarto_horario(&t));
            }
            'S' => trevo = Some(vec![vec![0, 0], vec![1, 0]]),
            outra => panic!("máquina desconhecida: {outra}"),
        }
    }
    let casas = |f: &Folha| {
        (0..2)
            .flat_map(|i| (0..2).map(move |j| (i, j)))
            .filter(|(i, j)| f[*i][*j] == 1)
            .collect::<Vec<_>>()
    };
    (casas(&marca), trevo.as_ref().map(casas))
}

/// Os cantos da direita do cartão (cima e baixo).
fn cantos_da_direita() -> BTreeSet<(usize, usize)> {
    BTreeSet::from([(0, 1), (1, 1)])
}

/// Uma dobra ao meio.
#[derive(Clone, Copy)]
enum Dobra {
    /// A metade da direita vem sobre a da esquerda.
    DireitaSobreEsquerda,
    /// A metade de baixo vem sobre a de cima.
    BaixoSobreCima,
}

/// Dobra a folha de `l` por `c` pelas `dobras` e devolve, em ordem, os números das casas que o furo atravessa na casa
/// `furo` da folha dobrada (contando de 0 a partir do canto de cima, à esquerda). Simula as camadas: cada casa do lado
/// que dobra vai, com as camadas que já carrega, para a casa espelhada pela linha da dobra.
fn dobrar(l: usize, c: usize, dobras: &[Dobra], furo: (usize, usize)) -> Vec<i64> {
    let f = folha(l, c);
    let mut camadas: BTreeMap<(usize, usize), Vec<i64>> = (0..l)
        .flat_map(|i| (0..c).map(move |j| (i, j)))
        .map(|(i, j)| ((i, j), vec![f[i][j]]))
        .collect();
    let (mut linhas, mut colunas) = (l, c);
    for dobra in dobras {
        match dobra {
            Dobra::DireitaSobreEsquerda => {
                let meio = colunas / 2;
                for j in meio..colunas {
                    for i in 0..linhas {
                        let pilha = camadas.remove(&(i, j)).expect("casa dobrada");
                        camadas
                            .entry((i, colunas - 1 - j))
                            .or_default()
                            .extend(pilha);
                    }
                }
                colunas = meio;
            }
            Dobra::BaixoSobreCima => {
                let meio = linhas / 2;
                for i in meio..linhas {
                    for j in 0..colunas {
                        let pilha = camadas.remove(&(i, j)).expect("casa dobrada");
                        camadas
                            .entry((linhas - 1 - i, j))
                            .or_default()
                            .extend(pilha);
                    }
                }
                linhas = meio;
            }
        }
    }
    let mut furados = camadas.remove(&furo).expect("o furo está na folha dobrada");
    furados.sort_unstable();
    furados
}

/// O método da aula: a casa `base` e os espelhos dela pela linha de cada dobra, na folha de `l` por `c` (a coluna
/// espelhada é `c − 1 − j` e a linha, `l − 1 − i`), os números dessas casas, em ordem.
fn pelos_espelhos(l: usize, c: usize, dobras: &[Dobra], base: (usize, usize)) -> Vec<i64> {
    let f = folha(l, c);
    let mut casas = BTreeSet::from([base]);
    for dobra in dobras {
        let espelhadas: Vec<(usize, usize)> = casas
            .iter()
            .map(|(i, j)| match dobra {
                Dobra::DireitaSobreEsquerda => (*i, c - 1 - j),
                Dobra::BaixoSobreCima => (l - 1 - i, *j),
            })
            .collect();
        casas.extend(espelhadas);
    }
    let mut numeros: Vec<i64> = casas.iter().map(|(i, j)| f[*i][*j]).collect();
    numeros.sort_unstable();
    numeros
}

/// As dobras de `p-dobra`, e a casa furada (a de cima, junto da primeira dobra, na folha de 2 linhas e 3 colunas).
const DOBRAS: [Dobra; 2] = [Dobra::DireitaSobreEsquerda, Dobra::BaixoSobreCima];
const FURO: (usize, usize) = (0, 2);

// ---------------------------------------------------------------------------------------------------------------
// As alternativas de texto
// ---------------------------------------------------------------------------------------------------------------

/// `v-dois-quartos`, na ordem do JSON: (texto, a classe da casa, erro).
const DOIS_QUARTOS: [(&str, (u8, u8), Option<&str>); 5] = [
    ("No canto de cima, à esquerda", (0, 0), Some(GIRO_DESFAZ)),
    ("No canto de cima, à direita", (0, 1), None),
    ("No canto de baixo, à direita", (1, 1), None),
    ("No canto de baixo, à esquerda", (1, 0), None),
    ("No meio da folha", (2, 2), None),
];

/// `v-regra`: o número que fica no lugar de K numa folha de L por C, em função de L, C e K.
type ContaLCK = fn(f64, f64, f64) -> f64;
/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, ContaLCK, Option<&str>); 5] = [
    ("L × C − K", |l, c, k| l * c - k, Some(SEM_MAIS_UM)),
    ("C + 1 − K", |_, c, k| c + 1.0 - k, None),
    ("L × C + 1 − K", |l, c, k| l * c + 1.0 - k, None),
    ("K + L × C ÷ 2", |l, c, k| k + l * c / 2.0, None),
    ("L + C − K", |l, c, k| l + c - k, None),
];

/// `p-painel`, na ordem do JSON: (texto, os números apertados, erro).
const PAINEL: [(&str, [i64; 3], Option<&str>); 5] = [
    ("3, 6 e 10", [3, 6, 10], Some(ESPELHO)),
    ("10, 5 e 1", [10, 5, 1], Some(SEM_MAIS_UM)),
    ("11, 6 e 2", [11, 6, 2], None),
    ("10, 7 e 3", [10, 7, 3], None),
    ("2, 7 e 11", [2, 7, 11], None),
];
/// Os lugares do `p-painel` onde a Rita aperta: onde costumam ficar o 2, o 7 e o 11.
const APERTADOS: [i64; 3] = [2, 7, 11];

/// `p-maquinas`, na ordem do JSON: (texto, a sequência de máquinas, erro).
const MAQUINAS: [(&str, &str, Option<&str>); 5] = [
    ("G, C, G, C", "GCGC", None),
    ("C, G, C, G, G", "CGCGG", Some(SENTIDO)),
    ("C, G, C, G", "CGCG", None),
    ("C, C, G, G", "CCGG", None),
    ("C, G, G, C", "CGGC", None),
];

/// Os casos que só esta aula tem.
enum Especifico {
    /// `v-dois-quartos`: onde fica o 1 depois de dois quartos de volta.
    DoisQuartos,
    /// `v-regra`: o número que fica no lugar de K na meia-volta.
    Regra,
    /// `p-painel`: três botões de um painel girado meia-volta.
    Painel,
    /// `p-maquinas`: a sequência de máquinas que deixa pontos só nos cantos da direita.
    Maquinas,
}
use Especifico::{DoisQuartos, Maquinas, Painel, Regra};

fn casos() -> Vec<Linha<Especifico>> {
    let f3 = folha(3, 3);
    let f4 = folha(4, 4);
    let f5 = folha(5, 5);
    let (_, mv4) = par_da_meia_volta(4, 4);
    let mv5 = meia_volta(&f5);
    let (_, mv3) = par_da_meia_volta(3, 3);
    // O total de casas da folha com o 21 no lugar do 4 depois da meia-volta, entre as folhas de até 60 casas.
    let totais: BTreeSet<i64> = (1..=60_usize)
        .flat_map(|l| (1..=60_usize).map(move |c| (l, c)))
        .filter(|(l, c)| (4..=60).contains(&(l * c)) && depois_da_meia_volta(*l, *c, 4) == 21)
        .map(|(l, c)| (l * c) as i64)
        .collect();
    let (i4, j4) = onde_fica(&f5, 4);
    let (i5, j5) = onde_fica(&f4, 5);
    let dobrados = |dobras: &[Dobra]| dobrar(4, 6, dobras, FURO).iter().sum::<i64>();
    vec![
        // Revisão: as peças da exposição.
        (
            "r-4-vezes-4",
            vec!["4 × 4"],
            Conta {
                valor: f4.iter().map(|l| l.len() as i64).sum(),
                metodo: 4 * 4,
            },
        ),
        (
            "r-16-mais-1",
            vec!["16 + 1"],
            Conta {
                // O 1 troca com o 16 na meia-volta: o par soma 16 + 1.
                valor: 1 + no_lugar(&f4, &mv4, 1),
                metodo: 16 + 1,
            },
        ),
        (
            "r-9-mais-1",
            vec!["9 + 1"],
            Conta {
                valor: 1 + no_lugar(&f3, &mv3, 1),
                metodo: 9 + 1,
            },
        ),
        // Exploração: a folha de 5 por 5.
        (
            "ex-sete",
            vec!["5 por 5", "1 a 25", "meia-volta", "o 7"],
            Num {
                valor: no_lugar(&f5, &mv5, 7),
                metodo: (5 * 5 + 1) - 7,
                erros: erros_da_meia_volta(5, 5, 7),
            },
        ),
        (
            "ex-quatro",
            vec!["o 4", "primeira linha", "quarta coluna"],
            Num {
                valor: no_lugar(&f5, &mv5, 4),
                // A casa do 4 troca com a da linha e da coluna opostas.
                metodo: f5[5 - 1 - i4][5 - 1 - j4],
                erros: erros_da_meia_volta(5, 5, 4),
            },
        ),
        (
            "ex-quarto",
            vec![
                "linha por linha, você dá um quarto de volta",
                "sentido dos ponteiros",
                "canto de cima, à esquerda",
            ],
            Num {
                valor: quarto_horario(&f5)[0][0],
                // Vem do canto de baixo, à esquerda.
                metodo: f5[4][0],
                erros: vec![(SENTIDO, quarto_anti(&f5)[0][0])],
            },
        ),
        (
            "ex-inverso",
            vec!["5 por 5", "o 3", "Que número estava nessa casa antes"],
            Num {
                // A casa onde o 3 ficou depois da meia-volta: quem estava nela antes.
                valor: {
                    let (i, j) = onde_fica(&mv5, 3);
                    f5[i][j]
                },
                metodo: (5 * 5 + 1) - 3,
                erros: vec![(SEM_MAIS_UM, 5 * 5 - 3)],
            },
        ),
        // Variação.
        (
            "v-seis",
            vec!["6 por 6", "1 a 36", "o 10"],
            Num {
                valor: depois_da_meia_volta(6, 6, 10),
                metodo: (6 * 6 + 1) - 10,
                erros: erros_da_meia_volta(6, 6, 10),
            },
        ),
        (
            "v-retangulo",
            vec!["2 linhas e 6 colunas", "1 a 12", "o 4"],
            Num {
                valor: depois_da_meia_volta(2, 6, 4),
                metodo: (2 * 6 + 1) - 4,
                erros: erros_da_meia_volta(2, 6, 4),
            },
        ),
        (
            "v-dois-quartos",
            vec![
                "4 por 4",
                "quarto de volta",
                "mais um, no mesmo sentido",
                "Onde fica o 1",
            ],
            Proprio(DoisQuartos),
        ),
        (
            "v-fixo",
            vec!["5 por 5", "1 a 25", "não sai do lugar"],
            Num {
                valor: so_um((1..=25).filter(|x| no_lugar(&f5, &mv5, *x) == *x).collect()),
                // Só o número que forma par com ele mesmo: o total + 1 dividido por 2.
                metodo: (5 * 5 + 1) / 2,
                erros: vec![],
            },
        ),
        (
            "v-quantas-casas",
            vec![
                "o 21 ficou no lugar onde estava o 4",
                "Quantas casas tem a folha",
            ],
            Num {
                valor: so_um(totais.into_iter().collect()),
                metodo: 21 + 4 - 1,
                erros: vec![(SEM_MAIS_UM, 21 + 4)],
            },
        ),
        (
            "v-regra",
            vec!["L linhas e C colunas", "1 a L × C", "o número K"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-catorze",
            vec!["4 por 4", "de 1 a 16 linha por linha", "o 14"],
            Num {
                valor: no_lugar(&f4, &mv4, 14),
                metodo: (4 * 4 + 1) - 14,
                erros: erros_da_meia_volta(4, 4, 14),
            },
        ),
        // Saída.
        (
            "s-dois",
            vec!["3 linhas e 5 colunas", "1 a 15", "o 2"],
            Num {
                valor: depois_da_meia_volta(3, 5, 2),
                metodo: (3 * 5 + 1) - 2,
                erros: erros_da_meia_volta(3, 5, 2),
            },
        ),
        (
            "s-espelho",
            vec!["4 por 4", "esquerda para a direita", "o 5"],
            Num {
                valor: no_lugar(&f4, &espelho_lados(&f4), 5),
                // Na mesma linha, a coluna passa a ser c + 1 − coluna (contando de 1).
                metodo: (i5 * 4 + (4 + 1 - (j5 + 1))) as i64,
                erros: vec![],
            },
        ),
        (
            "s-quarto",
            vec![
                "3 por 3",
                "1 a 9",
                "quarto de volta",
                "meio da linha de cima",
            ],
            Num {
                valor: quarto_horario(&f3)[0][1],
                // Vem do meio da coluna da esquerda.
                metodo: f3[1][0],
                erros: vec![(SENTIDO, quarto_anti(&f3)[0][1])],
            },
        ),
        // Prática.
        (
            "p-painel",
            vec![
                "12 botões em 3 fileiras de 4",
                "1 a 4 na fileira de cima, 5 a 8 na do meio e 9 a 12 na de baixo",
                "uma meia-volta",
                "o 2, o 7 e o 11",
            ],
            Proprio(Painel),
        ),
        (
            "p-maquinas",
            vec!["máquina G", "máquina C", "dois cantos da direita"],
            Proprio(Maquinas),
        ),
        (
            "p-dobra",
            vec![
                "4 linhas e 6 colunas",
                "1 a 24",
                "metade da direita sobre a da esquerda",
                "metade de baixo sobre a de cima",
                "canto de cima que fica junto da primeira dobra",
            ],
            Num {
                valor: dobrados(&DOBRAS),
                metodo: pelos_espelhos(4, 6, &DOBRAS, FURO).iter().sum(),
                // Espelha por uma dobra só: a primeira (as casas 3 e 4) ou a segunda (as casas 3 e 21).
                erros: vec![
                    (UMA_CAMADA, dobrados(&DOBRAS[..1])),
                    (UMA_CAMADA, dobrados(&DOBRAS[1..])),
                ],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        DoisQuartos => erros_da_tabela(&DOIS_QUARTOS),
        Regra => erros_da_tabela(&REGRA),
        Painel => erros_da_tabela(&PAINEL),
        Maquinas => erros_da_tabela(&MAQUINAS),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    confere_gabaritos(aula, &casos(), |p, _, caso| match caso {
        DoisQuartos => {
            let f = folha(4, 4);
            let depois = quarto_horario(&quarto_horario(&f));
            // Só a correta diz onde o 1 fica; quem acha que o giro se desfaz diz que ele não saiu do lugar.
            confere_formulas(p, &DOIS_QUARTOS, |classe| *classe == lugar(&depois, 1));
            for (_, classe, erro) in DOIS_QUARTOS {
                if erro == Some(GIRO_DESFAZ) {
                    assert_eq!(
                        classe,
                        lugar(&f, 1),
                        "o giro desfeito deixa o 1 onde estava"
                    );
                }
            }
        }
        Regra => {
            // Só a correta acerta em toda folha de até 6 por 6 e todo número dela.
            confere_formulas(p, &REGRA, |conta| {
                (1..=6_usize).all(|l| {
                    (1..=6_usize).all(|c| {
                        (1..=(l * c) as i64).all(|k| {
                            conta(l as f64, c as f64, k as f64)
                                == depois_da_meia_volta(l, c, k) as f64
                        })
                    })
                })
            });
        }
        Painel => {
            let (f, depois) = par_da_meia_volta(3, 4);
            let aperta = |lista: [i64; 3]| lista.map(|x| no_lugar(&f, &depois, x));
            for (texto, numeros, _) in PAINEL {
                assert_eq!(
                    texto,
                    format!("{}, {} e {}", numeros[0], numeros[1], numeros[2])
                );
            }
            confere_formulas(p, &PAINEL, |numeros| *numeros == aperta(APERTADOS));
            // As erradas com erro saem da regra do erro.
            for (_, numeros, erro) in PAINEL {
                match erro {
                    Some(ESPELHO) => {
                        assert_eq!(
                            numeros,
                            APERTADOS.map(|x| no_lugar(&f, &espelho_lados(&f), x))
                        );
                    }
                    Some(SEM_MAIS_UM) => assert_eq!(numeros, APERTADOS.map(|x| 12 - x)),
                    _ => {}
                }
            }
        }
        Maquinas => {
            for (texto, sequencia, _) in MAQUINAS {
                let escrita: Vec<String> = sequencia.chars().map(String::from).collect();
                assert_eq!(texto, escrita.join(", "));
            }
            confere_formulas(p, &MAQUINAS, |sequencia| {
                maquinas(sequencia, true) == cantos_da_direita()
            });
            // O erro: a sequência só acerta com o G girando no sentido contrário.
            for (_, sequencia, erro) in MAQUINAS {
                if erro == Some(SENTIDO) {
                    assert_eq!(maquinas(sequencia, false), cantos_da_direita());
                    assert_ne!(maquinas(sequencia, true), cantos_da_direita());
                }
            }
            // Com até 3 máquinas, nenhuma sequência deixa pontos só nos cantos da direita.
            for tamanho in 0..=3_u32 {
                for bits in 0..(1_u32 << tamanho) {
                    let sequencia: String = (0..tamanho)
                        .map(|k| if (bits >> k) & 1 == 1 { 'G' } else { 'C' })
                        .collect();
                    assert_ne!(
                        maquinas(&sequencia, true),
                        cantos_da_direita(),
                        "{sequencia}"
                    );
                }
            }
        }
    });
    explicacoes_das_contas(aula);
}

/// As explicações das contas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &olimpic_core::aula::Aula) {
    let ex = |id: &str, trecho: String| confere_explicacao(aula, id, trecho);
    // A meia-volta: os pares somam o total + 1 e o número que fica é esse total menos o número.
    let por_soma = |l: usize, c: usize, k: i64| {
        format!(
            "{} + 1 = {}, então no lugar do {k} fica {} − {k} = {}",
            l * c,
            l * c + 1,
            l * c + 1,
            depois_da_meia_volta(l, c, k)
        )
    };
    ex("ex-sete", por_soma(5, 5, 7).replace(", então", ", e"));
    ex("v-seis", por_soma(6, 6, 10));
    ex("v-retangulo", por_soma(2, 6, 4));
    ex("sv-catorze", por_soma(4, 4, 14));
    ex("s-dois", por_soma(3, 5, 2));
    let f5 = folha(5, 5);
    let (linha, coluna) = onde_fica(&meia_volta(&f5), 3);
    ex(
        "ex-inverso",
        format!(
            "os pares somam {}, então o número que estava na casa do 3 é {} − 3 = {}",
            5 * 5 + 1,
            5 * 5 + 1,
            f5[linha][coluna]
        ),
    );
    ex(
        "v-fixo",
        format!(
            "os pares somam {}, e só o 13 forma par com ele mesmo, porque {} ÷ 2 = 13",
            5 * 5 + 1,
            5 * 5 + 1
        ),
    );
    ex(
        "v-quantas-casas",
        format!(
            "os pares da meia-volta somam 21 + 4 = {}, que é o total mais 1, então a folha tem {} − 1 = {} casas",
            21 + 4,
            21 + 4,
            21 + 4 - 1
        ),
    );
    ex("v-regra", "o total de casas é L × C".to_string());
    ex(
        "p-painel",
        format!(
            "13 − 2 = {}, 13 − 7 = {} e 13 − 11 = {}",
            13 - 2,
            13 - 7,
            13 - 11
        ),
    );
    ex(
        "p-dobra",
        format!(
            "o furo passa pelas casas {}, {}, {} e {}, e {} = {}",
            dobrar(4, 6, &DOBRAS, FURO)[0],
            dobrar(4, 6, &DOBRAS, FURO)[1],
            dobrar(4, 6, &DOBRAS, FURO)[2],
            dobrar(4, 6, &DOBRAS, FURO)[3],
            unidos(&dobrar(4, 6, &DOBRAS, FURO), " + "),
            dobrar(4, 6, &DOBRAS, FURO).iter().sum::<i64>()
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

    // Âncora: a folha de 4 por 4, a meia-volta e o 6.
    let (f, mv) = par_da_meia_volta(4, 4);
    let total = f.iter().map(Vec::len).sum::<usize>() as i64;
    let (i, j) = onde_fica(&f, 6);
    assert_eq!((i, j), (1, 1));
    let depois = no_lugar(&f, &mv, 6);
    assert_eq!(depois, f[4 - 1 - i][4 - 1 - j]);
    let soma = total + 1;
    // Todo par da meia-volta soma o total + 1, e o 1 troca com o último, o 2 com o penúltimo.
    assert!((1..=total).all(|k| k + no_lugar(&f, &mv, k) == soma));
    assert_eq!(no_lugar(&f, &mv, 1), total);
    assert_eq!(no_lugar(&f, &mv, 2), total - 1);
    // Dois espelhos: de cima para baixo e, depois, da esquerda para a direita.
    let primeiro = espelho_cima(&f);
    let segundo = espelho_lados(&primeiro);
    let no_primeiro = no_lugar(&f, &primeiro, 6);
    let no_segundo = no_lugar(&f, &segundo, 6);
    assert_eq!(segundo, mv);
    assert_eq!(no_segundo, depois);
    // O cuidado: só o espelho da esquerda para a direita poria o 7 no lugar do 6.
    let so_lados = no_lugar(&f, &espelho_lados(&f), 6);
    assert_ne!(so_lados, depois);
    // O caminho inverso: o 6 foi para a casa do 11.
    assert_eq!(onde_fica(&mv, 6), onde_fica(&f, depois));
    // O segundo exemplo: 3 por 3, quarto de volta.
    let f3 = folha(3, 3);
    let q3 = quarto_horario(&f3);
    assert_eq!(
        (0..3).map(|k| q3[k][2]).collect::<Vec<_>>(),
        f3[0],
        "a linha de cima vira a coluna da direita, de cima para baixo"
    );
    assert_eq!(q3[0][0], 7);
    assert_eq!(lugar(&f3, 7), (1, 0));
    assert_eq!(lugar(&q3, 7), (0, 0));
    let soma3 = f3.iter().map(Vec::len).sum::<usize>() as i64 + 1;
    assert!((1..=9).all(|k| k + no_lugar(&f3, &meia_volta(&f3), k) == soma3));

    confere_falas(
        &falas,
        &[
            format!("O {} está na {}ª linha e na {}ª coluna", 6, i + 1, j + 1),
            format!(
                "a {}ª linha de cima troca com a {}ª de baixo, que é a {}ª",
                i + 1,
                i + 1,
                4 - i
            ),
            format!(
                "No lugar do 6 fica o número da {}ª linha e {}ª coluna: o {depois}",
                4 - i,
                4 - j
            ),
            format!(
                "A meia-volta troca o 1 com o {}, o 2 com o {}",
                no_lugar(&f, &mv, 1),
                no_lugar(&f, &mv, 2)
            ),
            format!(
                "São 4 × 4 = {total} casas, e cada par soma {total} + 1 = {soma}. No lugar do 6 fica {soma} − 6 = {depois}"
            ),
            format!("põe no lugar do 6 o {no_primeiro}"),
            format!(
                "troca o {no_primeiro} que ficou ali pelo {no_segundo}. Então 6 → {no_primeiro} → {no_segundo}"
            ),
            format!("poria o {so_lados} no lugar do 6"),
            format!("para onde foi o 6? Para o lugar do {depois}"),
            "A linha de cima, 1, 2 e 3, vai para a coluna da direita".to_string(),
            "O 7, do canto de baixo à esquerda, vai para o canto de cima à esquerda".to_string(),
            format!(
                "como {} + 1 = {soma3} na meia-volta",
                f3.iter().map(Vec::len).sum::<usize>()
            ),
            "A folha é de 3 por 3, com 1 a 9".to_string(),
        ],
    );
    // A revisão guarda as peças: 4 × 4, 16 + 1 e 9 + 1.
    confere_pecas_da_revisao(
        aula,
        "Essas contas aparecem já, já, numa folha quadriculada",
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("4 por 4, de 1 a {total}: meia-volta. No lugar do 6?"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("o {depois}"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("e o 6 vai para o lugar do {depois}"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        "3 por 3, quarto de volta: o 7 vai ao canto de cima",
    );
    confere_quadro(
        aula,
        "q-linha",
        &format!(
            "{}ª linha, {}ª coluna → {}ª linha, {}ª coluna",
            i + 1,
            j + 1,
            4 - i,
            4 - j
        ),
    );
    confere_quadro(
        aula,
        "q-soma",
        &format!("4 × 4 = {total}; {total} + 1 = {soma}; {soma} − 6 = {depois}"),
    );
    confere_quadro(
        aula,
        "q-espelhos",
        &format!("cima e baixo, depois lados: 6 → {no_primeiro} → {no_segundo}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("só os lados: 6 → {so_lados}, não é meia-volta"),
    );
    // v-retangulo: 2 por 6, os pares somam 13.
    let (f26, mv26) = par_da_meia_volta(2, 6);
    assert!((1..=12).all(|k| k + no_lugar(&f26, &mv26, k) == 13));
    confere_quadro(aula, "q-var-retangulo", "2 por 6: os pares somam 13");
    // v-dois-quartos: dois quartos de volta são uma meia-volta; quatro dão a volta inteira.
    assert_eq!(quarto_horario(&quarto_horario(&f)), mv);
    confere_quadro(aula, "q-var-quartos", "dois quartos = meia-volta");
    confere_quadro(
        aula,
        "q-sint-1",
        "meia-volta: os pares somam total + 1; = dois espelhos",
    );
    let quatro = quarto_horario(&quarto_horario(&quarto_horario(&quarto_horario(&f))));
    assert_eq!(quatro, f);
    confere_quadro(
        aula,
        "q-sint-2",
        "quarto de volta: siga um canto; 4 quartos dão a volta",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-seis",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-retangulo",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-dois-quartos",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-fixo",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantas-casas",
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
            ("p-painel", "ref-obmep-2019-n1-q5"),
            ("p-maquinas", "ref-canguru-2023-e-q22"),
            ("p-dobra", "ref-canguru-2022-e-q14"),
        ],
        5,
    );
}

#[test]
fn questoes_reais() {
    // Só para conferir a estrutura citada nas observações (nada disso aparece na aula).
    // OBMEP 2019 Q5: o teclado de 3 por 3 girado meia-volta; a senha 5149 vira 5961 (cada algarismo vira o par dele).
    let (f, mv) = par_da_meia_volta(3, 3);
    let digitos: Vec<i64> = algarismos(5149)
        .into_iter()
        .map(|d| no_lugar(&f, &mv, d))
        .collect();
    assert_eq!(numero_de(&digitos), 5961);
    // Canguru 2022 Q14: folha 6 por 6 dobrada ao meio duas vezes (primeiro a de baixo sobre a de cima, depois a da direita
    // sobre a da esquerda) e furada na casa do meio junto da primeira dobra: a alternativa oficial é 14, 17, 20 e 23.
    let oficial = [Dobra::BaixoSobreCima, Dobra::DireitaSobreEsquerda];
    let furo_oficial = (2, 1);
    let furados = dobrar(6, 6, &oficial, furo_oficial);
    assert_eq!(furados, [14, 17, 20, 23]);
    assert_eq!(furados, pelos_espelhos(6, 6, &oficial, furo_oficial));
    // A prática muda a ordem das dobras (primeiro a da direita) e o tamanho da folha, então outros números.
    assert!(matches!(DOBRAS[0], Dobra::DireitaSobreEsquerda));
    assert!(matches!(oficial[0], Dobra::BaixoSobreCima));
    assert_ne!(dobrar(4, 6, &DOBRAS, FURO), furados);
    // Canguru 2023 Q22: R gira o cartão um quarto de volta no sentido dos ponteiros e S carimba o trevo; o resultado
    // tem a marca no canto de cima, à direita, e o trevo deitado (de lado para a esquerda). Só RSR dá isso.
    let certas: Vec<&str> = ["SRR", "RSR", "RSS", "RRS", "SRS"]
        .into_iter()
        .filter(|ordem| maquinas_oficiais(ordem) == (vec![(0, 1)], Some(vec![(0, 0)])))
        .collect();
    assert_eq!(certas, ["RSR"]);
}
