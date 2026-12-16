//! Questões 9 a 16 (4 pontos): jogo de rodadas, buraco coberto por peças, cartões de cinco amigos, cubos vistos de
//! trás, moldura de cartões, robôs de dois tipos, pilha de livros e placas em fileiras.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::comum::banco::mesmo_valor;
use crate::comum::figuras::{Pos, casas_cheias, figura_da, pecas_cobrem};
use crate::{
    Grade, confere_erros_ligados, confere_numericas, espelha_colunas, grade_separada, questao,
    sem_sufixo,
};

#[test]
fn q09_jogo_de_rodadas() {
    const RODADAS: usize = 6;
    const AVANCA: i64 = 4;
    const FINAL_DE_BENTO: i64 = 3;
    const FINAL_DE_LIVIA: i64 = 15;
    let (_, p) = questao(9);
    // Força bruta: as 2^6 sequências de acertos (1) e erros (0) de cada jogador. Acertar avança 4; errar volta 1, e na
    // casa 0 continua nela. Os erros da sequência que termina na casa dada são sempre os mesmos?
    let sequencias = tuplas(&[2; RODADAS]);
    assert_eq!(sequencias.len(), 64);
    // A regra do jogo, num lugar só: devolve a casa onde a sequência termina e quantos erros fizeram o jogador recuar
    // (os dados na casa 0 não recuam).
    let joga = |seq: &[usize]| -> (i64, i64) {
        seq.iter().fold((0, 0), |(pos, recuos), &acerto| {
            if acerto == 1 {
                (pos + AVANCA, recuos)
            } else if pos > 0 {
                (pos - 1, recuos + 1)
            } else {
                (pos, recuos)
            }
        })
    };
    let erros_de_quem_termina_em = |casa: i64| -> i64 {
        mesmo_valor(
            sequencias
                .iter()
                .filter(|s| joga(s).0 == casa)
                .map(|s| s.iter().filter(|&&a| a == 0).count() as i64),
        )
    };
    let (bento, livia) = (
        erros_de_quem_termina_em(FINAL_DE_BENTO),
        erros_de_quem_termina_em(FINAL_DE_LIVIA),
    );
    let correta = bento + livia;
    // Segundo caminho (o da solução): com a acertos, a casa final fica entre 4a − (erros depois do 1º acerto) e 4a, e
    // são no máximo 6 − a erros: só um número de acertos serve a cada casa final.
    let acertos_de_quem_termina_em = |casa: i64| -> i64 {
        so_um(
            (0..=RODADAS as i64)
                .filter(|&a| AVANCA * a - (RODADAS as i64 - a) <= casa && casa <= AVANCA * a)
                .collect(),
        )
    };
    let (acertos_bento, acertos_livia) = (
        acertos_de_quem_termina_em(FINAL_DE_BENTO),
        acertos_de_quem_termina_em(FINAL_DE_LIVIA),
    );
    assert_eq!(RODADAS as i64 - acertos_bento, bento);
    assert_eq!(RODADAS as i64 - acertos_livia, livia);
    // Regras dos erros: os acertos dos dois; e só os erros em que o jogador recua, nos dois jogadores, que são os
    // dados fora da casa 0 (lá o erro não mexe em nada e deixa de ser visto).
    let recuos_de_quem_termina_em = |casa: i64| -> i64 {
        mesmo_valor(
            sequencias
                .iter()
                .filter(|s| joga(s).0 == casa)
                .map(|s| joga(s).1),
        )
    };
    let (recuos_bento, recuos_livia) = (
        recuos_de_quem_termina_em(FINAL_DE_BENTO),
        recuos_de_quem_termina_em(FINAL_DE_LIVIA),
    );
    // A mesma conta pelas casas: 4 · acertos menos a casa onde terminou.
    assert_eq!(recuos_bento, AVANCA * acertos_bento - FINAL_DE_BENTO);
    assert_eq!(recuos_livia, AVANCA * acertos_livia - FINAL_DE_LIVIA);
    assert!(recuos_bento < bento && recuos_livia < livia);
    let erros_que_recuam = recuos_bento + recuos_livia;
    assert_eq!(erros_que_recuam, 2);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (erros_que_recuam, Some("e-esquece-o-erro-na-partida")),
        (acertos_bento + acertos_livia, Some("e-conta-os-acertos")),
        (correta, None),
        (8, None),
        (10, None),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(&p, &["6 rodadas", "avança 4 casas", "casa 3", "casa 15"]);
}

