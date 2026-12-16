//! Questões 4 a 6: os combos da lanchonete (somas e repetições), as poltronas do teatro (divisores) e a fachada variada
//! (contagem).

use crate::comum::aulas::{combinacoes, divisores, erros_com_valor, inteiro, mdc, so_um};
use crate::comum::banco::{
    J, R, confere_criterios_da_questao, confere_item_numerico, confere_resposta_fora_dos_dados,
    confere_solucao_do_item, confere_unidade, itens, mesmo_valor,
};
use crate::{ID, questao};

// ---------------------------------------------------------------------------------------------------------------
// q4: os combos da lanchonete
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn q4_combos_da_lanchonete() {
    const SUCOS: usize = 6;
    const PRECO_MAX: i64 = 40;
    // Dados: queijo com uva, queijo com laranja, frango com uva, soma dos dois sanduíches e soma de todos os combos.
    const QUEIJO_UVA: i64 = 22;
    const QUEIJO_LARANJA: i64 = 25;
    const FRANGO_UVA: i64 = 26;
    const DOIS_SANDUICHES: i64 = 32;
    const TODOS_OS_COMBOS: i64 = 280;
    let q = questao(4);
    let faixa = 1..=PRECO_MAX;

    // (a) Só com os dados do item: os preços inteiros do queijo, do frango, da uva e da laranja que cumprem os três
    // combos dão sempre o mesmo preço para frango com laranja.
    let mut frango_com_laranja = Vec::new();
    for queijo in faixa.clone() {
        for frango in faixa.clone() {
            for uva in faixa.clone() {
                for laranja in faixa.clone() {
                    if queijo + uva == QUEIJO_UVA
                        && queijo + laranja == QUEIJO_LARANJA
                        && frango + uva == FRANGO_UVA
                    {
                        frango_com_laranja.push(frango + laranja);
                    }
                }
            }
        }
    }
    assert!(
        !frango_com_laranja.is_empty(),
        "o cenário do item (a) existe"
    );
    let a = mesmo_valor(frango_com_laranja.iter().copied());
    // Segundo caminho: a laranja custa a diferença entre os combos de queijo a mais que a uva.
    let diferenca = QUEIJO_LARANJA - QUEIJO_UVA;
    assert_eq!(a, FRANGO_UVA + diferenca);
    let e_diferenca_ao_contrario = FRANGO_UVA - diferenca;

    // (c) Cenários com os dados de (a) e de (c) juntos: dois sanduíches, a uva e a laranja fixos por (a) e (c), e os
    // outros quatro sucos varrendo a faixa; o total é a soma de todos os 12 combos, somados um a um.
    let total_dos_combos = |sanduiches: [i64; 2], sucos: [i64; SUCOS]| -> i64 {
        sanduiches
            .iter()
            .flat_map(|s| sucos.iter().map(move |u| s + u))
            .sum()
    };
    let mut cenarios = 0_u32;
    let mut somas_dos_sucos = std::collections::BTreeSet::new();
    let mut frangos_com_laranja = std::collections::BTreeSet::new();
    let mut exemplo = None;
    for queijo in faixa.clone() {
        let frango = DOIS_SANDUICHES - queijo;
        let (uva, laranja) = (QUEIJO_UVA - queijo, QUEIJO_LARANJA - queijo);
        if frango < 1 || uva < 1 || laranja < 1 || frango + uva != FRANGO_UVA {
            continue;
        }
        for caju in faixa.clone() {
            for manga in faixa.clone() {
                for limao in faixa.clone() {
                    for goiaba in faixa.clone() {
                        let sucos = [uva, laranja, caju, manga, limao, goiaba];
                        if total_dos_combos([queijo, frango], sucos) == TODOS_OS_COMBOS {
                            cenarios += 1;
                            somas_dos_sucos.insert(sucos.iter().sum::<i64>());
                            frangos_com_laranja.insert(frango + laranja);
                            exemplo.get_or_insert((queijo, frango, sucos));
                        }
                    }
                }
            }
        }
    }
    assert!(cenarios > 0, "o cenário do item (c) existe");
    let (queijo, frango, sucos) = exemplo.expect("há cenário");
    assert!(queijo > 0 && frango > 0 && sucos.iter().all(|s| *s > 0));
    assert_eq!(
        frangos_com_laranja.len(),
        1,
        "o item (a) não muda entre os cenários"
    );
    assert_eq!(frangos_com_laranja.iter().next(), Some(&a));
    let c = so_um(somas_dos_sucos.into_iter().collect());
    // Segundo caminho: cada sanduíche entra em 6 combos e cada suco em 2.
    let por_repeticao = (TODOS_OS_COMBOS - SUCOS as i64 * DOIS_SANDUICHES) / 2;
    assert_eq!((TODOS_OS_COMBOS - SUCOS as i64 * DOIS_SANDUICHES) % 2, 0);
    assert_eq!(c, por_repeticao);
    let e_cada_sanduiche_uma_vez = (TODOS_OS_COMBOS - DOIS_SANDUICHES) / 2;
    let e_esquece_de_dividir = TODOS_OS_COMBOS - SUCOS as i64 * DOIS_SANDUICHES;

    // (b) A igualdade vale para quaisquer preços (varredura de 1 a 9 em cada um dos quatro preços) e nos cenários.
    for p in combinacoes(&(1..=9).collect::<Vec<i64>>(), 2) {
        for (queijo, frango) in [(p[0], p[1]), (p[1], p[0]), (p[0], p[0])] {
            for (s1, s2) in [(p[0], p[1]), (p[1], p[0]), (p[1], p[1])] {
                assert_eq!((queijo + s1) + (frango + s2), (queijo + s2) + (frango + s1));
            }
        }
    }
    assert!(
        sucos
            .iter()
            .flat_map(|a| sucos.iter().map(move |b| (a, b)))
            .all(|(s1, s2)| (queijo + s1) + (frango + s2) == (queijo + s2) + (frango + s1))
    );

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-diferenca-ao-contrario", e_diferenca_ao_contrario)]),
        &[
            &format!("{QUEIJO_UVA} reais"),
            &format!("{QUEIJO_LARANJA} reais"),
            &format!("{FRANGO_UVA} reais"),
            "2 sanduíches",
            "6 sucos",
        ],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-cada-sanduiche-uma-vez", e_cada_sanduiche_uma_vez),
            ("e-esquece-de-dividir", e_esquece_de_dividir),
        ]),
        &[
            &format!("dá {TODOS_OS_COMBOS} reais"),
            &format!("juntos custam {DOIS_SANDUICHES} reais"),
            "seis sucos",
        ],
    );
    // O enunciado não entrega o número de combos (2 × 6): o aluno tem de contar as repetições.
    assert!(!q.enunciado.contains("12"));
    for (item, r) in [("a", a), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // O item (b) é uma explicação: não tem resposta numérica.
    assert!(itens(&q)[1].resposta.is_none());
    // Unidade em reais nos dois itens numéricos.
    for item in ["a", "c"] {
        confere_unidade(&q, item, "reais");
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        4,
        "a",
        &[
            format!("{QUEIJO_LARANJA} − {QUEIJO_UVA} = {diferenca} reais"),
            format!("{FRANGO_UVA} + {diferenca} = {a} reais"),
        ],
    );
    let dos_sanduiches = SUCOS as i64 * DOIS_SANDUICHES;
    let dos_sucos_contados_duas_vezes = TODOS_OS_COMBOS - dos_sanduiches;
    assert_eq!(dos_sucos_contados_duas_vezes, e_esquece_de_dividir);
    confere_solucao_do_item(
        ID,
        4,
        "c",
        &[
            format!("{SUCOS} × {DOIS_SANDUICHES} = {dos_sanduiches} reais"),
            format!("{TODOS_OS_COMBOS} − {dos_sanduiches} = {dos_sucos_contados_duas_vezes} reais"),
            format!("{dos_sucos_contados_duas_vezes} ÷ 2 = {c} reais"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        4,
        &[
            ("a-resposta", R, 2, None),
            ("a-diferenca", J, 4, Some("e-diferenca-ao-contrario")),
        ],
        &[
            ("b-mesmas-parcelas", J, 4, None),
            ("b-geral", J, 3, Some("e-so-um-exemplo")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-repeticoes", J, 3, Some("e-cada-sanduiche-uma-vez")),
            ("c-conta", J, 2, Some("e-esquece-de-dividir")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q5: as poltronas do teatro
// ---------------------------------------------------------------------------------------------------------------

const FILEIRAS: i64 = 6;
const POR_FILEIRA: i64 = 13;

/// O número da poltrona da fileira `r` (de 0, a A) e da posição `p` (de 1, a da esquerda); `None` se não existe.
fn numero(r: i64, p: i64) -> Option<i64> {
    ((0..FILEIRAS).contains(&r) && (1..=POR_FILEIRA).contains(&p)).then(|| r * POR_FILEIRA + p)
}

/// A fileira (de 0) e a posição (de 1) da poltrona de número `n`.
fn lugar(n: i64) -> (i64, i64) {
    ((n - 1) / POR_FILEIRA, (n - 1) % POR_FILEIRA + 1)
}

#[test]
fn q5_poltronas_do_teatro() {
    const RUI: i64 = 24;
    // Quem está duas fileiras atrás de Gil é Hana (e não Ivo): o nome vem daqui em todos os textos conferidos.
    const GIL: &str = "Gil";
    const HANA: &str = "Hana";
    const IVO: &str = "Ivo";
    const HANA_ATRAS: i64 = 2;
    const HANA_DIREITA: i64 = 4;
    const IVO_ATRAS: i64 = 1;
    const IVO_ESQUERDA: i64 = 4;
    let q = questao(5);
    // O teatro: 78 poltronas, numeradas fileira por fileira; as fileiras A a F são as de índice 0 a 5.
    assert_eq!(FILEIRAS * POR_FILEIRA, 78);
    assert_eq!(numero(0, 1), Some(1));
    assert_eq!(numero(0, 13), Some(13));
    assert_eq!(numero(1, 1), Some(14));
    assert_eq!(numero(1, 13), Some(26));
    assert_eq!(numero(5, 13), Some(78));

    // (a) Vera: duas fileiras atrás e quatro poltronas à esquerda de Rui, por coordenadas.
    let (rr, rp) = lugar(RUI);
    let a = numero(rr + 2, rp - 4).expect("Vera tem poltrona");
    // Segundo caminho: aritmética direta.
    assert_eq!(a, RUI + 2 * POR_FILEIRA - 4);
    let e_esquerda_vira_direita = RUI + 2 * POR_FILEIRA + 4;
    assert!(
        numero(rr + 2, rp + 4).is_none(),
        "o erro cairia fora do teatro"
    );
    let e_uma_fileira_so = numero(rr + 1, rp - 4).expect("poltrona");

    // (b) Gil na poltrona y: Hana está `HANA_ATRAS` fileiras atrás e `HANA_DIREITA` poltronas à direita; Ivo está
    // `IVO_ATRAS` fileira atrás e `IVO_ESQUERDA` poltronas à esquerda. Só valem os y em que as três poltronas existem.
    // O conjunto dos números maiores que 1 que dividem os três, unido sobre todos os y, é um só.
    let hana_de = |y: i64| {
        let (r, p) = lugar(y);
        numero(r + HANA_ATRAS, p + HANA_DIREITA)
    };
    let ivo_de = |y: i64| {
        let (r, p) = lugar(y);
        numero(r + IVO_ATRAS, p - IVO_ESQUERDA)
    };
    let gils: Vec<i64> = (1..=FILEIRAS * POR_FILEIRA)
        .filter(|&y| hana_de(y).is_some() && ivo_de(y).is_some())
        .collect();
    assert!(!gils.is_empty(), "o cenário existe");
    let hana = |y: i64| hana_de(y).expect("Hana");
    let ivo = |y: i64| ivo_de(y).expect("Ivo");
    let comuns: std::collections::BTreeSet<i64> = gils
        .iter()
        .flat_map(|&y| {
            (2..=FILEIRAS * POR_FILEIRA)
                .filter(move |d| y % d == 0 && hana(y) % d == 0 && ivo(y) % d == 0)
        })
        .collect();
    let b = so_um(comuns.iter().copied().collect());
    // Segundo caminho: as diferenças são sempre as mesmas e o número procurado divide o mdc delas.
    let dif_hana = mesmo_valor(gils.iter().map(|&y| hana(y) - y));
    let dif_ivo = mesmo_valor(gils.iter().map(|&y| ivo(y) - y));
    assert_eq!(
        (dif_hana, dif_ivo),
        (
            HANA_ATRAS * POR_FILEIRA + HANA_DIREITA,
            IVO_ATRAS * POR_FILEIRA - IVO_ESQUERDA
        )
    );
    assert_eq!(b, mdc(dif_hana, dif_ivo));
    // Erro: só a diferença de Hana, e o menor divisor dela maior que 1 (que não é o número procurado).
    let e_so_uma_diferenca = *divisores(dif_hana)
        .iter()
        .find(|&&d| d > 1)
        .expect("divisor");
    assert_ne!(e_so_uma_diferenca, b);
    let e_esquece_as_colunas = mdc(IVO_ATRAS * POR_FILEIRA, HANA_ATRAS * POR_FILEIRA);

    // (c) Os y que admitem o número de (b): em quantas poltronas Gil pode estar. Segundo caminho: os múltiplos desse
    // número nas fileiras e colunas em que Hana e Ivo cabem, listados por fileira e coluna.
    let possiveis: Vec<i64> = gils.iter().copied().filter(|y| y % b == 0).collect();
    let c = possiveis.len() as i64;
    let colunas = (1 + IVO_ESQUERDA)..=(POR_FILEIRA - HANA_DIREITA);
    let pela_grade: Vec<i64> = (0..FILEIRAS - HANA_ATRAS)
        .flat_map(|r| colunas.clone().map(move |p| r * POR_FILEIRA + p))
        .filter(|y| y % b == 0)
        .collect();
    assert_eq!(possiveis, pela_grade);
    // Erros: só as fileiras em que Hana cabe (sem olhar as colunas) e só as colunas (sem olhar as fileiras).
    let e_ignora_as_bordas = (1..=(FILEIRAS - HANA_ATRAS) * POR_FILEIRA)
        .filter(|y| y % b == 0)
        .count() as i64;
    let e_esquece_as_fileiras = (1..=FILEIRAS * POR_FILEIRA)
        .filter(|&y| y % b == 0 && colunas.contains(&lugar(y).1))
        .count() as i64;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[
            ("e-esquerda-vira-direita", e_esquerda_vira_direita),
            ("e-uma-fileira-so", e_uma_fileira_so),
        ]),
        &[
            &format!("{FILEIRAS} fileiras"),
            &format!("{POR_FILEIRA} poltronas"),
            &format!("de 1 a {}", FILEIRAS * POR_FILEIRA),
            &format!("poltrona {RUI}"),
            "duas fileiras atrás de Rui e quatro poltronas à esquerda dele",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-so-uma-diferenca", e_so_uma_diferenca),
            ("e-esquece-as-colunas", e_esquece_as_colunas),
        ]),
        &[
            &format!("{HANA} está duas fileiras atrás de {GIL} e quatro poltronas à direita dele"),
            &format!("{IVO} está uma fileira atrás de {GIL} e quatro poltronas à esquerda dele"),
            "não sobra resto em nenhuma divisão",
        ],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[
            ("e-ignora-as-bordas", e_ignora_as_bordas),
            ("e-esquece-as-fileiras", e_esquece_as_fileiras),
        ]),
        &[
            "Ainda com os dados do item (b)",
            &format!("em quantas poltronas diferentes {GIL} pode estar sentado"),
        ],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(
        ID,
        5,
        "a",
        &[format!(
            "2 × {POR_FILEIRA} = {} ao número, e quatro poltronas à esquerda tiram 4: {RUI} + {} − 4 = {a}",
            2 * POR_FILEIRA,
            2 * POR_FILEIRA
        )],
    );
    confere_solucao_do_item(
        ID,
        5,
        "b",
        &[
            format!("({} a mais)", HANA_ATRAS * POR_FILEIRA),
            format!("({} a mais)", IVO_ATRAS * POR_FILEIRA),
            format!("o número dela é o de {GIL} mais {dif_hana}"),
            format!("o número dele é o de {GIL} mais {dif_ivo}"),
            format!("as diferenças, {dif_hana} e {dif_ivo}"),
            format!("só pode ser {b}"),
        ],
    );
    let lista_possiveis = crate::comum::aulas::lista(&possiveis, "e");
    confere_solucao_do_item(
        ID,
        5,
        "c",
        &[
            format!("pois {HANA} precisa de duas fileiras atrás"),
            format!("Os múltiplos de {b} que servem são {lista_possiveis}: são {c} poltronas"),
            format!(
                "entre a {}ª e a {}ª poltrona",
                colunas.start(),
                colunas.end()
            ),
        ],
    );
    // D1: quem precisa de duas fileiras atrás é Hana nos critérios e nos erros também, nunca Ivo.
    let descricao_do_criterio = |id: &str| {
        itens(&q)
            .iter()
            .flat_map(|i| &i.criterios)
            .find(|c| c.id == id)
            .expect("critério")
            .descricao
            .clone()
    };
    let c_fileiras = descricao_do_criterio("c-fileiras");
    assert!(
        c_fileiras.contains(&format!("pois {HANA} precisa de duas fileiras atrás")),
        "{c_fileiras}"
    );
    let e_fileiras = &q
        .erros_previstos
        .iter()
        .find(|e| e.id == "e-esquece-as-fileiras")
        .expect("erro")
        .descricao;
    assert!(
        e_fileiras.contains(HANA) && !e_fileiras.contains(IVO),
        "{e_fileiras}"
    );

    confere_criterios_da_questao(
        ID,
        5,
        &[
            ("a-resposta", R, 2, None),
            ("a-fileira", J, 4, Some("e-uma-fileira-so")),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-diferencas", J, 3, Some("e-esquece-as-colunas")),
            ("b-divisor", J, 2, Some("e-so-uma-diferenca")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-colunas", J, 3, Some("e-ignora-as-bordas")),
            ("c-fileiras", J, 2, Some("e-esquece-as-fileiras")),
        ],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// q6: a fachada variada
// ---------------------------------------------------------------------------------------------------------------

/// Uma fachada 3 × 3: `[andar][coluna]`, andar 0 é o de cima; `true` é janela acesa.
type Fachada = [[bool; 3]; 3];

fn todas() -> Vec<Fachada> {
    (0..1_u32 << 9)
        .map(|m| {
            let mut f = [[false; 3]; 3];
            for (k, janela) in f.iter_mut().flatten().enumerate() {
                *janela = m >> k & 1 == 1;
            }
            f
        })
        .collect()
}

fn acesas_por_andar(f: &Fachada) -> [usize; 3] {
    [0, 1, 2].map(|a| f[a].iter().filter(|j| **j).count())
}

fn acesas_por_coluna(f: &Fachada) -> [usize; 3] {
    [0, 1, 2].map(|c| (0..3).filter(|&a| f[a][c]).count())
}

fn diferentes(v: [usize; 3]) -> bool {
    v[0] != v[1] && v[0] != v[2] && v[1] != v[2]
}

fn variada(f: &Fachada) -> bool {
    diferentes(acesas_por_andar(f)) && diferentes(acesas_por_coluna(f))
}

fn ordenado(mut v: [usize; 3]) -> [usize; 3] {
    v.sort_unstable();
    v
}

/// Lê uma fachada de três linhas de `#` e `.`.
fn ler(linhas: [&str; 3]) -> Fachada {
    linhas.map(|l| {
        let janelas: Vec<bool> = l.chars().map(|c| c == '#').collect();
        janelas.try_into().expect("três janelas")
    })
}

#[test]
fn q6_fachada_variada() {
    let q = questao(6);
    let todas = todas();
    assert_eq!(todas.len(), 512);
    let variadas: Vec<&Fachada> = todas.iter().filter(|f| variada(f)).collect();

    // A figura: a da esquerda é variada e a da direita não é (lidas do JSON, uma por linha, separadas por espaços).
    let figura = q.figura.as_deref().expect("a questão tem figura");
    let linhas: Vec<Vec<&str>> = figura
        .lines()
        .skip(1)
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(linhas.len(), 3);
    let esquerda = ler([linhas[0][0], linhas[1][0], linhas[2][0]]);
    let direita = ler([linhas[0][1], linhas[1][1], linhas[2][1]]);
    assert!(variada(&esquerda) && !variada(&direita));

    // (a) Maior número de acesas numa variada. O exemplo da solução (### / ##. / #..) é variado e tem esse total.
    let total = |f: &Fachada| acesas_por_andar(f).iter().sum::<usize>() as i64;
    let a = variadas.iter().map(|f| total(f)).max().expect("há variada");
    let exemplo = ler(["###", "##.", "#.."]);
    assert!(variada(&exemplo) && total(&exemplo) == a);
    // Segundo caminho: andares diferentes entre 0 e 3 somam no máximo 3 + 2 + 1.
    assert_eq!(a, 3 + 2 + 1);
    let e_esquece_a_regra = total(&[[true; 3]; 3]);

    // (b) Variadas com o andar de cima todo aceso.
    let cheias_em_cima: Vec<&Fachada> = variadas
        .iter()
        .copied()
        .filter(|f| f[0].iter().all(|j| *j))
        .collect();
    let b = cheias_em_cima.len() as i64;
    // As colunas têm 1, 2 e 3 e os outros dois andares têm 1 e 2, nas duas ordens, com 6 fachadas em cada.
    assert!(
        cheias_em_cima
            .iter()
            .all(|f| ordenado(acesas_por_coluna(f)) == [1, 2, 3])
    );
    assert!(cheias_em_cima.iter().all(|f| {
        let [_, meio, baixo] = acesas_por_andar(f);
        ordenado([0, meio, baixo]) == [0, 1, 2]
    }));
    let ordem = |meio: usize, baixo: usize| {
        cheias_em_cima
            .iter()
            .filter(|f| acesas_por_andar(f)[1..] == [meio, baixo])
            .count() as i64
    };
    assert_eq!((ordem(1, 2), ordem(2, 1)), (6, 6));
    // Segundo caminho: as duas ordens vezes 3 × 2 (a apagada do andar de 2 e a acesa do de 1, em coluna aceso nos dois).
    assert_eq!(b, 2 * 3 * 2);
    // Erros: uma só ordem dos andares de baixo; só a regra dos andares (sem as colunas).
    let e_fixa_os_andares = ordem(1, 2);
    let e_esquece_as_colunas = todas
        .iter()
        .filter(|f| f[0].iter().all(|j| *j) && diferentes(acesas_por_andar(f)))
        .count() as i64;

    // (c) Todas as variadas. Só há dois tipos de andares, e cada um tem 6 ordens × 6 fachadas.
    let c = variadas.len() as i64;
    assert!(variadas.iter().all(|f| {
        let tipo = ordenado(acesas_por_andar(f));
        tipo == [1, 2, 3] || tipo == [0, 1, 2]
    }));
    let do_tipo = |tipo: [usize; 3]| {
        variadas
            .iter()
            .filter(|f| ordenado(acesas_por_andar(f)) == tipo)
            .count() as i64
    };
    let (com_andar_cheio, sem_andar_cheio) = (do_tipo([1, 2, 3]), do_tipo([0, 1, 2]));
    assert_eq!(c, com_andar_cheio + sem_andar_cheio);
    assert_eq!((com_andar_cheio, sem_andar_cheio), (6 * 6, 6 * 6));
    // Cada ordem dos andares do tipo 1, 2, 3 tem 6 fachadas (como no item b).
    let por_ordem =
        |a: [usize; 3]| variadas.iter().filter(|f| acesas_por_andar(f) == a).count() as i64;
    for a in [
        [1, 2, 3],
        [1, 3, 2],
        [2, 1, 3],
        [2, 3, 1],
        [3, 1, 2],
        [3, 2, 1],
    ] {
        assert_eq!(por_ordem(a), 6, "ordem {a:?}");
    }
    // Trocar acesa por apagada leva uma variada do tipo 1, 2, 3 em uma do tipo 0, 1, 2 (bijeção).
    let trocada = |f: &Fachada| f.map(|andar| andar.map(|j| !j));
    for f in &variadas {
        assert!(variada(&trocada(f)));
        assert_eq!(total(&trocada(f)), 9 - total(f));
    }
    let e_esquece_o_andar_apagado = com_andar_cheio;

    confere_item_numerico(
        &q,
        "a",
        inteiro(a),
        erros_com_valor(&[("e-esquece-a-regra", e_esquece_a_regra)]),
        &[
            "3 andares",
            "3 janelas",
            "3 colunas",
            "uma quantidade pode ser zero",
        ],
    );
    confere_item_numerico(
        &q,
        "b",
        inteiro(b),
        erros_com_valor(&[
            ("e-fixa-os-andares", e_fixa_os_andares),
            ("e-esquece-as-colunas", e_esquece_as_colunas),
        ]),
        &["três janelas do andar de cima acesas"],
    );
    confere_item_numerico(
        &q,
        "c",
        inteiro(c),
        erros_com_valor(&[("e-esquece-o-andar-apagado", e_esquece_o_andar_apagado)]),
        &["existem ao todo"],
    );
    for (item, r) in [("a", a), ("b", b), ("c", c)] {
        confere_resposta_fora_dos_dados(&q, item, r);
    }
    // As contas da solução vêm dos dados.
    confere_solucao_do_item(ID, 6, "a", &[format!("3 + 2 + 1 = {a}")]);
    confere_solucao_do_item(
        ID,
        6,
        "b",
        &[
            format!("3 × 2 = {}", ordem(1, 2)),
            format!("2 × {} = {b}", ordem(1, 2)),
        ],
    );
    confere_solucao_do_item(
        ID,
        6,
        "c",
        &[
            format!("6 × 6 = {com_andar_cheio}"),
            format!("{com_andar_cheio} + {sem_andar_cheio} = {c}"),
        ],
    );

    confere_criterios_da_questao(
        ID,
        6,
        &[
            ("a-resposta", R, 2, None),
            ("a-limite", J, 2, Some("e-esquece-a-regra")),
            ("a-exemplo", J, 2, None),
        ],
        &[
            ("b-resposta", R, 2, None),
            ("b-andares", J, 3, Some("e-esquece-as-colunas")),
            ("b-conta", J, 2, Some("e-fixa-os-andares")),
        ],
        &[
            ("c-resposta", R, 2, None),
            ("c-totais", J, 3, Some("e-esquece-o-andar-apagado")),
            ("c-conta", J, 2, None),
        ],
    );
}
