//! A **vitrine**: um roteiro por tela do app, que leva a sala ao estado em que a tela aparece (pergunta aberta, folha da
//! prova, resumo...), para fotografá-la. O navegador abre `?vitrine=<id>` (`OlimpicApp::novo`) e o relógio fica parado
//! no instante do roteiro, de modo que a captura é determinística. A lista das telas mora em `vitrine.txt`, uma só, que
//! o `scripts/smoke-web.sh --capturas` também lê.
//!
//! Os roteiros fazem as mesmas chamadas ao [`EstadoCena`] que as telas fazem (as ações do aluno), nos instantes em que um
//! aluno as faria; nenhum texto ou regra do domínio é escrito aqui (as âncoras são rótulos do core). A vitrine nunca lê
//! nem grava o armazenamento do usuário. O módulo é `#[doc(hidden)]`: é ferramenta, não API.

use std::collections::BTreeMap;

use olimpic_core::alunos::ID_ANA;
use olimpic_core::aula::{Letra, Passo, Pergunta, Resposta, UsoPergunta};
use olimpic_core::avaliacao::{resposta_certa_de, rotulo_da_alternativa};
use olimpic_core::banco::{Gabarito, Questao, TipoQuestao};
use olimpic_core::cadastro::{Cadastro, ROTULO_CANCELAR};
use olimpic_core::caderno::{CadernoErros, ID_DO_BANCO, NovoErro, Origem, TITULO_REVISAO};
use olimpic_core::catalogo;
use olimpic_core::data::Data;
use olimpic_core::discursiva::Marca;
use olimpic_core::discursiva::visao::{ROTULO_CUMPRI, ROTULO_RESPOSTA_FINAL};
use olimpic_core::historico::{HistoricoDeProvas, TITULO_HISTORICO};
use olimpic_core::identidade;
use olimpic_core::motor::atendimento::{TITULO_AINDA_NAO, TITULO_CORRETO};
use olimpic_core::motor::{
    Comando, EntradaAluno, ROTULO_FECHAR_CADERNO, Situacao as SituacaoMotor, TITULO_RESUMO,
};
use olimpic_core::prontidao::TITULO_PRONTIDAO;
use olimpic_core::prova::visao::{
    ROTULO_COMECAR, ROTULO_COMECAR_TREINO, ROTULO_LIMPAR, ROTULO_PROVAS, ROTULO_VOLTAR_A_PROVA,
    TITULO_POR_TOPICO, TITULO_QUESTOES, TITULO_TREINOS,
};
use olimpic_core::rascunho::{Gesto, Ponto, ROTULO_FOLHA};
use olimpic_core::sala::{IdCarteira, ROTULO_FAIXA_AULA, ROTULO_PAINEL};
use olimpic_core::sessao::{ConteudoLousa, DURACAO_CONTAGEM};
use olimpic_core::trilha::tela::{Aba, ROTULO_FOLHA_DE_ESTUDO};
use olimpic_core::trilha::{AulaConcluida, COMO_COMECAR, ProgressoDaTrilha};
use olimpic_core::turma::TITULO_TURMA;

use crate::interacao::{AcaoEstudo, AcaoProva, EstadoCena};

/// A lista das telas, uma por linha (as com `#` são comentário): a mesma que o `scripts/smoke-web.sh` lê.
const LISTA: &str = include_str!("../vitrine.txt");

/// O instante (segundos) em que a sala começa a ser montada.
const INICIO: f64 = 100.0;
/// De quanto em quanto tempo o roteiro anda enquanto procura uma pergunta (a sala toda anda junto).
const PASSO: f64 = 20.0;
/// Quantos passos o roteiro tenta antes de desistir (um roteiro que não chega é bug do roteiro).
const PASSOS_MAX: usize = 2000;
/// Uma resposta que nenhuma pergunta numérica aceita.
const RESPOSTA_ERRADA: &str = "9999999";

