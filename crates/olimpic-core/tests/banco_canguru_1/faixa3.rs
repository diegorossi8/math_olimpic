//! Questões 1 a 8 (3 pontos): aspersores ligados, duas peças que formam um quadrado, fitas de cores, passos de um robô,
//! fichas de uma igualdade, raio de luz em espelhos, algarismos apagados e peça de um quadriculado.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::*;
use crate::comum::figuras::{Pos, figura_da, grade, pecas_cobrem};
use crate::{confere_erros_ligados, questao};

#[test]
fn q01_aspersores_da_horta() {
    const MINUTOS: usize = 20;
    // Intervalos [início, fim) de cada aspersor, em minutos: são os dados da figura.
    const ASPERSORES: [(&str, &[(usize, usize)]); 3] = [
        ("Norte", &[(2, 4), (9, 11)]),
        ("Centro", &[(4, 18)]),
        ("Sul", &[(1, 3), (6, 11)]),
    ];
    let (q, p) = questao(1);
    // A figura é o dado: um # por minuto ligado, depois do nome de 8 caracteres.
    let ligado: Vec<Vec<bool>> = ASPERSORES
        .iter()
        .map(|(nome, intervalos)| {
            let esperado: Vec<bool> = (0..MINUTOS)
                .map(|m| intervalos.iter().any(|&(a, b)| a <= m && m < b))
                .collect();
            let linha = figura_da(&q)
                .lines()
                .find(|l| l.starts_with(nome))
                .unwrap_or_else(|| panic!("a figura não tem a linha de {nome}"));
            let lida: Vec<bool> = linha.chars().skip(8).map(|c| c == '#').collect();
            assert_eq!(lida, esperado, "a figura de {nome} não é a dos dados");
            lida
        })
        .collect();

    // Força bruta: quantos aspersores estão ligados em cada minuto.
    let por_minuto: Vec<usize> = (0..MINUTOS)
        .map(|m| ligado.iter().filter(|a| a[m]).count())
        .collect();
    let minutos_com = |ok: &dyn Fn(usize) -> bool| -> i64 {
        por_minuto.iter().filter(|&&n| ok(n)).count() as i64
    };
    let correta = minutos_com(&|n| n == 1);
    let sem_nenhum = minutos_com(&|n| n == 0);
    let sobreposicao = minutos_com(&|n| n >= 2);
    // Segundo caminho: (minutos com algum aspersor) − (minutos com dois ou três).
    assert_eq!(correta, (MINUTOS as i64 - sem_nenhum) - sobreposicao);
    // Regras dos erros.
    let barra = |a: &[bool]| a.iter().filter(|x| **x).count() as i64;
    let soma_das_barras: i64 = ligado.iter().map(|a| barra(a)).sum();
    let so_o_norte = barra(&ligado[0]);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (
            MINUTOS as i64 - sobreposicao,
            Some("e-tira-so-as-sobreposicoes"),
        ),
        (so_o_norte, None),
        (correta, None),
        (MINUTOS as i64 - sem_nenhum, Some("e-pelo-menos-um")),
        (soma_das_barras, Some("e-soma-as-barras")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["três aspersores", "20 minutos", "exatamente um"]);
}

