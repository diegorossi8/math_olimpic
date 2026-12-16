//! Questões 1 a 3: a torre em degraus (visão espacial), as tábuas em catavento (perímetro e área) e a bandeira
//! cortada (áreas por decomposição).

use std::collections::BTreeSet;

use crate::comum::aulas::{combinacoes, erros_com_valor, inteiro, so_um, unidos};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, mesmo_valor,
};
use crate::comum::figuras::{Pos, figura_da, grade, pecas_cobrem};
use crate::comum::poligonos::{Ponto, area_do_poligono};
use crate::{ID, questao};

// ---------------------------------------------------------------------------------------------------------------
// q1: a torre em degraus
// ---------------------------------------------------------------------------------------------------------------

/// Um cubinho da torre: (x, y, z), com o centro da torre em x = y = 0 e a base em z = 0.
type Cubo = (i32, i32, i32);

/// O lado da camada `t` (0 é a do topo): cada camada tem 2 cubinhos a mais de lado que a camada logo acima.
fn lado_da_camada(t: usize) -> usize {
    1 + 2 * t
}

/// A torre de `camadas` camadas, cada uma centrada sobre a de baixo (sobra uma volta de cubinhos de cada lado).
fn torre(camadas: usize) -> BTreeSet<Cubo> {
    let mut cubos = BTreeSet::new();
    for t in 0..camadas {
        // A camada de lado 2t + 1, centrada em 0, vai de −t a t nas duas direções.
        let raio = t as i32;
        let z = (camadas - 1 - t) as i32;
        for x in -raio..=raio {
            for y in -raio..=raio {
                cubos.insert((x, y, z));
            }
        }
    }
    cubos
}

