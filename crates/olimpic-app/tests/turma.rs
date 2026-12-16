//! Testes de tela da turma (egui_kittest, sem GPU): o seletor de aluno, a aba "Turma", a aula e a prova de quem está em
//! foco e os registros antigos (assinados "Aluno") que passam a ser de Ana. Os textos esperados vêm do core
//! (`turma::visao_da_turma`, `trilha::visao`, `turma::dica_da_vez`); só os números do mapa real estão digitados.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_app::persistencia::{ArmazemEmMemoria, carregar, salvar};
use olimpic_core::cadastro::EdicaoDaTurma;
use olimpic_core::caderno;
use olimpic_core::catalogo;
use olimpic_core::historico;
use olimpic_core::motor::atendimento::ROTULO_RESPONDER;
use olimpic_core::prova::visao::{
    ROTULO_HISTORICO, ROTULO_PROVAS, ROTULO_VOLTAR_LISTA, ROTULO_VOLTAR_SALA,
};
use olimpic_core::sala::ROTULO_ESPERA;
use olimpic_core::sessao::Fase;
use olimpic_core::trilha::tela::{ROTULO_ESTUDO, ROTULO_FOLHA_DE_ESTUDO};
use olimpic_core::trilha::{ContextoDoEstudo, TrilhaDaTurma, visao};
use olimpic_core::turma::{AlunoEmFoco, MARCA_EM_FOCO, VisaoTurma, dica_da_vez, visao_da_turma};

mod comum;
use comum::*;

/// As duas aulas do 1º tópico do mapa real (`operacoes-e-calculo-esperto`): 1 tópico e 2 aulas dominadas.
const DOMINADAS_DE_ANA: [&str; 2] = ["calculo-esperto", "estimativa-e-limites"];

/// Ana domina o 1º tópico; Bruno e Clara não fizeram nada.
fn turma() -> EstadoCena {
    com_trilha_por_aluno(&[("Ana", &DOMINADAS_DE_ANA), ("Bruno", &[]), ("Clara", &[])])
}

/// A trilha da turma que o `Harness` guarda (a que o core usa para dizer o que a tela mostra).
fn trilha_da_turma(h: &Harness<'_, EstadoCena>) -> TrilhaDaTurma {
    TrilhaDaTurma::nova(h.state().progresso().clone())
}

/// O resumo da Trilha de `aluno`, como o core o escreve.
fn resumo_de(h: &Harness<'_, EstadoCena>, aluno: olimpic_core::alunos::IdAluno) -> String {
    visao(
        &trilha_da_turma(h).do_aluno(aluno),
        &catalogo::mapa_curricular(),
        &catalogo::titulos_das_aulas(),
    )
    .resumo
}

/// A aula da vez de `aluno` na trilha da turma.
fn aula_da_vez_de(h: &Harness<'_, EstadoCena>, aluno: olimpic_core::alunos::IdAluno) -> String {
    trilha_da_turma(h)
        .aula_da_vez(&catalogo::mapa_curricular(), aluno)
        .expect("há aula para o aluno")
}

/// A aba Turma como o core a escreve, com `foco` em foco, a sessão em `Aguardando` e nada em edição.
fn turma_vista(h: &Harness<'_, EstadoCena>, foco: olimpic_core::alunos::IdAluno) -> VisaoTurma {
    let edicao = EdicaoDaTurma::default();
    let ctx = ContextoDoEstudo {
        aluno: foco,
        fase: Fase::Aguardando,
        caderno: h.state().caderno(),
        historico: h.state().historico(),
        banco: &[],
        hoje: dia(),
        alunos: h.state().ocupacao().alunos(),
        edicao: &edicao,
    };
    visao_da_turma(
        &catalogo::mapa_curricular(),
        &trilha_da_turma(h),
        &catalogo::titulos_das_aulas(),
        &ctx,
    )
}

