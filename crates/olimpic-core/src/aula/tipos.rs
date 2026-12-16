//! Tipos do JSON de uma aula. A descrição do formato para quem escreve aulas está em [`crate::aula`].

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::numero::Numero;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aula {
    pub versao_formato: u32,
    pub id: String,
    pub titulo: String,
    pub topico: String,
    pub plano: Plano,
    pub referencias: Vec<Referencia>,
    pub erros_previstos: Vec<ErroPrevisto>,
    pub quadro: Quadro,
    pub etapas: Vec<Etapa>,
}

/// O plano da aula: ponto central, ponto difícil, ponto-chave e pré-requisito (metodologia 2.4 e 6.3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plano {
    pub ponto_central: String,
    pub ponto_dificil: String,
    pub ponto_chave: String,
    pub pre_requisito: String,
}

/// A questão de prova que inspirou a aula (só a estrutura; nunca o enunciado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Referencia {
    pub id: String,
    pub prova: String,
    pub nivel: String,
    pub ano: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fase: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub questao: Option<u16>,
    pub observacao: String,
}

/// Tipos de erro do caderno de erros (metodologia 6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoErro {
    Leitura,
    Conceito,
    Estrategia,
    Execucao,
    Verificacao,
}

impl TipoErro {
    /// Todos os tipos, na ordem da metodologia 6.2.
    pub const TODOS: [TipoErro; 5] = [
        TipoErro::Leitura,
        TipoErro::Conceito,
        TipoErro::Estrategia,
        TipoErro::Execucao,
        TipoErro::Verificacao,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            TipoErro::Leitura => "Leitura do enunciado",
            TipoErro::Conceito => "Conceito",
            TipoErro::Estrategia => "Estratégia",
            TipoErro::Execucao => "Execução",
            TipoErro::Verificacao => "Verificação",
        }
    }
}

/// Um erro que a aula antecipa (metodologia 2.4): o que é, de onde vem e como o professor reage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErroPrevisto {
    pub id: String,
    pub tipo: TipoErro,
    pub descricao: String,
    pub origem: String,
    pub reacao: String,
}

/// O quadro planejado de antemão (metodologia 6.3): regiões com entradas, na ordem em que aparecem no quadro final.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quadro {
    pub regioes: Vec<Regiao>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regiao {
    pub id: String,
    pub titulo: String,
    pub entradas: Vec<EntradaQuadro>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntradaQuadro {
    pub id: String,
    pub texto: String,
}

/// As seis etapas da aula (metodologia 4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoEtapa {
    Revisao,
    Ancora,
    Exploracao,
    Variacao,
    Sintese,
    PraticaIndividual,
}

/// As etapas de toda aula, nesta ordem.
pub const ORDEM_ETAPAS: [TipoEtapa; 6] = [
    TipoEtapa::Revisao,
    TipoEtapa::Ancora,
    TipoEtapa::Exploracao,
    TipoEtapa::Variacao,
    TipoEtapa::Sintese,
    TipoEtapa::PraticaIndividual,
];

