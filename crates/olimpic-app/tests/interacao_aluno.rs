//! Testes de tela da interação do aluno (egui_kittest, sem GPU), com a fixture mínima e relógio simulado: responder,
//! feedback, teclado, foco, caderno de erros e persistência. Textos e regras vêm do core; aqui só se confere o que
//! aparece na tela e o que os cliques e as teclas fazem.

use eframe::egui::{Key, Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::{EstadoCena, TECLAS_ALTERNATIVAS, persistencia};
use olimpic_core::aula::Letra;
use olimpic_core::caderno::CadernoErros;
use olimpic_core::motor::Situacao;
use olimpic_core::ocupacao::Situacao as SituacaoAluno;
use olimpic_core::sala::{self, ROTULO_ESPERA, ROTULO_FAIXA_AULA, ROTULO_LOUSA, ROTULO_PAINEL};
use olimpic_core::sessao::EventoSessao;

mod comum;
use comum::*;

const DIAGNOSTICO_SOMA_METADE: &str =
    "Diagnóstico — Conceito: Divide a soma por 2 e acha os dois números iguais";
const REACAO_SOMA_METADE: &str = "Teste 10 e 10: a diferença dá 0, e não 4. Volte ao diagrama.";
const ENUNCIADO_R1: &str = "Quanto é metade de 16?";
const ESTA_ALTERNATIVA: &str = "E) Não existem dois inteiros assim";

fn aula_na_pergunta(id: &str) -> (Harness<'static, EstadoCena>, f64) {
    let mut h = em_aula_com(1280.0, 720.0, CadernoErros::default());
    let t = ir_para_pergunta(&mut h, T0 + 5.0, id);
    (h, t)
}

/// Digita `texto` no campo e confirma com Enter.
fn digitar_e_enter(h: &mut Harness<'_, EstadoCena>, texto: &str) {
    campo(h).type_text(texto);
    h.run();
    foco(h, Key::Enter);
}

fn situacao_do_motor(h: &Harness<'_, EstadoCena>) -> Situacao {
    h.state()
        .regencia()
        .motor()
        .expect("a aula roda")
        .situacao()
}

fn desabilitado(h: &Harness<'_, EstadoCena>, rotulo: &str) -> bool {
    h.get_by_label(rotulo).accesskit_node().is_disabled()
}

#[test]
fn mc_certa_mostra_correto_e_segue() {
    let (mut h, _) = aula_na_pergunta("v2");
    let _ = h.get_by_label("Variação 2 de 4");
    clicar(&mut h, ESTA_ALTERNATIVA);
    let _ = h.get_by_label("Correto!");
    let _ = h.get_by_label(
        "Isso mesmo! 20 − 5 = 15 e 15 ÷ 2 não é inteiro: não existem dois inteiros assim.",
    );
    assert!(desabilitado(&h, "Pular pergunta"));
    // As alternativas somem e o foco vai para "Seguir a aula".
    assert!(sem_no(&h, ESTA_ALTERNATIVA));
    assert!(h.get_by_label("Seguir a aula").is_focused());
    clicar(&mut h, "Seguir a aula");
    assert_eq!(pergunta_ativa(&h).as_deref(), Some("v3"));
    let _ = h.get_by_label("O maior de dois números é 15 e a soma é 24. Qual é a diferença?");
    assert!(sem_no(&h, "Seguir a aula"));
    assert!(!desabilitado(&h, "Pular pergunta"));
}

#[test]
fn mc_errada_mostra_diagnostico_e_reacao_na_legenda() {
    let (mut h, _) = aula_na_pergunta("v2");
    clicar(&mut h, "A) 10");
    let _ = h.get_by_label("Ainda não.");
    let _ = h.get_by_label(DIAGNOSTICO_SOMA_METADE);
    let _ = h.get_by_label("Por quê: Ignora a diferença");
    // A reação planejada do professor é a fala da legenda.
    let faixa = retangulo(&h, ROTULO_FAIXA_AULA);
    assert!(faixa.contains_rect(retangulo(&h, REACAO_SOMA_METADE)));
    assert!(desabilitado(&h, "A) 10"));
    assert!(!desabilitado(&h, "B) 12,5"));
    let _ = h.get_by_label("Caderno de erros (1)");
    // A pergunta continua aberta: dá para pular.
    assert!(!desabilitado(&h, "Pular pergunta"));
    clicar(&mut h, "B) 12,5");
    let _ = h.get_by_label("Não foi desta vez.");
    let _ = h.get_by_label("A resposta certa é E) Não existem dois inteiros assim.");
    assert!(desabilitado(&h, "Pular pergunta"));
    // Um erro só vai uma vez para o caderno.
    let _ = h.get_by_label("Caderno de erros (1)");
}

#[test]
fn teclas_1_a_5_respondem() {
    let (mut h, t) = aula_na_pergunta("v2");
    foco(&mut h, Key::Num5);
    let _ = h.get_by_label("Correto!");
    clicar(&mut h, "Seguir a aula");
    ir_para_pergunta(&mut h, t, "v4");
    foco(&mut h, Key::Num2);
    let _ = h.get_by_label("Ainda não.");
    let _ = h.get_by_label(DIAGNOSTICO_SOMA_METADE);
    assert!(desabilitado(&h, "B) S ÷ 2"));
    // Repetir a mesma tecla não gasta a tentativa.
    foco(&mut h, Key::Num2);
    let _ = h.get_by_label("Ainda não.");
}

#[test]
fn numerica_formatos_e_entrada_invalida() {
    let (mut h, _) = aula_na_pergunta("r1");
    let _ = h.get_by_label(ENUNCIADO_R1);
    // Chegou andando: o campo já tem o foco.
    assert!(campo(&h).is_focused());
    let _ = h.get_by_label("Tentativa 1 de 2");
    digitar_e_enter(&mut h, "abc");
    let _ = h.get_by_label("Não entendi “abc”. Escreva um número como 8, -3, 3/4 ou 0,75.");
    let _ = h.get_by_label("Tentativa 1 de 2");
    assert!(campo(&h).is_focused(), "o campo volta a ter o foco");
    assert_eq!(campo(&h).value().as_deref(), Some("abc"));
    for _ in 0..3 {
        foco(&mut h, Key::Backspace);
    }
    assert_eq!(campo(&h).value().as_deref().unwrap_or(""), "");
    digitar_e_enter(&mut h, "16/2");
    let _ = h.get_by_label("Correto!");
    let _ = h.get_by_label("Isso mesmo! 16 ÷ 2 = 8.");
    // O campo some; o foco vai para "Seguir a aula".
    assert!(h.query_by_role(Role::TextInput).is_none());
    assert!(h.get_by_label("Seguir a aula").is_focused());

    // O botão "Responder" também responde, e a vírgula decimal vale.
    let (mut h, _) = aula_na_pergunta("r1");
    campo(&h).type_text("8,0");
    h.run();
    clicar(&mut h, "Responder");
    let _ = h.get_by_label("Correto!");
    // Uma resposta errada limpa o campo, e a mesma resposta, de outro jeito, é recusada sem gastar tentativa.
    let (mut h, _) = aula_na_pergunta("a1");
    digitar_e_enter(&mut h, "10");
    let _ = h.get_by_label("Ainda não.");
    assert_eq!(campo(&h).value().as_deref().unwrap_or(""), "");
    digitar_e_enter(&mut h, "10,0");
    let _ = h.get_by_label("Você já tentou essa resposta. Tente outra.");
    let _ = h.get_by_label("Tentativa 2 de 2");
}

#[test]
fn atalhos_ignorados_com_foco_no_campo() {
    let (mut h, _) = aula_na_pergunta("r1");
    assert!(campo(&h).is_focused());
    for tecla in [Key::P, Key::S, Key::A, Key::C] {
        foco(&mut h, tecla);
    }
    let motor = h.state().regencia().motor().unwrap();
    assert!(!motor.pausado());
    assert_eq!(pergunta_ativa(&h).as_deref(), Some("r1"));
    assert!(!h.state().regencia().atendimento().caderno_aberto());
    assert!(campo(&h).is_focused());
    // Esc tira o foco do campo e os atalhos voltam a valer.
    foco(&mut h, Key::Escape);
    assert!(!campo(&h).is_focused());
    foco(&mut h, Key::P);
    assert!(h.state().regencia().motor().unwrap().pausado());
}

#[test]
fn salto_nao_rouba_o_foco() {
    let mut h = em_aula(1280.0, 720.0);
    for _ in 0..6 {
        foco(&mut h, Key::A);
    }
    assert_eq!(pergunta_ativa(&h).as_deref(), Some("s1"));
    let _ = campo(&h);
    assert!(!campo(&h).is_focused(), "um salto não pede o foco do campo");
    // O atalho A ainda vale: avança para o fim da aula.
    foco(&mut h, Key::A);
    assert_eq!(situacao_do_motor(&h), Situacao::Concluida);
}

#[test]
fn saida_vale_na_primeira_e_resumo_mostra_dominio() {
    let (mut h, t) = aula_na_pergunta("s1");
    let _ = h.get_by_label("Item de saída 1 de 3 · vale só a 1ª tentativa");
    digitar_e_enter(&mut h, "18");
    let _ = h.get_by_label("Correto!");
    clicar(&mut h, "Seguir a aula");
    let t = ir_para_pergunta(&mut h, t, "s2");
    digitar_e_enter(&mut h, "8");
    // Item de saída errado: encerra na hora, com a resposta certa.
    let _ = h.get_by_label("Não foi desta vez.");
    let _ = h.get_by_label("A resposta certa é 7.");
    clicar(&mut h, "Seguir a aula");
    let t = ir_para_pergunta(&mut h, t, "s3");
    foco(&mut h, Key::Num1);
    let _ = h.get_by_label("Correto!");
    clicar(&mut h, "Seguir a aula");
    for id in ["p1", "p2", "p3"] {
        ir_para_pergunta(&mut h, t, id);
        clicar(&mut h, "Pular pergunta");
    }
    assert_eq!(situacao_do_motor(&h), Situacao::Concluida);
    let _ = h.get_by_label("Resumo da aula");
    let _ = h.get_by_label("Itens de saída: 2 de 3 certos — domínio alcançado.");
    let _ = h.get_by_label("Item de saída: 2 de 3");
    let _ = h.get_by_label("Caderno de erros (1)");
}

#[test]
fn caderno_pelo_botao_e_pela_tecla_c() {
    let mut h = cena(1280.0, 720.0);
    let _ = h.get_by_label("Caderno de erros (0)");
    clicar(&mut h, "Caderno de erros (0)");
    let _ = h.get_by_label("Seu caderno de erros está vazio.");
    let _ = h.get_by_label("0 ativa(s) · 0 dominada(s)");
    clicar(&mut h, "Fechar caderno");
    assert!(sem_no(&h, "Seu caderno de erros está vazio."));
    // Pela tecla C, sem aula (a tecla F, de voz, continua sem efeito).
    foco(&mut h, Key::C);
    let _ = h.get_by_label("Fechar caderno");
    foco(&mut h, Key::C);
    let _ = h.get_by_label("Caderno de erros (0)");
    foco(&mut h, Key::F);
    assert!(!h.state().regencia().voz_ligada());
    // Com a aula correndo, C pausa e C de novo retoma.
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 9.0);
    assert!(!h.state().regencia().motor().unwrap().pausado());
    foco(&mut h, Key::C);
    assert!(h.state().regencia().motor().unwrap().pausado());
    let _ = h.get_by_label("Seu caderno de erros está vazio.");
    foco(&mut h, Key::C);
    assert!(!h.state().regencia().motor().unwrap().pausado());
    assert!(sem_no(&h, "Seu caderno de erros está vazio."));
}

