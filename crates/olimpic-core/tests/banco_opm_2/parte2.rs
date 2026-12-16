//! Questões 5 a 7: o quadro apoiado na prateleira (ângulos e triângulos iguais), a fração gêmea (algarismos repetidos) e
//! o quadro de contas (dedução sobre um caminho).

use std::collections::BTreeSet;

use crate::comum::aulas::{
    Fr, algarismos, erros_com_valor, fatoracao, inteiro, juntar, lista, numero_de,
    quantidade_de_algarismos, so_um, unidos,
};
use crate::comum::banco::{
    J, R, confere_criterios_dos_itens, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, itens,
};
use crate::comum::figuras::{figura_da, grade};
use crate::{ID, quarto_de_volta, questao};

// ---------------------------------------------------------------------------------------------------------------
// q5: o quadro na prateleira
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q5_quadro_na_prateleira() {
    const ANGULO: i64 = 34;
    /// Os fatos dados no enunciado.
    const ANGULO_RETO: i64 = 90;
    const SOMA_NA_RETA: i64 = 180;
    const LADO_MAXIMO: i64 = 12;
    let q = questao(5);

    // (a) Em A, do lado de cima da prateleira: BAP + ângulo reto + DAQ = 180.
    let a = SOMA_NA_RETA - ANGULO_RETO - ANGULO;
    // Segundo caminho: no triângulo APB (reto em P), os ângulos agudos somam um ângulo reto, então o ângulo em B é o
    // complemento de BAP, e é o mesmo de DAQ.
    let em_b = ANGULO_RETO - ANGULO;
    assert_eq!(em_b, a);

    // (b) Cenário: os quadrados de vértices inteiros apoiados em A = (0, 0), com B = (u, v), u e v de 1 a 12 (144
    // casos) e D = giro de um quarto de volta de B. Em todos, só A toca a prateleira (altura 0), B está à direita, D à
    // esquerda e C é o mais alto, e AP = DQ.
    let lados: Vec<i64> = (1..=LADO_MAXIMO).collect();
    let casos: Vec<(i64, i64)> = lados
        .iter()
        .flat_map(|&u| lados.iter().map(move |&v| (u, v)))
        .collect();
    assert_eq!(casos.len(), 144);
    for (u, v) in casos {
        let (a_, b) = ((0, 0), (u, v));
        let d = quarto_de_volta(b);
        let c = (b.0 + d.0, b.1 + d.1);
        // É um quadrado: AB e AD de mesmo comprimento (comparados pelos quadrados) e BC igual a AD.
        assert_eq!(b.0 * b.0 + b.1 * b.1, d.0 * d.0 + d.1 * d.1);
        assert_eq!((c.0 - b.0, c.1 - b.1), (d.0 - a_.0, d.1 - a_.1));
        // Só A encosta na prateleira; B à direita de A, D à esquerda; C o mais alto.
        assert!([b.1, c.1, d.1].iter().all(|&altura| altura > a_.1));
        assert!(b.0 > a_.0 && d.0 < a_.0);
        assert!(c.1 > b.1 && c.1 > d.1);
        // P e Q são os pés das perpendiculares: AP = altura de D e DQ = u, QA = altura de B e PB = v.
        let (p, qq) = ((b.0, 0), (d.0, 0));
        let ap = (p.0 - a_.0).abs();
        let dq = d.1 - qq.1;
        assert_eq!(ap, dq);
        assert_eq!((b.1 - p.1, (qq.0 - a_.0).abs()), (v, v));
    }

    // Erros: o mesmo ângulo nos dois lados; 180 − 34 sem separar o ângulo reto.
    let e_acha_iguais = ANGULO;
    let e_esquece_o_angulo_reto = SOMA_NA_RETA - ANGULO;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-acha-iguais", e_acha_iguais),
            ("e-esquece-o-angulo-reto", e_esquece_o_angulo_reto),
        ]),
        &[
            &format!("mede {ANGULO} graus"),
            &format!("a soma dos três ângulos de um triângulo é {SOMA_NA_RETA} graus"),
            &format!("cada ângulo de um quadrado mede {ANGULO_RETO} graus"),
            "só o vértice A encosta na prateleira",
            "o D fica acima da prateleira, à esquerda de A",
            "são perpendiculares à prateleira",
            "(o que fica de frente para o ângulo reto)",
        ],
    );
    confere_resposta_fora_dos_dados(&q, "a", a);
    confere_unidade(&q, "a", "graus");
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[
            format!("BAP, de {ANGULO} graus"),
            format!("DAQ = {SOMA_NA_RETA} − {ANGULO_RETO} − {ANGULO} = {a} graus"),
        ],
    );
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[
            format!("{SOMA_NA_RETA} − {ANGULO_RETO} − {ANGULO} = {em_b} graus"),
            format!(
                "(em P e em Q), têm o lado maior igual, AB = AD, e os mesmos ângulos ({ANGULO_RETO}, {ANGULO} e {a} graus)"
            ),
            format!("de frente para o ângulo de {a} graus"),
            "AP = DQ".to_string(),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-reta", J, 1, Some("e-esquece-o-angulo-reto")),
                ],
            ),
            ("b", &[("b-triangulos", J, 1, Some("e-um-angulo-so"))]),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q6: a fração gêmea