impl TipoEtapa {
    /// Nome mostrado ao aluno.
    pub fn nome(self) -> &'static str {
        match self {
            TipoEtapa::Revisao => "Revisão",
            TipoEtapa::Ancora => "Problema-âncora",
            TipoEtapa::Exploracao => "Exploração guiada",
            TipoEtapa::Variacao => "Prática com variação",
            TipoEtapa::Sintese => "Síntese",
            TipoEtapa::PraticaIndividual => "Prática individual",
        }
    }

    /// Faixa de minutos da etapa na aula de 40 a 45 minutos (metodologia 4.2): revisão 3 a 5, âncora 3 a 5, exploração
    /// 10 a 12, variação 10 a 12, síntese 2 a 3 e prática individual 5 a 8.
    pub fn minutos_da_metodologia(self) -> RangeInclusive<u8> {
        match self {
            TipoEtapa::Revisao | TipoEtapa::Ancora => 3..=5,
            TipoEtapa::Exploracao | TipoEtapa::Variacao => 10..=12,
            TipoEtapa::Sintese => 2..=3,
            TipoEtapa::PraticaIndividual => 5..=8,
        }
    }

    /// Usos de pergunta que a etapa aceita.
    pub fn usos_permitidos(self) -> &'static [UsoPergunta] {
        match self {
            TipoEtapa::Revisao | TipoEtapa::Exploracao | TipoEtapa::Sintese => {
                &[UsoPergunta::Verificacao]
            }
            TipoEtapa::Ancora => &[UsoPergunta::Ancora, UsoPergunta::Verificacao],
            TipoEtapa::Variacao => &[UsoPergunta::Variacao, UsoPergunta::Verificacao],
            TipoEtapa::PraticaIndividual => &[UsoPergunta::Saida, UsoPergunta::Pratica],
        }
    }

    /// A etapa precisa escrever no quadro: o problema-âncora, a formalização e a síntese vão para a lousa
    /// (metodologia 4.2, *bǎnshū*).
    pub fn exige_escrita(self) -> bool {
        matches!(
            self,
            TipoEtapa::Ancora | TipoEtapa::Exploracao | TipoEtapa::Sintese
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Etapa {
    pub etapa: TipoEtapa,
    pub minutos: u8,
    pub passos: Vec<Passo>,
}

/// Um passo da aula, na ordem em que o motor o percorre.
// Uma aula tem algumas dezenas de passos: o tamanho da variante `Pergunta` não pesa, e o motor a usa sem `Box`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Passo {
    /// Fala do professor (legenda e voz).
    Fala(String),
    /// Revela, no quadro, a entrada com este id.
    Escrever(String),
    /// Espera, em segundos.
    Pausa(u16),
    /// Para até o aluno responder.
    Pergunta(Pergunta),
    /// Apaga a entrada; só aceito no fim da aula.
    Apagar(String),
}

/// Para que serve uma pergunta na aula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsoPergunta {
    Verificacao,
    Ancora,
    Variacao,
    Saida,
    Pratica,
}

/// Nome serde (snake_case) de um enum sem dados: a fonte única é o próprio `Serialize`, sem lista paralela.
fn nome_serde<T: Serialize>(valor: &T) -> String {
    serde_json::to_value(valor)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl UsoPergunta {
    /// Todos os usos, na ordem da aula.
    pub const TODOS: [UsoPergunta; 5] = [
        UsoPergunta::Verificacao,
        UsoPergunta::Ancora,
        UsoPergunta::Variacao,
        UsoPergunta::Saida,
        UsoPergunta::Pratica,
    ];

    /// Nome mostrado ao aluno.
    pub fn nome(self) -> &'static str {
        match self {
            UsoPergunta::Verificacao => "Verificação",
            UsoPergunta::Ancora => "Problema-âncora",
            UsoPergunta::Variacao => "Variação",
            UsoPergunta::Saida => "Item de saída",
            UsoPergunta::Pratica => "Prática",
        }
    }

    /// O nome do uso no JSON (`"verificacao"`, `"ancora"`, ...), para as mensagens.
    pub fn codigo(self) -> String {
        nome_serde(&self)
    }
}

/// Os três níveis da tarefa individual (metodologia 6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NivelPratica {
    Base,
    Variacao,
    Extensao,
}

impl NivelPratica {
    /// Os três níveis, na ordem da metodologia 6.3.
    pub const TODOS: [NivelPratica; 3] = [
        NivelPratica::Base,
        NivelPratica::Variacao,
        NivelPratica::Extensao,
    ];

    /// O nome do nível no JSON (`"base"`, `"variacao"`, `"extensao"`), para as mensagens.
    pub fn codigo(self) -> String {
        nome_serde(&self)
    }

    /// Nome mostrado ao aluno.
    pub fn nome(self) -> &'static str {
        match self {
            NivelPratica::Base => "base",
            NivelPratica::Variacao => "variação",
            NivelPratica::Extensao => "extensão",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pergunta {
    pub id: String,
    pub uso: UsoPergunta,
    pub enunciado: String,
    pub resposta: Resposta,
    pub explicacao: String,
    /// Obrigatória nos usos `ancora` e `pratica`: a questão de prova que inspirou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referencia: Option<String>,
    /// Obrigatória se, e só se, `uso` é `variacao`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variacao: Option<Variacao>,
    /// Obrigatório se, e só se, `uso` é `pratica`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nivel: Option<NivelPratica>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resposta {
    MultiplaEscolha(MultiplaEscolha),
    Numerica(RespostaNumerica),
}

/// Letra de uma alternativa; a de índice `i` é a letra `i`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Letra {
    A,
    B,
    C,
    D,
    E,
}

impl Letra {
    /// As cinco letras, em ordem.
    pub const TODAS: [Letra; 5] = [Letra::A, Letra::B, Letra::C, Letra::D, Letra::E];

