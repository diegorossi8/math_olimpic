//! Regência: liga a sessão ao motor da aula (regra 13), traduz comandos e eventos em botões, atalhos e pedidos de
//! voz (regra 14). Todos os textos dos controles ficam aqui; o app só os desenha.

use std::sync::Arc;

use super::atendimento::{
    Atendimento, EntradaAluno, ErroResposta, Foco, ResumoAula, VisaoPergunta,
};
use super::{EventoMotor, Motor, Passo, Posicao, Situacao};
use crate::alunos::{Aluno, IdAluno, nome_em};
use crate::aula::AulaValida;
use crate::caderno::{self, CadernoErros, NovoErro, Revisada, Revisao};
use crate::data::Data;
use crate::rascunho::{self, FERRAMENTAS, Ferramenta, Gesto, Rascunho};
use crate::sala::BOTOES_AULA;
use crate::sessao::EventoSessao;
use crate::trilha::AulaConcluida;
use crate::voz::{self, VozDisponivel};

/// O sinal de menos que a egui usa como nome da tecla `-` (`Key::Minus.symbol_or_name()`, U+2212). O atalho do core
/// segue o símbolo da egui, ajustado só aqui; o teste `atalhos_batem_com_o_core`, do app, confere.
const SINAL_MENOS: &str = "\u{2212}";

/// Menor e maior espera até o próximo repaint, em segundos de relógio.
const REPAINT_MIN_S: f64 = 1.0 / 60.0;
const REPAINT_MAX_S: f64 = 1.0;

/// O que o usuário pode mandar para a aula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comando {
    AlternarPausa,
    VoltarEtapa,
    AvancarEtapa,
    MaisRapido,
    MaisLento,
    ProximaVelocidade,
    PularPergunta,
    AlternarVoz,
    /// Abre ou fecha o caderno de erros (vale com ou sem aula).
    AlternarCaderno,
    /// Abre ou fecha o rascunho da pergunta (só vale com pergunta ativa).
    AlternarRascunho,
    /// Troca a caneta pela borracha do rascunho e vice-versa.
    AlternarBorracha,
    /// Desfaz a última mudança no rascunho.
    DesfazerRascunho,
    /// Apaga o rascunho inteiro (dá para desfazer). Sem atalho, para não ser apertado sem querer.
    LimparRascunho,
}

impl Comando {
    /// Todos os comandos.
    pub const TODOS: [Comando; 13] = [
        Comando::AlternarPausa,
        Comando::VoltarEtapa,
        Comando::AvancarEtapa,
        Comando::MaisRapido,
        Comando::MaisLento,
        Comando::ProximaVelocidade,
        Comando::PularPergunta,
        Comando::AlternarVoz,
        Comando::AlternarCaderno,
        Comando::AlternarRascunho,
        Comando::AlternarBorracha,
        Comando::DesfazerRascunho,
        Comando::LimparRascunho,
    ];

    /// Os botões da faixa da aula, na ordem da grade (por linhas).
    pub const BOTOES: [Comando; BOTOES_AULA] = [
        Comando::VoltarEtapa,
        Comando::AlternarPausa,
        Comando::AvancarEtapa,
        Comando::ProximaVelocidade,
        Comando::PularPergunta,
        Comando::AlternarVoz,
    ];

    /// A tecla do atalho, como a egui a nomeia (`Key::symbol_or_name`). A velocidade tem um botão só e dois atalhos.
    pub fn atalho(self) -> Option<&'static str> {
        match self {
            Comando::AlternarPausa => Some("P"),
            Comando::VoltarEtapa => Some("V"),
            Comando::AvancarEtapa => Some("A"),
            Comando::MaisRapido => Some("+"),
            Comando::MaisLento => Some(SINAL_MENOS),
            Comando::ProximaVelocidade => None,
            Comando::PularPergunta => Some("S"),
            Comando::AlternarVoz => Some("F"),
            Comando::AlternarCaderno => Some("C"),
            Comando::AlternarRascunho => Some("R"),
            Comando::AlternarBorracha => Some("B"),
            Comando::DesfazerRascunho => Some("D"),
            Comando::LimparRascunho => None,
        }
    }

    fn descricao(self) -> &'static str {
        match self {
            Comando::AlternarPausa => "Pausa ou continua a aula",
            Comando::VoltarEtapa => "Volta ao início da etapa ou à etapa anterior",
            Comando::AvancarEtapa => "Vai para a próxima etapa",
            Comando::MaisRapido => "Aumenta a velocidade da aula",
            Comando::MaisLento => "Diminui a velocidade da aula",
            Comando::ProximaVelocidade => "Troca a velocidade da aula",
            Comando::PularPergunta => "Segue sem responder a pergunta",
            Comando::AlternarVoz => "Liga ou desliga a voz do professor",
            Comando::AlternarCaderno => "Abre ou fecha o caderno de erros",
            Comando::AlternarRascunho => "Abre ou fecha o rascunho da pergunta",
            Comando::AlternarBorracha => "Troca entre a caneta e a borracha do rascunho",
            Comando::DesfazerRascunho => "Desfaz a última mudança no rascunho",
            Comando::LimparRascunho => "Apaga o rascunho inteiro (dá para desfazer)",
        }
    }
}

/// Um botão da faixa da aula, já com texto e estado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Botao {
    pub comando: Comando,
    pub rotulo: String,
    pub dica: String,
    pub habilitado: bool,
    /// `Some(ligado)` num botão de liga/desliga (desenhado como selecionado quando ligado); `None` nos demais.
    /// Só o do rascunho é de liga/desliga.
    pub selecionado: Option<bool>,
}

/// Identifica uma fala pedida ao navegador; o fim dela volta à regência com este número ([`Regencia::fim_da_fala`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdFala(pub u64);

/// Pedido ao executor de voz do navegador.
#[derive(Debug, Clone, PartialEq)]
pub enum PedidoVoz {
    /// Falar os `trechos`, em ordem, com a taxa (1,0 é o normal) e a voz de nome `voz` (a do navegador, se `None`).
    /// **Não cancela nada**: o que estiver falando termina antes; quem cala é sempre um [`PedidoVoz::Calar`].
    Falar {
        id: IdFala,
        trechos: Vec<String>,
        taxa: f32,
        voz: Option<String>,
    },
    /// Parar de falar (e esquecer o que estava na fila).
    Calar,
}

/// Rótulo do botão do caderno com o caderno aberto.
pub const ROTULO_FECHAR_CADERNO: &str = "Fechar caderno";

/// Liga a sessão ao motor: cria o motor ao começar a aula, descarta ao encerrar e guarda os pedidos de voz. Dona do
/// [`Atendimento`] (a pergunta ativa, o feedback e o caderno de erros), a que ela só delega.
#[derive(Debug, Clone)]
pub struct Regencia {
    aula: Arc<AulaValida>,
    motor: Option<Motor>,
    voz_ligada: bool,
    pedidos_voz: Vec<PedidoVoz>,
    atendimento: Atendimento,
    /// Foi o caderno aberto que pausou a aula (e então fechá-lo a retoma).
    pausado_pelo_caderno: bool,
    /// Último número de [`IdFala`] dado (os ids começam em 1).
    proxima_fala: u64,
    /// A fala pedida que ainda não terminou (um `fim_da_fala` de outro id é ignorado).
    falando: Option<IdFala>,
    /// Nome da melhor voz pt-BR do navegador (`informar_vozes`).
    voz_escolhida: Option<String>,
    aviso_voz: Option<&'static str>,
    /// A conclusão da aula que ninguém tomou ainda ([`Regencia::tomar_aula_concluida`]).
    concluida: Option<AulaConcluida>,
}

impl Regencia {
    /// Uma regência que dará `aula` quando a sessão a iniciar, com o caderno de erros vazio.
    pub fn nova(aula: Arc<AulaValida>) -> Regencia {
        Regencia::com_caderno(aula, CadernoErros::default())
    }

    /// Como [`Regencia::nova`], com o caderno de erros que o app leu do navegador.
    pub fn com_caderno(aula: Arc<AulaValida>, caderno: CadernoErros) -> Regencia {
        Regencia {
            aula,
            motor: None,
            voz_ligada: false,
            pedidos_voz: Vec::new(),
            atendimento: Atendimento::novo(caderno),
            pausado_pelo_caderno: false,
            proxima_fala: 0,
            falando: None,
            voz_escolhida: None,
            aviso_voz: None,
            concluida: None,
        }
    }

    /// O id da aula que esta regência dá (ou dará, sem motor).
    pub fn aula_id(&self) -> &str {
        &self.aula.aula().id
    }

