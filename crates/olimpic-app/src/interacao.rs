//! Estado da cena e tradução da entrada (mouse, teclado, leitor de tela) em comandos do core.
//! Nenhuma regra mora aqui: tudo passa por [`Ocupacao`] e [`Sessao`].
//!
//! A cena guarda, entre quadros: a ocupação das carteiras, a sessão e a regência da aula (com o caderno de erros), a
//! sala de prova aberta, o histórico das provas, o **aluno em foco** (de quem são a trilha, a revisão, a prontidão, a
//! aula da vez, o botão do caderno e a assinatura das provas; as regras são de `olimpic_core::turma`) e a **trilha de
//! estudo** (o progresso por aula de todos os alunos, a tela de estudo aberta e os títulos das aulas). Com a trilha
//! ligada ([`EstadoCena::com_trilha`]) a sala dá a aula da vez: a cada quadro, a conclusão da aula que a regência
//! entrega entra no progresso e, sem aula em andamento, a regência passa a dar a aula que a trilha manda
//! (`catalogo::aula`). Sem `com_trilha` a aula é a fixa da montagem (os testes de mecânica) e o botão de estudo não
//! existe.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{self, EventFilter, Key, Pos2};
use olimpic_core::alunos::{Aluno, IdAluno};
use olimpic_core::aula::{AulaValida, Letra};
use olimpic_core::banco::ListaValida;
use olimpic_core::cadastro::{Cadastro, EdicaoDaTurma, ModoDaEdicao, maior_id_assinado};
use olimpic_core::caderno::CadernoErros;
use olimpic_core::catalogo;
use olimpic_core::curriculo::MapaValido;
use olimpic_core::data::Data;
use olimpic_core::discursiva::Marca;
use olimpic_core::historico::HistoricoDeProvas;
use olimpic_core::motor::{
    Botao, Comando, EntradaAluno, Foco, IdFala, PedidoVoz, Posicao, Regencia,
};
use olimpic_core::ocupacao::{Escolha, Evento, Ocupacao, Recusa};
use olimpic_core::prova::treino::semente_do_instante;
use olimpic_core::prova::{Saida, SalaDeProva, VisaoSalaDeProva};
use olimpic_core::rascunho::Gesto;
use olimpic_core::sala::{Direcao, IdCarteira, LayoutSala};
use olimpic_core::sessao::{self, EventoSessao, Fase, Sessao};
use olimpic_core::trilha::{
    Aba, ContextoDoEstudo, ProgressoDaTrilha, TelaDeEstudo, TrilhaDaTurma, VisaoTelaDeEstudo,
};
use olimpic_core::turma::{AlunoEmFoco, VisaoSeletor};
use olimpic_core::voz::VozDisponivel;

/// Atalhos de teclado da aula: a tecla e o comando. É a fonte única das teclas; o texto do atalho de cada comando
/// vem do core (`Comando::atalho`), e um teste confere que os dois batem. `=` é a alternativa de `+` (a mesma tecla,
/// sem o Shift).
pub const ATALHOS: [(Key, Comando); 12] = [
    (Key::P, Comando::AlternarPausa),
    (Key::V, Comando::VoltarEtapa),
    (Key::A, Comando::AvancarEtapa),
    (Key::Plus, Comando::MaisRapido),
    (Key::Equals, Comando::MaisRapido),
    (Key::Minus, Comando::MaisLento),
    (Key::S, Comando::PularPergunta),
    (Key::F, Comando::AlternarVoz),
    (Key::C, Comando::AlternarCaderno),
    (Key::R, Comando::AlternarRascunho),
    (Key::B, Comando::AlternarBorracha),
    (Key::D, Comando::DesfazerRascunho),
];

/// Teclas que escolhem a alternativa da múltipla escolha: 1 a 5 para A a E (as letras não servem: A já é "Avançar
/// etapa"). Um teste confere que o nome de cada tecla é o `Letra::tecla` do core.
pub const TECLAS_ALTERNATIVAS: [(Key, Letra); 5] = [
    (Key::Num1, Letra::A),
    (Key::Num2, Letra::B),
    (Key::Num3, Letra::C),
    (Key::Num4, Letra::D),
    (Key::Num5, Letra::E),
];

/// Para onde as setas levam na folha da prova.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navegacao {
    Anterior,
    Proxima,
}

/// Teclas que vão à questão anterior e à próxima na folha da prova (fonte única; as teclas 1 a 5 são as da aula,
/// [`TECLAS_ALTERNATIVAS`]).
pub const TECLAS_NAVEGACAO_PROVA: [(Key, Navegacao); 2] = [
    (Key::ArrowLeft, Navegacao::Anterior),
    (Key::ArrowRight, Navegacao::Proxima),
];

/// O que o aluno faz na sala de prova (botão ou tecla); [`EstadoCena::acao_de_prova`] repassa à sala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AcaoProva {
    Escolher(usize),
    /// Abre a capa do treino do `i`-ésimo estilo da escolha.
    EscolherTreino(usize),
    /// Na capa do treino: o tópico `i` (`None`: todos).
    EscolherTopico(Option<usize>),
    /// Na capa do treino: o tamanho `i`.
    EscolherQuantidade(usize),
    ComecarTreino,
    AbrirHistorico,
    /// O seletor de aluno da escolha: a prova passa a ser do aluno `id` (só na escolha).
    EscolherAluno(IdAluno),
    Voltar,
    Comecar,
    IrPara(usize),
    Anterior,
    Proxima,
    Responder(Letra),
    Limpar,
    Marcar,
    Pausar,
    Retomar,
    PedirEntrega,
    PedirSaida,
    Confirmar,
    Cancelar,
    AbrirItem(usize),
    /// O texto do campo de resposta final do item `item` (de 0) da questão atual mudou (prova discursiva).
    Digitar {
        item: usize,
        texto: String,
    },
    /// Abre a solução comentada da questão atual (correção).
    VerSolucao,
    /// Marca o critério `criterio` (de 0) da questão atual; a mesma marca de novo a desfaz (correção).
    MarcarCriterio {
        criterio: usize,
        marca: Marca,
    },
    PedirConclusao,
}

