//! A sala de prova: a máquina das etapas que o aluno percorre, do "Provas e simulados" ao resultado. Só estado e
//! regras; a tela chama as ações e desenha a [`VisaoSalaDeProva`].
//!
//! ```text
//! Escolha ──escolher(i)──► Capa(i) ──comecar──► Folha ──confirmar(entrega) ou tempo esgotado──► Resultado   (objetiva)
//!    ▲  │                    │ voltar              │
//!    │  │                    └─────────────┐       └──► Correcao ──confirmar(conclusão)──► Resultado     (discursiva)
//!    │  ├─escolher_treino(i)─► CapaDoTreino ─comecar_treino─► Folha (a mesma)
//!    │  └─abrir_historico────► Historico        │ voltar
//!    └──────────────────────────────────────────┘
//!                                  pedir_saida + confirmar (na folha e na correção) ► Some(Saida::Fechar)
//! ```
//!
//! # Regras
//!
//! - **Uma sala só:** [`SalaDeProva::nova`] guarda **todos** os simulados do banco (objetivos e discursivos), na ordem
//!   do banco; a lista mínima (que não é simulado) fica de fora. [`SalaDeProva::comecar`] abre a prova pelo tipo do
//!   estilo: [`ProvaAberta::Objetiva`] ([`Prova`]) ou [`ProvaAberta::Discursiva`] ([`FolhaDiscursiva`]).
//! - **Relógio:** `agora: f64` entra em toda ação que mexe na prova; nada aqui lê o relógio do sistema.
//! - **Saída:** na escolha, na capa e no resultado, sair é imediato ([`SalaDeProva::pedir_saida`] devolve `true`); na
//!   folha e na correção abre a confirmação (a prova ou a correção em andamento será perdida). Entregar e concluir a
//!   correção também pedem confirmação.
//! - **Tempo esgotado:** [`SalaDeProva::atualizar`], a cada quadro, entrega a prova quando o tempo acaba, vai ao
//!   resultado (objetiva) ou à correção (discursiva) e descarta a confirmação aberta. Toda ação confere o mesmo.
//! - **Pausada:** a folha está escondida, então responder, digitar, limpar, marcar e navegar não fazem nada.
//! - **Correção** (só discursiva, sem relógio): o aluno navega pelas questões, abre a solução comentada de cada uma
//!   e marca cada critério de justificativa; marcar de novo a mesma marca a desfaz. "Concluir a correção" pede
//!   confirmação com o aviso dos critérios pendentes.
//! - **Treino:** a escolha lista um treino por estilo que tem questão no banco ([`SalaDeProva::treinos`]). Na capa do
//!   treino o aluno escolhe o tópico (ou todos) e um dos tamanhos de [`crate::prova::treino::quantidades`]; ao abrir
//!   ficam todos os tópicos e o menor tamanho, e trocar o tópico volta ao menor tamanho que cabe nele.
//!   [`SalaDeProva::comecar_treino`] sorteia as questões com a semente que o app passa e abre a mesma folha do simulado
//!   (objetiva ou discursiva, pelo tipo do estilo), com o tempo proporcional.
//! - **Conclusão única:** ao entrar em [`Etapa::Resultado`] (entregue, tempo esgotado ou correção concluída) a sala
//!   guarda **uma** conclusão pendente; [`SalaDeProva::tomar_conclusao`] a entrega **uma vez só** por prova, com os
//!   erros para o caderno **e** o registro do histórico de provas. Sair da correção sem concluir não conclui nada.
//! - **Histórico:** [`SalaDeProva::abrir_historico`] mostra o histórico que o app passa, da mais recente para a mais
//!   antiga; a lista é montada ao abrir (o histórico não muda enquanto o aluno a lê) e cada prova abre como as
//!   questões do resultado.
//! - **Erros do core** (`Pausada`, `Encerrada`, `ForaDaProva`, `ForaDaEtapa`) viram "nada acontece": a tela já esconde
//!   o que não vale, e uma tecla apertada fora de hora não pode quebrar nada.

use std::sync::Arc;

use super::treino::{
    PedidoTreino, questoes_disponiveis, sortear, tamanhos_do_treino, topicos_disponiveis,
};
use super::visao::{
    VisaoEtapa, VisaoSalaDeProva, confirmacao_de_entrega, confirmacao_de_saida, visao_capa,
    visao_capa_do_treino, visao_escolha, visao_folha, visao_resultado,
};
use super::{Modo, Prova};
use crate::alunos::Aluno;
use crate::aula::Letra;
use crate::banco::{Estilo, ListaValida, TipoQuestao};
use crate::caderno::{
    NovoErro, ProvaFeita, erros_da_prova_discursiva, erros_da_prova_objetiva, titulo_do_treino,
};
use crate::curriculo::MapaValido;
use crate::data::Data;
use crate::discursiva::visao::{
    confirmacao_de_conclusao, confirmacao_de_entrega_discursiva, confirmacao_de_saida_da_correcao,
    visao_correcao, visao_folha_discursiva, visao_resultado_discursivo,
};
use crate::discursiva::{EtapaDiscursiva, FolhaDiscursiva, Marca};
use crate::historico::{
    HistoricoDeProvas, RegistroDeProva, VisaoHistorico, visao as visao_do_historico,
};

/// Onde a sala de prova está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etapa {
    /// A lista de simulados.
    Escolha,
    /// A capa do simulado de índice `i` (na lista de [`SalaDeProva::simulados`]).
    Capa(usize),
    /// A capa do treino: tópico e tamanho a escolher.
    CapaDoTreino,
    /// A lista das provas já feitas.
    Historico,
    /// A prova em andamento.
    Folha,
    /// A autoavaliação da prova discursiva entregue.
    Correcao,
    /// O resultado da prova entregue (objetiva) ou da correção concluída (discursiva).
    Resultado,
}

/// O que o aluno tem de confirmar na folha e na correção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmacao {
    Entregar,
    Sair,
    /// Concluir a correção da prova discursiva.
    Concluir,
}

/// O que a sala pede à tela depois de uma confirmação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saida {
    /// Fechar a sala de prova e voltar à sala de aula.
    Fechar,
}

/// A prova que a sala abriu: objetiva ou discursiva.
#[derive(Debug, Clone)]
pub enum ProvaAberta {
    Objetiva(Prova),
    Discursiva(FolhaDiscursiva),
}

impl ProvaAberta {
    fn total(&self) -> usize {
        match self {
            ProvaAberta::Objetiva(p) => p.questoes().len(),
            ProvaAberta::Discursiva(f) => f.prova().questoes().len(),
        }
    }

    fn pausada(&self) -> bool {
        match self {
            ProvaAberta::Objetiva(p) => p.pausada(),
            ProvaAberta::Discursiva(f) => f.pausada(),
        }
    }
}

/// O que a sala abriu: o simulado de índice `i` em [`SalaDeProva::simulados`], ou um treino.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AbertaDe {
    Simulado(usize),
    Treino(PedidoTreino),
}

/// O que a prova concluída deixa: os erros para o caderno e o registro para o histórico.
#[derive(Debug, Clone, PartialEq)]
pub struct Conclusao {
    pub erros: Vec<NovoErro>,
    pub registro: RegistroDeProva,
}

/// A sala de prova.
#[derive(Debug, Clone)]
pub struct SalaDeProva {
    banco: Arc<[ListaValida]>,
    /// Os índices, no `banco`, dos simulados.
    simulados: Vec<usize>,
    etapa: Etapa,
    prova: Option<ProvaAberta>,
    /// A questão da folha ou da correção (de 0).
    atual: usize,
    confirmacao: Option<Confirmacao>,
    /// A questão aberta no resultado (de 0).
    aberto: Option<usize>,
    /// O que a prova aberta é (o simulado ou o treino), para a identidade do caderno e do histórico.
    aberta: Option<AbertaDe>,
    /// O treino que a capa do treino monta (estilo, tópico e tamanho).
    treino: Option<PedidoTreino>,
    /// A tela do histórico, montada quando o aluno a abre.
    historico: Option<VisaoHistorico>,
    /// A prova chegou ao resultado e a conclusão dela ainda não foi tomada.
    conclusao_pendente: bool,
}

impl SalaDeProva {
    /// A sala na escolha, com os simulados de `banco`.
    pub fn nova(banco: Arc<[ListaValida]>) -> Self {
        let simulados = banco
            .iter()
            .enumerate()
            .filter(|(_, l)| l.lista().simulado.is_some())
            .map(|(i, _)| i)
            .collect();
        Self {
            banco,
            simulados,
            etapa: Etapa::Escolha,
            prova: None,
            atual: 0,
            confirmacao: None,
            aberto: None,
            aberta: None,
            treino: None,
            historico: None,
            conclusao_pendente: false,
        }
    }

    // ---- consultas ----

    pub fn etapa(&self) -> Etapa {
        self.etapa
    }

    /// Os simulados que a escolha lista, na ordem do banco.
    pub fn simulados(&self) -> Vec<&ListaValida> {
        self.simulados.iter().map(|&i| &self.banco[i]).collect()
    }

    /// Os estilos que têm treino: os que têm ao menos uma questão do tipo deles no banco, na ordem de
    /// [`Estilo::TODOS`].
    pub fn treinos(&self) -> Vec<Estilo> {
        Estilo::TODOS
            .into_iter()
            .filter(|&e| !questoes_disponiveis(&self.banco, e, None).is_empty())
            .collect()
    }

