//! `aulas/escala-e-velocidade.json`: distância, tempo e velocidade com horas e minutos, velocidade média e escala de
//! mapa. A força bruta **conta**: `km_andados` soma, minuto a minuto, o que se anda em 1 minuto; `minutos_para` anda até
//! chegar à distância; `escala` varre os quilômetros em centésimos. O método da aula é a conta com `Fr`
//! (velocidade × minutos ÷ 60). Cada erro previsto é uma função que faz a conta do jeito errado.

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "escala-e-velocidade";

/// Minutos de uma hora, centímetros de um quilômetro e metros de um quilômetro.
const MIN_POR_HORA: i64 = 60;
const CM_POR_KM: i64 = 100_000;
const M_POR_KM: i64 = 1_000;

// ---------------------------------------------------------------------------------------------------------------
// Contas
// ---------------------------------------------------------------------------------------------------------------

/// A duração de `horas` horas e `minutos` minutos, em minutos.
fn duracao(horas: i64, minutos: i64) -> i64 {
    horas * MIN_POR_HORA + minutos
}

/// Quanto se anda em `minutos` minutos a `v` quilômetros por hora, por força bruta: soma, minuto a minuto, o que se anda
/// em 1 minuto (`v ÷ 60`).
fn km_andados(v: i64, minutos: i64) -> Fr {
    soma_de(Fr::novo(v, MIN_POR_HORA), minutos)
}

/// Quantos minutos se leva para andar `km` quilômetros a `v` por hora: anda minuto a minuto (de 1 a 1999) e guarda o
/// minuto em que se chega exatamente à distância (`so_um`).
fn minutos_para(v: i64, km: i64) -> i64 {
    let passo = Fr::novo(v, MIN_POR_HORA);
    let mut andados = Fr::de(0);
    let mut chegadas = Vec::new();
    for minuto in 1..2000 {
        andados = andados + passo;
        if andados == Fr::de(km) {
            chegadas.push(minuto);
        }
    }
    so_um(chegadas)
}

/// O método da aula: velocidade × minutos ÷ 60.
fn metodo(v: i64, minutos: i64) -> Fr {
    Fr::de(v) * Fr::novo(minutos, MIN_POR_HORA)
}

/// Os quilômetros de verdade de `cm` centímetros num mapa de escala 1 para `n`, por força bruta: o único número de
/// centésimos de quilômetro `k` com `k × 100.000 == cm × n × 100`.
fn escala(cm: i64, n: i64) -> Fr {
    let k = so_um(
        (1..=cm * n)
            .filter(|k| k * CM_POR_KM == cm * n * 100)
            .collect::<Vec<i64>>(),
    );
    Fr::novo(k, 100)
}

/// A regra do erro `e-minuto-como-decimal`, no tempo dado: lê a parte depois da vírgula como minutos (1,5 hora como 1 h
/// 50 min). Devolve os minutos.
fn decimal_como_minutos(horas: Fr) -> i64 {
    let texto = horas.decimal().expect("decimal exato");
    let (inteira, decimais) = texto.split_once(',').unwrap_or((texto.as_str(), ""));
    let decimais = format!("{decimais:0<2}");
    inteira.parse::<i64>().expect("horas inteiras") * MIN_POR_HORA
        + decimais.parse::<i64>().expect("minutos")
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de fazer a conta.

/// `e-minuto-como-decimal`: trata os minutos de uma duração como centésimos de hora (2 h 20 min como 2,2 horas).
fn minuto_como_decimal(v: i64, minutos: i64) -> Fr {
    Fr::de(v) * (Fr::de(minutos / MIN_POR_HORA) + Fr::novo(minutos % MIN_POR_HORA, 100))
}

/// `e-media-das-velocidades`: a média simples das duas velocidades.
fn media_das_velocidades(v1: i64, v2: i64) -> Fr {
    Fr::novo(v1 + v2, 2)
}

/// `e-multiplica-no-tempo`: multiplica a distância pela velocidade para achar o tempo.
fn multiplica_no_tempo(km: i64, v: i64) -> Fr {
    Fr::de(km * v)
}

/// `e-unidade-errada`: passa de centímetros a quilômetros dividindo por 1.000.
fn unidade_errada(cm: i64, n: i64) -> Fr {
    Fr::novo(cm * n, M_POR_KM)
}

// Os dados dos problemas, na ordem da aula.
/// O ônibus da âncora: 60 quilômetros por hora.
const ONIBUS: i64 = 60;
/// A âncora: 2 horas e 20 minutos.
const ANCORA: (i64, i64) = (2, 20);
/// O pedaço de tempo do terceiro jeito: 10 minutos.
const PEDACO_MIN: i64 = 10;
/// O caminho inverso da exposição: 150 quilômetros.
const KM_INVERSO: i64 = 150;
/// O mapa do segundo exemplo: escala 1 para 500.000 e duas cidades a 7 centímetros.
const MAPA_EXEMPLO: i64 = 500_000;
const CM_DAS_CIDADES: i64 = 7;
/// A ciclista da exploração: 18 quilômetros por hora.
const CICLISTA: i64 = 18;
/// O carro de `v-media`: 120 quilômetros, ida a 60 e volta a 40.
const VIAGEM: (i64, i64, i64) = (120, 60, 40);
/// O Caio de `p-volta`: ida a 100 quilômetros por hora durante 30 minutos; a volta leva 50 minutos.
const CAIO: (i64, i64, i64) = (100, 30, 50);

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// O caso que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `v-regra`: a distância em quilômetros como fórmula de velocidade e minutos.
    Regra,
}
use Especifico::Regra;

