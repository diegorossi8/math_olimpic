//! `aulas/verdade-e-mentira.json`: supor um caso e testar. Cada frase de cada personagem é um **dado** (`Frase`): o
//! mesmo dado gera o texto (conferido no enunciado, nas falas e no quadro) e a função de verdade usada na enumeração de
//! todos os culpados. O gabarito sai de contar as frases verdadeiras em cada caso e de ficar só com o caso que obedece
//! à condição; o segundo caminho é o método da aula (supor quem diz a verdade, frases que se contradizem).

use std::collections::BTreeSet;

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::{Item, Pessoa, Resp, alternativa_de, com, com_artigo, de, estatico, serve_resp};
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "verdade-e-mentira";

// ---------------------------------------------------------------------------------------------------------------
// O modelo: frases e culpados
// ---------------------------------------------------------------------------------------------------------------

/// O que um personagem diz. Os números são posições na lista de falantes da história.
#[derive(Clone, Copy)]
enum Frase {
    /// "Foi o Caio."
    Acusa(usize),
    /// "Não foi o Téo."
    Nega(usize),
    /// "Fui eu."
    FuiEu,
    /// "Não fui eu."
    NaoFuiEu,
    /// "O Caio está mentindo."
    Mente(usize),
}
use Frase::{Acusa, FuiEu, Mente, NaoFuiEu, Nega};

/// A condição do problema sobre as frases de um caso: quantas são verdadeiras, ou quantas são falsas.
#[derive(Clone, Copy)]
enum Cond {
    Verdades(i64),
    Mentiras(i64),
}

impl Cond {
    /// A condição de quem lê "só um diz a verdade" como "só um mente" (e o contrário).
    fn invertida(self) -> Self {
        match self {
            Cond::Verdades(k) => Cond::Mentiras(k),
            Cond::Mentiras(k) => Cond::Verdades(k),
        }
    }
}

/// Os falantes de uma história, na ordem em que aparecem; o culpado é um deles.
#[derive(Clone)]
struct Historia {
    falantes: Vec<(Pessoa, Frase)>,
}

impl Historia {
    fn novo(falantes: &[(Pessoa, Frase)]) -> Self {
        Self {
            falantes: falantes.to_vec(),
        }
    }

    fn n(&self) -> usize {
        self.falantes.len()
    }

    fn pessoa(&self, i: usize) -> Pessoa {
        self.falantes[i].0
    }

    fn nome(&self, i: usize) -> &'static str {
        self.pessoa(i).1
    }

    /// A `frase`, dita por `falante`, é verdadeira se o culpado é `culpado`.
    fn vale_frase(&self, frase: Frase, falante: usize, culpado: usize) -> bool {
        match frase {
            Acusa(x) => culpado == x,
            Nega(x) => culpado != x,
            FuiEu => culpado == falante,
            NaoFuiEu => culpado != falante,
            Mente(x) => !self.vale(x, culpado),
        }
    }

    /// A frase do falante `f` é verdadeira se o culpado é `c`.
    fn vale(&self, f: usize, c: usize) -> bool {
        self.vale_frase(self.falantes[f].1, f, c)
    }

    /// Quantas frases são verdadeiras se o culpado é `c`.
    fn verdades(&self, c: usize) -> i64 {
        (0..self.n()).filter(|&f| self.vale(f, c)).count() as i64
    }

    /// Quantas frases são falsas se o culpado é `c`.
    fn falsas(&self, c: usize) -> i64 {
        self.n() as i64 - self.verdades(c)
    }

    /// Os culpados que obedecem à condição: a enumeração completa dos casos.
    fn culpados_com(&self, cond: Cond) -> Vec<usize> {
        (0..self.n())
            .filter(|&c| match cond {
                Cond::Verdades(k) => self.verdades(c) == k,
                Cond::Mentiras(k) => self.falsas(c) == k,
            })
            .collect()
    }

    /// Os culpados em que **só** o falante `f` diz a verdade (a hipótese do segundo jeito).
    fn so_diz_a_verdade(&self, f: usize) -> Vec<usize> {
        (0..self.n())
            .filter(|&c| self.verdades(c) == 1 && self.vale(f, c))
            .collect()
    }

    /// Quem diz a verdade se o culpado é `c`.
    fn verdadeiros(&self, c: usize) -> Vec<usize> {
        (0..self.n()).filter(|&f| self.vale(f, c)).collect()
    }

    /// Quem é acusado por alguém.
    fn acusados(&self) -> Vec<usize> {
        self.falantes
            .iter()
            .filter_map(|(_, f)| match f {
                Acusa(x) => Some(*x),
                _ => None,
            })
            .collect()
    }

    /// As frases de `a` e de `b` se contradizem: em todo caso, exatamente uma é verdadeira.
    fn contradizem(&self, a: usize, b: usize) -> bool {
        (0..self.n()).all(|c| self.vale(a, c) != self.vale(b, c))
    }

    /// A frase como o personagem a diz no enunciado.
    fn texto(&self, f: usize) -> String {
        match self.falantes[f].1 {
            Acusa(x) => format!("Foi {}.", com_artigo(self.pessoa(x))),
            Nega(x) => format!("Não foi {}.", com_artigo(self.pessoa(x))),
            FuiEu => "Fui eu.".to_string(),
            NaoFuiEu => "Não fui eu.".to_string(),
            Mente(x) => format!("{} está mentindo.", alternativa_de(self.pessoa(x))),
        }
    }

    /// A frase como o quadro a escreve ("foi o Caio", "o Caio mente").
    fn texto_quadro(&self, f: usize) -> String {
        match self.falantes[f].1 {
            Acusa(x) => format!("foi {}", com_artigo(self.pessoa(x))),
            Nega(x) => format!("não foi {}", com_artigo(self.pessoa(x))),
            FuiEu => "fui eu".to_string(),
            NaoFuiEu => "não fui eu".to_string(),
            Mente(x) => format!("{} mente", com_artigo(self.pessoa(x))),
        }
    }

    /// `Bia diz: "Foi o Caio."`, como no enunciado e nas falas.
    fn dito(&self, f: usize) -> String {
        format!("{} diz: \"{}\"", self.nome(f), self.texto(f))
    }

    /// Todos os ditos da história (para o enunciado citar).
    fn ditos(&self) -> Vec<&'static str> {
        (0..self.n()).map(|f| estatico(self.dito(f))).collect()
    }

    /// Esta alternativa errada vem do erro previsto `erro`?
    fn origem_do_erro(
        &self,
        erro: &str,
        resp: &Resp<usize>,
        solucoes: &[usize],
        cond: Cond,
    ) -> bool {
        match (erro, resp) {
            // Aceita a acusação de alguém sem testar.
            ("e-acredita-em-quem-acusa", Resp::Valor(i)) => {
                self.acusados().contains(i) && !solucoes.contains(i)
            }
            // Lê a condição ao contrário: o culpado que serve à condição trocada.
            ("e-troca-condicao", Resp::Valor(i)) => {
                self.culpados_com(cond.invertida()).contains(i) && !solucoes.contains(i)
            }
            // "O culpado sempre mente": descarta todo culpado cuja frase é verdadeira, e a resposta certa é um deles.
            ("e-culpado-mente", Resp::Nenhum) => {
                !solucoes.is_empty() && solucoes.iter().all(|c| self.vale(*c, *c))
            }
            // Para no primeiro caso que serve, quando há mais de um.
            ("e-para-no-primeiro", Resp::Valor(i)) => solucoes.len() > 1 && solucoes[0] == *i,
            _ => false,
        }
    }
}

