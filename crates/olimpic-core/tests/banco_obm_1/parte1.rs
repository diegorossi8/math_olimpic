//! Questões 1 a 3: a horta de regadores (contagem), o hexágono prolongado (ângulos e áreas) e o torneio de xadrez
//! (pontos e vitórias).

use std::collections::BTreeSet;

use crate::comum::aulas::{Fr, combinacoes, erros_com_valor, inteiro, permutacoes, so_um, tuplas};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, itens, mesmo_valor,
};
use crate::{ID, questao};

// ---------------------------------------------------------------------------------------------------------------
// q1: a horta de regadores
// ---------------------------------------------------------------------------------------------------------------

/// Um canteiro: (fileira, coluna), contadas de 0 a partir da fileira de cima e da coluna da esquerda.
type Casa = (usize, usize);

const FILEIRAS: usize = 2;
const COLUNAS: usize = 4;

/// Os canteiros da horta, na ordem de leitura.
fn casas() -> Vec<Casa> {
    (0..FILEIRAS)
        .flat_map(|f| (0..COLUNAS).map(move |c| (f, c)))
        .collect()
}

/// Vizinhos de lado: têm um lado em comum (diferem de 1 em uma só das duas coordenadas).
fn vizinhos_de_lado(a: Casa, b: Casa) -> bool {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1) == 1
}

/// Vizinhos de canto: só um canto em comum (diferem de 1 nas duas coordenadas).
fn vizinhos_de_canto(a: Casa, b: Casa) -> bool {
    a.0.abs_diff(b.0) == 1 && a.1.abs_diff(b.1) == 1
}

type Vizinho = fn(Casa, Casa) -> bool;

/// O que um aparelho no canteiro `c` molha: o próprio canteiro e os vizinhos pela regra do aparelho.
fn alcance(c: Casa, vizinho: Vizinho) -> BTreeSet<Casa> {
    casas()
        .into_iter()
        .filter(|&o| o == c || vizinho(c, o))
        .collect()
}

/// O que os aparelhos postos em `escolha` molham juntos.
fn molhado(escolha: &[Casa], vizinho: Vizinho) -> BTreeSet<Casa> {
    escolha.iter().flat_map(|&c| alcance(c, vizinho)).collect()
}

fn molha_tudo(escolha: &[Casa], vizinho: Vizinho) -> bool {
    molhado(escolha, vizinho).len() == FILEIRAS * COLUNAS
}

/// Metade da horta de um canteiro: 0 para as 2 colunas da esquerda, 1 para as 2 da direita.
fn metade(c: Casa) -> usize {
    usize::from(c.1 >= COLUNAS / 2)
}

/// A cor do canteiro no tabuleiro de xadrez.
fn cor(c: Casa) -> usize {
    (c.0 + c.1) % 2
}

/// "da 1ª fileira e 1ª coluna" (fileira e coluna contadas de 1).
fn por_extenso(c: Casa) -> String {
    format!("da {}ª fileira e {}ª coluna", c.0 + 1, c.1 + 1)
}

