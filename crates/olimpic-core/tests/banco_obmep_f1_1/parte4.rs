//! Questões 16 a 20: robô nos canos de um prisma, escada, camisetas e mentiras, lâmpadas e caminhos na malha.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::{confere_erros_ligados, questao, sem_sufixo};

/// O prisma de base pentagonal: o vértice `(i, b)` é o `i`-ésimo da base `b` (0 de baixo, 1 de cima).
type Vertice = (usize, usize);

fn vizinhos((i, b): Vertice) -> [Vertice; 3] {
    [((i + 1) % 5, b), ((i + 4) % 5, b), (i, 1 - b)]
}

/// Os percursos de `k` canos (arestas) a partir de `v`, sem repetir cano: cada um é a lista de junções visitadas.
fn passeios(v: Vertice, k: usize) -> Vec<Vec<Vertice>> {
    fn anda(atual: Vec<Vertice>, k: usize, saida: &mut Vec<Vec<Vertice>>) {
        if atual.len() == k + 1 {
            saida.push(atual);
            return;
        }
        let aqui = *atual.last().expect("ao menos a partida");
        for w in vizinhos(aqui) {
            let usada = atual
                .windows(2)
                .any(|j| (j[0] == aqui && j[1] == w) || (j[0] == w && j[1] == aqui));
            if !usada {
                let mut mais = atual.clone();
                mais.push(w);
                anda(mais, k, saida);
            }
        }
    }
    let mut saida = Vec::new();
    anda(vec![v], k, &mut saida);
    saida
}

#[test]
fn q16_robo_nos_canos() {
    const CANOS: usize = 4;
    let (_, p) = questao(16);
    let vertices: Vec<Vertice> = (0..2).flat_map(|b| (0..5).map(move |i| (i, b))).collect();
    let finais = |v: Vertice, k: usize| -> BTreeSet<Vertice> {
        passeios(v, k)
            .iter()
            .map(|c| *c.last().expect("fim"))
            .collect()
    };
    // O prisma é igual visto de qualquer junção: a conta vale para todas.
    let correta = so_um(
        vertices
            .iter()
            .map(|v| finais(*v, CANOS).len() as i64)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    );
    // A solução diz que só a junção acima da de partida não é alcançada.
    let alcancadas = finais((0, 0), CANOS);
    let fora: Vec<Vertice> = vertices
        .iter()
        .copied()
        .filter(|v| !alcancadas.contains(v))
        .collect();
    assert_eq!(fora, [(0, 1)]);
    // Regras dos erros.
    let um_cano_a_menos = finais((0, 0), CANOS - 1).len() as i64;
    let todas_as_juncoes = vertices.len() as i64;
    let conta_os_percursos = passeios((0, 0), CANOS).len() as i64;
    assert_eq!(conta_os_percursos, 3 * 2 * 2 * 2);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (um_cano_a_menos, Some("e-tres-canos")),
        (todas_as_juncoes, Some("e-todas-as-juncoes")),
        (correta, None),
        (conta_os_percursos, Some("e-conta-os-percursos")),
        (8, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["pentágonos", "4 canos"]);
}

#[test]
fn q17_escada() {
    // Os degraus, de cima para baixo e da esquerda para a direita: (largura, altura) em cm.
    const DEGRAUS: [(i64, i64); 4] = [(2, 3), (4, 2), (3, 4), (5, 1)];
    let (q, p) = questao(17);
    let largura: i64 = DEGRAUS.iter().map(|d| d.0).sum();
    let altura: i64 = DEGRAUS.iter().map(|d| d.1).sum();
    // A figura marca só as medidas totais e tem uma linha por centímetro de altura (mais a da base e a das medidas).
    let figura = q.figura.as_deref().expect("a questão tem figura");
    assert!(figura.contains(&format!("{largura} cm")) && figura.contains(&format!("{altura} cm")));
    assert_eq!(figura.lines().count() as i64, altura + 2);
    // Força bruta: anda pelo contorno do polígono, vértice a vértice, e soma os lados.
    let (mut x, mut y) = (0, 0);
    let mut vertices = vec![(x, y)];
    for (l, a) in DEGRAUS {
        x += l;
        vertices.push((x, y));
        y += a;
        vertices.push((x, y));
    }
    vertices.extend([(largura, altura), (0, altura)]);
    let lado = |a: (i64, i64), b: (i64, i64)| (a.0 - b.0).abs() + (a.1 - b.1).abs();
    let correta: i64 = (0..vertices.len())
        .map(|i| lado(vertices[i], vertices[(i + 1) % vertices.len()]))
        .sum();
    // Segundo caminho: o retângulo que envolve a figura.
    assert_eq!(correta, 2 * (largura + altura));
    // Regras dos erros.
    let meio_contorno = largura + altura;
    let area = largura * altura;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (meio_contorno, Some("e-meio-contorno")),
        (correta, None),
        (44, None),
        (56, None),
        (area, Some("e-area")),
    ];
    let p = sem_sufixo(&p, " cm");
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["4 degraus"]);
}

