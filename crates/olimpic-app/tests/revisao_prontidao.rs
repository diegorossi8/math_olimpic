//! Testes de tela das abas "Revisão" e "Prontidão" da tela de estudo (egui_kittest, sem GPU), com a data fixa de
//! `dia()` (05/12/2026) e o caderno de `caderno_com_vencidas` (3 páginas que vencem hoje: a pergunta da piloto, a
//! objetiva `obmep-f1-1-q01` e a discursiva `obmep-f2-1-q1`, nesta ordem). Os textos esperados vêm do core (as
//! constantes e as regras); só os que o plano fixa estão digitados.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::persistencia::{ArmazemEmMemoria, salvar};
use olimpic_app::{EstadoCena, TECLAS_ALTERNATIVAS};
use olimpic_core::aula::{Letra, Numero};
use olimpic_core::avaliacao::{ErroEntrada, rotulo_da_alternativa};
use olimpic_core::banco::{Estilo, Gabarito};
use olimpic_core::caderno::Origem;
use olimpic_core::caderno::{
    CHAVE_CADERNO, CadernoErros, EntradaCaderno, REVISAO_VAZIA, ROTULO_ACERTEI,
    ROTULO_CONCLUIR_REVISAO, ROTULO_ERREI, ROTULO_PROXIMA_QUESTAO, ROTULO_VER_SOLUCAO,
};
use olimpic_core::data::Data;
use olimpic_core::historico::{HistoricoDeProvas, RegistroDeProva};
use olimpic_core::motor::atendimento::{ROTULO_RESPONDER, TITULO_CORRETO};
use olimpic_core::prontidao::AVISO_PRONTIDAO;
use olimpic_core::prova::MotivoEntrega;
use olimpic_core::prova::visao::ROTULO_VOLTAR_SALA;
use olimpic_core::trilha::tela::{ROTULO_ESTUDO, ROTULO_FOLHA_DE_ESTUDO};

mod comum;
use comum::*;

const OBJETIVA: &str = "obmep-f1-1-q01";
const DISCURSIVA: &str = "obmep-f2-1-q1";

fn na_revisao(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let mut h = no_estudo_com(
        largura,
        altura,
        caderno_com_vencidas(dia()),
        HistoricoDeProvas::default(),
    );
    clicar(&mut h, "Revisão (3)");
    h
}

/// A página do caderno desta pergunta, como o caderno a guarda agora.
fn pagina(h: &Harness<'_, EstadoCena>, pergunta: &str) -> EntradaCaderno {
    h.state()
        .caderno()
        .entradas()
        .iter()
        .find(|e| e.pergunta_id == pergunta)
        .cloned()
        .unwrap_or_else(|| panic!("o caderno não tem {pergunta}"))
}

fn dia_de(d: u8) -> Data {
    Data::civil(2026, 12, d).expect("data válida")
}

/// A tecla do teclado que responde com a letra (1 a 5).
fn tecla_da(letra: Letra) -> eframe::egui::Key {
    TECLAS_ALTERNATIVAS
        .iter()
        .find(|(_, l)| *l == letra)
        .map(|(k, _)| *k)
        .expect("toda letra tem tecla")
}

fn letra_certa(id: &str) -> Letra {
    let Gabarito::Objetiva(mc) = questao_do_banco(id).gabarito else {
        panic!("{id} é objetiva")
    };
    mc.correta
}

/// Responde certo a 1ª página (numérica da piloto): digita e clica em "Responder".
fn acertar_a_piloto(h: &mut Harness<'_, EstadoCena>) {
    let (_, certa) = pergunta_da_piloto();
    digitar(h, 0, &certa);
    clicar(h, ROTULO_RESPONDER);
}

/// Responde certo as 2 primeiras páginas (a numérica e a objetiva) e chega à discursiva.
fn ate_a_discursiva(h: &mut Harness<'_, EstadoCena>) {
    acertar_a_piloto(h);
    clicar(h, ROTULO_PROXIMA_QUESTAO);
    foco(h, tecla_da(letra_certa(OBJETIVA)));
    clicar(h, ROTULO_PROXIMA_QUESTAO);
}

