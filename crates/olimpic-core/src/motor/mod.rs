//! Motor da aula: percorre as etapas e os passos de uma [`AulaValida`], com o relógio entrando de fora. Máquina de
//! estados pura e determinística: o app só desenha o que o motor diz e repassa comandos.
//!
//! Regras (conferidas pelos testes):
//! 1. **Relógio:** o motor recebe `agora: f64` em segundos, o mesmo relógio da sessão, sempre de fora. Usa o mesmo
//!    `Relogio` defensivo da sessão: o relógio nunca recua, e NaN ou infinito são ignorados.
//! 2. **Situações:** [`Situacao::Abertura`] → `Andando` ⇄ `AguardandoResposta` → `Concluida`. A pausa é um campo à
//!    parte (`pausado`), que vale em qualquer situação menos `Concluida` (não se pausa uma aula concluída).
//! 3. **Tempo de aula:** a cada [`Motor::avancar`], `dt = agora − último`. Se o motor não está pausado e está em
//!    `Abertura` ou em `Andando`, `no_passo += dt × velocidade.fator()`. O tempo que sobra **atravessa os passos**:
//!    um salto grande de relógio percorre vários passos de uma vez e para na primeira pergunta.
//! 4. **Durações (segundos de aula, a 1×):** [`ABERTURA_S`] para a abertura (a lousa mostra a saudação da sessão);
//!    `fala`: [`duracao_da_fala`], isto é, `max(`[`FALA_MIN_S`]`, palavras × `[`SEGUNDOS_POR_PALAVRA`]`)`; `escrever`:
//!    `max(`[`ESCREVER_MIN_S`]`, caracteres × `[`SEGUNDOS_POR_CARACTERE`]`)`; `pausa`: os segundos do passo;
//!    `apagar`: [`APAGAR_S`]; `pergunta`: sem duração (o motor espera). As constantes são diádicas, de modo que os
//!    testes comparam tempos exatos. Os `minutos` das etapas no JSON são o tempo planejado da aula, com as respostas;
//!    o motor não os usa.
//! 5. **Pergunta:** ao chegar numa pergunta, o motor para em `AguardandoResposta`. [`Motor::seguir`] passa para o
//!    passo seguinte. Quem o chama é a [`Regencia`]: responder → feedback → "Seguir a aula"
//!    ([`Regencia::seguir_aula`]) ou "Pular pergunta" (regras do aluno em [`atendimento`]).
//! 6. **Velocidade:** [`Velocidade`] com fatores 0,5, 1, 1,5 e 2; começa em `Normal`. `mais_rapido` e `mais_lento`
//!    param nas pontas e `proxima_velocidade` (o botão) roda em ciclo. Todo comando primeiro chama `avancar(agora)`,
//!    de modo que o tempo até o comando conta na velocidade antiga.
//! 7. **Voltar etapa:** no 1º passo da etapa e com `no_passo <` [`LIMIAR_VOLTAR_S`], vai para o início da etapa
//!    anterior; se já passou disso, recomeça a etapa atual; na 1ª etapa, recomeça a 1ª. Em `Abertura` não faz nada;
//!    em `Concluida`, recomeça a última etapa. "Início" é `no_passo = 0` no passo 0, com a situação recalculada.
//! 8. **Avançar etapa:** vai para o início da etapa seguinte; da `Abertura`, para o início da 1ª; da última etapa,
//!    para `Concluida`; em `Concluida` não faz nada.
//! 9. **Pausa:** `pausar` e `continuar` não mexem na posição. Voltar, avançar e pular funcionam com o motor pausado e
//!    ele **continua pausado** depois deles (a pausa, se estava ligada, atravessa até a `Concluida`, onde não tem
//!    efeito nem aparece no estado).
//! 10. **Quadro:** [`quadro_em`] é uma função pura da posição: os passos anteriores já valem por inteiro, e no passo
//!     atual um `escrever` revela `ceil(caracteres × progresso)` caracteres. As entradas saem na **ordem planejada**.
//!     [`Motor::quadro`] é sempre `quadro_em(posição atual)`; por isso voltar ou avançar recompõe o quadro sem nenhum
//!     estado extra.
//! 11. **Legenda:** em `Abertura` não há; numa `fala`, é o texto; em `escrever`, `pausa` e `apagar`, continua a última
//!     fala anterior **da mesma etapa**; numa pergunta, é "Pergunta: {enunciado}"; em `Concluida`, [`FIM_DA_AULA`].
//! 12. **Eventos:** [`EventoMotor`]: `Passo` sai sempre que um passo começa (andando ou por comando); `Salto` sai em
//!     voltar e avançar etapa (antes do `Passo`); `Pausada`, `Retomada` e `Concluida` saem nas mudanças.
//! 13. **Regência (sessão → motor):** ver [`Regencia`].
//! 14. **Voz:** ver [`PedidoVoz`] e [`Regencia`]. A voz começa desligada (o navegador exige um gesto do usuário).
//!     `Falar` nunca cancela a fala anterior: quem cala é sempre um `Calar` explícito (salto, pausa, fim da aula ou
//!     uma fala nova com outra ainda em curso). A voz que fala vem de [`Regencia::informar_vozes`].
//! 15. **Fala esperada (voz ligada):** com [`Motor::definir_espera_de_fala`] ligada, o fim da fala vem de fora
//!     ([`Motor::fala_terminou`], o `onend` do navegador, com o relógio injetado) em vez do tempo estimado.
//!     a) Entrar num passo `fala` abre a fala em curso (decorrido 0, `terminou = falso`). Nesse modo o passo `fala`
//!     dura **0** no motor: o tempo segue para os passos seguintes (testes `espera_*`).
//!     b) **Portão:** enquanto há fala em curso, o motor não entra num passo `fala`, `pergunta` ou `pausa`, num
//!     passo de outra etapa, nem no fim da aula. Fica no passo atual, e `no_passo` continua contando (o
//!     `progresso` fica em 1). Os `escrever` e `apagar` da mesma etapa seguem: o professor escreve enquanto fala.
//!     c) O `decorrido` da fala anda com o tempo de aula (velocidade incluída; parado na pausa). A fala em curso
//!     acaba quando `decorrido ≥ limite` (`duracao_da_fala × `[`FATOR_LIMITE_FALA`]` + `[`FOLGA_LIMITE_FALA_S`]),
//!     ou quando `terminou` **e** `decorrido ≥ piso` (`duracao_da_fala × `[`FATOR_PISO_FALA`]). O piso impede que
//!     um `onend` instantâneo (navegador sem voz) faça a legenda passar sem ser lida; o limite destrava a aula se
//!     o `onend` nunca vier.
//!     d) `fala_terminou(agora)`: `avancar(agora)` e depois marca `terminou`. Se o piso já passou, encerra a fala e
//!     corre com sobra 0, cruzando o portão no mesmo instante. Sem fala em curso, só faz `avancar`.
//!     e) `pausar` conserva a fala em curso; `continuar` zera o `decorrido` e o `terminou` dela (a Regência fala de
//!     novo). Os saltos (`voltar_etapa`, `avancar_etapa`) descartam a fala em curso antes de entrar no passo novo.
//!     f) `definir_espera_de_fala(ligada, agora)`: `avancar(agora)` e grava a espera. Ligada num passo `fala` em
//!     `Andando`, abre a fala em curso desse passo. Desligada, descarta a fala em curso e volta à regra 4.
//!     g) **Estado estável:** todo comando que entra num passo ou abre o portão (`saltar`, `seguir`, `continuar`,
//!     `fala_terminou`, `definir_espera_de_fala`) termina com `correr(0)` se o motor não está pausado; assim,
//!     `avancar(t)` repetido no mesmo `t` continua sem efeito.
//!     h) Sem a espera, nada muda: valem as regras 1 a 14 como antes.

