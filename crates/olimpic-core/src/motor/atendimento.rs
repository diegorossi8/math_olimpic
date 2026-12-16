//! Atendimento: o que acontece entre o professor parar numa pergunta e o aluno seguir a aula. Cuida da pergunta
//! ativa (tentativas, feedback, foco), do registro da aula, do domínio dos itens de saída e do caderno de erros.
//! Máquina de estados pura: a data de hoje entra como parâmetro e todo texto mostrado ao aluno nasce aqui.
//!
//! # Regras (conferidas pelos testes deste arquivo e de `regencia.rs`)
//!
//! 1. **Tentativas:** itens de `saida` valem na 1ª tentativa ([`TENTATIVAS_SAIDA`]); os demais usos têm
//!    [`TENTATIVAS_PADRAO`]. Entre uma tentativa e outra o aluno vê o diagnóstico e a reação do professor, mas **não**
//!    a resposta certa. Entrada inválida (vazia, "abc", "1/0") e resposta repetida (a mesma letra ou o mesmo número já
//!    tentado) **não** gastam tentativa: mostram uma mensagem e o campo volta a ter o foco. Na múltipla escolha, a
//!    letra já tentada fica desabilitada.
//! 2. **Avaliação:** ver [`crate::avaliacao::avaliar`]. Resposta errada sem erro ligado é um erro **emergente**
//!    (*shēngchéng*, metodologia 2.4): o feedback e o caderno dizem "erro não previsto pela aula".
//! 3. **Feedback:** título [`TITULO_CORRETO`], [`TITULO_AINDA_NAO`] (errou e ainda tem tentativa) ou
//!    [`TITULO_ENCERRADA`] (errou e a pergunta se encerrou). Linhas, nesta ordem e só quando cabem: "Sua resposta",
//!    o diagnóstico (tipo, descrição e origem; ou o do erro emergente), "Você tem mais 1 tentativa.", "A resposta
//!    certa é …" (só encerrada e errada), a explicação (só encerrada), "Esta questão foi para o seu caderno de erros."
//!    (depois de um erro) e a linha de revisão (regra 7). A **fala** do professor (legenda e voz) é
//!    "Isso mesmo! {explicação}" no acerto, a `reacao` do erro previsto, ou [`fala_erro_emergente`].
//! 4. **O erro e o quadro (2.4):** o quadro planejado **não** muda no meio da aula (regra 10 do motor e 4.2). O erro
//!    vira a reação do professor na legenda e na voz e o diagnóstico no painel. A aula de comentário é do item 13.
//! 5. **Registro da aula:** a cada [`Atendimento::iniciar_aula`], um [`RegistroAula`] novo. Para cada pergunta vale o
//!    **primeiro desfecho** ([`Desfecho`]); refazer depois de "Voltar etapa" mostra feedback de novo, mas não muda o
//!    registro nem duplica o caderno. "Pular pergunta" registra `Pulada` (ou `Errou`, se já houve tentativa errada) e
//!    não cria entrada no caderno. Sair de uma pergunta com tentativa errada e sem desfecho (voltar ou avançar etapa)
//!    também registra `Errou`; sair sem ter tentado não registra nada (o item de saída fica incompleto).
//! 6. **Domínio (itens de saída):** [`Dominio::Alcancado`] se `acertos × `[`DOMINIO_DEN`]` ≥ total × `[`DOMINIO_NUM`];
//!    `NaoAlcancado` se todos os itens de saída têm desfecho e a conta não fecha; `Incompleto` se algum item de saída
//!    ficou sem desfecho. Depois do resumo dos itens de saída vem uma linha por uso de pergunta da aula.
//! 7. **Caderno de erros:** uma entrada por (aluno, aula, pergunta), criada no **primeiro** erro da pergunta (mesmo que
//!    o aluno acerte na 2ª tentativa: "todo erro é registrado"). Um novo erro na mesma pergunta, ao refazê-la,
//!    reinicia a agenda ([`CadernoErros::registrar_erro`]). As questões erradas de uma prova (simulado ou treino)
//!    entram pelo mesmo caminho, de uma vez, em [`Atendimento::registrar_erros`]. **Neste item**, acertar na 1ª
//!    tentativa uma pergunta que está no caderno **e vencida** conta como revisão certa; acerto antes do vencimento
//!    não muda nada. A tela de revisão usa `caderno::revisao` e [`Atendimento::revisar`] (via `Regencia::revisar`),
//!    que só aplica a página vencida em `hoje`.
//! 8. **Data:** [`Data`], injetada.
//! 9. **Persistência:** o app grava o caderno quando [`Atendimento::tomar_caderno_mudou`] diz que ele mudou.
//! 10. **Foco:** [`Atendimento::tomar_foco`] diz onde o foco do teclado deve cair: o campo numérico quando o motor
//!     chega à pergunta **andando** (e não por salto: voltar ou avançar etapa), depois de uma entrada inválida ou
//!     repetida e depois de uma tentativa errada; "Seguir a aula" quando a pergunta se encerra.
//! 11. **Caderno aberto:** [`Atendimento::caderno_aberto`] diz se o aluno está vendo o caderno.
//! 12. **Painel (prioridade):** caderno aberto, senão pergunta ativa, senão resumo da aula concluída, senão nada.
//! 13. **Fechar o resumo:** [`Atendimento::fechar_resumo`] esconde o resumo (botão [`ROTULO_FECHAR_RESUMO`]), para o
//!     painel não cobrir as carteiras com a aula concluída. Uma aula nova, ou o motor chegar a um passo, o reabre.
//! 14. **Rascunho:** ver [`crate::rascunho`]. Nasce em `chegou`, morre em `saiu`, nunca entra em `avaliar`, no
//!     feedback, no registro nem no caderno. Aberto ou fechado é preferência da aula ([`Atendimento::rascunho_aberto`]):
//!     começa fechado e uma aula nova o fecha.
//! 15. **Conclusão:** [`Atendimento::conclusao`] monta a [`AulaConcluida`] da trilha a partir de [`Atendimento::saida`]
//!     (a mesma conta do resumo). A 1ª desde `iniciar_aula` é `nova_tentativa`; voltar etapa e concluir de novo não.

use super::Posicao;
use crate::alunos::IdAluno;
use crate::aula::{Aula, ErroPrevisto, Letra, Passo, Pergunta, Resposta, TipoErro, UsoPergunta};
use crate::avaliacao::{
    self, ErroEntrada, PERGUNTA_ERRO_EMERGENTE, RespostaDada, TENTATIVAS_SAIDA, avaliar,
    ler_resposta_numerica, resposta_certa, rotulo_alternativa, texto_diagnostico,
};
use crate::caderno::{
    CadernoErros, ChaveCaderno, EntradaCaderno, NovoErro, Revisada, Revisao, linha_da_revisao,
};
use crate::data::Data;
use crate::rascunho::Rascunho;
use crate::trilha::AulaConcluida;

/// Título do feedback de uma resposta certa.
pub const TITULO_CORRETO: &str = "Correto!";
/// Título do feedback de uma resposta errada com tentativa sobrando.
pub const TITULO_AINDA_NAO: &str = "Ainda não.";
/// Título do feedback de uma resposta errada que encerrou a pergunta.
pub const TITULO_ENCERRADA: &str = "Não foi desta vez.";
/// Fala do professor diante de um erro que a aula não previu.
pub fn fala_erro_emergente() -> String {
    format!("{TITULO_AINDA_NAO} {PERGUNTA_ERRO_EMERGENTE}")
}
/// Fala do professor diante de um acerto: "Isso mesmo!" e a explicação da pergunta.
pub fn fala_acerto(p: &Pergunta) -> String {
    format!("Isso mesmo! {}", p.explicacao)
}
/// Todos os textos que a legenda pode mostrar numa aula, fora o enunciado da pergunta (que o painel mostra por
/// inteiro): as falas dos passos, a `reacao` de cada erro previsto, a fala do acerto de cada pergunta e a fala do erro
/// emergente. Serve para conferir que cada um cabe na faixa da legenda.
pub fn textos_da_legenda(aula: &Aula) -> Vec<String> {
    let falas = aula.passos().filter_map(|(.., passo)| match passo {
        Passo::Fala(t) => Some(t.clone()),
        _ => None,
    });
    let reacoes = aula.erros_previstos.iter().map(|e| e.reacao.clone());
    let acertos = aula.perguntas().map(|(.., p)| fala_acerto(p));
    falas
        .chain(reacoes)
        .chain(acertos)
        .chain(std::iter::once(fala_erro_emergente()))
        .collect()
}

/// Tudo o que a voz pode dizer numa aula: os textos da legenda ([`textos_da_legenda`]) e os enunciados das perguntas.
pub fn textos_falados(aula: &Aula) -> Vec<String> {
    let enunciados = aula.perguntas().map(|(.., p)| p.enunciado.clone());
    textos_da_legenda(aula)
        .into_iter()
        .chain(enunciados)
        .collect()
}