    /// Troca a aula que a regência dará. Só vale sem aula em andamento: com motor devolve `false` e nada muda.
    pub fn definir_aula(&mut self, aula: Arc<AulaValida>) -> bool {
        if self.motor.is_some() {
            return false;
        }
        self.aula = aula;
        true
    }

    /// Entrega, uma vez, a conclusão da aula (a trilha a registra). A regência a guarda até alguém tomá-la: encerrar a
    /// aula não a apaga. Uma conclusão nova (voltar etapa e concluir de novo) substitui a que ninguém tomou.
    pub fn tomar_aula_concluida(&mut self) -> Option<AulaConcluida> {
        self.concluida.take()
    }

    pub fn atendimento(&self) -> &Atendimento {
        &self.atendimento
    }

    pub fn motor(&self) -> Option<&Motor> {
        self.motor.as_ref()
    }

    pub fn voz_ligada(&self) -> bool {
        self.voz_ligada
    }

    /// O navegador informou as vozes que tem: escolhe a melhor pt-BR e decide o aviso de voz ausente.
    pub fn informar_vozes(&mut self, vozes: &[VozDisponivel]) {
        self.voz_escolhida = voz::escolher_voz(vozes).map(|i| vozes[i].nome.clone());
        self.aviso_voz = voz::aviso_de_voz(vozes);
    }

