//! A aplicação e a correção de uma prova discursiva (OBMEP 2ª fase, OBM, OPM): o aluno digita a resposta final de cada
//! item, entrega, vê o que a conferência automática deu, abre a solução comentada de cada questão e marca cada
//! critério de justificativa como cumprido ou não; ao concluir sai o [`ResultadoDiscursivo`]. A tela só desenha o
//! que está aqui. **Esta é a fonte única das regras de comportamento.**
//!
//! ```text
//! let mut prova = ProvaDiscursiva::simulado(&lista)?;
//! prova.responder(0, "a", "12")?;          // texto lido como na aula
//! prova.entregar()?;                       // confere as respostas finais
//! prova.ver_solucao(0)?;
//! prova.marcar(0, "a-conta", Marca::Cumprido)?;
//! let resultado = prova.concluir()?;
//! ```
//!
//! A [`folha::FolhaDiscursiva`] junta a prova ao relógio ([`crate::prova::TempoDeProva`]) e aos campos de texto, e
//! [`visao`] tem os textos e as visões da tela.
//!
//! O módulo mora fora de `prova` para não mexer no arquivo da prova objetiva; reusa dela [`Modo`], [`ErroProva`] e a
//! [`crate::prova::nota`] (regra oficial do estilo, inclusive as 5 maiores da OPM).
//!
//! # Regras
//!
//! - **Etapas:** [`EtapaDiscursiva::Resolvendo`] → (`entregar`) → [`EtapaDiscursiva::Autoavaliacao`] → (`concluir`) →
//!   [`EtapaDiscursiva::Concluida`]. Ação fora da sua etapa devolve [`ErroDiscursiva::ForaDaEtapa`]. O tempo da prova
//!   (relógio, pausa, tempo esgotado) é da tela discursiva: `entregar` é a transição que ela chama quando o aluno
//!   entrega ou o tempo acaba.
//! - **Resolvendo:** `responder(q, item, texto)` só em item com `resposta` numérica: lê o texto com
//!   [`ler_resposta_numerica`]; texto inválido devolve [`ErroDiscursiva::Entrada`] e **não** guarda nada (a tela mostra
//!   [`ErroEntrada::mensagem`]). `escolher(q, item, letra)` só em item de múltipla escolha. Tipo trocado:
//!   [`ErroDiscursiva::TipoDeResposta`]; item sem `resposta`: [`ErroDiscursiva::SemRespostaFinal`] (a justificativa
//!   vai no papel). `limpar(q, item)` apaga.
//! - **Entregar:** trava as respostas e confere cada item com `resposta` ([`avaliacao::conferir`]): **cumprido** se
//!   aceita; **não cumprido** se errou, com o erro previsto da resposta ou, se ela não apontar nenhum, o `erro` do
//!   critério `resposta`; **em branco** sem resposta (0 ponto, sem erro).
//! - **Autoavaliação:** `ver_solucao(q)` libera os critérios da questão `q`; `marcar(q, criterio, marca)` antes disso
//!   devolve [`ErroDiscursiva::SolucaoNaoVista`]. O critério `resposta` não se marca
//!   ([`ErroDiscursiva::CriterioAutomatico`]). Marcar de novo troca a marca; `desmarcar` volta a pendente.
//! - **Concluir:** permitido com critérios pendentes. Pendente vale 0 e **não** gera erro (o aluno não disse que
//!   errou; ex.: questão que não tentou); o resultado conta os pendentes e a tela avisa
//!   ([`resultado::texto_dos_pendentes`]). **Não cumprido** vale 0 e gera o `erro` do critério, se houver.
//! - **Nota:** pontos da questão = soma dos critérios cumpridos (inteiros); [`crate::prova::nota::total`] e [`crate::prova::nota::maxima`] com a
//!   regra do estilo (soma na OBMEP 2ª fase e na OBM; as 5 maiores na OPM). O bônus segue [`crate::prova::nota::leva_bonus`].
//! - **Erros do resultado:** [`ResultadoDiscursivo::erros`] = pares (questão, erro previsto) na ordem dos critérios,
//!   sem repetir o mesmo erro na mesma questão.

pub mod folha;
pub mod resultado;
pub mod visao;

use std::fmt;

pub use folha::FolhaDiscursiva;
pub use resultado::{
    AVISO_AUTOAVALIACAO, ErroDaProva, ResultadoCriterio, ResultadoDiscursivo, ResultadoItem,
    ResultadoQuestaoDiscursiva, SituacaoCriterio, texto_dos_pendentes,
};