/// O que o aluno faz na tela de estudo; [`EstadoCena::acao_de_estudo`] repassa à tela do core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AcaoEstudo {
    /// Escolhe a aula `id` como a aula da vez (a trilha recusa a bloqueada).
    EscolherAula(String),
    /// "Voltar à sala".
    Voltar,
    /// "Adicionar aluno": inclui o aluno de nome `nomes_da_turma.novo` (o core recusa o nome que não vale).
    IncluirAluno,
    /// "Renomear X": abre o campo com o nome atual.
    PedirRenomear(IdAluno),
    /// "Salvar nome": troca o nome do aluno que está sendo renomeado por `nomes_da_turma.renomeado`.
    SalvarNome,
    /// "Remover X": pede a confirmação.
    PedirRemover(IdAluno),
    /// "Sim, remover X".
    ConfirmarRemocao,
    /// "Cancelar" (o campo de renomear ou a confirmação).
    CancelarEdicao,
    /// Abre a aba (a revisão monta a fila de hoje; a prontidão, o painel de agora; a turma, o cartão de cada aluno).
    AbrirAba(Aba),
    /// O seletor de aluno: troca o aluno em foco (a regra F3 recusa com a aula em andamento).
    EscolherAluno(IdAluno),
    /// O botão do cartão da turma: troca o aluno em foco e abre a aba Trilha dele.
    VerAluno(IdAluno),
    /// Revisão: responde a página atual (clique numa alternativa, tecla 1 a 5, Enter ou "Responder").
    ResponderRevisao(EntradaAluno),
    /// Revisão: "Ver a solução" (autoavaliação).
    VerSolucao,
    /// Revisão: "Acertei sem consultar" (`true`) ou "Errei" (`false`).
    MarcarRevisao(bool),
    /// Revisão: "Próxima questão" ou "Concluir a revisão".
    ProximaRevisao,
}

/// As teclas de `tabela` apertadas neste quadro, na ordem da tabela. Nada vale com um campo de texto com o foco
/// (digitar "p" ou "3" não dispara comandos) nem com Ctrl, Cmd ou Alt (livra os atalhos do navegador: Ctrl+P, Ctrl+A).
/// É a guarda única dos atalhos da aula, das teclas 1 a 5 e das teclas da prova.
fn teclas_apertadas<T: Copy>(ui: &egui::Ui, tabela: &[(Key, T)]) -> Vec<T> {
    if ui.ctx().text_edit_focused() {
        return Vec::new();
    }
    ui.input(|i| {
        if i.modifiers.command || i.modifiers.alt {
            return Vec::new();
        }
        tabela
            .iter()
            .filter(|(tecla, _)| i.key_pressed(*tecla))
            .map(|(_, valor)| *valor)
            .collect()
    })
}

/// Carteira em destaque durante o arraste ou a escolha pelo teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Destaque {
    pub carteira: IdCarteira,
    /// Resultado de `Ocupacao::pode_sentar` (verde se `true`, vermelho com X se `false`).
    pub livre: bool,
}

/// Arraste em andamento. `pos` é a última posição conhecida do ponteiro.
struct Arraste {
    aluno: IdAluno,
    pos: Pos2,
    alvo: Option<IdCarteira>,
}

/// Um pedido de foco do teclado e de rolagem para o próximo desenho de um painel (a aula, a revisão e a aba Turma usam o
/// mesmo mecanismo; `F` é o tipo que nomeia os campos do painel). O widget pode não existir ainda: o pedido espera até
/// o painel o aplicar.
#[derive(Debug)]
pub(crate) struct PedidoDeFoco<F = Foco> {
    foco: Option<F>,
    rolar: bool,
}

impl<F> Default for PedidoDeFoco<F> {
    fn default() -> Self {
        Self {
            foco: None,
            rolar: false,
        }
    }
}

impl<F: Copy + PartialEq> PedidoDeFoco<F> {
    /// Pede o foco em `foco`, com ou sem rolagem junto.
    pub(crate) fn pedir(&mut self, foco: F, rolar: bool) {
        self.foco = Some(foco);
        self.rolar = rolar;
    }

    /// Pede só o foco (a rolagem pedida antes fica como está).
    pub(crate) fn pedir_foco(&mut self, foco: F) {
        self.foco = Some(foco);
    }

    /// Pede só a rolagem (o foco pedido antes fica como está).
    pub(crate) fn pedir_rolagem(&mut self) {
        self.rolar = true;
    }

    /// O foco pedido é `foco`? Não consome: serve a quem aplica o pedido a mais de um widget.
    pub(crate) fn quer(&self, foco: F) -> bool {
        self.foco == Some(foco)
    }

    /// Consome o foco se ele for `foco` (o widget que o recebe o tira da fila).
    pub(crate) fn tomar_foco(&mut self, foco: F) -> bool {
        let quer = self.quer(foco);
        if quer {
            self.foco = None;
        }
        quer
    }

    /// Consome a rolagem pedida, qualquer que seja o foco.
    pub(crate) fn tomar_rolagem(&mut self) -> bool {
        std::mem::take(&mut self.rolar)
    }

    /// Consome a rolagem só se o foco pedido é `foco` (a rolagem acompanha o foco: ao campo ou ao retorno).
    pub(crate) fn tomar_rolagem_com(&mut self, foco: F) -> bool {
        self.quer(foco) && self.tomar_rolagem()
    }

    /// Descarta o pedido (o painel sumiu, ou o desenho já o aplicou).
    pub(crate) fn limpar(&mut self) {
        *self = Self::default();
    }
}

/// Qual campo de nome da aba Turma recebe o foco do teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CampoDaTurma {
    /// O do aluno novo.
    Novo,
    /// O de quem se renomeia (o foco vem com o texto todo selecionado).
    Renomear,
}

/// O que a aba Turma digita: um buffer por campo (o do aluno novo e o de quem se renomeia), para um não pisar no outro,
/// e o pedido de foco, que vale por um desenho só.
#[derive(Debug, Default)]
pub(crate) struct NomesDaTurma {
    /// O nome do aluno novo.
    pub(crate) novo: String,
    /// O novo nome de quem está sendo renomeado.
    pub(crate) renomeado: String,
    /// O campo que recebe o foco no próximo desenho.
    pub(crate) pedido: PedidoDeFoco<CampoDaTurma>,
}