/// O dia de hoje da vitrine (o app não lê o relógio no modo vitrine, para a captura não mudar de um dia para o outro).
pub fn data_da_vitrine() -> Data {
    Data::civil(2026, 12, 5).expect("data válida")
}

/// As telas da vitrine, na ordem de `vitrine.txt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelaDaVitrine {
    SalaInicio,
    SalaContagem,
    AulaQuadro,
    AulaAlternativas,
    AulaNumericaErro,
    AulaAcerto,
    AulaRascunho,
    AulaCaderno,
    AulaResumo,
    ProvaEscolha,
    ProvaCapa,
    ProvaFolha,
    ProvaConfirmacao,
    ProvaResultado,
    DiscursivaFolha,
    DiscursivaCorrecao,
    TreinoCapa,
    Historico,
    EstudoTrilha,
    EstudoRevisao,
    EstudoProntidao,
    EstudoTurma,
    TurmaRemover,
}

impl TelaDaVitrine {
    /// Todas as telas, na ordem de `vitrine.txt`.
    pub const TODAS: [TelaDaVitrine; 23] = [
        TelaDaVitrine::SalaInicio,
        TelaDaVitrine::SalaContagem,
        TelaDaVitrine::AulaQuadro,
        TelaDaVitrine::AulaAlternativas,
        TelaDaVitrine::AulaNumericaErro,
        TelaDaVitrine::AulaAcerto,
        TelaDaVitrine::AulaRascunho,
        TelaDaVitrine::AulaCaderno,
        TelaDaVitrine::AulaResumo,
        TelaDaVitrine::ProvaEscolha,
        TelaDaVitrine::ProvaCapa,
        TelaDaVitrine::ProvaFolha,
        TelaDaVitrine::ProvaConfirmacao,
        TelaDaVitrine::ProvaResultado,
        TelaDaVitrine::DiscursivaFolha,
        TelaDaVitrine::DiscursivaCorrecao,
        TelaDaVitrine::TreinoCapa,
        TelaDaVitrine::Historico,
        TelaDaVitrine::EstudoTrilha,
        TelaDaVitrine::EstudoRevisao,
        TelaDaVitrine::EstudoProntidao,
        TelaDaVitrine::EstudoTurma,
        TelaDaVitrine::TurmaRemover,
    ];

    /// O id da tela (o do `vitrine.txt` e o do `?vitrine=`).
    pub fn id(self) -> &'static str {
        match self {
            TelaDaVitrine::SalaInicio => "sala-inicio",
            TelaDaVitrine::SalaContagem => "sala-contagem",
            TelaDaVitrine::AulaQuadro => "aula-quadro",
            TelaDaVitrine::AulaAlternativas => "aula-alternativas",
            TelaDaVitrine::AulaNumericaErro => "aula-numerica-erro",
            TelaDaVitrine::AulaAcerto => "aula-acerto",
            TelaDaVitrine::AulaRascunho => "aula-rascunho",
            TelaDaVitrine::AulaCaderno => "aula-caderno",
            TelaDaVitrine::AulaResumo => "aula-resumo",
            TelaDaVitrine::ProvaEscolha => "prova-escolha",
            TelaDaVitrine::ProvaCapa => "prova-capa",
            TelaDaVitrine::ProvaFolha => "prova-folha",
            TelaDaVitrine::ProvaConfirmacao => "prova-confirmacao",
            TelaDaVitrine::ProvaResultado => "prova-resultado",
            TelaDaVitrine::DiscursivaFolha => "discursiva-folha",
            TelaDaVitrine::DiscursivaCorrecao => "discursiva-correcao",
            TelaDaVitrine::TreinoCapa => "treino-capa",
            TelaDaVitrine::Historico => "historico",
            TelaDaVitrine::EstudoTrilha => "estudo-trilha",
            TelaDaVitrine::EstudoRevisao => "estudo-revisao",
            TelaDaVitrine::EstudoProntidao => "estudo-prontidao",
            TelaDaVitrine::EstudoTurma => "estudo-turma",
            TelaDaVitrine::TurmaRemover => "turma-remover",
        }
    }

    /// A tela de id `id`, se existe.
    pub fn de_id(id: &str) -> Option<TelaDaVitrine> {
        Self::TODAS.into_iter().find(|t| t.id() == id)
    }

    /// Os ids de `vitrine.txt`, na ordem do arquivo (sem comentário nem linha em branco).
    pub fn todas_do_arquivo() -> Vec<&'static str> {
        LISTA
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect()
    }
}

