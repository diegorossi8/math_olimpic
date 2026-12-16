//! Questões 1 a 3: o número escondido (verdade e mentira), o varal de bandeirinhas (restos) e os quadrados dos pontos
//! médios (áreas).

use crate::comum::aulas::{Fr, erros_com_valor, inteiro, lista, mdc, so_um};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, itens,
};
use crate::{ID, questao};
use olimpic_core::aula::Resposta;

// ---------------------------------------------------------------------------------------------------------------
// q1: o número escondido
// ---------------------------------------------------------------------------------------------------------------

/// As respostas verdadeiras às cinco perguntas sobre `n`, na ordem: par, maior que 10, três algarismos, múltiplo de 3,
/// múltiplo de 4.
fn verdades(n: i64) -> [bool; 5] {
    [
        n % 2 == 0,
        n > 10,
        n.to_string().len() == 3,
        n % 3 == 0,
        n % 4 == 0,
    ]
}

/// O que Lia responde para `n`: a verdade ou, se mente, o contrário dela em todas.
fn respostas(n: i64, mente: bool) -> [bool; 5] {
    verdades(n).map(|v| v != mente)
}

fn quantos_sim(r: [bool; 5]) -> i64 {
    r.iter().filter(|s| **s).count() as i64
}

fn sim_nao(r: [bool; 5]) -> String {
    r.map(|s| if s { "sim" } else { "não" }).join(", ")
}

/// Os índices (de 0) das perguntas cuja resposta Téo ouviu no item (c): a pergunta 3 (índice 2) não foi ouvida.
const OUVIDAS_EM_C: [usize; 4] = [0, 1, 3, 4];

