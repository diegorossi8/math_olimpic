//! O formato oficial de cada prova-alvo, numa tabela só ([`FORMATOS_OFICIAIS`]): número de questões, tempo, valor
//! de cada questão e regra da nota. O validador do banco e (nas ondas seguintes) as telas e a correção leem daqui.

use serde::{Deserialize, Serialize};

/// O estilo de uma questão: a prova (e a fase) cujo formato ela imita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Estilo {
    ObmepF1,
    ObmepF2,
    Canguru,
    Obm,
    Opm,
}

impl Estilo {
    /// Todos os estilos, na ordem de [`FORMATOS_OFICIAIS`].
    pub const TODOS: [Estilo; 5] = [
        Estilo::ObmepF1,
        Estilo::ObmepF2,
        Estilo::Canguru,
        Estilo::Obm,
        Estilo::Opm,
    ];

    /// O código do JSON (kebab-case).
    pub fn codigo(self) -> &'static str {
        match self {
            Estilo::ObmepF1 => "obmep-f1",
            Estilo::ObmepF2 => "obmep-f2",
            Estilo::Canguru => "canguru",
            Estilo::Obm => "obm",
            Estilo::Opm => "opm",
        }
    }

    /// O formato oficial da prova deste estilo.
    pub fn formato(self) -> &'static FormatoOficial {
        &FORMATOS_OFICIAIS[self as usize]
    }
}

/// Como as questões de uma prova são respondidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoQuestao {
    /// Múltipla escolha, de A a E, uma certa.
    Objetiva,
    /// Itens com resposta e justificativa, corrigidos por critérios com pontos.
    Discursiva,
}

impl TipoQuestao {
    /// O nome do tipo, para as mensagens.
    pub fn nome(self) -> &'static str {
        match self {
            TipoQuestao::Objetiva => "objetiva",
            TipoQuestao::Discursiva => "discursiva",
        }
    }
}

/// O valor (em pontos) de cada questão de uma prova.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Valores {
    /// Toda questão vale o mesmo.
    Fixo(u32),
    /// Faixas em ordem: `(valor, quantas questões)`.
    PorFaixa(&'static [(u32, usize)]),
    /// Valores que não decrescem ao longo da prova, entre `min` e `max`.
    Crescente { min: u32, max: u32 },
}

impl Valores {
    /// Uma questão solta pode valer `valor` neste formato?
    pub fn aceita(&self, valor: u32) -> bool {
        match *self {
            Valores::Fixo(v) => valor == v,
            Valores::PorFaixa(faixas) => faixas.iter().any(|&(v, _)| v == valor),
            Valores::Crescente { min, max } => (min..=max).contains(&valor),
        }
    }

    /// A sequência oficial de valores de um simulado de `n` questões, na ordem das questões: `Fixo` repete o valor
    /// `n` vezes e `PorFaixa` percorre as faixas (`None` se `n` não é o total das faixas). `None` em `Crescente`,
    /// que não tem uma sequência única.
    pub fn do_simulado(&self, n: usize) -> Option<Vec<u32>> {
        match *self {
            Valores::Fixo(v) => Some(vec![v; n]),
            Valores::PorFaixa(faixas) => {
                (n == Self::total_das_faixas(faixas)).then(|| Self::expandir_faixas(faixas))
            }
            Valores::Crescente { .. } => None,
        }
    }

    fn total_das_faixas(faixas: &[(u32, usize)]) -> usize {
        faixas.iter().map(|&(_, k)| k).sum()
    }

    fn expandir_faixas(faixas: &[(u32, usize)]) -> Vec<u32> {
        faixas
            .iter()
            .flat_map(|&(v, k)| std::iter::repeat_n(v, k))
            .collect()
    }