    /// O treino que a capa do treino está montando.
    pub fn treino(&self) -> Option<&PedidoTreino> {
        self.treino.as_ref()
    }

    /// A prova objetiva em andamento ou já entregue (`None` antes de começar e na prova discursiva).
    pub fn prova(&self) -> Option<&Prova> {
        match self.prova.as_ref()? {
            ProvaAberta::Objetiva(p) => Some(p),
            ProvaAberta::Discursiva(_) => None,
        }
    }

    /// A prova discursiva em andamento, em correção ou concluída (`None` antes de começar e na prova objetiva).
    pub fn folha_discursiva(&self) -> Option<&FolhaDiscursiva> {
        match self.prova.as_ref()? {
            ProvaAberta::Discursiva(f) => Some(f),
            ProvaAberta::Objetiva(_) => None,
        }
    }

    /// A questão da folha ou da correção (de 0).
    pub fn atual(&self) -> usize {
        self.atual
    }

    pub fn confirmacao(&self) -> Option<Confirmacao> {
        self.confirmacao
    }

    /// A prova está pausada (a folha fica escondida).
    pub fn pausada(&self) -> bool {
        self.prova.as_ref().is_some_and(ProvaAberta::pausada)
    }

    fn simulado(&self, i: usize) -> Option<&ListaValida> {
        self.simulados.get(i).map(|&j| &self.banco[j])
    }

    /// A prova objetiva, se a folha está aberta e a prova não está pausada: só então uma ação do aluno vale.
    fn folha_viva(&mut self) -> Option<&mut Prova> {
        if self.etapa != Etapa::Folha {
            return None;
        }
        match self.prova.as_mut()? {
            ProvaAberta::Objetiva(p) if !p.pausada() => Some(p),
            _ => None,
        }
    }

    /// A folha discursiva, se está aberta e não pausada.
    fn folha_discursiva_viva(&mut self) -> Option<&mut FolhaDiscursiva> {
        if self.etapa != Etapa::Folha {
            return None;
        }
        match self.prova.as_mut()? {
            ProvaAberta::Discursiva(f) if !f.pausada() => Some(f),
            _ => None,
        }
    }

    /// A prova discursiva, se a correção está aberta.
    fn correcao_aberta(&mut self) -> Option<&mut FolhaDiscursiva> {
        if self.etapa != Etapa::Correcao {
            return None;
        }
        match self.prova.as_mut()? {
            ProvaAberta::Discursiva(f) => Some(f),
            ProvaAberta::Objetiva(_) => None,
        }
    }

    /// Dá para trocar o aluno em foco: só com a escolha na tela (depois, a prova já é de quem a começou).
    pub fn aceita_trocar_aluno(&self) -> bool {
        self.etapa == Etapa::Escolha
    }

    // ---- ações ----

    /// Abre a capa do simulado `i` (a partir da escolha).
    pub fn escolher(&mut self, i: usize) {
        if self.etapa == Etapa::Escolha && i < self.simulados.len() {
            self.etapa = Etapa::Capa(i);
        }
    }

    /// Abre a capa do treino do `i`-ésimo estilo de [`SalaDeProva::treinos`] (a partir da escolha): todos os tópicos
    /// e o menor tamanho.
    pub fn escolher_treino(&mut self, i: usize) {
        if self.etapa != Etapa::Escolha {
            return;
        }
        let Some(estilo) = self.treinos().get(i).copied() else {
            return;
        };
        let Some(quantidade) = self.menor_tamanho(estilo, None) else {
            return;
        };
        self.treino = Some(PedidoTreino {
            estilo,
            topico: None,
            quantidade,
        });
        self.etapa = Etapa::CapaDoTreino;
    }

    /// Na capa do treino, escolhe o tópico `i` de [`topicos_disponiveis`] (`None`: todos); volta ao menor tamanho que
    /// cabe nele. Índice que não existe não muda nada.
    pub fn escolher_topico(&mut self, i: Option<usize>) {
        let Some(pedido) = self
            .treino
            .as_ref()
            .filter(|_| self.etapa == Etapa::CapaDoTreino)
        else {
            return;
        };
        let estilo = pedido.estilo;
        let topico = match i {
            None => None,
            Some(i) => match topicos_disponiveis(&self.banco, estilo).into_iter().nth(i) {
                Some((topico, _)) => Some(topico),
                None => return,
            },
        };
        let Some(quantidade) = self.menor_tamanho(estilo, topico.as_deref()) else {
            return;
        };
        self.treino = Some(PedidoTreino {
            estilo,
            topico,
            quantidade,
        });
    }

    /// Na capa do treino, escolhe o tamanho `i` (de [`tamanhos_do_treino`], para o tópico escolhido). Índice que não
    /// existe não muda nada.
    pub fn escolher_quantidade(&mut self, i: usize) {
        let Some(pedido) = self
            .treino
            .as_mut()
            .filter(|_| self.etapa == Etapa::CapaDoTreino)
        else {
            return;
        };
        let tamanhos = tamanhos_do_treino(&self.banco, pedido.estilo, pedido.topico.as_deref());
        if let Some(&n) = tamanhos.get(i) {
            pedido.quantidade = n;
        }
    }

    fn menor_tamanho(&self, estilo: Estilo, topico: Option<&str>) -> Option<usize> {
        tamanhos_do_treino(&self.banco, estilo, topico)
            .first()
            .copied()
    }

    /// Da escolha, abre o histórico: `historico` é o que o app guardou (do aluno em foco, de nome `nome_do_aluno` hoje);
    /// `mapa` dá o nome dos tópicos. A lista fica
    /// como estava neste instante.
    pub fn abrir_historico(
        &mut self,
        historico: &HistoricoDeProvas,
        nome_do_aluno: &str,
        mapa: &MapaValido,
    ) {
        if self.etapa == Etapa::Escolha {
            self.historico = Some(visao_do_historico(historico, mapa, nome_do_aluno));
            self.aberto = None;
            self.etapa = Etapa::Historico;
        }
    }

    /// Da capa, da capa do treino, do histórico ou do resultado, de volta à escolha (do resultado a prova entregue se
    /// despede: o aluno escolhe outro simulado).
    pub fn voltar(&mut self) {
        match self.etapa {
            Etapa::Capa(_) => self.etapa = Etapa::Escolha,
            Etapa::CapaDoTreino => {
                self.treino = None;
                self.etapa = Etapa::Escolha;
            }
            Etapa::Historico => {
                self.historico = None;
                self.aberto = None;
                self.etapa = Etapa::Escolha;
            }
            Etapa::Resultado => {
                self.prova = None;
                self.aberto = None;
                self.etapa = Etapa::Escolha;
            }
            Etapa::Escolha | Etapa::Folha | Etapa::Correcao => {}
        }
    }

    /// Começa o simulado da capa: o relógio dele parte de `agora`. A prova é objetiva ou discursiva conforme o tipo
    /// do estilo do simulado.
    pub fn comecar(&mut self, agora: f64) {
        let Etapa::Capa(i) = self.etapa else {
            return;
        };
        let Some(lista) = self.simulado(i) else {
            return;
        };
        let discursiva = lista
            .lista()
            .simulado
            .is_some_and(|e| e.formato().tipo == TipoQuestao::Discursiva);
        let aberta = if discursiva {
            FolhaDiscursiva::simulado(lista, agora)
                .ok()
                .map(ProvaAberta::Discursiva)
        } else {
            Prova::simulado(lista, agora)
                .ok()
                .map(ProvaAberta::Objetiva)
        };
        if let Some(aberta) = aberta {
            self.abrir_folha(aberta, AbertaDe::Simulado(i));
        }
    }

    /// Começa o treino da capa: sorteia as questões com `semente` (a mesma semente dá o mesmo treino) e o relógio parte
    /// de `agora`, com o tempo proporcional. A prova é objetiva ou discursiva conforme o tipo do estilo.
    pub fn comecar_treino(&mut self, agora: f64, semente: u64) {
        let (Etapa::CapaDoTreino, Some(pedido)) = (self.etapa, self.treino.clone()) else {
            return;
        };
        let Ok(questoes) = sortear(&self.banco, &pedido, semente) else {
            return;
        };
        let aberta = match pedido.estilo.formato().tipo {
            TipoQuestao::Discursiva => FolhaDiscursiva::treino(pedido.estilo, questoes, agora)
                .ok()
                .map(ProvaAberta::Discursiva),
            TipoQuestao::Objetiva => Prova::treino(pedido.estilo, questoes, agora)
                .ok()
                .map(ProvaAberta::Objetiva),
        };
        if let Some(aberta) = aberta {
            self.abrir_folha(aberta, AbertaDe::Treino(pedido));
        }
    }

    /// Põe `prova` na folha: o simulado e o treino começam do mesmo jeito.
    fn abrir_folha(&mut self, prova: ProvaAberta, de: AbertaDe) {
        self.prova = Some(prova);
        self.aberta = Some(de);
        self.treino = None;
        self.conclusao_pendente = false;
        self.atual = 0;
        self.confirmacao = None;
        self.aberto = None;
        self.etapa = Etapa::Folha;
    }

