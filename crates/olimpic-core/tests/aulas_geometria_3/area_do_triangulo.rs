//! `aulas/area-do-triangulo.json`: a área do triângulo como metade do retângulo de mesma base e mesma altura. Todo
//! triângulo é uma lista de vértices inteiros e a área sai de `area_do_poligono` (cadarço e contagem de pontos, em
//! `main.rs`); o segundo caminho é o método da aula (cortar pela altura, completar o retângulo, base × altura ÷ 2). Os
//! erros saem da regra de cada um: não dividir por 2, usar o lado inclinado como altura, usar como base o segmento até o
//! pé da altura e, no caminho inverso, não dobrar a área.

use crate::comum::aulas::Caso::{Num, Proprio};
use crate::comum::aulas::*;
use crate::{Ponto, area_do_poligono, area_dobrada, dobro_da_area};
use olimpic_core::aula::{
    Aula, CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M, Pergunta,
};

const ID: &str = "area-do-triangulo";

const SEM_METADE: &str = "e-sem-metade";
const LADO_INCLINADO: &str = "e-lado-inclinado";
const BASE_COM_A_PARTE_DE_FORA: &str = "e-base-com-a-parte-de-fora";
const INVERSO_SEM_DOBRO: &str = "e-inverso-sem-dobro";

// ---------------------------------------------------------------------------------------------------------------
// Os triângulos
// ---------------------------------------------------------------------------------------------------------------

/// Um triângulo pelos três números do enunciado: a base, o pé da altura (a distância do pé até a ponta esquerda da
/// base; passa de `base` quando a altura cai fora) e a altura.
type Medidas = (i64, i64, i64);

/// O triângulo de base na reta de baixo: (0, 0), (base, 0) e a ponta de cima, a `altura` acima do ponto `pe` da reta.
fn triangulo((base, pe, altura): Medidas) -> [Ponto; 3] {
    [(0, 0), (base, 0), (pe, altura)]
}

fn area(medidas: Medidas) -> i64 {
    area_do_poligono(&triangulo(medidas))
}

/// O comprimento do segmento entre dois pontos, que o teste exige inteiro.
fn comprimento(a: Ponto, b: Ponto) -> i64 {
    let quadrado = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    (0..=quadrado)
        .find(|c| c * c == quadrado)
        .unwrap_or_else(|| panic!("o segmento {a:?}-{b:?} não tem comprimento inteiro"))
}

/// O lado inclinado do enunciado, o da esquerda; o teste confere que o da direita mede o mesmo.
fn lado_inclinado((base, pe, altura): Medidas) -> i64 {
    let lado = comprimento((0, 0), (pe, altura));
    assert_eq!(lado, comprimento((base, 0), (pe, altura)), "os dois lados");
    lado
}

/// As alturas de 1 a 100 de um triângulo de `base` e `area` dadas (a área em dobro é conferida pelos dois caminhos).
fn alturas_com_area(base: i64, area: i64) -> Vec<i64> {
    (1..=100)
        .filter(|h| dobro_da_area(&triangulo((base, 0, *h))) == 2 * area)
        .collect()
}

/// As bases de 1 a 100 de um triângulo de `altura` e `area` dadas.
fn bases_com_area(altura: i64, area: i64) -> Vec<i64> {
    (1..=100)
        .filter(|b| dobro_da_area(&triangulo((*b, 1, altura))) == 2 * area)
        .collect()
}

/// O que o erro `e-inverso-sem-dobro` responde: a área dividida pela medida dada, sem dobrar.
fn sem_dobro(area: i64, medida: i64) -> i64 {
    assert_eq!(area % medida, 0, "a conta do erro é exata");
    area / medida
}