pub mod atendimento;
mod quadro;
mod regencia;

use std::sync::Arc;

use crate::aula::{Aula, AulaValida, Passo, TipoEtapa};
use crate::relogio::Relogio;
use crate::sala::Retangulo;

pub use atendimento::{
    Atendimento, BotaoAlternativa, Desfecho, Dominio, EntradaAluno, ErroResposta, Feedback, Foco,
    ROTULO_FECHAR_RESUMO, RegistroAula, ResumoAula, SituacaoFeedback, TITULO_RESUMO, VisaoNumerica,
    VisaoPergunta, fala_acerto, textos_da_legenda, textos_falados,
};
pub use quadro::{
    EntradaVisivel, LayoutQuadro, LayoutRegiao, PROPORCAO_TITULO_AULA, PROPORCAO_TITULO_REGIAO,
    QuadroVisivel, RegiaoVisivel, layout_quadro, quadro_em,
};
pub use regencia::{Botao, Comando, IdFala, PedidoVoz, ROTULO_FECHAR_CADERNO, Regencia};

/// Duração da abertura, em segundos de aula.
pub const ABERTURA_S: f64 = 3.0;
/// Menor duração de uma fala.
pub const FALA_MIN_S: f64 = 2.0;
/// Segundos por palavra de uma fala (cerca de 120 palavras por minuto, ritmo de leitura confortável no 6º ano).
pub const SEGUNDOS_POR_PALAVRA: f64 = 0.5;
/// Menor duração de um `escrever`.
pub const ESCREVER_MIN_S: f64 = 1.0;
/// Segundos por caractere escrito.
pub const SEGUNDOS_POR_CARACTERE: f64 = 0.125;
/// Duração de um `apagar`.
pub const APAGAR_S: f64 = 1.0;
/// Fração da duração estimada de uma fala abaixo da qual o fim dela (vindo de fora) não vale (regra 15).
pub const FATOR_PISO_FALA: f64 = 0.5;
/// Múltiplo da duração estimada de uma fala em que ela é dada por encerrada, se o fim não vier (regra 15).
pub const FATOR_LIMITE_FALA: f64 = 2.0;
/// Segundos somados ao limite da fala (regra 15).
pub const FOLGA_LIMITE_FALA_S: f64 = 2.0;
/// Depois deste tempo no 1º passo de uma etapa, "voltar etapa" recomeça a etapa em vez de ir para a anterior.
pub const LIMIAR_VOLTAR_S: f64 = 2.0;

/// Prefixo da legenda de uma pergunta.
pub const PREFIXO_PERGUNTA: &str = "Pergunta: ";
/// Legenda ao fim da aula.
pub const FIM_DA_AULA: &str = "Fim da aula. Bom trabalho!";
/// Estado em `Abertura`.
pub const ESTADO_ABERTURA: &str = "Abertura da aula";
/// Estado em `Concluida`.
pub const ESTADO_CONCLUIDA: &str = "Aula concluída";
/// Sufixo do estado com a aula pausada.
pub const SUFIXO_PAUSADA: &str = " · Pausada";
/// Sufixo do estado numa pergunta.
pub const SUFIXO_AGUARDANDO: &str = " · Aguardando resposta";

