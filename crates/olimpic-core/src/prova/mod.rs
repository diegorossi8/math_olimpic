//! A aplicação de uma prova objetiva (simulado completo da OBMEP 1ª fase ou do Canguru, ou treino sorteado): o aluno
//! responde, limpa, marca para revisar, pausa, entrega, ou o tempo acaba e a prova se entrega sozinha. A tela só
//! desenha o que está aqui. **Esta é a fonte única das regras de comportamento.**
//!
//! ```text
//! let mut prova = Prova::simulado(&lista, agora)?;
//! prova.responder(0, Letra::A, agora)?;
//! let resultado = prova.entregar(agora)?;      // ou prova.atualizar(agora) a cada quadro
//! ```
//!
//! # Regras
//!
//! - **Tempo:** o relógio, a pausa e o tempo esgotado são do [`tempo::TempoDeProva`] (regras no doc de [`tempo`]); a
//!   prova discursiva ([`crate::discursiva::folha`]) usa o mesmo.
//! - **Duração:** simulado = `formato().minutos × 60`; treino = minutos proporcionais ao número de questões
//!   ([`treino::minutos_proporcionais`]).
//! - **Pausa:** pausada, `responder`, `limpar` e `marcar` devolvem [`ErroProva::Pausada`] (a tela esconde a folha). O
//!   resultado traz o número de pausas ([`Resultado::com_pausa`]).
//! - **Tempo esgotado:** a prova se entrega sozinha, com [`MotivoEntrega::TempoEsgotado`]. [`Prova::atualizar`] faz
//!   isso e devolve o resultado uma só vez; toda ação confere o prazo antes de agir, então a tela que esquecer de
//!   chamar `atualizar` não deixa responder depois da hora.
//! - **Encerrada:** depois de entregue, toda ação devolve [`ErroProva::Encerrada`]; o resultado fica em
//!   [`Prova::resultado`].
//! - **Nota:** a regra oficial do estilo ([`nota`]); o bônus do Canguru só vale no simulado completo.

pub mod nota;
pub mod resultado;
pub mod sala;
pub mod tempo;
pub mod treino;
pub mod visao;

use std::fmt;

pub use nota::Acerto;
pub use resultado::{PorTopico, Resultado, ResultadoQuestao};
pub use sala::{Confirmacao, Etapa, Saida, SalaDeProva};
pub use tempo::{Encerramento, MotivoEntrega, TempoDeProva, texto_do_tempo};
pub use treino::PedidoTreino;
pub use visao::{VisaoEtapa, VisaoSalaDeProva};

use crate::aula::{Letra, MultiplaEscolha};
use crate::banco::{Estilo, Gabarito, ListaValida, Questao, TipoQuestao};

/// Simulado completo (a lista inteira, na ordem oficial) ou treino sorteado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Simulado,
    Treino,
}

/// O que se vê de uma questão na folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    EmBranco,
    Respondida,
    MarcadaEmBranco,
    MarcadaRespondida,
}

/// Por que uma prova não abre ou uma ação não vale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroProva {
    /// A lista não é um simulado completo.
    NaoESimulado,
    /// A questão não é objetiva (ou o simulado é de uma prova discursiva).
    NaoObjetiva {
        questao: String,
    },
    /// A questão é de outro estilo que o da prova.
    EstiloMisturado {
        questao: String,
    },
    SemQuestoes,
    PoucasQuestoes {
        pedidas: usize,
        disponiveis: usize,
    },
    /// Não há questão com este índice.
    ForaDaProva(usize),
    Pausada,
    Encerrada,
}

impl fmt::Display for ErroProva {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroProva::NaoESimulado => write!(f, "esta lista não é um simulado completo"),
            ErroProva::NaoObjetiva { questao } => {
                write!(f, "a questão `{questao}` não é de múltipla escolha")
            }
            ErroProva::EstiloMisturado { questao } => {
                write!(f, "a questão `{questao}` é de outro estilo de prova")
            }
            ErroProva::SemQuestoes => write!(f, "a prova precisa de ao menos uma questão"),
            ErroProva::PoucasQuestoes {
                pedidas,
                disponiveis,
            } => write!(
                f,
                "pediu {pedidas} questões, mas o banco só tem {disponiveis} assim"
            ),
            ErroProva::ForaDaProva(i) => write!(f, "a prova não tem a questão de índice {i}"),
            ErroProva::Pausada => write!(f, "a prova está pausada"),
            ErroProva::Encerrada => write!(f, "a prova já foi entregue"),
        }
    }
}

