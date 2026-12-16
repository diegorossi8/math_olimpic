//! Testes de tela do cadastro de alunos (egui_kittest, sem GPU): adicionar, renomear e remover na aba "Turma", a sala com
//! a turma nova, o que trava durante a aula e o que sobrevive ao recarregar. Os textos esperados vêm do core
//! (`cadastro::*`, `turma::visao_da_turma`); só os números do mapa real estão digitados.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_app::persistencia::{ArmazemEmMemoria, carregar, salvar_cadastro, salvar_progresso};
use olimpic_core::alunos::IdAluno;
use olimpic_core::aula::Numero;
use olimpic_core::banco::Estilo;
use olimpic_core::cadastro::Cadastro;
use olimpic_core::cadastro::{
    DICA_EDITAR_DEPOIS_DA_AULA, ErroDoNome, ROTULO_CANCELAR, ROTULO_INCLUIR, ROTULO_SALVAR_NOME,
    RecusaDoCadastro, linha_do_que_fica, pergunta_remover, rotulo_confirmar_remocao,
    rotulo_remover, rotulo_renomear,
};
use olimpic_core::caderno::{CadernoErros, NovoErro, Origem};
use olimpic_core::catalogo;
use olimpic_core::historico::{HistoricoDeProvas, RegistroDeProva};
use olimpic_core::motor::Dominio;
use olimpic_core::prova::MotivoEntrega;
use olimpic_core::prova::visao::ROTULO_VOLTAR_SALA;
use olimpic_core::sala::ROTULO_ESPERA;
use olimpic_core::trilha::tela::ROTULO_ESTUDO;
use olimpic_core::trilha::{AulaConcluida, ProgressoDaTrilha, TrilhaDaTurma};

mod comum;
use comum::*;

const DAVI: IdAluno = IdAluno(4);
const DOMINADAS_DE_ANA: [&str; 2] = ["calculo-esperto", "estimativa-e-limites"];
const RESUMO_DE_ANA: &str = "Tópicos dominados: 1 de 36 · Aulas dominadas: 2 de 50";
const RESUMO_ZERADO: &str = "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50";

/// A sala (1280×720) com `estado` e a aba "Turma" aberta.
fn na_turma(estado: EstadoCena) -> Harness<'static, EstadoCena> {
    let mut h = cena_com(1280.0, 720.0, estado);
    abrir_turma(&mut h);
    h
}

/// Quantos cartões a aba mostra (um botão "Ver a trilha de X" por aluno).
fn cartoes(h: &Harness<'_, EstadoCena>) -> usize {
    h.query_all_by_label_contains("Ver a trilha de").count()
}

/// Renomeia `de` para `para` na aba "Turma": abre o campo e digita direto (o campo já vem com o foco e o nome atual
/// selecionado, então o que se digita o substitui) e salva.
fn renomear(h: &mut Harness<'_, EstadoCena>, de: &str, para: &str) {
    clicar_rolando(h, &rotulo_renomear(de));
    campos(h)[0].type_text(para);
    h.run();
    clicar_rolando(h, ROTULO_SALVAR_NOME);
}

/// O texto que o campo `i` mostra agora.
fn valor_do_campo(h: &Harness<'_, EstadoCena>, i: usize) -> String {
    campos(h)[i].value().unwrap_or_default()
}

/// A trilha (vazia) com uma aula dominada por um registro assinado com `id` (o aluno já removido, por exemplo).
fn trilha_com_registro_do_id(id: IdAluno) -> ProgressoDaTrilha {
    let mut progresso = ProgressoDaTrilha::default();
    progresso.registrar(
        &AulaConcluida {
            aluno: "Fulano".into(),
            aluno_id: Some(id),
            aula_id: "calculo-esperto".into(),
            acertos: 3,
            total: 3,
            dominio: Dominio::Alcancado,
            nova_tentativa: true,
        },
        dia(),
    );
    progresso
}

