//! Questões 1 a 8 (3 pontos): torneiras sobre baldes, andaime com escadas, bloco de um quadriculado de cores, trilha com
//! escala, folha transparente dobrada, torres de vasos, mapa de pilhas de cubos e adesivos colados numa fita.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::comum::aulas::*;
use crate::comum::figuras::{figura_da, grade};
use crate::{
    Grade, alternativas_em_ordem, confere_erros_ligados, confere_numericas, espelha_colunas,
    grade_compacta, questao,
};

#[test]
fn q01_torneiras_e_baldes() {
    // Copos de água de cada balde: são os dados da figura (um # por copo).
    const COPOS: [(char, usize); 5] = [('P', 4), ('Q', 10), ('R', 6), ('S', 8), ('T', 7)];
    let (q, p) = questao(1);
    let lidos: Vec<(char, usize)> = figura_da(&q)
        .lines()
        .map(|l| {
            (
                l.chars().next().expect("nome da torneira"),
                l.matches('#').count(),
            )
        })
        .collect();
    assert_eq!(lidos, COPOS);
    // Mesma vazão e mesmo começo: o tempo aberta é proporcional à água (1 copo por minuto, por exemplo).
    // Força bruta: a única torneira à qual nenhuma outra ganha em menos água.
    let menos_tempo = so_um(
        COPOS
            .iter()
            .filter(|&&(_, c)| COPOS.iter().all(|&(_, d)| d >= c))
            .map(|&(n, _)| n)
            .collect(),
    );
    // Segundo caminho: ordenar pela água; a primeira é a de P, e a segunda tem estritamente mais.
    let mut ordenadas = COPOS.to_vec();
    ordenadas.sort_by_key(|&(_, c)| c);
    assert_eq!(ordenadas[0].0, menos_tempo);
    assert!(ordenadas[0].1 < ordenadas[1].1);
    // Regra do erro: a torneira de balde mais cheio, lida como a que parou primeiro.
    let mais_agua = so_um(
        COPOS
            .iter()
            .filter(|&&(_, c)| COPOS.iter().all(|&(_, d)| d <= c))
            .map(|&(n, _)| n)
            .collect(),
    );
    let itens: Vec<(&str, char, Option<&str>)> = ["P", "Q", "R", "S", "T"]
        .iter()
        .map(|t| {
            let n = t.chars().next().expect("nome");
            (*t, n, (n == mais_agua).then_some("e-escolhe-a-maior"))
        })
        .collect();
    confere_formulas(&p, &itens, |&n| n == menos_tempo);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "Cinco torneiras",
            "mesma quantidade de água",
            "por menos tempo",
        ],
    );
}

