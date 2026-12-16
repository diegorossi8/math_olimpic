//! Questões 4 e 5: as fichas na régua (máximos e contagem de ordens) e os números amarrados por uma chave (algarismos).

use std::collections::BTreeMap;

use crate::comum::aulas::{
    Fr, combinacoes, erros_com_valor, inteiro, juntar, lista, numeros_do_texto, permutacoes, unidos,
};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, mesmo_valor,
};
use crate::{ID, questao};

// ---------------------------------------------------------------------------------------------------------------
// q4: as fichas na régua
// ---------------------------------------------------------------------------------------------------------------

const CASAS: usize = 7;

/// O bloco da ficha posta em cada jogada, como (primeira casa, última casa): a ficha e as fichas em casas seguidas a
/// ela, para os dois lados, até uma casa vazia ou a ponta da régua.
fn blocos_da_ordem(ordem: &[usize]) -> Vec<(usize, usize)> {
    // As posições 0 e CASAS + 1 ficam sempre vazias e param a busca nas pontas.
    let mut ocupada = [false; CASAS + 2];
    let mut blocos = Vec::new();
    for &c in ordem {
        assert!(
            (1..=CASAS).contains(&c) && !ocupada[c],
            "casa {c} inválida ou ocupada"
        );
        ocupada[c] = true;
        let (mut esquerda, mut direita) = (c, c);
        while ocupada[esquerda - 1] {
            esquerda -= 1;
        }
        while ocupada[direita + 1] {
            direita += 1;
        }
        blocos.push((esquerda, direita));
    }
    blocos
}

/// Os pontos de cada jogada: o número de fichas do bloco.
fn pontos_da_ordem(ordem: &[usize]) -> Vec<usize> {
    blocos_da_ordem(ordem)
        .iter()
        .map(|&(e, d)| d - e + 1)
        .collect()
}

/// Segundo caminho para os pontos: depois de cada jogada, agrupa as casas postas em grupos de casas seguidas e conta o
/// grupo da casa posta.
fn pontos_pelos_grupos(ordem: &[usize]) -> Vec<usize> {
    let mut postas: Vec<usize> = Vec::new();
    let mut pontos = Vec::new();
    for &c in ordem {
        postas.push(c);
        postas.sort_unstable();
        let mut grupos: Vec<Vec<usize>> = Vec::new();
        for &x in &postas {
            match grupos.last_mut() {
                Some(g) if g.last() == Some(&(x - 1)) => g.push(x),
                _ => grupos.push(vec![x]),
            }
        }
        pontos.push(grupos.iter().find(|g| g.contains(&c)).expect("grupo").len());
    }
    pontos
}

/// As fichas postas até cada jogada formam um bloco só (nenhuma casa vazia entre elas).
fn sempre_um_bloco(ordem: &[usize]) -> bool {
    (1..=ordem.len()).all(|j| {
        let postas = &ordem[..j];
        let (menor, maior) = (
            postas.iter().min().expect("casa"),
            postas.iter().max().expect("casa"),
        );
        maior - menor + 1 == j
    })
}

