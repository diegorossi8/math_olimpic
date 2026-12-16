//! Questões 9 a 16 (4 pontos): empadas repartidas, brinquedos escolhidos, peça que cobre a casa marcada, setas num
//! quadriculado, número errado de um tabuleiro, cubinhos pintados, figurinhas frente e verso e trens de brinquedo.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::comum::figuras::{Pos, casas_cheias, colocacoes, figura_da, pecas_cobrem};
use crate::{confere_erros_ligados, questao};

#[test]
fn q09_empadas_da_fornada() {
    const POR_DIA: i64 = 13;
    const PRIMEIRO: i64 = 7;
    const OUTRO: i64 = POR_DIA - PRIMEIRO;
    const DE_LEO: i64 = 45;
    let (_, p) = questao(9);
    // Força bruta: em `dias` dias, Léo chegou primeiro em `k` deles e levou DE_LEO empadas.
    let solucoes: Vec<(i64, i64)> = (1..=DE_LEO)
        .flat_map(|dias| (0..=dias).map(move |k| (dias, k)))
        .filter(|&(dias, k)| k * PRIMEIRO + (dias - k) * OUTRO == DE_LEO)
        .collect();
    let (dias, _) = so_um(solucoes);
    let correta = POR_DIA * dias - DE_LEO;
    // Segundo caminho (o da solução): em `d` dias Léo leva de 6d a 7d empadas; só um `d` comporta o total dele.
    let possiveis: Vec<i64> = (1..=DE_LEO)
        .filter(|d| OUTRO * d <= DE_LEO && DE_LEO <= PRIMEIRO * d)
        .collect();
    assert_eq!(possiveis, [dias]);
    // Regras dos erros: dias por arredondamento (para baixo com a porção maior, para cima com a menor) e a subtração
    // de uma porção.
    let menos_dias = POR_DIA * (DE_LEO / PRIMEIRO) - DE_LEO;
    let mais_dias = POR_DIA * ((DE_LEO + OUTRO - 1) / OUTRO) - DE_LEO;
    let uma_porcao = DE_LEO - PRIMEIRO;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (menos_dias, Some("e-dias-a-menos")),
        (uma_porcao, Some("e-subtrai-uma-porcao")),
        (40, None),
        (correta, None),
        (mais_dias, Some("e-dias-a-mais")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &["13 empadas", "7 empadas", "o outro leva 6", "45 empadas"],
    );
}

/// As palavras de uma linha com a coluna (de 0, em caracteres) em que cada uma começa.
fn palavras_com_coluna(linha: &str) -> Vec<(usize, String)> {
    let mut palavras: Vec<(usize, String)> = Vec::new();
    let mut anterior_vazio = true;
    for (c, ch) in linha.chars().enumerate() {
        if ch == ' ' {
            anterior_vazio = true;
        } else if anterior_vazio {
            palavras.push((c, ch.to_string()));
            anterior_vazio = false;
        } else {
            palavras.last_mut().expect("palavra").1.push(ch);
        }
    }
    palavras
}