#[test]
fn aba_revisao_mostra_a_contagem() {
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        caderno_com_vencidas(dia()),
        HistoricoDeProvas::default(),
    );
    assert!(!sem_no(&h, "Trilha, selecionada"));
    assert!(!sem_no(&h, "Revisão (3)"));
    assert!(!sem_no(&h, "Prontidão"));
    clicar(&mut h, "Revisão (3)");
    // A aba aberta diz que está selecionada, e a fila é a de hoje.
    assert!(!sem_no(&h, "Revisão (3), selecionada"));
    assert!(existe_com(&h, "Questão 1 de 3"));
    assert!(sem_no(&h, "Trilha, selecionada"));
    // Sem caderno, a contagem é zero.
    let h = no_estudo_com(
        1280.0,
        720.0,
        CadernoErros::default(),
        HistoricoDeProvas::default(),
    );
    assert!(!sem_no(&h, "Revisão (0)"));
}

#[test]
fn pergunta_de_aula_certa_grava_o_caderno() {
    let mut h = na_revisao(1280.0, 720.0);
    let (id, _) = pergunta_da_piloto();
    acertar_a_piloto(&mut h);
    assert!(existe_com(
        &h,
        "Revisão do caderno de erros: 1 de 3 acertos seguidos."
    ));
    let e = pagina(&h, &id);
    assert_eq!(e.acertos_seguidos, 1);
    assert_eq!(e.proxima_revisao(), Some(dia_de(11)));
    // A contagem da aba cai para as que ainda vencem.
    assert!(!sem_no(&h, "Revisão (2), selecionada"));
    // O caderno mudou e o app o grava.
    assert!(h.state_mut().tomar_caderno_mudou());
    let mut armazem: ArmazemEmMemoria = armazem();
    salvar(&mut armazem, h.state().caderno());
    let json = &armazem.0[CHAVE_CADERNO];
    assert!(json.contains(r#""acertos_seguidos":1"#), "{json}");
    // O resultado sai sozinho: a tentativa é uma só.
    assert!(sem_no(&h, ROTULO_RESPONDER));
}

#[test]
fn objetiva_do_banco_errada_reagenda() {
    let mut h = na_revisao(1280.0, 720.0);
    acertar_a_piloto(&mut h);
    clicar(&mut h, ROTULO_PROXIMA_QUESTAO);
    assert!(existe_com(&h, "Questão 2 de 3"));
    let errada = primeira_errada(&questao_do_banco(OBJETIVA));
    foco(&mut h, tecla_da(errada));
    assert!(existe_com(
        &h,
        "Revisão do caderno de erros: a contagem voltou a 0; nova revisão em +1 dia."
    ));
    let e = pagina(&h, OBJETIVA);
    assert_eq!(e.acertos_seguidos, 0);
    assert_eq!(e.proxima_revisao(), Some(dia_de(6)));
    // As teclas não respondem duas vezes.
    foco(&mut h, tecla_da(letra_certa(OBJETIVA)));
    assert_eq!(pagina(&h, OBJETIVA).acertos_seguidos, 0);
}

#[test]
fn clicar_numa_alternativa_responde() {
    let mut h = na_revisao(1280.0, 720.0);
    acertar_a_piloto(&mut h);
    clicar(&mut h, ROTULO_PROXIMA_QUESTAO);
    let Gabarito::Objetiva(mc) = questao_do_banco(OBJETIVA).gabarito else {
        panic!("{OBJETIVA} é objetiva")
    };
    clicar_rolando(&mut h, &rotulo_da_alternativa(&mc, mc.correta));
    assert_eq!(pagina(&h, OBJETIVA).acertos_seguidos, 1);
    assert!(existe_com(&h, "Correto!"));
}

#[test]
fn entrada_invalida_nao_gasta() {
    let mut h = na_revisao(1280.0, 720.0);
    let (id, certa) = pergunta_da_piloto();
    digitar(&mut h, 0, "abc");
    clicar(&mut h, ROTULO_RESPONDER);
    assert!(!sem_no(&h, &ErroEntrada::NaoENumero.mensagem("abc")));
    assert!(existe_com(&h, "Questão 1 de 3"), "a questão segue aberta");
    assert!(!h.state_mut().tomar_caderno_mudou());
    assert_eq!(pagina(&h, &id).acertos_seguidos, 0);
    // Corrigir e responder vale: a 1ª tentativa foi só a entrada inválida. Enter também responde.
    campo(&h).focus();
    h.run();
    for _ in 0..3 {
        foco(&mut h, eframe::egui::Key::Backspace);
    }
    campo(&h).type_text(&certa);
    h.run();
    foco(&mut h, eframe::egui::Key::Enter);
    assert_eq!(pagina(&h, &id).acertos_seguidos, 1);
}

#[test]
fn discursiva_por_autoavaliacao() {
    let mut h = na_revisao(1280.0, 720.0);
    ate_a_discursiva(&mut h);
    assert!(existe_com(&h, "Questão 3 de 3"));
    // Sem gabarito: nada de alternativas nem campo; só "Ver a solução".
    assert!(campos(&h).is_empty());
    assert!(sem_no(&h, ROTULO_ACERTEI) && sem_no(&h, ROTULO_ERREI));
    clicar(&mut h, ROTULO_VER_SOLUCAO);
    assert!(!sem_no(&h, ROTULO_ACERTEI));
    assert!(!sem_no(&h, ROTULO_ERREI));
    assert_eq!(
        pagina(&h, DISCURSIVA).acertos_seguidos,
        0,
        "ainda não marcou"
    );
    clicar(&mut h, ROTULO_ACERTEI);
    assert_eq!(pagina(&h, DISCURSIVA).acertos_seguidos, 1);
    // Era a última: o botão diz que conclui, e o fim conta as certas.
    clicar(&mut h, ROTULO_CONCLUIR_REVISAO);
    assert!(!sem_no(&h, "Revisão concluída: 3 de 3 certas."));
}

#[test]
fn errei_na_autoavaliacao_zera_a_contagem() {
    let mut h = na_revisao(1280.0, 720.0);
    ate_a_discursiva(&mut h);
    clicar(&mut h, ROTULO_VER_SOLUCAO);
    clicar(&mut h, ROTULO_ERREI);
    let e = pagina(&h, DISCURSIVA);
    assert_eq!(e.acertos_seguidos, 0);
    assert_eq!(e.proxima_revisao(), Some(dia_de(6)));
}

#[test]
fn revisao_vazia_diz_a_proxima_data() {
    // As páginas foram registradas hoje: a revisão é só amanhã.
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        caderno_com_vencidas(dia_de(6)),
        HistoricoDeProvas::default(),
    );
    clicar(&mut h, "Revisão (0)");
    assert!(!sem_no(
        &h,
        &format!("{REVISAO_VAZIA} Próxima revisão: 06/12/2026.")
    ));
}

#[test]
fn teclas_so_valem_na_aba_revisao_e_esc_fecha() {
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        caderno_com_vencidas(dia()),
        HistoricoDeProvas::default(),
    );
    // Na Trilha as teclas 1 a 5 não respondem nada.
    foco(&mut h, tecla_da(Letra::A));
    assert!(!h.state_mut().tomar_caderno_mudou());
    clicar(&mut h, "Revisão (3)");
    // A 1ª página é numérica: a tecla não responde (não há alternativas na tela).
    foco(&mut h, tecla_da(Letra::A));
    assert!(!h.state_mut().tomar_caderno_mudou());
    foco(&mut h, eframe::egui::Key::Escape);
    assert!(h.state().tela_de_estudo().is_none());
}