#[test]
fn q10_buraco_e_cinco_pecas() {
    // Onde cada peça começa na figura e a largura dela (as colunas dos desenhos das peças 1 a 5).
    const COLUNAS: [(usize, usize); 5] = [(0, 2), (4, 2), (8, 3), (13, 3), (18, 2)];
    let (q, p) = questao(10);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    assert_eq!(linhas[0], "Buraco");
    let buraco = casas_cheias(&linhas[1..6]);
    assert_eq!(buraco.len(), 12);
    // As peças saem das duas linhas de desenho, cada uma nas suas colunas.
    let recorte = |linha: &str, (ini, larg): (usize, usize)| -> String {
        linha.chars().skip(ini).take(larg).collect()
    };
    let pecas: Vec<Vec<Pos>> = COLUNAS
        .iter()
        .map(|&col| {
            let (a, b) = (recorte(linhas[8], col), recorte(linhas[9], col));
            casas_cheias(&[a.as_str(), b.as_str()])
                .into_iter()
                .collect()
        })
        .collect();
    let tamanhos: Vec<usize> = pecas.iter().map(Vec::len).collect();
    assert_eq!(tamanhos, [2, 3, 3, 4, 4]);
    // Força bruta: sem cada uma das 5 peças, quantas maneiras de cobrir o buraco (peças giradas, sem sobra).
    let coberturas = |fora: usize| -> usize {
        let restantes: Vec<Vec<Pos>> = (0..pecas.len())
            .filter(|&k| k != fora)
            .map(|k| pecas[k].clone())
            .collect();
        let giradas = pecas_cobrem(&buraco, &restantes, true, false);
        // Virar as peças não muda nada (as 5 peças são iguais ao próprio espelho girando).
        assert_eq!(
            giradas.len(),
            pecas_cobrem(&buraco, &restantes, true, true).len()
        );
        giradas.len()
    };
    let por_peca: Vec<usize> = (0..pecas.len()).map(coberturas).collect();
    assert_eq!(por_peca, [0, 0, 0, 0, 8]);
    let correta = (so_um((0..pecas.len()).filter(|&k| por_peca[k] > 0).collect()) + 1) as i64;
    // Segundo caminho (o da solução): a peça de fora tem as casas que sobram na soma, e só as peças de 4 casas servem
    // a essa conta; entre elas, só uma cobre o buraco.
    let sobra = tamanhos.iter().sum::<usize>() - buraco.len();
    let candidatas: Vec<usize> = (0..pecas.len()).filter(|&k| tamanhos[k] == sobra).collect();
    assert_eq!(candidatas, [3, 4]);
    assert_eq!(candidatas.iter().filter(|&&k| por_peca[k] > 0).count(), 1);
    // Regra do erro: pela conta das casas, a primeira peça de 4 casas da lista (a T).
    let so_pela_conta = candidatas[0] as i64 + 1;
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (1, None),
        (2, None),
        (3, None),
        (so_pela_conta, Some("e-so-conta-casas")),
        (correta, None),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &["12 casas", "quatro das cinco peças", "podem ser giradas"],
    );
}