#[test]
fn aba_turma_mostra_um_cartao_por_aluno() {
    let mut h = abrir_estudo(1280.0, 720.0, turma());
    clicar(&mut h, "Turma");
    let v = turma_vista(&h, AlunoEmFoco::default().id());
    assert_eq!(v.cartoes.len(), 3);
    for cartao in &v.cartoes {
        // O nome também é o botão do seletor, e o cartão tem o seu botão "Ver a trilha de X".
        assert!(
            quantos(&h, &cartao.titulo) >= 1,
            "falta o cartão de {}",
            cartao.titulo
        );
        assert_eq!(quantos(&h, &cartao.rotulo_botao), 1);
    }
    let resumo_de_ana = "Tópicos dominados: 1 de 36 · Aulas dominadas: 2 de 50";
    let resumo_zerado = "Tópicos dominados: 0 de 36 · Aulas dominadas: 0 de 50";
    assert_eq!(v.cartoes[0].linhas[0], resumo_de_ana);
    assert_eq!(v.cartoes[1].linhas[0], resumo_zerado);
    assert_eq!(quantos(&h, resumo_de_ana), 1);
    assert_eq!(quantos(&h, resumo_zerado), 2, "Bruno e Clara");
    for linha in v.cartoes.iter().flat_map(|c| &c.linhas) {
        assert!(quantos(&h, linha) >= 1, "falta `{linha}`");
    }
}

