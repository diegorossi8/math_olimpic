//! `aulas/de-tras-para-frente.json`: desfazer uma história de contas do último passo ao primeiro. Cada história é uma
//! lista de (operação, número); `aplica` vai para a frente, `desfaz` volta com a operação contrária, e a força bruta
//! procura o número de partida entre os inteiros. As contas são **exatas** (frações), para que os erros decimais
//! (`38,5`) saiam da própria regra do erro. Cada erro previsto é uma função que desfaz do jeito errado.

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Proprio};
use crate::comum::aulas::*;
use crate::emprestados;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, Numero, PadraoMarton as M};

const ID: &str = "de-tras-para-frente";

// ---------------------------------------------------------------------------------------------------------------
// Contas exatas e histórias
// ---------------------------------------------------------------------------------------------------------------

/// As quatro operações de uma história de contas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    Soma,
    Tira,
    Vezes,
    Divide,
}
use Op::{Divide, Soma, Tira, Vezes};

impl Op {
    fn contraria(self) -> Self {
        match self {
            Soma => Tira,
            Tira => Soma,
            Vezes => Divide,
            Divide => Vezes,
        }
    }

    fn aplica(self, x: Fr, v: i64) -> Fr {
        match self {
            Soma => Fr::novo(x.n + v * x.d, x.d),
            Tira => Fr::novo(x.n - v * x.d, x.d),
            Vezes => Fr::novo(x.n * v, x.d),
            Divide => Fr::novo(x.n, x.d * v),
        }
    }

    fn simbolo(self) -> &'static str {
        match self {
            Soma => "+",
            Tira => "−",
            Vezes => "×",
            Divide => "÷",
        }
    }
}

type Passo = (Op, i64);
type Historia<'a> = &'a [Passo];

/// Vai para a frente: aplica os passos do primeiro ao último.
fn aplica(h: Historia, x: Fr) -> Fr {
    h.iter().fold(x, |x, (op, v)| op.aplica(x, *v))
}

/// Desfaz do jeito certo: do último passo ao primeiro, cada um com a operação contrária.
fn desfaz(h: Historia, fim: Fr) -> Fr {
    h.iter()
        .rev()
        .fold(fim, |x, (op, v)| op.contraria().aplica(x, *v))
}

/// Cada valor da volta (depois de desfazer cada passo, do último ao primeiro).
fn valores_da_volta(h: Historia, fim: Fr) -> Vec<Fr> {
    h.iter()
        .rev()
        .scan(fim, |x, (op, v)| {
            *x = op.contraria().aplica(*x, *v);
            Some(*x)
        })
        .collect()
}

// As regras de origem dos erros previstos: cada uma é um jeito errado de voltar.

/// `e-ordem-de-frente`: desfaz os passos na ordem em que foram feitos (do primeiro ao último), com a operação contrária.
fn desfaz_na_ordem_de_frente(h: Historia, fim: Fr) -> Fr {
    h.iter()
        .fold(fim, |x, (op, v)| op.contraria().aplica(x, *v))
}

/// `e-mesma-operacao`: volta na ordem certa, mas repete a operação em vez de usar a contrária.
fn repete_as_operacoes(h: Historia, fim: Fr) -> Fr {
    h.iter().rev().fold(fim, |x, (op, v)| op.aplica(x, *v))
}

/// `e-esquece-um-passo`: volta na ordem certa, mas para um passo antes de chegar ao começo.
fn desfaz_parando_antes(h: Historia, fim: Fr) -> Fr {
    h.iter()
        .rev()
        .take(h.len() - 1)
        .fold(fim, |x, (op, v)| op.contraria().aplica(x, *v))
}

/// `e-ordem-de-frente` dentro de cada gasto ("metade e mais 2"): a volta certa tem pares "soma 2, depois dobra"; o erro
/// troca a ordem de cada par (dobra, depois soma 2).
fn desfaz_trocando_cada_par(h: Historia, fim: Fr) -> Fr {
    let volta: Vec<Passo> = h.iter().rev().map(|(op, v)| (op.contraria(), *v)).collect();
    volta
        .chunks(2)
        .flat_map(|par| par.iter().rev().copied().collect::<Vec<_>>())
        .fold(fim, |x, (op, v)| op.aplica(x, v))
}