#[test]
fn q11_cartoes_dos_amigos() {
    // Cada cartão: quantas vezes aparece (barco, sol, peixes, gato, pássaro, árvore).
    const BARCO: usize = 0;
    const SOL: usize = 1;
    const PEIXES: usize = 2;
    const GATO: usize = 3;
    const PASSARO: usize = 4;
    const ARVORE: usize = 5;
    const CARTOES: [(&str, [usize; 6]); 5] = [
        ("P", [1, 1, 0, 0, 0, 0]),
        ("Q", [1, 0, 2, 0, 0, 0]),
        ("R", [0, 0, 0, 1, 0, 0]),
        ("S", [0, 1, 0, 1, 0, 1]),
        ("T", [0, 0, 0, 0, 1, 1]),
    ];
    // Os amigos, na ordem das pistas: Flora, Ravi, Cecília, Gael, Heitor.
    const FLORA: usize = 0;
    const RAVI: usize = 1;
    const CECILIA: usize = 2;
    const GAEL: usize = 3;
    const HEITOR: usize = 4;
    let (_, p) = questao(11);
    let animais = |c: &[usize; 6]| c[PEIXES] + c[GATO] + c[PASSARO];
    // A pista do amigo `a` é cumprida pelo cartão `k`. `ravi_so_gato` lê a pista de Ravi sem o sol.
    let pista = |a: usize, k: usize, ravi_so_gato: bool| -> bool {
        let c = &CARTOES[k].1;
        match a {
            FLORA => c[ARVORE] > 0,
            RAVI => c[GATO] > 0 && (ravi_so_gato || c[SOL] > 0),
            CECILIA => c[BARCO] > 0,
            GAEL => animais(c) == 2,
            _ => c[SOL] == 0,
        }
    };
    // Força bruta: as 5! = 120 maneiras de dar um cartão a cada amigo.
    let distribuicoes = |ravi_so_gato: bool| -> Vec<Vec<usize>> {
        let todas = permutacoes(&[0_usize, 1, 2, 3, 4]);
        assert_eq!(todas.len(), 120);
        todas
            .into_iter()
            .filter(|d| (0..5).all(|a| pista(a, d[a], ravi_so_gato)))
            .collect()
    };
    let certa = so_um(distribuicoes(false));
    let heitor = certa[HEITOR];
    // Segundo caminho (o da solução): elimina cartões a partir dos amigos que só têm uma opção.
    let mut opcoes: Vec<Vec<usize>> = (0..5)
        .map(|a| (0..5).filter(|&k| pista(a, k, false)).collect())
        .collect();
    loop {
        let mut mudou = false;
        for a in 0..5 {
            if opcoes[a].len() == 1 {
                let k = opcoes[a][0];
                for b in (0..5).filter(|&b| b != a) {
                    if opcoes[b].contains(&k) {
                        opcoes[b].retain(|&x| x != k);
                        mudou = true;
                    }
                }
            }
        }
        if !mudou {
            break;
        }
    }
    assert!(opcoes.iter().all(|o| o.len() == 1));
    assert_eq!(opcoes[HEITOR][0], heitor);
    // Regras dos erros: só a pista de Heitor (o primeiro cartão da lista sem sol); a leitura de Ravi sem o sol, em
    // que o cartão de Heitor pode ser outro além do certo.
    let so_a_pista_dele = (0..5)
        .find(|&k| pista(HEITOR, k, false))
        .expect("cartão sem sol");
    let leitura_de_ravi: BTreeSet<usize> = distribuicoes(true).iter().map(|d| d[HEITOR]).collect();
    assert_eq!(leitura_de_ravi.len(), 2);
    let le_so_gato = so_um(
        leitura_de_ravi
            .into_iter()
            .filter(|&k| k != heitor)
            .collect(),
    );
    let itens: Vec<(&str, usize, Option<&str>)> = CARTOES
        .iter()
        .enumerate()
        .map(|(k, (nome, _))| {
            let erro = if k == so_a_pista_dele {
                Some("e-so-a-pista-dele")
            } else if k == le_so_gato {
                Some("e-le-so-gato-na-pista-do-ravi")
            } else {
                None
            };
            (*nome, k, erro)
        })
        .collect();
    confere_formulas(&p, &itens, |&k| k == heitor);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    confere_enunciado(
        &p,
        &[
            "Cinco cartões",
            "dois peixes e um barco",
            "Flora",
            "Ravi",
            "Cecília",
            "Gael tem dois animais",
            "Heitor não tem sol",
        ],
    );
}