/// Remove `nome` na aba "Turma", confirmando.
fn remover(h: &mut Harness<'_, EstadoCena>, nome: &str) {
    clicar_rolando(h, &rotulo_remover(nome));
    clicar_rolando(h, &rotulo_confirmar_remocao(nome));
}

/// A turma com Ana tendo dominado o 1º tópico, Bruno e Clara sem nada.
fn turma_de_ana() -> EstadoCena {
    com_trilha_por_aluno(&[("Ana", &DOMINADAS_DE_ANA), ("Bruno", &[]), ("Clara", &[])])
}

#[test]
fn adicionar_aluno_aparece_na_sala_e_senta() {
    let mut h = na_turma(com_turma(&[]));
    assert_eq!(cartoes(&h), 3);
    cadastrar(&mut h, "Davi");
    assert_eq!(cartoes(&h), 4);
    assert_eq!(quantos(&h, "Ver a trilha de Davi"), 1);
    assert!(
        h.state()
            .cadastro()
            .para_json()
            .contains(r#""nome":"Davi""#)
    );
    assert!(h.state_mut().tomar_cadastro_mudou());
    assert!(!h.state_mut().tomar_cadastro_mudou(), "só avisa uma vez");

    clicar(&mut h, ROTULO_VOLTAR_SALA);
    let espera = retangulo(&h, ROTULO_ESPERA);
    assert!(
        espera.contains_rect(retangulo(&h, "Davi, em pé")),
        "Davi espera na área de espera"
    );
    sentar(&mut h, DAVI, 7);
    assert!(na_lousa(&h, "Davi, a aula começa em"));
    assert_eq!(h.state().foco().id(), DAVI);
}

#[test]
fn nome_invalido_mostra_a_mensagem() {
    let mut h = na_turma(com_turma(&[]));
    h.state_mut().tomar_cadastro_mudou();
    cadastrar(&mut h, "");
    let vazio = RecusaDoCadastro::Nome(ErroDoNome::Vazio).texto();
    assert_eq!(vazio, "Digite o nome do aluno.");
    assert!(existe_com(&h, &vazio));
    cadastrar(&mut h, "Ana");
    assert_eq!(
        RecusaDoCadastro::Repetido("Ana".into()).texto(),
        "Já há um aluno chamado Ana."
    );
    assert!(existe_com(&h, "Já há um aluno chamado Ana."));
    assert!(!existe_com(&h, &vazio), "a mensagem é a da última recusa");
    assert_eq!(cartoes(&h), 3);
    assert!(!h.state_mut().tomar_cadastro_mudou());
}

#[test]
fn renomear_preserva_o_progresso() {
    let mut h = na_turma(turma_de_ana());
    let antes = h.state().progresso().para_json();
    renomear(&mut h, "Ana", "Marina");
    assert_eq!(cartoes(&h), 3);
    assert_eq!(quantos(&h, "Ver a trilha de Marina"), 1);
    assert_eq!(quantos(&h, "Ver a trilha de Ana"), 0);
    assert_eq!(quantos(&h, RESUMO_DE_ANA), 1, "o resumo é o de Marina");
    assert!(
        existe_com(&h, "Marina, selecionada"),
        "o seletor mostra Marina"
    );
    assert_eq!(h.state().progresso().para_json(), antes);
    assert!(h.state_mut().tomar_cadastro_mudou());
    assert!(
        !h.state_mut().tomar_progresso_mudou(),
        "o progresso não se regrava"
    );
}

#[test]
fn renomear_e_recarregar() {
    let mut h = na_turma(turma_de_ana());
    renomear(&mut h, "Ana", "Marina");
    let mut armazem = ArmazemEmMemoria::default();
    salvar_cadastro(&mut armazem, h.state().cadastro());
    salvar_progresso(&mut armazem, h.state().progresso());

    let lido = carregar(Some(&armazem));
    let mut estado = EstadoCena::default()
        .com_cadastro(lido.cadastro)
        .com_trilha(lido.progresso);
    estado.definir_hoje(dia());
    let h = na_turma(estado);
    assert_eq!(quantos(&h, "Ver a trilha de Marina"), 1);
    assert_eq!(
        quantos(&h, RESUMO_DE_ANA),
        1,
        "Marina segue com o progresso"
    );
}

#[test]
fn remover_pede_confirmacao() {
    let mut h = na_turma(com_trilha_por_aluno(&[("Bruno", &["calculo-esperto"])]));
    clicar_rolando(&mut h, "Remover Bruno");
    assert!(existe_com(&h, &pergunta_remover("Bruno")));
    assert!(existe_com(&h, &linha_do_que_fica("Bruno", 1, 0, 0)));
    assert_eq!(cartoes(&h), 3, "ainda não saiu");
    clicar_rolando(&mut h, ROTULO_CANCELAR);
    assert_eq!(cartoes(&h), 3);
    assert!(sem_no(&h, &pergunta_remover("Bruno")));

    remover(&mut h, "Bruno");
    assert_eq!(cartoes(&h), 2);
    assert_eq!(quantos(&h, "Ver a trilha de Bruno"), 0);
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(sem_no(&h, "Bruno, em pé"));
    assert!(
        h.state()
            .progresso()
            .aulas()
            .iter()
            .any(|a| a.aluno == "Bruno"),
        "o progresso de Bruno continua guardado"
    );
}

#[test]
fn remover_o_aluno_em_foco_leva_o_foco_ao_primeiro() {
    let mut h = cena_com(1280.0, 720.0, turma_de_ana());
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_ESTUDO);
    escolher_aluno(&mut h, "Clara");
    assert_eq!(h.state().foco().id(), CLARA);
    clicar(&mut h, "Turma");
    remover(&mut h, "Clara");
    assert_eq!(h.state().foco().id(), ANA);
    let da_vez = TrilhaDaTurma::nova(h.state().progresso().clone())
        .aula_da_vez(&catalogo::mapa_curricular(), ANA)
        .expect("Ana tem aula");
    assert_eq!(h.state().regencia().aula_id(), da_vez);
    assert_ne!(da_vez, "calculo-esperto", "Ana já passou da 1ª aula");
}