use crate::aula::{Letra, Resposta};
use crate::avaliacao::{self, ErroEntrada, RespostaDada, ler_resposta_numerica};
use crate::banco::{Discursiva, Estilo, ListaValida, Questao, TipoCriterio};
use crate::prova::{ErroProva, Modo};

/// Em que ponto a prova está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtapaDiscursiva {
    /// O aluno resolve e digita as respostas finais.
    Resolvendo,
    /// Entregue: o aluno vê a solução e marca os critérios de justificativa.
    Autoavaliacao,
    /// Concluída: o resultado está pronto.
    Concluida,
}

impl EtapaDiscursiva {
    /// O nome da etapa, para as mensagens.
    pub fn nome(self) -> &'static str {
        match self {
            EtapaDiscursiva::Resolvendo => "resolvendo",
            EtapaDiscursiva::Autoavaliacao => "autoavaliação",
            EtapaDiscursiva::Concluida => "concluída",
        }
    }
}

/// O que o aluno diz de um critério de justificativa depois de ver a solução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marca {
    Cumprido,
    NaoCumprido,
}

/// Por que uma prova não abre ou uma ação não vale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDiscursiva {
    /// Erro de abertura ou de índice de questão (`ForaDaProva`, `NaoESimulado`, `SemQuestoes`, `EstiloMisturado`).
    Prova(ErroProva),
    /// A questão não é discursiva.
    NaoDiscursiva {
        questao: String,
    },
    ItemInexistente {
        questao: usize,
        item: String,
    },
    CriterioInexistente {
        questao: usize,
        criterio: String,
    },
    /// O item não tem resposta final: a justificativa vai no papel.
    SemRespostaFinal {
        item: String,
    },
    /// A resposta não é do tipo do item (letra num item numérico, número num de múltipla escolha).
    TipoDeResposta {
        item: String,
    },
    /// O texto digitado não vale como resposta.
    Entrada(ErroEntrada),
    /// O critério `resposta` é conferido sozinho.
    CriterioAutomatico {
        criterio: String,
    },
    /// Os critérios da questão só se marcam depois de ver a solução.
    SolucaoNaoVista {
        questao: usize,
    },
    ForaDaEtapa {
        atual: EtapaDiscursiva,
    },
}

impl fmt::Display for ErroDiscursiva {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroDiscursiva::Prova(e) => write!(f, "{e}"),
            ErroDiscursiva::NaoDiscursiva { questao } => {
                write!(f, "a questão `{questao}` não é discursiva")
            }
            ErroDiscursiva::ItemInexistente { questao, item } => {
                write!(f, "a questão de índice {questao} não tem o item `{item}`")
            }
            ErroDiscursiva::CriterioInexistente { questao, criterio } => write!(
                f,
                "a questão de índice {questao} não tem o critério `{criterio}`"
            ),
            ErroDiscursiva::SemRespostaFinal { item } => write!(
                f,
                "o item `{item}` não tem resposta final: a justificativa vai no papel"
            ),
            ErroDiscursiva::TipoDeResposta { item } => {
                write!(f, "a resposta não é do tipo pedido no item `{item}`")
            }
            ErroDiscursiva::Entrada(e) => write!(f, "resposta inválida: {e}"),
            ErroDiscursiva::CriterioAutomatico { criterio } => write!(
                f,
                "o critério `{criterio}` é da resposta final e é conferido sozinho"
            ),
            ErroDiscursiva::SolucaoNaoVista { questao } => write!(
                f,
                "veja a solução da questão de índice {questao} antes de marcar os critérios"
            ),
            ErroDiscursiva::ForaDaEtapa { atual } => {
                write!(f, "a ação não vale na etapa {}", atual.nome())
            }
        }
    }
}

impl std::error::Error for ErroDiscursiva {}

impl From<ErroProva> for ErroDiscursiva {
    fn from(e: ErroProva) -> Self {
        ErroDiscursiva::Prova(e)
    }
}

/// O que a conferência automática deu na resposta final de um item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RespostaConferida {
    /// `Cumprido`, `NaoCumprido` ou `EmBranco`.
    pub situacao: SituacaoCriterio,
    /// O erro previsto revelado: o da resposta ou, se ela não aponta nenhum, o do critério `resposta`.
    pub erro: Option<String>,
}