#[test]
fn q02_andaime_e_escadas() {
    let (q, p) = questao(2);
    let g = grade(figura_da(&q));
    assert_eq!(g.len(), 7, "4 andares de piso e 3 faixas de escadas");
    let largura = g.iter().map(Vec::len).max().expect("figura");
    let casa = |r: usize, c: usize| g[r].get(c).copied().unwrap_or(' ');
    let piso = |ch: char| matches!(ch, '=' | 'B' | 'F');
    // Trechos de piso: sequências contínuas de casas de piso nas linhas pares (um buraco separa dois trechos).
    let mut trecho_de: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut trechos = 0;
    for r in (0..g.len()).step_by(2) {
        let mut c = 0;
        while c < largura {
            if piso(casa(r, c)) {
                while c < largura && piso(casa(r, c)) {
                    trecho_de.insert((r, c), trechos);
                    c += 1;
                }
                trechos += 1;
            } else {
                c += 1;
            }
        }
    }
    // Cada escada (H, nas linhas ímpares) liga o trecho de cima ao de baixo, na mesma coluna: (de cima, de baixo).
    let mut escadas: Vec<(usize, usize)> = Vec::new();
    for r in (1..g.len()).step_by(2) {
        for c in (0..largura).filter(|&c| casa(r, c) == 'H') {
            let em = |linha: usize| {
                *trecho_de
                    .get(&(linha, c))
                    .unwrap_or_else(|| panic!("a escada da coluna {c} não toca o piso"))
            };
            escadas.push((em(r - 1), em(r + 1)));
        }
    }
    let onde = |ch: char| -> (usize, usize) {
        so_um(
            trecho_de
                .keys()
                .filter(|&&(r, c)| casa(r, c) == ch)
                .copied()
                .collect(),
        )
    };
    let (linha_b, linha_f) = (onde('B').0, onde('F').0);
    let (inicio, fim) = (trecho_de[&onde('B')], trecho_de[&onde('F')]);
    // Busca em largura no grafo de trechos: cada escada usada é um passo.
    let alcance = |sobe_so: bool| -> Option<i64> {
        let mut dist: BTreeMap<usize, i64> = BTreeMap::from([(inicio, 0)]);
        let mut fila = VecDeque::from([inicio]);
        while let Some(t) = fila.pop_front() {
            for &(cima, baixo) in &escadas {
                let vizinho = if t == baixo {
                    Some(cima)
                } else if t == cima && !sobe_so {
                    Some(baixo)
                } else {
                    None
                };
                if let Some(v) = vizinho.filter(|v| !dist.contains_key(v)) {
                    dist.insert(v, dist[&t] + 1);
                    fila.push_back(v);
                }
            }
        }
        dist.get(&fim).copied()
    };
    let correta = alcance(false).expect("há caminho até a caixa");
    // Só subindo não se chega: o caminho obriga a descer uma escada.
    assert_eq!(alcance(true), None);
    // Segundo caminho: todos os caminhos simples de trechos (busca em profundidade); o menor tem o mesmo número.
    fn caminhos(
        t: usize,
        fim: usize,
        escadas: &[(usize, usize)],
        visitados: &mut Vec<usize>,
        menor: &mut i64,
    ) {
        if t == fim {
            *menor = (*menor).min(visitados.len() as i64 - 1);
            return;
        }
        for &(cima, baixo) in escadas {
            for (de, para) in [(cima, baixo), (baixo, cima)] {
                if de == t && !visitados.contains(&para) {
                    visitados.push(para);
                    caminhos(para, fim, escadas, visitados, menor);
                    visitados.pop();
                }
            }
        }
    }
    let mut menor = i64::MAX;
    caminhos(inicio, fim, &escadas, &mut vec![inicio], &mut menor);
    assert_eq!(menor, correta);
    // Regras dos erros: sem buracos bastam os andares que separam B de F; ou todas as escadas da figura.
    let sem_buracos = (linha_b as i64 - linha_f as i64).abs() / 2;
    let todas = escadas.len() as i64;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (sem_buracos, Some("e-ignora-os-buracos")),
        (correta, None),
        (9, None),
        (todas, Some("e-conta-todas")),
        (12, None),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &["4 andares", "não pula buracos", "caixa de ferramentas"],
    );
}

/// A cor de cada casa que ainda falta preencher só pode ser uma que falta na linha e na coluna dela: completa a grade
/// pelas casas com uma só cor possível e pelas cores que só cabem numa casa da linha (ou da coluna).
fn deduz(g: &Grade, cores: &[char]) -> Grade {
    let n = g.len();
    let mut g = g.clone();
    let vazia = |ch: char| !cores.contains(&ch);
    loop {
        let mut mudou = false;
        let candidatas = |g: &Grade, r: usize, c: usize| -> Vec<char> {
            cores
                .iter()
                .copied()
                .filter(|&cor| !(0..n).any(|k| g[r][k] == cor) && !(0..n).any(|k| g[k][c] == cor))
                .collect()
        };
        for r in 0..n {
            for c in 0..n {
                if vazia(g[r][c]) {
                    let cs = candidatas(&g, r, c);
                    if cs.len() == 1 {
                        g[r][c] = cs[0];
                        mudou = true;
                    }
                }
            }
        }
        // Cor que só cabe numa casa da linha (ou da coluna).
        for &cor in cores {
            for r in 0..n {
                let lugares: Vec<usize> = (0..n)
                    .filter(|&c| vazia(g[r][c]) && candidatas(&g, r, c).contains(&cor))
                    .collect();
                if lugares.len() == 1 && !(0..n).any(|k| g[r][k] == cor) {
                    g[r][lugares[0]] = cor;
                    mudou = true;
                }
            }
            for c in 0..n {
                let lugares: Vec<usize> = (0..n)
                    .filter(|&r| vazia(g[r][c]) && candidatas(&g, r, c).contains(&cor))
                    .collect();
                if lugares.len() == 1 && !(0..n).any(|k| g[k][c] == cor) {
                    g[lugares[0]][c] = cor;
                    mudou = true;
                }
            }
        }
        if !mudou {
            return g;
        }
    }
}