    /// A sequência de valores de uma prova inteira, na ordem das questões, é a oficial? O erro traz o índice (de 0)
    /// da primeira questão fora do padrão e o motivo.
    pub fn conferir_simulado(&self, valores: &[u32]) -> Result<(), (usize, String)> {
        match *self {
            Valores::Fixo(v) => match valores.iter().position(|&x| x != v) {
                Some(i) => Err((
                    i,
                    format!("a questão vale {} e todas valem {v}", valores[i]),
                )),
                None => Ok(()),
            },
            Valores::PorFaixa(faixas) => {
                let esperados = Self::expandir_faixas(faixas);
                for (i, &esperado) in esperados.iter().enumerate() {
                    match valores.get(i) {
                        Some(&x) if x == esperado => {}
                        Some(&x) => {
                            return Err((
                                i,
                                format!("a questão vale {x}; nesta posição o valor é {esperado}"),
                            ));
                        }
                        None => return Err((i, format!("falta a questão {}", i + 1))),
                    }
                }
                let total = esperados.len();
                match valores.get(total) {
                    Some(_) => Err((total, format!("sobra a questão {}", total + 1))),
                    None => Ok(()),
                }
            }
            Valores::Crescente { min, max } => {
                for (i, &x) in valores.iter().enumerate() {
                    if !(min..=max).contains(&x) {
                        return Err((i, format!("a questão vale {x}; a faixa é de {min} a {max}")));
                    }
                    if i > 0 && x < valores[i - 1] {
                        return Err((
                            i,
                            format!(
                                "a questão vale {x}, menos que a anterior ({}); os valores não decrescem",
                                valores[i - 1]
                            ),
                        ));
                    }
                }
                Ok(())
            }
        }
    }
}

/// Como a nota da prova sai dos pontos de cada questão. Só dado: o cálculo é da feature da prova objetiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegraDaNota {
    /// Soma dos pontos.
    Soma,
    /// Questão errada perde `desconto_pct` % do valor; em branco vale 0; soma-se `bonus` ao total.
    ComDesconto { desconto_pct: u32, bonus: u32 },
    /// Só as `N` maiores notas entram na soma (parciais inclusive).
    MelhoresN(usize),
}

/// O formato oficial de uma prova-alvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatoOficial {
    pub estilo: Estilo,
    /// O nome da prova em [`PROVAS_ALVO`](crate::identidade::PROVAS_ALVO).
    pub prova: &'static str,
    /// A fase da prova (`None` se a prova tem fase única).
    pub fase: Option<u8>,
    pub rotulo: &'static str,
    pub tipo: TipoQuestao,
    /// Quantas questões a prova tem.
    pub questoes: usize,
    pub minutos: u32,
    pub valores: Valores,
    pub nota: RegraDaNota,
    /// A prova permite calculadora?
    pub calculadora: bool,
    /// De onde vêm os números (regulamento ou capas das provas).
    pub fonte: &'static str,
}

/// Uma duração em minutos como se lê na capa da prova: `"38 min"`, `"2h30"`, `"3h"`, `"1h40"`.
pub fn rotulo_de_minutos(minutos: u32) -> String {
    let (h, m) = (minutos / 60, minutos % 60);
    match (h, m) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h{m:02}"),
    }
}

impl FormatoOficial {
    /// A duração como se lê na capa da prova: `"2h30"`, `"3h"`, `"1h40"`.
    pub fn duracao_rotulo(&self) -> String {
        rotulo_de_minutos(self.minutos)
    }
}