// ---------------------------------------------------------------------------------------------------------------

/// Escreve `n` duas vezes seguidas, lado a lado.
fn duas_vezes(n: i64) -> i64 {
    numero_de(&[algarismos(n), algarismos(n)].concat())
}

/// A gêmea da fração `n/d`: o numerador e o denominador escritos duas vezes.
fn gemea(n: i64, d: i64) -> Fr {
    Fr::novo(duas_vezes(n), duas_vezes(d))
}

/// O fator por que escrever duas vezes multiplica um número de `n` algarismos: `10^n + 1` (11 para 1 algarismo, 101 para
/// 2).
fn fator(n: i64) -> i64 {
    10_i64.pow(quantidade_de_algarismos(n) as u32) + 1
}

#[test]
fn q6_fracao_gemea() {
    const NUMERADOR: i64 = 4;
    const DENOMINADOR: i64 = 13;
    /// O exemplo do enunciado, com a mesma quantidade de algarismos nos dois termos.
    const EXEMPLO: (i64, i64) = (27, 38);
    let q = questao(6);

    // (a) A gêmea de 4/13 é 44/1313, e a fração que leva 4/13 até ela é 11/101: 44 = 4 × 11 e 1313 = 13 × 101.
    let g = gemea(NUMERADOR, DENOMINADOR);
    assert_eq!(duas_vezes(NUMERADOR), 44);
    assert_eq!(duas_vezes(DENOMINADOR), 1313);
    assert_eq!(duas_vezes(NUMERADOR), NUMERADOR * fator(NUMERADOR));
    assert_eq!(duas_vezes(DENOMINADOR), DENOMINADOR * fator(DENOMINADOR));
    let por_quanto = g / Fr::novo(NUMERADOR, DENOMINADOR);
    assert_eq!(por_quanto, Fr::novo(fator(NUMERADOR), fator(DENOMINADOR)));
    assert_ne!(por_quanto, Fr::de(1), "a gêmea de 4/13 não é igual a ela");
    // O exemplo do enunciado: a gêmea de 27/38 vale o mesmo que 27/38 (os dois termos têm 2 algarismos).
    assert_eq!(gemea(EXEMPLO.0, EXEMPLO.1), Fr::novo(EXEMPLO.0, EXEMPLO.1));
    // Erros: acha que é sempre igual (fator 1) e o fator invertido.
    let e_gemea_e_igual = Fr::de(1);
    let e_inverte_os_fatores = Fr::de(1) / por_quanto;

    confere_item_numerico(
        &q,
        "a",
        por_quanto.numero(),
        erros_com_valor(&[
            ("e-gemea-e-igual", e_gemea_e_igual),
            ("e-inverte-os-fatores", e_inverte_os_fatores),
        ]),
        &[
            &format!("{}/{}", EXEMPLO.0, EXEMPLO.1),
            &format!("{}/{}", duas_vezes(EXEMPLO.0), duas_vezes(EXEMPLO.1)),
            &format!(
                "a gêmea de {NUMERADOR}/{DENOMINADOR} é {}/{}",
                duas_vezes(NUMERADOR),
                duas_vezes(DENOMINADOR)
            ),
        ],
    );
    confere_solucao_do_item(
        ID,
        6,
        "a",
        &[
            format!(
                "{} = {NUMERADOR} × {}",
                duas_vezes(NUMERADOR),
                fator(NUMERADOR)
            ),
            format!(
                "{} = {DENOMINADOR} × {}",
                duas_vezes(DENOMINADOR),
                fator(DENOMINADOR)
            ),
            format!(
                "{}/{} = ({NUMERADOR} × {})/({DENOMINADOR} × {}) = {NUMERADOR}/{DENOMINADOR} × {}",
                duas_vezes(NUMERADOR),
                duas_vezes(DENOMINADOR),
                fator(NUMERADOR),
                fator(DENOMINADOR),
                por_quanto.texto()
            ),
        ],
    );

    // (b) Cenário: as 90 × 9 = 810 frações com numerador de 10 a 99 e denominador de 1 a 9. A gêmea é inteira em 23.
    let numeradores: Vec<i64> = (10..=99).collect();
    let denominadores: Vec<i64> = (1..=9).collect();
    let todas: Vec<(i64, i64)> = numeradores
        .iter()
        .flat_map(|&n| denominadores.iter().map(move |&d| (n, d)))
        .collect();
    assert_eq!(todas.len(), 810);
    let inteiras: Vec<(i64, i64)> = todas
        .iter()
        .copied()
        .filter(|&(n, d)| gemea(n, d).d == 1)
        .collect();
    let b = inteiras.len() as i64;
    let valores: BTreeSet<i64> = inteiras.iter().map(|&(n, d)| gemea(n, d).n).collect();
    // O exemplo do item: 33/3 e 11/1 têm gêmeas inteiras e valem o mesmo número (contam duas vezes).
    assert!(inteiras.contains(&(33, 3)) && inteiras.contains(&(11, 1)));
    assert_eq!(Fr::novo(33, 3), Fr::novo(11, 1));
    // Segundo caminho: a gêmea é a fração vezes 101/11, e é inteira só se o numerador é múltiplo de 11 vezes o
    // denominador (101 é primo com tudo o que aparece em 11 vezes um denominador de 1 a 9). Conta por denominador.
    let primos_do_denominador: BTreeSet<i64> = denominadores
        .iter()
        .flat_map(|&d| fatoracao(11 * d))
        .collect();
    assert_eq!(
        primos_do_denominador.iter().copied().collect::<Vec<_>>(),
        [2, 3, 5, 7, 11]
    );
    assert!(primos_do_denominador.iter().all(|p| fator(10) % p != 0));
    assert_eq!(fator(10), 101);
    assert_eq!(fator(1), 11);
    let multiplos = |d: i64| -> Vec<i64> {
        numeradores
            .iter()
            .copied()
            .filter(|n| n % (11 * d) == 0)
            .collect()
    };
    let por_denominador: Vec<i64> = denominadores
        .iter()
        .map(|&d| multiplos(d).len() as i64)
        .collect();
    assert_eq!(por_denominador.iter().sum::<i64>(), b);
    // Erros: todo numerador múltiplo de 11 com cada denominador; e os valores inteiros diferentes.
    let e_so_olha_o_numerador = multiplos(1).len() as i64 * denominadores.len() as i64;
    let e_conta_os_valores = valores.len() as i64;

    let enunciado_b = &itens(&q)[1].enunciado;
    for trecho in [
        "numerador de dois algarismos e denominador de um algarismo".to_string(),
        "33/3 e 11/1, por exemplo, são duas frações".to_string(),
    ] {
        assert!(
            enunciado_b.contains(&trecho),
            "o item (b) não cita `{trecho}`"
        );
    }
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-so-olha-o-numerador", e_so_olha_o_numerador),
            ("e-conta-os-valores", e_conta_os_valores),
        ]),
        &[],
    );
    confere_resposta_fora_dos_dados(&q, "b", b);
    let nomes_dos_multiplos = |d: i64| lista(&multiplos(d), "e");
    // Do denominador 5 em diante só o próprio 11 × denominador cabe entre 10 e 99: um numerador cada.
    let unicos_de_5_a_9: Vec<i64> = (5..=9).map(|d| so_um(multiplos(d))).collect();
    confere_solucao_do_item(
        ID,
        6,
        "b",
        &[
            format!("{} = {b} frações", unidos(&por_denominador, " + ")),
            format!(
                "Denominador 1: os múltiplos de 11 de dois algarismos, de {} a {}, dão {} frações",
                multiplos(1)[0],
                multiplos(1)[8],
                por_denominador[0]
            ),
            format!(
                "os múltiplos de 22 ({}) dão {}",
                nomes_dos_multiplos(2),
                por_denominador[1]
            ),
            format!("{} dão {}", nomes_dos_multiplos(3), por_denominador[2]),
            format!("{} dão {}", nomes_dos_multiplos(4), por_denominador[3]),
            format!(
                "Denominadores 5, 6, 7, 8 e 9: {}, uma fração para cada",
                lista(&unicos_de_5_a_9, "e")
            ),
            "101 não é múltiplo de 2, 3, 5, 7 nem 11".to_string(),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-fatores", J, 1, Some("e-gemea-e-igual")),
                ],
            ),
            (
                "b",
                &[
                    ("b-resposta", R, 1, None),
                    ("b-divisor", J, 1, Some("e-so-olha-o-numerador")),
                ],
            ),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q7: o quadro de contas
