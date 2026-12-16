//! Questões 5 a 7: as coberturas com adesivos compridos (contagem), as cercas do terreno (áreas) e a teimosia dos
//! números (algarismos).

use std::collections::{BTreeMap, BTreeSet};

use crate::comum::aulas::{
    Fr, algarismos, algarismos_diferentes, combinacoes, erros_com_valor, inteiro, lista, numero_de,
    permutacoes, so_um, unidos,
};
use crate::comum::banco::{
    J, R, confere_criterios_dos_itens, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade,
};
use crate::{COMPRIMENTO, Casa, ID, conjuntos_sem_sobreposicao, posicoes_comprimento_3, questao};

// ---------------------------------------------------------------------------------------------------------------
// q5: as coberturas do mural
// ---------------------------------------------------------------------------------------------------------------

const LADO: i64 = 4;

fn se_cruzam(a: &[Casa], b: &[Casa]) -> bool {
    a.iter().any(|c| b.contains(c))
}

#[test]
fn q5_coberturas_do_mural() {
    let q = questao(5);
    let casas: Vec<Casa> = (1..=LADO)
        .flat_map(|l| (1..=LADO).map(move |c| (l, c)))
        .collect();
    let (deitadas, em_pe) = posicoes_comprimento_3(&casas);
    assert_eq!((deitadas.len(), em_pe.len()), (8, 8));
    let todas: Vec<Vec<Casa>> = deitadas.iter().chain(&em_pe).cloned().collect();

    // Cenário: os 2^16 = 65536 conjuntos de posições; cada um sem sobreposição é uma maneira de forrar (os adesivos
    // pequenos completam o que sobra de um único jeito). Conta por (quantas deitadas, quantas em pé).
    let (casos, sem_sobreposicao) = conjuntos_sem_sobreposicao(&todas);
    assert_eq!(casos, 65536);
    let mut por_direcao: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    for escolhidas in &sem_sobreposicao {
        let h = escolhidas.iter().filter(|&&i| i < deitadas.len()).count();
        *por_direcao.entry((h, escolhidas.len() - h)).or_default() += 1;
    }
    // Só com adesivos pequenos conta como uma maneira.
    assert_eq!(por_direcao[&(0, 0)], 1);

    // (a) Sem nenhum adesivo em pé: soma dos casos com 0 em pé. Segundo caminho: cada linha tem (nenhum, esquerda,
    // direita) = 3 escolhas, e as linhas não se atrapalham: 3 elevado a 4.
    let a: i64 = por_direcao
        .iter()
        .filter(|((_, v), _)| *v == 0)
        .map(|(_, n)| n)
        .sum();
    let escolhas_por_linha = 1 + (LADO - COMPRIMENTO + 1);
    assert_eq!(escolhas_por_linha, 3);
    assert_eq!(a, escolhas_por_linha.pow(LADO as u32));
    // Erros: soma as escolhas das linhas; esquece o mural forrado só com adesivos pequenos.
    let e_soma_as_linhas = escolhas_por_linha * LADO;
    let e_esquece_a_so_de_pequenos = a - por_direcao[&(0, 0)];

    // (b) Exatamente 2 adesivos compridos: soma dos casos com h + v = 2. Segundo caminho (o do critério): duas deitadas,
    // C(8, 2) menos os pares da mesma linha, que se sobrepõem; igual para as em pé; uma de cada, 8 × 8 menos os pares
    // que se cruzam, contados par a par.
    let b: i64 = por_direcao
        .iter()
        .filter(|((h, v), _)| h + v == 2)
        .map(|(_, n)| n)
        .sum();
    let pares_deitadas = combinacoes(&deitadas, 2);
    let mesma_linha = pares_deitadas
        .iter()
        .filter(|p| p[0][0].0 == p[1][0].0)
        .count();
    assert_eq!((pares_deitadas.len(), mesma_linha), (28, 4));
    // Sem sobreposição pela definição: só os pares da mesma linha se sobrepõem, e é por isso que se tiram.
    assert_eq!(
        pares_deitadas
            .iter()
            .filter(|p| se_cruzam(&p[0], &p[1]))
            .count(),
        mesma_linha
    );
    let pares_em_pe = combinacoes(&em_pe, 2);
    let mesma_coluna = pares_em_pe
        .iter()
        .filter(|p| p[0][0].1 == p[1][0].1)
        .count();
    assert_eq!(mesma_coluna, mesma_linha);
    assert_eq!(
        pares_em_pe
            .iter()
            .filter(|p| se_cruzam(&p[0], &p[1]))
            .count(),
        mesma_coluna
    );
    let mistos = deitadas.len() * em_pe.len();
    // Quantas em pé cada deitada cruza: 3 nas linhas 1 e 4 (índices 0 e 3), 6 nas linhas 2 e 3, as duas posições de uma
    // linha iguais.
    let cruzamentos: Vec<usize> = deitadas
        .iter()
        .map(|d| em_pe.iter().filter(|v| se_cruzam(d, v)).count())
        .collect();
    assert_eq!(cruzamentos, [3, 3, 6, 6, 6, 6, 3, 3]);
    let se_cruzam_no_total: usize = cruzamentos.iter().sum();
    assert_eq!(se_cruzam_no_total, 36);
    let sem_cruzar = (mistos - se_cruzam_no_total) as i64;
    let pelas_partes =
        (pares_deitadas.len() - mesma_linha + pares_em_pe.len() - mesma_coluna) as i64 + sem_cruzar;
    assert_eq!(pelas_partes, b);
    // Erros: escolhe 2 das 16 posições sem ver as sobreposições; conta só os pares na mesma direção (2 deitadas ou 2 em
    // pé, que também saem da enumeração).
    let e_esquece_as_sobreposicoes = combinacoes(&todas, 2).len() as i64;
    let e_so_mesma_direcao = por_direcao[&(2, 0)] + por_direcao[&(0, 2)];
    assert_eq!(
        e_so_mesma_direcao,
        (pares_deitadas.len() - mesma_linha + pares_em_pe.len() - mesma_coluna) as i64
    );

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-soma-as-linhas", e_soma_as_linhas),
            ("e-esquece-a-so-de-pequenos", e_esquece_a_so_de_pequenos),
        ]),
        &[
            &format!("{LADO} linhas e {LADO} colunas de quadradinhos"),
            "os pequenos têm 1 quadradinho",
            &format!("os compridos têm {COMPRIMENTO} quadradinhos em fila"),
            &format!(
                "e há {} posições assim em cada linha",
                LADO - COMPRIMENTO + 1
            ),
            &format!(
                "e há {} posições assim em cada coluna",
                LADO - COMPRIMENTO + 1
            ),
            "Forrar só com adesivos pequenos também é uma maneira",
            "os adesivos compridos ocupam exatamente os mesmos quadradinhos",
            "sem nenhum adesivo em pé",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-esquece-as-sobreposicoes", e_esquece_as_sobreposicoes),
            ("e-so-mesma-direcao", e_so_mesma_direcao),
        ]),
        &["exatamente 2 adesivos compridos"],
    );
    for (item, r) in [("a", a), ("b", b)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    assert_ne!(a, b);

    // As contas da solução vêm dos dados.
    let (pares_d, pares_p) = (pares_deitadas.len(), pares_em_pe.len());
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[format!(
            "{} = {a} maneiras",
            unidos(&[escolhas_por_linha; LADO as usize], " × ")
        )],
    );
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[
            format!(
                "são {} posições, {} × {} ÷ 2 = {pares_d} pares, menos os {mesma_linha} pares da mesma linha, que se sobrepõem: {}",
                deitadas.len(),
                deitadas.len(),
                deitadas.len() - 1,
                pares_d - mesma_linha
            ),
            format!("também {}", pares_p - mesma_coluna),
            format!(
                "{} × {} = {mistos} pares, menos os que se cruzam",
                deitadas.len(),
                em_pe.len()
            ),
            format!(
                "uma deitada na linha 1 ou 4 cruza {} posições em pé, e na linha 2 ou 3 cruza {}",
                cruzamentos[0], cruzamentos[2]
            ),
            format!(
                "2 × ({}) = {se_cruzam_no_total} se cruzam e sobram {mistos} − {se_cruzam_no_total} = {sem_cruzar}",
                unidos(
                    &[
                        cruzamentos[0],
                        cruzamentos[2],
                        cruzamentos[4],
                        cruzamentos[6]
                    ],
                    " + "
                )
            ),
            format!(
                "{} + {} + {sem_cruzar} = {b} maneiras",
                pares_d - mesma_linha,
                pares_p - mesma_coluna
            ),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-linhas", J, 1, Some("e-soma-as-linhas")),
                ],
            ),
            (
                "b",
                &[
                    ("b-resposta", R, 1, None),
                    ("b-casos", J, 1, Some("e-esquece-as-sobreposicoes")),
                ],
            ),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q6: as cercas do terreno