    /// Vai à questão `i` (de 0), se existe: na folha não pausada e na correção.
    pub fn ir_para(&mut self, i: usize) {
        let navega = match self.etapa {
            Etapa::Folha => !self.pausada(),
            Etapa::Correcao => true,
            _ => false,
        };
        let total = self.prova.as_ref().map_or(0, ProvaAberta::total);
        if navega && i < total {
            self.atual = i;
        }
    }

    pub fn anterior(&mut self) {
        self.ir_para(self.atual.saturating_sub(1));
    }

    pub fn proxima(&mut self) {
        self.ir_para(self.atual + 1);
    }

    /// Marca a alternativa `letra` na questão atual (só na prova objetiva).
    pub fn responder(&mut self, letra: Letra, agora: f64) {
        let atual = self.atual;
        if let Some(p) = self.folha_viva() {
            let _ = p.responder(atual, letra, agora);
        }
        self.conferir_fim();
    }

    /// Apaga a resposta da questão atual (só na prova objetiva).
    pub fn limpar(&mut self, agora: f64) {
        let atual = self.atual;
        if let Some(p) = self.folha_viva() {
            let _ = p.limpar(atual, agora);
        }
        self.conferir_fim();
    }

    /// Liga ou desliga "marcar para revisar" na questão atual (só na prova objetiva).
    pub fn marcar(&mut self, agora: f64) {
        let atual = self.atual;
        if let Some(p) = self.folha_viva() {
            let _ = p.marcar(atual, agora);
        }
        self.conferir_fim();
    }

    /// O aluno escreveu `texto` no campo do item `item` (de 0) da questão atual da prova discursiva.
    pub fn digitar(&mut self, item: usize, texto: &str, agora: f64) {
        let atual = self.atual;
        if let Some(f) = self.folha_discursiva_viva() {
            let _ = f.digitar(atual, item, texto, agora);
        }
        self.conferir_fim();
    }

    /// Congela o tempo (a folha se esconde).
    pub fn pausar(&mut self, agora: f64) {
        if self.etapa == Etapa::Folha {
            match self.prova.as_mut() {
                Some(ProvaAberta::Objetiva(p)) => {
                    let _ = p.pausar(agora);
                }
                Some(ProvaAberta::Discursiva(f)) => {
                    let _ = f.pausar(agora);
                }
                None => {}
            }
        }
        self.conferir_fim();
    }

    /// Volta a contar o tempo.
    pub fn retomar(&mut self, agora: f64) {
        if self.etapa == Etapa::Folha {
            match self.prova.as_mut() {
                Some(ProvaAberta::Objetiva(p)) => {
                    let _ = p.retomar(agora);
                }
                Some(ProvaAberta::Discursiva(f)) => {
                    let _ = f.retomar(agora);
                }
                None => {}
            }
        }
        self.conferir_fim();
    }

    /// Abre a confirmação de entrega (só na folha).
    pub fn pedir_entrega(&mut self) {
        if self.etapa == Etapa::Folha {
            self.confirmacao = Some(Confirmacao::Entregar);
        }
    }

    /// Na correção, abre a solução comentada da questão atual (libera os critérios dela).
    pub fn ver_solucao(&mut self) {
        let atual = self.atual;
        if let Some(f) = self.correcao_aberta() {
            let _ = f.ver_solucao(atual);
        }
    }

    /// Na correção, marca o critério de justificativa `criterio` (de 0, na ordem em que a correção os mostra) da
    /// questão atual. Marcar de novo a mesma marca a desfaz (volta a pendente).
    pub fn marcar_criterio(&mut self, criterio: usize, marca: Marca) {
        let atual = self.atual;
        let Some(f) = self.correcao_aberta() else {
            return;
        };
        let Some(id) = f
            .criterios_da_questao(atual)
            .get(criterio)
            .map(|c| c.criterio.id.clone())
        else {
            return;
        };
        let _ = if f.prova().marca(atual, &id) == Some(marca) {
            f.desmarcar(atual, &id)
        } else {
            f.marcar(atual, &id, marca)
        };
    }

    /// Abre a confirmação de conclusão (só na correção).
    pub fn pedir_conclusao(&mut self) {
        if self.etapa == Etapa::Correcao {
            self.confirmacao = Some(Confirmacao::Concluir);
        }
    }

    /// O aluno quer sair da sala de prova. `true`: pode fechar já (não há prova em andamento); `false`: na folha e na
    /// correção abriu a confirmação de saída, e a sala só fecha em [`SalaDeProva::confirmar`].
    pub fn pedir_saida(&mut self) -> bool {
        if matches!(self.etapa, Etapa::Folha | Etapa::Correcao) {
            self.confirmacao = Some(Confirmacao::Sair);
            false
        } else {
            true
        }
    }

    /// Confirma o que está pedido: entregar leva ao resultado (objetiva) ou à correção (discursiva), concluir leva ao
    /// resultado (e devolvem `None`); sair devolve `Some(Saida::Fechar)`. Sem confirmação aberta, não faz nada.
    pub fn confirmar(&mut self, agora: f64) -> Option<Saida> {
        match self.confirmacao.take()? {
            Confirmacao::Sair => Some(Saida::Fechar),
            Confirmacao::Entregar => {
                if self.etapa == Etapa::Folha {
                    // Se o prazo já tinha acabado, a prova se entregou sozinha e a chamada recusa: o resultado é o mesmo.
                    match self.prova.as_mut() {
                        Some(ProvaAberta::Objetiva(p)) => {
                            let _ = p.entregar(agora);
                        }
                        Some(ProvaAberta::Discursiva(f)) => {
                            let _ = f.entregar(agora);
                        }
                        None => {}
                    }
                }
                self.conferir_fim();
                None
            }
            Confirmacao::Concluir => {
                if let Some(f) = self.correcao_aberta() {
                    let _ = f.concluir();
                }
                self.conferir_fim();
                None
            }
        }
    }

    /// Descarta a confirmação (Esc, "Voltar à prova", "Voltar à correção").
    pub fn cancelar(&mut self) {
        self.confirmacao = None;
    }

    /// Chamada a cada quadro: se o tempo acabou, a prova se entrega e a sala vai ao resultado (objetiva) ou à
    /// correção (discursiva).
    pub fn atualizar(&mut self, agora: f64) {
        if self.etapa == Etapa::Folha {
            match self.prova.as_mut() {
                Some(ProvaAberta::Objetiva(p)) => {
                    p.atualizar(agora);
                }
                Some(ProvaAberta::Discursiva(f)) => {
                    f.atualizar(agora);
                }
                None => {}
            }
        }
        self.conferir_fim();
    }

    /// No resultado, abre a questão `i` (de 0); no histórico, a prova `i` (na ordem da tela). Abrir de novo a fecha.
    pub fn abrir_item(&mut self, i: usize) {
        if matches!(self.etapa, Etapa::Resultado | Etapa::Historico) {
            self.aberto = if self.aberto == Some(i) {
                None
            } else {
                Some(i)
            };
        }
    }

    /// Se a prova acabou (entregue, ou pelo tempo), a folha dá lugar ao resultado (objetiva) ou à correção
    /// (discursiva), e a correção concluída dá lugar ao resultado; a confirmação cai.
    fn conferir_fim(&mut self) {
        let proxima = match (self.etapa, self.prova.as_ref()) {
            (Etapa::Folha, Some(ProvaAberta::Objetiva(p))) if p.resultado().is_some() => {
                Some(Etapa::Resultado)
            }
            (Etapa::Folha, Some(ProvaAberta::Discursiva(f)))
                if f.etapa() != EtapaDiscursiva::Resolvendo =>
            {
                Some(Etapa::Correcao)
            }
            (Etapa::Correcao, Some(ProvaAberta::Discursiva(f)))
                if f.etapa() == EtapaDiscursiva::Concluida =>
            {
                Some(Etapa::Resultado)
            }
            _ => None,
        };
        if let Some(etapa) = proxima {
            self.conclusao_pendente = etapa == Etapa::Resultado;
            self.etapa = etapa;
            self.confirmacao = None;
            self.aberto = None;
            self.atual = 0;
        }
    }

    /// A prova chegou ao resultado e a sala ainda não entregou a conclusão dela (o app só pergunta, a cada quadro,
    /// isto: sem pendência, nada é montado).
    pub fn tem_conclusao(&self) -> bool {
        self.etapa == Etapa::Resultado && self.conclusao_pendente
    }

