//! Testes de tela da trilha de estudo (egui_kittest, sem GPU): o botão da 2ª linha da grade, a tela de estudo com a
//! trilha, a escolha da aula, a aula da vez da sala e o progresso gravado ao concluir a aula. Os textos e as regras vêm
//! do core; os rótulos esperados são lidos de `trilha::visao` (nunca digitados aqui), salvo os que o plano fixa.

use eframe::egui::{self, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_app::persistencia::{ArmazemEmMemoria, salvar_progresso};
use olimpic_core::catalogo;
use olimpic_core::prova::visao::ROTULO_VOLTAR_SALA;
use olimpic_core::trilha::tela::{AVISO_A_AULA_SEGUE, ROTULO_ESTUDO, ROTULO_FOLHA_DE_ESTUDO};
use olimpic_core::trilha::{AulaDaTrilha, CHAVE_PROGRESSO, Trilha, VisaoTrilha, visao};

mod comum;
use comum::*;

/// A visão da trilha com as aulas `dominadas`, calculada pelo core (a mesma que a tela desenha).
fn visao_da(dominadas: &[&str]) -> VisaoTrilha {
    let trilha = Trilha::nova(com_trilha_de(dominadas).progresso().clone());
    visao(
        &trilha,
        &catalogo::mapa_curricular(),
        &catalogo::titulos_das_aulas(),
    )
}

fn aulas_da(v: &VisaoTrilha) -> Vec<&AulaDaTrilha> {
    v.blocos
        .iter()
        .flat_map(|b| &b.topicos)
        .flat_map(|t| &t.aulas)
        .collect()
}

fn rotulo_da_aula(v: &VisaoTrilha, id: &str) -> String {
    aulas_da(v)
        .into_iter()
        .find(|a| a.id == id)
        .unwrap_or_else(|| panic!("a trilha não lista `{id}`"))
        .rotulo
        .clone()
}

/// Ana senta (em `T0`) e a aula começa em `T0 + 5`.
fn sentar_e_esperar_a_aula(h: &mut Harness<'_, EstadoCena>) {
    no_instante(h, T0);
    sentar_pelo_teclado(h);
    no_instante(h, T0 + 5.0);
}

#[test]
fn sem_trilha_nao_ha_botao_de_estudo() {
    let mut h = cena(1280.0, 720.0);
    no_instante(&mut h, T0);
    assert!(sem_no(&h, ROTULO_ESTUDO));
    // O das provas segue lá.
    assert!(!sem_no(&h, olimpic_core::prova::visao::ROTULO_PROVAS));
}

#[test]
fn com_trilha_vazia_a_aula_e_calculo_esperto() {
    let estado = EstadoCena::default().com_trilha(Default::default());
    let mut h = cena_com(1280.0, 720.0, estado);
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
    sentar_e_esperar_a_aula(&mut h);
    assert!(h.state().regencia().motor().is_some());
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
}

#[test]
fn abrir_a_trilha_mostra_resumo_e_4_escolhiveis() {
    let mut h = na_tela_de_estudo(1280.0, 720.0, &[]);
    let v = visao_da(&[]);
    assert_eq!(
        v.resumo,
        "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50"
    );
    assert!(!sem_no(&h, &v.resumo));
    assert!(!sem_no(&h, ROTULO_VOLTAR_SALA));
    // A barra tem as 3 abas e a Trilha é a aberta (as demais têm testes em `revisao_prontidao.rs`).
    assert!(!sem_no(&h, "Trilha, selecionada"));

    let liberadas: Vec<&AulaDaTrilha> = aulas_da(&v).into_iter().filter(|a| a.escolhivel).collect();
    assert_eq!(
        liberadas.len(),
        4,
        "no começo do mapa real, 4 aulas liberadas"
    );
    for aula in &liberadas {
        h.get_by_label(&aula.rotulo).scroll_to_me();
        h.run();
        assert!(
            !desabilitado(&h, &aula.rotulo),
            "{} deveria estar habilitada",
            aula.id
        );
    }
    let bloqueada = rotulo_da_aula(&v, "galinhas-e-coelhos");
    assert!(bloqueada.starts_with("Galinhas e coelhos: quatro métodos"));
    h.get_by_label(&bloqueada).scroll_to_me();
    h.run();
    assert!(desabilitado(&h, &bloqueada));
}

#[test]
fn escolher_aula_muda_a_aula_da_sala() {
    let dominadas = ["calculo-esperto", "estimativa-e-limites"];
    let mut h = na_tela_de_estudo(1280.0, 720.0, &dominadas);
    let v = visao_da(&dominadas);
    let alvo = aulas_da(&v)
        .into_iter()
        .find(|a| a.id == "galinhas-e-coelhos")
        .expect("a trilha lista a piloto");
    assert!(
        alvo.escolhivel,
        "com os dois tópicos dominados, a piloto abre"
    );
    clicar_rolando(&mut h, &alvo.rotulo);
    assert!(existe_com(
        &h,
        "Aula escolhida: Galinhas e coelhos: quatro métodos."
    ));
    assert_eq!(h.state().regencia().aula_id(), "galinhas-e-coelhos");
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(h.state().tela_de_estudo().is_none());
    sentar_e_esperar_a_aula(&mut h);
    assert!(h.state().regencia().motor().is_some());
    assert_eq!(h.state().regencia().aula_id(), "galinhas-e-coelhos");
}

#[test]
fn concluir_a_aula_grava_o_progresso() {
    let mut h = cena_com(1280.0, 720.0, com_trilha_de(&[]));
    sentar_e_esperar_a_aula(&mut h);
    concluir_a_aula(&mut h);
    // No quadro seguinte a conclusão já entrou no progresso.
    no_instante(&mut h, T0 + 6.0);
    let progresso = h.state().progresso();
    assert_eq!(progresso.tentativas("calculo-esperto"), 1);
    assert!(!progresso.aula_dominada("calculo-esperto"));
    // O app grava quando o progresso muda, uma vez.
    assert!(h.state_mut().tomar_progresso_mudou());
    assert!(!h.state_mut().tomar_progresso_mudou());
    let mut armazem: ArmazemEmMemoria = armazem();
    salvar_progresso(&mut armazem, h.state().progresso());
    let json = &armazem.0[CHAVE_PROGRESSO];
    assert!(json.contains(r#""aula":"calculo-esperto""#), "{json}");
    assert!(json.contains(r#""tentativas":1"#), "{json}");
}

#[test]
fn botao_de_estudo_some_com_aula() {
    let mut h = cena_com(1280.0, 720.0, com_trilha_de(&[]));
    no_instante(&mut h, T0);
    assert!(!sem_no(&h, ROTULO_ESTUDO));
    sentar_e_esperar_a_aula(&mut h);
    assert!(h.state().regencia().motor().is_some());
    assert!(sem_no(&h, ROTULO_ESTUDO));
}

#[test]
fn tela_de_estudo_cabe_na_menor_tela() {
    let mut h = na_tela_de_estudo(320.0, 360.0, &[]);
    let folha = retangulo(&h, ROTULO_FOLHA_DE_ESTUDO);
    assert!(folha.contains_rect(retangulo(&h, ROTULO_VOLTAR_SALA)));
    let v = visao_da(&[]);
    let aulas = aulas_da(&v);
    // O resumo e a instrução ocupam a menor tela quase toda: a 1ª aula fica por rolar, e rolada cabe na folha.
    h.get_by_label(&aulas[0].rotulo).scroll_to_me();
    h.run();
    assert!(folha.contains_rect(retangulo(&h, &aulas[0].rotulo)));
    // A lista rola até o último bloco, que fica à vista dentro da folha.
    let ultimo = &v.blocos.last().expect("há blocos").titulo;
    h.get_by_label(ultimo).scroll_to_me();
    h.run();
    assert!(folha.contains_rect(retangulo(&h, ultimo)));
    // E o clique numa aula liberada fora da vista funciona rolando.
    let ultima_liberada = aulas
        .iter()
        .rev()
        .find(|a| a.escolhivel)
        .expect("há liberadas");
    clicar_rolando(&mut h, &ultima_liberada.rotulo);
    assert_eq!(h.state().regencia().aula_id(), ultima_liberada.id);
}

#[test]
fn esc_fecha_a_tela_de_estudo() {
    let mut h = na_tela_de_estudo(1280.0, 720.0, &[]);
    assert!(h.state().tela_de_estudo().is_some());
    assert!(!sem_no(&h, ROTULO_FOLHA_DE_ESTUDO));
    foco(&mut h, Key::Escape);
    assert!(h.state().tela_de_estudo().is_none());
    assert!(sem_no(&h, ROTULO_FOLHA_DE_ESTUDO));
    assert!(!sem_no(&h, ROTULO_ESTUDO));
}

#[test]
fn esc_desenha_o_quadro_antes_de_fechar() {
    let mut h = na_tela_de_estudo(1280.0, 720.0, &[]);
    // Um só quadro, com o Esc apertado (`key_press` enfileira apertar e soltar em dois quadros).
    h.input_mut().events.push(egui::Event::Key {
        key: Key::Escape,
        physical_key: Some(Key::Escape),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    // No quadro do Esc a folha ainda é desenhada (o quadro não sai em branco); a tela some no seguinte.
    assert!(!sem_no(&h, ROTULO_FOLHA_DE_ESTUDO));
    assert!(h.state().tela_de_estudo().is_none());
    h.run();
    assert!(sem_no(&h, ROTULO_FOLHA_DE_ESTUDO));
}

#[test]
fn escolher_na_contagem_nao_troca_a_aula_de_agora() {
    let mut h = cena_com(1280.0, 720.0, com_trilha_de(&[]));
    no_instante(&mut h, T0);
    sentar_pelo_teclado(&mut h);
    // A contagem corre (a aula ainda não começou) e o botão da trilha segue à mão.
    assert!(h.state().regencia().motor().is_none());
    clicar(&mut h, ROTULO_ESTUDO);
    let v = visao_da(&[]);
    let outra = aulas_da(&v)
        .into_iter()
        .find(|a| a.escolhivel && a.id != "calculo-esperto")
        .expect("há outra aula liberada");
    clicar_rolando(&mut h, &outra.rotulo);
    assert!(existe_com(&h, AVISO_A_AULA_SEGUE));
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
    // A contagem acaba com a tela aberta: a aula que começa é a de agora, não a escolhida.
    no_instante(&mut h, T0 + 5.0);
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
    assert!(h.state().regencia().motor().is_some());
}
