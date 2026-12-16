//! Testes de tela da revisão de UX da sala e do painel da aula (egui_kittest, sem GPU): o convite na lousa ociosa, o
//! retorno da resposta e as páginas do caderno em cartões, e o alvo do botão "Responder".

use eframe::egui::{Color32, Rect, Role, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_core::caderno::{self, CadernoErros};
use olimpic_core::identidade;
use olimpic_core::motor::ROTULO_FECHAR_RESUMO;
use olimpic_core::sala::{self, ROTULO_PAINEL};
use olimpic_core::trilha::COMO_COMECAR;

mod comum;
use comum::*;

/// A lousa ociosa diz como começar (o mesmo texto da aba Trilha), inteiro dentro da lousa, em toda tela testada.
#[test]
fn lousa_ociosa_diz_como_comecar() {
    for (w, h) in sala::telas_testadas() {
        let tela = cena(w, h);
        let _ = tela.get_by_label(COMO_COMECAR);
        assert!(
            na_lousa(&tela, COMO_COMECAR),
            "{w}x{h}: o convite {:?} sai da lousa {:?}",
            retangulo(&tela, COMO_COMECAR),
            retangulo(&tela, sala::ROTULO_LOUSA)
        );
    }
}

/// Em 720x1280 o subtítulo cabe numa linha (sem a palavra órfã): a altura dele não passa de 1,6 vez a de uma linha só.
#[test]
fn subtitulo_da_lousa_cabe_numa_linha() {
    let tela = cena(720.0, 1280.0);
    let prova = identidade::PROVAS_ALVO[0].rotulo();
    let uma_linha = retangulo(&tela, &prova).height();
    let subtitulo = retangulo(&tela, identidade::SUBTITULO).height();
    assert!(
        subtitulo < 1.6 * uma_linha,
        "o subtítulo tem {subtitulo} de altura e uma linha tem {uma_linha}"
    );
}

/// A aula mínima na pergunta `id`, na tela 1280x720.
fn na_pergunta(id: &str) -> Harness<'static, EstadoCena> {
    let mut h = em_aula_com(1280.0, 720.0, CadernoErros::default());
    ir_para_pergunta(&mut h, T0 + 5.0, id);
    h
}

fn digitar_e_enter(h: &mut Harness<'_, EstadoCena>, texto: &str) {
    campo(h).type_text(texto);
    h.run();
    foco(h, eframe::egui::Key::Enter);
}

/// Errar a pergunta numérica põe o retorno num cartão: um nó `Group` com o título do feedback, que contém a 1ª linha.
#[test]
fn retorno_da_resposta_vem_num_cartao() {
    let mut h = na_pergunta("a1");
    digitar_e_enter(&mut h, "10");
    let feedback = h
        .state()
        .regencia()
        .visao_pergunta()
        .and_then(|v| v.feedback)
        .expect("a resposta errada dá retorno");
    let primeira = feedback
        .linhas
        .first()
        .expect("o retorno tem linhas")
        .clone();
    let cartao = h
        .query_all_by_role(Role::Group)
        .find(|g| g.accesskit_node().label().as_deref() == Some(feedback.titulo.as_str()))
        .unwrap_or_else(|| panic!("sem cartão \"{}\"", feedback.titulo))
        .rect();
    let linha = retangulo(&h, &primeira);
    assert!(
        cartao.contains_rect(linha),
        "a 1ª linha {linha:?} fora do cartão {cartao:?}"
    );
    assert!(
        retangulo(&h, ROTULO_PAINEL).contains_rect(cartao),
        "o cartão sai do painel"
    );
}

/// Com dois erros, o caderno aberto tem um cartão por página (um `Group` com o cabeçalho de cada uma).
#[test]
fn paginas_do_caderno_em_cartoes() {
    let mut h = na_pergunta("a1");
    digitar_e_enter(&mut h, "10");
    ir_para_pergunta(&mut h, T0 + 100.0, "v2");
    clicar(&mut h, "A) 10");
    let _ = h.get_by_label("Caderno de erros (2)");
    clicar(&mut h, "Caderno de erros (2)");
    let itens: Vec<String> = caderno::visao(
        &h.state().caderno().do_aluno(h.state().foco().id()),
        dia(),
        "Ana",
    )
    .itens
    .into_iter()
    .map(|i| i.cabecalho)
    .collect();
    assert_eq!(itens.len(), 2);
    for cabecalho in &itens {
        assert!(
            h.query_all_by_role(Role::Group)
                .any(|g| g.accesskit_node().label().as_deref() == Some(cabecalho.as_str())),
            "sem cartão \"{cabecalho}\""
        );
    }
}