/// Onde a aula está: o índice da etapa e o do passo dentro dela. `etapa == etapas.len()` é o fim da aula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Posicao {
    pub etapa: usize,
    pub passo: usize,
}

impl Posicao {
    /// Depois do último passo da aula.
    pub fn fim(aula: &Aula) -> Posicao {
        Posicao {
            etapa: aula.etapas.len(),
            passo: 0,
        }
    }

    /// O passo seguinte; depois do último, [`Posicao::fim`].
    pub fn seguinte(self, aula: &Aula) -> Posicao {
        let passos = aula.etapas.get(self.etapa).map_or(0, |e| e.passos.len());
        if self.passo + 1 < passos {
            Posicao {
                passo: self.passo + 1,
                ..self
            }
        } else {
            Posicao {
                etapa: (self.etapa + 1).min(aula.etapas.len()),
                passo: 0,
            }
        }
    }

    /// O passo desta posição; `None` no fim da aula.
    pub fn passo(self, aula: &Aula) -> Option<&Passo> {
        aula.etapas.get(self.etapa)?.passos.get(self.passo)
    }
}

/// Em que ponto da aula o motor está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    Abertura,
    Andando,
    AguardandoResposta,
    Concluida,
}

/// Velocidade da aula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Velocidade {
    Metade,
    Normal,
    UmEMeio,
    Dobro,
}

impl Velocidade {
    /// Da mais lenta para a mais rápida.
    pub const TODAS: [Velocidade; 4] = [
        Velocidade::Metade,
        Velocidade::Normal,
        Velocidade::UmEMeio,
        Velocidade::Dobro,
    ];

    /// Segundos de aula por segundo de relógio.
    pub fn fator(self) -> f64 {
        match self {
            Velocidade::Metade => 0.5,
            Velocidade::Normal => 1.0,
            Velocidade::UmEMeio => 1.5,
            Velocidade::Dobro => 2.0,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Velocidade::Metade => "0,5×",
            Velocidade::Normal => "1×",
            Velocidade::UmEMeio => "1,5×",
            Velocidade::Dobro => "2×",
        }
    }

    fn indice(self) -> usize {
        Self::TODAS.iter().position(|v| *v == self).unwrap_or(1)
    }

    /// A velocidade acima; na mais rápida, ela mesma.
    pub fn mais_rapida(self) -> Velocidade {
        Self::TODAS[(self.indice() + 1).min(Self::TODAS.len() - 1)]
    }

    /// A velocidade abaixo; na mais lenta, ela mesma.
    pub fn mais_lenta(self) -> Velocidade {
        Self::TODAS[self.indice().saturating_sub(1)]
    }

    /// A seguinte, em ciclo: 0,5× → 1× → 1,5× → 2× → 0,5×.
    pub fn proxima(self) -> Velocidade {
        Self::TODAS[(self.indice() + 1) % Self::TODAS.len()]
    }
}

/// Duração estimada de uma fala, em segundos de aula a 1× (regra 4).
pub fn duracao_da_fala(texto: &str) -> f64 {
    let palavras = texto.split_whitespace().count() as f64;
    FALA_MIN_S.max(palavras * SEGUNDOS_POR_PALAVRA)
}

/// Duração de um passo, em segundos de aula a 1× (regra 4). `None` para uma pergunta.
pub fn duracao(passo: &Passo, aula: &Aula) -> Option<f64> {
    match passo {
        Passo::Fala(texto) => Some(duracao_da_fala(texto)),
        Passo::Escrever(id) => {
            let caracteres = quadro::caracteres_da_entrada(aula, id) as f64;
            Some(ESCREVER_MIN_S.max(caracteres * SEGUNDOS_POR_CARACTERE))
        }
        Passo::Pausa(segundos) => Some(f64::from(*segundos)),
        Passo::Apagar(_) => Some(APAGAR_S),
        Passo::Pergunta(_) => None,
    }
}

/// Fato ocorrido no motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoMotor {
    /// Um passo começou.
    Passo(Posicao),
    /// Voltou ou avançou etapa.
    Salto,
    Pausada,
    Retomada,
    /// A aula acabou.
    Concluida,
}

/// A fala que o motor espera terminar (regra 15).
#[derive(Debug, Clone, Copy, PartialEq)]
struct FalaEmCurso {
    /// O passo `fala` que a abriu.
    posicao: Posicao,
    /// Segundos de aula desde que a fala começou (ou foi retomada).
    decorrido: f64,
    piso: f64,
    limite: f64,
    /// O fim da fala chegou de fora (`fala_terminou`).
    terminou: bool,
}

impl FalaEmCurso {
    fn nova(posicao: Posicao, texto: &str) -> FalaEmCurso {
        let estimada = duracao_da_fala(texto);
        FalaEmCurso {
            posicao,
            decorrido: 0.0,
            piso: estimada * FATOR_PISO_FALA,
            limite: estimada * FATOR_LIMITE_FALA + FOLGA_LIMITE_FALA_S,
            terminou: false,
        }
    }

    /// O `decorrido` em que a fala acaba, no estado atual.
    fn alvo(&self) -> f64 {
        if self.terminou {
            self.piso
        } else {
            self.limite
        }
    }

    /// Segundos de aula até a fala acabar.
    fn restante(&self) -> f64 {
        (self.alvo() - self.decorrido).max(0.0)
    }

    fn acabou(&self) -> bool {
        self.decorrido >= self.alvo()
    }
}