// ---------------------------------------------------------------------------------------------------------------

/// Uma casa do quadro, como (linha, coluna) de 0.
type Casa = (usize, usize);

const LINHAS: usize = 3;
const COLUNAS: usize = 5;

/// O quadro do enunciado, de cima para baixo.
const QUADRO: [[i64; COLUNAS]; LINHAS] =
    [[31, 13, 18, 12, 30], [5, 4, 41, 10, 6], [45, 9, 51, 15, 36]];
/// A largada: a casa do 9, na linha de baixo, 2ª coluna.
const LARGADA: Casa = (2, 1);
/// O número de contas do percurso: 15 números, de 3 em 3 (o 1º e o 2º dão o 3º, e assim por diante).
const CONTAS: usize = (LINHAS * COLUNAS - 1) / 2;

/// As casas vizinhas de `c`: as que têm um lado ou um canto em comum.
fn vizinhas(c: Casa) -> Vec<Casa> {
    let mut v = Vec::new();
    for linha in c.0.saturating_sub(1)..=(c.0 + 1).min(LINHAS - 1) {
        for coluna in c.1.saturating_sub(1)..=(c.1 + 1).min(COLUNAS - 1) {
            if (linha, coluna) != c {
                v.push((linha, coluna));
            }
        }
    }
    v
}