/// O botão "Responder" tem a altura do alvo do painel: `(0,075 · altura do painel).clamp(24, 44)`.
#[test]
fn responder_tem_o_alvo_do_painel() {
    let mut h = na_pergunta("a1");
    let painel = retangulo(&h, ROTULO_PAINEL);
    let alvo = (0.075 * painel.height()).clamp(24.0, 44.0);
    h.run();
    let responder = h.get_by_label("Responder").rect();
    assert!(
        responder.height() >= alvo - 0.5,
        "\"Responder\" tem {} e o alvo é {alvo}",
        responder.height()
    );
}

/// Os retângulos preenchidos do último quadro (abre os grupos de formas), na ordem em que foram pintados.
fn retangulos_pintados(h: &Harness<'_, EstadoCena>) -> Vec<(Rect, Color32)> {
    fn abrir(forma: &Shape, destino: &mut Vec<(Rect, Color32)>) {
        match forma {
            Shape::Vec(filhas) => filhas.iter().for_each(|f| abrir(f, destino)),
            Shape::Rect(r) => destino.push((r.rect, r.fill)),
            _ => {}
        }
    }
    let mut todos = Vec::new();
    for recortada in &h.output().shapes {
        abrir(&recortada.shape, &mut todos);
    }
    todos
}

/// O fundo com que o nó `rotulo` foi pintado: o último retângulo opaco com a mesma área do nó dele (uma folga de 1,5 px;
/// o contorno transparente por cima do fundo não conta).
fn fundo_do_botao(h: &Harness<'_, EstadoCena>, rotulo: &str) -> Color32 {
    let no = retangulo(h, rotulo);
    retangulos_pintados(h)
        .into_iter()
        .filter(|(r, fundo)| {
            *fundo != Color32::TRANSPARENT
                && no.expand(1.5).contains_rect(*r)
                && r.expand(1.5).contains_rect(no)
        })
        .map(|(_, fundo)| fundo)
        .next_back()
        .unwrap_or_else(|| panic!("nenhum fundo pintado para \"{rotulo}\" {no:?}"))
}

/// O botão de ação principal da tela ("Responder", "Seguir a aula", "Fechar resumo") tem fundo próprio, diferente do
/// do botão comum ("Velocidade 1×", sempre habilitado, sem a opacidade de desabilitado): sem o primário (P2) os quatro
/// parecem iguais.
#[test]
fn acao_principal_tem_fundo_proprio() {
    let comum = |h: &Harness<'_, EstadoCena>| fundo_do_botao(h, "Velocidade 1×");

    let h = na_pergunta("a1");
    assert_ne!(
        fundo_do_botao(&h, "Responder"),
        comum(&h),
        "\"Responder\" pintado como botão comum"
    );

    let mut h = na_pergunta("v2");
    clicar(&mut h, "E) Não existem dois inteiros assim");
    assert_ne!(
        fundo_do_botao(&h, "Seguir a aula"),
        comum(&h),
        "\"Seguir a aula\" pintado como botão comum"
    );

    let mut h = na_pergunta("p3");
    clicar(&mut h, "Pular pergunta");
    assert_ne!(
        fundo_do_botao(&h, ROTULO_FECHAR_RESUMO),
        comum(&h),
        "\"Fechar resumo\" pintado como botão comum"
    );
}

/// A recusa da entrada ("não é número") vem num cartão: a mensagem fica dentro de um retângulo próprio, dentro do papel
/// do painel (o nó `ROTULO_PAINEL`), menor que ele e com fundo diferente do dele (P3).
#[test]
fn recusa_da_entrada_vem_num_cartao() {
    let mut h = na_pergunta("a1");
    digitar_e_enter(&mut h, "abc");
    let mensagem = h
        .state()
        .regencia()
        .visao_pergunta()
        .and_then(|v| v.mensagem_entrada)
        .expect("texto que não é número é recusado");
    let rect = retangulo(&h, &mensagem);
    let papel_rect = retangulo(&h, ROTULO_PAINEL);
    let papel = fundo_do_botao(&h, ROTULO_PAINEL);
    let cartoes: Vec<(Rect, Color32)> = retangulos_pintados(&h)
        .into_iter()
        .filter(|(r, fundo)| {
            r.contains_rect(rect)
                && papel_rect.expand(1.5).contains_rect(*r)
                && r.area() < papel_rect.area()
                && *fundo != papel
                && *fundo != Color32::TRANSPARENT
        })
        .collect();
    assert!(
        !cartoes.is_empty(),
        "a mensagem {rect:?} não tem cartão próprio dentro do papel {papel_rect:?} ({papel:?})"
    );
}
