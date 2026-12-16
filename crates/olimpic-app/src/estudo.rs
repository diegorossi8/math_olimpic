//! Desenho da tela de estudo: as quatro abas, a **trilha** de aulas, a **revisão** do caderno de erros, a **prontidão**
//! por prova e a **turma**. É uma tela própria que cobre a sala, como a sala de prova (a moldura é a mesma,
//! [`crate::prova::tela_propria`]). Todo texto e toda regra vêm do core (`olimpic_core::trilha`, `caderno::revisao`,
//! `prontidao`); aqui só se desenha e se traduz cliques e teclas em [`AcaoEstudo`].
//!
//! Ficam fixos no alto: o cabeçalho (o título e "Voltar à sala", à direita), o seletor de aluno (de quem são a trilha, a
//! revisão e a prontidão), a barra de abas (o botão da aba aberta vem selecionado e o rótulo acessível diz
//! "selecionada", com uma linha de base) e o aviso. Rola o conteúdo da aba:
//! - **Trilha:** a barra de progresso com o resumo, a próxima aula, a instrução e os blocos, com o cabeçalho de cada
//!   tópico e, por aula, um selo da situação e um botão largo. O botão da aula só age se a trilha a libera (os demais
//!   ficam desabilitados e o texto diz o que falta) e o realce de "selecionado" marca a aula da vez.
//! - **Revisão:** a questão do caderno (progresso, cabeçalho, instrução, enunciado), as alternativas e o campo numérico
//!   da aula (as mesmas peças, [`crate::painel`]), o retorno e o botão que segue. As teclas 1 a 5 respondem.
//! - **Prontidão:** o aviso num cartão de aviso e um cartão por prova (o título, a barra de cobertura e as linhas).
//! - **Turma:** um cartão por aluno (o nome, a barra de progresso, as linhas, o botão "Ver a trilha de X" e o cadastro:
//!   renomear e remover), o campo do aluno novo e o aviso, em [`crate::turma`].
//!
//! A sala (a sessão e a aula) segue andando por baixo.

use eframe::egui::{self, Align, Rect, vec2};
use olimpic_core::caderno::{AcaoDaRevisao, VisaoRevisao};
use olimpic_core::motor::{EntradaAluno, Foco};
use olimpic_core::prontidao::VisaoProntidao;
use olimpic_core::prova::visao::ROTULO_VOLTAR_SALA;
use olimpic_core::trilha::tela::{
    DICA_ESTUDO, ROTULO_ESTUDO, ROTULO_FOLHA_DE_ESTUDO, ROTULO_SALA_DE_ESTUDO,
};
use olimpic_core::trilha::{ConteudoDoEstudo, SituacaoNaLista, VisaoTrilha};

use crate::cena::{botao_de_entrada, pedir_repaint_da_sala};
use crate::componentes::{
    FormaDoSelo, SaidaDoCabecalho, barra_de_progresso, barra_e_linhas, botao, botao_largo,
    cabecalho_de_tela, cartao, rolavel, selecionavel, selo_ao_lado, texto, titulo_do_cartao,
};
use crate::interacao::{AcaoEstudo, EstadoCena};
use crate::painel::{alternativas, campo_com_responder};
use crate::prova::tela_propria;
use crate::tema::{self, Tamanhos, Tom};
use crate::turma;

/// As ações do quadro (as das teclas e a do clique), aplicadas na ordem depois do desenho.
type Acoes = Vec<AcaoEstudo>;

/// O botão "Trilha de estudo", no lugar da 2ª linha da grade de botões da aula (só sem aula em andamento).
pub(crate) fn desenhar_entrada(ui: &mut egui::Ui, estado: &mut EstadoCena, rect: Rect) {
    if botao_de_entrada(ui, rect, ROTULO_ESTUDO, DICA_ESTUDO) {
        estado.abrir_estudo();
    }
}