/// A tela pedida pela consulta da URL (`?vitrine=<id>`). Um id que não é de nenhuma tela é ignorado, com um aviso no
/// registro.
pub fn tela_da_consulta(consulta: &BTreeMap<String, Vec<String>>) -> Option<TelaDaVitrine> {
    let id = consulta.get("vitrine")?.first()?;
    let tela = TelaDaVitrine::de_id(id);
    match tela {
        // O `scripts/smoke-web.sh` procura esta linha no console: sem ela o modo vitrine foi ignorado.
        Some(t) => log::info!("vitrine: {}", t.id()),
        None => log::warn!("vitrine desconhecida: `{id}`; abrindo o app normal"),
    }
    tela
}

/// O que identifica uma tela: textos do core que ela desenha (`presentes`) e, quando outra tela a contém por baixo (a
/// folha da prova sob a confirmação, o quadro sob o painel), textos que ela **não** desenha (`ausentes`). O teste confere
/// que nenhuma outra tela satisfaz as duas listas.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ancoras {
    pub presentes: Vec<String>,
    pub ausentes: Vec<String>,
}

impl Ancoras {
    fn com(presentes: &[&str]) -> Self {
        Self {
            presentes: presentes.iter().map(|s| (*s).to_owned()).collect(),
            ausentes: Vec::new(),
        }
    }

    fn sem(mut self, ausentes: &[&str]) -> Self {
        self.ausentes = ausentes.iter().map(|s| (*s).to_owned()).collect();
        self
    }

    /// A tela que `desenha` (diz se um texto aparece) é a das âncoras.
    pub fn reconhece(&self, desenha: impl Fn(&str) -> bool) -> bool {
        self.presentes.iter().all(|t| desenha(t)) && !self.ausentes.iter().any(|t| desenha(t))
    }
}