/// Uma prova discursiva em andamento (ou já concluída).
#[derive(Debug, Clone)]
pub struct ProvaDiscursiva {
    modo: Modo,
    estilo: Estilo,
    questoes: Vec<Questao>,
    /// A rubrica de cada questão (conferida discursiva na criação), na mesma ordem.
    rubricas: Vec<Discursiva>,
    etapa: EtapaDiscursiva,
    /// Por questão e item: o que o aluno respondeu.
    respostas: Vec<Vec<Option<RespostaDada>>>,
    /// Por questão e item: a conferência (só depois de entregar, e só em item com `resposta`).
    conferencias: Vec<Vec<Option<RespostaConferida>>>,
    solucoes_vistas: Vec<bool>,
    /// Por questão, item e critério: a marca do aluno.
    marcas: Vec<Vec<Vec<Option<Marca>>>>,
    resultado: Option<ResultadoDiscursivo>,
}

impl ProvaDiscursiva {
    /// O simulado completo de uma lista que tem `simulado` de um estilo discursivo.
    pub fn simulado(lista: &ListaValida) -> Result<ProvaDiscursiva, ErroDiscursiva> {
        let lista = lista.lista();
        let estilo = lista.simulado.ok_or(ErroProva::NaoESimulado)?;
        ProvaDiscursiva::nova(Modo::Simulado, estilo, lista.questoes.clone())
    }

    /// Um treino com as `questoes` dadas (todas discursivas e do `estilo`, ao menos uma).
    pub fn treino(
        estilo: Estilo,
        questoes: Vec<Questao>,
    ) -> Result<ProvaDiscursiva, ErroDiscursiva> {
        ProvaDiscursiva::nova(Modo::Treino, estilo, questoes)
    }

    fn nova(
        modo: Modo,
        estilo: Estilo,
        questoes: Vec<Questao>,
    ) -> Result<ProvaDiscursiva, ErroDiscursiva> {
        if questoes.is_empty() {
            return Err(ErroProva::SemQuestoes.into());
        }
        let mut rubricas = Vec::with_capacity(questoes.len());
        for q in &questoes {
            match q.discursiva() {
                Some(d) => rubricas.push(d.clone()),
                None => {
                    return Err(ErroDiscursiva::NaoDiscursiva {
                        questao: q.id.clone(),
                    });
                }
            }
            if q.estilo != estilo {
                return Err(ErroProva::EstiloMisturado {
                    questao: q.id.clone(),
                }
                .into());
            }
        }
        Ok(ProvaDiscursiva {
            modo,
            estilo,
            respostas: rubricas.iter().map(|d| vec![None; d.itens.len()]).collect(),
            conferencias: rubricas.iter().map(|d| vec![None; d.itens.len()]).collect(),
            solucoes_vistas: vec![false; questoes.len()],
            marcas: rubricas
                .iter()
                .map(|d| {
                    d.itens
                        .iter()
                        .map(|i| vec![None; i.criterios.len()])
                        .collect()
                })
                .collect(),
            questoes,
            rubricas,
            etapa: EtapaDiscursiva::Resolvendo,
            resultado: None,
        })
    }

    // ---- consultas ----

    pub fn modo(&self) -> Modo {
        self.modo
    }

    pub fn estilo(&self) -> Estilo {
        self.estilo
    }

    pub fn etapa(&self) -> EtapaDiscursiva {
        self.etapa
    }

    pub fn questoes(&self) -> &[Questao] {
        &self.questoes
    }

    /// O que o aluno respondeu no item `item` da questão `q` (`None`: em branco ou fora da prova).
    pub fn resposta(&self, q: usize, item: &str) -> Option<&RespostaDada> {
        let j = self.indice_do_item(q, item)?;
        self.respostas[q][j].as_ref()
    }

    /// Quantos itens, na prova toda, pedem resposta final.
    pub fn com_resposta_final(&self) -> usize {
        self.rubricas
            .iter()
            .flat_map(|d| &d.itens)
            .filter(|i| i.resposta.is_some())
            .count()
    }

    /// Quantos itens têm resposta digitada.
    pub fn respondidos(&self) -> usize {
        self.respostas.iter().flatten().flatten().count()
    }

    /// O que a conferência deu no item `item` da questão `q`. `None` antes de entregar, em item sem `resposta` ou fora
    /// da prova.
    pub fn conferencia(&self, q: usize, item: &str) -> Option<&RespostaConferida> {
        let j = self.indice_do_item(q, item)?;
        self.conferencias[q][j].as_ref()
    }

    /// O aluno já abriu a solução da questão `q`?
    pub fn solucao_vista(&self, q: usize) -> bool {
        self.solucoes_vistas.get(q).copied().unwrap_or(false)
    }

