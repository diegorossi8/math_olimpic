//! O resultado de uma prova discursiva concluída: os pontos de cada critério, item e questão, a nota pela regra do
//! estilo e os erros previstos revelados (a lista que o caderno de erros e a tela leem).

use super::{Marca, ProvaDiscursiva};
use crate::aula::Numero;
use crate::avaliacao::RespostaDada;
use crate::banco::{Estilo, TipoCriterio};
use crate::prova::resultado::por_topico_em_ordem;
use crate::prova::visao::EM_BRANCO;
use crate::prova::{Modo, nota};

/// O aviso que acompanha toda nota discursiva: ela depende do que o aluno marcou.
pub const AVISO_AUTOAVALIACAO: &str = "Nota por autoavaliação: você marcou os critérios de justificativa depois de ler a solução comentada.";

/// O aviso dos critérios que o aluno não marcou (`None` se não ficou nenhum): "1 critério ficou sem autoavaliação e
/// valeu 0." / "3 critérios ficaram sem autoavaliação e valeram 0."
pub fn texto_dos_pendentes(n: usize) -> Option<String> {
    match n {
        0 => None,
        1 => Some("1 critério ficou sem autoavaliação e valeu 0.".to_string()),
        n => Some(format!(
            "{n} critérios ficaram sem autoavaliação e valeram 0."
        )),
    }
}

/// Como um critério terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoCriterio {
    Cumprido,
    NaoCumprido,
    /// Resposta final não digitada (só no critério `resposta`).
    EmBranco,
    /// Justificativa que o aluno não marcou (só no critério `justificativa`).
    Pendente,
}

impl SituacaoCriterio {
    /// A situação de um critério de justificativa pela marca do aluno (sem marca, pendente).
    pub fn da_marca(marca: Option<Marca>) -> Self {
        match marca {
            Some(Marca::Cumprido) => SituacaoCriterio::Cumprido,
            Some(Marca::NaoCumprido) => SituacaoCriterio::NaoCumprido,
            None => SituacaoCriterio::Pendente,
        }
    }