#[test]
fn q12_cubos_vistos_de_tras() {
    let (q, p) = questao(12);
    // A vista de frente é o dado: dois cubos embaixo e um em cima do da esquerda.
    let frente: Grade = grade_separada(figura_da(&q));
    assert_eq!(frente, vec![vec!['A', '.'], vec!['A', 'V']]);
    let oposta = |ch: char| match ch {
        'R' => 'A',
        'A' => 'R',
        'V' => 'V',
        '.' => '.',
        outra => panic!("cor desconhecida {outra}"),
    };
    // Primeiro caminho: cada cubo tem a face da frente e a de trás (a oposta); por trás, a coluna `c` da frente passa
    // para a coluna `1 − c`, e o que se vê é a face de trás.
    let mut de_tras: Grade = vec![vec!['.'; 2]; 2];
    for r in 0..2 {
        for c in 0..2 {
            if frente[r][c] != '.' {
                de_tras[r][1 - c] = oposta(frente[r][c]);
            }
        }
    }
    // Segundo caminho: espelha as colunas da vista de frente e troca cada cor pela oposta.
    let troca = |g: &Grade| -> Grade {
        g.iter()
            .map(|l| l.iter().map(|&c| oposta(c)).collect())
            .collect()
    };
    assert_eq!(de_tras, troca(&espelha_colunas(&frente)));
    // Regras dos erros.
    let sem_trocar_as_cores = espelha_colunas(&frente);
    let sem_espelhar = troca(&frente);
    let igual_a_frente = frente.clone();
    let todos = [
        &de_tras,
        &sem_trocar_as_cores,
        &sem_espelhar,
        &igual_a_frente,
    ];
    for (i, a) in todos.iter().enumerate() {
        for b in &todos[i + 1..] {
            assert_ne!(a, b, "as quatro leituras têm de dar vistas diferentes");
        }
    }
    let itens: Vec<(&str, Grade, Option<&str>)> = [
        ". A / V A",
        ". R / V R",
        ". R / V V",
        "A . / A V",
        "R . / R V",
    ]
    .iter()
    .map(|t| {
        let g = grade_separada(t);
        let erro = if g == sem_trocar_as_cores {
            Some("e-sem-trocar-as-cores")
        } else if g == sem_espelhar {
            Some("e-sem-espelhar")
        } else if g == igual_a_frente {
            Some("e-igual-a-frente")
        } else {
            None
        };
        (*t, g, erro)
    })
    .collect();
    confere_formulas(&p, &itens, |g| *g == de_tras);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    crate::alternativas_em_ordem(&p);
    confere_enunciado(
        &p,
        &[
            "Três cubos iguais",
            "oposta à roxa é amarela",
            "vista de trás",
        ],
    );
}