#[test]
fn q10_brinquedo_de_cada_crianca() {
    const NOMES: [&str; 5] = ["Teo", "Rute", "Pio", "Zilda", "Nando"];
    const BRINQUEDOS: [&str; 5] = ["bola", "pipa", "peteca", "ioiô", "carrinho"];
    const PETECA: &str = "peteca";
    let (q, p) = questao(10);
    // A tabela é o dado: o cabeçalho diz os brinquedos e a coluna em que cada um começa; X marca o gosto.
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    let cabecalho = palavras_com_coluna(linhas[0]);
    assert_eq!(
        cabecalho
            .iter()
            .map(|(_, b)| b.as_str())
            .collect::<Vec<_>>(),
        BRINQUEDOS
    );
    let gosta: Vec<Vec<bool>> = NOMES
        .iter()
        .enumerate()
        .map(|(i, nome)| {
            let linha: Vec<char> = linhas[1 + i].chars().collect();
            assert!(linhas[1 + i].starts_with(nome), "linha de {nome}");
            cabecalho.iter().map(|(c, _)| linha[*c] == 'X').collect()
        })
        .collect();
    let peteca = BRINQUEDOS
        .iter()
        .position(|b| *b == PETECA)
        .expect("a peteca está na tabela");
    // Força bruta: toda distribuição em que cada criança pega um brinquedo de que gosta, todos diferentes.
    let distribuicao = so_um(
        permutacoes(&[0_usize, 1, 2, 3, 4])
            .into_iter()
            .filter(|d| (0..5).all(|i| gosta[i][d[i]]))
            .collect(),
    );
    let certa = so_um(
        (0..5)
            .filter(|&i| distribuicao[i] == peteca)
            .collect::<Vec<_>>(),
    );
    // Segundo caminho (o da solução): quem só tem uma opção livre fica com ela, e se repete.
    let mut dono: Vec<Option<usize>> = vec![None; 5];
    let mut tomados: BTreeSet<usize> = BTreeSet::new();
    while dono.iter().any(Option::is_none) {
        let (i, j) = (0..5)
            .filter(|&i| dono[i].is_none())
            .find_map(|i| {
                let livres: Vec<usize> = (0..5)
                    .filter(|&j| gosta[i][j] && !tomados.contains(&j))
                    .collect();
                (livres.len() == 1).then(|| (i, livres[0]))
            })
            .expect("sempre há alguém com uma só opção livre");
        dono[i] = Some(j);
        tomados.insert(j);
    }
    assert_eq!(
        dono.iter()
            .map(|d| d.expect("todos têm"))
            .collect::<Vec<_>>(),
        distribuicao
    );
    // Regras dos erros: cada criança, na ordem, pega o 1º brinquedo livre de que gosta; e a coluna vizinha da peteca
    // (a da pipa) lida no lugar dela: responde quem fica com o brinquedo dessa coluna.
    let mut tomados: BTreeSet<usize> = BTreeSet::new();
    let guloso: Vec<Option<usize>> = (0..5)
        .map(|i| {
            let j = (0..5).find(|&j| gosta[i][j] && !tomados.contains(&j));
            tomados.extend(j);
            j
        })
        .collect();
    assert!(
        guloso.contains(&None),
        "a distribuição gulosa deixa alguém sem brinquedo"
    );
    let com_a_peteca_na_ordem = so_um(
        (0..5)
            .filter(|&i| guloso[i] == Some(peteca))
            .collect::<Vec<_>>(),
    );
    let coluna_vizinha = peteca - 1;
    assert_eq!(BRINQUEDOS[coluna_vizinha], "pipa");
    let com_a_coluna_vizinha = so_um(
        (0..5)
            .filter(|&i| distribuicao[i] == coluna_vizinha)
            .collect::<Vec<_>>(),
    );
    assert_ne!(com_a_peteca_na_ordem, certa);
    assert_ne!(com_a_coluna_vizinha, certa);
    assert_ne!(com_a_coluna_vizinha, com_a_peteca_na_ordem);
    let itens: Vec<(&str, usize, Option<&str>)> = NOMES
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let erro = if i == com_a_peteca_na_ordem {
                Some("e-escolhe-na-ordem")
            } else if i == com_a_coluna_vizinha {
                Some("e-le-a-coluna-vizinha")
            } else {
                None
            };
            (*n, i, erro)
        })
        .collect();
    confere_formulas(&p, &itens, |&i| i == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["Cinco crianças", "peteca"]);
}

/// Quantos empacotamentos de `usar` (peças, uma vez cada) cabem, sem sobrepor entre si nem às casas `ocupadas`.
fn empacota(colocs: &[Vec<BTreeSet<Pos>>], usar: &[usize], ocupadas: &BTreeSet<Pos>) -> usize {
    match usar.split_first() {
        None => 1,
        Some((&k, resto)) => colocs[k]
            .iter()
            .filter(|c| c.is_disjoint(ocupadas))
            .map(|c| {
                let mut mais = ocupadas.clone();
                mais.extend(c.iter().copied());
                empacota(colocs, resto, &mais)
            })
            .sum(),
    }
}

