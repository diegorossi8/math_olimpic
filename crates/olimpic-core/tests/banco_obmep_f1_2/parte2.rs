//! Questões 6 a 10: quadrados empilhados, cores de um mapa, retângulo com partes sombreadas, casas em volta de uma praça e painel
//! que repete mensagens.

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::*;
use crate::comum::banco::mesmo_valor;
use crate::comum::figuras::*;
use crate::{Ponto, area_em_fr, confere_erros_ligados, ponto_medio, questao};

/// O lado inteiro de um quadrado de área `area` (procura de 1 em 1).
fn lado_do_quadrado(area: i64) -> i64 {
    so_um((1..=area).filter(|l| l * l == area).collect())
}

#[test]
fn q06_quadrados_empilhados() {
    // Áreas dos três quadrados, de baixo para cima. O 2º fica com o lado esquerdo alinhado ao do 1º; o 3º, com o
    // lado direito alinhado ao do 2º.
    const AREAS: [i64; 3] = [64, 25, 9];
    let (_, p) = questao(6);
    let lados: Vec<i64> = AREAS.iter().map(|&a| lado_do_quadrado(a)).collect();
    // Casas de 1 cm de cada quadrado: (coluna, linha), com a linha 0 no chão. Cada casa guarda o quadrado dela.
    let esquerdas = [0, 0, lados[1] - lados[2]];
    let bases = [0, lados[0], lados[0] + lados[1]];
    let mut casas: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for k in 0..3 {
        for x in esquerdas[k]..esquerdas[k] + lados[k] {
            for y in bases[k]..bases[k] + lados[k] {
                assert!(casas.insert((x, y), k).is_none(), "quadrados se sobrepõem");
            }
        }
    }
    assert_eq!(casas.len() as i64, AREAS.iter().sum::<i64>());
    // Força bruta: cada lado de casa que não tem uma casa da figura do outro lado é contorno; cada lado de casa que
    // tem uma casa de outro quadrado do outro lado é um trecho encostado.
    let vizinhas = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let contorno = casas
        .keys()
        .flat_map(|&(x, y)| vizinhas.iter().map(move |&(dx, dy)| (x + dx, y + dy)))
        .filter(|v| !casas.contains_key(v))
        .count() as i64;
    let encostados: Vec<i64> = (0..3)
        .map(|k| {
            casas
                .iter()
                .filter(|&(_, &dono)| dono == k)
                .flat_map(|(&(x, y), _)| vizinhas.iter().map(move |&(dx, dy)| (x + dx, y + dy)))
                .filter(|v| casas.get(v).is_some_and(|&outro| outro != k))
                .count() as i64
        })
        .collect();
    // Segundo caminho (o da solução): a soma dos perímetros menos os trechos encostados, contados nos dois quadrados.
    let soma_dos_perimetros: i64 = lados.iter().map(|l| 4 * l).sum();
    let trechos: i64 = encostados.iter().sum::<i64>() / 2;
    assert_eq!(trechos, lados[1] + lados[2]);
    let correta = soma_dos_perimetros - 2 * trechos;
    assert_eq!(contorno, correta);
    // Terceiro: o contorno é o do retângulo que a envolve (a figura não tem degrau para dentro).
    let largura = lados[0];
    let altura: i64 = lados.iter().sum();
    assert_eq!(correta, 2 * (largura + altura));
    // Regras dos erros.
    let desconta_so_uma_vez = soma_dos_perimetros - trechos;
    let soma_as_areas: i64 = AREAS.iter().sum();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (desconta_so_uma_vez, Some("e-desconta-so-uma-vez")),
        (soma_dos_perimetros, Some("e-soma-os-perimetros")),
        (72, None),
        (soma_as_areas, Some("e-soma-as-areas")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    assert!(!AREAS.contains(&correta));
    confere_enunciado(
        &p,
        &[
            "de área 64 centímetros quadrados",
            "de área 25 centímetros quadrados",
            "de área 9 centímetros quadrados",
            "lado esquerdo alinhado ao lado esquerdo do 1º",
            "lado direito alinhado ao lado direito do 2º",
        ],
    );
}

#[test]
fn q07_cores_do_mapa() {
    let (q, p) = questao(7);
    // O mapa sai do desenho do JSON: cada letra é uma região; duas regiões são vizinhas se têm um lado de casa em comum.
    let desenho = grade(figura_da(&q));
    assert_eq!(desenho.len(), 5);
    assert!(desenho.iter().all(|l| l.len() == 5));
    let regioes: Vec<char> = desenho
        .iter()
        .flatten()
        .copied()
        .collect::<BTreeSet<char>>()
        .into_iter()
        .collect();
    assert_eq!(regioes, ['M', 'P', 'Q', 'R', 'S', 'T']);
    let mut vizinhas: BTreeSet<(char, char)> = BTreeSet::new();
    for r in 0..5 {
        for c in 0..5 {
            for (dr, dc) in [(0, 1), (1, 0)] {
                let (rr, cc) = (r + dr, c + dc);
                if rr < 5 && cc < 5 && desenho[r][c] != desenho[rr][cc] {
                    let (a, b) = (desenho[r][c], desenho[rr][cc]);
                    vizinhas.insert((a.min(b), a.max(b)));
                }
            }
        }
    }
    // O enunciado diz a vizinhança em palavras: M com as cinco outras e a roda P-Q-R-S-T-P, e mais nenhuma.
    let da_roda = [('P', 'Q'), ('Q', 'R'), ('R', 'S'), ('S', 'T'), ('P', 'T')];
    let do_meio = [('M', 'P'), ('M', 'Q'), ('M', 'R'), ('M', 'S'), ('M', 'T')];
    let esperadas: BTreeSet<(char, char)> = da_roda.iter().chain(&do_meio).copied().collect();
    assert_eq!(vizinhas, esperadas);
    // Força bruta: todas as pinturas com k cores, de 1 a 6 (k elevado a 6 pinturas cada).
    let pinturas_certas = |k: usize| -> usize {
        tuplas(&vec![k; regioes.len()])
            .iter()
            .filter(|cor| {
                vizinhas.iter().all(|&(a, b)| {
                    let indice = |l: char| regioes.iter().position(|&x| x == l).expect("região");
                    cor[indice(a)] != cor[indice(b)]
                })
            })
            .count()
    };
    let por_cores: Vec<usize> = (1..=6).map(pinturas_certas).collect();
    assert_eq!(por_cores, [0, 0, 0, 120, 1200, 6120]);
    let correta = (1..=6)
        .find(|&k| pinturas_certas(k) > 0)
        .expect("alguma pintura") as i64;
    // Segundo caminho (o da solução): a roda tem número ímpar de regiões, então pede 3 cores, e o meio mais 1.
    let roda = regioes.len() as i64 - 1;
    assert_eq!(roda % 2, 1);
    let cores_da_roda = if roda % 2 == 0 { 2 } else { 3 };
    assert_eq!(correta, cores_da_roda + 1);
    // A pintura escrita na solução: P azul, Q verde, R azul, S verde, T amarela e M vermelha.
    let cor = |l: char| match l {
        'P' | 'R' => "azul",
        'Q' | 'S' => "verde",
        'T' => "amarela",
        _ => "vermelha",
    };
    assert!(vizinhas.iter().all(|&(a, b)| cor(a) != cor(b)));
    // Regras dos erros.
    let anel_em_duas_cores = 2 + 1;
    let uma_por_regiao = regioes.len() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (anel_em_duas_cores, Some("e-anel-em-duas-cores")),
        (correta, None),
        (roda, None),
        (uma_por_regiao, Some("e-uma-por-regiao")),
        (7, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "5 × 5 casas",
            "seis regiões",
            "P, Q, R, S e T",
            "(P e Q, Q e R, R e S, S e T, T e P)",
        ],
    );
}