#[test]
fn q02_duas_pecas_formam_um_quadrado() {
    const NOMES: [char; 5] = ['P', 'Q', 'R', 'S', 'T'];
    const CASAS: [usize; 5] = [4, 5, 4, 5, 5];
    const LADO: i32 = 3;
    let (q, p) = questao(2);
    // As peças saem da figura: o nome na linha 0 e a peça nas colunas 5k a 5k+2, nas linhas seguintes.
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    let cabecalho: Vec<char> = linhas[0].chars().collect();
    let pecas: Vec<Vec<Pos>> = NOMES
        .iter()
        .enumerate()
        .map(|(k, nome)| {
            assert_eq!(cabecalho[5 * k], *nome, "nome da peça {k}");
            let mut casas = Vec::new();
            for (r, linha) in linhas[1..].iter().enumerate() {
                for (c, ch) in linha.chars().enumerate() {
                    if c / 5 == k && c % 5 < 3 && ch == '#' {
                        casas.push((r as i32, (c % 5) as i32));
                    }
                }
            }
            assert_eq!(casas.len(), CASAS[k], "casas da peça {nome}");
            casas
        })
        .collect();
    let quadrado: BTreeSet<Pos> = (0..LADO)
        .flat_map(|r| (0..LADO).map(move |c| (r, c)))
        .collect();
    let cobre = |a: usize, b: usize, virar: bool| {
        !pecas_cobrem(
            &quadrado,
            &[pecas[a].clone(), pecas[b].clone()],
            true,
            virar,
        )
        .is_empty()
    };
    // Força bruta nos 10 pares: só P e S, só girando, formam o quadrado; virando, R e T também.
    let pares: Vec<(usize, usize)> = (0..5)
        .flat_map(|a| (a + 1..5).map(move |b| (a, b)))
        .collect();
    let giram: Vec<(usize, usize)> = pares
        .iter()
        .copied()
        .filter(|&(a, b)| cobre(a, b, false))
        .collect();
    assert_eq!(giram, [(0, 3)]);
    let viram: Vec<(usize, usize)> = pares
        .iter()
        .copied()
        .filter(|&(a, b)| cobre(a, b, true))
        .collect();
    assert_eq!(viram, [(0, 3), (2, 4)]);
    // Segundo caminho: só serve par de 9 casas (4 + 5), e entre os 6 pares de 9 casas só um fecha.
    let de_9: Vec<(usize, usize)> = pares
        .iter()
        .copied()
        .filter(|&(a, b)| CASAS[a] + CASAS[b] == (LADO * LADO) as usize)
        .collect();
    assert_eq!(de_9.len(), 6);
    assert_eq!(de_9.iter().filter(|&&(a, b)| cobre(a, b, false)).count(), 1);
    // Regras dos erros: par de 9 casas que não fecha nem virando, e par que só fecha virando.
    let itens: Vec<(&str, (usize, usize), Option<&str>)> = [
        ("P e Q", (0, 1)),
        ("R e T", (2, 4)),
        ("P e S", (0, 3)),
        ("Q e R", (1, 2)),
        ("S e T", (3, 4)),
    ]
    .iter()
    .map(|&(texto, (a, b))| {
        let erro = if cobre(a, b, false) {
            None
        } else if cobre(a, b, true) {
            Some("e-vira-a-peca")
        } else if de_9.contains(&(a, b)) {
            Some("e-conta-so-casas")
        } else {
            None
        };
        (texto, (a, b), erro)
    })
    .collect();
    confere_formulas(&p, &itens, |&(a, b)| cobre(a, b, false));
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["cinco peças", "3 por 3"]);
}