#[test]
fn q4_fichas_na_regua() {
    const ORDEM_A: [usize; 7] = [4, 2, 6, 3, 5, 1, 7];
    // O exemplo do enunciado: casas 5 e 6 com fichas, e uma ficha na casa 7 vale 3 pontos.
    const EXEMPLO: [usize; 3] = [5, 6, 7];
    const PONTOS_DO_EXEMPLO: usize = 3;
    let q = questao(4);

    // A figura, lida do JSON: as casas 1 a 7, em ordem.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let esperadas: Vec<i64> = (1..=CASAS as i64).collect();
    assert_eq!(numeros_do_texto(figura), esperadas);

    // Cenário: percorre as 7! = 5040 ordens possíveis de pôr as 7 fichas.
    let casas: Vec<usize> = (1..=CASAS).collect();
    let ordens = permutacoes(&casas);
    assert_eq!(ordens.len(), 5040);
    assert!(ordens.contains(&ORDEM_A.to_vec()));
    // Os dois jeitos de contar os pontos concordam em todas, e a jogada de ordem j nunca passa de j pontos (a régua
    // tem j fichas depois da j-ésima jogada).
    for o in &ordens {
        let pontos = pontos_da_ordem(o);
        assert_eq!(pontos, pontos_pelos_grupos(o), "{o:?}");
        assert!(pontos.iter().enumerate().all(|(j, &p)| p <= j + 1), "{o:?}");
    }
    assert_eq!(pontos_da_ordem(&EXEMPLO).last(), Some(&PONTOS_DO_EXEMPLO));

    // (a) A ordem do item. Segundo caminho: os grupos de casas seguidas. Erro: conta só as fichas que já estavam no
    // bloco, sem a que acabou de ser posta (cada jogada perde 1 ponto).
    let pontos_a = pontos_da_ordem(&ORDEM_A);
    assert_eq!(pontos_a, pontos_pelos_grupos(&ORDEM_A));
    let a = pontos_a.iter().sum::<usize>() as i64;
    let e_esquece_a_propria_ficha = pontos_a.iter().map(|p| p - 1).sum::<usize>() as i64;

    // (b) O maior total sobre as 5040 ordens. Segundo caminho: o limite 1 + 2 + ... + 7, que a ordem da casa 1 à 7
    // alcança. Erro: o mesmo limite sem a última parcela.
    let totais: Vec<i64> = ordens
        .iter()
        .map(|o| pontos_da_ordem(o).iter().sum::<usize>() as i64)
        .collect();
    let b = *totais.iter().max().expect("ordens");
    let limite: i64 = (1..=CASAS as i64).sum();
    assert_eq!(b, limite);
    assert_eq!(
        totais[0], limite,
        "a primeira ordem, da casa 1 à 7, chega ao limite"
    );
    let e_esquece_a_ultima_ficha: i64 = (1..CASAS as i64).sum();

    // (c) As ordens que chegam ao máximo. Em todas as fichas postas formam sempre um bloco só (o argumento do critério);
    // segundo caminho: a 1ª ficha na casa p deixa p − 1 fichas para a esquerda e o resto para a direita, em qualquer
    // ordem entre os lados, C(6, p − 1) ordens, e também 2 × ... × 2 (seis vezes).
    let maximas: Vec<&Vec<usize>> = ordens
        .iter()
        .zip(&totais)
        .filter(|&(_, &t)| t == b)
        .map(|(o, _)| o)
        .collect();
    assert!(maximas.iter().all(|o| sempre_um_bloco(o)));
    assert_eq!(
        ordens.iter().filter(|o| sempre_um_bloco(o)).count(),
        maximas.len(),
        "toda ordem com um bloco só dá o máximo"
    );
    let c = maximas.len() as i64;
    let por_primeira_casa: usize = (1..=CASAS)
        .map(|p| combinacoes(&casas[..CASAS - 1], p - 1).len())
        .sum();
    assert_eq!(por_primeira_casa as i64, c);
    let escolhas_de_tras: Vec<i64> = vec![2; CASAS - 1];
    assert_eq!(escolhas_de_tras.iter().product::<i64>(), c);
    // Erros: 2 escolhas também para a 1ª ficha; só as ordens "uma encostada na anterior", sempre para o mesmo lado.
    let e_duas_escolhas_sempre = 2_i64.pow(CASAS as u32);
    let e_so_em_ordem = maximas
        .iter()
        .filter(|o| {
            o.windows(2).all(|j| j[1] == j[0] + 1) || o.windows(2).all(|j| j[0] == j[1] + 1)
        })
        .count() as i64;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-esquece-a-propria-ficha", e_esquece_a_propria_ficha)]),
        &[
            &format!("Uma régua tem {CASAS} casas em fila, numeradas de 1 a {CASAS}"),
            &format!(
                "Caio põe {CASAS} fichas na régua, uma por vez, sempre numa casa que ainda está vazia"
            ),
            "tantos pontos quantas são as fichas do bloco dessa ficha",
            "o maior grupo de fichas em casas seguidas, sem casa vazia no meio, que inclui essa ficha",
            &format!(
                "se só as casas {} e {} têm fichas e Caio põe uma ficha na casa {}, o bloco dessa ficha tem {PONTOS_DO_EXEMPLO} fichas e Caio ganha {PONTOS_DO_EXEMPLO} pontos",
                EXEMPLO[0], EXEMPLO[1], EXEMPLO[2]
            ),
            &format!(
                "Caio põe as fichas nas casas {}, nessa ordem",
                lista(&ORDEM_A.map(|c| c as i64), "e")
            ),
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-esquece-a-ultima-ficha", e_esquece_a_ultima_ficha)]),
        &["escolhendo a ordem das casas como quiser"],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-duas-escolhas-sempre", e_duas_escolhas_sempre),
            ("e-so-em-ordem", e_so_em_ordem),
        ]),
        &["Uma ordem é a lista das casas, na sequência em que recebem as fichas"],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }

    // As contas da solução vêm dos dados: os pontos de cada jogada de (a), o limite de (b) e as escolhas de (c).
    let mut jogadas = Vec::new();
    for (&casa, &(esquerda, direita)) in ORDEM_A.iter().zip(&blocos_da_ordem(&ORDEM_A)) {
        let pontos = direita - esquerda + 1;
        jogadas.push(match pontos {
            1 => format!("Casa {casa}: 1 ponto"),
            2 | 3 => format!(
                "Casa {casa}: liga as casas {}, {pontos} pontos",
                lista(
                    &(esquerda..=direita).map(|c| c as i64).collect::<Vec<_>>(),
                    "e"
                )
            ),
            _ => format!("Casa {casa}: liga as casas {esquerda} a {direita}, {pontos} pontos"),
        });
    }
    jogadas.push(format!("Total: {} = {a}", unidos(&pontos_a, " + ")));
    confere_solucao_do_item(ID, 4, "a", &jogadas);
    confere_solucao_do_item(
        ID,
        4,
        "b",
        &[
            format!("no máximo {} = {b}", unidos(&esperadas, " + ")),
            format!("O maior total é {b}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        4,
        "c",
        &[
            format!("São {} vezes 2 escolhas", escolhas_de_tras.len()),
            format!("{} = {c} ordens", unidos(&escolhas_de_tras, " × ")),
        ],
    );

    confere_criterios_da_questao(
        ID,
        4,
        &[
            ("a-resposta", R, 4, None),
            ("a-jogadas", J, 6, Some("e-esquece-a-propria-ficha")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-limite", J, 8, Some("e-esquece-a-ultima-ficha")),
            ("b-exemplo", J, 7, None),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-um-bloco", J, 8, Some("e-so-em-ordem")),
            ("c-conta", J, 7, Some("e-duas-escolhas-sempre")),
        ],
    );
    // O critério a-jogadas lista os pontos das jogadas, na ordem.
    let criterio = &crate::comum::banco::itens(&q)[0]
        .criterio("a-jogadas")
        .expect("critério a-jogadas")
        .descricao;
    assert!(
        criterio.contains(&format!(
            "{} e {}",
            unidos(&pontos_a[..pontos_a.len() - 1], ", "),
            pontos_a[pontos_a.len() - 1]
        )),
        "{criterio}"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q5: os números amarrados por uma chave
// ---------------------------------------------------------------------------------------------------------------

/// `n` (de dois ou três algarismos) é amarrado pela chave `k`: é igual a `k` vezes a soma de "tudo menos o último
/// algarismo" e "o último algarismo". Em um número de três algarismos, "tudo menos o último" são os dois primeiros.
fn amarrado_pela_chave(n: i64, k: i64) -> bool {
    n == k * (n / 10 + n % 10)
}

#[test]
fn q5_numeros_amarrados() {
    const CHAVE_A: i64 = 9;
    const CHAVE_B: i64 = 7;
    // Os exemplos do enunciado: (número, chave que o amarra) e (número, chave que não o amarra).
    const SIM: (i64, i64) = (230, 10);
    const NAO: (i64, i64) = (371, 3);
    let q = questao(5);

    // Os exemplos do enunciado pela definição, com a conta escrita como o enunciado a escreve.
    assert!(amarrado_pela_chave(SIM.0, SIM.1));
    assert!(!amarrado_pela_chave(NAO.0, NAO.1));
    let conta = |(n, k): (i64, i64)| {
        let (dois_primeiros, ultimo) = (n / 10, n % 10);
        format!(
            "os dois primeiros algarismos dele formam {dois_primeiros}, o último é {ultimo} e {k} × ({dois_primeiros} + {ultimo}) = {}",
            k * (dois_primeiros + ultimo)
        )
    };

    // Cenário: para cada k de 1 a 9, percorre os 900 números de três algarismos (100 a 999): 8100 casos.
    let mut solucoes: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    let mut casos = 0;
    for k in 1..=9 {
        for n in 100..=999 {
            casos += 1;
            if amarrado_pela_chave(n, k) {
                solucoes.entry(k).or_default().push(n);
            }
        }
    }
    assert_eq!(casos, 9 * 900);
    // Os mesmos números, mas aceitando os de dois algarismos (10 a 99): é o que o erro `e-aceita-dois-algarismos` faz.
    let com_dois_algarismos =
        |k: i64| -> Vec<i64> { (10..=999).filter(|&n| amarrado_pela_chave(n, k)).collect() };

    // (a) Quantos números amarrados pela chave 9. Segundo caminho: a regra tira a soma dos dois lados, deixando (10 − k) × dois primeiros =
    // (k − 1) × último; com k = 9, os dois primeiros são 8 vezes o último, e eles têm de ir de 10 a 99.
    let sol_a = solucoes[&CHAVE_A].clone();
    let a = sol_a.len() as i64;
    let razao_a = Fr::novo(CHAVE_A - 1, 10 - CHAVE_A).inteiro();
    let pela_regra = |razao: i64| -> Vec<i64> {
        (0..=9)
            .filter(|ultimo| (10..=99).contains(&(razao * ultimo)))
            .map(|ultimo| 10 * razao * ultimo + ultimo)
            .collect()
    };
    assert_eq!(pela_regra(razao_a), sol_a);
    let ultimos_a: Vec<i64> = sol_a.iter().map(|n| n % 10).collect();
    // Erro: conta também os de dois algarismos.
    let extras_a: Vec<i64> = com_dois_algarismos(CHAVE_A)
        .into_iter()
        .filter(|n| *n < 100)
        .collect();
    let e_aceita_dois_a = com_dois_algarismos(CHAVE_A).len() as i64;

    // (b) A soma dos números amarrados pela chave 7. Segundo caminho: os dois primeiros são o dobro do último, cada número é 21 vezes o último e o
    // último vai de 5 a 9.
    let sol_b = solucoes[&CHAVE_B].clone();
    let b: i64 = sol_b.iter().sum();
    let razao_b = Fr::novo(CHAVE_B - 1, 10 - CHAVE_B).inteiro();
    assert_eq!(pela_regra(razao_b), sol_b);
    let ultimos_b: Vec<i64> = sol_b.iter().map(|n| n % 10).collect();
    let multiplo = mesmo_valor(sol_b.iter().map(|n| n / (n % 10)));
    assert!(sol_b.iter().all(|n| n % (n % 10) == 0));
    assert_eq!(b, multiplo * ultimos_b.iter().sum::<i64>());
    // Erro: soma também os de dois algarismos.
    let extras_b: Vec<i64> = com_dois_algarismos(CHAVE_B)
        .into_iter()
        .filter(|n| *n < 100)
        .collect();
    let e_aceita_dois_b: i64 = com_dois_algarismos(CHAVE_B).iter().sum();

    // (c) Quantas das chaves de 1 a 9 amarram algum número. Segundo caminho: as chaves de 1 a 5 não amarram nenhum porque
    // (10 − k) × dois primeiros passa de 50 e (k − 1) × último não passa de 36; as de 6 a 9 têm exemplo.
    let com_solucao: Vec<i64> = (1..=9).filter(|k| solucoes.contains_key(k)).collect();
    let c = com_solucao.len() as i64;
    assert_eq!(com_solucao, [6, 7, 8, 9]);
    let limite_baixo = 5;
    for k in 1..=limite_baixo {
        assert!((10 - k) * 10 >= 50, "k = {k}");
        assert!((k - 1) * 9 <= 36, "k = {k}");
        assert!((10 - k) * 10 > (k - 1) * 9, "k = {k}");
    }
    assert_eq!(((10 - limite_baixo) * 10, (limite_baixo - 1) * 9), (50, 36));
    let exemplos: Vec<(i64, i64)> = com_solucao.iter().map(|&k| (k, solucoes[&k][0])).collect();
    assert_eq!(exemplos, [(6, 108), (7, 105), (8, 144), (9, 162)]);
    // Erros: acha que toda chave de 1 a 9 serve; só as duas chaves dos itens (a) e (b).
    let e_toda_chave_serve = (1..=9).count() as i64;
    let e_so_os_dos_itens = [CHAVE_A, CHAVE_B].len() as i64;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-aceita-dois-algarismos", e_aceita_dois_a)]),
        &[
            "Um número de três algarismos (o primeiro não é 0) é amarrado por uma chave quando ele é igual à chave vezes a soma de duas partes",
            "o número formado pelos seus dois primeiros algarismos e o seu último algarismo",
            &format!(
                "o {} é amarrado pela chave {}, pois {}",
                SIM.0,
                SIM.1,
                conta(SIM)
            ),
            &format!(
                "o {} não é amarrado pela chave {}, pois {}, que não é {}",
                NAO.0,
                NAO.1,
                conta(NAO),
                NAO.0
            ),
            &format!("amarrados pela chave {CHAVE_A}"),
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-aceita-dois-algarismos", e_aceita_dois_b)]),
        &[&format!("amarrados pela chave {CHAVE_B}")],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-toda-chave-serve", e_toda_chave_serve),
            ("e-so-os-dos-itens", e_so_os_dos_itens),
        ]),
        &["Entre as chaves de 1 a 9, quantas amarram ao menos um número de três algarismos?"],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // A descrição do erro cita os números de dois algarismos que ele inclui.
    let erro = q
        .erro_previsto("e-aceita-dois-algarismos")
        .expect("erro previsto");
    for n in extras_a.iter().chain(&extras_b) {
        assert!(
            erro.descricao.contains(&n.to_string()),
            "{n}: {}",
            erro.descricao
        );
    }
    assert_eq!((extras_a, extras_b), (vec![81], vec![21, 42, 63, 84]));

    // As contas da solução vêm dos dados.
    let (minimo_a, maximo_a) = (ultimos_a[0], ultimos_a[ultimos_a.len() - 1]);
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[
            format!("dois primeiros = {razao_a} × último"),
            format!("o último vai de {minimo_a} a {maximo_a}"),
            format!("{}. São {a} números", lista(&sol_a, "e")),
        ],
    );
    let (minimo_b, maximo_b) = (ultimos_b[0], ultimos_b[ultimos_b.len() - 1]);
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[
            format!("os dois primeiros = {razao_b} × último"),
            format!("o último vai de {minimo_b} a {maximo_b}"),
            lista(&sol_b, "e"),
            format!(
                "{multiplo} × ({}) = {multiplo} × {} = {b}",
                unidos(&ultimos_b, " + "),
                ultimos_b.iter().sum::<i64>()
            ),
        ],
    );
    let textos: Vec<String> = exemplos
        .iter()
        .map(|(k, n)| format!("{n} para a chave {k}"))
        .collect();
    confere_solucao_do_item(
        ID,
        5,
        "c",
        &[
            format!(
                "pelo menos {} × 10 = {}",
                10 - limite_baixo,
                (10 - limite_baixo) * 10
            ),
            format!(
                "no máximo {} × 9 = {}",
                limite_baixo - 1,
                (limite_baixo - 1) * 9
            ),
            format!(
                "a chave {limite_baixo} pede {} × (dois primeiros) = {} × último",
                10 - limite_baixo,
                limite_baixo - 1
            ),
            juntar(&textos, "e"),
            format!("São {c} chaves"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        5,
        &[
            ("a-resposta", R, 4, None),
            ("a-regra", J, 6, Some("e-aceita-dois-algarismos")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-regra", J, 8, Some("e-aceita-dois-algarismos")),
            ("b-soma", J, 7, None),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-limite", J, 8, Some("e-toda-chave-serve")),
            ("c-exemplos", J, 7, Some("e-so-os-dos-itens")),
        ],
    );
}