/// `v-regra`: cada alternativa como função de (V, M).
type Formula = fn(i64, i64) -> Fr;
const REGRA: [(&str, Formula, Option<&str>); 5] = [
    ("V × M", |v, m| Fr::de(v * m), None),
    ("V × M ÷ 60", metodo, None),
    (
        "V × M ÷ 100",
        |v, m| Fr::novo(v * m, 100),
        Some("e-minuto-como-decimal"),
    ),
    ("V ÷ M × 60", |v, m| Fr::novo(v, m) * Fr::de(60), None),
    ("M ÷ 60", |_, m| Fr::novo(m, MIN_POR_HORA), None),
];

fn casos() -> Vec<Linha<Especifico, Fr>> {
    let de = Fr::de;
    let (horas, minutos) = ANCORA;
    let (distancia, ida, volta) = VIAGEM;
    // `v-media`: tempo da ida e da volta, e a velocidade média pela distância toda ÷ tempo todo.
    let minutos_totais = minutos_para(ida, distancia) + minutos_para(volta, distancia);
    let media = Fr::de(2 * distancia) / Fr::de(minutos_totais) * de(MIN_POR_HORA);
    // `p-volta`: a distância da ida e a velocidade que a refaz nos minutos da volta.
    let (v_ida, min_ida, min_volta) = CAIO;
    let da_ida = km_andados(v_ida, min_ida);
    let na_volta: i64 = so_um(
        (1..500)
            .filter(|v| km_andados(*v, min_volta) == da_ida)
            .collect(),
    );
    vec![
        // Revisão: as peças da exposição (o que o ônibus anda em 20, 120 e 10 minutos).
        (
            "r-60-por-3",
            vec!["60 ÷ 3"],
            Conta {
                valor: de(60) / de(3),
                metodo: km_andados(ONIBUS, minutos),
            },
        ),
        (
            "r-60-vezes-2",
            vec!["60 × 2"],
            Conta {
                valor: de(60) * de(2),
                metodo: km_andados(ONIBUS, duracao(horas, 0)),
            },
        ),
        (
            "r-60-por-6",
            vec!["60 ÷ 6"],
            Conta {
                valor: de(60) / de(6),
                metodo: km_andados(ONIBUS, PEDACO_MIN),
            },
        ),
        // Exploração: uma ciclista a 18 quilômetros por hora.
        (
            "ex-metros-por-minuto",
            vec!["18 quilômetros por hora", "1 minuto"],
            exato(
                km_andados(CICLISTA, 1) * de(M_POR_KM),
                de(CICLISTA * M_POR_KM) / de(MIN_POR_HORA),
                &[],
            ),
        ),
        (
            "ex-uma-hora-e-quarenta",
            vec!["18 quilômetros por hora", "1 hora e 40 minutos"],
            exato(
                km_andados(CICLISTA, duracao(1, 40)),
                de(CICLISTA) + de(CICLISTA) / de(3) * de(2),
                &[(
                    "e-minuto-como-decimal",
                    minuto_como_decimal(CICLISTA, duracao(1, 40)),
                )],
            ),
        ),
        (
            "ex-cinquenta-minutos",
            vec!["18 quilômetros por hora", "50 minutos"],
            exato(
                km_andados(CICLISTA, 50),
                de(CICLISTA) / de(6) * de(5),
                &[("e-minuto-como-decimal", minuto_como_decimal(CICLISTA, 50))],
            ),
        ),
        (
            "ex-tempo",
            vec!["18 quilômetros por hora", "27 quilômetros"],
            exato(
                de(minutos_para(CICLISTA, 27)),
                de(27) / de(CICLISTA) * de(MIN_POR_HORA),
                &[
                    (
                        "e-minuto-como-decimal",
                        de(decimal_como_minutos(de(27) / de(CICLISTA))),
                    ),
                    ("e-multiplica-no-tempo", multiplica_no_tempo(27, CICLISTA)),
                ],
            ),
        ),
        // Variação.
        (
            "v-padrao",
            vec!["60 quilômetros por hora", "3 horas e 40 minutos"],
            exato(
                km_andados(ONIBUS, duracao(3, 40)),
                de(ONIBUS) * de(3) + de(ONIBUS) / de(3) * de(2),
                &[(
                    "e-minuto-como-decimal",
                    minuto_como_decimal(ONIBUS, duracao(3, 40)),
                )],
            ),
        ),
        (
            "v-tartaruga",
            vec!["6 metros por minuto", "1 hora e meia"],
            exato(
                soma_de(de(6), duracao(1, 30)),
                de(6) * de(duracao(1, 30)),
                &[],
            ),
        ),
        (
            "v-media",
            vec![
                "120 quilômetros",
                "60 quilômetros por hora",
                "40 quilômetros por hora",
            ],
            exato(
                media,
                de(2 * distancia) / (de(distancia) / de(ida) + de(distancia) / de(volta)),
                &[("e-media-das-velocidades", media_das_velocidades(ida, volta))],
            ),
        ),
        (
            "v-meio-minuto",
            vec!["60 quilômetros por hora", "meio minuto"],
            exato(
                km_andados(ONIBUS, 1) / de(2),
                Fr::novo(ONIBUS, MIN_POR_HORA) * Fr::novo(1, 2),
                &[],
            ),
        ),
        (
            "v-velocidade",
            vec!["225 quilômetros", "2 horas e 30 minutos"],
            exato(
                de(so_um(
                    (1..500)
                        .filter(|v| km_andados(*v, duracao(2, 30)) == de(225))
                        .collect(),
                )),
                de(225) / Fr::novo(duracao(2, 30), MIN_POR_HORA),
                &[],
            ),
        ),
        (
            "v-regra",
            vec!["V quilômetros por hora", "M minutos"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-uma-hora-e-vinte",
            vec!["45 quilômetros por hora", "1 hora e 20 minutos"],
            exato(
                km_andados(45, duracao(1, 20)),
                de(45) + de(45) / de(3),
                &[(
                    "e-minuto-como-decimal",
                    minuto_como_decimal(45, duracao(1, 20)),
                )],
            ),
        ),
        // Saída.
        (
            "s-distancia",
            vec!["72 quilômetros por hora", "25 minutos"],
            exato(
                km_andados(72, 25),
                Fr::novo(72, MIN_POR_HORA) * de(25),
                &[("e-minuto-como-decimal", minuto_como_decimal(72, 25))],
            ),
        ),
        (
            "s-tempo",
            vec!["80 quilômetros por hora", "100 quilômetros"],
            exato(
                de(minutos_para(80, 100)),
                de(100) / de(80) * de(MIN_POR_HORA),
                &[(
                    "e-minuto-como-decimal",
                    de(decimal_como_minutos(de(100) / de(80))),
                )],
            ),
        ),
        (
            "s-escala",
            vec!["1 para 50.000", "6 centímetros"],
            exato(
                escala(6, 50_000),
                de(6) * Fr::novo(50_000, CM_POR_KM),
                &[("e-unidade-errada", unidade_errada(6, 50_000))],
            ),
        ),
        // Prática.
        (
            "p-trem",
            vec!["300 quilômetros por hora", "45 quilômetros"],
            exato(
                de(minutos_para(300, 45)),
                de(45) / (de(300) / de(MIN_POR_HORA)),
                &[],
            ),
        ),
        (
            "p-ritmo",
            vec!["1 quilômetro a cada 5 minutos"],
            exato(
                de(so_um(
                    (1..100).filter(|v| km_andados(*v, 5) == de(1)).collect(),
                )),
                de(MIN_POR_HORA) / de(5),
                &[],
            ),
        ),
        (
            "p-volta",
            vec!["30 minutos", "100 quilômetros por hora", "50 minutos"],
            exato(
                de(na_volta),
                da_ida / Fr::novo(min_volta, MIN_POR_HORA),
                &[],
            ),
        ),
    ]
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Regra => erros_da_tabela(&REGRA),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------------------------

/// A contagem confere com o método, e os auxiliares fazem o que dizem.
fn confere_a_contagem() {
    for v in 1..=30 {
        for m in 1..=130 {
            assert_eq!(km_andados(v, m), metodo(v, m), "{v} por hora, {m} minutos");
        }
    }
    // O tempo desfaz a distância; a escala é cm × n ÷ 100.000.
    assert_eq!(minutos_para(60, 150), 150);
    assert_eq!(minutos_para(30, 45), 90);
    for (cm, n) in [(7, 500_000), (6, 50_000), (3, 20_000)] {
        assert_eq!(escala(cm, n), Fr::novo(cm * n, CM_POR_KM));
    }
    // O erro das horas decimais lê o que vem depois da vírgula como minutos.
    assert_eq!(decimal_como_minutos(Fr::novo(3, 2)), duracao(1, 50));
    assert_eq!(decimal_como_minutos(Fr::novo(5, 4)), duracao(1, 25));
    assert_eq!(decimal_como_minutos(Fr::novo(11, 5)), duracao(2, 20));
    assert_eq!(decimal_como_minutos(Fr::de(2)), duracao(2, 0));
}

#[test]
fn gabaritos_recalculados() {
    confere_a_contagem();
    let valida = aula_do_curso(ID);
    // Para v de 1 a 120 e m de 1 a 180: só a fórmula certa dá `km_andados` em todas. A distância de cada (v, m) é
    // calculada uma vez, somando um minuto de cada vez.
    let mut referencia: Vec<((i64, i64), Fr)> = Vec::new();
    for v in 1..=120 {
        let passo = Fr::novo(v, MIN_POR_HORA);
        let mut andados = Fr::de(0);
        for m in 1..=180 {
            andados = andados + passo;
            referencia.push(((v, m), andados));
        }
    }
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        Regra => confere_formulas(p, &REGRA, |formula| {
            referencia
                .iter()
                .all(|((v, m), certo)| formula(*v, *m) == *certo)
        }),
    });
}