/// Tudo que a cena guarda entre quadros.
pub struct EstadoCena {
    /// As carteiras e a lista de alunos. A **fonte** da lista é o `cadastro`: a ocupação só recebe a cópia em
    /// [`EstadoCena::com_cadastro`] e em `aplicar_cadastro`, os únicos caminhos que mudam a turma. O `Default` segue com
    /// a lista padrão, que é a de `Cadastro::default`.
    ocupacao: Ocupacao,
    arraste: Option<Arraste>,
    escolha: Option<Escolha>,
    aviso: Option<String>,
    eventos: Vec<Evento>,
    sessao: Sessao,
    /// Último instante (segundos) visto pela cena, repassado à sessão a cada evento de ocupação.
    agora: f64,
    eventos_sessao: Vec<EventoSessao>,
    /// O motor da aula, a pergunta ativa, o caderno de erros e a voz: reage aos eventos da sessão.
    regencia: Regencia,
    /// O dia de hoje, lido pelo app a cada quadro (o core não lê o relógio).
    hoje: Data,
    /// O texto do campo da resposta numérica.
    pub(crate) entrada_numerica: String,
    /// O foco do teclado e a rolagem pedidos para o painel da aula (o foco vem do core; a rolagem, ao feedback novo,
    /// que num painel baixo nasce abaixo da dobra).
    pub(crate) pedido_da_aula: PedidoDeFoco,
    /// A sala de prova aberta (tela própria, no lugar da sala de aula), se há.
    sala_de_prova: Option<SalaDeProva>,
    /// O histórico das provas feitas (o app o lê ao abrir e o grava quando muda; as regras são do core).
    historico: HistoricoDeProvas,
    /// O histórico mudou desde a última chamada de [`EstadoCena::tomar_historico_mudou`].
    historico_mudou: bool,
    /// O mapa curricular, lido na 1ª vez que alguém pede ([`EstadoCena::mapa_curricular`]): a sala de prova, a trilha
    /// e a tela de estudo o usam.
    mapa: Option<Arc<MapaValido>>,
    /// A trilha de estudo da turma: o progresso por aula de todos e a aula escolhida de cada um (as regras são do
    /// core).
    trilha: TrilhaDaTurma,
    /// O aluno em foco (regras F1 a F3 de `olimpic_core::turma`).
    foco: AlunoEmFoco,
    /// A turma (o app a lê ao abrir e a grava quando muda; as regras são do core).
    cadastro: Cadastro,
    /// O cadastro mudou desde a última chamada de [`EstadoCena::tomar_cadastro_mudou`].
    cadastro_mudou: bool,
    /// O que a aba Turma está editando do cadastro (as regras são do core, regras C5 a C7).
    edicao: EdicaoDaTurma,
    /// Os dois campos de nome da aba Turma e o foco pedido para o próximo desenho.
    pub(crate) nomes_da_turma: NomesDaTurma,
    /// A sala dá a aula da vez da trilha (só em [`EstadoCena::com_trilha`]); senão a aula é a fixa da montagem.
    aula_pela_trilha: bool,
    /// A tela de estudo aberta (tela própria, no lugar da sala de aula), se há.
    tela_de_estudo: Option<TelaDeEstudo>,
    /// O título de cada aula, lido na 1ª vez que a tela de estudo abre (como o `mapa`).
    titulos: Option<Arc<BTreeMap<String, String>>>,
    /// O banco de questões, lido na 1ª vez que a tela de estudo precisa (confere as páginas do banco na revisão).
    banco: Option<Arc<[ListaValida]>>,
    /// O texto do campo da resposta numérica da revisão (limpo a cada tentativa aceita e a cada questão nova).
    pub(crate) entrada_da_revisao: String,
    /// O foco e a rolagem da revisão no próximo desenho: o campo e o alto da questão nova ([`Foco::Entrada`]) ou o
    /// retorno e o 1º botão depois dele ([`Foco::Seguir`]). O mesmo mecanismo do painel da aula.
    pub(crate) pedido_da_revisao: PedidoDeFoco,
}

impl Default for EstadoCena {
    fn default() -> Self {
        Self {
            ocupacao: Ocupacao::default(),
            arraste: None,
            escolha: None,
            aviso: None,
            eventos: Vec::new(),
            sessao: Sessao::default(),
            agora: 0.0,
            eventos_sessao: Vec::new(),
            regencia: Regencia::nova(catalogo::aula_em_uso()),
            hoje: Data::EPOCA,
            entrada_numerica: String::new(),
            pedido_da_aula: PedidoDeFoco::default(),
            sala_de_prova: None,
            historico: HistoricoDeProvas::default(),
            historico_mudou: false,
            mapa: None,
            trilha: TrilhaDaTurma::default(),
            foco: AlunoEmFoco::default(),
            cadastro: Cadastro::default(),
            cadastro_mudou: false,
            edicao: EdicaoDaTurma::default(),
            nomes_da_turma: NomesDaTurma::default(),
            aula_pela_trilha: false,
            tela_de_estudo: None,
            titulos: None,
            banco: None,
            entrada_da_revisao: String::new(),
            pedido_da_revisao: PedidoDeFoco::default(),
        }
    }
}

impl EstadoCena {
    /// Estado inicial com uma ocupação pronta (montagem dos testes). Alunos que já começam sentados não
    /// disparam contagem: a sessão só reage a eventos, e começa em `Aguardando` (regra 12 de `sessao`).
    pub fn com_ocupacao(ocupacao: Ocupacao) -> Self {
        Self {
            ocupacao,
            ..Self::default()
        }
    }

    /// Estado inicial com o caderno de erros que o app leu do armazenamento (e o histórico de provas vazio).
    pub fn com_caderno(caderno: CadernoErros) -> Self {
        Self::com_guardados(caderno, HistoricoDeProvas::default())
    }

    /// Estado inicial com o caderno de erros e o histórico de provas que o app leu do armazenamento.
    pub fn com_guardados(caderno: CadernoErros, historico: HistoricoDeProvas) -> Self {
        Self {
            historico,
            ..Self::com_aula(catalogo::aula_em_uso(), caderno)
        }
    }

    /// Estado inicial com uma aula dada (os testes de mecânica usam a fixture mínima) e o caderno de erros.
    pub fn com_aula(aula: Arc<AulaValida>, caderno: CadernoErros) -> Self {
        Self {
            regencia: Regencia::com_caderno(aula, caderno),
            ..Self::default()
        }
    }

    /// Liga o cadastro de alunos que o app leu do armazenamento: a turma, as carteiras e o foco passam a ser os dele, e
    /// a aula da vez, a do aluno em foco. Chame antes de [`EstadoCena::com_trilha`].
    pub fn com_cadastro(mut self, cadastro: Cadastro) -> Self {
        self.cadastro = cadastro;
        self.reservar_ids();
        self.ocupacao.atualizar_alunos(self.cadastro.alunos());
        self.foco.garantir_em(self.cadastro.alunos());
        self.dar_a_aula_da_vez();
        self
    }

    /// O cadastro de alunos (o app o grava quando [`EstadoCena::tomar_cadastro_mudou`] diz que mudou).
    pub fn cadastro(&self) -> &Cadastro {
        &self.cadastro
    }

    /// O cadastro mudou desde a última chamada (o app o grava).
    pub fn tomar_cadastro_mudou(&mut self) -> bool {
        std::mem::take(&mut self.cadastro_mudou)
    }

    /// Faz o cadastro passar do maior id de qualquer registro guardado (regra C1): um aluno novo nunca herda os
    /// registros de um id antigo.
    fn reservar_ids(&mut self) {
        let maior = [
            maior_id_assinado(self.regencia.atendimento().caderno().entradas()),
            maior_id_assinado(self.historico.provas()),
            maior_id_assinado(self.trilha.progresso().aulas()),
        ]
        .into_iter()
        .flatten()
        .max();
        self.cadastro.reservar_ids(maior);
    }

    /// Liga a trilha: a sala passa a dar a aula da vez e o botão "Trilha de estudo" aparece sem aula em andamento.
    /// `progresso` é o que o app leu do armazenamento.
    pub fn com_trilha(mut self, progresso: ProgressoDaTrilha) -> Self {
        self.trilha = TrilhaDaTurma::nova(progresso);
        self.reservar_ids();
        self.aula_pela_trilha = true;
        self.dar_a_aula_da_vez();
        self
    }

    /// O progresso da trilha, de todos os alunos (o app o grava quando [`EstadoCena::tomar_progresso_mudou`] diz que
    /// mudou).
    pub fn progresso(&self) -> &ProgressoDaTrilha {
        self.trilha.progresso()
    }

