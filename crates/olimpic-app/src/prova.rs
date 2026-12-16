//! Desenho da sala de prova: a capa, a folha (relógio, grade de questões, enunciado, alternativas),
//! a confirmação e o resultado. Toda regra e todo texto vêm do core (`olimpic_core::prova`); aqui só se desenha e se
//! traduz cliques e teclas em [`AcaoProva`]. A folha e a correção da prova discursiva são de
//! [`crate::prova_discursiva`], que usa as peças `pub(crate)` daqui.

use std::time::Duration;

use eframe::egui::{
    self, Align, Id, Label, Layout, Modal, Rect, RichText, ScrollArea, TextWrapMode, UiBuilder,
    vec2,
};
use olimpic_core::prova::visao::{
    CelulaGrade, DICA_PROVAS, ItemResultado, PROVA_PAUSADA, ROTULO_ANTERIOR, ROTULO_COMECAR,
    ROTULO_ENTREGAR, ROTULO_FOLHA_DE_PROVA, ROTULO_LIMPAR, ROTULO_PROVAS, ROTULO_PROXIMA,
    ROTULO_RELOGIO, ROTULO_SALA_DE_PROVA, ROTULO_VOLTAR_LISTA, ROTULO_VOLTAR_SALA, TITULO_QUESTOES,
    VisaoCapa, VisaoConfirmacao, VisaoEtapa, VisaoFolha, VisaoResultado,
};

use crate::cena::{botao_de_entrada, pedir_repaint_da_sala, rotular};
use crate::componentes::{
    self, LARGURA_DA_CELULA, SaidaDoCabecalho, botao, botao_largo, botao_primario, botao_se,
    cabecalho_de_tela, cartao, celula_da_grade, rolavel, texto,
};
use crate::interacao::{AcaoProva, EstadoCena};
use crate::painel::alternativas;
use crate::prova_discursiva;
use crate::simulados;
use crate::tema::{self, Tamanhos, Tom};

/// O vão entre os botões da grade de questões.
const VAO_GRADE: f32 = 4.0;
/// Colunas da grade de questões quando a largura deixa.
const COLUNAS_GRADE_MAX: usize = 8;
/// De quanto em quanto tempo o relógio da folha se redesenha.
const PERIODO_DO_RELOGIO: Duration = Duration::from_secs(1);

/// O botão de entrada da sala de prova, no lugar da 1ª linha da grade de botões da aula (só sem aula em andamento).
pub(crate) fn desenhar_entrada(ui: &mut egui::Ui, estado: &mut EstadoCena, rect: Rect) {
    if botao_de_entrada(ui, rect, ROTULO_PROVAS, DICA_PROVAS) {
        estado.abrir_provas();
    }
}

/// Uma tela própria que cobre a sala (a de prova e a de estudo): o fundo, a folha com a margem e o contorno e os nós
/// de acessibilidade da área e da folha. `conteudo` desenha dentro da folha, com os tamanhos de fonte dela. Devolve
/// esses tamanhos (a confirmação da prova usa o do texto).
pub(crate) fn tela_propria(
    ui: &mut egui::Ui,
    rotulo_area: &str,
    rotulo_folha: &str,
    conteudo: impl FnOnce(&mut egui::Ui, Tamanhos),
) -> Tamanhos {
    let area = ui.max_rect();
    rotular(ui, area, rotulo_area);
    ui.painter()
        .rect_filled(area, 0.0, tema::SALA_DE_PROVA_FUNDO);
    let margem = (0.02 * area.width().min(area.height())).clamp(4.0, 16.0);
    let folha = area.shrink(margem);
    rotular(ui, folha, rotulo_folha);
    componentes::papel(ui.painter(), folha);
    let interno = folha.shrink(tema::MARGEM_PAPEL);
    let tamanhos = Tamanhos::da_folha(folha.height());
    let construtor = UiBuilder::new()
        .max_rect(interno)
        .layout(Layout::top_down(Align::Min));
    ui.scope_builder(construtor, |ui| {
        ui.set_clip_rect(interno);
        conteudo(ui, tamanhos);
    });
    tamanhos
}

