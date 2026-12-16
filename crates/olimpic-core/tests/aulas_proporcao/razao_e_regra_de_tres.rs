//! `aulas/razao-e-regra-de-tres.json`: proporção direta pelo valor de um, pela tabela e pela regra de três, a razão
//! "2 para 3" e uma situação que parece proporcional e não é. A força bruta **conta**: `unidade` varre os centésimos até
//! achar o valor de um, `tabela` soma esse valor `b` vezes, `batidas` põe as batidas no tempo e `queima` tira o que a
//! vela perde, minuto a minuto. O método da aula é a regra de três com `Fr`. Cada erro previsto é uma função que faz a
//! conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "razao-e-regra-de-tres";

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// O valor de um, por força bruta: o único número de centésimos `k` com `a × k == va × 100` (`a` unidades valem `va`).
/// O valor de um não passa de `va`, e por isso a varredura vai até `va × 100`.
fn unidade(a: i64, va: i64) -> Fr {
    let k = so_um(
        (1..=va * 100)
            .filter(|k| a * k == va * 100)
            .collect::<Vec<i64>>(),
    );
    Fr::novo(k, 100)
}

/// O valor de `b` unidades quando `a` unidades valem `va`: `b` vezes a `unidade` (força bruta).
fn tabela(a: i64, va: i64, b: i64) -> Fr {
    soma_de(unidade(a, va), b)
}

/// O método da aula: a regra de três, `va × b ÷ a`.
fn metodo(a: i64, va: i64, b: i64) -> Fr {
    Fr::de(va) * Fr::de(b) / Fr::de(a)
}

/// Quantas unidades valem `valor`, quando `a` unidades valem `va`: o único `n` de 1 a 999 com `tabela(a, va, n) == valor`.
fn quantos_com(a: i64, va: i64, valor: i64) -> i64 {
    let u = unidade(a, va);
    so_um(
        (1..=999)
            .filter(|n| soma_de(u, *n) == Fr::de(valor))
            .collect(),
    )
}

/// O método do caminho inverso: `valor ÷ (va ÷ a)`, isto é, o valor dividido pelo valor de um.
fn metodo_inverso(a: i64, va: i64, valor: i64) -> Fr {
    Fr::de(valor) / (Fr::de(va) / Fr::de(a))
}

/// O instante da última de `novas` batidas, quando `n` batidas levam `segundos` (contando da primeira à última): a 1ª
/// batida está em t = 0 e cada batida seguinte vem um intervalo depois (`intervalo = segundos ÷ (n − 1)`).
fn batidas(n: i64, segundos: i64, novas: i64) -> Fr {
    let intervalo = Fr::novo(segundos, n - 1);
    let (mut instante, mut contadas) = (Fr::de(0), 1);
    while contadas < novas {
        instante = instante + intervalo;
        contadas += 1;
    }
    instante
}