    /// O progresso mudou desde a última chamada (o app o grava).
    pub fn tomar_progresso_mudou(&mut self) -> bool {
        self.trilha.tomar_mudou()
    }

    /// O mapa curricular, lido na 1ª vez que alguém pede.
    fn mapa_curricular(&mut self) -> Arc<MapaValido> {
        self.mapa
            .get_or_insert_with(catalogo::mapa_curricular)
            .clone()
    }

    /// Leva ao progresso da trilha a aula que a regência acabou de concluir (ela a entrega uma vez), com ou sem a
    /// trilha ligada: o progresso vale sempre.
    fn levar_aula_concluida(&mut self) {
        if let Some(concluida) = self.regencia.tomar_aula_concluida() {
            self.trilha.registrar(&concluida, self.hoje);
        }
    }

    /// O aluno em foco.
    pub fn foco(&self) -> &AlunoEmFoco {
        &self.foco
    }

    /// O seletor de aluno pronto para desenhar (com a dica da vez quando a troca está recusada).
    pub(crate) fn visao_do_seletor(&self) -> VisaoSeletor {
        self.foco
            .seletor(self.sessao.fase(), self.ocupacao.alunos())
    }

    /// O aluno em foco, com o nome e o id de hoje (o foco sempre aponta para alguém da lista; se não achar, o 1º).
    pub(crate) fn aluno_do_foco(&self) -> &Aluno {
        aluno_em_foco(&self.ocupacao, &self.foco)
    }

    /// O botão do caderno, com as páginas do aluno em foco.
    pub(crate) fn botao_caderno(&self) -> Botao {
        self.regencia.botao_caderno(self.foco.id())
    }

    /// A contagem já começou ou a aula já roda: a aula de agora não muda mais.
    fn aula_em_andamento(&self) -> bool {
        self.regencia.motor().is_some() || self.sessao.fase() != Fase::Aguardando
    }

    /// Com a trilha ligada e sem aula em andamento, a regência passa a dar a aula da vez do aluno em foco.
    fn dar_a_aula_da_vez(&mut self) {
        if !self.aula_em_andamento() {
            self.dar_a_aula_de(self.foco.id());
        }
    }

    /// Com a trilha ligada e sem motor, a regência passa a dar a aula da vez de `aluno` (regra F4). Só valida a aula
    /// quando o id muda; com tudo dominado não há aula da vez e a sala mantém a que tinha.
    fn dar_a_aula_de(&mut self, aluno: IdAluno) {
        if !self.aula_pela_trilha || self.regencia.motor().is_some() {
            return;
        }
        let mapa = self.mapa_curricular();
        let Some(id) = self.trilha.aula_da_vez(&mapa, aluno) else {
            return;
        };
        if id != self.regencia.aula_id()
            && let Some(aula) = catalogo::aula(&id)
        {
            self.regencia.definir_aula(aula);
        }
    }

    /// Cada evento da sessão, na ordem: a regência reage, o foco segue o aluno da vez (F2) e, no começo da contagem, a
    /// sala passa a dar a aula desse aluno (F4). É o único lugar que leva os eventos da sessão ao resto da cena.
    fn reagir_a_sessao(&mut self, eventos: &[EventoSessao]) {
        for e in eventos {
            let e = std::slice::from_ref(e);
            self.regencia.reagir(e, self.agora, self.ocupacao.alunos());
            self.foco.reagir(e);
            if let [EventoSessao::ContagemIniciada { aluno, .. }] = e {
                self.dar_a_aula_de(*aluno);
            }
        }
        self.eventos_sessao.extend_from_slice(eventos);
    }

    /// Define o dia de hoje (o app lê o relógio; os testes fixam a data).
    pub fn definir_hoje(&mut self, hoje: Data) {
        self.hoje = hoje;
    }

    pub fn hoje(&self) -> Data {
        self.hoje
    }

    pub fn caderno(&self) -> &CadernoErros {
        self.regencia.atendimento().caderno()
    }

    /// O caderno mudou desde a última chamada (o app o grava).
    pub fn tomar_caderno_mudou(&mut self) -> bool {
        self.regencia.tomar_caderno_mudou()
    }

    pub fn historico(&self) -> &HistoricoDeProvas {
        &self.historico
    }

    /// O histórico mudou desde a última chamada (o app o grava).
    pub fn tomar_historico_mudou(&mut self) -> bool {
        std::mem::take(&mut self.historico_mudou)
    }

    pub fn ocupacao(&self) -> &Ocupacao {
        &self.ocupacao
    }

    pub fn sessao(&self) -> &Sessao {
        &self.sessao
    }

    pub fn regencia(&self) -> &Regencia {
        &self.regencia
    }

    pub fn escolha(&self) -> Option<Escolha> {
        self.escolha
    }

    /// Carteira em destaque: a do arraste (se há) ou a da escolha pelo teclado.
    pub fn destaque(&self) -> Option<Destaque> {
        let (aluno, carteira) = match (&self.arraste, self.escolha) {
            (Some(a), _) => (a.aluno, a.alvo?),
            (None, Some(e)) => (e.aluno, e.alvo),
            (None, None) => return None,
        };
        Some(Destaque {
            carteira,
            livre: self.ocupacao.pode_sentar(aluno, carteira).is_ok(),
        })
    }

    pub fn aviso(&self) -> Option<&str> {
        self.aviso.as_deref()
    }

    /// Entrega (e esvazia) os eventos de ocupação acumulados (sentou/levantou), já repassados à sessão.
    pub fn drenar_eventos(&mut self) -> Vec<Evento> {
        std::mem::take(&mut self.eventos)
    }

    /// Entrega (e esvazia) os eventos da sessão, já repassados à regência.
    pub fn drenar_eventos_sessao(&mut self) -> Vec<EventoSessao> {
        std::mem::take(&mut self.eventos_sessao)
    }

    /// Entrega (e esvazia) os pedidos de voz acumulados pela regência.
    pub fn drenar_pedidos_voz(&mut self) -> Vec<PedidoVoz> {
        self.regencia.drenar_pedidos_voz()
    }

    /// O navegador terminou de falar a fala `id` (o app repassa à regência, que decide se vale).
    pub fn fim_da_fala(&mut self, id: IdFala, agora: f64) {
        self.regencia.fim_da_fala(id, agora);
    }

    /// O navegador informou as vozes que tem (o app repassa à regência).
    pub fn informar_vozes(&mut self, vozes: &[VozDisponivel]) {
        self.regencia.informar_vozes(vozes);
    }

    /// Senta `aluno` em `carteira` como o arraste faz (o mesmo `aplicar`): a sessão recebe o evento e a contagem
    /// começa. É o gesto que a vitrine (`crate::vitrine`) usa, sem ponteiro.
    pub(crate) fn sentar_na_vitrine(&mut self, aluno: IdAluno, carteira: IdCarteira) {
        let resultado = self.ocupacao.sentar(aluno, carteira);
        self.aplicar(resultado);
    }