#[test]
fn q11_peca_da_casa_marcada() {
    const NOMES: [&str; 5] = ["I", "O", "T", "L", "S"];
    // A forma de cada peça, linha a linha: é também a legenda da figura.
    const FORMAS: [&[&str]; 5] = [
        &["####"],
        &["##", "##"],
        &["###", ".#."],
        &["#.", "#.", "##"],
        &[".##", "##."],
    ];
    const LINHAS_DA_REGIAO: usize = 5;
    let (q, p) = questao(11);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    let regiao = casas_cheias(&linhas[..LINHAS_DA_REGIAO]);
    assert_eq!(regiao.len(), 20, "5 peças de 4 casas");
    let estrela = so_um(
        linhas[..LINHAS_DA_REGIAO]
            .iter()
            .enumerate()
            .flat_map(|(r, l)| {
                l.chars()
                    .enumerate()
                    .filter(|(_, ch)| *ch == '*')
                    .map(move |(c, _)| (r as i32, c as i32))
            })
            .collect(),
    );
    // A legenda da figura mostra as cinco peças, cada uma depois do nome e de um espaço.
    let legenda = &linhas[LINHAS_DA_REGIAO + 1..];
    let pecas: Vec<Vec<Pos>> = NOMES
        .iter()
        .zip(FORMAS)
        .map(|(nome, forma)| {
            let coluna = legenda[0]
                .find(&format!("{nome} "))
                .unwrap_or_else(|| panic!("a legenda não tem a peça {nome}"));
            for (i, linha) in forma.iter().enumerate() {
                let da_figura: String = legenda[i]
                    .chars()
                    .skip(coluna + 2)
                    .take(linha.chars().count())
                    .collect();
                assert_eq!(da_figura, *linha, "peça {nome}, linha {i}");
            }
            casas_cheias(forma).into_iter().collect()
        })
        .collect();
    // Força bruta: todas as coberturas completas (girando e virando) e a peça sobre a casa marcada em cada uma.
    let coberturas = pecas_cobrem(&regiao, &pecas, true, true);
    assert_eq!(coberturas.len(), 2, "a solução diz que há 2 coberturas");
    let sob_a_estrela: Vec<Vec<usize>> = coberturas
        .iter()
        .map(|c| (0..5).filter(|&k| c[k].contains(&estrela)).collect())
        .collect();
    let certa = so_um(
        sob_a_estrela
            .iter()
            .map(|v| so_um(v.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    );
    assert_eq!(NOMES[certa], "L");
    // Regra do erro: entre as peças erradas, a que mais vezes entra numa cobertura parcial de 4 peças (16 casas) sobre a
    // casa marcada; nenhuma delas fecha a região.
    let colocs: Vec<Vec<BTreeSet<Pos>>> = pecas
        .iter()
        .map(|peca| colocacoes(&regiao, peca, true, true))
        .collect();
    let parciais_com = |k: usize| -> usize {
        let outras: Vec<usize> = (0..5).filter(|&j| j != k).collect();
        colocs[k]
            .iter()
            .filter(|c| c.contains(&estrela))
            .map(|c| {
                outras
                    .iter()
                    .map(|omitida| {
                        let usar: Vec<usize> =
                            outras.iter().copied().filter(|j| j != omitida).collect();
                        empacota(&colocs, &usar, c)
                    })
                    .sum::<usize>()
            })
            .sum()
    };
    let contagens: Vec<(usize, usize)> = (0..5)
        .filter(|&k| k != certa)
        .map(|k| (parciais_com(k), k))
        .collect();
    assert!(
        contagens.iter().all(|c| c.0 > 0),
        "toda peça errada entra numa cobertura parcial"
    );
    let mais_parciais = contagens.iter().map(|c| c.0).max().expect("peças erradas");
    let tentadora = so_um(
        contagens
            .iter()
            .filter(|c| c.0 == mais_parciais)
            .map(|c| c.1)
            .collect(),
    );
    assert_eq!(NOMES[tentadora], "T");
    let itens: Vec<(&str, usize, Option<&str>)> = ["L", "T", "O", "I", "S"]
        .iter()
        .map(|t| {
            let k = NOMES.iter().position(|n| n == t).expect("peça");
            (*t, k, (k == tentadora).then_some("e-encaixa-por-partes"))
        })
        .collect();
    confere_formulas(&p, &itens, |&k| k == certa);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &["20 casas", "4 casas cada", "I, O, T, L e S"]);
}

#[test]
fn q12_casa_nunca_visitada() {
    const LINHAS: usize = 3;
    const COLUNAS: usize = 5;
    let (q, p) = questao(12);
    // O quadriculado é o dado: cada casa é "[ n s]", com o número n e a seta s.
    let mut seta_da_casa: Vec<char> = Vec::new();
    for (r, linha) in figura_da(&q).lines().enumerate() {
        for (c, casa) in linha
            .split(']')
            .filter(|t| !t.trim().is_empty())
            .enumerate()
        {
            let partes: Vec<&str> = casa
                .trim_start_matches([' ', '['])
                .split_whitespace()
                .collect();
            assert_eq!(partes[0].parse::<usize>().ok(), Some(r * COLUNAS + c + 1));
            seta_da_casa.push(partes[1].chars().next().expect("seta"));
        }
    }
    assert_eq!(seta_da_casa.len(), LINHAS * COLUNAS);
    // Onde a seta da casa `i` (de 0) leva; `None` se sair do quadriculado.
    let proxima = |i: usize| -> Option<usize> {
        let (r, c) = ((i / COLUNAS) as i32, (i % COLUNAS) as i32);
        let (dr, dc) = match seta_da_casa[i] {
            '>' => (0, 1),
            '<' => (0, -1),
            'v' => (1, 0),
            '^' => (-1, 0),
            outra => panic!("seta desconhecida {outra}"),
        };
        let (rr, cc) = (r + dr, c + dc);
        ((0..LINHAS as i32).contains(&rr) && (0..COLUNAS as i32).contains(&cc))
            .then(|| rr as usize * COLUNAS + cc as usize)
    };
    // Nenhuma seta sai do quadriculado.
    assert!((0..LINHAS * COLUNAS).all(|i| proxima(i).is_some()));
    // O caminho a partir de uma casa: segue as setas até voltar a uma casa já visitada.
    let caminho = |inicio: usize| -> Vec<usize> {
        let mut visitadas = vec![inicio];
        while let Some(n) = proxima(*visitadas.last().expect("início")) {
            if visitadas.contains(&n) {
                break;
            }
            visitadas.push(n);
        }
        visitadas
    };
    let todas = LINHAS * COLUNAS;
    const PARTIDA: usize = 8;
    // Força bruta: a peça posta na casa 8 passa por 14 casas, e só uma casa nunca é visitada.
    let passeio = caminho(PARTIDA - 1);
    assert_eq!(passeio.len(), todas - 1);
    let certa = so_um(
        (0..todas)
            .filter(|i| !passeio.contains(i))
            .map(|i| i + 1)
            .collect(),
    );
    // Segundo caminho (o da solução): a casa de fora é aquela para a qual nenhuma seta aponta.
    let alvos: BTreeSet<usize> = (0..todas).filter_map(proxima).collect();
    let sem_seta_para_ela = so_um(
        (0..todas)
            .filter(|i| !alvos.contains(i))
            .map(|i| i + 1)
            .collect(),
    );
    assert_eq!(certa, sem_seta_para_ela);
    // O passeio termina quando a seta volta a uma casa já visitada: a última casa dele é visitada.
    let ultima = *passeio.last().expect("passeio") + 1;
    assert_ne!(ultima, certa);
    assert!(proxima(ultima - 1).is_some_and(|n| passeio.contains(&n)));
    // Regras dos erros: responder a casa de partida e responder a última casa do passeio.
    let alts: Vec<AlternativaNumerica<i64>> = [1_usize, certa, PARTIDA, 12, ultima]
        .iter()
        .map(|&n| {
            let erro = if n == PARTIDA {
                Some("e-responde-a-casa-de-partida")
            } else if n == ultima {
                Some("e-responde-a-ultima-casa")
            } else {
                None
            };
            (n as i64, erro)
        })
        .collect();
    assert!(
        ![1, 12]
            .iter()
            .any(|&n| n == certa || n == PARTIDA || n == ultima)
    );
    confere_alternativas_por(&p, &alts, |v| *v == certa as i64);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["3 linhas", "5 colunas", "casa 8", "15 casas"]);
}