/// As âncoras da `tela`. `estado` e `agora` são os do roteiro (`montar`): algumas âncoras são texto que o estado
/// produz.
pub fn ancoras(tela: TelaDaVitrine, estado: &EstadoCena, agora: f64) -> Ancoras {
    let so = |texto: String| Ancoras {
        presentes: vec![texto],
        ausentes: Vec::new(),
    };
    match tela {
        TelaDaVitrine::SalaInicio => Ancoras::com(&[ROTULO_PROVAS, identidade::SUBTITULO]),
        TelaDaVitrine::SalaContagem => {
            match estado.sessao().conteudo_lousa(agora, estado.ocupacao()) {
                ConteudoLousa::Contagem { chamada, .. } => so(chamada),
                outro => panic!("a lousa de sala-contagem não conta: {outro:?}"),
            }
        }
        TelaDaVitrine::AulaQuadro => Ancoras {
            presentes: vec![ROTULO_FAIXA_AULA.to_owned(), linha_de_estado(estado)],
            ausentes: Vec::new(),
        }
        .sem(&[ROTULO_PAINEL]),
        TelaDaVitrine::AulaAlternativas => {
            let Some(Resposta::MultiplaEscolha(m)) = pergunta_ativa(estado).map(|p| &p.resposta)
            else {
                panic!("a pergunta aberta não é de múltipla escolha");
            };
            Ancoras {
                presentes: vec![ROTULO_PAINEL.to_owned(), rotulo_da_alternativa(m, Letra::A)],
                ausentes: Vec::new(),
            }
        }
        TelaDaVitrine::AulaNumericaErro => Ancoras::com(&[TITULO_AINDA_NAO]),
        TelaDaVitrine::AulaAcerto => Ancoras::com(&[TITULO_CORRETO]),
        TelaDaVitrine::AulaRascunho => Ancoras::com(&[ROTULO_FOLHA]),
        TelaDaVitrine::AulaCaderno => Ancoras::com(&[ROTULO_FECHAR_CADERNO]),
        TelaDaVitrine::AulaResumo => Ancoras::com(&[TITULO_RESUMO]),
        TelaDaVitrine::ProvaEscolha => Ancoras::com(&[TITULO_TREINOS]),
        TelaDaVitrine::ProvaCapa => Ancoras::com(&[ROTULO_COMECAR]),
        TelaDaVitrine::ProvaFolha => Ancoras::com(&[ROTULO_LIMPAR]).sem(&[ROTULO_VOLTAR_A_PROVA]),
        TelaDaVitrine::ProvaConfirmacao => Ancoras::com(&[ROTULO_VOLTAR_A_PROVA]),
        TelaDaVitrine::ProvaResultado => Ancoras::com(&[TITULO_POR_TOPICO, TITULO_QUESTOES]),
        TelaDaVitrine::DiscursivaFolha => Ancoras::com(&[ROTULO_RESPOSTA_FINAL]),
        TelaDaVitrine::DiscursivaCorrecao => Ancoras::com(&[ROTULO_CUMPRI]),
        TelaDaVitrine::TreinoCapa => Ancoras::com(&[ROTULO_COMECAR_TREINO]),
        TelaDaVitrine::Historico => Ancoras::com(&[TITULO_HISTORICO, TITULO_POR_TOPICO]),
        // O convite também está na lousa da sala ociosa: a folha de estudo distingue as duas telas.
        TelaDaVitrine::EstudoTrilha => Ancoras::com(&[ROTULO_FOLHA_DE_ESTUDO, COMO_COMECAR]),
        TelaDaVitrine::EstudoRevisao => Ancoras::com(&[TITULO_REVISAO]),
        TelaDaVitrine::EstudoProntidao => Ancoras::com(&[TITULO_PRONTIDAO]),
        TelaDaVitrine::EstudoTurma => Ancoras::com(&[TITULO_TURMA]).sem(&[ROTULO_CANCELAR]),
        TelaDaVitrine::TurmaRemover => Ancoras::com(&[ROTULO_CANCELAR]),
    }
}

/// A linha de estado da aula ("Etapa 4 de 6: ..."), que a faixa da aula escreve.
fn linha_de_estado(estado: &EstadoCena) -> String {
    estado
        .regencia()
        .motor()
        .expect("a aula está em andamento")
        .estado()
}

/// Desliga as animações da egui no modo vitrine: com o relógio parado, um fade-in (o do Modal da confirmação) ficaria
/// congelado no meio e a captura sairia quase transparente.
pub fn sem_animacao(ctx: &eframe::egui::Context) {
    ctx.all_styles_mut(|estilo| estilo.animation_time = 0.0);
}

/// O estado pronto da `tela` e o instante (segundos) em que o relógio fica parado.
pub fn montar(tela: TelaDaVitrine) -> (EstadoCena, f64) {
    let roteiro = roteiro(tela);
    (roteiro.estado, roteiro.agora)
}

/// O estado da sala e o relógio do roteiro, que só anda para a frente.
struct Roteiro {
    estado: EstadoCena,
    agora: f64,
}

impl Roteiro {
    /// A sala como o app a abre (cadastro padrão, trilha ligada, voz desligada), com os guardados dados, no dia da vitrine.
    fn novo(
        caderno: CadernoErros,
        historico: HistoricoDeProvas,
        progresso: ProgressoDaTrilha,
    ) -> Self {
        let mut estado = EstadoCena::com_guardados(caderno, historico)
            .com_cadastro(Cadastro::default())
            .com_trilha(progresso);
        estado.definir_hoje(data_da_vitrine());
        if estado.regencia().voz_ligada() {
            estado.comandar(Comando::AlternarVoz);
        }
        let mut roteiro = Self {
            estado,
            agora: INICIO,
        };
        roteiro.passar(0.0);
        roteiro
    }