/// Desenha a sala de prova na área toda (ela é uma tela própria, no lugar da sala de aula).
pub(crate) fn desenhar(ui: &mut egui::Ui, estado: &mut EstadoCena, agora: f64) {
    estado.atualizar_prova(agora);
    estado.tratar_teclas_prova(ui);
    let Some(visao) = estado.visao_da_prova(agora) else {
        return;
    };
    let seletor = estado.visao_do_seletor();
    let mut acao = None;
    let t = tela_propria(
        ui,
        ROTULO_SALA_DE_PROVA,
        ROTULO_FOLHA_DE_PROVA,
        |ui, tamanhos| match &visao.etapa {
            VisaoEtapa::Escolha(v) => simulados::escolha(ui, v, &seletor, tamanhos, &mut acao),
            VisaoEtapa::CapaDoTreino(v) => simulados::capa_do_treino(ui, v, tamanhos, &mut acao),
            VisaoEtapa::Historico(v) => simulados::historico(ui, v, tamanhos, &mut acao),
            VisaoEtapa::Capa(v) => rolavel(ui, |ui| capa(ui, v, tamanhos, &mut acao)),
            VisaoEtapa::Folha(v) => folha_aberta(ui, v, tamanhos, &mut acao),
            VisaoEtapa::FolhaDiscursiva(v) => {
                prova_discursiva::folha(ui, v, tamanhos, &mut acao);
            }
            VisaoEtapa::Correcao(v) => prova_discursiva::correcao(ui, v, tamanhos, &mut acao),
            VisaoEtapa::Resultado(v) => resultado(ui, v, tamanhos, &mut acao),
        },
    );
    match &visao.confirmacao {
        Some(c) => confirmacao(ui, c, t, &mut acao),
        None => {
            ui.data_mut(|d| d.insert_temp(id_do_foco_da_confirmacao(), false));
        }
    }
    if let Some(acao) = acao {
        estado.acao_de_prova(acao);
        // A etapa, o relógio e o foco mudaram depois de a folha ser desenhada: pede mais um quadro.
        ui.ctx().request_repaint();
    }
    let com_relogio = match &visao.etapa {
        VisaoEtapa::Folha(f) => !f.pausada,
        VisaoEtapa::FolhaDiscursiva(f) => !f.pausada,
        _ => false,
    };
    if com_relogio {
        ui.ctx().request_repaint_after(PERIODO_DO_RELOGIO);
    }
    pedir_repaint_da_sala(ui, estado, agora);
}

pub(crate) type Acao = Option<AcaoProva>;

fn capa(ui: &mut egui::Ui, v: &VisaoCapa, t: Tamanhos, acao: &mut Acao) {
    cabecalho_com_voltar(ui, &v.titulo, true, t, acao);
    ui.add_space(t.vao());
    for linha in &v.linhas {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    ui.add_space(t.vao());
    if botao_primario(ui, ROTULO_COMECAR, t).clicked() {
        *acao = Some(AcaoProva::Comecar);
    }
}

/// A folha: o cabeçalho (título e botões, depois o relógio e a contagem) fica fixo no alto; o resto rola.
fn folha_aberta(ui: &mut egui::Ui, v: &VisaoFolha, t: Tamanhos, acao: &mut Acao) {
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
    rolavel(ui, |ui| questao(ui, v, t, acao));
}

/// A folha pausada (objetiva ou discursiva): um cartão de aviso no lugar da folha.
pub(crate) fn folha_pausada(ui: &mut egui::Ui, t: Tamanhos) {
    cartao(ui, Tom::Aviso, None, |ui| {
        texto(ui, PROVA_PAUSADA, t.titulo, tema::PAINEL_TEXTO, true);
    });
}

/// O que o cabeçalho fixo de uma folha (objetiva ou discursiva) mostra.
pub(crate) struct CabecalhoDaFolha<'a> {
    pub cabecalho: &'a str,
    pub relogio: &'a str,
    /// Faltam 5 minutos ou menos: o relógio vai em `ERRADA`, forte.
    pub acabando: bool,
    pub rotulo_pausa: &'a str,
    pub pausada: bool,
    pub contagem: &'a str,
}

/// O cabeçalho fixo da folha: o título com as saídas à direita, na ordem em que aparecem (Pausar/Continuar, Entregar em
/// azul e, na ponta, Voltar à sala), e o relógio e a contagem logo abaixo.
pub(crate) fn cabecalho_da_folha(
    ui: &mut egui::Ui,
    c: &CabecalhoDaFolha,
    t: Tamanhos,
    acao: &mut Acao,
) {
    let extras = vec![
        SaidaDoCabecalho {
            rotulo: c.rotulo_pausa,
            principal: false,
            acao: if c.pausada {
                AcaoProva::Retomar
            } else {
                AcaoProva::Pausar
            },
        },
        SaidaDoCabecalho {
            rotulo: ROTULO_ENTREGAR,
            principal: true,
            acao: AcaoProva::PedirEntrega,
        },
    ];
    cabecalho_da_prova(ui, c.cabecalho, extras, t, acao);
    ui.horizontal_wrapped(|ui| {
        texto(ui, ROTULO_RELOGIO, t.tamanho, tema::PAINEL_TEXTO, false);
        let cor = if c.acabando {
            tema::ERRADA
        } else {
            tema::PAINEL_TEXTO
        };
        texto(ui, c.relogio, t.titulo, cor, true);
        ui.add_space(t.tamanho);
        texto(ui, c.contagem, t.tamanho, tema::PAINEL_TEXTO, false);
    });
}