#[test]
fn q13_numero_errado_do_tabuleiro() {
    let (q, p) = questao(13);
    let t: Vec<Vec<i64>> = figura_da(&q)
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|n| n.parse().expect("número"))
                .collect()
        })
        .collect();
    assert_eq!(t.len(), 3);
    let soma_linha = |t: &[Vec<i64>], r: usize| -> i64 { t[r].iter().sum() };
    let soma_coluna = |t: &[Vec<i64>], c: usize| -> i64 { t.iter().map(|l| l[c]).sum() };
    let iguais = |somas: Vec<i64>| somas.windows(2).all(|j| j[0] == j[1]);
    // Trocar só a casa (r, c) por `v`: as somas das linhas e das colunas ficam iguais?
    let conserta = |r: usize, c: usize, v: i64| -> (bool, bool) {
        let mut u = t.clone();
        u[r][c] = v;
        (
            iguais((0..3).map(|i| soma_linha(&u, i)).collect()),
            iguais((0..3).map(|i| soma_coluna(&u, i)).collect()),
        )
    };
    // Por força bruta, valor de 1 a 60: a casa que iguala linhas e colunas ao mesmo tempo.
    let tudo = |r: usize, c: usize| (1..=60).any(|v| conserta(r, c, v) == (true, true));
    let so_linhas = |r: usize, c: usize| {
        (1..=60).any(|v| conserta(r, c, v).0) && !(1..=60).any(|v| conserta(r, c, v).1)
    };
    let so_colunas = |r: usize, c: usize| {
        (1..=60).any(|v| conserta(r, c, v).1) && !(1..=60).any(|v| conserta(r, c, v).0)
    };
    let casa_errada = so_um(
        (0..3)
            .flat_map(|r| (0..3).map(move |c| (r, c)))
            .filter(|&(r, c)| tudo(r, c))
            .collect(),
    );
    let correta = t[casa_errada.0][casa_errada.1];
    // Segundo caminho (o da solução): a linha e a coluna de soma diferente das outras se cruzam na casa errada.
    let diferente = |somas: Vec<i64>| -> usize {
        so_um(
            (0..3)
                .filter(|&i| somas.iter().filter(|s| **s == somas[i]).count() == 1)
                .collect(),
        )
    };
    let linha = diferente((0..3).map(|i| soma_linha(&t, i)).collect());
    let coluna = diferente((0..3).map(|i| soma_coluna(&t, i)).collect());
    assert_eq!((linha, coluna), casa_errada);
    // Regras dos erros: casa cuja troca iguala só as linhas ou só as colunas. Os números do tabuleiro são todos
    // diferentes, então o valor da alternativa diz a casa.
    let valores: BTreeSet<i64> = t.iter().flatten().copied().collect();
    assert_eq!(valores.len(), 9);
    let onde = |valor: i64| -> (usize, usize) {
        so_um(
            (0..3)
                .flat_map(|r| (0..3).map(move |c| (r, c)))
                .filter(|&(r, c)| t[r][c] == valor)
                .collect(),
        )
    };
    let alts: Vec<AlternativaNumerica<i64>> = [correta, 18, 10, 17, 15]
        .iter()
        .map(|&v| {
            let (r, c) = onde(v);
            let erro = if so_linhas(r, c) {
                Some("e-confere-so-as-linhas")
            } else if so_colunas(r, c) {
                Some("e-confere-so-as-colunas")
            } else {
                None
            };
            (v, erro)
        })
        .collect();
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["3 por 3", "três linhas", "três colunas"]);
}

