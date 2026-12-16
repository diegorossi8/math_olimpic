//! Desenho da folha e da correção da prova discursiva (a lista, a capa, a confirmação e o resultado são os de
//! [`crate::prova`]). Toda regra e todo texto vêm do core (`olimpic_core::discursiva`); aqui só se desenha e se traduz
//! cliques, teclas e o texto dos campos em [`AcaoProva`].
//!
//! Nenhum botão daqui troca o preenchimento, o contorno nem a cor do texto por conta própria: o destaque de
//! "selecionado" e o foco vêm dos componentes ([`crate::componentes`]). O estado de cada critério vai sempre também em
//! texto.

use eframe::egui;
use olimpic_core::discursiva::Marca;
use olimpic_core::discursiva::visao::{
    ROTULO_CONCLUIR, ROTULO_CUMPRI, ROTULO_NAO_CUMPRI, ROTULO_VER_SOLUCAO, SO_NO_PAPEL, VisaoCampo,
    VisaoCorrecao, VisaoCriterio, VisaoFolhaDiscursiva,
};
use olimpic_core::prova::visao::{ROTULO_ANTERIOR, ROTULO_PROXIMA};

use crate::componentes::{SaidaDoCabecalho, botao, botao_se, cartao, rolavel, selecionavel, texto};
use crate::interacao::AcaoProva;
use crate::painel::campo_de_texto;
use crate::prova::{
    Acao, CabecalhoDaFolha, cabecalho_da_folha, cabecalho_da_prova, figura_monoespacada,
    folha_pausada, grade,
};
use crate::tema::{self, Tamanhos, Tom};

/// A folha: o cabeçalho (título, relógio e botões) e a contagem ficam fixos no alto; o resto rola. Pausada, a folha
/// some e só fica o aviso.
pub(crate) fn folha(ui: &mut egui::Ui, v: &VisaoFolhaDiscursiva, t: Tamanhos, acao: &mut Acao) {
    cabecalho_da_folha(
        ui,
        &CabecalhoDaFolha {
            cabecalho: &v.cabecalho,
            relogio: &v.relogio,
            acabando: v.relogio_acabando,
            rotulo_pausa: v.rotulo_pausa,
            pausada: v.pausada,
            contagem: &v.contagem,
        },
        t,
        acao,
    );
    ui.separator();
    if v.pausada {
        folha_pausada(ui, t);
        return;
    }
    rolavel(ui, |ui| questao_da_folha(ui, v, t, acao));
}

/// A grade de questões, a questão atual com um campo de resposta final por item e os botões de navegação.
fn questao_da_folha(ui: &mut egui::Ui, v: &VisaoFolhaDiscursiva, t: Tamanhos, acao: &mut Acao) {
    grade(ui, &v.grade, t, acao);
    ui.add_space(t.vao());
    enunciado_da_questao(ui, &v.titulo_questao, &v.enunciado, v.figura.as_deref(), t);
    for (j, item) in v.itens.iter().enumerate() {
        ui.add_space(t.vao());
        texto(ui, &item.titulo, t.tamanho, tema::PAINEL_TEXTO, true);
        texto(ui, &item.enunciado, t.tamanho, tema::PAINEL_TEXTO, false);
        match &item.campo {
            Some(campo) => campo_do_item(ui, (&v.titulo_questao, j), j, campo, t, acao),
            None => {
                texto(ui, SO_NO_PAPEL, t.tamanho, tema::PAINEL_TEXTO, false);
            }
        }
    }
    ui.add_space(t.vao());
    navegacao(ui, v.tem_anterior, v.tem_proxima, t, acao);
}

/// O campo de resposta final do item `item` (de 0). O texto vai ao core a cada mudança; a mensagem de um texto que não
/// é número aparece (em texto, na cor de erro) quando o campo não tem o foco.
fn campo_do_item(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    item: usize,
    campo: &VisaoCampo,
    t: Tamanhos,
    acao: &mut Acao,
) {
    let rotulo = texto(
        ui,
        &campo.rotulo_acessivel,
        t.tamanho,
        tema::PAINEL_TEXTO,
        false,
    );
    let largura = ui.available_width();
    // Uma cópia local: o campo edita nela e a mudança vai ao core; no quadro seguinte o texto volta do core.
    let mut digitado = campo.texto.clone();
    let resposta = ui
        .horizontal_wrapped(|ui| {
            campo_de_texto(
                ui,
                &mut digitado,
                id,
                &campo.dica,
                campo.unidade.as_deref(),
                t,
                largura,
            )
        })
        .inner
        .labelled_by(rotulo.id);
    if resposta.changed() {
        *acao = Some(AcaoProva::Digitar {
            item,
            texto: digitado,
        });
    }
    if let Some(mensagem) = &campo.mensagem
        && !resposta.has_focus()
    {
        texto(ui, mensagem, t.tamanho, tema::ERRADA, true);
    }
}