#[test]
fn aba_prontidao_mostra_4_cartoes_e_o_aviso() {
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        CadernoErros::default(),
        HistoricoDeProvas::default(),
    );
    clicar(&mut h, "Prontidão");
    assert!(!sem_no(&h, "Prontidão, selecionada"));
    for titulo in [
        "OBMEP — Nível 1",
        "Canguru de Matemática Brasil — Nível E",
        "OBM — Nível 1",
        "OPM — Categoria do 6º ano",
    ] {
        assert!(!sem_no(&h, titulo), "{titulo}");
    }
    assert!(!sem_no(
        &h,
        "Estas medidas mostram o preparo de hoje; nenhuma delas garante medalha."
    ));
    assert_eq!(
        AVISO_PRONTIDAO,
        "Estas medidas mostram o preparo de hoje; nenhuma delas garante medalha."
    );
}

#[test]
fn prontidao_com_um_simulado() {
    let mut historico = HistoricoDeProvas::default();
    historico.registrar(RegistroDeProva {
        aluno: "Ana".into(),
        aluno_id: None,
        data: dia(),
        origem: Origem::Simulado,
        estilo: Estilo::ObmepF1,
        lista: Some("obmep-f1".into()),
        titulo: "Simulado".into(),
        topico: None,
        questoes: vec![],
        nota: Numero::inteiro(14).expect("número"),
        nota_maxima: Numero::inteiro(20).expect("número"),
        segundos_usados: 600,
        motivo: MotivoEntrega::Entregue,
        pausas: 0,
        por_topico: vec![],
        pendentes: 0,
    });
    let mut h = no_estudo_com(1280.0, 720.0, CadernoErros::default(), historico);
    clicar(&mut h, "Prontidão");
    assert!(!sem_no(
        &h,
        "OBMEP Nível 1 — 1ª fase: 1 simulado feito, em 05/12/2026: nota 14 de 20 (70,0%)."
    ));
}