/// O motor da aula.
#[derive(Debug, Clone, PartialEq)]
pub struct Motor {
    aula: Arc<AulaValida>,
    situacao: Situacao,
    posicao: Posicao,
    /// Segundos de aula dentro do passo atual (ou da abertura).
    no_passo: f64,
    velocidade: Velocidade,
    pausado: bool,
    relogio: Relogio,
    /// O fim das falas vem de fora (regra 15).
    espera_fala: bool,
    fala_em_curso: Option<FalaEmCurso>,
}

impl Motor {
    /// Um motor novo em `Abertura`, com a aula começando em `agora`.
    pub fn novo(aula: Arc<AulaValida>, agora: f64) -> Motor {
        Motor {
            aula,
            situacao: Situacao::Abertura,
            posicao: Posicao { etapa: 0, passo: 0 },
            no_passo: 0.0,
            velocidade: Velocidade::Normal,
            pausado: false,
            relogio: Relogio::em(agora),
            espera_fala: false,
            fala_em_curso: None,
        }
    }

    pub fn situacao(&self) -> Situacao {
        self.situacao
    }

    pub fn posicao(&self) -> Posicao {
        self.posicao
    }

    pub fn velocidade(&self) -> Velocidade {
        self.velocidade
    }

    pub fn pausado(&self) -> bool {
        self.pausado
    }

    /// O fim das falas vem de fora (regra 15).
    pub fn espera_de_fala(&self) -> bool {
        self.espera_fala
    }

    /// O passo `fala` cujo fim o motor espera (regra 15).
    pub fn fala_em_curso(&self) -> Option<Posicao> {
        self.fala_em_curso.map(|f| f.posicao)
    }

    pub fn aula(&self) -> &Aula {
        self.aula.aula()
    }

    /// A etapa atual (na `Abertura`, a 1ª; em `Concluida`, a última).
    pub fn etapa(&self) -> TipoEtapa {
        let etapas = &self.aula().etapas;
        etapas[self.indice_da_etapa()].etapa
    }

    /// Índice da etapa atual, sempre válido (mesma regra de [`Motor::etapa`]).
    fn indice_da_etapa(&self) -> usize {
        self.posicao.etapa.min(self.aula().etapas.len() - 1)
    }

    /// Quanto do passo atual já passou, de 0 a 1.
    pub fn progresso(&self) -> f64 {
        match self.situacao {
            Situacao::Abertura => (self.no_passo / ABERTURA_S).clamp(0.0, 1.0),
            Situacao::Andando => self.duracao_atual().map_or(0.0, |d| {
                if d <= 0.0 {
                    1.0
                } else {
                    (self.no_passo / d).clamp(0.0, 1.0)
                }
            }),
            Situacao::AguardandoResposta => 0.0,
            Situacao::Concluida => 1.0,
        }
    }

    /// Duração do passo atual no motor: com a espera de fala, um passo `fala` dura 0 (regra 15a).
    fn duracao_atual(&self) -> Option<f64> {
        let passo = self.posicao.passo(self.aula())?;
        if self.espera_fala && matches!(passo, Passo::Fala(_)) {
            return Some(0.0);
        }
        duracao(passo, self.aula())
    }

    /// Faz o tempo andar até `agora` (regras 3 e 5).
    pub fn avancar(&mut self, agora: f64) -> Vec<EventoMotor> {
        let antes = self.relogio.ultimo();
        let agora = self.relogio.marcar(agora);
        let mut eventos = Vec::new();
        if self.pausado {
            return eventos;
        }
        self.correr((agora - antes) * self.velocidade.fator(), &mut eventos);
        eventos
    }

    /// O passo seguinte pode começar com a fala ainda em curso: é um `escrever` ou `apagar` da mesma etapa.
    fn seguinte_livre_durante_a_fala(&self) -> bool {
        let seguinte = self.posicao.seguinte(self.aula());
        seguinte.etapa == self.posicao.etapa
            && matches!(
                seguinte.passo(self.aula()),
                Some(Passo::Escrever(_) | Passo::Apagar(_))
            )
    }

    /// Deixa passar `sobra` segundos de aula (regras 3, 5 e 15): o tempo atravessa os passos e para na primeira
    /// pergunta ou no portão de uma fala em curso. Com `sobra = 0`, só leva o motor a um estado estável.
    fn correr(&mut self, mut sobra: f64, eventos: &mut Vec<EventoMotor>) {
        loop {
            if self.fala_em_curso.is_some_and(|f| f.acabou()) {
                self.fala_em_curso = None;
            }
            let falta = match self.situacao {
                Situacao::Abertura => ABERTURA_S - self.no_passo,
                Situacao::Andando => self.duracao_atual().map_or(0.0, |d| d - self.no_passo),
                Situacao::AguardandoResposta | Situacao::Concluida => return,
            }
            .max(0.0);
            let ate_passo = if self.fala_em_curso.is_some() && !self.seguinte_livre_durante_a_fala()
            {
                f64::INFINITY
            } else {
                falta
            };
            let ate_fala = self.fala_em_curso.map_or(f64::INFINITY, |f| f.restante());
            if sobra < ate_passo.min(ate_fala) {
                self.consumir(sobra);
                return;
            }
            if ate_fala <= ate_passo {
                // A fala acaba antes (ou junto): no topo do laço ela se encerra e o portão se abre.
                self.consumir(ate_fala);
                if let Some(f) = self.fala_em_curso.as_mut() {
                    f.decorrido = f.alvo();
                }
                sobra -= ate_fala;
                continue;
            }
            self.consumir(ate_passo);
            sobra -= ate_passo;
            let proxima = if self.situacao == Situacao::Abertura {
                Posicao { etapa: 0, passo: 0 }
            } else {
                self.posicao.seguinte(self.aula())
            };
            self.entrar(proxima, eventos);
        }
    }