    /// A marca do aluno no critério `criterio` da questão `q` (`None`: pendente, ou critério inexistente).
    pub fn marca(&self, q: usize, criterio: &str) -> Option<Marca> {
        let (i, k) = self.localizar_criterio(q, criterio)?;
        self.marcas[q][i][k]
    }

    /// Quantos critérios de justificativa ainda estão sem marca.
    pub fn pendentes(&self) -> usize {
        self.rubricas
            .iter()
            .zip(&self.marcas)
            .flat_map(|(d, por_item)| d.itens.iter().zip(por_item))
            .flat_map(|(item, marcas)| item.criterios.iter().zip(marcas))
            .filter(|(c, marca)| c.tipo == TipoCriterio::Justificativa && marca.is_none())
            .count()
    }

    /// O resultado, se a prova foi concluída.
    pub fn resultado(&self) -> Option<&ResultadoDiscursivo> {
        self.resultado.as_ref()
    }

    // ---- ações: Resolvendo ----

    /// Lê `texto` como a resposta numérica do item `item` da questão `q` e a guarda (troca a anterior). Texto
    /// inválido não guarda nada.
    pub fn responder(&mut self, q: usize, item: &str, texto: &str) -> Result<(), ErroDiscursiva> {
        let j = self.item_editavel(q, item)?;
        let Some(Resposta::Numerica(n)) = &self.rubricas[q].itens[j].resposta else {
            return Err(ErroDiscursiva::TipoDeResposta { item: item.into() });
        };
        let valor =
            ler_resposta_numerica(texto, n.unidade.as_deref()).map_err(ErroDiscursiva::Entrada)?;
        self.respostas[q][j] = Some(RespostaDada::Numero {
            valor,
            texto: texto.to_string(),
        });
        Ok(())
    }

    /// Marca a alternativa `letra` no item de múltipla escolha `item` da questão `q` (troca a anterior).
    pub fn escolher(&mut self, q: usize, item: &str, letra: Letra) -> Result<(), ErroDiscursiva> {
        let j = self.item_editavel(q, item)?;
        let Some(Resposta::MultiplaEscolha(_)) = &self.rubricas[q].itens[j].resposta else {
            return Err(ErroDiscursiva::TipoDeResposta { item: item.into() });
        };
        self.respostas[q][j] = Some(RespostaDada::Alternativa(letra));
        Ok(())
    }

    /// Apaga a resposta do item `item` da questão `q`.
    pub fn limpar(&mut self, q: usize, item: &str) -> Result<(), ErroDiscursiva> {
        let j = self.item_editavel(q, item)?;
        self.respostas[q][j] = None;
        Ok(())
    }

    /// Entrega as respostas: trava a etapa e confere cada item com resposta final.
    pub fn entregar(&mut self) -> Result<(), ErroDiscursiva> {
        self.exigir_etapa(EtapaDiscursiva::Resolvendo)?;
        for (q, rubrica) in self.rubricas.iter().enumerate() {
            for (j, item) in rubrica.itens.iter().enumerate() {
                let Some(gabarito) = &item.resposta else {
                    continue;
                };
                let criterio = item
                    .criterios
                    .iter()
                    .find(|c| c.tipo == TipoCriterio::Resposta);
                let do_criterio = criterio.and_then(|c| c.erro.as_deref());
                let conferida = match &self.respostas[q][j] {
                    None => RespostaConferida {
                        situacao: SituacaoCriterio::EmBranco,
                        erro: None,
                    },
                    Some(dada) => match avaliacao::conferir(gabarito, dada) {
                        Ok(c) if c.correta => RespostaConferida {
                            situacao: SituacaoCriterio::Cumprido,
                            erro: None,
                        },
                        // `Incompativel` não acontece (o tipo é conferido ao guardar); valeria como errada.
                        c => RespostaConferida {
                            situacao: SituacaoCriterio::NaoCumprido,
                            erro: c
                                .ok()
                                .and_then(|c| c.erro)
                                .or(do_criterio)
                                .map(str::to_string),
                        },
                    },
                };
                self.conferencias[q][j] = Some(conferida);
            }
        }
        self.etapa = EtapaDiscursiva::Autoavaliacao;
        Ok(())
    }

    // ---- ações: Autoavaliação ----

    /// Libera os critérios da questão `q`.
    pub fn ver_solucao(&mut self, q: usize) -> Result<(), ErroDiscursiva> {
        self.exigir_etapa(EtapaDiscursiva::Autoavaliacao)?;
        *self
            .solucoes_vistas
            .get_mut(q)
            .ok_or(ErroProva::ForaDaProva(q))? = true;
        Ok(())
    }

