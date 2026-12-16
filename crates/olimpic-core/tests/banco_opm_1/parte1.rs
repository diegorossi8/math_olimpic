//! Questões 1 a 4: a regra do desafio da gincana (razão), o ângulo no quadrado de papel (ângulos), os pesos completos da
//! balança (divisores) e o tabuleiro sem uma casa (quebra-cabeça de cobertura).

use std::collections::BTreeSet;

use crate::comum::aulas::{Fr, divisores, erros_com_valor, inteiro, lista, unidos};
use crate::comum::banco::{
    J, R, confere_criterios_dos_itens, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade,
};
use crate::{COMPRIMENTO, Casa, ID, conjuntos_sem_sobreposicao, posicoes_comprimento_3, questao};

// ---------------------------------------------------------------------------------------------------------------
// q1: o desafio da gincana
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q1_desafio_da_gincana() {
    // A regra "7 para 3": a cada 3 pontos arriscados, a equipe que vence leva 7 de prêmio e recupera os 3.
    const GRUPO: i64 = 3;
    const PREMIO: i64 = 7;
    const ARRISCADO: i64 = 21;
    let q = questao(1);

    // Cenário: os 21 pontos formam grupos inteiros de 3 (o prêmio é inteiro) e não há outro modo de ler "a cada 3
    // pontos" com 21 pontos além de 7 grupos.
    assert_eq!(ARRISCADO % GRUPO, 0);
    let grupos = ARRISCADO / GRUPO;
    assert_eq!(grupos, 7);

    // Regra do total, em frações exatas: o que se arrisca mais o que se arrisca vezes 7/3.
    let premio = Fr::de(ARRISCADO) * Fr::novo(PREMIO, GRUPO);
    let total = Fr::de(ARRISCADO) + premio;
    let a = total.inteiro();
    // Segundo caminho: cada grupo volta com 3 e rende 7, 10 pontos por grupo.
    let por_grupo = GRUPO + PREMIO;
    assert_eq!(grupos * por_grupo, a);

    // Erros: só o prêmio (esquece o que volta) e a regra lida ao contrário (3 de prêmio para cada 7 arriscados).
    let e_so_o_premio = premio.inteiro();
    let premio_ao_contrario = Fr::de(ARRISCADO) * Fr::novo(GRUPO, PREMIO);
    let e_inverte_a_cotacao = (Fr::de(ARRISCADO) + premio_ao_contrario).inteiro();

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-so-o-premio", e_so_o_premio),
            ("e-inverte-a-cotacao", e_inverte_a_cotacao),
        ]),
        &[
            &format!("\"{PREMIO} para {GRUPO}\""),
            &format!("a cada {GRUPO} pontos arriscados"),
            &format!("leva {PREMIO} pontos de prêmio"),
            &format!("arrisca {ARRISCADO} pontos de uma vez"),
            &format!("e ainda recupera esses {GRUPO} pontos arriscados"),
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    confere_unidade(&q, "a", "pontos");

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        1,
        "a",
        &[
            format!("{ARRISCADO} ÷ {GRUPO} = {grupos} grupos de {GRUPO} pontos"),
            format!("{grupos} × {PREMIO} = {e_so_o_premio}"),
            format!("{e_so_o_premio} + {ARRISCADO} = {a}"),
            format!("{GRUPO} + {PREMIO} = {por_grupo}"),
            format!("{grupos} × {por_grupo} = {a}"),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[(
            "a",
            &[
                ("a-resposta", R, 1, None),
                ("a-proporcao", J, 1, Some("e-inverte-a-cotacao")),
            ],
        )],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q2: o ângulo no quadrado de papel
// ---------------------------------------------------------------------------------------------------------------

type Ponto = (i64, i64);

fn vetor(de: Ponto, para: Ponto) -> Ponto {
    (para.0 - de.0, para.1 - de.1)
}

fn produto_escalar(v: Ponto, w: Ponto) -> i64 {
    v.0 * w.0 + v.1 * w.1
}

/// O módulo do produto vetorial: o dobro da área do triângulo dos dois vetores.
fn produto_vetorial(v: Ponto, w: Ponto) -> i64 {
    (v.0 * w.1 - v.1 * w.0).abs()
}

fn quadrado_do_comprimento(v: Ponto) -> i64 {
    produto_escalar(v, v)
}

/// O ângulo entre dois vetores, em graus inteiros: pânico se não é inteiro.
fn angulo(v: Ponto, w: Ponto) -> i64 {
    let graus = (produto_vetorial(v, w) as f64)
        .atan2(produto_escalar(v, w) as f64)
        .to_degrees();
    assert!(
        (graus - graus.round()).abs() < 1e-9,
        "o ângulo {graus} não é inteiro"
    );
    graus.round() as i64
}

/// A tangente do ângulo entre dois vetores (sem ângulo reto), em fração exata: dois ângulos de triângulos retângulos são
/// iguais quando as tangentes são iguais, e somam 90 graus quando o produto delas é 1.
fn tangente(v: Ponto, w: Ponto) -> Fr {
    Fr::novo(produto_vetorial(v, w), produto_escalar(v, w))
}

#[test]
fn q2_angulo_no_quadrado() {
    const LADO: i64 = 7;
    const AP: i64 = 5;
    const AR: i64 = 2;
    const BQ: i64 = 2;
    // Dados do enunciado: os fatos que ele escreve.
    const SOMA_DO_TRIANGULO: i64 = 180;
    const ANGULO_RETO: i64 = 90;
    let q = questao(2);

    // Cenário: o quadrado com A embaixo à esquerda; P no lado AD, R no lado AB e Q no lado BC, nas distâncias dadas.
    let (a_, b, c, d) = ((0, 0), (LADO, 0), (LADO, LADO), (0, LADO));
    let (p, r, qq) = ((0, AP), (AR, 0), (LADO, BQ));
    // P no lado AD (de A a D, sobre a reta do lado esquerdo), R no lado AB e Q no lado BC.
    assert_eq!(p.0, a_.0, "P fica na reta do lado AD");
    assert!((a_.1..=d.1).contains(&p.1), "P está entre A e D");
    assert_eq!(r.1, a_.1, "R fica na reta do lado AB");
    assert!((a_.0..=b.0).contains(&r.0), "R está entre A e B");
    assert_eq!(qq.0, b.0, "Q fica na reta do lado BC");
    assert!((b.1..=c.1).contains(&qq.1), "Q está entre B e C");
    // As distâncias do enunciado: AP, AR e BQ.
    assert_eq!(vetor(a_, p).1, AP);
    assert_eq!(vetor(a_, r).0, AR);
    assert_eq!(vetor(b, qq).1, BQ);
    // É um quadrado de lado 7.
    assert_eq!(
        (vetor(a_, b).0, vetor(b, c).1, vetor(d, c).0, vetor(a_, d).1),
        (LADO, LADO, LADO, LADO)
    );

    // O lado RB sai dos dados (o enunciado não o diz): 7 − 2.
    let rb = vetor(r, b).0;
    assert_eq!(rb, LADO - AR);
    // Os triângulos PAR e RBQ têm os lados em volta do ângulo reto iguais, dois a dois: AP = RB e AR = BQ. Então PR = RQ
    // (comparados pelos quadrados, sem raiz) e os ângulos de frente para lados iguais coincidem.
    assert_eq!((AP, AR), (rb, BQ));
    assert_eq!(
        quadrado_do_comprimento(vetor(p, r)),
        quadrado_do_comprimento(vetor(r, qq))
    );
    // O ângulo em R é reto (produto escalar nulo) e os ângulos dos triângulos somam 180 graus.
    assert_eq!(produto_escalar(vetor(r, p), vetor(r, qq)), 0);
    let em_p = angulo(vetor(p, r), vetor(p, qq));
    let em_r = angulo(vetor(r, p), vetor(r, qq));
    let em_q = angulo(vetor(qq, p), vetor(qq, r));
    assert_eq!(em_p + em_r + em_q, SOMA_DO_TRIANGULO);
    assert_eq!(em_p, em_q, "dois lados iguais, dois ângulos iguais");
    let resposta = em_p;
    // Nos triângulos retos PAR (reto em A) e RBQ (reto em B): o ângulo APR, de frente para AR = 2, é igual ao BRQ, de
    // frente para BQ = 2 (mesma tangente), e ARP + BRQ = 90 (o produto das tangentes é 1).
    let apr = tangente(vetor(p, a_), vetor(p, r));
    let arp = tangente(vetor(r, a_), vetor(r, p));
    let brq = tangente(vetor(r, qq), vetor(r, b));
    assert_eq!(apr, brq);
    assert_eq!(arp * brq, Fr::de(1));
    assert_eq!(arp * apr, Fr::de(1), "APR + ARP = 90 em PAR");

    // Segundo caminho: em P, o produto escalar de PR e PQ é igual ao módulo do produto vetorial (29 e 29): o ângulo tem
    // "subida igual ao avanço", 45 graus.
    let (pr, pq) = (vetor(p, r), vetor(p, qq));
    assert_eq!(produto_escalar(pr, pq), produto_vetorial(pr, pq));
    assert!(produto_escalar(pr, pq) > 0);

    // Erros: dá o ângulo PRQ (em R) e divide 180 por 3.
    let e_para_no_angulo_reto = em_r;
    let e_divide_por_tres = (Fr::de(SOMA_DO_TRIANGULO) / Fr::de(3)).inteiro();

    confere_item_numerico(
        &q,
        "a",
        inteiro(resposta),
        erros_com_valor(&[
            ("e-para-no-angulo-reto", e_para_no_angulo_reto),
            ("e-divide-por-tres", e_divide_por_tres),
        ]),
        &[
            &format!("quadrado ABCD de {LADO} centímetros de lado"),
            &format!("o ponto P, a {AP} centímetros de A"),
            &format!("o ponto R, a {AR} centímetros de A"),
            &format!("o ponto Q, a {BQ} centímetros de B"),
            &format!("é {SOMA_DO_TRIANGULO} graus"),
            &format!("mede {ANGULO_RETO} graus"),
            "o vértice A fica embaixo, à esquerda; o B, embaixo, à direita; o C, em cima, à direita; e o D, em cima, à esquerda",
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", resposta);
    confere_unidade(&q, "a", "graus");

    // A figura mostra os 7 pontos (A, B, C, D nos cantos; P no lado esquerdo, R no de baixo e Q no da direita), em
    // linhas de até 40 colunas.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<&str> = figura.lines().collect();
    assert!(linhas.iter().all(|l| l.chars().count() <= 40));
    let largura = linhas[1].chars().count();
    let primeira = linhas[0];
    assert!(
        primeira.starts_with('D') && primeira.ends_with('C') && primeira.chars().count() == largura
    );
    let ultima = linhas[linhas.len() - 1];
    assert!(ultima.starts_with('A') && ultima.ends_with('B') && ultima.chars().count() == largura);
    let coluna = |letra: char| -> (usize, usize) {
        let achados: Vec<(usize, usize)> = linhas
            .iter()
            .enumerate()
            .filter_map(|(i, l)| l.chars().position(|c| c == letra).map(|j| (i, j)))
            .collect();
        assert_eq!(achados.len(), 1, "a letra {letra} aparece uma vez");
        achados[0]
    };
    assert_eq!(coluna('P').1, 0, "P fica na borda da esquerda");
    assert_eq!(coluna('Q').1, largura - 1, "Q fica na borda da direita");
    assert_eq!(coluna('R').0, linhas.len() - 2, "R fica na borda de baixo");
    assert!(
        coluna('P').0 < coluna('Q').0,
        "P (a 5 de A) está acima de Q (a 2 de B)"
    );

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!("AP = {AP} centímetros e AR = {AR} centímetros"),
            format!("RB = {LADO} − {AR} = {rb} centímetros e BQ = {BQ} centímetros"),
            format!("somam {SOMA_DO_TRIANGULO} − {ANGULO_RETO} = {ANGULO_RETO} graus"),
            format!("PRQ = {SOMA_DO_TRIANGULO} − {ANGULO_RETO} = {e_para_no_angulo_reto} graus"),
            format!("{ANGULO_RETO} ÷ 2 = {resposta} graus"),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[(
            "a",
            &[
                ("a-resposta", R, 1, None),
                ("a-angulo-reto", J, 1, Some("e-para-no-angulo-reto")),
            ],
        )],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: os pesos completos
// ---------------------------------------------------------------------------------------------------------------

/// Todas as massas que se formam com alguns dos `pesos`, cada um no máximo uma vez, e quantos subconjuntos foram vistos
/// (2 elevado ao número de pesos, o vazio incluído).
fn massas_possiveis(pesos: &[i64]) -> (BTreeSet<i64>, usize) {
    let somas = somas_dos_subconjuntos(pesos);
    let subconjuntos = somas.len();
    (somas.into_iter().collect(), subconjuntos)
}

/// A soma de cada um dos 2^n subconjuntos de `pesos` (o vazio incluído), um por máscara.
fn somas_dos_subconjuntos(pesos: &[i64]) -> Vec<i64> {
    (0..1_usize << pesos.len())
        .map(|mascara| {
            pesos
                .iter()
                .enumerate()
                .filter(|(i, _)| mascara >> i & 1 == 1)
                .map(|(_, p)| p)
                .sum()
        })
        .collect()
}

/// O jogo de `n` equilibra toda massa de 1 a `n`.
fn completo(n: i64) -> bool {
    let (massas, _) = massas_possiveis(&divisores(n));
    (1..=n).all(|m| massas.contains(&m))
}

/// Segundo caminho: a menor massa de 1 a `n` que o jogo não equilibra (o "primeiro buraco").
fn primeiro_buraco(n: i64) -> Option<i64> {
    let (massas, _) = massas_possiveis(&divisores(n));
    (1..=n).find(|m| !massas.contains(m))
}

/// Terceiro caminho, pelos pesos em ordem: cada peso é no máximo 1 mais a soma dos menores (então todas as massas até a
/// soma de todos os pesos se formam).
fn pesos_sem_salto(n: i64) -> bool {
    let mut soma = 0;
    divisores(n).iter().all(|&p| {
        let ok = p <= soma + 1;
        soma += p;
        ok
    })
}

#[test]
fn q3_pesos_completos() {
    const DE: i64 = 2;
    const ATE: i64 = 20;
    const EXEMPLO_COMPLETO: i64 = 6;
    const EXEMPLO_NAO_COMPLETO: i64 = 9;
    const MASSA_DO_EXEMPLO: i64 = 4;
    const ALVO_B: i64 = 64;
    // O jogo que a solução usa de exemplo para mostrar que os que sobram são completos.
    const JOGO_DO_EXEMPLO: i64 = 20;
    let q = questao(3);

    // Os exemplos do enunciado: o 6 é completo (4 = 1 + 3) e o 9 não equilibra 2 gramas.
    assert!(completo(EXEMPLO_COMPLETO));
    assert!(divisores(EXEMPLO_COMPLETO).contains(&1) && divisores(EXEMPLO_COMPLETO).contains(&3));
    assert_eq!(MASSA_DO_EXEMPLO, 1 + 3);
    assert!(!completo(EXEMPLO_NAO_COMPLETO));
    assert_eq!(primeiro_buraco(EXEMPLO_NAO_COMPLETO), Some(2));

    // (a) Percorre os 19 números de 2 a 20 e os completos pela definição. Segundo caminho: o primeiro buraco; terceiro:
    // os pesos sem salto. Os três concordam em cada número.
    let candidatos: Vec<i64> = (DE..=ATE).collect();
    assert_eq!(candidatos.len(), 19);
    let completos: Vec<i64> = candidatos
        .iter()
        .copied()
        .filter(|&n| completo(n))
        .collect();
    let sem_buraco: Vec<i64> = candidatos
        .iter()
        .copied()
        .filter(|&n| primeiro_buraco(n).is_none())
        .collect();
    let sem_salto: Vec<i64> = candidatos
        .iter()
        .copied()
        .filter(|&n| pesos_sem_salto(n))
        .collect();
    assert_eq!(completos, sem_buraco);
    assert_eq!(completos, sem_salto);
    let a = completos.len() as i64;
    // O que o critério diz: os ímpares não equilibram 2 gramas; o 10 e o 14 não equilibram 4 gramas; os que sobram são
    // os completos.
    let impares: Vec<i64> = candidatos.iter().copied().filter(|n| n % 2 == 1).collect();
    assert!(
        impares
            .iter()
            .all(|&n| !massas_possiveis(&divisores(n)).0.contains(&2))
    );
    let pares_sem_4: Vec<i64> = candidatos
        .iter()
        .copied()
        .filter(|&n| n % 2 == 0 && n >= 4 && !massas_possiveis(&divisores(n)).0.contains(&4))
        .collect();
    assert_eq!(pares_sem_4, [10, 14]);
    assert_eq!(divisores(10), [1, 2, 5, 10]);
    assert_eq!(divisores(14), [1, 2, 7, 14]);
    let sobram: Vec<i64> = candidatos
        .iter()
        .copied()
        .filter(|n| n % 2 == 0 && !pares_sem_4.contains(n))
        .collect();
    assert_eq!(sobram, completos);
    // Exemplos da solução no jogo do 20.
    let jogo_20 = divisores(JOGO_DO_EXEMPLO);
    let exemplos_do_20: [(i64, [i64; 3]); 2] = [(8, [1, 2, 5]), (19, [4, 5, 10])];
    for (massa, pesos) in exemplos_do_20 {
        assert!(pesos.iter().all(|p| jogo_20.contains(p)));
        assert_eq!(pesos.iter().sum::<i64>(), massa);
    }
    // Erros: conta os pares; conta as potências de 2 (os pesos que dobram).
    let e_todo_par_serve = candidatos.iter().filter(|n| *n % 2 == 0).count() as i64;
    let e_so_potencias_de_dois = candidatos.iter().filter(|&&n| (n & (n - 1)) == 0).count() as i64;
    assert!(completos.iter().all(|n| n % 2 == 0));

    // (b) Os pesos do 64 são as potências de 2 até 64. Cenário: os 2^7 = 128 subconjuntos dão 128 somas, todas
    // diferentes, e elas são exatamente as massas de 0 a 127: cada massa de 1 a 127 se forma de um único jeito.
    // Segundo caminho: o método do critério, do maior peso para o menor, dá cada massa de 1 a 127.
    let pesos = divisores(ALVO_B);
    assert_eq!(pesos, [1, 2, 4, 8, 16, 32, 64]);
    let ate_b = 2 * ALVO_B - 1;
    let somas = somas_dos_subconjuntos(&pesos);
    assert_eq!(somas.len(), 128);
    assert_eq!(
        somas.iter().copied().collect::<BTreeSet<i64>>(),
        (0..=ate_b).collect::<BTreeSet<i64>>(),
        "as somas são as massas de 0 a {ate_b}"
    );
    assert_eq!(
        somas.iter().copied().collect::<BTreeSet<i64>>().len(),
        somas.len(),
        "duas escolhas diferentes não dão a mesma massa"
    );
    let escolhas = 2_i64.pow(pesos.len() as u32);
    assert_eq!(escolhas, 128);
    assert_eq!(escolhas, ate_b + 1, "128 escolhas para 128 massas");
    for massa in 1..=ate_b {
        let mut falta = massa;
        for &peso in pesos.iter().rev() {
            if peso <= falta {
                // O que falta depois do maior peso que cabe é menor que esse peso, e os pesos menores somam um a menos.
                if peso > 1 {
                    assert!(falta - peso < peso, "massa {massa}");
                    assert_eq!(pesos.iter().filter(|&&p| p < peso).sum::<i64>(), peso - 1);
                }
                falta -= peso;
            }
        }
        assert_eq!(falta, 0, "massa {massa}");
    }
    let soma_dos_menores = 1 + 2 + 4;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-todo-par-serve", e_todo_par_serve),
            ("e-so-potencias-de-dois", e_so_potencias_de_dois),
        ]),
        &[
            &format!("de {DE} a {ATE}"),
            &format!(
                "o jogo do {EXEMPLO_COMPLETO}, por exemplo, tem pesos de {} gramas",
                lista(&divisores(EXEMPLO_COMPLETO), "e")
            ),
            &format!(
                "o jogo do {EXEMPLO_NAO_COMPLETO} tem pesos de {} gramas",
                lista(&divisores(EXEMPLO_NAO_COMPLETO), "e")
            ),
            &format!("{MASSA_DO_EXEMPLO} gramas se equilibram com os pesos de 1 e de 3 gramas"),
            &format!(
                "não equilibra {} gramas",
                primeiro_buraco(EXEMPLO_NAO_COMPLETO).expect("buraco")
            ),
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    // O item (b) não tem resposta final: o enunciado dele manda mostrar a unicidade das escolhas no jogo do 64.
    assert_eq!(
        crate::comum::banco::itens(&q)[1].enunciado,
        format!(
            "Mostre que, no jogo do {ALVO_B}, cada massa inteira de 1 a {ate_b} gramas se equilibra de um único jeito, isto é, com um único conjunto de pesos."
        )
    );

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!(
                "o 10 (pesos {}) e o 14 (pesos {})",
                lista(&divisores(10), "e"),
                lista(&divisores(14), "e")
            ),
            lista(&completos, "e"),
            format!(
                "no {JOGO_DO_EXEMPLO}, por exemplo (pesos {})",
                lista(&jogo_20, "e")
            ),
            format!("São {a} números completos"),
        ],
    );
    let contas_do_20: Vec<String> = exemplos_do_20
        .iter()
        .map(|(massa, p)| {
            format!(
                "{massa} = {}",
                p.iter().map(i64::to_string).collect::<Vec<_>>().join(" + ")
            )
        })
        .collect();
    confere_solucao_do_item(ID, 3, "a", &contas_do_20);
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!("Os pesos do {ALVO_B} são {}", lista(&pesos, "e")),
            format!("São {} pesos", pesos.len()),
            format!(
                "{} = {escolhas} escolhas de pesos",
                unidos(&vec![2; pesos.len()], " × ")
            ),
            format!(
                "1 + 2 + 4 = {soma_dos_menores}, um a menos que {}",
                soma_dos_menores + 1
            ),
            format!("{escolhas} − 1 = {} têm ao menos um peso", escolhas - 1),
            format!(
                "as {} escolhas dariam no máximo {} massas diferentes, e alguma das {ate_b} massas ficaria sem escolha",
                escolhas - 1,
                escolhas - 2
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
                    ("a-testes", J, 1, Some("e-todo-par-serve")),
                ],
            ),
            ("b", &[("b-contagem", J, 1, Some("e-so-alguns-exemplos"))]),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q4: o tabuleiro sem uma casa
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q4_tabuleiro_sem_uma_casa() {
    const LADO: i64 = 4;
    const TIRADA: (i64, i64) = (1, 2);
    const PECA: i64 = COMPRIMENTO;
    let q = questao(4);

    // A figura, lida do JSON: o número de cada casa é linha + coluna, e o X está na casa tirada.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<&str> = figura.lines().collect();
    assert!(linhas.iter().all(|l| l.chars().count() <= 40));
    assert_eq!(linhas.len(), 2 * LADO as usize + 1);
    let mut do_desenho: Vec<((i64, i64), Option<i64>)> = Vec::new();
    for (i, l) in linhas.iter().enumerate() {
        if i % 2 == 0 {
            assert_eq!(*l, "+---+---+---+---+");
            continue;
        }
        let celulas: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(celulas.len(), LADO as usize);
        for (j, c) in celulas.iter().enumerate() {
            let casa = ((i / 2) as i64 + 1, j as i64 + 1);
            do_desenho.push((casa, c.parse().ok()));
        }
    }
    let casas: Vec<(i64, i64)> = (1..=LADO)
        .flat_map(|l| (1..=LADO).map(move |c| (l, c)))
        .filter(|&casa| casa != TIRADA)
        .collect();
    assert_eq!(casas.len(), 15);
    for (casa, numero) in &do_desenho {
        let esperado = (*casa != TIRADA).then_some(casa.0 + casa.1);
        assert_eq!(*numero, esperado, "casa {casa:?}");
    }

    // (a) A soma de tudo o que está escrito: pela figura e, segundo caminho, linha a linha do tabuleiro inteiro menos o
    // número da casa tirada.
    let a: i64 = do_desenho.iter().filter_map(|(_, n)| *n).sum();
    let por_linha: Vec<i64> = (1..=LADO)
        .map(|l| LADO * l + (1..=LADO).sum::<i64>())
        .collect();
    assert_eq!(por_linha, [14, 18, 22, 26]);
    let inteiro_4x4: i64 = por_linha.iter().sum();
    assert_eq!(inteiro_4x4 - (TIRADA.0 + TIRADA.1), a);
    // Erro: esquece a casa tirada (soma o tabuleiro inteiro).
    let e_esquece_a_casa_tirada = inteiro_4x4;

    // (b) Todas as colocações de peças 1 × 3 sobre as casas que ficaram: 13 (6 deitadas e 7 em pé); cada uma soma
    // 3 vezes o número do meio, um múltiplo de 3.
    let (deitadas, em_pe) = posicoes_comprimento_3(&casas);
    let colocacoes: Vec<Vec<Casa>> = deitadas.into_iter().chain(em_pe).collect();
    assert_eq!(colocacoes.len(), 13);
    for peca in &colocacoes {
        let soma: i64 = peca.iter().map(|c| c.0 + c.1).sum();
        let meio = peca[1];
        assert_eq!(soma, PECA * (meio.0 + meio.1), "peça {peca:?}");
        assert_eq!(soma % PECA, 0);
    }
    // Todos os 2^13 = 8192 conjuntos de colocações: nenhum cobre as 15 casas, cada uma uma vez.
    let (conjuntos, sem_sobreposicao) = conjuntos_sem_sobreposicao(&colocacoes);
    assert_eq!(conjuntos, 8192);
    let coberturas = sem_sobreposicao
        .iter()
        .filter(|c| c.iter().map(|&i| colocacoes[i].len()).sum::<usize>() == casas.len())
        .count();
    assert_eq!(coberturas, 0, "o tabuleiro não pode ser coberto");
    // Segundo caminho: 5 peças cobririam as 15 casas, a soma seria um múltiplo de 3, e a soma da figura não é.
    assert_eq!(casas.len() as i64 / PECA, 5);
    assert_ne!(a % PECA, 0);

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-esquece-a-casa-tirada", e_esquece_a_casa_tirada)]),
        &[
            &format!("{LADO} linhas e {LADO} colunas de casas"),
            &format!(
                "a casa da linha {}, coluna {} foi retirada",
                TIRADA.0, TIRADA.1
            ),
            &format!("sobram {} casas", casas.len()),
            &format!("na casa da linha 3, coluna 2 está escrito {}", 3 + 2),
            &format!("Uma peça 1 × {PECA} cobre {PECA} casas seguidas"),
            &format!(
                "cada uma das {} casas fique coberta por exatamente uma peça",
                casas.len()
            ),
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    assert!(!do_desenho.iter().any(|(_, n)| *n == Some(a)));

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        4,
        "a",
        &[
            format!(
                "{LADO} vezes o número da linha mais 1 + 2 + 3 + 4 = {}",
                (1..=LADO).sum::<i64>()
            ),
            format!(
                "as linhas somam {}, e o total é {inteiro_4x4}",
                lista(&por_linha, "e")
            ),
            format!("{inteiro_4x4} − {} = {a}", TIRADA.0 + TIRADA.1),
        ],
    );
    confere_solucao_do_item(
        ID,
        4,
        "b",
        &[
            format!("{PECA} vezes o do meio (4 + 5 + 6 = 15 = {PECA} × 5)"),
            format!(
                "Se {} peças cobrissem as {} casas",
                casas.len() / PECA as usize,
                casas.len()
            ),
            format!("{a} = {PECA} × {} + {}", a / PECA, a % PECA),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-soma", J, 1, Some("e-esquece-a-casa-tirada")),
                ],
            ),
            (
                "b",
                &[("b-multiplo-de-3", J, 1, Some("e-tenta-algumas-coberturas"))],
            ),
        ],
    );
}