#[test]
fn q13_moldura_de_cartoes() {
    const SOMA: i64 = 26;
    // A moldura em volta, a partir do canto de cima à esquerda: cantos nas posições pares, meios nas ímpares.
    const ANEL: [(usize, usize); 8] = [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 2),
        (2, 2),
        (2, 1),
        (2, 0),
        (1, 0),
    ];
    const LADOS: [[usize; 3]; 4] = [[0, 1, 2], [2, 3, 4], [4, 5, 6], [6, 7, 0]];
    let (q, p) = questao(13);
    let linhas: Vec<&str> = figura_da(&q).lines().collect();
    // Cada casa tem 4 caracteres ("[12]"): o texto entre os colchetes é o número, X ou ponto.
    let celula = |r: usize, c: usize| -> String {
        let l: Vec<char> = linhas[r].chars().collect();
        l.get(4 * c + 1..4 * c + 3)
            .map(|t| t.iter().collect::<String>().trim().to_string())
            .unwrap_or_default()
    };
    let fixos: Vec<Option<i64>> = ANEL
        .iter()
        .map(|&(r, c)| celula(r, c).parse().ok())
        .collect();
    let marcada = so_um(
        (0..8)
            .filter(|&i| celula(ANEL[i].0, ANEL[i].1) == "X")
            .collect(),
    );
    assert_eq!(marcada, 6, "o X é o canto de baixo à esquerda");
    assert_eq!(fixos.iter().flatten().count(), 3);
    // Força bruta: as 8! = 40320 maneiras de pôr os cartões de 5 a 12 nas 8 casas.
    let cartoes: Vec<i64> = (5..=12).collect();
    let todas = permutacoes(&cartoes);
    assert_eq!(todas.len(), 40_320);
    let servem: Vec<Vec<i64>> = todas
        .into_iter()
        .filter(|a| {
            fixos
                .iter()
                .enumerate()
                .all(|(i, f)| f.is_none_or(|v| v == a[i]))
                && LADOS
                    .iter()
                    .all(|l| l.iter().map(|&i| a[i]).sum::<i64>() == SOMA)
        })
        .collect();
    let solucao = so_um(servem);
    let correta = solucao[marcada];
    // Segundo caminho (o da solução): pelos lados já completos, depois pelos cartões que sobram.
    let (canto_cima, meio_cima, canto_baixo_dir) =
        (fixos[0].unwrap(), fixos[1].unwrap(), fixos[4].unwrap());
    let canto_dir = SOMA - canto_cima - meio_cima;
    let meio_dir = SOMA - canto_dir - canto_baixo_dir;
    let sobram: Vec<i64> = cartoes
        .iter()
        .copied()
        .filter(|c| ![canto_cima, meio_cima, canto_baixo_dir, canto_dir, meio_dir].contains(c))
        .collect();
    // O lado da esquerda pede dois cartões de soma 26 − canto de cima; só pares de cartões diferentes servem.
    let par_esquerdo = SOMA - canto_cima;
    let opcoes_do_canto: Vec<i64> = sobram
        .iter()
        .copied()
        .filter(|&x| par_esquerdo - x != x && sobram.contains(&(par_esquerdo - x)))
        .collect();
    assert_eq!(opcoes_do_canto.len(), 2);
    // O lado de baixo pede canto + meio = 26 − canto de baixo à direita, com o meio entre os que sobram.
    let para_o_lado_de_baixo = SOMA - canto_baixo_dir;
    let confere_baixo = |x: i64| {
        let meio = para_o_lado_de_baixo - x;
        sobram.contains(&meio) && meio != x && meio != par_esquerdo - x
    };
    let ficam: Vec<i64> = opcoes_do_canto
        .iter()
        .copied()
        .filter(|&x| confere_baixo(x))
        .collect();
    assert_eq!(ficam, [correta]);
    // Regras dos erros: o 1º número que serve só ao lado da esquerda; o meio de um lado; a soma do par da esquerda.
    let so_o_lado_da_esquerda = *opcoes_do_canto.iter().min().expect("opções");
    let meio_de_baixo = solucao[5];
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (so_o_lado_da_esquerda, Some("e-confere-um-lado-so")),
        (meio_de_baixo, Some("e-responde-o-meio-de-um-lado")),
        (correta, None),
        (meio_dir, Some("e-responde-o-meio-de-um-lado")),
        (par_esquerdo, Some("e-responde-a-soma-do-par")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(&p, &["Oito cartões", "de 5 a 12", "somam 26"]);
}

#[test]
fn q14_robos_azuis_e_verdes() {
    // (antenas, rodas) de cada tipo e os totais da fábrica.
    const AZUL: (i64, i64) = (2, 3);
    const VERDE: (i64, i64) = (1, 5);
    const TOTAIS: (i64, i64) = (23, 59);
    let (_, p) = questao(14);
    // Força bruta: azuis de 0 a 30 e verdes de 0 a 30 (961 casos).
    let casos: Vec<(i64, i64)> = (0..=30)
        .flat_map(|a| (0..=30).map(move |v| (a, v)))
        .filter(|&(a, v)| {
            a * AZUL.0 + v * VERDE.0 == TOTAIS.0 && a * AZUL.1 + v * VERDE.1 == TOTAIS.1
        })
        .collect();
    let (azuis, verdes) = so_um(casos);
    let correta = azuis;
    // Segundo caminho (o da solução): todas as antenas de robôs verdes dão rodas demais; trocar 2 verdes por 1 azul
    // mantém as antenas e tira 7 rodas.
    assert_eq!(AZUL.0, 2 * VERDE.0);
    let rodas_supostas = TOTAIS.0 / VERDE.0 * VERDE.1;
    let rodas_a_menos_por_troca = 2 * VERDE.1 - AZUL.1;
    assert_eq!(rodas_a_menos_por_troca, 7);
    assert_eq!((rodas_supostas - TOTAIS.1) % rodas_a_menos_por_troca, 0);
    assert_eq!(
        (rodas_supostas - TOTAIS.1) / rodas_a_menos_por_troca,
        correta
    );
    // Regras dos erros: a quantidade do outro tipo; o total de robôs.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (verdes, Some("e-responde-a-outra-cor")),
        (correta, None),
        (10, None),
        (12, None),
        (azuis + verdes, Some("e-total-de-robos")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "robôs azuis e robôs verdes",
            "2 antenas e 3 rodas",
            "1 antena e 5 rodas",
            "23 antenas e 59 rodas",
        ],
    );
}