/// A grade de questões, a questão atual e os botões da folha.
fn questao(ui: &mut egui::Ui, v: &VisaoFolha, t: Tamanhos, acao: &mut Acao) {
    grade(ui, &v.grade, t, acao);
    ui.add_space(t.vao());
    texto(ui, &v.titulo_questao, t.titulo, tema::PAINEL_TEXTO, true);
    texto(ui, &v.enunciado, t.tamanho, tema::PAINEL_TEXTO, false);
    if let Some(figura) = &v.figura {
        figura_monoespacada(ui, figura, t.tamanho);
    }
    ui.add_space(t.vao());
    if let Some(letra) = alternativas(ui, &v.alternativas, v.marcada, t) {
        *acao = Some(AcaoProva::Responder(letra));
    }
    ui.add_space(t.vao());
    ui.horizontal_wrapped(|ui| {
        if botao_se(ui, v.marcada.is_some(), ROTULO_LIMPAR, t).clicked() {
            *acao = Some(AcaoProva::Limpar);
        }
        if botao(ui, v.rotulo_marcar, t).clicked() {
            *acao = Some(AcaoProva::Marcar);
        }
        if botao_se(ui, v.tem_anterior, ROTULO_ANTERIOR, t).clicked() {
            *acao = Some(AcaoProva::Anterior);
        }
        if botao_se(ui, v.tem_proxima, ROTULO_PROXIMA, t).clicked() {
            *acao = Some(AcaoProva::Proxima);
        }
    });
}

/// A figura em texto monoespaçado; se as colunas não cabem na largura, ela rola na horizontal (não quebra linha).
pub(crate) fn figura_monoespacada(ui: &mut egui::Ui, figura: &str, tamanho: f32) {
    ScrollArea::horizontal()
        .id_salt("figura")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let texto = RichText::new(figura)
                .monospace()
                .size(0.9 * tamanho)
                .color(tema::PAINEL_TEXTO);
            ui.add(
                Label::new(texto)
                    .selectable(false)
                    .wrap_mode(TextWrapMode::Extend),
            );
        });
}

/// Um botão por questão, em várias linhas se a largura pede. O estado vai no texto do botão (3C?), no rótulo de
/// acessibilidade e na cor; a questão atual tem contorno.
pub(crate) fn grade(ui: &mut egui::Ui, celulas: &[CelulaGrade], t: Tamanhos, acao: &mut Acao) {
    let passo = LARGURA_DA_CELULA + VAO_GRADE;
    let colunas =
        (((ui.available_width() + VAO_GRADE) / passo).floor() as usize).clamp(1, COLUNAS_GRADE_MAX);
    egui::Grid::new("grade-de-questoes")
        .num_columns(colunas)
        .spacing(vec2(VAO_GRADE, VAO_GRADE))
        .show(ui, |ui| {
            for (i, c) in celulas.iter().enumerate() {
                let resposta = celula_da_grade(
                    ui,
                    0.85 * t.tamanho,
                    t.alvo,
                    tema::aspecto_da_celula(c.situacao, c.atual),
                    &c.texto_visivel,
                    &c.rotulo_acessivel,
                    c.atual,
                );
                if resposta.clicked() {
                    *acao = Some(AcaoProva::IrPara(i));
                }
                if (i + 1) % colunas == 0 {
                    ui.end_row();
                }
            }
        });
}

/// O resultado: o título com as saídas e a nota (num cartão) ficam fixos no alto (a lista de questões é longa e rola).
pub(crate) fn resultado(ui: &mut egui::Ui, v: &VisaoResultado, t: Tamanhos, acao: &mut Acao) {
    cabecalho_com_voltar(ui, &v.titulo, true, t, acao);
    cartao(ui, Tom::Neutro, None, |ui| {
        texto(ui, &v.nota, t.titulo, tema::PAINEL_TEXTO, true);
    });
    ui.separator();
    rolavel(ui, |ui| detalhes_do_resultado(ui, v, t, acao));
}

