//! O resultado de uma prova objetiva entregue: a nota pela regra oficial, o que aconteceu em cada questão e o placar
//! por tópico.

use super::nota::{self, Acerto};
use super::{Encerramento, Modo, MotivoEntrega, Prova};
use crate::aula::{Letra, Numero};
use crate::banco::Estilo;

/// O que aconteceu numa questão.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoQuestao {
    pub id: String,
    pub topico: String,
    /// A alternativa marcada (`None`: em branco).
    pub resposta: Option<Letra>,
    pub correta: Letra,
    pub acerto: Acerto,
    /// Os pontos da questão pela regra da prova (negativos se a regra desconta o erro).
    pub pontos: Numero,
    /// O id do erro previsto que a alternativa marcada revela, se a resposta está errada e a alternativa aponta um.
    pub erro: Option<String>,
}

/// Acertos de um tópico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PorTopico {
    pub topico: String,
    pub certas: usize,
    pub total: usize,
}

/// Soma `(obtido, total)` por tópico, na ordem da primeira aparição de cada tópico: acertos de 1 questão cada na
/// objetiva, pontos e valor na discursiva. Cada item é `(tópico, obtido, total)`.
pub(crate) fn por_topico_em_ordem<'a>(
    itens: impl IntoIterator<Item = (&'a str, u32, u32)>,
) -> Vec<(String, u32, u32)> {
    let mut soma: Vec<(String, u32, u32)> = Vec::new();
    for (topico, obtido, total) in itens {
        match soma.iter_mut().find(|(t, _, _)| t == topico) {
            Some(linha) => {
                linha.1 += obtido;
                linha.2 += total;
            }
            None => soma.push((topico.to_string(), obtido, total)),
        }
    }
    soma
}

/// O resultado de uma prova entregue (pelo aluno ou pelo tempo).
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub modo: Modo,
    pub estilo: Estilo,
    pub questoes: Vec<ResultadoQuestao>,
    /// Na ordem da primeira aparição de cada tópico na prova.
    pub por_topico: Vec<PorTopico>,
    pub nota: Numero,
    pub nota_maxima: Numero,
    /// Tempo de prova gasto, sem as pausas.
    pub segundos_usados: f64,
    pub motivo: MotivoEntrega,
    pub pausas: u32,
}

impl Resultado {
    pub fn acertos(&self) -> usize {
        self.questoes
            .iter()
            .filter(|q| q.acerto == Acerto::Certo)
            .count()
    }

    /// A prova foi feita com pausa (a tela avisa: "feito com pausa").
    pub fn com_pausa(&self) -> bool {
        self.pausas > 0
    }

    /// Como o tempo da prova terminou (os três campos de tempo do resultado, juntos).
    pub fn encerramento(&self) -> Encerramento {
        Encerramento {
            segundos_usados: self.segundos_usados,
            motivo: self.motivo,
            pausas: self.pausas,
        }
    }

    pub(super) fn de(prova: &Prova, encerramento: Encerramento) -> Resultado {
        let regra = prova.estilo.formato().nota;
        let com_bonus = nota::leva_bonus(prova.modo);
        let mut questoes = Vec::with_capacity(prova.questoes.len());
        let mut centesimos = Vec::with_capacity(prova.questoes.len());
        for ((q, gabarito), &resposta) in prova
            .questoes
            .iter()
            .zip(&prova.gabaritos)
            .zip(&prova.respostas)
        {
            let acerto = match resposta {
                None => Acerto::EmBranco,
                Some(l) if l == gabarito.correta => Acerto::Certo,
                Some(_) => Acerto::Errado,
            };
            let pontos = nota::pontos(regra, q.valor, acerto);
            centesimos.push(pontos);
            let erro = match (acerto, resposta) {
                (Acerto::Errado, Some(l)) => gabarito.erro_de(l).map(str::to_string),
                _ => None,
            };
            questoes.push(ResultadoQuestao {
                id: q.id.clone(),
                topico: q.topico.clone(),
                resposta,
                correta: gabarito.correta,
                acerto,
                pontos: nota::em_centesimos(pontos),
                erro,
            });
        }
        let valores: Vec<u32> = prova.questoes.iter().map(|q| q.valor).collect();
        let por_topico = por_topico_em_ordem(
            questoes
                .iter()
                .map(|q| (q.topico.as_str(), u32::from(q.acerto == Acerto::Certo), 1)),
        )
        .into_iter()
        .map(|(topico, certas, total)| PorTopico {
            topico,
            certas: certas as usize,
            total: total as usize,
        })
        .collect();
        Resultado {
            modo: prova.modo,
            estilo: prova.estilo,
            questoes,
            por_topico,
            nota: nota::total(regra, &centesimos, com_bonus),
            nota_maxima: nota::maxima(regra, &valores, com_bonus),
            segundos_usados: encerramento.segundos_usados,
            motivo: encerramento.motivo,
            pausas: encerramento.pausas,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn por_topico_em_ordem_soma_e_mantem_a_ordem() {
        let soma = por_topico_em_ordem([
            ("b", 1, 1),
            ("a", 0, 1),
            ("b", 1, 1),
            ("c", 5, 8),
            ("a", 3, 4),
        ]);
        assert_eq!(
            soma,
            [
                ("b".to_string(), 2, 2),
                ("a".to_string(), 3, 5),
                ("c".to_string(), 5, 8)
            ]
        );
        assert!(por_topico_em_ordem(std::iter::empty()).is_empty());
    }
}