fn numero(c: Casa) -> i64 {
    QUADRO[c.0][c.1]
}

/// Os sinais da conta `x ? p = r` que dão `r`, na ordem `+`, `−`, `×`, `÷` (o 1º número antes do sinal).
fn sinais(x: i64, p: i64, r: i64) -> Vec<char> {
    let mut v = Vec::new();
    if x + p == r {
        v.push('+');
    }
    if x - p == r {
        v.push('−');
    }
    if x * p == r {
        v.push('×');
    }
    if p != 0 && x % p == 0 && x / p == r {
        v.push('÷');
    }
    v
}

/// A conta `x ? p = r` cumpre a regra: algum sinal dá `r`, e `r` é inteiro positivo.
fn conta_vale(x: i64, p: i64, r: i64) -> bool {
    r > 0 && !sinais(x, p, r).is_empty()
}

/// Todos os percursos que partem da largada e passam uma vez por cada casa, sempre de casa para vizinha.
fn todos_os_percursos() -> Vec<Vec<Casa>> {
    fn avanca(percurso: &mut Vec<Casa>, achadas: &mut Vec<Vec<Casa>>) {
        if percurso.len() == LINHAS * COLUNAS {
            achadas.push(percurso.clone());
            return;
        }
        let atual = *percurso.last().expect("percurso com a largada");
        for v in vizinhas(atual) {
            if !percurso.contains(&v) {
                percurso.push(v);
                avanca(percurso, achadas);
                percurso.pop();
            }
        }
    }
    let mut achadas = Vec::new();
    avanca(&mut vec![LARGADA], &mut achadas);
    achadas
}

