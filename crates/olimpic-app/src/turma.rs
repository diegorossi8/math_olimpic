//! Desenho da turma: o seletor de aluno (fixo no alto da tela de estudo e da escolha da sala de prova) e a aba "Turma",
//! com um cartão por aluno (o nome, a barra de progresso, as linhas e o cadastro). Todo texto e toda regra vêm do core
//! (`olimpic_core::turma`); aqui só se desenha e se traduz cliques em ações.

use eframe::egui::{self, WidgetInfo};
use olimpic_core::alunos::IdAluno;
use olimpic_core::cadastro::ROTULO_NOVO_ALUNO;
use olimpic_core::turma::{CampoDoNome, EdicaoDoCartao, MARCA_EM_FOCO, VisaoSeletor, VisaoTurma};

use crate::componentes::{
    barra_e_linhas, botao, botao_perigo, botao_se, cartao, selecionavel, texto, titulo_do_cartao,
};
use crate::interacao::{AcaoEstudo, CampoDaTurma, NomesDaTurma};
use crate::painel::{campo_com_botao, focar_e_selecionar};
use crate::tema::{self, Tamanhos, Tom};

/// O seletor: uma linha "Aluno:" com um botão por aluno (o selecionado fica realçado; os que a regra recusa ficam
/// desabilitados) e, se houver, a dica de por que a troca está recusada. Devolve o aluno clicado.
pub(crate) fn seletor(ui: &mut egui::Ui, v: &VisaoSeletor, t: Tamanhos) -> Option<IdAluno> {
    let mut escolhido = None;
    ui.horizontal_wrapped(|ui| {
        // A linha tem a altura do alvo desde o 1º item: o rótulo fica alinhado ao meio dos botões de 44 px.
        ui.set_row_height(t.alvo);
        texto(ui, v.rotulo, t.tamanho, tema::PAINEL_TEXTO, true);
        for item in &v.itens {
            let resposta = selecionavel(
                ui,
                &item.nome,
                t,
                item.habilitado,
                item.selecionado,
                &item.rotulo_acessivel,
            );
            if resposta.clicked() {
                escolhido = Some(item.id);
            }
        }
    });
    if let Some(dica) = &v.dica {
        texto(ui, dica, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    escolhido
}

/// O campo de nome (o do aluno novo ou o novo nome de quem se renomeia) com o botão que o confirma, o "Cancelar" (só ao
/// renomear) e a mensagem de recusa. `com_foco` pede o foco do teclado para o campo (com o texto todo selecionado).
/// Devolve `(confirmou, cancelou)` neste quadro.
fn campo_do_nome(
    ui: &mut egui::Ui,
    campo: &CampoDoNome,
    id: impl std::hash::Hash + std::fmt::Debug,
    nome: &mut String,
    com_foco: bool,
    t: Tamanhos,
) -> (bool, bool) {
    let largura = ui.available_width();
    let (resposta, confirmou) = campo_com_botao(
        ui,
        nome,
        id,
        campo.dica,
        None,
        campo.rotulo_botao,
        t,
        largura,
    );
    if com_foco {
        focar_e_selecionar(ui, &resposta, nome);
    }
    // O leitor de tela lê o rótulo do campo (o texto digitado segue sendo o valor dele).
    resposta.widget_info(|| {
        let mut info = WidgetInfo::text_edit(true, nome.as_str(), nome.as_str(), campo.dica);
        info.label = Some(campo.rotulo_acessivel.clone());
        info
    });
    let cancelou = campo
        .cancelar
        .is_some_and(|rotulo| botao(ui, rotulo, t).clicked());
    if let Some(mensagem) = &campo.mensagem {
        texto(ui, mensagem, t.tamanho, tema::ERRADA, true);
    }
    (confirmou, cancelou)
}

/// O que o cartão de `id` oferece do cadastro: os botões, o campo de renomear ou a confirmação de remover.
fn edicao_do_cartao(
    ui: &mut egui::Ui,
    id: IdAluno,
    edicao: &EdicaoDoCartao,
    nomes: &mut NomesDaTurma,
    t: Tamanhos,
    acoes: &mut Vec<AcaoEstudo>,
) {
    match edicao {
        EdicaoDoCartao::Botoes { renomear, remover } => {
            ui.horizontal_wrapped(|ui| {
                if botao_se(ui, renomear.habilitado, &renomear.rotulo, t).clicked() {
                    acoes.push(AcaoEstudo::PedirRenomear(id));
                }
                // Desabilitado, o botão de perigo continua vermelho, só mais fraco.
                let remover_clicado = ui
                    .add_enabled_ui(remover.habilitado, |ui| {
                        botao_perigo(ui, &remover.rotulo, t)
                    })
                    .inner
                    .clicked();
                if remover_clicado {
                    acoes.push(AcaoEstudo::PedirRemover(id));
                }
            });
        }
        EdicaoDoCartao::Renomeando(campo) => {
            let com_foco = nomes.pedido.quer(CampoDaTurma::Renomear);
            let (salvar, cancelar) = campo_do_nome(
                ui,
                campo,
                ("nome-renomear", id),
                &mut nomes.renomeado,
                com_foco,
                t,
            );
            if salvar {
                acoes.push(AcaoEstudo::SalvarNome);
            }
            if cancelar {
                acoes.push(AcaoEstudo::CancelarEdicao);
            }
        }
        EdicaoDoCartao::Removendo {
            pergunta,
            linha,
            confirmar,
            cancelar,
        } => {
            texto(ui, pergunta, t.tamanho, tema::PAINEL_TEXTO, true);
            texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
            ui.horizontal_wrapped(|ui| {
                if botao_perigo(ui, confirmar, t).clicked() {
                    acoes.push(AcaoEstudo::ConfirmarRemocao);
                }
                if botao(ui, cancelar, t).clicked() {
                    acoes.push(AcaoEstudo::CancelarEdicao);
                }
            });
        }
    }
}

/// A aba "Turma": o título e, por aluno, um cartão com o nome em negrito (com a marca no aluno em foco), a barra de
/// progresso (com a 1ª linha do core, o resumo, como rótulo), as demais linhas, o botão "Ver a trilha de X" e o cadastro
/// (renomear e remover); depois o campo do aluno novo e o aviso. `nomes` guarda o texto de cada
/// campo de nome e o foco pedido (que vale por este desenho só).
pub(crate) fn turma(
    ui: &mut egui::Ui,
    v: &VisaoTurma,
    t: Tamanhos,
    nomes: &mut NomesDaTurma,
    acoes: &mut Vec<AcaoEstudo>,
) {
    texto(ui, v.titulo, t.titulo, tema::PAINEL_TEXTO, true);
    for aluno in &v.cartoes {
        ui.add_space(t.vao());
        cartao(ui, Tom::Neutro, Some(&aluno.titulo), |ui| {
            ui.horizontal_wrapped(|ui| {
                titulo_do_cartao(ui, &aluno.titulo, t.subtitulo(), tema::PAINEL_TEXTO);
                if aluno.em_foco {
                    texto(ui, MARCA_EM_FOCO, t.tamanho, tema::PAINEL_TEXTO, false);
                }
            });
            barra_e_linhas(ui, aluno.progresso.fracao(), &aluno.linhas, t);
            if botao_se(ui, aluno.habilitado, &aluno.rotulo_botao, t).clicked() {
                acoes.push(AcaoEstudo::VerAluno(aluno.id));
            }
            edicao_do_cartao(ui, aluno.id, &aluno.edicao, nomes, t, acoes);
        });
    }
    if let Some(novo) = &v.novo {
        ui.add_space(t.vao());
        texto(ui, ROTULO_NOVO_ALUNO, t.tamanho, tema::PAINEL_TEXTO, true);
        let com_foco = nomes.pedido.quer(CampoDaTurma::Novo);
        let (incluir, _) = campo_do_nome(ui, novo, "nome-novo", &mut nomes.novo, com_foco, t);
        if incluir {
            acoes.push(AcaoEstudo::IncluirAluno);
        }
    }
    if let Some(aviso) = &v.aviso {
        ui.add_space(t.vao());
        texto(ui, aviso, t.tamanho, tema::PAINEL_TEXTO, true);
    }
    // O pedido vale por um desenho só (o campo pode não existir, como na aula em andamento).
    nomes.pedido.limpar();
}