    /// Passam `dt` segundos de aula no passo atual (e na fala em curso, se há).
    fn consumir(&mut self, dt: f64) {
        self.no_passo += dt;
        if let Some(f) = self.fala_em_curso.as_mut() {
            f.decorrido += dt;
        }
    }

    /// Começa o passo em `posicao` (ou conclui a aula, se for o fim).
    fn entrar(&mut self, posicao: Posicao, eventos: &mut Vec<EventoMotor>) {
        self.no_passo = 0.0;
        if posicao >= Posicao::fim(self.aula()) {
            self.posicao = Posicao::fim(self.aula());
            self.situacao = Situacao::Concluida;
            eventos.push(EventoMotor::Concluida);
            return;
        }
        self.posicao = posicao;
        self.situacao = match posicao.passo(self.aula()) {
            Some(Passo::Pergunta(_)) => Situacao::AguardandoResposta,
            _ => Situacao::Andando,
        };
        if self.espera_fala
            && let Some(Passo::Fala(texto)) = posicao.passo(self.aula())
        {
            self.fala_em_curso = Some(FalaEmCurso::nova(posicao, texto));
        }
        eventos.push(EventoMotor::Passo(posicao));
    }

    /// Salta para `posicao` (voltar ou avançar etapa): `Salto`, depois o passo (regra 15e: a fala em curso cai).
    fn saltar(&mut self, posicao: Posicao, mut eventos: Vec<EventoMotor>) -> Vec<EventoMotor> {
        eventos.push(EventoMotor::Salto);
        self.fala_em_curso = None;
        self.entrar(posicao, &mut eventos);
        self.estabilizar(&mut eventos);
        eventos
    }

    /// Regra 15g: leva o motor a um estado estável, se ele corre.
    fn estabilizar(&mut self, eventos: &mut Vec<EventoMotor>) {
        if !self.pausado {
            self.correr(0.0, eventos);
        }
    }

    /// Regra 15f.
    pub fn definir_espera_de_fala(&mut self, ligada: bool, agora: f64) -> Vec<EventoMotor> {
        let mut eventos = self.avancar(agora);
        if ligada && !self.espera_fala {
            self.espera_fala = true;
            if self.situacao == Situacao::Andando
                && let Some(Passo::Fala(texto)) = self.posicao.passo(self.aula())
            {
                self.fala_em_curso = Some(FalaEmCurso::nova(self.posicao, texto));
            }
        } else if !ligada {
            self.espera_fala = false;
            self.fala_em_curso = None;
        }
        self.estabilizar(&mut eventos);
        eventos
    }

    /// Regra 15d: o navegador terminou de falar a fala em curso.
    pub fn fala_terminou(&mut self, agora: f64) -> Vec<EventoMotor> {
        let mut eventos = self.avancar(agora);
        if let Some(f) = self.fala_em_curso.as_mut() {
            f.terminou = true;
        }
        self.estabilizar(&mut eventos);
        eventos
    }

    pub fn pausar(&mut self, agora: f64) -> Vec<EventoMotor> {
        let mut eventos = self.avancar(agora);
        if !self.pausado && self.situacao != Situacao::Concluida {
            self.pausado = true;
            eventos.push(EventoMotor::Pausada);
        }
        eventos
    }

    pub fn continuar(&mut self, agora: f64) -> Vec<EventoMotor> {
        let mut eventos = self.avancar(agora);
        if self.pausado {
            self.pausado = false;
            if let Some(f) = self.fala_em_curso.as_mut() {
                f.decorrido = 0.0;
                f.terminou = false;
            }
            eventos.push(EventoMotor::Retomada);
            self.estabilizar(&mut eventos);
        }
        eventos
    }

    pub fn alternar_pausa(&mut self, agora: f64) -> Vec<EventoMotor> {
        if self.pausado {
            self.continuar(agora)
        } else {
            self.pausar(agora)
        }
    }

    /// Regra 7.
    pub fn voltar_etapa(&mut self, agora: f64) -> Vec<EventoMotor> {
        let eventos = self.avancar(agora);
        let etapa = match self.situacao {
            Situacao::Abertura => return eventos,
            Situacao::Concluida => self.aula().etapas.len() - 1,
            Situacao::Andando | Situacao::AguardandoResposta => {
                if self.posicao.passo == 0 && self.no_passo < LIMIAR_VOLTAR_S {
                    self.posicao.etapa.saturating_sub(1)
                } else {
                    self.posicao.etapa
                }
            }
        };
        self.saltar(Posicao { etapa, passo: 0 }, eventos)
    }

    /// Regra 8.
    pub fn avancar_etapa(&mut self, agora: f64) -> Vec<EventoMotor> {
        let eventos = self.avancar(agora);
        let etapa = match self.situacao {
            Situacao::Concluida => return eventos,
            Situacao::Abertura => 0,
            Situacao::Andando | Situacao::AguardandoResposta => self.posicao.etapa + 1,
        };
        self.saltar(Posicao { etapa, passo: 0 }, eventos)
    }

    /// Regra 5: só faz algo em `AguardandoResposta`.
    pub fn seguir(&mut self, agora: f64) -> Vec<EventoMotor> {
        let mut eventos = self.avancar(agora);
        if self.situacao == Situacao::AguardandoResposta {
            let proxima = self.posicao.seguinte(self.aula());
            self.entrar(proxima, &mut eventos);
            self.estabilizar(&mut eventos);
        }
        eventos
    }