// ---------------------------------------------------------------------------------------------------------------

/// A soma 1 (baixo à esquerda + cima à direita) menos a soma 2 (baixo à direita + cima à esquerda), num terreno de
/// largura `l` e altura `h`, com a cerca vertical a `x` do lado esquerdo e a horizontal a `y` do lado de baixo.
fn diferenca_das_somas(l: Fr, h: Fr, x: Fr, y: Fr) -> Fr {
    let baixo_esquerda = x * y;
    let baixo_direita = (l - x) * y;
    let cima_esquerda = x * (h - y);
    let cima_direita = (l - x) * (h - y);
    // Os quatro retângulos formam o terreno.
    assert_eq!(
        baixo_esquerda + baixo_direita + cima_esquerda + cima_direita,
        l * h
    );
    (baixo_esquerda + cima_direita) - (baixo_direita + cima_esquerda)
}

#[test]
fn q6_cercas_do_terreno() {
    // (a) terreno de 15 por 10, cercas a 9 e a 7.
    const A_LARGURA: i64 = 15;
    const A_ALTURA: i64 = 10;
    const A_X: i64 = 9;
    const A_Y: i64 = 7;
    // (b) quadrado de 20, cerca vertical a 12, diferença de 32.
    const B_LADO: i64 = 20;
    const B_X: i64 = 12;
    const B_DIFERENCA: i64 = 32;
    let q = questao(6);
    let f = Fr::de;

    // (a) Pelas quatro áreas. Segundo caminho: (9 − 6) × (7 − 3), e o jeito do enunciado de solução: os de baixo diferem
    // em (9 − 6) × 7 e os de cima, em sentido contrário, em (9 − 6) × 3.
    // As cercas estão dentro do terreno (conferido ao compilar).
    const _: () = assert!(0 < A_X && A_X < A_LARGURA && 0 < A_Y && A_Y < A_ALTURA);
    let (bl, br, tl, tr) = (
        A_X * A_Y,
        (A_LARGURA - A_X) * A_Y,
        A_X * (A_ALTURA - A_Y),
        (A_LARGURA - A_X) * (A_ALTURA - A_Y),
    );
    let (soma1, soma2) = (bl + tr, br + tl);
    let a = diferenca_das_somas(f(A_LARGURA), f(A_ALTURA), f(A_X), f(A_Y)).inteiro();
    assert_eq!(a, soma1 - soma2);
    let (larg_dir, alt_cima) = (A_LARGURA - A_X, A_ALTURA - A_Y);
    assert_eq!(a, (A_X - larg_dir) * (A_Y - alt_cima));
    assert_eq!(a, (A_X - larg_dir) * A_Y - (A_X - larg_dir) * alt_cima);
    // Erros: acha as somas iguais (diferença 0); dá só a soma 1.
    let e_acha_que_sao_iguais = 0;
    let e_so_a_primeira_soma = soma1;

    // (b) Percorre a distância da cerca horizontal de 0 a 20 metros em quartos de metro (81 valores, o espaço inteiro
    // da grade): só 14 dá 32 metros quadrados a mais. A diferença cresce 2 a cada quarto de metro (constante), então
    // fora da grade também não há outra solução (a conta é uma reta).
    let passos: Vec<Fr> = (0..=B_LADO * 4).map(|k| Fr::novo(k, 4)).collect();
    assert_eq!(passos.len(), 81);
    let diferencas: Vec<Fr> = passos
        .iter()
        .map(|&y| diferenca_das_somas(f(B_LADO), f(B_LADO), f(B_X), y))
        .collect();
    let b = so_um(
        passos
            .iter()
            .zip(&diferencas)
            .filter(|&(_, &d)| d == f(B_DIFERENCA))
            .map(|(&y, _)| y.inteiro())
            .collect(),
    );
    assert!(diferencas.windows(2).all(|j| j[1] - j[0] == f(2)));
    assert!(0 < b && b < B_LADO, "a cerca está dentro do terreno");
    // Segundo caminho: a diferença é (largura da esquerda − da direita) × (altura de baixo − de cima).
    let dif_larguras = B_X - (B_LADO - B_X);
    let dif_alturas = B_DIFERENCA / dif_larguras;
    assert_eq!(B_DIFERENCA % dif_larguras, 0);
    assert_eq!((B_LADO + dif_alturas) / 2, b);
    // Erros: dá a diferença das alturas; dá a altura de cima.
    let e_responde_a_diferenca = dif_alturas;
    let e_troca_as_partes = B_LADO - b;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-acha-que-sao-iguais", e_acha_que_sao_iguais),
            ("e-so-a-primeira-soma", e_so_a_primeira_soma),
        ]),
        &[
            &format!("{A_LARGURA} metros de largura e {A_ALTURA} metros de altura"),
            &format!("a {A_X} metros do lado esquerdo"),
            &format!("a {A_Y} metros do lado de baixo"),
            "baixo à esquerda, baixo à direita, cima à esquerda e cima à direita",
            "é medida na horizontal",
            "é medida na vertical",
            "a soma 1 menos a soma 2",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-responde-a-diferenca", e_responde_a_diferenca),
            ("e-troca-as-partes", e_troca_as_partes),
        ]),
        &[
            &format!("quadrado de {B_LADO} metros de lado"),
            &format!("a {B_X} metros do lado esquerdo"),
            &format!("{B_DIFERENCA} metros quadrados a mais"),
        ],
    );
    for (item, r) in [("a", a), ("b", b)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    assert_ne!(a, b);
    confere_unidade(&q, "a", "metros quadrados");
    confere_unidade(&q, "b", "metros");

    // A figura nomeia os quatro retângulos (também ditos no enunciado), em linhas de até 40 colunas.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    assert!(figura.lines().all(|l| l.chars().count() <= 40));
    for (palavra, vezes) in [
        ("cima à", 2),
        ("baixo à", 2),
        ("esquerda", 2),
        ("direita", 2),
    ] {
        assert_eq!(figura.matches(palavra).count(), vezes, "{palavra}");
    }

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        6,
        "a",
        &[
            format!("{A_LARGURA} − {A_X} = {larg_dir} metros"),
            format!("{A_ALTURA} − {A_Y} = {alt_cima} metros"),
            format!("baixo à esquerda {A_X} × {A_Y} = {bl}"),
            format!("baixo à direita {larg_dir} × {A_Y} = {br}"),
            format!("cima à esquerda {A_X} × {alt_cima} = {tl}"),
            format!("cima à direita {larg_dir} × {alt_cima} = {tr}"),
            format!("{bl} + {tr} = {soma1}"),
            format!("{br} + {tl} = {soma2}"),
            format!("{soma1} − {soma2} = {a} metros quadrados"),
            format!(
                "({A_X} − {larg_dir}) × ({A_Y} − {alt_cima}) = {} × {} = {a}",
                A_X - larg_dir,
                A_Y - alt_cima
            ),
        ],
    );
    confere_solucao_do_item(
        ID,
        6,
        "b",
        &[
            format!(
                "{B_X} e {B_LADO} − {B_X} = {} metros, e diferem em {B_X} − {} = {dif_larguras}",
                B_LADO - B_X,
                B_LADO - B_X
            ),
            format!("{B_DIFERENCA} ÷ {dif_larguras} = {dif_alturas}"),
            format!("({B_LADO} + {dif_alturas}) ÷ 2 = {b} e {B_LADO} − {b} = {e_troca_as_partes}"),
            format!("a {b} metros do lado de baixo"),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-retangulo", J, 1, Some("e-acha-que-sao-iguais")),
                ],
            ),
            (
                "b",
                &[
                    ("b-resposta", R, 1, None),
                    ("b-alturas", J, 1, Some("e-responde-a-diferenca")),
                ],
            ),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q7: a teimosia dos números