/// Quantos minutos uma vela de `total` centímetros leva para queimar inteira, se em `minutos` ela passou a ter `resto`:
/// tira, minuto a minuto, a taxa `(total − resto) ÷ minutos` até zerar.
fn queima(total: i64, minutos: i64, resto: i64) -> i64 {
    let taxa = Fr::novo(total - resto, minutos);
    let mut sobra = Fr::de(total);
    let mut passados = 0;
    while sobra > Fr::de(0) {
        sobra = sobra - taxa;
        passados += 1;
    }
    passados
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-aditivo`: soma a diferença entre as quantidades ao valor, em vez de multiplicar.
fn aditivo(a: i64, va: i64, b: i64) -> Fr {
    Fr::de(va + (b - a))
}

/// `e-inverte-a-razao`: monta a conta com os pares trocados, `x × y ÷ z`, em que se divide pelo número que devia
/// multiplicar (ou o contrário).
fn produto_dividido(x: i64, y: i64, z: i64) -> Fr {
    Fr::de(x) * Fr::de(y) / Fr::de(z)
}

/// `e-para-na-unidade`: para no valor de um (a `unidade`).
fn para_na_unidade(a: i64, va: i64) -> Fr {
    unidade(a, va)
}

/// `e-proporcional-sem-ser`: divide o tempo pelas batidas, e não pelos intervalos.
fn proporcional_sem_ser(segundos: i64, n: i64, novas: i64) -> Fr {
    Fr::de(segundos) / Fr::de(n) * Fr::de(novas)
}

/// O valor do erro `id` numa pergunta da tabela: `a` unidades valem `va` e se pede `b`.
fn valor_do_erro(id: &str, (a, va): (i64, i64), b: i64) -> Fr {
    match id {
        "e-aditivo" => aditivo(a, va, b),
        "e-para-na-unidade" => para_na_unidade(a, va),
        "e-inverte-a-razao" => produto_dividido(va, a, b),
        _ => panic!("o erro `{id}` não é de uma tabela de preços"),
    }
}

// Os dados dos problemas (unidades, valor), na ordem da aula.
/// A receita da âncora: 3 ovos, 180 gramas de farinha.
const RECEITA: (i64, i64) = (3, 180);
/// Os ovos pedidos na âncora.
const OVOS_PEDIDOS: i64 = 5;
/// A farinha do caminho inverso da exposição: 420 gramas.
const FARINHA_INVERSA: i64 = 420;
/// A razão da sala (meninos, meninas) e as meninas dadas no segundo exemplo.
const SALA: (i64, i64) = (2, 3);
const MENINAS_DA_SALA: i64 = 12;
/// A papelaria da exploração: 6 cadernos, 54 reais.
const CADERNOS: (i64, i64) = (6, 54);
/// Os lápis: 5 lápis, 7 reais.
const LAPIS: (i64, i64) = (5, 7);
/// O sino: 3 batidas em 6 segundos.
const SINO: (i64, i64) = (3, 6);
/// Os bolos: 4 bolos, 6 xícaras de açúcar.
const BOLOS: (i64, i64) = (4, 6);
/// As garrafas: 8 garrafas, 36 reais.
const GARRAFAS: (i64, i64) = (8, 36);
/// A impressora: 3 minutos, 45 páginas.
const IMPRESSORA: (i64, i64) = (3, 45);
/// A vela: 30 centímetros, 26 depois de 20 minutos.
const VELA: (i64, i64, i64) = (30, 20, 26);

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// O caso que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-regra`: a regra de três como fórmula.
    Regra,
}
use Especifico::Regra;