#[test]
fn q14_cubinhos_pintados() {
    const LADO: i64 = 4;
    const ARESTAS: i64 = 12;
    let (_, p) = questao(14);
    // Força bruta: para cada um dos 64 cubinhos, as faces que ficam na borda do cubo (as pintadas de azul).
    let cubinhos: Vec<i64> = (0..LADO)
        .flat_map(|x| (0..LADO).flat_map(move |y| (0..LADO).map(move |z| (x, y, z))))
        .map(|(x, y, z)| {
            [x, y, z]
                .iter()
                .filter(|&&v| v == 0 || v == LADO - 1)
                .count() as i64
        })
        .collect();
    assert_eq!(cubinhos.len() as i64, LADO * LADO * LADO);
    let com = |faces: i64| cubinhos.iter().filter(|&&f| f == faces).count() as i64;
    let correta = com(2);
    // Segundo caminho (o da solução): 12 arestas, cada uma com os cubinhos do meio (sem os dois dos cantos).
    assert_eq!(correta, ARESTAS * (LADO - 2));
    // Regras dos erros.
    let cantos = com(3);
    let de_fora = cubinhos.iter().filter(|&&f| f >= 1).count() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (ARESTAS, Some("e-uma-por-aresta")),
        (correta, None),
        (correta + cantos, Some("e-inclui-os-cantos")),
        (ARESTAS * LADO, Some("e-quatro-por-aresta")),
        (de_fora, Some("e-todos-de-fora")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["64 cubinhos", "exatamente 2 faces azuis"]);
}