#[test]
fn q03_fita_marrom() {
    const NOMES: [&str; 5] = ["P", "Q", "R", "S", "T"];
    let (q, p) = questao(3);
    // O comprimento de cada fita é o número de = da figura.
    let comp: Vec<usize> = figura_da(&q)
        .lines()
        .enumerate()
        .map(|(i, l)| {
            assert!(l.starts_with(NOMES[i]), "linha {i} da figura");
            l.matches('=').count()
        })
        .collect();
    assert_eq!(comp.len(), 5);
    // Cores, na ordem das pistas do enunciado: cinza, rosa, marrom, laranja, preta. Cada atribuição diz qual fita é de
    // cada cor (5! = 120).
    let atribuicoes = permutacoes(&[0_usize, 1, 2, 3, 4]);
    let marrons = |comparacao_invertida: bool| -> Vec<usize> {
        let mut achadas: Vec<usize> = atribuicoes
            .iter()
            .filter(|a| {
                let (cinza, rosa, marrom, laranja, preta) = (a[0], a[1], a[2], a[3], a[4]);
                let iguais = comp[cinza] == comp[rosa];
                // "mais curta do que", lida do jeito certo ou ao contrário
                let mais_curta = |x: usize, y: usize| {
                    if comparacao_invertida {
                        comp[x] > comp[y]
                    } else {
                        comp[x] < comp[y]
                    }
                };
                iguais && mais_curta(marrom, laranja) && mais_curta(laranja, preta)
            })
            .map(|a| a[2])
            .collect();
        achadas.sort_unstable();
        achadas.dedup();
        achadas
    };
    let certa = so_um(marrons(false));
    let invertida = so_um(marrons(true));
    assert_ne!(certa, invertida);
    // Segundo caminho (o da solução): as duas de mesmo comprimento são cinza e rosa; das três que sobram, a mais curta
    // é a marrom, a do meio é a laranja e a mais comprida é a preta.
    let de_mesmo_comprimento: Vec<usize> = (0..5)
        .filter(|&i| (0..5).any(|j| j != i && comp[j] == comp[i]))
        .collect();
    let mut sobram: Vec<usize> = (0..5)
        .filter(|i| !de_mesmo_comprimento.contains(i))
        .collect();
    assert_eq!(sobram.len(), 3);
    sobram.sort_by_key(|&i| comp[i]);
    assert_eq!(sobram[0], certa);
    // Sem empate entre as três: a ordem é única.
    assert!(sobram.windows(2).all(|j| comp[j[0]] < comp[j[1]]));
    // Quem lê ao contrário fica com a mais comprida das três.
    assert_eq!(sobram[2], invertida);
    // Regra do erro: lê a comparação ao contrário.
    let itens: Vec<(&str, usize, Option<&str>)> = NOMES
        .iter()
        .enumerate()
        .map(|(i, n)| (*n, i, (i == invertida).then_some("e-inverte-a-comparacao")))
        .collect();
    confere_formulas(&p, &itens, |&i| i == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "preta",
            "cinza",
            "rosa",
            "laranja",
            "marrom",
            "Cinco fitas",
            "mais curta",
        ],
    );
}

#[test]
fn q04_passos_do_robo() {
    const CICLO: [i64; 3] = [3, 3, 4];
    const ALVO: i64 = 56;
    let (_, p) = questao(4);
    // Força bruta: anda ciclo a ciclo até parar exatamente no alvo.
    let (mut posicao, mut passos) = (0_i64, 0_usize);
    while posicao < ALVO {
        posicao += CICLO[passos % CICLO.len()];
        passos += 1;
    }
    assert_eq!(posicao, ALVO, "o robô tem de parar exatamente no alvo");
    let correta = passos as i64;
    // Segundo caminho (o da solução): ciclos inteiros mais os passos do resto.
    let (um_ciclo, passos_por_ciclo) = (CICLO.iter().sum::<i64>(), CICLO.len() as i64);
    let (ciclos, resto) = (ALVO / um_ciclo, ALVO % um_ciclo);
    let (mut anda, mut do_resto) = (0_i64, 0_usize);
    while anda < resto {
        anda += CICLO[do_resto];
        do_resto += 1;
    }
    assert_eq!(anda, resto);
    assert_eq!(correta, ciclos * passos_por_ciclo + do_resto as i64);
    // Regras dos erros.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (ciclos, Some("e-conta-ciclos")),
        (11, None),
        (ciclos * passos_por_ciclo, Some("e-esquece-o-resto")),
        (correta, None),
        (correta + 1, Some("e-conta-a-partida")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["passos de 3", "passo de 4", "56"]);
}

#[test]
fn q05_fichas_da_igualdade() {
    const DO_X: i64 = 135;
    const DO_Y: i64 = 142;
    let (_, p) = questao(5);
    let serve = |&(x, y): &(i64, i64)| x + DO_X == y + DO_Y;
    // Força bruta: todos os pares de 0 a 50.
    let pares: Vec<(i64, i64)> = (0..=50)
        .flat_map(|x| (0..=50).map(move |y| (x, y)))
        .filter(serve)
        .collect();
    // Segundo caminho: a diferença X − Y é a dos números dados.
    assert!(pares.iter().all(|&(x, y)| x - y == DO_Y - DO_X));
    // Regras dos erros: par que soma a diferença, e par certo com a ordem trocada.
    let itens: Vec<(&str, (i64, i64), Option<&str>)> = [
        ("20 e 13", (20, 13)),
        ("13 e 20", (13, 20)),
        ("6 e 1", (6, 1)),
        ("8 e 15", (8, 15)),
        ("10 e 5", (10, 5)),
    ]
    .iter()
    .map(|&(texto, (x, y))| {
        // O texto diz o mesmo par que o dado da tabela.
        assert_eq!(numeros_do_texto(texto), [x, y], "{texto}");
        let erro = if serve(&(x, y)) {
            None
        } else if serve(&(y, x)) {
            Some("e-troca-a-ordem")
        } else if x + y == DO_Y - DO_X {
            Some("e-soma-em-vez-de-diferenca")
        } else {
            None
        };
        (texto, (x, y), erro)
    })
    .collect();
    assert!(pares.contains(&(20, 13)));
    confere_formulas(&p, &itens, serve);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["X + 135 = Y + 142", "fichas X e Y"]);
}

