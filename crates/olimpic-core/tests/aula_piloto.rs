//! Testes da aula piloto (`aulas/galinhas-e-coelhos.json`): toda conta e todo gabarito são **recalculados** a partir dos
//! dados do problema, de dois jeitos (pela suposição e por enumeração), e comparados com o que o JSON diz. Nenhum
//! número esperado é copiado do JSON: a tabela [`CASOS`] guarda os dados do problema, e a resposta sai da conta.

use std::collections::{BTreeMap, BTreeSet};

mod comum;

use comum::aulas::{
    alternativas, aula_do_curso, confere_cobertura, confere_distratores, confere_falas,
    confere_gabarito, confere_quadro, confere_variacao, contagem_por_uso, falas_da_exposicao,
    falas_dos_passos, inteiro, numeros_do_texto, perguntas_por_id, razao, texto_da_aula,
    textos_das_alternativas, valores_de_erro,
};
use olimpic_core::aula::{
    AULA_MINUTOS_MAX, AULA_MINUTOS_MIN, AulaValida, CategoriaVariacao, FormatoVariacao, Letra,
    NivelPratica, Numero, ORDEM_ETAPAS, PadraoMarton, Passo, Resposta, SAIDA_MIN, UsoPergunta,
    VARIACAO_MAX,
};
use olimpic_core::catalogo;
use olimpic_core::voz::MAX_CARACTERES_TRECHO;

const ID_DA_AULA: &str = "galinhas-e-coelhos";

fn aula_valida() -> AulaValida {
    aula_do_curso(ID_DA_AULA)
}

/// Como cada pergunta é recalculada. Em `DoisTipos`, o tipo 0 e o tipo 1 seguem a ordem de `pesos`.
#[derive(Clone, Copy)]
enum Caso {
    /// `n` seres (ou jogadas, questões, moedas...) de dois tipos, com `pesos[0]` e `pesos[1]` por unidade e `total`
    /// ao todo. `suposto` é o tipo que a explicação supõe para todos; `pede` é o tipo perguntado.
    DoisTipos {
        n: i64,
        total: i64,
        pesos: [i64; 2],
        suposto: usize,
        pede: usize,
    },
    /// Dada a quantidade de um tipo (`conhecidos`) e o total, pede o total de seres.
    Inversao {
        conhecidos: i64,
        peso_conhecido: i64,
        total: i64,
        peso_outro: i64,
    },
    /// Uma conta escrita em Rust.
    Conta(i64),
    /// Bicicletas (2 rodas), triciclos (3) e carros (4): 20 veículos, 62 rodas, tantas bicicletas quanto triciclos.
    TresTiposPar,
    /// Galinhas (2 patas) e coelhos (4), pelo menos um de cada, 28 patas: quantas as possibilidades.
    Contagem,
    /// O número de coelhos em função de `n` cabeças e `p` patas.
    Formula,
    /// A equação em `c` (coelhos) de uma gaiola de 15 cabeças e 44 patas ([`EQUACOES_EX`]).
    Equacao,
    /// Quais totais de patas são possíveis com `n` cabeças.
    PatasPossiveis { n: i64 },
}

use Caso::{Conta, Contagem, DoisTipos, Equacao, Formula, Inversao, PatasPossiveis, TresTiposPar};

const GALINHA_COELHO: [i64; 2] = [2, 4];

/// Cabeças e patas do problema de Sunzi da exposição, e do segundo exemplo: os números que a revisão e todo teste da
/// exposição usam.
const CABECAS: i64 = 35;
const PATAS: i64 = 94;
const CABECAS_EX2: i64 = 20;
const PATAS_EX2: i64 = 56;

/// A gaiola das perguntas da exploração (`ex-*`): 15 cabeças e 44 patas.
const CABECAS_EX: i64 = 15;
const PATAS_EX: i64 = 44;