    /// A conclusão da prova (os erros para o caderno e o registro do histórico), na primeira chamada depois que a
    /// prova chegou ao resultado; `None` antes disso (inclusive na correção) e depois da 1ª chamada. `aluno` assina (nome e id), e
    /// `hoje` data o registro.
    pub fn tomar_conclusao(
        &mut self,
        aluno: &Aluno,
        hoje: Data,
        mapa: &MapaValido,
    ) -> Option<Conclusao> {
        if !self.tem_conclusao() {
            return None;
        }
        self.conclusao_pendente = false;
        let (titulo, lista, topico) = match self.aberta.as_ref()? {
            AbertaDe::Simulado(i) => {
                let l = self.simulado(*i)?.lista();
                (l.titulo.clone(), Some(l.id.clone()), None)
            }
            AbertaDe::Treino(p) => (titulo_do_treino(p.estilo), None, p.topico.clone()),
        };
        let identifica = |modo: Modo| {
            let feita = ProvaFeita::nova(aluno, modo, &titulo).do_topico(topico.as_deref());
            match &lista {
                Some(l) => feita.da_lista(l),
                None => feita,
            }
        };
        match self.prova.as_ref()? {
            ProvaAberta::Objetiva(p) => {
                let r = p.resultado()?;
                let feita = identifica(r.modo);
                Some(Conclusao {
                    erros: erros_da_prova_objetiva(r, p.questoes(), &feita, mapa),
                    registro: RegistroDeProva::da_objetiva(r, &feita, hoje),
                })
            }
            ProvaAberta::Discursiva(f) => {
                let r = f.prova().resultado()?;
                let feita = identifica(r.modo);
                Some(Conclusao {
                    erros: erros_da_prova_discursiva(r, f.prova().questoes(), &feita, mapa),
                    registro: RegistroDeProva::da_discursiva(r, f.encerramento()?, &feita, hoje),
                })
            }
        }
    }