#[test]
fn caderno_persiste_ida_e_volta() {
    let (mut h, _) = aula_na_pergunta("a1");
    digitar_e_enter(&mut h, "10");
    let _ = h.get_by_label("Caderno de erros (1)");
    assert!(h.state_mut().tomar_caderno_mudou());
    let mut armazem = armazem();
    persistencia::salvar(&mut armazem, h.state().caderno());
    // Uma sessão nova, com o que foi lido do armazenamento.
    let carregado = persistencia::carregar(Some(&armazem));
    assert!(carregado.ilegiveis.is_empty());
    let mut estado = EstadoCena::com_aula(aula_minima(), carregado.caderno);
    estado.definir_hoje(dia());
    let mut h = cena_com(1280.0, 720.0, estado);
    clicar(&mut h, "Caderno de erros (1)");
    let _ = h.get_by_label("Sua resposta: 10 · Resposta certa: 12");
    let _ = h.get_by_label("Acertos seguidos: 0 de 3 · próxima revisão: 06/12/2026 (+1 dia)");
    let _ = h.get_by_label("Ana · Soma e diferença (fixture mínima de teste) · Problemas-tipo: soma e diferença · 05/12/2026");
    let _ = h.get_by_label(DIAGNOSTICO_SOMA_METADE);
    let _ = h.get_by_label("1 ativa(s) · 0 dominada(s)");
    let _ = h.get_by_label("Conceito: 1");
}

