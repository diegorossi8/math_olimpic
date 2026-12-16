//! Questões 1 a 4: o concurso de leitura (média ponderada), a ponte e o túnel (igualar dois tempos), a pilha de cartões
//! (resto da divisão) e os quadrados sobre os lados do retângulo (ângulos).

use std::collections::BTreeSet;

use crate::comum::aulas::{Fr, erros_com_valor, inteiro, lista, so_um};
use crate::comum::banco::{
    J, R, confere_criterios_dos_itens, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, itens, mesmo_valor,
};
use crate::comum::figuras::{figura_da, grade};
use crate::comum::poligonos::{Ponto, area_dobrada};
use crate::{ID, quarto_de_volta, questao};

// ---------------------------------------------------------------------------------------------------------------
// q1: o concurso de leitura
// ---------------------------------------------------------------------------------------------------------------

/// Os pontos de um livro fino, médio e grosso.
const PESOS: [i64; 3] = [3, 5, 9];

/// Uma turma: o nome, os livros lidos (finos, médios e grossos) e o número de alunos.
type Turma = (&'static str, [i64; 3], i64);
const TURMAS: [Turma; 3] = [
    ("6º A", [24, 3, 25], 24),
    ("6º B", [25, 24, 29], 24),
    ("6º C", [3, 24, 29], 15),
];

/// Os pontos da turma: a soma ponderada dos livros lidos.
fn pontos_da_turma(t: &Turma) -> i64 {
    t.1.iter()
        .zip(PESOS)
        .map(|(livros, peso)| livros * peso)
        .sum()
}

/// Os pontos por aluno da turma, exatos.
fn pontos_por_aluno(t: &Turma) -> Fr {
    Fr::novo(pontos_da_turma(t), t.2)
}

#[test]
fn q1_concurso_de_leitura() {
    let q = questao(1);

    // Cenário: as 3 turmas, cada uma com os pontos e a razão; só uma tem a maior razão, e ela não é a de maior total.
    assert_eq!(TURMAS.len(), 3);
    let razoes: Vec<Fr> = TURMAS.iter().map(pontos_por_aluno).collect();
    let maior = *razoes.iter().max().expect("turmas");
    let vencedora = so_um(
        TURMAS
            .iter()
            .filter(|t| pontos_por_aluno(t) == maior)
            .collect(),
    );
    let de_maior_total = so_um(
        TURMAS
            .iter()
            .filter(|t| {
                pontos_da_turma(t) == TURMAS.iter().map(pontos_da_turma).max().expect("turmas")
            })
            .collect(),
    );
    assert_ne!(vencedora.0, de_maior_total.0, "o maior total não vence");
    let a = maior.inteiro();

    // Segundo caminho, sem dividir: a vencedora tem pontos × alunos da outra maiores que os da outra × os dela.
    for outra in TURMAS.iter().filter(|t| t.0 != vencedora.0) {
        assert!(
            pontos_da_turma(vencedora) * outra.2 > pontos_da_turma(outra) * vencedora.2,
            "{} contra {}",
            vencedora.0,
            outra.0
        );
    }

    // Erros: a razão da turma de maior total e a menor razão.
    let e_fica_com_o_total = pontos_por_aluno(de_maior_total).inteiro();
    let e_menor_e_melhor = razoes.iter().min().expect("turmas").inteiro();

    let mut dados = vec![format!(
        "{} pontos por livro fino, {} por livro médio e {} por livro grosso",
        PESOS[0], PESOS[1], PESOS[2]
    )];
    dados.extend(TURMAS.iter().map(|(nome, [f, m, g], alunos)| {
        format!("o {nome} leu {f} livros finos, {m} médios e {g} grossos e tem {alunos} alunos")
    }));
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-fica-com-o-total", e_fica_com_o_total),
            ("e-menor-e-melhor", e_menor_e_melhor),
        ]),
        &dados,
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    confere_unidade(&q, "a", "pontos");

    // A figura é a tabela: o cabeçalho, uma linha por turma com o nome e os números do enunciado, em até 40 colunas.
    let figura = figura_da(&q);
    assert!(grade(figura).iter().all(|l| l.len() <= 40));
    let linhas: Vec<&str> = figura.lines().collect();
    assert_eq!(
        linhas[0].split_whitespace().collect::<Vec<_>>(),
        ["Turma", "Finos", "Médios", "Grossos", "Alunos"]
    );
    assert_eq!(linhas.len(), 1 + TURMAS.len());
    for ((nome, livros, alunos), linha) in TURMAS.iter().zip(&linhas[1..]) {
        let campos: Vec<&str> = linha.split_whitespace().collect();
        let (rotulo, numeros) = campos.split_at(2);
        assert_eq!(rotulo.join(" "), *nome);
        let numeros: Vec<i64> = numeros.iter().map(|n| n.parse().expect("número")).collect();
        assert_eq!(numeros, [livros[0], livros[1], livros[2], *alunos]);
    }

    // As contas da solução vêm dos dados.
    let mut contas = Vec::new();
    for t in &TURMAS {
        let [f, m, g] = t.1;
        contas.push(format!(
            "{f} × {} + {m} × {} + {g} × {} = {}",
            PESOS[0],
            PESOS[1],
            PESOS[2],
            pontos_da_turma(t)
        ));
        contas.push(format!(
            "{} ÷ {} = {}",
            pontos_da_turma(t),
            t.2,
            pontos_por_aluno(t).inteiro()
        ));
    }
    contas.push(format!("com {a} pontos por aluno"));
    contas.push(format!(
        "o do {}, {}",
        de_maior_total.0,
        pontos_da_turma(de_maior_total)
    ));
    confere_solucao_do_item(ID, 1, "a", &contas);
    confere_criterios_dos_itens(
        &q,
        &[(
            "a",
            &[
                ("a-resposta", R, 1, None),
                ("a-contas", J, 1, Some("e-fica-com-o-total")),
            ],
        )],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q2: a ponte e o túnel
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q2_ponte_e_tunel() {
    const CARROS: i64 = 480;
    const ESTRADA: i64 = 15;
    const AVENIDA: i64 = 18;
    /// Carros por hora que custam 1 minuto na ponte e no túnel.
    const POR_MINUTO_PONTE: i64 = 25;
    const POR_MINUTO_TUNEL: i64 = 20;
    /// O exemplo do enunciado: com este número de carros na ponte, cada carro leva `EXEMPLO / POR_MINUTO_PONTE`.
    const EXEMPLO: i64 = 50;
    let q = questao(2);

    let tempo_da_ponte = |carros: i64| Fr::de(ESTRADA) + Fr::novo(carros, POR_MINUTO_PONTE);
    let tempo_do_tunel = |carros_na_ponte: i64| {
        Fr::novo(CARROS - carros_na_ponte, POR_MINUTO_TUNEL) + Fr::de(AVENIDA)
    };

    // Cenário: todas as divisões de 0 a 480 carros pela ponte (481 casos); em exatamente uma os dois tempos são iguais.
    let divisoes: Vec<i64> = (0..=CARROS).collect();
    assert_eq!(divisoes.len(), 481);
    let a = so_um(
        divisoes
            .iter()
            .copied()
            .filter(|&c| tempo_da_ponte(c) == tempo_do_tunel(c))
            .collect(),
    );
    let tempo = tempo_da_ponte(a).inteiro();
    assert_eq!(tempo_do_tunel(a).inteiro(), tempo);
    // O exemplo do enunciado.
    let exemplo = (tempo_da_ponte(EXEMPLO) - Fr::de(ESTRADA)).inteiro();
    assert_eq!(exemplo, EXEMPLO / POR_MINUTO_PONTE);

    // Segundo caminho: com todos no túnel a diferença é 27 minutos, e cada carro que passa para a ponte a reduz em
    // 1/20 + 1/25 = 9/100 de minuto.
    let tunel_cheio = tempo_do_tunel(0);
    let diferenca = tunel_cheio - tempo_da_ponte(0);
    let reducao = Fr::novo(1, POR_MINUTO_TUNEL) + Fr::novo(1, POR_MINUTO_PONTE);
    assert_eq!((diferenca / reducao).inteiro(), a);

    // Erros: metade dos carros e a quantidade do túnel.
    let e_divide_ao_meio = CARROS / 2;
    let e_troca_os_caminhos = CARROS - a;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-divide-ao-meio", e_divide_ao_meio),
            ("e-troca-os-caminhos", e_troca_os_caminhos),
        ]),
        &[
            &format!("{CARROS} carros por hora"),
            &format!("uma estrada de {ESTRADA} minutos"),
            &format!("1 minuto para cada {POR_MINUTO_PONTE} carros"),
            &format!("1 minuto para cada {POR_MINUTO_TUNEL} carros"),
            &format!("uma avenida de {AVENIDA} minutos"),
            &format!(
                "se passam {EXEMPLO} carros por hora pela ponte, cada carro leva {exemplo} minutos nela"
            ),
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    confere_unidade(&q, "a", "carros");

    // As contas da solução vêm dos dados.
    let na_ponte = a / POR_MINUTO_PONTE;
    let no_tunel = (CARROS - a) / POR_MINUTO_TUNEL;
    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!(
                "{CARROS} ÷ {POR_MINUTO_TUNEL} + {AVENIDA} = {}",
                tunel_cheio.inteiro()
            ),
            format!(
                "{} − {ESTRADA} = {}",
                tunel_cheio.inteiro(),
                diferenca.inteiro()
            ),
            format!(
                "1/{POR_MINUTO_TUNEL} + 1/{POR_MINUTO_PONTE} = {}",
                reducao.texto()
            ),
            format!("{} ÷ {} = {a}", diferenca.inteiro(), reducao.texto()),
            format!("{CARROS} − {a} = {}", CARROS - a),
            format!("{ESTRADA} + {na_ponte} = {tempo}"),
            format!("{no_tunel} + {AVENIDA} = {tempo}"),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[(
            "a",
            &[
                ("a-resposta", R, 1, None),
                ("a-iguala", J, 1, Some("e-divide-ao-meio")),
            ],
        )],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: a pilha de cartões
// ---------------------------------------------------------------------------------------------------------------

/// A soma de cada passo da pilha de Rômulo.
const PULO: i64 = 4;

/// Os `quantos` primeiros cartões de uma pilha com cartões de 1 a `total`, a partir do cartão `topo`: cada cartão
/// seguinte tem o número do anterior mais `PULO`, descontando `total` se o resultado passa de `total`.
fn pilha(total: i64, topo: i64, quantos: usize) -> Vec<i64> {
    std::iter::successors(Some(topo), |&c| {
        let soma = c + PULO;
        Some(if soma > total { soma - total } else { soma })
    })
    .take(quantos)
    .collect()
}

#[test]
fn q3_pilha_de_cartoes() {
    const CARTOES: i64 = 15;
    const TOPO: i64 = 2;
    const POSICAO: i64 = 13;
    /// O cartão do exemplo do enunciado (depois dele vem o 3).
    const DO_EXEMPLO: i64 = 14;
    /// O item (b): mais cartões, mesma regra.
    const CARTOES_B: i64 = 18;
    let q = questao(3);

    // Cenário (a): a pilha usa os 15 cartões, cada um uma vez, e o exemplo do enunciado (14 → 3) está nela.
    let total = CARTOES as usize;
    let p = pilha(CARTOES, TOPO, total);
    assert_eq!(p.iter().collect::<BTreeSet<_>>().len(), total);
    assert_eq!(p.iter().copied().max(), Some(CARTOES));
    let cinco = &p[..5];
    let posicao_do_exemplo = p
        .iter()
        .position(|&c| c == DO_EXEMPLO)
        .expect("o cartão do exemplo está na pilha");
    let (depois_de, vem) = (p[posicao_do_exemplo], p[posicao_do_exemplo + 1]);
    assert_eq!(vem, depois_de + PULO - CARTOES);
    let a = p[POSICAO as usize - 1];
    // Segundo caminho: a conta com resto, `(topo + (posição − 1) × pulo − 1) mod 15 + 1`.
    let somas = POSICAO - 1;
    let bruto = TOPO + somas * PULO;
    assert_eq!((bruto - 1) % CARTOES + 1, a);
    let descontos = (bruto - 1) / CARTOES;

    // Erros: desconta uma vez só; conta uma soma a mais (13 somas).
    let e_tira_so_uma_vez = bruto - CARTOES;
    let e_conta_13_pulos = (TOPO + POSICAO * PULO - 1) % CARTOES + 1;

    let dados = [
        format!("{CARTOES} cartões, numerados de 1 a {CARTOES}"),
        format!("cartão de cima da pilha é o de número {TOPO}"),
        format!("soma {PULO} ao número do cartão atual"),
        format!("desconta {CARTOES} desse resultado"),
        format!(
            "depois do cartão {depois_de} vem o cartão {vem}, pois {depois_de} + {PULO} = {} e {} − {CARTOES} = {vem}",
            depois_de + PULO,
            depois_de + PULO
        ),
        format!("os de números {}", lista(cinco, "e")),
    ];
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-tira-so-uma-vez", e_tira_so_uma_vez),
            ("e-conta-13-pulos", e_conta_13_pulos),
        ]),
        &dados,
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!("{POSICAO} − 1 = {somas} somas de {PULO}"),
            format!("{TOPO} + {somas} × {PULO} = {bruto}"),
            format!("{bruto} − {} = {a}", descontos * CARTOES),
            format!(
                "os {POSICAO} primeiros cartões da pilha são {}",
                lista(&p[..POSICAO as usize], "e")
            ),
        ],
    );

    // Item (b): com 18 cartões, para cada um dos 18 cartões de cima possíveis, os 18 primeiros da pilha têm só 9 números
    // diferentes, todos com a paridade do cartão de cima.
    let b = &itens(&q)[1].enunciado;
    for trecho in [
        format!("{CARTOES_B} cartões, numerados de 1 a {CARTOES_B}"),
        format!("somando {PULO} e descontando {CARTOES_B}"),
        format!("os {CARTOES_B} primeiros cartões dela tiverem números todos diferentes"),
        format!("entre os {CARTOES_B} primeiros cartões da pilha"),
    ] {
        assert!(b.contains(&trecho), "o item (b) não cita `{trecho}`: {b}");
    }
    let topos: Vec<i64> = (1..=CARTOES_B).collect();
    assert_eq!(topos.len(), 18);
    let diferentes = mesmo_valor(topos.iter().map(|&topo| {
        let p = pilha(CARTOES_B, topo, CARTOES_B as usize);
        assert!(
            p.iter().all(|c| c % 2 == topo % 2),
            "o cartão de cima {topo} não mantém a paridade"
        );
        // A pilha volta ao cartão de cima depois de 9 somas de 4 (36 = 2 × 18): o 10º cartão repete o 1º.
        assert_eq!(p[(CARTOES_B / 2) as usize], p[0]);
        p.iter().collect::<BTreeSet<_>>().len()
    }));
    assert_eq!(diferentes as i64, CARTOES_B / 2);
    assert_eq!(diferentes as i64 * PULO, 2 * CARTOES_B);
    assert!(
        diferentes < CARTOES_B as usize,
        "a pilha não tem os 18 cartões"
    );
    // Entre 1 e 18, metade são pares e metade ímpares; o 4 e o 18 são pares.
    assert_eq!((1..=CARTOES_B).filter(|c| c % 2 == 0).count(), diferentes);
    assert_eq!(PULO % 2, 0);
    assert_eq!(CARTOES_B % 2, 0);
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!("descontar {CARTOES_B}, que é par"),
            format!(
                "Entre 1 e {CARTOES_B} há {diferentes} números pares e {diferentes} ímpares, então os {diferentes} números da outra paridade"
            ),
            format!(
                "Os {CARTOES_B} primeiros cartões da pilha só podem usar esses {diferentes} números, então algum número volta a aparecer"
            ),
            format!(
                "o {}º cartão repete o 1º, pois {diferentes} × {PULO} = {} = 2 × {CARTOES_B}",
                diferentes + 1,
                diferentes as i64 * PULO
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
                    ("a-resto", J, 1, Some("e-conta-13-pulos")),
                ],
            ),
            ("b", &[("b-paridade", J, 1, Some("e-tenta-um-comeco"))]),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q4: os quadrados sobre os lados do retângulo