/// Aviso de que a questão entrou no caderno.
pub const LINHA_NO_CADERNO: &str = "Esta questão foi para o seu caderno de erros.";
/// Mensagem de uma resposta já tentada (não gasta tentativa).
pub const MENSAGEM_REPETIDA: &str = "Você já tentou essa resposta. Tente outra.";
/// Botão que segue a aula depois da pergunta.
pub const ROTULO_SEGUIR: &str = "Seguir a aula";
/// Botão que confere a resposta numérica.
pub const ROTULO_RESPONDER: &str = "Responder";
/// Título do resumo ao fim da aula.
pub const TITULO_RESUMO: &str = "Resumo da aula";
/// Botão que fecha o resumo ao fim da aula.
pub const ROTULO_FECHAR_RESUMO: &str = "Fechar resumo";
/// Domínio dos itens de saída: `acertos × DOMINIO_DEN ≥ total × DOMINIO_NUM` (2 de cada 3).
pub const DOMINIO_NUM: usize = 2;
pub const DOMINIO_DEN: usize = 3;

/// O que o aluno mandou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntradaAluno {
    Letra(Letra),
    Texto(String),
}

/// Por que uma resposta não foi aceita como tentativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroResposta {
    /// O professor não está numa pergunta.
    SemPergunta,
    /// A pergunta já se encerrou.
    Encerrada,
    /// Letra numa pergunta numérica ou texto numa múltipla escolha.
    Incompativel,
    /// Texto que não é número (ver a mensagem em [`VisaoPergunta::mensagem_entrada`]).
    Entrada(ErroEntrada),
    /// A mesma resposta já foi tentada.
    Repetida,
    /// Sem aula iniciada, ou o passo não é uma pergunta: a resposta é descartada.
    Descartada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SituacaoFeedback {
    Correta,
    TenteDeNovo,
    Encerrada,
}

/// A resposta do atendimento a uma tentativa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feedback {
    pub situacao: SituacaoFeedback,
    pub titulo: String,
    pub linhas: Vec<String>,
    /// Fala do professor (legenda e voz).
    pub fala: String,
    /// Id do erro previsto ligado à resposta.
    pub erro: Option<String>,
    pub tipo: Option<TipoErro>,
    pub tentativas_restantes: u8,
}

/// O que aconteceu com uma pergunta (o primeiro desfecho vale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desfecho {
    Acertou { tentativa: u8 },
    Errou,
    Pulada,
}

/// Os desfechos de uma aula de um aluno, na ordem em que aconteceram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroAula {
    pub aluno: String,
    /// O id do aluno da aula (regra R1).
    pub aluno_id: Option<IdAluno>,
    pub resultados: Vec<(String, UsoPergunta, Desfecho)>,
}

impl RegistroAula {
    fn desfecho(&self, pergunta: &str) -> Option<Desfecho> {
        self.resultados
            .iter()
            .find(|(id, ..)| id == pergunta)
            .map(|(_, _, d)| *d)
    }

    /// Anota o desfecho se a pergunta ainda não tem um (regra 5).
    fn anotar(&mut self, pergunta: &str, uso: UsoPergunta, desfecho: Desfecho) {
        if self.desfecho(pergunta).is_none() {
            self.resultados.push((pergunta.to_string(), uso, desfecho));
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dominio {
    Alcancado,
    NaoAlcancado,
    Incompleto,
}

/// O resumo ao fim da aula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoAula {
    pub linhas: Vec<String>,
    pub dominio: Dominio,
}

/// Os itens de saída de uma aula contra o registro: a conta do domínio (regra 6), sem texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaidaDaAula {
    pub acertos: usize,
    pub respondidos: usize,
    pub total: usize,
    pub dominio: Dominio,
}

/// Onde o foco do teclado deve cair (regra 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foco {
    Entrada,
    Seguir,
}

/// Uma alternativa da múltipla escolha, pronta para virar botão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotaoAlternativa {
    pub letra: Letra,
    /// "A) 10".
    pub rotulo: String,
    /// "Tecla 1".
    pub dica: String,
    pub habilitado: bool,
}

impl BotaoAlternativa {
    /// O botão da alternativa `letra` com o `texto` dela: rótulo "A) 10" e dica "Tecla 1". Fonte única, da aula e da
    /// sala de prova.
    pub fn novo(letra: Letra, texto: &str, habilitado: bool) -> Self {
        Self {
            letra,
            rotulo: rotulo_alternativa(letra, texto),
            dica: format!("Tecla {}", letra.tecla()),
            habilitado,
        }
    }
}

/// O campo da resposta numérica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoNumerica {
    pub unidade: Option<String>,
    pub dica: String,
    pub rotulo_responder: &'static str,
}

/// O painel da pergunta ativa, todo em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoPergunta {
    /// "Item de saída 2 de 3 · vale só a 1ª tentativa", "Variação 1 de 4", "Prática (nível base)"...
    pub cabecalho: String,
    pub enunciado: String,
    /// "Tentativa 1 de 2"; `None` com a pergunta encerrada.
    pub tentativa: Option<String>,
    /// Vazio com a pergunta encerrada ou numérica.
    pub alternativas: Vec<BotaoAlternativa>,
    /// `None` com a pergunta encerrada ou de múltipla escolha.
    pub numerica: Option<VisaoNumerica>,
    pub mensagem_entrada: Option<String>,
    pub feedback: Option<Feedback>,
    /// "Seguir a aula", só com a pergunta encerrada.
    pub rotulo_seguir: Option<&'static str>,
}

/// A pergunta em que o professor parou.
#[derive(Debug, Clone)]
struct PerguntaAtiva {
    posicao: Posicao,
    id: String,
    uso: UsoPergunta,
    tentativas_usadas: u8,
    respostas_tentadas: Vec<RespostaDada>,
    ultima: Option<Feedback>,
    mensagem_entrada: Option<String>,
    encerrada: bool,
    /// O primeiro erro desta passagem já foi para o caderno.
    erro_registrado: bool,
    /// A folha de rascunho: vazia ao chegar, descartada ao sair (regra 14).
    rascunho: Rascunho,
}

/// Lê o que o aluno mandou como resposta a `r` (regra 1): a letra numa múltipla escolha, o texto numa numérica (com a
/// unidade, se houver). Fonte única da aula e da revisão do caderno ([`crate::caderno::revisao`]).
pub fn ler_entrada(r: &Resposta, entrada: &EntradaAluno) -> Result<RespostaDada, ErroResposta> {
    match (r, entrada) {
        (Resposta::MultiplaEscolha(_), EntradaAluno::Letra(letra)) => {
            Ok(RespostaDada::Alternativa(*letra))
        }
        (Resposta::Numerica(n), EntradaAluno::Texto(texto)) => {
            ler_resposta_numerica(texto, n.unidade.as_deref())
                .map(|valor| RespostaDada::Numero {
                    valor,
                    texto: texto.clone(),
                })
                .map_err(ErroResposta::Entrada)
        }
        _ => Err(ErroResposta::Incompativel),
    }
}

/// A mensagem para o aluno quando [`ler_entrada`] recusou `entrada` por texto inválido (vazio, "abc", "1/0"); `None`
/// nos outros erros. Fonte única da aula e da revisão.
pub fn mensagem_da_entrada(entrada: &EntradaAluno, erro: &ErroResposta) -> Option<String> {
    let (ErroResposta::Entrada(e), EntradaAluno::Texto(texto)) = (erro, entrada) else {
        return None;
    };
    Some(e.mensagem(texto))
}

/// "Sua resposta: …", a primeira linha do retorno a uma resposta (aula e revisão).
pub fn linha_sua_resposta(resposta: &str) -> String {
    format!("Sua resposta: {resposta}")
}

/// "A resposta certa é …." (aula e revisão).
pub fn linha_resposta_certa(certa: &str) -> String {
    format!("A resposta certa é {certa}.")
}

/// Os controles de uma pergunta aberta: os botões das alternativas (a letra já em `tentadas` fica desabilitada) ou o
/// campo numérico. Fonte única da aula e da revisão do caderno.
pub fn controles_da_resposta(
    r: &Resposta,
    tentadas: &[RespostaDada],
) -> (Vec<BotaoAlternativa>, Option<VisaoNumerica>) {
    match r {
        Resposta::MultiplaEscolha(mc) => (
            Letra::TODAS
                .iter()
                .zip(&mc.alternativas)
                .map(|(letra, alt)| {
                    BotaoAlternativa::novo(
                        *letra,
                        &alt.texto,
                        !tentadas.contains(&RespostaDada::Alternativa(*letra)),
                    )
                })
                .collect(),
            None,
        ),
        Resposta::Numerica(n) => (
            Vec::new(),
            Some(VisaoNumerica {
                unidade: n.unidade.clone(),
                dica: avaliacao::dica_entrada(),
                rotulo_responder: ROTULO_RESPONDER,
            }),
        ),
    }
}

/// As respostas são a mesma: a mesma letra ou o mesmo número (o texto digitado não importa).
fn mesma_resposta(a: &RespostaDada, b: &RespostaDada) -> bool {
    match (a, b) {
        (RespostaDada::Alternativa(x), RespostaDada::Alternativa(y)) => x == y,
        (RespostaDada::Numero { valor: x, .. }, RespostaDada::Numero { valor: y, .. }) => x == y,
        _ => false,
    }
}

/// O atendimento do aluno.
#[derive(Debug, Clone)]
pub struct Atendimento {
    caderno: CadernoErros,
    registro: Option<RegistroAula>,
    pergunta: Option<PerguntaAtiva>,
    caderno_aberto: bool,
    /// Preferência da aula: o aluno deixou o rascunho aberto (regra 14).
    rascunho_aberto: bool,
    resumo_fechado: bool,
    /// Conclusões entregues desde `iniciar_aula` (a 1ª é uma tentativa nova; as outras, não: regra 15).
    conclusoes: u32,
    foco: Option<Foco>,
    caderno_mudou: bool,
}