impl std::error::Error for ErroProva {}

/// Uma prova objetiva em andamento (ou já entregue).
#[derive(Debug, Clone)]
pub struct Prova {
    modo: Modo,
    estilo: Estilo,
    questoes: Vec<Questao>,
    /// O gabarito de cada questão (conferido objetivo na criação), na mesma ordem.
    gabaritos: Vec<MultiplaEscolha>,
    respostas: Vec<Option<Letra>>,
    marcadas: Vec<bool>,
    tempo: TempoDeProva,
    resultado: Option<Resultado>,
}

impl Prova {
    /// O simulado completo de uma lista que tem `simulado` de um estilo objetivo.
    pub fn simulado(lista: &ListaValida, inicio: f64) -> Result<Prova, ErroProva> {
        let lista = lista.lista();
        let estilo = lista.simulado.ok_or(ErroProva::NaoESimulado)?;
        let duracao = treino::duracao(estilo, Modo::Simulado, lista.questoes.len());
        Prova::nova(
            Modo::Simulado,
            estilo,
            lista.questoes.clone(),
            duracao,
            inicio,
        )
    }

    /// Um treino com as `questoes` dadas (todas objetivas e do `estilo`, ao menos uma), com o tempo proporcional.
    pub fn treino(estilo: Estilo, questoes: Vec<Questao>, inicio: f64) -> Result<Prova, ErroProva> {
        let duracao = treino::duracao(estilo, Modo::Treino, questoes.len());
        Prova::nova(Modo::Treino, estilo, questoes, duracao, inicio)
    }