#[test]
fn q03_bloco_do_quadriculado() {
    const CORES: [char; 4] = ['A', 'V', 'R', 'L'];
    let (q, p) = questao(3);
    let g = grade(figura_da(&q));
    assert!(g.len() == 4 && g.iter().all(|l| l.len() == 4));
    let casas_com = |ch: char| -> Vec<(usize, usize)> {
        (0..4)
            .flat_map(|r| (0..4).map(move |c| (r, c)))
            .filter(|&(r, c)| g[r][c] == ch)
            .collect()
    };
    let (livres, bloco) = (casas_com('.'), casas_com('?'));
    assert_eq!((livres.len(), bloco.len()), (5, 4));
    // Cada linha (ou coluna) tem um copo de cada cor.
    let completo = |cs: Vec<char>| CORES.iter().all(|c| cs.contains(c));
    // Para um bloco: existe preenchimento das casas livres que cumpre as duas regras, só as linhas, só as colunas?
    // (4^5 = 1024 preenchimentos por bloco.)
    let regras = |cores_do_bloco: &[char]| -> (bool, bool, bool) {
        let (mut ambas, mut linhas, mut colunas) = (false, false, false);
        for preenchimento in tuplas(&[4; 5]) {
            let mut h = g.clone();
            for (&(r, c), &cor) in bloco.iter().zip(cores_do_bloco) {
                h[r][c] = cor;
            }
            for (&(r, c), &k) in livres.iter().zip(&preenchimento) {
                h[r][c] = CORES[k];
            }
            let l = (0..4).all(|r| completo(h[r].clone()));
            let col = (0..4).all(|c| completo((0..4).map(|r| h[r][c]).collect()));
            ambas |= l && col;
            linhas |= l;
            colunas |= col;
        }
        (ambas, linhas, colunas)
    };
    // Os 4^4 = 256 blocos possíveis: só um completa o quadriculado.
    let blocos = tuplas(&[4; 4]);
    assert_eq!(blocos.len(), 256);
    let servem: Vec<Vec<char>> = blocos
        .iter()
        .map(|b| b.iter().map(|&k| CORES[k]).collect::<Vec<char>>())
        .filter(|b| regras(b).0)
        .collect();
    let correto = so_um(servem);
    // Segundo caminho (o da solução): cor possível de cada casa, sem tentar blocos.
    let deduzida = deduz(&g, &CORES);
    let deduzido: Vec<char> = bloco.iter().map(|&(r, c)| deduzida[r][c]).collect();
    assert!(
        deduzida.iter().flatten().all(|c| CORES.contains(c)),
        "a dedução não fechou a grade"
    );
    assert_eq!(deduzido, correto);
    // Regras dos erros: bloco que cumpre só as colunas, só as linhas, ou cada regra sozinha mas não as duas.
    let itens: Vec<(&str, Vec<char>, Option<&str>)> = [
        "A V / V R",
        "L R / A V",
        "R V / A L",
        "V L / A V",
        "V R / A V",
    ]
    .iter()
    .map(|t| {
        let cores: Vec<char> = t.chars().filter(|c| CORES.contains(c)).collect();
        let (ambas, linhas, colunas) = regras(&cores);
        let erro = match (ambas, linhas, colunas) {
            (true, ..) => None,
            (false, true, true) => Some("e-linhas-e-colunas-separadas"),
            (false, false, true) => Some("e-so-as-colunas"),
            (false, true, false) => Some("e-so-as-linhas"),
            (false, false, false) => None,
        };
        (*t, cores, erro)
    })
    .collect();
    confere_formulas(&p, &itens, |b| *b == correto);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &["4 linhas e 4 colunas", "um copo de cada cor", "bloco"],
    );
}