/// Onde o raio sai da grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Saida {
    Cima(usize),
    Baixo(usize),
    Direita(usize),
    Esquerda(usize),
}

#[test]
fn q06_raio_nos_espelhos() {
    const N: usize = 5;
    const PRIMEIRA_COLUNA: usize = 4; // as casas ficam de 2 em 2 caracteres
    const COLUNA_DAS_LETRAS: usize = 15;
    let (q, p) = questao(6);
    let linhas = grade(figura_da(&q));
    assert_eq!(linhas.len(), N + 2, "letras de cima, a grade e as de baixo");
    let casa = |r: usize, c: usize| linhas[1 + r][PRIMEIRA_COLUNA + 2 * c];
    // A entrada é a linha marcada com > e as letras ficam nas saídas que a figura marca.
    let entrada = so_um(
        (0..N)
            .filter(|&r| linhas[1 + r][0] == '>')
            .collect::<Vec<_>>(),
    );
    let mut letras: BTreeMap<Saida, char> = BTreeMap::new();
    for c in 0..N {
        let na_coluna = |l: &Vec<char>| {
            l.get(PRIMEIRA_COLUNA + 2 * c)
                .copied()
                .filter(|x| *x != ' ')
        };
        if let Some(l) = na_coluna(&linhas[0]) {
            letras.insert(Saida::Cima(c), l);
        }
        if let Some(l) = na_coluna(&linhas[N + 1]) {
            letras.insert(Saida::Baixo(c), l);
        }
    }
    for r in 0..N {
        if let Some(l) = linhas[1 + r]
            .get(COLUNA_DAS_LETRAS)
            .copied()
            .filter(|x| *x != ' ')
        {
            letras.insert(Saida::Direita(r), l);
        }
    }
    assert_eq!(letras.len(), 5);
    // `trocados` lê / como \ e \ como /; `ignora_o_primeiro` deixa o raio atravessar o 1º espelho do caminho.
    let raio = |trocados: bool, ignora_o_primeiro: bool| -> Saida {
        let (mut r, mut c) = (entrada as i32, 0_i32);
        let (mut dr, mut dc) = (0_i32, 1_i32);
        let mut ja_passou = !ignora_o_primeiro;
        for _ in 0..1000 {
            if r < 0 {
                return Saida::Cima(c as usize);
            }
            if r >= N as i32 {
                return Saida::Baixo(c as usize);
            }
            if c < 0 {
                return Saida::Esquerda(r as usize);
            }
            if c >= N as i32 {
                return Saida::Direita(r as usize);
            }
            let ch = casa(r as usize, c as usize);
            if ch == '/' || ch == '\\' {
                if ja_passou {
                    // `/` troca direita↔cima e esquerda↔baixo; `\` troca direita↔baixo e esquerda↔cima.
                    (dr, dc) = if (ch == '/') != trocados {
                        (-dc, -dr)
                    } else {
                        (dc, dr)
                    };
                } else {
                    ja_passou = true;
                }
            }
            r += dr;
            c += dc;
        }
        panic!("o raio não sai da grade");
    };
    let letra_de = |s: Saida| {
        *letras
            .get(&s)
            .unwrap_or_else(|| panic!("a saída {s:?} não tem letra"))
    };
    let certa = letra_de(raio(false, false));
    let ao_contrario = letra_de(raio(true, false));
    let atravessa = letra_de(raio(false, true));
    assert_eq!(
        [certa, ao_contrario, atravessa]
            .iter()
            .collect::<BTreeSet<_>>()
            .len(),
        3,
        "as três simulações têm de dar letras diferentes"
    );
    let itens: Vec<(&str, char, Option<&str>)> = ["F", "G", "H", "J", "K"]
        .iter()
        .map(|t| {
            let l = t.chars().next().expect("letra");
            let erro = if l == ao_contrario {
                Some("e-reflete-ao-contrario")
            } else if l == atravessa {
                Some("e-atravessa-o-espelho")
            } else {
                None
            };
            (*t, l, erro)
        })
        .collect();
    // As letras das alternativas são as da figura.
    let da_figura: BTreeSet<char> = letras.values().copied().collect();
    assert_eq!(da_figura, itens.iter().map(|i| i.1).collect());
    confere_formulas(&p, &itens, |&l| l == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["luz", "espelho"]);
}

