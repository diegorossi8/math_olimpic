//! Testes de tela do rascunho do aluno (egui_kittest, sem GPU), com a fixture mínima e relógio simulado: abrir e
//! fechar, riscar, borracha, desfazer, limpar, vida do rascunho e posição da folha em todas as telas testadas.

use eframe::egui::accesskit::Toggled;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_core::caderno::CadernoErros;
use olimpic_core::rascunho::{Ferramenta, ModoRascunho, ROTULO_RASCUNHO, layout_rascunho};
use olimpic_core::sala::{self, ROTULO_FAIXA_AULA};

mod comum;
use comum::*;

const RASCUNHO: &str = ROTULO_RASCUNHO;
const VAZIA: &str = "Folha de rascunho (vazia)";
const UM_TRACO: &str = "Folha de rascunho (1 traço)";
const DOIS_TRACOS: &str = "Folha de rascunho (2 traços)";

fn aula_na_pergunta(id: &str) -> (Harness<'static, EstadoCena>, f64) {
    let mut h = em_aula_com(1280.0, 720.0, CadernoErros::default());
    let t = ir_para_pergunta(&mut h, T0 + 5.0, id);
    (h, t)
}

/// Em r1, com o rascunho aberto.
fn r1_com_rascunho() -> Harness<'static, EstadoCena> {
    let (mut h, _) = aula_na_pergunta("r1");
    abrir(&mut h);
    h
}

fn abrir(h: &mut Harness<'_, EstadoCena>) {
    clicar(h, RASCUNHO);
    let _ = h.get_by_label(VAZIA);
}

/// O botão do rascunho está marcado como selecionado (rascunho aberto), como o leitor de tela o vê.
fn botao_selecionado(h: &Harness<'_, EstadoCena>) -> bool {
    h.get_by_label(RASCUNHO).accesskit_node().toggled() == Some(Toggled::True)
}

fn folha(h: &Harness<'_, EstadoCena>) -> Rect {
    h.get_by_role(Role::Canvas).rect()
}

fn nome_da_folha(h: &Harness<'_, EstadoCena>) -> String {
    h.get_by_role(Role::Canvas)
        .accesskit_node()
        .label()
        .expect("rótulo da folha")
}

fn sem_folha(h: &Harness<'_, EstadoCena>) -> bool {
    h.query_by_role(Role::Canvas).is_none()
}

/// Um traço de `de` até `para`: o ponteiro pressiona, anda duas vezes no mesmo quadro (meio e fim) e solta.
fn riscar(h: &mut Harness<'_, EstadoCena>, de: Pos2, para: Pos2) {
    h.hover_at(de);
    h.drag_at(de);
    h.run();
    h.hover_at(de + (para - de) / 2.0);
    h.hover_at(para);
    h.run();
    h.drop_at(para);
    h.run();
}

fn desabilitado(h: &Harness<'_, EstadoCena>, rotulo: &str) -> bool {
    h.get_by_label(rotulo).accesskit_node().is_disabled()
}

fn ferramenta(h: &Harness<'_, EstadoCena>) -> Ferramenta {
    h.state()
        .regencia()
        .rascunho_visivel()
        .expect("rascunho visível")
        .ferramenta()
}

/// Do canto esquerdo ao direito da folha, a `fracao` da altura.
fn faixa_da_folha(h: &Harness<'_, EstadoCena>, fracao: f32) -> (Pos2, Pos2) {
    let f = folha(h);
    let y = f.min.y + fracao * f.height();
    (
        Pos2::new(f.min.x + 0.2 * f.width(), y),
        Pos2::new(f.min.x + 0.6 * f.width(), y),
    )
}

#[test]
fn abre_e_fecha_pelo_botao_e_pela_tecla_r() {
    let (mut h, _) = aula_na_pergunta("r1");
    assert!(sem_folha(&h));
    let antes = retangulo(&h, RASCUNHO);
    assert!(!botao_selecionado(&h));
    clicar(&mut h, RASCUNHO);
    let _ = h.get_by_label(VAZIA);
    // O botão continua "Rascunho", no mesmo lugar, e passa a vir selecionado.
    assert!(botao_selecionado(&h));
    let depois = retangulo(&h, RASCUNHO);
    assert!((antes.min - depois.min).abs().max_elem() < 0.5);
    assert!((antes.size() - depois.size()).abs().max_elem() < 0.5);
    // A dica da folha vazia está na tela.
    let _ = h.get_by_label(olimpic_core::rascunho::DICA_FOLHA_VAZIA);
    // R fecha (o foco já saiu do campo ao clicar no botão) e o nó some; R abre de novo.
    foco(&mut h, Key::R);
    assert!(sem_folha(&h));
    assert!(!botao_selecionado(&h));
    foco(&mut h, Key::R);
    let _ = h.get_by_label(VAZIA);
    clicar(&mut h, RASCUNHO);
    assert!(sem_folha(&h));
    assert!(!botao_selecionado(&h));
}