impl Atendimento {
    /// Um atendimento com o caderno que o app leu do navegador.
    pub fn novo(caderno: CadernoErros) -> Atendimento {
        Atendimento {
            caderno,
            registro: None,
            pergunta: None,
            caderno_aberto: false,
            rascunho_aberto: false,
            resumo_fechado: false,
            conclusoes: 0,
            foco: None,
            caderno_mudou: false,
        }
    }

    pub fn caderno(&self) -> &CadernoErros {
        &self.caderno
    }

    /// O caderno mudou desde a última vez que isto foi chamado (o app o grava).
    pub fn tomar_caderno_mudou(&mut self) -> bool {
        std::mem::take(&mut self.caderno_mudou)
    }

    /// Registra no caderno os erros de uma prova entregue (já montados pelo core: [`crate::caderno::provas`]). Liga o
    /// aviso de "o caderno mudou" se há algum; devolve quantos entraram.
    pub fn registrar_erros(&mut self, erros: Vec<NovoErro>, hoje: Data) -> usize {
        let n = erros.len();
        for e in erros {
            self.caderno.registrar_erro(e, hoje);
        }
        self.caderno_mudou |= n > 0;
        n
    }

    /// Onde o foco deve cair agora, uma vez só.
    pub fn tomar_foco(&mut self) -> Option<Foco> {
        self.foco.take()
    }

    pub fn caderno_aberto(&self) -> bool {
        self.caderno_aberto
    }

    pub fn definir_caderno_aberto(&mut self, aberto: bool) {
        self.caderno_aberto = aberto;
    }

    /// O rascunho está aberto (preferência da aula; só aparece com pergunta ativa e o caderno fechado).
    pub fn rascunho_aberto(&self) -> bool {
        self.rascunho_aberto
    }

    /// O rascunho da pergunta ativa (`Some` com pergunta ativa, aberto ou não).
    pub fn rascunho(&self) -> Option<&Rascunho> {
        self.pergunta.as_ref().map(|p| &p.rascunho)
    }

    /// O rascunho existe para o aluno agora: há pergunta ativa e o caderno está fechado. Vale para o botão de
    /// abrir/fechar e para [`Atendimento::alternar_rascunho`].
    pub fn pode_alternar_rascunho(&self) -> bool {
        self.pergunta.is_some() && !self.caderno_aberto
    }

    /// O rascunho está na tela: aberto e [`Atendimento::pode_alternar_rascunho`].
    fn rascunho_mostrado(&self) -> bool {
        self.rascunho_aberto && self.pode_alternar_rascunho()
    }

    /// O rascunho que o aluno está vendo: aberto, com pergunta ativa e o caderno fechado.
    pub fn rascunho_visivel(&self) -> Option<&Rascunho> {
        self.rascunho_mostrado().then(|| self.rascunho()).flatten()
    }

    /// Abre ou fecha o rascunho. Só age quando [`Atendimento::pode_alternar_rascunho`].
    pub fn alternar_rascunho(&mut self) {
        if self.pode_alternar_rascunho() {
            self.rascunho_aberto = !self.rascunho_aberto;
        }
    }

    /// O rascunho para mexer: só quando ele está visível.
    pub(crate) fn rascunho_em_uso(&mut self) -> Option<&mut Rascunho> {
        if self.rascunho_mostrado() {
            self.pergunta.as_mut().map(|p| &mut p.rascunho)
        } else {
            None
        }
    }

    /// O aluno fecha o resumo da aula (regra 13).
    pub fn fechar_resumo(&mut self) {
        self.resumo_fechado = true;
    }

    /// O professor está numa pergunta (encerrada ou não).
    pub fn tem_pergunta(&self) -> bool {
        self.pergunta.is_some()
    }

    /// Onde está a pergunta ativa, se há.
    pub fn posicao_pergunta(&self) -> Option<Posicao> {
        self.pergunta.as_ref().map(|p| p.posicao)
    }

    /// A pergunta ativa já se encerrou.
    pub fn encerrada(&self) -> bool {
        self.pergunta.as_ref().is_some_and(|p| p.encerrada)
    }

    pub fn registro(&self) -> Option<&RegistroAula> {
        self.registro.as_ref()
    }

    /// A fala do professor para o último feedback da pergunta ativa.
    pub fn fala(&self) -> Option<&str> {
        self.pergunta
            .as_ref()?
            .ultima
            .as_ref()
            .map(|f| f.fala.as_str())
    }

    /// Começa uma aula de `aluno` (de nome `nome` hoje): registro novo e nenhuma pergunta ativa.
    pub fn iniciar_aula(&mut self, aluno: IdAluno, nome: &str) {
        self.registro = Some(RegistroAula {
            aluno: nome.to_string(),
            aluno_id: Some(aluno),
            resultados: Vec::new(),
        });
        self.pergunta = None;
        self.rascunho_aberto = false;
        self.resumo_fechado = false;
        self.conclusoes = 0;
        self.foco = None;
    }

    /// Termina a aula: o caderno fica, o registro e a pergunta vão embora.
    pub fn encerrar_aula(&mut self) {
        self.saiu();
        self.registro = None;
        self.foco = None;
    }

    /// O motor chegou ao passo `posicao`. Numa pergunta, cria a pergunta ativa; `por_salto` é voltar ou avançar etapa
    /// (e então o campo numérico não rouba o foco).
    pub fn chegou(&mut self, posicao: Posicao, aula: &Aula, por_salto: bool) {
        self.saiu();
        self.resumo_fechado = false;
        let Some(Passo::Pergunta(p)) = posicao.passo(aula) else {
            return;
        };
        self.pergunta = Some(PerguntaAtiva {
            posicao,
            id: p.id.clone(),
            uso: p.uso,
            tentativas_usadas: 0,
            respostas_tentadas: Vec::new(),
            ultima: None,
            mensagem_entrada: None,
            encerrada: false,
            erro_registrado: false,
            rascunho: Rascunho::novo(),
        });
        if matches!(p.resposta, Resposta::Numerica(_)) && !por_salto {
            self.foco = Some(Foco::Entrada);
        }
    }

    /// O motor saiu da pergunta. Com tentativa errada e sem desfecho, registra `Errou` (regra 5).
    pub fn saiu(&mut self) {
        let Some(ativa) = self.pergunta.take() else {
            return;
        };
        self.foco = None;
        if ativa.tentativas_usadas > 0
            && let Some(registro) = self.registro.as_mut()
        {
            registro.anotar(&ativa.id, ativa.uso, Desfecho::Errou);
        }
    }

    /// "Pular pergunta": sem tentativa, registra `Pulada` (regra 5). Quem segue a aula é o motor.
    pub fn pular(&mut self) {
        let (Some(ativa), Some(registro)) = (self.pergunta.as_ref(), self.registro.as_mut()) else {
            return;
        };
        if ativa.tentativas_usadas == 0 {
            registro.anotar(&ativa.id, ativa.uso, Desfecho::Pulada);
        }
    }

    /// Confere uma tentativa do aluno (regras 1, 2, 3, 5 e 7) e devolve o feedback.
    pub fn responder(
        &mut self,
        aula: &Aula,
        entrada: EntradaAluno,
        hoje: Data,
    ) -> Result<&Feedback, ErroResposta> {
        let mut ativa = self.pergunta.take().ok_or(ErroResposta::SemPergunta)?;
        let resultado = self.tentar(&mut ativa, aula, entrada, hoje);
        self.pergunta = Some(ativa);
        resultado?;
        self.pergunta
            .as_ref()
            .and_then(|a| a.ultima.as_ref())
            .ok_or(ErroResposta::Descartada)
    }