/// Os números inteiros da faixa que, indo para a frente, chegam a `fim`: a força bruta.
fn partidas(h: Historia, fim: Fr, faixa: std::ops::RangeInclusive<i64>) -> Vec<i64> {
    faixa.filter(|x| aplica(h, Fr::de(*x)) == fim).collect()
}

/// O único número de partida entre 0 e 500.
fn partida(h: Historia, fim: i64) -> i64 {
    so_um(partidas(h, Fr::de(fim), 0..=500))
}

/// As contas de uma volta, como a aula as escreve: `18 + 9 = 27`.
fn contas_da_volta(h: Historia, fim: Fr) -> Vec<String> {
    let mut x = fim;
    h.iter()
        .rev()
        .map(|(op, v)| {
            let (c, depois) = (op.contraria(), op.contraria().aplica(x, *v));
            let conta = format!("{} {} {v} = {}", x.texto(), c.simbolo(), depois.texto());
            x = depois;
            conta
        })
        .collect()
}

/// As contas de uma ida: `12 × 4 = 48`.
fn contas_da_ida(h: Historia, inicio: i64) -> Vec<String> {
    let mut x = Fr::de(inicio);
    h.iter()
        .map(|(op, v)| {
            let depois = op.aplica(x, *v);
            let conta = format!("{} {} {v} = {}", x.texto(), op.simbolo(), depois.texto());
            x = depois;
            conta
        })
        .collect()
}

// As histórias do problema (a ordem dos passos é a da aula).
const ANCORA: [Passo; 4] = [(Vezes, 4), (Soma, 6), (Divide, 2), (Tira, 9)];
const TEO: [Passo; 4] = [(Divide, 3), (Soma, 8), (Vezes, 2), (Tira, 5)];
const OUTRA: [Passo; 3] = [(Soma, 4), (Vezes, 5), (Tira, 10)];
/// "Gastou metade e mais R$ 2,00", duas vezes: sobra a metade, menos 2.
const LIA: [Passo; 4] = [(Divide, 2), (Tira, 2), (Divide, 2), (Tira, 2)];
const NAO_DA: [Passo; 2] = [(Vezes, 4), (Soma, 3)];
const VOLTA_IGUAL: [Passo; 3] = [(Soma, 6), (Divide, 2), (Tira, 3)];
/// "Pensou no 7, multiplicou por um número e somou 5": a história com o fator 7 na frente.
const POR_QUANTO: [Passo; 2] = [(Vezes, 7), (Soma, 5)];
const TIROU: [Passo; 2] = [(Tira, 4), (Vezes, 3)];
const PENSOU: [Passo; 3] = [(Divide, 2), (Soma, 9), (Vezes, 3)];
const GASTOU: [Passo; 2] = [(Tira, 8), (Divide, 2)];
const PRIMEIRA: [Passo; 3] = [(Soma, 3), (Divide, 5), (Tira, 2)];
/// O Caio gastou metade e depois R$ 5,00.
const CAIO: [Passo; 2] = [(Divide, 2), (Tira, 5)];

// ---------------------------------------------------------------------------------------------------------------
// Botões e ultrapassagens
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Botao {
    Dobra,
    Triplica,
    Corta,
}

impl Botao {
    fn aperta(self, n: i64) -> i64 {
        match self {
            Botao::Dobra => 2 * n,
            Botao::Triplica => 3 * n,
            // Apaga o último algarismo; com um só algarismo, nada acontece.
            Botao::Corta => {
                if n < 10 {
                    n
                } else {
                    n / 10
                }
            }
        }
    }
}

const LIMITE_DA_MAQUINA: i64 = 20_000;

/// Os botões de `p-botoes`, na ordem, e o número que aparece no fim.
const BOTOES_DA_AULA: &[Botao] = &[Botao::Dobra, Botao::Corta, Botao::Corta];
const FIM_DOS_BOTOES: i64 = 3;

/// Quantos números de partida (de 1 a 20.000) dão `fim` apertando os botões, na ordem: simulando cada um.
fn contagem_direta(botoes: &[Botao], fim: i64) -> usize {
    (1..=LIMITE_DA_MAQUINA)
        .filter(|n| botoes.iter().fold(*n, |x, b| b.aperta(x)) == fim)
        .count()
}