#[test]
fn so_o_cartao_do_aluno_em_foco_leva_a_marca() {
    let mut h = abrir_estudo(1280.0, 720.0, turma());
    clicar(&mut h, "Turma");
    assert_eq!(quantos(&h, MARCA_EM_FOCO), 1, "Ana está em foco");
    clicar(&mut h, "Trilha");
    escolher_aluno(&mut h, "Clara");
    clicar(&mut h, "Turma");
    assert_eq!(h.state().foco().id(), CLARA);
    assert_eq!(quantos(&h, MARCA_EM_FOCO), 1, "agora é a Clara");
    let v = turma_vista(&h, CLARA);
    assert_eq!(
        v.cartoes.iter().map(|c| c.em_foco).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn ver_a_trilha_pelo_cartao() {
    let mut h = abrir_estudo(1280.0, 720.0, turma());
    clicar(&mut h, "Turma");
    assert_eq!(quantos(&h, "Ver a trilha de Bruno"), 1);
    clicar_rolando(&mut h, "Ver a trilha de Bruno");
    assert_eq!(h.state().foco().id(), BRUNO);
    assert_eq!(quantos(&h, "Progresso da turma"), 0, "saiu da aba Turma");
    assert!(
        existe_com(&h, &resumo_de(&h, BRUNO)),
        "a Trilha é a de Bruno"
    );
}

#[test]
fn ver_a_trilha_com_a_aula_em_andamento() {
    let mut h = cena_com(1280.0, 720.0, turma());
    no_instante(&mut h, T0);
    sentar(&mut h, ANA, 7);
    no_instante(&mut h, T0 + 1.0);
    clicar(&mut h, ROTULO_ESTUDO);
    clicar(&mut h, "Turma");
    assert!(desabilitado(&h, "Ver a trilha de Bruno"));
    assert!(desabilitado(&h, "Ver a trilha de Clara"));
    assert!(!desabilitado(&h, "Ver a trilha de Ana"));
    clicar(&mut h, "Ver a trilha de Bruno");
    assert_eq!(h.state().foco().id(), ANA);
    assert_eq!(quantos(&h, "Progresso da turma"), 1, "segue na aba Turma");
    // Quem está na vez pode ver a própria trilha.
    clicar(&mut h, "Ver a trilha de Ana");
    assert_eq!(quantos(&h, "Progresso da turma"), 0);
    assert!(existe_com(&h, &resumo_de(&h, ANA)));
}

#[test]
fn clicar_no_aluno_ja_escolhido_nao_reinicia_a_revisao() {
    let mut h = no_estudo_com(
        1280.0,
        720.0,
        caderno_com_vencidas(dia()),
        Default::default(),
    );
    clicar(&mut h, "Revisão (3)");
    let (_, certa) = pergunta_da_piloto();
    digitar(&mut h, 0, &certa);
    clicar(&mut h, ROTULO_RESPONDER);
    let aviso = "Revisão do caderno de erros: 1 de 3 acertos seguidos.";
    assert!(existe_com(&h, aviso));
    escolher_aluno(&mut h, "Ana, selecionada");
    assert_eq!(h.state().foco().id(), ANA);
    assert!(existe_com(&h, aviso), "a revisão em andamento segue");
    // Trocar de verdade remonta a aba com a fila de quem foi escolhido.
    escolher_aluno(&mut h, "Bruno");
    assert!(!existe_com(&h, aviso));
    assert!(existe_com(&h, "Revisão (0)"));
}

#[test]
fn seletor_troca_a_trilha_e_a_aula_da_sala() {
    let mut h = abrir_estudo(1280.0, 720.0, turma());
    assert!(existe_com(&h, &resumo_de(&h, ANA)));
    escolher_aluno(&mut h, "Bruno");
    assert_eq!(h.state().foco().id(), BRUNO);
    assert!(existe_com(&h, &resumo_de(&h, BRUNO)));
    assert!(
        resumo_de(&h, BRUNO).contains("0 de 36"),
        "{}",
        resumo_de(&h, BRUNO)
    );
    assert!(resumo_de(&h, BRUNO).contains("0 de 50"));
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
    escolher_aluno(&mut h, "Ana");
    assert!(existe_com(&h, &resumo_de(&h, ANA)));
    assert!(resumo_de(&h, ANA).contains("1 de 36"));
    let da_vez = aula_da_vez_de(&h, ANA);
    assert_ne!(da_vez, "calculo-esperto");
    assert_eq!(h.state().regencia().aula_id(), da_vez);
}

#[test]
fn quem_senta_tem_a_sua_aula() {
    let mut h = cena_com(1280.0, 720.0, turma());
    no_instante(&mut h, T0);
    assert_eq!(h.state().foco().id(), ANA);
    assert_ne!(h.state().regencia().aula_id(), "calculo-esperto");
    sentar(&mut h, BRUNO, 7);
    assert_eq!(h.state().foco().id(), BRUNO);
    assert!(existe_com(&h, "Bruno, a aula começa em"));
    assert_eq!(h.state().regencia().aula_id(), "calculo-esperto");
}

#[test]
fn a_vez_passa_e_a_aula_troca() {
    let mut h = cena_com(1280.0, 720.0, turma());
    no_instante(&mut h, T0);
    sentar(&mut h, ANA, 7);
    sentar(&mut h, BRUNO, 8);
    let aula_de_ana = aula_da_vez_de(&h, ANA);
    no_instante(&mut h, T0 + 5.0);
    assert_eq!(h.state().foco().id(), ANA);
    assert_eq!(h.state().regencia().aula_id(), aula_de_ana);
    assert!(h.state().regencia().motor().is_some());

    // Ana levanta: a vez passa a Bruno, e a sala dá a aula dele.
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, ROTULO_ESPERA).center();
    arrastar(&mut h, de, para, |_| {});
    assert_eq!(h.state().foco().id(), BRUNO);
    assert_eq!(h.state().regencia().aula_id(), aula_da_vez_de(&h, BRUNO));
    assert_ne!(h.state().regencia().aula_id(), aula_de_ana);
}

#[test]
fn conclusao_vai_para_quem_teve_a_aula() {
    let mut h = cena_com(1280.0, 720.0, turma());
    no_instante(&mut h, T0);
    let antes = resumo_de(&h, ANA);
    sentar(&mut h, BRUNO, 7);
    no_instante(&mut h, T0 + 5.0);
    concluir_a_aula(&mut h);
    no_instante(&mut h, T0 + 6.0);
    let feitas = h.state().progresso().aulas();
    assert!(
        feitas
            .iter()
            .any(|a| a.aluno == "Bruno" && a.aula == "calculo-esperto" && a.tentativas == 1),
        "{feitas:?}"
    );
    assert_eq!(resumo_de(&h, ANA), antes, "a trilha de Ana não mudou");
    assert_eq!(resumo_de(&h, BRUNO), {
        let trilha = trilha_da_turma(&h).do_aluno(BRUNO);
        visao(
            &trilha,
            &catalogo::mapa_curricular(),
            &catalogo::titulos_das_aulas(),
        )
        .resumo
    });
}

#[test]
fn na_contagem_o_seletor_trava() {
    let mut h = cena_com(1280.0, 720.0, turma());
    no_instante(&mut h, T0);
    sentar(&mut h, ANA, 7);
    no_instante(&mut h, T0 + 1.0);
    clicar(&mut h, ROTULO_ESTUDO);
    assert!(desabilitado(&h, "Bruno"));
    assert!(desabilitado(&h, "Clara"));
    assert!(existe_com(
        &h,
        &dica_da_vez(ANA, h.state().ocupacao().alunos())
    ));
    assert_eq!(
        dica_da_vez(ANA, h.state().ocupacao().alunos()),
        "Ana está na vez da aula: troque de aluno depois que a aula acabar."
    );
    escolher_aluno(&mut h, "Bruno");
    assert_eq!(h.state().foco().id(), ANA, "o clique não troca o foco");
}

#[test]
fn prova_fica_no_nome_do_escolhido() {
    let q01 = lista_embutida("obmep-f1-1")
        .expect("o banco embutido tem o simulado")
        .lista()
        .questoes[0]
        .clone();
    let mut h = cena_com(900.0, 800.0, turma());
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_PROVAS);
    escolher_aluno(&mut h, "Clara");
    abrir_simulado(&mut h, &item_da_lista("obmep-f1-1"), T0);
    entregar_com_a_q01_errada(&mut h, &q01);
    let paginas = h.state().caderno().entradas();
    assert_eq!(paginas.len(), 1);
    assert_eq!(paginas[0].aluno, "Clara");
    let provas = h.state().historico().provas();
    assert_eq!(provas.len(), 1);
    assert_eq!(provas[0].aluno, "Clara");
    assert_eq!(
        h.state().regencia().botao_caderno(CLARA).rotulo,
        "Caderno de erros (1)"
    );
    assert_eq!(
        h.state().regencia().botao_caderno(ANA).rotulo,
        "Caderno de erros (0)"
    );
    clicar_rolando(&mut h, ROTULO_VOLTAR_SALA);
    assert!(
        existe_com(&h, "Caderno de erros (1)"),
        "o botão da sala é o de Clara"
    );
}