    /// Faz o relógio da sessão e o da aula andarem até `agora` (início de cada quadro).
    pub(crate) fn avancar(&mut self, agora: f64) {
        self.agora = agora;
        let novos = self.sessao.avancar(agora);
        self.reagir_a_sessao(&novos);
        self.regencia.avancar(agora);
        self.levar_aula_concluida();
        self.dar_a_aula_da_vez();
    }

    /// Manda um comando ao motor da aula (botão ou atalho), no instante do quadro.
    pub(crate) fn comandar(&mut self, comando: Comando) {
        let antes = self.regencia.atendimento().posicao_pergunta();
        self.regencia.executar(comando, self.agora);
        self.limpar_campo_se_mudou(antes);
    }

    /// Um gesto do ponteiro na folha de rascunho (o core decide o que ele faz).
    pub(crate) fn gesto_rascunho(&mut self, g: Gesto) {
        self.regencia.no_rascunho(g);
    }

    /// O texto digitado e não enviado pertence à pergunta em que foi digitado: ao mudar de pergunta (pular, voltar,
    /// avançar ou seguir a aula), o campo começa vazio.
    fn limpar_campo_se_mudou(&mut self, antes: Option<Posicao>) {
        if self.regencia.atendimento().posicao_pergunta() != antes {
            self.entrada_numerica.clear();
        }
    }

    /// Atalhos de teclado da aula ([`ATALHOS`]); com a aula em andamento agem todos, e sem aula só o do caderno.
    /// Ctrl, Cmd e Alt livram os atalhos do navegador (Ctrl+P, Ctrl+A...). Enquanto um campo de texto tem o foco os
    /// atalhos são ignorados: digitar "p", "s" ou "f" na resposta não dispara comandos.
    pub(crate) fn tratar_atalhos(&mut self, ui: &egui::Ui) {
        let com_aula = self.regencia.motor().is_some();
        for comando in teclas_apertadas(ui, &ATALHOS) {
            if com_aula || comando == Comando::AlternarCaderno {
                self.comandar(comando);
            }
        }
    }

    /// Teclas 1 a 5 ([`TECLAS_ALTERNATIVAS`]) respondem a múltipla escolha. Só valem com uma pergunta de múltipla
    /// escolha ainda aberta e o caderno fechado.
    pub(crate) fn tratar_teclas_alternativas(&mut self, ui: &egui::Ui) {
        if self.regencia.atendimento().caderno_aberto() {
            return;
        }
        let aberta = self
            .regencia
            .visao_pergunta()
            .is_some_and(|v| !v.alternativas.is_empty());
        if !aberta {
            return;
        }
        for letra in teclas_apertadas(ui, &TECLAS_ALTERNATIVAS) {
            self.responder(EntradaAluno::Letra(letra));
        }
    }

    /// A sala de prova aberta, se há.
    pub fn sala_de_prova(&self) -> Option<&SalaDeProva> {
        self.sala_de_prova.as_ref()
    }

    /// Abre a sala de prova (a lista de simulados do banco). Só sem aula em andamento: com aula, nada acontece.
    pub fn abrir_provas(&mut self) {
        if self.regencia.motor().is_none() && self.sala_de_prova.is_none() {
            self.sala_de_prova = Some(SalaDeProva::nova(catalogo::banco()));
        }
    }

    /// Fecha a sala de prova (a prova em andamento, se havia, se perde).
    pub fn fechar_provas(&mut self) {
        self.sala_de_prova = None;
    }

    /// Repassa à sala de prova o que o aluno fez, no instante do quadro.
    pub(crate) fn acao_de_prova(&mut self, acao: AcaoProva) {
        let agora = self.agora;
        let mapa = self.mapa_curricular();
        let Some(sala) = self.sala_de_prova.as_mut() else {
            return;
        };
        match acao {
            AcaoProva::Escolher(i) => sala.escolher(i),
            AcaoProva::EscolherTreino(i) => sala.escolher_treino(i),
            AcaoProva::EscolherTopico(i) => sala.escolher_topico(i),
            AcaoProva::EscolherQuantidade(i) => sala.escolher_quantidade(i),
            AcaoProva::ComecarTreino => {
                sala.comecar_treino(agora, semente_do_instante(agora, self.hoje));
            }
            AcaoProva::AbrirHistorico => {
                let nome_do_foco = aluno_em_foco(&self.ocupacao, &self.foco).nome.as_str();
                sala.abrir_historico(
                    &self.historico.do_aluno(self.foco.id()),
                    nome_do_foco,
                    &mapa,
                );
            }
            AcaoProva::EscolherAluno(id) => {
                if sala.aceita_trocar_aluno() {
                    let _ = self
                        .foco
                        .escolher(id, self.sessao.fase(), self.ocupacao.alunos());
                }
            }
            AcaoProva::Voltar => sala.voltar(),
            AcaoProva::Comecar => sala.comecar(agora),
            AcaoProva::IrPara(i) => sala.ir_para(i),
            AcaoProva::Anterior => sala.anterior(),
            AcaoProva::Proxima => sala.proxima(),
            AcaoProva::Responder(letra) => sala.responder(letra, agora),
            AcaoProva::Limpar => sala.limpar(agora),
            AcaoProva::Marcar => sala.marcar(agora),
            AcaoProva::Pausar => sala.pausar(agora),
            AcaoProva::Retomar => sala.retomar(agora),
            AcaoProva::PedirEntrega => sala.pedir_entrega(),
            AcaoProva::PedirSaida => {
                if sala.pedir_saida() {
                    self.sala_de_prova = None;
                }
            }
            AcaoProva::Confirmar => {
                if sala.confirmar(agora) == Some(Saida::Fechar) {
                    self.sala_de_prova = None;
                }
            }
            AcaoProva::Cancelar => sala.cancelar(),
            AcaoProva::AbrirItem(i) => sala.abrir_item(i),
            AcaoProva::Digitar { item, texto } => sala.digitar(item, &texto, agora),
            AcaoProva::VerSolucao => sala.ver_solucao(),
            AcaoProva::MarcarCriterio { criterio, marca } => sala.marcar_criterio(criterio, marca),
            AcaoProva::PedirConclusao => sala.pedir_conclusao(),
        }
        self.levar_prova_concluida();
    }

    /// Se o tempo da prova acabou, ela se entrega (chamada a cada quadro com a sala de prova aberta).
    pub(crate) fn atualizar_prova(&mut self, agora: f64) {
        if let Some(sala) = self.sala_de_prova.as_mut() {
            sala.atualizar(agora);
        }
        self.levar_prova_concluida();
    }

    /// Leva a prova que acabou de chegar ao resultado ao caderno de erros (os erros dela) e ao histórico (o registro):
    /// a sala entrega a conclusão uma vez só. Só liga core a core: a sala monta, a regência e o histórico guardam.
    fn levar_prova_concluida(&mut self) {
        if !self
            .sala_de_prova
            .as_ref()
            .is_some_and(SalaDeProva::tem_conclusao)
        {
            return;
        }
        let mapa = self.mapa_curricular();
        let aluno = self.aluno_do_foco().clone();
        let Some(sala) = self.sala_de_prova.as_mut() else {
            return;
        };
        let Some(conclusao) = sala.tomar_conclusao(&aluno, self.hoje, &mapa) else {
            return;
        };
        self.regencia
            .registrar_no_caderno(conclusao.erros, self.hoje);
        self.historico.registrar(conclusao.registro);
        self.historico_mudou = true;
    }