/// O cabeçalho de uma tela da prova: o título e as saídas `extras` (na ordem visual) seguidas de "Voltar à sala", na
/// ponta direita. A saída clicada vira a `acao`.
pub(crate) fn cabecalho_da_prova(
    ui: &mut egui::Ui,
    titulo: &str,
    mut saidas: Vec<SaidaDoCabecalho<'_, AcaoProva>>,
    t: Tamanhos,
    acao: &mut Acao,
) {
    saidas.push(SaidaDoCabecalho {
        rotulo: ROTULO_VOLTAR_SALA,
        principal: false,
        acao: AcaoProva::PedirSaida,
    });
    if let Some(clicada) = cabecalho_de_tela(ui, titulo, t, saidas) {
        *acao = Some(clicada);
    }
}

/// O [`cabecalho_da_prova`] das telas com só as saídas de navegação: com `com_lista`, "Outros simulados" antes de
/// "Voltar à sala".
pub(crate) fn cabecalho_com_voltar(
    ui: &mut egui::Ui,
    titulo: &str,
    com_lista: bool,
    t: Tamanhos,
    acao: &mut Acao,
) {
    let lista = com_lista.then_some(SaidaDoCabecalho {
        rotulo: ROTULO_VOLTAR_LISTA,
        principal: false,
        acao: AcaoProva::Voltar,
    });
    cabecalho_da_prova(ui, titulo, lista.into_iter().collect(), t, acao);
}

fn detalhes_do_resultado(ui: &mut egui::Ui, v: &VisaoResultado, t: Tamanhos, acao: &mut Acao) {
    for linha in &v.linhas {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    ui.add_space(t.vao());
    texto(ui, v.titulo_por_topico, t.tamanho, tema::PAINEL_TEXTO, true);
    for linha in &v.por_topico {
        texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
    }
    ui.add_space(t.vao());
    texto(ui, TITULO_QUESTOES, t.tamanho, tema::PAINEL_TEXTO, true);
    itens_que_abrem(ui, &v.itens, t, acao);
}

/// Os itens do resultado e do histórico: cada um é um botão com o cabeçalho; aberto, mostra as linhas.
pub(crate) fn itens_que_abrem(
    ui: &mut egui::Ui,
    itens: &[ItemResultado],
    t: Tamanhos,
    acao: &mut Acao,
) {
    for (i, item) in itens.iter().enumerate() {
        if botao_largo(ui, &item.cabecalho, t, 0.0, Some(item.aberto), true).clicked() {
            *acao = Some(AcaoProva::AbrirItem(i));
        }
        if item.aberto {
            for linha in &item.linhas {
                texto(ui, linha, t.tamanho, tema::PAINEL_TEXTO, false);
            }
        }
    }
}

/// Marca, na memória da egui, se o foco inicial da confirmação já foi dado (para dá-lo uma só vez por abertura).
fn id_do_foco_da_confirmacao() -> Id {
    Id::unique("foco-da-confirmacao-de-prova")
}

/// A confirmação, numa janela modal: o foco inicial vai ao botão que não destrói nada ("Voltar à prova"), e o que
/// confirma é o principal (azul). Esc, o clique fora e o "Voltar" a descartam.
fn confirmacao(ui: &mut egui::Ui, c: &VisaoConfirmacao, t: Tamanhos, acao: &mut Acao) {
    let id_foco = id_do_foco_da_confirmacao();
    let largura = (0.9 * ui.ctx().content_rect().width()).min(420.0);
    let modal = Modal::new(Id::unique("confirmacao-de-prova"))
        .frame(componentes::moldura_do_papel())
        .show(ui.ctx(), |ui| {
            ui.set_width(largura - 2.0 * tema::MARGEM_PAPEL);
            texto(ui, &c.texto, t.tamanho, tema::PAINEL_TEXTO, false);
            ui.add_space(t.vao());
            ui.horizontal_wrapped(|ui| {
                let voltar = botao(ui, c.voltar, t);
                if !ui.data(|d| d.get_temp::<bool>(id_foco)).unwrap_or(false) {
                    voltar.request_focus();
                    ui.data_mut(|d| d.insert_temp(id_foco, true));
                }
                if voltar.clicked() {
                    *acao = Some(AcaoProva::Cancelar);
                }
                if botao_primario(ui, c.confirmar, t).clicked() {
                    *acao = Some(AcaoProva::Confirmar);
                }
            });
        });
    if modal.should_close() && acao.is_none() {
        *acao = Some(AcaoProva::Cancelar);
    }
}