/// O título, o enunciado e a figura de uma questão.
fn enunciado_da_questao(
    ui: &mut egui::Ui,
    titulo: &str,
    enunciado: &str,
    figura: Option<&str>,
    t: Tamanhos,
) {
    texto(ui, titulo, t.titulo, tema::PAINEL_TEXTO, true);
    texto(ui, enunciado, t.tamanho, tema::PAINEL_TEXTO, false);
    if let Some(figura) = figura {
        figura_monoespacada(ui, figura, t.tamanho);
    }
}

/// Anterior e Próxima (desabilitados nas pontas).
fn navegacao(
    ui: &mut egui::Ui,
    tem_anterior: bool,
    tem_proxima: bool,
    t: Tamanhos,
    acao: &mut Acao,
) {
    ui.horizontal_wrapped(|ui| {
        if botao_se(ui, tem_anterior, ROTULO_ANTERIOR, t).clicked() {
            *acao = Some(AcaoProva::Anterior);
        }
        if botao_se(ui, tem_proxima, ROTULO_PROXIMA, t).clicked() {
            *acao = Some(AcaoProva::Proxima);
        }
    });
}

/// A correção: o título com as saídas, o aviso e a contagem ficam fixos no alto (as saídas nunca rolam); o resto rola.
pub(crate) fn correcao(ui: &mut egui::Ui, v: &VisaoCorrecao, t: Tamanhos, acao: &mut Acao) {
    let concluir = SaidaDoCabecalho {
        rotulo: ROTULO_CONCLUIR,
        principal: true,
        acao: AcaoProva::PedirConclusao,
    };
    cabecalho_da_prova(ui, &v.titulo, vec![concluir], t, acao);
    cartao(ui, Tom::Aviso, None, |ui| {
        texto(ui, v.aviso, t.tamanho, tema::PAINEL_TEXTO, false);
    });
    texto(ui, &v.contagem, t.tamanho, tema::PAINEL_TEXTO, false);
    ui.separator();
    rolavel(ui, |ui| questao_da_correcao(ui, v, t, acao));
}

fn questao_da_correcao(ui: &mut egui::Ui, v: &VisaoCorrecao, t: Tamanhos, acao: &mut Acao) {
    grade(ui, &v.grade, t, acao);
    ui.add_space(t.vao());
    enunciado_da_questao(ui, &v.titulo_questao, &v.enunciado, v.figura.as_deref(), t);
    ui.add_space(t.vao());
    for linha in &v.conferencias {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    ui.add_space(t.vao());
    if v.solucao_vista {
        if !v.solucao.is_empty() {
            cartao(ui, Tom::Neutro, None, |ui| {
                for linha in &v.solucao {
                    texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
                }
            });
            ui.add_space(t.vao());
        }
        for (k, criterio) in v.criterios.iter().enumerate() {
            criterio_da_correcao(ui, k, criterio, t, acao);
        }
    } else if botao(ui, ROTULO_VER_SOLUCAO, t).clicked() {
        *acao = Some(AcaoProva::VerSolucao);
    }
    ui.add_space(t.vao());
    navegacao(ui, v.tem_anterior, v.tem_proxima, t, acao);
}

/// Um critério: a linha de texto com a situação e os dois botões de marca (o da marca atual vem
/// selecionado; clicar nele de novo a desfaz, e é o core que decide).
fn criterio_da_correcao(
    ui: &mut egui::Ui,
    posicao: usize,
    c: &VisaoCriterio,
    t: Tamanhos,
    acao: &mut Acao,
) {
    texto(ui, &c.texto, t.tamanho, tema::PAINEL_TEXTO, false);
    ui.horizontal_wrapped(|ui| {
        for (marca, rotulo, rotulo_acessivel) in [
            (Marca::Cumprido, ROTULO_CUMPRI, &c.rotulo_cumpri),
            (Marca::NaoCumprido, ROTULO_NAO_CUMPRI, &c.rotulo_nao_cumpri),
        ] {
            let escolhida = c.marca == Some(marca);
            let resposta = selecionavel(ui, rotulo, t, true, escolhida, rotulo_acessivel);
            if resposta.clicked() {
                *acao = Some(AcaoProva::MarcarCriterio {
                    criterio: posicao,
                    marca,
                });
            }
        }
    });
}
