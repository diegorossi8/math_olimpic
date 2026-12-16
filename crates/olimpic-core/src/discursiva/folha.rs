//! A folha da prova discursiva: a [`ProvaDiscursiva`] com o relógio ([`TempoDeProva`], o mesmo da objetiva), o texto
//! que o aluno digitou em cada item e a mensagem de cada campo. A tela desenha o campo e repassa cada mudança a
//! [`FolhaDiscursiva::digitar`]; a regra do campo mora aqui. **Fonte única** dessas regras.
//!
//! ```text
//! let mut folha = FolhaDiscursiva::simulado(&lista, agora)?;
//! folha.digitar(0, 0, " 12 ", agora)?;     // questão 0, item 0 (o `a`)
//! folha.entregar(agora)?;                  // ou folha.atualizar(agora) a cada quadro
//! folha.ver_solucao(0)?;
//! ```
//!
//! # O campo de resposta final
//!
//! Cada mudança do campo vai ao core ([`FolhaDiscursiva::digitar`]); o campo guarda **o que está escrito**:
//!
//! - texto **vazio** (ou só espaços): limpa a resposta e a mensagem;
//! - número **válido** (como na aula: `12`, `-3`, `3/4`, `0,75`, com a unidade da resposta): guarda a resposta;
//! - texto **inválido**: guarda o texto, **apaga a resposta anterior** (vale o que está escrito) e deixa a mensagem
//!   [`crate::avaliacao::ErroEntrada::mensagem`], que a tela mostra quando o campo não tem o foco.
//!
//! # Tempo
//!
//! Pausada, `digitar` é recusado ([`ErroProva::Pausada`]; a tela esconde a folha). Quando o tempo acaba a folha se
//! entrega sozinha ([`FolhaDiscursiva::atualizar`], ou qualquer ação: devolve [`ErroProva::Encerrada`], como a
//! [`crate::prova::Prova`]) e abre a autoavaliação. Depois de entregue o campo não aceita mais texto.

use super::{ErroDiscursiva, EtapaDiscursiva, Marca, ProvaDiscursiva, ResultadoDiscursivo};
use crate::banco::{Criterio, Estilo, Item, ListaValida, Questao, TipoCriterio};
use crate::prova::treino;
use crate::prova::{Encerramento, ErroProva, TempoDeProva};

/// Um critério de justificativa de uma questão, na ordem em que a correção o mostra.
#[derive(Debug, Clone, Copy)]
pub struct CriterioDaQuestao<'a> {
    pub item: &'a Item,
    /// O número do critério dentro do item, de 1, entre os de justificativa ("critério 2 do item a").
    pub numero: usize,
    pub criterio: &'a Criterio,
}

/// A prova discursiva com relógio e campos de texto.
#[derive(Debug, Clone)]
pub struct FolhaDiscursiva {
    prova: ProvaDiscursiva,
    tempo: TempoDeProva,
    /// Por questão e item: o que está escrito no campo.
    textos: Vec<Vec<String>>,
    /// Por questão e item: a mensagem do texto que não vale.
    mensagens: Vec<Vec<Option<String>>>,
    encerramento: Option<Encerramento>,
}

impl FolhaDiscursiva {
    /// A folha do simulado de uma lista discursiva, que começa em `inicio`; a duração é a oficial do estilo.
    pub fn simulado(lista: &ListaValida, inicio: f64) -> Result<FolhaDiscursiva, ErroDiscursiva> {
        Ok(FolhaDiscursiva::nova(
            ProvaDiscursiva::simulado(lista)?,
            inicio,
        ))
    }

    /// A folha de um treino com as `questoes` dadas (todas discursivas e do `estilo`), que começa em `inicio`; o
    /// tempo é o proporcional ao da prova oficial.
    pub fn treino(
        estilo: Estilo,
        questoes: Vec<Questao>,
        inicio: f64,
    ) -> Result<FolhaDiscursiva, ErroDiscursiva> {
        Ok(FolhaDiscursiva::nova(
            ProvaDiscursiva::treino(estilo, questoes)?,
            inicio,
        ))
    }