    /// A tela de estudo aberta, se há.
    pub fn tela_de_estudo(&self) -> Option<&TelaDeEstudo> {
        self.tela_de_estudo.as_ref()
    }

    /// O botão "Trilha de estudo" existe: a trilha está ligada e não há aula em andamento.
    pub fn estudo_disponivel(&self) -> bool {
        self.aula_pela_trilha && self.regencia.motor().is_none()
    }

    /// Abre a tela de estudo. Só com [`EstadoCena::estudo_disponivel`] e sem outra tela aberta: senão, nada acontece.
    pub fn abrir_estudo(&mut self) {
        if self.estudo_disponivel() && self.tela_de_estudo.is_none() && self.sala_de_prova.is_none()
        {
            self.tela_de_estudo = Some(TelaDeEstudo::default());
        }
    }

    /// Fecha a tela de estudo.
    pub fn fechar_estudo(&mut self) {
        self.tela_de_estudo = None;
    }

    /// Repassa à tela de estudo o que o aluno fez. A aula escolhida já vira a aula da sala (sem aula em andamento);
    /// com a contagem ou a aula em andamento ela vale para a próxima, e o aviso diz isso. As ações da revisão agem
    /// pela regência (o caderno muda e o app o grava, [`EstadoCena::tomar_caderno_mudou`]).
    pub(crate) fn acao_de_estudo(&mut self, acao: AcaoEstudo) {
        let mapa = self.mapa_curricular();
        let titulos = self.titulos_das_aulas();
        let banco = self.banco_embutido();
        let em_andamento = self.aula_em_andamento();
        let hoje = self.hoje;
        // A tela sai do estado enquanto age: o contexto empresta a cena toda, e a tela tem de ser mexida.
        let Some(mut tela) = self.tela_de_estudo.take() else {
            return;
        };
        let mut aberta = true;
        match acao {
            AcaoEstudo::EscolherAula(id) => {
                let aluno = self.foco.id();
                tela.escolher_aula(&mut self.trilha, &mapa, &titulos, aluno, &id, em_andamento);
            }
            AcaoEstudo::Voltar => {
                aberta = false;
                self.descartar_edicao();
            }
            AcaoEstudo::IncluirAluno
            | AcaoEstudo::PedirRenomear(_)
            | AcaoEstudo::SalvarNome
            | AcaoEstudo::PedirRemover(_)
            | AcaoEstudo::ConfirmarRemocao
            | AcaoEstudo::CancelarEdicao => {
                self.editar_cadastro(acao);
                let ctx = self.contexto_do_estudo(&banco);
                tela.reabrir(&self.trilha, &mapa, &titulos, &ctx);
            }
            AcaoEstudo::AbrirAba(aba) => {
                let antes = tela.aba();
                let ctx = self.contexto_do_estudo(&banco);
                tela.abrir_aba(aba, &self.trilha, &mapa, &titulos, &ctx);
                // Reabrir a aba que já está aberta não apaga o que o aluno digitou.
                if tela.aba() != antes {
                    self.entrada_da_revisao.clear();
                    self.descartar_edicao();
                }
            }
            AcaoEstudo::EscolherAluno(id) => {
                self.trocar_de_aluno(id, &mut tela, &banco);
            }
            AcaoEstudo::VerAluno(id) => {
                if self.trocar_de_aluno(id, &mut tela, &banco) {
                    let ctx = self.contexto_do_estudo(&banco);
                    tela.abrir_aba(Aba::Trilha, &self.trilha, &mapa, &titulos, &ctx);
                }
            }
            AcaoEstudo::ResponderRevisao(entrada) => {
                if tela
                    .responder_revisao(entrada, &mut self.regencia, hoje)
                    .is_ok()
                {
                    self.entrada_da_revisao.clear();
                    self.pedido_da_revisao.pedir(Foco::Seguir, true);
                } else {
                    // Entrada inválida ou repetida: o texto fica e o campo segue com o foco (o Enter o tirou).
                    self.pedido_da_revisao.pedir(Foco::Entrada, false);
                }
            }
            AcaoEstudo::VerSolucao => {
                tela.ver_solucao_da_revisao();
                self.pedido_da_revisao.pedir(Foco::Seguir, true);
            }
            AcaoEstudo::MarcarRevisao(acertou) => {
                tela.marcar_revisao(acertou, &mut self.regencia, hoje);
                self.pedido_da_revisao.pedir(Foco::Seguir, true);
            }
            AcaoEstudo::ProximaRevisao => {
                if tela.proxima_revisao() {
                    self.entrada_da_revisao.clear();
                    self.pedido_da_revisao.pedir(Foco::Entrada, true);
                }
            }
        }
        if aberta {
            self.tela_de_estudo = Some(tela);
        }
        self.dar_a_aula_da_vez();
    }

    /// Larga o que a aba Turma tinha em edição (o campo de renomear, a confirmação e a mensagem). O que se digitou para o
    /// aluno novo fica.
    fn descartar_edicao(&mut self) {
        self.edicao.cancelar();
        self.nomes_da_turma.renomeado.clear();
    }

    /// Um ato do cadastro na aba Turma: o core decide (`EdicaoDaTurma`); se o cadastro mudou, a cena o acompanha.
    fn editar_cadastro(&mut self, acao: AcaoEstudo) {
        let fase = self.sessao.fase();
        let nomes = &mut self.nomes_da_turma;
        let mudou = match acao {
            AcaoEstudo::IncluirAluno => {
                let incluiu = self.edicao.incluir(&mut self.cadastro, &nomes.novo, fase);
                if incluiu {
                    nomes.novo.clear();
                }
                // O Enter tirou o foco do campo: ele volta, para o próximo nome ou para corrigir o recusado.
                nomes.pedido.pedir_foco(CampoDaTurma::Novo);
                incluiu
            }
            AcaoEstudo::PedirRenomear(id) => {
                nomes.renomeado = self
                    .cadastro
                    .aluno(id)
                    .map(|a| a.nome.clone())
                    .unwrap_or_default();
                self.edicao.pedir_renomear(id);
                nomes.pedido.pedir_foco(CampoDaTurma::Renomear);
                false
            }
            AcaoEstudo::SalvarNome => {
                let salvou = self
                    .edicao
                    .salvar_nome(&mut self.cadastro, &nomes.renomeado, fase);
                // Recusado, o campo segue aberto e o Enter tirou o foco dele: o foco volta, para corrigir o nome.
                if !salvou && matches!(self.edicao.modo, ModoDaEdicao::Renomeando(_)) {
                    nomes.pedido.pedir_foco(CampoDaTurma::Renomear);
                }
                salvou
            }
            AcaoEstudo::PedirRemover(id) => {
                self.edicao.pedir_remover(id);
                false
            }
            AcaoEstudo::ConfirmarRemocao => self.edicao.confirmar_remocao(&mut self.cadastro, fase),
            AcaoEstudo::CancelarEdicao => {
                self.descartar_edicao();
                false
            }
            _ => false,
        };
        if mudou {
            self.aplicar_cadastro();
        }
        // Salvar sem mudar o nome (e o incluir, que fecha o renomear) também fecha o campo: o texto não sobra.
        if !matches!(self.edicao.modo, ModoDaEdicao::Renomeando(_)) {
            self.nomes_da_turma.renomeado.clear();
        }
    }