    /// A tela da etapa, com o relógio em `agora` e o nome dos tópicos de `mapa`.
    pub fn visao(&self, agora: f64, mapa: &MapaValido) -> VisaoSalaDeProva {
        let escolha = || VisaoEtapa::Escolha(visao_escolha(&self.simulados(), &self.treinos()));
        let etapa = match (self.etapa, self.prova.as_ref()) {
            (Etapa::Escolha, _) => escolha(),
            (Etapa::CapaDoTreino, _) => match self.treino.as_ref() {
                Some(pedido) => {
                    VisaoEtapa::CapaDoTreino(visao_capa_do_treino(&self.banco, pedido, mapa))
                }
                None => escolha(),
            },
            (Etapa::Historico, _) => match self.historico.as_ref() {
                Some(h) => {
                    let mut h = h.clone();
                    if let Some(item) = self.aberto.and_then(|i| h.itens.get_mut(i)) {
                        item.aberto = true;
                    }
                    VisaoEtapa::Historico(h)
                }
                None => escolha(),
            },
            (Etapa::Capa(i), _) => match self.simulado(i) {
                Some(lista) => VisaoEtapa::Capa(visao_capa(lista)),
                None => escolha(),
            },
            (Etapa::Folha, Some(ProvaAberta::Objetiva(p))) => {
                VisaoEtapa::Folha(visao_folha(p, self.atual, agora))
            }
            (Etapa::Folha, Some(ProvaAberta::Discursiva(f))) => {
                VisaoEtapa::FolhaDiscursiva(visao_folha_discursiva(f, self.atual, agora))
            }
            (Etapa::Correcao, Some(ProvaAberta::Discursiva(f))) => {
                VisaoEtapa::Correcao(visao_correcao(f, self.atual))
            }
            (Etapa::Resultado, Some(ProvaAberta::Objetiva(p))) => match p.resultado() {
                Some(r) => VisaoEtapa::Resultado(visao_resultado(p, r, self.aberto, mapa)),
                None => escolha(),
            },
            (Etapa::Resultado, Some(ProvaAberta::Discursiva(f))) => match f.prova().resultado() {
                Some(r) => {
                    VisaoEtapa::Resultado(visao_resultado_discursivo(f, r, self.aberto, mapa))
                }
                None => escolha(),
            },
            _ => escolha(),
        };
        let confirmacao = self.confirmacao.and_then(|c| {
            Some(match (c, self.prova.as_ref()?) {
                (Confirmacao::Entregar, ProvaAberta::Objetiva(p)) => confirmacao_de_entrega(p),
                (Confirmacao::Entregar, ProvaAberta::Discursiva(f)) => {
                    confirmacao_de_entrega_discursiva(f)
                }
                (Confirmacao::Sair, _) if self.etapa == Etapa::Correcao => {
                    confirmacao_de_saida_da_correcao()
                }
                (Confirmacao::Sair, _) => confirmacao_de_saida(),
                (Confirmacao::Concluir, ProvaAberta::Discursiva(f)) => confirmacao_de_conclusao(f),
                (Confirmacao::Concluir, ProvaAberta::Objetiva(_)) => return None,
            })
        });
        VisaoSalaDeProva { etapa, confirmacao }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco::Estilo;
    use crate::caderno::Origem;
    use crate::catalogo::mapa_curricular;
    use crate::discursiva::{EtapaDiscursiva, Marca};
    use crate::prova::texto_do_tempo;
    use crate::prova::treino::sortear;
    use crate::prova::visao::{AVISO_TEMPO_ESGOTADO, linhas_da_capa_do_treino};
    use crate::teste_aux::{aluno_de_teste, banco_minima, simulado_de_teste};

    const T0: f64 = 1000.0;

    fn banco_de_teste() -> Arc<[ListaValida]> {
        vec![
            banco_minima(),
            simulado_de_teste(Estilo::ObmepF1),
            simulado_de_teste(Estilo::Canguru),
            simulado_de_teste(Estilo::ObmepF2),
        ]
        .into()
    }

    fn sala() -> SalaDeProva {
        SalaDeProva::nova(banco_de_teste())
    }

    /// A sala já na folha do 1º simulado (OBMEP 1ª fase de teste), começada em `T0`.
    fn na_folha() -> SalaDeProva {
        let mut s = sala();
        s.escolher(0);
        s.comecar(T0);
        assert_eq!(s.etapa(), Etapa::Folha);
        s
    }

    fn visao_da_folha(s: &SalaDeProva, agora: f64) -> crate::prova::visao::VisaoFolha {
        match s.visao(agora, &mapa_curricular()).etapa {
            VisaoEtapa::Folha(f) => f,
            outra => panic!("esperava a folha, veio {outra:?}"),
        }
    }

    fn acabando(s: &SalaDeProva, agora: f64) -> bool {
        match s.visao(agora, &mapa_curricular()).etapa {
            VisaoEtapa::Folha(f) => f.relogio_acabando,
            VisaoEtapa::FolhaDiscursiva(f) => f.relogio_acabando,
            outra => panic!("esperava a folha, veio {outra:?}"),
        }
    }

    #[test]
    fn relogio_acabando_so_nos_ultimos_5_minutos() {
        // Objetiva (2h30) e discursiva (3h), cada uma na sua duração.
        for (mut s, duracao) in [(na_folha(), 9000.0), (na_folha_discursiva(), 10800.0)] {
            assert!(!acabando(&s, T0 + 1.0));
            assert!(!acabando(&s, T0 + duracao - 301.0));
            assert!(acabando(&s, T0 + duracao - 299.0));
            // Pausada o relógio para, e o aviso da pausa já basta.
            s.pausar(T0 + duracao - 299.0);
            assert!(!acabando(&s, T0 + duracao - 100.0));
        }
    }

    #[test]
    fn troca_de_aluno_so_na_escolha() {
        let mut s = sala();
        assert!(s.aceita_trocar_aluno());
        s.escolher(0);
        assert!(!s.aceita_trocar_aluno(), "capa do simulado");
        s.voltar();
        assert!(s.aceita_trocar_aluno());
        s.escolher_treino(0);
        assert!(!s.aceita_trocar_aluno(), "capa do treino");
        s.voltar();
        s.abrir_historico(&HistoricoDeProvas::default(), "Ana", &mapa_curricular());
        assert!(!s.aceita_trocar_aluno(), "histórico");
        s.voltar();
        s.escolher(0);
        s.comecar(T0);
        assert!(!s.aceita_trocar_aluno(), "folha");
    }

    #[test]
    fn escolha_lista_todos_os_simulados() {
        let s = sala();
        // A mínima (não é simulado) fica de fora; o discursivo entra, na ordem do banco.
        let ids: Vec<&str> = s
            .simulados()
            .iter()
            .map(|l| l.lista().id.as_str())
            .collect();
        assert_eq!(ids, ["sim-obmep-f1", "sim-canguru", "sim-obmep-f2"]);
        assert_eq!(s.etapa(), Etapa::Escolha);
        match s.visao(T0, &mapa_curricular()).etapa {
            VisaoEtapa::Escolha(v) => {
                assert_eq!(v.itens.len(), 3);
                assert!(v.itens[2].contains("6 questões") && v.itens[2].contains("3h"));
            }
            outra => panic!("{outra:?}"),
        }
        let vazia = SalaDeProva::nova(vec![banco_minima()].into());
        match vazia.visao(T0, &mapa_curricular()).etapa {
            VisaoEtapa::Escolha(v) => assert!(v.vazio.is_some() && v.itens.is_empty()),
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn capa_comecar_e_voltar() {
        let mut s = sala();
        s.escolher(9);
        assert_eq!(s.etapa(), Etapa::Escolha, "simulado inexistente");
        s.escolher(1);
        assert_eq!(s.etapa(), Etapa::Capa(1));
        assert!(matches!(
            s.visao(T0, &mapa_curricular()).etapa,
            VisaoEtapa::Capa(_)
        ));
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Escolha);
        s.escolher(0);
        assert!(s.prova().is_none());
        s.comecar(T0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert_eq!(s.atual(), 0);
        assert_eq!(s.prova().unwrap().restante(T0), 9000.0);
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Folha, "voltar não vale na folha");
    }

    #[test]
    fn do_resultado_volta_a_escolha_para_outro_simulado() {
        let mut s = na_folha();
        s.pedir_entrega();
        s.confirmar(T0 + 5.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Escolha);
        assert!(s.prova().is_none());
        s.escolher(1);
        s.comecar(T0 + 10.0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert_eq!(s.prova().unwrap().questoes().len(), 24);
    }

    #[test]
    fn navegar_nao_passa_das_pontas() {
        let mut s = na_folha();
        s.anterior();
        assert_eq!(s.atual(), 0);
        s.ir_para(19);
        s.proxima();
        assert_eq!(s.atual(), 19);
        s.ir_para(20);
        assert_eq!(s.atual(), 19);
        s.anterior();
        assert_eq!(s.atual(), 18);
        s.ir_para(2);
        s.responder(Letra::C, T0 + 1.0);
        assert_eq!(s.prova().unwrap().resposta(2), Some(Letra::C));
    }

    #[test]
    fn responder_limpar_e_marcar_agem_na_questao_atual() {
        let mut s = na_folha();
        s.ir_para(3);
        s.responder(Letra::B, T0 + 1.0);
        s.marcar(T0 + 2.0);
        let p = s.prova().unwrap();
        assert_eq!(p.resposta(3), Some(Letra::B));
        assert_eq!(p.resposta(0), None);
        s.limpar(T0 + 3.0);
        assert_eq!(s.prova().unwrap().resposta(3), None);
        assert_eq!(visao_da_folha(&s, T0 + 3.0).rotulo_marcar, "Desmarcar");
    }

    #[test]
    fn entregar_pede_confirmacao() {
        let mut s = na_folha();
        s.pedir_entrega();
        assert_eq!(s.confirmacao(), Some(Confirmacao::Entregar));
        assert!(s.visao(T0, &mapa_curricular()).confirmacao.is_some());
        s.cancelar();
        assert_eq!(s.confirmacao(), None);
        assert_eq!(s.etapa(), Etapa::Folha, "sem confirmar, continua na folha");
        assert!(s.prova().unwrap().resultado().is_none());
        s.pedir_entrega();
        assert_eq!(s.confirmar(T0 + 30.0), None);
        assert_eq!(s.etapa(), Etapa::Resultado);
        assert!(s.prova().unwrap().resultado().is_some());
        assert_eq!(s.confirmacao(), None);
        assert!(matches!(
            s.visao(T0 + 30.0, &mapa_curricular()).etapa,
            VisaoEtapa::Resultado(_)
        ));
        // Sem confirmação aberta, confirmar não faz nada.
        assert_eq!(s.confirmar(T0 + 31.0), None);
    }

    #[test]
    fn sair_da_folha_pede_confirmacao_e_fora_dela_nao() {
        let mut s = sala();
        assert!(s.pedir_saida(), "escolha: sai direto");
        s.escolher(0);
        assert!(s.pedir_saida(), "capa: sai direto");
        s.comecar(T0);
        assert!(!s.pedir_saida(), "folha: pede confirmação");
        assert_eq!(s.confirmacao(), Some(Confirmacao::Sair));
        s.cancelar();
        assert_eq!(s.etapa(), Etapa::Folha);
        s.pedir_saida();
        assert_eq!(s.confirmar(T0 + 1.0), Some(Saida::Fechar));
        // No resultado, sai direto.
        let mut s = na_folha();
        s.pedir_entrega();
        s.confirmar(T0 + 1.0);
        assert!(s.pedir_saida(), "resultado: sai direto");
    }

    #[test]
    fn tempo_esgotado_vai_ao_resultado_e_fecha_a_confirmacao() {
        let mut s = na_folha();
        s.pedir_entrega();
        s.atualizar(T0 + 8999.0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert!(s.confirmacao().is_some());
        s.atualizar(T0 + 9000.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        assert_eq!(s.confirmacao(), None);
        match s.visao(T0 + 9000.0, &mapa_curricular()).etapa {
            VisaoEtapa::Resultado(v) => {
                assert!(v.linhas.contains(&AVISO_TEMPO_ESGOTADO.to_string()));
            }
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn acao_depois_do_prazo_tambem_leva_ao_resultado() {
        let mut s = na_folha();
        s.responder(Letra::A, T0 + 9500.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        assert_eq!(
            s.prova().unwrap().resposta(0),
            None,
            "a resposta tardia não vale"
        );
    }

    #[test]
    fn pausada_nao_responde() {
        let mut s = na_folha();
        s.responder(Letra::A, T0 + 1.0);
        s.pausar(T0 + 2.0);
        assert!(s.pausada());
        s.responder(Letra::B, T0 + 3.0);
        s.marcar(T0 + 3.0);
        s.limpar(T0 + 3.0);
        s.proxima();
        assert_eq!(s.atual(), 0, "pausada, a navegação também não age");
        let p = s.prova().unwrap();
        assert_eq!(p.resposta(0), Some(Letra::A));
        assert_eq!(p.situacao(0), Some(crate::prova::Situacao::Respondida));
        s.retomar(T0 + 600.0);
        assert!(!s.pausada());
        s.responder(Letra::B, T0 + 601.0);
        assert_eq!(s.prova().unwrap().resposta(0), Some(Letra::B));
        s.proxima();
        assert_eq!(s.atual(), 1);
    }

    #[test]
    fn relogio_da_visao() {
        let mut s = na_folha();
        assert_eq!(visao_da_folha(&s, T0).relogio, texto_do_tempo(9000.0));
        assert_eq!(visao_da_folha(&s, T0).relogio, "2:30:00");
        assert_eq!(
            visao_da_folha(&s, T0 + 61.0).relogio,
            texto_do_tempo(9000.0 - 61.0)
        );
        s.pausar(T0 + 100.0);
        let congelado = visao_da_folha(&s, T0 + 100.0).relogio;
        assert_eq!(visao_da_folha(&s, T0 + 700.0).relogio, congelado);
        assert_eq!(congelado, texto_do_tempo(9000.0 - 100.0));
    }

    #[test]
    fn abrir_item_alterna_a_questao_aberta_no_resultado() {
        let mut s = na_folha();
        s.abrir_item(0);
        s.pedir_entrega();
        s.confirmar(T0 + 5.0);
        let abertos = |s: &SalaDeProva| match s.visao(T0 + 5.0, &mapa_curricular()).etapa {
            VisaoEtapa::Resultado(v) => v
                .itens
                .iter()
                .enumerate()
                .filter(|(_, i)| i.aberto)
                .map(|(n, _)| n)
                .collect::<Vec<_>>(),
            outra => panic!("{outra:?}"),
        };
        assert!(abertos(&s).is_empty());
        s.abrir_item(4);
        assert_eq!(abertos(&s), [4]);
        s.abrir_item(7);
        assert_eq!(abertos(&s), [7], "uma de cada vez");
        s.abrir_item(7);
        assert!(abertos(&s).is_empty());
    }

    // ---- prova discursiva ----

    /// A sala na folha do simulado discursivo (OBMEP 2ª fase de teste), começado em `T0`.
    fn na_folha_discursiva() -> SalaDeProva {
        let mut s = sala();
        s.escolher(2);
        assert!(matches!(
            s.visao(T0, &mapa_curricular()).etapa,
            VisaoEtapa::Capa(_)
        ));
        s.comecar(T0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert!(s.prova().is_none(), "a prova discursiva não é `Prova`");
        s
    }

    fn visao_da_correcao(s: &SalaDeProva) -> crate::discursiva::visao::VisaoCorrecao {
        match s.visao(T0, &mapa_curricular()).etapa {
            VisaoEtapa::Correcao(c) => c,
            outra => panic!("esperava a correção, veio {outra:?}"),
        }
    }

    /// Entrega a folha discursiva pela confirmação e abre a correção.
    fn na_correcao() -> SalaDeProva {
        let mut s = na_folha_discursiva();
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        assert_eq!(s.etapa(), Etapa::Correcao);
        s
    }

    #[test]
    fn discursiva_da_folha_ao_resultado() {
        let mut s = na_folha_discursiva();
        let f = s.folha_discursiva().expect("a folha discursiva");
        assert_eq!(f.restante(T0), 10800.0);
        assert!(matches!(
            s.visao(T0, &mapa_curricular()).etapa,
            VisaoEtapa::FolhaDiscursiva(_)
        ));
        s.digitar(0, "12", T0 + 1.0);
        s.proxima();
        assert_eq!(s.atual(), 1);
        s.digitar(0, "36", T0 + 2.0);
        s.ir_para(0);
        assert_eq!(s.folha_discursiva().unwrap().texto(0, 0), "12");
        assert_eq!(s.folha_discursiva().unwrap().texto(1, 0), "36");
        s.pedir_entrega();
        assert_eq!(s.confirmar(T0 + 30.0), None);
        assert_eq!(s.etapa(), Etapa::Correcao);
        assert_eq!(s.atual(), 0, "a correção começa na primeira questão");
        assert_eq!(s.confirmacao(), None);
        // A correção: a solução abre os critérios; marcar tudo da questão 1 e das outras.
        let c = visao_da_correcao(&s);
        assert!(c.criterios.is_empty());
        for q in 0..6 {
            s.ir_para(q);
            s.ver_solucao();
            s.marcar_criterio(0, Marca::Cumprido);
            s.marcar_criterio(1, Marca::Cumprido);
        }
        s.pedir_conclusao();
        assert_eq!(s.confirmacao(), Some(Confirmacao::Concluir));
        assert!(s.visao(T0, &mapa_curricular()).confirmacao.is_some());
        assert_eq!(s.confirmar(T0 + 60.0), None);
        assert_eq!(s.etapa(), Etapa::Resultado);
        match s.visao(T0 + 60.0, &mapa_curricular()).etapa {
            VisaoEtapa::Resultado(v) => {
                // Digitados: "12" na questão 1 (certa, +1 de `a-resposta`) e "36" na 2 (errada, 0). Os critérios de
                // justificativa (18 + 1) foram cumpridos nas 6 questões: 6 × 19 = 114, mais 1 = 115.
                assert_eq!(v.nota, "Nota: 115 de 120");
                assert_eq!(v.itens.len(), 6);
            }
            outra => panic!("{outra:?}"),
        }
        // Do resultado, "Outros simulados" volta à escolha.
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Escolha);
        assert!(s.folha_discursiva().is_none());
    }

    #[test]
    fn entregar_discursiva_pede_confirmacao() {
        let mut s = na_folha_discursiva();
        s.digitar(0, "abc", T0 + 1.0);
        s.pedir_entrega();
        assert_eq!(s.confirmacao(), Some(Confirmacao::Entregar));
        let c = s
            .visao(T0 + 1.0, &mapa_curricular())
            .confirmacao
            .expect("aberta");
        assert!(
            c.texto.contains("6 de 6 respostas finais em branco"),
            "{}",
            c.texto
        );
        assert!(
            c.texto.contains("1 com texto que não é número"),
            "{}",
            c.texto
        );
        s.cancelar();
        assert_eq!(s.etapa(), Etapa::Folha, "sem confirmar, continua na folha");
        assert_eq!(
            s.folha_discursiva().unwrap().etapa(),
            EtapaDiscursiva::Resolvendo
        );
        s.pedir_entrega();
        s.confirmar(T0 + 5.0);
        assert_eq!(s.etapa(), Etapa::Correcao);
        // Sem confirmação aberta, confirmar não faz nada.
        assert_eq!(s.confirmar(T0 + 6.0), None);
        // Na correção não há entrega nem digitação.
        s.pedir_entrega();
        assert_eq!(s.confirmacao(), None);
        s.digitar(0, "12", T0 + 7.0);
        assert_eq!(s.folha_discursiva().unwrap().texto(0, 0), "abc");
    }

    #[test]
    fn tempo_esgotado_discursivo_vai_a_correcao_e_fecha_a_confirmacao() {
        let mut s = na_folha_discursiva();
        s.pedir_entrega();
        s.atualizar(T0 + 10799.0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert!(s.confirmacao().is_some());
        s.atualizar(T0 + 10800.0);
        assert_eq!(s.etapa(), Etapa::Correcao);
        assert_eq!(s.confirmacao(), None);
        // O resultado depois de concluir traz o aviso do tempo.
        s.pedir_conclusao();
        s.confirmar(T0 + 10801.0);
        match s.visao(T0 + 10801.0, &mapa_curricular()).etapa {
            VisaoEtapa::Resultado(v) => {
                assert!(v.linhas.contains(&AVISO_TEMPO_ESGOTADO.to_string()));
                assert!(v.linhas[0].contains("3:00:00"), "{:?}", v.linhas);
            }
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn pausada_a_folha_discursiva_nao_digita_nem_navega() {
        let mut s = na_folha_discursiva();
        s.digitar(0, "12", T0 + 1.0);
        s.pausar(T0 + 2.0);
        assert!(s.pausada());
        s.digitar(0, "99", T0 + 3.0);
        s.proxima();
        assert_eq!(s.atual(), 0);
        assert_eq!(s.folha_discursiva().unwrap().texto(0, 0), "12");
        s.retomar(T0 + 100.0);
        s.proxima();
        assert_eq!(s.atual(), 1);
    }

    #[test]
    fn sair_da_correcao_pede_confirmacao() {
        let mut s = na_correcao();
        assert!(!s.pedir_saida());
        assert_eq!(s.confirmacao(), Some(Confirmacao::Sair));
        let c = s.visao(T0, &mapa_curricular()).confirmacao.expect("aberta");
        assert_eq!(
            c.texto,
            crate::discursiva::visao::TEXTO_CONFIRMAR_SAIDA_CORRECAO
        );
        s.cancelar();
        assert_eq!(s.etapa(), Etapa::Correcao);
        s.pedir_saida();
        assert_eq!(s.confirmar(T0 + 1.0), Some(Saida::Fechar));
        // Da folha, a confirmação é a da prova.
        let mut s = na_folha_discursiva();
        s.pedir_saida();
        let c = s.visao(T0, &mapa_curricular()).confirmacao.expect("aberta");
        assert_eq!(c.texto, crate::prova::visao::TEXTO_CONFIRMAR_SAIDA);
    }

    #[test]
    fn marcar_de_novo_desfaz() {
        let mut s = na_correcao();
        s.marcar_criterio(0, Marca::Cumprido);
        assert!(
            visao_da_correcao(&s).criterios.is_empty(),
            "antes de ver a solução não se marca"
        );
        s.ver_solucao();
        let marca = |s: &SalaDeProva, k: usize| visao_da_correcao(s).criterios[k].marca;
        s.marcar_criterio(0, Marca::Cumprido);
        assert_eq!(marca(&s, 0), Some(Marca::Cumprido));
        s.marcar_criterio(0, Marca::NaoCumprido);
        assert_eq!(marca(&s, 0), Some(Marca::NaoCumprido), "troca a marca");
        s.marcar_criterio(0, Marca::NaoCumprido);
        assert_eq!(marca(&s, 0), None, "a mesma marca de novo desfaz");
        s.marcar_criterio(9, Marca::Cumprido);
        assert_eq!(marca(&s, 1), None, "critério que não existe não faz nada");
    }

    #[test]
    fn teclas_de_letra_nao_agem_na_discursiva() {
        let mut s = na_folha_discursiva();
        s.responder(Letra::A, T0 + 1.0);
        s.limpar(T0 + 2.0);
        s.marcar(T0 + 3.0);
        assert_eq!(s.etapa(), Etapa::Folha);
        assert_eq!(s.folha_discursiva().unwrap().prova().respondidos(), 0);
        // E na objetiva, `digitar`, `ver_solucao` e `marcar_criterio` não fazem nada.
        let mut o = na_folha();
        o.digitar(0, "12", T0 + 1.0);
        o.ver_solucao();
        o.marcar_criterio(0, Marca::Cumprido);
        o.pedir_conclusao();
        assert_eq!(o.confirmacao(), None);
        assert_eq!(o.etapa(), Etapa::Folha);
    }

    // ---- caderno de erros ----

    fn hoje() -> Data {
        Data::civil(2026, 12, 8).expect("data válida")
    }

    fn erros_do_caderno(s: &mut SalaDeProva) -> Vec<NovoErro> {
        s.tomar_conclusao(&aluno_de_teste("Aluno"), hoje(), &mapa_curricular())
            .map(|c| c.erros)
            .unwrap_or_default()
    }

    /// Na folha da OBMEP 1ª fase de teste: q01 "B" (revela `e-ordem`), q02 "C", q03 em branco, o resto "A".
    fn objetiva_com_duas_erradas() -> SalaDeProva {
        let mut s = na_folha();
        for i in 3..20 {
            s.ir_para(i);
            s.responder(Letra::A, T0 + 1.0);
        }
        s.ir_para(0);
        s.responder(Letra::B, T0 + 1.0);
        s.ir_para(1);
        s.responder(Letra::C, T0 + 1.0);
        s
    }

    #[test]
    fn objetiva_entrega_os_erros_uma_vez() {
        let mut s = objetiva_com_duas_erradas();
        assert!(!s.tem_conclusao());
        assert!(erros_do_caderno(&mut s).is_empty(), "antes de entregar");
        s.pedir_entrega();
        assert!(erros_do_caderno(&mut s).is_empty(), "confirmação aberta");
        s.confirmar(T0 + 30.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        assert!(s.tem_conclusao());
        let erros = erros_do_caderno(&mut s);
        assert!(!s.tem_conclusao(), "entregues");
        let ids: Vec<&str> = erros.iter().map(|e| e.pergunta_id.as_str()).collect();
        assert_eq!(ids, ["sim-obmep-f1-q01", "sim-obmep-f1-q02"]);
        assert_eq!(erros[0].aluno, "Aluno");
        assert_eq!(erros[0].aula_titulo, "Simulado de teste");
        assert_eq!(erros[0].origem, Origem::Simulado);
        assert!(erros_do_caderno(&mut s).is_empty(), "só uma vez");
        // Outra prova (outro simulado) volta a entregar.
        s.voltar();
        s.escolher(0);
        s.comecar(T0 + 100.0);
        s.responder(Letra::B, T0 + 101.0);
        s.pedir_entrega();
        s.confirmar(T0 + 102.0);
        assert_eq!(erros_do_caderno(&mut s).len(), 1);
    }

    #[test]
    fn tempo_esgotado_tambem_entrega() {
        let mut s = objetiva_com_duas_erradas();
        s.atualizar(T0 + 9000.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        assert_eq!(erros_do_caderno(&mut s).len(), 2);
        assert!(erros_do_caderno(&mut s).is_empty());
    }

    /// O cenário da prova discursiva de teste: erram as questões 2, 3 e 4 (`e-x` em cada uma).
    fn discursiva_na_correcao_com_erros() -> SalaDeProva {
        let mut s = na_folha_discursiva();
        for (q, r) in ["12", "12", "36", "36", "", "12/1"].iter().enumerate() {
            s.ir_para(q);
            if !r.is_empty() {
                s.digitar(0, r, T0 + 1.0);
            }
        }
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        assert_eq!(s.etapa(), Etapa::Correcao);
        s
    }

    fn marcar_correcao(s: &mut SalaDeProva) {
        use Marca::{Cumprido as Sim, NaoCumprido as Nao};
        for q in 0..6 {
            s.ir_para(q);
            s.ver_solucao();
        }
        for (q, c, m) in [
            (0, 0, Sim),
            (0, 1, Sim),
            (1, 0, Nao),
            (1, 1, Sim),
            (2, 0, Sim),
            (3, 0, Nao),
            (3, 1, Nao),
            (5, 0, Sim),
            (5, 1, Sim),
        ] {
            s.ir_para(q);
            s.marcar_criterio(c, m);
        }
    }

    #[test]
    fn discursiva_so_depois_de_concluir() {
        let mut s = discursiva_na_correcao_com_erros();
        assert!(erros_do_caderno(&mut s).is_empty(), "entregue, na correção");
        marcar_correcao(&mut s);
        assert!(erros_do_caderno(&mut s).is_empty(), "ainda na correção");
        s.pedir_conclusao();
        s.confirmar(T0 + 60.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        let erros = erros_do_caderno(&mut s);
        let ids: Vec<&str> = erros.iter().map(|e| e.pergunta_id.as_str()).collect();
        assert_eq!(
            ids,
            ["sim-obmep-f2-q02", "sim-obmep-f2-q03", "sim-obmep-f2-q04"]
        );
        assert!(erros.iter().all(|e| e.origem == Origem::Simulado));
        assert!(erros_do_caderno(&mut s).is_empty());
    }

    #[test]
    fn sair_sem_concluir_nao_entrega() {
        let mut s = discursiva_na_correcao_com_erros();
        marcar_correcao(&mut s);
        s.pedir_saida();
        assert_eq!(s.confirmar(T0 + 60.0), Some(Saida::Fechar));
        assert!(erros_do_caderno(&mut s).is_empty());
    }

    #[test]
    fn resultado_diz_quantas_foram_ao_caderno() {
        let linha = |s: &SalaDeProva| match s.visao(T0 + 60.0, &mapa_curricular()).etapa {
            VisaoEtapa::Resultado(v) => v
                .linhas
                .into_iter()
                .filter(|l| l.contains("caderno de erros"))
                .collect::<Vec<_>>(),
            outra => panic!("{outra:?}"),
        };
        let mut s = objetiva_com_duas_erradas();
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        assert_eq!(linha(&s), ["2 questões foram para o caderno de erros."]);
        let mut tudo_certo = na_folha();
        tudo_certo.pedir_entrega();
        tudo_certo.confirmar(T0 + 30.0);
        assert_eq!(
            linha(&tudo_certo),
            ["Nenhuma questão foi para o caderno de erros."],
            "em branco não vai para o caderno"
        );
        let mut d = discursiva_na_correcao_com_erros();
        marcar_correcao(&mut d);
        d.pedir_conclusao();
        d.confirmar(T0 + 60.0);
        assert_eq!(linha(&d), ["3 questões foram para o caderno de erros."]);
    }

    // ---- treino, histórico e conclusão única ----

    fn escolha(s: &SalaDeProva) -> crate::prova::visao::VisaoEscolha {
        match s.visao(T0, &mapa_curricular()).etapa {
            VisaoEtapa::Escolha(v) => v,
            outra => panic!("esperava a escolha, veio {outra:?}"),
        }
    }

    fn capa_do_treino(s: &SalaDeProva) -> crate::prova::visao::VisaoCapaDoTreino {
        match s.visao(T0, &mapa_curricular()).etapa {
            VisaoEtapa::CapaDoTreino(v) => v,
            outra => panic!("esperava a capa do treino, veio {outra:?}"),
        }
    }

    fn textos(opcoes: &[crate::prova::visao::OpcaoTreino]) -> Vec<&str> {
        opcoes.iter().map(|o| o.texto.as_str()).collect()
    }

    #[test]
    fn escolha_lista_simulados_treinos_e_historico() {
        let s = sala();
        // O banco de teste tem OBMEP 1ª fase, 2ª fase e Canguru (a OBM e a OPM não têm questão): 3 treinos, na ordem
        // de `Estilo::TODOS`.
        assert_eq!(
            s.treinos(),
            [Estilo::ObmepF1, Estilo::ObmepF2, Estilo::Canguru]
        );
        let v = escolha(&s);
        assert_eq!(v.itens.len(), 3);
        assert_eq!(
            v.treinos,
            [
                "Treino — OBMEP Nível 1 — 1ª fase",
                "Treino — OBMEP Nível 1 — 2ª fase",
                "Treino — Canguru — Nível E"
            ]
        );
        assert_eq!(v.titulo_treinos, "Treino por estilo ou tópico");
        assert_eq!(v.rotulo_historico, "Histórico de provas");
        // Sem questão do estilo, sem treino dele.
        let so_obm = SalaDeProva::nova(vec![simulado_de_teste(Estilo::Obm)].into());
        assert_eq!(so_obm.treinos(), [Estilo::Obm]);
        let vazia = SalaDeProva::nova(Vec::<ListaValida>::new().into());
        assert!(vazia.treinos().is_empty());
        assert!(escolha(&vazia).treinos.is_empty());
    }

    #[test]
    fn capa_do_treino_escolhe_topico_e_quantidade() {
        let mut s = sala();
        s.escolher_treino(9);
        assert_eq!(s.etapa(), Etapa::Escolha, "treino inexistente");
        s.escolher_topico(None);
        s.escolher_quantidade(0);
        assert_eq!(
            s.etapa(),
            Etapa::Escolha,
            "fora da capa do treino nada vale"
        );
        s.escolher_treino(0);
        assert_eq!(s.etapa(), Etapa::CapaDoTreino);
        let v = capa_do_treino(&s);
        assert_eq!(v.titulo, "Treino — OBMEP Nível 1 — 1ª fase");
        // A mínima (OBMEP 1ª fase, topico-a) soma uma questão ao simulado de teste (10 + 10).
        assert_eq!(
            textos(&v.topicos),
            [
                "Todos os tópicos (21 questões)",
                "topico-a (11 questões)",
                "topico-b (10 questões)"
            ]
        );
        assert_eq!(
            textos(&v.quantidades),
            ["5 questões · 38 min", "10 questões · 1h15"]
        );
        // O que cada opção repassa à sala vem do core: "todos" é `None`, os tópicos e os tamanhos têm o índice.
        let indices =
            |o: &[crate::prova::visao::OpcaoTreino]| o.iter().map(|o| o.indice).collect::<Vec<_>>();
        assert_eq!(indices(&v.topicos), [None, Some(0), Some(1)]);
        assert_eq!(indices(&v.quantidades), [Some(0), Some(1)]);
        assert!(v.topicos[0].escolhida && !v.topicos[1].escolhida);
        assert!(v.quantidades[0].escolhida && !v.quantidades[1].escolhida);
        assert_eq!(
            v.topicos[0].rotulo_acessivel,
            "Todos os tópicos (21 questões) (escolhido)"
        );
        assert_eq!(v.topicos[1].rotulo_acessivel, "topico-a (11 questões)");
        assert_eq!(
            v.escolhido,
            "Escolhido: Todos os tópicos · 5 questões · 38 min"
        );
        assert_eq!(v.linhas, linhas_da_capa_do_treino(Estilo::ObmepF1, 5));
        // Escolhe o tamanho maior e depois o tópico: o tamanho volta ao menor.
        s.escolher_quantidade(1);
        assert_eq!(s.treino().unwrap().quantidade, 10);
        assert_eq!(
            capa_do_treino(&s).escolhido,
            "Escolhido: Todos os tópicos · 10 questões · 1h15"
        );
        s.escolher_topico(Some(1));
        let v = capa_do_treino(&s);
        assert_eq!(s.treino().unwrap().topico.as_deref(), Some("topico-b"));
        assert_eq!(s.treino().unwrap().quantidade, 5);
        assert!(v.topicos[2].escolhida && !v.topicos[0].escolhida);
        assert_eq!(v.escolhido, "Escolhido: topico-b · 5 questões · 38 min");
        // Índices inválidos não mudam nada.
        let antes = s.treino().cloned();
        s.escolher_topico(Some(9));
        s.escolher_quantidade(9);
        assert_eq!(s.treino().cloned(), antes);
        // Voltar à escolha descarta o pedido.
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Escolha);
        assert!(s.treino().is_none());
    }

    #[test]
    fn treino_objetivo_comeca_com_o_sorteio_da_semente() {
        let banco = banco_de_teste();
        let mut s = SalaDeProva::nova(banco.clone());
        s.comecar_treino(T0, 7);
        assert_eq!(s.etapa(), Etapa::Escolha, "sem capa de treino nada começa");
        s.escolher_treino(0);
        s.comecar_treino(T0, 7);
        assert_eq!(s.etapa(), Etapa::Folha);
        let pedido = PedidoTreino {
            estilo: Estilo::ObmepF1,
            topico: None,
            quantidade: 5,
        };
        let esperadas = sortear(&banco, &pedido, 7).unwrap();
        let p = s.prova().expect("treino objetivo");
        assert_eq!(p.questoes(), esperadas.as_slice());
        assert_eq!(p.modo(), Modo::Treino);
        assert_eq!(p.restante(T0), 38.0 * 60.0);
        assert!(s.treino().is_none(), "o pedido já virou prova");
        // O mesmo pedido com outra semente sorteia outras questões.
        let mut outra = SalaDeProva::nova(banco);
        outra.escolher_treino(0);
        outra.comecar_treino(T0, 8);
        assert_ne!(outra.prova().unwrap().questoes(), esperadas.as_slice());
    }

    #[test]
    fn treino_discursivo_vai_a_correcao_e_ao_resultado() {
        let mut s = sala();
        s.escolher_treino(1);
        let v = capa_do_treino(&s);
        assert_eq!(v.titulo, "Treino — OBMEP Nível 1 — 2ª fase");
        assert_eq!(
            textos(&v.quantidades),
            ["2 questões · 1h", "3 questões · 1h30"]
        );
        s.comecar_treino(T0, 3);
        assert_eq!(s.etapa(), Etapa::Folha);
        let f = s.folha_discursiva().expect("treino discursivo");
        assert_eq!(f.prova().modo(), Modo::Treino);
        assert_eq!(f.prova().questoes().len(), 2);
        assert_eq!(f.restante(T0), 3600.0);
        s.digitar(0, "12", T0 + 1.0);
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        assert_eq!(s.etapa(), Etapa::Correcao);
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Ana"), hoje(), &mapa_curricular())
                .is_none()
        );
        s.pedir_conclusao();
        s.confirmar(T0 + 60.0);
        assert_eq!(s.etapa(), Etapa::Resultado);
        let c = s
            .tomar_conclusao(&aluno_de_teste("Ana"), hoje(), &mapa_curricular())
            .expect("a prova concluída");
        assert_eq!(c.registro.origem, Origem::Treino);
        assert_eq!(c.registro.questoes.len(), 2);
        assert_eq!(c.registro.nota_maxima.to_string(), "40");
        assert!(c.registro.pendentes > 0);
    }

    #[test]
    fn conclusao_sai_uma_vez_com_erros_e_registro() {
        let mut s = objetiva_com_duas_erradas();
        let mapa = mapa_curricular();
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
                .is_none(),
            "na folha"
        );
        s.pedir_entrega();
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
                .is_none(),
            "confirmação aberta"
        );
        s.pausar(T0 + 10.0);
        s.retomar(T0 + 12.0);
        s.pedir_entrega();
        s.confirmar(T0 + 32.0);
        assert!(s.tem_conclusao());
        let c = s
            .tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
            .expect("a prova chegou ao resultado");
        assert!(!s.tem_conclusao());
        let ids: Vec<&str> = c.erros.iter().map(|e| e.pergunta_id.as_str()).collect();
        assert_eq!(ids, ["sim-obmep-f1-q01", "sim-obmep-f1-q02"]);
        let r = &c.registro;
        assert_eq!(r.aluno, "Bruno");
        assert_eq!(r.data, hoje());
        assert_eq!(r.origem, Origem::Simulado);
        assert_eq!(r.estilo, Estilo::ObmepF1);
        assert_eq!(r.lista.as_deref(), Some("sim-obmep-f1"));
        assert_eq!(r.topico, None);
        assert_eq!(r.titulo, "Simulado de teste");
        assert_eq!(r.nota.to_string(), "17");
        assert_eq!(r.nota_maxima.to_string(), "20");
        assert_eq!(r.segundos_usados, 30);
        assert_eq!(r.pausas, 1);
        assert_eq!(r.questoes.len(), 20);
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
                .is_none(),
            "só uma vez"
        );
        // Outra prova volta a concluir.
        s.voltar();
        s.escolher(0);
        s.comecar(T0 + 100.0);
        s.pedir_entrega();
        s.confirmar(T0 + 102.0);
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
                .is_some()
        );
    }

    #[test]
    fn prova_assinada_pelo_aluno() {
        let mut s = objetiva_com_duas_erradas();
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        let davi = Aluno {
            id: crate::alunos::IdAluno(4),
            nome: "Davi".to_string(),
            cor: 3,
        };
        let c = s
            .tomar_conclusao(&davi, hoje(), &mapa_curricular())
            .expect("a prova chegou ao resultado");
        assert_eq!(c.registro.aluno, "Davi");
        assert_eq!(c.registro.aluno_id, Some(davi.id));
        assert!(!c.erros.is_empty());
        for e in &c.erros {
            assert_eq!((e.aluno.as_str(), e.aluno_id), ("Davi", Some(davi.id)));
        }
    }

    #[test]
    fn tempo_esgotado_entra_no_registro() {
        let mut s = objetiva_com_duas_erradas();
        s.atualizar(T0 + 9000.0);
        let c = s
            .tomar_conclusao(&aluno_de_teste("Aluno"), hoje(), &mapa_curricular())
            .expect("o tempo entregou a prova");
        assert_eq!(
            c.registro.motivo,
            crate::prova::MotivoEntrega::TempoEsgotado
        );
        assert_eq!(c.registro.segundos_usados, 9000);
    }

    #[test]
    fn treino_registra_origem_topico_e_sem_lista() {
        let mut s = sala();
        s.escolher_treino(0);
        s.escolher_topico(Some(1));
        s.comecar_treino(T0, 5);
        s.pedir_entrega();
        s.confirmar(T0 + 10.0);
        let c = s
            .tomar_conclusao(&aluno_de_teste("Aluno"), hoje(), &mapa_curricular())
            .expect("treino entregue");
        let r = &c.registro;
        assert_eq!(r.origem, Origem::Treino);
        assert_eq!(r.lista, None);
        assert_eq!(r.topico.as_deref(), Some("topico-b"));
        assert_eq!(r.titulo, "Treino — OBMEP Nível 1 — 1ª fase");
        assert_eq!(r.questoes.len(), 5);
        assert!(r.questoes.iter().all(|id| id.starts_with("sim-obmep-f1-q")));
        // Tudo em branco: todas as questões do tópico ficam sem resposta, sem erro para o caderno.
        assert!(c.erros.is_empty());
        // O treino de todos os tópicos não grava tópico.
        s.voltar();
        s.escolher_treino(0);
        s.comecar_treino(T0 + 20.0, 5);
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        let c = s
            .tomar_conclusao(&aluno_de_teste("Aluno"), hoje(), &mapa_curricular())
            .unwrap();
        assert_eq!(c.registro.topico, None);
    }

    #[test]
    fn sair_da_correcao_sem_concluir_nao_conclui() {
        let mut s = discursiva_na_correcao_com_erros();
        marcar_correcao(&mut s);
        s.pedir_saida();
        assert_eq!(s.confirmar(T0 + 60.0), Some(Saida::Fechar));
        assert!(!s.tem_conclusao());
        assert!(
            s.tomar_conclusao(&aluno_de_teste("Aluno"), hoje(), &mapa_curricular())
                .is_none()
        );
    }

    #[test]
    fn historico_abre_abre_item_e_volta() {
        let mut s = objetiva_com_duas_erradas();
        s.pedir_entrega();
        s.confirmar(T0 + 30.0);
        let mapa = mapa_curricular();
        let mut h = HistoricoDeProvas::default();
        h.registrar(
            s.tomar_conclusao(&aluno_de_teste("Bruno"), hoje(), &mapa)
                .unwrap()
                .registro,
        );
        s.voltar();
        s.abrir_historico(&h, "Ana", &mapa);
        assert_eq!(s.etapa(), Etapa::Historico);
        let historico = |s: &SalaDeProva| match s.visao(T0, &mapa).etapa {
            VisaoEtapa::Historico(v) => v,
            outra => panic!("esperava o histórico, veio {outra:?}"),
        };
        let v = historico(&s);
        assert_eq!(v.itens.len(), 1);
        assert!(!v.itens[0].aberto);
        s.abrir_item(0);
        assert!(historico(&s).itens[0].aberto);
        s.abrir_item(0);
        assert!(!historico(&s).itens[0].aberto, "abrir de novo fecha");
        s.abrir_item(5);
        assert!(!historico(&s).itens[0].aberto, "item inexistente");
        // A lista é a do instante em que abriu: um registro novo não a muda.
        h.registrar(h.provas()[0].clone());
        assert_eq!(historico(&s).itens.len(), 1);
        assert!(s.pedir_saida(), "no histórico sai direto");
        s.voltar();
        assert_eq!(s.etapa(), Etapa::Escolha);
        // Só da escolha se abre o histórico.
        s.escolher(0);
        s.abrir_historico(&h, "Ana", &mapa);
        assert_eq!(s.etapa(), Etapa::Capa(0));
    }
}