    /// Como a tela escreve a situação.
    pub fn rotulo(self) -> &'static str {
        match self {
            SituacaoCriterio::Cumprido => "cumprido",
            SituacaoCriterio::NaoCumprido => "não cumprido",
            SituacaoCriterio::EmBranco => EM_BRANCO,
            SituacaoCriterio::Pendente => "sem autoavaliação",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoCriterio {
    pub id: String,
    pub tipo: TipoCriterio,
    /// Os pontos que o critério vale.
    pub valor: u32,
    pub situacao: SituacaoCriterio,
    /// Os pontos que o aluno levou: `valor` se cumprido, senão 0.
    pub pontos: u32,
    /// O erro previsto revelado (só em critério não cumprido).
    pub erro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoItem {
    pub id: String,
    /// A resposta final digitada (`None`: em branco ou item sem resposta final).
    pub resposta: Option<RespostaDada>,
    pub criterios: Vec<ResultadoCriterio>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoQuestaoDiscursiva {
    pub id: String,
    /// O tópico da questão (o placar por tópico agrega daqui).
    pub topico: String,
    pub valor: u32,
    /// A soma dos critérios cumpridos.
    pub pontos: u32,
    pub itens: Vec<ResultadoItem>,
}

/// Um erro previsto revelado numa questão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroDaProva {
    /// O id da questão.
    pub questao: String,
    /// O id do erro previsto.
    pub erro: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoDiscursivo {
    pub modo: Modo,
    pub estilo: Estilo,
    pub questoes: Vec<ResultadoQuestaoDiscursiva>,
    pub nota: Numero,
    pub nota_maxima: Numero,
    /// Critérios de justificativa que o aluno não marcou (valeram 0, sem erro).
    pub pendentes: usize,
}

impl ResultadoDiscursivo {
    /// Os pontos e o valor por tópico, na ordem da primeira aparição de cada tópico: `(tópico, pontos, valor)`.
    pub fn por_topico(&self) -> Vec<(String, u32, u32)> {
        por_topico_em_ordem(
            self.questoes
                .iter()
                .map(|q| (q.topico.as_str(), q.pontos, q.valor)),
        )
    }

    /// Os erros previstos revelados, na ordem dos critérios, sem repetir o mesmo erro na mesma questão.
    pub fn erros(&self) -> Vec<ErroDaProva> {
        let mut erros: Vec<ErroDaProva> = Vec::new();
        for q in &self.questoes {
            let erros_da_questao = q
                .itens
                .iter()
                .flat_map(|i| &i.criterios)
                .filter_map(|c| c.erro.as_deref());
            let mut vistos: Vec<&str> = Vec::new();
            for e in erros_da_questao {
                if !vistos.contains(&e) {
                    vistos.push(e);
                    erros.push(ErroDaProva {
                        questao: q.id.clone(),
                        erro: e.to_string(),
                    });
                }
            }
        }
        erros
    }

    pub(super) fn de(prova: &ProvaDiscursiva) -> ResultadoDiscursivo {
        let regra = prova.estilo.formato().nota;
        let mut questoes = Vec::with_capacity(prova.questoes.len());
        for (q, questao) in prova.questoes.iter().enumerate() {
            let mut pontos = 0;
            let mut itens = Vec::with_capacity(prova.rubricas[q].itens.len());
            for (j, item) in prova.rubricas[q].itens.iter().enumerate() {
                let conferida = prova.conferencias[q][j].as_ref();
                let mut criterios = Vec::with_capacity(item.criterios.len());
                for (k, c) in item.criterios.iter().enumerate() {
                    let (situacao, erro) = match (c.tipo, conferida, prova.marcas[q][j][k]) {
                        (TipoCriterio::Resposta, Some(r), _) => (r.situacao, r.erro.clone()),
                        // Sem conferência não há resposta final: nunca ocorre num critério `resposta` validado.
                        (TipoCriterio::Resposta, None, _) => (SituacaoCriterio::EmBranco, None),
                        (TipoCriterio::Justificativa, _, marca) => {
                            let situacao = SituacaoCriterio::da_marca(marca);
                            let erro = (situacao == SituacaoCriterio::NaoCumprido)
                                .then(|| c.erro.clone())
                                .flatten();
                            (situacao, erro)
                        }
                    };
                    let levou = if situacao == SituacaoCriterio::Cumprido {
                        c.pontos
                    } else {
                        0
                    };
                    pontos += levou;
                    criterios.push(ResultadoCriterio {
                        id: c.id.clone(),
                        tipo: c.tipo,
                        valor: c.pontos,
                        situacao,
                        pontos: levou,
                        erro,
                    });
                }
                itens.push(ResultadoItem {
                    id: item.id.clone(),
                    resposta: prova.respostas[q][j].clone(),
                    criterios,
                });
            }
            questoes.push(ResultadoQuestaoDiscursiva {
                id: questao.id.clone(),
                topico: questao.topico.clone(),
                valor: questao.valor,
                pontos,
                itens,
            });
        }
        let centesimos: Vec<i64> = questoes.iter().map(|q| i64::from(q.pontos) * 100).collect();
        let valores: Vec<u32> = questoes.iter().map(|q| q.valor).collect();
        let com_bonus = nota::leva_bonus(prova.modo);
        ResultadoDiscursivo {
            modo: prova.modo,
            estilo: prova.estilo,
            nota: nota::total(regra, &centesimos, com_bonus),
            nota_maxima: nota::maxima(regra, &valores, com_bonus),
            pendentes: prova.pendentes(),
            questoes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discursiva::ProvaDiscursiva;
    use crate::prova::nota::texto_da_nota;
    use crate::teste_aux::simulado_de_teste;

    /// Entrega com as respostas do item `a` (por questão; "" é em branco), abre as soluções das questões dadas em
    /// `vistas` e aplica as `marcas` (questão, critério, marca).
    fn concluida(
        estilo: Estilo,
        respostas: &[&str],
        vistas: &[usize],
        marcas: &[(usize, &str, Marca)],
    ) -> ResultadoDiscursivo {
        let mut p = ProvaDiscursiva::simulado(&simulado_de_teste(estilo)).expect("abre");
        for (q, r) in respostas.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
            p.responder(q, "a", r).unwrap();
        }
        p.entregar().unwrap();
        for &q in vistas {
            p.ver_solucao(q).unwrap();
        }
        for &(q, c, m) in marcas {
            p.marcar(q, c, m).unwrap();
        }
        p.concluir().unwrap()
    }

    fn par(questao: &str, erro: &str) -> ErroDaProva {
        ErroDaProva {
            questao: questao.into(),
            erro: erro.into(),
        }
    }

    use Marca::{Cumprido as Sim, NaoCumprido as Nao};

    /// A prova da OBMEP de teste (questões de 20: `a-resposta` 1, `a-conta` 18, `b-prova` 1) com as seis questões do
    /// plano: o resultado de [`nota_por_criterios_com_numeros_fixos`].
    fn obmep_do_plano() -> ResultadoDiscursivo {
        concluida(
            Estilo::ObmepF2,
            &["12", "12", "36", "36", "", "12/1"],
            &[0, 1, 2, 3, 4, 5],
            &[
                (0, "a-conta", Sim),
                (0, "b-prova", Sim),
                (1, "a-conta", Nao),
                (1, "b-prova", Sim),
                (2, "a-conta", Sim),
                (3, "a-conta", Nao),
                (3, "b-prova", Nao),
                (5, "a-conta", Sim),
                (5, "b-prova", Sim),
            ],
        )
    }

    #[test]
    fn nota_por_criterios_com_numeros_fixos() {
        let r = obmep_do_plano();
        let pontos: Vec<u32> = r.questoes.iter().map(|q| q.pontos).collect();
        // q1 tudo (20); q2 só resposta e b-prova (2); q3 resposta errada, a-conta sim, b-prova pendente (18);
        // q4 nada (0); q5 em branco (0); q6 "12/1" e tudo (20).
        assert_eq!(pontos, [20, 2, 18, 0, 0, 20]);
        assert_eq!(texto_da_nota(&r.nota), "60");
        assert_eq!(texto_da_nota(&r.nota_maxima), "120");
        assert_eq!(r.pendentes, 3, "b-prova da q3 e os dois da q5");
        assert_eq!(
            r.erros(),
            [
                par("sim-obmep-f2-q02", "e-x"),
                par("sim-obmep-f2-q03", "e-x"),
                par("sim-obmep-f2-q04", "e-x")
            ],
            "na q4 o e-x vem da resposta e do a-conta e aparece uma vez; a q5 não gera erro"
        );
        assert!(r.questoes.iter().all(|q| q.valor == 20));
        assert_eq!(r.modo, crate::prova::Modo::Simulado);
        assert_eq!(r.estilo, Estilo::ObmepF2);
    }

    #[test]
    fn opm_conta_as_cinco_maiores() {
        let certas = ["12"; 7];
        let todas: Vec<usize> = (0..7).collect();
        let mut tudo: Vec<(usize, &str, Marca)> = Vec::new();
        for q in 0..7 {
            tudo.push((q, "a-conta", Sim));
            tudo.push((q, "b-prova", Sim));
        }
        let r = concluida(Estilo::Opm, &certas, &todas, &tudo);
        let valores: Vec<u32> = r.questoes.iter().map(|q| q.valor).collect();
        assert_eq!(valores, crate::teste_aux::VALORES_OPM_DE_TESTE);
        assert_eq!(texto_da_nota(&r.nota), "24");
        assert_eq!(texto_da_nota(&r.nota_maxima), "24");
        // Sem o a-conta da questão de 6 pontos (4 pontos): ela vale 2; as cinco maiores são 5, 5, 4, 4 e 3.
        tudo[12] = (6, "a-conta", Nao);
        let r = concluida(Estilo::Opm, &certas, &todas, &tudo);
        let pontos: Vec<u32> = r.questoes.iter().map(|q| q.pontos).collect();
        assert_eq!(pontos, [3, 3, 4, 4, 5, 5, 2]);
        assert_eq!(texto_da_nota(&r.nota), "21");
        assert_eq!(texto_da_nota(&r.nota_maxima), "24");
        assert_eq!(r.erros(), [par("sim-opm-q07", "e-x")]);
    }

    #[test]
    fn situacao_e_pontos_de_cada_criterio() {
        let r = obmep_do_plano();
        let q2 = &r.questoes[1];
        assert_eq!(
            (q2.id.as_str(), q2.topico.as_str()),
            ("sim-obmep-f2-q02", "topico-b")
        );
        let criterios: Vec<_> = q2
            .itens
            .iter()
            .flat_map(|i| &i.criterios)
            .map(|c| {
                (
                    c.id.as_str(),
                    c.situacao,
                    c.valor,
                    c.pontos,
                    c.erro.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            criterios,
            [
                ("a-resposta", SituacaoCriterio::Cumprido, 1, 1, None),
                ("a-conta", SituacaoCriterio::NaoCumprido, 18, 0, Some("e-x")),
                ("b-prova", SituacaoCriterio::Cumprido, 1, 1, None),
            ]
        );
        assert!(matches!(
            &q2.itens[0].resposta,
            Some(RespostaDada::Numero { texto, .. }) if texto == "12"
        ));
        assert!(
            q2.itens[1].resposta.is_none(),
            "o item b não tem resposta final"
        );
        // Em branco e pendente: 0 ponto, sem erro.
        let q5: Vec<_> = r.questoes[4]
            .itens
            .iter()
            .flat_map(|i| &i.criterios)
            .map(|c| c.situacao)
            .collect();
        assert_eq!(
            q5,
            [
                SituacaoCriterio::EmBranco,
                SituacaoCriterio::Pendente,
                SituacaoCriterio::Pendente
            ]
        );
        // Resposta errada sem erro previsto no gabarito: não cumprido, sem erro.
        let r = concluida(Estilo::ObmepF2, &["7"], &[], &[]);
        let c = &r.questoes[0].itens[0].criterios[0];
        assert_eq!(
            (c.situacao, c.erro.as_deref()),
            (SituacaoCriterio::NaoCumprido, None)
        );
    }

    #[test]
    fn erro_do_criterio_resposta_cobre_resposta_sem_erro_previsto() {
        // Se a resposta errada não aponta erro, vale o `erro` do critério `resposta` (aqui, posto no a-resposta).
        let mut lista = serde_json::to_value(simulado_de_teste(Estilo::ObmepF2).lista()).unwrap();
        lista["questoes"][0]["gabarito"]["discursiva"]["itens"][0]["criterios"][0]["erro"] =
            serde_json::json!("e-x");
        let lista = crate::banco::carregar(&lista.to_string()).expect("válida");
        let mut p = ProvaDiscursiva::simulado(&lista).unwrap();
        p.responder(0, "a", "7").unwrap();
        p.responder(1, "a", "7").unwrap();
        p.entregar().unwrap();
        let r = p.concluir().unwrap();
        assert_eq!(
            r.erros(),
            [par("sim-obmep-f2-q01", "e-x")],
            "só a 1ª tem o erro no critério"
        );
    }

    #[test]
    fn textos_do_resultado() {
        assert_eq!(texto_dos_pendentes(0), None);
        assert_eq!(
            texto_dos_pendentes(1).as_deref(),
            Some("1 critério ficou sem autoavaliação e valeu 0.")
        );
        assert_eq!(
            texto_dos_pendentes(3).as_deref(),
            Some("3 critérios ficaram sem autoavaliação e valeram 0.")
        );
        let rotulos: Vec<_> = [
            SituacaoCriterio::Cumprido,
            SituacaoCriterio::NaoCumprido,
            SituacaoCriterio::EmBranco,
            SituacaoCriterio::Pendente,
        ]
        .map(SituacaoCriterio::rotulo)
        .to_vec();
        assert_eq!(
            rotulos,
            ["cumprido", "não cumprido", "em branco", "sem autoavaliação"]
        );
        assert!(AVISO_AUTOAVALIACAO.starts_with("Nota por autoavaliação:"));
    }
}