#[test]
fn q07_algarismos_apagados() {
    let (q, p) = questao(7);
    let moldes: Vec<Vec<char>> = figura_da(&q)
        .split_whitespace()
        .map(|t| t.chars().collect())
        .collect();
    assert_eq!(moldes.len(), 4);
    let cabe = |n: i64, molde: &[char]| {
        let texto = n.to_string();
        texto.chars().count() == molde.len()
            && texto.chars().zip(molde).all(|(d, m)| *m == '?' || *m == d)
    };
    // Força bruta: o primeiro de quatro números consecutivos de 3 algarismos que cabem nos moldes.
    let inicio = so_um(
        (100..=996)
            .filter(|&n| (0..4).all(|i| cabe(n + i as i64, &moldes[i])))
            .collect(),
    );
    let apagados = |n: i64, molde: &[char]| -> Vec<i64> {
        n.to_string()
            .chars()
            .zip(molde)
            .filter(|(_, m)| **m == '?')
            .map(|(d, _)| i64::from(d.to_digit(10).expect("algarismo")))
            .collect()
    };
    let soma_apagados = |inicio: i64| -> i64 {
        (0..4)
            .flat_map(|i| apagados(inicio + i as i64, &moldes[i]))
            .sum()
    };
    let correta = soma_apagados(inicio);
    // Segundo caminho (o da solução): o 2º número é o 1º mais 1, 6?9 casa com ?99 só se o do meio é 9; depois 700 e 701.
    let meio = so_um(
        (0..10_i64)
            .filter(|d| (600 + 10 * d + 9) % 100 == 99)
            .collect(),
    );
    let (primeiro, segundo) = (600 + 10 * meio + 8, 600 + 10 * meio + 9);
    assert_eq!(primeiro, inicio);
    assert_eq!(
        correta,
        [primeiro, segundo, segundo + 1, segundo + 2]
            .iter()
            .enumerate()
            .map(|(i, n)| apagados(*n, &moldes[i]).iter().sum::<i64>())
            .sum::<i64>()
    );
    // Regras dos erros: o último número com a centena do primeiro; a soma dos algarismos que aparecem.
    let centena_do_primeiro = i64::from(
        inicio
            .to_string()
            .chars()
            .next()
            .and_then(|d| d.to_digit(10))
            .expect("centena"),
    );
    let centena_do_quarto = i64::from(
        (inicio + 3)
            .to_string()
            .chars()
            .next()
            .and_then(|d| d.to_digit(10))
            .expect("centena"),
    );
    assert_ne!(centena_do_primeiro, centena_do_quarto);
    let centena_repetida = correta - centena_do_quarto + centena_do_primeiro;
    let visiveis: i64 = moldes
        .iter()
        .flatten()
        .filter_map(|c| c.to_digit(10))
        .map(i64::from)
        .sum();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (centena_repetida, Some("e-centena-repetida")),
        (correta, None),
        (24, None),
        (visiveis, Some("e-soma-os-visiveis")),
        (19, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &["Quatro números", "consecutivos", "algarismos apagados"],
    );
}

