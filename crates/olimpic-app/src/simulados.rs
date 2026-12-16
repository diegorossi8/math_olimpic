//! As telas de antes da prova: a escolha (simulados, treinos e o botão do histórico), a capa do treino e o histórico de
//! provas. Toda regra e todo texto vêm do core (`olimpic_core::{prova, historico}`); aqui só se desenha e se traduz
//! cliques em [`AcaoProva`]. O cabeçalho (o título e as saídas, à direita) fica fixo no alto, fora da rolagem; as opções
//! da capa do treino são botões de escolha do tema (fundo e contorno de "selecionado"), e o estado também está em texto
//! (a linha "Escolhido: ..." e o rótulo acessível de cada opção).

use eframe::egui;
use olimpic_core::historico::VisaoHistorico;
use olimpic_core::prova::visao::{
    OpcaoTreino, ROTULO_COMECAR_TREINO, VisaoCapaDoTreino, VisaoEscolha,
};
use olimpic_core::turma::VisaoSeletor;

use crate::componentes::{botao_largo, botao_primario, rolavel, selecionavel_largo, texto};
use crate::interacao::AcaoProva;
use crate::prova::{Acao, cabecalho_com_voltar, itens_que_abrem};
use crate::tema::{self, Tamanhos};
use crate::turma;

/// A escolha: o seletor de aluno (fixo, depois dos botões de saída), os simulados, os treinos por estilo e o
/// histórico.
pub(crate) fn escolha(
    ui: &mut egui::Ui,
    v: &VisaoEscolha,
    seletor: &VisaoSeletor,
    t: Tamanhos,
    acao: &mut Acao,
) {
    cabecalho_com_voltar(ui, v.titulo, false, t, acao);
    if let Some(aluno) = turma::seletor(ui, seletor, t) {
        *acao = Some(AcaoProva::EscolherAluno(aluno));
    }
    rolavel(ui, |ui| {
        if let Some(vazio) = v.vazio {
            texto(ui, vazio, t.tamanho, tema::PAINEL_TEXTO, false);
        }
        ui.add_space(t.vao());
        for (i, item) in v.itens.iter().enumerate() {
            if botao_largo(ui, item, t, 2.0 * t.tamanho, None, true).clicked() {
                *acao = Some(AcaoProva::Escolher(i));
            }
        }
        if !v.treinos.is_empty() {
            ui.add_space(t.tamanho);
            texto(ui, v.titulo_treinos, t.titulo, tema::PAINEL_TEXTO, true);
            for (i, treino) in v.treinos.iter().enumerate() {
                if botao_largo(ui, treino, t, 2.0 * t.tamanho, None, true).clicked() {
                    *acao = Some(AcaoProva::EscolherTreino(i));
                }
            }
        }
        ui.add_space(t.tamanho);
        if botao_largo(ui, v.rotulo_historico, t, 2.0 * t.tamanho, None, true).clicked() {
            *acao = Some(AcaoProva::AbrirHistorico);
        }
    });
}

/// Uma opção da capa do treino: o botão de escolha do tema, e o rótulo acessível diz o estado em palavras.
fn opcao(ui: &mut egui::Ui, o: &OpcaoTreino, t: Tamanhos) -> egui::Response {
    selecionavel_largo(ui, &o.texto, t, o.escolhida, &o.rotulo_acessivel)
}

/// A capa do treino. Fixos no alto, fora da rolagem: as saídas, o que ficou escolhido e o botão de começar (sempre à
/// vista, até na menor tela). Rolam: as opções de tópico e de tamanho e as linhas da capa.
pub(crate) fn capa_do_treino(
    ui: &mut egui::Ui,
    v: &VisaoCapaDoTreino,
    t: Tamanhos,
    acao: &mut Acao,
) {
    cabecalho_com_voltar(ui, &v.titulo, true, t, acao);
    texto(ui, &v.escolhido, t.tamanho, tema::PAINEL_TEXTO, true);
    if botao_primario(ui, ROTULO_COMECAR_TREINO, t).clicked() {
        *acao = Some(AcaoProva::ComecarTreino);
    }
    ui.separator();
    rolavel(ui, |ui| {
        texto(ui, v.titulo_topicos, t.tamanho, tema::PAINEL_TEXTO, true);
        for o in &v.topicos {
            if opcao(ui, o, t).clicked() {
                *acao = Some(AcaoProva::EscolherTopico(o.indice));
            }
        }
        ui.add_space(t.vao());
        texto(
            ui,
            v.titulo_quantidades,
            t.tamanho,
            tema::PAINEL_TEXTO,
            true,
        );
        for o in &v.quantidades {
            if let (true, Some(i)) = (opcao(ui, o, t).clicked(), o.indice) {
                *acao = Some(AcaoProva::EscolherQuantidade(i));
            }
        }
        ui.add_space(t.vao());
        for linha in &v.linhas {
            texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
        }
    });
}

/// O histórico: o título e os botões de saída fixos no alto; as provas (da mais recente) rolam.
pub(crate) fn historico(ui: &mut egui::Ui, v: &VisaoHistorico, t: Tamanhos, acao: &mut Acao) {
    cabecalho_com_voltar(ui, v.titulo, true, t, acao);
    ui.separator();
    rolavel(ui, |ui| {
        if let Some(vazio) = v.vazio {
            texto(ui, vazio, t.tamanho, tema::PAINEL_TEXTO, false);
        }
        itens_que_abrem(ui, &v.itens, t, acao);
    });
}