#[test]
fn sem_pergunta_nao_ha_rascunho() {
    let mut h = em_aula_com(1280.0, 720.0, CadernoErros::default());
    no_instante(&mut h, T0 + 9.0);
    assert!(
        h.state()
            .regencia()
            .atendimento()
            .posicao_pergunta()
            .is_none()
    );
    foco(&mut h, Key::R);
    assert!(sem_folha(&h));
    assert!(sem_no(&h, RASCUNHO));
    assert!(!h.state().regencia().atendimento().rascunho_aberto());
}

#[test]
fn riscar_desenha_um_traco_com_todos_os_pontos() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    let rascunho = h.state().regencia().rascunho_visivel().unwrap();
    let tracos: Vec<_> = rascunho.tracos().collect();
    assert_eq!(tracos.len(), 1);
    // Pressionar, os dois movimentos do mesmo quadro e o fim (que repete o último ponto e não entra).
    assert_eq!(tracos[0].pontos.len(), 3, "{:?}", tracos[0].pontos);
    // Os pontos são relativos à folha.
    let f = folha(&h);
    let primeiro = tracos[0].pontos[0];
    assert!((primeiro.x - (de.x - f.min.x)).abs() < 1.0);
    assert!((primeiro.y - (de.y - f.min.y)).abs() < 1.0);
    // Nada foi enviado como resposta.
    assert!(sem_no(&h, "Ainda não."));
}

/// O toque e os movimentos chegam no mesmo quadro (o ponteiro estava parado sobre a folha): o traço começa no toque, e
/// não no último movimento do quadro. O `Harness` roda um quadro por evento enfileirado (`hover_at`, `drag_at`), o que
/// nunca junta toque e movimentos; por isso os eventos entram direto na entrada do próximo quadro (`input_mut`).
#[test]
fn toque_e_movimentos_no_mesmo_quadro_comecam_no_toque() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.4);
    h.hover_at(de);
    h.run();
    let meio = de + (para - de) / 2.0;
    let botao = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.input_mut().events.extend([
        botao(de, true),
        Event::PointerMoved(meio),
        Event::PointerMoved(para),
    ]);
    h.run();
    h.input_mut().events.push(botao(para, false));
    h.run();
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    let f = folha(&h);
    let rascunho = h.state().regencia().rascunho_visivel().unwrap();
    let primeiro = rascunho.tracos().next().expect("um traço").pontos[0];
    let ponto = Pos2::new(primeiro.x, primeiro.y);
    assert!(
        (ponto - (de - f.min).to_pos2()).length() < 1.0,
        "o traço não começa no toque: {ponto:?}"
    );
}

#[test]
fn toque_faz_um_pingo() {
    let mut h = r1_com_rascunho();
    let centro = folha(&h).center();
    h.drag_at(centro);
    h.run();
    h.drop_at(centro);
    h.run();
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    let rascunho = h.state().regencia().rascunho_visivel().unwrap();
    assert_eq!(rascunho.total_pontos(), 1);
}

#[test]
fn borracha_pelo_botao_e_pela_tecla_b() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    // Pelo botão: o rótulo alterna entre "Usar borracha" e "Usar caneta".
    clicar(&mut h, "Usar borracha");
    assert_eq!(ferramenta(&h), Ferramenta::Borracha);
    assert!(sem_no(&h, "Usar borracha"));
    riscar(&mut h, de + vec2(0.0, 2.0), para + vec2(0.0, 2.0));
    assert_eq!(nome_da_folha(&h), VAZIA);
    // Pela tecla B, de volta à caneta e à borracha.
    foco(&mut h, Key::B);
    assert_eq!(ferramenta(&h), Ferramenta::Caneta);
    let _ = h.get_by_label("Usar borracha");
    riscar(&mut h, de, para);
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    foco(&mut h, Key::B);
    assert_eq!(ferramenta(&h), Ferramenta::Borracha);
    let _ = h.get_by_label("Usar caneta");
    riscar(&mut h, de, para);
    assert_eq!(nome_da_folha(&h), VAZIA);
}

#[test]
fn desfazer_e_limpar_tudo() {
    let mut h = r1_com_rascunho();
    assert!(desabilitado(&h, "Desfazer"));
    assert!(desabilitado(&h, "Limpar tudo"));
    let (a, b) = faixa_da_folha(&h, 0.3);
    let (c, d) = faixa_da_folha(&h, 0.7);
    riscar(&mut h, a, b);
    riscar(&mut h, c, d);
    assert_eq!(nome_da_folha(&h), DOIS_TRACOS);
    assert!(!desabilitado(&h, "Desfazer"));
    assert!(!desabilitado(&h, "Limpar tudo"));
    clicar(&mut h, "Limpar tudo");
    assert_eq!(nome_da_folha(&h), VAZIA);
    assert!(desabilitado(&h, "Limpar tudo"));
    // D desfaz a limpeza; o botão "Desfazer", o último traço.
    foco(&mut h, Key::D);
    assert_eq!(nome_da_folha(&h), DOIS_TRACOS);
    clicar(&mut h, "Desfazer");
    assert_eq!(nome_da_folha(&h), UM_TRACO);
}