    /// O cadastro mudou: a ocupação recebe a lista nova, o foco volta ao 1º se o aluno em foco saiu (C8), o app passa
    /// a gravar e a sala dá a aula de quem está em foco. É o único caminho que muda a turma depois de aberta.
    fn aplicar_cadastro(&mut self) {
        let foco_antes = self.foco.id();
        self.ocupacao.atualizar_alunos(self.cadastro.alunos());
        self.foco.garantir_em(self.cadastro.alunos());
        self.cadastro_mudou = true;
        if self.foco.id() != foco_antes {
            self.dar_a_aula_da_vez();
        }
    }

    /// O seletor de aluno da tela de estudo: o foco troca se a regra F3 deixa, e a aba aberta é remontada com os dados
    /// do aluno (a fila da revisão, a prontidão, o aviso). Devolve se trocou.
    fn trocar_de_aluno(
        &mut self,
        id: IdAluno,
        tela: &mut TelaDeEstudo,
        banco: &[ListaValida],
    ) -> bool {
        // Clicar no aluno que já está em foco não reabre a tela: a revisão em andamento segue.
        if id == self.foco.id() {
            return true;
        }
        if self
            .foco
            .escolher(id, self.sessao.fase(), self.ocupacao.alunos())
            .is_err()
        {
            return false;
        }
        let mapa = self.mapa_curricular();
        let titulos = self.titulos_das_aulas();
        let ctx = self.contexto_do_estudo(banco);
        tela.reabrir(&self.trilha, &mapa, &titulos, &ctx);
        self.entrada_da_revisao.clear();
        self.dar_a_aula_da_vez();
        true
    }

    /// O que a tela de estudo precisa de fora: o aluno em foco e a fase (a turma diz quem pode trocar), o caderno e o
    /// histórico de todos, o banco e o dia de hoje.
    fn contexto_do_estudo<'a>(&'a self, banco: &'a [ListaValida]) -> ContextoDoEstudo<'a> {
        ContextoDoEstudo {
            aluno: self.foco.id(),
            fase: self.sessao.fase(),
            caderno: self.regencia.atendimento().caderno(),
            historico: &self.historico,
            banco,
            hoje: self.hoje,
            alunos: self.ocupacao.alunos(),
            edicao: &self.edicao,
        }
    }

    fn titulos_das_aulas(&mut self) -> Arc<BTreeMap<String, String>> {
        self.titulos
            .get_or_insert_with(catalogo::titulos_das_aulas)
            .clone()
    }

    /// O banco de questões embutido, lido na 1ª vez que alguém pede.
    fn banco_embutido(&mut self) -> Arc<[ListaValida]> {
        self.banco.get_or_insert_with(catalogo::banco).clone()
    }

    /// A tela de estudo em texto (`None` com a tela fechada).
    pub(crate) fn visao_do_estudo(&mut self) -> Option<VisaoTelaDeEstudo> {
        let mapa = self.mapa_curricular();
        let titulos = self.titulos_das_aulas();
        let banco = self.banco_embutido();
        let ctx = self.contexto_do_estudo(&banco);
        Some(
            self.tela_de_estudo
                .as_ref()?
                .visao(&self.trilha, &mapa, &titulos, &ctx),
        )
    }

    /// As teclas da tela de estudo (valem as guardas de [`teclas_apertadas`]): Esc volta à sala e, na revisão com
    /// alternativas na tela, 1 a 5 respondem. Devolve as ações em vez de agir: quem desenha as aplica depois do
    /// desenho, como as de um clique, e o quadro não sai em branco.
    pub(crate) fn teclas_do_estudo(&self, ui: &egui::Ui) -> Vec<AcaoEstudo> {
        let mut acoes = Vec::new();
        if self
            .tela_de_estudo
            .as_ref()
            .is_some_and(TelaDeEstudo::revisao_com_alternativas)
        {
            acoes.extend(
                teclas_apertadas(ui, &TECLAS_ALTERNATIVAS)
                    .into_iter()
                    .map(|letra| AcaoEstudo::ResponderRevisao(EntradaAluno::Letra(letra))),
            );
        }
        if !teclas_apertadas(ui, &[(Key::Escape, ())]).is_empty() {
            acoes.push(AcaoEstudo::Voltar);
        }
        acoes
    }

    /// A tela da sala de prova no instante `agora` (`None` com a sala fechada).
    pub(crate) fn visao_da_prova(&mut self, agora: f64) -> Option<VisaoSalaDeProva> {
        let mapa = self.mapa_curricular();
        Some(self.sala_de_prova.as_ref()?.visao(agora, &mapa))
    }

    /// Teclas da folha da prova: 1 a 5 respondem a questão atual ([`TECLAS_ALTERNATIVAS`], as mesmas da aula), as
    /// setas vão à anterior e à próxima ([`TECLAS_NAVEGACAO_PROVA`]); com a confirmação aberta só o Esc vale (e a
    /// descarta). Valem as mesmas guardas de [`teclas_apertadas`].
    pub(crate) fn tratar_teclas_prova(&mut self, ui: &egui::Ui) {
        let Some(sala) = self.sala_de_prova.as_ref() else {
            return;
        };
        if sala.confirmacao().is_some() {
            if !teclas_apertadas(ui, &[(Key::Escape, ())]).is_empty() {
                self.acao_de_prova(AcaoProva::Cancelar);
            }
            return;
        }
        for letra in teclas_apertadas(ui, &TECLAS_ALTERNATIVAS) {
            self.acao_de_prova(AcaoProva::Responder(letra));
        }
        for navegacao in teclas_apertadas(ui, &TECLAS_NAVEGACAO_PROVA) {
            self.acao_de_prova(match navegacao {
                Navegacao::Anterior => AcaoProva::Anterior,
                Navegacao::Proxima => AcaoProva::Proxima,
            });
        }
    }

    /// O aluno responde a pergunta ativa. Uma resposta aceita como tentativa limpa o campo numérico; entrada inválida
    /// ou repetida deixa o texto (o aluno corrige) e a mensagem aparece no painel.
    pub(crate) fn responder(&mut self, entrada: EntradaAluno) {
        if self
            .regencia
            .responder(entrada, self.agora, self.hoje)
            .is_ok()
        {
            self.entrada_numerica.clear();
            self.pedido_da_aula.pedir_rolagem();
        }
    }

