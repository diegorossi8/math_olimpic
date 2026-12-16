//! Questões 1 a 3: os carimbos do cartão (somas e valores diferentes), o relógio da escola (marcas e restos) e as
//! trilhas de placas (múltiplos e divisores).

use std::collections::BTreeSet;

use crate::comum::aulas::{erros_com_valor, inteiro, juntar, lista, so_um, unidos};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item,
};
use crate::comum::figuras::figura_da;
use crate::{ID, celulas, questao};

// ---------------------------------------------------------------------------------------------------------------
// q1: os carimbos do cartão
// ---------------------------------------------------------------------------------------------------------------

/// Os valores dos cinco carimbos, na ordem de `NOMES`: sol, lua, estrela, nuvem e raio.
type Valores = [i64; 5];

#[test]
fn q1_carimbos_do_cartao() {
    const NOMES: [&str; 5] = ["sol", "lua", "estrela", "nuvem", "raio"];
    const LETRAS: [&str; 5] = ["S", "L", "E", "N", "R"];
    // As três linhas do cartão, de cima para baixo (a figura do JSON tem também a linha das somas).
    const CARTAO: [[&str; 4]; 3] = [
        ["S", "L", "E", "R"],
        ["S", "L", "N", "N"],
        ["L", "S", "S", "L"],
    ];
    const SOMAS: [i64; 4] = [20, 19, 28, 24];
    const MENOR: i64 = 6;
    const MAIOR: i64 = 11;
    let q = questao(1);

    // A figura do JSON é a do cartão: três linhas de letras e, embaixo, as somas.
    let figura = celulas(figura_da(&q));
    assert_eq!(figura.len(), CARTAO.len() + 1);
    for (linha, esperada) in figura.iter().zip(CARTAO) {
        assert_eq!(*linha, esperada.to_vec());
    }
    let somas_da_figura: Vec<i64> = figura[CARTAO.len()]
        .iter()
        .map(|s| s.parse().expect("soma"))
        .collect();
    assert_eq!(somas_da_figura, SOMAS);

    // Cenário: cada carimbo vale um inteiro de 6 a 11 (6⁵ = 7776 jeitos). Com valores diferentes são 720 casos, e só
    // um deles cumpre as quatro somas. Sem exigir valores diferentes, cumprem exatamente dois: o segundo é o que
    // alimenta o erro de repetir um valor.
    let posicao = |letra: &str| {
        LETRAS
            .iter()
            .position(|l| *l == letra)
            .expect("letra do cartão")
    };
    let soma_da_coluna =
        |v: &Valores, c: usize| -> i64 { CARTAO.iter().map(|linha| v[posicao(linha[c])]).sum() };
    let cumpre = |v: &Valores| (0..SOMAS.len()).all(|c| soma_da_coluna(v, c) == SOMAS[c]);
    let diferentes = |v: &Valores| BTreeSet::from(*v).len() == v.len();
    let (mut casos, mut casos_diferentes) = (0, 0);
    let mut cumprem: Vec<Valores> = Vec::new();
    for s in MENOR..=MAIOR {
        for l in MENOR..=MAIOR {
            for e in MENOR..=MAIOR {
                for n in MENOR..=MAIOR {
                    for r in MENOR..=MAIOR {
                        let v = [s, l, e, n, r];
                        casos += 1;
                        casos_diferentes += usize::from(diferentes(&v));
                        if cumpre(&v) {
                            cumprem.push(v);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(casos, 6_usize.pow(5));
    assert_eq!(casos_diferentes, 720);
    assert_eq!(cumprem.len(), 2);
    let valores = so_um(cumprem.iter().filter(|v| diferentes(v)).copied().collect());
    let repetido = so_um(cumprem.iter().filter(|v| !diferentes(v)).copied().collect());
    let [sol, lua, estrela, nuvem, raio] = valores;
    let sem_carimbo: i64 = so_um((MENOR..=MAIOR).filter(|n| !valores.contains(n)).collect());

    // (a) o sol. Segundo caminho: as duas primeiras colunas juntas têm 3 sóis e 3 luas.
    let a = sol;
    let somas_das_duas = SOMAS[0] + SOMAS[1];
    assert_eq!(somas_das_duas % 3, 0);
    let par = somas_das_duas / 3;
    assert_eq!(SOMAS[0] - par, sol);
    // (b) o raio. Segundo caminho: a lua sai do par; entre os valores que sobram só um par soma estrela + nuvem; e
    // raio + nuvem diz qual das duas posições da nuvem deixa o raio com valor novo.
    assert_eq!(par - sol, lua);
    let estrela_mais_nuvem = SOMAS[2] - sol;
    let sobram: Vec<i64> = (MENOR..=MAIOR).filter(|n| *n != sol && *n != lua).collect();
    let pares: Vec<(i64, i64)> = sobram
        .iter()
        .flat_map(|&x| sobram.iter().map(move |&y| (x, y)))
        .filter(|&(x, y)| x < y && x + y == estrela_mais_nuvem)
        .collect();
    assert_eq!(so_um(pares), (nuvem.min(estrela), nuvem.max(estrela)));
    let raio_mais_nuvem = SOMAS[3] - lua;
    let raios: Vec<(i64, i64)> = [nuvem, estrela]
        .iter()
        .map(|&n| (n, raio_mais_nuvem - n))
        .collect();
    assert_eq!(
        so_um(raios.iter().filter(|r| r.1 != sol).collect()),
        &(nuvem, raio)
    );
    let b = raio;
    // Erro de (b) e de (c): o outro cenário, com o raio igual ao sol.
    assert_eq!(repetido[4], repetido[0]);
    assert_eq!(repetido[0], sol);
    let e_repete_no_raio = repetido[4];
    let e_repete_na_soma: i64 = repetido.iter().sum();
    // (c) a soma de um carimbo de cada.
    let c: i64 = valores.iter().sum();
    // Erros: dividir a primeira soma por 2, tomar a diferença das duas primeiras somas como o valor do sol e somar as
    // quatro somas (que contam as 12 casas do cartão).
    assert_eq!(SOMAS[0] % 2, 0);
    let e_esquece_a_lua = SOMAS[0] / 2;
    let e_diferenca_e_o_valor = SOMAS[0] - SOMAS[1];
    let e_soma_o_cartao: i64 = SOMAS.iter().sum();
    let casas_do_cartao: i64 = CARTAO.iter().flatten().map(|l| valores[posicao(l)]).sum();
    assert_eq!(e_soma_o_cartao, casas_do_cartao);

    let coluna = |c: usize| {
        let nomes: Vec<String> = CARTAO
            .iter()
            .map(|linha| NOMES[posicao(linha[c])].to_string())
            .collect();
        juntar(&nomes, "e")
    };
    let dados = [
        format!("de {MENOR} a {MAIOR}"),
        "dois carimbos nunca valem o mesmo número".to_string(),
        "um cartão de três linhas e quatro colunas".to_string(),
        format!("a primeira coluna tem {}", coluna(0)),
        format!("a segunda, {}", coluna(1)),
        format!("a terceira, {}", coluna(2)),
        format!("a quarta, {}", coluna(3)),
        format!(
            "As somas escritas embaixo das colunas são {}",
            lista(&SOMAS, "e")
        ),
    ];
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-esquece-a-lua", e_esquece_a_lua),
            ("e-diferenca-e-o-valor", e_diferenca_e_o_valor),
        ]),
        &dados,
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-repete-valor", e_repete_no_raio)]),
        &dados,
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-soma-o-cartao", e_soma_o_cartao),
            ("e-repete-valor", e_repete_na_soma),
        ]),
        &dados,
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        1,
        "a",
        &[
            format!("{} + {} = {somas_das_duas}", SOMAS[0], SOMAS[1]),
            format!("sol + lua = {par}"),
            format!("{} − {par} = {sol}", SOMAS[0]),
        ],
    );
    confere_solucao_do_item(
        ID,
        1,
        "b",
        &[
            format!("{par} − {sol} = {lua}"),
            format!(
                "estrela + nuvem = {} − {sol} = {estrela_mais_nuvem}",
                SOMAS[2]
            ),
            format!(
                "Entre {}, os valores que ainda sobram, só {} e {} somam {estrela_mais_nuvem}",
                lista(&sobram, "e"),
                nuvem.min(estrela),
                nuvem.max(estrela)
            ),
            format!("raio + nuvem = {} − {lua} = {raio_mais_nuvem}", SOMAS[3]),
            format!("se a nuvem valesse {estrela}, o raio valeria {sol}"),
            format!("a nuvem vale {nuvem}, a estrela vale {estrela} e o raio vale {raio}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        1,
        "c",
        &[
            format!(
                "Os valores são {} (o {sem_carimbo} não é valor",
                lista(&valores, "e")
            ),
            format!("{} = {c}", unidos(&valores, " + ")),
        ],
    );

    confere_criterios_da_questao(
        ID,
        1,
        &[
            ("a-resposta", R, 2, None),
            ("a-colunas", J, 4, Some("e-esquece-a-lua")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-par", J, 3, None),
            ("b-diferentes", J, 2, Some("e-repete-valor")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-estrela", J, 3, Some("e-repete-valor")),
            ("c-soma", J, 2, Some("e-soma-o-cartao")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q2: o relógio da escola
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cor {
    Preta,
    Cinza,
    Branca,
}

#[test]
fn q2_marcas_do_relogio() {
    const MARCAS: i64 = 60;
    const PRETA: i64 = 15;
    const CINZA: i64 = 5;
    const ORDEM_EM_B: i64 = 25;
    const ANDA_EM_C: i64 = 100;
    let q = questao(2);
    let cor = |m: i64| {
        if m % PRETA == 0 {
            Cor::Preta
        } else if m % CINZA == 0 {
            Cor::Cinza
        } else {
            Cor::Branca
        }
    };

    // Cenário: as 60 marcas, uma por minuto, cada uma com a sua cor.
    let minutos: Vec<i64> = (0..MARCAS).collect();
    assert_eq!(minutos.len() as i64, MARCAS);
    let brancas: Vec<i64> = minutos
        .iter()
        .copied()
        .filter(|&m| cor(m) == Cor::Branca)
        .collect();
    let pretas = minutos.iter().filter(|&&m| cor(m) == Cor::Preta).count() as i64;
    let cinzas = minutos.iter().filter(|&&m| cor(m) == Cor::Cinza).count() as i64;
    let multiplos_de_5 = MARCAS / CINZA;
    assert_eq!(
        (pretas, cinzas),
        (MARCAS / PRETA, multiplos_de_5 - MARCAS / PRETA)
    );
    assert_eq!(brancas[0], 1, "a primeira marca branca é a do minuto 1");
    // Cada bloco de 5 minutos que começa num múltiplo de 5 tem a mesma quantidade de marcas brancas.
    let por_bloco: i64 = so_um(
        (0..MARCAS / CINZA)
            .map(|k| brancas.iter().filter(|&&m| m / CINZA == k).count() as i64)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    );

    // (a) as marcas brancas. Segundo caminho: 60 menos os múltiplos de 5.
    let a = brancas.len() as i64;
    assert_eq!(a, MARCAS - multiplos_de_5);
    let e_esquece_as_cinzas = MARCAS - pretas;
    let e_pretas_duas_vezes = MARCAS - multiplos_de_5 - pretas;

    // (b) o minuto da 25ª marca branca. Segundo caminho: 25 = 6 × 4 + 1 dá 6 blocos inteiros e a 1ª branca do seguinte.
    let b = brancas[ORDEM_EM_B as usize - 1];
    let (blocos, resto) = (ORDEM_EM_B / por_bloco, ORDEM_EM_B % por_bloco);
    assert!(resto > 0);
    assert_eq!(b, blocos * CINZA + resto);
    let e_conta_todas = ORDEM_EM_B;
    let e_esquece_o_resto = blocos * CINZA;

    // (c) o ponteiro anda 100 minutos, um a um, passando pelo 12. Segundo caminho: o resto da divisão por 60 e a
    // ordem pelos blocos.
    let mut ponteiro = b;
    let mut voltas = 0;
    for _ in 0..ANDA_EM_C {
        ponteiro = (ponteiro + 1) % MARCAS;
        voltas += i64::from(ponteiro == 0);
    }
    assert_eq!(cor(ponteiro), Cor::Branca);
    let ordem = brancas
        .iter()
        .position(|&m| m == ponteiro)
        .expect("marca branca") as i64
        + 1;
    assert_eq!(ponteiro, (b + ANDA_EM_C) % MARCAS);
    assert_eq!(voltas, (b + ANDA_EM_C) / MARCAS);
    let (blocos_antes, resto_no_bloco) = (ponteiro / CINZA, ponteiro % CINZA);
    assert_eq!(ordem, blocos_antes * por_bloco + resto_no_bloco);
    let c = ordem;
    // Erros: andar 100 marcas brancas em vez de 100 minutos (a 25ª e depois 100 pelas 48) e dar o minuto.
    let brancas_n = brancas.len() as i64;
    let e_anda_em_brancas = (ORDEM_EM_B + ANDA_EM_C - 1) % brancas_n + 1;
    assert_eq!(e_anda_em_brancas, ORDEM_EM_B + ANDA_EM_C - 2 * brancas_n);
    let e_minuto = ponteiro;

    let dados = [
        format!("tem {MARCAS} marcas"),
        format!(
            "a marca do 12 é a do minuto 0 e a última é a do minuto {}",
            MARCAS - 1
        ),
        format!("múltiplos de {PRETA} (o 0 é um deles) são pretas"),
        format!("múltiplos de {CINZA} são cinzas"),
        format!("A primeira marca branca é a do minuto {}", brancas[0]),
    ];
    let dados: Vec<&str> = dados.iter().map(String::as_str).collect();
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-esquece-as-cinzas", e_esquece_as_cinzas),
            ("e-pretas-duas-vezes", e_pretas_duas_vezes),
        ]),
        &dados,
    );
    let ordem_em_b = format!("a {ORDEM_EM_B}ª marca branca");
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-conta-todas", e_conta_todas),
            ("e-esquece-o-resto", e_esquece_o_resto),
        ]),
        &[dados.as_slice(), &[ordem_em_b.as_str()]].concat(),
    );
    let anda = format!("anda {ANDA_EM_C} minutos, sempre no sentido horário");
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-anda-em-brancas", e_anda_em_brancas),
            ("e-minuto", e_minuto),
        ]),
        &[dados.as_slice(), &[ordem_em_b.as_str(), anda.as_str()]].concat(),
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        2,
        "a",
        &[
            format!(
                "Dos minutos 0 a {}, {multiplos_de_5} são múltiplos de 5",
                MARCAS - 1
            ),
            format!("{pretas} deles são múltiplos de {PRETA}"),
            format!("{cinzas} são as cinzas"),
            format!("{MARCAS} − {multiplos_de_5} = {a} marcas brancas"),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "b",
        &[
            format!("tem {por_bloco} marcas brancas"),
            format!("{ORDEM_EM_B} = {blocos} × {por_bloco} + {resto}"),
            format!(
                "dos minutos 0 a {}, têm {} marcas brancas",
                blocos * CINZA - 1,
                blocos * por_bloco
            ),
            format!("no minuto {b}"),
        ],
    );
    confere_solucao_do_item(
        ID,
        2,
        "c",
        &[
            format!("{b} + {ANDA_EM_C} = {}", b + ANDA_EM_C),
            format!("{} − {voltas} × {MARCAS} = {ponteiro}", b + ANDA_EM_C),
            format!(
                "{blocos_antes} blocos inteiros (minutos 0 a {}), com {blocos_antes} × {por_bloco} = {} marcas brancas",
                blocos_antes * CINZA - 1,
                blocos_antes * por_bloco
            ),
            format!("é a {ordem}ª"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        2,
        &[
            ("a-resposta", R, 2, None),
            ("a-tipos", J, 4, Some("e-pretas-duas-vezes")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-blocos", J, 3, Some("e-conta-todas")),
            ("b-divisao", J, 2, Some("e-esquece-o-resto")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-volta", J, 3, Some("e-anda-em-brancas")),
            ("c-ordem", J, 2, Some("e-minuto")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q3: as trilhas de placas
// ---------------------------------------------------------------------------------------------------------------

/// De duas placas vizinhas, o número de uma é múltiplo do número da outra.
fn combinam(a: i64, b: i64) -> bool {
    a % b == 0 || b % a == 0
}

/// Todas as trilhas (filas de placas diferentes em que as vizinhas combinam) que se montam com `placas`, inclusive as de
/// uma placa só, cada uma lida da esquerda para a direita.
fn trilhas(placas: &[i64]) -> Vec<Vec<i64>> {
    fn estende(placas: &[i64], atual: &mut Vec<i64>, todas: &mut Vec<Vec<i64>>) {
        todas.push(atual.clone());
        let ultima = *atual.last().expect("trilha");
        for &p in placas {
            if !atual.contains(&p) && combinam(ultima, p) {
                atual.push(p);
                estende(placas, atual, todas);
                atual.pop();
            }
        }
    }
    let mut todas = Vec::new();
    for &p in placas {
        estende(placas, &mut vec![p], &mut todas);
    }
    todas
}

/// `t` é uma trilha de `placas`: placas da coleção, sem repetir, e as vizinhas combinam.
fn e_trilha(t: &[i64], placas: &[i64]) -> bool {
    t.iter().all(|p| placas.contains(p))
        && t.iter().collect::<BTreeSet<_>>().len() == t.len()
        && t.windows(2).all(|j| combinam(j[0], j[1]))
}

#[test]
fn q3_trilha_de_placas() {
    const PRIMEIRA: i64 = 2;
    const ULTIMA: i64 = 12;
    const INICIO: i64 = 9;
    const FIM: i64 = 10;
    // Trilhas de exemplo do enunciado e da solução, conferidas abaixo contra a força bruta.
    const EXEMPLO_A: [i64; 5] = [9, 3, 6, 2, 10];
    const EXEMPLO_C: [i64; 9] = [5, 10, 2, 8, 4, 12, 6, 3, 9];
    let q = questao(3);
    let placas: Vec<i64> = (PRIMEIRA..=ULTIMA).collect();

    // Cenário: a busca em profundidade acha as 473 trilhas possíveis (as de uma placa só entram na conta).
    let todas = trilhas(&placas);
    assert_eq!(todas.len(), 473);
    let vizinhas = |p: i64| -> Vec<i64> {
        placas
            .iter()
            .copied()
            .filter(|&x| x != p && combinam(p, x))
            .collect()
    };

    // (a) e (b): as trilhas que começam na 9 e terminam na 10.
    let de_9_a_10: Vec<&Vec<i64>> = todas
        .iter()
        .filter(|t| t[0] == INICIO && t.last() == Some(&FIM))
        .collect();
    let menor = de_9_a_10.iter().map(|t| t.len()).min().expect("há trilha");
    let a = menor as i64;
    let b = de_9_a_10.len() as i64;
    assert_eq!(b, 8);
    // Segundo caminho: as vizinhas forçadas e as trilhas entre a única vizinha da placa inicial e a da final, só com as
    // placas que podem ficar no meio, com as placas das pontas de fora. A placa que só combina com a final nunca fica
    // no meio (ela só teria uma vizinha), e a que não combina com nenhuma fica de fora.
    let depois_do_inicio = so_um(vizinhas(INICIO));
    let so_com_a_final: Vec<i64> = placas
        .iter()
        .copied()
        .filter(|&p| p != FIM && vizinhas(p) == [FIM])
        .collect();
    let antes_do_fim = so_um(
        vizinhas(FIM)
            .into_iter()
            .filter(|v| !so_com_a_final.contains(v))
            .collect(),
    );
    assert!(!combinam(depois_do_inicio, antes_do_fim));
    let do_meio: Vec<i64> = placas
        .iter()
        .copied()
        .filter(|&p| p != INICIO && p != FIM && !vizinhas(p).iter().all(|&v| v == FIM))
        .collect();
    let de_3_a_2: Vec<Vec<i64>> = trilhas(&do_meio)
        .into_iter()
        .filter(|t| t[0] == depois_do_inicio && t.last() == Some(&antes_do_fim))
        .collect();
    // As placas que escolhem o meio da trilha, fora a vizinha do início e a do fim.
    let no_miolo: Vec<i64> = do_meio
        .iter()
        .copied()
        .filter(|&p| p != depois_do_inicio && p != antes_do_fim)
        .collect();
    let mut dos_dois_caminhos: Vec<usize> = de_3_a_2.iter().map(|t| t.len() + 2).collect();
    let mut do_primeiro: Vec<usize> = de_9_a_10.iter().map(|t| t.len()).collect();
    dos_dois_caminhos.sort_unstable();
    do_primeiro.sort_unstable();
    assert_eq!(dos_dois_caminhos, do_primeiro);
    assert!(e_trilha(&EXEMPLO_A, &placas) && EXEMPLO_A.len() == menor);
    assert_eq!((EXEMPLO_A[0], EXEMPLO_A[menor - 1]), (INICIO, FIM));
    // As trilhas do meio, escritas pelas placas entre a 3 e a 2, da mais curta para a mais longa.
    let mut meios: Vec<Vec<i64>> = de_9_a_10
        .iter()
        .map(|t| t[2..t.len() - 2].to_vec())
        .collect();
    meios.sort_by_key(|m| (m.len(), m.clone()));
    let meios_escritos = meios
        .iter()
        .map(|m| unidos(m, ", "))
        .collect::<Vec<_>>()
        .join("; ");
    // Erros: contar as ligações em vez das placas e contar só as trilhas mais curtas.
    let e_conta_as_ligacoes = a - 1;
    let e_so_as_mais_curtas = de_9_a_10.iter().filter(|t| t.len() == menor).count() as i64;
    assert_eq!(e_so_as_mais_curtas, 2);

    // (c) o maior número de placas: duas trilhas (uma é a outra de trás para a frente). Segundo caminho: as placas
    // sem vizinha ficam de fora e as outras cabem todas.
    let maior = todas.iter().map(Vec::len).max().expect("há trilha");
    let c = maior as i64;
    let mais_longas: Vec<&Vec<i64>> = todas.iter().filter(|t| t.len() == maior).collect();
    assert_eq!(mais_longas.len(), 2);
    let mut de_tras: Vec<i64> = mais_longas[0].clone();
    de_tras.reverse();
    assert_eq!(&de_tras, mais_longas[1]);
    assert!(e_trilha(&EXEMPLO_C, &placas) && EXEMPLO_C.len() == maior);
    assert!(mais_longas.iter().any(|t| t.as_slice() == EXEMPLO_C));
    let sem_vizinha: Vec<i64> = placas
        .iter()
        .copied()
        .filter(|&p| vizinhas(p).is_empty())
        .collect();
    assert_eq!(sem_vizinha, [7, 11]);
    assert_eq!(maior, placas.len() - sem_vizinha.len());
    // O dobro de 7 passa de 12: é a placa que o erro tira, esquecendo a outra.
    assert!(2 * sem_vizinha[0] > ULTIMA);
    // Erros: usar todas as placas e tirar só uma das duas placas sem vizinha.
    let e_usa_todas = placas.len() as i64;
    let e_so_tira_o_sete = placas.len() as i64 - 1;

    let colecao = format!("{} placas numeradas de {PRIMEIRA} a {ULTIMA}", placas.len());
    let exemplo_de_multiplo = format!("as placas 6 e {ULTIMA} combinam, porque {ULTIMA} = 6 × 2");
    let dados = [
        colecao.as_str(),
        exemplo_de_multiplo.as_str(),
        "Duas placas combinam quando o maior dos dois números é o menor multiplicado por um número inteiro (2, 3, 4...)",
        "em que duas placas lado a lado sempre combinam",
        "a placa da ponta da esquerda",
        "duas trilhas com as mesmas placas em ordem diferente são trilhas diferentes",
    ];
    let pontas = format!("com a placa {INICIO} e termina");
    let pontas_b = format!("começam com a placa {INICIO} e terminam com a placa {FIM}");
    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-conta-as-ligacoes", e_conta_as_ligacoes)]),
        &[
            dados.as_slice(),
            &[pontas.as_str(), "menor número de placas"],
        ]
        .concat(),
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[("e-so-as-mais-curtas", e_so_as_mais_curtas)]),
        &[dados.as_slice(), &[pontas_b.as_str()]].concat(),
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-usa-todas", e_usa_todas),
            ("e-so-tira-o-sete", e_so_tira_o_sete),
        ]),
        &[dados.as_slice(), &["maior número de placas"]].concat(),
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        3,
        "a",
        &[
            format!("A placa {INICIO} só combina com a {}", vizinhas(INICIO)[0]),
            format!(
                "a placa {FIM} combina com a {} e com a {}",
                vizinhas(FIM)[0],
                vizinhas(FIM)[1]
            ),
            format!("A trilha {} tem {a} placas", unidos(&EXEMPLO_A, ", ")),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "b",
        &[
            format!("placas escolhidas entre {}", lista(&no_miolo, "e")),
            format!("as trilhas são: {meios_escritos}"),
            format!("São {b} trilhas diferentes"),
        ],
    );
    confere_solucao_do_item(
        ID,
        3,
        "c",
        &[
            format!(
                "As placas {} e {} não têm vizinha",
                sem_vizinha[0], sem_vizinha[1]
            ),
            format!("sobram {maior} placas"),
            format!(
                "A trilha {} usa essas {maior} placas",
                unidos(&EXEMPLO_C, ", ")
            ),
        ],
    );

    confere_criterios_da_questao(
        ID,
        3,
        &[
            ("a-resposta", R, 2, None),
            ("a-forcadas", J, 2, None),
            ("a-trilha", J, 2, Some("e-conta-as-ligacoes")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-pontas", J, 3, None),
            ("b-lista", J, 2, Some("e-so-as-mais-curtas")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-isoladas", J, 3, Some("e-usa-todas")),
            ("c-exemplo", J, 2, None),
        ],
    );
}