#[test]
fn q18_camisetas_e_mentiras() {
    const PESSOAS: [&str; 4] = ["Davi", "Lia", "Rui", "Tom"];
    let (davi, lia, rui, tom) = (0, 1, 2, 3);
    // Cores: 0 azul, 1 verde, 2 branca, 3 preta.
    let (azul, verde, branca, preta) = (0, 1, 2, 3);
    let (_, p) = questao(18);
    // Cada fala, dada a cor de cada pessoa (`cor[pessoa]`).
    let falas: [fn(&[usize]) -> bool; 4] =
        [|c| c[2] != 2, |c| c[3] == 1, |c| c[1] == 2, |c| c[2] == 0];
    let distribuicoes = permutacoes(&[azul, verde, branca, preta]);
    // `mente_o_de_azul`: só quem veste azul mente; senão todos dizem a verdade.
    let solucoes = |mente_o_de_azul: bool| -> Vec<Vec<usize>> {
        distribuicoes
            .iter()
            .filter(|c| (0..4).all(|q| falas[q](c) == !(mente_o_de_azul && c[q] == azul)))
            .cloned()
            .collect()
    };
    let de_preta = |c: &[usize]| c.iter().position(|x| *x == preta).expect("alguém de preta");
    let unica = so_um(solucoes(true));
    let correta = de_preta(&unica);
    assert_eq!(correta, lia);
    // Segundo caminho (o da solução): testar cada pessoa como a de azul; só Rui não leva a contradição.
    let possiveis: Vec<usize> = (0..4)
        .filter(|&q| solucoes(true).iter().any(|c| c[q] == azul))
        .collect();
    assert_eq!(possiveis, [rui]);
    assert_eq!(unica, {
        let mut c = vec![0; 4];
        c[davi] = branca;
        c[lia] = preta;
        c[rui] = azul;
        c[tom] = verde;
        c
    });
    // Regra do erro: supõe que ninguém mente.
    let todos_verdade = de_preta(&so_um(solucoes(false)));
    // As alternativas, na ordem: quatro nomes e "Não dá para saber" (que não é ninguém).
    let ordem = [
        (PESSOAS[davi], davi),
        (PESSOAS[tom], tom),
        (PESSOAS[rui], rui),
        ("Não dá para saber", 99),
        (PESSOAS[lia], lia),
    ];
    let itens: Vec<(&str, usize, Option<&str>)> = ordem
        .iter()
        .map(|&(n, x)| {
            (
                n,
                x,
                (x == todos_verdade).then_some("e-todos-dizem-verdade"),
            )
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 1);
    confere_formulas(&p, &itens, |x| *x == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(&p, &PESSOAS);
}

#[test]
fn q19_lampadas_e_ficha() {
    const LAMPADAS: usize = 10;
    const PARADAS: usize = 50;
    let (_, p) = questao(19);
    // Força bruta: a ficha anda de uma em uma lâmpada, vai e volta, e aperta o interruptor de cada parada.
    let acesas_apos = |paradas: usize, volta: bool| -> i64 {
        let mut acesa = [false; LAMPADAS + 1];
        let (mut pos, mut sobe) = (1, true);
        for _ in 0..paradas {
            acesa[pos] = !acesa[pos];
            if sobe {
                if pos == LAMPADAS && volta {
                    sobe = false;
                    pos -= 1;
                } else if pos == LAMPADAS {
                    pos = 1;
                } else {
                    pos += 1;
                }
            } else if pos == 1 {
                sobe = true;
                pos = 2;
            } else {
                pos -= 1;
            }
        }
        acesa.iter().filter(|a| **a).count() as i64
    };
    let correta = acesas_apos(PARADAS, true);
    // Segundo caminho (o da solução): o percurso se repete a cada 2 × (10 − 1) paradas, e a lâmpada fica acesa se foi
    // apertada um número ímpar de vezes.
    let periodo = 2 * (LAMPADAS - 1);
    let percurso: Vec<usize> = (1..=LAMPADAS).chain((2..LAMPADAS).rev()).collect();
    assert_eq!(percurso.len(), periodo);
    let mut apertos = [0_usize; LAMPADAS + 1];
    for i in 0..PARADAS {
        apertos[percurso[i % periodo]] += 1;
    }
    let por_paridade = apertos.iter().filter(|a| **a % 2 == 1).count() as i64;
    assert_eq!(correta, por_paridade);
    // Regras dos erros.
    let apagadas = LAMPADAS as i64 - correta;
    let sem_volta = acesas_apos(PARADAS, false);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (apagadas, Some("e-conta-as-apagadas")),
        (5, None),
        (sem_volta, Some("e-sem-volta")),
        (3, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["Dez lâmpadas", "50 paradas"]);
}

/// Coeficiente binomial C(n, k).
fn binomial(n: u64, k: u64) -> u64 {
    (1..=k).fold(1, |acc, i| acc * (n - k + i) / i)
}

#[test]
fn q20_caminhos_na_malha() {
    const LARGURA: i64 = 5;
    const ALTURA: i64 = 3;
    const P: (i64, i64) = (1, 1);
    const Q: (i64, i64) = (4, 2);
    let (q, p) = questao(20);
    // A figura é a malha do aluno: A, B, P e Q estão nos pontos dos dados (linhas de nós a cada 2 linhas de texto,
    // colunas de nós a cada 4 caracteres).
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let onde = |letra: char| -> (i64, i64) {
        let (linha, texto) = figura
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(letra))
            .unwrap_or_else(|| panic!("a figura não tem {letra}"));
        let coluna = texto.find(letra).expect("coluna");
        ((coluna / 4) as i64, ALTURA - (linha / 2) as i64)
    };
    assert_eq!(
        [onde('A'), onde('B'), onde('P'), onde('Q')],
        [(0, 0), (LARGURA, ALTURA), P, Q]
    );
    // Força bruta: os 56 caminhos (em quais dos 8 passos se sobe) e os pontos por onde cada um passa.
    let passos: Vec<usize> = (0..(LARGURA + ALTURA) as usize).collect();
    let caminhos: Vec<BTreeSet<(i64, i64)>> = combinacoes(&passos, ALTURA as usize)
        .into_iter()
        .map(|sobe| {
            let (mut x, mut y) = (0, 0);
            let mut pontos = BTreeSet::from([(x, y)]);
            for i in &passos {
                if sobe.contains(i) {
                    y += 1;
                } else {
                    x += 1;
                }
                pontos.insert((x, y));
            }
            pontos
        })
        .collect();
    let total = caminhos.len() as i64;
    let por = |ponto: (i64, i64)| caminhos.iter().filter(|c| c.contains(&ponto)).count() as i64;
    let correta = caminhos
        .iter()
        .filter(|c| c.contains(&P) || c.contains(&Q))
        .count() as i64;
    let pelos_dois = caminhos
        .iter()
        .filter(|c| c.contains(&P) && c.contains(&Q))
        .count() as i64;
    // Segundo caminho (o da solução): produtos de binomiais por trecho e subtração do que foi contado duas vezes.
    let trecho = |de: (i64, i64), ate: (i64, i64)| {
        let (dx, dy) = ((ate.0 - de.0) as u64, (ate.1 - de.1) as u64);
        binomial(dx + dy, dy) as i64
    };
    let (a, b) = ((0, 0), (LARGURA, ALTURA));
    let por_p = trecho(a, P) * trecho(P, b);
    let por_q = trecho(a, Q) * trecho(Q, b);
    let ambos = trecho(a, P) * trecho(P, Q) * trecho(Q, b);
    assert_eq!((por(P), por(Q), pelos_dois), (por_p, por_q, ambos));
    assert_eq!(correta, por_p + por_q - ambos);
    assert_eq!(total, trecho(a, b));
    // Regras dos erros.
    let os_que_evitam = total - correta;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (os_que_evitam, Some("e-os-que-evitam")),
        (ambos, Some("e-so-os-dois")),
        (total, Some("e-todos")),
        (correta, None),
        (por_p + por_q, Some("e-soma-sem-descontar")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["5 quadradinhos", "3 de altura"]);
}