#[test]
fn aluno_novo_com_nome_antigo_comeca_do_zero() {
    let mut h = na_turma(com_trilha_por_aluno(&[("Bruno", &["calculo-esperto"])]));
    remover(&mut h, "Bruno");
    cadastrar(&mut h, "Bruno");
    assert_eq!(cartoes(&h), 3);
    assert_eq!(
        h.state().cadastro().alunos().last().map(|a| a.id),
        Some(DAVI)
    );
    assert_eq!(quantos(&h, RESUMO_ZERADO), 3, "Ana, Clara e o Bruno novo");
    assert!(!existe_com(&h, "Aulas dominadas: 1 de 50"));
}

#[test]
fn cadastro_trava_durante_a_aula() {
    let mut h = cena_com(1280.0, 720.0, com_turma(&[]));
    no_instante(&mut h, T0);
    sentar(&mut h, ANA, 7);
    no_instante(&mut h, T0 + 1.0);
    clicar(&mut h, ROTULO_ESTUDO);
    clicar(&mut h, "Turma");
    assert!(sem_no(&h, ROTULO_INCLUIR));
    assert!(campos(&h).is_empty());
    assert!(desabilitado(&h, "Renomear Bruno"));
    assert!(desabilitado(&h, "Remover Bruno"));
    assert!(existe_com(&h, DICA_EDITAR_DEPOIS_DA_AULA));
}