#[test]
fn q1_horta_de_regadores() {
    const REGADORES_DE_B: usize = 3;
    // O exemplo de 3 regadores que molham tudo, escrito no critério e na solução de (a).
    const EXEMPLO_A: [Casa; 3] = [(0, 0), (1, 2), (0, 3)];
    // As peças da figura: o regador na 1ª fileira e 2ª coluna, o borrifador na 2ª fileira e 4ª coluna.
    const REGADOR_DA_FIGURA: Casa = (0, 1);
    const BORRIFADOR_DA_FIGURA: Casa = (1, 3);
    let q = questao(1);
    let todas = casas();
    assert_eq!(todas.len(), 8);

    // Cenário: percorre TODOS os subconjuntos de canteiros (2^8 = 256, de 0 a 8 aparelhos) e conta, por tamanho, os que
    // molham a horta toda com regadores e com borrifadores.
    let mut total = 0;
    let mut cobrem_regador = vec![0_usize; todas.len() + 1];
    let mut cobrem_borrifador = vec![0_usize; todas.len() + 1];
    let mut trios: Vec<Vec<Casa>> = Vec::new();
    for k in 0..=todas.len() {
        for escolha in combinacoes(&todas, k) {
            total += 1;
            if molha_tudo(&escolha, vizinhos_de_lado) {
                cobrem_regador[k] += 1;
                if k == REGADORES_DE_B {
                    trios.push(escolha.clone());
                }
            }
            if molha_tudo(&escolha, vizinhos_de_canto) {
                cobrem_borrifador[k] += 1;
            }
        }
    }
    assert_eq!(total, 1 << todas.len());
    assert_eq!(total, 256);

    // (a) O menor número de regadores. Segundo caminho: cada regador molha no máximo 4 canteiros (só os das 2 colunas
    // do meio molham 4), dois desses se sobrepõem sempre, e por isso 2 regadores molham no máximo 7 dos 8.
    let a = so_um(
        (0..=todas.len())
            .filter(|&k| cobrem_regador[k] > 0 && cobrem_regador[..k].iter().all(|&n| n == 0))
            .collect(),
    );
    let max_alcance = todas
        .iter()
        .map(|&c| alcance(c, vizinhos_de_lado).len())
        .max()
        .expect("há canteiros");
    for &c in &todas {
        let molha = alcance(c, vizinhos_de_lado).len();
        let do_meio = (1..COLUNAS - 1).contains(&c.1);
        assert_eq!(molha == max_alcance, do_meio, "alcance em {c:?}");
        assert!(do_meio || molha < max_alcance);
    }
    let do_meio: Vec<Casa> = todas
        .iter()
        .copied()
        .filter(|c| (1..COLUNAS - 1).contains(&c.1))
        .collect();
    assert_eq!(do_meio.len(), 4);
    for par in combinacoes(&do_meio, 2) {
        let (x, y) = (
            alcance(par[0], vizinhos_de_lado),
            alcance(par[1], vizinhos_de_lado),
        );
        assert!(
            x.intersection(&y).next().is_some(),
            "{par:?} não se sobrepõem"
        );
    }
    let pares = combinacoes(&todas, 2);
    assert_eq!(pares.len(), 28);
    let max_dois = pares
        .iter()
        .map(|p| molhado(p, vizinhos_de_lado).len())
        .max()
        .expect("há pares");
    assert_eq!(max_dois, 7);
    assert!(max_dois < todas.len());
    assert_eq!(a, 3);
    // O exemplo de (a) molha tudo e é um dos trios.
    assert!(molha_tudo(&EXEMPLO_A, vizinhos_de_lado));
    let mut exemplo_em_ordem = EXEMPLO_A.to_vec();
    exemplo_em_ordem.sort_unstable();
    assert!(trios.contains(&exemplo_em_ordem));
    // Erro: divide os canteiros pelo maior alcance de um regador.
    let e_divide_pelo_alcance = (todas.len() / max_alcance) as i64;

    // (b) As maneiras de escolher o trio. Segundo caminho: por metades. Os canteiros da coluna de cada ponta só são
    // molhados por regadores das 2 colunas desse lado; com 3 regadores um lado fica com um só, que tem de estar na
    // coluna da ponta; a casa que ele deixa seca do seu lado obriga um regador do outro lado, e o último tem as
    // escolhas que molham o resto.
    let b = cobrem_regador[REGADORES_DE_B] as i64;
    assert_eq!(trios.len(), 12);
    let todos_os_trios = combinacoes(&todas, REGADORES_DE_B);
    assert_eq!(todos_os_trios.len(), 56);
    for trio in &trios {
        let do_lado = |m: usize| trio.iter().filter(|&&c| metade(c) == m).count();
        let mut divisao = [do_lado(0), do_lado(1)];
        divisao.sort_unstable();
        assert_eq!(divisao, [1, 2], "{trio:?}");
        let (m_solitario, solitario) = (0..2)
            .find(|&m| do_lado(m) == 1)
            .map(|m| {
                (
                    m,
                    trio.iter().copied().find(|&c| metade(c) == m).expect("um"),
                )
            })
            .expect("um lado tem um só");
        let ponta = if m_solitario == 0 { 0 } else { COLUNAS - 1 };
        assert_eq!(solitario.1, ponta, "o solitário fica na coluna da ponta");
    }
    let mut por_metades = 0;
    let mut posicoes_do_solitario = 0;
    let mut ultimos_do_caso = Vec::new();
    for lado in 0..2 {
        let ponta = if lado == 0 { 0 } else { COLUNAS - 1 };
        for fileira in 0..FILEIRAS {
            posicoes_do_solitario += 1;
            let solitario = (fileira, ponta);
            let seca: BTreeSet<Casa> = todas
                .iter()
                .copied()
                .filter(|c| !alcance(solitario, vizinhos_de_lado).contains(c))
                .collect();
            let do_outro_lado: Vec<Casa> = todas
                .iter()
                .copied()
                .filter(|&c| metade(c) != lado)
                .collect();
            let seca_do_lado: Vec<Casa> = seca
                .iter()
                .copied()
                .filter(|&c| metade(c) == lado)
                .collect();
            assert_eq!(seca_do_lado.len(), 1);
            let forcado = so_um(
                do_outro_lado
                    .iter()
                    .copied()
                    .filter(|&r| alcance(r, vizinhos_de_lado).contains(&seca_do_lado[0]))
                    .collect(),
            );
            let resto: BTreeSet<Casa> = seca
                .difference(&alcance(forcado, vizinhos_de_lado))
                .copied()
                .collect();
            let ultimos: Vec<Casa> = do_outro_lado
                .iter()
                .copied()
                .filter(|&r| r != forcado && resto.is_subset(&alcance(r, vizinhos_de_lado)))
                .collect();
            ultimos_do_caso.push(ultimos.len());
            por_metades += ultimos.len();
        }
    }
    let ultimos = mesmo_valor(ultimos_do_caso);
    assert_eq!(posicoes_do_solitario, 2 * FILEIRAS);
    assert_eq!(por_metades as i64, b);
    let por_lado = FILEIRAS * ultimos;
    assert_eq!(2 * por_lado, trios.len());
    // Erros: conta a ordem dos 3 regadores; conta todos os trios sem conferir se molham tudo.
    let e_conta_a_ordem = b * permutacoes(&(0..REGADORES_DE_B).collect::<Vec<_>>()).len() as i64;
    let e_conta_todas_as_escolhas = todos_os_trios.len() as i64;

    // (c) Borrifadores. O menor número e as maneiras. Segundo caminho: por cores. O borrifador só molha canteiros da
    // própria cor; cada cor tem 4 canteiros e precisa de 2 borrifadores (1 só molha no máximo 3 deles); os pares que
    // molham a cor toda são as maneiras dela, e as duas cores se combinam.
    let menor_borrifadores = so_um(
        (0..=todas.len())
            .filter(|&k| cobrem_borrifador[k] > 0 && cobrem_borrifador[..k].iter().all(|&n| n == 0))
            .collect(),
    );
    let c = cobrem_borrifador[menor_borrifadores] as i64;
    assert_eq!(menor_borrifadores, 4);
    assert!(cobrem_borrifador[..4].iter().all(|&n| n == 0));
    let mut maneiras_por_cor = Vec::new();
    let mut minimo_por_cor = Vec::new();
    for pintura in 0..2 {
        let da_cor: Vec<Casa> = todas
            .iter()
            .copied()
            .filter(|&c| cor(c) == pintura)
            .collect();
        assert_eq!(da_cor.len(), 4);
        for &x in &da_cor {
            assert!(
                alcance(x, vizinhos_de_canto)
                    .iter()
                    .all(|&o| cor(o) == pintura),
                "o borrifador em {x:?} molha canteiro de outra cor"
            );
            assert!(alcance(x, vizinhos_de_canto).len() < da_cor.len());
        }
        let cobre_a_cor =
            |escolha: &[Casa]| molhado(escolha, vizinhos_de_canto).len() == da_cor.len();
        assert!(da_cor.iter().all(|&x| !cobre_a_cor(&[x])));
        let pares_da_cor = combinacoes(&da_cor, 2)
            .into_iter()
            .filter(|p| cobre_a_cor(p))
            .count();
        maneiras_por_cor.push(pares_da_cor);
        minimo_por_cor.push(2);
    }
    assert_eq!(maneiras_por_cor, [4, 4]);
    assert_eq!(minimo_por_cor.iter().sum::<usize>(), menor_borrifadores);
    assert_eq!(maneiras_por_cor.iter().product::<usize>() as i64, c);
    let por_cor = maneiras_por_cor[0];
    // Erro: soma as maneiras das duas cores em vez de multiplicar.
    let e_soma_as_cores = maneiras_por_cor.iter().sum::<usize>() as i64;

    // A figura, lida do JSON: o regador e o borrifador do desenho, e os asteriscos são exatamente o que cada um molha.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<&str> = figura.lines().collect();
    assert_eq!(linhas.len(), 2 * FILEIRAS + 2);
    assert!(linhas[0].contains("Regador (R)") && linhas[0].contains("Borrifador (B)"));
    for (inicio, letra, vizinho, peca) in [
        (0, 'R', vizinhos_de_lado as Vizinho, REGADOR_DA_FIGURA),
        (20, 'B', vizinhos_de_canto as Vizinho, BORRIFADOR_DA_FIGURA),
    ] {
        let borda = &linhas[1][inicio..inicio + 4 * COLUNAS + 1];
        assert_eq!(borda, "+---+---+---+---+");
        let mut letras = Vec::new();
        let mut asteriscos = BTreeSet::new();
        for f in 0..FILEIRAS {
            let linha: Vec<char> = linhas[2 + 2 * f].chars().collect();
            for coluna in 0..COLUNAS {
                match linha[inicio + 2 + 4 * coluna] {
                    ' ' => {}
                    '*' => {
                        asteriscos.insert((f, coluna));
                    }
                    l if l == letra => letras.push((f, coluna)),
                    outro => panic!("símbolo `{outro}` na figura"),
                }
            }
        }
        assert_eq!(so_um(letras), peca);
        let mut esperado = alcance(peca, vizinho);
        esperado.remove(&peca);
        assert_eq!(asteriscos, esperado, "asteriscos do `{letra}`");
    }

    let canteiros = format!(
        "{} canteiros, em {FILEIRAS} fileiras de {COLUNAS} canteiros cada",
        FILEIRAS * COLUNAS
    );
    confere_item_numerico(
        &q,
        "a",
        inteiro(a as i64),
        erros_com_valor(&[("e-divide-pelo-alcance", e_divide_pelo_alcance)]),
        &[
            canteiros.as_str(),
            &format!("As colunas são numeradas de 1 a {COLUNAS}"),
            "molha o canteiro em que está e os canteiros vizinhos de lado",
            "molha o canteiro em que está e os canteiros vizinhos de canto",
            "no máximo um aparelho por canteiro",
            &format!(
                "na da esquerda há um regador (R) no canteiro {}",
                por_extenso(REGADOR_DA_FIGURA)
            ),
            &format!(
                "na da direita há um borrifador (B) no canteiro {}",
                por_extenso(BORRIFADOR_DA_FIGURA)
            ),
            "são todos iguais entre si",
            "a ordem em que Dora põe os aparelhos não conta",
            "Usando só regadores",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-conta-a-ordem", e_conta_a_ordem),
            ("e-conta-todas-as-escolhas", e_conta_todas_as_escolhas),
        ]),
        &[&format!(
            "escolher {REGADORES_DE_B} canteiros para pôr regadores"
        )],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[("e-soma-as-cores", e_soma_as_cores)]),
        &[
            "Agora Dora usa só borrifadores",
            "o menor número possível de borrifadores",
        ],
    );
    // O gabarito não é dado do enunciado.
    for (item, r) in [("a", a as i64), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }

    // As contas da solução vêm dos dados.
    let exemplo = EXEMPLO_A.map(por_extenso).join(", ");
    confere_solucao_do_item(
        ID,
        1,
        "a",
        &[
            format!("molha no máximo {max_alcance} canteiros"),
            format!(
                "{} regadores molham no máximo {max_dois} dos {} canteiros",
                2,
                todas.len()
            ),
            format!("O menor número é {a}"),
            // O exemplo da solução: os três canteiros, na ordem da lista, com "e" antes do último.
            exemplo
                .rsplit_once(", ")
                .map(|(inicio, fim)| format!("{inicio} e {fim}"))
                .expect("três canteiros"),
        ],
    );
    confere_solucao_do_item(
        ID,
        1,
        "b",
        &[
            format!("{FILEIRAS} × {ultimos} = {por_lado} maneiras"),
            format!("tem {ultimos} escolhas"),
            format!("outras {por_lado} com ele na direita: {b} maneiras"),
        ],
    );
    confere_solucao_do_item(
        ID,
        1,
        "c",
        &[
            format!("o menor total é {menor_borrifadores}"),
            format!(
                "{por_cor} pares de canteiros molham os {} canteiros da cor",
                todas.len() / 2
            ),
            format!("{por_cor} × {por_cor} = {c} maneiras"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        1,
        &[
            ("a-resposta", R, 4, None),
            ("a-exemplo", J, 2, None),
            ("a-limite", J, 4, Some("e-divide-pelo-alcance")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-metades", J, 8, Some("e-conta-todas-as-escolhas")),
            ("b-conta", J, 7, Some("e-conta-a-ordem")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-cores", J, 8, None),
            ("c-conta", J, 7, Some("e-soma-as-cores")),
        ],
    );
    // O exemplo do critério a-exemplo cita os mesmos 3 canteiros da solução.
    let criterio = itens(&q)[0]
        .criterio("a-exemplo")
        .expect("critério a-exemplo")
        .descricao
        .clone();
    for c in EXEMPLO_A {
        assert!(criterio.contains(&por_extenso(c)), "{criterio}");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// q2: o hexágono prolongado
// ---------------------------------------------------------------------------------------------------------------

/// Um ponto da malha de triângulos, em coordenadas na base (1, 0) e (1/2, altura): o ponto (x, y) é x vezes o 1º vetor
/// mais y vezes o 2º, e os dois vetores medem 1 e formam 60 graus. A conta de comprimento, ângulo e área só usa o
/// produto escalar dos dois vetores da base (1/2), sem raiz.
type Ponto = (Fr, Fr);

fn menos(a: Ponto, b: Ponto) -> Ponto {
    (a.0 - b.0, a.1 - b.1)
}

fn mais(a: Ponto, b: Ponto) -> Ponto {
    (a.0 + b.0, a.1 + b.1)
}

fn vezes(k: i64, v: Ponto) -> Ponto {
    (Fr::de(k) * v.0, Fr::de(k) * v.1)
}

/// O produto escalar de dois vetores: x1 x2 + (x1 y2 + x2 y1) / 2 + y1 y2 (os vetores da base têm produto 1/2).
fn produto(u: Ponto, v: Ponto) -> Fr {
    u.0 * v.0 + (u.0 * v.1 + u.1 * v.0) * Fr::novo(1, 2) + u.1 * v.1
}

/// O comprimento ao quadrado de um vetor.
fn comprimento2(v: Ponto) -> Fr {
    produto(v, v)
}

/// O produto vetorial de duas coordenadas (o dobro da área do paralelogramo, na malha); serve a áreas e interseções.
fn cruz(u: Ponto, v: Ponto) -> Fr {
    u.0 * v.1 - u.1 * v.0
}

/// A raiz quadrada exata de um inteiro (pânico se não é quadrado perfeito).
fn raiz_exata(x: Fr) -> i64 {
    let n = x.inteiro();
    let r = (0..=n).find(|r| r * r >= n).expect("raiz");
    assert_eq!(r * r, n, "{n} não é quadrado perfeito");
    r
}

/// O ângulo, em graus, entre dois vetores de mesmo comprimento (cosseno exato = produto / comprimento²).
fn angulo(u: Ponto, v: Ponto) -> i64 {
    assert_eq!(
        comprimento2(u),
        comprimento2(v),
        "vetores de tamanhos diferentes"
    );
    let cosseno = produto(u, v) / comprimento2(u);
    match (cosseno.n, cosseno.d) {
        (1, 2) => 60,
        (0, _) => 90,
        (-1, 2) => 120,
        outro => panic!("ângulo fora dos conhecidos: cosseno {outro:?}"),
    }
}

/// O ponto onde as retas `p1 p2` e `q1 q2` se encontram.
fn encontro(p1: Ponto, p2: Ponto, q1: Ponto, q2: Ponto) -> Ponto {
    let (d1, d2) = (menos(p2, p1), menos(q2, q1));
    let t = cruz(menos(q1, p1), d2) / cruz(d1, d2);
    mais(p1, (t * d1.0, t * d1.1))
}

/// Em que ponto da reta `p1 p2` está `x`: 0 em `p1`, 1 em `p2`; pânico se `x` não está na reta.
fn parametro(p1: Ponto, p2: Ponto, x: Ponto) -> Fr {
    let (d, v) = (menos(p2, p1), menos(x, p1));
    assert_eq!(cruz(d, v), Fr::de(0), "{x:?} não está na reta");
    if d.0 != Fr::de(0) {
        v.0 / d.0
    } else {
        v.1 / d.1
    }
}

/// O dobro da área do polígono (fórmula do cadarço), na unidade da malha; a mudança de base multiplica toda área pelo
/// mesmo número, então a razão entre áreas sai exata.
fn area2(poligono: &[Ponto]) -> Fr {
    let n = poligono.len();
    let mut soma = Fr::de(0);
    for i in 0..n {
        soma = soma + cruz(poligono[i], poligono[(i + 1) % n]);
    }
    if soma < Fr::de(0) {
        Fr::de(0) - soma
    } else {
        soma
    }
}

/// `x` está dentro do triângulo (ou na borda): os três produtos vetoriais têm o mesmo sinal.
fn dentro_do_triangulo(t: [Ponto; 3], x: Ponto) -> bool {
    let sinais: Vec<Fr> = (0..3)
        .map(|i| cruz(menos(t[(i + 1) % 3], t[i]), menos(x, t[i])))
        .collect();
    sinais.iter().all(|s| *s >= Fr::de(0)) || sinais.iter().all(|s| *s <= Fr::de(0))
}

#[test]
fn q2_hexagono_prolongado() {
    const LADO: i64 = 4;
    const INTERNO: i64 = 120;
    let q = questao(2);

    // Cenário: o hexágono ABCDEF andando pela malha. A direção de cada lado é a anterior girada 60 graus (o 1º vetor
    // da base vai no 2º, e o 2º no 2º menos o 1º); depois de 6 lados volta ao A.
    let gira = |d: Ponto| (Fr::de(0) - d.1, d.0 + d.1);
    let mut direcoes = vec![(Fr::de(1), Fr::de(0))];
    for i in 0..5 {
        direcoes.push(gira(direcoes[i]));
    }
    assert_eq!(
        gira(direcoes[5]),
        direcoes[0],
        "6 giros de 60 graus fecham a volta"
    );
    let a0: Ponto = (Fr::de(LADO), Fr::de(0));
    let mut v = vec![a0];
    for d in &direcoes {
        v.push(mais(*v.last().expect("ponto"), vezes(LADO, *d)));
    }
    assert_eq!(v.pop(), Some(a0), "o sexto lado termina no A");
    let (a, b, c, d, e, f) = (v[0], v[1], v[2], v[3], v[4], v[5]);
    // Regular: os 6 lados têm LADO e os 6 ângulos internos têm 120 graus (dado do enunciado).
    for i in 0..6 {
        let (ant, atual, prox) = (v[(i + 5) % 6], v[i], v[(i + 1) % 6]);
        assert_eq!(
            comprimento2(menos(prox, atual)),
            Fr::de(LADO * LADO),
            "lado {i}"
        );
        assert_eq!(
            angulo(menos(ant, atual), menos(prox, atual)),
            INTERNO,
            "ângulo {i}"
        );
    }

    // Os prolongamentos: P é AB além de B com CD além de C; Q é CD além de D com EF além de E; R é EF além de F com AB
    // além de A. Em cada encontro o parâmetro passa de 1 no 2º ponto de cada lado, "além" do vértice dito.
    let p = encontro(a, b, c, d);
    let qq = encontro(c, d, e, f);
    let r = encontro(e, f, a, b);
    assert!(parametro(a, b, p) > Fr::de(1), "P fica além de B");
    assert!(parametro(d, c, p) > Fr::de(1), "P fica além de C");
    assert!(parametro(c, d, qq) > Fr::de(1) && parametro(f, e, qq) > Fr::de(1));
    assert!(parametro(e, f, r) > Fr::de(1) && parametro(b, a, r) > Fr::de(1));
    // O hexágono fica dentro do triângulo PQR, e cada lado dele está sobre um lado do triângulo, a 1/3 e 2/3.
    let triangulo = [p, qq, r];
    assert!(v.iter().all(|&x| dentro_do_triangulo(triangulo, x)));
    for (inicio, fim, x, y) in [(r, p, a, b), (p, qq, c, d), (qq, r, e, f)] {
        assert_eq!(parametro(inicio, fim, x), Fr::novo(1, 3));
        assert_eq!(parametro(inicio, fim, y), Fr::novo(2, 3));
    }

    // (a) O ângulo BPC. Cenário: o triângulo BPC tem os 3 lados de LADO (equilátero), o ângulo em P sai pelo cosseno.
    for (x, y) in [(b, p), (p, c), (c, b)] {
        assert_eq!(comprimento2(menos(x, y)), Fr::de(LADO * LADO));
    }
    let a_item = angulo(menos(b, p), menos(c, p));
    // Segundo caminho: os ângulos PBC e PCB formam reta com o ângulo de 120 graus (180 − 120) e os do triângulo somam 180.
    let suplemento = 180 - INTERNO;
    assert_eq!(angulo(menos(p, b), menos(c, b)), suplemento);
    assert_eq!(angulo(menos(p, c), menos(b, c)), suplemento);
    assert_eq!(a_item, 180 - 2 * suplemento);
    // Erro: dá o ângulo interno do hexágono, que está no enunciado.
    let e_angulo_do_hexagono = angulo(menos(a, b), menos(c, b));

    // (b) O perímetro do triângulo PQR. Cenário: os três triângulos dos cantos (BPC, DQE, FRA) são equiláteros de lado
    // LADO, e cada lado do triângulo grande tem 3 segmentos de LADO.
    for canto in [[b, p, c], [d, qq, e], [f, r, a]] {
        for i in 0..3 {
            assert_eq!(
                comprimento2(menos(canto[i], canto[(i + 1) % 3])),
                Fr::de(LADO * LADO)
            );
        }
    }
    let lados: Vec<i64> = [(p, qq), (qq, r), (r, p)]
        .iter()
        .map(|&(x, y)| raiz_exata(comprimento2(menos(x, y))))
        .collect();
    let lado_grande = mesmo_valor(lados.iter().copied());
    let b_item: i64 = lados.iter().sum();
    // Segundo caminho: 3 × (LADO + LADO + LADO).
    assert_eq!(lado_grande, LADO + LADO + LADO);
    assert_eq!(b_item, 3 * (LADO + LADO + LADO));
    // Erros: 3 × (LADO + LADO) (sem o lado do meio) e um só lado do triângulo grande.
    let e_esquece_o_lado_do_meio = 3 * (LADO + LADO);
    let e_responde_o_lado = lado_grande;

    // (c) A razão entre as áreas. Segundo caminho: a malha de triângulos de lado LADO (o triângulo do canto tem a área
    // de 1 unidade), em que o hexágono tem 6 e o triângulo grande tem 9.
    let hexagono = area2(&v);
    let grande = area2(&triangulo);
    let razao = hexagono / grande;
    let unidade = area2(&[b, p, c]);
    let (seis, nove) = ((hexagono / unidade).inteiro(), (grande / unidade).inteiro());
    assert_eq!((seis, nove), (6, 9));
    assert_eq!(razao, Fr::novo(seis, nove));
    let cantos = area2(&[b, p, c]) + area2(&[d, qq, e]) + area2(&[f, r, a]);
    assert_eq!(
        cantos + hexagono,
        grande,
        "o hexágono e os 3 cantos formam o triângulo"
    );
    // Erros: razão ao contrário e fração dos cantos.
    let e_inverte_a_razao = grande / hexagono;
    let e_troca_as_regioes = cantos / grande;
    let lado_grande_em_lados = lado_grande / LADO;

    // A figura (só o hexágono): lê a posição de cada vértice e confere a ordem A B C D E F no sentido anti-horário, A e
    // B embaixo, E e D em cima, F à esquerda de todos e C à direita de todos.
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<&str> = figura.lines().collect();
    let posicao = |letra: char| -> (i64, i64) {
        let achados: Vec<(i64, i64)> = linhas
            .iter()
            .enumerate()
            .flat_map(|(linha, texto)| {
                texto
                    .chars()
                    .enumerate()
                    .filter(move |&(_, ch)| ch == letra)
                    .map(move |(coluna, _)| (coluna as i64, -(linha as i64)))
            })
            .collect();
        so_um(achados)
    };
    let na_figura: Vec<(i64, i64)> = "ABCDEF".chars().map(posicao).collect();
    let (fa, fb, fc, fd, fe, ff) = (
        na_figura[0],
        na_figura[1],
        na_figura[2],
        na_figura[3],
        na_figura[4],
        na_figura[5],
    );
    assert_eq!(fa.1, fb.1, "A e B na mesma linha");
    assert_eq!(fd.1, fe.1, "D e E na mesma linha");
    assert!(
        fa.1 < ff.1 && ff.1 < fe.1,
        "A e B embaixo, F no meio, E e D em cima"
    );
    assert!(
        fa.0 < fb.0 && fe.0 < fd.0,
        "A à esquerda de B, E à esquerda de D"
    );
    assert!(na_figura.iter().all(|p| p.0 >= ff.0) && na_figura.iter().all(|p| p.0 <= fc.0));
    let mut cadarco = 0;
    for i in 0..6 {
        let (x, y) = (na_figura[i], na_figura[(i + 1) % 6]);
        cadarco += x.0 * y.1 - y.0 * x.1;
    }
    assert!(cadarco > 0, "A, B, C, D, E, F no sentido anti-horário");

    confere_item_numerico(
        &q,
        "a",
        inteiro(a_item),
        erros_com_valor(&[("e-angulo-do-hexagono", e_angulo_do_hexagono)]),
        &[
            &format!("tem 6 lados de {LADO} centímetros cada"),
            &format!("os 6 ângulos internos são iguais entre si e medem {INTERNO} graus"),
            "cada vértice é vizinho do seguinte, e o F é vizinho do A",
            "Os prolongamentos de AB além de B e de CD além de C se encontram no ponto P",
            "Quanto mede o ângulo BPC?",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b_item),
        erros_com_valor(&[
            ("e-esquece-o-lado-do-meio", e_esquece_o_lado_do_meio),
            ("e-responde-o-lado", e_responde_o_lado),
        ]),
        &["as retas que passam pelos lados AB, CD e EF"],
    );
    confere_item_numerico(
        &q,
        "c",
        razao.numero(),
        erros_com_valor(&[
            ("e-inverte-a-razao", e_inverte_a_razao),
            ("e-troca-as-regioes", e_troca_as_regioes),
        ]),
        &["A área do hexágono é que fração da área desse triângulo?"],
    );
    for (item, r) in [("a", a_item), ("b", b_item)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    confere_unidade(&q, "a", "graus");
    confere_unidade(&q, "b", "centímetros");

    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!("{} − {INTERNO} = {suplemento} graus", 180),
            format!("{} − {suplemento} − {suplemento} = {a_item} graus", 180),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "b",
        &[
            format!("{LADO} + {LADO} + {LADO} = {lado_grande} centímetros"),
            format!("3 × {lado_grande} = {b_item} centímetros"),
            format!("cada lado mede {LADO} centímetros"),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "c",
        &[
            format!(
                "tem lado {lado_grande} centímetros, {lado_grande_em_lados} vezes o lado de {LADO} centímetros"
            ),
            format!("{lado_grande_em_lados} × {lado_grande_em_lados} = {nove} triângulos"),
            format!("é formado pelos outros {seis}"),
            format!("{seis} de {nove}, ou seja, {}", razao.texto()),
        ],
    );

    confere_criterios_da_questao(
        ID,
        2,
        &[
            ("a-resposta", R, 4, None),
            ("a-suplemento", J, 6, Some("e-angulo-do-hexagono")),
        ],
        &[
            ("b-resposta", R, 5, None),
            ("b-equilateros", J, 8, None),
            ("b-lado", J, 7, Some("e-esquece-o-lado-do-meio")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-decompoe", J, 8, Some("e-troca-as-regioes")),
            ("c-razao", J, 7, Some("e-inverte-a-razao")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: o torneio de xadrez
// ---------------------------------------------------------------------------------------------------------------

const EQUIPES: usize = 5;
const SOMA_FINAL: i64 = 26;
const VITORIA: i64 = 3;

/// As partidas: cada par de equipes `i < j` joga uma vez, na ordem de leitura.
fn partidas() -> Vec<(usize, usize)> {
    (0..EQUIPES)
        .flat_map(|i| (i + 1..EQUIPES).map(move |j| (i, j)))
        .collect()
}

/// O resultado de cada partida: 0 empate, 1 vence a 1ª equipe do par, 2 vence a 2ª.
struct Torneio {
    pontos: [i64; EQUIPES],
    vitorias: [i64; EQUIPES],
    empates: usize,
}

fn jogar(pares: &[(usize, usize)], resultados: &[usize]) -> Torneio {
    let mut t = Torneio {
        pontos: [0; EQUIPES],
        vitorias: [0; EQUIPES],
        empates: 0,
    };
    for (&(i, j), &r) in pares.iter().zip(resultados) {
        match r {
            0 => {
                t.pontos[i] += 1;
                t.pontos[j] += 1;
                t.empates += 1;
            }
            1 | 2 => {
                let vencedora = if r == 1 { i } else { j };
                t.pontos[vencedora] += VITORIA;
                t.vitorias[vencedora] += 1;
            }
            _ => panic!("resultado {r} inexistente"),
        }
    }
    t
}

/// A equipe campeã (fez mais pontos que cada uma das outras), se houver.
fn campea(t: &Torneio) -> Option<usize> {
    let maximo = *t.pontos.iter().max().expect("equipes");
    let com_o_maximo: Vec<usize> = (0..EQUIPES).filter(|&i| t.pontos[i] == maximo).collect();
    (com_o_maximo.len() == 1).then(|| com_o_maximo[0])
}

#[test]
fn q3_torneio_de_xadrez() {
    let q = questao(3);
    let pares = partidas();
    let n = pares.len();
    assert_eq!(n, EQUIPES * (EQUIPES - 1) / 2);
    assert_eq!(n, 10);

    // Cenário: percorre os 3^10 resultados possíveis das 10 partidas.
    let resultados = tuplas(&vec![3; n]);
    assert_eq!(resultados.len(), 3_usize.pow(10));
    assert_eq!(resultados.len(), 59_049);
    let torneios: Vec<Torneio> = resultados.iter().map(|r| jogar(&pares, r)).collect();

    // (a) Quantas empatadas, com soma 26: em todos os torneios de soma 26 são as mesmas. Segundo caminho: com todas
    // decididas seriam 3 × 10 pontos, e cada empate tira 1.
    let de_soma_26: Vec<&Torneio> = torneios
        .iter()
        .filter(|t| t.pontos.iter().sum::<i64>() == SOMA_FINAL)
        .collect();
    assert!(!de_soma_26.is_empty());
    let a = mesmo_valor(de_soma_26.iter().map(|t| t.empates as i64));
    let todas_decididas = VITORIA * n as i64;
    assert_eq!(a, todas_decididas - SOMA_FINAL);
    // Erro: o empate daria 1 ponto ao todo: 3 × (10 − empates) + empates = 26.
    let e_empate_da_um_ponto_so = so_um(
        (0..=n as i64)
            .filter(|&e| VITORIA * (n as i64 - e) + e == SOMA_FINAL)
            .collect(),
    );

    // (b) Alguma equipe venceu no máximo uma partida, em todo torneio de soma 26. Segundo caminho: as vitórias
    // são as partidas decididas (10 − 4 = 6), e 5 equipes com 2 ou mais vitórias teriam 10 ou mais.
    for t in &de_soma_26 {
        assert_eq!(t.vitorias.iter().sum::<i64>(), n as i64 - a);
        assert!(*t.vitorias.iter().min().expect("equipes") <= 1);
    }
    let vitorias_do_torneio = n as i64 - a;
    assert_eq!(vitorias_do_torneio, 6);
    let se_todas_tivessem_duas = EQUIPES as i64 * 2;
    assert!(se_todas_tivessem_duas > vitorias_do_torneio);
    assert_eq!(se_todas_tivessem_duas, 10);

    // (c) A campeã com uma única vitória: em todos os torneios assim ela faz o mesmo número de pontos.
    let com_campea_de_uma_vitoria: Vec<(&Torneio, usize)> = torneios
        .iter()
        .filter_map(|t| campea(t).map(|i| (t, i)))
        .filter(|&(t, i)| t.vitorias[i] == 1)
        .collect();
    assert!(!com_campea_de_uma_vitoria.is_empty());
    let c = mesmo_valor(com_campea_de_uma_vitoria.iter().map(|&(t, i)| t.pontos[i]));
    // Segundo caminho: o mínimo dos pontos que as outras 4 equipes fazem nas 6 partidas entre elas (sobre todos os
    // resultados enumerados: cada partida dá ao menos 2 pontos), e a conta por número de derrotas da campeã.
    let outras = EQUIPES - 1;
    let entre_as_outras = outras * (outras - 1) / 2;
    assert_eq!(pares.iter().filter(|p| p.0 >= 1).count(), entre_as_outras);
    let minimo_entre_elas = resultados
        .iter()
        .map(|r| {
            pares
                .iter()
                .zip(r)
                .filter(|(p, _)| p.0 >= 1)
                .map(|(_, &x)| if x == 0 { 2 } else { VITORIA })
                .sum::<i64>()
        })
        .min()
        .expect("resultados");
    assert_eq!(minimo_entre_elas, 2 * entre_as_outras as i64);
    // Com `derrotas` derrotas, `outras - 1 - derrotas` empates e 1 vitória: a campeã faz 3 + empates; cada outra faz no
    // máximo isso − 1; as outras somam ao menos `minimo_entre_elas` + 1 por empate dela + 3 por derrota dela.
    let nos_jogos_dela = EQUIPES - 1;
    let contas: Vec<(usize, i64, i64, i64)> = (0..nos_jogos_dela)
        .map(|derrotas| {
            let empates = (nos_jogos_dela - 1 - derrotas) as i64;
            let pontos = VITORIA + empates;
            let no_maximo = outras as i64 * (pontos - 1);
            let no_minimo = minimo_entre_elas + empates + VITORIA * derrotas as i64;
            (derrotas, pontos, no_maximo, no_minimo)
        })
        .collect();
    let possiveis: Vec<i64> = contas
        .iter()
        .filter(|&&(_, _, maximo, minimo)| minimo <= maximo)
        .map(|&(_, pontos, _, _)| pontos)
        .collect();
    assert_eq!(so_um(possiveis), c);
    assert_eq!(c, 6);
    // Erro: conta só a vitória da campeã.
    let e_esquece_os_jogos_dos_outros = VITORIA;
    // O exemplo da solução: a campeã (equipe 0) vence a equipe 1 e empata com as outras 3, e as outras 4 empatam
    // todas as partidas entre si.
    let exemplo: Vec<usize> = pares
        .iter()
        .map(|&(i, j)| usize::from(i == 0 && j == 1))
        .collect();
    let t = jogar(&pares, &exemplo);
    assert_eq!(campea(&t), Some(0));
    assert_eq!(t.vitorias[0], 1);
    assert_eq!(t.pontos[0], c);
    assert!(resultados.contains(&exemplo));

    assert!(itens(&q)[1].resposta.is_none(), "o item (b) é uma prova");
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-empate-da-um-ponto-so", e_empate_da_um_ponto_so)]),
        &[
            "Cinco equipes disputam um torneio de xadrez",
            "cada equipe joga uma partida contra cada uma das outras",
            &format!("a equipe que vence ganha {VITORIA} pontos e a que perde ganha 0"),
            "as duas equipes recebem 1 ponto cada",
            &format!("a soma dos pontos de todas as equipes foi {SOMA_FINAL}"),
            "Quantas partidas terminaram empatadas?",
        ],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[(
            "e-esquece-os-jogos-dos-outros",
            e_esquece_os_jogos_dos_outros,
        )]),
        &[
            "também com cinco equipes e as mesmas regras de pontos",
            "a equipe campeã fez mais pontos que cada uma das outras quatro equipes",
            "venceu uma única partida",
        ],
    );
    for (item, r) in [("a", a), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }

    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!("{EQUIPES} × {} ÷ 2 = {n} partidas", EQUIPES - 1),
            format!("seriam {todas_decididas} pontos"),
            format!("{todas_decididas} − {SOMA_FINAL} = {a} partidas terminaram empatadas"),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!("{n} − {a} = {vitorias_do_torneio} tiveram vencedor"),
            format!("{EQUIPES} × 2 = {se_todas_tivessem_duas} vitórias"),
        ],
    );
    let mut do_item_c = vec![
        format!("no máximo {VITORIA} + {} = {c}", nos_jogos_dela - 1),
        format!("{minimo_entre_elas} ao todo"),
        format!(
            "ficando com {}, {}, {} e {} pontos",
            t.pontos[1], t.pontos[2], t.pontos[3], t.pontos[4]
        ),
        format!(
            "empatou as {} partidas que não venceu e fez {c} pontos",
            nos_jogos_dela - 1
        ),
    ];
    for &(derrotas, pontos, maximo, minimo) in contas.iter().filter(|c| c.0 > 0) {
        do_item_c.push(format!("ela teria {pontos} pontos"));
        do_item_c.push(if derrotas == 1 {
            format!("{maximo} ao todo")
        } else {
            format!("no máximo {maximo}")
        });
        let empates = (nos_jogos_dela - 1 - derrotas) as i64;
        do_item_c.push(if empates == 0 {
            format!(
                "pelo menos {minimo_entre_elas} + {} = {minimo}",
                VITORIA * derrotas as i64
            )
        } else {
            format!(
                "pelo menos {minimo_entre_elas} + {empates} + {} = {minimo}",
                VITORIA * derrotas as i64
            )
        });
    }
    confere_solucao_do_item(ID, 3, "c", &do_item_c);

    confere_criterios_da_questao(
        ID,
        3,
        &[
            ("a-resposta", R, 4, None),
            ("a-total", J, 6, Some("e-empate-da-um-ponto-so")),
        ],
        &[
            ("b-vitorias", J, 12, None),
            ("b-conclusao", J, 8, Some("e-so-um-exemplo")),
        ],
        &[
            ("c-resposta", R, 5, None),
            ("c-empates", J, 8, Some("e-esquece-os-jogos-dos-outros")),
            ("c-exemplo", J, 7, None),
        ],
    );
}