    fn tentar(
        &mut self,
        ativa: &mut PerguntaAtiva,
        aula: &Aula,
        entrada: EntradaAluno,
        hoje: Data,
    ) -> Result<(), ErroResposta> {
        if ativa.encerrada {
            return Err(ErroResposta::Encerrada);
        }
        let (aluno, aluno_id) = self
            .registro
            .as_ref()
            .map(|r| (r.aluno.clone(), r.aluno_id))
            .ok_or(ErroResposta::Descartada)?;
        let Some(Passo::Pergunta(p)) = ativa.posicao.passo(aula) else {
            return Err(ErroResposta::Descartada);
        };
        let dada = ler_entrada(&p.resposta, &entrada).inspect_err(|e| {
            if let Some(m) = mensagem_da_entrada(&entrada, e) {
                ativa.mensagem_entrada = Some(m);
                self.foco = Some(Foco::Entrada);
            }
        })?;
        if ativa
            .respostas_tentadas
            .iter()
            .any(|t| mesma_resposta(t, &dada))
        {
            ativa.mensagem_entrada = Some(MENSAGEM_REPETIDA.to_string());
            if matches!(p.resposta, Resposta::Numerica(_)) {
                self.foco = Some(Foco::Entrada);
            }
            return Err(ErroResposta::Repetida);
        }
        let avaliacao = avaliar(aula, p, &dada).map_err(|_| ErroResposta::Incompativel)?;

        ativa.mensagem_entrada = None;
        ativa.tentativas_usadas += 1;
        ativa.respostas_tentadas.push(dada.clone());
        let total = avaliacao::tentativas(p.uso);
        let restantes = total.saturating_sub(ativa.tentativas_usadas);
        let encerra = avaliacao.correta || restantes == 0;
        ativa.encerrada = encerra;

        // A página do aluno nesta pergunta, com a assinatura que ela já tem (regra R3); sem página, a chave exata nova.
        let chave = aluno_id
            .and_then(|id| self.caderno.pagina_de(id, &aula.id, &p.id))
            .map_or_else(
                || ChaveCaderno {
                    aluno: aluno.clone(),
                    aluno_id,
                    aula_id: aula.id.clone(),
                    pergunta_id: p.id.clone(),
                },
                EntradaCaderno::chave,
            );
        let mut linha_revisao = None;
        if avaliacao.correta {
            if let Some(registro) = self.registro.as_mut() {
                registro.anotar(
                    &p.id,
                    p.uso,
                    Desfecho::Acertou {
                        tentativa: ativa.tentativas_usadas,
                    },
                );
            }
            if ativa.tentativas_usadas == 1
                && self.caderno.vencida(&chave, hoje)
                && let Some(rev) = self.caderno.registrar_revisao(&chave, true, hoje)
            {
                self.caderno_mudou = true;
                linha_revisao = Some(linha_da_revisao(rev));
            }
        } else {
            if !ativa.erro_registrado {
                self.caderno.registrar_erro(
                    novo_erro(&aluno, aluno_id, aula, p, &dada, avaliacao.erro),
                    hoje,
                );
                ativa.erro_registrado = true;
                self.caderno_mudou = true;
            }
            if encerra && let Some(registro) = self.registro.as_mut() {
                registro.anotar(&p.id, p.uso, Desfecho::Errou);
            }
        }

        ativa.ultima = Some(montar_feedback(
            p,
            &dada,
            avaliacao.correta,
            avaliacao.erro,
            restantes,
            encerra,
            ativa.erro_registrado,
            linha_revisao,
        ));
        self.foco = if encerra {
            Some(Foco::Seguir)
        } else if matches!(p.resposta, Resposta::Numerica(_)) {
            Some(Foco::Entrada)
        } else {
            None
        };
        Ok(())
    }

    /// Aplica ao caderno o resultado de uma revisão feita na tela de revisão (regra 7): é
    /// [`CadernoErros::registrar_revisao`] e, se a página está ativa **e vence em `hoje`**, liga o aviso de "o caderno
    /// mudou". Página que já foi revista de passagem na aula (e por isso não vence mais) devolve `None`: a agenda não
    /// anda duas vezes no mesmo dia.
    pub fn revisar(&mut self, revisada: &Revisada, hoje: Data) -> Option<Revisao> {
        if !self.caderno.vencida(&revisada.chave, hoje) {
            return None;
        }
        let rev = self
            .caderno
            .registrar_revisao(&revisada.chave, revisada.acertou, hoje)?;
        self.caderno_mudou = true;
        Some(rev)
    }

    /// O painel da pergunta ativa (regra 12); `None` sem pergunta.
    pub fn visao_pergunta(&self, aula: &Aula) -> Option<VisaoPergunta> {
        let ativa = self.pergunta.as_ref()?;
        let Some(Passo::Pergunta(p)) = ativa.posicao.passo(aula) else {
            return None;
        };
        let total = avaliacao::tentativas(p.uso);
        let encerrada = ativa.encerrada;
        let (alternativas, numerica) = if encerrada {
            (Vec::new(), None)
        } else {
            controles_da_resposta(&p.resposta, &ativa.respostas_tentadas)
        };
        Some(VisaoPergunta {
            cabecalho: cabecalho(aula, p),
            enunciado: p.enunciado.clone(),
            tentativa: (!encerrada).then(|| {
                format!(
                    "Tentativa {} de {total}",
                    (ativa.tentativas_usadas + 1).min(total)
                )
            }),
            alternativas,
            numerica,
            mensagem_entrada: ativa.mensagem_entrada.clone(),
            feedback: ativa.ultima.clone(),
            rotulo_seguir: encerrada.then_some(ROTULO_SEGUIR),
        })
    }

    /// Os itens de saída da aula de `aula` contra o registro (regras 5 e 6); `None` sem aula iniciada. Lugar único
    /// desta conta: o resumo e a conclusão da trilha usam esta função. Não depende de o resumo estar fechado.
    pub fn saida(&self, aula: &Aula) -> Option<SaidaDaAula> {
        let registro = self.registro.as_ref()?;
        let saida: Vec<&Pergunta> = aula
            .perguntas()
            .map(|(_, _, p)| p)
            .filter(|p| p.uso == UsoPergunta::Saida)
            .collect();
        let total = saida.len();
        let acertos = saida
            .iter()
            .filter(|p| matches!(registro.desfecho(&p.id), Some(Desfecho::Acertou { .. })))
            .count();
        let respondidos = saida
            .iter()
            .filter(|p| registro.desfecho(&p.id).is_some())
            .count();
        let dominio = if total == 0 {
            Dominio::Incompleto
        } else if acertos * DOMINIO_DEN >= total * DOMINIO_NUM {
            Dominio::Alcancado
        } else if respondidos == total {
            Dominio::NaoAlcancado
        } else {
            Dominio::Incompleto
        };
        Some(SaidaDaAula {
            acertos,
            respondidos,
            total,
            dominio,
        })
    }

    /// A conclusão da aula para a trilha (regra 15): o aluno do registro e o resultado dos itens de saída. `None` sem
    /// aula iniciada. A 1ª chamada desde [`Atendimento::iniciar_aula`] é uma tentativa nova; as seguintes (voltar etapa
    /// e concluir de novo) não.
    pub fn conclusao(&mut self, aula: &Aula) -> Option<AulaConcluida> {
        let saida = self.saida(aula)?;
        let registro = self.registro.as_ref()?;
        let (aluno, aluno_id) = (registro.aluno.clone(), registro.aluno_id);
        let nova_tentativa = self.conclusoes == 0;
        self.conclusoes += 1;
        Some(AulaConcluida {
            aluno,
            aluno_id,
            aula_id: aula.id.clone(),
            acertos: saida.acertos as u32,
            total: saida.total as u32,
            dominio: saida.dominio,
            nova_tentativa,
        })
    }

    /// O resumo da aula (regra 6); `None` sem aula iniciada ou com o resumo fechado. Quem o mostra é o painel, com a
    /// aula concluída.
    pub fn resumo(&self, aula: &Aula) -> Option<ResumoAula> {
        if self.resumo_fechado {
            return None;
        }
        let registro = self.registro.as_ref()?;
        let desfecho_de = |id: &str| registro.desfecho(id);
        let SaidaDaAula {
            acertos,
            respondidos,
            total,
            dominio,
        } = self.saida(aula)?;
        let mut linhas = match dominio {
            _ if total == 0 => Vec::new(),
            Dominio::Alcancado => vec![format!(
                "Itens de saída: {acertos} de {total} certos — domínio alcançado."
            )],
            Dominio::NaoAlcancado => vec![format!(
                "Itens de saída: {acertos} de {total} certos — ainda não: revise o caderno de erros antes da próxima aula."
            )],
            Dominio::Incompleto => vec![format!(
                "Itens de saída incompletos: {respondidos} de {total} respondidos."
            )],
        };
        for uso in UsoPergunta::TODOS {
            let do_uso: Vec<&Pergunta> = aula
                .perguntas()
                .map(|(_, _, p)| p)
                .filter(|p| p.uso == uso)
                .collect();
            if do_uso.is_empty() {
                continue;
            }
            let certos = do_uso
                .iter()
                .filter(|p| matches!(desfecho_de(&p.id), Some(Desfecho::Acertou { .. })))
                .count();
            linhas.push(format!("{}: {certos} de {}", uso.nome(), do_uso.len()));
        }
        Some(ResumoAula { linhas, dominio })
    }
}

fn novo_erro(
    aluno: &str,
    aluno_id: Option<IdAluno>,
    aula: &Aula,
    p: &Pergunta,
    dada: &RespostaDada,
    erro: Option<&ErroPrevisto>,
) -> NovoErro {
    NovoErro {
        aluno: aluno.to_string(),
        aluno_id,
        aula_id: aula.id.clone(),
        aula_titulo: aula.titulo.clone(),
        aula_topico: aula.topico.clone(),
        pergunta_id: p.id.clone(),
        uso: Some(p.uso),
        enunciado: p.enunciado.clone(),
        resposta_dada: dada.texto(p),
        resposta_certa: resposta_certa(p),
        explicacao: p.explicacao.clone(),
        erro: erro.cloned(),
        ..Default::default()
    }
}

/// Monta o feedback de uma tentativa (regra 3).
#[allow(clippy::too_many_arguments)]
fn montar_feedback(
    p: &Pergunta,
    dada: &RespostaDada,
    correta: bool,
    erro: Option<&ErroPrevisto>,
    restantes: u8,
    encerrada: bool,
    foi_para_o_caderno: bool,
    linha_revisao: Option<String>,
) -> Feedback {
    let (situacao, titulo) = if correta {
        (SituacaoFeedback::Correta, TITULO_CORRETO)
    } else if encerrada {
        (SituacaoFeedback::Encerrada, TITULO_ENCERRADA)
    } else {
        (SituacaoFeedback::TenteDeNovo, TITULO_AINDA_NAO)
    };
    let mut linhas = vec![linha_sua_resposta(&dada.texto(p))];
    if !correta {
        linhas.extend(texto_diagnostico(erro));
        if restantes == 1 {
            linhas.push("Você tem mais 1 tentativa.".to_string());
        } else if restantes > 1 {
            linhas.push(format!("Você tem mais {restantes} tentativas."));
        }
    }
    if encerrada {
        if !correta {
            linhas.push(linha_resposta_certa(&resposta_certa(p)));
        }
        linhas.push(p.explicacao.clone());
    }
    if foi_para_o_caderno {
        linhas.push(LINHA_NO_CADERNO.to_string());
    }
    linhas.extend(linha_revisao);
    let fala = if correta {
        fala_acerto(p)
    } else {
        erro.map_or_else(fala_erro_emergente, |e| e.reacao.clone())
    };
    Feedback {
        situacao,
        titulo: titulo.to_string(),
        linhas,
        fala,
        erro: erro.map(|e| e.id.clone()),
        tipo: erro.map(|e| e.tipo),
        tentativas_restantes: restantes,
    }
}