    /// A sala sem nada guardado.
    fn vazia() -> Self {
        Self::novo(
            CadernoErros::default(),
            HistoricoDeProvas::default(),
            ProgressoDaTrilha::default(),
        )
    }

    /// A sala de Ana, sentada, com a aula em andamento (a saudação já passou).
    fn da_aula() -> Self {
        let mut roteiro = Self::vazia();
        roteiro.comecar_a_aula(3.0);
        roteiro
    }

    /// Ana senta na carteira 1; a contagem corre e a aula começa. Depois, o relógio anda mais `depois` segundos.
    fn comecar_a_aula(&mut self, depois: f64) {
        self.estado.sentar_na_vitrine(ID_ANA, IdCarteira(1));
        self.passar(DURACAO_CONTAGEM + depois);
    }

    /// O relógio anda `segundos` e a sala anda junto (a sessão, a aula e a prova).
    fn passar(&mut self, segundos: f64) {
        self.agora += segundos;
        self.estado.avancar(self.agora);
    }

    /// Anda de `PASSO` em `PASSO`, pulando as perguntas que encontra, até `parou` ser verdade (conferido a cada passo,
    /// antes de pular). Roteiro que não chega é bug: pânico, e o teste da vitrine o pega.
    fn andar_ate(&mut self, parou: impl Fn(&EstadoCena) -> bool) {
        for _ in 0..PASSOS_MAX {
            self.passar(PASSO);
            if parou(&self.estado) {
                return;
            }
            if pergunta_ativa(&self.estado).is_some() {
                self.estado.comandar(Comando::PularPergunta);
            }
        }
        panic!("o roteiro da vitrine não chegou à tela");
    }

    /// Anda até uma pergunta numérica com mais de uma tentativa (as de saída valem uma só).
    fn ate_a_numerica(&mut self) {
        self.andar_ate(|e| pergunta_ativa(e).is_some_and(numerica_com_tentativas));
    }

    /// A pergunta numérica aberta, respondida com `texto`.
    fn responder(&mut self, texto: String) {
        self.estado.responder(EntradaAluno::Texto(texto));
        self.passar(0.5);
    }

    /// A resposta certa da pergunta numérica aberta, como o aluno a digita (só o valor).
    fn resposta_certa(&self) -> String {
        match pergunta_ativa(&self.estado).map(|p| &p.resposta) {
            Some(Resposta::Numerica(n)) => n.valor.to_string(),
            _ => panic!("a pergunta aberta não é numérica"),
        }
    }

    fn prova(&mut self, acao: AcaoProva) {
        self.estado.acao_de_prova(acao);
        self.passar(0.0);
    }

    fn estudo(&mut self, acao: AcaoEstudo) {
        self.estado.acao_de_estudo(acao);
        self.passar(0.0);
    }

    /// Abre a sala de prova e a capa do 1º simulado objetivo (ou do discursivo).
    fn capa_do_simulado(&mut self, discursivo: bool) {
        self.estado.abrir_provas();
        let i = self
            .estado
            .sala_de_prova()
            .and_then(|sala| {
                sala.simulados().iter().position(|l| {
                    l.lista().simulado.is_some_and(|e| {
                        (e.formato().tipo == TipoQuestao::Discursiva) == discursivo
                    })
                })
            })
            .expect("o banco tem um simulado desse tipo");
        self.prova(AcaoProva::Escolher(i));
    }

    /// A folha do simulado objetivo, com 25 minutos de prova: duas respostas e a terceira marcada para revisar.
    fn folha_objetiva(&mut self) {
        self.capa_do_simulado(false);
        self.passar(5.0);
        self.prova(AcaoProva::Comecar);
        self.passar(25.0 * 60.0);
        self.prova(AcaoProva::Responder(Letra::A));
        self.prova(AcaoProva::Proxima);
        self.prova(AcaoProva::Responder(Letra::C));
        self.prova(AcaoProva::Proxima);
        self.prova(AcaoProva::Marcar);
    }