#[test]
fn painel_nao_cobre_lousa_nem_faixa() {
    let mut telas = sala::RESOLUCOES_DE_REFERENCIA.to_vec();
    telas.push((sala::LARGURA_MINIMA, sala::ALTURA_MINIMA));
    for (w, hh) in telas {
        let mut h = em_aula_com(w, hh, CadernoErros::default());
        ir_para_pergunta(&mut h, T0 + 5.0, "r1");
        let (l, origem) = layout_na_tela(&h);
        let painel = retangulo(&h, ROTULO_PAINEL);
        let esperado = na_tela(origem, &l.painel);
        assert!(
            (painel.min - esperado.min).abs().max_elem() < 0.5
                && (painel.size() - esperado.size()).abs().max_elem() < 0.5,
            "{w}x{hh}: painel {painel:?} e o do layout {esperado:?}"
        );
        let nao_cruza = |nome: &str, outro: Rect| {
            let i = painel.intersect(outro);
            assert!(
                i.width().max(0.0) * i.height().max(0.0) <= 0.5,
                "{w}x{hh}: painel cobre {nome}"
            );
        };
        nao_cruza("a lousa", retangulo(&h, ROTULO_LOUSA));
        nao_cruza("a faixa", retangulo(&h, ROTULO_FAIXA_AULA));
        nao_cruza("o aviso", na_tela(origem, &l.aviso));
        let botao = retangulo(&h, "Caderno de erros (0)");
        assert!(
            na_tela(origem, &l.botao_caderno)
                .expand(0.5)
                .contains_rect(botao),
            "{w}x{hh}: botão do caderno {botao:?} fora de {:?}",
            l.botao_caderno
        );
        // No mínimo o painel é baixo e rola: só a presença dos nós vale; nas demais telas o conteúdo cabe.
        let _ = h.get_by_label(ENUNCIADO_R1);
        let _ = campo(&h);
        let _ = h.get_by_label("Responder");
        if (w, hh) != (sala::LARGURA_MINIMA, sala::ALTURA_MINIMA) {
            let dentro = painel.expand(0.5);
            for (nome, r) in [
                ("enunciado", retangulo(&h, ENUNCIADO_R1)),
                ("campo", campo(&h).rect()),
                ("Responder", retangulo(&h, "Responder")),
            ] {
                assert!(
                    dentro.contains_rect(r),
                    "{w}x{hh}: {nome} {r:?} fora do painel {painel:?}"
                );
            }
        }
    }
}