/// "Item de saída 2 de 3 · vale só a 1ª tentativa", "Variação 1 de 4", "Prática (nível base)",
/// "Pergunta do problema-âncora", "Pergunta de verificação".
fn cabecalho(aula: &Aula, p: &Pergunta) -> String {
    let do_uso: Vec<&Pergunta> = aula
        .perguntas()
        .map(|(_, _, q)| q)
        .filter(|q| q.uso == p.uso)
        .collect();
    let numero = do_uso
        .iter()
        .position(|q| q.id == p.id)
        .map_or(1, |i| i + 1);
    match p.uso {
        UsoPergunta::Saida => format!(
            "{} {numero} de {} · vale só a {}ª tentativa",
            p.uso.nome(),
            do_uso.len(),
            TENTATIVAS_SAIDA
        ),
        UsoPergunta::Variacao => format!("{} {numero} de {}", p.uso.nome(), do_uso.len()),
        UsoPergunta::Pratica => match p.nivel {
            Some(nivel) => format!("{} (nível {})", p.uso.nome(), nivel.nome()),
            None => p.uso.nome().to_string(),
        },
        // Sem repetir o nome seco do uso: "Problema-âncora" é também o título de uma região do quadro.
        UsoPergunta::Verificacao => "Pergunta de verificação".to_string(),
        UsoPergunta::Ancora => "Pergunta do problema-âncora".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caderno::{Leitura, ler_guardado};
    use crate::teste_aux::{dia, minima_aula};

    fn pos(aula: &Aula, id: &str) -> Posicao {
        aula.perguntas()
            .find(|(.., p)| p.id == id)
            .map(|(etapa, passo, _)| Posicao { etapa, passo })
            .unwrap_or_else(|| panic!("sem pergunta {id}"))
    }

    /// Uma aula iniciada para a Ana, com o professor parado em `id`.
    fn em(id: &str) -> (Atendimento, Aula) {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        a.iniciar_aula(IdAluno(1), "Ana");
        a.chegou(pos(&aula, id), &aula, false);
        (a, aula)
    }

    fn numero(a: &mut Atendimento, aula: &Aula, texto: &str, hoje: Data) -> Feedback {
        a.responder(aula, EntradaAluno::Texto(texto.into()), hoje)
            .unwrap_or_else(|e| panic!("`{texto}` deveria ser tentativa: {e:?}"))
            .clone()
    }

    fn letra(a: &mut Atendimento, aula: &Aula, l: Letra, hoje: Data) -> Feedback {
        a.responder(aula, EntradaAluno::Letra(l), hoje)
            .unwrap_or_else(|e| panic!("{l:?} deveria ser tentativa: {e:?}"))
            .clone()
    }

    fn desfecho(a: &Atendimento, id: &str) -> Option<Desfecho> {
        a.registro().and_then(|r| r.desfecho(id))
    }

    #[test]
    fn textos_da_legenda_reunem_falas_reacoes_e_acertos() {
        let aula = minima_aula();
        let textos = textos_da_legenda(&aula);
        let falas = aula
            .passos()
            .filter(|(.., p)| matches!(p, Passo::Fala(_)))
            .count();
        assert_eq!(
            textos.len(),
            falas + aula.erros_previstos.len() + aula.perguntas().count() + 1
        );
        assert!(textos.contains(&"Isso mesmo! 16 ÷ 2 = 8.".to_string()));
        let reacao = &aula.erro_previsto("e-soma-metade").unwrap().reacao;
        assert!(textos.contains(reacao));
        assert!(textos.contains(&fala_erro_emergente()));
        assert!(textos.contains(&"Antes de começar, vamos lembrar de metades.".to_string()));
    }

    #[test]
    fn acerto_na_primeira() {
        let (mut a, aula) = em("r1");
        let f = numero(&mut a, &aula, "8", dia(5));
        assert_eq!(f.situacao, SituacaoFeedback::Correta);
        assert_eq!(f.titulo, "Correto!");
        assert_eq!(f.fala, "Isso mesmo! 16 ÷ 2 = 8.");
        assert_eq!(f.linhas, ["Sua resposta: 8", "16 ÷ 2 = 8."]);
        assert!(a.encerrada());
        assert_eq!(a.caderno().entradas().len(), 0);
        assert!(!a.tomar_caderno_mudou());
        assert_eq!(desfecho(&a, "r1"), Some(Desfecho::Acertou { tentativa: 1 }));
        assert_eq!(a.tomar_foco(), Some(Foco::Seguir));
        assert_eq!(a.tomar_foco(), None);
        assert_eq!(a.fala(), Some("Isso mesmo! 16 ÷ 2 = 8."));
        // Encerrada: não aceita mais respostas.
        assert_eq!(
            a.responder(&aula, EntradaAluno::Texto("8".into()), dia(5)),
            Err(ErroResposta::Encerrada)
        );
    }

    #[test]
    fn erro_previsto_e_segunda_tentativa() {
        let (mut a, aula) = em("a1");
        a.tomar_foco();
        let f = numero(&mut a, &aula, "10", dia(5));
        assert_eq!(f.situacao, SituacaoFeedback::TenteDeNovo);
        assert_eq!(f.titulo, "Ainda não.");
        assert_eq!(
            f.linhas,
            [
                "Sua resposta: 10",
                "Diagnóstico — Conceito: Divide a soma por 2 e acha os dois números iguais",
                "Por quê: Ignora a diferença",
                "Você tem mais 1 tentativa.",
                "Esta questão foi para o seu caderno de erros.",
            ]
        );
        assert_eq!(
            f.fala,
            "Teste 10 e 10: a diferença dá 0, e não 4. Volte ao diagrama."
        );
        assert_eq!(f.erro.as_deref(), Some("e-soma-metade"));
        assert_eq!(f.tipo, Some(TipoErro::Conceito));
        assert_eq!(f.tentativas_restantes, 1);
        assert!(!a.encerrada());
        assert_eq!(a.caderno().entradas().len(), 1);
        assert!(a.tomar_caderno_mudou());
        assert_eq!(a.tomar_foco(), Some(Foco::Entrada));
        assert_eq!(desfecho(&a, "a1"), None);

        let f = numero(&mut a, &aula, "12", dia(5));
        assert_eq!(f.titulo, "Correto!");
        assert_eq!(desfecho(&a, "a1"), Some(Desfecho::Acertou { tentativa: 2 }));
        assert_eq!(a.caderno().entradas().len(), 1);
        assert!(
            f.linhas
                .contains(&"Esta questão foi para o seu caderno de erros.".to_string())
        );
        // O acerto da 2ª tentativa não é revisão: a entrada continua como estava.
        assert_eq!(a.caderno().entradas()[0].acertos_seguidos, 0);
        assert_eq!(a.caderno().entradas()[0].ocorrencias, 1);
    }

    #[test]
    fn duas_erradas_encerram_e_mostram_a_certa() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        let f = numero(&mut a, &aula, "24", dia(5));
        assert_eq!(f.situacao, SituacaoFeedback::Encerrada);
        assert_eq!(f.titulo, "Não foi desta vez.");
        assert_eq!(
            f.linhas,
            [
                "Sua resposta: 24",
                "Diagnóstico — Execução: Responde S + D sem dividir por 2",
                "Por quê: Esquece que as duas barras foram somadas",
                "A resposta certa é 12.",
                "20 − 4 = 16; 16 ÷ 2 = 8 é o menor; o maior é 8 + 4 = 12.",
                "Esta questão foi para o seu caderno de erros.",
            ]
        );
        assert_eq!(f.fala, "Confira: o \"maior\" passou da soma.");
        assert!(a.encerrada());
        assert_eq!(desfecho(&a, "a1"), Some(Desfecho::Errou));
        assert_eq!(a.tomar_foco(), Some(Foco::Seguir));
        // Um só registro no caderno, com o 1º erro.
        assert_eq!(a.caderno().entradas().len(), 1);
        assert_eq!(a.caderno().entradas()[0].resposta_dada, "10");
        assert_eq!(a.caderno().entradas()[0].ocorrencias, 1);
    }

    #[test]
    fn saida_vale_na_primeira() {
        let (mut a, aula) = em("s2");
        let v = a.visao_pergunta(&aula).unwrap();
        assert_eq!(v.cabecalho, "Item de saída 2 de 3 · vale só a 1ª tentativa");
        assert_eq!(v.tentativa.as_deref(), Some("Tentativa 1 de 1"));
        let f = numero(&mut a, &aula, "8", dia(5));
        assert_eq!(f.titulo, "Não foi desta vez.");
        assert_eq!(f.tentativas_restantes, 0);
        assert!(f.linhas.contains(&"A resposta certa é 7.".to_string()));
        assert!(a.encerrada());
        assert_eq!(desfecho(&a, "s2"), Some(Desfecho::Errou));
        assert_eq!(a.caderno().entradas().len(), 1);
    }

    #[test]
    fn entrada_invalida_e_repetida_nao_gastam_tentativa() {
        let (mut a, aula) = em("a1");
        a.tomar_foco();
        for (texto, mensagem) in [
            ("", "Digite a sua resposta."),
            (
                "abc",
                "Não entendi “abc”. Escreva um número como 8, -3, 3/4 ou 0,75.",
            ),
            ("1/0", "Não existe fração com denominador 0."),
        ] {
            let r = a.responder(&aula, EntradaAluno::Texto(texto.into()), dia(5));
            assert!(matches!(r, Err(ErroResposta::Entrada(_))), "{texto}");
            let v = a.visao_pergunta(&aula).unwrap();
            assert_eq!(v.mensagem_entrada.as_deref(), Some(mensagem));
            assert_eq!(v.tentativa.as_deref(), Some("Tentativa 1 de 2"));
            assert_eq!(a.tomar_foco(), Some(Foco::Entrada));
            assert!(a.caderno().entradas().is_empty());
        }
        numero(&mut a, &aula, "10", dia(5));
        a.tomar_foco();
        // O mesmo número, escrito de outro jeito, é repetido e não gasta a última tentativa.
        let r = a.responder(&aula, EntradaAluno::Texto("10,0".into()), dia(5));
        assert_eq!(r, Err(ErroResposta::Repetida));
        let v = a.visao_pergunta(&aula).unwrap();
        assert_eq!(
            v.mensagem_entrada.as_deref(),
            Some("Você já tentou essa resposta. Tente outra.")
        );
        assert_eq!(v.tentativa.as_deref(), Some("Tentativa 2 de 2"));
        assert_eq!(a.tomar_foco(), Some(Foco::Entrada));
        assert!(!a.encerrada());
        // Uma resposta válida limpa a mensagem.
        numero(&mut a, &aula, "12", dia(5));
        assert_eq!(a.visao_pergunta(&aula).unwrap().mensagem_entrada, None);
        // Letra numa numérica é incompatível.
        let (mut b, aula_b) = em("a1");
        assert_eq!(
            b.responder(&aula_b, EntradaAluno::Letra(Letra::A), dia(5)),
            Err(ErroResposta::Incompativel)
        );
    }

    #[test]
    fn letra_tentada_fica_desabilitada() {
        let (mut a, aula) = em("v2");
        let v = a.visao_pergunta(&aula).unwrap();
        assert_eq!(v.cabecalho, "Variação 2 de 4");
        assert!(v.numerica.is_none());
        assert_eq!(v.alternativas.len(), 5);
        assert_eq!(v.alternativas[0].rotulo, "A) 10");
        assert_eq!(v.alternativas[0].dica, "Tecla 1");
        assert_eq!(
            v.alternativas[4].rotulo,
            "E) Não existem dois inteiros assim"
        );
        assert!(v.alternativas.iter().all(|b| b.habilitado));
        assert_eq!(a.tomar_foco(), None);
        letra(&mut a, &aula, Letra::A, dia(5));
        let v = a.visao_pergunta(&aula).unwrap();
        let habilitados: Vec<bool> = v.alternativas.iter().map(|b| b.habilitado).collect();
        assert_eq!(habilitados, [false, true, true, true, true]);
        assert_eq!(
            a.responder(&aula, EntradaAluno::Letra(Letra::A), dia(5)),
            Err(ErroResposta::Repetida)
        );
        assert_eq!(a.tomar_foco(), None, "múltipla escolha não pede foco");
        // Encerrada: as alternativas somem e aparece o botão de seguir.
        letra(&mut a, &aula, Letra::B, dia(5));
        let v = a.visao_pergunta(&aula).unwrap();
        assert!(v.alternativas.is_empty() && v.numerica.is_none());
        assert_eq!(v.rotulo_seguir, Some("Seguir a aula"));
        assert_eq!(v.tentativa, None);
        assert!(v.feedback.is_some());
    }

    #[test]
    fn erro_emergente() {
        let (mut a, aula) = em("a1");
        let f = numero(&mut a, &aula, "11", dia(5));
        assert_eq!(f.erro, None);
        assert_eq!(f.tipo, None);
        assert_eq!(
            f.fala,
            "Ainda não. Em que passo o raciocínio deixou de valer?"
        );
        assert_eq!(
            f.linhas[1],
            "Diagnóstico: erro não previsto pela aula. Em que passo o raciocínio deixou de valer?"
        );
        assert_eq!(f.linhas.len(), 4);
        assert_eq!(a.caderno().entradas()[0].erro, None);
    }

    #[test]
    fn pular_registra_pulada_ou_errou() {
        let (mut a, aula) = em("r1");
        a.pular();
        a.chegou(pos(&aula, "a1"), &aula, false);
        assert_eq!(desfecho(&a, "r1"), Some(Desfecho::Pulada));
        assert!(a.caderno().entradas().is_empty());
        // Com tentativa errada, pular vale `Errou`.
        numero(&mut a, &aula, "10", dia(5));
        a.pular();
        a.chegou(pos(&aula, "v1"), &aula, false);
        assert_eq!(desfecho(&a, "a1"), Some(Desfecho::Errou));
        assert_eq!(a.caderno().entradas().len(), 1);
        // Sem aula iniciada, pular não registra nada.
        let mut b = Atendimento::novo(CadernoErros::default());
        b.pular();
        assert!(b.registro().is_none());
    }

    #[test]
    fn registro_guarda_o_primeiro_desfecho() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        numero(&mut a, &aula, "24", dia(5));
        assert_eq!(desfecho(&a, "a1"), Some(Desfecho::Errou));
        // Sai e refaz (voltar etapa): acerta, mas o desfecho e o caderno não mudam.
        a.saiu();
        a.chegou(pos(&aula, "a1"), &aula, true);
        assert_eq!(a.tomar_foco(), None, "salto não pede foco");
        let f = numero(&mut a, &aula, "12", dia(5));
        assert_eq!(f.titulo, "Correto!");
        assert_eq!(desfecho(&a, "a1"), Some(Desfecho::Errou));
        assert_eq!(a.registro().unwrap().resultados.len(), 1);
        assert_eq!(a.caderno().entradas().len(), 1);
        // Um novo erro na mesma pergunta, ao refazer, reinicia a agenda sem duplicar a entrada.
        a.saiu();
        a.chegou(pos(&aula, "a1"), &aula, true);
        numero(&mut a, &aula, "11", dia(6));
        assert_eq!(a.caderno().entradas().len(), 1);
        assert_eq!(a.caderno().entradas()[0].ocorrencias, 2);
        assert_eq!(a.caderno().entradas()[0].base_agenda, dia(6));
        // Sair com tentativa errada e sem desfecho registra `Errou`; sair sem tentar não registra nada.
        a.saiu();
        a.chegou(pos(&aula, "v1"), &aula, false);
        numero(&mut a, &aula, "99", dia(6));
        a.chegou(pos(&aula, "v3"), &aula, true);
        assert_eq!(desfecho(&a, "v1"), Some(Desfecho::Errou));
        a.chegou(pos(&aula, "s1"), &aula, true);
        assert_eq!(desfecho(&a, "v3"), None);
        // Iniciar outra aula zera o registro e mantém o caderno.
        a.iniciar_aula(IdAluno(2), "Bruno");
        assert!(a.registro().unwrap().resultados.is_empty());
        assert_eq!(a.caderno().entradas().len(), 2);
        assert!(!a.tem_pergunta());
    }

    /// Responde os três itens de saída: `certos[i]` diz se o item i é respondido certo; `None` deixa sem desfecho.
    fn saidas(certos: [Option<bool>; 3]) -> (Atendimento, Aula) {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        a.iniciar_aula(IdAluno(1), "Ana");
        let respostas = [("s1", "18", "0"), ("s2", "7", "0"), ("s3", "", "")];
        for (i, (id, certa, errada)) in respostas.iter().enumerate() {
            let Some(acertou) = certos[i] else {
                continue;
            };
            a.chegou(pos(&aula, id), &aula, false);
            if *id == "s3" {
                letra(
                    &mut a,
                    &aula,
                    if acertou { Letra::A } else { Letra::D },
                    dia(5),
                );
            } else {
                numero(&mut a, &aula, if acertou { certa } else { errada }, dia(5));
            }
        }
        a.saiu();
        (a, aula)
    }

    #[test]
    fn dominio_2_de_3_e_incompleto() {
        let linhas = |a: &Atendimento, aula: &Aula| a.resumo(aula).unwrap().linhas[0].clone();
        let (a, aula) = saidas([Some(true), Some(true), Some(true)]);
        assert_eq!(a.resumo(&aula).unwrap().dominio, Dominio::Alcancado);
        assert_eq!(
            linhas(&a, &aula),
            "Itens de saída: 3 de 3 certos — domínio alcançado."
        );
        let (a, aula) = saidas([Some(true), Some(false), Some(true)]);
        assert_eq!(a.resumo(&aula).unwrap().dominio, Dominio::Alcancado);
        assert_eq!(
            linhas(&a, &aula),
            "Itens de saída: 2 de 3 certos — domínio alcançado."
        );
        let (a, aula) = saidas([Some(false), Some(true), Some(false)]);
        assert_eq!(a.resumo(&aula).unwrap().dominio, Dominio::NaoAlcancado);
        assert_eq!(
            linhas(&a, &aula),
            "Itens de saída: 1 de 3 certos — ainda não: revise o caderno de erros antes da próxima aula."
        );
        let (a, aula) = saidas([Some(true), Some(false), None]);
        assert_eq!(a.resumo(&aula).unwrap().dominio, Dominio::Incompleto);
        assert_eq!(
            linhas(&a, &aula),
            "Itens de saída incompletos: 2 de 3 respondidos."
        );
        // Sem aula iniciada não há resumo.
        assert_eq!(
            Atendimento::novo(CadernoErros::default()).resumo(&aula),
            None
        );
    }

    #[test]
    fn conclusao_com_dominio_e_nova_tentativa() {
        let (mut a, aula) = saidas([Some(true), Some(false), Some(true)]);
        let esperada = |nova_tentativa| AulaConcluida {
            aluno: "Ana".into(),
            aluno_id: Some(IdAluno(1)),
            aula_id: aula.id.clone(),
            acertos: 2,
            total: 3,
            dominio: Dominio::Alcancado,
            nova_tentativa,
        };
        assert_eq!(a.conclusao(&aula), Some(esperada(true)));
        // Voltar etapa e concluir de novo, sem iniciar outra aula: não é tentativa nova.
        assert_eq!(a.conclusao(&aula), Some(esperada(false)));
        // O resumo fechado não muda a conclusão.
        a.fechar_resumo();
        assert_eq!(a.conclusao(&aula), Some(esperada(false)));
        // Uma aula nova zera a contagem.
        a.iniciar_aula(IdAluno(2), "Bruno");
        let c = a.conclusao(&aula).unwrap();
        assert!(c.nova_tentativa);
        assert_eq!((c.aluno.as_str(), c.acertos), ("Bruno", 0));
        assert_eq!(c.dominio, Dominio::Incompleto);
    }

    #[test]
    fn aula_assinada_com_o_id() {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        a.iniciar_aula(IdAluno(4), "Davi");
        a.chegou(pos(&aula, "s1"), &aula, false);
        numero(&mut a, &aula, "0", dia(5));
        let pagina = &a.caderno().entradas()[0];
        assert_eq!(
            (pagina.aluno.as_str(), pagina.aluno_id),
            ("Davi", Some(IdAluno(4)))
        );
        let c = a.conclusao(&aula).expect("aula iniciada");
        assert_eq!((c.aluno.as_str(), c.aluno_id), ("Davi", Some(IdAluno(4))));
    }

    #[test]
    fn conclusao_sem_aula_iniciada_e_none() {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        assert_eq!(a.conclusao(&aula), None);
        assert_eq!(a.saida(&aula), None);
    }

    #[test]
    fn fechar_resumo_esconde_ate_a_proxima_aula() {
        let (mut a, aula) = em("a1");
        assert!(a.resumo(&aula).is_some());
        a.fechar_resumo();
        assert!(a.resumo(&aula).is_none());
        a.iniciar_aula(IdAluno(1), "Ana");
        assert!(a.resumo(&aula).is_some());
    }

    #[test]
    fn resumo_tem_uma_linha_por_uso() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "12", dia(5));
        a.chegou(pos(&aula, "r1"), &aula, false);
        numero(&mut a, &aula, "8", dia(5));
        a.chegou(pos(&aula, "s1"), &aula, false);
        numero(&mut a, &aula, "18", dia(5));
        a.chegou(pos(&aula, "p2"), &aula, false);
        numero(&mut a, &aula, "9", dia(5));
        a.saiu();
        let r = a.resumo(&aula).unwrap();
        assert_eq!(
            r.linhas,
            [
                "Itens de saída incompletos: 1 de 3 respondidos.",
                "Verificação: 1 de 1",
                "Problema-âncora: 1 de 1",
                "Variação: 0 de 4",
                "Item de saída: 1 de 3",
                "Prática: 0 de 3",
            ]
        );
    }

    #[test]
    fn revisao_de_passagem_em_pagina_v1() {
        // A página de Ana foi gravada antes do cadastro: sem `aluno_id` (regra R2).
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        let mut json: serde_json::Value = serde_json::from_str(&a.caderno().para_json()).unwrap();
        assert!(
            json.to_string().contains("aluno_id"),
            "o caderno novo grava o dono"
        );
        for entrada in json["entradas"].as_array_mut().unwrap() {
            entrada.as_object_mut().unwrap().remove("aluno_id");
        }
        let sem_id = json.to_string();
        assert!(!sem_id.contains("aluno_id"), "{sem_id}");
        let Leitura::Lido(caderno) = ler_guardado(Some(&sem_id)) else {
            panic!("o caderno sem aluno_id deve ser legível");
        };
        // O aluno 1 hoje se chama "Marina": o dono da página (R3) é o 1 mesmo assim.
        let mut b = Atendimento::novo(caderno);
        b.iniciar_aula(IdAluno(1), "Marina");
        b.chegou(pos(&aula, "a1"), &aula, false);
        let f = numero(&mut b, &aula, "12", dia(6));
        assert_eq!(
            f.linhas.last().map(String::as_str),
            Some("Revisão do caderno de erros: 1 de 3 acertos seguidos.")
        );
        let entradas = b.caderno().entradas();
        assert_eq!(entradas.len(), 1, "não abre uma segunda página");
        assert_eq!(entradas[0].acertos_seguidos, 1);
        assert_eq!(entradas[0].aluno, "Ana");
        assert_eq!(entradas[0].aluno_id, None);
        assert!(b.tomar_caderno_mudou());
    }

    #[test]
    fn revisao_de_passagem_so_quando_vencida() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        numero(&mut a, &aula, "24", dia(5));
        assert!(a.tomar_caderno_mudou());
        // Mesmo dia: acertar na 1ª tentativa não conta (a entrada vence em 06/12).
        a.saiu();
        a.chegou(pos(&aula, "a1"), &aula, true);
        let f = numero(&mut a, &aula, "12", dia(5));
        assert!(
            f.linhas.iter().all(|l| !l.contains("Revisão")),
            "{:?}",
            f.linhas
        );
        assert_eq!(a.caderno().entradas()[0].acertos_seguidos, 0);
        assert!(!a.tomar_caderno_mudou());
        // No dia seguinte conta.
        a.saiu();
        a.chegou(pos(&aula, "a1"), &aula, true);
        let f = numero(&mut a, &aula, "12", dia(6));
        assert_eq!(
            f.linhas.last().map(String::as_str),
            Some("Revisão do caderno de erros: 1 de 3 acertos seguidos.")
        );
        assert_eq!(a.caderno().entradas()[0].acertos_seguidos, 1);
        assert!(a.tomar_caderno_mudou());
        // Mais duas revisões vencidas: a entrada sai do ciclo.
        // A 2ª revisão vence em 12/12 (+1 semana) e a 3ª em 04/01/2027 (+1 mês).
        let janeiro = Data::civil(2027, 1, 4).unwrap();
        for (i, quando) in [dia(12), janeiro].into_iter().enumerate() {
            a.saiu();
            a.chegou(pos(&aula, "a1"), &aula, true);
            let f = numero(&mut a, &aula, "12", quando);
            if i == 1 {
                assert_eq!(
                    f.linhas.last().map(String::as_str),
                    Some("Esta questão saiu do caderno de erros (3 acertos seguidos).")
                );
            }
        }
        assert_eq!(a.caderno().quantidade_ativas(), 0);
        // Acertar na 2ª tentativa não é revisão, mesmo vencida.
        let (mut b, aula_b) = em("a1");
        numero(&mut b, &aula_b, "10", dia(5));
        numero(&mut b, &aula_b, "12", dia(5));
        b.saiu();
        b.chegou(pos(&aula_b, "a1"), &aula_b, true);
        numero(&mut b, &aula_b, "10", dia(9));
        numero(&mut b, &aula_b, "12", dia(9));
        assert_eq!(b.caderno().entradas()[0].acertos_seguidos, 0);
    }

    #[test]
    fn foco_so_quando_chega_andando() {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        a.iniciar_aula(IdAluno(1), "Ana");
        // Numérica andando: pede o campo.
        a.chegou(pos(&aula, "r1"), &aula, false);
        assert_eq!(a.tomar_foco(), Some(Foco::Entrada));
        assert_eq!(a.tomar_foco(), None);
        // Numérica por salto: não pede.
        a.chegou(pos(&aula, "r1"), &aula, true);
        assert_eq!(a.tomar_foco(), None);
        // Múltipla escolha: nunca pede o campo.
        a.chegou(pos(&aula, "v2"), &aula, false);
        assert_eq!(a.tomar_foco(), None);
        // Sair da pergunta limpa o pedido de foco.
        a.chegou(pos(&aula, "r1"), &aula, false);
        a.saiu();
        assert_eq!(a.tomar_foco(), None);
        // Chegar a um passo que não é pergunta deixa sem pergunta ativa.
        a.chegou(Posicao { etapa: 0, passo: 0 }, &aula, false);
        assert!(!a.tem_pergunta());
        assert!(a.visao_pergunta(&aula).is_none());
        assert_eq!(
            a.responder(&aula, EntradaAluno::Texto("8".into()), dia(5)),
            Err(ErroResposta::SemPergunta)
        );
    }

    #[test]
    fn sem_aula_iniciada_a_resposta_e_descartada() {
        let aula = minima_aula();
        let mut a = Atendimento::novo(CadernoErros::default());
        a.chegou(pos(&aula, "r1"), &aula, false);
        assert_eq!(
            a.responder(&aula, EntradaAluno::Texto("8".into()), dia(5)),
            Err(ErroResposta::Descartada)
        );
        assert!(a.caderno().entradas().is_empty());
    }

    #[test]
    fn cabecalhos_por_uso() {
        let aula = minima_aula();
        let a = |id: &str| {
            let mut a = Atendimento::novo(CadernoErros::default());
            a.iniciar_aula(IdAluno(1), "Ana");
            a.chegou(pos(&aula, id), &aula, false);
            a.visao_pergunta(&aula).unwrap().cabecalho
        };
        assert_eq!(a("r1"), "Pergunta de verificação");
        assert_eq!(a("a1"), "Pergunta do problema-âncora");
        assert_eq!(a("v1"), "Variação 1 de 4");
        assert_eq!(a("s3"), "Item de saída 3 de 3 · vale só a 1ª tentativa");
        assert_eq!(a("p1"), "Prática (nível extensão)");
        assert_eq!(a("p3"), "Prática (nível variação)");
    }

    #[test]
    fn visao_numerica() {
        let (a, aula) = em("r1");
        let v = a.visao_pergunta(&aula).unwrap();
        assert_eq!(v.enunciado, "Quanto é metade de 16?");
        assert!(v.alternativas.is_empty());
        let n = v.numerica.unwrap();
        assert_eq!(n.dica, "ex.: 8, -3, 3/4 ou 0,75");
        assert_eq!(n.rotulo_responder, "Responder");
        assert_eq!(n.unidade, None);
        assert_eq!(v.tentativa.as_deref(), Some("Tentativa 1 de 2"));
        assert_eq!(v.rotulo_seguir, None);
        assert_eq!(v.feedback, None);
    }

    fn erro_de_prova(pergunta: &str) -> NovoErro {
        NovoErro {
            aluno: "Aluno".into(),
            aula_id: "banco".into(),
            pergunta_id: pergunta.into(),
            ..Default::default()
        }
    }

    #[test]
    fn registrar_erros_liga_o_flag() {
        let mut a = Atendimento::novo(CadernoErros::default());
        assert_eq!(
            a.registrar_erros(vec![erro_de_prova("q1"), erro_de_prova("q2")], dia(5)),
            2
        );
        assert_eq!(a.caderno().entradas().len(), 2);
        assert!(a.tomar_caderno_mudou());
        assert!(!a.tomar_caderno_mudou());
        assert_eq!(a.registrar_erros(Vec::new(), dia(5)), 0);
        assert!(!a.tomar_caderno_mudou(), "lista vazia não liga o aviso");
    }

    fn resposta_de(aula: &Aula, id: &str) -> Resposta {
        aula.perguntas()
            .find(|(.., p)| p.id == id)
            .map(|(.., p)| p.resposta.clone())
            .unwrap_or_else(|| panic!("sem pergunta {id}"))
    }

    #[test]
    fn ler_entrada_por_tipo() {
        let aula = minima_aula();
        let mc = resposta_de(&aula, "v2");
        let numerica = resposta_de(&aula, "a1");
        assert_eq!(
            ler_entrada(&mc, &EntradaAluno::Letra(Letra::C)),
            Ok(RespostaDada::Alternativa(Letra::C))
        );
        let Ok(RespostaDada::Numero { valor, texto }) =
            ler_entrada(&numerica, &EntradaAluno::Texto(" 12 ".into()))
        else {
            panic!("12 é número")
        };
        assert_eq!(valor, ler_resposta_numerica("12", None).unwrap());
        assert_eq!(texto, " 12 ", "guarda o que o aluno digitou");
        // Com unidade: "12 cm" vale 12.
        let com_unidade = Resposta::Numerica(crate::aula::RespostaNumerica {
            valor: ler_resposta_numerica("12", None).unwrap(),
            unidade: Some("cm".into()),
            ..match &numerica {
                Resposta::Numerica(n) => n.clone(),
                _ => unreachable!(),
            }
        });
        assert!(matches!(
            ler_entrada(&com_unidade, &EntradaAluno::Texto("12 cm".into())),
            Ok(RespostaDada::Numero { .. })
        ));
        // Cruzado e inválido.
        assert_eq!(
            ler_entrada(&mc, &EntradaAluno::Texto("12".into())),
            Err(ErroResposta::Incompativel)
        );
        assert_eq!(
            ler_entrada(&numerica, &EntradaAluno::Letra(Letra::A)),
            Err(ErroResposta::Incompativel)
        );
        assert_eq!(
            ler_entrada(&numerica, &EntradaAluno::Texto("  ".into())),
            Err(ErroResposta::Entrada(ErroEntrada::Vazia))
        );
        assert_eq!(
            ler_entrada(&numerica, &EntradaAluno::Texto("1/0".into())),
            Err(ErroResposta::Entrada(ErroEntrada::DenominadorZero))
        );
    }

    #[test]
    fn controles_da_resposta_desabilita_as_tentadas() {
        let aula = minima_aula();
        let (botoes, numerica) = controles_da_resposta(
            &resposta_de(&aula, "v2"),
            &[RespostaDada::Alternativa(Letra::B)],
        );
        assert!(numerica.is_none());
        let habilitados: Vec<bool> = botoes.iter().map(|b| b.habilitado).collect();
        assert_eq!(habilitados, [true, false, true, true, true]);
        assert_eq!(botoes[0].rotulo, "A) 10");
        assert_eq!(botoes[0].dica, "Tecla 1");
        let (botoes, numerica) = controles_da_resposta(&resposta_de(&aula, "a1"), &[]);
        assert!(botoes.is_empty());
        let n = numerica.expect("campo numérico");
        assert_eq!(n.rotulo_responder, "Responder");
        assert_eq!(n.dica, avaliacao::dica_entrada());
    }

    #[test]
    fn revisar_aplica_e_avisa_que_mudou() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        numero(&mut a, &aula, "24", dia(5));
        assert!(a.tomar_caderno_mudou());
        let revisada = Revisada {
            chave: a.caderno().entradas()[0].chave(),
            acertou: true,
        };
        assert_eq!(
            a.revisar(&revisada, dia(6)),
            Some(Revisao {
                acertos_seguidos: 1,
                saiu: false
            })
        );
        assert!(a.tomar_caderno_mudou());
        assert!(!a.tomar_caderno_mudou(), "o aviso vale uma vez");
        // Errar zera a contagem e reagenda.
        let errada = Revisada {
            acertou: false,
            ..revisada
        };
        assert_eq!(
            a.revisar(&errada, dia(12)),
            Some(Revisao {
                acertos_seguidos: 0,
                saiu: false
            })
        );
        assert_eq!(a.caderno().entradas()[0].base_agenda, dia(12));
    }

    #[test]
    fn revisar_pagina_inexistente_e_none_sem_mudar() {
        let mut a = Atendimento::novo(CadernoErros::default());
        let revisada = Revisada {
            chave: ChaveCaderno {
                aluno: "Ana".into(),
                aluno_id: None,
                aula_id: "banco".into(),
                pergunta_id: "nao-existe".into(),
            },
            acertou: true,
        };
        assert_eq!(a.revisar(&revisada, dia(6)), None);
        assert!(!a.tomar_caderno_mudou());
    }

    #[test]
    fn revisar_pagina_nao_vencida_e_none_sem_mudar() {
        let (mut a, aula) = em("a1");
        numero(&mut a, &aula, "10", dia(5));
        numero(&mut a, &aula, "24", dia(5));
        a.tomar_caderno_mudou();
        let revisada = Revisada {
            chave: a.caderno().entradas()[0].chave(),
            acertou: true,
        };
        // Vence em 06/12: no mesmo dia não aplica.
        assert_eq!(a.revisar(&revisada, dia(5)), None);
        assert!(!a.tomar_caderno_mudou());
        assert_eq!(a.caderno().entradas()[0].acertos_seguidos, 0);
        // Revista de passagem em 06/12, a mesma Revisada de uma sessão antiga não soma de novo.
        a.saiu();
        a.chegou(pos(&aula, "a1"), &aula, true);
        numero(&mut a, &aula, "12", dia(6));
        assert!(a.tomar_caderno_mudou());
        assert_eq!(a.revisar(&revisada, dia(6)), None);
        assert!(!a.tomar_caderno_mudou());
        assert_eq!(a.caderno().entradas()[0].acertos_seguidos, 1);
    }

    #[test]
    fn mensagem_da_entrada_so_para_texto_invalido() {
        let numerica = resposta_de(&minima_aula(), "a1");
        let texto = EntradaAluno::Texto("abc".into());
        let erro = ler_entrada(&numerica, &texto).unwrap_err();
        assert_eq!(
            mensagem_da_entrada(&texto, &erro),
            Some("Não entendi “abc”. Escreva um número como 8, -3, 3/4 ou 0,75.".to_string())
        );
        assert_eq!(
            mensagem_da_entrada(&texto, &ErroResposta::Incompativel),
            None
        );
        assert_eq!(linha_sua_resposta("10"), "Sua resposta: 10");
        assert_eq!(linha_resposta_certa("12"), "A resposta certa é 12.");
    }
}