/// O mesmo, voltando: o conjunto dos números que levam ao fim, do último botão para o primeiro.
fn contagem_voltando(botoes: &[Botao], fim: i64) -> usize {
    let mut alvo = BTreeSet::from([fim]);
    for b in botoes.iter().rev() {
        alvo = (1..=LIMITE_DA_MAQUINA)
            .filter(|m| alvo.contains(&b.aperta(*m)))
            .collect();
    }
    alvo.len()
}

/// Uma ultrapassagem: o corredor na posição (0 = primeiro) passa os `quantos` da frente dele.
type Ultrapassagem = (usize, usize);
const ULTRAPASSAGENS: [Ultrapassagem; 3] = [(4, 2), (1, 1), (4, 1)];
const CORREDORES: [&str; 5] = ["Caio", "Gil", "Hugo", "Nina", "Davi"];
const FIM_DA_CORRIDA: [&str; 5] = ["Gil", "Caio", "Davi", "Nina", "Hugo"];

fn passa(ordem: &[&'static str], (posicao, quantos): Ultrapassagem) -> Vec<&'static str> {
    let mut o = ordem.to_vec();
    let corredor = o.remove(posicao);
    o.insert(posicao - quantos, corredor);
    o
}

/// Desfaz uma ultrapassagem: o corredor que ficou em `posicao - quantos` volta para `posicao`.
fn volta(ordem: &[&'static str], (posicao, quantos): Ultrapassagem) -> Vec<&'static str> {
    let mut o = ordem.to_vec();
    let corredor = o.remove(posicao - quantos);
    o.insert(posicao, corredor);
    o
}

/// A ordem do começo: das 120 ordens possíveis, a única que chega ao fim depois das três ultrapassagens.
fn ordem_do_comeco() -> Vec<&'static str> {
    so_um(
        permutacoes(&CORREDORES)
            .into_iter()
            .filter(|ordem| {
                ULTRAPASSAGENS
                    .iter()
                    .fold(ordem.clone(), |o, u| passa(&o, *u))
                    == FIM_DA_CORRIDA
            })
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-primeiro-passo` e `s-primeira-operacao`: cada alternativa é um passo (operação e número).
    PrimeiroPasso(&'static PrimeiroPassoDeVolta),
    /// `v-nao-da`: nenhum inteiro serve.
    NaoDa,
    /// `v-regra`: como desfazer "multiplicar por K e depois somar M".
    Regra,
    /// `p-ultrapassagens`: quem era o último no começo.
    Ultrapassagens,
}
use Especifico::{NaoDa, PrimeiroPasso, Regra, Ultrapassagens};

fn casos() -> Vec<Linha<Especifico, Numero>> {
    let de = Fr::de;
    // Revisão: as peças da exposição, achadas voltando a história da âncora.
    let volta_ancora = valores_da_volta(&ANCORA, de(18));
    // `ex-antes-de-dobrar`: o número do Téo depois de dois passos (antes de multiplicar por 2).
    let teo = partida(&TEO, 25);
    let antes_de_dobrar = aplica(&TEO[..2], de(teo));
    let um_passo_depois = aplica(&TEO[..3], de(teo));
    // `v-por-quanto`: 7 × k + 5 = 40.
    let k = so_um((0..=50).filter(|k| 7 * k + 5 == 40).collect());
    // `p-precos`: sábado = sexta + 6 e domingo = sexta − 4, com sábado 31.
    let sexta = so_um((0..=100).filter(|s| s + 6 == 31).collect());
    let domingo = sexta - 4;
    vec![
        (
            "r-18-mais-9",
            vec!["18 + 9"],
            Conta {
                valor: inteiro(18 + 9),
                metodo: volta_ancora[0].numero(),
            },
        ),
        (
            "r-27-vezes-2",
            vec!["27 × 2"],
            Conta {
                valor: inteiro(27 * 2),
                metodo: volta_ancora[1].numero(),
            },
        ),
        (
            "r-48-por-4",
            vec!["48 ÷ 4"],
            Conta {
                valor: inteiro(48 / 4),
                metodo: volta_ancora[3].numero(),
            },
        ),
        // Exploração: ÷ 3, + 8, × 2, − 5; deu 25.
        (
            "ex-primeiro-passo",
            vec!["dividiu por 3", "tirou 5", "25"],
            Proprio(PrimeiroPasso(&EX_PRIMEIRO_PASSO)),
        ),
        (
            "ex-numero",
            vec!["25"],
            exato(
                de(partida(&TEO, 25)),
                desfaz(&TEO, de(25)),
                &[
                    ("e-ordem-de-frente", desfaz_na_ordem_de_frente(&TEO, de(25))),
                    ("e-esquece-um-passo", desfaz_parando_antes(&TEO, de(25))),
                ],
            ),
        ),
        (
            "ex-testar",
            vec!["no 30"],
            exato(
                aplica(&TEO, de(30)),
                // Fórmula fechada da história do Téo: (x ÷ 3 + 8) × 2 − 5 = 2x ÷ 3 + 11.
                Op::Soma.aplica(Fr::novo(2 * 30, 3), 11),
                &[],
            ),
        ),
        (
            "ex-antes-de-dobrar",
            vec!["25", "multiplicar por 2"],
            exato(
                antes_de_dobrar,
                // O método da aula, a partir do fim: desfaz o "tirou 5" (soma 5) e o "multiplicou por 2" (divide por 2).
                Op::Divide.aplica(Op::Soma.aplica(de(25), 5), 2),
                &[("e-esquece-um-passo", um_passo_depois)],
            ),
        ),
        // Variação.
        (
            "v-outra-conta",
            vec!["somou 4", "multiplicou por 5", "tirou 10", "65"],
            exato(
                de(partida(&OUTRA, 65)),
                desfaz(&OUTRA, de(65)),
                &[
                    ("e-esquece-um-passo", desfaz_parando_antes(&OUTRA, de(65))),
                    ("e-mesma-operacao", repete_as_operacoes(&OUTRA, de(65))),
                ],
            ),
        ),
        (
            "v-metade-e-mais",
            vec!["metade do dinheiro e mais R$ 2,00", "R$ 3,00"],
            exato(
                de(partida(&LIA, 3)),
                desfaz(&LIA, de(3)),
                &[("e-ordem-de-frente", desfaz_trocando_cada_par(&LIA, de(3)))],
            ),
        ),
        (
            "v-nao-da",
            vec!["multiplicou por 4", "somou 3", "50"],
            Proprio(NaoDa),
        ),
        (
            "v-volta-igual",
            vec!["somou 6", "dividiu por 2", "tirou 3"],
            exato(
                de(so_um(
                    (-50..=50)
                        .filter(|x| aplica(&VOLTA_IGUAL, de(*x)) == de(*x))
                        .collect(),
                )),
                aplica(&VOLTA_IGUAL, de(0)),
                &[],
            ),
        ),
        (
            "v-por-quanto",
            vec!["7", "somou 5", "40"],
            exato(
                de(k),
                // Voltando: tira 5 e divide por 7.
                Op::Divide.aplica(Op::Tira.aplica(de(40), 5), 7),
                &[(
                    "e-esquece-um-passo",
                    desfaz_parando_antes(&POR_QUANTO, de(40)),
                )],
            ),
        ),
        ("v-regra", vec!["K", "M"], Proprio(Regra)),
        // Síntese.
        (
            "sv-tirou-e-triplicou",
            vec!["tirou 4", "multiplicou por 3", "30"],
            exato(
                de(partida(&TIROU, 30)),
                desfaz(&TIROU, de(30)),
                &[("e-esquece-um-passo", desfaz_parando_antes(&TIROU, de(30)))],
            ),
        ),
        // Saída.
        (
            "s-pensou",
            vec!["dividiu por 2", "somou 9", "multiplicou por 3", "60"],
            exato(
                de(partida(&PENSOU, 60)),
                desfaz(&PENSOU, de(60)),
                &[
                    (
                        "e-ordem-de-frente",
                        desfaz_na_ordem_de_frente(&PENSOU, de(60)),
                    ),
                    ("e-esquece-um-passo", desfaz_parando_antes(&PENSOU, de(60))),
                ],
            ),
        ),
        (
            "s-gastou",
            vec!["R$ 8,00", "metade", "R$ 12,00"],
            exato(
                de(partida(&GASTOU, 12)),
                desfaz(&GASTOU, de(12)),
                &[(
                    "e-ordem-de-frente",
                    desfaz_na_ordem_de_frente(&GASTOU, de(12)),
                )],
            ),
        ),
        (
            "s-primeira-operacao",
            vec!["somou 3", "dividiu por 5", "tirou 2"],
            Proprio(PrimeiroPasso(&S_PRIMEIRA_OPERACAO)),
        ),
        // Prática.
        (
            "p-precos",
            vec!["R$ 6,00", "R$ 4,00", "R$ 31,00"],
            exato(
                de(domingo),
                // Volta do sábado à sexta (tira 6) e vai ao domingo (tira 4).
                Op::Tira.aplica(desfaz(&[(Soma, 6)], de(31)), 4),
                &[("e-referencia-errada", Op::Tira.aplica(de(31), 4))],
            ),
        ),
        (
            "p-botoes",
            vec!["Dobra, Corta e Corta", "apareceu 3"],
            exato(
                de(contagem_direta(BOTOES_DA_AULA, FIM_DOS_BOTOES) as i64),
                de(contagem_voltando(BOTOES_DA_AULA, FIM_DOS_BOTOES) as i64),
                &[],
            ),
        ),
        (
            "p-ultrapassagens",
            vec!["três ultrapassagens", "Gil, Caio, Davi, Nina e Hugo"],
            Proprio(Ultrapassagens),
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Casos próprios
// ---------------------------------------------------------------------------------------------------------------

/// Como a aula escreve um passo de volta: "Somar 5 ao 25" (com `fim`) ou "Somar 2" (sem).
fn texto_do_passo((op, v): Passo, fim: Option<i64>) -> String {
    match (op, fim) {
        (Soma, Some(f)) => format!("Somar {v} ao {f}"),
        (Tira, Some(f)) => format!("Tirar {v} de {f}"),
        (Vezes, Some(f)) => format!("Multiplicar {f} por {v}"),
        (Divide, Some(f)) => format!("Dividir {f} por {v}"),
        (Soma, None) => format!("Somar {v}"),
        (Tira, None) => format!("Tirar {v}"),
        (Vezes, None) => format!("Multiplicar por {v}"),
        (Divide, None) => format!("Dividir por {v}"),
    }
}

/// Uma pergunta "qual é o primeiro passo de volta": a história, o fim (quando o texto cita o número), de qual passo vêm
/// as duas alternativas sem erro (a contrária de `contrario_de` e a repetição de `repetido`) e a ordem do JSON.
struct PrimeiroPassoDeVolta {
    historia: &'static [Passo],
    fim: Option<i64>,
    contrario_de: usize,
    repetido: usize,
    ordem_do_json: [usize; 5],
}

const EX_PRIMEIRO_PASSO: PrimeiroPassoDeVolta = PrimeiroPassoDeVolta {
    historia: &TEO,
    fim: Some(25),
    contrario_de: 2,
    repetido: 1,
    ordem_do_json: [0, 1, 2, 3, 4],
};

const S_PRIMEIRA_OPERACAO: PrimeiroPassoDeVolta = PrimeiroPassoDeVolta {
    historia: &PRIMEIRA,
    fim: None,
    contrario_de: 1,
    repetido: 1,
    ordem_do_json: [0, 1, 3, 4, 2],
};

impl PrimeiroPassoDeVolta {
    /// As cinco alternativas, como (passo, erro), na ordem do JSON. Os erros são a contrária do **primeiro** passo
    /// (`e-ordem-de-frente`) e o último passo repetido (`e-mesma-operacao`); a correta é a contrária do último.
    fn alternativas(&self) -> Vec<(Passo, Option<&'static str>)> {
        let h = self.historia;
        let (primeiro, ultimo) = (h[0], h[h.len() - 1]);
        let (contrario, repetido) = (h[self.contrario_de], h[self.repetido]);
        let candidatos = [
            (
                (primeiro.0.contraria(), primeiro.1),
                Some("e-ordem-de-frente"),
            ),
            (ultimo, Some("e-mesma-operacao")),
            ((ultimo.0.contraria(), ultimo.1), None),
            ((contrario.0.contraria(), contrario.1), None),
            (repetido, None),
        ];
        self.ordem_do_json.map(|k| candidatos[k]).to_vec()
    }
}

/// `v-nao-da`: cada alternativa como o número inteiro que ela afirma (`None`: "Nenhum").
fn alternativas_nao_da() -> Vec<(String, Option<i64>, Option<&'static str>)> {
    let (fim, soma, fator) = (50, 3, 4);
    let sem_o_ultimo = desfaz_parando_antes(&NAO_DA, Fr::de(fim)).inteiro();
    vec![
        (
            sem_o_ultimo.to_string(),
            Some(sem_o_ultimo),
            Some("e-esquece-um-passo"),
        ),
        ("12".into(), Some(12), None),
        (
            format!("Nenhum: {fim} − {soma} = {sem_o_ultimo} não se divide por {fator}"),
            None,
            None,
        ),
        ("13".into(), Some(13), None),
        ("11".into(), Some(11), None),
    ]
}

/// `v-regra`: cada alternativa como função de (K, M, y) para o número de partida (exato).
type Volta = fn(i64, i64, Fr) -> Fr;
const REGRA: [(&str, Volta, Option<&str>); 5] = [
    (
        "Divida por K e depois tire M",
        |k, m, y| Divide.aplica(y, k).tira(m),
        Some("e-ordem-de-frente"),
    ),
    (
        "Some M e depois multiplique por K",
        |k, m, y| Vezes.aplica(Soma.aplica(y, m), k),
        Some("e-mesma-operacao"),
    ),
    (
        "Tire M e depois divida por K",
        |k, m, y| Divide.aplica(Tira.aplica(y, m), k),
        None,
    ),
    (
        "Tire M e depois multiplique por K",
        |k, m, y| Vezes.aplica(Tira.aplica(y, m), k),
        None,
    ),
    (
        "Divida por M e depois tire K",
        |k, m, y| Tira.aplica(Divide.aplica(y, m), k),
        None,
    ),
];

impl Fr {
    fn tira(self, v: i64) -> Self {
        Tira.aplica(self, v)
    }
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        PrimeiroPasso(q) => erros_sem_valor(q.alternativas().into_iter().filter_map(|(_, e)| e)),
        NaoDa => erros_com_valor(&[(
            "e-esquece-um-passo",
            desfaz_parando_antes(&NAO_DA, Fr::de(50)).numero(),
        )]),
        Regra => erros_da_tabela(&REGRA),
        Ultrapassagens => erros_sem_valor(["e-ordem-de-frente"]),
    }
}

/// O último corredor depois de desfazer as ultrapassagens na ordem em que aconteceram (o erro).
fn ultimo_desfazendo_na_ordem_de_frente() -> &'static str {
    let ordem = ULTRAPASSAGENS
        .iter()
        .fold(FIM_DA_CORRIDA.to_vec(), |o, u| volta(&o, *u));
    ordem[4]
}

/// Como a aula escreve o corredor: "O Davi", "A Nina".
fn texto_do_corredor(nome: &str) -> String {
    if nome == "Nina" {
        format!("A {nome}")
    } else {
        format!("O {nome}")
    }
}

#[test]
fn desfazer_inverte_ir_para_frente() {
    for h in [
        &ANCORA[..],
        &TEO,
        &OUTRA,
        &LIA,
        &NAO_DA,
        &VOLTA_IGUAL,
        &TIROU,
        &PENSOU,
        &GASTOU,
        &PRIMEIRA,
        &CAIO,
    ] {
        for x in 0..=100 {
            assert_eq!(desfaz(h, aplica(h, Fr::de(x))), Fr::de(x), "{h:?} em {x}");
        }
    }
    // As contas são exatas: 25 desfeito na ordem errada dá 77/2.
    assert_eq!(desfaz_na_ordem_de_frente(&TEO, Fr::de(25)), Fr::novo(77, 2));
}

#[test]
fn a_maquina_de_botoes_confere_com_a_questao_real() {
    // A mesma máquina com outro botão: triplica no lugar de dobra, apertando Triplica, Corta, Triplica e Corta, dá 78
    // para 13 números de partida (o caso da questão real, sem citá-lo na aula).
    let real = [Botao::Triplica, Botao::Corta, Botao::Triplica, Botao::Corta];
    assert_eq!(contagem_direta(&real, 78), 13);
    assert_eq!(contagem_voltando(&real, 78), 13);
    // Os números de partida da aula: de 15 a 19 (o Dobra dá de 30 a 38, e o 1º Corta deixa 3) e de 150 a 199 (o Dobra
    // dá de 300 a 398, e os dois Corta deixam 3); o 3 sozinho não serve, porque dobrar nunca dá 3.
    let partidas: Vec<i64> = (1..=LIMITE_DA_MAQUINA)
        .filter(|n| BOTOES_DA_AULA.iter().fold(*n, |x, b| b.aperta(x)) == FIM_DOS_BOTOES)
        .collect();
    assert_eq!(partidas, (15..=19).chain(150..=199).collect::<Vec<i64>>());
}

#[test]
fn as_ultrapassagens_voltam_pela_regra() {
    assert_eq!(ordem_do_comeco().last(), Some(&"Davi"));
    // Desfazendo da última para a primeira, volta-se à ordem do começo.
    let voltando = ULTRAPASSAGENS
        .iter()
        .rev()
        .fold(FIM_DA_CORRIDA.to_vec(), |o, u| volta(&o, *u));
    assert_eq!(voltando, ordem_do_comeco());
    assert_eq!(ultimo_desfazendo_na_ordem_de_frente(), "Hugo");
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        PrimeiroPasso(q) => {
            let h = q.historia;
            let textos: Vec<(String, Passo, Option<&str>)> = q
                .alternativas()
                .into_iter()
                .map(|(passo, e)| (texto_do_passo(passo, q.fim), passo, e))
                .collect();
            let itens = emprestados(&textos);
            // O primeiro passo de volta é a contrária do último passo.
            let ultimo = h[h.len() - 1];
            confere_formulas(p, &itens, |passo| {
                *passo == (ultimo.0.contraria(), ultimo.1)
            });
        }
        NaoDa => {
            assert!(partidas(&NAO_DA, Fr::de(50), -500..=500).is_empty());
            let alternativas = alternativas_nao_da();
            let itens = emprestados(&alternativas);
            confere_gabarito(p, None);
            confere_formulas(p, &itens, |k| match k {
                Some(k) => aplica(&NAO_DA, Fr::de(*k)) == Fr::de(50),
                None => partidas(&NAO_DA, Fr::de(50), 0..=500).is_empty(),
            });
        }
        Regra => {
            // Para K de 1 a 9, M de 1 a 20 e x de 0 a 50: só a certa devolve x a partir de K × x + M.
            confere_formulas(p, &REGRA, |f| {
                (1..=9).all(|k| {
                    (1..=20).all(|m| {
                        (0..=50).all(|x| {
                            let y = aplica(&[(Vezes, k), (Soma, m)], Fr::de(x));
                            f(k, m, y) == Fr::de(x)
                        })
                    })
                })
            });
        }
        Ultrapassagens => {
            let ordem = ordem_do_comeco();
            let ultimo = *ordem.last().expect("há corredores");
            let alternativas: Vec<(String, &str, Option<&str>)> = [
                ("Hugo", Some("e-ordem-de-frente")),
                ("Nina", None),
                ("Davi", None),
                ("Caio", None),
                ("Gil", None),
            ]
            .map(|(nome, e)| (texto_do_corredor(nome), nome, e))
            .into();
            let itens = emprestados(&alternativas);
            confere_formulas(p, &itens, |nome| *nome == ultimo);
            // O erro é o último corredor quando se desfaz na ordem em que aconteceu.
            assert_eq!(ultimo_desfazendo_na_ordem_de_frente(), "Hugo");
        }
    });
}

#[test]
fn os_erros_de_texto_vem_da_regra_de_origem() {
    // Cada alternativa errada de `v-regra` é o resultado de desfazer o jeito errado a história "× K, + M".
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        let regra: fn(Historia, Fr) -> Fr = match erro.expect("tem erro") {
            "e-ordem-de-frente" => desfaz_na_ordem_de_frente,
            "e-mesma-operacao" => repete_as_operacoes,
            outro => panic!("erro desconhecido {outro}"),
        };
        for (k, m, x) in [(2, 3, 5), (9, 20, 50), (1, 1, 0)] {
            let historia = [(Vezes, k), (Soma, m)];
            let y = aplica(&historia, Fr::de(x));
            assert_eq!(f(k, m, y), regra(&historia, y), "`{texto}`");
        }
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 4, 20);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: × 4, + 6, ÷ 2, − 9; deu 18.
    let fim = Fr::de(18);
    let inicio = partida(&ANCORA, 18);
    let volta_ancora = contas_da_volta(&ANCORA, fim);
    let ida = contas_da_ida(&ANCORA, inicio);
    assert_eq!(desfaz(&ANCORA, fim), Fr::de(inicio));
    // Segundo jeito: testar o 10.
    let dez = aplica(&ANCORA, Fr::de(10)).inteiro();
    let faltam = 18 - dez;
    let por_unidade = aplica(&ANCORA, Fr::de(11)).inteiro() - dez;
    assert_eq!(10 + faltam / por_unidade, inicio);
    let ida_10 = contas_da_ida(&ANCORA, 10);
    let composta = |x: i64, h: Historia, ate: usize| {
        let passos: Vec<String> = h[..ate]
            .iter()
            .map(|(op, v)| format!("{} {v}", op.simbolo()))
            .collect();
        format!(
            "{x} {} = {}",
            passos.join(" "),
            aplica(&h[..ate], Fr::de(x)).texto()
        )
    };
    // Indo para a frente: o 20.
    let ida_20 = contas_da_ida(&ANCORA, 20);
    // Segundo exemplo: o Caio.
    let caio = partida(&CAIO, 15);
    let volta_caio = contas_da_volta(&CAIO, Fr::de(15));
    let na_ordem_errada = desfaz_na_ordem_de_frente(&CAIO, Fr::de(15)).inteiro();
    assert_ne!(na_ordem_errada, caio);

    let mut esperadas: Vec<String> = volta_ancora.clone();
    esperadas.extend(ida.clone());
    esperadas.extend([
        composta(10, &ANCORA, 2),
        ida_10[2].clone(),
        ida_10[3].clone(),
        format!("Faltam {faltam} para o 18"),
        format!(
            "dá {por_unidade} a mais no fim, então 10 + {} = {inicio}",
            faltam / por_unidade
        ),
        composta(20, &ANCORA, 2),
        ida_20[2].clone(),
        ida_20[3].clone(),
        volta_caio[0].clone(),
        volta_caio[1].clone(),
        format!("{} × {} + {} = {na_ordem_errada}", 15, CAIO[0].1, CAIO[1].1),
    ]);
    confere_falas(&falas, &esperadas);

    // Quadro.
    let cadeia: String = ANCORA
        .iter()
        .map(|(op, v)| format!(" → {} {v}", op.simbolo()))
        .collect();
    confere_quadro(aula, "q-ancora-1", &format!("número{cadeia} → 18"));
    confere_quadro(aula, "q-ancora-2", &format!("pensou no {inicio}"));
    confere_quadro(
        aula,
        "q-frente",
        &format!(
            "com 20: {}; {}; {}",
            composta(20, &ANCORA, 2),
            ida_20[2],
            ida_20[3]
        ),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!(
            "sobrou R$ 15,00 → (15 + {}) × {} = {caio}",
            CAIO[1].1, CAIO[0].1
        ),
    );
    confere_quadro(aula, "q-desfazer", &volta_ancora.join("; "));
    confere_quadro(aula, "q-conferir", &ida.join("; "));
    confere_quadro(
        aula,
        "q-testar",
        &format!("10 dá {dez}; 1 a mais no número dá {por_unidade} a mais no fim → {inicio}"),
    );
    confere_quadro(
        aula,
        "q-cuidado",
        &format!(
            "ordem errada: 15 × {} + {} = {na_ordem_errada}, e não {caio}",
            CAIO[0].1, CAIO[1].1
        ),
    );
    // Variações: os dois gastos da Lia e o 47 que não se divide por 4.
    let lia = valores_da_volta(&LIA, Fr::de(3));
    confere_quadro(
        aula,
        "q-var-metade",
        &format!(
            "R$ 3,00 → (3 + 2) × 2 = {} → ({} + 2) × 2 = {}",
            lia[1].inteiro(),
            lia[1].inteiro(),
            lia[3].inteiro()
        ),
    );
    let sem_o_ultimo = desfaz_parando_antes(&NAO_DA, Fr::de(50)).inteiro();
    assert_eq!(sem_o_ultimo % NAO_DA[0].1, 3);
    confere_quadro(
        aula,
        "q-var-nao-da",
        &format!(
            "50 − {} = {sem_o_ultimo} não se divide por {}",
            NAO_DA[1].1, NAO_DA[0].1
        ),
    );
    confere_quadro(aula, "q-sint-1", "desfaça do último passo para o primeiro");
    confere_quadro(aula, "q-sint-2", "operação contrária");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-outra-conta",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-metade-e-mais",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-nao-da",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-volta-igual",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-por-quanto",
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
            ("p-precos", "ref-obmep-2025-n1-q10"),
            ("p-botoes", "ref-obmep-2022-n1-q20"),
            ("p-ultrapassagens", "ref-canguru-2022-e-q9"),
        ],
        4,
    );
}