/// Toda pergunta da aula, com o caso e os trechos que o enunciado tem de citar (os dados do problema).
const CASOS: &[(&str, Caso, &[&str])] = &[
    // Revisão: contas de cabeça, sem galinha nem coelho.
    ("r1", Conta(CABECAS * 2), &["35", "2"]),
    ("r-35-vezes-4", Conta(CABECAS * 4), &["35", "4"]),
    ("r-metade-de-94", Conta(PATAS / 2), &["94", "2"]),
    // Exploração: uma pergunta por método, num problema novo (15 cabeças, 44 patas), depois da exposição.
    (
        "ex-tabela",
        DoisTipos {
            n: CABECAS_EX,
            total: PATAS_EX,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["15 cabeças", "44 patas"],
    ),
    (
        "ex-supor-coelhos",
        DoisTipos {
            n: CABECAS_EX,
            total: PATAS_EX,
            pesos: GALINHA_COELHO,
            suposto: 1,
            pede: 0,
        },
        &["15 cabeças", "44 patas", "coelhos"],
    ),
    (
        "ex-sunzi",
        DoisTipos {
            n: CABECAS_EX,
            total: PATAS_EX,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["15 cabeças", "44 patas", "Sunzi", "coelhos"],
    ),
    ("ex-equacao", Equacao, &["15 cabeças", "44 patas"]),
    // Variação.
    (
        "v1",
        DoisTipos {
            n: 35,
            total: 100,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["35 cabeças", "100 patas"],
    ),
    (
        "v-inv",
        Inversao {
            conhecidos: 12,
            peso_conhecido: 4,
            total: 94,
            peso_outro: 2,
        },
        &["12 coelhos", "94 patas"],
    ),
    (
        "v2",
        DoisTipos {
            n: 35,
            total: 94,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["35 veículos", "94 rodas"],
    ),
    (
        "v3",
        DoisTipos {
            n: 35,
            total: 120,
            pesos: [3, 4],
            suposto: 0,
            pede: 1,
        },
        &["35 veículos", "120 rodas"],
    ),
    (
        "v4",
        DoisTipos {
            n: 20,
            total: 72,
            pesos: [5, -2],
            suposto: 0,
            pede: 1,
        },
        &["20 questões", "5 pontos", "2 pontos", "72 pontos"],
    ),
    (
        "v5",
        DoisTipos {
            n: 35,
            total: 95,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["35 cabeças", "95 patas"],
    ),
    (
        "v6",
        DoisTipos {
            n: 35,
            total: 60,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["35 cabeças", "60 patas"],
    ),
    ("v7", Formula, &["n cabeças", "p patas"]),
    // Síntese.
    ("sv1", PatasPossiveis { n: 10 }, &["10 cabeças"]),
    // Itens de saída.
    (
        "s1",
        DoisTipos {
            n: 40,
            total: 130,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["40 veículos", "130 rodas"],
    ),
    (
        "s2",
        DoisTipos {
            n: 30,
            total: 130,
            pesos: GALINHA_COELHO,
            suposto: 0,
            pede: 1,
        },
        &["30 cabeças", "130 patas"],
    ),
    (
        "s3",
        DoisTipos {
            n: 25,
            total: 60,
            pesos: [4, -1],
            suposto: 0,
            pede: 0,
        },
        &["25 questões", "4 pontos", "1 ponto", "60 pontos"],
    ),
    // Problemas de prova.
    (
        "p1",
        DoisTipos {
            n: 18,
            total: 300,
            pesos: [10, 25],
            suposto: 0,
            pede: 1,
        },
        &["18 moedas", "10 centavos", "25 centavos", "R$ 3,00"],
    ),
    (
        "p2",
        DoisTipos {
            n: 30,
            total: 25,
            pesos: [3, -2],
            suposto: 0,
            pede: 0,
        },
        &[
            "30 rodadas",
            "3 figurinhas",
            "2 figurinhas",
            "25 figurinhas",
        ],
    ),
    (
        "p3",
        DoisTipos {
            n: 18,
            total: 40,
            pesos: [3, 1],
            suposto: 0,
            pede: 0,
        },
        &["18 partidas", "40 pontos"],
    ),
    ("p4", TresTiposPar, &["20 veículos", "62 rodas"]),
    ("p5", Contagem, &["28 patas", "pelo menos um de cada tipo"]),
];

// ---------------------------------------------------------------------------------------------------------------
// Os dois jeitos de resolver
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Dados {
    n: i64,
    total: i64,
    pesos: [i64; 2],
    suposto: usize,
    pede: usize,
}

impl Dados {
    /// Patas (pontos, rodas...) que faltam se todos fossem do tipo `suposto`.
    fn falta(&self) -> i64 {
        self.total - self.n * self.pesos[self.suposto]
    }

    /// Quanto o total muda ao trocar um do tipo `suposto` por um do outro tipo.
    fn diferenca(&self) -> i64 {
        self.pesos[1 - self.suposto] - self.pesos[self.suposto]
    }

    /// Pela suposição: `falta ÷ diferença` trocas, que têm de ser inteiras e caber em `0..=n`.
    fn pela_suposicao(&self) -> Option<[i64; 2]> {
        let (falta, dif) = (self.falta(), self.diferenca());
        assert_ne!(dif, 0, "pesos iguais: a suposição não resolve");
        if falta % dif != 0 {
            return None;
        }
        let trocados = falta / dif;
        if !(0..=self.n).contains(&trocados) {
            return None;
        }
        let mut contagens = [0; 2];
        contagens[self.suposto] = self.n - trocados;
        contagens[1 - self.suposto] = trocados;
        Some(contagens)
    }

    /// Por enumeração: todas as divisões de `n` em duas contagens que fecham o total.
    fn por_enumeracao(&self) -> Vec<[i64; 2]> {
        (0..=self.n)
            .map(|x| [x, self.n - x])
            .filter(|c| c[0] * self.pesos[0] + c[1] * self.pesos[1] == self.total)
            .collect()
    }

    /// A solução, depois de conferir que os dois jeitos concordam (nenhuma ou uma).
    fn resolver(&self) -> Option<[i64; 2]> {
        let suposicao = self.pela_suposicao();
        let enumeracao = self.por_enumeracao();
        assert_eq!(
            enumeracao,
            suposicao.into_iter().collect::<Vec<_>>(),
            "suposição e enumeração discordam em {:?}",
            (self.n, self.total, self.pesos)
        );
        suposicao
    }

    /// Com `x` do tipo perguntado, o total fecha?
    fn satisfaz(&self, x: i64) -> bool {
        if !(0..=self.n).contains(&x) {
            return false;
        }
        let mut c = [0; 2];
        c[self.pede] = x;
        c[1 - self.pede] = self.n - x;
        c[0] * self.pesos[0] + c[1] * self.pesos[1] == self.total
    }

    /// A contagem do tipo perguntado sem conferir se é inteira nem se cabe em `0..=n` (o que o aluno que não confere
    /// aceita).
    fn contagem_bruta(&self) -> Numero {
        let (falta, dif) = (self.falta(), self.diferenca());
        if self.pede == self.suposto {
            razao(self.n * dif - falta, dif)
        } else {
            razao(falta, dif)
        }
    }

    /// De onde pode ter vindo uma resposta errada ligada ao erro previsto `erro`.
    fn explica_o_erro(&self, erro: &str, valor: &Numero) -> bool {
        let [p0, p1] = self.pesos;
        let falta = self.falta();
        // O que falta (ou sobra), como o aluno o conta: sempre positivo.
        let diferenca_de_totais = falta.abs();
        match erro {
            "e-outra-quantidade" => self
                .resolver()
                .is_some_and(|s| *valor == inteiro(s[1 - self.pede])),
            "e-esquece-dividir" => *valor == inteiro(diferenca_de_totais),
            "e-so-um-total" => *valor == razao(self.total, p0) || *valor == razao(self.total, p1),
            "e-diferenca-errada" => [
                razao(diferenca_de_totais, 2),
                razao(diferenca_de_totais, p0),
                razao(diferenca_de_totais, p1),
                razao(self.n * p0 - diferenca_de_totais, p0),
            ]
            .contains(valor),
            "e-aceita-invalida" => {
                let bruta = self.contagem_bruta();
                let truncada = inteiro(bruta.numerador() / bruta.denominador());
                let modulo = razao(bruta.numerador().abs(), bruta.denominador());
                [bruta, truncada, modulo].contains(valor)
            }
            outro => panic!("o erro `{outro}` não tem regra de origem para dois tipos"),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Conferência contra o JSON
// ---------------------------------------------------------------------------------------------------------------

fn possibilidades_de_28_patas(g_min: i64, c_min: i64) -> i64 {
    (g_min..=14)
        .flat_map(|g| (c_min..=7).map(move |c| (g, c)))
        .filter(|&(g, c)| 2 * g + 4 * c == 28)
        .count() as i64
}

fn patas_possiveis(n: i64, p: i64) -> bool {
    (0..=n).any(|c| 2 * (n - c) + 4 * c == p)
}

/// As cinco alternativas de v7 como contas: numerador e denominador da expressão em `n` e `p`.
type Expressao = fn(i64, i64) -> (i64, i64);
const EXPRESSOES_V7: [(&str, Expressao); 5] = [
    ("p ÷ 4", |_, p| (p, 4)),
    ("(p − 2n) ÷ 2", |n, p| (p - 2 * n, 2)),
    ("p − 2n", |n, p| (p - 2 * n, 1)),
    ("(4n − p) ÷ 2", |n, p| (4 * n - p, 2)),
    ("(p − n) ÷ 2", |n, p| (p - n, 2)),
];

/// As cinco alternativas de `ex-equacao` como contas: o lado esquerdo em `c` coelhos (o direito é [`PATAS_EX`]).
type LadoEsquerdo = fn(i64) -> i64;
const EQUACOES_EX: [(&str, LadoEsquerdo); 5] = [
    ("30 + 2c", |c| 30 + 2 * c),
    ("2c + 4c", |c| 2 * c + 4 * c),
    ("15 + 2c", |c| 15 + 2 * c),
    ("60 − 2c", |c| 60 - 2 * c),
    ("2 × 15 + 4c", |c| 2 * 15 + 4 * c),
];

#[test]
fn gabaritos_recalculados_a_partir_dos_dados() {
    let valida = aula_valida();
    let aula = valida.aula();
    let perguntas = perguntas_por_id(aula);

    for (id, caso, dados) in CASOS {
        let p = perguntas
            .get(id)
            .unwrap_or_else(|| panic!("a tabela cita `{id}`, que a aula não tem"));
        for trecho in *dados {
            assert!(
                p.enunciado.contains(trecho),
                "{id}: o enunciado não cita `{trecho}`: {}",
                p.enunciado
            );
        }
        match *caso {
            DoisTipos {
                n,
                total,
                pesos,
                suposto,
                pede,
            } => {
                let d = Dados {
                    n,
                    total,
                    pesos,
                    suposto,
                    pede,
                };
                let esperado = d.resolver().map(|s| inteiro(s[pede]));
                confere_gabarito(p, esperado);
                confere_distratores(p, |x| x.denominador() == 1 && d.satisfaz(x.numerador()));
            }
            Inversao {
                conhecidos,
                peso_conhecido,
                total,
                peso_outro,
            } => {
                // Por enumeração: quantos do outro tipo fecham o total? E por conta direta.
                let solucoes: Vec<i64> = (0..=total)
                    .filter(|o| o * peso_outro + conhecidos * peso_conhecido == total)
                    .collect();
                let resto = total - conhecidos * peso_conhecido;
                assert_eq!(resto % peso_outro, 0);
                assert_eq!(
                    solucoes,
                    [resto / peso_outro],
                    "{id}: enumeração e conta discordam"
                );
                confere_gabarito(p, Some(inteiro(conhecidos + solucoes[0])));
            }
            Conta(valor) => confere_gabarito(p, Some(inteiro(valor))),
            TresTiposPar => {
                // Bicicletas = triciclos = k; carros = 20 − 2k.
                let solucoes: Vec<(i64, i64)> = (0..=10)
                    .map(|k| (k, 20 - 2 * k))
                    .filter(|&(k, c)| 2 * k + 3 * k + 4 * c == 62)
                    .collect();
                assert_eq!(solucoes.len(), 1, "{id}: mais de uma solução");
                let carros = solucoes[0].1;
                confere_gabarito(p, Some(inteiro(carros)));
                // Nenhuma outra alternativa pode ser um número de carros que fecha as 62 rodas.
                let (alts, correta) = alternativas(p);
                for (i, a) in alts
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != correta.indice())
                {
                    let x: i64 = a.texto.parse().expect("alternativa inteira");
                    let fecha = (20 - x) % 2 == 0
                        && (0..=20).contains(&x)
                        && 5 * ((20 - x) / 2) + 4 * x == 62;
                    assert!(
                        !fecha,
                        "{id}: a alternativa {} também fecha",
                        Letra::TODAS[i].nome()
                    );
                }
                // A alternativa ligada a `e-outra-quantidade` é o número de bicicletas; a de `e-esquece-dividir`,
                // as rodas que sobram de 20 × 4.
                let por_erro = |e: &str| {
                    alts.iter()
                        .find(|a| a.erro.as_deref() == Some(e))
                        .map(|a| a.texto.parse::<i64>().expect("inteiro"))
                };
                assert_eq!(por_erro("e-outra-quantidade"), Some(solucoes[0].0));
                assert_eq!(por_erro("e-esquece-dividir"), Some(20 * 4 - 62));
            }
            Contagem => {
                let com_condicao = possibilidades_de_28_patas(1, 1);
                confere_gabarito(p, Some(inteiro(com_condicao)));
                // Cada distrator de `e-ignora-condicao` é a contagem sem uma das condições.
                let (alts, _) = alternativas(p);
                let ignoradas: BTreeSet<i64> = alts
                    .iter()
                    .filter(|a| a.erro.as_deref() == Some("e-ignora-condicao"))
                    .map(|a| a.texto.parse().expect("inteiro"))
                    .collect();
                let sem_uma_condicao: BTreeSet<i64> = [
                    possibilidades_de_28_patas(0, 1),
                    possibilidades_de_28_patas(1, 0),
                    possibilidades_de_28_patas(0, 0),
                ]
                .into_iter()
                .collect();
                assert_eq!(
                    ignoradas,
                    [7, 8].into(),
                    "{id}: distratores de condição ignorada"
                );
                assert!(ignoradas.is_subset(&sem_uma_condicao));
                assert_eq!(com_condicao, 6);
            }
            Formula => {
                let esperados: Vec<&str> = EXPRESSOES_V7.iter().map(|(t, _)| *t).collect();
                let (alts, correta) = textos_das_alternativas(p, &esperados);
                // Todo n de 1 a 50 e todo p par entre 2n e 4n: os coelhos por enumeração.
                let mut casos = 0;
                for n in 1..=50_i64 {
                    for p_patas in (2 * n..=4 * n).filter(|p| p % 2 == 0) {
                        let coelhos: Vec<i64> =
                            (0..=n).filter(|c| 2 * (n - c) + 4 * c == p_patas).collect();
                        assert_eq!(coelhos.len(), 1);
                        casos += 1;
                        let c = coelhos[0];
                        for (i, (_, f)) in EXPRESSOES_V7.iter().enumerate() {
                            let (num, den) = f(n, p_patas);
                            let bate = num == c * den;
                            if i == correta.indice() {
                                assert!(
                                    bate,
                                    "{id}: (p − 2n) ÷ 2 falha com n = {n}, p = {p_patas}"
                                );
                            }
                        }
                    }
                }
                assert!(casos > 1000, "poucos casos: {casos}");
                // Cada alternativa errada falha em algum caso.
                for (i, (texto, f)) in EXPRESSOES_V7.iter().enumerate() {
                    if i == correta.indice() {
                        continue;
                    }
                    let falha = (1..=50_i64).any(|n| {
                        (2 * n..=4 * n).filter(|p| p % 2 == 0).any(|p_patas| {
                            let c = (p_patas - 2 * n) / 2;
                            let (num, den) = f(n, p_patas);
                            num != c * den
                        })
                    });
                    assert!(falha, "{id}: `{texto}` serve como fórmula dos coelhos");
                }
                // A alternativa ligada a `e-outra-quantidade` dá as galinhas: n − coelhos.
                let galinhas = alts
                    .iter()
                    .position(|a| a.erro.as_deref() == Some("e-outra-quantidade"))
                    .expect("alternativa das galinhas");
                for n in 1..=50_i64 {
                    for p_patas in (2 * n..=4 * n).filter(|p| p % 2 == 0) {
                        let c = (p_patas - 2 * n) / 2;
                        let (num, den) = EXPRESSOES_V7[galinhas].1(n, p_patas);
                        assert_eq!(num, (n - c) * den, "n = {n}, p = {p_patas}");
                    }
                }
            }
            Equacao => {
                let textos: Vec<String> = EQUACOES_EX
                    .iter()
                    .map(|(t, _)| format!("{t} = {PATAS_EX}"))
                    .collect();
                let esperados: Vec<&str> = textos.iter().map(String::as_str).collect();
                let (alts, correta) = textos_das_alternativas(p, &esperados);
                // O modelo: (15 − c) galinhas com 2 patas e c coelhos com 4 patas.
                let modelo = |c: i64| 2 * (CABECAS_EX - c) + 4 * c;
                let cs = 0..=CABECAS_EX;
                // O único número de coelhos que fecha as patas, por enumeração, é o da solução.
                let d = Dados {
                    n: CABECAS_EX,
                    total: PATAS_EX,
                    pesos: GALINHA_COELHO,
                    suposto: 1,
                    pede: 0,
                };
                let coelhos = d.resolver().expect("tem solução")[1];
                for (i, (texto, f)) in EQUACOES_EX.iter().enumerate() {
                    if i == correta.indice() {
                        assert!(
                            cs.clone().all(|c| f(c) == modelo(c)),
                            "{id}: `{texto}` não é o modelo"
                        );
                        let fecham: Vec<i64> = cs.clone().filter(|&c| f(c) == PATAS_EX).collect();
                        assert_eq!(fecham, [coelhos], "{id}");
                    } else {
                        assert!(
                            cs.clone().any(|c| f(c) != modelo(c)),
                            "{id}: `{texto}` serve como equação"
                        );
                    }
                }
                // A alternativa de `e-outra-quantidade` é a equação das galinhas, com a letra trocada:
                // 2g + 4 × (15 − g).
                let outra = alts
                    .iter()
                    .position(|a| a.erro.as_deref() == Some("e-outra-quantidade"))
                    .expect("alternativa das galinhas");
                let das_galinhas = |g: i64| 2 * g + 4 * (CABECAS_EX - g);
                assert!(
                    cs.clone()
                        .all(|c| EQUACOES_EX[outra].1(c) == das_galinhas(c)),
                    "{id}: a alternativa de `e-outra-quantidade` não é a equação das galinhas"
                );
            }
            PatasPossiveis { n } => {
                let (alts, correta) = alternativas(p);
                for (i, a) in alts.iter().enumerate() {
                    let p_patas: i64 = a.texto.parse().expect("alternativa inteira");
                    assert_eq!(
                        patas_possiveis(n, p_patas),
                        i == correta.indice(),
                        "{id}: a alternativa {} ({p_patas}) está {}",
                        Letra::TODAS[i].nome(),
                        if i == correta.indice() {
                            "errada"
                        } else {
                            "possível"
                        }
                    );
                }
                let possiveis: Vec<i64> =
                    (0..=4 * n + 5).filter(|&x| patas_possiveis(n, x)).collect();
                assert_eq!(possiveis.first(), Some(&(2 * n)));
                assert_eq!(possiveis.last(), Some(&(4 * n)));
                assert!(possiveis.iter().all(|x| x % 2 == 0));
            }
        }
    }

    // Nenhuma pergunta escapa da conferência.
    let ids: Vec<&str> = CASOS.iter().map(|(id, _, _)| *id).collect();
    confere_cobertura(aula, &ids);
    assert_eq!(CASOS.len(), 24);
}

#[test]
fn erros_numericos_recalculados() {
    let valida = aula_valida();
    let aula = valida.aula();
    let perguntas = perguntas_por_id(aula);
    let mut verificados = 0;
    let (mut outras, mut esquecidas) = (0, 0);

    for (id, caso, _) in CASOS {
        let p = perguntas[id];
        match *caso {
            DoisTipos {
                n,
                total,
                pesos,
                suposto,
                pede,
            } => {
                let d = Dados {
                    n,
                    total,
                    pesos,
                    suposto,
                    pede,
                };
                // Os valores de erro: das respostas numéricas e das alternativas que dizem um número.
                let valores = valores_de_erro(p);
                for (erro, valor) in valores {
                    assert!(
                        d.explica_o_erro(&erro, &valor),
                        "{id}: o valor {valor} não vem de `{erro}` (n = {n}, total = {total}, pesos = {pesos:?})"
                    );
                    verificados += 1;
                    match erro.as_str() {
                        "e-outra-quantidade" => {
                            // É a contagem do outro tipo.
                            let s = d.resolver().expect("tem solução");
                            assert_eq!(valor, inteiro(s[1 - pede]), "{id}");
                            outras += 1;
                        }
                        "e-esquece-dividir" => {
                            // É o que falta, sem dividir: 14 em ex-tabela, 16 em ex-supor-coelhos, 30 em v1, 50 em s1, 65 em p2.
                            assert_eq!(valor, inteiro((total - n * pesos[suposto]).abs()), "{id}");
                            esquecidas += 1;
                        }
                        _ => {}
                    }
                }
            }
            Inversao {
                conhecidos,
                peso_conhecido,
                total,
                peso_outro,
            } => {
                let Resposta::Numerica(r) = &p.resposta else {
                    panic!("{id} é numérica");
                };
                let outros = (total - conhecidos * peso_conhecido) / peso_outro;
                let por_erro = |e: &str| r.erros.iter().find(|x| x.erro == e).map(|x| x.valor);
                assert_eq!(por_erro("e-outra-quantidade"), Some(inteiro(outros)));
                assert_eq!(
                    por_erro("e-esquece-dividir"),
                    Some(inteiro(total - conhecidos * peso_conhecido + conhecidos))
                );
                assert_eq!(r.erros.len(), 3);
                let so_um = por_erro("e-so-um-total").expect("erro de um total só");
                assert!(so_um == razao(total, peso_conhecido) || so_um == razao(total, peso_outro));
                verificados += 3;
            }
            _ => {}
        }
    }
    // 29 valores nas numéricas de dois tipos (ex-tabela e ex-supor-coelhos têm 5 cada, ex-sunzi 3) + 22 nas múltiplas
    // escolhas + 3 na inversão.
    assert_eq!(verificados, 54, "quantidade de valores de erro conferidos");
    assert_eq!((outras, esquecidas), (12, 10));
}

#[test]
fn contagens_da_aula() {
    let valida = aula_valida();
    let aula = valida.aula();

    let tipos: Vec<_> = aula.etapas.iter().map(|e| e.etapa).collect();
    assert_eq!(tipos, ORDEM_ETAPAS);

    let minutos: Vec<u8> = aula.etapas.iter().map(|e| e.minutos).collect();
    assert_eq!(minutos, [4, 3, 12, 12, 3, 8]);
    let soma: u32 = minutos.iter().map(|&m| u32::from(m)).sum();
    assert_eq!(soma, 42);
    assert!((AULA_MINUTOS_MIN..=AULA_MINUTOS_MAX).contains(&soma));
    // Faixas da metodologia 4.2, por etapa.
    for (m, tipo) in minutos.iter().zip(tipos) {
        let faixa = tipo.minutos_da_metodologia();
        assert!(faixa.contains(m), "{tipo:?}: {m} minutos fora de {faixa:?}");
    }

    let usos = contagem_por_uso(aula);
    let usos_esperados: BTreeMap<String, usize> = [
        (UsoPergunta::Verificacao.codigo(), 8),
        (UsoPergunta::Variacao.codigo(), VARIACAO_MAX),
        (UsoPergunta::Saida.codigo(), SAIDA_MIN),
        (UsoPergunta::Pratica.codigo(), 5),
    ]
    .into();
    assert_eq!(usos, usos_esperados);
    assert_eq!(aula.perguntas().count(), 24);

    let mut niveis: BTreeMap<String, usize> = BTreeMap::new();
    for (_, _, p) in aula.perguntas() {
        if let Some(n) = p.nivel {
            *niveis.entry(n.codigo()).or_default() += 1;
        }
    }
    let niveis_esperados: BTreeMap<String, usize> = [
        (NivelPratica::Base.codigo(), 1),
        (NivelPratica::Variacao.codigo(), 2),
        (NivelPratica::Extensao.codigo(), 2),
    ]
    .into();
    assert_eq!(niveis, niveis_esperados);

    assert_eq!(aula.erros_previstos.len(), 6);
    assert_eq!(aula.referencias.len(), 6);
    assert_eq!(aula.quadro.regioes.len(), 4);
    assert!(aula.quadro.regioes.iter().all(|r| r.entradas.len() == 4));
    let entradas: usize = aula.quadro.regioes.iter().map(|r| r.entradas.len()).sum();
    assert_eq!(entradas, 16);
}

/// A exposição dos quatro métodos (nos dois sentidos) e do segundo exemplo vem toda antes da primeira pergunta sobre
/// galinhas e coelhos: a revisão só tem contas de cabeça, a âncora só apresenta o problema e, na exploração, as
/// perguntas vêm depois do último `escrever` da exposição.
#[test]
fn exposicao_vem_antes_das_perguntas() {
    let valida = aula_valida();
    let aula = valida.aula();

    // A âncora apresenta o problema e não pergunta nada.
    assert!(
        aula.etapas[1]
            .passos
            .iter()
            .all(|p| !matches!(p, Passo::Pergunta(_))),
        "a âncora tem pergunta"
    );
    // A revisão é cálculo mental puro: nenhum enunciado cita galinha nem coelho.
    for passo in &aula.etapas[0].passos {
        if let Passo::Pergunta(q) = passo {
            let enunciado = q.enunciado.to_lowercase();
            assert!(
                !enunciado.contains("galinha") && !enunciado.contains("coelho"),
                "{}: a revisão cita galinha ou coelho: {}",
                q.id,
                q.enunciado
            );
        }
    }
    // Exploração: toda a exposição está nela e vem antes da primeira pergunta.
    let passos = &aula.etapas[2].passos;
    let primeira_pergunta = passos
        .iter()
        .position(|p| matches!(p, Passo::Pergunta(_)))
        .expect("a exploração tem perguntas");
    let exposicao = |id: &str| {
        passos
            .iter()
            .position(|p| matches!(p, Passo::Escrever(e) if e == id))
            .unwrap_or_else(|| panic!("a exploração não escreve `{id}`"))
    };
    let regioes = &aula.quadro.regioes;
    let dos_metodos = regioes[1].entradas.iter().chain(&regioes[2].entradas);
    for entrada in dos_metodos
        .map(|e| e.id.as_str())
        .chain(["q-ancora-3", "q-exemplo-2"])
    {
        assert!(
            exposicao(entrada) < primeira_pergunta,
            "`{entrada}` vem depois da primeira pergunta"
        );
    }
    // Os dois sentidos formam pares, na mesma ordem: tabela, suposição, Sunzi, álgebra.
    let prefixos = [
        ("tabela:", "tabela:"),
        ("todos galinhas:", "todos coelhos:"),
        ("Sunzi:", "Sunzi:"),
        ("c coelhos:", "g galinhas:"),
    ];
    assert_eq!(regioes[1].entradas.len(), prefixos.len());
    assert_eq!(regioes[2].entradas.len(), prefixos.len());
    for (i, (coelhos, galinhas)) in prefixos.iter().enumerate() {
        assert!(regioes[1].entradas[i].texto.starts_with(coelhos), "{i}");
        assert!(regioes[2].entradas[i].texto.starts_with(galinhas), "{i}");
    }
}

/// O problema de galinhas e coelhos (2 e 4 patas) com `n` cabeças e `total` patas, a resolver pelos coelhos.
fn dados_galinhas_coelhos(n: i64, total: i64) -> Dados {
    Dados {
        n,
        total,
        pesos: GALINHA_COELHO,
        suposto: 0,
        pede: 1,
    }
}

/// A tabela conta linha a linha, nos dois sentidos: as falas entre o início da tabela e o `escrever` dela citam, em
/// ordem, o total de patas de **toda** linha (de `inicio` até `p`, de `passo` em `passo`), e a última linha diz as
/// galinhas, os coelhos e as patas que fecham. É o que separa a tabela da suposição, que pula as linhas.
#[test]
fn tabela_conta_linha_a_linha_ate_fechar() {
    let valida = aula_valida();
    let aula = valida.aula();
    let passos = &aula.etapas[2].passos;
    let [pg, pc] = GALINHA_COELHO;
    let (n, p) = (CABECAS, PATAS);
    let [g, c] = dados_galinhas_coelhos(n, p)
        .resolver()
        .expect("tem solução");

    let posicao_do = |id: &str| {
        passos
            .iter()
            .position(|x| matches!(x, Passo::Escrever(e) if e == id))
            .unwrap_or_else(|| panic!("a exploração não escreve `{id}`"))
    };
    // As falas que contam a tabela de `anterior` (exclusive) até o `escrever` de `id`.
    let falas_ate = |anterior: usize, id: &str| falas_dos_passos(&passos[anterior..posicao_do(id)]);
    let linhas_em_ordem = |falas: &[&str], totais: Vec<i64>| {
        let citados: Vec<i64> = falas.iter().flat_map(|f| numeros_do_texto(f)).collect();
        let mut resto = citados.iter();
        for t in &totais {
            assert!(
                resto.any(|x| x == t),
                "a tabela não cita, em ordem, a linha de {t} patas: {falas:?}"
            );
        }
    };

    // Coelhos primeiro: de 70 a 94, de 2 em 2 (uma troca por linha, 12 trocas).
    let coelhos = falas_ate(0, "q-c-tabela");
    let ultimas = coelhos.last().expect("a tabela tem falas");
    linhas_em_ordem(&coelhos, (0..=c).map(|k| n * pg + k * (pc - pg)).collect());
    // A última fala mostra a linha que fecha.
    for trecho in [format!("{g} galinhas e {c} coelhos"), format!("{p} patas")] {
        assert!(ultimas.contains(&trecho), "falta `{trecho}` em `{ultimas}`");
    }

    // Galinhas primeiro: de 140 a 94, de 2 em 2 (23 trocas), contando a partir do `escrever` da álgebra dos coelhos.
    let galinhas = falas_ate(posicao_do("q-c-algebra"), "q-g-tabela");
    let ultimas = galinhas.last().expect("a tabela tem falas");
    linhas_em_ordem(&galinhas, (0..=g).map(|k| n * pc - k * (pc - pg)).collect());
    for trecho in [format!("{g} galinhas e {c} coelhos"), format!("é {p}")] {
        assert!(ultimas.contains(&trecho), "falta `{trecho}` em `{ultimas}`");
    }
}

/// Os números das falas da exposição (as contas dos quatro métodos nos dois sentidos e do segundo exemplo) saem dos
/// dados do problema: cada trecho é montado a partir deles e tem de estar em alguma fala.
#[test]
fn numeros_das_falas_da_exposicao_conferidos() {
    let valida = aula_valida();
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    assert!(falas.len() > 20, "poucas falas: {}", falas.len());
    // Cada fala cabe de uma vez na legenda e na voz.
    for f in &falas {
        assert!(
            f.chars().count() <= MAX_CARACTERES_TRECHO,
            "fala longa ({}): {f}",
            f.chars().count()
        );
    }
    let [pg, pc] = GALINHA_COELHO;
    let passo = pc - pg;
    let (n, p) = (CABECAS, PATAS);
    let [g, c] = dados_galinhas_coelhos(n, p)
        .resolver()
        .expect("tem solução");
    let (tg, tc) = (n * pg, n * pc); // todos galinhas, todos coelhos
    let metade = p / 2;
    let (k1, k2, k3) = (8, 10, 17); // trocas-âncora da tabela
    let trechos = [
        // Coelhos primeiro.
        format!("{n} galinhas e nenhum coelho, {n} vezes {pg} dá {tg} patas"),
        format!("{} galinhas e 1 coelho dão {} patas", n - 1, tg + passo),
        format!("Cada troca soma {passo}"),
        format!("{g} galinhas e {c} coelhos, {p} patas"),
        format!("Foram {c} trocas"),
        format!("E {n} menos {c} dá {g} galinhas"),
        format!("Todos galinhas dão {tg} patas; faltam {}", p - tg),
        format!("{} dividido por {passo}, {c} coelhos", p - tg),
        format!("não se divide por {pc}"),
        format!("Ficam {metade} patas"),
        format!("{metade} menos {n}: sobram {c} coelhos"),
        format!("as galinhas são {n} menos c"),
        format!("{tg} menos {pg}c patas"),
        format!("Somando {pc}c dos coelhos: {tg} mais {passo}c, igual a {p}"),
        format!("{passo}c é {}", p - tg),
        format!("c é {c}"),
        // Galinhas primeiro.
        format!("começo com {n} coelhos: {tc} patas"),
        format!("{} coelhos e 1 galinha, {} patas", n - 1, tc - passo),
        // Trocas-âncora no meio da contagem, uma em cada sentido: depois de k trocas, k coelhos a mais (ou a menos).
        format!(
            "Após {k1} trocas, {} galinhas e {k1} coelhos: {} mais {} dá {}",
            n - k1,
            (n - k1) * pg,
            k1 * pc,
            (n - k1) * pg + k1 * pc
        ),
        format!(
            "Após {k2} trocas, {} coelhos e {k2} galinhas: {} mais {} dá {}",
            n - k2,
            (n - k2) * pc,
            k2 * pg,
            (n - k2) * pc + k2 * pg
        ),
        format!(
            "Após {k3} trocas, {} coelhos e {k3} galinhas: {} mais {} dá {}",
            n - k3,
            (n - k3) * pc,
            k3 * pg,
            (n - k3) * pc + k3 * pg
        ),
        format!("Foram {g} trocas"),
        format!("E {n} menos {g} dá {c} coelhos"),
        format!("todos são coelhos: {tc} patas, {} a mais", tc - p),
        format!("Cada galinha tem {passo} a menos: {g}"),
        format!("com metade das patas, {n} coelhos apoiariam {}", tc / 2),
        format!("Há só {metade}: faltam {g}"),
        format!("{tc} menos {pc}g patas"),
        format!("{passo}g é {} e g é {g}", tc - p),
        format!(
            "{g} galinhas e {c} coelhos. Confira: {} patas mais {} dá {p}",
            pg * g,
            pc * c
        ),
    ];
    confere_falas(&falas, &trechos);
    // A contagem é de trocas, não de linhas da tabela.
    for k in [k1, k2, k3] {
        let rotulo = format!("linha {k}");
        assert!(
            falas.iter().all(|f| !f.contains(&rotulo)),
            "fala ainda diz `{rotulo}`"
        );
    }
    // O segundo exemplo (20 cabeças e 56 patas), nos dois sentidos.
    let (n2, p2) = (CABECAS_EX2, PATAS_EX2);
    let [g2, c2] = dados_galinhas_coelhos(n2, p2)
        .resolver()
        .expect("tem solução");
    let trechos_do_exemplo = [
        format!(
            "{n2} cabeças e {p2} patas. Todos galinhas dão {}; faltam {}, então {c2} coelhos",
            n2 * pg,
            p2 - n2 * pg
        ),
        format!(
            "todos coelhos: {} patas, {} a mais, então {g2} galinhas. Fecha: {c2} mais {g2} dá {n2}",
            n2 * pc,
            n2 * pc - p2
        ),
    ];
    confere_falas(&falas, &trechos_do_exemplo);
}

/// Toda conta escrita no quadro é refeita em Rust a partir dos dados do problema (`CABECAS` e `PATAS`; `CABECAS_EX2` e `PATAS_EX2` no
/// segundo exemplo), e o método de Sunzi é conferido nos dois sentidos para muitos problemas.
#[test]
fn contas_do_quadro_recalculadas() {
    let valida = aula_valida();
    let aula = valida.aula();

    let [pg, pc] = GALINHA_COELHO;
    let passo = pc - pg; // quanto o total muda a cada troca
    let (n, p) = (CABECAS, PATAS);
    let [g, c] = dados_galinhas_coelhos(n, p)
        .resolver()
        .expect("o problema de Sunzi tem solução");

    // Coelhos primeiro.
    let todos_galinhas = n * pg;
    confere_quadro(
        aula,
        "q-c-tabela",
        &format!(
            "{}, {}, {}... {}, {p}: {c} trocas",
            todos_galinhas,
            todos_galinhas + passo,
            todos_galinhas + 2 * passo,
            p - passo
        ),
    );
    confere_quadro(
        aula,
        "q-c-suposicao",
        &format!("({p} − {todos_galinhas}) ÷ {passo} = {c} coelhos"),
    );
    confere_quadro(
        aula,
        "q-c-sunzi",
        &format!("{p} ÷ 2 = {}; {} − {n} = {c} coelhos", p / 2, p / 2),
    );
    confere_quadro(
        aula,
        "q-c-algebra",
        &format!("{todos_galinhas} + {passo}c = {p}"),
    );
    confere_quadro(aula, "q-c-algebra", &format!("c = {c}"));
    // Galinhas primeiro: o espelho.
    let todos_coelhos = n * pc;
    confere_quadro(
        aula,
        "q-g-tabela",
        &format!(
            "{}, {}, {}... {}, {p}: {g} trocas",
            todos_coelhos,
            todos_coelhos - passo,
            todos_coelhos - 2 * passo,
            p + passo
        ),
    );
    confere_quadro(
        aula,
        "q-g-suposicao",
        &format!("({todos_coelhos} − {p}) ÷ {passo} = {g} galinhas"),
    );
    assert_eq!(g, 2 * n - p / 2, "Sunzi pelas galinhas");
    confere_quadro(
        aula,
        "q-g-sunzi",
        &format!(
            "{n} × 2 = {todos_galinhas}; {todos_galinhas} − {} = {g} galinhas",
            p / 2
        ),
    );
    confere_quadro(
        aula,
        "q-g-algebra",
        &format!("{todos_coelhos} − {passo}g = {p}"),
    );
    confere_quadro(aula, "q-g-algebra", &format!("g = {g}"));
    // A conferência e o segundo exemplo.
    confere_quadro(
        aula,
        "q-ancora-3",
        &format!("{g} galinhas e {c} coelhos: {} + {} = {p}", pg * g, pc * c),
    );
    let (n2, p2) = (CABECAS_EX2, PATAS_EX2);
    let [g2, c2] = dados_galinhas_coelhos(n2, p2)
        .resolver()
        .expect("o segundo exemplo tem solução");
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("{n2} cabeças, {p2} patas: {g2} galinhas, {c2} coelhos"),
    );

    // O método de Sunzi vale nos dois sentidos, não só para 35 e 94: com metade das patas, p/2 − n são os coelhos
    // e 2n − p/2, as galinhas.
    let mut casos = 0;
    for n in 1..=50_i64 {
        for p in (2 * n..=4 * n).filter(|p| p % 2 == 0) {
            let [galinhas, coelhos] = dados_galinhas_coelhos(n, p)
                .resolver()
                .expect("tem solução");
            assert_eq!(p / 2 - n, coelhos, "n = {n}, p = {p}");
            assert_eq!(2 * n - p / 2, galinhas, "n = {n}, p = {p}");
            casos += 1;
        }
    }
    assert!(casos > 1000, "poucos casos: {casos}");
}

#[test]
fn sequencia_de_variacao_segue_o_mini_roteiro_c() {
    use CategoriaVariacao as C;
    use FormatoVariacao as F;
    use PadraoMarton as M;

    let valida = aula_valida();
    let aula = valida.aula();
    let esperado: [(&str, &[C], M, F); 8] = [
        (
            "v1",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-inv",
            &[C::Inversao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v2",
            &[C::MudancaDeContexto],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
        (
            "v3",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v4",
            &[C::NaoPadrao, C::MudancaDeContexto],
            M::Fusao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v5",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v6",
            &[C::CasoLimite, C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v7",
            &[C::Generalizacao],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
    ];
    confere_variacao(aula, &esperado);
}

#[test]
fn catalogo_usa_a_piloto() {
    assert_eq!(catalogo::AULA_EM_USO_JSON, texto_da_aula(ID_DA_AULA));
}
