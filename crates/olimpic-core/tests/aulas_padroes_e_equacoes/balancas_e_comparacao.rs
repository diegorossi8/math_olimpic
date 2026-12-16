//! `aulas/balancas-e-comparacao.json`: tirar o que é igual dos dois lados de uma balança e comparar as diferenças.
//! Toda balança é uma `Balanca` (objetos e gramas de cada lado); o peso que equilibra sai de uma busca de 0 a 2000
//! gramas, e o método da aula (tirar o igual, dividir pela diferença) é o segundo caminho. Cada erro previsto é uma
//! balança montada com um movimento errado (tirar de um lado só, somar em vez de tirar, dividir por um lado só).

use crate::comum::aulas::Caso::{Conta, Num, Proprio};
use crate::comum::aulas::*;
use crate::emprestados;
use olimpic_core::aula::{CategoriaVariacao as C, FormatoVariacao as F, PadraoMarton as M};

const ID: &str = "balancas-e-comparacao";

/// Uma balança: de cada lado, quantos objetos iguais e quantos gramas de peso avulso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Balanca {
    esq: (i64, i64),
    dir: (i64, i64),
}

impl Balanca {
    /// Os pesos de objeto (de 0 a 2000 gramas) que equilibram a balança: a força bruta.
    fn solucoes(&self) -> Vec<i64> {
        (0..=2000).filter(|w| self.equilibra(*w)).collect()
    }

    /// Com cada objeto pesando `w`, os dois lados pesam o mesmo.
    fn equilibra(&self, w: i64) -> bool {
        let (e, d) = self.pesa(w);
        e == d
    }

    /// O que cada lado pesa com cada objeto valendo `w`.
    fn pesa(&self, w: i64) -> (i64, i64) {
        (self.esq.0 * w + self.esq.1, self.dir.0 * w + self.dir.1)
    }

    /// O peso do objeto pelo método da aula, como fração (numerador, denominador): a diferença de gramas dividida
    /// pela diferença de objetos.
    fn peso_pelo_metodo(&self) -> (i64, i64) {
        (self.dir.1 - self.esq.1, self.esq.0 - self.dir.0)
    }

    /// Tira `objetos` e `gramas` dos **dois** lados.
    fn tira_dos_dois(self, objetos: i64, gramas: i64) -> Self {
        self.tira_da_esq(objetos, gramas)
            .tira_da_dir(objetos, gramas)
    }

    fn tira_da_esq(self, objetos: i64, gramas: i64) -> Self {
        assert!(self.esq.0 >= objetos && self.esq.1 >= gramas);
        Self {
            esq: (self.esq.0 - objetos, self.esq.1 - gramas),
            ..self
        }
    }

    fn tira_da_dir(self, objetos: i64, gramas: i64) -> Self {
        assert!(self.dir.0 >= objetos && self.dir.1 >= gramas);
        Self {
            dir: (self.dir.0 - objetos, self.dir.1 - gramas),
            ..self
        }
    }

    fn poe_na_dir(self, objetos: i64, gramas: i64) -> Self {
        Self {
            dir: (self.dir.0 + objetos, self.dir.1 + gramas),
            ..self
        }
    }

    /// Como a aula escreve um lado: "3 bolas e 60 gramas", "3 bolas", "300 gramas".
    fn lado(objetos: i64, gramas: i64) -> String {
        let mut partes = vec![];
        if objetos > 0 {
            let nome = if objetos == 1 { "bola" } else { "bolas" };
            partes.push(format!("{objetos} {nome}"));
        }
        if gramas > 0 {
            partes.push(format!("{gramas} gramas"));
        }
        partes.join(" e ")
    }

    fn texto(&self) -> String {
        format!(
            "{} = {}",
            Self::lado(self.esq.0, self.esq.1),
            Self::lado(self.dir.0, self.dir.1)
        )
    }
}