/// Desenha a tela de estudo na área toda (ela é uma tela própria, no lugar da sala de aula).
pub(crate) fn desenhar(ui: &mut egui::Ui, estado: &mut EstadoCena, agora: f64) {
    // As teclas (Esc, 1 a 5) também são ações, aplicadas depois do desenho (a tela some só no quadro seguinte, nunca
    // em branco).
    let mut acoes: Acoes = estado.teclas_do_estudo(ui);
    let Some(visao) = estado.visao_do_estudo() else {
        return;
    };
    let seletor = estado.visao_do_seletor();
    tela_propria(
        ui,
        ROTULO_SALA_DE_ESTUDO,
        ROTULO_FOLHA_DE_ESTUDO,
        |ui, t| {
            let voltar = SaidaDoCabecalho {
                rotulo: ROTULO_VOLTAR_SALA,
                principal: false,
                acao: AcaoEstudo::Voltar,
            };
            if let Some(acao) = cabecalho_de_tela(ui, visao.titulo, t, vec![voltar]) {
                acoes.push(acao);
            }
            if let Some(aluno) = turma::seletor(ui, &seletor, t) {
                acoes.push(AcaoEstudo::EscolherAluno(aluno));
            }
            ui.horizontal_wrapped(|ui| {
                for item in &visao.abas {
                    let rotulo = item.rotulo_acessivel();
                    let resposta =
                        selecionavel(ui, &item.rotulo, t, true, item.selecionada, &rotulo);
                    if resposta.clicked() {
                        acoes.push(AcaoEstudo::AbrirAba(item.aba));
                    }
                }
            });
            // A linha de base das abas.
            ui.separator();
            if let Some(aviso) = &visao.aviso {
                texto(ui, aviso, t.tamanho, tema::PAINEL_TEXTO, true);
            }
            match &visao.conteudo {
                ConteudoDoEstudo::Trilha(v) => rolavel(ui, |ui| trilha(ui, v, t, &mut acoes)),
                ConteudoDoEstudo::Revisao(v) => {
                    rolavel(ui, |ui| revisao(ui, estado, v, t, &mut acoes));
                }
                ConteudoDoEstudo::Prontidao(v) => rolavel(ui, |ui| prontidao(ui, v, t)),
                ConteudoDoEstudo::Turma(v) => {
                    rolavel(ui, |ui| {
                        turma::turma(ui, v, t, &mut estado.nomes_da_turma, &mut acoes);
                    });
                }
            }
        },
    );
    if !acoes.is_empty() {
        for acao in acoes {
            estado.acao_de_estudo(acao);
        }
        // A tela pode ter mudado (a aula escolhida, o aviso, a aba, o fechamento) depois de desenhada: pede mais um
        // quadro.
        ui.ctx().request_repaint();
    }
    pedir_repaint_da_sala(ui, estado, agora);
}

/// O selo de cada situação da aula na lista (única tradução do core para o desenho).
fn forma_do_selo(situacao: SituacaoNaLista) -> FormaDoSelo {
    match situacao {
        SituacaoNaLista::Dominada => FormaDoSelo::Concluido,
        SituacaoNaLista::Liberada => FormaDoSelo::Disponivel,
        SituacaoNaLista::Bloqueada => FormaDoSelo::Bloqueado,
    }
}

/// A aba da trilha: a barra de progresso (com o resumo), a próxima aula e a instrução, e os blocos com os tópicos e as
/// aulas (um selo e um botão por aula).
fn trilha(ui: &mut egui::Ui, v: &VisaoTrilha, t: Tamanhos, acoes: &mut Acoes) {
    barra_de_progresso(ui, v.progresso.fracao(), &v.resumo, t);
    texto(ui, &v.proxima, t.tamanho, tema::PAINEL_TEXTO, true);
    texto(ui, v.instrucao, t.tamanho, tema::PAINEL_TEXTO, false);
    for bloco in &v.blocos {
        ui.add_space(t.vao());
        texto(ui, &bloco.titulo, t.titulo, tema::PAINEL_TEXTO, true);
        for topico in &bloco.topicos {
            texto(ui, &topico.cabecalho, t.tamanho, tema::PAINEL_TEXTO, true);
            for aula in &topico.aulas {
                let aula_da_vez = Some(aula.da_vez);
                // O selo e o botão ficam alinhados pelo meio, numa linha com a altura do alvo.
                let linha = egui::Layout::left_to_right(Align::Center);
                ui.allocate_ui_with_layout(vec2(ui.available_width(), t.alvo), linha, |ui| {
                    let forma = forma_do_selo(aula.situacao);
                    let resposta = selo_ao_lado(ui, forma, 0.6 * t.alvo, |ui| {
                        botao_largo(ui, &aula.rotulo, t, 0.0, aula_da_vez, aula.escolhivel)
                    });
                    if resposta.clicked() {
                        acoes.push(AcaoEstudo::EscolherAula(aula.id.clone()));
                    }
                });
            }
        }
    }
}