#[test]
fn q1_numero_escondido() {
    const QUADRO: [i64; 9] = [6, 8, 9, 10, 12, 14, 15, 20, 30];
    const PERGUNTAS: [&str; 5] = [
        "1. O número é par?",
        "2. O número é maior que 10?",
        "3. O número tem três algarismos?",
        "4. O número é múltiplo de 3?",
        "5. O número é múltiplo de 4?",
    ];
    const ESCOLHA_DE_A: i64 = 10;
    // Respostas às perguntas 1, 2, 4 e 5, na ordem (o item c não dá a da pergunta 3).
    const DADAS_EM_C: [bool; 4] = [true, true, false, true];
    let q = questao(1);

    // O enunciado diz o quadro e as perguntas em palavras; a figura mostra o mesmo quadro, na mesma ordem.
    let quadro = lista(&QUADRO, "e");
    let figura = q.figura.as_deref().expect("a questão tem figura");
    assert_eq!(
        crate::comum::aulas::numeros_do_texto(figura),
        QUADRO,
        "a figura mostra o quadro do enunciado"
    );

    // Cenário: os 9 números × {mente, diz a verdade} dão 18 padrões de resposta, todos diferentes. Por isso cada padrão
    // diz o número e a atitude de Lia, e os itens têm uma só resposta.
    let mut padroes: Vec<([bool; 5], i64, bool)> = Vec::new();
    for n in QUADRO {
        for mente in [false, true] {
            padroes.push((respostas(n, mente), n, mente));
        }
    }
    for (i, (p, n, m)) in padroes.iter().enumerate() {
        for (outro, n2, m2) in &padroes[i + 1..] {
            assert_ne!(
                p, outro,
                "({n}, {m}) e ({n2}, {m2}) dão as mesmas respostas"
            );
        }
    }

    // (a) Conta os sim do 10 com mentira. Segundo caminho: quem mente troca todo sim por não, então tem 5 − (sim da
    // verdade).
    let a = quantos_sim(respostas(ESCOLHA_DE_A, true));
    assert_eq!(a, 5 - quantos_sim(verdades(ESCOLHA_DE_A)));
    let a_diz_a_verdade = quantos_sim(respostas(ESCOLHA_DE_A, false));

    // (b) A única pergunta com a mesma resposta verdadeira para todos os números do quadro. Segundo caminho: nenhum
    // número do quadro passa de 99, então ninguém tem três algarismos.
    let iguais_para_todos: Vec<usize> = (0..5)
        .filter(|&i| {
            QUADRO
                .iter()
                .all(|&n| verdades(n)[i] == verdades(QUADRO[0])[i])
        })
        .map(|i| i + 1)
        .collect();
    let b = so_um(iguais_para_todos) as i64;
    assert!(QUADRO.iter().all(|&n| n < 100) && b == 3);
    // Erro: entre as outras, a pergunta cuja resposta verdadeira se repete em mais números do quadro, max(sim, não).
    let sim_por_pergunta = |i: usize| QUADRO.iter().filter(|&&n| verdades(n)[i]).count();
    let repeticoes = |i: usize| sim_por_pergunta(i).max(QUADRO.len() - sim_por_pergunta(i));
    let mais_repetida_i = so_um(
        (0..5)
            .filter(|&i| i + 1 != b as usize)
            .filter(|&i| {
                (0..5)
                    .filter(|&j| j + 1 != b as usize)
                    .all(|j| repeticoes(i) >= repeticoes(j))
            })
            .collect(),
    );
    let mais_repetida = mais_repetida_i as i64 + 1;
    // A descrição do erro diz "sim para 7 dos 9".
    assert_eq!(sim_por_pergunta(mais_repetida_i), 7);
    assert_eq!(QUADRO.len(), 9);
    // A resposta sim à pergunta 3 mostra a mentira, e não, a verdade: confere em todos os números.
    assert!(
        QUADRO
            .iter()
            .all(|&n| !respostas(n, false)[2] && respostas(n, true)[2])
    );

    // (c) Sem a resposta da pergunta 3, quais (número, atitude) combinam com as quatro respostas ouvidas. Cada
    // atitude dá um só número, então são dois números diferentes.
    let combina = |p: &[bool; 5]| {
        OUVIDAS_EM_C
            .iter()
            .zip(DADAS_EM_C)
            .all(|(&i, dada)| p[i] == dada)
    };
    let candidatos: Vec<(i64, bool)> = padroes
        .iter()
        .filter(|(p, _, _)| combina(p))
        .map(|&(_, n, m)| (n, m))
        .collect();
    let (com_verdade, com_mentira) = (
        so_um(candidatos.iter().filter(|c| !c.1).collect()).0,
        so_um(candidatos.iter().filter(|c| c.1).collect()).0,
    );
    assert_ne!(com_verdade, com_mentira);
    let c = candidatos.len() as i64;
    // Segundo caminho: filtrar os números pelas propriedades, direto e invertidas.
    let por_propriedades = |inverte: bool| {
        so_um(
            QUADRO
                .iter()
                .copied()
                .filter(|&n| {
                    let v = verdades(n);
                    OUVIDAS_EM_C
                        .iter()
                        .zip(DADAS_EM_C)
                        .all(|(&i, dada)| v[i] == (dada != inverte))
                })
                .collect(),
        )
    };
    assert_eq!(
        (por_propriedades(false), por_propriedades(true)),
        (com_verdade, com_mentira)
    );
    // Erro: supõe a verdade e só conta o número dela.
    let so_uma_atitude = candidatos.iter().filter(|c| !c.1).count() as i64;

    let ouvidas: Vec<String> = DADAS_EM_C
        .iter()
        .map(|&s| if s { "sim" } else { "não" }.to_string())
        .collect();
    let sequencia = format!("Lia respondeu {} e {}", ouvidas[..3].join(", "), ouvidas[3]);
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-diz-a-verdade", a_diz_a_verdade)]),
        &[
            quadro.as_str(),
            "cinco perguntas",
            "dar sempre o contrário da verdade",
            &PERGUNTAS.join(" "),
            &format!("Lia escolheu o {ESCOLHA_DE_A}"),
            "o contrário da verdade em todas as respostas",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-pergunta-mais-repetida", mais_repetida)]),
        &["mesma para todos os números do quadro"],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[("e-so-uma-atitude", so_uma_atitude)]),
        &[
            "não ouviu a resposta da pergunta 3",
            sequencia.as_str(),
            "às perguntas 1, 2, 4 e 5",
        ],
    );
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        1,
        "a",
        &[
            format!("Ela respondeu sim {a} vezes"),
            format!("a verdade é {}", sim_nao(verdades(ESCOLHA_DE_A))),
            format!("Lia responde {}", sim_nao(respostas(ESCOLHA_DE_A, true))),
        ],
    );
    confere_solucao_do_item(
        ID,
        1,
        "c",
        &[
            format!("só o {com_verdade} serve"),
            format!("só o {com_mentira} serve"),
            format!("{c} números, {com_mentira} e {com_verdade}"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        1,
        &[
            ("a-resposta", R, 2, None),
            ("a-respostas", J, 4, Some("e-diz-a-verdade")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-sempre-nao", J, 3, Some("e-pergunta-mais-repetida")),
            ("b-mentira", J, 2, None),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-verdade", J, 2, None),
            ("c-mentira", J, 3, Some("e-so-uma-atitude")),
        ],
    );
    // Nenhum item de q1 usa `confere_resposta_fora_dos_dados`: o (b) responde o número de uma pergunta e os
    // números de pergunta (1 a 5) também são rótulos no enunciado.
}

// ---------------------------------------------------------------------------------------------------------------
// q2: o varal de bandeirinhas
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q2_varal_de_bandeirinhas() {
    const TOTAL: usize = 92;
    const JANELA: usize = 8;
    const AMARELAS_NA_JANELA: usize = 4;
    const PRIMEIRAS_AZUIS: usize = 4;
    const TRECHO: (usize, usize) = (30, 50);
    let q = questao(2);

    // Cenário. A janela 1 a 8 tem as 4 primeiras azuis e 4 amarelas: sobra uma só escolha para as posições 5 a 8.
    // `amarela[p]` para p de 1 a TOTAL (o índice 0 não é usado).
    let mut amarela = [false; TOTAL + 1];
    let primeira: Vec<Vec<bool>> = (0..1_u32 << (JANELA - PRIMEIRAS_AZUIS))
        .map(|m| {
            (0..JANELA - PRIMEIRAS_AZUIS)
                .map(|k| m >> k & 1 == 1)
                .collect::<Vec<bool>>()
        })
        .filter(|cores| cores.iter().filter(|a| **a).count() == AMARELAS_NA_JANELA)
        .collect();
    for (k, cor) in so_um(primeira).into_iter().enumerate() {
        amarela[PRIMEIRAS_AZUIS + 1 + k] = cor;
    }
    // Cada posição seguinte: a janela que a termina precisa de exatamente 4 amarelas, e só uma cor serve.
    for p in JANELA + 1..=TOTAL {
        let ja = amarela[p - JANELA + 1..p].iter().filter(|a| **a).count();
        let opcoes: Vec<bool> = [false, true]
            .into_iter()
            .filter(|&cor| ja + usize::from(cor) == AMARELAS_NA_JANELA)
            .collect();
        amarela[p] = so_um(opcoes);
    }
    // Confere a regra do enunciado em todas as janelas do varal construído.
    for inicio in 1..=TOTAL - JANELA + 1 {
        let n = amarela[inicio..inicio + JANELA]
            .iter()
            .filter(|a| **a)
            .count();
        assert_eq!(n, AMARELAS_NA_JANELA, "janela que começa na {inicio}");
    }
    assert!((1..=PRIMEIRAS_AZUIS).all(|p| !amarela[p]));

    // (a) Azuis do varal. Segundo caminho: as primeiras mais os grupos inteiros de 8 que sobram, cada um com 4 azuis.
    let azuis = (1..=TOTAL).filter(|&p| !amarela[p]).count() as i64;
    let resto = TOTAL - PRIMEIRAS_AZUIS;
    assert_eq!(resto % JANELA, 0);
    let grupos = (resto / JANELA) as i64;
    let por_grupos = PRIMEIRAS_AZUIS as i64 + grupos * (JANELA - AMARELAS_NA_JANELA) as i64;
    assert_eq!(azuis, por_grupos);
    let e_metade = (TOTAL / 2) as i64;
    let e_so_os_grupos = grupos * (JANELA - AMARELAS_NA_JANELA) as i64;

    // (b) Última amarela. Segundo caminho: o resto da divisão por 8 da posição (os restos das amarelas da primeira
    // janela, 5, 6, 7 e 0, valem para todo o varal).
    let restos_amarelos: Vec<usize> = (1..=JANELA)
        .filter(|&p| amarela[p])
        .map(|p| p % JANELA)
        .collect();
    let amarela_pelo_resto = |p: usize| restos_amarelos.contains(&(p % JANELA));
    let ultima = (1..=TOTAL).rev().find(|&p| amarela[p]).expect("há amarela") as i64;
    let pelo_resto = (1..=TOTAL)
        .rev()
        .find(|&p| amarela_pelo_resto(p))
        .expect("há amarela") as i64;
    assert_eq!(ultima, pelo_resto);
    assert!(!amarela[TOTAL], "o varal termina em azul");
    let e_ultima_e_amarela = TOTAL as i64;
    // Erro: a primeira bandeirinha do último grupo de amarelas.
    let mut inicio_do_grupo = ultima as usize;
    while amarela[inicio_do_grupo - 1] {
        inicio_do_grupo -= 1;
    }
    let e_primeira_do_bloco = inicio_do_grupo as i64;

    // (c) Amarelas do trecho. Segundo caminho: os restos.
    let (de, ate) = TRECHO;
    let no_trecho = (de..=ate).filter(|&p| amarela[p]).count() as i64;
    let pelos_restos = (de..=ate).filter(|&p| amarela_pelo_resto(p)).count() as i64;
    assert_eq!(no_trecho, pelos_restos);
    let bandeirinhas_do_trecho = ate - de + 1;
    let e_metade_do_trecho = (bandeirinhas_do_trecho / 2) as i64;

    let total = format!("{TOTAL} bandeirinhas");
    let janela = format!(
        "quaisquer {JANELA} bandeirinhas seguidas, exatamente {AMARELAS_NA_JANELA} são amarelas"
    );
    confere_item_numerico(
        &q,
        "a",
        inteiro(azuis),
        erros_com_valor(&[("e-metade", e_metade), ("e-so-os-grupos", e_so_os_grupos)]),
        &[
            total.as_str(),
            janela.as_str(),
            "quatro primeiras bandeirinhas do varal são azuis",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(ultima),
        erros_com_valor(&[
            ("e-ultima-e-amarela", e_ultima_e_amarela),
            ("e-primeira-do-bloco", e_primeira_do_bloco),
        ]),
        &["última bandeirinha amarela"],
    );
    let trecho = format!("da bandeirinha {de} até a bandeirinha {ate}, contando as duas");
    confere_item_numerico(
        &q,
        "c",
        inteiro(no_trecho),
        erros_com_valor(&[("e-metade-do-trecho", e_metade_do_trecho)]),
        &[trecho.as_str()],
    );
    for (item, r) in [("a", azuis), ("b", ultima), ("c", no_trecho)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!(
                "{grupos} grupos de {JANELA}: {grupos} × {AMARELAS_NA_JANELA} = {e_so_os_grupos} azuis"
            ),
            format!("{PRIMEIRAS_AZUIS} + {e_so_os_grupos} = {azuis}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "b",
        &[format!(
            "{TOTAL} = {} × {JANELA} + {PRIMEIRAS_AZUIS}, as bandeirinhas {} a {TOTAL} são azuis",
            TOTAL / JANELA,
            TOTAL - PRIMEIRAS_AZUIS + 1
        )],
    );
    let amarelas_do_trecho: Vec<i64> = (de..=ate)
        .filter(|&p| amarela[p])
        .map(|p| p as i64)
        .collect();
    confere_solucao_do_item(
        ID,
        2,
        "c",
        &[format!(
            "a {}, {}, {}, {}, {}, {}, {}, {}, {}, {} e {}",
            amarelas_do_trecho[0],
            amarelas_do_trecho[1],
            amarelas_do_trecho[2],
            amarelas_do_trecho[3],
            amarelas_do_trecho[4],
            amarelas_do_trecho[5],
            amarelas_do_trecho[6],
            amarelas_do_trecho[7],
            amarelas_do_trecho[8],
            amarelas_do_trecho[9],
            amarelas_do_trecho[10]
        )],
    );

    confere_criterios_da_questao(
        ID,
        2,
        &[
            ("a-resposta", R, 2, None),
            ("a-grupos", J, 4, Some("e-so-os-grupos")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-periodo", J, 3, Some("e-sem-periodo")),
            ("b-fim", J, 2, Some("e-ultima-e-amarela")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-cores", J, 3, Some("e-sem-periodo")),
            ("c-contagem", J, 2, Some("e-metade-do-trecho")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: os quadrados dos pontos médios
// ---------------------------------------------------------------------------------------------------------------

type Ponto = (Fr, Fr);

/// A área do polígono de vértices em ordem (fórmula dos cadarços), exata.
fn area(vertices: &[Ponto]) -> Fr {
    let mut dobro = Fr::de(0);
    for (i, (x1, y1)) in vertices.iter().enumerate() {
        let (x2, y2) = vertices[(i + 1) % vertices.len()];
        dobro = dobro + *x1 * y2 - x2 * *y1;
    }
    let area = dobro * Fr::novo(1, 2);
    if area < Fr::de(0) {
        Fr::de(0) - area
    } else {
        area
    }
}

/// Os pontos médios dos lados do polígono, na ordem dos lados.
fn pontos_medios(vertices: &[Ponto]) -> Vec<Ponto> {
    let meio = Fr::novo(1, 2);
    (0..vertices.len())
        .map(|i| {
            let (x1, y1) = vertices[i];
            let (x2, y2) = vertices[(i + 1) % vertices.len()];
            ((x1 + x2) * meio, (y1 + y2) * meio)
        })
        .collect()
}

#[test]
fn q3_quadrados_dos_meios() {
    const LADO: i64 = 12;
    let q = questao(3);
    let l = Fr::de(LADO);
    let zero = Fr::de(0);
    // Os quadrados: ABCD, o inclinado (pontos médios de ABCD), o do meio (pontos médios do inclinado) e os seguintes.
    let mut quadrados: Vec<Vec<Ponto>> = vec![vec![(zero, zero), (l, zero), (l, l), (zero, l)]];
    for _ in 0..6 {
        let proximo = pontos_medios(quadrados.last().expect("há quadrado"));
        quadrados.push(proximo);
    }
    let areas: Vec<Fr> = quadrados.iter().map(|v| area(v)).collect();
    // Segundo caminho: cada quadrado novo tem metade da área do anterior.
    for k in 1..quadrados.len() {
        assert_eq!(
            areas[k],
            areas[k - 1] * Fr::novo(1, 2),
            "quadrado {}",
            k + 1
        );
    }
    // O quadrado do meio tem os lados paralelos aos de ABCD (horizontais e verticais); o inclinado, não.
    let paralelo =
        |v: &[Ponto]| (0..4).all(|i| v[i].0 == v[(i + 1) % 4].0 || v[i].1 == v[(i + 1) % 4].1);
    assert!(paralelo(&quadrados[0]) && paralelo(&quadrados[2]) && !paralelo(&quadrados[1]));

    // (a) Área do inclinado. Segundo caminho: ABCD menos os 4 triângulos verdes dos cantos (catetos de metade do lado).
    let (abcd, inclinado, meio) = (areas[0], areas[1], areas[2]);
    let cateto = l * Fr::novo(1, 2);
    let triangulo_verde = cateto * cateto * Fr::novo(1, 2);
    assert_eq!(inclinado, abcd - triangulo_verde * Fr::de(4));
    // Os triângulos dos cantos, pela fórmula dos cadarços: cada canto e os dois pontos médios vizinhos.
    for i in 0..4 {
        let canto = quadrados[0][(i + 1) % 4];
        let m_antes = quadrados[1][i];
        let m_depois = quadrados[1][(i + 1) % 4];
        assert_eq!(area(&[canto, m_depois, m_antes]), triangulo_verde);
    }
    let e_lado_pela_metade = (cateto * cateto).inteiro();
    let e_area_de_abcd = (l * l).inteiro();

    // (b) Região laranja: 4 triângulos entre o inclinado e o do meio, cada um com o vértice do inclinado e os dois
    // pontos médios vizinhos. Segundo caminho: inclinado menos meio.
    let triangulo_laranja = |i: usize| {
        let vertice = quadrados[1][(i + 1) % 4];
        area(&[quadrados[2][i], vertice, quadrados[2][(i + 1) % 4]])
    };
    let laranja = (0..4).map(triangulo_laranja).fold(zero, |s, a| s + a);
    assert_eq!(laranja, inclinado - meio);
    let verde = abcd - inclinado;
    assert_eq!(verde + laranja + meio, abcd, "as três regiões cobrem ABCD");
    let e_subtrai_do_grande = (abcd - meio).inteiro();
    // Duas origens para o mesmo valor: a área verde e a do quadrado inclinado inteiro.
    let e_troca_as_regioes = verde.inteiro();
    assert_eq!(verde, inclinado);

    // (c) O 6º quadrado é o de índice 5. Erros: uma metade a mais (7º) e uma a menos (5º).
    let sexto = areas[5];
    let e_um_passo_a_mais = areas[6];
    let e_um_passo_a_menos = areas[4];

    // A figura: 13 linhas e 25 colunas, 2 colunas por centímetro e 1 linha por centímetro; todo vértice de quadrado
    // desenhado (ABCD, inclinado e meio) é um `+`.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<Vec<char>> = figura.lines().map(|l| l.chars().collect()).collect();
    assert_eq!(linhas.len() as i64, LADO + 1);
    assert_eq!(
        linhas.iter().map(Vec::len).max(),
        Some(2 * LADO as usize + 1)
    );
    for quadrado in &quadrados[..3] {
        for (x, y) in quadrado {
            let (coluna, linha) = ((*x * Fr::de(2)).inteiro(), y.inteiro());
            assert_eq!(
                linhas[linha as usize][coluna as usize],
                '+',
                "vértice ({}, {}) fora da figura",
                x.texto(),
                y.texto()
            );
        }
    }
    // O quadrado do meio é o azul (`#`) e os cantos de ABCD fora do inclinado são os verdes (`.`).
    assert!(linhas[5][10] == '#' && linhas[1][1] == '.' && linhas[6][3] == ' ');

    let lado = format!("lado {LADO} cm");
    confere_item_numerico(
        &q,
        "a",
        inteiro(inclinado.inteiro()),
        erros_com_valor(&[
            ("e-lado-pela-metade", e_lado_pela_metade),
            ("e-area-de-abcd", e_area_de_abcd),
        ]),
        &[lado.as_str(), "ponto médio", "quadrado inclinado"],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(laranja.inteiro()),
        erros_com_valor(&[
            ("e-subtrai-do-grande", e_subtrai_do_grande),
            ("e-troca-as-regioes", e_troca_as_regioes),
        ]),
        &["4 triângulos entre o quadrado inclinado e o quadrado do meio são laranja"],
    );
    confere_item_numerico(
        &q,
        "c",
        sexto.numero(),
        vec![
            (
                "e-um-passo-a-mais".to_string(),
                Some(e_um_passo_a_mais.numero()),
            ),
            (
                "e-um-passo-a-menos".to_string(),
                Some(e_um_passo_a_menos.numero()),
            ),
        ],
        &["Contando ABCD como o 1º quadrado", "o 6º quadrado"],
    );
    // A unidade das três respostas é centímetros quadrados.
    for i in itens(&q) {
        let Resposta::Numerica(n) = i.resposta.as_ref().expect("resposta") else {
            panic!("numérica")
        };
        assert_eq!(
            n.unidade.as_deref(),
            Some("centímetros quadrados"),
            "{}",
            i.id
        );
    }
    confere_resposta_fora_dos_dados(&q, "a", inclinado.inteiro());
    confere_resposta_fora_dos_dados(&q, "b", laranja.inteiro());
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!(
                "{} × {} ÷ 2 = {} centímetros quadrados",
                cateto.inteiro(),
                cateto.inteiro(),
                triangulo_verde.inteiro()
            ),
            format!(
                "{} − {} = {} centímetros quadrados",
                abcd.inteiro(),
                verde.inteiro(),
                inclinado.inteiro()
            ),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!(
                "{} ÷ 2 = {} centímetros quadrados",
                inclinado.inteiro(),
                meio.inteiro()
            ),
            format!(
                "{} − {} = {} centímetros quadrados",
                inclinado.inteiro(),
                meio.inteiro(),
                laranja.inteiro()
            ),
        ],
    );
    let metades: Vec<String> = areas[..5].iter().map(|a| a.texto()).collect();
    let sexto_em_decimal = sexto.decimal().expect("o 6º quadrado tem escrita decimal");
    confere_solucao_do_item(
        ID,
        3,
        "c",
        &[
            format!("{} e {sexto_em_decimal}", metades.join(", ")),
            format!("O 6º quadrado tem {sexto_em_decimal} centímetros quadrados"),
        ],
    );
    // O mdc só aparece aqui para provar que as áreas são frações irredutíveis (9/2 e não 18/4).
    assert_eq!(mdc(sexto.n, sexto.d), 1);

    confere_criterios_da_questao(
        ID,
        3,
        &[
            ("a-resposta", R, 2, None),
            ("a-metade", J, 4, Some("e-lado-pela-metade")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-meio", J, 3, None),
            ("b-diferenca", J, 2, Some("e-subtrai-do-grande")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-metade", J, 3, None),
            ("c-conta", J, 2, Some("e-um-passo-a-mais")),
        ],
    );
}