#[test]
fn q04_trilha_e_escala() {
    // Passos da trilha (D direita, C cima, B baixo), em lados de casa: até a estrela e depois até o fim.
    const ATE_A_ESTRELA: [(char, usize); 5] = [('D', 2), ('C', 2), ('D', 3), ('B', 3), ('D', 1)];
    const DEPOIS: [(char, usize); 2] = [('C', 1), ('D', 2)];
    const COLUNAS_POR_LADO: usize = 3;
    const LINHAS_POR_LADO: usize = 2;
    let (q, p) = questao(4);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    let (trilha, escala) = (&linhas[..7], linhas[8]);
    assert!(linhas[7].is_empty());
    let g: Grade = trilha.iter().map(|l| l.chars().collect()).collect();
    let casa = |r: usize, c: usize| g.get(r).and_then(|l| l.get(c)).copied().unwrap_or(' ');
    let acha = |ch: char| -> (usize, usize) {
        so_um(
            (0..g.len())
                .flat_map(|r| (0..40).map(move |c| (r, c)))
                .filter(|&(r, c)| casa(r, c) == ch)
                .collect(),
        )
    };
    let (inicio, estrela, fim) = (acha('I'), acha('*'), acha('F'));
    // Segue a trilha desenhada de I até F: de cada ponto, o único traço que não volta atrás.
    let ponto = |ch: char| matches!(ch, '+' | 'I' | '*' | 'F');
    let mut pos = inicio;
    let mut anterior: Option<char> = None;
    let mut passos: Vec<(char, usize)> = Vec::new(); // (direção, lados), juntando os lados seguidos
    let mut lados_ate_a_estrela = None;
    let mut lados = 0;
    while pos != fim {
        let (r, c) = pos;
        let mut opcoes: Vec<(char, (usize, usize))> = Vec::new();
        if casa(r, c + 1) == '-' && casa(r, c + 2) == '-' && ponto(casa(r, c + COLUNAS_POR_LADO)) {
            opcoes.push(('D', (r, c + COLUNAS_POR_LADO)));
        }
        if c >= COLUNAS_POR_LADO && casa(r, c - 1) == '-' && ponto(casa(r, c - COLUNAS_POR_LADO)) {
            opcoes.push(('E', (r, c - COLUNAS_POR_LADO)));
        }
        if r >= LINHAS_POR_LADO && casa(r - 1, c) == '|' && ponto(casa(r - LINHAS_POR_LADO, c)) {
            opcoes.push(('C', (r - LINHAS_POR_LADO, c)));
        }
        if casa(r + 1, c) == '|' && ponto(casa(r + LINHAS_POR_LADO, c)) {
            opcoes.push(('B', (r + LINHAS_POR_LADO, c)));
        }
        let contrario = |d: char| match d {
            'D' => 'E',
            'E' => 'D',
            'C' => 'B',
            _ => 'C',
        };
        opcoes.retain(|&(d, _)| Some(contrario(d)) != anterior);
        let (direcao, proximo) = so_um(opcoes);
        match passos.last_mut() {
            Some((d, n)) if *d == direcao => *n += 1,
            _ => passos.push((direcao, 1)),
        }
        anterior = Some(direcao);
        pos = proximo;
        lados += 1;
        if pos == estrela {
            lados_ate_a_estrela = Some(lados);
        }
    }
    let lados_ate_a_estrela: i64 = lados_ate_a_estrela.expect("a trilha passa pela estrela");
    let esperados: Vec<(char, usize)> = ATE_A_ESTRELA.iter().chain(&DEPOIS).copied().collect();
    assert_eq!(passos, esperados, "a figura não é a trilha do enunciado");
    let total = lados;
    // Segundo caminho: a soma dos passos descritos no enunciado.
    let soma = |passos: &[(char, usize)]| passos.iter().map(|p| p.1 as i64).sum::<i64>();
    assert_eq!(lados_ate_a_estrela, soma(&ATE_A_ESTRELA));
    assert_eq!(total, soma(&esperados));
    // A escala: as marcas (+) da régua delimitam os trechos (um a menos que as marcas) e o último número é os metros.
    let marcas = escala.matches('+').count() as i64;
    let trechos = marcas - 1;
    let metros_da_escala = *numeros_do_texto(escala).last().expect("metros da escala");
    assert_eq!((trechos, metros_da_escala), (5, 30));
    assert_eq!(metros_da_escala % trechos, 0);
    let metros_por_lado = metros_da_escala / trechos;
    let correta = lados_ate_a_estrela * metros_por_lado;
    // Regras dos erros: sem a escala; escala pelas marcas; trilha até o fim.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (lados_ate_a_estrela, Some("e-conta-casas")),
        (
            lados_ate_a_estrela * (metros_da_escala / marcas),
            Some("e-escala-pelas-marcas"),
        ),
        (60, None),
        (correta, None),
        (total * metros_por_lado, Some("e-ate-o-fim")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "5 lados de casa valem 30 metros",
            "2 lados para a direita, 2 para cima, 3 para a direita, 3 para baixo e 1 para a direita",
            "1 lado para cima e 2 para a direita",
        ],
    );
}