    fn nova(
        modo: Modo,
        estilo: Estilo,
        questoes: Vec<Questao>,
        duracao: f64,
        inicio: f64,
    ) -> Result<Prova, ErroProva> {
        if questoes.is_empty() {
            return Err(ErroProva::SemQuestoes);
        }
        let mut gabaritos = Vec::with_capacity(questoes.len());
        for q in &questoes {
            match &q.gabarito {
                Gabarito::Objetiva(m) if q.tipo() == TipoQuestao::Objetiva => {
                    gabaritos.push(m.clone());
                }
                _ => {
                    return Err(ErroProva::NaoObjetiva {
                        questao: q.id.clone(),
                    });
                }
            }
            if q.estilo != estilo {
                return Err(ErroProva::EstiloMisturado {
                    questao: q.id.clone(),
                });
            }
        }
        let n = questoes.len();
        Ok(Prova {
            modo,
            estilo,
            questoes,
            gabaritos,
            respostas: vec![None; n],
            marcadas: vec![false; n],
            tempo: TempoDeProva::novo(duracao, inicio),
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

    pub fn questoes(&self) -> &[Questao] {
        &self.questoes
    }

    /// A duração total, em segundos.
    pub fn duracao(&self) -> f64 {
        self.tempo.duracao()
    }

    /// A alternativa marcada na questão `i` (`None`: em branco ou fora da prova).
    pub fn resposta(&self, i: usize) -> Option<Letra> {
        self.respostas.get(i).copied().flatten()
    }

    /// A situação da questão `i` (`None`: fora da prova).
    pub fn situacao(&self, i: usize) -> Option<Situacao> {
        let marcada = *self.marcadas.get(i)?;
        Some(match (self.resposta(i).is_some(), marcada) {
            (false, false) => Situacao::EmBranco,
            (true, false) => Situacao::Respondida,
            (false, true) => Situacao::MarcadaEmBranco,
            (true, true) => Situacao::MarcadaRespondida,
        })
    }

    /// Quantas questões têm resposta.
    pub fn respondidas(&self) -> usize {
        self.respostas.iter().flatten().count()
    }

    pub fn pausada(&self) -> bool {
        self.tempo.pausada()
    }

    /// Quanto falta, em segundos (nunca negativo). Não mexe na prova.
    pub fn restante(&self, agora: f64) -> f64 {
        self.tempo.restante(agora)
    }

    /// O resultado, se a prova já acabou.
    pub fn resultado(&self) -> Option<&Resultado> {
        self.resultado.as_ref()
    }

    // ---- ações ----

    /// Marca a alternativa `letra` na questão `i` (troca a anterior).
    pub fn responder(&mut self, i: usize, letra: Letra, agora: f64) -> Result<(), ErroProva> {
        self.agir(agora)?;
        *self.resposta_mut(i)? = Some(letra);
        Ok(())
    }

    /// Apaga a resposta da questão `i`.
    pub fn limpar(&mut self, i: usize, agora: f64) -> Result<(), ErroProva> {
        self.agir(agora)?;
        *self.resposta_mut(i)? = None;
        Ok(())
    }

    /// Liga ou desliga "marcar para revisar" na questão `i`.
    pub fn marcar(&mut self, i: usize, agora: f64) -> Result<(), ErroProva> {
        self.agir(agora)?;
        let marcada = self.marcadas.get_mut(i).ok_or(ErroProva::ForaDaProva(i))?;
        *marcada = !*marcada;
        Ok(())
    }

    /// Congela o tempo. Pausar uma prova já pausada não faz nada.
    pub fn pausar(&mut self, agora: f64) -> Result<(), ErroProva> {
        let t = self.relogio_vivo(agora)?;
        self.tempo.pausar(t);
        Ok(())
    }

    /// Volta a contar o tempo. Retomar uma prova que não está pausada não faz nada.
    pub fn retomar(&mut self, agora: f64) -> Result<(), ErroProva> {
        let t = self.relogio_vivo(agora)?;
        self.tempo.retomar(t);
        Ok(())
    }

    /// Entrega a prova. Se o prazo já tinha acabado, ela se entrega por tempo esgotado e a chamada devolve
    /// [`ErroProva::Encerrada`] (o resultado está em [`Prova::resultado`]).
    pub fn entregar(&mut self, agora: f64) -> Result<Resultado, ErroProva> {
        let t = self.relogio_vivo(agora)?;
        let encerramento = self.tempo.entrega(t);
        Ok(self.encerrar(encerramento))
    }

    /// Chamada a cada quadro: se o tempo acabou, entrega a prova e devolve o resultado, **uma só vez**.
    pub fn atualizar(&mut self, agora: f64) -> Option<Resultado> {
        if self.resultado.is_some() {
            return None;
        }
        self.relogio_vivo(agora).err()?;
        self.resultado.clone()
    }

    // ---- por dentro ----

    /// Avança o relógio e entrega por tempo esgotado se for a hora. `Err(Encerrada)` se a prova já acabou (antes ou
    /// agora); senão devolve o instante seguro.
    fn relogio_vivo(&mut self, agora: f64) -> Result<f64, ErroProva> {
        if self.resultado.is_some() {
            return Err(ErroProva::Encerrada);
        }
        match self.tempo.avancar(agora) {
            Ok(t) => Ok(t),
            Err(encerramento) => {
                self.encerrar(encerramento);
                Err(ErroProva::Encerrada)
            }
        }
    }

    /// Como [`Prova::relogio_vivo`], e ainda recusa se a prova está pausada (a folha está escondida).
    fn agir(&mut self, agora: f64) -> Result<(), ErroProva> {
        self.relogio_vivo(agora)?;
        if self.pausada() {
            return Err(ErroProva::Pausada);
        }
        Ok(())
    }

    fn resposta_mut(&mut self, i: usize) -> Result<&mut Option<Letra>, ErroProva> {
        self.respostas.get_mut(i).ok_or(ErroProva::ForaDaProva(i))
    }

    fn encerrar(&mut self, encerramento: Encerramento) -> Resultado {
        let resultado = Resultado::de(self, encerramento);
        self.resultado = Some(resultado.clone());
        resultado
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Numero;
    use crate::banco::Estilo;
    use crate::teste_aux::{banco_minima, simulado_de_teste};
    use nota::texto_da_nota;

    const T0: f64 = 1000.0;

    fn obmep() -> Prova {
        Prova::simulado(&simulado_de_teste(Estilo::ObmepF1), T0).expect("simulado válido")
    }

    #[test]
    fn simulado_dura_o_tempo_oficial() {
        assert_eq!(obmep().duracao(), 9000.0);
        assert_eq!(obmep().questoes().len(), 20);
        let canguru = Prova::simulado(&simulado_de_teste(Estilo::Canguru), T0).unwrap();
        assert_eq!(canguru.duracao(), 6000.0);
        assert_eq!(canguru.questoes().len(), 24);
        assert_eq!(obmep().restante(T0), 9000.0);
        assert_eq!(obmep().restante(T0 + 600.0), 8400.0);
    }

    #[test]
    fn rejeita_lista_que_nao_e_simulado() {
        assert_eq!(
            Prova::simulado(&banco_minima(), T0).unwrap_err(),
            ErroProva::NaoESimulado
        );
    }

    #[test]
    fn rejeita_discursiva_no_treino() {
        let minima = banco_minima();
        let discursiva = minima.lista().questoes[1].clone();
        assert_eq!(discursiva.tipo(), TipoQuestao::Discursiva);
        let erro = Prova::treino(Estilo::ObmepF2, vec![discursiva.clone()], T0).unwrap_err();
        assert_eq!(
            erro,
            ErroProva::NaoObjetiva {
                questao: discursiva.id.clone()
            }
        );
        let objetiva = minima.lista().questoes[0].clone();
        assert_eq!(
            Prova::treino(Estilo::Canguru, vec![objetiva.clone()], T0).unwrap_err(),
            ErroProva::EstiloMisturado {
                questao: objetiva.id
            }
        );
        assert_eq!(
            Prova::treino(Estilo::ObmepF1, vec![], T0).unwrap_err(),
            ErroProva::SemQuestoes
        );
    }

    #[test]
    fn responder_limpar_e_marcar_mudam_a_situacao() {
        let mut p = obmep();
        assert_eq!(p.situacao(0), Some(Situacao::EmBranco));
        p.responder(0, Letra::B, T0 + 1.0).unwrap();
        assert_eq!(p.situacao(0), Some(Situacao::Respondida));
        assert_eq!(p.resposta(0), Some(Letra::B));
        p.responder(0, Letra::C, T0 + 2.0).unwrap();
        assert_eq!(p.resposta(0), Some(Letra::C));
        p.marcar(0, T0 + 3.0).unwrap();
        assert_eq!(p.situacao(0), Some(Situacao::MarcadaRespondida));
        p.limpar(0, T0 + 4.0).unwrap();
        assert_eq!(p.situacao(0), Some(Situacao::MarcadaEmBranco));
        p.marcar(0, T0 + 5.0).unwrap();
        assert_eq!(p.situacao(0), Some(Situacao::EmBranco));
        assert_eq!(p.respondidas(), 0);
        p.responder(3, Letra::A, T0 + 6.0).unwrap();
        assert_eq!(p.respondidas(), 1);
    }

    #[test]
    fn fora_da_prova() {
        let mut p = obmep();
        assert_eq!(
            p.responder(20, Letra::A, T0),
            Err(ErroProva::ForaDaProva(20))
        );
        assert_eq!(p.limpar(20, T0), Err(ErroProva::ForaDaProva(20)));
        assert_eq!(p.marcar(99, T0), Err(ErroProva::ForaDaProva(99)));
        assert_eq!(p.situacao(20), None);
        assert_eq!(p.resposta(20), None);
    }

    #[test]
    fn pausa_congela_o_relogio_e_bloqueia_respostas() {
        let mut p = obmep();
        p.responder(0, Letra::A, T0 + 100.0).unwrap();
        p.pausar(T0 + 200.0).unwrap();
        assert!(p.pausada());
        assert_eq!(p.restante(T0 + 800.0), 8800.0);
        assert_eq!(
            p.responder(1, Letra::A, T0 + 300.0),
            Err(ErroProva::Pausada)
        );
        assert_eq!(p.limpar(0, T0 + 300.0), Err(ErroProva::Pausada));
        assert_eq!(p.marcar(0, T0 + 300.0), Err(ErroProva::Pausada));
        assert_eq!(p.resposta(0), Some(Letra::A));
        p.pausar(T0 + 400.0).unwrap(); // já pausada: nada muda
        p.retomar(T0 + 800.0).unwrap(); // 600 s de pausa
        assert!(!p.pausada());
        assert_eq!(p.restante(T0 + 800.0), 8800.0);
        assert_eq!(p.restante(T0 + 900.0), 8700.0);
        p.responder(1, Letra::A, T0 + 900.0).unwrap();
        let r = p.entregar(T0 + 1000.0).unwrap();
        assert_eq!(r.pausas, 1);
        assert!(r.com_pausa());
        assert_eq!(r.segundos_usados, 400.0);
        assert_eq!(r.motivo, MotivoEntrega::Entregue);
    }

    #[test]
    fn pausa_nao_deixa_o_tempo_esgotar() {
        let mut p = obmep();
        p.pausar(T0 + 100.0).unwrap();
        assert!(p.atualizar(T0 + 100_000.0).is_none());
        assert!(p.resultado().is_none());
        assert_eq!(p.restante(T0 + 100_000.0), 8900.0);
        p.retomar(T0 + 100_000.0).unwrap();
        assert_eq!(p.restante(T0 + 100_000.0), 8900.0);
        let r = p
            .atualizar(T0 + 100_000.0 + 8900.0)
            .expect("o tempo acabou");
        assert_eq!(r.motivo, MotivoEntrega::TempoEsgotado);
        assert_eq!(r.pausas, 1);
    }

    #[test]
    fn entregar_pausada_nao_conta_a_pausa() {
        let mut p = obmep();
        p.pausar(T0 + 200.0).unwrap();
        let r = p.entregar(T0 + 5000.0).unwrap();
        assert_eq!(r.motivo, MotivoEntrega::Entregue);
        assert_eq!(r.segundos_usados, 200.0);
        assert_eq!(r.pausas, 1);
    }

    #[test]
    fn retomar_sem_pausa_nao_muda_nada() {
        let mut p = obmep();
        p.retomar(T0 + 300.0).unwrap();
        assert!(!p.pausada());
        assert_eq!(p.restante(T0 + 300.0), 8700.0);
        let r = p.entregar(T0 + 600.0).unwrap();
        assert_eq!((r.pausas, r.segundos_usados), (0, 600.0));
    }

    #[test]
    fn simulado_discursivo_nao_abre_como_prova_objetiva() {
        let obm = simulado_de_teste(Estilo::ObmepF2);
        assert_eq!(
            Prova::simulado(&obm, T0).unwrap_err(),
            ErroProva::NaoObjetiva {
                questao: obm.lista().questoes[0].id.clone()
            }
        );
    }

    #[test]
    fn tempo_esgotado_entrega_sozinha_uma_vez() {
        let mut p = obmep();
        p.responder(0, Letra::A, T0 + 10.0).unwrap();
        assert!(p.atualizar(T0 + 8999.0).is_none());
        let r = p.atualizar(T0 + 9000.0 + 17.0).expect("o tempo acabou");
        assert_eq!(r.motivo, MotivoEntrega::TempoEsgotado);
        assert_eq!(r.segundos_usados, 9000.0);
        assert_eq!(r.acertos(), 1);
        assert!(p.atualizar(T0 + 9100.0).is_none());
        assert_eq!(p.resultado(), Some(&r));
        assert_eq!(
            p.responder(1, Letra::A, T0 + 9100.0),
            Err(ErroProva::Encerrada)
        );
        assert_eq!(p.pausar(T0 + 9100.0), Err(ErroProva::Encerrada));
        assert_eq!(p.entregar(T0 + 9100.0), Err(ErroProva::Encerrada));
        assert_eq!(p.restante(T0 + 9100.0), 0.0);
    }

    #[test]
    fn acao_depois_do_prazo_entrega_e_recusa() {
        let mut p = obmep();
        assert_eq!(
            p.responder(0, Letra::A, T0 + 9001.0),
            Err(ErroProva::Encerrada)
        );
        assert_eq!(p.resultado().unwrap().motivo, MotivoEntrega::TempoEsgotado);
        assert_eq!(p.resultado().unwrap().acertos(), 0);
    }

    #[test]
    fn relogio_que_recua_ou_nan_nao_estraga() {
        let mut p = obmep();
        p.responder(0, Letra::A, T0 + 500.0).unwrap();
        assert_eq!(p.restante(T0 + 100.0), 8500.0);
        assert_eq!(p.restante(f64::NAN), 8500.0);
        p.responder(1, Letra::A, T0 + 100.0).unwrap();
        p.responder(2, Letra::A, f64::NAN).unwrap();
        assert_eq!(p.restante(f64::INFINITY), 8500.0);
        assert!(p.atualizar(f64::NAN).is_none());
    }

    #[test]
    fn texto_do_tempo_arredonda_para_cima() {
        assert_eq!(texto_do_tempo(9000.0), "2:30:00");
        assert_eq!(texto_do_tempo(6000.0), "1:40:00");
        assert_eq!(texto_do_tempo(0.2), "0:00:01");
        assert_eq!(texto_do_tempo(59.01), "0:01:00");
        assert_eq!(texto_do_tempo(0.0), "0:00:00");
        assert_eq!(texto_do_tempo(-3.0), "0:00:00");
        assert_eq!(texto_do_tempo(f64::NAN), "0:00:00");
    }

    #[test]
    fn resultado_por_questao_e_por_topico() {
        // simulado_de_teste: correta A, a B revela `e-ordem`, tópicos alternando a/b (índice par: a)
        let mut p = obmep();
        p.responder(0, Letra::A, T0).unwrap(); // certa, a
        p.responder(1, Letra::B, T0).unwrap(); // errada com erro previsto, b
        p.responder(2, Letra::C, T0).unwrap(); // errada sem erro previsto, a
        p.responder(3, Letra::A, T0).unwrap(); // certa, b
        let r = p.entregar(T0 + 60.0).unwrap();
        assert_eq!(r.questoes.len(), 20);
        assert_eq!(
            (r.acertos(), r.nota, r.nota_maxima),
            (2, Numero::ler("2").unwrap(), Numero::ler("20").unwrap())
        );
        assert_eq!(r.questoes[0].acerto, Acerto::Certo);
        assert_eq!(r.questoes[0].erro, None);
        assert_eq!(r.questoes[1].acerto, Acerto::Errado);
        assert_eq!(r.questoes[1].resposta, Some(Letra::B));
        assert_eq!(r.questoes[1].erro.as_deref(), Some("e-ordem"));
        assert_eq!(r.questoes[1].pontos, Numero::ler("0").unwrap());
        assert_eq!(r.questoes[2].erro, None);
        assert_eq!(r.questoes[4].acerto, Acerto::EmBranco);
        assert_eq!(r.questoes[4].resposta, None);
        assert_eq!(r.questoes[0].correta, Letra::A);
        assert_eq!(
            r.por_topico,
            vec![
                PorTopico {
                    topico: "topico-a".into(),
                    certas: 1,
                    total: 10
                },
                PorTopico {
                    topico: "topico-b".into(),
                    certas: 1,
                    total: 10
                },
            ]
        );
        assert_eq!(r.segundos_usados, 60.0);
        assert!(!r.com_pausa());
    }

    #[test]
    fn treino_do_canguru_nao_leva_o_bonus() {
        let lista = simulado_de_teste(Estilo::Canguru);
        let qs = lista.lista().questoes[..6].to_vec(); // 6 questões de 3 pontos
        let mut p = Prova::treino(Estilo::Canguru, qs, T0).unwrap();
        assert_eq!(p.duracao(), 25.0 * 60.0);
        p.responder(0, Letra::C, T0).unwrap();
        let r = p.entregar(T0 + 10.0).unwrap();
        assert_eq!(texto_da_nota(&r.nota), "-0,75");
        assert_eq!(texto_da_nota(&r.nota_maxima), "18");
        assert_eq!(r.modo, Modo::Treino);
    }
}