    /// Sem pergunta ativa (a aula acabou ou foi encerrada) não sobra texto no campo.
    pub(crate) fn limpar_campo_sem_pergunta(&mut self) {
        if !self.regencia.atendimento().tem_pergunta() {
            self.entrada_numerica.clear();
        }
    }

    /// Traz o pedido de foco do core para `pedido_da_aula` (o painel o aplica quando o widget existe).
    pub(crate) fn absorver_foco(&mut self) {
        if let Some(foco) = self.regencia.tomar_foco() {
            self.pedido_da_aula.pedir_foco(foco);
        }
    }

    /// Segue a aula, depois de a pergunta se encerrar.
    pub(crate) fn seguir_aula(&mut self) {
        let antes = self.regencia.atendimento().posicao_pergunta();
        self.regencia.seguir_aula(self.agora);
        self.limpar_campo_se_mudou(antes);
    }

    /// Fecha o resumo da aula concluída (o painel some e as carteiras voltam a receber arrastes).
    pub(crate) fn fechar_resumo(&mut self) {
        self.regencia.fechar_resumo();
    }

    /// Aluno e posição do ponteiro durante um arraste.
    pub(crate) fn arrastado(&self) -> Option<(IdAluno, Pos2)> {
        self.arraste.as_ref().map(|a| (a.aluno, a.pos))
    }

    /// Pós-comando único: acumula eventos e atualiza o aviso.
    fn aplicar(&mut self, resultado: Result<Vec<Evento>, Recusa>) {
        match resultado {
            Ok(eventos) => {
                if let Some(ultimo) = eventos.last() {
                    self.aviso = Some(self.ocupacao.descrever_evento(ultimo));
                }
                let mut da_sessao = Vec::new();
                for e in &eventos {
                    da_sessao.extend(self.sessao.registrar(e, self.agora));
                }
                if let Some(aviso) = sessao::aviso_lote(&da_sessao, &self.ocupacao) {
                    self.aviso = Some(aviso);
                }
                self.reagir_a_sessao(&da_sessao);
                self.eventos.extend(eventos);
            }
            Err(r) => self.aviso = Some(self.ocupacao.descrever_recusa(&r)),
        }
    }

    fn escolha_de(&self, aluno: IdAluno) -> Option<Escolha> {
        self.escolha.filter(|e| e.aluno == aluno)
    }

    /// Encerra a escolha pelo teclado (sem aviso) e devolve as setas ao foco normal.
    fn encerrar_escolha(&mut self, ui: &egui::Ui, id: egui::Id) {
        self.escolha = None;
        self.aviso = None;
        ui.memory_mut(|m| m.set_focus_lock_filter(id, EventFilter::default()));
    }

    fn anunciar_escolha(&mut self, escolha: Option<Escolha>) {
        self.escolha = escolha;
        self.aviso = escolha.map(|e| self.ocupacao.descrever_escolha(&e));
    }

    /// Traduz a entrada do avatar de `aluno` (a `resp` vem de `ui.interact` com clique e arraste).
    /// `origem` é o canto da área de desenho (o layout usa coordenadas relativas a ele).
    pub(crate) fn tratar(
        &mut self,
        ui: &egui::Ui,
        resp: &egui::Response,
        aluno: IdAluno,
        layout: &LayoutSala,
        origem: Pos2,
    ) {
        self.tratar_arraste(ui, resp, aluno, layout, origem);
        self.tratar_teclado(ui, resp, aluno, layout);
    }

    fn tratar_arraste(
        &mut self,
        ui: &egui::Ui,
        resp: &egui::Response,
        aluno: IdAluno,
        layout: &LayoutSala,
        origem: Pos2,
    ) {
        let carteira_em = |p: Pos2| layout.carteira_em(p.x - origem.x, p.y - origem.y);
        if resp.drag_started() {
            let pos = resp.interact_pointer_pos().unwrap_or(resp.rect.center());
            self.arraste = Some(Arraste {
                aluno,
                pos,
                alvo: None,
            });
            self.escolha = None;
            self.aviso = None;
        }
        let Some(arraste) = self.arraste.as_mut().filter(|a| a.aluno == aluno) else {
            return;
        };
        if resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if let Some(p) = resp.interact_pointer_pos() {
                arraste.pos = p;
            }
            arraste.alvo = carteira_em(arraste.pos);
        }
        if resp.drag_stopped() {
            // Usa a última posição guardada: o ponteiro pode já ter saído no quadro da soltura.
            let alvo = carteira_em(arraste.pos);
            self.arraste = None;
            let resultado = self.ocupacao.soltar(aluno, alvo);
            self.aplicar(resultado);
        }
    }

    fn tratar_teclado(
        &mut self,
        ui: &egui::Ui,
        resp: &egui::Response,
        aluno: IdAluno,
        layout: &LayoutSala,
    ) {
        // Perdeu o foco (Tab, clique fora): a escolha acaba.
        if self.escolha_de(aluno).is_some() && !resp.has_focus() {
            self.escolha = None;
            self.aviso = None;
        }

        if resp.clicked() {
            resp.request_focus();
            match self.escolha_de(aluno) {
                Some(escolha) => {
                    let resultado = self.ocupacao.confirmar(&escolha);
                    if resultado.is_ok() {
                        self.encerrar_escolha(ui, resp.id);
                    }
                    self.aplicar(resultado);
                }
                None => {
                    let escolha = self.ocupacao.iniciar_escolha(aluno);
                    self.anunciar_escolha(escolha);
                }
            }
        }

        if !resp.has_focus() {
            return;
        }
        let tecla = |k: Key| ui.input(|i| i.key_pressed(k));
        if let Some(escolha) = self.escolha_de(aluno) {
            // As setas e o Esc ficam com o avatar, para o foco não pular para outro widget.
            let filtro = EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                tab: false,
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, filtro));
            let direcao = [
                (Key::ArrowUp, Direcao::Cima),
                (Key::ArrowDown, Direcao::Baixo),
                (Key::ArrowLeft, Direcao::Esquerda),
                (Key::ArrowRight, Direcao::Direita),
            ]
            .into_iter()
            .find(|(k, _)| tecla(*k))
            .map(|(_, d)| d);
            if let Some(d) = direcao {
                self.anunciar_escolha(Some(escolha.mover(&layout.grade, d)));
            } else if tecla(Key::Escape) {
                self.encerrar_escolha(ui, resp.id);
            }
        } else if tecla(Key::L) || tecla(Key::Backspace) {
            let resultado = self.ocupacao.levantar(aluno).map(|e| vec![e]);
            self.aplicar(resultado);
        }
    }
}

/// O aluno em foco na `ocupacao` (se o foco não achar ninguém, o 1º da turma); livre para não tomar `self` inteiro.
fn aluno_em_foco<'a>(ocupacao: &'a Ocupacao, foco: &AlunoEmFoco) -> &'a Aluno {
    ocupacao
        .aluno(foco.id())
        .or_else(|| ocupacao.alunos().first())
        .expect("a turma tem ao menos um aluno")
}