#[test]
fn abas_e_saida_cabem_na_menor_tela() {
    let mut h = no_estudo_com(
        320.0,
        360.0,
        caderno_com_vencidas(dia()),
        HistoricoDeProvas::default(),
    );
    let folha = retangulo(&h, ROTULO_FOLHA_DE_ESTUDO);
    for rotulo in [
        "Trilha, selecionada",
        "Revisão (3)",
        "Prontidão",
        ROTULO_VOLTAR_SALA,
    ] {
        assert!(folha.contains_rect(retangulo(&h, rotulo)), "{rotulo}");
    }
    // Trocar de aba na menor tela continua funcionando, e as abas seguem à vista.
    clicar(&mut h, "Revisão (3)");
    for rotulo in ["Trilha", "Revisão (3), selecionada", "Prontidão"] {
        assert!(folha.contains_rect(retangulo(&h, rotulo)), "{rotulo}");
    }
    assert!(folha.contains_rect(retangulo(&h, ROTULO_VOLTAR_SALA)));
    // A questão rola; o campo e o botão de responder, levados à vista, ficam dentro da folha.
    h.get_by_label(ROTULO_RESPONDER).scroll_to_me();
    h.run();
    assert!(folha.contains_rect(retangulo(&h, ROTULO_RESPONDER)));
    clicar(&mut h, "Prontidão");
    assert!(!sem_no(&h, "Prontidão, selecionada"));
}

#[test]
fn estudo_continua_abrindo_so_pelo_botao() {
    // Sanidade do contexto dos testes: o botão de entrada existe e a tela abre na Trilha.
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        CadernoErros::default(),
        HistoricoDeProvas::default(),
    );
    assert!(h.state().tela_de_estudo().is_some());
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(h.state().tela_de_estudo().is_none());
    assert!(!sem_no(&h, ROTULO_ESTUDO));
}

/// O foco e a rolagem da revisão, na menor tela (o retorno nasce abaixo da dobra).
#[test]
fn revisao_cuida_do_foco_e_da_rolagem() {
    let (caderno, certas) = caderno_com_numericas(dia(), 2);
    let mut h = no_estudo_com(320.0, 360.0, caderno, HistoricoDeProvas::default());
    clicar(&mut h, "Revisão (2)");
    let folha = retangulo(&h, ROTULO_FOLHA_DE_ESTUDO);
    // Entrada inválida com Enter: o texto fica, a mensagem aparece e o campo segue com o foco.
    digitar(&mut h, 0, "abc");
    foco(&mut h, eframe::egui::Key::Enter);
    assert!(existe_com(&h, "Não entendi “abc”"));
    assert!(campo(&h).is_focused(), "o campo volta a ter o foco");
    assert_eq!(campo(&h).value().as_deref(), Some("abc"));
    // Resposta aceita: o 1º botão (que segue) fica com o foco e à vista, e o retorno também.
    for _ in 0..3 {
        foco(&mut h, eframe::egui::Key::Backspace);
    }
    campo(&h).type_text(&certas[0]);
    h.run();
    foco(&mut h, eframe::egui::Key::Enter);
    assert!(h.get_by_label(ROTULO_PROXIMA_QUESTAO).is_focused());
    assert!(
        folha.contains_rect(retangulo(&h, TITULO_CORRETO)),
        "a 1ª linha do retorno fica à vista"
    );
    assert!(
        folha.contains_rect(retangulo(&h, ROTULO_PROXIMA_QUESTAO)),
        "o botão que segue fica à vista"
    );
    // Próxima questão (numérica): o campo nasce com o foco e a revisão volta ao alto.
    foco(&mut h, eframe::egui::Key::Enter);
    assert!(existe_com(&h, "Questão 2 de 2"), "seguiu para a próxima");
    assert!(campo(&h).is_focused(), "o campo da questão nova tem o foco");
    assert!(folha.contains_rect(retangulo(&h, "Questão 2 de 2")));
}

#[test]
fn reabrir_a_aba_aberta_guarda_o_que_foi_digitado() {
    let mut h = na_revisao(1280.0, 720.0);
    digitar(&mut h, 0, "12");
    clicar(&mut h, "Revisão (3), selecionada");
    assert_eq!(campo(&h).value().as_deref(), Some("12"));
    // Trocar de aba apaga o texto.
    clicar(&mut h, "Prontidão");
    clicar(&mut h, "Revisão (3)");
    assert_eq!(campo(&h).value().as_deref().unwrap_or(""), "");
}
