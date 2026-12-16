//! Questões 16 a 20: quadrado cortado em peças, livros na estante, faixa de números, cartas e falas, papel dobrado.

use std::collections::BTreeSet;

use crate::comum::aulas::*;
use crate::comum::figuras::*;
use crate::{Ponto, area_em_fr, confere_erros_ligados, ponto_medio, questao};

#[test]
fn q16_quadrado_em_pecas() {
    const LADO: i64 = 12;
    let (_, p) = questao(16);
    // A com a linha de cima à esquerda; y cresce para cima.
    let (a, b, c, d): (Ponto, Ponto, Ponto, Ponto) = ((0, LADO), (LADO, LADO), (LADO, 0), (0, 0));
    let (m_ab, m_bc, m_ac) = (ponto_medio(a, b), ponto_medio(b, c), ponto_medio(a, c));
    // Força bruta: a área de cada peça pelo cadarço e pela contagem de pontos da malha (teorema de Pick).
    let quadrado = area_em_fr(&[a, b, c, d]);
    let metade_abc = area_em_fr(&[a, b, c]);
    let peca_p = area_em_fr(&[b, m_ab, m_bc]);
    let peca_q = area_em_fr(&[a, m_ab, m_bc, c]);
    let peca_r = area_em_fr(&[d, a, m_ac]);
    let peca_s = area_em_fr(&[d, m_ac, c]);
    assert_eq!(quadrado, Fr::de(LADO * LADO));
    assert_eq!(peca_p + peca_q, metade_abc);
    assert_eq!(peca_r + peca_s, area_em_fr(&[a, c, d]));
    assert_eq!(peca_p + peca_q + peca_r + peca_s, quadrado);
    let correta = (peca_p + peca_r + peca_s).inteiro();
    assert_eq!(correta, 90);
    // Segundo caminho (o da solução): P tem catetos de 6, R e S dividem a metade do quadrado em duas de mesma área, e
    // as peças pedidas são o quadrado menos o trapézio Q.
    let metade_do_lado = Fr::de(LADO / 2);
    assert_eq!(peca_p, metade_do_lado * metade_do_lado / Fr::de(2));
    assert_eq!(peca_r, peca_s);
    assert_eq!(peca_r, metade_abc / Fr::de(2));
    assert_eq!(correta, (quadrado - peca_q).inteiro());
    // Regras dos erros: P tomado como metade de ABC; as quatro peças; sem dividir por 2 nas áreas dos triângulos.
    let ponto_medio_como_metade = (metade_abc / Fr::de(2) + peca_r + peca_s).inteiro();
    let soma_todas = (peca_p + peca_q + peca_r + peca_s).inteiro();
    let esquece_a_metade = (Fr::de(2) * (peca_p + peca_r + peca_s)).inteiro();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (correta, None),
        (ponto_medio_como_metade, Some("e-ponto-medio-como-metade")),
        (126, None),
        (soma_todas, Some("e-soma-todas")),
        (esquece_a_metade, Some("e-esquece-a-metade")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    assert!(![LADO].contains(&correta));
    confere_enunciado(
        &p,
        &[
            "12 cm de lado",
            "A diagonal AC",
            "o meio de AB ao meio de BC",
            "do canto D ao meio de AC",
        ],
    );
}

#[test]
fn q17_livros_na_estante() {
    // Três volumes, o 1º de cabeça para baixo; capa e miolo em milímetros.
    const MIOLO: i64 = 30;
    const CAPA: i64 = 2;
    const VIRADOS: [bool; 3] = [true, false, false];
    let (_, p) = questao(17);
    // Cada volume é uma sequência de três pedaços (capa, miolo, capa) da esquerda para a direita; em pé, a capa da
    // frente é a da direita, e a 1ª página fica entre ela e o miolo. A posição é a soma dos pedaços antes dela.
    let primeira_pagina = |volume: usize, virado: bool, capa: i64, frente_a_direita: bool| -> i64 {
        let comeco = volume as i64 * (2 * capa + MIOLO);
        if virado != frente_a_direita {
            comeco + capa + MIOLO
        } else {
            comeco + capa
        }
    };
    // O texto diz: em pé, a 1ª página fica do lado direito (frente à direita); de cabeça para baixo, o contrário.
    let posicao = |capa: i64, frente_a_direita: bool, virados: [bool; 3]| -> [i64; 3] {
        [0, 1, 2].map(|v| primeira_pagina(v, virados[v], capa, frente_a_direita))
    };
    let distancia = |pos: [i64; 3]| pos[2] - pos[0];
    let certo = posicao(CAPA, true, VIRADOS);
    let correta = distancia(certo);
    // Segundo caminho (o da solução): o volume I fica de 0 a 34 e a 1ª página dele em 2; o III vai de 68 a 102, e a 1ª
    // página dele em 100.
    assert_eq!(2 * CAPA + MIOLO, 34);
    assert_eq!((certo[0], certo[2]), (CAPA, 102 - CAPA));
    assert_eq!(correta, (102 - CAPA) - CAPA);
    // Regras dos erros.
    let primeira_a_esquerda = distancia(posicao(CAPA, false, VIRADOS));
    let ignora_a_virada = distancia(posicao(CAPA, true, [false; 3]));
    let esquece_as_capas = distancia(posicao(0, true, VIRADOS));
    assert_eq!(primeira_a_esquerda, 38);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (primeira_a_esquerda, Some("e-primeira-a-esquerda")),
        (64, None),
        (ignora_a_virada, Some("e-ignora-a-virada")),
        (esquece_as_capas, Some("e-esquece-as-capas")),
        (correta, None),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    assert!(![CAPA, MIOLO].contains(&correta));
    confere_enunciado(
        &p,
        &[
            "Cada capa tem 2 mm de espessura",
            "o miolo, com as páginas, tem 30 mm",
            "O volume I está de cabeça para baixo",
        ],
    );
}

#[test]
fn q18_faixa_de_janelas() {
    let (q, p) = questao(18);
    // A faixa sai do desenho do JSON: ? é um número escondido.
    let linhas: Vec<Vec<Option<i64>>> = figura_da(&q)
        .lines()
        .map(|l| l.split_whitespace().map(|t| t.parse().ok()).collect())
        .collect();
    assert_eq!(linhas.len(), 2);
    assert!(linhas.iter().all(|l| l.len() == 5));
    let escondidos: Vec<(usize, usize)> = (0..2)
        .flat_map(|l| (0..5).map(move |c| (l, c)))
        .filter(|&(l, c)| linhas[l][c].is_none())
        .collect();
    assert_eq!(escondidos, [(0, 2), (1, 3), (1, 4)]);
    let janela = |g: &Vec<Vec<i64>>, c: usize| g[0][c] + g[0][c + 1] + g[1][c] + g[1][c + 1];
    // Força bruta: cada escondido de 0 a 40 (41³ trincas); vale a trinca que deixa as 4 janelas com a mesma soma.
    let preenche = |valores: &[i64]| -> Vec<Vec<i64>> {
        let mut g: Vec<Vec<i64>> = linhas
            .iter()
            .map(|l| l.iter().map(|v| v.unwrap_or(0)).collect())
            .collect();
        for (&(l, c), &v) in escondidos.iter().zip(valores) {
            g[l][c] = v;
        }
        g
    };
    let trincas = tuplas(&[41, 41, 41]);
    assert_eq!(trincas.len(), 68_921);
    let validas: Vec<Vec<i64>> = trincas
        .into_iter()
        .map(|t| t.into_iter().map(|v| v as i64).collect::<Vec<i64>>())
        .filter(|t| {
            let g = preenche(t);
            (0..4).all(|c| janela(&g, c) == janela(&g, 0))
        })
        .collect();
    let achada = so_um(validas);
    assert_eq!(achada, [3, 11, 5]);
    let correta: i64 = achada.iter().sum();
    // Segundo caminho (o da solução): a 1ª janela está completa e dá a soma; cada escondido sai da janela dele.
    let soma_da_janela = janela(&preenche(&achada), 0);
    assert_eq!(soma_da_janela, 6 + 11 + 9 + 8);
    let primeiro = soma_da_janela - (11 + 8 + 12);
    let segundo = soma_da_janela - (primeiro + 12 + 8);
    let terceiro = soma_da_janela - (8 + 10 + segundo);
    assert_eq!([primeiro, segundo, terceiro], [3, 11, 5]);
    assert_eq!(correta, primeiro + segundo + terceiro);
    // Regras dos erros: toda coluna somando como uma coluna já completa (a 1ª ou a 2ª); a soma de uma janela.
    let g = preenche(&achada);
    let soma_da_coluna = |c: usize| g[0][c] + g[1][c];
    let conhecido = |c: usize| linhas[0][c].unwrap_or(0) + linhas[1][c].unwrap_or(0);
    let colunas_iguais_a =
        |alvo: i64| -> i64 { [2, 3, 4].iter().map(|&c| alvo - conhecido(c)).sum() };
    let (primeira_coluna, segunda_coluna) = (soma_da_coluna(0), soma_da_coluna(1));
    assert_eq!(
        (conhecido(0), conhecido(1)),
        (primeira_coluna, segunda_coluna)
    );
    let iguais_a_primeira = colunas_iguais_a(primeira_coluna);
    let iguais_a_segunda = colunas_iguais_a(segunda_coluna);
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (iguais_a_primeira, Some("e-colunas-todas-iguais")),
        (17, None),
        (correta, None),
        (iguais_a_segunda, Some("e-colunas-todas-iguais")),
        (soma_da_janela, Some("e-responde-a-janela")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    confere_enunciado(&p, &["2 linhas e 5 colunas", "janelas de 2 × 2 casas"]);
}

#[test]
fn q19_cartas_e_falas() {
    // (forma, cor), na ordem do enunciado.
    const CARTAS: [(&str, &str); 9] = [
        ("círculo", "azul"),
        ("círculo", "verde"),
        ("quadrado", "azul"),
        ("quadrado", "verde"),
        ("triângulo", "azul"),
        ("triângulo", "amarelo"),
        ("estrela", "azul"),
        ("coração", "verde"),
        ("coração", "amarelo"),
    ];
    let (_, p) = questao(19);
    type Conjunto = BTreeSet<usize>;
    let todas: Conjunto = (0..CARTAS.len()).collect();
    // Nuno sabe a cor e Sara a forma, só entre as cartas que ainda cabem em `u`.
    let com_a_cor =
        |u: &Conjunto, c: usize| u.iter().filter(|&&d| CARTAS[d].1 == CARTAS[c].1).count();
    let com_a_forma =
        |u: &Conjunto, c: usize| u.iter().filter(|&&d| CARTAS[d].0 == CARTAS[c].0).count();
    // 1ª fala: "não sei" (a cor aparece em mais de uma carta) e, na 2ª parte, "sei que a Sara também não sabe" (toda
    // carta da cor dele tem forma que aparece em mais de uma).
    let nao_sabe =
        |u: &Conjunto| -> Conjunto { u.iter().copied().filter(|&c| com_a_cor(u, c) > 1).collect() };
    let sabe_que_ela_nao_sabe = |u: &Conjunto| -> Conjunto {
        u.iter()
            .copied()
            .filter(|&c| {
                u.iter()
                    .filter(|&&d| CARTAS[d].1 == CARTAS[c].1)
                    .all(|&d| com_a_forma(u, d) > 1)
            })
            .collect()
    };
    let fala_1: Conjunto = nao_sabe(&todas)
        .intersection(&sabe_que_ela_nao_sabe(&todas))
        .copied()
        .collect();
    // 2ª fala: Sara agora sabe (a forma dela aparece uma só vez entre as que sobraram); 3ª: Nuno agora sabe.
    let sara_sabe = |u: &Conjunto| -> Conjunto {
        u.iter()
            .copied()
            .filter(|&c| com_a_forma(u, c) == 1)
            .collect()
    };
    let nuno_sabe = |u: &Conjunto| -> Conjunto {
        u.iter()
            .copied()
            .filter(|&c| com_a_cor(u, c) == 1)
            .collect()
    };
    let fala_2 = sara_sabe(&fala_1);
    let fala_3 = nuno_sabe(&fala_2);
    let nome = |c: usize| format!("{} {}", CARTAS[c].0, CARTAS[c].1);
    let nomes = |u: &Conjunto| -> Vec<String> { u.iter().map(|&c| nome(c)).collect() };
    // Os conjuntos que a solução escreve, passo a passo.
    assert_eq!(
        nomes(&fala_1),
        [
            "círculo verde",
            "quadrado verde",
            "triângulo amarelo",
            "coração verde",
            "coração amarelo"
        ]
    );
    assert_eq!(
        nomes(&fala_2),
        ["círculo verde", "quadrado verde", "triângulo amarelo"]
    );
    let correta = so_um(fala_3.iter().copied().collect());
    assert_eq!(nome(correta), "triângulo amarelo");
    // A estrela azul é a única forma que aparece uma vez, o que dá o erro de quem ignora a 2ª parte da 1ª fala.
    let ignora_a_segunda_parte = nao_sabe(&todas);
    assert_eq!(ignora_a_segunda_parte.len(), CARTAS.len());
    let so_com_a_1_parte = nuno_sabe(&sara_sabe(&ignora_a_segunda_parte));
    let ignora = so_um(so_com_a_1_parte.iter().copied().collect());
    assert_eq!(nome(ignora), "estrela azul");
    // Quem para na fala da Sara fica com as cartas da 2ª fala; a última fala tira as que o Nuno não distingue.
    let esquece_a_ultima: Conjunto = fala_2.iter().copied().filter(|&c| c != correta).collect();
    assert_eq!(
        nomes(&esquece_a_ultima),
        ["círculo verde", "quadrado verde"]
    );
    // Regras dos erros e das alternativas, na ordem da lista do enunciado.
    let escolhidas = [1, 3, 4, 5, 6];
    assert!(escolhidas.windows(2).all(|j| j[0] < j[1]));
    let textos: Vec<String> = escolhidas.iter().map(|&c| nome(c)).collect();
    let itens: Vec<(&str, usize, Option<&str>)> = escolhidas
        .iter()
        .zip(&textos)
        .map(|(&c, t)| {
            let erro = if c == ignora {
                Some("e-ignora-o-sei-que-ela-nao-sabe")
            } else if esquece_a_ultima.contains(&c) {
                Some("e-esquece-a-ultima-fala")
            } else {
                None
            };
            (t.as_str(), c, erro)
        })
        .collect();
    assert_eq!(itens.iter().filter(|i| i.2.is_some()).count(), 3);
    confere_formulas(&p, &itens, |&c| c == correta);
    confere_erros_ligados(&p, erros_da_tabela(&itens));
    let lista_de_cartas = juntar(&(0..CARTAS.len()).map(nome).collect::<Vec<_>>(), "e");
    confere_enunciado(
        &p,
        &[
            format!("Nove cartas têm figuras coloridas: {lista_de_cartas}").as_str(),
            "só a cor ao Nuno e só a forma à Sara",
            "Não sei qual é a carta, e sei que a Sara também não sabe.",
            "Agora eu sei.",
            "Agora eu também sei.",
        ],
    );
}

#[test]
fn q20_papel_dobrado() {
    const LADO: i64 = 10;
    // Distância de cada ponta ao longo do cateto: B a 2 cm, D a 4 cm.
    const PONTA_B: i64 = 2;
    const PONTA_D: i64 = 4;
    let (_, p) = questao(20);
    // O triângulo tem o ângulo reto em A = (0, 0), B = (10, 0) e D = (0, 10); a hipotenusa BD é x + y = 10.
    let (a, b, d): (Ponto, Ponto, Ponto) = ((0, 0), (LADO, 0), (0, LADO));
    let na_hipotenusa = |x: i64| -> i64 { LADO - x };
    // A dobra de B é a reta x = 10 − 2; a de D, y = 10 − 4. Cada uma corta a hipotenusa num ponto.
    let linha_b = LADO - PONTA_B;
    let linha_d = LADO - PONTA_D;
    let (b1, b2) = ((linha_b, 0), (linha_b, na_hipotenusa(linha_b)));
    let (d1, d2) = ((0, linha_d), (na_hipotenusa(linha_d), linha_d));
    // Força bruta: a área do triângulo e da figura final pelo cadarço e pela contagem de pontos da malha (teorema de Pick).
    let triangulo = area_em_fr(&[a, b, d]);
    let ponta_de_b = area_em_fr(&[b1, b, b2]);
    let ponta_de_d = area_em_fr(&[d1, d, d2]);
    let figura_final = area_em_fr(&[a, b1, b2, d2, d1]);
    assert_eq!(triangulo.inteiro(), LADO * LADO / 2);
    assert_eq!((ponta_de_b.inteiro(), ponta_de_d.inteiro()), (2, 8));
    let correta = figura_final.inteiro();
    // Segundo caminho (o da solução): o triângulo menos as duas pontas, de catetos iguais (ângulos de 45 graus).
    assert_eq!(ponta_de_b, Fr::de(PONTA_B * PONTA_B) / Fr::de(2));
    assert_eq!(ponta_de_d, Fr::de(PONTA_D * PONTA_D) / Fr::de(2));
    assert_eq!(correta, (triangulo - ponta_de_b - ponta_de_d).inteiro());
    assert_eq!(correta, 40);
    // As partes dobradas (as pontas refletidas na linha de dobra) caem dentro da figura e não se tocam.
    let reflexo_b = (2 * linha_b - b.0, b.1);
    let reflexo_d = (d.0, 2 * linha_d - d.1);
    let cabe = |(x, y): Ponto| x >= 0 && y >= 0 && x <= linha_b && y <= linha_d && x + y <= LADO;
    assert!(
        [b1, b2, reflexo_b, d1, d2, reflexo_d]
            .iter()
            .all(|&q| cabe(q))
    );
    let (caixa_b, caixa_d) = ((reflexo_b.0, b1.0), (d1.0, d2.0));
    assert!(caixa_b.0 > caixa_d.1, "as dobras não se tocam");
    // Regras dos erros: tira as pontas e de novo a mesma área; esquece a ponta de B; não dobra as pontas.
    let tira_duas_vezes = (triangulo - Fr::de(2) * (ponta_de_b + ponta_de_d)).inteiro();
    let esquece_uma_ponta = (triangulo - ponta_de_d).inteiro();
    let so_a_diagonal = triangulo.inteiro();
    let alts: Vec<AlternativaNumerica<i64>> = vec![
        (tira_duas_vezes, Some("e-tira-duas-vezes")),
        (correta, None),
        (esquece_uma_ponta, Some("e-esquece-uma-ponta")),
        (46, None),
        (so_a_diagonal, Some("e-so-a-diagonal")),
    ];
    confere_alternativas_por(&p, &alts, |v| *v == correta);
    confere_erros_ligados(&p, erros_das_alternativas(&alts));
    assert!(![LADO, PONTA_B, PONTA_D].contains(&correta));
    confere_enunciado(
        &p,
        &[
            "de 10 cm de lado",
            "a 2 cm de B",
            "a 4 cm de D",
            "perpendicular a AB",
            "perpendicular a AD",
        ],
    );
}