#[test]
fn q05_folha_transparente() {
    let (q, p) = questao(5);
    let folha = grade(figura_da(&q));
    assert!(folha.len() == 4 && folha.iter().all(|l| l.len() == 5));
    // Primeiro caminho: cada casa pintada vai para a sua imagem depois da dobra horizontal (a metade de baixo troca de
    // linha, 3 − r, e mantém a coluna).
    let mut dobrada: Grade = vec![vec!['.'; 5]; 2];
    for r in 0..4 {
        for c in 0..5 {
            if folha[r][c] == '#' {
                dobrada[if r < 2 { r } else { 3 - r }][c] = '#';
            }
        }
    }
    // Segundo caminho: as linhas se juntam em pares (1ª com 4ª e 2ª com 3ª), casa a casa.
    let junta = |a: &[char], b: &[char]| -> Vec<char> {
        a.iter()
            .zip(b)
            .map(|(&x, &y)| if x == '#' || y == '#' { '#' } else { '.' })
            .collect()
    };
    assert_eq!(
        dobrada,
        vec![junta(&folha[0], &folha[3]), junta(&folha[1], &folha[2])]
    );
    // Regras dos erros.
    let de_lado = espelha_colunas(&folha);
    let espelha_de_lado: Grade = vec![junta(&folha[0], &de_lado[3]), junta(&folha[1], &de_lado[2])];
    let sem_espelhar: Grade = vec![junta(&folha[0], &folha[2]), junta(&folha[1], &folha[3])];
    let so_a_de_cima: Grade = folha[..2].to_vec();
    let todos = [&dobrada, &espelha_de_lado, &sem_espelhar, &so_a_de_cima];
    for (i, a) in todos.iter().enumerate() {
        for b in &todos[i + 1..] {
            assert_ne!(a, b, "as quatro leituras têm de dar figuras diferentes");
        }
    }
    let itens: Vec<(&str, Grade, Option<&str>)> = [
        "##.../..#.#",
        "#..#./#.#..",
        "#...#/.##..",
        "#..../..#..",
        ".##../..#.#",
    ]
    .iter()
    .map(|t| {
        let g = grade_compacta(t);
        let erro = if g == dobrada {
            None
        } else if g == espelha_de_lado {
            Some("e-espelha-de-lado")
        } else if g == sem_espelhar {
            Some("e-sem-espelhar")
        } else if g == so_a_de_cima {
            Some("e-esquece-a-de-baixo")
        } else {
            None
        };
        (*t, g, erro)
    })
    .collect();
    confere_formulas(&p, &itens, |g| *g == dobrada);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "4 linhas e 5 colunas",
            "linha horizontal do meio",
            "transparente",
        ],
    );
}