#[test]
fn turma_cheia() {
    let mut h = na_turma(com_turma(&["Davi", "Eva", "Gil", "Hugo", "Iris"]));
    assert_eq!(cartoes(&h), 8);
    assert!(sem_no(&h, ROTULO_INCLUIR));
    assert!(campos(&h).is_empty());
    assert!(existe_com(
        &h,
        "A turma está completa: a sala comporta 8 alunos."
    ));

    clicar(&mut h, ROTULO_VOLTAR_SALA);
    let espera = retangulo(&h, ROTULO_ESPERA);
    let alunos: Vec<IdAluno> = h.state().cadastro().alunos().iter().map(|a| a.id).collect();
    let rects: Vec<_> = alunos.iter().map(|a| aluno_rect(&h, *a)).collect();
    assert_eq!(rects.len(), 8);
    for (i, r) in rects.iter().enumerate() {
        assert!(espera.contains_rect(*r), "{r:?} fora de {espera:?}");
        assert!(r.height() >= 40.0, "avatar com {} px de altura", r.height());
        for outro in &rects[i + 1..] {
            assert!(!r.intersects(*outro), "{r:?} sobre {outro:?}");
        }
    }
}

#[test]
fn nome_longo_na_sala() {
    let h = cena_com(1280.0, 720.0, com_turma(&["Maria Eduarda"]));
    let espera = retangulo(&h, ROTULO_ESPERA);
    assert!(espera.contains_rect(retangulo(&h, "Maria Eduarda, em pé")));
}

#[test]
fn cadastro_cabe_na_menor_tela() {
    let mut h = cena_com(320.0, 360.0, com_turma(&[]));
    abrir_turma(&mut h);
    clicar_rolando(&mut h, ROTULO_INCLUIR);
    assert!(existe_com(
        &h,
        &RecusaDoCadastro::Nome(ErroDoNome::Vazio).texto()
    ));
    clicar_rolando(&mut h, "Remover Clara");
    assert!(existe_com(&h, &pergunta_remover("Clara")));
}

#[test]
fn salvar_o_mesmo_nome_nao_deixa_texto_no_campo_do_aluno_novo() {
    let mut h = na_turma(com_turma(&[]));
    h.state_mut().tomar_cadastro_mudou();
    clicar_rolando(&mut h, &rotulo_renomear("Ana"));
    assert_eq!(valor_do_campo(&h, 0), "Ana", "o campo traz o nome atual");
    clicar_rolando(&mut h, ROTULO_SALVAR_NOME);
    assert!(!h.state_mut().tomar_cadastro_mudou(), "o nome não mudou");
    assert_eq!(campos(&h).len(), 1, "só o campo do aluno novo");
    assert_eq!(valor_do_campo(&h, 0), "", "o nome antigo não sobra");
    clicar_rolando(&mut h, ROTULO_INCLUIR);
    assert!(existe_com(
        &h,
        &RecusaDoCadastro::Nome(ErroDoNome::Vazio).texto()
    ));
}

#[test]
fn o_que_se_digita_para_o_aluno_novo_sobrevive_ao_renomear() {
    let mut h = na_turma(com_turma(&[]));
    digitar(&mut h, 0, "Davi");
    // Com o renomear aberto o campo do aluno novo some; o que se digitou nele fica guardado.
    clicar_rolando(&mut h, &rotulo_renomear("Bruno"));
    assert_eq!(campos(&h).len(), 1);
    assert_eq!(valor_do_campo(&h, 0), "Bruno", "só o campo de renomear");
    clicar_rolando(&mut h, ROTULO_CANCELAR);
    assert_eq!(campos(&h).len(), 1);
    assert_eq!(valor_do_campo(&h, 0), "Davi");
    clicar_rolando(&mut h, ROTULO_INCLUIR);
    assert_eq!(quantos(&h, "Ver a trilha de Davi"), 1);
    assert_eq!(valor_do_campo(&h, 0), "", "incluir limpa o campo");
}

#[test]
fn renomear_abre_o_campo_com_foco_e_o_nome_selecionado() {
    let mut h = na_turma(com_turma(&[]));
    clicar_rolando(&mut h, &rotulo_renomear("Clara"));
    assert!(campos(&h)[0].is_focused());
    foco(&mut h, egui::Key::Backspace);
    assert_eq!(valor_do_campo(&h, 0), "", "o nome todo estava selecionado");
}