#[test]
fn q15_pilha_de_livros() {
    const LIVROS: i64 = 10;
    const RETIRADAS: [usize; 3] = [3, 4, 5];
    let (_, p) = questao(15);
    // Primeiro caminho: simula as retiradas; `de_baixo` conta a posição a partir do livro de baixo (1º), senão do de cima.
    let simula = |de_baixo: bool| -> Vec<i64> {
        let mut pilha: Vec<i64> = (1..=LIVROS).collect(); // do livro de baixo para o de cima
        for &k in &RETIRADAS {
            let indice = if de_baixo { k - 1 } else { pilha.len() - k };
            pilha.remove(indice);
        }
        pilha
    };
    let ficam = simula(true);
    let correta: i64 = ficam.iter().sum();
    // Segundo caminho (o da solução): o k-ésimo de baixo, depois de j retiradas abaixo dele, é o livro k + j.
    let saem: Vec<i64> = RETIRADAS
        .iter()
        .enumerate()
        .map(|(j, &k)| (k + j) as i64)
        .collect();
    assert_eq!(saem, [3, 5, 7]);
    let todos: i64 = (1..=LIVROS).sum();
    assert_eq!(correta, todos - saem.iter().sum::<i64>());
    assert_eq!(
        ficam,
        (1..=LIVROS)
            .filter(|l| !saem.contains(l))
            .collect::<Vec<_>>()
    );
    // Regras dos erros: a soma dos que saem; contar de cima; tirar os livros de número 3, 4 e 5 da pilha inicial.
    let soma_dos_que_saem: i64 = saem.iter().sum();
    let contando_de_cima: i64 = simula(false).iter().sum();
    let pela_pilha_de_antes: i64 = (1..=LIVROS)
        .filter(|&l| !RETIRADAS.contains(&(l as usize)))
        .sum();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (soma_dos_que_saem, Some("e-soma-os-que-sairam")),
        (contando_de_cima, Some("e-conta-de-cima")),
        (correta, None),
        (pela_pilha_de_antes, Some("e-numera-pela-pilha-de-antes")),
        (46, None),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(&p, &["Dez livros", "3º livro", "4º livro", "5º livro"]);
}

#[test]
fn q16_placas_em_fileiras() {
    // Placa retangular (comprimento, largura), placas de cada fileira.
    const RETANGULAR: (i64, i64) = (32, 10);
    const NA_PRIMEIRA: i64 = 2;
    const RETANGULARES_NA_SEGUNDA: i64 = 4;
    const QUADRADOS: i64 = 3;
    let (_, p) = questao(16);
    let p = sem_sufixo(&p, " cm");
    // Força bruta: lados de 1 a 100 cm tais que as duas fileiras têm o mesmo comprimento.
    let primeira = NA_PRIMEIRA * RETANGULAR.0;
    let serve = |lado: &i64| primeira == RETANGULARES_NA_SEGUNDA * RETANGULAR.1 + QUADRADOS * lado;
    let correta = so_um((1..=100).filter(|l| serve(l)).collect());
    // Segundo caminho (o da solução): o que sobra na 2ª fileira é dividido entre os quadrados.
    let sobra = primeira - RETANGULARES_NA_SEGUNDA * RETANGULAR.1;
    assert_eq!(sobra % QUADRADOS, 0);
    assert_eq!(sobra / QUADRADOS, correta);
    // Regras dos erros: a diferença das medidas da placa; a sobra sem dividir pelos quadrados.
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (2, None),
        (correta, None),
        (12, None),
        (RETANGULAR.0 - RETANGULAR.1, Some("e-diferenca-das-medidas")),
        (sobra, Some("e-um-quadrado-so")),
    ];
    confere_numericas(&p, &alts, |v| *v == correta);
    confere_enunciado(
        &p,
        &[
            "32 cm por 10 cm",
            "4 placas retangulares",
            "3 placas quadradas",
        ],
    );
}