#[test]
fn q06_torres_de_vasos() {
    const VASOS: i64 = 5;
    const NA_TORRE: usize = 3;
    let (_, p) = questao(6);
    // Cada torre é um conjunto de 3 vasos (a ordem é a do tamanho): C(5, 3) conjuntos.
    let tamanhos: Vec<i64> = (1..=VASOS).collect();
    let torres = combinacoes(&tamanhos, NA_TORRE);
    let correta = torres.len() as i64;
    // Segundo caminho: a lista explícita, com o menor, o do meio e o maior em ordem estrita.
    let mut listadas = 0;
    for menor in 1..=VASOS {
        for meio in menor + 1..=VASOS {
            for maior in meio + 1..=VASOS {
                assert!(menor < meio && meio < maior);
                listadas += 1;
            }
        }
    }
    assert_eq!(listadas, correta);
    // Regras dos erros: só tamanhos vizinhos; vasos × lugares; as ordens que a regra não deixa fazer.
    let seguidos = torres
        .iter()
        .filter(|t| t[1] == t[0] + 1 && t[2] == t[1] + 1)
        .count() as i64;
    let multiplica = VASOS * NA_TORRE as i64;
    let com_ordem: i64 = torres.iter().map(|t| permutacoes(t).len() as i64).sum();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (seguidos, Some("e-so-tamanhos-seguidos")),
        (correta, None),
        (multiplica, Some("e-multiplica")),
        (20, None),
        (com_ordem, Some("e-ordem-importa")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(&p, &["Cinco vasos", "3 desses vasos", "mesmos 3 vasos"]);
}

#[test]
fn q07_mapa_de_pilhas() {
    let (q, p) = questao(7);
    // O mapa de agora vem da figura (6 pilhas, 2 linhas de 3).
    let agora = numeros_do_texto(figura_da(&q));
    assert_eq!(agora, [1, 3, 2, 2, 1, 1]);
    // Força bruta: um cubo saiu de uma pilha qualquer, então o mapa de antes tem 1 cubo a mais em exatamente uma casa.
    let possiveis: Vec<Vec<i64>> = (0..agora.len())
        .map(|i| {
            let mut antes = agora.clone();
            antes[i] += 1;
            antes
        })
        .collect();
    assert_eq!(possiveis.len(), 6);
    let diferencas = |t: &str| -> Vec<i64> {
        let antes = numeros_do_texto(t);
        assert_eq!(antes.len(), agora.len());
        antes.iter().zip(&agora).map(|(a, b)| a - b).collect()
    };
    // Regras dos erros, pela diferença casa a casa (antes − agora).
    let conta = |d: &[i64], v: i64| d.iter().filter(|&&x| x == v).count();
    let itens: Vec<(&str, Vec<i64>, Option<&str>)> = [
        "1 2 2 / 2 1 1",
        "1 3 1 / 2 2 1",
        "1 3 2 / 2 1 1",
        "1 4 2 / 2 1 2",
        "2 3 2 / 2 1 1",
    ]
    .iter()
    .map(|t| {
        let d = diferencas(t);
        let resto_zero = |n: usize| conta(&d, 0) == d.len() - n;
        let erro = match (conta(&d, 1), conta(&d, -1)) {
            (0, 1) if resto_zero(1) => Some("e-pensa-que-acrescentou"),
            (1, 1) if resto_zero(2) => Some("e-mudou-de-pilha"),
            (2, 0) if resto_zero(2) => Some("e-dois-cubos"),
            _ => None,
        };
        (*t, d, erro)
    })
    .collect();
    // Só o último está entre os mapas possíveis (para cada um, a lista de diferenças é a de um dos 6).
    confere_formulas(&p, &itens, |d| {
        possiveis.iter().any(|antes| {
            antes
                .iter()
                .zip(&agora)
                .map(|(a, b)| a - b)
                .collect::<Vec<_>>()
                == *d
        })
    });
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "derrubou o cubo de cima",
            "1, 3 e 2 cubos",
            "2, 1 e 1 cubos",
        ],
    );
}