/// A balança do problema novo da exploração.
fn bolas() -> Balanca {
    Balanca {
        esq: (5, 60),
        dir: (2, 300),
    }
}

/// A balança da âncora.
fn macas() -> Balanca {
    Balanca {
        esq: (3, 100),
        dir: (1, 500),
    }
}

/// O único peso de objeto que equilibra `b`.
fn peso(b: &Balanca) -> i64 {
    so_um(b.solucoes())
}

/// A balança de `v-sem-solucao`: as bolas se cancelam e os gramas diferem.
fn sem_solucao() -> Balanca {
    Balanca {
        esq: (3, 100),
        dir: (3, 200),
    }
}

/// O que sobra de `bolas()` depois de tirar 2 bolas dos dois lados (o primeiro passo certo).
fn bolas_igualadas() -> Balanca {
    bolas().tira_dos_dois(2, 0)
}

/// Os movimentos errados de `ex-tirar-bolas`, cada um uma balança. A ordem é a das alternativas do JSON.
fn alternativas_de_tirar() -> Vec<(Balanca, Option<&'static str>)> {
    let certa = bolas_igualadas();
    vec![
        // Tira 2 bolas dos dois lados, mas os 60 gramas só do lado esquerdo.
        (certa.tira_da_esq(0, 60), Some("e-tira-de-um-lado-so")),
        // Tira as 2 bolas só do lado direito.
        (bolas().tira_da_dir(2, 0), Some("e-tira-de-um-lado-so")),
        (certa, None),
        // Em vez de tirar os 60 gramas, soma-os ao outro lado.
        (certa.poe_na_dir(0, 60), Some("e-soma-em-vez-de-tirar")),
        // Uma conta que não sai de nenhum movimento: 2 bolas a mais na esquerda.
        (
            Balanca {
                esq: (7, 60),
                dir: (0, 300),
            },
            None,
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Tabela de casos
// ---------------------------------------------------------------------------------------------------------------

/// Os casos que só esta aula tem; os numéricos comuns vêm de `comum::aulas::Caso`.
enum Especifico {
    /// `ex-tirar-bolas`: cada alternativa é uma balança.
    TirarBolas,
    /// `v-sem-solucao`: nenhum peso equilibra.
    SemSolucao,
    /// `v-regra`: a fórmula do peso da bola.
    Regra,
    /// `p-morangos`: pares de amigos com a mesma quantidade.
    Morangos,
}
use Especifico::{Morangos, Regra, SemSolucao, TirarBolas};

fn casos() -> Vec<Linha<Especifico>> {
    let o = bolas();
    let (e, d) = (o.esq, o.dir);
    let igualada = bolas_igualadas();
    // Os movimentos errados do exemplo 80: tirar só de um lado, passar o peso somando, dividir só por um lado.
    let tira_so_de_um = peso(&igualada.tira_da_esq(0, 60));
    let passa_somando = peso(&igualada.tira_da_esq(0, 60).poe_na_dir(0, 60));
    let por_um_lado = (d.1 - e.1) / e.0;
    // `ex-outro-lado`: a balança com 1 bola e um peso de g gramas do lado direito, bola de 80 gramas.
    let outro_lado = |bolas_dir: i64| {
        so_um(
            (0..=2000)
                .filter(|g| {
                    Balanca {
                        esq: (5, 60),
                        dir: (bolas_dir, *g),
                    }
                    .equilibra(80)
                })
                .collect(),
        )
    };
    let potes = Balanca {
        esq: (6, 0),
        dir: (2, 480),
    };
    let (laranja, abacaxi) = so_um(
        (0..=2000)
            .flat_map(|a| (0..=2000).map(move |l| (a, l)))
            .filter(|(a, l)| *a == 4 * l && a + 2 * l == 900)
            .map(|(a, l)| (l, a))
            .collect(),
    );
    let qual_peso = |objetos_dir: i64, gramas: i64| -> i64 {
        so_um(
            (0..=2000)
                .filter(|g| {
                    Balanca {
                        esq: (5, 0),
                        dir: (objetos_dir, *g),
                    }
                    .equilibra(gramas)
                })
                .collect(),
        )
    };
    let copos = Balanca {
        esq: (7, 40),
        dir: (3, 200),
    };
    let bolinhas = Balanca {
        esq: (8, 30),
        dir: (3, 130),
    };
    let (regua, lapis) = so_um(
        (0..=100)
            .flat_map(|r| (0..=100).map(move |l| (r, l)))
            .filter(|(r, l)| r + 2 * l == 11 && r + 5 * l == 20)
            .collect(),
    );
    let (melao, maca) = so_um(
        (0..=2000)
            .flat_map(|m| (0..=2000).map(move |a| (m, a)))
            .filter(|(m, a)| *m == 4 * a && 2 * m + a == 1800)
            .collect(),
    );
    let (_, _, regua_do_kit) = so_um(
        (0..=60)
            .flat_map(|k| (0..=60).flat_map(move |y| (0..=60).map(move |z| (k, y, z))))
            .filter(|(k, y, z)| *k == 25 && k + y == 40 && y + z == 22)
            .collect::<Vec<(i64, i64, i64)>>(),
    );
    vec![
        // Revisão: as três peças da exposição.
        (
            "r-400-por-2",
            vec!["400 ÷ 2"],
            Conta {
                valor: 400 / 2,
                metodo: (1..).take_while(|k| 2 * k <= 400).count() as i64,
            },
        ),
        (
            "r-3-vezes-200-mais-100",
            vec!["3 × 200 + 100"],
            Conta {
                valor: (0..3).map(|_| 200).sum::<i64>() + 100,
                metodo: macas().pesa(200).0,
            },
        ),
        (
            "r-500-menos-100",
            vec!["500 − 100"],
            Conta {
                valor: 500 - 100,
                metodo: macas().dir.1 - macas().esq.1,
            },
        ),
        // Exploração: 5 bolas e 60 gramas = 2 bolas e 300 gramas.
        (
            "ex-tirar-bolas",
            vec!["5 bolas e 60 gramas", "2 bolas e 300 gramas"],
            Proprio(TirarBolas),
        ),
        (
            "ex-testar",
            vec!["50 gramas", "2 bolas"],
            Num {
                valor: {
                    let (esq, dir) = o.pesa(50);
                    dir - esq
                },
                // Cada grama a mais por bola fecha (bolas a mais de um lado) gramas da diferença.
                metodo: (peso(&o) - 50) * (e.0 - d.0),
                erros: vec![],
            },
        ),
        (
            "ex-peso-da-bola",
            vec!["5 bolas e 60 gramas", "2 bolas e 300 gramas"],
            Num {
                valor: peso(&o),
                metodo: o.peso_pelo_metodo().0 / o.peso_pelo_metodo().1,
                erros: vec![
                    ("e-divide-por-um-lado", por_um_lado),
                    ("e-tira-de-um-lado-so", tira_so_de_um),
                    ("e-soma-em-vez-de-tirar", passa_somando),
                ],
            },
        ),
        (
            "ex-outro-lado",
            vec!["80 gramas", "1 bola"],
            Num {
                valor: outro_lado(1),
                metodo: o.esq.0 * 80 + o.esq.1 - 80,
                erros: vec![
                    // Esquece a bola da direita (0 bolas) e depois soma o peso dela.
                    ("e-tira-de-um-lado-so", outro_lado(0)),
                    ("e-soma-em-vez-de-tirar", outro_lado(0) + 80),
                ],
            },
        ),
        // Variação.
        (
            "v-potes",
            vec!["6 potes", "2 potes e 480 gramas"],
            Num {
                valor: peso(&potes),
                metodo: potes.peso_pelo_metodo().0 / potes.peso_pelo_metodo().1,
                erros: vec![
                    ("e-divide-por-um-lado", potes.dir.1 / potes.esq.0),
                    (
                        "e-soma-em-vez-de-tirar",
                        potes.dir.1 / (potes.esq.0 + potes.dir.0),
                    ),
                ],
            },
        ),
        (
            "v-troca",
            vec!["1 abacaxi", "4 laranjas", "900 gramas"],
            Num {
                valor: laranja,
                // Trocando o abacaxi por 4 laranjas: (4 + 2) laranjas = 900 gramas.
                metodo: peso(&Balanca {
                    esq: (4 + 2, 0),
                    dir: (0, 900),
                }),
                erros: vec![
                    ("e-esquece-a-troca", 900 / (1 + 2)),
                    ("e-responde-o-outro", abacaxi),
                ],
            },
        ),
        (
            "v-sem-solucao",
            vec!["3 bolas e 100 gramas"],
            Proprio(SemSolucao),
        ),
        (
            "v-quantas-cabem",
            vec!["300 gramas", "80 gramas"],
            Num {
                valor: (0..=100).filter(|k| 80 * k <= 300).max().expect("há k"),
                metodo: 300 / 80,
                erros: vec![],
            },
        ),
        (
            "v-qual-peso",
            vec!["70 gramas", "5 bolas", "2 bolas"],
            Num {
                valor: qual_peso(2, 70),
                metodo: (5 - 2) * 70,
                erros: vec![
                    // Esquece as 2 bolas da direita: 5 bolas = peso.
                    ("e-tira-de-um-lado-so", qual_peso(0, 70)),
                    // Soma as 2 bolas às 5: 7 bolas = peso.
                    (
                        "e-soma-em-vez-de-tirar",
                        so_um(
                            (0..=2000)
                                .filter(|g| {
                                    Balanca {
                                        esq: (5 + 2, 0),
                                        dir: (0, *g),
                                    }
                                    .equilibra(70)
                                })
                                .collect(),
                        ),
                    ),
                ],
            },
        ),
        (
            "v-regra",
            vec!["M bolas", "N bolas", "um peso P", "um peso Q"],
            Proprio(Regra),
        ),
        // Síntese.
        (
            "sv-copos",
            vec!["7 copos e 40 gramas", "3 copos e 200 gramas"],
            Num {
                valor: peso(&copos),
                metodo: copos.peso_pelo_metodo().0 / copos.peso_pelo_metodo().1,
                erros: vec![(
                    "e-soma-em-vez-de-tirar",
                    (copos.dir.1 + copos.esq.1) / (copos.esq.0 - copos.dir.0),
                )],
            },
        ),
        // Saída.
        (
            "s-bolinhas",
            vec!["8 bolinhas e 30 gramas", "3 bolinhas e 130 gramas"],
            Num {
                valor: peso(&bolinhas),
                metodo: bolinhas.peso_pelo_metodo().0 / bolinhas.peso_pelo_metodo().1,
                erros: vec![
                    (
                        "e-soma-em-vez-de-tirar",
                        (bolinhas.dir.1 + bolinhas.esq.1) / (bolinhas.esq.0 - bolinhas.dir.0),
                    ),
                    (
                        "e-tira-de-um-lado-so",
                        bolinhas.dir.1 / (bolinhas.esq.0 - bolinhas.dir.0),
                    ),
                ],
            },
        ),
        (
            "s-regua",
            vec!["R$ 11,00", "R$ 20,00"],
            Num {
                valor: regua,
                // A diferença são 3 lápis, que custam 20 − 11 reais.
                metodo: 11 - 2 * ((20 - 11) / (5 - 2)),
                erros: vec![("e-responde-o-outro", lapis)],
            },
        ),
        (
            "s-melao",
            vec!["4 maçãs", "1.800 gramas"],
            Num {
                valor: maca,
                metodo: 1800 / (2 * 4 + 1),
                erros: vec![
                    ("e-responde-o-outro", melao),
                    ("e-esquece-a-troca", 1800 / (2 + 1)),
                ],
            },
        ),
        // Prática.
        (
            "p-fichas",
            vec!["25 + 10 + ficha + ficha + 3 = 58"],
            Num {
                valor: so_um((0..=100).filter(|f| 25 + 10 + f + f + 3 == 58).collect()),
                metodo: (58 - 25 - 10 - 3) / 2,
                erros: vec![],
            },
        ),
        (
            "p-kits",
            vec!["R$ 25,00", "R$ 40,00", "R$ 22,00"],
            Num {
                valor: regua_do_kit,
                // O kit 2 é o kit 1 mais cola e tesoura: 40 − 25; a régua é o resto do kit 3.
                metodo: 22 - (40 - 25),
                erros: vec![("e-responde-o-outro", 40 - 25)],
            },
        ),
        (
            "p-morangos",
            vec!["4 a mais", "6 a menos", "2 a mais", "5 a menos"],
            Proprio(Morangos),
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Casos próprios
// ---------------------------------------------------------------------------------------------------------------

/// `v-regra`: cada alternativa como o peso da bola em fração (numerador, denominador) em função de (M, N, P, Q).
type Fracao = fn(i64, i64, i64, i64) -> (i64, i64);
const REGRA: [(&str, Fracao, Option<&str>); 5] = [
    ("Q ÷ M", |m, _, _, q| (q, m), Some("e-tira-de-um-lado-so")),
    (
        "(Q − P) ÷ M",
        |m, _, p, q| (q - p, m),
        Some("e-divide-por-um-lado"),
    ),
    (
        "(Q + P) ÷ (M − N)",
        |m, n, p, q| (q + p, m - n),
        Some("e-soma-em-vez-de-tirar"),
    ),
    ("(Q − P) ÷ (M − N)", |m, n, p, q| (q - p, m - n), None),
    (
        "(Q − P) ÷ (M + N)",
        |m, n, p, q| (q - p, m + n),
        Some("e-soma-em-vez-de-tirar"),
    ),
];

/// As balanças montadas por um movimento errado, para cada erro: o aluno resolve a balança errada com o método certo.
fn balancas_do_erro(erro: &str, m: i64, n: i64, p: i64, q: i64) -> Vec<Balanca> {
    match erro {
        // Tira os P gramas só do lado esquerdo e as N bolas só do direito: M bolas = Q gramas.
        "e-tira-de-um-lado-so" => vec![Balanca {
            esq: (m, 0),
            dir: (0, q),
        }],
        // Tira o peso P dos dois lados, mas esquece de tirar as N bolas do lado direito: M bolas = Q − P.
        "e-divide-por-um-lado" => vec![Balanca {
            esq: (m, 0),
            dir: (0, q - p),
        }],
        // Soma P aos gramas do outro lado (ou soma as bolas) em vez de tirar.
        "e-soma-em-vez-de-tirar" => vec![
            Balanca {
                esq: (m - n, 0),
                dir: (0, q + p),
            },
            Balanca {
                esq: (m + n, 0),
                dir: (0, q - p),
            },
        ],
        outro => panic!("erro desconhecido {outro}"),
    }
}

/// Os quatro valores (M, N, P, Q) de teste: o peso da bola `w` e os dados saem de uma balança que equilibra.
fn balancas_que_equilibram() -> Vec<(i64, i64, i64, i64, i64)> {
    let mut v = vec![];
    for m in 2..=8 {
        for n in 1..m {
            for w in 1..=15 {
                for p in [0, 7, 100] {
                    v.push((m, n, p, p + (m - n) * w, w));
                }
            }
        }
    }
    v
}

/// `v-sem-solucao`: cada alternativa como o peso de bola que ela afirma (`None`: "Nenhum").
const SEM_SOLUCAO: [(&str, Option<i64>, Option<&str>); 5] = [
    ("100", Some(100), None),
    ("50", Some(50), None),
    (
        "Nenhum: tirando as 3 bolas, sobra 100 = 200, o que é impossível",
        None,
        None,
    ),
    ("33", Some(33), None),
    ("0", Some(0), None),
];

/// `p-morangos`: cada alternativa como o par de amigos que ela diz.
const PARES: [(&str, (&str, &str), Option<&str>); 5] = [
    ("O Davi e o Caio", ("Davi", "Caio"), None),
    ("O Rui e o Gil", ("Rui", "Gil"), None),
    ("O Téo e o Gil", ("Téo", "Gil"), None),
    ("O Téo e o Davi", ("Téo", "Davi"), None),
    ("O Caio e o Gil", ("Caio", "Gil"), None),
];

/// Quanto cada amigo colheu, se o Gil colheu `g`: Davi 4 a mais que o Gil, Rui 6 a menos que o Davi, Téo 2 a mais que
/// o Rui e Caio 5 a mais que o Téo.
fn colheitas(g: i64) -> [(&'static str, i64); 5] {
    let davi = g + 4;
    let rui = davi - 6;
    let teo = rui + 2;
    let caio = teo + 5;
    [
        ("Gil", g),
        ("Davi", davi),
        ("Rui", rui),
        ("Téo", teo),
        ("Caio", caio),
    ]
}

fn colheu(g: i64, nome: &str) -> i64 {
    colheitas(g)
        .iter()
        .find(|(n, _)| *n == nome)
        .expect("amigo")
        .1
}

fn erros_do_proprio(caso: &Especifico) -> Vec<ErroLigado> {
    match caso {
        TirarBolas => erros_sem_valor(alternativas_de_tirar().into_iter().filter_map(|(_, e)| e)),
        Regra => erros_da_tabela(&REGRA),
        SemSolucao | Morangos => vec![],
    }
}

#[test]
fn a_balanca_escreve_como_a_aula() {
    assert_eq!(
        bolas().texto(),
        "5 bolas e 60 gramas = 2 bolas e 300 gramas"
    );
    assert_eq!(Balanca::lado(1, 0), "1 bola");
    assert_eq!(Balanca::lado(0, 300), "300 gramas");
}

#[test]
fn gabaritos_recalculados() {
    let valida = aula_do_curso(ID);
    confere_gabaritos(valida.aula(), &casos(), |p, _, caso| match caso {
        TirarBolas => {
            // Cada alternativa é uma balança; só a correta tem as mesmas soluções da balança original.
            let textos: Vec<(String, Balanca, Option<&str>)> = alternativas_de_tirar()
                .into_iter()
                .map(|(b, e)| (b.texto(), b, e))
                .collect();
            let itens = emprestados(&textos);
            confere_formulas(p, &itens, |b| b.solucoes() == bolas().solucoes());
        }
        SemSolucao => {
            let b = sem_solucao();
            assert!(b.solucoes().is_empty());
            confere_gabarito(p, None);
            confere_formulas(p, &SEM_SOLUCAO, |k| match k {
                Some(k) => b.equilibra(*k),
                None => b.solucoes().is_empty(),
            });
        }
        Regra => {
            // Para toda balança que equilibra, só a fórmula certa dá o peso da bola.
            let casos = balancas_que_equilibram();
            confere_formulas(p, &REGRA, |f| {
                casos.iter().all(|(m, n, pp, q, w)| {
                    let b = Balanca {
                        esq: (*m, *pp),
                        dir: (*n, *q),
                    };
                    assert_eq!(peso(&b), *w);
                    let (num, den) = f(*m, *n, *pp, *q);
                    num == w * den
                })
            });
        }
        Morangos => {
            // Para todo número de morangos do Gil, só o Téo e o Gil colheram a mesma quantidade.
            confere_formulas(p, &PARES, |(a, b)| {
                (6..=30).all(|g| colheu(g, a) == colheu(g, b))
            });
            let nomes = ["Gil", "Davi", "Rui", "Téo", "Caio"];
            let iguais: Vec<(&str, &str)> = nomes
                .iter()
                .flat_map(|a| nomes.iter().map(move |b| (*a, *b)))
                .filter(|(a, b)| a < b && (6..=30).all(|g| colheu(g, a) == colheu(g, b)))
                .collect();
            assert_eq!(iguais, [("Gil", "Téo")]);
        }
    });
}

#[test]
fn os_erros_de_texto_vem_do_movimento_errado() {
    // Cada fórmula errada de `v-regra` é o método certo aplicado à balança errada que o erro monta.
    let casos = balancas_que_equilibram();
    for (texto, f, erro) in REGRA.iter().filter(|(.., e)| e.is_some()) {
        let erro = erro.expect("tem erro");
        for (m, n, p, q, _) in &casos {
            let (num, den) = f(*m, *n, *p, *q);
            let combina = balancas_do_erro(erro, *m, *n, *p, *q).iter().any(|b| {
                let (bn, bd) = b.peso_pelo_metodo();
                num * bd == bn * den
            });
            assert!(
                combina,
                "`{texto}` não vem de `{erro}` em ({m}, {n}, {p}, {q})"
            );
        }
    }
    // A conta certa é o método da aula.
    for (m, n, p, q, _) in &casos {
        let b = Balanca {
            esq: (*m, *p),
            dir: (*n, *q),
        };
        let (num, den) = REGRA[3].1(*m, *n, *p, *q);
        let (mn, md) = b.peso_pelo_metodo();
        assert_eq!(num * md, mn * den);
    }
}

#[test]
fn erros_recalculados() {
    let valida = aula_do_curso(ID);
    confere_erros_da_aula(valida.aula(), &casos(), erros_do_proprio, 5, 25);
}

#[test]
fn contas_da_exposicao() {
    let valida = aula_do_curso(ID);
    let aula = valida.aula();
    let falas = falas_da_exposicao(aula);

    // Âncora: 3 maçãs e 100 gramas = 1 maçã e 500 gramas.
    let a = macas();
    let w = peso(&a);
    // Primeiro jeito: tira 1 maçã e 100 gramas dos dois lados.
    let sem_maca = a.tira_dos_dois(1, 0);
    let sobra = sem_maca.tira_dos_dois(0, 100);
    assert_eq!(sobra.solucoes(), [w]);
    let macas_que_sobram = sobra.esq.0;
    // Segundo jeito: testar.
    let teste = |peso: i64| a.pesa(peso);
    let fecha = 50 * (a.esq.0 - a.dir.0);
    let (e100, d100) = teste(100);
    let (e150, d150) = teste(150);
    assert_eq!((d100 - e100) - (d150 - e150), fecha);
    // Terceiro jeito: comparar as diferenças.
    let macas_a_mais = a.esq.0 - a.dir.0;
    let gramas_a_mais = a.dir.1 - a.esq.1;
    assert_eq!(gramas_a_mais / macas_a_mais, w);
    let (confere_e, confere_d) = teste(w);
    assert_eq!(confere_e, confere_d);
    // A outra quantidade: 2 maçãs à direita.
    let g = so_um(
        (0..=2000)
            .filter(|g| {
                Balanca {
                    esq: a.esq,
                    dir: (2, *g),
                }
                .equilibra(w)
            })
            .collect(),
    );
    // Segundo exemplo: caneta e cadernos.
    let (caneta, caderno): (i64, i64) = so_um(
        (0..=100)
            .flat_map(|c| (0..=100).map(move |k| (c, k)))
            .filter(|(c, k)| c + 2 * k == 29 && c + 3 * k == 40)
            .collect(),
    );

    confere_falas(
        &falas,
        &[
            format!("{} − {} = {}", a.dir.1, a.esq.1, sobra.dir.1),
            format!("{} ÷ {macas_que_sobram} = {w}", sobra.dir.1),
            format!("Com 100 gramas por maçã, dá {e100} contra {d100}"),
            format!("Com 150, dá {e150} contra {d150}"),
            format!("Com {w}, dá {confere_e} contra {confere_d}: equilibrou"),
            format!("Cada 50 gramas a mais na maçã fecha {fecha} gramas da diferença"),
            format!("tem {macas_a_mais} maçãs a mais"),
            format!("tem {gramas_a_mais} gramas a mais"),
            format!("{macas_a_mais} maçãs pesam {gramas_a_mais} gramas"),
            format!("{} × {w} + {} = {confere_e}", a.esq.0, a.esq.1),
            format!("{w} + {} = {confere_d}", a.dir.1),
            format!("{} × {w} + {} − 2 × {w} = {g} gramas", a.esq.0, a.esq.1),
            format!("40 − 29 = {caderno}"),
            format!("29 − 2 × {caderno} = {caneta}"),
        ],
    );

    // Quadro.
    confere_quadro(
        aula,
        "q-ancora-1",
        &format!(
            "{} maçãs + {} gramas = {} maçã + {} gramas",
            a.esq.0, a.esq.1, a.dir.0, a.dir.1
        ),
    );
    confere_quadro(aula, "q-ancora-2", &format!("uma maçã: {w} gramas"));
    confere_quadro(
        aula,
        "q-outro-lado",
        &format!("{} × {w} + {} − 2 × {w} = {g} gramas", a.esq.0, a.esq.1),
    );
    confere_quadro(
        aula,
        "q-exemplo-2",
        &format!("40 − 29 = {caderno}; caneta {caneta}"),
    );
    confere_quadro(
        aula,
        "q-tirar",
        &format!("2 maçãs = {} gramas", sobra.dir.1),
    );
    confere_quadro(
        aula,
        "q-testar",
        &format!("100: {e100} e {d100}; 150: {e150} e {d150}; {w}: {confere_e} e {confere_d}"),
    );
    confere_quadro(
        aula,
        "q-diferenca",
        &format!(
            "{macas_a_mais} maçãs a mais = {gramas_a_mais} gramas a mais → {gramas_a_mais} ÷ {macas_a_mais} = {w}"
        ),
    );
    confere_quadro(
        aula,
        "q-conferir",
        &format!(
            "{} × {w} + {} = {confere_e} e {w} + {} = {confere_d}",
            a.esq.0, a.esq.1, a.dir.1
        ),
    );
    // Variações: a troca do abacaxi e a balança impossível.
    let troca = Balanca {
        esq: (4 + 2, 0),
        dir: (0, 900),
    };
    confere_quadro(
        aula,
        "q-var-troca",
        &format!("{} laranjas = 900 gramas", troca.esq.0),
    );
    let impossivel = sem_solucao();
    assert!(impossivel.solucoes().is_empty());
    confere_quadro(
        aula,
        "q-var-impossivel",
        &format!(
            "{} bolas + {} = {} bolas + {}: impossível",
            impossivel.esq.0, impossivel.esq.1, impossivel.dir.0, impossivel.dir.1
        ),
    );
    confere_quadro(aula, "q-sint-1", "tire o que é igual dos dois lados");
    confere_quadro(
        aula,
        "q-sint-2",
        "diferença de objetos = diferença de gramas",
    );
}

#[test]
fn sequencia_de_variacao() {
    let valida = aula_do_curso(ID);
    let esperado: [(&str, &[C], M, F); 6] = [
        (
            "v-potes",
            &[C::Padrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-troca",
            &[C::NaoPadrao],
            M::Separacao,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-sem-solucao",
            &[C::Impossibilidade],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-quantas-cabem",
            &[C::CasoLimite],
            M::Contraste,
            F::UmProblemaMuitasVariacoes,
        ),
        (
            "v-qual-peso",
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
            ("p-fichas", "ref-canguru-2023-e-q2"),
            ("p-kits", "ref-obmep-2025-n1-q3"),
            ("p-morangos", "ref-canguru-2022-e-q22"),
        ],
        5,
    );
}