const BIA: usize = 0;
const CAIO: usize = 1;
const DAVI: usize = 2;
const EDU: usize = 3;

/// O bolo (problema-âncora).
fn ancora() -> Historia {
    Historia::novo(&[
        (("a", "Bia"), Acusa(CAIO)),
        (("o", "Caio"), Acusa(DAVI)),
        (("o", "Davi"), Mente(CAIO)),
        (("o", "Edu"), NaoFuiEu),
    ])
}

const LARA: usize = 0;
const NINO: usize = 1;
const RITA: usize = 2;
const TITO: usize = 3;

/// O vaso quebrado (exploração).
fn vaso() -> Historia {
    Historia::novo(&[
        (("a", "Lara"), Acusa(RITA)),
        (("o", "Nino"), Acusa(TITO)),
        (("a", "Rita"), Mente(NINO)),
        (("o", "Tito"), Nega(LARA)),
    ])
}

/// O livro que sumiu (variação).
fn livro() -> Historia {
    Historia::novo(&[
        (("a", "Olga"), Mente(1)),
        (("o", "Paulo"), Acusa(2)),
        (("a", "Sara"), NaoFuiEu),
        (("o", "Ulisses"), Acusa(1)),
    ])
}

/// O desenho que sumiu (síntese).
fn desenho() -> Historia {
    Historia::novo(&[
        (("a", "Duda"), FuiEu),
        (("o", "Enzo"), NaoFuiEu),
        (("o", "Juca"), Acusa(0)),
    ])
}

const RAFA: usize = 0;
const TEO: usize = 2;

/// O quadro apagado (saída).
fn apagou() -> Historia {
    Historia::novo(&[
        (("o", "Rafa"), Nega(TEO)),
        (("a", "Sol"), Acusa(3)),
        (("o", "Téo"), Mente(1)),
        (("a", "Vivi"), Acusa(RAFA)),
    ])
}

// ---------------------------------------------------------------------------------------------------------------
// Ilhas de verazes e mentirosos
// ---------------------------------------------------------------------------------------------------------------

/// Uma frase dita por um morador de uma ilha em que cada um sempre diz a verdade ou sempre mente.
#[derive(Clone, Copy)]
enum FraseIlha {
    /// "O Ivo é mentiroso."
    Mentiroso(usize),
    /// "Nós dois somos do mesmo tipo."
    MesmoTipo,
    /// "Nós dois somos mentirosos."
    NosDoisMentirosos,
    /// "Eu sou mentiroso."
    EuMentiroso,
}

/// A frase é verdadeira quando os moradores são como em `veraz` (`veraz[i]`: o morador `i` diz a verdade).
fn verdade_ilha(frase: FraseIlha, falante: usize, veraz: &[bool]) -> bool {
    match frase {
        FraseIlha::Mentiroso(x) => !veraz[x],
        FraseIlha::MesmoTipo => veraz.iter().all(|v| *v == veraz[0]),
        FraseIlha::NosDoisMentirosos => veraz.iter().all(|v| !*v),
        FraseIlha::EuMentiroso => !veraz[falante],
    }
}