// ---------------------------------------------------------------------------------------------------------------

/// O centro do quadrado construído por fora sobre o lado de `p` até `q`, num retângulo percorrido no sentido
/// anti-horário: gira a ponta `p` de um quarto de volta em torno do meio do lado. Pede lados de medida par.
fn centro_do_quadrado(p: Ponto, q: Ponto) -> Ponto {
    assert!(
        (p.0 + q.0) % 2 == 0 && (p.1 + q.1) % 2 == 0,
        "meio não inteiro"
    );
    let meio = ((p.0 + q.0) / 2, (p.1 + q.1) / 2);
    let giro = quarto_de_volta((p.0 - meio.0, p.1 - meio.1));
    (meio.0 + giro.0, meio.1 + giro.1)
}

/// O retângulo de lados `largura` (AB) e `altura` (BC), com A na origem: os vértices A, B, C e D.
fn retangulo(largura: i64, altura: i64) -> [Ponto; 4] {
    [(0, 0), (largura, 0), (largura, altura), (0, altura)]
}

#[test]
fn q4_quadrados_nos_lados() {
    const AB: i64 = 6;
    const BC: i64 = 2;
    /// Os fatos dados no enunciado: o ângulo reto e a metade dele (a diagonal do quadrado divide o ângulo reto ao meio).
    const RETO: i64 = 90;
    const MEIO_RETO: i64 = 45;
    let q = questao(4);
    assert_eq!(RETO / 2, MEIO_RETO);

    // Cenário: os retângulos de lados pares de 2 a 20 (10 × 10 = 100 casos), com o do enunciado entre eles. Os centros
    // são M (sobre AB), N (sobre BC), R (sobre CD) e S (sobre DA). Em cada caso: M, B e N estão alinhados com B entre
    // eles (área dobrada nula); BM e BN têm |dx| = |dy|, então fazem 45 graus com os lados AB (horizontal) e BC
    // (vertical); o ângulo do retângulo em B é reto; e MNRS tem os quatro ângulos retos (em cada vértice, um lado é o
    // giro de um quarto de volta do outro). A resposta é a soma 45 + 90 + 45, igual nos 100 casos.
    let lados: Vec<i64> = (1..=10).map(|k| 2 * k).collect();
    let casos: Vec<(i64, i64)> = lados
        .iter()
        .flat_map(|&l| lados.iter().map(move |&a| (l, a)))
        .collect();
    assert_eq!(casos.len(), 100);
    assert!(casos.contains(&(AB, BC)));
    let respostas = casos.iter().map(|&(largura, altura)| {
        let [a_, b, c, d] = retangulo(largura, altura);
        let m = centro_do_quadrado(a_, b);
        let n = centro_do_quadrado(b, c);
        let r = centro_do_quadrado(c, d);
        let s = centro_do_quadrado(d, a_);
        // M, B e N alinhados, com B entre M e N.
        assert_eq!(area_dobrada(&[m, b, n]), 0);
        assert!(m.0.min(n.0) <= b.0 && b.0 <= m.0.max(n.0));
        assert!(m.1.min(n.1) <= b.1 && b.1 <= m.1.max(n.1));
        // O lado AB é horizontal, o BC é vertical (ângulo reto em B: o giro de BC fica na horizontal), e BM e BN
        // fazem 45 graus com eles.
        assert_eq!(a_.1, b.1);
        assert_eq!(quarto_de_volta((c.0 - b.0, c.1 - b.1)).1, 0);
        for (de, para) in [(b, m), (b, n)] {
            assert_eq!((para.0 - de.0).abs(), (para.1 - de.1).abs());
        }
        // Os quatro ângulos de MNRS são retos.
        let quadrilatero = [m, n, r, s];
        for i in 0..4 {
            let (anterior, atual, seguinte) = (
                quadrilatero[(i + 3) % 4],
                quadrilatero[i],
                quadrilatero[(i + 1) % 4],
            );
            let entra = (atual.0 - anterior.0, atual.1 - anterior.1);
            let sai = (seguinte.0 - atual.0, seguinte.1 - atual.1);
            assert_eq!(sai, quarto_de_volta(entra));
        }
        MEIO_RETO + RETO + MEIO_RETO
    });
    let resposta = mesmo_valor(respostas);

    // Erros: só o ângulo do retângulo; o retângulo e uma parte de um só quadrado.
    let e_so_o_retangulo = RETO;
    let e_esquece_um_quadrado = MEIO_RETO + RETO;

    confere_item_numerico(
        &q,
        "a",
        inteiro(resposta),
        erros_com_valor(&[
            ("e-so-o-retangulo", e_so_o_retangulo),
            ("e-esquece-um-quadrado", e_esquece_um_quadrado),
        ]),
        &[
            &format!("o lado AB mede {AB} centímetros e o lado BC mede {BC} centímetros"),
            &format!("e mede {RETO} graus"),
            &format!("formando dois ângulos de {MEIO_RETO} graus"),
            "o vértice A fica embaixo, à esquerda; o B, embaixo, à direita; o C, em cima, à direita; e o D, em cima, à esquerda",
            "por fora dele",
            "o centro de um quadrado é o ponto que fica no meio dele, a mesma distância dos quatro vértices",
            "O ângulo MBN é o ângulo de vértice B formado pelos segmentos BM e BN",
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", resposta);
    confere_unidade(&q, "a", "graus");
    assert!(
        q.figura.is_none(),
        "a questão é toda em palavras: sem figura"
    );
    confere_solucao_do_item(
        ID,
        4,
        "a",
        &[
            format!("o ângulo MBA mede {MEIO_RETO} graus"),
            format!("o ângulo CBN mede {MEIO_RETO} graus"),
            format!("O ângulo ABC, do retângulo, mede {RETO} graus"),
            format!("MBN = {MEIO_RETO} + {RETO} + {MEIO_RETO} = {resposta} graus"),
        ],
    );
    confere_solucao_do_item(
        ID,
        4,
        "b",
        &[
            "a reta MN passa por B".to_string(),
            "a reta NR passa por C".to_string(),
            "o ângulo MNR é o ângulo BNC".to_string(),
            "ângulo reto".to_string(),
            "os quatro ângulos de MNRS são retos".to_string(),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-soma", J, 1, Some("e-esquece-um-quadrado")),
                ],
            ),
            ("b", &[("b-diagonais", J, 1, Some("e-mede-no-desenho"))]),
        ],
    );
}