#[test]
fn teclas_alternativas_batem_com_o_core() {
    assert_eq!(TECLAS_ALTERNATIVAS.len(), Letra::TODAS.len());
    for ((tecla, letra), esperada) in TECLAS_ALTERNATIVAS.iter().zip(Letra::TODAS) {
        assert_eq!(*letra, esperada);
        assert_eq!(tecla.symbol_or_name(), letra.tecla(), "{letra:?}");
    }
}

#[test]
fn texto_nao_enviado_nao_passa_para_a_proxima_pergunta() {
    let (mut h, _) = aula_na_pergunta("r1");
    campo(&h).type_text("abc");
    h.run();
    assert_eq!(campo(&h).value().as_deref(), Some("abc"));
    ir_para_pergunta(&mut h, T0 + 100.0, "a1");
    assert_eq!(campo(&h).value().as_deref().unwrap_or(""), "");
}

#[test]
fn painel_absorve_arraste_dos_avatares() {
    let (mut h, _) = aula_na_pergunta("r1");
    let de = aluno_rect(&h, ANA).center();
    let painel = retangulo(&h, ROTULO_PAINEL);
    assert!(
        painel.contains(de),
        "Ana ({de:?}) deve estar sob o painel {painel:?}"
    );
    let para = retangulo(&h, ROTULO_ESPERA).center();
    let _ = h.state_mut().drenar_eventos();
    arrastar(&mut h, de, para, |_| {});
    assert!(matches!(situacao(&h, ANA), Some(SituacaoAluno::Sentado(_))));
    assert!(h.state_mut().drenar_eventos().is_empty());
}