    /// A folha em branco da `prova`, com a duração do modo e do tamanho dela.
    fn nova(prova: ProvaDiscursiva, inicio: f64) -> FolhaDiscursiva {
        let duracao = treino::duracao(prova.estilo(), prova.modo(), prova.questoes().len());
        let itens: Vec<usize> = prova
            .questoes()
            .iter()
            .map(|q| q.discursiva().map_or(0, |d| d.itens.len()))
            .collect();
        FolhaDiscursiva {
            textos: itens.iter().map(|&n| vec![String::new(); n]).collect(),
            mensagens: itens.iter().map(|&n| vec![None; n]).collect(),
            prova,
            tempo: TempoDeProva::novo(duracao, inicio),
            encerramento: None,
        }
    }

    // ---- consultas ----

    /// A prova por baixo (respostas, conferência, marcas e resultado).
    pub fn prova(&self) -> &ProvaDiscursiva {
        &self.prova
    }

    pub fn etapa(&self) -> EtapaDiscursiva {
        self.prova.etapa()
    }

    /// Quanto falta, em segundos (nunca negativo). Não mexe na folha.
    pub fn restante(&self, agora: f64) -> f64 {
        self.tempo.restante(agora)
    }

    pub fn pausada(&self) -> bool {
        self.tempo.pausada()
    }

    /// Como o tempo terminou, se a prova já foi entregue (pelo aluno ou pelo tempo).
    pub fn encerramento(&self) -> Option<&Encerramento> {
        self.encerramento.as_ref()
    }

    /// O que está escrito no campo do item `item` (de 0) da questão `q` (de 0); vazio se não existe.
    pub fn texto(&self, q: usize, item: usize) -> &str {
        self.textos
            .get(q)
            .and_then(|t| t.get(item))
            .map_or("", String::as_str)
    }

    /// A mensagem do campo (o texto escrito não é um número), se há.
    pub fn mensagem(&self, q: usize, item: usize) -> Option<&str> {
        self.mensagens.get(q)?.get(item)?.as_deref()
    }

    /// Quantos campos têm texto que não é número (valem como em branco).
    pub fn invalidos(&self) -> usize {
        self.mensagens.iter().flatten().flatten().count()
    }