    /// A prova objetiva entregue: o resultado (e o histórico de Ana ganha o registro dela).
    fn resultado_da_objetiva(&mut self) {
        self.folha_objetiva();
        self.prova(AcaoProva::PedirEntrega);
        self.prova(AcaoProva::Confirmar);
    }

    /// A folha do simulado discursivo, com uma hora de prova e o 1º item respondido.
    fn folha_discursiva(&mut self) {
        self.capa_do_simulado(true);
        self.passar(5.0);
        self.prova(AcaoProva::Comecar);
        self.passar(60.0 * 60.0);
        self.prova(AcaoProva::Digitar {
            item: 0,
            texto: "12".to_owned(),
        });
    }

    /// A tela de estudo na aba `aba`, vinda da sala (a prova, se havia, já foi fechada).
    fn estudo_na_aba(&mut self, aba: Aba) {
        self.estado.fechar_provas();
        self.estado.abrir_estudo();
        if aba != Aba::Trilha {
            self.estudo(AcaoEstudo::AbrirAba(aba));
        }
    }
}

/// A pergunta em que a aula está parada, esperando a resposta (as telas e os testes a leem por aqui).
pub fn pergunta_ativa(estado: &EstadoCena) -> Option<&Pergunta> {
    let motor = estado.regencia().motor()?;
    if motor.situacao() != SituacaoMotor::AguardandoResposta {
        return None;
    }
    match motor.posicao().passo(motor.aula()) {
        Some(Passo::Pergunta(p)) => Some(p),
        _ => None,
    }
}

fn numerica_com_tentativas(p: &Pergunta) -> bool {
    matches!(p.resposta, Resposta::Numerica(_)) && p.uso != UsoPergunta::Saida
}

fn multipla_escolha(p: &Pergunta) -> bool {
    matches!(p.resposta, Resposta::MultiplaEscolha(_))
}

/// O progresso de Ana com as primeiras aulas do curso dominadas (a trilha mostra aulas dominadas, liberadas e
/// bloqueadas).
fn progresso_de_ana() -> ProgressoDaTrilha {
    let mut progresso = ProgressoDaTrilha::default();
    let mapa = catalogo::mapa_curricular();
    for (_, aula) in mapa.aulas_em_ordem().into_iter().take(3) {
        progresso.registrar(
            &AulaConcluida {
                aluno: "Ana".into(),
                aluno_id: Some(ID_ANA),
                aula_id: aula.into(),
                acertos: 3,
                total: 3,
                dominio: olimpic_core::motor::Dominio::Alcancado,
                nova_tentativa: true,
            },
            data_da_vitrine(),
        );
    }
    progresso
}

/// O caderno de erros de Ana com três páginas que vencem hoje: a 1ª pergunta da aula em uso, a 1ª questão objetiva e a
/// 1ª discursiva do banco (registradas na véspera, com a revisão em +1 dia).
fn caderno_da_vitrine() -> CadernoErros {
    let vespera = Data::de_dias(i64::from(data_da_vitrine().dias()) - 1).expect("data válida");
    let aula = catalogo::aula_em_uso();
    let pergunta = aula
        .aula()
        .perguntas()
        .map(|(.., p)| p)
        .next()
        .expect("a aula em uso tem perguntas");
    let mut paginas = vec![NovoErro {
        aluno: "Ana".into(),
        aula_id: aula.aula().id.clone(),
        aula_titulo: aula.aula().titulo.clone(),
        aula_topico: aula.aula().topico.clone(),
        pergunta_id: pergunta.id.clone(),
        uso: Some(pergunta.uso),
        enunciado: pergunta.enunciado.clone(),
        resposta_dada: "em branco".into(),
        resposta_certa: resposta_certa_de(&pergunta.resposta),
        explicacao: pergunta.explicacao.clone(),
        origem: Origem::Aula,
        ..Default::default()
    }];
    let banco = catalogo::banco();
    for tipo in [TipoQuestao::Objetiva, TipoQuestao::Discursiva] {
        let achada = banco.iter().find_map(|l| {
            l.lista()
                .questoes
                .iter()
                .find(|q| q.tipo() == tipo)
                .map(|q| (l.lista().titulo.as_str(), q))
        });
        let (titulo, questao) = achada.expect("o banco tem questões dos dois tipos");
        paginas.push(pagina_do_banco(titulo, questao));
    }
    let mut caderno = CadernoErros::default();
    for pagina in paginas {
        caderno.registrar_erro(pagina, vespera);
    }
    caderno
}