/// A aba da revisão: a questão, os controles de resposta (alternativas ou campo numérico), o retorno e o botão que
/// segue. Fila vazia: só o texto.
fn revisao(
    ui: &mut egui::Ui,
    estado: &mut EstadoCena,
    v: &VisaoRevisao,
    t: Tamanhos,
    acoes: &mut Acoes,
) {
    let forte = |ui: &mut egui::Ui, texto_forte: &str| {
        texto(ui, texto_forte, t.tamanho, tema::PAINEL_TEXTO, true);
    };
    let titulo = texto(ui, v.titulo, t.titulo, tema::PAINEL_TEXTO, true);
    // Questão nova: a revisão volta ao alto (o pedido de rolagem com o foco no campo).
    if estado.pedido_da_revisao.tomar_rolagem_com(Foco::Entrada) {
        titulo.scroll_to_me(Some(Align::Min));
    }
    if let Some(vazio) = &v.vazio {
        texto(ui, vazio, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    if let Some(progresso) = &v.progresso {
        forte(ui, progresso);
    }
    if let Some(cabecalho) = &v.cabecalho {
        texto(ui, cabecalho, 0.9 * t.tamanho, tema::PAINEL_TEXTO, false);
    }
    if let Some(instrucao) = v.instrucao {
        texto(ui, instrucao, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    if let Some(enunciado) = &v.enunciado {
        texto(ui, enunciado, t.tamanho, tema::PAINEL_TEXTO, true);
    }
    if let Some(letra) = alternativas(ui, &v.alternativas, None, t) {
        acoes.push(AcaoEstudo::ResponderRevisao(EntradaAluno::Letra(letra)));
    }
    if let Some(numerica) = &v.numerica {
        let (campo, responder) = campo_com_responder(
            ui,
            &mut estado.entrada_da_revisao,
            "campo-revisao",
            numerica,
            t,
            ui.available_width(),
        );
        if estado.pedido_da_revisao.quer(Foco::Entrada) {
            campo.request_focus();
        }
        if responder {
            acoes.push(AcaoEstudo::ResponderRevisao(EntradaAluno::Texto(
                estado.entrada_da_revisao.clone(),
            )));
        }
    }
    if let Some(mensagem) = &v.mensagem_entrada {
        texto(ui, mensagem, t.tamanho, tema::ERRADA, true);
    }
    // O retorno (a 1ª linha) e o 1º botão: a resposta, a solução ou a marcação os deixam à vista e com o foco. A rolagem
    // leva à vista a 1ª linha **e** o botão que segue (a união dos dois, com o topo na 1ª linha).
    let ao_retorno = estado.pedido_da_revisao.quer(Foco::Seguir);
    let mut inicio_do_retorno: Option<egui::Rect> = None;
    for (i, linha) in v.linhas.iter().enumerate() {
        let resposta = texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
        if i == 0 {
            inicio_do_retorno = Some(resposta.rect);
        }
    }
    for (i, &(acao, rotulo)) in v.botoes.iter().enumerate() {
        let resposta = botao(ui, rotulo, t);
        if i == 0 && ao_retorno {
            resposta.request_focus();
            // Sem linhas de retorno, só o botão vai à vista.
            if estado.pedido_da_revisao.tomar_rolagem() {
                let alvo = inicio_do_retorno.map_or(resposta.rect, |r| r.union(resposta.rect));
                ui.scroll_to_rect(alvo, Some(Align::Min));
            }
        }
        if resposta.clicked() {
            acoes.push(match acao {
                AcaoDaRevisao::VerSolucao => AcaoEstudo::VerSolucao,
                AcaoDaRevisao::Acertei => AcaoEstudo::MarcarRevisao(true),
                AcaoDaRevisao::Errei => AcaoEstudo::MarcarRevisao(false),
                AcaoDaRevisao::Proxima => AcaoEstudo::ProximaRevisao,
            });
        }
    }
    // O pedido vale por um desenho só (o widget pode não existir nesta questão).
    estado.pedido_da_revisao.limpar();
}

/// A aba da prontidão: o aviso num cartão de aviso e um cartão por prova: o título em negrito, a barra de cobertura (com
/// a 1ª linha do core, a do domínio, como rótulo) e as demais linhas.
fn prontidao(ui: &mut egui::Ui, v: &VisaoProntidao, t: Tamanhos) {
    texto(ui, v.titulo, t.titulo, tema::PAINEL_TEXTO, true);
    cartao(ui, Tom::Aviso, None, |ui| {
        texto(ui, v.aviso, t.tamanho, tema::PAINEL_TEXTO, true);
    });
    for c in &v.cartoes {
        ui.add_space(t.vao());
        cartao(ui, Tom::Neutro, Some(&c.titulo), |ui| {
            titulo_do_cartao(ui, &c.titulo, t.subtitulo(), tema::PAINEL_TEXTO);
            barra_e_linhas(ui, c.cobertura.fracao(), &c.linhas, t);
        });
    }
}