    pub fn mais_rapido(&mut self, agora: f64) -> Vec<EventoMotor> {
        let eventos = self.avancar(agora);
        self.velocidade = self.velocidade.mais_rapida();
        eventos
    }

    pub fn mais_lento(&mut self, agora: f64) -> Vec<EventoMotor> {
        let eventos = self.avancar(agora);
        self.velocidade = self.velocidade.mais_lenta();
        eventos
    }

    pub fn proxima_velocidade(&mut self, agora: f64) -> Vec<EventoMotor> {
        let eventos = self.avancar(agora);
        self.velocidade = self.velocidade.proxima();
        eventos
    }

    /// O quadro neste instante (regra 10): sempre `quadro_em` da posição atual.
    pub fn quadro(&self) -> QuadroVisivel<'_> {
        quadro_em(self.aula(), self.posicao, self.progresso())
    }

    /// Onde cada coisa do plano do quadro fica dentro de `area` (não depende do que já foi escrito).
    pub fn layout_quadro(&self, area: &Retangulo) -> LayoutQuadro {
        layout_quadro(area, &self.aula().quadro)
    }

    /// A lousa mostra o quadro da aula (falso só na `Abertura`, quando ela mostra a saudação da sessão).
    pub fn mostra_quadro(&self) -> bool {
        self.situacao != Situacao::Abertura
    }

    /// A legenda da fala do professor (regra 11).
    pub fn legenda(&self) -> Option<String> {
        match self.situacao {
            Situacao::Abertura => None,
            Situacao::Concluida => Some(FIM_DA_AULA.to_string()),
            Situacao::Andando | Situacao::AguardandoResposta => {
                match self.posicao.passo(self.aula())? {
                    Passo::Fala(texto) => Some(texto.clone()),
                    Passo::Pergunta(p) => Some(format!("{PREFIXO_PERGUNTA}{}", p.enunciado)),
                    Passo::Escrever(_) | Passo::Pausa(_) | Passo::Apagar(_) => {
                        let etapa = &self.aula().etapas[self.posicao.etapa];
                        etapa.passos[..self.posicao.passo]
                            .iter()
                            .rev()
                            .find_map(|p| match p {
                                Passo::Fala(texto) => Some(texto.clone()),
                                _ => None,
                            })
                    }
                }
            }
        }
    }

    /// A linha de estado: "Etapa 2 de 6: Problema-âncora", com os sufixos de pergunta e de pausa.
    pub fn estado(&self) -> String {
        let mut texto = match self.situacao {
            Situacao::Abertura => ESTADO_ABERTURA.to_string(),
            Situacao::Concluida => return ESTADO_CONCLUIDA.to_string(),
            Situacao::Andando | Situacao::AguardandoResposta => format!(
                "Etapa {} de {}: {}",
                self.posicao.etapa + 1,
                self.aula().etapas.len(),
                self.etapa().nome()
            ),
        };
        if self.situacao == Situacao::AguardandoResposta {
            texto.push_str(SUFIXO_AGUARDANDO);
        }
        if self.pausado {
            texto.push_str(SUFIXO_PAUSADA);
        }
        texto
    }

    /// Segundos de aula até algo mudar na tela (fim do passo ou próximo caractere de um `escrever`); `None` se o
    /// tempo não corre (pausado, aguardando resposta ou concluída).
    pub(crate) fn segundos_ate_mudanca(&self) -> Option<f64> {
        if self.pausado {
            return None;
        }
        match self.situacao {
            Situacao::Abertura => Some(ABERTURA_S - self.no_passo),
            Situacao::Andando => {
                let duracao = self.duracao_atual()?;
                let falta = duracao - self.no_passo;
                if let Some(f) = self.fala_em_curso
                    && falta <= 0.0
                {
                    // Parado no portão: a próxima mudança é o fim da fala (regra 15).
                    return Some(f.restante());
                }
                let Some(Passo::Escrever(id)) = self.posicao.passo(self.aula()) else {
                    return Some(falta);
                };
                let total = quadro::caracteres_da_entrada(self.aula(), id) as f64;
                if total == 0.0 {
                    return Some(falta);
                }
                let visiveis = (total * self.no_passo / duracao).ceil();
                let proximo = visiveis * duracao / total - self.no_passo;
                let passo_de_caractere = duracao / total;
                Some(falta.min(if proximo > 0.0 {
                    proximo
                } else {
                    passo_de_caractere
                }))
            }
            Situacao::AguardandoResposta | Situacao::Concluida => None,
        }
    }

    /// Segundos de relógio entre o último `avancar` e `agora` (sem mexer no estado).
    pub(crate) fn decorrido_ate(&self, agora: f64) -> f64 {
        (self.relogio.ver(agora) - self.relogio.ultimo()).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::{minima, minima_aula};

    fn aula() -> Arc<AulaValida> {
        minima()
    }

    #[test]
    fn duracoes_dos_passos() {
        let a = aula();
        let aula = a.aula();
        let fala = |t: &str| Passo::Fala(t.to_string());
        assert_eq!(
            duracao(&fala("um dois três quatro cinco seis sete"), aula),
            Some(3.5)
        );
        assert_eq!(duracao(&fala("Olá"), aula), Some(2.0));
        // "Soma 20, diferença 4" tem 20 caracteres.
        assert_eq!(
            duracao(&Passo::Escrever("q-ancora-1".into()), aula),
            Some(2.5)
        );
        assert_eq!(
            duracao(&Passo::Escrever("inexistente".into()), aula),
            Some(1.0)
        );
        assert_eq!(duracao(&Passo::Pausa(20), aula), Some(20.0));
        assert_eq!(
            duracao(&Passo::Apagar("q-ancora-1".into()), aula),
            Some(1.0)
        );
        let pergunta = aula.perguntas().next().expect("há pergunta").2.clone();
        assert_eq!(duracao(&Passo::Pergunta(pergunta), aula), None);
    }

    #[test]
    fn escrever_curto_dura_o_minimo() {
        let mut aula: Aula = minima_aula();
        aula.quadro.regioes[0].entradas[0].texto = "abcd".into();
        assert_eq!(
            duracao(&Passo::Escrever("q-ancora-1".into()), &aula),
            Some(1.0)
        );
    }

    #[test]
    fn velocidades_e_rotulos() {
        let fatores: Vec<f64> = Velocidade::TODAS.iter().map(|v| v.fator()).collect();
        assert_eq!(fatores, [0.5, 1.0, 1.5, 2.0]);
        let rotulos: Vec<&str> = Velocidade::TODAS.iter().map(|v| v.rotulo()).collect();
        assert_eq!(rotulos, ["0,5×", "1×", "1,5×", "2×"]);
        assert_eq!(Velocidade::Metade.mais_lenta(), Velocidade::Metade);
        assert_eq!(Velocidade::Dobro.mais_rapida(), Velocidade::Dobro);
        assert_eq!(Velocidade::Normal.mais_rapida(), Velocidade::UmEMeio);
        assert_eq!(Velocidade::Normal.mais_lenta(), Velocidade::Metade);
        let mut v = Velocidade::Normal;
        let ciclo: Vec<Velocidade> = (0..5)
            .map(|_| {
                v = v.proxima();
                v
            })
            .collect();
        assert_eq!(
            ciclo,
            [
                Velocidade::UmEMeio,
                Velocidade::Dobro,
                Velocidade::Metade,
                Velocidade::Normal,
                Velocidade::UmEMeio
            ]
        );
    }

    #[test]
    fn posicao_seguinte_chega_ao_fim() {
        let a = aula();
        let aula = a.aula();
        let mut p = Posicao { etapa: 0, passo: 0 };
        let mut n = 1;
        while p.seguinte(aula) != Posicao::fim(aula) {
            p = p.seguinte(aula);
            n += 1;
        }
        assert_eq!(n, aula.passos().count());
        assert_eq!(Posicao::fim(aula).seguinte(aula), Posicao::fim(aula));
        assert!(Posicao::fim(aula).passo(aula).is_none());
    }

    #[test]
    fn legenda_sem_fala_anterior_na_etapa_fica_vazia() {
        let mut aula = minima_aula();
        // A exploração passa a começar na pausa: não há fala antes dela na etapa, só a da etapa anterior.
        aula.etapas[2].passos.remove(0);
        let validada = Arc::new(AulaValida::nova(aula).expect("ainda é válida"));
        let mut m = Motor::novo(validada, 0.0);
        m.avancar_etapa(0.0);
        m.avancar_etapa(0.0);
        m.avancar_etapa(0.0);
        assert_eq!(m.posicao(), Posicao { etapa: 2, passo: 0 });
        assert_eq!(m.legenda(), None);
    }

    /// Motor da fixture mínima com a espera de fala ligada em 0 (a fala (0,0) tem 7 palavras: estimativa 3,5, piso
    /// 1,75, limite 9).
    fn com_espera() -> Motor {
        let mut m = Motor::novo(aula(), 0.0);
        assert_eq!(m.definir_espera_de_fala(true, 0.0), []);
        m
    }

    fn pos(etapa: usize, passo: usize) -> Posicao {
        Posicao { etapa, passo }
    }

    #[test]
    fn espera_segura_a_fala_ate_o_fim() {
        let mut m = com_espera();
        assert_eq!(m.avancar(3.0), [EventoMotor::Passo(pos(0, 0))]);
        assert_eq!(m.fala_em_curso(), Some(pos(0, 0)));
        assert_eq!(m.avancar(11.5), []);
        assert_eq!(m.posicao(), pos(0, 0));
        assert_eq!(m.segundos_ate_mudanca(), Some(0.5));
        assert_eq!(m.fala_terminou(11.5), [EventoMotor::Passo(pos(0, 1))]);
        assert_eq!(m.situacao(), Situacao::AguardandoResposta);
        assert_eq!(m.fala_em_curso(), None);
    }

    #[test]
    fn espera_limite_destrava_a_fala() {
        let mut m = com_espera();
        m.avancar(3.0);
        assert_eq!(m.avancar(12.0), [EventoMotor::Passo(pos(0, 1))]);
    }

    #[test]
    fn espera_piso_segura_fim_precoce() {
        let mut m = com_espera();
        m.avancar(3.0);
        assert_eq!(m.fala_terminou(4.0), []);
        assert_eq!(m.posicao(), pos(0, 0));
        assert_eq!(m.avancar(4.75), [EventoMotor::Passo(pos(0, 1))]);
    }

    #[test]
    fn espera_deixa_o_quadro_correr_durante_a_fala() {
        let mut m = com_espera();
        m.avancar_etapa(0.0);
        assert_eq!(
            m.avancar_etapa(0.0),
            [
                EventoMotor::Salto,
                EventoMotor::Passo(pos(1, 0)),
                EventoMotor::Passo(pos(1, 1))
            ]
        );
        assert_eq!(m.avancar(2.5), []);
        assert_eq!(m.posicao(), pos(1, 1));
        assert_eq!(m.progresso(), 1.0);
        let quadro = m.quadro();
        let ancora = quadro
            .regioes
            .iter()
            .flat_map(|r| r.entradas.iter())
            .find(|e| e.texto == "Soma 20, diferença 4")
            .expect("a âncora está no quadro");
        assert!(ancora.completa);
        assert_eq!(m.avancar(4.0), []);
        assert_eq!(m.posicao(), pos(1, 1));
        assert_eq!(m.fala_terminou(4.0), [EventoMotor::Passo(pos(1, 2))]);
        assert_eq!(m.situacao(), Situacao::AguardandoResposta);
    }

    #[test]
    fn espera_pausa_conserva_e_salto_zera() {
        let mut m = com_espera();
        m.avancar(3.0);
        assert_eq!(m.pausar(5.0), [EventoMotor::Pausada]);
        assert_eq!(m.fala_em_curso(), Some(pos(0, 0)));
        assert_eq!(m.avancar(100.0), []);
        assert_eq!(m.continuar(100.0), [EventoMotor::Retomada]);
        assert_eq!(m.avancar(108.5), []);
        assert_eq!(m.avancar(109.0), [EventoMotor::Passo(pos(0, 1))]);
        assert_eq!(
            m.avancar_etapa(109.0),
            [
                EventoMotor::Salto,
                EventoMotor::Passo(pos(1, 0)),
                EventoMotor::Passo(pos(1, 1))
            ]
        );
        assert_eq!(m.fala_em_curso(), Some(pos(1, 0)));
    }

    #[test]
    fn espera_desligada_volta_ao_tempo() {
        let mut m = com_espera();
        m.avancar(3.0);
        m.avancar(8.0);
        assert_eq!(
            m.definir_espera_de_fala(false, 8.0),
            [EventoMotor::Passo(pos(0, 1))]
        );
        assert_eq!(m.fala_em_curso(), None);
        // Ligada no meio de uma fala já em andamento: a fala abre do zero.
        let mut m = Motor::novo(aula(), 0.0);
        m.avancar(3.0);
        assert_eq!(m.definir_espera_de_fala(true, 4.0), []);
        assert_eq!(m.fala_em_curso(), Some(pos(0, 0)));
        assert_eq!(m.avancar(13.0), [EventoMotor::Passo(pos(0, 1))]);
    }

    /// Comandos e tempo sorteados: o motor nunca sai do percurso e o quadro é sempre o da posição.
    #[test]
    fn invariantes_com_comandos_aleatorios() {
        use crate::teste_aux::Lcg;
        for semente in 1..=20 {
            let mut rng = Lcg(semente);
            let mut m = Motor::novo(aula(), 10.0);
            let mut t = 10.0;
            let fim = Posicao::fim(m.aula());
            for _ in 0..400 {
                t += rng.proximo(40) as f64 * 0.25;
                let antes = m.clone();
                let eventos = match rng.proximo(11) {
                    0 => m.pausar(t),
                    1 => m.continuar(t),
                    2 => m.voltar_etapa(t),
                    3 => m.avancar_etapa(t),
                    4 => m.seguir(t),
                    5 => m.mais_rapido(t),
                    6 => m.mais_lento(t),
                    7 => m.proxima_velocidade(t),
                    9 => m.fala_terminou(t),
                    10 => m.definir_espera_de_fala(rng.proximo(2) == 1, t),
                    _ => m.avancar(t),
                };
                assert!(m.posicao() <= fim, "semente {semente}");
                assert_eq!((m.situacao() == Situacao::Concluida), m.posicao() == fim);
                assert!(m.progresso().is_finite());
                assert!((0.0..=1.0).contains(&m.progresso()));
                if let Some(p) = m.fala_em_curso() {
                    assert!(m.espera_de_fala(), "semente {semente}");
                    assert_eq!(m.situacao(), Situacao::Andando, "semente {semente}");
                    assert_eq!(p.etapa, m.posicao().etapa);
                    assert!(p.passo <= m.posicao().passo);
                    let passos = &m.aula().etapas[p.etapa].passos;
                    assert!(matches!(passos[p.passo], Passo::Fala(_)));
                    assert!(
                        passos[p.passo + 1..=m.posicao().passo]
                            .iter()
                            .all(|x| matches!(x, Passo::Escrever(_) | Passo::Apagar(_)))
                    );
                }
                assert_eq!(m.quadro(), quadro_em(m.aula(), m.posicao(), m.progresso()));
                assert_eq!(
                    m.situacao() == Situacao::AguardandoResposta,
                    matches!(m.posicao().passo(m.aula()), Some(Passo::Pergunta(_)))
                );
                // Pausado, o motor não se move sozinho (comandos de salto e `seguir` ainda movem).
                if antes.pausado() && m.pausado() && eventos.is_empty() {
                    assert_eq!(antes.posicao(), m.posicao());
                }
                // O último `Passo` emitido é sempre a posição em que o motor termina.
                if let Some(EventoMotor::Passo(pos)) = eventos
                    .iter()
                    .rfind(|e| matches!(e, EventoMotor::Passo(_) | EventoMotor::Concluida))
                {
                    assert_eq!(*pos, m.posicao());
                }
                // Reexecutar o mesmo tempo não muda nada (relógio nunca recua).
                let congelado = m.clone();
                assert_eq!(m.avancar(t), []);
                assert_eq!(m, congelado);
            }
        }
    }
}