/// Os seis vizinhos de um cubinho (uma face de cada).
const VIZINHOS: [Cubo; 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

/// As faces pintadas de `c`: as que não encostam em outro cubinho, a de baixo da base (a que está na mesa)
/// incluída. Com `fundo_pintado` falso, a face apoiada na mesa não conta (o erro `e-esquece-o-fundo`).
fn faces_pintadas(torre: &BTreeSet<Cubo>, c: Cubo, fundo_pintado: bool) -> usize {
    VIZINHOS
        .iter()
        .filter(|&&(dx, dy, dz)| {
            let vizinho = (c.0 + dx, c.1 + dy, c.2 + dz);
            let mesa = vizinho.2 < 0;
            !torre.contains(&vizinho) && (fundo_pintado || !mesa)
        })
        .count()
}

/// Quantos cubinhos da torre de `camadas` camadas têm exatamente `faces` faces pintadas.
fn com_faces(camadas: usize, faces: usize, fundo_pintado: bool) -> usize {
    let t = torre(camadas);
    t.iter()
        .filter(|&&c| faces_pintadas(&t, c, fundo_pintado) == faces)
        .count()
}

/// A figura da torre vista de frente: um `[]` por cubinho da fileira da frente de cada camada, de cima para baixo,
/// cada linha centrada sobre a camada da base.
fn figura_da_torre(camadas: usize) -> String {
    let t = torre(camadas);
    let fileira_da_frente = |z: i32| {
        let camada: Vec<&Cubo> = t.iter().filter(|c| c.2 == z).collect();
        let da_frente = camada.iter().map(|c| c.1).min().expect("camada");
        camada.iter().filter(|c| c.1 == da_frente).count()
    };
    let base = fileira_da_frente(0);
    (0..camadas as i32)
        .rev()
        .map(|z| {
            let n = fileira_da_frente(z);
            format!("{}{}", " ".repeat(base - n), "[]".repeat(n))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn q1_torre_em_degraus() {
    // As torres dos itens (a) e (c), a do item (b) e da figura, e as faces pedidas.
    const CAMADAS_A: usize = 5;
    const CAMADAS_B: usize = 4;
    const FACES_B: usize = 2;
    const FACES_C: usize = 0;
    let q = questao(1);

    // Cenário: a torre é montada cubinho a cubinho; cada camada tem o lado esperado e é centrada sobre a de baixo
    // (todo cubinho tem o de baixo, e o lado cresce 2 a cada camada).
    let torre_a = torre(CAMADAS_A);
    let lados_a: Vec<usize> = (0..CAMADAS_A).map(lado_da_camada).collect();
    let quadrados_a: Vec<usize> = lados_a.iter().map(|l| l * l).collect();
    let extensao = |z: i32| {
        let xs: Vec<i32> = torre_a.iter().filter(|c| c.2 == z).map(|c| c.0).collect();
        xs.iter().max().expect("camada") - xs.iter().min().expect("camada") + 1
    };
    for z in 0..CAMADAS_A as i32 - 1 {
        assert_eq!(extensao(z), extensao(z + 1) + 2, "camada {z}");
    }
    assert!(
        torre_a
            .iter()
            .filter(|c| c.2 > 0)
            .all(|&(x, y, z)| torre_a.contains(&(x, y, z - 1)))
    );
    assert_eq!(figura_da(&q), figura_da_torre(CAMADAS_B));

    // (a) Quantos cubinhos tem a torre. Segundo caminho: a soma dos quadrados dos lados.
    let a = torre_a.len() as i64;
    assert_eq!(a, quadrados_a.iter().sum::<usize>() as i64);
    // Erros: soma os lados das camadas; só a base.
    let e_soma_os_lados = lados_a.iter().sum::<usize>() as i64;
    let e_so_a_base = *quadrados_a.last().expect("camadas") as i64;

    // (b) Exatamente duas faces na torre de 4 camadas. Segundo caminho: nas camadas entre o topo e a base, os cubinhos da beira que
    // não são cantos (lado − 2 em cada um dos 4 lados); na base, a face de baixo pintada faz a beira ter 3
    // faces, os cantos 4 e o resto 1 (nenhum tem 2); o cubinho do topo tem 5.
    let torre_b = torre(CAMADAS_B);
    let b = com_faces(CAMADAS_B, FACES_B, true) as i64;
    let meio_b: Vec<usize> = (1..CAMADAS_B - 1).rev().map(lado_da_camada).collect();
    let partes_b: Vec<usize> = meio_b.iter().map(|l| 4 * (l - 2)).collect();
    assert_eq!(b, partes_b.iter().sum::<usize>() as i64);
    let raio_da_base = (CAMADAS_B - 1) as i32;
    for &c in torre_b.iter().filter(|c| c.2 == 0) {
        let beira = c.0.abs().max(c.1.abs()) == raio_da_base;
        let canto = c.0.abs() == raio_da_base && c.1.abs() == raio_da_base;
        let esperadas = if canto {
            4
        } else if beira {
            3
        } else {
            1
        };
        assert_eq!(faces_pintadas(&torre_b, c, true), esperadas, "{c:?}");
    }
    assert_eq!(
        faces_pintadas(&torre_b, (0, 0, CAMADAS_B as i32 - 1), true),
        5
    );
    // Erros: só a camada entre o topo e a base de maior lado; o fundo da base tratado como não pintado.
    let e_so_uma_camada_b = partes_b[0] as i64;
    let e_esquece_o_fundo_b = com_faces(CAMADAS_B, FACES_B, false) as i64;
    let extra_b = e_esquece_o_fundo_b - b;
    assert_eq!(
        extra_b as usize,
        4 * (lado_da_camada(CAMADAS_B - 1) - 2),
        "os da beira da base que não são cantos"
    );

    // (c) Nenhuma face pintada na torre de 5 camadas. Segundo caminho: um miolo (lado − 2) por camada entre o topo e a base.
    let c = com_faces(CAMADAS_A, FACES_C, true) as i64;
    let miolos_c: Vec<usize> = (1..CAMADAS_A - 1)
        .map(|t| (lado_da_camada(t) - 2).pow(2))
        .collect();
    assert_eq!(c, miolos_c.iter().sum::<usize>() as i64);
    // Erros: só o miolo da camada entre o topo e a base de maior lado; o fundo tratado como não pintado.
    let e_so_uma_camada_c = *miolos_c.last().expect("camadas entre o topo e a base") as i64;
    let e_esquece_o_fundo_c = com_faces(CAMADAS_A, FACES_C, false) as i64;
    let extra_c = e_esquece_o_fundo_c - c;
    assert_eq!(
        extra_c as usize,
        (lado_da_camada(CAMADAS_A - 1) - 2).pow(2),
        "o miolo da base"
    );

    let l = lado_da_camada;
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-soma-os-lados", e_soma_os_lados),
            ("e-so-a-base", e_so_a_base),
        ]),
        &[
            &format!(
                "{} cubinhos a mais de lado que a camada logo acima",
                l(1) - l(0)
            ),
            &format!(
                "({0} × {0}, depois {1} × {1}, depois {2} × {2}",
                l(1),
                l(2),
                l(3)
            ),
            &format!("a torre de {CAMADAS_B} camadas vista de frente"),
            &format!("torre de {CAMADAS_A} camadas"),
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-so-uma-camada", e_so_uma_camada_b),
            ("e-esquece-o-fundo", e_esquece_o_fundo_b),
        ]),
        &[
            &format!("torre de {CAMADAS_B} camadas"),
            "exatamente duas faces pintadas",
        ],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-esquece-o-fundo", e_esquece_o_fundo_c),
            ("e-so-uma-camada", e_so_uma_camada_c),
        ]),
        &[
            &format!("torre de {CAMADAS_A} camadas"),
            "sem nenhuma face pintada",
        ],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // A descrição do erro do fundo cita os cubinhos a mais que ele conta em cada item.
    let fundo = q.erro_previsto("e-esquece-o-fundo").expect("erro previsto");
    for extra in [extra_b, extra_c] {
        assert!(
            fundo.descricao.contains(&extra.to_string()),
            "{extra}: {}",
            fundo.descricao
        );
    }

    // As contas da solução vêm dos dados.
    let por_camada: Vec<String> = lados_a
        .iter()
        .map(|l| format!("{l} × {l} = {}", l * l))
        .collect();
    let mut contas_a = por_camada;
    contas_a.push(format!("{} = {a}", unidos(&quadrados_a, " + ")));
    confere_solucao_do_item(ID, 1, "a", &contas_a);
    let mut contas_b: Vec<String> = meio_b
        .iter()
        .map(|l| format!("{} × 4 = {}", l - 2, 4 * (l - 2)))
        .collect();
    contas_b.push(format!("{} = {b}", unidos(&partes_b, " + ")));
    confere_solucao_do_item(ID, 1, "b", &contas_b);
    confere_solucao_do_item(ID, 1, "c", &[format!("{} = {c}", unidos(&miolos_c, " + "))]);

    confere_criterios_da_questao(
        ID,
        1,
        &[
            ("a-resposta", R, 4, None),
            ("a-camadas", J, 6, Some("e-soma-os-lados")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-fundo", J, 8, Some("e-esquece-o-fundo")),
            ("b-conta", J, 7, Some("e-so-uma-camada")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-miolo", J, 8, Some("e-esquece-o-fundo")),
            ("c-soma", J, 7, Some("e-so-uma-camada")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q2: as tábuas em catavento
// ---------------------------------------------------------------------------------------------------------------

/// O perímetro do quadrado de fora (dado dos três itens) e o lado do buraco do item (b).
const PERIMETRO_DE_FORA: usize = 80;
const LADO_DO_BURACO: usize = 8;
/// As medidas (comprimento, largura) da montagem desenhada na figura, diferentes das do problema.
const MEDIDAS_DA_FIGURA: (usize, usize) = (5, 2);

/// A montagem em catavento de quatro tábuas de `c` × `l` (comprimento maior que a largura): cada tábua num canto,
/// com uma ponta encostada no lado maior da seguinte. Devolve a grade do quadrado de fora, de lado `c + l`, com as
/// letras A, B, C e D nas tábuas e `.` no buraco. Pânico se duas tábuas se sobrepõem.
fn catavento(c: usize, l: usize) -> Vec<Vec<char>> {
    let n = c + l;
    let mut grade = vec![vec!['.'; n]; n];
    let tabuas = [
        ('A', 0..l, 0..c),
        ('B', 0..c, c..n),
        ('C', c..n, l..n),
        ('D', l..n, 0..l),
    ];
    for (letra, linhas, colunas) in tabuas {
        for r in linhas {
            for k in colunas.clone() {
                assert_eq!(grade[r][k], '.', "tábuas sobrepostas em ({r}, {k})");
                grade[r][k] = letra;
            }
        }
    }
    grade
}

/// As casas da grade que não são buraco, como posições de uma região.
fn casas_das_tabuas(grade: &[Vec<char>]) -> BTreeSet<Pos> {
    let mut casas = BTreeSet::new();
    for (r, linha) in grade.iter().enumerate() {
        for (k, &ch) in linha.iter().enumerate() {
            if ch != '.' {
                casas.insert((r as i32, k as i32));
            }
        }
    }
    casas
}

#[test]
fn q2_tabuas_em_catavento() {
    let q = questao(2);
    let lado_de_fora = PERIMETRO_DE_FORA / 4;

    // Cenário: toda medida inteira (comprimento > largura) com lado de fora até `lado_de_fora − 1` por tábua é
    // montada em catavento; o quadrado de fora tem lado c + l, as tábuas não se sobrepõem e o buraco é o quadrado
    // central de lado c − l. Valem as de perímetro de fora igual ao dado.
    let maior = lado_de_fora - 1;
    let medidas: Vec<(usize, usize)> = combinacoes(&(1..=maior).collect::<Vec<_>>(), 2)
        .into_iter()
        .map(|p| (p[1], p[0]))
        .collect();
    assert_eq!(medidas.len(), maior * (maior - 1) / 2);
    let mut validas: Vec<(usize, usize)> = Vec::new();
    for &(c, l) in &medidas {
        let g = catavento(c, l);
        assert_eq!(g.len(), c + l);
        let buraco: Vec<(usize, usize)> = (0..c + l)
            .flat_map(|r| (0..c + l).map(move |k| (r, k)))
            .filter(|&(r, k)| g[r][k] == '.')
            .collect();
        assert_eq!(buraco.len(), (c - l) * (c - l), "buraco de ({c}, {l})");
        assert!(
            buraco
                .iter()
                .all(|&(r, k)| (l..c).contains(&r) && (l..c).contains(&k)),
            "o buraco de ({c}, {l}) é o quadrado central"
        );
        if 4 * (c + l) == PERIMETRO_DE_FORA {
            validas.push((c, l));
        }
    }
    // A largura vai de 1 até a metade do lado de fora (o comprimento tem de passar dela).
    assert_eq!(validas.len(), (lado_de_fora - 1) / 2);
    let area_da_tabua = |&(c, l): &(usize, usize)| c * l;
    let area_do_buraco = |&(c, l): &(usize, usize)| (c - l) * (c - l);

    // A figura é a montagem das medidas da figura (4 letras com c × l casas cada e o buraco quadrado).
    let (cf, lf) = MEDIDAS_DA_FIGURA;
    assert!(!validas.contains(&MEDIDAS_DA_FIGURA));
    let da_figura: Vec<Vec<char>> = grade(figura_da(&q))
        .into_iter()
        .map(|linha| linha.into_iter().filter(|&ch| ch != ' ').collect())
        .collect();
    assert_eq!(da_figura, catavento(cf, lf));
    for letra in ['A', 'B', 'C', 'D'] {
        let n = da_figura
            .iter()
            .flatten()
            .filter(|&&ch| ch == letra)
            .count();
        assert_eq!(n, cf * lf, "tábua {letra}");
    }
    assert_eq!(
        da_figura.iter().flatten().filter(|&&ch| ch == '.').count(),
        (cf - lf) * (cf - lf)
    );

    // (a) O perímetro da tábua é o mesmo em toda medida válida. Segundo caminho: 2 vezes o lado de fora.
    let a = mesmo_valor(validas.iter().map(|&(c, l)| 2 * (c + l))) as i64;
    assert_eq!(a as usize, 2 * lado_de_fora);
    // Erro: dá o lado do quadrado de fora.
    let e_lado_e_perimetro = lado_de_fora as i64;

    // (b) A área da tábua quando o buraco tem o lado dado: a única medida válida com esse buraco. Segundo caminho:
    // soma e diferença dão comprimento (soma + diferença) ÷ 2 e largura (soma − diferença) ÷ 2.
    let (c_b, l_b) = so_um(
        validas
            .iter()
            .copied()
            .filter(|&(c, l)| c - l == LADO_DO_BURACO)
            .collect(),
    );
    let b = (c_b * l_b) as i64;
    let (soma, diferenca) = (lado_de_fora, LADO_DO_BURACO);
    assert_eq!((c_b, l_b), ((soma + diferenca) / 2, (soma - diferenca) / 2));
    // Erros: a área do buraco; toma a largura igual ao lado do buraco (comprimento = lado de fora − largura).
    let e_area_do_buraco = (LADO_DO_BURACO * LADO_DO_BURACO) as i64;
    let e_buraco_e_a_largura = (LADO_DO_BURACO * (lado_de_fora - LADO_DO_BURACO)) as i64;
    // Com o comprimento e a largura de (b), quatro tábuas cobrem o anel em volta do buraco (busca de coberturas).
    let grade_b = catavento(c_b, l_b);
    let anel = casas_das_tabuas(&grade_b);
    assert_eq!(anel.len(), 4 * c_b * l_b);
    let retangulo: Vec<Pos> = (0..l_b as i32)
        .flat_map(|r| (0..c_b as i32).map(move |k| (r, k)))
        .collect();
    let coberturas = pecas_cobrem(&anel, &vec![retangulo; 4], true, false);
    assert!(
        !coberturas.is_empty(),
        "o anel não é coberto por quatro tábuas"
    );
    assert!(coberturas.iter().all(|cobertura| cobertura.len() == 4));

    // (c) Em quantas medidas válidas o buraco é maior que a tábua. Segundo caminho: com a largura de 1 a 9, o buraco
    // só diminui e a tábua só aumenta; ganha enquanto a largura é pequena e depois nunca mais.
    let ganha: Vec<bool> = validas
        .iter()
        .map(|m| area_do_buraco(m) > area_da_tabua(m))
        .collect();
    let c = ganha.iter().filter(|&&g| g).count() as i64;
    assert!(ganha.windows(2).all(|j| j[0] >= j[1]));
    assert!(
        validas
            .windows(2)
            .all(|j| area_do_buraco(&j[0]) > area_do_buraco(&j[1])
                && area_da_tabua(&j[0]) < area_da_tabua(&j[1]))
    );
    // Erros: conta todas as medidas válidas; compara o buraco com as quatro tábuas juntas.
    let e_conta_todas = validas.len() as i64;
    let e_compara_com_as_quatro = validas
        .iter()
        .filter(|m| area_do_buraco(m) > 4 * area_da_tabua(m))
        .count() as i64;

    let perimetro = format!("{PERIMETRO_DE_FORA} cm de perímetro");
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-lado-e-perimetro", e_lado_e_perimetro)]),
        &[&perimetro],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-area-do-buraco", e_area_do_buraco),
            ("e-buraco-e-a-largura", e_buraco_e_a_largura),
        ]),
        &[&perimetro, &format!("{LADO_DO_BURACO} cm de lado")],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-conta-todas", e_conta_todas),
            ("e-compara-com-as-quatro", e_compara_com_as_quatro),
        ]),
        &[&perimetro, "quatro iguais a ela"],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    confere_unidade(&q, "a", "centímetros");
    confere_unidade(&q, "b", "centímetros quadrados");

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!("{PERIMETRO_DE_FORA} ÷ 4 = {lado_de_fora}"),
            format!("2 × {lado_de_fora} = {a}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "b",
        &[
            format!("({soma} + {diferenca}) ÷ 2 = {c_b}"),
            format!("({soma} − {diferenca}) ÷ 2 = {l_b}"),
            format!("{c_b} × {l_b} = {b}"),
        ],
    );
    let primeira_derrota = ganha.iter().position(|&g| !g).expect("o buraco perde") + 1;
    let mut contas_c: Vec<String> = validas[..primeira_derrota]
        .iter()
        .map(|m| {
            format!(
                "largura {}: {} contra {}",
                m.1,
                area_do_buraco(m),
                area_da_tabua(m)
            )
        })
        .collect();
    contas_c.push(format!("são {} tábuas possíveis", validas.len()));
    contas_c.push(format!("O buraco é maior em {c} tábuas possíveis"));
    confere_solucao_do_item(ID, 2, "c", &contas_c);

    confere_criterios_da_questao(
        ID,
        2,
        &[
            ("a-resposta", R, 4, None),
            ("a-lado", J, 6, Some("e-lado-e-perimetro")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-buraco", J, 8, Some("e-buraco-e-a-largura")),
            ("b-medidas", J, 7, Some("e-area-do-buraco")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-lista", J, 8, Some("e-conta-todas")),
            ("c-compara", J, 7, Some("e-compara-com-as-quatro")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: a bandeira cortada
// ---------------------------------------------------------------------------------------------------------------

/// A bandeira ABCD: AB = 42 (lado de baixo) e BC = 24; A embaixo à esquerda, B embaixo à direita, C em cima à direita
/// e D em cima à esquerda.
const AB: i64 = 42;
const BC: i64 = 24;
const A: Ponto = (0, 0);
const B: Ponto = (AB, 0);
const C: Ponto = (AB, BC);
const D: Ponto = (0, BC);

/// O ponto Q do lado DC com DQ = `dq`.
fn q_em(dq: i64) -> Ponto {
    (dq, BC)
}

/// A área do triângulo ADQ (0 quando Q coincide com D, que não é um polígono).
fn area_adq(dq: i64) -> i64 {
    if dq == 0 {
        0
    } else {
        area_do_poligono(&[A, D, q_em(dq)])
    }
}

#[test]
fn q3_bandeira_cortada() {
    // Os dados dos itens: DQ do (a) e AP do (c).
    const DQ_A: i64 = 15;
    const AP: i64 = 10;
    let q = questao(3);
    let bandeira = area_do_poligono(&[A, B, C, D]);
    assert_eq!(bandeira, AB * BC);

    // (a) A área do triângulo ADQ com DQ dado. Segundo caminho: metade do retângulo de lados BC e DQ.
    let a = area_adq(DQ_A);
    assert_eq!(a, BC * DQ_A / 2);
    // Erro: a área do retângulo, sem a metade.
    let e_esquece_a_metade = BC * DQ_A;

    // Cenário dos itens (b) e (c): Q percorre todo o lado DC, de DQ = 0 a DQ = AB (AB + 1 casos).
    let casos: Vec<i64> = (0..=AB).collect();
    assert_eq!(casos.len() as i64, AB + 1);
    assert!(
        casos.windows(2).all(|j| area_adq(j[0]) < area_adq(j[1])),
        "a área do triângulo cresce com DQ"
    );

    // (b) O triângulo tem a terça parte da bandeira: um só DQ. Segundo caminho: 2 vezes AB, dividido por 3.
    let b = so_um(
        casos
            .iter()
            .copied()
            .filter(|&dq| 3 * area_adq(dq) == bandeira)
            .collect(),
    );
    assert_eq!(2 * AB % 3, 0);
    assert_eq!(b, 2 * AB / 3);
    assert_eq!(AB % 3, 0);
    let terca = bandeira / 3;
    assert_eq!(area_adq(b), terca);
    // Erro: divide o lado DC por 3, como se a fração da área fosse a da medida.
    let e_terco_do_lado = AB / 3;

    // (c) As duas partes têm a mesma área: um só DQ. Segundo caminho: o quadrilátero APQD tem (AP + DQ) × BC ÷ 2, e
    // DQ = AB − AP (Q é tão longe de C quanto P de A, e a linha passa pelo centro).
    let p = (AP, 0);
    let esquerda = |dq: i64| area_do_poligono(&[A, p, q_em(dq), D]);
    let direita = |dq: i64| area_do_poligono(&[p, B, C, q_em(dq)]);
    for &dq in &casos {
        assert_eq!(esquerda(dq) + direita(dq), bandeira, "DQ = {dq}");
        assert_eq!(2 * esquerda(dq), (AP + dq) * BC, "DQ = {dq}");
    }
    let c = so_um(
        casos
            .iter()
            .copied()
            .filter(|&dq| esquerda(dq) == direita(dq))
            .collect(),
    );
    assert_eq!(c, AB - AP);
    let metade = bandeira / 2;
    let retangulo = AP * BC;
    let triangulo = metade - retangulo;
    let base = triangulo * 2 / BC;
    assert_eq!(c, AP + base);
    // Erros: põe a linha em pé (DQ = AP); põe Q no meio de DC.
    let e_linha_em_pe = AP;
    let e_meio_do_lado = AB / 2;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-esquece-a-metade", e_esquece_a_metade)]),
        &[
            &format!("AB = {AB} cm e BC = {BC} cm"),
            &format!("DQ = {DQ_A} cm"),
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-terco-do-lado", e_terco_do_lado)]),
        &["terça parte da área da bandeira"],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-linha-em-pe", e_linha_em_pe),
            ("e-meio-do-lado", e_meio_do_lado),
        ]),
        &[&format!("AP = {AP} cm"), "as duas partes têm a mesma área"],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    confere_unidade(&q, "a", "centímetros quadrados");
    confere_unidade(&q, "b", "centímetros");
    confere_unidade(&q, "c", "centímetros");

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!("{BC} × {DQ_A} = {e_esquece_a_metade}"),
            format!("{e_esquece_a_metade} ÷ 2 = {a}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!("{AB} × {BC} = {bandeira}"),
            format!("{bandeira} ÷ 3 = {terca}"),
            format!("{terca} ÷ {} = {b}", BC / 2),
            format!("2 × {AB} ÷ 3 = {b}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "c",
        &[
            format!("{bandeira} ÷ 2 = {metade}"),
            format!("{AP} × {BC} = {retangulo}"),
            format!("{metade} − {retangulo} = {triangulo}"),
            format!("{triangulo} × 2 ÷ {BC} = {base}"),
            format!("{AP} + {base} = {c}"),
            format!("{AB} − {AP} = {c}"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        3,
        &[
            ("a-resposta", R, 4, None),
            ("a-triangulo", J, 6, Some("e-esquece-a-metade")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-area", J, 8, None),
            ("b-lado", J, 7, Some("e-terco-do-lado")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-decompoe", J, 8, Some("e-linha-em-pe")),
            ("c-metade", J, 7, Some("e-meio-do-lado")),
        ],
    );
}