/// Os formatos oficiais, na ordem de [`Estilo::TODOS`] (pesquisados em 2026-12-07). Mudar um número de uma edição
/// futura é mexer aqui.
pub const FORMATOS_OFICIAIS: [FormatoOficial; 5] = [
    FormatoOficial {
        estilo: Estilo::ObmepF1,
        prova: "OBMEP",
        fase: Some(1),
        rotulo: "OBMEP Nível 1 — 1ª fase",
        tipo: TipoQuestao::Objetiva,
        questoes: 20,
        minutos: 150,
        valores: Valores::Fixo(1),
        nota: RegraDaNota::Soma,
        calculadora: false,
        fonte: "Regulamento da 21ª OBMEP 2026, itens 4.1.1 e 4.2.2 (obmep.org.br/regulamento.htm); capa das provas N1 \
                de 2009, 2012, 2019, 2022, 2024 e 2025: duração de 2 horas e 30 minutos",
    },
    FormatoOficial {
        estilo: Estilo::ObmepF2,
        prova: "OBMEP",
        fase: Some(2),
        rotulo: "OBMEP Nível 1 — 2ª fase",
        tipo: TipoQuestao::Discursiva,
        questoes: 6,
        minutos: 180,
        valores: Valores::Fixo(20),
        nota: RegraDaNota::Soma,
        calculadora: false,
        // Suposição: o regulamento diz "até 20 pontos" por questão; o simulado usa 20 em cada uma.
        fonte: "Regulamento 2026, itens 5.1.1 e 5.2.7; capa da prova N1 da 2ª fase de 2022. Suposição: cada questão \
                vale 20 (o regulamento diz \"até 20\")",
    },
    FormatoOficial {
        estilo: Estilo::Canguru,
        prova: "Canguru de Matemática Brasil",
        fase: None,
        rotulo: "Canguru — Nível E",
        tipo: TipoQuestao::Objetiva,
        questoes: 24,
        minutos: 100,
        valores: Valores::PorFaixa(&[(3, 8), (4, 8), (5, 8)]),
        nota: RegraDaNota::ComDesconto {
            desconto_pct: 25,
            bonus: 24,
        },
        calculadora: false,
        // Suposição: "rasurada ou dupla" não existe no app (só se marca uma alternativa): só a errada perde pontos.
        fonte: "Regulamento do Canguru, itens 6.3, 6.4, 6.8 e 6.9 (cangurudematematicabrasil.com.br); faixas 8/8/8 \
                conferidas nos PDFs das provas de 2021 a 2026",
    },
    FormatoOficial {
        estilo: Estilo::Obm,
        prova: "OBM",
        fase: None,
        rotulo: "OBM — Nível 1",
        tipo: TipoQuestao::Discursiva,
        questoes: 5,
        minutos: 270,
        valores: Valores::Fixo(50),
        nota: RegraDaNota::Soma,
        calculadora: false,
        fonte: "Regulamento da 48ª OBM, itens 6.1.1 e 9.1.1 (obm.org.br, Regulamento_48_OBM.pdf)",
    },
    FormatoOficial {
        estilo: Estilo::Opm,
        prova: "OPM",
        fase: None,
        rotulo: "OPM — 6º e 7º anos",
        tipo: TipoQuestao::Discursiva,
        questoes: 7,
        minutos: 270,
        valores: Valores::Crescente { min: 2, max: 6 },
        nota: RegraDaNota::MelhoresN(5),
        calculadora: true,
        // Suposição: o regulamento não foi lido; a faixa "2 a 6, não decrescente" é a observada nas capas, não uma
        // regra publicada.
        fonte: "Capa das provas de 2020, 2021, 2022 e 2024 (opm.mat.br/static/archive/opm_AAAA_1.pdf): valores \
                2,3,3,3,3,4,4 / 2,2,3,3,3,4,5 / 2,3,3,3,3,4,5 / 2,2,3,3,4,4,6; o aluno resolve 5 das 7; calculadora \
                sem internet permitida. Suposição: a faixa \"2 a 6, não decrescente\" é observada, não publicada",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identidade::{PROVAS_ALVO, prova_alvo};

    #[test]
    fn formatos_oficiais_tem_os_numeros_das_fontes() {
        let tabela: Vec<_> = FORMATOS_OFICIAIS
            .iter()
            .map(|f| (f.estilo, f.questoes, f.minutos, f.tipo))
            .collect();
        assert_eq!(
            tabela,
            [
                (Estilo::ObmepF1, 20, 150, TipoQuestao::Objetiva),
                (Estilo::ObmepF2, 6, 180, TipoQuestao::Discursiva),
                (Estilo::Canguru, 24, 100, TipoQuestao::Objetiva),
                (Estilo::Obm, 5, 270, TipoQuestao::Discursiva),
                (Estilo::Opm, 7, 270, TipoQuestao::Discursiva),
            ]
        );
        assert_eq!(Estilo::ObmepF1.formato().valores, Valores::Fixo(1));
        assert_eq!(Estilo::ObmepF2.formato().valores, Valores::Fixo(20));
        assert_eq!(Estilo::Obm.formato().valores, Valores::Fixo(50));
        assert_eq!(
            Estilo::Opm.formato().valores,
            Valores::Crescente { min: 2, max: 6 }
        );
        assert_eq!(
            Estilo::Canguru.formato().nota,
            RegraDaNota::ComDesconto {
                desconto_pct: 25,
                bonus: 24
            }
        );
        assert_eq!(Estilo::Opm.formato().nota, RegraDaNota::MelhoresN(5));
        for e in [Estilo::ObmepF1, Estilo::ObmepF2, Estilo::Obm] {
            assert_eq!(e.formato().nota, RegraDaNota::Soma);
        }
        let com_calculadora: Vec<_> = FORMATOS_OFICIAIS
            .iter()
            .filter(|f| f.calculadora)
            .map(|f| f.estilo)
            .collect();
        assert_eq!(com_calculadora, [Estilo::Opm]);
    }

    #[test]
    fn tabela_na_ordem_dos_estilos_e_codigos_unicos() {
        for (i, e) in Estilo::TODOS.iter().enumerate() {
            assert_eq!(FORMATOS_OFICIAIS[i].estilo, *e);
            assert_eq!(e.formato().estilo, *e);
            let json = serde_json::to_string(e).unwrap();
            assert_eq!(json, format!("\"{}\"", e.codigo()));
            assert!(!e.formato().fonte.is_empty() && !e.formato().rotulo.is_empty());
        }
    }

    #[test]
    fn cada_prova_e_fase_tem_um_estilo() {
        for p in PROVAS_ALVO {
            let fases: Vec<Option<u8>> = if p.fases.is_empty() {
                vec![None]
            } else {
                p.fases.iter().map(|&f| Some(f)).collect()
            };
            for fase in fases {
                let n = FORMATOS_OFICIAIS
                    .iter()
                    .filter(|f| f.prova == p.nome && f.fase == fase)
                    .count();
                assert_eq!(n, 1, "{} fase {fase:?}", p.nome);
            }
        }
        for f in &FORMATOS_OFICIAIS {
            let alvo = prova_alvo(f.prova).unwrap_or_else(|| panic!("prova {} sumiu", f.prova));
            match f.fase {
                Some(n) => assert!(alvo.fases.contains(&n), "{}", f.rotulo),
                None => assert!(alvo.fases.is_empty(), "{}", f.rotulo),
            }
        }
    }

    #[test]
    fn faixas_do_canguru_somam_24() {
        let Valores::PorFaixa(faixas) = Estilo::Canguru.formato().valores else {
            panic!("o Canguru tem faixas");
        };
        assert_eq!(
            faixas.iter().map(|&(_, n)| n).sum::<usize>(),
            Estilo::Canguru.formato().questoes
        );
    }

    #[test]
    fn valores_aceita_e_confere_simulado() {
        let formato = Estilo::Canguru.formato();
        let (canguru, n) = (formato.valores, formato.questoes);
        let mut ok = canguru.do_simulado(n).unwrap();
        assert_eq!(canguru.do_simulado(n - 1), None);
        assert_eq!(canguru.do_simulado(n + 1), None);
        assert_eq!(ok.iter().sum::<u32>(), 8 * (3 + 4 + 5));
        assert_eq!(Valores::Fixo(20).do_simulado(6), Some(vec![20; 6]));
        assert_eq!(Estilo::Opm.formato().valores.do_simulado(7), None);
        assert_eq!(canguru.conferir_simulado(&ok), Ok(()));
        assert!(canguru.aceita(4) && !canguru.aceita(2));
        ok.swap(7, 8);
        assert_eq!(canguru.conferir_simulado(&ok).unwrap_err().0, 7);
        assert_eq!(canguru.conferir_simulado(&ok[..n - 1]).unwrap_err().0, 7);
        assert_eq!(canguru.conferir_simulado(&[3; 8]).unwrap_err().0, 8);

        let opm = Estilo::Opm.formato().valores;
        assert_eq!(opm.conferir_simulado(&[2, 3, 3, 3, 3, 4, 4]), Ok(()));
        assert_eq!(opm.conferir_simulado(&[2, 2, 3, 3, 4, 4, 6]), Ok(()));
        assert_eq!(
            opm.conferir_simulado(&[2, 4, 3, 3, 3, 4, 4]).unwrap_err().0,
            2
        );
        assert_eq!(
            opm.conferir_simulado(&[2, 3, 3, 3, 3, 4, 7]).unwrap_err().0,
            6
        );
        assert!(opm.aceita(2) && opm.aceita(6) && !opm.aceita(7) && !opm.aceita(1));

        let f2 = Estilo::ObmepF2.formato().valores;
        assert!(f2.aceita(20) && !f2.aceita(19));
        assert_eq!(f2.conferir_simulado(&[20; 6]), Ok(()));
        assert_eq!(
            f2.conferir_simulado(&[20, 20, 19, 20, 20, 20])
                .unwrap_err()
                .0,
            2
        );
    }

    #[test]
    fn rotulo_de_minutos_curto_e_longo() {
        assert_eq!(rotulo_de_minutos(38), "38 min");
        assert_eq!(rotulo_de_minutos(75), "1h15");
        assert_eq!(rotulo_de_minutos(180), "3h");
        assert_eq!(rotulo_de_minutos(155), "2h35");
        assert_eq!(rotulo_de_minutos(125), "2h05");
    }

    #[test]
    fn duracao_rotulo() {
        let rotulos: Vec<_> = FORMATOS_OFICIAIS
            .iter()
            .map(|f| f.duracao_rotulo())
            .collect();
        assert_eq!(rotulos, ["2h30", "3h", "1h40", "4h30", "4h30"]);
        let mut f = FORMATOS_OFICIAIS[0];
        f.minutos = 45;
        assert_eq!(f.duracao_rotulo(), "45 min");
    }
}