/// A página do caderno de uma questão do banco.
fn pagina_do_banco(titulo: &str, q: &Questao) -> NovoErro {
    let certa = match &q.gabarito {
        Gabarito::Objetiva(m) => rotulo_da_alternativa(m, m.correta),
        Gabarito::Discursiva(_) => q.solucao.join(" "),
    };
    NovoErro {
        aluno: "Ana".into(),
        aula_id: ID_DO_BANCO.into(),
        aula_titulo: titulo.into(),
        aula_topico: q.topico.clone(),
        pergunta_id: q.id.clone(),
        enunciado: q.enunciado.clone(),
        resposta_dada: "em branco".into(),
        resposta_certa: certa,
        explicacao: q.solucao.join(" "),
        origem: Origem::Simulado,
        ideia: Some(q.ideia.clone()),
        ..Default::default()
    }
}

/// Um traço de caneta na folha de rascunho (pontos da folha, que tem ao menos 200 × 100).
fn traco_de_exemplo() -> Vec<Gesto> {
    let p = |x: f32, y: f32| Ponto { x, y };
    vec![
        Gesto::Pressionar(p(20.0, 70.0)),
        Gesto::Arrastar(p(50.0, 30.0)),
        Gesto::Arrastar(p(80.0, 70.0)),
        Gesto::Arrastar(p(110.0, 30.0)),
        Gesto::Arrastar(p(140.0, 70.0)),
        Gesto::Soltar,
    ]
}