    pub fn indice(self) -> usize {
        self as usize
    }

    /// A letra de índice `i` (0 é A); `None` depois de E.
    pub fn de_indice(i: usize) -> Option<Letra> {
        Self::TODAS.get(i).copied()
    }

    /// A letra como o aluno a lê: "A" a "E".
    pub fn nome(self) -> &'static str {
        ["A", "B", "C", "D", "E"][self.indice()]
    }

    /// A tecla do teclado que escolhe a letra, como a egui a nomeia (`Key::symbol_or_name`): "1" a "5".
    pub fn tecla(self) -> &'static str {
        ["1", "2", "3", "4", "5"][self.indice()]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MultiplaEscolha {
    pub alternativas: Vec<Alternativa>,
    pub correta: Letra,
}

impl MultiplaEscolha {
    /// O id do erro previsto que a alternativa `letra` revela, se houver.
    pub fn erro_de(&self, letra: Letra) -> Option<&str> {
        self.alternativas.get(letra.indice())?.erro.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alternativa {
    pub texto: String,
    /// Id do erro previsto que esta alternativa errada revela.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RespostaNumerica {
    pub valor: Numero,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerancia: Option<Numero>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unidade: Option<String>,
    /// Respostas erradas previstas e o erro que cada uma revela.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub erros: Vec<RespostaErrada>,
}

impl RespostaNumerica {
    /// `|n − valor| ≤ tolerância` (sem tolerância, igualdade exata). `"4,5"`, `"9/2"` e `"45/10"` são a mesma resposta.
    pub fn aceita(&self, n: &Numero) -> bool {
        self.bate(&self.valor, n)
    }

    /// `n` bate com `alvo` pela regra de [`RespostaNumerica::aceita`]: dentro da tolerância, ou igual se não há.
    pub fn bate(&self, alvo: &Numero, n: &Numero) -> bool {
        match &self.tolerancia {
            Some(t) => alvo.perto_de(n, t),
            None => alvo == n,
        }
    }

    /// O id do erro previsto da primeira [`RespostaErrada`] que bate com `n` (mesma regra de `aceita`).
    pub fn erro_de(&self, n: &Numero) -> Option<&str> {
        self.erros
            .iter()
            .find(|e| self.bate(&e.valor, n))
            .map(|e| e.erro.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RespostaErrada {
    pub valor: Numero,
    /// Id do erro previsto que esta resposta revela.
    pub erro: String,
}

/// A função de um item na sequência de variação (metodologia 2.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variacao {
    pub funcao: String,
    pub muda: String,
    pub permanece: String,
    pub categorias: Vec<CategoriaVariacao>,
    pub padrao: PadraoMarton,
    pub formato: FormatoVariacao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CategoriaVariacao {
    Padrao,
    NaoPadrao,
    Contraexemplo,
    Impossibilidade,
    CasoLimite,
    Inversao,
    MudancaDeContexto,
    Generalizacao,
}

/// Os quatro padrões de Marton: contraste, separação, generalização e fusão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadraoMarton {
    Contraste,
    Separacao,
    Generalizacao,
    Fusao,
}

/// 一题多变, 一题多解 e 多题一解.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatoVariacao {
    UmProblemaMuitasVariacoes,
    UmProblemaMuitasSolucoes,
    MuitosProblemasUmaSolucao,
}

/// O erro previsto com este `id` numa lista de erros (de uma aula ou de uma questão do banco).
pub fn erro_por_id<'a>(erros: &'a [ErroPrevisto], id: &str) -> Option<&'a ErroPrevisto> {
    erros.iter().find(|e| e.id == id)
}

impl Aula {
    /// Percurso único dos passos: (índice da etapa, índice do passo, passo). Usado pelo validador e pelo motor.
    pub fn passos(&self) -> impl Iterator<Item = (usize, usize, &Passo)> {
        self.etapas
            .iter()
            .enumerate()
            .flat_map(|(i, e)| e.passos.iter().enumerate().map(move |(j, p)| (i, j, p)))
    }

    /// O erro previsto com este id.
    pub fn erro_previsto(&self, id: &str) -> Option<&ErroPrevisto> {
        erro_por_id(&self.erros_previstos, id)
    }

