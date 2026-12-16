//! Questões 4 e 5: as disposições de livros na prateleira (contagem por listagem) e a lousa de paridade.

use std::collections::BTreeSet;

use crate::comum::aulas::{combinacoes, erros_com_valor, inteiro, lista, so_um, tuplas, unidos};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, itens,
};
use crate::{ID, questao};

// ---------------------------------------------------------------------------------------------------------------
// q4: as disposições de livros na prateleira
// ---------------------------------------------------------------------------------------------------------------

/// Os livros de cada item e os que ficam no lugar no item (c).
const LIVROS_A: usize = 5;
const LIVROS_B: usize = 10;
const LIVROS_C: usize = 12;
const PARADOS: usize = 2;

/// As disposições de `n` livros por força bruta: cada livro (lugar de 0 a n − 1) escolhe o destino entre o lugar
/// anterior, o mesmo e o seguinte (3ⁿ escolhas); vale a escolha em que todo destino está na prateleira e nenhum lugar
/// recebe dois livros. Devolve o tamanho do espaço percorrido e, de cada disposição, o destino de cada livro.
fn disposicoes(n: usize) -> (usize, Vec<Vec<usize>>) {
    let escolhas = tuplas(&vec![3; n]);
    let total = escolhas.len();
    let validas = escolhas
        .into_iter()
        .filter_map(|e| {
            let destinos: Vec<usize> = e
                .iter()
                .enumerate()
                // A escolha 0, 1 ou 2 é o lugar anterior, o mesmo ou o seguinte (+ 1 evita o negativo).
                .map(|(lugar, &passo)| (lugar + passo).checked_sub(1).filter(|&d| d < n))
                .collect::<Option<_>>()?;
            let ocupados: BTreeSet<usize> = destinos.iter().copied().collect();
            (ocupados.len() == n).then_some(destinos)
        })
        .collect();
    (total, validas)
}

/// A disposição escrita lugar por lugar: o número do livro (de 1) que fica em cada lugar.
fn ordem_dos_livros(destinos: &[usize]) -> String {
    let mut livros = vec![0; destinos.len()];
    for (livro, &lugar) in destinos.iter().enumerate() {
        livros[lugar] = livro + 1;
    }
    livros.iter().map(ToString::to_string).collect()
}

/// Quantos livros ficam no seu lugar.
fn parados(destinos: &[usize]) -> usize {
    destinos
        .iter()
        .enumerate()
        .filter(|&(livro, &lugar)| livro == lugar)
        .count()
}

/// A sequência da regra da soma: 1 disposição com 1 livro, 2 com 2 livros e, daí em diante, a soma das duas anteriores.
fn sequencia(ate: usize) -> Vec<i64> {
    let mut s = vec![1, 2];
    while s.len() < ate {
        s.push(s[s.len() - 1] + s[s.len() - 2]);
    }
    s
}