/// O percurso cumpre a regra: o 1º e o 2º dão o 3º, o 3º e o 4º dão o 5º, e assim até o 15º.
fn cumpre_a_regra(percurso: &[Casa]) -> bool {
    (0..CONTAS).all(|k| {
        conta_vale(
            numero(percurso[2 * k]),
            numero(percurso[2 * k + 1]),
            numero(percurso[2 * k + 2]),
        )
    })
}

/// A busca que corta pela regra a cada resultado posto: devolve os percursos completos que achou e quantas casas pôs (os
/// passos da busca, contando a largada).
fn busca_cortando_pela_regra() -> (Vec<Vec<Casa>>, usize) {
    fn avanca(percurso: &mut Vec<Casa>, achadas: &mut Vec<Vec<Casa>>, passos: &mut usize) {
        if percurso.len() == LINHAS * COLUNAS {
            achadas.push(percurso.clone());
            return;
        }
        let atual = *percurso.last().expect("percurso com a largada");
        for v in vizinhas(atual) {
            if percurso.contains(&v) {
                continue;
            }
            percurso.push(v);
            *passos += 1;
            // Um resultado acabou de entrar (a posição é ímpar a partir da 3ª): a conta tem de valer.
            let n = percurso.len();
            if n < 3
                || n.is_multiple_of(2)
                || conta_vale(
                    numero(percurso[n - 3]),
                    numero(percurso[n - 2]),
                    numero(percurso[n - 1]),
                )
            {
                avanca(percurso, achadas, passos);
            }
            percurso.pop();
        }
    }
    let (mut achadas, mut passos) = (Vec::new(), 1);
    avanca(&mut vec![LARGADA], &mut achadas, &mut passos);
    (achadas, passos)
}

/// Os números do percurso, na ordem.
fn numeros_do_percurso(percurso: &[Casa]) -> Vec<i64> {
    percurso.iter().map(|&c| numero(c)).collect()
}

/// O percurso escrito como contas: `x ? p = r`, com o primeiro sinal que serve.
fn contas_do_percurso(numeros: &[i64]) -> Vec<String> {
    (0..CONTAS)
        .map(|k| {
            let (x, p, r) = (numeros[2 * k], numeros[2 * k + 1], numeros[2 * k + 2]);
            format!("{x} {} {p} = {r}", sinais(x, p, r)[0])
        })
        .collect()
}