    /// O aviso "sem voz pt-BR", só com a voz ligada.
    pub fn aviso_voz(&self) -> Option<&'static str> {
        self.aviso_voz.filter(|_| self.voz_ligada)
    }

    /// O navegador terminou de falar a fala `id`. Um fim de outra fala (atrasado, ou de uma fala cancelada) é
    /// ignorado; o da fala atual deixa o motor seguir (regra 15).
    pub fn fim_da_fala(&mut self, id: IdFala, agora: f64) {
        if self.falando != Some(id) {
            return;
        }
        self.falando = None;
        if let Some(motor) = self.motor.as_mut() {
            let eventos = motor.fala_terminou(agora);
            self.traduzir(&eventos);
        }
    }

    /// Reage aos eventos da sessão, em ordem (regra 13).
    pub fn reagir(&mut self, eventos: &[EventoSessao], agora: f64, alunos: &[Aluno]) {
        for e in eventos {
            match e {
                EventoSessao::AulaIniciada { aluno, .. } => {
                    let mut motor = Motor::novo(self.aula.clone(), agora);
                    motor.definir_espera_de_fala(self.voz_ligada, agora);
                    self.motor = Some(motor);
                    self.atendimento
                        .iniciar_aula(*aluno, nome_em(alunos, *aluno));
                }
                EventoSessao::AulaEncerrada { .. } => {
                    self.motor = None;
                    self.pausado_pelo_caderno = false;
                    self.atendimento.encerrar_aula();
                    self.calar();
                }
                EventoSessao::ContagemIniciada { .. } | EventoSessao::ContagemCancelada { .. } => {}
            }
        }
    }

    /// Faz o tempo da aula andar até `agora`.
    pub fn avancar(&mut self, agora: f64) {
        if let Some(motor) = self.motor.as_mut() {
            let eventos = motor.avancar(agora);
            self.traduzir(&eventos);
        }
    }

    /// Executa um comando do usuário (sem motor, só a voz responde).
    pub fn executar(&mut self, comando: Comando, agora: f64) {
        if comando == Comando::AlternarVoz {
            self.alternar_voz(agora);
            return;
        }
        if comando == Comando::AlternarCaderno {
            self.alternar_caderno(agora);
            return;
        }
        match comando {
            Comando::AlternarRascunho => {
                self.atendimento.alternar_rascunho();
                return;
            }
            Comando::AlternarBorracha | Comando::DesfazerRascunho | Comando::LimparRascunho => {
                if let Some(rascunho) = self.atendimento.rascunho_em_uso() {
                    match comando {
                        Comando::AlternarBorracha => rascunho.alternar_ferramenta(),
                        Comando::DesfazerRascunho => {
                            rascunho.desfazer();
                        }
                        _ => rascunho.limpar_tudo(),
                    }
                }
                return;
            }
            _ => {}
        }
        if comando == Comando::PularPergunta {
            if self.atendimento.encerrada() {
                self.seguir_aula(agora);
            } else {
                self.atendimento.pular();
                self.seguir_motor(agora);
            }
            return;
        }
        let Some(motor) = self.motor.as_mut() else {
            return;
        };
        let eventos = match comando {
            Comando::AlternarPausa => motor.alternar_pausa(agora),
            Comando::VoltarEtapa => motor.voltar_etapa(agora),
            Comando::AvancarEtapa => motor.avancar_etapa(agora),
            Comando::MaisRapido => motor.mais_rapido(agora),
            Comando::MaisLento => motor.mais_lento(agora),
            Comando::ProximaVelocidade => motor.proxima_velocidade(agora),
            Comando::PularPergunta
            | Comando::AlternarVoz
            | Comando::AlternarCaderno
            | Comando::AlternarRascunho
            | Comando::AlternarBorracha
            | Comando::DesfazerRascunho
            | Comando::LimparRascunho => return,
        };
        self.traduzir(&eventos);
    }

    /// Liga ou desliga a voz. Ligada, o motor passa a esperar o fim das falas (regra 15) e, no meio de uma fala ou
    /// pergunta, o professor fala o passo atual agora, sem esperar o próximo.
    fn alternar_voz(&mut self, agora: f64) {
        if self.voz_ligada {
            self.calar();
            self.voz_ligada = false;
            self.definir_espera(false, agora);
            return;
        }
        self.voz_ligada = true;
        self.definir_espera(true, agora);
        let Some(motor) = self.motor.as_ref() else {
            return;
        };
        if motor.pausado() || self.falando.is_some() {
            return;
        }
        let posicao = match (motor.fala_em_curso(), motor.situacao()) {
            (Some(posicao), _) => posicao,
            (None, Situacao::AguardandoResposta) => motor.posicao(),
            _ => return,
        };
        if let Some(texto) = texto_do_passo(motor, posicao) {
            self.falar(&texto);
        }
    }

    fn definir_espera(&mut self, ligada: bool, agora: f64) {
        if let Some(motor) = self.motor.as_mut() {
            let eventos = motor.definir_espera_de_fala(ligada, agora);
            self.traduzir(&eventos);
        }
    }

    /// Manda o motor seguir da pergunta (sem motor, nada) e traduz os eventos.
    fn seguir_motor(&mut self, agora: f64) {
        let Some(motor) = self.motor.as_mut() else {
            return;
        };
        let eventos = motor.seguir(agora);
        self.traduzir(&eventos);
    }

    /// "Seguir a aula": só com a pergunta ativa já encerrada (a regra 11 do atendimento).
    pub fn seguir_aula(&mut self, agora: f64) {
        if self.atendimento.encerrada() {
            self.seguir_motor(agora);
        }
    }

    /// Abre o caderno (pausando a aula se ela corre) ou o fecha (retomando só se foi ele que pausou).
    fn alternar_caderno(&mut self, agora: f64) {
        let mut eventos = Vec::new();
        if self.atendimento.caderno_aberto() {
            self.atendimento.definir_caderno_aberto(false);
            if std::mem::take(&mut self.pausado_pelo_caderno)
                && let Some(motor) = self.motor.as_mut()
            {
                eventos = motor.continuar(agora);
            }
        } else {
            self.atendimento.definir_caderno_aberto(true);
            if let Some(motor) = self.motor.as_mut()
                && !motor.pausado()
                && matches!(motor.situacao(), Situacao::Abertura | Situacao::Andando)
            {
                eventos = motor.pausar(agora);
                self.pausado_pelo_caderno = true;
            }
        }
        self.traduzir(&eventos);
    }

    /// O aluno responde a pergunta ativa (regras do [`Atendimento`]). Com a voz ligada, o professor fala o feedback.
    pub fn responder(
        &mut self,
        entrada: EntradaAluno,
        agora: f64,
        hoje: Data,
    ) -> Result<(), ErroResposta> {
        self.avancar(agora);
        let Some(motor) = self.motor.as_ref() else {
            return Err(ErroResposta::SemPergunta);
        };
        let fala = self
            .atendimento
            .responder(motor.aula(), entrada, hoje)?
            .fala
            .clone();
        self.falar(&fala);
        Ok(())
    }

    /// A legenda da faixa: a fala do professor sobre a resposta do aluno, senão a do passo da aula.
    pub fn legenda(&self) -> Option<String> {
        self.atendimento
            .fala()
            .map(str::to_owned)
            .or_else(|| self.motor.as_ref().and_then(Motor::legenda))
    }

    /// O resumo da aula concluída; `None` enquanto ela não acabou.
    pub fn resumo(&self) -> Option<ResumoAula> {
        let motor = self.motor.as_ref()?;
        if motor.situacao() != Situacao::Concluida {
            return None;
        }
        self.atendimento.resumo(motor.aula())
    }

    /// O aluno fecha o resumo da aula concluída.
    pub fn fechar_resumo(&mut self) {
        self.atendimento.fechar_resumo();
    }

    /// O painel da pergunta ativa.
    pub fn visao_pergunta(&self) -> Option<VisaoPergunta> {
        self.atendimento.visao_pergunta(self.motor.as_ref()?.aula())
    }

    /// Onde o foco do teclado deve cair, uma vez só.
    pub fn tomar_foco(&mut self) -> Option<Foco> {
        self.atendimento.tomar_foco()
    }

    /// O caderno mudou desde a última chamada (o app o grava).
    pub fn tomar_caderno_mudou(&mut self) -> bool {
        self.atendimento.tomar_caderno_mudou()
    }

    /// Registra no caderno os erros de uma prova entregue; devolve quantos entraram.
    pub fn registrar_no_caderno(&mut self, erros: Vec<NovoErro>, hoje: Data) -> usize {
        self.atendimento.registrar_erros(erros, hoje)
    }

    /// Aplica ao caderno o resultado de uma página refeita na tela de revisão ([`caderno::revisao`]); vale com ou sem
    /// aula em andamento. `None` se a página não existe, já saiu do ciclo ou não vence em `hoje` (por exemplo, já
    /// revista de passagem na aula).
    pub fn revisar(&mut self, revisada: &Revisada, hoje: Data) -> Option<Revisao> {
        self.atendimento.revisar(revisada, hoje)
    }

    /// O botão do caderno, sempre visível: "Caderno de erros (n)", com as páginas de `aluno` (o aluno em foco), ou
    /// "Fechar caderno".
    pub fn botao_caderno(&self, aluno: IdAluno) -> Botao {
        let comando = Comando::AlternarCaderno;
        let rotulo = if self.atendimento.caderno_aberto() {
            ROTULO_FECHAR_CADERNO.to_string()
        } else {
            format!(
                "{} ({})",
                caderno::TITULO_CADERNO,
                self.atendimento
                    .caderno()
                    .do_aluno(aluno)
                    .quantidade_ativas()
            )
        };
        Botao {
            comando,
            rotulo,
            dica: dica_do(comando),
            habilitado: true,
            selecionado: None,
        }
    }

    /// O botão de abrir/fechar o rascunho: o mesmo rótulo ([`rascunho::ROTULO_RASCUNHO`]) nos dois estados, marcado
    /// como selecionado quando o rascunho está aberto. `None` sem pergunta ativa ou com o caderno aberto.
    pub fn botao_rascunho(&self) -> Option<Botao> {
        if !self.atendimento.pode_alternar_rascunho() {
            return None;
        }
        let comando = Comando::AlternarRascunho;
        Some(Botao {
            comando,
            rotulo: rascunho::ROTULO_RASCUNHO.to_string(),
            dica: dica_do(comando),
            habilitado: true,
            selecionado: Some(self.atendimento.rascunho_aberto()),
        })
    }

    /// As ferramentas do rascunho, na ordem de `LayoutRascunho::ferramentas`: borracha (ou caneta), desfazer e limpar
    /// tudo. Vazio se o rascunho não está visível.
    pub fn botoes_rascunho(&self) -> Vec<Botao> {
        let Some(rascunho) = self.atendimento.rascunho_visivel() else {
            return Vec::new();
        };
        let ferramentas: [(Comando, &str, bool); FERRAMENTAS] = [
            (
                Comando::AlternarBorracha,
                match rascunho.ferramenta() {
                    Ferramenta::Caneta => rascunho::ROTULO_USAR_BORRACHA,
                    Ferramenta::Borracha => rascunho::ROTULO_USAR_CANETA,
                },
                true,
            ),
            (
                Comando::DesfazerRascunho,
                rascunho::ROTULO_DESFAZER,
                rascunho.pode_desfazer(),
            ),
            (
                Comando::LimparRascunho,
                rascunho::ROTULO_LIMPAR_TUDO,
                !rascunho.vazio(),
            ),
        ];
        ferramentas
            .into_iter()
            .map(|(comando, rotulo, habilitado)| Botao {
                comando,
                rotulo: rotulo.to_string(),
                dica: dica_do(comando),
                habilitado,
                selecionado: None,
            })
            .collect()
    }

    /// O rascunho que o aluno está vendo (aberto, com pergunta ativa e o caderno fechado).
    pub fn rascunho_visivel(&self) -> Option<&Rascunho> {
        self.atendimento.rascunho_visivel()
    }

    /// Um gesto do ponteiro na folha de rascunho; ignorado se o rascunho não está visível.
    pub fn no_rascunho(&mut self, gesto: Gesto) {
        if let Some(rascunho) = self.atendimento.rascunho_em_uso() {
            rascunho.aplicar(gesto);
        }
    }

    /// Os seis botões da faixa, na ordem de [`Comando::BOTOES`]; vazio sem motor.
    pub fn botoes(&self) -> Vec<Botao> {
        let Some(motor) = self.motor.as_ref() else {
            return Vec::new();
        };
        Comando::BOTOES
            .iter()
            .map(|&comando| {
                let (rotulo, habilitado) = match comando {
                    Comando::VoltarEtapa => (
                        "Voltar etapa".to_string(),
                        motor.situacao() != Situacao::Abertura,
                    ),
                    Comando::AlternarPausa => (
                        if motor.pausado() && motor.situacao() != Situacao::Concluida {
                            "Continuar"
                        } else {
                            "Pausar"
                        }
                        .to_string(),
                        motor.situacao() != Situacao::Concluida,
                    ),
                    Comando::AvancarEtapa => (
                        "Avançar etapa".to_string(),
                        motor.situacao() != Situacao::Concluida,
                    ),
                    Comando::ProximaVelocidade => {
                        (format!("Velocidade {}", motor.velocidade().rotulo()), true)
                    }
                    Comando::PularPergunta => (
                        "Pular pergunta".to_string(),
                        motor.situacao() == Situacao::AguardandoResposta
                            && !self.atendimento.encerrada(),
                    ),
                    Comando::AlternarVoz => (
                        if self.voz_ligada {
                            "Desligar voz"
                        } else {
                            "Ligar voz"
                        }
                        .to_string(),
                        true,
                    ),
                    Comando::MaisRapido
                    | Comando::MaisLento
                    | Comando::AlternarCaderno
                    | Comando::AlternarRascunho
                    | Comando::AlternarBorracha
                    | Comando::DesfazerRascunho
                    | Comando::LimparRascunho => {
                        unreachable!("não são botões da faixa: ver Comando::BOTOES")
                    }
                };
                let dica = match comando {
                    Comando::ProximaVelocidade => format!(
                        "{}. Atalhos: {} e {}",
                        comando.descricao(),
                        Comando::MaisRapido.atalho().unwrap_or("nenhum"),
                        Comando::MaisLento.atalho().unwrap_or("nenhum")
                    ),
                    _ => dica_do(comando),
                };
                Botao {
                    comando,
                    rotulo,
                    dica,
                    habilitado,
                    selecionado: None,
                }
            })
            .collect()
    }

    /// Segundos de relógio até a tela da aula mudar, para o repaint. `None` sem motor, pausado, aguardando ou
    /// concluído; senão, o tempo até o fim do passo ou até o próximo caractere de um `escrever`, em `[1/60, 1]`.
    pub fn ate_proxima_mudanca(&self, agora: f64) -> Option<f64> {
        let motor = self.motor.as_ref()?;
        let aula = motor.segundos_ate_mudanca()?;
        let real = aula / motor.velocidade().fator() - motor.decorrido_ate(agora);
        Some(real.clamp(REPAINT_MIN_S, REPAINT_MAX_S))
    }

    /// Entrega (e esvazia) os pedidos de voz acumulados.
    pub fn drenar_pedidos_voz(&mut self) -> Vec<PedidoVoz> {
        std::mem::take(&mut self.pedidos_voz)
    }

    /// O único lugar que monta um `Falar`. Com a voz ligada: cala a fala anterior, se ainda há (o `Falar` não
    /// cancela nada), e pede o texto, já traduzido para o sintetizador e cortado em trechos.
    fn falar(&mut self, texto: &str) {
        if !self.voz_ligada {
            return;
        }
        if self.falando.is_some() {
            self.pedidos_voz.push(PedidoVoz::Calar);
        }
        self.proxima_fala += 1;
        let id = IdFala(self.proxima_fala);
        self.falando = Some(id);
        let taxa = self
            .motor
            .as_ref()
            .map_or(1.0, |m| m.velocidade().fator() as f32);
        self.pedidos_voz.push(PedidoVoz::Falar {
            id,
            trechos: voz::trechos(&voz::texto_falado(texto)),
            taxa,
            voz: self.voz_escolhida.clone(),
        });
    }

    /// Pede `Calar` (com a voz ligada) e esquece a fala em curso.
    fn calar(&mut self) {
        if self.voz_ligada {
            self.pedidos_voz.push(PedidoVoz::Calar);
        }
        self.falando = None;
    }

    /// Regra 14: eventos do motor viram pedidos de voz (só com a voz ligada).
    ///
    /// O atendimento também os acompanha: chegar a uma pergunta cria a pergunta ativa (por salto, se o lote tem um
    /// `Salto`), e qualquer outro passo ou o fim da aula a encerra.
    fn traduzir(&mut self, eventos: &[EventoMotor]) {
        let por_salto = eventos.contains(&EventoMotor::Salto);
        for e in eventos {
            match *e {
                EventoMotor::Passo(posicao) => {
                    let Some(motor) = self.motor.as_ref() else {
                        continue;
                    };
                    self.atendimento.chegou(posicao, motor.aula(), por_salto);
                    if let Some(texto) = texto_do_passo(motor, posicao) {
                        self.falar(&texto);
                    }
                }
                EventoMotor::Concluida => {
                    self.atendimento.saiu();
                    if let Some(motor) = self.motor.as_ref() {
                        self.concluida = self.atendimento.conclusao(motor.aula());
                    }
                }
                EventoMotor::Salto | EventoMotor::Pausada => self.calar(),
                EventoMotor::Retomada => {
                    // A fala em curso foi calada na pausa: fala de novo (a retomada não usa `pause`/`resume`).
                    let texto = self.motor.as_ref().and_then(|motor| {
                        let posicao = motor.fala_em_curso()?;
                        texto_do_passo(motor, posicao)
                    });
                    if let Some(texto) = texto {
                        self.falar(&texto);
                    }
                }
            }
        }
    }
}