/// A alternativa errada de texto de `v-regra` é o resultado do jeito errado de fazer a conta (minutos como centésimos
/// de hora, para menos de 1 hora).
fn confere_os_erros_de_texto() {
    for (texto, formula, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        assert_eq!(
            erro.expect("tem erro"),
            "e-minuto-como-decimal",
            "`{texto}`"
        );
        for (v, m) in [(60, 20), (45, 30), (80, 59)] {
            assert_eq!(formula(v, m), minuto_como_decimal(v, m), "`{texto}`");
        }
    }
}

#[test]
fn erros_recalculados() {
    confere_os_erros_de_texto();
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 11);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 60 quilômetros por hora durante 2 h 20 min, por três jeitos.
    let (horas, minutos) = ANCORA;
    let total = duracao(horas, minutos);
    let por_minuto = km_andados(ONIBUS, 1).inteiro();
    assert_eq!(por_minuto * total, km_andados(ONIBUS, total).inteiro());
    let resposta = km_andados(ONIBUS, total).inteiro();
    let das_horas = km_andados(ONIBUS, duracao(horas, 0)).inteiro();
    let do_pedaco = km_andados(ONIBUS, minutos).inteiro();
    assert_eq!(das_horas + do_pedaco, resposta);
    // Os 20 minutos são um terço de hora.
    let terco = Fr::novo(minutos, MIN_POR_HORA);
    assert_eq!(terco, Fr::novo(1, 3));
    assert_eq!(Fr::de(ONIBUS) * terco, Fr::de(do_pedaco));
    // Pedaços de 10 minutos.
    let km_do_pedaco = km_andados(ONIBUS, PEDACO_MIN).inteiro();
    let pedacos = total / PEDACO_MIN;
    assert_eq!(total % PEDACO_MIN, 0);
    assert_eq!(pedacos * km_do_pedaco, resposta);
    // O erro: 2 h 20 min lido como 2,2 horas.
    let horas_decimais = Fr::de(horas) + Fr::novo(minutos, 100);
    let errado = minuto_como_decimal(ONIBUS, total);
    assert_eq!(errado, Fr::de(ONIBUS) * horas_decimais);
    assert_ne!(errado, Fr::de(resposta));
    let decimais = horas_decimais.decimal().expect("2,2");
    // O tempo: 150 quilômetros.
    let minutos_inversos = minutos_para(ONIBUS, KM_INVERSO);
    let horas_inversas = Fr::novo(minutos_inversos, MIN_POR_HORA)
        .decimal()
        .expect("2,5");
    let (h_inv, m_inv) = (
        minutos_inversos / MIN_POR_HORA,
        minutos_inversos % MIN_POR_HORA,
    );
    // O exemplo da velocidade média: a distância toda ÷ o tempo todo (150 em 2,5 horas), conferido andando de volta.
    let media_do_exemplo = Fr::de(KM_INVERSO) / Fr::novo(minutos_inversos, MIN_POR_HORA);
    assert_eq!(
        km_andados(media_do_exemplo.inteiro(), minutos_inversos),
        Fr::de(KM_INVERSO)
    );
    let media_do_exemplo = media_do_exemplo.inteiro();
    // A escala: 1 para 500.000, 7 centímetros.
    let km_por_cm = escala(1, MAPA_EXEMPLO).inteiro();
    let km_das_cidades = escala(CM_DAS_CIDADES, MAPA_EXEMPLO).inteiro();
    assert_eq!(CM_DAS_CIDADES * km_por_cm, km_das_cidades);
    let escrita_escala = com_milhar(MAPA_EXEMPLO);

    let esperadas = [
        format!("{ONIBUS} ÷ {MIN_POR_HORA} = {por_minuto}"),
        format!("{} metros por minuto", com_milhar(M_POR_KM)),
        format!("{horas} × {MIN_POR_HORA} + {minutos} = {total}"),
        format!("{ONIBUS} × {horas} = {das_horas}"),
        format!("{ONIBUS} ÷ {} = {do_pedaco}", terco.d),
        format!("{das_horas} + {do_pedaco} = {resposta}"),
        format!("{ONIBUS} ÷ {} = {km_do_pedaco}", MIN_POR_HORA / PEDACO_MIN),
        format!("{pedacos} × {PEDACO_MIN} = {resposta}"),
        format!("{ONIBUS} × {decimais} = {}", errado.inteiro()),
        format!("{KM_INVERSO} ÷ {ONIBUS} = {horas_inversas}"),
        format!("{h_inv} horas e {m_inv} minutos"),
        format!("1 para {escrita_escala}"),
        format!("{escrita_escala} ÷ {} = {km_por_cm}", com_milhar(CM_POR_KM)),
        format!("{CM_DAS_CIDADES} × {km_por_cm} = {km_das_cidades}"),
        // Os termos são definidos antes de serem usados nas perguntas.
        "Velocidade é a razão entre a distância e o tempo".to_string(),
        "Velocidade média é a distância toda dividida pelo tempo todo".to_string(),
        format!(
            "Quem anda {KM_INVERSO} quilômetros em {horas_inversas} horas faz {KM_INVERSO} ÷ {horas_inversas} = {media_do_exemplo} quilômetros por hora de média"
        ),
        "cada centímetro do mapa vale".to_string(),
    ];
    confere_falas(&falas, &esperadas);
    confere_pecas_da_revisao(aula, "viagem de ônibus");

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!("{ONIBUS} km/h durante {horas} h {minutos} min"),
    );
    confere_quadro(aula, "q-ancora-2", &format!("{resposta} km"));
    confere_quadro(
        aula,
        "q-inverso",
        &format!("{KM_INVERSO} ÷ {ONIBUS} = {horas_inversas} h = {h_inv} h {m_inv} min"),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "1 : {escrita_escala} → 1 cm = {km_por_cm} km; {CM_DAS_CIDADES} × {km_por_cm} = {km_das_cidades} km"
        ),
    );
    confere_quadro(
        aula,
        "q-minuto",
        &format!("{por_minuto} km por minuto; {total} min → {resposta} km"),
    );
    confere_quadro(
        aula,
        "q-partes",
        &format!(
            "{ONIBUS} × {horas} = {das_horas}; {ONIBUS} ÷ {} = {do_pedaco}; {das_horas} + {do_pedaco} = {resposta}",
            terco.d
        ),
    );
    confere_quadro(
        aula,
        "q-pedacos",
        &format!("{PEDACO_MIN} min → {km_do_pedaco} km; {pedacos} × {PEDACO_MIN} = {resposta}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!("{horas} h {minutos} min ≠ {decimais} h"),
    );
    // Variações: a velocidade média da ida e volta e o meio minuto.
    let (distancia, ida, volta) = VIAGEM;
    let h_ida = minutos_para(ida, distancia) / MIN_POR_HORA;
    let h_volta = minutos_para(volta, distancia) / MIN_POR_HORA;
    let km_todos = 2 * distancia;
    let media = Fr::de(km_todos) / Fr::de(h_ida + h_volta);
    confere_quadro(
        aula,
        "q-var-media",
        &format!(
            "{km_todos} km em {h_ida} h + {h_volta} h: {km_todos} ÷ {} = {}",
            h_ida + h_volta,
            media.inteiro()
        ),
    );
    let meio = (km_andados(ONIBUS, 1) / Fr::de(2)).decimal().expect("0,5");
    confere_quadro(aula, "q-var-meio", &format!("meio minuto: {meio} km"));
    confere_quadro(aula, "q-sint-1", "distância = velocidade × tempo");
    confere_quadro(aula, "q-sint-1", "tempo = distância ÷ velocidade");
    confere_quadro(
        aula,
        "q-sint-2",
        &format!("1 hora = {MIN_POR_HORA} minutos"),
    );
    confere_quadro(aula, "q-sint-2", "escala 1 para N: vezes N");
    // A média das velocidades da ida e volta daria um número maior que a velocidade média.
    assert!(media_das_velocidades(ida, volta) > media);
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-padrao",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-tartaruga",
            &[C::NaoPadrao],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-media",
            &[C::Contraexemplo],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-meio-minuto",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-velocidade",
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
            ("p-trem", "ref-opm-2020-q1"),
            ("p-ritmo", "ref-opm-2021-q3"),
            ("p-volta", "ref-obm-2007-n1-q18"),
        ],
        4,
    );
}

#[test]
fn questoes_reais() {
    // OPM 2020 Q1 (só a estrutura): um avião a 240 por hora durante 13 minutos percorre 52 quilômetros.
    assert_eq!(km_andados(240, 13), Fr::de(52));
    // OPM 2021 Q3: 1 quilômetro a cada 6 minutos dá 10 quilômetros em 60 minutos, e 10 por hora refazem 1 quilômetro em
    // 6 minutos.
    assert_eq!(km_andados(10, MIN_POR_HORA), Fr::de(10));
    assert_eq!(km_andados(10, 6), Fr::de(1));
    // OBM 2007 Q18: 80 por hora durante 15 minutos são 20 quilômetros, e a única velocidade que faz 20 em 12 minutos é
    // 100.
    let distancia = km_andados(80, 15);
    assert_eq!(distancia, Fr::de(20));
    let v: i64 = so_um(
        (1..500)
            .filter(|v| km_andados(*v, 12) == distancia)
            .collect(),
    );
    assert_eq!(v, 100);
}