#[test]
fn q08_peca_do_quadriculado() {
    let (q, p) = questao(8);
    // O quadriculado sai da figura: ? é o buraco 2 por 2.
    let tabuleiro: Vec<Vec<Option<i64>>> = figura_da(&q)
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|t| t.parse::<i64>().ok())
                .collect()
        })
        .collect();
    assert_eq!(tabuleiro.len(), 4);
    let buraco: Vec<(usize, usize)> = (0..4)
        .flat_map(|r| (0..4).map(move |c| (r, c)))
        .filter(|&(r, c)| tabuleiro[r][c].is_none())
        .collect();
    assert_eq!(buraco, [(1, 1), (1, 2), (2, 1), (2, 2)]);
    // O quadriculado completo com a peça `[a, b, c, d]` ("a b / c d").
    let completo = |peca: &[i64]| -> Vec<Vec<i64>> {
        let mut g: Vec<Vec<i64>> = tabuleiro
            .iter()
            .map(|l| l.iter().map(|x| x.unwrap_or(0)).collect())
            .collect();
        for (&(r, c), v) in buraco.iter().zip(peca) {
            g[r][c] = *v;
        }
        g
    };
    let sem_repetir = |g: &[Vec<i64>], horizontais: bool, verticais: bool| -> bool {
        (0..4).all(|r| {
            (0..4).all(|c| {
                (!horizontais || c == 3 || g[r][c] != g[r][c + 1])
                    && (!verticais || r == 3 || g[r][c] != g[r + 1][c])
            })
        })
    };
    let tudo = |peca: &Vec<i64>| {
        let g = completo(peca);
        sem_repetir(&g, true, true)
    };
    let so_linhas = |peca: &Vec<i64>| {
        let g = completo(peca);
        sem_repetir(&g, true, false)
    };
    let por_dentro = |a: &[i64]| a[0] != a[1] && a[2] != a[3] && a[0] != a[2] && a[1] != a[3];
    let itens: Vec<(&str, Vec<i64>, Option<&str>)> = [
        "2 1 / 1 2",
        "1 3 / 2 3",
        "1 2 / 3 2",
        "3 1 / 2 1",
        "1 3 / 2 1",
    ]
    .iter()
    .map(|t| {
        let peca = numeros_do_texto(t);
        assert_eq!(peca.len(), 4, "{t}");
        let erro = if tudo(&peca) {
            None
        } else if por_dentro(&peca) && !so_linhas(&peca) {
            Some("e-confere-so-por-dentro")
        } else if so_linhas(&peca) && !por_dentro(&peca) {
            Some("e-confere-so-as-linhas")
        } else {
            None
        };
        (*t, peca, erro)
    })
    .collect();
    // Segundo caminho (o da solução): cada casa do buraco só tem um número que as vizinhas de fora e as já postas
    // deixam; as quatro juntas formam a peça certa.
    let mut g = completo(&[0, 0, 0, 0]);
    for &(r, c) in &buraco {
        let vizinhas: Vec<i64> = [(-1_i32, 0_i32), (1, 0), (0, -1), (0, 1)]
            .iter()
            .filter_map(|&(dr, dc)| {
                let (rr, cc) = (r as i32 + dr, c as i32 + dc);
                (0..4).contains(&rr).then_some(())?;
                (0..4).contains(&cc).then_some(())?;
                let v = g[rr as usize][cc as usize];
                (v != 0).then_some(v)
            })
            .collect();
        let livres: Vec<i64> = (1..=3).filter(|n| !vizinhas.contains(n)).collect();
        assert_eq!(
            livres.len(),
            1,
            "a casa ({r}, {c}) tem um só número possível"
        );
        g[r][c] = livres[0];
    }
    let pela_ordem: Vec<i64> = buraco.iter().map(|&(r, c)| g[r][c]).collect();
    let certa = so_um(
        itens
            .iter()
            .filter(|i| tudo(&i.1))
            .map(|i| i.1.clone())
            .collect(),
    );
    assert_eq!(pela_ordem, certa);
    confere_formulas(&p, &itens, tudo);
    // C e D também repetem número com alguma vizinha, e não pelos erros previstos.
    for t in ["1 2 / 3 2", "3 1 / 2 1"] {
        let peca = numeros_do_texto(t);
        assert!(!tudo(&peca), "{t}");
        assert!(!por_dentro(&peca) && !so_linhas(&peca), "{t}");
    }
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["2 por 2", "a b / c d", "os números 1, 2 e 3"]);
}