#[test]
fn fechar_resumo_destrava_a_aluna_para_encerrar_a_aula() {
    let (mut h, _) = aula_na_pergunta("p3");
    clicar(&mut h, "Pular pergunta");
    assert_eq!(situacao_do_motor(&h), Situacao::Concluida);
    let _ = h.get_by_label("Resumo da aula");
    clicar(&mut h, "Fechar resumo");
    assert!(sem_no(&h, "Resumo da aula"));
    assert!(sem_no(&h, "Fechar resumo"));
    let _ = h.state_mut().drenar_eventos_sessao();
    let de = aluno_rect(&h, ANA).center();
    let para = retangulo(&h, ROTULO_ESPERA).center();
    arrastar(&mut h, de, para, |_| {});
    assert_eq!(situacao(&h, ANA), Some(SituacaoAluno::EmPe));
    assert!(
        h.state_mut()
            .drenar_eventos_sessao()
            .iter()
            .any(|e| matches!(e, EventoSessao::AulaEncerrada { .. }))
    );
}

#[test]
fn feedback_rola_ate_aparecer_no_painel_baixo() {
    let mut h = em_aula_com(
        sala::LARGURA_MINIMA,
        sala::ALTURA_MINIMA,
        CadernoErros::default(),
    );
    ir_para_pergunta(&mut h, T0 + 5.0, "a1");
    digitar_e_enter(&mut h, "10");
    // O nó "Ainda não." é o do cartão do retorno; o título (sem nó) fica entre o topo do cartão e a 1ª linha do
    // feedback. Os dois pontos têm de estar no painel: o título inteiro aparece, sem a ponta cortada em cima.
    let cartao = h.get_by_label("Ainda não.").rect();
    // A 1ª linha do feedback: o texto de cima entre os que o cartão contém (o título não tem nó).
    let primeira_linha = h
        .query_all_by_role(Role::Label)
        .map(|n| n.rect())
        .filter(|r| r.min.y > cartao.min.y && cartao.contains_rect(*r))
        .map(|r| r.min.y)
        .min_by(f32::total_cmp)
        .expect("o cartão do retorno tem linhas");
    let painel = retangulo(&h, ROTULO_PAINEL).expand(0.5);
    // O título termina um espaço entre itens antes da 1ª linha.
    let titulo_ate = primeira_linha - h.ctx.global_style().spacing.item_spacing.y;
    assert!(
        cartao.min.y >= painel.min.y - 2.0,
        "o topo do retorno {cartao:?} está acima do painel {painel:?}"
    );
    assert!(
        titulo_ate > cartao.min.y && titulo_ate <= painel.max.y,
        "o título do retorno (cartão {cartao:?}, o título termina em {titulo_ate}) não cabe no painel {painel:?}"
    );
}