#[test]
fn q7_quadro_de_contas() {
    let q = questao(7);

    // A figura: 3 linhas de 5 números em casas de 4 colunas, a largada entre colchetes; igual a QUADRO e à largada.
    let figura = figura_da(&q);
    let g = grade(figura);
    assert_eq!(g.len(), LINHAS);
    assert!(g.iter().all(|l| l.len() <= 40));
    let mut lido = [[0_i64; COLUNAS]; LINHAS];
    let mut largada_lida = None;
    for (i, linha) in g.iter().enumerate() {
        for (j, casa) in linha.chunks(4).enumerate() {
            let texto: String = casa.iter().collect();
            if texto.contains('[') {
                largada_lida = Some((i, j));
            }
            lido[i][j] = texto
                .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())
                .parse()
                .unwrap_or_else(|_| panic!("casa ({i}, {j}): `{texto}`"));
        }
    }
    assert_eq!(lido, QUADRO);
    assert_eq!(largada_lida, Some(LARGADA));
    // Os 15 números são diferentes (o número identifica a casa).
    let todos: BTreeSet<i64> = QUADRO.iter().flatten().copied().collect();
    assert_eq!(todos.len(), LINHAS * COLUNAS);

    // Cenário: todos os percursos que passam uma vez por cada casa a partir da largada; exatamente um cumpre a regra.
    let percursos = todos_os_percursos();
    assert_eq!(percursos.len(), 4410);
    let percurso = so_um(percursos.iter().filter(|p| cumpre_a_regra(p)).collect());
    let numeros = numeros_do_percurso(percurso);
    assert_eq!(numeros[0], numero(LARGADA));
    // Segundo caminho: a busca que corta pela regra a cada resultado acha o mesmo percurso, com bem menos passos.
    let (achadas, passos) = busca_cortando_pela_regra();
    assert_eq!(achadas.len(), 1);
    assert_eq!(&achadas[0], percurso);
    // O tamanho do espaço da busca que corta: 175 casas postas (a largada e mais 174), contra os 4410 percursos completos
    // da enumeração.
    assert_eq!(passos, 175);

    // Os papéis: os resultados são os números nas posições 3, 5, ..., 15; os parceiros, nas posições 2, 4, ..., 14.
    let resultados: Vec<i64> = (1..=CONTAS).map(|k| numeros[2 * k]).collect();
    let parceiros: Vec<i64> = (0..CONTAS).map(|k| numeros[2 * k + 1]).collect();
    assert_eq!((resultados.len(), parceiros.len()), (CONTAS, CONTAS));
    let a = *numeros.last().expect("percurso");
    let b: i64 = resultados.iter().sum();

    // Erros: o maior número do quadro; a soma com a largada; a soma dos parceiros.
    let e_o_maior_fecha = *todos.iter().max().expect("quadro");
    let e_largada_e_resultado = b + numeros[0];
    let e_soma_os_parceiros: i64 = parceiros.iter().sum();

    let dados = [
        format!("a linha de cima tem {}", lista(&QUADRO[0], "e")),
        format!("a linha do meio tem {}", lista(&QUADRO[1], "e")),
        format!("a linha de baixo tem {}", lista(&QUADRO[2], "e")),
        format!(
            "A largada é o {}, na linha de baixo, {}ª coluna",
            numero(LARGADA),
            LARGADA.1 + 1
        ),
        format!("um quadro de {LINHAS} linhas e {COLUNAS} colunas"),
        format!("cada uma das {} casas", LINHAS * COLUNAS),
    ];
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-o-maior-fecha", e_o_maior_fecha)]),
        &dados,
    );
    // O último número é um dos números do quadro, então não há `confere_resposta_fora_dos_dados` no item (a).
    assert!(todos.contains(&a));
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-largada-e-resultado", e_largada_e_resultado),
            ("e-soma-os-parceiros", e_soma_os_parceiros),
        ]),
        &[],
    );
    confere_resposta_fora_dos_dados(&q, "b", b);

    // (c) O 31 não é parceiro: não é parceiro no percurso, e, como está num canto, nenhum par ordenado de vizinhas dele
    // (o número de antes e o resultado) tem uma conta com o 31 em 2º lugar.
    let casa_do_31 = (0..LINHAS)
        .flat_map(|i| (0..COLUNAS).map(move |j| (i, j)))
        .find(|&c| numero(c) == a)
        .expect("o 31 está no quadro");
    assert_eq!(casa_do_31, (0, 0), "o 31 está num canto");
    assert!(!parceiros.contains(&a));
    let vizinhos_do_31 = vizinhas(casa_do_31);
    assert_eq!(vizinhos_do_31.len(), 3);
    let mut numeros_vizinhos: Vec<i64> = vizinhos_do_31.iter().map(|&c| numero(c)).collect();
    numeros_vizinhos.sort_by(|x, y| y.cmp(x));
    let pares: Vec<(i64, i64)> = numeros_vizinhos
        .iter()
        .flat_map(|&antes| numeros_vizinhos.iter().map(move |&depois| (antes, depois)))
        .filter(|(antes, depois)| antes != depois)
        .collect();
    assert_eq!(
        pares.len(),
        numeros_vizinhos.len() * (numeros_vizinhos.len() - 1)
    );
    assert!(
        pares
            .iter()
            .all(|&(antes, depois)| sinais(antes, a, depois).is_empty())
    );
    // As contas da solução, uma a uma: com cada vizinha antes do 31, o resultado das quatro contas não é nenhuma vizinha, e
    // a divisão nunca é exata.
    let mut contas_do_31 = Vec::new();
    for &antes in &numeros_vizinhos {
        assert_ne!(antes % a, 0, "a divisão por {a} é exata");
        for (sinal, resultado) in [('+', antes + a), ('−', antes - a), ('×', antes * a)] {
            assert!(!numeros_vizinhos.contains(&resultado));
            // O menos tipográfico (U+2212) escreve o resultado negativo, como a solução.
            contas_do_31.push(format!("{antes} {sinal} {a} = {resultado}").replace('-', "−"));
        }
    }
    assert_eq!(contas_do_31.len(), 3 * numeros_vizinhos.len());

    // As contas da solução vêm do percurso.
    let contas = contas_do_percurso(&numeros);
    confere_solucao_do_item(
        ID,
        7,
        "a",
        &[
            format!(
                "a partir da largada {}, é: {}",
                numeros[0],
                juntar(&contas, "e")
            ),
            format!("termina no {a}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        7,
        "b",
        &[
            format!(
                "são os números que saem das contas: {}",
                lista(&resultados, "e")
            ),
            format!("A largada, {}, não é resultado", numeros[0]),
            format!("{} = {b}", unidos(&resultados, " + ")),
        ],
    );
    confere_solucao_do_item(
        ID,
        7,
        "c",
        &[
            format!("as vizinhas dele são {}", lista(&numeros_vizinhos, "e")),
            format!("Conferindo as contas com cada vizinha antes do {a}: {}", {
                let por_vizinha: Vec<String> = numeros_vizinhos
                    .iter()
                    .map(|v| {
                        contas_do_31
                            .iter()
                            .filter(|c| c.starts_with(&format!("{v} ")))
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .collect();
                por_vizinha.join("; ")
            }),
            format!("nenhum resultado é {}", lista(&numeros_vizinhos, "ou")),
        ],
    );
    confere_criterios_dos_itens(
        &q,
        &[
            (
                "a",
                &[
                    ("a-resposta", R, 1, None),
                    ("a-caminho", J, 1, Some("e-o-maior-fecha")),
                ],
            ),
            (
                "b",
                &[
                    ("b-resposta", R, 1, None),
                    ("b-papeis", J, 1, Some("e-largada-e-resultado")),
                ],
            ),
            ("c", &[("c-canto", J, 1, Some("e-testa-uma-conta"))]),
        ],
    );
}