// ---------------------------------------------------------------------------------------------------------------

/// O produto dos algarismos de `n`.
fn produto_dos_algarismos(n: i64) -> i64 {
    algarismos(n).iter().product()
}

/// A cadeia de Mirela: o número e o que cada troca dá, até um número de um só algarismo.
fn cadeia(n: i64) -> Vec<i64> {
    let mut v = vec![n];
    while *v.last().expect("a cadeia não é vazia") >= 10 {
        v.push(produto_dos_algarismos(
            *v.last().expect("a cadeia não é vazia"),
        ));
    }
    v
}

/// A teimosia pela cadeia: quantas trocas.
fn teimosia(n: i64) -> usize {
    cadeia(n).len() - 1
}

/// Segundo caminho para a teimosia, por recursão (sem montar a cadeia).
fn teimosia_recursiva(n: i64) -> usize {
    if n < 10 {
        0
    } else {
        1 + teimosia_recursiva(produto_dos_algarismos(n))
    }
}

/// A teimosia de quem troca pela **soma** dos algarismos (o erro).
fn teimosia_pela_soma(mut n: i64) -> usize {
    let mut trocas = 0;
    while n >= 10 {
        n = algarismos(n).iter().sum();
        trocas += 1;
    }
    trocas
}

/// A cadeia escrita como a solução: `3892 → 3 × 8 × 9 × 2 = 432 → 4 × 3 × 2 = 24 → 2 × 4 = 8`.
fn cadeia_com_contas(n: i64) -> String {
    let c = cadeia(n);
    let mut texto = n.to_string();
    for j in c.windows(2) {
        texto += &format!(" → {} = {}", unidos(&algarismos(j[0]), " × "), j[1]);
    }
    texto
}