#[test]
fn historico_e_caderno_sao_do_aluno_em_foco() {
    let q01 = lista_embutida("obmep-f1-1")
        .expect("o banco embutido tem o simulado")
        .lista()
        .questoes[0]
        .clone();
    let mut h = cena_com(900.0, 800.0, turma());
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_PROVAS);
    escolher_aluno(&mut h, "Clara");
    abrir_simulado(&mut h, &item_da_lista("obmep-f1-1"), T0);
    entregar_com_a_q01_errada(&mut h, &q01);
    let mapa = catalogo::mapa_curricular();
    let da_clara = historico::visao(&h.state().historico().do_aluno(CLARA), &mapa, "Clara");
    let prova = da_clara.itens[0].cabecalho.clone();
    // Com Clara em foco: o histórico mostra a prova dela e o caderno, a página dela.
    clicar_rolando(&mut h, ROTULO_VOLTAR_SALA);
    clicar(&mut h, "Caderno de erros (1)");
    assert!(existe_com(&h, &format!("Enunciado: {}", q01.enunciado)));
    assert!(sem_no(&h, caderno::CADERNO_VAZIO));
    clicar(&mut h, ROTULO_PROVAS);
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    assert!(existe_com(&h, &prova), "a prova de Clara no histórico dela");
    // Com Ana em foco: nada disso é dela.
    clicar(&mut h, ROTULO_VOLTAR_LISTA);
    escolher_aluno(&mut h, "Ana");
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    assert_eq!(h.state().foco().id(), ANA);
    assert!(
        sem_no(&h, &prova),
        "o histórico de Ana não tem a prova de Clara"
    );
    assert!(existe_com(&h, historico::HISTORICO_VAZIO));
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    // O caderno segue aberto, agora com as páginas de Ana: nenhuma.
    assert!(h.state().regencia().atendimento().caderno_aberto());
    assert!(existe_com(&h, caderno::CADERNO_VAZIO));
    assert!(sem_no(&h, &format!("Enunciado: {}", q01.enunciado)));
}