#[test]
fn riscar_sobre_as_carteiras_nao_mexe_nos_alunos() {
    let mut h = r1_com_rascunho();
    let (l, _) = layout_na_tela(&h);
    let lr = layout_rascunho(&l);
    assert_eq!(lr.modo, ModoRascunho::LadoALado);
    // A folha está sobre o painel, que cobre as carteiras.
    assert!(l.painel.contem(&lr.folha));
    let antes = situacao(&h, ANA);
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    riscar(&mut h, para, de + vec2(0.0, 30.0));
    assert_eq!(nome_da_folha(&h), DOIS_TRACOS);
    assert_eq!(situacao(&h, ANA), antes);
    assert!(h.state().destaque().is_none());
}

#[test]
fn errar_mantem_e_seguir_apaga() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    // Errar: o traço continua. O campo perde o foco ao riscar, então clica nele antes de digitar.
    campo(&h).click();
    h.run();
    campo(&h).type_text("7");
    h.run();
    foco(&mut h, Key::Enter);
    let _ = h.get_by_label("Ainda não.");
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    // Acertar: o traço continua com a pergunta encerrada.
    campo(&h).type_text("8");
    h.run();
    foco(&mut h, Key::Enter);
    let _ = h.get_by_label("Correto!");
    assert_eq!(nome_da_folha(&h), UM_TRACO);
    // Seguir a aula apaga o rascunho, que continua aberto na pergunta seguinte.
    clicar(&mut h, "Seguir a aula");
    ir_para_pergunta(&mut h, T0 + 20.0, "a1");
    assert_eq!(nome_da_folha(&h), VAZIA);
    assert!(botao_selecionado(&h));
}

#[test]
fn teclas_no_campo_nao_mexem_no_rascunho() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    campo(&h).click();
    h.run();
    assert!(campo(&h).is_focused());
    campo(&h).type_text("rbd");
    h.run();
    assert_eq!(campo(&h).value().as_deref(), Some("rbd"));
    assert!(h.state().regencia().atendimento().rascunho_aberto());
    assert_eq!(ferramenta(&h), Ferramenta::Caneta);
    assert_eq!(nome_da_folha(&h), UM_TRACO, "o D não desfez");
}

#[test]
fn caderno_esconde_e_devolve_o_rascunho() {
    let mut h = r1_com_rascunho();
    let (de, para) = faixa_da_folha(&h, 0.5);
    riscar(&mut h, de, para);
    foco(&mut h, Key::C);
    assert!(sem_folha(&h));
    assert!(sem_no(&h, RASCUNHO));
    foco(&mut h, Key::C);
    assert_eq!(nome_da_folha(&h), UM_TRACO);
}

#[test]
fn folha_no_lugar_do_layout_em_todas_as_telas() {
    for (w, hh) in sala::telas_testadas() {
        let mut h = em_aula_com(w, hh, CadernoErros::default());
        ir_para_pergunta(&mut h, T0 + 5.0, "r1");
        let (l, origem) = layout_na_tela(&h);
        let lr = layout_rascunho(&l);
        let alternar = na_tela(origem, &lr.alternar);
        let perto = |a: Rect, b: Rect| {
            (a.min - b.min).abs().max_elem() < 0.5 && (a.size() - b.size()).abs().max_elem() < 0.5
        };
        assert!(
            perto(retangulo(&h, RASCUNHO), alternar),
            "{w}x{hh}: botão (fechado) fora do lugar"
        );
        abrir(&mut h);
        assert!(
            perto(retangulo(&h, RASCUNHO), alternar),
            "{w}x{hh}: botão (aberto) fora do lugar"
        );
        let esperada = na_tela(origem, &lr.folha);
        assert!(
            perto(folha(&h), esperada),
            "{w}x{hh}: folha {:?} e a do layout {esperada:?}",
            folha(&h)
        );
        let rotulos = ["Usar borracha", "Desfazer", "Limpar tudo"];
        for (rotulo, r) in rotulos.iter().zip(&lr.ferramentas) {
            assert!(
                perto(retangulo(&h, rotulo), na_tela(origem, r)),
                "{w}x{hh}: \"{rotulo}\" fora do lugar"
            );
        }
        if lr.modo == ModoRascunho::Frente {
            assert!(
                (w, hh) == (sala::LARGURA_MINIMA, sala::ALTURA_MINIMA),
                "{w}x{hh}: só a tela mínima usa o modo frente entre as testadas"
            );
            let frente = na_tela(origem, &l.frente);
            assert!(frente.contains_rect(folha(&h)), "{w}x{hh}");
            assert!(
                !folha(&h).intersects(retangulo(&h, ROTULO_FAIXA_AULA)),
                "{w}x{hh}: a folha cobre a faixa da aula"
            );
        }
        // Riscar no centro da folha dá um traço (inclusive na tela mínima).
        let centro = folha(&h).center();
        riscar(&mut h, centro - vec2(15.0, 0.0), centro + vec2(15.0, 0.0));
        assert_eq!(nome_da_folha(&h), UM_TRACO, "{w}x{hh}");
    }
}