/// O valor de cada erro que parte de um triângulo, refeito da regra do erro (nunca digitado).
fn valor_do_erro(erro: &str, medidas: Medidas) -> i64 {
    let (base, pe, altura) = medidas;
    match erro {
        // Base vezes altura, sem dividir por 2: o dobro da área, o retângulo inteiro.
        SEM_METADE => area_dobrada(&triangulo(medidas)),
        // O lado inclinado no lugar da altura.
        LADO_INCLINADO => base * lado_inclinado(medidas) / 2,
        // O segmento até o pé da altura como base: o triângulo de base `pe` e a mesma altura.
        BASE_COM_A_PARTE_DE_FORA => area_do_poligono(&[(0, 0), (pe, 0), (pe, altura)]),
        outro => panic!("`{outro}` não parte de um triângulo"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os dados do enunciado
// ---------------------------------------------------------------------------------------------------------------

/// A âncora: base 8, a ponta de cima 6 acima do ponto a 3 da ponta esquerda.
const ANCORA: Medidas = (8, 3, 6);
/// O problema inverso da exposição: área 24 e base 12.
const INVERSO: (i64, i64) = (24, 12);
/// O segundo exemplo: base 4 e a ponta 6 acima de um ponto 3 à direita do fim da base (a altura cai fora).
const FORA: (i64, i64, i64) = (4, 3, 6);
/// O terreno da exploração: base 10, a ponta 4 acima do ponto a 7 da ponta esquerda.
const TERRENO: Medidas = (10, 7, 4);
const TERRENO_GRANDE: (i64, i64) = (80, 10);
const BASE_9: Medidas = (9, 4, 6);
const DEITADO: (i64, i64) = (8, 7);
const COM_LADOS: Medidas = (6, 3, 4);
const COM_QUINA: Medidas = (12, 12, 5);
const BASE_DESCONHECIDA: (i64, i64) = (44, 4);
const BASE_14: Medidas = (14, 5, 9);
const BASE_6: Medidas = (6, 2, 7);
/// A saída: base 6, a ponta 5 acima de um ponto 4 à direita do fim da base.
const OBTUSO: (i64, i64, i64) = (6, 4, 5);
const ALTURA_DESCONHECIDA: (i64, i64) = (35, 7);

/// A janela: 2 fileiras de 3 vidros; 3 metades e 1 vidro inteiro de adesivo, de 300 centímetros quadrados.
const VIDROS: i64 = 2 * 3;
const METADES: i64 = 3;
const INTEIROS: i64 = 1;
const ADESIVO: i64 = 300;
/// O ladrilho: as diagonais do losango.
const DIAGONAIS: (i64, i64) = (12, 8);
/// O terreno: 12 por 8, uma cerca até 3 acima do canto de baixo do lado direito, e o pedaço da esquerda com 6 a mais.
const CERCADO: (i64, i64) = (12, 8);
const CERCA_NO_LADO: i64 = 3;
const A_MAIS: i64 = 6;

/// O vidro, por varredura de 1 a 1000: o `v` em que as `metades` e os `inteiros` de adesivo somam `adesivo`.
fn vidro(adesivo: i64, metades: i64, inteiros: i64) -> i64 {
    so_um(
        (1..=1000)
            .filter(|v| metades * v + 2 * inteiros * v == 2 * adesivo)
            .collect(),
    )
}

/// O que fica sem adesivo, com o vidro achado a partir do adesivo.
fn sem_adesivo(metades: i64, inteiros: i64) -> i64 {
    VIDROS * vidro(ADESIVO, metades, inteiros) - ADESIVO
}

/// O losango de diagonais `d1` (deitada) e `d2` (em pé): os quatro vértices nas pontas das diagonais.
fn losango((d1, d2): (i64, i64)) -> [Ponto; 4] {
    [(d1 / 2, 0), (d1, d2 / 2), (d1 / 2, d2), (0, d2 / 2)]
}

/// O terreno de 12 por 8 cortado por duas cercas do canto de baixo à esquerda: devolve a área do pedaço do meio e o
/// que cada erro dá. A segunda cerca vai ao lado de cima, no ponto `x` em que o pedaço da esquerda tem `A_MAIS` a mais
/// que o de baixo.
fn pedaco_do_meio() -> i64 {
    let (largura, altura) = CERCADO;
    let baixo = area_do_poligono(&[(0, 0), (largura, 0), (largura, CERCA_NO_LADO)]);
    let x = so_um(
        (1..=largura)
            .filter(|x| area_do_poligono(&[(0, 0), (0, altura), (*x, altura)]) == baixo + A_MAIS)
            .collect(),
    );
    area_do_poligono(&[
        (0, 0),
        (largura, CERCA_NO_LADO),
        (largura, altura),
        (x, altura),
    ])
}

/// O mesmo problema sem dividir os triângulos por 2: cada triângulo vira o retângulo inteiro.
fn pedaco_do_meio_sem_metade() -> i64 {
    let (largura, altura) = CERCADO;
    let baixo = area_dobrada(&[(0, 0), (largura, 0), (largura, CERCA_NO_LADO)]);
    largura * altura - baixo - (baixo + A_MAIS)
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem: a múltipla escolha de fórmulas.
enum Especifico {
    /// `v-regra`: a área de um triângulo de base B e altura H.
    Regra,
}
use Especifico::Regra;

/// A fórmula de uma alternativa de `v-regra`: o valor dela, dados B e H.
type FormulaDoTriangulo = fn(i64, i64) -> Numero;

/// `v-regra`, na ordem do JSON: (texto, a fórmula, erro).
const REGRA: [(&str, FormulaDoTriangulo, Option<&str>); 5] = [
    ("B + H", |b, h| inteiro(b + h), None),
    ("B × H ÷ 2", |b, h| razao(b * h, 2), None),
    ("B × H", |b, h| inteiro(b * h), Some(SEM_METADE)),
    ("B × H ÷ 4", |b, h| razao(b * h, 4), None),
    ("2 × (B + H)", |b, h| inteiro(2 * (b + h)), None),
];

/// Um caso numérico sobre um triângulo: o gabarito sai de `area_do_poligono`, o método da aula é `metodo`, e os `erros`
/// saem das regras de `valor_do_erro`.
fn caso_do_triangulo(medidas: Medidas, metodo: i64, erros: &[&'static str]) -> Caso<Especifico> {
    Num {
        valor: area(medidas),
        metodo,
        erros: erros
            .iter()
            .map(|e| (*e, valor_do_erro(e, medidas)))
            .collect(),
    }
}

/// Um caso numérico sobre um polígono qualquer, com o erro de esquecer a metade.
fn caso_do_poligono(poligono: &[Ponto], metodo: i64) -> Caso<Especifico> {
    Num {
        valor: area_do_poligono(poligono),
        metodo,
        erros: vec![(SEM_METADE, area_dobrada(poligono))],
    }
}

fn casos() -> Vec<Linha<Especifico>> {
    let (base, pe, altura) = ANCORA;
    let (base_t, pe_t, altura_t) = TERRENO;
    let (area_grande, base_grande) = TERRENO_GRANDE;
    let (lado_em_pe, ponta_a) = DEITADO;
    let (area_da_base, altura_da_base) = BASE_DESCONHECIDA;
    let (area_da_altura, base_da_altura) = ALTURA_DESCONHECIDA;
    let (base_o, alem, altura_o) = OBTUSO;
    let obtuso = (base_o, base_o + alem, altura_o);
    let (d1, d2) = DIAGONAIS;
    let (largura, altura_do_terreno) = CERCADO;
    vec![
        // Revisão: as peças da exposição, cada uma com um segundo caminho tirado do triângulo da âncora.
        (
            "r-3-vezes-6",
            vec!["3 × 6"],
            Caso::Conta {
                valor: pe * altura,
                metodo: area_dobrada(&[(0, 0), (pe, 0), (pe, altura)]),
            },
        ),
        (
            "r-5-vezes-6",
            vec!["5 × 6"],
            Caso::Conta {
                valor: (base - pe) * altura,
                metodo: area_dobrada(&[(pe, 0), (base, 0), (pe, altura)]),
            },
        ),
        (
            "r-30-por-2",
            vec!["30 ÷ 2"],
            Caso::Conta {
                valor: (base - pe) * altura / 2,
                metodo: area_do_poligono(&[(pe, 0), (base, 0), (pe, altura)]),
            },
        ),
        // Exploração: o terreno de base 10, a ponta 4 acima do ponto a 7.
        (
            "ex-esquerda",
            vec!["10 metros", "4 metros", "7 metros", "pedaço da esquerda"],
            caso_do_poligono(&[(0, 0), (pe_t, 0), (pe_t, altura_t)], pe_t * altura_t / 2),
        ),
        (
            "ex-fora-direita",
            vec!["10 metros", "4 metros", "7 metros", "10 por 4", "à direita"],
            caso_do_poligono(
                &[(pe_t, altura_t), (base_t, altura_t), (base_t, 0)],
                (base_t - pe_t) * altura_t / 2,
            ),
        ),
        (
            "ex-area",
            vec!["10 metros", "4 metros", "7 metros", "área do terreno"],
            caso_do_triangulo(TERRENO, base_t * altura_t / 2, &[SEM_METADE]),
        ),
        (
            "ex-altura",
            vec!["10 metros", "80 metros quadrados", "altura"],
            Num {
                valor: so_um(alturas_com_area(base_grande, area_grande)),
                metodo: area_grande * 2 / base_grande,
                erros: vec![(INVERSO_SEM_DOBRO, sem_dobro(area_grande, base_grande))],
            },
        ),
        // Variação.
        (
            "v-base-9",
            vec!["9 centímetros", "6 centímetros"],
            caso_do_triangulo(BASE_9, BASE_9.0 * BASE_9.2 / 2, &[SEM_METADE]),
        ),
        (
            "v-deitado",
            vec!["8 metros", "7 metros", "deitado"],
            caso_do_poligono(
                &[(0, 0), (0, lado_em_pe), (ponta_a, lado_em_pe / 2)],
                lado_em_pe * ponta_a / 2,
            ),
        ),
        (
            "v-lado-inclinado",
            vec!["6 centímetros", "5 centímetros", "4 centímetros"],
            caso_do_triangulo(COM_LADOS, COM_LADOS.0 * COM_LADOS.2 / 2, &[LADO_INCLINADO]),
        ),
        (
            "v-quina",
            vec!["12 metros", "5 metros", "canto é reto"],
            caso_do_triangulo(COM_QUINA, COM_QUINA.0 * COM_QUINA.2 / 2, &[SEM_METADE]),
        ),
        (
            "v-base",
            vec!["44 metros quadrados", "4 metros", "base"],
            Num {
                valor: so_um(bases_com_area(altura_da_base, area_da_base)),
                metodo: area_da_base * 2 / altura_da_base,
                erros: vec![(INVERSO_SEM_DOBRO, sem_dobro(area_da_base, altura_da_base))],
            },
        ),
        ("v-regra", vec!["base B", "altura H"], Proprio(Regra)),
        // Síntese.
        (
            "sv-base-14",
            vec!["14 centímetros", "9 centímetros"],
            caso_do_triangulo(BASE_14, BASE_14.0 * BASE_14.2 / 2, &[SEM_METADE]),
        ),
        // Saída.
        (
            "s-base-6",
            vec!["6 metros", "7 metros"],
            caso_do_triangulo(BASE_6, BASE_6.0 * BASE_6.2 / 2, &[SEM_METADE]),
        ),
        (
            "s-obtuso",
            vec!["6 metros", "5 metros", "4 metros", "à direita do fim"],
            // O método: o triângulo grande, até o pé da altura, menos o pedaço de fora.
            caso_do_triangulo(
                obtuso,
                obtuso.1 * obtuso.2 / 2 - alem * obtuso.2 / 2,
                &[BASE_COM_A_PARTE_DE_FORA],
            ),
        ),
        (
            "s-altura",
            vec!["35 metros quadrados", "7 metros", "altura"],
            Num {
                valor: so_um(alturas_com_area(base_da_altura, area_da_altura)),
                metodo: area_da_altura * 2 / base_da_altura,
                erros: vec![(INVERSO_SEM_DOBRO, sem_dobro(area_da_altura, base_da_altura))],
            },
        ),
        // Prática.
        (
            "p-janela",
            vec!["6 vidros", "300 centímetros quadrados", "2 fileiras de 3"],
            Num {
                valor: sem_adesivo(METADES, INTEIROS),
                // O método: 3 metades e 1 inteiro são 5 metades; cada metade tem 300 ÷ 5, e o vidro tem duas.
                metodo: VIDROS * (2 * ADESIVO / (METADES + 2 * INTEIROS)) - ADESIVO,
                // Cada metade contada como vidro inteiro: 3 + 1 vidros cobertos.
                erros: vec![(SEM_METADE, sem_adesivo(0, METADES + INTEIROS))],
            },
        ),
        (
            "p-ladrilho",
            vec!["losango", "12 e 8 centímetros"],
            caso_do_poligono(&losango(DIAGONAIS), d1 * d2 / 2),
        ),
        (
            "p-terreno",
            vec!["12 por 8 metros", "3 metros", "6 metros quadrados a mais"],
            Num {
                valor: pedaco_do_meio(),
                // O método: o terreno menos o pedaço de baixo e o da esquerda, que tem 6 a mais.
                metodo: {
                    let baixo = largura * CERCA_NO_LADO / 2;
                    largura * altura_do_terreno - baixo - (baixo + A_MAIS)
                },
                erros: vec![(SEM_METADE, pedaco_do_meio_sem_metade())],
            },
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Os testes
// ---------------------------------------------------------------------------------------------------------------

/// Os triângulos de `v-regra`: base e altura de 1 a 12, o pé de 0 a 15, com a área inteira.
fn triangulos_da_regra() -> Vec<(i64, i64, i64)> {
    let mut v = Vec::new();
    for b in 1..=12 {
        for h in 1..=12 {
            for p in 0..=15 {
                if (b * h) % 2 == 0 {
                    v.push((b, h, area((b, p, h))));
                }
            }
        }
    }
    v
}

fn confere_regra(p: &Pergunta) {
    let triangulos = triangulos_da_regra();
    // Só a fórmula certa dá a área de todo triângulo.
    confere_formulas(p, &REGRA, |formula| {
        triangulos
            .iter()
            .all(|(b, h, area)| formula(*b, *h) == inteiro(*area))
    });
    // E a fórmula errada com erro é a regra do erro: o retângulo inteiro, o dobro da área.
    for (texto, formula, erro) in REGRA {
        if erro != Some(SEM_METADE) {
            continue;
        }
        for (b, h, _) in &triangulos {
            assert_eq!(
                formula(*b, *h),
                inteiro(valor_do_erro(SEM_METADE, (*b, 0, *h))),
                "`{texto}` não é a regra de {SEM_METADE}"
            );
        }
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_regra(p),
    });
    explicacoes_das_contas(valida.aula());
}

/// As explicações citam o que o teste monta dos dados.
fn explicacoes_das_contas(aula: &Aula) {
    let (base, pe, altura) = TERRENO;
    confere_explicacao(
        aula,
        "ex-esquerda",
        format!(
            "{pe} × {altura} = {} e {} ÷ 2 = {}",
            pe * altura,
            pe * altura,
            pe * altura / 2
        ),
    );
    confere_explicacao(
        aula,
        "ex-fora-direita",
        format!("{base} − {pe} = {}", base - pe),
    );
    confere_explicacao(
        aula,
        "ex-area",
        format!("{base} × {altura} = {}", base * altura),
    );
    let (area_grande, base_grande) = TERRENO_GRANDE;
    confere_explicacao(
        aula,
        "ex-altura",
        format!(
            "{area_grande} × 2 = {}, e {} ÷ {base_grande}",
            area_grande * 2,
            area_grande * 2
        ),
    );
    let (area_da_base, altura_da_base) = BASE_DESCONHECIDA;
    confere_explicacao(
        aula,
        "v-base",
        format!(
            "{area_da_base} × 2 = {}, e {} ÷ {altura_da_base}",
            area_da_base * 2,
            area_da_base * 2
        ),
    );
    let (base_o, alem, altura_o) = OBTUSO;
    let grande = (base_o + alem) * altura_o / 2;
    confere_explicacao(
        aula,
        "s-obtuso",
        format!(
            "{} × {altura_o} ÷ 2 = {grande}; tirando o pedaço de fora, {alem} × {altura_o} ÷ 2 = {}",
            base_o + alem,
            alem * altura_o / 2
        ),
    );
    let vidros = vidro(ADESIVO, METADES, INTEIROS);
    confere_explicacao(
        aula,
        "p-janela",
        format!(
            "{} metades de vidro; cada metade tem {ADESIVO} ÷ {} = {}, e o vidro, {vidros}; {VIDROS} × {vidros} = {}, e {} − {ADESIVO} = {}",
            METADES + 2 * INTEIROS,
            METADES + 2 * INTEIROS,
            ADESIVO / (METADES + 2 * INTEIROS),
            VIDROS * vidros,
            VIDROS * vidros,
            VIDROS * vidros - ADESIVO
        ),
    );
    let (d1, d2) = DIAGONAIS;
    confere_explicacao(
        aula,
        "p-ladrilho",
        format!(
            "{d1} × {d2} = {} e {} ÷ 2 = {}",
            d1 * d2,
            d1 * d2,
            d1 * d2 / 2
        ),
    );
    let (largura, altura_do_terreno) = CERCADO;
    let baixo = area_do_poligono(&[(0, 0), (largura, 0), (largura, CERCA_NO_LADO)]);
    confere_explicacao(
        aula,
        "p-terreno",
        format!(
            "{largura} por {CERCA_NO_LADO}, isto é, {baixo}; o da esquerda tem {baixo} + {A_MAIS} = {}; o terreno tem {largura} × {altura_do_terreno} = {}, e {} − {baixo} − {} = {}",
            baixo + A_MAIS,
            largura * altura_do_terreno,
            largura * altura_do_terreno,
            baixo + A_MAIS,
            pedaco_do_meio()
        ),
    );
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 17);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let (base, pe, altura) = ANCORA;

    // Âncora, jeito 1: a altura corta em dois triângulos retângulos; cada um é metade de um retângulo.
    let esquerda = area_do_poligono(&[(0, 0), (pe, 0), (pe, altura)]);
    let direita = area_do_poligono(&[(pe, 0), (base, 0), (pe, altura)]);
    let resto = base - pe;
    assert_eq!(
        esquerda + direita,
        area(ANCORA),
        "os dois pedaços cobrem tudo"
    );
    // Jeito 2: o retângulo em volta menos os dois pedaços de fora, que têm a área dos dois pedaços de dentro.
    let em_volta = base * altura;
    let fora_esquerda = area_do_poligono(&[(0, 0), (0, altura), (pe, altura)]);
    let fora_direita = area_do_poligono(&[(base, 0), (base, altura), (pe, altura)]);
    assert_eq!((fora_esquerda, fora_direita), (esquerda, direita));
    assert_eq!(em_volta - fora_esquerda - fora_direita, area(ANCORA));
    // Jeito 3: a fórmula, e a área é metade do retângulo em volta.
    assert_eq!(2 * area(ANCORA), em_volta);
    let a = area(ANCORA);

    // O caminho inverso: a área 24 e a base 12 dão a altura 4 pela varredura.
    let (area_inversa, base_inversa) = INVERSO;
    let altura_inversa = so_um(alturas_com_area(base_inversa, area_inversa));
    // O segundo exemplo: a altura cai fora; o triângulo grande menos o pedaço de fora.
    let (base_f, alem_f, altura_f) = FORA;
    let pe_f = base_f + alem_f;
    let retangulo_f = pe_f * altura_f;
    let grande = area_do_poligono(&[(0, 0), (pe_f, 0), (pe_f, altura_f)]);
    let de_fora = area_do_poligono(&[(base_f, 0), (pe_f, 0), (pe_f, altura_f)]);
    let do_exemplo = area((base_f, pe_f, altura_f));
    assert_eq!(grande - de_fora, do_exemplo);

    confere_falas(
        &falas,
        &[
            // As três peças da revisão aparecem nas falas.
            format!("{pe} × {altura} = {}", pe * altura),
            format!("{resto} × {altura} = {}", resto * altura),
            format!("{} ÷ 2 = {direita}", resto * altura),
            format!("{} ÷ 2 = {esquerda}", pe * altura),
            format!("{base} − {pe} = {resto}"),
            format!("{esquerda} + {direita} = {a}"),
            format!("{base} × {altura} = {em_volta}"),
            format!("{em_volta} − {esquerda} − {direita} = {a}"),
            format!("{base} × {altura} ÷ 2 = {a}"),
            format!("{area_inversa} × 2 = {}", area_inversa * 2),
            format!("{} ÷ {base_inversa} = {altura_inversa}", area_inversa * 2),
            format!("{pe_f} × {altura_f} = {retangulo_f}"),
            format!("{retangulo_f} ÷ 2 = {grande}"),
            format!("{alem_f} × {altura_f} ÷ 2 = {de_fora}"),
            format!("{grande} − {de_fora} = {do_exemplo}"),
            format!("{base_f} × {altura_f} ÷ 2 = {do_exemplo}"),
        ],
    );

    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("base {base}, altura {altura} (pé a {pe} da ponta)"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{a} centímetros quadrados"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!(
            "{area_inversa} × 2 = {}; {} ÷ {base_inversa} = {altura_inversa}",
            area_inversa * 2,
            area_inversa * 2
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{pe_f} × {altura_f} ÷ 2 = {grande}; {grande} − {de_fora} = {do_exemplo}"),
    );
    confere_quadro(
        aula,
        "q-cortar",
        &format!(
            "{pe} × {altura} ÷ 2 = {esquerda}; {resto} × {altura} ÷ 2 = {direita}; {esquerda} + {direita} = {a}"
        ),
    );
    confere_quadro(
        aula,
        "q-completar",
        &format!("{base} × {altura} = {em_volta}; {em_volta} − {esquerda} − {direita} = {a}"),
    );
    confere_quadro(aula, "q-formula", &format!("{base} × {altura} ÷ 2 = {a}"));
    confere_quadro(aula, "q-cuidado", "lado inclinado não é altura");
    // A variação: base 6, lados 5, altura 4; e o canto reto.
    let (base_l, _, altura_l) = COM_LADOS;
    confere_quadro(
        aula,
        "q-var-inclinado",
        &format!(
            "base {base_l}, lados {}, altura {altura_l}: {base_l} × {altura_l} ÷ 2",
            lado_inclinado(COM_LADOS)
        ),
    );
    confere_quadro(aula, "q-var-quina", "canto reto: a altura é um lado");
    confere_quadro(
        aula,
        "q-sint-1",
        "triângulo = metade do retângulo: B × H ÷ 2",
    );
    confere_quadro(aula, "q-sint-2", "altura: em pé, da ponta à reta da base");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-base-9",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-deitado",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-lado-inclinado",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quina",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-base",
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
            ("p-janela", "ref-obmep-2019-n1-q4"),
            ("p-ladrilho", "ref-obm-2025-n1-q2"),
            ("p-terreno", "ref-obmep-2019-n1-q11"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OBM 2025 Q2: o quadrado de diagonal 2, de vértices (1,0), (2,1), (1,2), (0,1), tem área 2 (dobro 4), e o lado ao
    // quadrado é 2; os quatro triângulos que as diagonais formam têm meio quadradinho cada (dobro 1).
    let quadrado = [(1, 0), (2, 1), (1, 2), (0, 1)];
    assert_eq!(dobro_da_area(&quadrado), 4);
    let lado_ao_quadrado =
        (quadrado[1].0 - quadrado[0].0).pow(2) + (quadrado[1].1 - quadrado[0].1).pow(2);
    assert_eq!(dobro_da_area(&quadrado) / 2, lado_ao_quadrado);
    let centro = (1, 1);
    for i in 0..4 {
        let triangulo = [centro, quadrado[i], quadrado[(i + 1) % 4]];
        assert_eq!(dobro_da_area(&triangulo), 1);
    }
}