#[test]
fn q7_teimosia_dos_numeros() {
    // O exemplo do enunciado: 58 → 40 → 0, teimosia 2.
    const EXEMPLO: i64 = 58;
    const A_NUMERO: i64 = 3892;
    const B_TEIMOSIA: usize = 4;
    const C_TEIMOSIA: usize = 5;
    let q = questao(7);

    assert_eq!(cadeia(EXEMPLO), [58, 40, 0]);
    assert_eq!(teimosia(EXEMPLO), 2);
    assert_eq!(teimosia(7), 0, "um algarismo, teimosia 0");

    // (a) Pela cadeia e, segundo caminho, pela recursão.
    let cadeia_a = cadeia(A_NUMERO);
    assert_eq!(cadeia_a, [3892, 432, 24, 8]);
    let a = teimosia(A_NUMERO) as i64;
    assert_eq!(teimosia_recursiva(A_NUMERO) as i64, a);
    // Erros: conta os números da cadeia; troca pela soma (3892 → 22 → 4).
    let e_conta_o_numero_inicial_a = cadeia_a.len() as i64;
    let e_soma_os_algarismos = teimosia_pela_soma(A_NUMERO) as i64;

    // (b) Percorre os números de 0 a 77 (78 números): o primeiro com teimosia 4 é o 77, e nenhum de 0 a 76 tem.
    let ate_77: Vec<i64> = (0..=77).collect();
    assert_eq!(ate_77.len(), 78);
    let b = so_um(
        ate_77
            .iter()
            .copied()
            .filter(|&n| teimosia(n) == B_TEIMOSIA)
            .collect(),
    );
    assert!((0..b).all(|n| teimosia(n) != B_TEIMOSIA));
    assert!((0..b).all(|n| teimosia(n) == teimosia_recursiva(n)));
    // O 77 é o menor número com teimosia 4 também entre todos os de 1 a 99 (e mais adiante não importa, é maior).
    assert_eq!((1..100).find(|&n| teimosia(n) == B_TEIMOSIA), Some(b));
    // Segundo caminho (o do critério): abaixo de 77 o produto dos dois algarismos é no máximo 54; os números até 54 com
    // teimosia 3 são 39, 47 e 49; 39 e 47 não são produto de dois algarismos e só o 77 dá 49.
    let maior_produto = (10..b).map(produto_dos_algarismos).max().expect("números");
    assert_eq!(maior_produto, 54);
    let com_teimosia_3: Vec<i64> = (1..=maior_produto).filter(|&n| teimosia(n) == 3).collect();
    assert_eq!(com_teimosia_3, [39, 47, 49]);
    let produtos_de_dois: BTreeSet<i64> =
        (1..=9).flat_map(|x| (0..=9).map(move |y| x * y)).collect();
    assert!(!produtos_de_dois.contains(&39) && !produtos_de_dois.contains(&47));
    assert_eq!(
        (10..100)
            .filter(|&n| produto_dos_algarismos(n) == 49)
            .collect::<Vec<_>>(),
        [b]
    );
    // Erro: o menor número cuja cadeia tem 4 números (teimosia 3).
    let e_conta_o_numero_inicial_b = (0..1000)
        .find(|&n| cadeia(n).len() == B_TEIMOSIA)
        .expect("número");
    assert_eq!(e_conta_o_numero_inicial_b, com_teimosia_3[0]);

    // (c) Percorre os 900 números de 100 a 999: os de teimosia 5.
    let tres_algarismos: Vec<i64> = (100..=999).collect();
    assert_eq!(tres_algarismos.len(), 900);
    let com_5: Vec<i64> = tres_algarismos
        .iter()
        .copied()
        .filter(|&n| teimosia(n) == C_TEIMOSIA)
        .collect();
    let c = com_5.len() as i64;
    // Segundo caminho: a 1ª troca tem de dar um número de teimosia 4 que seja produto de três algarismos (o 1º algarismo
    // não é 0); só sobram dois produtos, e as ordens dos algarismos de cada um se contam com `permutacoes`.
    let produtos_de_tres: BTreeSet<i64> = (1..=9)
        .flat_map(|x| (0..=9).flat_map(move |y| (0..=9).map(move |z| x * y * z)))
        .collect();
    assert!(produtos_de_tres.iter().all(|&p| p <= 9 * 9 * 9));
    let produtos_com_4: Vec<i64> = produtos_de_tres
        .iter()
        .copied()
        .filter(|&p| teimosia(p) == B_TEIMOSIA)
        .collect();
    assert_eq!(produtos_com_4.len(), 2);
    // Para cada produto, as famílias de algarismos (como listas ordenadas) e os números de 3 algarismos que elas formam.
    let mut familias: Vec<(i64, Vec<i64>)> = Vec::new();
    for &p in &produtos_com_4 {
        let achadas: BTreeSet<Vec<i64>> = (1..=9)
            .flat_map(|x| (0..=9).flat_map(move |y| (0..=9).map(move |z| vec![x, y, z])))
            .filter(|t| t.iter().product::<i64>() == p)
            .map(|mut t| {
                t.sort_unstable();
                t
            })
            .collect();
        for f in achadas {
            familias.push((p, f));
        }
    }
    assert_eq!(familias.len(), 2);
    let numeros_da_familia = |digitos: &[i64]| -> BTreeSet<i64> {
        permutacoes(digitos)
            .iter()
            .filter(|o| o[0] != 0)
            .map(|o| numero_de(o))
            .collect()
    };
    let formados: BTreeSet<i64> = familias
        .iter()
        .flat_map(|(_, f)| numeros_da_familia(f))
        .collect();
    assert_eq!(formados, com_5.iter().copied().collect::<BTreeSet<i64>>());
    let contagens: Vec<i64> = familias
        .iter()
        .map(|(_, f)| numeros_da_familia(f).len() as i64)
        .collect();
    assert_eq!(contagens.iter().sum::<i64>(), c);
    // Erros: só a família de algarismos todos diferentes (6, 7, 9); e as ordens de todas contadas como se os algarismos
    // repetidos fossem diferentes (3! cada).
    let (_, familia_diferentes) = so_um(
        familias
            .iter()
            .filter(|(_, f)| algarismos_diferentes(numero_de(f)))
            .cloned()
            .collect(),
    );
    let e_so_uma_familia = numeros_da_familia(&familia_diferentes).len() as i64;
    let e_conta_repetidos_como_diferentes: i64 = familias
        .iter()
        .map(|(_, f)| permutacoes(f).len() as i64)
        .sum();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-conta-o-numero-inicial", e_conta_o_numero_inicial_a),
            ("e-soma-os-algarismos", e_soma_os_algarismos),
        ]),
        &[
            "pelo produto dos seus algarismos",
            "um número de um só algarismo já está parado e tem teimosia 0",
            &format!(
                "o {EXEMPLO} tem teimosia 2: ele troca para {} = {}, que troca para {} = {} (o zero também é um algarismo)",
                unidos(&algarismos(EXEMPLO), " × "),
                cadeia(EXEMPLO)[1],
                unidos(&algarismos(cadeia(EXEMPLO)[1]), " × "),
                cadeia(EXEMPLO)[2],
            ),
            "a calculadora pode ajudar",
            &format!("do número {A_NUMERO}"),
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-conta-o-numero-inicial", e_conta_o_numero_inicial_b)]),
        &[&format!("com teimosia {B_TEIMOSIA}")],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-so-uma-familia", e_so_uma_familia),
            (
                "e-conta-repetidos-como-diferentes",
                e_conta_repetidos_como_diferentes,
            ),
        ]),
        &[
            "de três algarismos, isto é, de 100 a 999",
            &format!("teimosia {C_TEIMOSIA}"),
        ],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    assert!(
        a != b && b != c && a != c,
        "as três respostas são diferentes"
    );

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        7,
        "a",
        &[cadeia_com_contas(A_NUMERO), format!("Foram {a} trocas")],
    );
    confere_solucao_do_item(
        ID,
        7,
        "b",
        &[
            format!("O {b} tem teimosia {B_TEIMOSIA}: {}", cadeia_com_contas(b)),
            format!("no máximo {maior_produto}"),
            format!("Esses são {}", lista(&com_teimosia_3, "e")),
            format!("{} = 7 × 7", 49),
        ],
    );
    let (p1, f1) = &familias[0];
    let (p2, f2) = &familias[1];
    let cadeia_texto = |n: i64| unidos(&cadeia(n), " → ");
    confere_solucao_do_item(
        ID,
        7,
        "c",
        &[
            format!("9 × 9 × 9 = {}", 9 * 9 * 9),
            format!("só {p1} = {} ({})", unidos(f1, " × "), cadeia_texto(*p1)),
            format!("{p2} = {} ({})", unidos(f2, " × "), cadeia_texto(*p2)),
            format!(
                "são 3 × 2 × 1 = {}, e os com {} são {}",
                contagens[0],
                lista(f2, "e"),
                contagens[1]
            ),
            format!(
                "Ao todo são {} + {} = {c} números",
                contagens[0], contagens[1]
            ),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-cadeia", J, 1, Some("e-conta-o-numero-inicial")),
                ],
            ),
            ("b", &[("b-resposta", R, 1, None), ("b-limite", J, 1, None)]),
            (
                "c",
                &[
                    ("c-resposta", R, 1, None),
                    (
                        "c-produtos",
                        J,
                        1,
                        Some("e-conta-repetidos-como-diferentes"),
                    ),
                ],
            ),
        ],
    );
}