    /// Marca o critério de justificativa `criterio` da questão `q` (troca a marca anterior).
    pub fn marcar(&mut self, q: usize, criterio: &str, marca: Marca) -> Result<(), ErroDiscursiva> {
        let (i, k) = self.criterio_marcavel(q, criterio)?;
        self.marcas[q][i][k] = Some(marca);
        Ok(())
    }

    /// Volta o critério `criterio` da questão `q` a pendente.
    pub fn desmarcar(&mut self, q: usize, criterio: &str) -> Result<(), ErroDiscursiva> {
        let (i, k) = self.criterio_marcavel(q, criterio)?;
        self.marcas[q][i][k] = None;
        Ok(())
    }

    /// Conclui a autoavaliação e calcula o resultado (permitido com critérios pendentes: eles valem 0).
    pub fn concluir(&mut self) -> Result<ResultadoDiscursivo, ErroDiscursiva> {
        self.exigir_etapa(EtapaDiscursiva::Autoavaliacao)?;
        let resultado = ResultadoDiscursivo::de(self);
        self.etapa = EtapaDiscursiva::Concluida;
        self.resultado = Some(resultado.clone());
        Ok(resultado)
    }

    // ---- por dentro ----

    fn exigir_etapa(&self, esperada: EtapaDiscursiva) -> Result<(), ErroDiscursiva> {
        if self.etapa == esperada {
            Ok(())
        } else {
            Err(ErroDiscursiva::ForaDaEtapa { atual: self.etapa })
        }
    }

    fn indice_do_item(&self, q: usize, item: &str) -> Option<usize> {
        self.rubricas
            .get(q)?
            .itens
            .iter()
            .position(|i| i.id == item)
    }

    /// O índice do item `item` da questão `q`, se ele aceita resposta agora: etapa certa, item existente e com
    /// resposta final.
    fn item_editavel(&self, q: usize, item: &str) -> Result<usize, ErroDiscursiva> {
        self.exigir_etapa(EtapaDiscursiva::Resolvendo)?;
        let rubrica = self.rubricas.get(q).ok_or(ErroProva::ForaDaProva(q))?;
        let j = self
            .indice_do_item(q, item)
            .ok_or_else(|| ErroDiscursiva::ItemInexistente {
                questao: q,
                item: item.into(),
            })?;
        if rubrica.itens[j].resposta.is_none() {
            return Err(ErroDiscursiva::SemRespostaFinal { item: item.into() });
        }
        Ok(j)
    }

    /// Os índices (item, critério) do critério `criterio` da questão `q`.
    fn localizar_criterio(&self, q: usize, criterio: &str) -> Option<(usize, usize)> {
        self.rubricas
            .get(q)?
            .itens
            .iter()
            .enumerate()
            .find_map(|(i, item)| {
                item.criterios
                    .iter()
                    .position(|c| c.id == criterio)
                    .map(|k| (i, k))
            })
    }