    /// As perguntas, na ordem da aula, com os índices (etapa, passo).
    pub fn perguntas(&self) -> impl Iterator<Item = (usize, usize, &Pergunta)> {
        self.passos().filter_map(|(i, j, p)| match p {
            Passo::Pergunta(q) => Some((i, j, q)),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aula_de_teste() -> Aula {
        let fala = |t: &str| Passo::Fala(t.to_string());
        Aula {
            versao_formato: 1,
            id: "x".into(),
            titulo: "t".into(),
            topico: "t".into(),
            plano: Plano {
                ponto_central: "a".into(),
                ponto_dificil: "a".into(),
                ponto_chave: "a".into(),
                pre_requisito: "a".into(),
            },
            referencias: vec![],
            erros_previstos: vec![],
            quadro: Quadro { regioes: vec![] },
            etapas: vec![
                Etapa {
                    etapa: TipoEtapa::Revisao,
                    minutos: 1,
                    passos: vec![fala("a"), fala("b")],
                },
                Etapa {
                    etapa: TipoEtapa::Ancora,
                    minutos: 1,
                    passos: vec![fala("c")],
                },
            ],
        }
    }

    #[test]
    fn ordem_das_etapas() {
        let nomes: Vec<_> = ORDEM_ETAPAS.iter().map(|e| e.nome()).collect();
        assert_eq!(
            nomes,
            [
                "Revisão",
                "Problema-âncora",
                "Exploração guiada",
                "Prática com variação",
                "Síntese",
                "Prática individual"
            ]
        );
        use TipoEtapa as E;
        assert_eq!(
            ORDEM_ETAPAS,
            [
                E::Revisao,
                E::Ancora,
                E::Exploracao,
                E::Variacao,
                E::Sintese,
                E::PraticaIndividual
            ]
        );
        assert_eq!(TipoErro::Execucao.nome(), "Execução");
        assert_eq!(TipoErro::Leitura.nome(), "Leitura do enunciado");
    }

    #[test]
    fn usos_por_etapa() {
        use TipoEtapa as E;
        use UsoPergunta as U;
        assert_eq!(E::Revisao.usos_permitidos(), [U::Verificacao]);
        assert_eq!(E::Exploracao.usos_permitidos(), [U::Verificacao]);
        assert_eq!(E::Sintese.usos_permitidos(), [U::Verificacao]);
        assert_eq!(E::Ancora.usos_permitidos(), [U::Ancora, U::Verificacao]);
        assert_eq!(E::Variacao.usos_permitidos(), [U::Variacao, U::Verificacao]);
        assert_eq!(
            E::PraticaIndividual.usos_permitidos(),
            [U::Saida, U::Pratica]
        );
        let exigem: Vec<_> = ORDEM_ETAPAS.iter().filter(|e| e.exige_escrita()).collect();
        assert_eq!(exigem, [&E::Ancora, &E::Exploracao, &E::Sintese]);
    }

    #[test]
    fn minutos_da_metodologia_somam_entre_33_e_45() {
        let minimos: u32 = ORDEM_ETAPAS
            .iter()
            .map(|e| u32::from(*e.minutos_da_metodologia().start()))
            .sum();
        let maximos: u32 = ORDEM_ETAPAS
            .iter()
            .map(|e| u32::from(*e.minutos_da_metodologia().end()))
            .sum();
        assert_eq!(minimos, 33);
        assert_eq!(maximos, 45);
        assert_eq!(maximos, crate::aula::AULA_MINUTOS_MAX);
    }

    #[test]
    fn passos_percorre_em_ordem() {
        let aula = aula_de_teste();
        let indices: Vec<_> = aula.passos().map(|(i, j, _)| (i, j)).collect();
        assert_eq!(indices, [(0, 0), (0, 1), (1, 0)]);
        assert_eq!(aula.perguntas().count(), 0);
    }

    #[test]
    fn letras_e_nomes() {
        let letras: Vec<Letra> = (0..5).filter_map(Letra::de_indice).collect();
        assert_eq!(letras, Letra::TODAS);
        assert_eq!(Letra::de_indice(5), None);
        let nomes: Vec<&str> = Letra::TODAS.iter().map(|l| l.nome()).collect();
        assert_eq!(nomes, ["A", "B", "C", "D", "E"]);
        let teclas: Vec<&str> = Letra::TODAS.iter().map(|l| l.tecla()).collect();
        assert_eq!(teclas, ["1", "2", "3", "4", "5"]);
        let usos: Vec<&str> = UsoPergunta::TODOS.iter().map(|u| u.nome()).collect();
        assert_eq!(
            usos,
            [
                "Verificação",
                "Problema-âncora",
                "Variação",
                "Item de saída",
                "Prática"
            ]
        );
        let niveis: Vec<&str> = NivelPratica::TODOS.iter().map(|n| n.nome()).collect();
        assert_eq!(niveis, ["base", "variação", "extensão"]);
    }

    fn numerica(tolerancia: Option<&str>) -> RespostaNumerica {
        let n = |s: &str| Numero::ler(s).unwrap();
        RespostaNumerica {
            valor: n("12"),
            tolerancia: tolerancia.map(n),
            unidade: None,
            erros: vec![RespostaErrada {
                valor: n("10"),
                erro: "e-x".into(),
            }],
        }
    }

    #[test]
    fn erro_de_usa_a_regra_de_aceita() {
        let n = |s: &str| Numero::ler(s).unwrap();
        let com = numerica(Some("0,05"));
        assert_eq!(com.erro_de(&n("10")), Some("e-x"));
        assert_eq!(com.erro_de(&n("10,04")), Some("e-x"));
        assert_eq!(com.erro_de(&n("10,1")), None);
        assert!(com.aceita(&n("12,05")) && !com.aceita(&n("12,1")));
        let sem = numerica(None);
        assert_eq!(sem.erro_de(&n("10")), Some("e-x"));
        assert_eq!(sem.erro_de(&n("10,04")), None);
        assert!(sem.aceita(&n("24/2")) && !sem.aceita(&n("11")));
    }

    #[test]
    fn erro_de_alternativa_e_erro_previsto() {
        let mc = MultiplaEscolha {
            alternativas: vec![
                Alternativa {
                    texto: "a".into(),
                    erro: Some("e-1".into()),
                },
                Alternativa {
                    texto: "b".into(),
                    erro: None,
                },
            ],
            correta: Letra::B,
        };
        assert_eq!(mc.erro_de(Letra::A), Some("e-1"));
        assert_eq!(mc.erro_de(Letra::B), None);
        assert_eq!(mc.erro_de(Letra::E), None);
        let mut aula = aula_de_teste();
        assert!(aula.erro_previsto("e-1").is_none());
        aula.erros_previstos.push(ErroPrevisto {
            id: "e-1".into(),
            tipo: TipoErro::Conceito,
            descricao: "d".into(),
            origem: "o".into(),
            reacao: "r".into(),
        });
        assert_eq!(
            aula.erro_previsto("e-1").map(|e| e.descricao.as_str()),
            Some("d")
        );
    }

    #[test]
    fn passo_serializa_em_snake_case() {
        assert_eq!(
            serde_json::to_string(&Passo::Pausa(20)).unwrap(),
            r#"{"pausa":20}"#
        );
        assert_eq!(
            serde_json::to_string(&Passo::Fala("oi".into())).unwrap(),
            r#"{"fala":"oi"}"#
        );
        let r = Resposta::MultiplaEscolha(MultiplaEscolha {
            alternativas: vec![],
            correta: Letra::C,
        });
        assert_eq!(
            serde_json::to_string(&r).unwrap(),
            r#"{"multipla_escolha":{"alternativas":[],"correta":"C"}}"#
        );
        assert_eq!(Letra::C.indice(), 2);
    }

    #[test]
    fn codigo_e_o_nome_do_json() {
        use UsoPergunta as U;
        for (uso, nome) in [
            (U::Verificacao, "verificacao"),
            (U::Ancora, "ancora"),
            (U::Variacao, "variacao"),
            (U::Saida, "saida"),
            (U::Pratica, "pratica"),
        ] {
            assert_eq!(uso.codigo(), nome);
            let lido: UsoPergunta = serde_json::from_value(nome.into()).unwrap();
            assert_eq!(
                lido, uso,
                "o nome de `codigo()` tem de ser lido de volta pelo serde"
            );
        }
        for nivel in NivelPratica::TODOS {
            let lido: NivelPratica = serde_json::from_value(nivel.codigo().into()).unwrap();
            assert_eq!(lido, nivel);
        }
        let nomes: Vec<_> = NivelPratica::TODOS.iter().map(|n| n.codigo()).collect();
        assert_eq!(nomes, ["base", "variacao", "extensao"]);
    }
}