/// A dica de um botão com um atalho só: "{descrição}. Atalho: {tecla}".
fn dica_do(comando: Comando) -> String {
    format!(
        "{}. Atalho: {}",
        comando.descricao(),
        comando.atalho().unwrap_or("nenhum")
    )
}

/// O que o professor diz no passo em `posicao` (a fala ou o enunciado da pergunta); `None` nos demais passos.
fn texto_do_passo(motor: &Motor, posicao: Posicao) -> Option<String> {
    match posicao.passo(motor.aula()) {
        Some(Passo::Fala(texto)) => Some(texto.clone()),
        Some(Passo::Pergunta(p)) => Some(p.enunciado.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alunos::alunos_padrao;
    use crate::sala::IdCarteira;
    use crate::teste_aux::minima;

    const T: f64 = 100.0;

    fn iniciada() -> EventoSessao {
        EventoSessao::AulaIniciada {
            aluno: IdAluno(1),
            carteira: IdCarteira(7),
        }
    }

    fn encerrada() -> EventoSessao {
        EventoSessao::AulaEncerrada {
            aluno: IdAluno(1),
            carteira: IdCarteira(7),
        }
    }

    fn contagem() -> EventoSessao {
        EventoSessao::ContagemIniciada {
            aluno: IdAluno(1),
            carteira: IdCarteira(7),
        }
    }

    /// Uma regência com a aula já iniciada em `T`.
    fn em_aula() -> Regencia {
        let mut r = Regencia::nova(minima());
        r.reagir(&[iniciada()], T, &alunos_padrao());
        r
    }

    /// O `Falar` de um texto sem símbolos nem frases longas (um trecho só), com a voz do navegador.
    fn falar(id: u64, texto: &str, taxa: f32) -> PedidoVoz {
        PedidoVoz::Falar {
            id: IdFala(id),
            trechos: vec![texto.into()],
            taxa,
            voz: None,
        }
    }

    /// Liga a voz e já deixa a aula numa fala em curso: (0,0), com o 1º `Falar` (id 1) drenado.
    fn falando_a_primeira() -> Regencia {
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        r.avancar(T + 3.0);
        assert_eq!(r.drenar_pedidos_voz().len(), 1);
        r
    }

    #[test]
    fn iniciada_cria_e_encerrada_descarta() {
        let mut r = Regencia::nova(minima());
        assert!(r.motor().is_none());
        r.reagir(&[contagem()], T, &alunos_padrao());
        assert!(r.motor().is_none());
        r.reagir(&[iniciada()], T, &alunos_padrao());
        let motor = r.motor().expect("a aula começou");
        assert_eq!(motor.situacao(), Situacao::Abertura);
        r.avancar(T + 4.0);
        assert_ne!(r.motor().unwrap().situacao(), Situacao::Abertura);
        r.reagir(&[encerrada()], T + 5.0, &alunos_padrao());
        assert!(r.motor().is_none());
        // Uma aula nova começa do zero.
        r.reagir(&[iniciada()], T + 9.0, &alunos_padrao());
        assert_eq!(r.motor().unwrap().situacao(), Situacao::Abertura);
    }

    #[test]
    fn aula_iniciada_assina_pelo_cadastro() {
        let davi = Aluno {
            id: IdAluno(7),
            nome: "Davi".to_string(),
            cor: 3,
        };
        let mut r = Regencia::nova(minima());
        r.reagir(
            &[EventoSessao::AulaIniciada {
                aluno: IdAluno(7),
                carteira: IdCarteira(7),
            }],
            T,
            &[davi],
        );
        let registro = r.atendimento().registro().expect("a aula começou");
        assert_eq!(registro.aluno, "Davi");
        assert_eq!(registro.aluno_id, Some(IdAluno(7)));
    }

    #[test]
    fn iniciada_e_encerrada_no_mesmo_lote_fica_sem_motor() {
        let mut r = Regencia::nova(minima());
        r.reagir(&[iniciada(), encerrada()], T, &alunos_padrao());
        assert!(r.motor().is_none());
    }

    #[test]
    fn encerrada_seguida_de_nova_contagem_fica_sem_motor() {
        let mut r = em_aula();
        r.reagir(&[encerrada(), contagem()], T + 1.0, &alunos_padrao());
        assert!(r.motor().is_none());
    }

    #[test]
    fn voz_desligada_nao_pede_nada() {
        let mut r = em_aula();
        r.avancar(T + 3.0);
        r.executar(Comando::AlternarPausa, T + 4.0);
        r.executar(Comando::VoltarEtapa, T + 4.0);
        r.reagir(&[encerrada()], T + 5.0, &alunos_padrao());
        assert!(!r.voz_ligada());
        assert_eq!(r.drenar_pedidos_voz(), []);
    }

    #[test]
    fn voz_ligada_pede_falar_e_calar() {
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        assert!(r.voz_ligada());
        assert_eq!(r.drenar_pedidos_voz(), []);
        // Fala (0,0) a 1×.
        r.avancar(T + 3.0);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(1, "Antes de começar, vamos lembrar de metades.", 1.0)]
        );
        // r1 pede o enunciado quando a fala termina (e não antes).
        r.avancar(T + 6.5);
        assert_eq!(r.drenar_pedidos_voz(), []);
        r.fim_da_fala(IdFala(1), T + 6.5);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(2, "Quanto é metade de 16?", 1.0)]
        );
        // Pausar e continuar: só a pausa pede `Calar`.
        r.executar(Comando::AlternarPausa, T + 7.0);
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
        r.executar(Comando::AlternarPausa, T + 8.0);
        assert_eq!(r.drenar_pedidos_voz(), []);
        // Voltar etapa: `Salto` pede `Calar` e o passo novo pede a fala.
        r.executar(Comando::VoltarEtapa, T + 9.0);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [
                PedidoVoz::Calar,
                falar(3, "Antes de começar, vamos lembrar de metades.", 1.0)
            ]
        );
        // A taxa segue a velocidade.
        r.executar(Comando::MaisRapido, T + 9.0);
        r.executar(Comando::PularPergunta, T + 9.0);
        assert_eq!(r.drenar_pedidos_voz(), []);
        r.executar(Comando::AvancarEtapa, T + 9.0);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [
                PedidoVoz::Calar,
                falar(4, "Este é o problema de hoje.", 1.5)
            ]
        );
        // O encerramento da aula e o desligamento da voz pedem `Calar`.
        r.reagir(&[encerrada()], T + 10.0, &alunos_padrao());
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
        r.executar(Comando::AlternarVoz, T + 10.0);
        assert!(!r.voz_ligada());
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
    }

    #[test]
    fn ligar_a_voz_no_meio_da_fala_ou_da_pergunta_fala_o_passo_atual() {
        // Em r1 (pergunta): liga e já pede o enunciado, na taxa atual.
        let mut r = em_aula();
        r.avancar(T + 6.5);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        r.executar(Comando::MaisRapido, T + 6.5);
        r.executar(Comando::AlternarVoz, T + 6.5);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(1, "Quanto é metade de 16?", 1.5)]
        );
        // Desliga e liga de novo: pede de novo.
        r.executar(Comando::AlternarVoz, T + 7.0);
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
        r.executar(Comando::AlternarVoz, T + 7.0);
        assert_eq!(r.drenar_pedidos_voz().len(), 1);
        // Em uma fala: pede a fala.
        let mut r = em_aula();
        r.avancar(T + 3.0);
        r.executar(Comando::AlternarVoz, T + 3.0);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(1, "Antes de começar, vamos lembrar de metades.", 1.0)]
        );
        assert_eq!(
            r.motor().unwrap().fala_em_curso(),
            Some(Posicao { etapa: 0, passo: 0 })
        );
        // Na abertura, pausada ou sem motor, ligar não fala nada.
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        assert_eq!(r.drenar_pedidos_voz(), []);
        let mut r = em_aula();
        r.avancar(T + 3.0);
        r.executar(Comando::AlternarPausa, T + 3.0);
        r.executar(Comando::AlternarVoz, T + 3.0);
        assert_eq!(r.drenar_pedidos_voz(), []);
        let mut r = Regencia::nova(minima());
        r.executar(Comando::AlternarVoz, T);
        assert_eq!(r.drenar_pedidos_voz(), []);
    }

    #[test]
    fn fala_encadeia_pelo_fim() {
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        assert_eq!(
            {
                r.avancar(T + 3.0);
                r.drenar_pedidos_voz()
            },
            [falar(1, "Antes de começar, vamos lembrar de metades.", 1.0)]
        );
        r.avancar(T + 8.0);
        assert_eq!(r.drenar_pedidos_voz(), []);
        assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 0 });
        r.fim_da_fala(IdFala(1), T + 8.0);
        assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 1 });
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(2, "Quanto é metade de 16?", 1.0)]
        );
    }

    #[test]
    fn voz_ligada_antes_de_iniciar_a_aula_espera_o_fim_da_fala() {
        let mut r = Regencia::nova(minima());
        r.executar(Comando::AlternarVoz, T);
        // 1ª aula e 2ª aula da sessão: a voz ligada vale desde o início de cada uma.
        for volta in 0_u32..2 {
            let inicio = T + 100.0 * f64::from(volta);
            // A 1ª aula pede as falas 1 e 2; a 2ª recomeça no 3.
            let id_da_fala = u64::from(volta) * 2 + 1;
            r.reagir(&[iniciada()], inicio, &alunos_padrao());
            assert!(r.motor().unwrap().espera_de_fala(), "volta {volta}");
            r.avancar(inicio + 3.0);
            assert_eq!(
                r.drenar_pedidos_voz(),
                [falar(
                    id_da_fala,
                    "Antes de começar, vamos lembrar de metades.",
                    1.0
                )],
                "volta {volta}"
            );
            r.avancar(inicio + 8.0);
            assert_eq!(r.drenar_pedidos_voz(), [], "volta {volta}");
            assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 0 });
            r.fim_da_fala(IdFala(id_da_fala), inicio + 8.0);
            assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 1 });
            r.reagir(&[encerrada()], inicio + 9.0, &alunos_padrao());
            r.drenar_pedidos_voz();
        }
    }

    #[test]
    fn fala_antiga_e_ignorada() {
        let mut r = falando_a_primeira();
        r.fim_da_fala(IdFala(7), T + 8.0);
        assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 0 });
        assert_eq!(r.drenar_pedidos_voz(), []);
        // O fim da fala certa, repetido, também não faz nada de novo.
        r.fim_da_fala(IdFala(1), T + 8.0);
        let depois = r.motor().unwrap().posicao();
        r.fim_da_fala(IdFala(1), T + 8.0);
        assert_eq!(r.motor().unwrap().posicao(), depois);
    }

    #[test]
    fn fala_nova_cala_a_anterior() {
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        r.avancar(T + 3.0);
        r.fim_da_fala(IdFala(1), T + 6.5);
        r.drenar_pedidos_voz();
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        // O enunciado (id 2) ainda fala: responder o cala.
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        let pedidos = r.drenar_pedidos_voz();
        assert_eq!(pedidos.len(), 2);
        assert_eq!(pedidos[0], PedidoVoz::Calar);
        assert!(matches!(pedidos[1], PedidoVoz::Falar { id: IdFala(3), .. }));
        // O feedback termina; a resposta seguinte já não cala nada.
        r.fim_da_fala(IdFala(3), T + 9.0);
        r.drenar_pedidos_voz();
        r.responder(texto("8"), T + 10.0, HOJE()).unwrap();
        let pedidos = r.drenar_pedidos_voz();
        assert_eq!(pedidos.len(), 1);
        assert!(matches!(pedidos[0], PedidoVoz::Falar { id: IdFala(4), .. }));
    }

    #[test]
    fn fala_retomada_repete_a_fala_em_curso() {
        let mut r = falando_a_primeira();
        r.executar(Comando::AlternarPausa, T + 4.0);
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
        r.executar(Comando::AlternarPausa, T + 5.0);
        assert_eq!(
            r.drenar_pedidos_voz(),
            [falar(2, "Antes de começar, vamos lembrar de metades.", 1.0)]
        );
        // O fim da fala calada (id 1) chegando atrasado não faz a aula passar.
        r.fim_da_fala(IdFala(1), T + 6.0);
        assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 0, passo: 0 });
    }

    #[test]
    fn fala_usa_a_voz_escolhida_e_avisa_sem_pt_br() {
        let v = |nome: &str, idioma: &str| VozDisponivel {
            nome: nome.into(),
            idioma: idioma.into(),
            local: true,
        };
        let mut r = em_aula();
        r.informar_vozes(&[
            v("Microsoft Maria - Portuguese (Brazil)", "pt-BR"),
            v("Google português do Brasil", "pt-BR"),
        ]);
        r.executar(Comando::AlternarVoz, T);
        r.avancar(T + 3.0);
        let PedidoVoz::Falar { voz, .. } = &r.drenar_pedidos_voz()[0] else {
            panic!("esperava um Falar");
        };
        assert_eq!(voz.as_deref(), Some("Google português do Brasil"));
        assert_eq!(r.aviso_voz(), None);
        // Só en-US: o aviso aparece com a voz ligada e some com ela desligada.
        r.informar_vozes(&[v("Google US English", "en-US")]);
        assert_eq!(r.aviso_voz(), Some(voz::AVISO_SEM_VOZ_PT_BR));
        r.executar(Comando::AlternarVoz, T + 4.0);
        assert_eq!(r.aviso_voz(), None);
        // Lista vazia (o navegador ainda não carregou): sem aviso.
        r.executar(Comando::AlternarVoz, T + 4.0);
        r.informar_vozes(&[]);
        assert_eq!(r.aviso_voz(), None);
    }

    fn rotulos(r: &Regencia) -> Vec<String> {
        r.botoes().into_iter().map(|b| b.rotulo).collect()
    }

    fn habilitados(r: &Regencia) -> Vec<bool> {
        r.botoes().into_iter().map(|b| b.habilitado).collect()
    }

    #[test]
    fn botoes_rotulos_e_habilitados() {
        assert!(Regencia::nova(minima()).botoes().is_empty());
        let mut r = em_aula();
        let base = [
            "Voltar etapa",
            "Pausar",
            "Avançar etapa",
            "Velocidade 1×",
            "Pular pergunta",
            "Ligar voz",
        ];
        assert_eq!(rotulos(&r), base);
        assert_eq!(habilitados(&r), [false, true, true, true, false, true]);
        // Em r1: só `Pular pergunta` junta com `Voltar etapa`.
        r.avancar(T + 6.5);
        assert_eq!(rotulos(&r), base);
        assert_eq!(habilitados(&r), [true, true, true, true, true, true]);
        // Pausada, a 1,5× e com a voz ligada.
        r.executar(Comando::AlternarPausa, T + 7.0);
        r.executar(Comando::ProximaVelocidade, T + 7.0);
        r.executar(Comando::AlternarVoz, T + 7.0);
        assert_eq!(
            rotulos(&r),
            [
                "Voltar etapa",
                "Continuar",
                "Avançar etapa",
                "Velocidade 1,5×",
                "Pular pergunta",
                "Desligar voz"
            ]
        );
        // Concluída: só voltar, velocidade e voz.
        for _ in 0..7 {
            r.executar(Comando::AvancarEtapa, T + 8.0);
        }
        assert_eq!(r.motor().unwrap().situacao(), Situacao::Concluida);
        assert_eq!(rotulos(&r)[1], "Pausar");
        assert_eq!(habilitados(&r), [true, false, false, true, false, true]);
    }

    #[test]
    fn regencia_entrega_a_conclusao_uma_vez() {
        let mut r = em_aula();
        assert_eq!(r.tomar_aula_concluida(), None);
        for _ in 0..7 {
            r.executar(Comando::AvancarEtapa, T + 8.0);
        }
        assert_eq!(r.motor().unwrap().situacao(), Situacao::Concluida);
        let c = r.tomar_aula_concluida().expect("a aula chegou ao fim");
        assert_eq!(c.aluno, "Ana");
        assert_eq!(c.aula_id, r.aula_id());
        assert!(c.nova_tentativa);
        assert_eq!(r.tomar_aula_concluida(), None);
        // Levantar-se no mesmo quadro não perde a conclusão que ninguém tomou.
        let mut r = em_aula();
        for _ in 0..7 {
            r.executar(Comando::AvancarEtapa, T + 8.0);
        }
        r.reagir(&[encerrada()], T + 9.0, &alunos_padrao());
        assert!(r.tomar_aula_concluida().is_some());
    }

    #[test]
    fn definir_aula_so_sem_motor() {
        let outra = crate::catalogo::aula("galinhas-e-coelhos").expect("aula embutida");
        let mut r = em_aula();
        let antes = r.aula_id().to_owned();
        assert!(!r.definir_aula(outra.clone()));
        assert_eq!(r.aula_id(), antes);
        r.reagir(&[encerrada()], T + 1.0, &alunos_padrao());
        assert!(r.definir_aula(outra));
        assert_eq!(r.aula_id(), "galinhas-e-coelhos");
        assert_ne!(antes, "galinhas-e-coelhos");
    }

    #[test]
    fn dicas_com_atalho() {
        let r = em_aula();
        let dicas: Vec<String> = r.botoes().into_iter().map(|b| b.dica).collect();
        assert_eq!(dicas[1], "Pausa ou continua a aula. Atalho: P");
        assert_eq!(
            dicas[3],
            "Troca a velocidade da aula. Atalhos: + e \u{2212}"
        );
        assert!(dicas[4].ends_with("Atalho: S"));
        assert!(dicas[5].ends_with("Atalho: F"));
    }

    #[test]
    fn atalhos_unicos() {
        let mut vistos: Vec<&str> = Vec::new();
        for c in Comando::TODOS {
            if let Some(a) = c.atalho() {
                assert!(!vistos.contains(&a), "atalho repetido: {a}");
                vistos.push(a);
            }
        }
        let sem_atalho: Vec<Comando> = Comando::TODOS
            .into_iter()
            .filter(|c| c.atalho().is_none())
            .collect();
        assert_eq!(
            sem_atalho,
            [Comando::ProximaVelocidade, Comando::LimparRascunho]
        );
        assert_eq!(vistos.len(), Comando::TODOS.len() - 2);
        for b in Comando::BOTOES {
            assert!(Comando::TODOS.contains(&b));
        }
    }

    const HOJE: fn() -> Data = || Data::civil(2026, 12, 5).unwrap();

    /// Uma regência com a aula iniciada e o professor parado em r1 (numérica; resposta "8").
    fn em_r1() -> Regencia {
        let mut r = em_aula();
        r.avancar(T + 6.5);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        r
    }

    fn texto(t: &str) -> EntradaAluno {
        EntradaAluno::Texto(t.into())
    }

    #[test]
    fn responder_pede_voz_da_fala() {
        // Voz desligada: nada.
        let mut r = em_r1();
        r.responder(texto("8"), T + 7.0, HOJE()).unwrap();
        assert_eq!(r.drenar_pedidos_voz(), []);
        // Ligada: a fala do feedback, na taxa da aula; entrada inválida não fala.
        let mut r = em_r1();
        r.executar(Comando::AlternarVoz, T + 6.5);
        r.drenar_pedidos_voz();
        assert!(r.responder(texto("abc"), T + 7.0, HOJE()).is_err());
        assert_eq!(r.drenar_pedidos_voz(), []);
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        // O enunciado ainda estava falando: a fala nova o cala antes.
        assert_eq!(
            r.drenar_pedidos_voz(),
            [
                PedidoVoz::Calar,
                PedidoVoz::Falar {
                    id: IdFala(2),
                    trechos: vec![
                        "Ainda não.".into(),
                        "Em que passo o raciocínio deixou de valer?".into()
                    ],
                    taxa: 1.0,
                    voz: None
                }
            ]
        );
        r.responder(texto("8"), T + 8.0, HOJE()).unwrap();
        assert_eq!(
            r.drenar_pedidos_voz(),
            [
                PedidoVoz::Calar,
                PedidoVoz::Falar {
                    id: IdFala(3),
                    trechos: vec![
                        "Isso mesmo!".into(),
                        "16 dividido por 2 é igual a 8.".into()
                    ],
                    taxa: 1.0,
                    voz: None
                }
            ]
        );
        // Sem aula, não há a quem responder.
        let mut sem = Regencia::nova(minima());
        assert_eq!(
            sem.responder(texto("8"), T, HOJE()),
            Err(ErroResposta::SemPergunta)
        );
    }

    #[test]
    fn pular_desabilita_com_pergunta_encerrada() {
        let mut r = em_r1();
        assert!(habilitados(&r)[4]);
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        assert!(habilitados(&r)[4], "ainda há tentativa");
        r.responder(texto("8"), T + 7.0, HOJE()).unwrap();
        assert!(!habilitados(&r)[4], "encerrada: segue por `Seguir a aula`");
        // O atalho S, com a pergunta encerrada, também segue a aula.
        r.executar(Comando::PularPergunta, T + 7.0);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::Andando);
        assert!(!r.atendimento().tem_pergunta());
    }

    #[test]
    fn seguir_aula_so_depois_de_encerrada() {
        let mut r = em_r1();
        r.seguir_aula(T + 7.0);
        assert_eq!(
            r.motor().unwrap().situacao(),
            Situacao::AguardandoResposta,
            "sem resposta, `seguir_aula` não faz nada"
        );
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        r.seguir_aula(T + 7.0);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        r.responder(texto("8"), T + 7.0, HOJE()).unwrap();
        r.seguir_aula(T + 7.0);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::Andando);
        assert_eq!(r.motor().unwrap().posicao(), Posicao { etapa: 1, passo: 0 });
        // `Pular pergunta` sem resposta registra `Pulada` no registro.
        let mut r = em_r1();
        r.executar(Comando::PularPergunta, T + 7.0);
        let registro = r.atendimento().registro().unwrap();
        assert_eq!(registro.resultados.len(), 1);
        assert_eq!(registro.resultados[0].0, "r1");
    }

    #[test]
    fn caderno_pausa_e_retoma_so_se_pausou() {
        // Aula correndo: abrir pausa, fechar retoma.
        let mut r = em_aula();
        r.avancar(T + 3.0);
        assert!(!r.motor().unwrap().pausado());
        r.executar(Comando::AlternarCaderno, T + 3.5);
        assert!(r.atendimento().caderno_aberto());
        assert!(r.motor().unwrap().pausado());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Fechar caderno");
        r.executar(Comando::AlternarCaderno, T + 4.0);
        assert!(!r.atendimento().caderno_aberto());
        assert!(!r.motor().unwrap().pausado());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (0)");
        // Já pausada pelo aluno: abrir e fechar não retoma.
        r.executar(Comando::AlternarPausa, T + 4.0);
        r.executar(Comando::AlternarCaderno, T + 4.0);
        r.executar(Comando::AlternarCaderno, T + 4.0);
        assert!(r.motor().unwrap().pausado());
        r.executar(Comando::AlternarPausa, T + 4.0);
        // Parada numa pergunta: o caderno não pausa nada.
        let mut r = em_r1();
        r.executar(Comando::AlternarCaderno, T + 7.0);
        assert!(!r.motor().unwrap().pausado());
        r.executar(Comando::AlternarCaderno, T + 7.0);
        assert!(!r.motor().unwrap().pausado());
        // Voz ligada: pausar pelo caderno pede `Calar` e fechá-lo fala a fala de novo.
        let mut r = em_aula();
        r.executar(Comando::AlternarVoz, T);
        r.avancar(T + 3.5);
        r.drenar_pedidos_voz();
        r.executar(Comando::AlternarCaderno, T + 4.0);
        assert_eq!(r.drenar_pedidos_voz(), [PedidoVoz::Calar]);
        r.executar(Comando::AlternarCaderno, T + 5.0);
        assert_eq!(r.drenar_pedidos_voz().len(), 1);
    }

    #[test]
    fn caderno_abre_sem_motor() {
        let mut r = Regencia::nova(minima());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (0)");
        assert!(r.botao_caderno(IdAluno(1)).habilitado);
        assert_eq!(
            r.botao_caderno(IdAluno(1)).dica,
            "Abre ou fecha o caderno de erros. Atalho: C"
        );
        r.executar(Comando::AlternarCaderno, T);
        assert!(r.atendimento().caderno_aberto());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Fechar caderno");
        r.executar(Comando::AlternarCaderno, T);
        assert!(!r.atendimento().caderno_aberto());
        assert!(r.motor().is_none());
        // O caderno sobrevive à aula e conta no botão.
        let mut r = em_r1();
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        assert!(r.tomar_caderno_mudou());
        assert!(!r.tomar_caderno_mudou());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (1)");
        r.reagir(&[encerrada()], T + 8.0, &alunos_padrao());
        assert!(r.motor().is_none());
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (1)");
    }

    #[test]
    fn legenda_mostra_a_fala_do_feedback() {
        let mut r = em_r1();
        assert_eq!(
            r.legenda().as_deref(),
            Some("Pergunta: Quanto é metade de 16?")
        );
        r.responder(texto("8"), T + 7.0, HOJE()).unwrap();
        assert_eq!(r.legenda().as_deref(), Some("Isso mesmo! 16 ÷ 2 = 8."));
        r.seguir_aula(T + 7.0);
        assert_eq!(r.legenda().as_deref(), Some("Este é o problema de hoje."));
        // Sem aula não há legenda.
        assert_eq!(Regencia::nova(minima()).legenda(), None);
    }

    #[test]
    fn salto_nao_pede_foco() {
        // Andando até a pergunta numérica: pede o campo.
        let mut r = em_aula();
        r.avancar(T + 6.5);
        assert_eq!(r.tomar_foco(), Some(Foco::Entrada));
        assert!(r.visao_pergunta().unwrap().numerica.is_some());
        // Voltar etapa cai no passo 0 (não é pergunta); avançar etapa até uma pergunta numérica por salto não pede.
        let mut r = em_aula();
        for _ in 0..5 {
            r.executar(Comando::AvancarEtapa, T + 3.0);
        }
        // Prática individual: s1 (numérica) por salto.
        assert_eq!(
            r.motor().unwrap().etapa(),
            crate::aula::TipoEtapa::PraticaIndividual
        );
        assert!(r.visao_pergunta().is_some());
        assert_eq!(r.tomar_foco(), None);
        // O resumo só existe com a aula concluída.
        assert!(r.resumo().is_none());
        r.executar(Comando::AvancarEtapa, T + 3.0);
        let resumo = r.resumo().expect("aula concluída");
        assert_eq!(
            resumo.linhas[0],
            "Itens de saída incompletos: 0 de 3 respondidos."
        );
        assert!(r.visao_pergunta().is_none());
        // Fechado o resumo, o painel some (as carteiras voltam a receber arrastes).
        r.fechar_resumo();
        assert!(r.resumo().is_none());
    }

    #[test]
    fn repaint_so_quando_o_tempo_corre() {
        let mut r = Regencia::nova(minima());
        assert_eq!(r.ate_proxima_mudanca(T), None);
        r.reagir(&[iniciada()], T, &alunos_padrao());
        // Abertura: faltam 3 s, limitado a 1 s.
        assert_eq!(r.ate_proxima_mudanca(T), Some(1.0));
        r.avancar(T + 2.9);
        let falta = r.ate_proxima_mudanca(T + 2.9).unwrap();
        assert!((falta - 0.1).abs() < 1e-9, "{falta}");
        // Escrevendo "Soma 20, diferença 4" (20 caracteres em 2,5 s, a 1×): o próximo caractere sai em 0,125 s.
        for _ in 0..8 {
            r.executar(Comando::PularPergunta, T + 2.9);
        }
        r.executar(Comando::AvancarEtapa, T + 3.0);
        r.avancar(T + 6.0 + 1.0);
        let t = T + 7.0;
        let s = r.ate_proxima_mudanca(t).expect("escrevendo ou falando");
        assert!((s - 0.125).abs() < 1e-9, "{s}");
        // Pausada, aguardando ou concluída: nada a esperar.
        r.executar(Comando::AlternarPausa, t);
        assert_eq!(r.ate_proxima_mudanca(t), None);
        r.executar(Comando::AlternarPausa, t);
        r.executar(Comando::VoltarEtapa, t);
        r.avancar(t + 100.0);
        assert_eq!(r.motor().unwrap().situacao(), Situacao::AguardandoResposta);
        assert_eq!(r.ate_proxima_mudanca(t + 100.0), None);
        for _ in 0..7 {
            r.executar(Comando::AvancarEtapa, t + 100.0);
        }
        assert_eq!(r.ate_proxima_mudanca(t + 100.0), None);
        // Descontado o tempo que já passou desde o último `avancar` (0,1 − 0,09 = 0,01 s, abaixo do mínimo).
        let mut r = em_aula();
        r.avancar(T + 2.9);
        assert_eq!(r.ate_proxima_mudanca(T + 2.99), Some(1.0 / 60.0));
    }
    // ----- Rascunho -----

    use crate::rascunho::Ponto;

    fn risco(r: &mut Regencia, x: f32) {
        r.no_rascunho(Gesto::Pressionar(Ponto { x, y: 10.0 }));
        r.no_rascunho(Gesto::Arrastar(Ponto {
            x: x + 20.0,
            y: 10.0,
        }));
        r.no_rascunho(Gesto::Soltar);
    }

    fn tracos(r: &Regencia) -> usize {
        r.atendimento().rascunho().map_or(0, |r| r.tracos().count())
    }

    /// Segue pelas etapas até a próxima pergunta ativa (no máximo 12 passos).
    fn ate_a_proxima_pergunta(r: &mut Regencia) {
        for _ in 0..12 {
            if r.atendimento().tem_pergunta() {
                return;
            }
            r.executar(Comando::AvancarEtapa, T + 7.0);
        }
        panic!("sem pergunta");
    }

    #[test]
    fn rascunho_so_existe_com_pergunta() {
        let mut r = em_aula();
        assert!(r.botao_rascunho().is_none());
        r.executar(Comando::AlternarRascunho, T);
        assert!(!r.atendimento().rascunho_aberto());
        assert!(r.rascunho_visivel().is_none());
        assert!(r.botoes_rascunho().is_empty());
        // Sem aula nenhuma também.
        let mut sem = Regencia::nova(minima());
        sem.executar(Comando::AlternarRascunho, T);
        assert!(sem.botao_rascunho().is_none());
        assert!(!sem.atendimento().rascunho_aberto());
        // Numa pergunta, existe: abre e fecha.
        let mut r = em_r1();
        let fechado = r.botao_rascunho().unwrap();
        assert_eq!(fechado.rotulo, rascunho::ROTULO_RASCUNHO);
        assert_eq!(fechado.selecionado, Some(false));
        r.executar(Comando::AlternarRascunho, T + 7.0);
        assert!(r.rascunho_visivel().is_some());
        let aberto = r.botao_rascunho().unwrap();
        assert_eq!(aberto.rotulo, rascunho::ROTULO_RASCUNHO);
        assert_eq!(
            aberto.selecionado,
            Some(true),
            "aberto, o botão vem selecionado"
        );
        r.executar(Comando::AlternarRascunho, T + 7.0);
        assert!(r.rascunho_visivel().is_none());
        assert!(r.atendimento().rascunho().is_some());
    }

    #[test]
    fn rascunho_nasce_vazio_e_morre_com_a_pergunta() {
        // Errar, acertar e seguir a aula.
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.responder(texto("7"), T + 7.0, HOJE()).unwrap();
        assert_eq!(tracos(&r), 1, "errar não apaga");
        r.responder(texto("8"), T + 7.0, HOJE()).unwrap();
        assert!(r.atendimento().encerrada());
        assert_eq!(tracos(&r), 1, "a pergunta encerrada ainda tem o rascunho");
        r.seguir_aula(T + 7.0);
        ate_a_proxima_pergunta(&mut r);
        assert!(r.atendimento().rascunho_aberto(), "a preferência continua");
        assert_eq!(tracos(&r), 0);
        assert!(r.rascunho_visivel().is_some());
        // Pular.
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.executar(Comando::PularPergunta, T + 7.0);
        assert!(r.atendimento().rascunho().is_none());
        ate_a_proxima_pergunta(&mut r);
        assert_eq!(tracos(&r), 0);
        assert!(r.atendimento().rascunho_aberto());
        // Voltar etapa e chegar à mesma pergunta de novo.
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.executar(Comando::VoltarEtapa, T + 7.0);
        assert!(r.atendimento().rascunho().is_none());
        r.avancar(T + 20.0);
        assert!(r.atendimento().tem_pergunta());
        assert_eq!(tracos(&r), 0);
        assert!(r.atendimento().rascunho_aberto());
        // Avançar etapa.
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.executar(Comando::AvancarEtapa, T + 7.0);
        ate_a_proxima_pergunta(&mut r);
        assert_eq!(tracos(&r), 0);
        // Fim da aula: sem pergunta, sem rascunho.
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.reagir(&[encerrada()], T + 8.0, &alunos_padrao());
        assert!(r.atendimento().rascunho().is_none());
        assert!(r.rascunho_visivel().is_none());
    }

    #[test]
    fn rascunho_nao_e_corrigido() {
        let mut com = em_r1();
        com.executar(Comando::AlternarRascunho, T + 7.0);
        for x in [5.0, 50.0, 95.0] {
            risco(&mut com, x);
        }
        assert_eq!(tracos(&com), 3);
        let mut sem = em_r1();
        for resposta in ["7", "8"] {
            let a = com.responder(texto(resposta), T + 7.0, HOJE());
            let b = sem.responder(texto(resposta), T + 7.0, HOJE());
            assert_eq!(a, b);
        }
        assert_eq!(com.legenda(), sem.legenda());
        assert_eq!(com.atendimento().registro(), sem.atendimento().registro());
        assert_eq!(
            com.atendimento().caderno().para_json(),
            sem.atendimento().caderno().para_json()
        );
        assert_eq!(com.visao_pergunta(), sem.visao_pergunta());
    }

    #[test]
    fn caderno_aberto_esconde_e_bloqueia_o_rascunho() {
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        risco(&mut r, 5.0);
        r.executar(Comando::AlternarCaderno, T + 7.0);
        assert!(r.rascunho_visivel().is_none());
        assert!(r.botao_rascunho().is_none());
        assert!(r.botoes_rascunho().is_empty());
        for c in [
            Comando::AlternarRascunho,
            Comando::AlternarBorracha,
            Comando::DesfazerRascunho,
            Comando::LimparRascunho,
        ] {
            r.executar(c, T + 7.0);
        }
        r.no_rascunho(Gesto::Pressionar(Ponto { x: 1.0, y: 1.0 }));
        r.no_rascunho(Gesto::Soltar);
        assert!(r.atendimento().rascunho_aberto(), "R não fechou");
        assert_eq!(tracos(&r), 1, "nada mudou");
        assert_eq!(
            r.atendimento().rascunho().unwrap().ferramenta(),
            Ferramenta::Caneta
        );
        // Ao fechar o caderno, o rascunho volta com os traços.
        r.executar(Comando::AlternarCaderno, T + 7.0);
        assert_eq!(r.rascunho_visivel().unwrap().tracos().count(), 1);
        assert!(r.botao_rascunho().is_some());
    }

    #[test]
    fn aula_nova_comeca_com_rascunho_fechado() {
        let mut r = em_r1();
        r.executar(Comando::AlternarRascunho, T + 7.0);
        assert!(r.atendimento().rascunho_aberto());
        r.reagir(&[encerrada()], T + 8.0, &alunos_padrao());
        r.reagir(&[iniciada()], T + 9.0, &alunos_padrao());
        assert!(!r.atendimento().rascunho_aberto());
        assert!(r.rascunho_visivel().is_none());
    }

    #[test]
    fn botoes_do_rascunho() {
        let mut r = em_r1();
        assert!(r.botoes_rascunho().is_empty(), "fechado");
        r.executar(Comando::AlternarRascunho, T + 7.0);
        let b = r.botoes_rascunho();
        let rotulos: Vec<&str> = b.iter().map(|b| b.rotulo.as_str()).collect();
        assert_eq!(rotulos, ["Usar borracha", "Desfazer", "Limpar tudo"]);
        let habilitados: Vec<bool> = b.iter().map(|b| b.habilitado).collect();
        assert_eq!(habilitados, [true, false, false]);
        assert!(b[0].dica.ends_with("Atalho: B"), "{}", b[0].dica);
        assert!(b[1].dica.ends_with("Atalho: D"), "{}", b[1].dica);
        assert!(b[2].dica.ends_with("Atalho: nenhum"), "{}", b[2].dica);
        assert!(r.botao_rascunho().unwrap().dica.ends_with("Atalho: R"));
        // Com um traço, desfazer e limpar habilitam, e a borracha vira "Usar caneta".
        risco(&mut r, 5.0);
        r.executar(Comando::AlternarBorracha, T + 7.0);
        let b = r.botoes_rascunho();
        assert_eq!(b[0].rotulo, "Usar caneta");
        assert!(b[1].habilitado && b[2].habilitado);
        // Limpar tudo e desfazer pelos comandos.
        r.executar(Comando::LimparRascunho, T + 7.0);
        assert_eq!(tracos(&r), 0);
        assert!(!r.botoes_rascunho()[2].habilitado);
        r.executar(Comando::DesfazerRascunho, T + 7.0);
        assert_eq!(tracos(&r), 1);
        assert_eq!(
            r.atendimento().rascunho().unwrap().ferramenta(),
            Ferramenta::Borracha
        );
    }

    #[test]
    fn erros_de_prova_contam_no_botao() {
        let mut r = em_aula();
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (0)");
        let erro = |id: &str| NovoErro {
            aluno: "Aluno".into(),
            aula_id: "banco".into(),
            pergunta_id: id.into(),
            ..Default::default()
        };
        assert_eq!(
            r.registrar_no_caderno(vec![erro("q1"), erro("q2")], HOJE()),
            2
        );
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (2)");
        assert!(r.tomar_caderno_mudou());
    }

    #[test]
    fn botao_do_caderno_conta_so_o_aluno() {
        let mut r = Regencia::nova(minima());
        let erro = |aluno: &str, id: &str| NovoErro {
            aluno: aluno.into(),
            aula_id: "banco".into(),
            pergunta_id: id.into(),
            ..Default::default()
        };
        r.registrar_no_caderno(
            vec![erro("Ana", "q1"), erro("Ana", "q2"), erro("Bruno", "q3")],
            HOJE(),
        );
        assert_eq!(r.botao_caderno(IdAluno(1)).rotulo, "Caderno de erros (2)");
        assert_eq!(r.botao_caderno(IdAluno(2)).rotulo, "Caderno de erros (1)");
        assert_eq!(r.botao_caderno(IdAluno(3)).rotulo, "Caderno de erros (0)");
    }

    #[test]
    fn regencia_revisar_delega() {
        use crate::caderno::{ChaveCaderno, Revisao};
        let pagina = NovoErro {
            aluno: "Aluno".into(),
            aula_id: "banco".into(),
            pergunta_id: "q1".into(),
            ..Default::default()
        };
        let revisada = |acertou| Revisada {
            chave: ChaveCaderno {
                aluno: "Aluno".into(),
                aluno_id: None,
                aula_id: "banco".into(),
                pergunta_id: "q1".into(),
            },
            acertou,
        };
        // Sem aula em andamento e com aula: a mesma regra do caderno.
        for mut r in [Regencia::nova(minima()), em_aula()] {
            r.registrar_no_caderno(vec![pagina.clone()], HOJE());
            r.tomar_caderno_mudou();
            // Antes do vencimento não aplica (a página vence amanhã).
            assert_eq!(r.revisar(&revisada(true), HOJE()), None);
            assert!(!r.tomar_caderno_mudou());
            let amanha = HOJE().mais_dias(1);
            assert_eq!(
                r.revisar(&revisada(true), amanha),
                Some(Revisao {
                    acertos_seguidos: 1,
                    saiu: false
                })
            );
            assert!(r.tomar_caderno_mudou());
            assert_eq!(r.atendimento().caderno().entradas()[0].acertos_seguidos, 1);
        }
    }
}