#[test]
fn q15_figurinhas_frente_e_verso() {
    const MOSTRADOS: [i64; 4] = [21, 22, 26, 23];
    let (q, p) = questao(15);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    // A frente e o verso (como se vê depois de virar a cartela) saem da figura: 2 linhas de 3 + 3 números.
    let (frente, verso): (Vec<Vec<i64>>, Vec<Vec<i64>>) = (1..=2)
        .map(|i| {
            let n: Vec<i64> = linhas[i]
                .split_whitespace()
                .map(|n| n.parse().expect("número"))
                .collect();
            assert_eq!(n.len(), 6);
            (n[..3].to_vec(), n[3..].to_vec())
        })
        .unzip();
    // A figurinha (r, c) tem a frente `frente[r][c]` e, atrás, o número que a figura do verso põe na linha trocada
    // (`vira`: a cartela foi virada de baixo para cima) ou, no erro, na mesma linha.
    let soma_das_frentes = |vira: bool| -> i64 {
        let figurinhas: Vec<(usize, usize)> =
            (0..2).flat_map(|r| (0..3).map(move |c| (r, c))).collect();
        let atras = |(r, c): (usize, usize)| verso[if vira { 1 - r } else { r }][c];
        MOSTRADOS
            .iter()
            .map(|v| {
                let (r, c) = so_um(
                    figurinhas
                        .iter()
                        .copied()
                        .filter(|&k| atras(k) == *v)
                        .collect(),
                );
                frente[r][c]
            })
            .sum()
    };
    let correta = soma_das_frentes(true);
    let sem_trocar = soma_das_frentes(false);
    assert_ne!(correta, sem_trocar);
    // Segundo caminho (o da solução): a figurinha 14 tem o 21 atrás, a 15 tem o 22, a 16 tem o 23, a 13 tem o 26.
    assert_eq!(correta, 14 + 15 + 13 + 16);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (sem_trocar, Some("e-sem-trocar-cima-e-baixo")),
        (54, None),
        (55, None),
        (56, None),
        (correta, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "11 a 16",
            "21 a 26",
            "6 figurinhas",
            "de baixo para cima",
            "21, 22, 26 e 23",
        ],
    );
}

#[test]
fn q16_trens_de_brinquedo() {
    const CORES: [&str; 4] = ["vermelho", "azul", "verde", "amarelo"];
    let (_, p) = questao(16);
    // Força bruta: toda fila de 2 ou de 3 vagões de cores diferentes, com a ordem contando.
    let trens = |tamanho: usize| -> i64 {
        combinacoes(&CORES, tamanho)
            .iter()
            .map(|c| permutacoes(c).len() as i64)
            .sum()
    };
    let correta = trens(2) + trens(3);
    // Segundo caminho (o da solução): 4 × 3 e 4 × 3 × 2.
    let produto = |k: usize| -> i64 { (0..k).map(|i| (CORES.len() - i) as i64).product() };
    assert_eq!(correta, produto(2) + produto(3));
    // Regras dos erros: sem a ordem (combinações), só um tamanho, e cor repetida.
    let sem_ordem = (combinacoes(&CORES, 2).len() + combinacoes(&CORES, 3).len()) as i64;
    let com_repeticao = (tuplas(&[CORES.len(); 2]).len() + tuplas(&[CORES.len(); 3]).len()) as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (sem_ordem, Some("e-ordem-nao-importa")),
        (trens(2), Some("e-esquece-um-caso")),
        (trens(3), Some("e-esquece-um-caso")),
        (correta, None),
        (com_repeticao, Some("e-repete-a-cor")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["2 ou 3 vagões", "quatro de cores diferentes"]);
}