#[test]
fn legado_aluno_aparece_para_ana() {
    // Um caderno v1 gravado antes da turma: duas páginas vencidas assinadas "Aluno".
    let (caderno, _) = caderno_com_numericas(dia(), 2);
    let mut armazem: ArmazemEmMemoria = armazem();
    salvar(&mut armazem, &caderno);
    for texto in armazem.0.values_mut() {
        *texto = texto.replace(r#""aluno":"Ana""#, r#""aluno":"Aluno""#);
    }
    assert!(armazem.0.values().all(|t| t.contains(r#""aluno":"Aluno""#)));
    let lido = carregar(Some(&armazem));
    assert!(lido.ilegiveis.is_empty());
    assert_eq!(lido.caderno.entradas().len(), 2);
    assert!(lido.caderno.entradas().iter().all(|e| e.aluno == "Aluno"));

    let mut estado =
        EstadoCena::com_guardados(lido.caderno, lido.historico).com_trilha(lido.progresso);
    estado.definir_hoje(dia());
    let mut h = abrir_estudo(1280.0, 720.0, estado);
    assert!(existe_com(&h, "Revisão (2)"));
    escolher_aluno(&mut h, "Bruno");
    assert!(existe_com(&h, "Revisão (0)"));
    // Olhar a tela não regrava nada: o `v1` segue como estava.
    no_instante(&mut h, T0 + 1.0);
    assert!(!h.state_mut().tomar_caderno_mudou());
    assert!(!h.state_mut().tomar_progresso_mudou());
    assert!(!h.state_mut().tomar_historico_mudou());
    assert_eq!(h.state().caderno().entradas().len(), 2);
    assert!(
        h.state()
            .caderno()
            .entradas()
            .iter()
            .all(|e| e.aluno == "Aluno")
    );
}

/// O rótulo "Aluno:" fica alinhado ao meio dos botões do seletor (que têm a altura do alvo).
#[test]
fn rotulo_do_seletor_alinha_com_os_botoes() {
    let h = abrir_estudo(1280.0, 720.0, turma());
    let rotulo = retangulo(&h, "Aluno:");
    let botao = retangulo(&h, "Bruno");
    assert!(
        (rotulo.center().y - botao.center().y).abs() <= 2.0,
        "rótulo {rotulo:?} e botão {botao:?} deveriam ter o mesmo centro vertical"
    );
}

#[test]
fn turma_cabe_na_menor_tela() {
    let mut h = abrir_estudo(320.0, 360.0, turma());
    clicar(&mut h, "Turma");
    let folha = retangulo(&h, ROTULO_FOLHA_DE_ESTUDO);
    assert!(
        folha.contains_rect(retangulo(&h, "Aluno:")),
        "o seletor cabe na folha"
    );
    let botao = "Ver a trilha de Clara";
    h.get_by_label(botao).scroll_to_me();
    h.run();
    assert!(
        folha.contains_rect(retangulo(&h, botao)),
        "o 3º cartão rola até a folha"
    );
}