/// O roteiro da `tela`, já com o relógio no instante em que ela é fotografada.
fn roteiro(tela: TelaDaVitrine) -> Roteiro {
    match tela {
        TelaDaVitrine::SalaInicio => Roteiro::vazia(),
        TelaDaVitrine::SalaContagem => {
            let mut r = Roteiro::vazia();
            r.estado.sentar_na_vitrine(ID_ANA, IdCarteira(1));
            r.passar(2.0);
            r
        }
        TelaDaVitrine::AulaQuadro => {
            let mut r = Roteiro::da_aula();
            for _ in 0..3 {
                r.estado.comandar(Comando::AvancarEtapa);
            }
            r.passar(1.0);
            r
        }
        TelaDaVitrine::AulaAlternativas => {
            let mut r = Roteiro::da_aula();
            r.andar_ate(|e| pergunta_ativa(e).is_some_and(multipla_escolha));
            r
        }
        TelaDaVitrine::AulaNumericaErro => {
            let mut r = Roteiro::da_aula();
            r.ate_a_numerica();
            r.responder(RESPOSTA_ERRADA.to_owned());
            r
        }
        TelaDaVitrine::AulaAcerto => {
            let mut r = Roteiro::da_aula();
            r.ate_a_numerica();
            r.responder(r.resposta_certa());
            r
        }
        TelaDaVitrine::AulaRascunho => {
            let mut r = Roteiro::da_aula();
            r.ate_a_numerica();
            r.estado.comandar(Comando::AlternarRascunho);
            for gesto in traco_de_exemplo() {
                r.estado.gesto_rascunho(gesto);
            }
            r.passar(0.5);
            r
        }
        TelaDaVitrine::AulaCaderno => {
            let mut r = Roteiro::novo(
                caderno_da_vitrine(),
                HistoricoDeProvas::default(),
                ProgressoDaTrilha::default(),
            );
            r.comecar_a_aula(3.0);
            r.estado.comandar(Comando::AlternarCaderno);
            r.passar(0.5);
            r
        }
        TelaDaVitrine::AulaResumo => {
            let mut r = Roteiro::da_aula();
            r.andar_ate(|e| {
                e.regencia().motor().map(|m| m.situacao()) == Some(SituacaoMotor::Concluida)
            });
            r.passar(1.0);
            r
        }
        TelaDaVitrine::ProvaEscolha => {
            let mut r = Roteiro::vazia();
            r.estado.abrir_provas();
            r.passar(0.0);
            r
        }
        TelaDaVitrine::ProvaCapa => {
            let mut r = Roteiro::vazia();
            r.capa_do_simulado(false);
            r
        }
        TelaDaVitrine::ProvaFolha => {
            let mut r = Roteiro::vazia();
            r.folha_objetiva();
            r
        }
        TelaDaVitrine::ProvaConfirmacao => {
            let mut r = Roteiro::vazia();
            r.folha_objetiva();
            r.prova(AcaoProva::PedirEntrega);
            r
        }
        TelaDaVitrine::ProvaResultado => {
            let mut r = Roteiro::vazia();
            r.resultado_da_objetiva();
            r
        }
        TelaDaVitrine::DiscursivaFolha => {
            let mut r = Roteiro::vazia();
            r.folha_discursiva();
            r
        }
        TelaDaVitrine::DiscursivaCorrecao => {
            let mut r = Roteiro::vazia();
            r.folha_discursiva();
            r.passar(60.0);
            r.prova(AcaoProva::PedirEntrega);
            r.prova(AcaoProva::Confirmar);
            r.prova(AcaoProva::VerSolucao);
            r.prova(AcaoProva::MarcarCriterio {
                criterio: 0,
                marca: Marca::Cumprido,
            });
            r
        }
        TelaDaVitrine::TreinoCapa => {
            let mut r = Roteiro::vazia();
            r.estado.abrir_provas();
            r.prova(AcaoProva::EscolherTreino(0));
            r
        }
        TelaDaVitrine::Historico => {
            let mut r = Roteiro::vazia();
            r.resultado_da_objetiva();
            r.prova(AcaoProva::Voltar);
            r.prova(AcaoProva::AbrirHistorico);
            r.prova(AcaoProva::AbrirItem(0));
            r
        }
        TelaDaVitrine::EstudoTrilha => {
            let mut r = Roteiro::novo(
                CadernoErros::default(),
                HistoricoDeProvas::default(),
                progresso_de_ana(),
            );
            r.estudo_na_aba(Aba::Trilha);
            r
        }
        TelaDaVitrine::EstudoRevisao => {
            let mut r = Roteiro::novo(
                caderno_da_vitrine(),
                HistoricoDeProvas::default(),
                progresso_de_ana(),
            );
            r.estudo_na_aba(Aba::Revisao);
            r
        }
        TelaDaVitrine::EstudoProntidao => {
            let mut r = Roteiro::novo(
                CadernoErros::default(),
                HistoricoDeProvas::default(),
                progresso_de_ana(),
            );
            r.resultado_da_objetiva();
            r.estudo_na_aba(Aba::Prontidao);
            r
        }
        TelaDaVitrine::EstudoTurma => {
            let mut r = Roteiro::novo(
                CadernoErros::default(),
                HistoricoDeProvas::default(),
                progresso_de_ana(),
            );
            r.resultado_da_objetiva();
            r.estudo_na_aba(Aba::Turma);
            r
        }
        TelaDaVitrine::TurmaRemover => {
            let mut r = Roteiro::novo(
                CadernoErros::default(),
                HistoricoDeProvas::default(),
                progresso_de_ana(),
            );
            r.estudo_na_aba(Aba::Turma);
            r.estudo(AcaoEstudo::PedirRemover(ID_ANA));
            r
        }
    }
}
