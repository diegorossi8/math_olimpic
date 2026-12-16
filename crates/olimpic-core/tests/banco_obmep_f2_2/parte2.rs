//! Questões 4 a 6: a escada de dominós (áreas e coloração), as fichas na fila (paridade) e o robô das letras
//! (contagem de caminhos).

use std::collections::{BTreeSet, HashMap};

use crate::comum::aulas::{Fr, erros_com_valor, inteiro, lista, permutacoes, unidos, virgulas};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, itens,
};
use crate::comum::figuras::{Pos, casas_cheias, figura_da, grade};
use crate::comum::poligonos::area_do_poligono;
use crate::{ID, celulas, questao};

// ---------------------------------------------------------------------------------------------------------------
// q4: a escada de dominós
// ---------------------------------------------------------------------------------------------------------------

/// O menor número de peças (quadradinhos e dominós) que cobrem exatamente as casas livres (bits de `livres`). A 1ª casa
/// livre, na ordem de leitura, fica sozinha ou forma dominó com a casa da direita ou com a de baixo (a da esquerda e a
/// de cima já foram cobertas). `memo` guarda cada conjunto de casas livres visto.
fn menos_pecas(
    livres: u32,
    direita: &[Option<usize>],
    abaixo: &[Option<usize>],
    memo: &mut HashMap<u32, u32>,
) -> u32 {
    if livres == 0 {
        return 0;
    }
    if let Some(&pecas) = memo.get(&livres) {
        return pecas;
    }
    let primeira = livres.trailing_zeros() as usize;
    let sem_ela = livres & !(1 << primeira);
    let mut melhor = 1 + menos_pecas(sem_ela, direita, abaixo, memo);
    for vizinha in [direita[primeira], abaixo[primeira]].into_iter().flatten() {
        if sem_ela >> vizinha & 1 == 1 {
            let sem_as_duas = sem_ela & !(1 << vizinha);
            melhor = melhor.min(1 + menos_pecas(sem_as_duas, direita, abaixo, memo));
        }
    }
    memo.insert(livres, melhor);
    melhor
}