#[test]
fn q4_prateleira_de_livros() {
    let q = questao(4);

    // Exemplo do enunciado: com 3 livros há exatamente 3 disposições.
    let (_, tres) = disposicoes(3);
    let escritas: BTreeSet<String> = tres.iter().map(|d| ordem_dos_livros(d)).collect();
    assert_eq!(escritas.len(), tres.len());
    assert_eq!(tres.len(), sequencia(3)[2] as usize);
    for escrita in &escritas {
        assert!(q.enunciado.contains(escrita.as_str()), "{escrita}");
    }
    assert!(
        q.enunciado
            .contains(&format!("exatamente {} disposições", tres.len()))
    );

    // Cenário: percorre as 3ⁿ escolhas de destino de cada livro, para os três tamanhos dos itens.
    let (espaco_a, disposicoes_a) = disposicoes(LIVROS_A);
    let (espaco_b, disposicoes_b) = disposicoes(LIVROS_B);
    let (espaco_c, disposicoes_c) = disposicoes(LIVROS_C);
    assert_eq!(espaco_a, 3_usize.pow(LIVROS_A as u32));
    assert_eq!(espaco_b, 3_usize.pow(LIVROS_B as u32));
    assert_eq!(espaco_c, 3_usize.pow(LIVROS_C as u32));

    // (a) e (b): o total de disposições. Segundo caminho: a regra da soma (o livro 1 fica ou troca com o 2).
    let fibonacci = sequencia(LIVROS_B);
    let a = disposicoes_a.len() as i64;
    let b = disposicoes_b.len() as i64;
    assert_eq!(a, fibonacci[LIVROS_A - 1]);
    assert_eq!(b, fibonacci[LIVROS_B - 1]);
    assert_eq!(
        disposicoes_c.len() as i64,
        sequencia(LIVROS_C)[LIVROS_C - 1]
    );
    // Erros: cada par de lugares vizinhos troca ou não (2 por par); esquece a disposição de antes.
    let e_trocas_a = 2_i64.pow(LIVROS_A as u32 - 1);
    let e_trocas_b = 2_i64.pow(LIVROS_B as u32 - 1);
    let e_esquece_a_original_a = a - 1;
    let e_esquece_a_original_b = b - 1;

    // (c) Com exatamente dois livros parados. Segundo caminho: os outros livros formam trocas de vizinhos, e a
    // disposição é uma fila de blocos (trocas e parados); escolhe-se quais blocos são os parados.
    let c = disposicoes_c
        .iter()
        .filter(|d| parados(d) == PARADOS)
        .count() as i64;
    let trocas = (LIVROS_C - PARADOS) / 2;
    assert_eq!(trocas * 2 + PARADOS, LIVROS_C);
    let blocos: Vec<usize> = (0..trocas + PARADOS).collect();
    let escolhas_de_parados = combinacoes(&blocos, PARADOS);
    assert_eq!(c, escolhas_de_parados.len() as i64);
    // Erros: escolhe 2 dos lugares quaisquer; só aceita os parados longe um do outro e longe das pontas (os 3 grupos
    // de trocas, antes, entre e depois dos parados, não vazios).
    let lugares: Vec<usize> = (0..LIVROS_C).collect();
    let e_escolhe_quaisquer_dois = combinacoes(&lugares, PARADOS).len() as i64;
    let ultimo = blocos.len() - 1;
    let e_separa_os_dois = escolhas_de_parados
        .iter()
        .filter(|p| p[0] >= 1 && p[1] - p[0] >= 2 && p[1] < ultimo)
        .count() as i64;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-trocas-independentes", e_trocas_a),
            ("e-esquece-a-original", e_esquece_a_original_a),
        ]),
        &[&format!("Com {LIVROS_A} livros")],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-trocas-independentes", e_trocas_b),
            ("e-esquece-a-original", e_esquece_a_original_b),
        ]),
        &[&format!("Com {LIVROS_B} livros")],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-escolhe-quaisquer-dois", e_escolhe_quaisquer_dois),
            ("e-separa-os-dois", e_separa_os_dois),
        ]),
        &[
            &format!("Com {LIVROS_C} livros"),
            "exatamente dois livros ficam no seu lugar",
        ],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }

    // As contas da solução vêm dos dados.
    let soma_de = |n: usize| {
        format!(
            "{} + {} = {}",
            fibonacci[n - 2],
            fibonacci[n - 3],
            fibonacci[n - 1]
        )
    };
    let mut contas_a: Vec<String> = (3..=LIVROS_A).map(soma_de).collect();
    contas_a.push(format!("{LIVROS_A} livros, {}", soma_de(LIVROS_A)));
    confere_solucao_do_item(ID, 4, "a", &contas_a);
    confere_solucao_do_item(
        ID,
        4,
        "b",
        &[
            unidos(&fibonacci, ", "),
            format!("Com {LIVROS_B} livros há {b} disposições"),
        ],
    );
    confere_solucao_do_item(
        ID,
        4,
        "c",
        &[
            format!(
                "uma sequência de {} blocos, {trocas} trocas e {PARADOS} livros parados",
                blocos.len()
            ),
            format!("{} × {} ÷ 2 = {c}", blocos.len(), blocos.len() - 1),
            format!("Há {c} disposições"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        4,
        &[
            ("a-resposta", R, 4, None),
            ("a-lista", J, 6, Some("e-trocas-independentes")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-regra", J, 8, Some("e-trocas-independentes")),
            ("b-sequencia", J, 7, Some("e-esquece-a-original")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-blocos", J, 8, Some("e-escolhe-quaisquer-dois")),
            ("c-conta", J, 7, Some("e-separa-os-dois")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q5: a lousa de paridade
// ---------------------------------------------------------------------------------------------------------------

/// A lousa: os números escritos, em ordem crescente (vários podem ser iguais).
type Lousa = Vec<u32>;

/// Quantos números pares há na lousa.
fn pares(l: &[u32]) -> usize {
    l.iter().filter(|&&n| n % 2 == 0).count()
}

/// A jogada que apaga os números dos lugares `i` e `j` (ambos pares ou ambos ímpares) e escreve a soma deles mais 1.
fn jogada(l: &[u32], i: usize, j: usize) -> Lousa {
    assert!(i < j && l[i] % 2 == l[j] % 2, "jogada inválida {i}, {j}");
    let mut nova: Lousa = l
        .iter()
        .enumerate()
        .filter(|&(k, _)| k != i && k != j)
        .map(|(_, &n)| n)
        .collect();
    nova.push(l[i] + l[j] + 1);
    nova.sort_unstable();
    nova
}

/// Todas as lousas a que uma jogada leva (sem repetir).
fn proximas(l: &[u32]) -> BTreeSet<Lousa> {
    combinacoes(&(0..l.len()).collect::<Vec<_>>(), 2)
        .into_iter()
        .filter(|p| l[p[0]] % 2 == l[p[1]] % 2)
        .map(|p| jogada(l, p[0], p[1]))
        .collect()
}

/// A busca com memória a partir de 1, 2, …, `n`: todas as lousas alcançáveis e as em que o jogo acaba. Em toda jogada
/// gerada, o número de pares muda em 0 ou em −2.
fn explora(n: u32) -> (BTreeSet<Lousa>, BTreeSet<Lousa>) {
    let inicio: Lousa = (1..=n).collect();
    let mut vistas = BTreeSet::from([inicio.clone()]);
    let mut pilha = vec![inicio];
    let mut fins = BTreeSet::new();
    while let Some(l) = pilha.pop() {
        let seguintes = proximas(&l);
        if seguintes.is_empty() {
            fins.insert(l.clone());
        }
        for s in seguintes {
            assert!(
                pares(&s) == pares(&l) || pares(&s) + 2 == pares(&l),
                "{l:?} → {s:?}"
            );
            if vistas.insert(s.clone()) {
                pilha.push(s);
            }
        }
    }
    (vistas, fins)
}

#[test]
fn q5_lousa_de_paridade() {
    // Os números do começo dos itens: de 1 a 8 no (a), de 1 a 10 nos itens (b) e (c).
    const ATE_A: u32 = 8;
    const ATE_B: u32 = 10;
    let q = questao(5);

    // Exemplo do enunciado: 5, 8 e 11 → apaga 5 e 11 e escreve 17; ficam 8 e 17, e o jogo acaba.
    assert_eq!(proximas(&[5, 8, 11]), BTreeSet::from([vec![8, 17]]));
    assert!(proximas(&[8, 17]).is_empty());
    assert!(q.enunciado.contains("5, 8 e 11"));
    assert!(
        q.enunciado
            .contains("junta 5 e 11 e escreve 17; sobram 8 e 17")
    );

    // Cenário: busca com memória a partir de cada lousa do começo; afirma o tamanho do espaço percorrido.
    let (vistas_a, fins_a) = explora(ATE_A);
    let (vistas_b, fins_b) = explora(ATE_B);
    assert_eq!(vistas_a.len(), 383);
    assert_eq!(vistas_b.len(), 3403);

    // (a) Todo fim a partir de 1 a 8 é a lousa de um número só. Segundo caminho: a soma sobe 1 por jogada, e de 8
    // números para 1 são 7 jogadas.
    let soma_a: u32 = (1..=ATE_A).sum();
    let jogadas_a = ATE_A - 1;
    let a = i64::from(
        so_um(fins_a.iter().cloned().collect())
            .first()
            .copied()
            .expect("um número"),
    );
    assert!(fins_a.iter().all(|f| f.len() == 1));
    assert_eq!(a, i64::from(soma_a + jogadas_a));
    // Erros: só a soma dos números; conta uma jogada por número.
    let e_esquece_o_mais_um = i64::from(soma_a);
    let e_uma_jogada_a_mais = i64::from(soma_a + ATE_A);

    // (b) A partir de 1 a 10 nenhum fim é um número só: todo fim tem um par e um ímpar. Segundo caminho: o número
    // de pares começa ímpar (5) e muda de 2 em 2, e toda jogada escreve um ímpar.
    assert!(fins_b.iter().all(|f| f.len() > 1));
    assert!(fins_b.iter().all(|f| pares(f) == 1 && f.len() == 2));
    assert_eq!(pares(&(1..=ATE_B).collect::<Vec<_>>()) % 2, 1);

    // (c) O maior número de um fim. Segundo caminho: os dois números do fim somam a soma do começo mais as jogadas
    // (de 10 números para 2); o par é um dos pares do começo e o ímpar é o resto.
    let soma_b: u32 = (1..=ATE_B).sum();
    let jogadas_b = ATE_B - 2;
    let total_do_fim = soma_b + jogadas_b;
    let esperados: BTreeSet<Lousa> = (1..=ATE_B / 2)
        .map(|k| 2 * k)
        .map(|par| vec![par, total_do_fim - par])
        .map(|mut f| {
            f.sort_unstable();
            f
        })
        .collect();
    assert_eq!(fins_b, esperados);
    let maior_par = ATE_B - ATE_B % 2;
    let menor_par = 2;
    let c = i64::from(*fins_b.iter().flatten().max().expect("fins"));
    assert_eq!(c, i64::from(total_do_fim - menor_par));
    // Erros: acha que sobra um número só (9 jogadas); deixa o maior par de fora do jogo (o ímpar fica 63 − 10).
    let e_acha_que_sobra_um = i64::from(soma_b + ATE_B - 1);
    let e_guarda_o_maior_par = i64::from(total_do_fim - maior_par);
    // Uma sequência que chega a (2, 61): junta os pares fora o 2, dois a dois, e depois os dois menores ímpares até
    // sobrar um. Cada passo é uma jogada válida e o fim é o previsto.
    let mut lousa: Lousa = (1..=ATE_B).collect();
    let mut passos: Vec<(u32, u32, u32)> = Vec::new();
    let mut a_juntar = |lousa: &mut Lousa, x: u32, y: u32| {
        let i = lousa.iter().position(|&n| n == x).expect("x na lousa");
        let j = lousa
            .iter()
            .enumerate()
            .position(|(k, &n)| n == y && k != i)
            .expect("y na lousa");
        let (i, j) = (i.min(j), i.max(j));
        *lousa = jogada(lousa, i, j);
        passos.push((x, y, x + y + 1));
    };
    let outros_pares: Vec<u32> = (2..=ATE_B)
        .filter(|n| n % 2 == 0 && *n != menor_par)
        .collect();
    for dupla in outros_pares.chunks(2) {
        a_juntar(&mut lousa, dupla[0], dupla[1]);
    }
    while lousa.iter().filter(|&&n| n % 2 == 1).count() > 1 {
        let impares: Vec<u32> = lousa.iter().copied().filter(|n| n % 2 == 1).collect();
        a_juntar(&mut lousa, impares[0], impares[1]);
    }
    assert_eq!(lousa, vec![menor_par, total_do_fim - menor_par]);
    assert_eq!(passos.len() as u32, jogadas_b);

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-esquece-o-mais-um", e_esquece_o_mais_um),
            ("e-uma-jogada-a-mais", e_uma_jogada_a_mais),
        ]),
        &[&format!(
            "números {}",
            lista(&(1..=i64::from(ATE_A)).collect::<Vec<_>>(), "e")
        )],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-acha-que-sobra-um", e_acha_que_sobra_um),
            ("e-guarda-o-maior-par", e_guarda_o_maior_par),
        ]),
        &[&format!("1, 2, 3, ..., {ATE_B}")],
    );
    for (item, r) in [("a", a), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    let item_b = itens(&q).iter().find(|i| i.id == "b").expect("item b");
    assert!(
        item_b.resposta.is_none(),
        "o item (b) é uma prova, sem resposta final"
    );

    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[
            format!(
                "{} = {soma_a}",
                unidos(&(1..=ATE_A).collect::<Vec<_>>(), " + ")
            ),
            format!("De {ATE_A} números para 1 número são {jogadas_a} jogadas"),
            format!("{soma_a} + {jogadas_a} = {a}"),
        ],
    );
    let pares_b: Vec<i64> = (1..=i64::from(ATE_B)).filter(|n| n % 2 == 0).collect();
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[format!(
            "começa com {} pares ({})",
            pares_b.len(),
            lista(&pares_b, "e")
        )],
    );
    let mut contas_c = vec![
        format!("{soma_b} + {jogadas_b} = {total_do_fim}"),
        format!("{total_do_fim} − {menor_par} = {c}"),
        format!("De {ATE_B} números para 2 números são {jogadas_b} jogadas"),
    ];
    for (x, y, escreve) in &passos {
        contas_c.push(format!("{x} e {y} (escreve {escreve})"));
    }
    confere_solucao_do_item(ID, 5, "c", &contas_c);

    confere_criterios_da_questao(
        ID,
        5,
        &[
            ("a-resposta", R, 4, None),
            ("a-soma", J, 6, Some("e-esquece-o-mais-um")),
        ],
        &[
            ("b-pares", J, 12, Some("e-so-um-exemplo")),
            ("b-impares", J, 8, None),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-sobra", J, 8, Some("e-acha-que-sobra-um")),
            ("c-conta", J, 7, Some("e-guarda-o-maior-par")),
        ],
    );
}