    /// Os índices do critério, se o aluno pode marcá-lo agora: etapa certa, critério existente, de justificativa, e
    /// solução da questão vista.
    fn criterio_marcavel(
        &self,
        q: usize,
        criterio: &str,
    ) -> Result<(usize, usize), ErroDiscursiva> {
        self.exigir_etapa(EtapaDiscursiva::Autoavaliacao)?;
        if q >= self.questoes.len() {
            return Err(ErroProva::ForaDaProva(q).into());
        }
        let (i, k) = self.localizar_criterio(q, criterio).ok_or_else(|| {
            ErroDiscursiva::CriterioInexistente {
                questao: q,
                criterio: criterio.into(),
            }
        })?;
        if self.rubricas[q].itens[i].criterios[k].tipo == TipoCriterio::Resposta {
            return Err(ErroDiscursiva::CriterioAutomatico {
                criterio: criterio.into(),
            });
        }
        if !self.solucoes_vistas[q] {
            return Err(ErroDiscursiva::SolucaoNaoVista { questao: q });
        }
        Ok((i, k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avaliacao::ErroEntrada;
    use crate::teste_aux::{banco_minima, simulado_de_teste};

    fn n(s: &str) -> crate::aula::Numero {
        crate::aula::Numero::ler(s).unwrap()
    }

    fn obmep() -> ProvaDiscursiva {
        ProvaDiscursiva::simulado(&simulado_de_teste(Estilo::ObmepF2)).expect("abre")
    }

    /// A prova da OBMEP de teste já entregue, com as respostas do item `a` dadas por `respostas` (por questão).
    fn entregue(respostas: &[&str]) -> ProvaDiscursiva {
        let mut p = obmep();
        for (q, r) in respostas.iter().enumerate() {
            if !r.is_empty() {
                p.responder(q, "a", r).unwrap();
            }
        }
        p.entregar().unwrap();
        p
    }

    #[test]
    fn simulado_abre_com_o_formato_oficial() {
        for estilo in [Estilo::ObmepF2, Estilo::Obm, Estilo::Opm] {
            let p = ProvaDiscursiva::simulado(&simulado_de_teste(estilo)).expect("abre");
            assert_eq!(p.questoes().len(), estilo.formato().questoes, "{estilo:?}");
            assert_eq!(p.estilo(), estilo);
            assert_eq!(p.modo(), Modo::Simulado);
            assert_eq!(p.etapa(), EtapaDiscursiva::Resolvendo);
            assert_eq!(p.com_resposta_final(), estilo.formato().questoes);
            assert_eq!(p.respondidos(), 0);
        }
        assert_eq!(obmep().questoes().len(), 6);
    }

    #[test]
    fn rejeita_objetiva_e_lista_comum() {
        let objetiva = simulado_de_teste(Estilo::ObmepF1);
        let primeira = objetiva.lista().questoes[0].id.clone();
        assert_eq!(
            ProvaDiscursiva::simulado(&objetiva).unwrap_err(),
            ErroDiscursiva::NaoDiscursiva { questao: primeira }
        );
        assert_eq!(
            ProvaDiscursiva::simulado(&banco_minima()).unwrap_err(),
            ErroDiscursiva::Prova(ErroProva::NaoESimulado)
        );
    }

    #[test]
    fn treino_rejeita_estilo_misturado_e_vazio() {
        let lista = simulado_de_teste(Estilo::Obm);
        let questoes = lista.lista().questoes.clone();
        let treino = ProvaDiscursiva::treino(Estilo::Obm, questoes[..2].to_vec()).unwrap();
        assert_eq!(treino.modo(), Modo::Treino);
        assert_eq!(treino.questoes().len(), 2);
        assert_eq!(
            ProvaDiscursiva::treino(Estilo::Opm, questoes.clone()).unwrap_err(),
            ErroDiscursiva::Prova(ErroProva::EstiloMisturado {
                questao: questoes[0].id.clone()
            })
        );
        assert_eq!(
            ProvaDiscursiva::treino(Estilo::Obm, vec![]).unwrap_err(),
            ErroDiscursiva::Prova(ErroProva::SemQuestoes)
        );
        let objetiva = banco_minima().lista().questoes[0].clone();
        assert!(matches!(
            ProvaDiscursiva::treino(Estilo::ObmepF1, vec![objetiva]),
            Err(ErroDiscursiva::NaoDiscursiva { .. })
        ));
    }

    #[test]
    fn responder_le_o_numero_e_guarda_o_texto() {
        let mut p = obmep();
        p.responder(0, "a", " 12 ").unwrap();
        assert_eq!(
            p.resposta(0, "a"),
            Some(&RespostaDada::Numero {
                valor: n("12"),
                texto: " 12 ".into()
            })
        );
        assert_eq!(p.respondidos(), 1);
        // Texto inválido não guarda nada (nem apaga a resposta anterior).
        assert_eq!(
            p.responder(0, "a", "abc"),
            Err(ErroDiscursiva::Entrada(ErroEntrada::NaoENumero))
        );
        assert!(matches!(
            p.resposta(0, "a"),
            Some(RespostaDada::Numero { texto, .. }) if texto == " 12 "
        ));
        assert_eq!(
            p.responder(1, "a", ""),
            Err(ErroDiscursiva::Entrada(ErroEntrada::Vazia))
        );
        assert!(p.resposta(1, "a").is_none());
        assert_eq!(
            p.responder(0, "b", "1"),
            Err(ErroDiscursiva::SemRespostaFinal { item: "b".into() })
        );
        assert_eq!(
            p.responder(0, "z", "1"),
            Err(ErroDiscursiva::ItemInexistente {
                questao: 0,
                item: "z".into()
            })
        );
        assert_eq!(
            p.responder(6, "a", "1"),
            Err(ErroDiscursiva::Prova(ErroProva::ForaDaProva(6)))
        );
        assert_eq!(
            p.escolher(0, "a", Letra::A),
            Err(ErroDiscursiva::TipoDeResposta { item: "a".into() })
        );
        assert_eq!(
            p.escolher(0, "b", Letra::A),
            Err(ErroDiscursiva::SemRespostaFinal { item: "b".into() })
        );
    }

    #[test]
    fn escolher_em_item_de_multipla_escolha() {
        // O item `a` vira de múltipla escolha (A certa): o mesmo caminho de `responder`, com o tipo trocado.
        let mut lista = serde_json::to_value(simulado_de_teste(Estilo::ObmepF2).lista()).unwrap();
        for q in lista["questoes"].as_array_mut().unwrap() {
            q["gabarito"]["discursiva"]["itens"][0]["resposta"] = serde_json::json!({
                "multipla_escolha": { "alternativas": [
                    { "texto": "12" }, { "texto": "36", "erro": "e-x" }, { "texto": "7" },
                    { "texto": "8" }, { "texto": "9" }], "correta": "A" }
            });
        }
        let lista = crate::banco::carregar(&lista.to_string()).expect("válida");
        let mut p = ProvaDiscursiva::simulado(&lista).unwrap();
        assert_eq!(
            p.responder(0, "a", "12"),
            Err(ErroDiscursiva::TipoDeResposta { item: "a".into() })
        );
        p.escolher(0, "a", Letra::B).unwrap();
        p.escolher(1, "a", Letra::A).unwrap();
        assert_eq!(
            p.resposta(0, "a"),
            Some(&RespostaDada::Alternativa(Letra::B))
        );
        p.entregar().unwrap();
        let c = p.conferencia(0, "a").unwrap();
        assert_eq!(
            (c.situacao, c.erro.as_deref()),
            (SituacaoCriterio::NaoCumprido, Some("e-x"))
        );
        assert_eq!(
            p.conferencia(1, "a").unwrap().situacao,
            SituacaoCriterio::Cumprido
        );
    }

    #[test]
    fn limpar_apaga() {
        let mut p = obmep();
        p.responder(2, "a", "5").unwrap();
        assert_eq!(p.respondidos(), 1);
        p.limpar(2, "a").unwrap();
        assert!(p.resposta(2, "a").is_none());
        assert_eq!(p.respondidos(), 0);
        assert_eq!(
            p.limpar(2, "b"),
            Err(ErroDiscursiva::SemRespostaFinal { item: "b".into() })
        );
    }

    #[test]
    fn entregar_confere_as_respostas_finais() {
        let mut p = obmep();
        assert!(p.conferencia(0, "a").is_none(), "antes de entregar");
        for (q, r) in ["12", "36", "7"].into_iter().enumerate() {
            p.responder(q, "a", r).unwrap();
        }
        p.entregar().unwrap();
        assert_eq!(p.etapa(), EtapaDiscursiva::Autoavaliacao);
        let ver = |q: usize| {
            let c = p.conferencia(q, "a").expect("conferida");
            (c.situacao, c.erro.clone())
        };
        assert_eq!(ver(0), (SituacaoCriterio::Cumprido, None));
        assert_eq!(ver(1), (SituacaoCriterio::NaoCumprido, Some("e-x".into())));
        assert_eq!(ver(2), (SituacaoCriterio::NaoCumprido, None));
        assert_eq!(ver(3), (SituacaoCriterio::EmBranco, None));
        // O item `b` não tem resposta final: nada a conferir.
        assert!(p.conferencia(0, "b").is_none());
    }

    #[test]
    fn nada_muda_depois_de_entregar() {
        let mut p = entregue(&["12"]);
        let fora = Err(ErroDiscursiva::ForaDaEtapa {
            atual: EtapaDiscursiva::Autoavaliacao,
        });
        assert_eq!(p.responder(0, "a", "1"), fora);
        assert_eq!(p.escolher(0, "a", Letra::A), fora);
        assert_eq!(p.limpar(0, "a"), fora);
        assert_eq!(p.entregar(), fora);
        assert_eq!(
            p.resposta(0, "a")
                .map(|r| matches!(r, RespostaDada::Numero { .. })),
            Some(true)
        );
        // Antes de entregar, as ações da autoavaliação também ficam de fora.
        let mut nova = obmep();
        let resolvendo = ErroDiscursiva::ForaDaEtapa {
            atual: EtapaDiscursiva::Resolvendo,
        };
        assert_eq!(nova.ver_solucao(0), Err(resolvendo.clone()));
        assert_eq!(
            nova.marcar(0, "a-conta", Marca::Cumprido),
            Err(resolvendo.clone())
        );
        assert_eq!(nova.concluir().unwrap_err(), resolvendo);
    }

    #[test]
    fn marcar_exige_ver_a_solucao() {
        let mut p = entregue(&[]);
        assert_eq!(
            p.marcar(0, "a-conta", Marca::Cumprido),
            Err(ErroDiscursiva::SolucaoNaoVista { questao: 0 })
        );
        assert!(!p.solucao_vista(0));
        p.ver_solucao(0).unwrap();
        assert!(p.solucao_vista(0));
        p.marcar(0, "a-conta", Marca::Cumprido).unwrap();
        // A solução é por questão: a 2ª continua fechada.
        assert_eq!(
            p.marcar(1, "a-conta", Marca::Cumprido),
            Err(ErroDiscursiva::SolucaoNaoVista { questao: 1 })
        );
        assert_eq!(
            p.ver_solucao(6),
            Err(ErroDiscursiva::Prova(ErroProva::ForaDaProva(6)))
        );
        assert_eq!(
            p.marcar(0, "nao-existe", Marca::Cumprido),
            Err(ErroDiscursiva::CriterioInexistente {
                questao: 0,
                criterio: "nao-existe".into()
            })
        );
    }

    #[test]
    fn criterio_de_resposta_nao_se_marca() {
        let mut p = entregue(&[]);
        p.ver_solucao(0).unwrap();
        let automatico = Err(ErroDiscursiva::CriterioAutomatico {
            criterio: "a-resposta".into(),
        });
        assert_eq!(p.marcar(0, "a-resposta", Marca::Cumprido), automatico);
        assert_eq!(p.desmarcar(0, "a-resposta"), automatico);
        assert!(p.marca(0, "a-resposta").is_none());
    }

    #[test]
    fn marcar_trocar_e_desmarcar() {
        let mut p = entregue(&[]);
        assert_eq!(p.pendentes(), 12, "6 questões × 2 justificativas");
        p.ver_solucao(0).unwrap();
        p.marcar(0, "a-conta", Marca::Cumprido).unwrap();
        assert_eq!(p.pendentes(), 11);
        assert_eq!(p.marca(0, "a-conta"), Some(Marca::Cumprido));
        p.marcar(0, "a-conta", Marca::NaoCumprido).unwrap();
        assert_eq!(p.pendentes(), 11);
        assert_eq!(p.marca(0, "a-conta"), Some(Marca::NaoCumprido));
        p.desmarcar(0, "a-conta").unwrap();
        assert_eq!(p.pendentes(), 12);
        assert_eq!(p.marca(0, "a-conta"), None);
    }

    #[test]
    fn concluir_so_uma_vez() {
        let mut p = entregue(&["12"]);
        assert!(p.resultado().is_none());
        let r = p.concluir().expect("conclui com tudo pendente");
        assert_eq!(p.etapa(), EtapaDiscursiva::Concluida);
        assert_eq!(p.resultado(), Some(&r));
        assert_eq!(r.pendentes, 12);
        let concluida = ErroDiscursiva::ForaDaEtapa {
            atual: EtapaDiscursiva::Concluida,
        };
        assert_eq!(p.concluir().unwrap_err(), concluida);
        assert_eq!(p.ver_solucao(0), Err(concluida.clone()));
        assert_eq!(p.marcar(0, "a-conta", Marca::Cumprido), Err(concluida));
    }

    #[test]
    fn erros_tem_texto_em_portugues() {
        for e in [
            ErroDiscursiva::from(ErroProva::SemQuestoes),
            ErroDiscursiva::NaoDiscursiva {
                questao: "q".into(),
            },
            ErroDiscursiva::ItemInexistente {
                questao: 1,
                item: "z".into(),
            },
            ErroDiscursiva::CriterioInexistente {
                questao: 1,
                criterio: "c".into(),
            },
            ErroDiscursiva::SemRespostaFinal { item: "b".into() },
            ErroDiscursiva::TipoDeResposta { item: "a".into() },
            ErroDiscursiva::Entrada(ErroEntrada::NaoENumero),
            ErroDiscursiva::CriterioAutomatico {
                criterio: "c".into(),
            },
            ErroDiscursiva::SolucaoNaoVista { questao: 2 },
            ErroDiscursiva::ForaDaEtapa {
                atual: EtapaDiscursiva::Concluida,
            },
        ] {
            assert!(!e.to_string().is_empty(), "{e:?}");
        }
        assert_eq!(
            ErroDiscursiva::ForaDaEtapa {
                atual: EtapaDiscursiva::Autoavaliacao
            }
            .to_string(),
            "a ação não vale na etapa autoavaliação"
        );
    }
}