/// Todas as combinações de verazes e mentirosos (de `n` moradores) em que cada falante diz a frase que combina com o
/// que ele é: quem diz a verdade fala uma frase verdadeira, e quem mente, uma falsa.
fn ilha_solucoes(n: usize, falas: &[(usize, FraseIlha)]) -> Vec<Vec<bool>> {
    (0..1_u32 << n)
        .map(|m| (0..n).map(|i| (m >> i) & 1 == 1).collect::<Vec<bool>>())
        .filter(|veraz| {
            falas
                .iter()
                .all(|(f, frase)| verdade_ilha(*frase, *f, veraz) == veraz[*f])
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Relógios, potes e a moeda na fila
// ---------------------------------------------------------------------------------------------------------------

/// A hora de 1 a 12, dando a volta.
fn volta(h: i64) -> i64 {
    (h - 1).rem_euclid(12) + 1
}

/// Por força bruta: dá a um relógio cada papel (certo, adiantado, atrasado, parado, parado) e guarda a hora do certo
/// quando o adiantado marca 1 hora a mais e o atrasado, 1 hora a menos.
fn relogios_por_forca_bruta(horas: &[i64]) -> Vec<i64> {
    let indices: Vec<usize> = (0..horas.len()).collect();
    let mut certos: BTreeSet<i64> = BTreeSet::new();
    for papel in permutacoes(&indices) {
        let (certo, adiantado, atrasado) = (horas[papel[0]], horas[papel[1]], horas[papel[2]]);
        if adiantado == volta(certo + 1) && atrasado == volta(certo - 1) {
            certos.insert(certo);
        }
    }
    certos.into_iter().collect()
}

/// O método: o relógio certo tem, entre os outros, um 1 hora à frente e um 1 hora atrás.
fn relogios_por_vizinhos(horas: &[i64]) -> Vec<i64> {
    horas
        .iter()
        .copied()
        .filter(|h| horas.contains(&volta(h + 1)) && horas.contains(&volta(h - 1)))
        .collect()
}

/// Uma afirmação sobre os cinco potes (`true`: tem tampa).
type Pred = fn(&[bool; 5]) -> bool;

/// Quantas vezes um pote com tampa está logo antes de um pote sem tampa.
fn tampa_antes_de_sem(s: &[bool; 5]) -> usize {
    s.windows(2).filter(|w| w[0] && !w[1]).count()
}

/// Os 8 casos dos três potes do meio, com o primeiro com tampa e o último sem; o 1º caso é o de todos com tampa.
fn casos_dos_potes() -> Vec<[bool; 5]> {
    let mut casos = Vec::new();
    for a in [true, false] {
        for b in [true, false] {
            for c in [true, false] {
                casos.push([true, a, b, c, false]);
            }
        }
    }
    casos
}

/// Onde a moeda pode estar (1 a 6): em algum jeito de cada criança escolher a frase, exatamente uma diz a verdade.
/// A criança `i` diz "não estou com a moeda" (verdadeira se `i` não é a da moeda) ou "a moeda está com alguém do meu
/// lado" (verdadeira se a moeda está numa casa vizinha).
fn posicoes_da_moeda() -> Vec<usize> {
    (1..=6_usize)
        .filter(|&moeda| {
            (0..64_u32).any(|escolhas| {
                (1..=6_usize)
                    .filter(|&i| {
                        if (escolhas >> (i - 1)) & 1 == 1 {
                            i.abs_diff(moeda) == 1
                        } else {
                            i != moeda
                        }
                    })
                    .count()
                    == 1
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// A tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Uma alternativa de "quem foi?": texto, resposta que ela representa e erro previsto.
type Alt = Item<Resp<usize>>;

/// Os casos que só esta aula tem; as contas simples (`Conta`, `Num`) vêm de `comum::aulas::Caso`.
enum Especifico {
    /// "Quem foi?" em múltipla escolha: o culpado que obedece à condição.
    Culpado {
        hist: Historia,
        cond: Cond,
        itens: Vec<Alt>,
    },
    /// O culpado diz "Não fui eu": a frase é verdadeira ou falsa? (`None`: uma resposta sem sentido para a frase.)
    NaoFuiEu {
        itens: Vec<(&'static str, Option<bool>, Option<&'static str>)>,
    },
    /// Quais duas frases se contradizem?
    Contradizem {
        hist: Historia,
        itens: Vec<(&'static str, (usize, usize), Option<&'static str>)>,
    },
    /// A ilha do Hugo e do Ivo: quem diz a verdade (`[hugo, ivo]`)? `None`: não há resposta.
    Ilha { itens: Vec<Item<Option<[bool; 2]>>> },
    /// Quantas de duas frases são verdadeiras quando uma diz que a outra é mentira (os valores que a alternativa permite).
    Regra {
        itens: Vec<(&'static str, Vec<i64>, Option<&'static str>)>,
    },
    /// Quem pode dizer "Eu sou mentiroso"? Os tipos de morador que podem (`false`: mentiroso, `true`: veraz).
    EuMinto { itens: Vec<Item<Option<Vec<bool>>>> },
    /// O que é certo sobre os cinco potes.
    Potes {
        itens: Vec<(&'static str, Pred, Option<&'static str>)>,
    },
    /// Onde a moeda pode estar: as posições que a alternativa admite.
    Moeda {
        itens: Vec<(&'static str, Vec<usize>, Option<&'static str>)>,
    },
}
use Especifico::{
    Contradizem, Culpado, EuMinto, Ilha, Moeda, NaoFuiEu as NaoFuiEuCaso, Potes, Regra,
};

fn casos() -> Vec<Linha<Especifico>> {
    let anc = ancora();
    let vaso = vaso();
    let livro = livro();
    let desenho = desenho();
    let apagou = apagou();
    let horas = [3, 4, 5, 9, 11];
    let unico = |v: Vec<i64>| {
        assert_eq!(v.len(), 1, "o relógio certo é único");
        v[0]
    };
    vec![
        (
            "r-quatro-casos",
            vec!["4 suspeitos", "um só culpado"],
            Conta {
                valor: anc.n() as i64,
                metodo: anc
                    .falantes
                    .iter()
                    .map(|(pessoa, _)| pessoa.1)
                    .collect::<BTreeSet<_>>()
                    .len() as i64,
            },
        ),
        (
            "r-tres-falsas",
            vec!["Quatro frases", "só uma é verdadeira"],
            Num {
                valor: anc.n() as i64 - anc.verdades(EDU),
                metodo: anc.falsas(EDU),
                erros: vec![("e-troca-condicao", anc.verdades(EDU))],
            },
        ),
        (
            "r-nao-fui-eu",
            vec!["O culpado diz: \"Não fui eu.\""],
            Proprio(NaoFuiEuCaso {
                itens: vec![
                    ("Verdadeira", Some(true), Some("e-frase-sobre-si")),
                    ("Falsa", Some(false), None),
                    ("Depende de quem ouviu", None, None),
                    ("Verdadeira só se ele for mentiroso", None, None),
                    ("Nenhuma das duas", None, None),
                ],
            }),
        ),
        // Exploração: o vaso quebrado.
        (
            "ex-par-contrario",
            com(vaso.ditos(), &["Quais duas frases se contradizem"]),
            Proprio(Contradizem {
                hist: vaso.clone(),
                itens: vec![
                    ("A da Lara e a do Nino", (LARA, NINO), None),
                    ("A do Nino e a da Rita", (NINO, RITA), None),
                    ("A da Lara e a do Tito", (LARA, TITO), None),
                    ("A da Rita e a do Tito", (RITA, TITO), None),
                    ("A do Nino e a do Tito", (NINO, TITO), None),
                ],
            }),
        ),
        (
            "ex-falsas-se-fosse-a-rita",
            com(vaso.ditos(), &["Suponha que foi a Rita"]),
            Num {
                valor: vaso.falsas(RITA),
                metodo: vaso.n() as i64 - vaso.verdades(RITA),
                erros: vec![
                    ("e-culpado-mente", vaso.falsas(RITA) + 1),
                    ("e-troca-condicao", vaso.verdades(RITA)),
                ],
            },
        ),
        (
            "ex-quem-quebrou",
            com(vaso.ditos(), &["Só um deles diz a verdade"]),
            Proprio(Culpado {
                hist: vaso.clone(),
                cond: Cond::Verdades(1),
                itens: vec![
                    (
                        "O Tito",
                        Resp::Valor(TITO),
                        Some("e-acredita-em-quem-acusa"),
                    ),
                    ("A Lara", Resp::Valor(LARA), None),
                    ("O Nino", Resp::Valor(NINO), None),
                    ("A Rita", Resp::Valor(RITA), Some("e-troca-condicao")),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        (
            "ex-so-um-mente",
            com(
                vaso.ditos(),
                &["só um deles mente", "os outros três dizem a verdade"],
            ),
            Proprio(Culpado {
                hist: vaso.clone(),
                cond: Cond::Mentiras(1),
                itens: vec![
                    ("A Lara", Resp::Valor(LARA), Some("e-troca-condicao")),
                    ("O Nino", Resp::Valor(NINO), None),
                    ("A Rita", Resp::Valor(RITA), None),
                    ("O Tito", Resp::Valor(TITO), None),
                    ("Nenhum: é impossível", Resp::Nenhum, None),
                ],
            }),
        ),
        // Variação.
        (
            "v-outra-historia",
            com(livro.ditos(), &["Só um deles diz a verdade"]),
            Proprio(Culpado {
                hist: livro.clone(),
                cond: Cond::Verdades(1),
                itens: vec![
                    ("A Olga", Resp::Valor(0), None),
                    ("O Paulo", Resp::Valor(1), Some("e-troca-condicao")),
                    ("A Sara", Resp::Valor(2), None),
                    ("O Ulisses", Resp::Valor(3), None),
                    ("Nenhum: é impossível", Resp::Nenhum, None),
                ],
            }),
        ),
        (
            "v-ilha",
            vec![
                "cada morador sempre diz a verdade ou sempre mente",
                "O Hugo diz: \"O Ivo é mentiroso.\"",
                "O Ivo diz: \"Nós dois somos do mesmo tipo.\"",
            ],
            Proprio(Ilha {
                itens: vec![
                    (
                        "O Hugo mente e o Ivo diz a verdade",
                        Some([false, true]),
                        None,
                    ),
                    ("Os dois dizem a verdade", Some([true, true]), None),
                    (
                        "O Hugo diz a verdade e o Ivo mente",
                        Some([true, false]),
                        None,
                    ),
                    ("Os dois mentem", Some([false, false]), None),
                    ("Nenhum: não há resposta", None, None),
                ],
            }),
        ),
        (
            "v-todos-mentem",
            com(anc.ditos(), &["Suponha que todos mentem"]),
            Proprio(Culpado {
                hist: anc.clone(),
                cond: Cond::Verdades(0),
                itens: vec![
                    ("O Edu", Resp::Valor(EDU), None),
                    ("O Caio", Resp::Valor(CAIO), None),
                    ("A Bia", Resp::Valor(BIA), None),
                    ("O Davi", Resp::Valor(DAVI), None),
                    (
                        "Nenhum: o Caio e o Davi não podem mentir juntos",
                        Resp::Nenhum,
                        None,
                    ),
                ],
            }),
        ),
        (
            "v-duas-verdades",
            com(anc.ditos(), &["exatamente dois deles dizem a verdade"]),
            Proprio(Culpado {
                hist: anc.clone(),
                cond: Cond::Verdades(2),
                itens: vec![
                    ("A Bia", Resp::Valor(BIA), Some("e-para-no-primeiro")),
                    ("O Davi", Resp::Valor(DAVI), None),
                    ("O Caio", Resp::Valor(CAIO), None),
                    (
                        "Não dá para saber: pode ter sido a Bia ou o Davi",
                        Resp::NaoSei,
                        None,
                    ),
                    ("Nenhum: é impossível", Resp::Nenhum, None),
                ],
            }),
        ),
        (
            "v-para-ser-o-caio",
            com(anc.ditos(), &["para o culpado ser o Caio"]),
            Num {
                valor: anc.verdades(CAIO),
                metodo: anc.n() as i64 - anc.falsas(CAIO),
                erros: vec![("e-troca-condicao", anc.falsas(CAIO))],
            },
        ),
        (
            "v-regra",
            vec!["uma frase diz que outra frase é mentira"],
            Proprio(Regra {
                itens: vec![
                    ("As duas", vec![2], None),
                    ("Nenhuma", vec![0], None),
                    ("Exatamente uma", vec![1], None),
                    ("Pelo menos uma, talvez as duas", vec![1, 2], None),
                    ("Depende de quem é o culpado", vec![0, 1, 2], None),
                ],
            }),
        ),
        // Síntese.
        (
            "sv-tres-suspeitos",
            com(desenho.ditos(), &["Só um deles diz a verdade"]),
            Proprio(Culpado {
                hist: desenho.clone(),
                cond: Cond::Verdades(1),
                itens: vec![
                    ("A Duda", Resp::Valor(0), Some("e-acredita-em-quem-acusa")),
                    ("O Enzo", Resp::Valor(1), None),
                    ("O Juca", Resp::Valor(2), None),
                    ("Nenhum: é impossível", Resp::Nenhum, None),
                    ("Não dá para saber", Resp::NaoSei, None),
                ],
            }),
        ),
        // Saída.
        (
            "s-quem-apagou",
            com(apagou.ditos(), &["Só um deles diz a verdade"]),
            Proprio(Culpado {
                hist: apagou.clone(),
                cond: Cond::Verdades(1),
                itens: vec![
                    ("O Rafa", Resp::Valor(RAFA), Some("e-troca-condicao")),
                    ("A Sol", Resp::Valor(1), None),
                    ("O Téo", Resp::Valor(TEO), None),
                    ("A Vivi", Resp::Valor(3), Some("e-acredita-em-quem-acusa")),
                    (
                        "Nenhum: é impossível",
                        Resp::Nenhum,
                        Some("e-culpado-mente"),
                    ),
                ],
            }),
        ),
        (
            "s-se-fosse-o-rafa",
            com(apagou.ditos(), &["Se tivesse sido o Rafa"]),
            Num {
                valor: apagou.verdades(RAFA),
                metodo: apagou.n() as i64 - apagou.falsas(RAFA),
                erros: vec![("e-culpado-mente", apagou.verdades(RAFA) - 1)],
            },
        ),
        (
            "s-eu-minto",
            vec![
                "cada morador sempre diz a verdade ou sempre mente",
                "Eu sou mentiroso",
            ],
            Proprio(EuMinto {
                itens: vec![
                    (
                        "Só os mentirosos",
                        Some(vec![false]),
                        Some("e-frase-sobre-si"),
                    ),
                    ("Só os que dizem a verdade", Some(vec![true]), None),
                    ("Todos os moradores", Some(vec![false, true]), None),
                    ("Metade dos moradores", None, None),
                    ("Nenhum morador da ilha", Some(vec![]), None),
                ],
            }),
        ),
        // Prática.
        (
            "p-relogios",
            vec![
                "3 horas, 4 horas, 5 horas, 9 horas e 11 horas",
                "Um está certo",
                "um está 1 hora adiantado",
                "um está 1 hora atrasado",
                "dois estão parados",
            ],
            Num {
                valor: unico(relogios_por_forca_bruta(&horas)),
                metodo: unico(relogios_por_vizinhos(&horas)),
                // Para no primeiro relógio que tem o seguinte na lista.
                erros: vec![(
                    "e-para-no-primeiro",
                    *horas
                        .iter()
                        .find(|h| horas.contains(&volta(*h + 1)))
                        .expect("há um relógio com o seguinte"),
                )],
            },
        ),
        (
            "p-potes",
            vec![
                "Cinco potes",
                "O primeiro tem tampa e o quinto não tem",
                "Dos outros três potes não se sabe nada",
            ],
            Proprio(Potes {
                itens: vec![
                    (
                        "O pote do meio tem tampa",
                        (|s: &[bool; 5]| s[2]) as Pred,
                        Some("e-para-no-primeiro"),
                    ),
                    (
                        "Exatamente um pote com tampa está logo antes de um pote sem tampa",
                        (|s: &[bool; 5]| tampa_antes_de_sem(s) == 1) as Pred,
                        None,
                    ),
                    (
                        "Pelo menos um pote com tampa está logo antes de um pote sem tampa",
                        (|s: &[bool; 5]| tampa_antes_de_sem(s) >= 1) as Pred,
                        None,
                    ),
                    (
                        "Há pelo menos dois potes com tampa",
                        (|s: &[bool; 5]| s.iter().filter(|t| **t).count() >= 2) as Pred,
                        None,
                    ),
                    (
                        "Os três potes do meio são iguais",
                        (|s: &[bool; 5]| s[1] == s[2] && s[2] == s[3]) as Pred,
                        None,
                    ),
                ],
            }),
        ),
        (
            "p-moeda-na-fila",
            vec![
                "Seis crianças estão em fila",
                "\"Não estou com a moeda\"",
                "\"A moeda está com alguém do meu lado\"",
                "Só uma das seis diz a verdade",
            ],
            Proprio(Moeda {
                itens: vec![
                    (
                        "Só com a primeira criança",
                        vec![1],
                        Some("e-para-no-primeiro"),
                    ),
                    (
                        "Com uma das quatro crianças do meio",
                        vec![2, 3, 4, 5],
                        None,
                    ),
                    ("Com uma das duas crianças das pontas", vec![1, 6], None),
                    ("Só com a terceira criança", vec![3], None),
                    (
                        "Com a primeira, a terceira ou a sexta criança",
                        vec![1, 3, 6],
                        None,
                    ),
                ],
            }),
        ),
    ]
}

/// Os erros dos casos próprios: todas as alternativas são texto, sem valor numérico.
fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        Culpado { itens, .. } => erros_da_tabela(itens),
        NaoFuiEuCaso { itens } => erros_da_tabela(itens),
        Contradizem { itens, .. } => erros_da_tabela(itens),
        Ilha { itens } => erros_da_tabela(itens),
        Regra { itens } => erros_da_tabela(itens),
        EuMinto { itens } => erros_da_tabela(itens),
        Potes { itens } => erros_da_tabela(itens),
        Moeda { itens } => erros_da_tabela(itens),
    }
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, id, caso| match caso {
        Culpado { hist, cond, itens } => {
            let solucoes = hist.culpados_com(*cond);
            confere_formulas(p, itens, |r| serve_resp(r, &solucoes));
            for (texto, resp, erro) in itens {
                if let Resp::Valor(i) = resp {
                    assert_eq!(
                        *texto,
                        alternativa_de(hist.pessoa(*i)),
                        "{id}: o texto não é o do culpado"
                    );
                }
                if let Some(e) = erro {
                    assert!(
                        hist.origem_do_erro(e, resp, &solucoes, *cond),
                        "{id}: `{texto}` não vem de `{e}`"
                    );
                }
                if *resp == Resp::NaoSei && texto.contains("pode ter sido") {
                    for s in &solucoes {
                        assert!(
                            texto.contains(hist.nome(*s)),
                            "{id}: `{texto}` esquece {}",
                            hist.nome(*s)
                        );
                    }
                }
            }
            if solucoes.is_empty() {
                confere_gabarito(p, None);
            }
        }
        NaoFuiEuCaso { itens } => {
            let h = Historia::novo(&[(("o", "culpado"), NaoFuiEu), (("o", "vizinho"), NaoFuiEu)]);
            // Dita pelo culpado, "Não fui eu" é falsa; lida como frase de outra pessoa, seria verdadeira.
            let dita_pelo_culpado = h.vale(0, 0);
            let lida_de_fora = h.vale_frase(NaoFuiEu, 0, 1);
            assert!(!dita_pelo_culpado && lida_de_fora);
            confere_formulas(p, itens, |d| *d == Some(dita_pelo_culpado));
            for (texto, valor, erro) in itens {
                if erro.is_some() {
                    assert_eq!(*valor, Some(lida_de_fora), "{id}: `{texto}`");
                }
            }
        }
        Contradizem { hist, itens } => {
            let todos: Vec<(usize, usize)> = (0..hist.n())
                .flat_map(|a| (a + 1..hist.n()).map(move |b| (a, b)))
                .filter(|(a, b)| hist.contradizem(*a, *b))
                .collect();
            assert_eq!(
                todos,
                [(NINO, RITA)],
                "{id}: só o Nino e a Rita se contradizem"
            );
            confere_formulas(p, itens, |par| hist.contradizem(par.0, par.1));
            for (texto, (a, b), _) in itens {
                let esperado = format!(
                    "A {} {} e a {} {}",
                    de(hist.pessoa(*a)),
                    hist.nome(*a),
                    de(hist.pessoa(*b)),
                    hist.nome(*b)
                );
                assert_eq!(*texto, esperado, "{id}");
            }
        }
        Ilha { itens } => {
            // O Hugo diz que o Ivo é mentiroso, e o Ivo diz que os dois são do mesmo tipo.
            let solucoes = ilha_solucoes(
                2,
                &[(0, FraseIlha::Mentiroso(1)), (1, FraseIlha::MesmoTipo)],
            );
            assert_eq!(
                solucoes,
                [[true, false]],
                "{id}: uma só combinação coerente"
            );
            confere_formulas(p, itens, |d| match d {
                Some(x) => solucoes.len() == 1 && solucoes[0] == x.to_vec(),
                None => solucoes.is_empty(),
            });
        }
        Regra { itens } => {
            // Q diz "P é mentira", seja qual for a frase de P: as duas se contradizem, e em todo caso só uma vale.
            let observados: BTreeSet<i64> = [Acusa(1), Nega(1), FuiEu, NaoFuiEu]
                .into_iter()
                .flat_map(|frase_de_p| {
                    let h = Historia::novo(&[(("o", "P"), frase_de_p), (("o", "Q"), Mente(0))]);
                    assert!(h.contradizem(0, 1), "{id}: P e Q se contradizem");
                    (0..h.n()).map(|c| h.verdades(c)).collect::<Vec<_>>()
                })
                .collect();
            confere_formulas(p, itens, |c| {
                c.iter().copied().collect::<BTreeSet<_>>() == observados
            });
        }
        EuMinto { itens } => {
            let tipos: Vec<bool> = ilha_solucoes(1, &[(0, FraseIlha::EuMentiroso)])
                .into_iter()
                .map(|s| s[0])
                .collect();
            assert!(
                tipos.is_empty(),
                "{id}: ninguém pode dizer `Eu sou mentiroso`"
            );
            confere_formulas(p, itens, |d| d.as_ref() == Some(&tipos));
            // O erro: o mentiroso diria uma frase verdadeira, e por isso quem erra põe os mentirosos como falantes.
            assert!(verdade_ilha(FraseIlha::EuMentiroso, 0, &[false]));
            for (texto, tipos_do_item, erro) in itens {
                if erro.is_some() {
                    assert_eq!(tipos_do_item, &Some(vec![false]), "{id}: `{texto}`");
                }
            }
        }
        Potes { itens } => {
            let casos = casos_dos_potes();
            assert_eq!(casos.len(), 8);
            confere_formulas(p, itens, |f| casos.iter().all(f));
            for (texto, f, erro) in itens {
                if erro.is_some() {
                    // O primeiro caso (todos com tampa) parece servir, mas a afirmação falha em outro.
                    assert!(
                        f(&casos[0]) && !casos.iter().all(f),
                        "{id}: `{texto}` não vem de parar no primeiro caso"
                    );
                }
            }
        }
        Moeda { itens } => {
            let observadas = posicoes_da_moeda();
            assert_eq!(observadas, [1, 6], "{id}");
            confere_formulas(p, itens, |d| *d == observadas);
            for (texto, posicoes, erro) in itens {
                if erro.is_some() {
                    // Para no primeiro lugar que serve (a 1ª criança) e não confere se o outro também serve.
                    assert!(
                        *posicoes == [observadas[0]] && observadas.len() > 1,
                        "{id}: `{texto}`"
                    );
                }
            }
        }
    });
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 19);
    // "O culpado sempre mente": os números errados contam como falsa a frase do culpado, que é verdadeira.
    assert!(vaso().vale(RITA, RITA));
    assert!(apagou().vale(RAFA, RAFA));
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);
    let a = ancora();
    let art = |i: usize| com_artigo(a.pessoa(i));

    // A âncora: as quatro frases saem do mesmo dado que a enumeração usa.
    let todas = falas_da_aula(aula);
    for f in 0..a.n() {
        let dito = a.dito(f);
        assert!(
            todas.iter().any(|t| t.contains(&dito)),
            "nenhuma fala diz `{dito}`"
        );
    }

    // Primeiro jeito: supor o culpado e contar.
    let verdades: Vec<i64> = (0..a.n()).map(|c| a.verdades(c)).collect();
    let contagem = virgulas(
        &(0..a.n())
            .map(|c| format!("{} {}", a.nome(c), verdades[c]))
            .collect::<Vec<_>>(),
    );
    assert_eq!(a.culpados_com(Cond::Verdades(1)), [EDU]);
    let quem = |c: usize| a.verdadeiros(c).iter().map(|f| art(*f)).collect::<Vec<_>>();
    assert_eq!(quem(BIA), [art(DAVI), art(EDU)]);
    confere_falas(
        &falas,
        &[
            contagem.clone(),
            format!(
                "Se foi {}, só {} e {} dizem a verdade: {} frases",
                art(BIA),
                art(DAVI),
                art(EDU),
                verdades[BIA]
            ),
            format!("Se foi {}, são {}", art(CAIO), verdades[CAIO]),
            format!("Se foi {}, são {}", art(DAVI), verdades[DAVI]),
            format!(
                "Se foi {}, só {} diz a verdade: {} frase",
                art(EDU),
                art(DAVI),
                verdades[EDU]
            ),
            format!(
                "Só {} dá {} frase verdadeira, então foi {}",
                art(EDU),
                verdades[EDU],
                art(EDU)
            ),
        ],
    );

    // Segundo jeito: supor quem diz a verdade. Só o Davi fecha, e então foi o Edu.
    let consistentes: Vec<usize> = (0..a.n())
        .filter(|&f| !a.so_diz_a_verdade(f).is_empty())
        .collect();
    assert_eq!(consistentes, [DAVI]);
    assert_eq!(a.so_diz_a_verdade(DAVI), [EDU]);
    // Só a Bia: foi o Caio, mas aí o Edu também diz a verdade. Só o Caio: foi o Davi, e o Edu também.
    assert!(a.vale(BIA, CAIO) && a.vale(EDU, CAIO));
    assert!(a.vale(CAIO, DAVI) && a.vale(EDU, DAVI));
    // Só o Edu: o Davi mente, então o Caio diz a verdade.
    assert!((0..a.n()).all(|c| a.vale(DAVI, c) || a.vale(CAIO, c)));
    confere_falas(
        &falas,
        &[
            format!("Se só {} diz a verdade, foi {}", art(BIA), art(CAIO)),
            format!("Se só {} diz a verdade, foi {}", art(CAIO), art(DAVI)),
            format!("Se só {} diz a verdade", art(DAVI)),
            format!("então foi {}", art(EDU)),
            format!("só {} diz a verdade", art(DAVI)),
        ],
    );

    // Terceiro jeito: o Caio e o Davi se contradizem; essa já é a única verdade, e o Edu mentir é ser o culpado.
    assert!(a.contradizem(CAIO, DAVI));
    let so_na_contradicao: Vec<usize> = (0..a.n())
        .filter(|&c| a.verdades(c) == 1 && !a.vale(BIA, c) && !a.vale(EDU, c))
        .collect();
    assert_eq!(so_na_contradicao, [EDU]);
    assert!((0..a.n()).all(|c| a.vale(EDU, c) == (c != EDU)));

    // A outra condição: só um mente, e o culpado teria 3 verdades.
    let so_um_mente = a.culpados_com(Cond::Mentiras(1));
    assert_eq!(so_um_mente, [CAIO]);
    confere_falas(
        &falas,
        &[format!(
            "teria {} frases verdadeiras: {}",
            a.n() as i64 - 1,
            art(CAIO)
        )],
    );
    assert_eq!(verdades[CAIO], a.n() as i64 - 1);
    // Pela contradição: a única mentira está entre o Caio e o Davi, então a Bia diz a verdade.
    assert!(a.vale(BIA, CAIO));
    // v-para-ser-o-caio: nenhum outro culpado dá 3 verdades.
    assert_eq!(a.culpados_com(Cond::Verdades(verdades[CAIO])), [CAIO]);

    // Segundo exemplo: o Fábio e o Gil.
    let ilha = ilha_solucoes(2, &[(0, FraseIlha::NosDoisMentirosos)]);
    assert_eq!(
        ilha,
        [[false, true]],
        "uma só combinação: o Fábio mente e o Gil diz a verdade"
    );

    // A revisão traz as peças: 4 casos, 3 frases falsas e a frase do culpado que nega.
    assert_eq!(a.n(), 4);
    assert_eq!(a.falsas(EDU), 3);
    assert!(!a.vale(EDU, EDU));

    // Quadro.
    let par = |f: usize| format!("{}: {}", a.nome(f), a.texto_quadro(f));
    confere_quadro(aula, "q-ancora-1", &format!("{}. {}.", par(BIA), par(CAIO)));
    confere_quadro(
        aula,
        "q-ancora-2",
        &format!("{}. {}. Só um diz a verdade.", par(DAVI), par(EDU)),
    );
    confere_quadro(aula, "q-exemplo-2", "Fábio: nós dois mentimos");
    confere_quadro(aula, "q-exemplo-3", "Fábio mente → Gil diz a verdade");
    confere_quadro(
        aula,
        "q-supor-culpado",
        &format!("verdades: {contagem} → {}", a.nome(EDU)),
    );
    confere_quadro(
        aula,
        "q-supor-verdade",
        &format!("só {} diz a verdade → foi {}", art(DAVI), art(EDU)),
    );
    confere_quadro(
        aula,
        "q-contradicao",
        &format!(
            "{} e {} se contradizem: uma verdade → {} e {} mentem → {}",
            a.nome(CAIO),
            a.nome(DAVI),
            a.nome(BIA),
            a.nome(EDU),
            a.nome(EDU)
        ),
    );
    confere_quadro(
        aula,
        "q-resposta",
        &format!("Os três jeitos dão o mesmo culpado: {}", art(EDU)),
    );
    confere_quadro(
        aula,
        "q-var-so-um-mente",
        &format!("só um mente → {}", a.nome(so_um_mente[0])),
    );
    assert!(a.culpados_com(Cond::Verdades(0)).is_empty());
    confere_quadro(aula, "q-var-todos-mentem", "todos mentem: impossível");
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-outra-historia",
            &[C::Padrao, C::MudancaDeContexto],
            M::Generalizacao,
            F::MuitosProblemasUmaSolucao,
        ),
        (
            "v-ilha",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-todos-mentem",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-duas-verdades",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-para-ser-o-caio",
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
            ("p-relogios", "ref-canguru-2023-e-q20"),
            ("p-potes", "ref-obmep-2019-n1-q18"),
            ("p-moeda-na-fila", "ref-obmep-2025-n1-q20"),
        ],
        5,
    );
}