    /// Os critérios de justificativa da questão `q`, na ordem dos itens (os de resposta final são conferidos sozinhos).
    pub fn criterios_da_questao(&self, q: usize) -> Vec<CriterioDaQuestao<'_>> {
        let Some(rubrica) = self.prova.questoes().get(q).and_then(|q| q.discursiva()) else {
            return Vec::new();
        };
        rubrica
            .itens
            .iter()
            .flat_map(|item| {
                item.criterios
                    .iter()
                    .filter(|c| c.tipo == TipoCriterio::Justificativa)
                    .enumerate()
                    .map(move |(n, criterio)| CriterioDaQuestao {
                        item,
                        numero: n + 1,
                        criterio,
                    })
            })
            .collect()
    }

    /// Quantos critérios de justificativa da questão `q` ainda estão sem marca.
    pub fn pendentes_da_questao(&self, q: usize) -> usize {
        self.criterios_da_questao(q)
            .iter()
            .filter(|c| self.prova.marca(q, &c.criterio.id).is_none())
            .count()
    }

    // ---- ações: Resolvendo ----

    /// O aluno escreveu `texto` no campo do item `item` (de 0) da questão `q` (de 0). Ver as regras no doc do módulo.
    /// Item sem resposta final: [`ErroDiscursiva::SemRespostaFinal`].
    pub fn digitar(
        &mut self,
        q: usize,
        item: usize,
        texto: &str,
        agora: f64,
    ) -> Result<(), ErroDiscursiva> {
        self.agir(agora)?;
        let id = self.id_do_item(q, item)?;
        let resultado = if texto.trim().is_empty() {
            self.prova.limpar(q, &id)
        } else {
            self.prova.responder(q, &id, texto)
        };
        let mensagem = match resultado {
            Ok(()) => None,
            Err(ErroDiscursiva::Entrada(e)) => {
                // Vale o que está escrito: a resposta anterior não sobrevive a um texto que não é número.
                self.prova.limpar(q, &id)?;
                Some(e.mensagem(texto))
            }
            Err(e) => return Err(e),
        };
        self.textos[q][item] = texto.to_string();
        self.mensagens[q][item] = mensagem;
        Ok(())
    }

    /// Congela o tempo (a folha se esconde).
    pub fn pausar(&mut self, agora: f64) -> Result<(), ErroDiscursiva> {
        let t = self.vivo(agora)?;
        self.tempo.pausar(t);
        Ok(())
    }

    /// Volta a contar o tempo.
    pub fn retomar(&mut self, agora: f64) -> Result<(), ErroDiscursiva> {
        let t = self.vivo(agora)?;
        self.tempo.retomar(t);
        Ok(())
    }

    /// Entrega a prova: confere as respostas finais e abre a autoavaliação. Se o prazo já tinha acabado, ela se
    /// entrega por tempo esgotado e a chamada devolve [`ErroProva::Encerrada`].
    pub fn entregar(&mut self, agora: f64) -> Result<(), ErroDiscursiva> {
        let t = self.vivo(agora)?;
        let encerramento = self.tempo.entrega(t);
        self.encerrar(encerramento)
    }

    /// Chamada a cada quadro: `true` na vez em que o tempo acaba e a prova se entrega sozinha.
    pub fn atualizar(&mut self, agora: f64) -> bool {
        self.encerramento.is_none() && self.vivo(agora).is_err()
    }

    // ---- ações: Autoavaliação (delegam à prova) ----

    /// Libera os critérios da questão `q`.
    pub fn ver_solucao(&mut self, q: usize) -> Result<(), ErroDiscursiva> {
        self.prova.ver_solucao(q)
    }

    pub fn marcar(&mut self, q: usize, criterio: &str, marca: Marca) -> Result<(), ErroDiscursiva> {
        self.prova.marcar(q, criterio, marca)
    }

    pub fn desmarcar(&mut self, q: usize, criterio: &str) -> Result<(), ErroDiscursiva> {
        self.prova.desmarcar(q, criterio)
    }

    /// Conclui a autoavaliação e calcula o resultado (critérios pendentes valem 0).
    pub fn concluir(&mut self) -> Result<ResultadoDiscursivo, ErroDiscursiva> {
        self.prova.concluir()
    }

    // ---- por dentro ----

    /// Avança o relógio; se o tempo acabou, entrega a prova e devolve `Err(Encerrada)`. Depois de entregue, a ação
    /// está fora da etapa.
    fn vivo(&mut self, agora: f64) -> Result<f64, ErroDiscursiva> {
        if self.encerramento.is_some() {
            return Err(ErroDiscursiva::ForaDaEtapa {
                atual: self.prova.etapa(),
            });
        }
        match self.tempo.avancar(agora) {
            Ok(t) => Ok(t),
            Err(encerramento) => {
                self.encerrar(encerramento)?;
                Err(ErroProva::Encerrada.into())
            }
        }
    }

    /// Como [`FolhaDiscursiva::vivo`], e ainda recusa se a folha está pausada.
    fn agir(&mut self, agora: f64) -> Result<(), ErroDiscursiva> {
        self.vivo(agora)?;
        if self.tempo.pausada() {
            return Err(ErroProva::Pausada.into());
        }
        Ok(())
    }

    fn encerrar(&mut self, encerramento: Encerramento) -> Result<(), ErroDiscursiva> {
        self.prova.entregar()?;
        self.encerramento = Some(encerramento);
        Ok(())
    }

    /// O id do item `item` (de 0) da questão `q`.
    fn id_do_item(&self, q: usize, item: usize) -> Result<String, ErroDiscursiva> {
        let rubrica = self
            .prova
            .questoes()
            .get(q)
            .ok_or(ErroProva::ForaDaProva(q))?
            .discursiva()
            .ok_or(ErroProva::ForaDaProva(q))?;
        rubrica
            .itens
            .get(item)
            .map(|i| i.id.clone())
            .ok_or_else(|| ErroDiscursiva::ItemInexistente {
                questao: q,
                item: item.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avaliacao::ErroEntrada;
    use crate::banco::Estilo;
    use crate::discursiva::RespostaConferida;
    use crate::discursiva::resultado::SituacaoCriterio;
    use crate::prova::MotivoEntrega;
    use crate::teste_aux::simulado_de_teste;

    const T0: f64 = 1000.0;

    fn folha() -> FolhaDiscursiva {
        FolhaDiscursiva::simulado(&simulado_de_teste(Estilo::ObmepF2), T0).expect("abre")
    }

    #[test]
    fn simulado_dura_o_tempo_oficial() {
        let segundos = |e: Estilo| {
            let f = FolhaDiscursiva::simulado(&simulado_de_teste(e), T0).unwrap();
            f.restante(T0)
        };
        assert_eq!(segundos(Estilo::ObmepF2), 10800.0);
        assert_eq!(segundos(Estilo::Obm), 16200.0);
        assert_eq!(segundos(Estilo::Opm), 16200.0);
        assert_eq!(folha().restante(T0 + 61.0), 10800.0 - 61.0);
    }

    #[test]
    fn treino_discursivo_dura_o_proporcional() {
        let treino = |e: Estilo, n: usize| {
            let lista = simulado_de_teste(e);
            let questoes = lista.lista().questoes[..n].to_vec();
            FolhaDiscursiva::treino(e, questoes, T0).expect("abre")
        };
        assert_eq!(treino(Estilo::Obm, 2).restante(T0), 6480.0);
        assert_eq!(treino(Estilo::Opm, 2).restante(T0), 4680.0);
        assert_eq!(
            treino(Estilo::Opm, 2).prova().modo(),
            crate::prova::Modo::Treino
        );
    }

    #[test]
    fn digitar_le_guarda_e_limpa() {
        let mut f = folha();
        f.digitar(0, 0, " 12 ", T0 + 1.0).unwrap();
        assert_eq!(f.texto(0, 0), " 12 ");
        assert_eq!(f.mensagem(0, 0), None);
        let dada = f.prova().resposta(0, "a").expect("a resposta foi guardada");
        assert!(matches!(
            dada,
            crate::avaliacao::RespostaDada::Numero { valor, .. } if valor.to_string() == "12"
        ));
        // Texto que não é número: guarda o texto, apaga a resposta e deixa a mensagem.
        f.digitar(0, 0, "abc", T0 + 2.0).unwrap();
        assert_eq!(f.texto(0, 0), "abc");
        assert!(f.prova().resposta(0, "a").is_none());
        assert_eq!(
            f.mensagem(0, 0),
            Some(ErroEntrada::NaoENumero.mensagem("abc").as_str())
        );
        assert_eq!(f.invalidos(), 1);
        // Corrigido: a mensagem some.
        f.digitar(0, 0, "36", T0 + 3.0).unwrap();
        assert_eq!(f.mensagem(0, 0), None);
        assert_eq!(f.invalidos(), 0);
        assert!(f.prova().resposta(0, "a").is_some());
        // Vazio limpa tudo, também depois de um texto inválido.
        f.digitar(0, 0, "x", T0 + 4.0).unwrap();
        f.digitar(0, 0, "", T0 + 5.0).unwrap();
        assert_eq!((f.texto(0, 0), f.mensagem(0, 0)), ("", None));
        assert!(f.prova().resposta(0, "a").is_none());
        f.digitar(0, 0, "7", T0 + 6.0).unwrap();
        f.digitar(0, 0, "   ", T0 + 7.0).unwrap();
        assert!(f.prova().resposta(0, "a").is_none());
        assert_eq!(f.mensagem(0, 0), None);
        // Item sem resposta final e item que não existe.
        assert_eq!(
            f.digitar(0, 1, "5", T0 + 8.0),
            Err(ErroDiscursiva::SemRespostaFinal { item: "b".into() })
        );
        assert!(matches!(
            f.digitar(0, 9, "5", T0 + 9.0),
            Err(ErroDiscursiva::ItemInexistente { .. })
        ));
        assert!(matches!(
            f.digitar(99, 0, "5", T0 + 9.0),
            Err(ErroDiscursiva::Prova(ErroProva::ForaDaProva(99)))
        ));
        assert_eq!(f.texto(99, 0), "");
    }

    #[test]
    fn pausada_recusa_digitar() {
        let mut f = folha();
        f.digitar(0, 0, "12", T0 + 1.0).unwrap();
        f.pausar(T0 + 2.0).unwrap();
        assert!(f.pausada());
        assert_eq!(
            f.digitar(0, 0, "99", T0 + 3.0),
            Err(ErroDiscursiva::Prova(ErroProva::Pausada))
        );
        assert_eq!(f.texto(0, 0), "12", "a recusa não mexe no texto");
        f.retomar(T0 + 600.0).unwrap();
        f.digitar(0, 0, "99", T0 + 601.0).unwrap();
        assert_eq!(f.texto(0, 0), "99");
    }

    #[test]
    fn tempo_esgotado_entrega_e_abre_a_autoavaliacao() {
        let mut f = folha();
        f.digitar(0, 0, "12", T0 + 1.0).unwrap();
        assert!(!f.atualizar(T0 + 10799.0));
        assert_eq!(f.etapa(), EtapaDiscursiva::Resolvendo);
        assert!(
            f.atualizar(T0 + 10800.0),
            "true na vez em que o tempo acaba"
        );
        assert!(!f.atualizar(T0 + 10801.0), "e só nessa vez");
        assert_eq!(f.etapa(), EtapaDiscursiva::Autoavaliacao);
        let e = f.encerramento().expect("encerrada");
        assert_eq!(e.motivo, MotivoEntrega::TempoEsgotado);
        assert_eq!(e.segundos_usados, 10800.0);
        // A resposta que já estava lá foi conferida.
        assert_eq!(
            f.prova().conferencia(0, "a"),
            Some(&RespostaConferida {
                situacao: SituacaoCriterio::Cumprido,
                erro: None
            })
        );
    }

    #[test]
    fn acao_depois_do_prazo_entrega_e_recusa() {
        let mut f = folha();
        assert_eq!(
            f.digitar(0, 0, "12", T0 + 20000.0),
            Err(ErroDiscursiva::Prova(ErroProva::Encerrada))
        );
        assert_eq!(f.etapa(), EtapaDiscursiva::Autoavaliacao);
        assert!(
            f.prova().resposta(0, "a").is_none(),
            "a resposta tardia não vale"
        );
        assert_eq!(f.texto(0, 0), "");
    }

    #[test]
    fn entregar_registra_tempo_e_pausas() {
        let mut f = folha();
        f.digitar(0, 0, "36", T0 + 10.0).unwrap();
        f.pausar(T0 + 100.0).unwrap();
        f.retomar(T0 + 400.0).unwrap();
        f.entregar(T0 + 460.0).unwrap();
        let e = f.encerramento().expect("encerrada");
        assert_eq!(e.motivo, MotivoEntrega::Entregue);
        assert_eq!(e.segundos_usados, 160.0, "sem os 300 s de pausa");
        assert_eq!(e.pausas, 1);
        assert_eq!(f.etapa(), EtapaDiscursiva::Autoavaliacao);
        // A conferência revela o erro previsto da resposta 36.
        let c = f.prova().conferencia(0, "a").expect("conferida");
        assert_eq!(c.situacao, SituacaoCriterio::NaoCumprido);
        assert_eq!(c.erro.as_deref(), Some("e-x"));
    }

    #[test]
    fn depois_de_entregar_nao_digita() {
        let mut f = folha();
        f.entregar(T0 + 5.0).unwrap();
        assert_eq!(
            f.digitar(0, 0, "12", T0 + 6.0),
            Err(ErroDiscursiva::ForaDaEtapa {
                atual: EtapaDiscursiva::Autoavaliacao
            })
        );
        assert!(f.pausar(T0 + 7.0).is_err());
        assert!(f.entregar(T0 + 8.0).is_err());
        assert!(!f.atualizar(T0 + 99999.0), "já entregue: nada a fazer");
    }

    #[test]
    fn criterios_da_questao_numeram_dentro_do_item() {
        let f = folha();
        let criterios = f.criterios_da_questao(0);
        let ids: Vec<(&str, usize, &str)> = criterios
            .iter()
            .map(|c| (c.item.id.as_str(), c.numero, c.criterio.id.as_str()))
            .collect();
        assert_eq!(ids, [("a", 1, "a-conta"), ("b", 1, "b-prova")]);
        assert_eq!(f.pendentes_da_questao(0), 2);
        assert!(f.criterios_da_questao(99).is_empty());
    }

    #[test]
    fn autoavaliacao_delega_a_prova() {
        let mut f = folha();
        f.entregar(T0 + 1.0).unwrap();
        assert!(
            f.marcar(0, "a-conta", Marca::Cumprido).is_err(),
            "sem ver a solução"
        );
        f.ver_solucao(0).unwrap();
        f.marcar(0, "a-conta", Marca::Cumprido).unwrap();
        assert_eq!(f.pendentes_da_questao(0), 1);
        f.desmarcar(0, "a-conta").unwrap();
        assert_eq!(f.pendentes_da_questao(0), 2);
        f.marcar(0, "a-conta", Marca::NaoCumprido).unwrap();
        let r = f.concluir().unwrap();
        assert_eq!(r.pendentes, f.prova().pendentes());
        assert_eq!(f.etapa(), EtapaDiscursiva::Concluida);
    }
}