#[test]
fn q08_adesivos_na_fita() {
    const CASAS: usize = 7;
    const CINZA: usize = 4;
    const BRANCO: usize = 2;
    let (_, p) = questao(8);
    // Força bruta: 4 posições do cinza × 6 do branco × 2 ordens de colagem = 48 colagens.
    let fita = |c0: usize, b0: usize, branco_por_cima: bool| -> String {
        let mut f = vec!['P'; CASAS];
        let mut cola = |ini: usize, n: usize, cor: char| (ini..ini + n).for_each(|i| f[i] = cor);
        if branco_por_cima {
            cola(c0, CINZA, 'C');
            cola(b0, BRANCO, 'B');
        } else {
            cola(b0, BRANCO, 'B');
            cola(c0, CINZA, 'C');
        }
        f.into_iter().collect()
    };
    let mut colagens = 0;
    let mut possiveis: BTreeSet<String> = BTreeSet::new();
    for c0 in 0..=CASAS - CINZA {
        for b0 in 0..=CASAS - BRANCO {
            for por_cima in [false, true] {
                colagens += 1;
                possiveis.insert(fita(c0, b0, por_cima));
            }
        }
    }
    assert_eq!(colagens, 48);
    assert_eq!(possiveis.len(), 34);
    // Segundo caminho (o da solução): o cinza visível ocupa pelo menos as casas entre a primeira e a última que
    // aparecem, e isso não pode passar de 4 casas; então um cinza visível nas casas 1, 4 e 5 é impossível.
    let cinza_cabe = |f: &str| {
        let visiveis: Vec<usize> = f
            .chars()
            .enumerate()
            .filter(|&(_, c)| c == 'C')
            .map(|(i, _)| i)
            .collect();
        visiveis.is_empty() || visiveis[visiveis.len() - 1] - visiveis[0] < CINZA
    };
    // Regras dos erros: possível, mas com o cinza partido pelo branco; possível, mas sem nenhuma casa branca.
    let itens: Vec<(&str, bool, Option<&str>)> =
        ["CBBCCPP", "CCCCBBP", "PCBBCPP", "PCCCCPP", "PPBBCCC"]
            .iter()
            .map(|t| {
                let possivel = possiveis.contains(*t);
                let cinza: Vec<usize> = t
                    .chars()
                    .enumerate()
                    .filter(|&(_, c)| c == 'C')
                    .map(|(i, _)| i)
                    .collect();
                let cinza_partido = cinza.windows(2).any(|j| j[1] != j[0] + 1);
                let erro = if possivel && t.contains('B') && cinza_partido {
                    Some("e-nao-ve-a-sobreposicao")
                } else if possivel && !t.contains('B') {
                    Some("e-esquece-que-o-branco-pode-sumir")
                } else {
                    None
                };
                // O cinza que aparece cabe nos 4 adesivos de cinza exatamente quando a fita é possível (nestas alternativas).
                assert_eq!(possivel, cinza_cabe(t), "{t}");
                (*t, possivel, erro)
            })
            .collect();
    confere_formulas(&p, &itens, |&possivel| !possivel);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "7 casas",
            "4 casas seguidas",
            "2 casas seguidas",
            "não pode ser obtida",
        ],
    );
}
