//! `aulas/arvores-e-caminhos.json`: contar caminhos num quadriculado (só para a direita e para cima) pelo código de
//! letras, pelos números nos pontos e pela árvore do primeiro passo. O gabarito sai de busca em profundidade sobre os
//! pontos (`caminhos_ate`, `caminhos_mais_curtos`, `caminhos_da_faixa`, `disputas`), e **não** da regra da aula; a regra
//! (cada ponto é a soma do de baixo com o da esquerda, `numeros_nos_pontos`) é conferida contra a busca.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::confere_nenhum;
use olimpic_core::aula::{Aula, CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "arvores-e-caminhos";

type Ponto = (i64, i64);

/// Os códigos (D para a direita, C para cima) de todos os caminhos de (0, 0) a `destino`, só para a direita e para cima,
/// sem passar pelos pontos bloqueados: busca em profundidade.
fn caminhos_ate(destino: Ponto, bloqueados: &[Ponto]) -> Vec<String> {
    fn anda(
        atual: Ponto,
        destino: Ponto,
        bloqueados: &[Ponto],
        codigo: &mut String,
        achados: &mut Vec<String>,
    ) {
        if bloqueados.contains(&atual) {
            return;
        }
        if atual == destino {
            achados.push(codigo.clone());
            return;
        }
        if atual.0 < destino.0 {
            codigo.push('D');
            anda((atual.0 + 1, atual.1), destino, bloqueados, codigo, achados);
            codigo.pop();
        }
        if atual.1 < destino.1 {
            codigo.push('C');
            anda((atual.0, atual.1 + 1), destino, bloqueados, codigo, achados);
            codigo.pop();
        }
    }
    let mut achados = Vec::new();
    anda(
        (0, 0),
        destino,
        bloqueados,
        &mut String::new(),
        &mut achados,
    );
    achados
}

/// Os caminhos de um quadriculado de `largura` por `altura`, do canto de baixo à esquerda ao canto oposto.
fn caminhos(largura: i64, altura: i64, bloqueados: &[Ponto]) -> Vec<String> {
    caminhos_ate((largura, altura), bloqueados)
}

/// O método da aula: a tabela dos números nos pontos, da linha de baixo (`y = 0`) para a de cima. As bordas têm 1 e
/// cada outro ponto é a soma do de baixo com o da esquerda.
fn numeros_nos_pontos(largura: i64, altura: i64) -> Vec<Vec<i64>> {
    let mut linhas: Vec<Vec<i64>> = Vec::new();
    for y in 0..=altura {
        let mut linha: Vec<i64> = Vec::new();
        for x in 0..=largura {
            let valor = if x == 0 || y == 0 {
                1
            } else {
                linhas[y as usize - 1][x as usize] + linha[x as usize - 1]
            };
            linha.push(valor);
        }
        linhas.push(linha);
    }
    linhas
}

/// A ordem do código: D vem antes de C (a ordem em que a aula lista).
fn chave_do_codigo(codigo: &str) -> String {
    codigo.replace('D', "0").replace('C', "1")
}

/// Os códigos, em ordem (D antes de C).
fn em_ordem(mut codigos: Vec<String>) -> Vec<String> {
    codigos.sort_by_key(|c| chave_do_codigo(c));
    codigos
}

/// O código com as letras separadas por espaço, como a aula o fala.
fn falado(codigo: &str) -> String {
    codigo
        .chars()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Todas as disputas de "vence quem ganhar 2 rodadas primeiro", rodada a rodada, até alguém chegar a 2 vitórias
/// (L é a Lia, T é o Téo).
fn disputas() -> Vec<String> {
    fn rodada(atual: &str, achados: &mut Vec<String>) {
        let lia = atual.matches('L').count();
        let teo = atual.matches('T').count();
        if lia == 2 || teo == 2 {
            achados.push(atual.to_string());
            return;
        }
        for quem in ["L", "T"] {
            rodada(&format!("{atual}{quem}"), achados);
        }
    }
    let mut achados = Vec::new();
    rodada("", &mut achados);
    achados
}

/// Os caminhos mais curtos de (0, 0) a (`largura`, `altura`), andando para a direita, para cima e pelas diagonais
/// (para a direita e para cima) que saem dos pontos com `tem_diagonal`. Cada diagonal tem comprimento `peso`
/// (√2 na questão real da OBMEP, 1 quando "cada trecho conta como um passo"). Devolve (retos, diagonais) de cada um.
fn caminhos_mais_curtos(
    (largura, altura): Ponto,
    tem_diagonal: &dyn Fn(Ponto) -> bool,
    peso: f64,
) -> Vec<(i64, i64)> {
    fn anda(
        (x, y): Ponto,
        fim: Ponto,
        tem_diagonal: &dyn Fn(Ponto) -> bool,
        (retos, diagonais): (i64, i64),
        achados: &mut Vec<(i64, i64)>,
    ) {
        if (x, y) == fim {
            achados.push((retos, diagonais));
            return;
        }
        if x < fim.0 {
            anda(
                (x + 1, y),
                fim,
                tem_diagonal,
                (retos + 1, diagonais),
                achados,
            );
        }
        if y < fim.1 {
            anda(
                (x, y + 1),
                fim,
                tem_diagonal,
                (retos + 1, diagonais),
                achados,
            );
        }
        if x < fim.0 && y < fim.1 && tem_diagonal((x, y)) {
            anda(
                (x + 1, y + 1),
                fim,
                tem_diagonal,
                (retos, diagonais + 1),
                achados,
            );
        }
    }
    let mut achados = Vec::new();
    anda(
        (0, 0),
        (largura, altura),
        tem_diagonal,
        (0, 0),
        &mut achados,
    );
    let comprimento = |(retos, diagonais): (i64, i64)| retos as f64 + diagonais as f64 * peso;
    let menor = achados
        .iter()
        .map(|c| comprimento(*c))
        .fold(f64::INFINITY, f64::min);
    achados
        .into_iter()
        .filter(|c| (comprimento(*c) - menor).abs() < 1e-9)
        .collect()
}

/// Quantos caminhos de menor número de passos há na planta de `largura` por `altura` quarteirões em que só os da fileira
/// de baixo têm ciclovia (cada trecho, reto ou diagonal, é um passo).
fn caminhos_da_ciclovia(largura: i64, altura: i64) -> usize {
    let menores = caminhos_mais_curtos((largura, altura), &|(_, y)| y == 0, 1.0);
    // Só cabe uma ciclovia por caminho: depois de subir à rua de cima, não há mais diagonal.
    assert!(menores.iter().all(|(_, diagonais)| *diagonais == 1));
    menores.len()
}

/// O método da aula para a ciclovia: o robô anda `c` quarteirões pela rua de baixo, usa a ciclovia do quarteirão seguinte
/// e os passos que sobram (para a direita e para cima) se ordenam escolhendo quais são para cima. Devolve os jeitos de
/// cada `c`.
fn jeitos_por_ciclovia(largura: i64, altura: i64) -> Vec<i64> {
    (0..largura)
        .map(|c| {
            let sobram = (largura - 1 - c) + (altura - 1);
            combinacoes(&(0..sobram).collect::<Vec<i64>>(), (altura - 1) as usize).len() as i64
        })
        .collect()
}

/// Os caminhos de uma faixa de `n` quadradinhos (2 × (n + 1) pontos), de baixo à esquerda a cima à direita, para a
/// direita, para cima ou para baixo, sem repetir ponto. Cada caminho vira o código do nível (0 por baixo, 1 por cima)
/// em que cruza cada quadradinho.
fn caminhos_da_faixa(n: i64) -> Vec<Vec<i64>> {
    fn anda(
        (x, y): Ponto,
        n: i64,
        visitados: &mut Vec<Ponto>,
        niveis: &mut Vec<i64>,
        achados: &mut Vec<Vec<i64>>,
    ) {
        if (x, y) == (n, 1) {
            achados.push(niveis.clone());
            return;
        }
        for (dx, dy) in [(1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx > n || !(0..=1).contains(&ny) || visitados.contains(&(nx, ny)) {
                continue;
            }
            visitados.push((nx, ny));
            if dx == 1 {
                niveis.push(y);
            }
            anda((nx, ny), n, visitados, niveis, achados);
            if dx == 1 {
                niveis.pop();
            }
            visitados.pop();
        }
    }
    let mut achados = Vec::new();
    anda((0, 0), n, &mut vec![(0, 0)], &mut Vec::new(), &mut achados);
    achados
}

/// O método da aula para a faixa: os códigos de `n` lugares sem dois "baixo" vizinhos, contados lugar a lugar (um código
/// que termina em "cima" vem de qualquer código menor; um que termina em "baixo" só de um que termina em "cima").
fn sem_dois_baixo_vizinhos(n: usize) -> i64 {
    let (mut acaba_em_cima, mut acaba_em_baixo) = (1, 1);
    for _ in 1..n {
        (acaba_em_cima, acaba_em_baixo) = (acaba_em_cima + acaba_em_baixo, acaba_em_cima);
    }
    acaba_em_cima + acaba_em_baixo
}

/// Os jeitos de quatro pessoas ocuparem as cadeiras 1 a 4, a pessoa `i` fora da cadeira `i + 1`.
fn sem_cadeira_proibida(n: usize) -> Vec<Vec<usize>> {
    let cadeiras: Vec<usize> = (1..=n).collect();
    permutacoes(&cadeiras)
        .into_iter()
        .filter(|p| p.iter().enumerate().all(|(i, c)| *c != i + 1))
        .collect()
}

/// O método da aula para as cadeiras: a árvore. A primeira pessoa escolhe uma cadeira (que não é a dela) e, para cada
/// escolha, conta-se como as outras se sentam nas cadeiras que sobram, cada uma fora da sua. Devolve (cadeira da
/// primeira, jeitos das outras) por galho.
fn galhos_das_cadeiras(n: usize) -> Vec<(usize, i64)> {
    (2..=n)
        .map(|primeira| {
            let sobram: Vec<usize> = (1..=n).filter(|c| *c != primeira).collect();
            let jeitos = permutacoes(&sobram)
                .into_iter()
                .filter(|p| p.iter().enumerate().all(|(i, c)| *c != i + 2))
                .count() as i64;
            (primeira, jeitos)
        })
        .collect()
}

/// A ordem em que três crianças descem no escorregador, com a Mia antes do Léo.
fn descidas_com_mia_antes_do_leo() -> Vec<Vec<&'static str>> {
    permutacoes(&["Mia", "Léo", "Noa"])
        .into_iter()
        .filter(|ordem| {
            let lugar = |nome| ordem.iter().position(|n| *n == nome).expect("está na fila");
            lugar("Mia") < lugar("Léo")
        })
        .collect()
}

/// As contas da disputa "vence quem ganhar 2 rodadas primeiro", pela árvore das duas primeiras rodadas: (as que acabam
/// ali, as que seguem, e os jeitos da rodada que decide).
fn arvore_da_disputa() -> (i64, i64, i64) {
    let duas = tuplas(&[2, 2]);
    let acabam = duas.iter().filter(|t| t[0] == t[1]).count() as i64;
    (acabam, duas.len() as i64 - acabam, 2)
}

/// Os casos que só esta aula tem.
enum Especifico {
    /// `ex-codigo`: o código que não é caminho do quadriculado de 3 por 3.
    Codigo,
    /// `v-cinco-passos`: nenhum caminho de 5 passos.
    CincoPassos,
    /// `v-regra`: o número de um ponto fora das bordas.
    Regra,
}
use Especifico::{CincoPassos, Codigo, Regra};

const CODIGOS: [&str; 5] = [
    "D C D C D C",
    "C C C D D D",
    "D D C C D D",
    "D D D C C C",
    "C D D C C D",
];

const CINCO_PASSOS: [ItemSemSolucao; 5] = [
    ("5", Some(5), None),
    ("6", Some(6), None),
    ("10", Some(10), None),
    (
        "Nenhum: todo caminho tem 6 passos, 3 para a direita e 3 para cima",
        None,
        None,
    ),
    ("20", Some(20), None),
];

/// O número do ponto, segundo a alternativa, a partir do número do ponto de baixo, do da esquerda e dos passos até ele.
type Regra3 = fn(i64, i64, i64) -> i64;

/// `v-regra`, na ordem do JSON: (texto, a conta da alternativa, erro).
const REGRA: [(&str, Regra3, Option<&str>); 5] = [
    (
        "O produto dos números do ponto de baixo e do ponto da esquerda",
        |baixo, esquerda, _| baixo * esquerda,
        Some("e-multiplica-em-vez-de-somar"),
    ),
    (
        "O número de passos até ele",
        |_, _, passos| passos,
        Some("e-passos-errados"),
    ),
    (
        "A soma dos números do ponto de baixo e do ponto da esquerda",
        |baixo, esquerda, _| baixo + esquerda,
        None,
    ),
    (
        "O número do ponto de baixo mais 1",
        |baixo, _, _| baixo + 1,
        None,
    ),
    (
        "O dobro do número do ponto de baixo",
        |baixo, _, _| 2 * baixo,
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico>> {
    let tabela = numeros_nos_pontos(10, 5);
    // O número do ponto (x, y) na tabela.
    let n = move |x: usize, y: usize| tabela[y][x];
    vec![
        // Revisão: as somas do último passo da tabela do 4 por 2.
        (
            "r-3-mais-3",
            vec!["3 + 3"],
            Conta {
                valor: caminhos_ate((2, 2), &[]).len() as i64,
                metodo: n(2, 1) + n(1, 2),
            },
        ),
        (
            "r-6-mais-4",
            vec!["6 + 4"],
            Conta {
                valor: caminhos_ate((3, 2), &[]).len() as i64,
                metodo: n(2, 2) + n(3, 1),
            },
        ),
        (
            "r-10-mais-5",
            vec!["10 + 5"],
            Conta {
                valor: caminhos_ate((4, 2), &[]).len() as i64,
                metodo: n(3, 2) + n(4, 1),
            },
        ),
        // Exploração: o quadriculado de 3 por 3.
        (
            "ex-ponto-2-2",
            vec!["3 por 3", "2 à direita e 2 acima"],
            Num {
                valor: caminhos_ate((2, 2), &[]).len() as i64,
                metodo: n(2, 1) + n(1, 2),
                erros: vec![
                    ("e-multiplica-em-vez-de-somar", n(2, 1) * n(1, 2)),
                    ("e-passos-errados", 2 * 2),
                ],
            },
        ),
        (
            "ex-total",
            vec!["3 por 3"],
            Num {
                valor: caminhos(3, 3, &[]).len() as i64,
                metodo: n(3, 2) + n(2, 3),
                erros: vec![
                    ("e-multiplica-em-vez-de-somar", n(3, 2) * n(2, 3)),
                    ("e-passos-errados", 3 * 3),
                ],
            },
        ),
        (
            "ex-comeca-com-d",
            vec!["3 por 3", "começam com um passo para a direita"],
            Num {
                valor: caminhos(3, 3, &[])
                    .iter()
                    .filter(|c| c.starts_with('D'))
                    .count() as i64,
                // O método da aula: o que sobra depois do primeiro D é um quadriculado de 2 por 3.
                metodo: caminhos(2, 3, &[]).len() as i64,
                erros: vec![],
            },
        ),
        (
            "ex-codigo",
            vec![
                "3 por 3",
                "D é um passo para a direita",
                "C é um passo para cima",
            ],
            Proprio(Codigo),
        ),
        // Variação.
        (
            "v-5-por-2",
            vec!["5 por 2"],
            Num {
                valor: caminhos(5, 2, &[]).len() as i64,
                metodo: n(5, 2),
                erros: vec![("e-passos-errados", 5 * 2), ("e-passos-errados", 5 + 2)],
            },
        ),
        (
            "v-com-buraco",
            vec!["3 por 3", "1 à direita e 1 acima", "bloqueado"],
            Num {
                valor: caminhos(3, 3, &[(1, 1)]).len() as i64,
                // O método da aula: todos, menos os que passam pelo ponto (os de baixo até ele vezes os dele até o canto).
                metodo: caminhos(3, 3, &[]).len() as i64
                    - caminhos_ate((1, 1), &[]).len() as i64 * caminhos(2, 2, &[]).len() as i64,
                erros: vec![(
                    "e-conta-caminho-bloqueado",
                    caminhos(3, 3, &[]).len() as i64,
                )],
            },
        ),
        (
            "v-cinco-passos",
            vec!["3 por 3", "5 passos"],
            Proprio(CincoPassos),
        ),
        (
            "v-faixa",
            vec!["5 por 1", "5 quadradinhos"],
            Num {
                valor: caminhos(5, 1, &[]).len() as i64,
                metodo: n(5, 1),
                erros: vec![("e-passos-errados", 5)],
            },
        ),
        (
            "v-qual-largura",
            vec!["N por 2", "28 caminhos"],
            Num {
                valor: so_um(
                    (1..=20)
                        .filter(|largura| caminhos(*largura, 2, &[]).len() == 28)
                        .collect(),
                ),
                // O método da aula: a linha de cima da tabela chega a 28 no ponto N.
                metodo: numeros_nos_pontos(10, 2)[2]
                    .iter()
                    .position(|v| *v == 28)
                    .expect("existe") as i64,
                erros: vec![],
            },
        ),
        ("v-regra", vec!["direita e para cima"], Proprio(Regra)),
        // Síntese.
        (
            "sv-3-por-2",
            vec!["3 por 2"],
            Num {
                valor: caminhos(3, 2, &[]).len() as i64,
                metodo: n(3, 2),
                erros: vec![("e-passos-errados", 3 * 2)],
            },
        ),
        // Saída.
        (
            "s-4-por-3",
            vec!["4 por 3"],
            Num {
                valor: caminhos(4, 3, &[]).len() as i64,
                metodo: n(4, 3),
                erros: vec![("e-passos-errados", 4 * 3)],
            },
        ),
        (
            "s-disputa",
            vec!["2 rodadas"],
            Num {
                valor: disputas().len() as i64,
                // O método da aula: a árvore das duas primeiras rodadas; as iguais acabam ali e as outras seguem com
                // mais uma rodada de 2 resultados.
                metodo: {
                    let (acabam, seguem, decide) = arvore_da_disputa();
                    acabam + seguem * decide
                },
                erros: vec![
                    // Sempre 3 rodadas, ou sempre 2.
                    ("e-esquece-galho", tuplas(&[2, 2, 2]).len() as i64),
                    ("e-esquece-galho", tuplas(&[2, 2]).len() as i64),
                ],
            },
        ),
        (
            "s-3-por-2-com-buraco",
            vec!["3 por 2", "1 à direita e 1 acima", "bloqueado"],
            Num {
                valor: caminhos(3, 2, &[(1, 1)]).len() as i64,
                // O método da aula: todos, menos os que passam pelo ponto (os até ele vezes os dele até o canto).
                metodo: caminhos(3, 2, &[]).len() as i64
                    - caminhos_ate((1, 1), &[]).len() as i64 * caminhos(2, 1, &[]).len() as i64,
                erros: vec![(
                    "e-conta-caminho-bloqueado",
                    caminhos(3, 2, &[]).len() as i64,
                )],
            },
        ),
        // Prática.
        (
            "p-diagonais",
            vec![
                "4 quarteirões de largura e 3 de altura",
                "fileira de baixo",
                "menor número de passos",
            ],
            Num {
                valor: caminhos_da_ciclovia(4, 3) as i64,
                // O método da aula: uma só ciclovia (na fileira de baixo só cabe uma); ela sai de cada ponto da rua de
                // baixo, e os passos que sobram se ordenam escolhendo quais deles são para cima.
                metodo: jeitos_por_ciclovia(4, 3).iter().sum(),
                erros: vec![],
            },
        ),
        (
            "p-faixa",
            vec!["6 quadradinhos", "dois quadradinhos vizinhos"],
            Num {
                valor: caminhos_da_faixa(6)
                    .iter()
                    .filter(|niveis| niveis.windows(2).all(|p| p[0] + p[1] > 0))
                    .count() as i64,
                metodo: sem_dois_baixo_vizinhos(6),
                erros: vec![],
            },
        ),
        (
            "p-cadeiras",
            vec!["numeradas de 1 a 4"],
            Num {
                valor: sem_cadeira_proibida(4).len() as i64,
                // O método da aula: a árvore. A primeira pessoa tem 3 cadeiras e cada uma deixa o mesmo número de jeitos
                // para as outras.
                metodo: {
                    let galhos = galhos_das_cadeiras(4);
                    assert!(galhos.iter().all(|(_, jeitos)| *jeitos == galhos[0].1));
                    galhos.len() as i64 * galhos[0].1
                },
                erros: vec![],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Codigo => vec![],
        CincoPassos => erros_dos_itens_sem_solucao(&CINCO_PASSOS),
        Regra => erros_da_tabela(&REGRA),
    }
}

/// Todo ponto (x, y) até 6 por 6: o número da regra da aula é o que a busca conta.
fn regra_da_soma_confere_com_a_busca() {
    let tabela = numeros_nos_pontos(6, 6);
    for y in 0..=6 {
        for x in 0..=6 {
            assert_eq!(
                tabela[y as usize][x as usize],
                caminhos_ate((x, y), &[]).len() as i64,
                "ponto ({x}, {y})"
            );
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    regra_da_soma_confere_com_a_busca();
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Codigo => {
            // Só a correta não é caminho do 3 por 3 (os outros quatro chegam ao canto oposto).
            let itens: Vec<(&str, String, Option<&str>)> = CODIGOS
                .iter()
                .map(|t| (*t, t.replace(' ', ""), None))
                .collect();
            let todos = caminhos(3, 3, &[]);
            confere_formulas(p, &itens, |codigo| !todos.contains(codigo));
        }
        CincoPassos => {
            let todos = caminhos(3, 3, &[]);
            assert!(todos.iter().all(|c| c.len() == 6));
            let de_cinco = todos.iter().filter(|c| c.len() == 5).count();
            confere_nenhum(p, &CINCO_PASSOS, de_cinco);
        }
        Regra => {
            // Só a soma acerta o número de todo ponto fora das bordas, até 6 por 6.
            confere_formulas(p, &REGRA, |conta| {
                (1..=6).all(|x| {
                    (1..=6).all(|y| {
                        conta(
                            caminhos_ate((x, y - 1), &[]).len() as i64,
                            caminhos_ate((x - 1, y), &[]).len() as i64,
                            x + y,
                        ) == caminhos_ate((x, y), &[]).len() as i64
                    })
                })
            });
        }
    });
    explicacoes_das_contas(valida.aula());
    // As questões reais, só para conferir a estrutura citada nas observações.
    // OBMEP 2019 F1 Q12: 4 por 5 com diagonais, 5 caminhos mais curtos.
    let da_prova = caminhos_mais_curtos((4, 5), &|_| true, 2f64.sqrt());
    assert_eq!(da_prova.len(), 5);
    // Cada diagonal troca 2 passos retos (2 > √2), então o mais curto usa o máximo de diagonais.
    assert!(2.0 > 2f64.sqrt());
    assert!(da_prova.iter().all(|(_, diagonais)| *diagonais == 4));
    // OBMEP 2023 F2 Q5: 10 quadradinhos dão 1.024 caminhos.
    assert_eq!(caminhos_da_faixa(10).len(), 1024);
    // Canguru 2023 Q19: 3 pessoas, cada uma fora da sua cadeira: 2 jeitos.
    assert_eq!(sem_cadeira_proibida(3).len(), 2);
    // A faixa sem a regra tem 2 caminhos por quadradinho: 64.
    assert_eq!(caminhos_da_faixa(6).len(), 64);
    // Os caminhos da busca são os do código de letras: 15 posições dos dois C entre 6 passos.
    assert_eq!(
        combinacoes(&(0..6).collect::<Vec<i64>>(), 2).len(),
        caminhos(4, 2, &[]).len()
    );
    assert_eq!(
        (1..=20)
            .filter(|largura| caminhos(*largura, 2, &[]).len() == 28)
            .collect::<Vec<_>>(),
        [6]
    );
}

/// As explicações das contas novas citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let linha_de_cima = |x: i64, y: i64| lista(&numeros_nos_pontos(x, y)[y as usize], "e");
    confere_explicacao(aula, "v-5-por-2", linha_de_cima(5, 2));
    confere_explicacao(aula, "s-4-por-3", linha_de_cima(4, 3));
    confere_explicacao(aula, "sv-3-por-2", linha_de_cima(3, 2));
    confere_explicacao(aula, "v-qual-largura", linha_de_cima(6, 2));
    // v-com-buraco: o que passa pelo ponto e o que sobra.
    let todos = caminhos(3, 3, &[]).len() as i64;
    let ate = caminhos_ate((1, 1), &[]).len() as i64;
    let depois = caminhos(2, 2, &[]).len() as i64;
    let sobram = caminhos(3, 3, &[(1, 1)]).len() as i64;
    confere_explicacao(
        aula,
        "v-com-buraco",
        format!(
            "sem o bloqueio são {todos}; passam pelo ponto {ate} × {depois} = {}",
            ate * depois
        ),
    );
    confere_explicacao(
        aula,
        "v-com-buraco",
        format!("{todos} − {} = {sobram}", ate * depois),
    );
    // s-3-por-2-com-buraco: o que passa pelo ponto, o que sobra e os códigos que sobram.
    let total = caminhos(3, 2, &[]).len() as i64;
    let depois = caminhos(2, 1, &[]).len() as i64;
    let sobra = caminhos(3, 2, &[(1, 1)]);
    let sobra_falada: Vec<String> = em_ordem(sobra.clone()).iter().map(|c| falado(c)).collect();
    confere_explicacao(
        aula,
        "s-3-por-2-com-buraco",
        format!(
            "{}: sem o bloqueio são {total}, e passam pelo ponto {ate} × {depois} = {} ({ate} até ele e {depois} dele até o canto). Sobram {}: {}",
            sobra.len(),
            ate * depois,
            sobra.len(),
            juntar(&sobra_falada, "e")
        ),
    );
    assert_eq!(total - ate * depois, sobra.len() as i64);
    // p-faixa: 64 ao todo.
    confere_explicacao(
        aula,
        "p-faixa",
        format!("({} ao todo)", caminhos_da_faixa(6).len()),
    );
    // p-diagonais: os jeitos de cada quarteirão da fileira de baixo somam o total.
    let jeitos = jeitos_por_ciclovia(4, 3);
    confere_explicacao(
        aula,
        "p-diagonais",
        format!(
            "o menor caminho usa uma só ciclovia. Conforme o quarteirão dela, sobram {} jeitos de ir: {} = {}",
            juntar(
                &jeitos.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "ou"
            ),
            unidos(&jeitos, " + "),
            caminhos_da_ciclovia(4, 3)
        ),
    );
    // s-disputa: as que acabam nas duas primeiras rodadas mais as que seguem, cada uma com a rodada que decide.
    let (acabam, seguem, decide) = arvore_da_disputa();
    confere_explicacao(
        aula,
        "s-disputa",
        format!(
            "um dos dois ganha as duas primeiras ({acabam} jeitos), ou as duas primeiras se dividem ({seguem} jeitos) e a terceira decide ({decide} jeitos): {acabam} + {} = {}",
            seguem * decide,
            disputas().len()
        ),
    );
    // p-cadeiras: a primeira pessoa tem 3 cadeiras e cada uma deixa o mesmo número de jeitos para as outras.
    let galhos = galhos_das_cadeiras(4);
    confere_explicacao(
        aula,
        "p-cadeiras",
        format!(
            "{} × {} = {}",
            galhos.len(),
            galhos[0].1,
            sem_cadeira_proibida(4).len()
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 15);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 4 por 2.
    let (largura, altura) = (4, 2);
    let codigos = em_ordem(caminhos(largura, altura, &[]));
    let total = codigos.len() as i64;
    assert!(codigos.contains(&"DDCDDC".to_string()));
    assert!(
        codigos
            .iter()
            .all(|c| c.len() == 6 && c.matches('D').count() == 4)
    );
    let tabela = numeros_nos_pontos(largura, altura);
    let linhas: Vec<String> = tabela.iter().map(|l| unidos(l, ", ")).collect();
    assert_eq!(tabela[1], [1, 2, 3, 4, 5]);
    // A árvore do primeiro passo.
    let com_d = caminhos(largura - 1, altura, &[]).len() as i64;
    let com_c = caminhos(largura, altura - 1, &[]).len() as i64;
    assert_eq!(
        com_d,
        codigos.iter().filter(|c| c.starts_with('D')).count() as i64
    );
    assert_eq!(
        com_c,
        codigos.iter().filter(|c| c.starts_with('C')).count() as i64
    );
    assert_eq!(com_d + com_c, total);
    // O que não é caminho.
    let quadradinhos = largura * altura;
    let passos = largura + altura;
    // O ponto 2 à direita e 1 acima.
    let ate_ponto = em_ordem(caminhos_ate((2, 1), &[]));
    let ate_ponto_falado: Vec<String> = ate_ponto.iter().map(|c| falado(c)).collect();
    // O segundo exemplo: a Mia desce antes do Léo; as ordens por primeira criança.
    let ordens = descidas_com_mia_antes_do_leo();
    let da = |nome: &str| ordens.iter().filter(|o| o[0] == nome).count();
    let (do_leo, da_mia, da_noa) = (da("Léo"), da("Mia"), da("Noa"));
    assert_eq!(do_leo + da_mia + da_noa, ordens.len());
    let ordens_total = ordens.len();

    confere_falas(
        &falas,
        &[
            "Cada caminho é uma fila com 4 letras D e 2 letras C".to_string(),
            format!(
                "Por exemplo, D D C D D C. Listando pela posição dos dois C, em ordem, saem {total} códigos"
            ),
            format!("Na linha do meio: {}", lista(&tabela[1], "e")),
            format!("Na linha de cima: {}", lista(&tabela[2], "e")),
            format!("O último ponto tem {total}, então são {total} caminhos"),
            "Começando com D, sobra um quadriculado de 3 por 2".to_string(),
            format!(
                "Nele há {com_d} caminhos. Começando com C, sobra um de 4 por 1, com {com_c} caminhos. {com_d} + {com_c} = {total}"
            ),
            format!(
                "{largura} × {altura} = {quadradinhos} são os quadradinhos, e {largura} + {altura} = {passos} são os passos de cada caminho"
            ),
            format!("Os três jeitos concordam em {total}"),
            format!(
                "O número daquele ponto é {}: {}",
                ate_ponto.len(),
                juntar(&ate_ponto_falado, "e")
            ),
            format!("Se o Léo for o primeiro, o galho acaba cedo: {do_leo} ordens"),
            format!("Com a Mia primeiro, a Noa e o Léo vêm em {da_mia} ordens"),
            format!("Com a Noa primeiro, só {da_noa} ordem"),
            format!("Contando as pontas: {do_leo} + {da_mia} + {da_noa} = {ordens_total} ordens"),
        ],
    );
    assert_eq!((do_leo, da_mia, da_noa), (0, 2, 1));
    // A revisão guarda as peças: as três somas finais da tabela (6, 10 e 15).
    confere_pecas_da_revisao(
        aula,
        &format!(
            "Guarde {}, {} e {}",
            tabela[2][2], tabela[2][3], tabela[2][4]
        ),
    );

    confere_quadro(aula, "q-ancora-1", "quadriculado 4 por 2: só D e C");
    confere_quadro(aula, "q-ancora-2", &format!("{total} caminhos"));
    confere_quadro(
        aula,
        "q-ponto",
        &format!(
            "até o ponto 2 à direita e 1 acima: {} → {}",
            unidos(&ate_ponto, ", "),
            ate_ponto.len()
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "Mia antes do Léo: Mia primeira → {da_mia}; Noa primeira → {da_noa}; {da_mia} + {da_noa} = {ordens_total} ordens"
        ),
    );
    confere_quadro(
        aula,
        "q-codigo",
        &format!(
            "4 letras D e 2 letras C: {}, {}, {}, ... → {total} códigos",
            codigos[0], codigos[1], codigos[2]
        ),
    );
    confere_quadro(
        aula,
        "q-pontos",
        &format!("de baixo para cima: {}", linhas.join(" / ")),
    );
    confere_quadro(
        aula,
        "q-arvore",
        &format!("com D: 3 por 2 = {com_d}; com C: 4 por 1 = {com_c}; {com_d} + {com_c} = {total}"),
    );
    confere_quadro(
        aula,
        "q-confere",
        &format!(
            "os três jeitos dão {total}; {largura} × {altura} = {quadradinhos} e {largura} + {altura} = {passos} não contam caminhos"
        ),
    );
    // Variações.
    let todos = caminhos(3, 3, &[]).len() as i64;
    let pelo_ponto = caminhos_ate((1, 1), &[]).len() as i64 * caminhos(2, 2, &[]).len() as i64;
    confere_quadro(
        aula,
        "q-var-buraco",
        &format!(
            "pelo ponto bloqueado: {} × {} = {pelo_ponto}; {todos} − {pelo_ponto} = {}",
            caminhos_ate((1, 1), &[]).len(),
            caminhos(2, 2, &[]).len(),
            caminhos(3, 3, &[(1, 1)]).len()
        ),
    );
    let todos_com_6_passos = caminhos(3, 3, &[]).iter().all(|c| c.len() == 6);
    assert!(todos_com_6_passos);
    confere_quadro(aula, "q-var-passos", "3 por 3: todo caminho tem 6 passos");
    confere_quadro(
        aula,
        "q-sint-1",
        "árvore: um galho por escolha; conte as pontas, inclusive as que acabam cedo",
    );
    confere_quadro(
        aula,
        "q-sint-2",
        "quadriculado: bordas com 1; cada ponto é a soma do de baixo com o da esquerda",
    );
    // As letras das falas e do quadro são só D e C.
    let letras: BTreeSet<char> = codigos.iter().flat_map(|c| c.chars()).collect();
    assert_eq!(letras, BTreeSet::from(['C', 'D']));
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-5-por-2",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-com-buraco",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-cinco-passos",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-faixa",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-largura",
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
            ("p-diagonais", "ref-obmep-2019-n1-q12"),
            ("p-faixa", "ref-obmep-2023-n1-f2-q5"),
            ("p-cadeiras", "ref-canguru-2023-e-q19"),
        ],
        4,
    );
}