/// `b` unidades de um par `(a, va)`: contagem contra a regra de três, com os erros dados (ids; os valores saem da regra
/// de cada um).
fn da_tabela(par: (i64, i64), b: i64, ids: &[&'static str]) -> Caso<Especifico, Fr> {
    let erros: Vec<(&'static str, Fr)> = ids
        .iter()
        .map(|id| (*id, valor_do_erro(id, par, b)))
        .collect();
    exato(tabela(par.0, par.1, b), metodo(par.0, par.1, b), &erros)
}

/// O caminho inverso: as unidades que valem `valor`, varridas, contra o valor dividido pelo valor de um.
fn do_inverso(par: (i64, i64), valor: i64, erros: &[(&'static str, Fr)]) -> Caso<Especifico, Fr> {
    exato(
        Fr::de(quantos_com(par.0, par.1, valor)),
        metodo_inverso(par.0, par.1, valor),
        erros,
    )
}

/// `v-regra`: cada alternativa como função de (P, F, N).
type Formula = fn(i64, i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    (
        "F × P ÷ N",
        |p, f, n| produto_dividido(f, p, n),
        Some("e-inverte-a-razao"),
    ),
    ("F + N − P", |p, f, n| aditivo(p, f, n), Some("e-aditivo")),
    ("F ÷ P × N", |p, f, n| metodo(p, f, n), None),
    (
        "F ÷ P",
        |p, f, _| para_na_unidade(p, f),
        Some("e-para-na-unidade"),
    ),
    (
        "P ÷ F × N",
        |p, f, n| Fr::de(p) / Fr::de(f) * Fr::de(n),
        None,
    ),
];

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (ovos, gramas) = RECEITA;
    let (cadernos, reais) = CADERNOS;
    let (batidas_dadas, segundos) = SINO;
    let (minutos_imp, paginas) = IMPRESSORA;
    let (total_vela, minutos_vela, resto_vela) = VELA;
    let (meninos_s, meninas_s) = (3, 4);
    vec![
        // Revisão: as peças da exposição.
        (
            "r-180-por-3",
            vec!["180 ÷ 3"],
            Conta {
                valor: de(gramas) / de(ovos),
                metodo: unidade(ovos, gramas),
            },
        ),
        (
            "r-180-vezes-2",
            vec!["180 × 2"],
            Conta {
                valor: de(gramas) * de(2),
                metodo: soma_de(de(gramas), 2),
            },
        ),
        (
            "r-180-vezes-5",
            vec!["180 × 5"],
            Conta {
                valor: de(gramas) * de(OVOS_PEDIDOS),
                metodo: soma_de(de(gramas), OVOS_PEDIDOS),
            },
        ),
        // Exploração: 6 cadernos iguais custam 54 reais.
        (
            "ex-um",
            vec!["6 cadernos iguais", "54 reais", "um desses cadernos"],
            exato(unidade(cadernos, reais), de(reais) / de(cadernos), &[]),
        ),
        (
            "ex-quinze",
            vec!["6 cadernos iguais", "54 reais", "15 desses cadernos"],
            da_tabela(CADERNOS, 15, &["e-aditivo", "e-para-na-unidade"]),
        ),
        (
            "ex-dez",
            vec!["6 cadernos iguais", "54 reais", "10 desses cadernos"],
            da_tabela(CADERNOS, 10, &["e-aditivo", "e-inverte-a-razao"]),
        ),
        (
            "ex-com-72",
            vec!["6 cadernos iguais", "54 reais", "72 reais"],
            do_inverso(
                CADERNOS,
                72,
                &[("e-inverte-a-razao", produto_dividido(cadernos, reais, 72))],
            ),
        ),
        // Variação.
        (
            "v-oito-ovos",
            vec!["3 ovos", "180 gramas", "8 ovos"],
            da_tabela(RECEITA, 8, &["e-aditivo", "e-para-na-unidade"]),
        ),
        (
            "v-lapis",
            vec!["5 lápis iguais", "7 reais", "15 desses lápis"],
            da_tabela(LAPIS, 15, &["e-aditivo"]),
        ),
        (
            "v-sino",
            vec!["3 vezes em 6 segundos", "7 vezes"],
            exato(
                batidas(batidas_dadas, segundos, 7),
                // 7 batidas têm 6 intervalos, cada um de 6 ÷ 2 = 3 segundos.
                de(segundos) / de(batidas_dadas - 1) * de(7 - 1),
                &[(
                    "e-proporcional-sem-ser",
                    proporcional_sem_ser(segundos, batidas_dadas, 7),
                )],
            ),
        ),
        (
            "v-um-ovo",
            vec!["3 ovos", "180 gramas", "1 ovo só"],
            da_tabela(RECEITA, 1, &[]),
        ),
        (
            "v-farinha-540",
            vec!["3 ovos", "180 gramas", "540 gramas"],
            do_inverso(RECEITA, 540, &[]),
        ),
        (
            "v-regra",
            vec!["P ovos", "F gramas", "N ovos"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-dez-bolos",
            vec!["4 bolos", "6 xícaras", "10 bolos"],
            da_tabela(BOLOS, 10, &["e-aditivo"]),
        ),
        // Saída.
        (
            "s-garrafas",
            vec!["8 garrafas", "36 reais", "6 dessas garrafas"],
            da_tabela(GARRAFAS, 6, &["e-aditivo", "e-para-na-unidade"]),
        ),
        (
            "s-impressora",
            vec!["45 páginas em 3 minutos", "120 páginas"],
            // As páginas por minuto são a `unidade` de (3 minutos, 45 páginas); 120 páginas levam 8 minutos.
            do_inverso(
                IMPRESSORA,
                120,
                &[("e-para-na-unidade", para_na_unidade(minutos_imp, paginas))],
            ),
        ),
        (
            "s-razao",
            vec!["3 para 4", "12 meninos"],
            exato(
                de(so_um(
                    (0..200)
                        .filter(|g| 12 * meninas_s == g * meninos_s)
                        .collect(),
                )),
                de(12) / de(meninos_s) * de(meninas_s),
                &[(
                    "e-inverte-a-razao",
                    produto_dividido(12, meninos_s, meninas_s),
                )],
            ),
        ),
        // Prática.
        (
            "p-tinta",
            vec!["7, 4 e 2", "12 litros de branco"],
            exato(
                de(so_um((0..500).filter(|a| a * 4 == 12 * 7).collect())),
                de(12) / de(4) * de(7),
                &[],
            ),
        ),
        (
            "p-clube",
            vec!["5 para 6", "9 para 1", "4 professores"],
            exato(de(clube(4)), de(clube_pelo_mmc(4)), &[]),
        ),
        (
            "p-vela",
            vec!["30 centímetros", "20 minutos", "26 centímetros"],
            exato(
                de(queima(total_vela, minutos_vela, resto_vela)),
                de(total_vela) / (de(total_vela - resto_vela) / de(minutos_vela)),
                &[],
            ),
        ),
    ]
}

/// As crianças do clube de `p-clube` (5 para 6 e 9 para 1) com `professores` professores: a única dupla (meninos,
/// meninas) de 0 a 199 que cumpre as duas razões, mais as meninas.
fn clube(professores: i64) -> i64 {
    let (meninos, meninas) = so_um(
        (0..200)
            .flat_map(|meninos| (0..200).map(move |meninas| (meninos, meninas)))
            .filter(|(meninos, meninas)| 6 * meninos == 5 * meninas && *meninas == 9 * professores)
            .collect(),
    );
    meninos + meninas
}

/// O método do clube pelo múltiplo comum: as meninas ligam as duas razões, com `mmc(6, 9)` meninas há 15 meninos e 2
/// professores; com mais professores, tudo cresce na mesma proporção.
fn clube_pelo_mmc(professores: i64) -> i64 {
    let meninas = mmc(6, 9);
    let (meninos, prof) = (meninas / 6 * 5, meninas / 9);
    (meninos + meninas) * professores / prof
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// A contagem confere com a regra de três, e os auxiliares fazem o que dizem.
fn confere_a_contagem() {
    for a in 1..=12 {
        for k in 1..=6 {
            let va = a * k;
            for b in 1..=20 {
                assert_eq!(tabela(a, va, b), metodo(a, va, b), "{a} valem {va}; {b}");
            }
        }
    }
    // O valor de um pode ter vírgula (5 lápis, 7 reais).
    assert_eq!(unidade(5, 7), Fr::novo(7, 5));
    assert_eq!(quantos_com(3, 180, 420), 7);
    // As batidas: n batidas têm n − 1 intervalos iguais.
    for (n, segundos, novas) in [(3, 6, 7), (4, 9, 10), (2, 5, 6)] {
        assert_eq!(
            batidas(n, segundos, novas),
            Fr::novo(segundos, n - 1) * Fr::de(novas - 1)
        );
    }
    // A vela: com a taxa dada, o tempo é total ÷ taxa.
    for (total, minutos, resto) in [(30, 20, 26), (20, 10, 15), (12, 6, 9)] {
        let taxa = Fr::novo(total - resto, minutos);
        assert_eq!(Fr::de(queima(total, minutos, resto)), Fr::de(total) / taxa);
    }
}

#[test]
fn gabaritos_recalculados() {
    confere_a_contagem();
    let valida = aula_do_curso(ID);
    // Para p de 1 a 12, f múltiplo de p até 240 e n de 1 a 20, o valor certo vem da `tabela`; só a fórmula certa acerta
    // todas. A `unidade` de cada (p, f) é calculada uma vez.
    let mut referencia: Vec<((i64, i64, i64), Fr)> = Vec::new();
    for p in 1..=12 {
        for f in (p..=240).step_by(p as usize) {
            let u = unidade(p, f);
            for n in 1..=20 {
                referencia.push(((p, f, n), soma_de(u, n)));
            }
        }
    }
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_formulas(p, &REGRA, |formula| {
            referencia
                .iter()
                .all(|((p, f, n), certo)| formula(*p, *f, *n) == *certo)
        }),
    });
}

/// Cada alternativa errada de texto de `v-regra` é exatamente o resultado do jeito errado de fazer a conta.
fn confere_os_erros_de_texto() {
    for (texto, formula, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        for (p, f, n) in [(3, 180, 8), (6, 54, 15), (5, 35, 12)] {
            let esperado = valor_do_erro(erro.expect("tem erro"), (p, f), n);
            assert_eq!(formula(p, f, n), esperado, "`{texto}`");
        }
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 17);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 3 ovos para 180 gramas; com 5 ovos, por três jeitos.
    let (ovos, gramas) = RECEITA;
    let novos = OVOS_PEDIDOS;
    let por_ovo = unidade(ovos, gramas).inteiro();
    let resposta = tabela(ovos, gramas, novos).inteiro();
    let dobro = tabela(ovos, gramas, 2 * ovos).inteiro();
    assert_eq!(dobro - por_ovo, resposta);
    assert_eq!(tabela(ovos, gramas, 2 * ovos - 1).inteiro(), resposta);
    let cruzado = gramas * novos;
    assert_eq!(cruzado / ovos, resposta);
    assert_eq!(cruzado % ovos, 0);
    // O que 2 ovos a mais não fazem: somar 2 gramas.
    let extra = novos - ovos;
    let errado = aditivo(ovos, gramas, novos).inteiro();
    assert_eq!(errado, gramas + extra);
    assert_ne!(errado, resposta);
    // O caminho inverso: 420 gramas.
    let ovos_inversos = quantos_com(ovos, gramas, FARINHA_INVERSA);
    // O segundo exemplo: a razão 2 para 3 com 12 meninas.
    let (meninos, meninas) = SALA;
    let grupos = MENINAS_DA_SALA / meninas;
    let da_sala = so_um(
        (0..99)
            .filter(|m| m * meninas == MENINAS_DA_SALA * meninos)
            .collect(),
    );
    assert_eq!(grupos * meninos, da_sala);

    let esperadas = [
        format!("{gramas} ÷ {ovos} = {por_ovo}"),
        format!("{por_ovo} × {novos} = {resposta}"),
        format!("{gramas} × 2 = {dobro}"),
        format!("{dobro} − {por_ovo} = {resposta}"),
        format!("{gramas} × {novos} = {cruzado}"),
        format!("{cruzado} ÷ {ovos} = {resposta}"),
        format!("{gramas} + {extra} = {errado}"),
        format!("{FARINHA_INVERSA} ÷ {por_ovo} = {ovos_inversos}"),
        format!("{meninos} para {meninas}"),
        format!("{MENINAS_DA_SALA} ÷ {meninas} = {grupos}"),
        format!("{grupos} × {meninos} = {da_sala}"),
        // Os termos são definidos antes de serem usados nas perguntas.
        "ser proporcional".to_string(),
        "o valor de um".to_string(),
        "a regra de três".to_string(),
        "a razão compara duas quantidades".to_string(),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "receita de bolo");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{ovos} ovos → {gramas} gramas; {novos} ovos → ?"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{resposta} gramas"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("{FARINHA_INVERSA} ÷ {por_ovo} = {ovos_inversos} ovos"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "{meninos} : {meninas}; {MENINAS_DA_SALA} meninas → {MENINAS_DA_SALA} ÷ {meninas} × {meninos} = {da_sala} meninos"
        ),
    );
    confere_quadro(
        aula,
        "q-um",
        &format!("{gramas} ÷ {ovos} = {por_ovo}; {por_ovo} × {novos} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-tabela",
        &format!(
            "{ovos} → {gramas}; {} → {dobro}; {novos} → {dobro} − {por_ovo} = {resposta}",
            2 * ovos
        ),
    );
    confere_quadro(
        aula,
        "q-regra",
        &format!("{gramas} × {novos} = {cruzado}; {cruzado} ÷ {ovos} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{gramas} + {extra} = {errado}: não"),
    );
    // Variações: 5 lápis por 7 reais; 15 é 3 vezes 5. O sino: 3 batidas têm 2 intervalos.
    let (lapis, preco) = LAPIS;
    let fator = 15 / lapis;
    assert_eq!(15 % lapis, 0);
    let preco_de_15 = tabela(lapis, preco, 15).inteiro();
    assert_eq!(preco * fator, preco_de_15);
    confere_quadro(
        aula,
        "q-var-lapis",
        &format!("{lapis} → {preco}; 15 = {fator} × {lapis} → {preco_de_15}"),
    );
    let (batidas_dadas, _) = SINO;
    confere_quadro(
        aula,
        "q-var-sino",
        &format!("{batidas_dadas} batidas = {} intervalos", batidas_dadas - 1),
    );
    confere_quadro(aula, "q-sint-1", "ache o valor de 1 e multiplique");
    confere_quadro(aula, "q-sint-2", "os produtos cruzados são iguais");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-oito-ovos",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-lapis",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sino",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-um-ovo",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-farinha-540",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-regra",
            &[C::Generalizacao],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
    ];
    confere_variacao(valida.aula(), &esperado);
}

#[test]
fn contagens() {
    let valida = aula_do_curso(ID);
    confere_estrutura_padrao(
        valida.aula(),
        [
            ("p-tinta", "ref-opm-2024-q1"),
            ("p-clube", "ref-obm-2007-n1-q9"),
            ("p-vela", "ref-obm-2006-n1-q1"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OPM 2024 Q1 (só a estrutura): com a/65 = b/39, se a = 130 (o dobro de 65), então b = 78 (o dobro de 39), pela mesma
    // `unidade` de b para cada a.
    let b_por_a = unidade(65, 39);
    let b: i64 = so_um((0..500).filter(|b| b * 65 == 130 * 39).collect());
    assert_eq!(Fr::de(130) * b_por_a, Fr::de(b));
    assert_eq!(b, 2 * 39);
    // OBM 2007 Q9: as razões 2 para 3 e 8 para 1 dão 40 adultos para 3 crianças, com `mmc(3, 8)` mulheres.
    let mulheres = mmc(3, 8);
    let (homens, criancas) = (mulheres / 3 * 2, mulheres / 8);
    assert_eq!((homens + mulheres, criancas), (40, 3));
    // OBM 2006 Q1: de 4000 para 3520 em 6 horas são 80 bolinhas por hora; tirar 2000 leva 25 horas, e às 10 h, mais 25 h,
    // dá 11 h do dia seguinte.
    let tiradas = 4000 - 3520;
    assert_eq!(tiradas / 6, 80);
    let horas = queima(2000, 6, 2000 - tiradas);
    assert_eq!(horas, 25);
    assert_eq!((10 + horas) % 24, 11);
}