#[test]
fn q4_escada_de_dominos() {
    const LADO: i32 = 8;
    let q = questao(4);

    // A figura do JSON: 8 linhas, a linha i com i quadradinhos inteiros (#) e uma metade (\), em até 40 colunas.
    let figura = figura_da(&q);
    let linhas: Vec<&str> = figura.lines().collect();
    assert_eq!(linhas.len(), LADO as usize);
    assert!(linhas.iter().all(|l| l.chars().count() <= 40));
    for (i, linha) in linhas.iter().enumerate() {
        assert_eq!(*linha, format!("{}\\", "#".repeat(i)));
    }
    let escada: BTreeSet<Pos> = casas_cheias(&linhas);
    let metades = grade(figura)
        .iter()
        .flatten()
        .filter(|&&c| c == '\\')
        .count() as i32;

    // (a) Cenário: os 64 quadradinhos do quadrado de lado 8 (o triângulo tem o canto reto embaixo, à esquerda). A
    // diagonal passa pelos quadradinhos da linha i, coluna i: os da esquerda dela ficam inteiros dentro do triângulo, o
    // da diagonal fica pela metade e os da direita ficam fora.
    let (mut inteiros, mut meios, mut fora) = (0, 0, 0);
    let mut inteiras: BTreeSet<Pos> = BTreeSet::new();
    for i in 0..LADO {
        for j in 0..LADO {
            if j < i {
                inteiros += 1;
                inteiras.insert((i, j));
            } else if j == i {
                meios += 1;
            } else {
                fora += 1;
            }
        }
    }
    assert_eq!(inteiros + meios + fora, LADO * LADO);
    assert_eq!((inteiras.len() as i32, meios), (inteiros, metades));
    assert_eq!(
        inteiras, escada,
        "a figura é a escada de quadradinhos inteiros"
    );
    let area = Fr::de(i64::from(inteiros)) + Fr::novo(i64::from(meios), 2);
    let a = area.inteiro();
    // Segundo caminho: metade do quadrado de lado 8, e a área do polígono pelo cadarço e pela contagem de pontos.
    let l = i64::from(LADO);
    assert_eq!(a, l * l / 2);
    assert_eq!(area_do_poligono(&[(0, 0), (l, 0), (0, l)]), a);
    // Erros: só os inteiros, cada metade como um inteiro e o quadrado inteiro.
    let e_so_os_inteiros = i64::from(inteiros);
    let e_meio_como_inteiro = i64::from(inteiros + meios);
    let e_area_do_quadrado = l * l;

    // (b) As cores de um tabuleiro de xadrez: vizinhos têm cores diferentes, então todo dominó (duas casas vizinhas)
    // cobre uma casa de cada cor.
    let cor = |p: &Pos| (p.0 + p.1) % 2;
    let de_uma_cor = escada.iter().filter(|&&p| cor(&p) == 0).count();
    let da_outra = escada.iter().filter(|&&p| cor(&p) == 1).count();
    let (mais, menos) = (de_uma_cor.max(da_outra), de_uma_cor.min(da_outra));
    assert_eq!((mais, menos), (16, 12));
    assert!(
        escada.len().is_multiple_of(2),
        "o número de quadradinhos é par"
    );
    for &(r, c) in &escada {
        for vizinha in [(r, c + 1), (r + 1, c)] {
            if escada.contains(&vizinha) {
                assert_ne!(cor(&(r, c)), cor(&vizinha), "vizinhos têm cores diferentes");
            }
        }
    }

    // (c) Menor número de peças por busca exaustiva: 28 casas, 256 conjuntos de casas livres visitados.
    let casas: Vec<Pos> = escada.iter().copied().collect();
    let indice = |p: Pos| casas.iter().position(|&x| x == p);
    let direita: Vec<Option<usize>> = casas.iter().map(|&(r, c)| indice((r, c + 1))).collect();
    let abaixo: Vec<Option<usize>> = casas.iter().map(|&(r, c)| indice((r + 1, c))).collect();
    let mut memo = HashMap::new();
    let todas = (1_u32 << casas.len()) - 1;
    let menor = menos_pecas(todas, &direita, &abaixo, &mut memo);
    assert_eq!(memo.len(), 256);
    let c = i64::from(menor);
    let dominos = (casas.len() as u32 - menor) as i64;
    // Segundo caminho: a cor que aparece menos limita os dominós, e uma arrumação com esse número existe. Em cada linha
    // da escada, dominós deitados; as linhas de comprimento ímpar deixam um quadradinho solto.
    assert_eq!(dominos, menos as i64);
    let mut pecas: Vec<Vec<Pos>> = Vec::new();
    let mut dominos_por_linha: Vec<i64> = Vec::new();
    for r in (2..LADO).rev() {
        let largura = r;
        let mut deitados = 0;
        for k in 0..largura / 2 {
            pecas.push(vec![(r, 2 * k), (r, 2 * k + 1)]);
            deitados += 1;
        }
        if largura % 2 == 1 {
            pecas.push(vec![(r, largura - 1)]);
        }
        dominos_por_linha.push(deitados);
    }
    pecas.push(vec![(1, 0)]);
    let cobertas: BTreeSet<Pos> = pecas.iter().flatten().copied().collect();
    assert_eq!(cobertas, escada);
    assert_eq!(
        pecas.iter().map(Vec::len).sum::<usize>(),
        escada.len(),
        "sem sobreposição"
    );
    assert!(pecas.iter().filter(|p| p.len() == 2).all(|p| {
        (p[0].0 == p[1].0 && p[0].1 + 1 == p[1].1) || (p[0].1 == p[1].1 && p[0].0 + 1 == p[1].0)
    }));
    let dos_dominos = pecas.iter().filter(|p| p.len() == 2).count() as i64;
    let soltos = pecas.iter().filter(|p| p.len() == 1).count() as i64;
    assert_eq!((dos_dominos, soltos, pecas.len() as i64), (dominos, 4, c));
    assert_eq!(dominos_por_linha.iter().sum::<i64>(), dos_dominos);
    // Erros: metade dos quadradinhos como número de dominós e o número de dominós no lugar do de peças.
    let e_area_par_basta = escada.len() as i64 / 2;
    let e_conta_so_dominos = dominos;

    let dois_lados = format!("dois lados de {LADO} cm");
    let escada_dita = format!(
        "uma escada de {} linhas (de cima para baixo, com {} quadradinhos)",
        LADO - 1,
        lista(&(1..i64::from(LADO)).collect::<Vec<_>>(), "e")
    );
    let metade_por_linha =
        format!("uma metade de quadradinho em cada uma das {LADO} linhas da figura");
    let dados = [
        dois_lados.as_str(),
        escada_dita.as_str(),
        metade_por_linha.as_str(),
        "cada # é um quadradinho inteiro e cada \\ é uma metade",
        "o quadradinho (1 cm por 1 cm)",
        "o dominó (dois quadradinhos lado a lado, 1 cm por 2 cm, que pode ser girado)",
        "cada quadradinho da escada fique sob exatamente uma peça",
    ];
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-so-os-inteiros", e_so_os_inteiros),
            ("e-meio-como-inteiro", e_meio_como_inteiro),
            ("e-area-do-quadrado", e_area_do_quadrado),
        ]),
        &dados,
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-area-par-basta", e_area_par_basta),
            ("e-conta-so-dominos", e_conta_so_dominos),
        ]),
        &[
            &dados[..],
            &["menor número de peças, contando dominós e quadradinhos"],
        ]
        .concat(),
    );
    for (item, r) in [("a", a), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    confere_unidade(&q, "a", "centímetros quadrados");
    // O item (b) é uma explicação: não tem resposta numérica.
    assert!(itens(&q)[1].resposta.is_none());
    // As contas da solução vêm dos dados.
    let degraus: Vec<i64> = (1..i64::from(LADO)).collect();
    confere_solucao_do_item(
        ID,
        4,
        "a",
        &[
            format!("{} = {inteiros}", unidos(&degraus, " + ")),
            format!("{meios} ÷ 2 = {}", meios / 2),
            format!("{inteiros} + {} = {a} centímetros quadrados", meios / 2),
            format!("{LADO} × {LADO} ÷ 2 = {a}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        4,
        "b",
        &[
            format!("{mais} quadradinhos de uma cor e {menos} da outra"),
            format!("ter {} quadradinhos, um número par", escada.len()),
        ],
    );
    let impares: Vec<i64> = degraus.iter().copied().filter(|n| n % 2 == 1).collect();
    let linhas_com_dominos: Vec<i64> = degraus.iter().rev().copied().filter(|n| *n > 1).collect();
    confere_solucao_do_item(
        ID,
        4,
        "c",
        &[
            format!("só há {menos} da cor que aparece menos: cabem no máximo {dominos} dominós"),
            format!(
                "cobrem {} quadradinhos e sobram ao menos {soltos}",
                2 * dominos
            ),
            format!("ao menos {dominos} + {soltos} = {c} peças"),
            format!(
                "as linhas de {} quadradinhos deixam um quadradinho solto",
                lista(&impares, "e")
            ),
            format!(
                "As linhas de {} quadradinhos têm {} = {dos_dominos} dominós, e há {soltos} quadradinhos soltos",
                lista(&linhas_com_dominos, "e"),
                unidos(&dominos_por_linha, " + ")
            ),
            format!("{dos_dominos} + {soltos} = {c} peças"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        4,
        &[
            ("a-resposta", R, 2, None),
            ("a-decompoe", J, 4, Some("e-so-os-inteiros")),
        ],
        &[
            ("b-cores", J, 4, None),
            ("b-domino", J, 3, Some("e-area-par-basta")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-limite", J, 3, Some("e-area-par-basta")),
            ("c-exemplo", J, 2, Some("e-conta-so-dominos")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q5: as fichas na fila
// ---------------------------------------------------------------------------------------------------------------

const CASAS: usize = 7;

/// Quantas fichas há em cada casa da fila, da casa 1 à casa 7.
type Estado = [u8; CASAS];

/// Todos os estados a que um lance leva: duas fichas diferentes (podem estar na mesma casa), cada uma para uma casa
/// vizinha, cada uma para o lado que quiser, sem sair da fila.
fn lances(s: &Estado) -> BTreeSet<Estado> {
    let fichas: Vec<usize> = s
        .iter()
        .enumerate()
        .flat_map(|(casa, &n)| std::iter::repeat_n(casa, usize::from(n)))
        .collect();
    let mut novos = BTreeSet::new();
    for i in 0..fichas.len() {
        for j in i + 1..fichas.len() {
            for da in [-1_i32, 1] {
                for db in [-1_i32, 1] {
                    let (na, nb) = (fichas[i] as i32 + da, fichas[j] as i32 + db);
                    let cabe = |n: i32| (0..CASAS as i32).contains(&n);
                    if cabe(na) && cabe(nb) {
                        let mut t = *s;
                        t[fichas[i]] -= 1;
                        t[fichas[j]] -= 1;
                        t[na as usize] += 1;
                        t[nb as usize] += 1;
                        novos.insert(t);
                    }
                }
            }
        }
    }
    novos
}

/// As fichas nas casas ímpares (números 1, 3, 5 e 7: índices 0, 2, 4 e 6).
fn nas_impares(s: &Estado) -> u8 {
    s.iter().step_by(2).sum()
}

/// Toda maneira de pôr `fichas` fichas em `casas` casas (quantas em cada uma).
fn distribuicoes(casas: usize, fichas: u8) -> Vec<Vec<u8>> {
    if casas == 1 {
        return vec![vec![fichas]];
    }
    (0..=fichas)
        .flat_map(|aqui| {
            distribuicoes(casas - 1, fichas - aqui)
                .into_iter()
                .map(move |mut resto| {
                    resto.insert(0, aqui);
                    resto
                })
        })
        .collect()
}

/// Um lance de Luna: duas fichas, cada uma com o seu sentido (+1 para a direita, −1 para a esquerda). A ficha é dada
/// pela casa em que ela começa (1 a 7).
type Lance = ((usize, i32), (usize, i32));

/// Joga os lances a partir de uma ficha em cada casa e devolve a casa de cada ficha (a da ficha que começou na casa
/// `k` está no índice `k − 1`). Confere a regra: duas fichas diferentes, cada uma com uma casa vizinha na fila.
fn joga(lances: &[Lance]) -> [i32; CASAS] {
    let mut casa: [i32; CASAS] = std::array::from_fn(|k| k as i32 + 1);
    for &((f1, d1), (f2, d2)) in lances {
        assert_ne!(f1, f2, "as duas fichas do lance são diferentes");
        for (f, d) in [(f1, d1), (f2, d2)] {
            assert!(d == 1 || d == -1);
            casa[f - 1] += d;
            assert!(
                (1..=CASAS as i32).contains(&casa[f - 1]),
                "ficha fora da fila"
            );
        }
    }
    casa
}

#[test]
fn q5_fichas_na_fila() {
    const DESTINO_DE_A: usize = 2;
    let q = questao(5);

    // A figura do JSON: 7 fichas (o) sobre 7 casas numeradas, três colunas por casa.
    let figura = grade(figura_da(&q));
    assert_eq!(figura.len(), 2);
    for k in 0..CASAS {
        assert_eq!(figura[0][3 * k + 1], 'o');
        let rotulo: String = figura[1][3 * k..3 * k + 3].iter().collect();
        assert_eq!(rotulo, format!("[{}]", k + 1));
    }
    assert_eq!(figura[0].iter().filter(|&&c| c == 'o').count(), CASAS);

    // Cenário: busca em largura a partir de uma ficha em cada casa, entre as 1716 maneiras de pôr 7 fichas em 7 casas.
    let inicio: Estado = [1; CASAS];
    let todas: Vec<Estado> = distribuicoes(CASAS, CASAS as u8)
        .into_iter()
        .map(|v| v.try_into().expect("sete casas"))
        .collect();
    assert_eq!(todas.len(), 1716);
    let mut distancia: HashMap<Estado, u32> = HashMap::from([(inicio, 0)]);
    let mut fila = std::collections::VecDeque::from([inicio]);
    while let Some(s) = fila.pop_front() {
        for t in lances(&s) {
            // Cada lance muda a quantidade nas casas ímpares em 2 para menos, 0 ou 2 para mais.
            assert!(nas_impares(&s).abs_diff(nas_impares(&t)).is_multiple_of(2));
            assert!(nas_impares(&s).abs_diff(nas_impares(&t)) <= 2);
            if !distancia.contains_key(&t) {
                distancia.insert(t, distancia[&s] + 1);
                fila.push_back(t);
            }
        }
    }
    // Alcança exatamente as 848 distribuições com quantidade par nas casas ímpares.
    let pares: BTreeSet<Estado> = todas
        .iter()
        .copied()
        .filter(|s| nas_impares(s).is_multiple_of(2))
        .collect();
    assert_eq!(distancia.len(), 848);
    assert_eq!(distancia.keys().copied().collect::<BTreeSet<_>>(), pares);

    // (a) Menor número de lances para as 7 fichas na casa 2. Segundo caminho: as fichas andam 16 casas ao todo e cada
    // lance anda 2; os 8 lances do exemplo juntam tudo.
    let juntas_em = |casa: usize| -> Estado {
        let mut s = [0; CASAS];
        s[casa - 1] = CASAS as u8;
        s
    };
    let a = i64::from(distancia[&juntas_em(DESTINO_DE_A)]);
    let distancias: Vec<i64> = (1..=CASAS as i64)
        .map(|k| (k - DESTINO_DE_A as i64).abs())
        .collect();
    let total_a_andar: i64 = distancias.iter().sum();
    assert_eq!((total_a_andar, total_a_andar / 2), (16, a));
    let grupos_de_a = [1_usize, 4, 1, 2];
    let mut lances_a: Vec<Lance> = vec![((1, 1), (3, -1))];
    lances_a.extend([((7, -1), (6, -1))].repeat(grupos_de_a[1]));
    lances_a.push(((7, -1), (5, -1)));
    lances_a.extend([((5, -1), (4, -1))].repeat(grupos_de_a[3]));
    assert_eq!(lances_a.len(), grupos_de_a.iter().sum::<usize>());
    assert_eq!(lances_a.len() as i64, a);
    assert_eq!(joga(&lances_a), [DESTINO_DE_A as i32; CASAS]);
    // Erros: o total a andar como número de lances e só a ficha que mais anda.
    let e_um_passo_por_lance = total_a_andar;
    let e_so_a_mais_longe = *distancias.iter().max().expect("distâncias");

    // (b) O maior número de fichas em casas ímpares entre os estados alcançados. Segundo caminho: a quantidade
    // começa em 4 e muda de 2 em 2, então é par (não chega a 7); um lance que tira duas fichas das casas pares dá 6.
    let b = i64::from(distancia.keys().map(nas_impares).max().expect("estados"));
    let comeco = nas_impares(&inicio);
    assert_eq!(comeco, 4);
    let lance_de_b: Vec<Lance> = vec![((2, 1), (4, 1))];
    let depois = joga(&lance_de_b);
    assert_eq!(depois.iter().filter(|&&c| c % 2 == 1).count() as i64, b);
    assert!(b < CASAS as i64 && b % 2 == 0);
    let e_todas = CASAS as i64;
    let e_nao_muda = i64::from(comeco);

    // (c) As casas em que as 7 fichas se juntam entre os estados alcançados. Segundo caminho: as casas pares (2, 4 e 6),
    // com lances explícitos para a casa 4 e a casa 6 (a casa 6 é a casa 2 espelhada).
    let casas_de_c: Vec<i64> = (1..=CASAS)
        .filter(|&k| distancia.contains_key(&juntas_em(k)))
        .map(|k| k as i64)
        .collect();
    let c = casas_de_c.len() as i64;
    assert_eq!(casas_de_c, [2, 4, 6]);
    let pares_da_fila: Vec<i64> = (1..=CASAS as i64).filter(|k| k % 2 == 0).collect();
    assert_eq!(casas_de_c, pares_da_fila);
    let espelho: Vec<Lance> = lances_a
        .iter()
        .map(|&((f1, d1), (f2, d2))| ((CASAS + 1 - f1, -d1), (CASAS + 1 - f2, -d2)))
        .collect();
    assert_eq!(joga(&espelho), [6; CASAS]);
    let grupos_de_4 = [3_usize, 2, 1];
    let mut lances_4: Vec<Lance> = [((1, 1), (7, -1))].repeat(grupos_de_4[0]);
    lances_4.extend([((2, 1), (6, -1))].repeat(grupos_de_4[1]));
    lances_4.extend([((3, 1), (5, -1))].repeat(grupos_de_4[2]));
    assert_eq!(joga(&lances_4), [4; CASAS]);
    assert_eq!(
        lances_4.len() as u32,
        distancia[&juntas_em(4)],
        "6 lances é o mínimo para a casa 4"
    );
    // Erros: qualquer casa da fila e as casas ímpares no lugar das pares.
    let e_qualquer_casa = CASAS as i64;
    let e_troca_par_impar = (1..=CASAS as i64).filter(|k| k % 2 == 1).count() as i64;

    let fila_dita = format!(
        "uma fila de {CASAS} casas, numeradas de 1 a {CASAS} da esquerda para a direita, com uma ficha em cada casa"
    );
    let dados = [
        fila_dita.as_str(),
        "duas fichas diferentes (elas podem estar na mesma casa)",
        "Casa vizinha é a do lado, com número 1 a mais ou 1 a menos",
        "Juntar as fichas é deixar as 7 fichas na mesma casa",
    ];
    let item_a = format!("juntar as {CASAS} fichas na casa {DESTINO_DE_A}");
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-um-passo-por-lance", e_um_passo_por_lance),
            ("e-so-a-mais-longe", e_so_a_mais_longe),
        ]),
        &[&dados[..], &[item_a.as_str()]].concat(),
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-todas", e_todas), ("e-nao-muda", e_nao_muda)]),
        &[&dados[..], &["casas de número ímpar"]].concat(),
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-qualquer-casa", e_qualquer_casa),
            ("e-troca-par-impar", e_troca_par_impar),
        ]),
        &[&dados[..], &["Em quantas casas da fila"]].concat(),
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    let (g1, g2, g3, g4) = (
        grupos_de_a[0],
        grupos_de_a[1],
        grupos_de_a[2],
        grupos_de_a[3],
    );
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[
            format!("{} = {total_a_andar} casas", unidos(&distancias, " + ")),
            format!("{total_a_andar} ÷ 2 = {a} lances"),
            format!("no lance {g1}, as fichas das casas 1 e 3 vão para a casa {DESTINO_DE_A}"),
            format!(
                "nos lances {} a {}, as fichas das casas 6 e 7",
                g1 + 1,
                g1 + g2
            ),
            format!(
                "no lance {}, a ficha que está na casa 3 vai para a 2 e a da casa 5 vai para a 4",
                g1 + g2 + g3
            ),
            format!("nos lances {} e {}", g1 + g2 + g3 + 1, g1 + g2 + g3 + g4),
            format!("Mínimo: {a} lances"),
        ],
    );
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[
            format!("Começam {comeco} fichas em casas ímpares (casas 1, 3, 5 e 7)"),
            format!(
                "a ficha da casa 2 vai para a {} e a da casa 4 vai para a {}",
                depois[1], depois[3]
            ),
            format!("O maior número é {b}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        5,
        "c",
        &[
            format!("a casa {} em {} lances", 4, lances_4.len()),
            format!(
                "{} lances com as fichas das casas 1 e 7 andando uma para a outra, {} com as das casas 2 e 6 e {} com as das casas 3 e 5",
                grupos_de_4[0], grupos_de_4[1], grupos_de_4[2]
            ),
            format!("Dá para juntar em {c} casas: {}", lista(&casas_de_c, "e")),
        ],
    );

    confere_criterios_da_questao(
        ID,
        5,
        &[
            ("a-resposta", R, 2, None),
            ("a-limite", J, 2, Some("e-um-passo-por-lance")),
            ("a-exemplo", J, 2, None),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-invariante", J, 3, Some("e-todas")),
            ("b-exemplo", J, 2, Some("e-nao-muda")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-impar", J, 3, Some("e-qualquer-casa")),
            ("c-par", J, 2, Some("e-troca-par-impar")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q6: o robô das letras
// ---------------------------------------------------------------------------------------------------------------

const LINHAS: i32 = 4;
const COLUNAS: i32 = 4;
const LETRAS_DO_CICLO: [&str; 3] = ["A", "B", "C"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Passo {
    Direita,
    Baixo,
    Diagonal,
}

impl Passo {
    const TODOS: [Passo; 3] = [Passo::Direita, Passo::Baixo, Passo::Diagonal];

    /// A mudança de (linha, coluna): a diagonal é uma linha acima e uma coluna à esquerda.
    fn delta(self) -> (i32, i32) {
        match self {
            Passo::Direita => (0, 1),
            Passo::Baixo => (1, 0),
            Passo::Diagonal => (-1, -1),
        }
    }

    fn nome(self) -> &'static str {
        match self {
            Passo::Direita => "direita",
            Passo::Baixo => "baixo",
            Passo::Diagonal => "diagonal",
        }
    }
}

fn nomes(passos: &[Passo]) -> String {
    virgulas(&passos.iter().map(|p| p.nome()).collect::<Vec<_>>())
}

/// A casa a que o passo leva, ou `None` se o robô sairia do tabuleiro.
fn anda(p: Pos, passo: Passo) -> Option<Pos> {
    let (dl, dc) = passo.delta();
    let (l, c) = (p.0 + dl, p.1 + dc);
    ((0..LINHAS).contains(&l) && (0..COLUNAS).contains(&c)).then_some((l, c))
}

/// Cumpre a sequência de passos a partir de `inicio`; `None` se algum passo sai do tabuleiro.
fn percorre(inicio: Pos, passos: &[Passo]) -> Option<Pos> {
    passos.iter().try_fold(inicio, |p, &s| anda(p, s))
}

/// As 3ⁿ sequências de `n` passos e, dentre elas, os caminhos que cabem no tabuleiro, cada um com a casa de chegada.
fn caminhos(inicio: Pos, n: usize) -> (usize, Vec<(Vec<Passo>, Pos)>) {
    let total = 3_usize.pow(n as u32);
    let mut dentro = Vec::new();
    for k in 0..total {
        let sequencia: Vec<Passo> = (0..n)
            .map(|i| Passo::TODOS[k / 3_usize.pow(i as u32) % 3])
            .collect();
        if let Some(fim) = percorre(inicio, &sequencia) {
            dentro.push((sequencia, fim));
        }
    }
    (total, dentro)
}

/// Quantos passeios passam por todas as casas, uma vez cada, a partir de `p` (`visitadas` é um bit por casa); `nos` conta
/// os passeios parciais examinados.
fn passeios_completos(p: Pos, visitadas: u32, nos: &mut usize) -> usize {
    *nos += 1;
    if visitadas.count_ones() as i32 == LINHAS * COLUNAS {
        return 1;
    }
    Passo::TODOS
        .iter()
        .filter_map(|&s| anda(p, s))
        .filter(|&(l, c)| visitadas >> (l * COLUNAS + c) & 1 == 0)
        .map(|(l, c)| passeios_completos((l, c), visitadas | 1 << (l * COLUNAS + c), nos))
        .sum()
}

#[test]
fn q6_robo_das_letras() {
    const CANTO_DE_CIMA_A_ESQUERDA: Pos = (0, 0);
    const CANTO_DE_CIMA_A_DIREITA: Pos = (0, COLUNAS - 1);
    const CANTO_DE_BAIXO_A_ESQUERDA: Pos = (LINHAS - 1, 0);
    const PASSOS_DE_A: usize = 3;
    const PASSOS_DE_C: usize = 6;
    use Passo::{Baixo, Diagonal, Direita};
    let q = questao(6);

    // O tabuleiro lido da figura do JSON: a letra da casa (linha, coluna) é a de índice (linha + coluna) mod 3 no ciclo
    // A, B, C. Por isso cada passo (direita, baixo ou diagonal) leva à letra seguinte do ciclo.
    let tabuleiro = celulas(figura_da(&q));
    assert_eq!(tabuleiro.len() as i32, LINHAS);
    for (l, linha) in tabuleiro.iter().enumerate() {
        assert_eq!(linha.len() as i32, COLUNAS);
        for (c, letra) in linha.iter().enumerate() {
            assert_eq!(*letra, LETRAS_DO_CICLO[(l + c) % 3], "casa ({l}, {c})");
        }
    }
    let letra = |p: Pos| tabuleiro[p.0 as usize][p.1 as usize];
    let casas: Vec<Pos> = (0..LINHAS)
        .flat_map(|l| (0..COLUNAS).map(move |c| (l, c)))
        .collect();
    for &p in &casas {
        for s in Passo::TODOS {
            if let Some(depois) = anda(p, s) {
                let i = LETRAS_DO_CICLO
                    .iter()
                    .position(|x| *x == letra(p))
                    .expect("letra");
                assert_eq!(letra(depois), LETRAS_DO_CICLO[(i + 1) % 3], "{p:?} {s:?}");
            }
        }
    }
    let quantas = |l: &str| casas.iter().filter(|&&p| letra(p) == l).count();
    let do_tabuleiro = [quantas("A"), quantas("B"), quantas("C")];
    assert_eq!(do_tabuleiro, [6, 5, 5]);

    // (a) Os 3³ = 27 jeitos de dar 3 passos, dos quais 10 cabem no tabuleiro, e os que voltam ao canto. Segundo caminho:
    // para somar zero é preciso um passo de cada tipo, que são 3! = 6 ordens; só 2 cabem.
    let (total_a, dentro_a) = caminhos(CANTO_DE_CIMA_A_ESQUERDA, PASSOS_DE_A);
    assert_eq!((total_a, dentro_a.len()), (27, 10));
    let voltam: Vec<&Vec<Passo>> = dentro_a
        .iter()
        .filter(|(_, fim)| *fim == CANTO_DE_CIMA_A_ESQUERDA)
        .map(|(s, _)| s)
        .collect();
    let a = voltam.len() as i64;
    let um_de_cada = permutacoes(&Passo::TODOS);
    let somam_zero = |s: &Vec<Passo>| {
        s.iter()
            .map(|p| p.delta())
            .fold((0, 0), |t, d| (t.0 + d.0, t.1 + d.1))
            == (0, 0)
    };
    let sem_olhar_a_borda: Vec<Vec<Passo>> = (0..total_a)
        .map(|k| {
            (0..PASSOS_DE_A)
                .map(|i| Passo::TODOS[k / 3_usize.pow(i as u32) % 3])
                .collect::<Vec<Passo>>()
        })
        .filter(somam_zero)
        .collect();
    assert_eq!(sem_olhar_a_borda.len(), um_de_cada.len());
    assert!(um_de_cada.iter().all(|s| sem_olhar_a_borda.contains(s)));
    assert!(voltam.iter().all(|s| um_de_cada.contains(s)));
    assert_eq!(voltam.len(), 2);
    assert!(voltam.contains(&&vec![Direita, Baixo, Diagonal]));
    assert!(voltam.contains(&&vec![Baixo, Direita, Diagonal]));
    let e_esquece_a_borda = um_de_cada.len() as i64;

    // (b) Busca em profundidade dos passeios por todas as casas, a partir de cada casa B: examina 1095 passeios parciais
    // e nenhum chega às 16 casas. Segundo caminho: a letra de um passeio de 16 casas a partir de B é B, C, A, B... e pede
    // 6 B, 5 C e 5 A.
    let mut nos = 0;
    for &p in casas.iter().filter(|&&p| letra(p) == "B") {
        let achados = passeios_completos(p, 1 << (p.0 * COLUNAS + p.1), &mut nos);
        assert_eq!(achados, 0, "passeio completo a partir de {p:?}");
    }
    assert_eq!(nos, 1095);
    let letras_do_passeio: Vec<&str> = (0..casas.len())
        .map(|k| LETRAS_DO_CICLO[(1 + k) % 3])
        .collect();
    let do_passeio = [
        letras_do_passeio.iter().filter(|l| **l == "A").count(),
        letras_do_passeio.iter().filter(|l| **l == "B").count(),
        letras_do_passeio.iter().filter(|l| **l == "C").count(),
    ];
    assert_eq!(do_passeio, [5, 6, 5]);
    assert_ne!(do_passeio, do_tabuleiro);

    // (c) Os 3⁶ = 729 jeitos de dar 6 passos, dos quais 43 cabem no tabuleiro, e as casas de chegada.
    let (total_c, dentro_c) = caminhos(CANTO_DE_CIMA_A_DIREITA, PASSOS_DE_C);
    assert_eq!((total_c, dentro_c.len()), (729, 43));
    let chegadas: BTreeSet<Pos> = dentro_c.iter().map(|(_, fim)| *fim).collect();
    let c = chegadas.len() as i64;
    assert!(chegadas.iter().all(|&p| letra(p) == "A"));
    let casas_a: Vec<Pos> = casas.iter().copied().filter(|&p| letra(p) == "A").collect();
    let longe: Vec<Pos> = casas_a
        .iter()
        .copied()
        .filter(|p| !chegadas.contains(p))
        .collect();
    assert_eq!(longe, [CANTO_DE_BAIXO_A_ESQUERDA]);
    // Segundo caminho: x passos para a direita, y para baixo e z diagonais, com x + y + z = 6 e a mudança de linha e de
    // coluna da casa de chegada; sem olhar a borda, só a casa de baixo à esquerda precisa de mais de 6 passos.
    let passos_para = |fim: Pos| -> Option<(i32, i32, i32)> {
        let (dl, dc) = (
            fim.0 - CANTO_DE_CIMA_A_DIREITA.0,
            fim.1 - CANTO_DE_CIMA_A_DIREITA.1,
        );
        let z = (PASSOS_DE_C as i32 - dl - dc) / 3;
        let (x, y) = (dc + z, dl + z);
        let divide = (PASSOS_DE_C as i32 - dl - dc) % 3 == 0;
        (divide && x >= 0 && y >= 0 && z >= 0 && x + y + z == PASSOS_DE_C as i32)
            .then_some((x, y, z))
    };
    let por_conta: BTreeSet<Pos> = casas_a
        .iter()
        .copied()
        .filter(|&p| passos_para(p).is_some())
        .collect();
    assert_eq!(por_conta, chegadas);
    let (z_longe, passos_longe) = {
        let (dl, dc) = (
            CANTO_DE_BAIXO_A_ESQUERDA.0 - CANTO_DE_CIMA_A_DIREITA.0,
            CANTO_DE_BAIXO_A_ESQUERDA.1 - CANTO_DE_CIMA_A_DIREITA.1,
        );
        let z = -dc;
        let y = dl + z;
        (z, z + y)
    };
    assert_eq!((z_longe, passos_longe), (3, 9));
    // Um caminho de exemplo para cada casa alcançada, conferido contra o tabuleiro.
    let exemplos: [([Passo; PASSOS_DE_C], Pos); 5] = [
        ([Baixo, Baixo, Baixo, Diagonal, Diagonal, Diagonal], (0, 0)),
        ([Baixo, Baixo, Diagonal, Diagonal, Direita, Direita], (0, 3)),
        ([Baixo, Baixo, Baixo, Diagonal, Diagonal, Direita], (1, 2)),
        ([Baixo, Baixo, Baixo, Diagonal, Baixo, Diagonal], (2, 1)),
        ([Baixo, Baixo, Baixo, Diagonal, Baixo, Direita], (3, 3)),
    ];
    for (passos, fim) in &exemplos {
        assert_eq!(percorre(CANTO_DE_CIMA_A_DIREITA, passos), Some(*fim));
    }
    assert_eq!(
        exemplos.iter().map(|e| e.1).collect::<BTreeSet<_>>(),
        chegadas
    );
    let e_todas_da_letra = casas_a.len() as i64;

    let linhas_ditas: Vec<String> = tabuleiro.iter().map(|l| virgulas(l)).collect();
    let dados = [
        format!("num tabuleiro de {LINHAS} linhas e {COLUNAS} colunas"),
        format!("a primeira linha é {}", linhas_ditas[0]),
        format!("a segunda é {}", linhas_ditas[1]),
        format!("a terceira é {}", linhas_ditas[2]),
        format!("e a quarta é {}", linhas_ditas[3]),
        "para a casa vizinha da direita, para a casa de baixo ou para a casa que fica uma linha acima e uma coluna à esquerda (a diagonal), e nunca sai do tabuleiro".to_string(),
        format!("Um passeio completo pisa nas {} casas e não pisa duas vezes em nenhuma; a casa de saída conta como pisada", casas.len()),
    ];
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    let tres_passos = format!("caminhos de {PASSOS_DE_A} passos");
    let seis_passos = format!("o robô dá {PASSOS_DE_C} passos");
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-esquece-a-borda", e_esquece_a_borda)]),
        &[dados.as_slice(), &[tres_passos.as_str()]].concat(),
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[("e-todas-da-letra", e_todas_da_letra)]),
        &[dados.as_slice(), &[seis_passos.as_str()]].concat(),
    );
    for (item, r) in [("a", a), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // O item (b) é uma explicação: não tem resposta numérica.
    assert!(itens(&q)[1].resposta.is_none());
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        6,
        "a",
        &[
            format!("3 × 2 × 1 = {e_esquece_a_borda} ordens"),
            format!(
                "{} e {}",
                nomes(&[Direita, Baixo, Diagonal]),
                nomes(&[Baixo, Direita, Diagonal])
            ),
            format!("São {a} caminhos"),
        ],
    );
    confere_solucao_do_item(
        ID,
        6,
        "b",
        &[
            format!("até a {}ª casa", casas.len()),
            format!(
                "{} casas B, {} casas C e {} casas A",
                do_passeio[1], do_passeio[2], do_passeio[0]
            ),
            format!(
                "o tabuleiro tem {} casas B, {} casas C e {} casas A",
                do_tabuleiro[1], do_tabuleiro[2], do_tabuleiro[0]
            ),
        ],
    );
    confere_solucao_do_item(
        ID,
        6,
        "c",
        &[
            format!("só as {} casas A podem ser o fim", casas_a.len()),
            format!("pede ao menos {z_longe} diagonais"),
            format!("ao menos {passos_longe} passos ao todo"),
            format!("{} chega à casa de baixo à direita", nomes(&exemplos[4].0)),
            format!("{} chega à casa de cima à esquerda", nomes(&exemplos[0].0)),
            format!("O robô pode parar em {c} casas"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        6,
        &[
            ("a-resposta", R, 2, None),
            ("a-um-de-cada", J, 2, None),
            ("a-borda", J, 2, Some("e-esquece-a-borda")),
        ],
        &[
            ("b-letras", J, 4, Some("e-ignora-o-ciclo")),
            ("b-contagem", J, 3, Some("e-so-conta-casas")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-letra", J, 3, Some("e-ignora-o-ciclo")),
            ("c-longe", J, 2, Some("e-todas-da-letra")),
        ],
    );
}