#[test]
fn adicionar_com_enter_devolve_o_foco_ao_campo() {
    let mut h = na_turma(com_turma(&[]));
    digitar(&mut h, 0, "Davi");
    foco(&mut h, egui::Key::Enter);
    assert_eq!(quantos(&h, "Ver a trilha de Davi"), 1);
    assert!(campos(&h)[0].is_focused(), "o foco volta ao campo vazio");
    campos(&h)[0].type_text("Eva");
    h.run();
    foco(&mut h, egui::Key::Enter);
    assert_eq!(cartoes(&h), 5, "Davi e Eva, sem clicar no campo de novo");

    // Recusado: o foco volta também, e o texto fica para corrigir.
    campos(&h)[0].type_text("Ana");
    h.run();
    foco(&mut h, egui::Key::Enter);
    assert!(existe_com(&h, "Já há um aluno chamado Ana."));
    assert!(campos(&h)[0].is_focused());
    assert_eq!(valor_do_campo(&h, 0), "Ana");
}

#[test]
fn salvar_nome_recusado_devolve_o_foco_ao_campo() {
    let mut h = na_turma(com_turma(&[]));
    clicar_rolando(&mut h, &rotulo_renomear("Clara"));
    digitar(&mut h, 0, "Bruno");
    foco(&mut h, egui::Key::Enter);
    assert!(existe_com(&h, "Já há um aluno chamado Bruno."));
    assert!(
        campos(&h)[0].is_focused(),
        "o foco volta ao campo de renomear"
    );
    assert_eq!(valor_do_campo(&h, 0), "Bruno", "o texto fica para corrigir");
}

fn registro_de_prova_do(id: IdAluno) -> RegistroDeProva {
    RegistroDeProva {
        aluno: "Fulano".into(),
        aluno_id: Some(id),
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
    }
}

#[test]
fn ids_novos_passam_dos_do_historico_de_provas() {
    let mut historico = HistoricoDeProvas::default();
    historico.registrar(registro_de_prova_do(IdAluno(6)));
    // A trilha (vazia) liga a aba Turma e entra ANTES do cadastro: a reserva do cadastro é a que `com_cadastro` faz, e
    // não a de `com_trilha`, que descartaria o cadastro anterior.
    let mut estado = EstadoCena::com_guardados(CadernoErros::default(), historico)
        .com_trilha(Default::default())
        .com_cadastro(Cadastro::default());
    estado.definir_hoje(dia());
    let mut h = na_turma(estado);
    cadastrar(&mut h, "Davi");
    assert_eq!(
        h.state().cadastro().alunos().last().map(|a| a.id),
        Some(IdAluno(7))
    );
}

#[test]
fn ids_novos_passam_dos_dos_registros_guardados() {
    // A trilha guarda um registro do id 6 (de um aluno que já saiu): o aluno novo é o 7 e começa do zero.
    let estado = EstadoCena::default().com_trilha(trilha_com_registro_do_id(IdAluno(6)));
    let mut h = na_turma(estado);
    cadastrar(&mut h, "Davi");
    assert_eq!(
        h.state().cadastro().alunos().last().map(|a| a.id),
        Some(IdAluno(7))
    );
    assert_eq!(quantos(&h, RESUMO_ZERADO), 4, "ninguém herda o registro");
}

#[test]
fn ids_novos_passam_dos_do_caderno() {
    let mut caderno = CadernoErros::default();
    caderno.registrar_erro(
        NovoErro {
            aluno: "Fulano".into(),
            aluno_id: Some(IdAluno(6)),
            aula_id: "calculo-esperto".into(),
            pergunta_id: "q1".into(),
            ..Default::default()
        },
        dia(),
    );
    let mut estado = EstadoCena::com_caderno(caderno)
        .com_cadastro(Cadastro::default())
        .com_trilha(Default::default());
    estado.definir_hoje(dia());
    let mut h = na_turma(estado);
    cadastrar(&mut h, "Davi");
    assert_eq!(
        h.state().cadastro().alunos().last().map(|a| a.id),
        Some(IdAluno(7))
    );
    assert_eq!(quantos(&h, RESUMO_ZERADO), 4);
}