#[test]
fn q08_retangulo_sombreado() {
    // Retângulo de 8 por 6 com A em cima à esquerda; E e F são os pontos médios de AB e de DC.
    const LARGURA: i64 = 8;
    const ALTURA: i64 = 6;
    let (_, p) = questao(8);
    let (a, b, c, d): (Ponto, Ponto, Ponto, Ponto) =
        ((0, ALTURA), (LARGURA, ALTURA), (LARGURA, 0), (0, 0));
    let (e, f) = (ponto_medio(a, b), ponto_medio(d, c));
    // As diagonais de um retângulo se cruzam no ponto médio de cada uma.
    let (pp, qq) = (ponto_medio(a, f), ponto_medio(e, c));
    assert_eq!(pp, ponto_medio(e, d));
    assert_eq!(qq, ponto_medio(b, f));
    // Força bruta: a área de cada parte pelo cadarço e pela contagem de pontos da malha (teorema de Pick).
    let triangulo_apd = area_em_fr(&[a, pp, d]);
    let losango = area_em_fr(&[pp, e, qq, f]);
    let correta = (triangulo_apd + losango).inteiro();
    assert_eq!(correta, 18);
    // Segundo caminho (o da solução): cada retângulo menor, de área 24, se divide pelas diagonais em 4 triângulos de
    // mesma área, e o sombreado ocupa 3 deles.
    let esquerdo = [(a, e), (e, f), (f, d), (d, a)];
    let direito = [(e, b), (b, c), (c, f), (f, e)];
    let triangulos_do_esquerdo: Vec<Fr> = esquerdo
        .iter()
        .map(|&(u, v)| area_em_fr(&[u, v, pp]))
        .collect();
    let triangulos_do_direito: Vec<Fr> = direito
        .iter()
        .map(|&(u, v)| area_em_fr(&[u, v, qq]))
        .collect();
    let um_quarto = area_em_fr(&[a, e, f, d]) / Fr::de(4);
    assert!(
        triangulos_do_esquerdo
            .iter()
            .chain(&triangulos_do_direito)
            .all(|&t| t == um_quarto)
    );
    assert_eq!((um_quarto * Fr::de(3)).inteiro(), correta);
    // Regras dos erros: o losango contado como um só triângulo; a metade esquecida em cada um dos três triângulos
    // (base × altura em vez de base × altura ÷ 2).
    let triangulo_pef = area_em_fr(&[pp, e, f]);
    assert_eq!(triangulo_pef + area_em_fr(&[qq, e, f]), losango);
    let losango_como_um_triangulo = (triangulo_apd + triangulo_pef).inteiro();
    let sem_a_metade = (Fr::de(2) * (triangulo_apd + losango)).inteiro();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (9, None),
        (
            losango_como_um_triangulo,
            Some("e-losango-como-um-triangulo"),
        ),
        (15, None),
        (correta, None),
        (sem_a_metade, Some("e-esquece-a-metade")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    assert!(![LARGURA, ALTURA].contains(&correta));
    confere_enunciado(
        &p,
        &[
            "8 cm de largura por 6 cm de altura",
            "O ponto E é o meio do lado AB",
            "o ponto F é o meio do lado DC",
            "as diagonais AF e ED se cruzam em P",
            "as diagonais EC e BF se cruzam em Q",
            "o triângulo APD e o losango PEQF",
        ],
    );
}

#[test]
fn q09_casas_em_roda() {
    const NUMEROS: [i64; 7] = [0, 2, 1, 1, 1, 0, 1];
    let (_, p) = questao(9);
    let n = NUMEROS.len();
    // Força bruta: as 2^7 maneiras de pôr cachorros; cada casa conta os cachorros das suas duas vizinhas.
    let todas = tuplas(&vec![2; n]);
    assert_eq!(todas.len(), 128);
    let cumpre = |cachorros: &Vec<usize>| {
        (0..n).all(|i| (cachorros[(i + n - 1) % n] + cachorros[(i + 1) % n]) as i64 == NUMEROS[i])
    };
    let possiveis: Vec<Vec<usize>> = todas.into_iter().filter(cumpre).collect();
    assert!(!possiveis.is_empty(), "o cenário do enunciado existe");
    let correta = mesmo_valor(possiveis.iter().map(|e| e.iter().sum::<usize>() as i64));
    // Segundo caminho (o da solução): cada cachorro é contado por duas casas, então a soma dos números é o dobro.
    let soma: i64 = NUMEROS.iter().sum();
    assert_eq!(soma % 2, 0);
    assert_eq!(correta, soma / 2);
    // O cenário escrito na solução: cachorro nas 1ª, 3ª e 4ª casas.
    assert!(possiveis.contains(&vec![1, 0, 1, 1, 0, 0, 0]));
    assert!(!NUMEROS.contains(&correta));
    // Regras dos erros.
    let casas_com_numero = NUMEROS.iter().filter(|&&x| x != 0).count() as i64;
    let soma_dos_numeros = soma;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (0, None),
        (1, None),
        (correta, None),
        (casas_com_numero, Some("e-conta-casas-com-numero")),
        (soma_dos_numeros, Some("e-soma-os-numeros")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(
        &p,
        &[
            "Sete casas",
            format!("um número: {}", lista(&NUMEROS, "e")).as_str(),
            "duas vizinhas",
        ],
    );
}

#[test]
fn q10_painel_de_mensagens() {
    // Mensagem e duração em segundos; ligou às 9h00 mostrando a primeira, e a pergunta é sobre as 9h21.
    const MENSAGENS: [(&str, i64); 5] = [
        ("Oferta", 20),
        ("Bom dia", 10),
        ("Aberto", 15),
        ("Promoção", 10),
        ("Bem-vindo", 25),
    ];
    const MINUTOS: i64 = 21;
    let (_, p) = questao(10);
    let instante = MINUTOS * 60;
    let ciclo: i64 = MENSAGENS.iter().map(|m| m.1).sum();
    // Força bruta: segundo a segundo, da ligação até o instante pedido.
    let (mut indice, mut restante) = (0, MENSAGENS[0].1);
    for _ in 0..instante {
        restante -= 1;
        if restante == 0 {
            indice = (indice + 1) % MENSAGENS.len();
            restante = MENSAGENS[indice].1;
        }
    }
    let correta = MENSAGENS[indice].0;
    // Segundo caminho (o da solução): o resto da divisão pelo ciclo e as somas acumuladas das durações.
    let (voltas, resto) = (instante / ciclo, instante % ciclo);
    assert_eq!((ciclo, voltas, resto), (80, 15, 60));
    let em = |segundo: i64| {
        let mut acumulado = 0;
        MENSAGENS
            .iter()
            .find(|m| {
                acumulado += m.1;
                segundo < acumulado
            })
            .expect("segundo dentro do ciclo")
            .0
    };
    assert_eq!(em(resto), correta);
    // O instante cai no meio de uma mensagem, não na troca.
    let limites: Vec<i64> = MENSAGENS
        .iter()
        .scan(0, |s, m| {
            *s += m.1;
            Some(*s)
        })
        .collect();
    assert!(!limites.contains(&resto));
    // Regras dos erros: o quociente no lugar do resto; as 5 mensagens tomadas como de mesma duração.
    let quociente_no_lugar_do_resto = em(voltas);
    let duracoes_iguais = MENSAGENS[(resto / (ciclo / MENSAGENS.len() as i64)) as usize].0;
    let itens: Vec<(&str, &str, Option<&str>)> = MENSAGENS
        .iter()
        .map(|&(nome, _)| {
            let erro = if nome == quociente_no_lugar_do_resto {
                Some("e-quociente-no-lugar-do-resto")
            } else if nome == duracoes_iguais {
                Some("e-duracoes-iguais")
            } else {
                None
            };
            (nome, nome, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 2);
    confere_formulas(&p, &itens, |nome| *nome == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    let duracoes: Vec<String> = MENSAGENS
        .iter()
        .map(|(nome, s)| format!("{nome} por {s} segundos"))
        .collect();
    let mut dados: Vec<&str> = duracoes.iter().map(String::as_str).collect();
    dados.extend(["9h00", "9h21"]);
    confere_enunciado(&p, &dados);
}
