//! Testes de tela da aula piloto (a aula em uso: `aulas/galinhas-e-coelhos.json`), com relógio simulado. Os textos vêm
//! do catálogo; só o título está escrito aqui, e prova que a sala dá a piloto. A mecânica geral (feedback, teclado,
//! caderno) é testada com a fixture mínima em `interacao_aluno.rs` e `motor_aula.rs`.

use eframe::egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_core::aula::Passo;
use olimpic_core::catalogo;
use olimpic_core::motor::Situacao;
use olimpic_core::sala::ROTULO_FAIXA_AULA;

mod comum;
use comum::*;

const TITULO_DA_PILOTO: &str = "Galinhas e coelhos: quatro métodos";

fn situacao_do_motor(h: &Harness<'_, EstadoCena>) -> Situacao {
    h.state()
        .regencia()
        .motor()
        .expect("a aula roda")
        .situacao()
}

#[test]
fn sala_da_a_aula_piloto() {
    let aula = catalogo::aula_em_uso();
    let primeira_fala = aula
        .aula()
        .passos()
        .find_map(|(.., p)| match p {
            Passo::Fala(t) => Some(t.clone()),
            _ => None,
        })
        .expect("a aula começa com uma fala");
    let mut h = em_aula_em_uso(1280.0, 720.0);
    no_instante(&mut h, T0 + 8.0);
    assert!(na_lousa(&h, TITULO_DA_PILOTO));
    let faixa = retangulo(&h, ROTULO_FAIXA_AULA);
    assert!(faixa.contains_rect(retangulo(&h, &primeira_fala)));
}

#[test]
fn piloto_percorre_as_24_perguntas_em_ordem() {
    let aula = catalogo::aula_em_uso();
    let esperadas: Vec<String> = aula
        .aula()
        .perguntas()
        .map(|(.., p)| p.id.clone())
        .collect();
    assert_eq!(esperadas.len(), 24);

    let mut h = em_aula_em_uso(1280.0, 720.0);
    let mut visitadas: Vec<String> = Vec::new();
    let mut t = T0 + 5.0;
    for _ in 0..2000 {
        if situacao_do_motor(&h) == Situacao::Concluida {
            break;
        }
        t += 20.0;
        no_instante(&mut h, t);
        if let Some(id) = pergunta_ativa(&h) {
            if id == "v7" {
                // A última variação mostra a posição na sequência: 8 de 8.
                let _ = h.get_by_label("Variação 8 de 8");
            }
            visitadas.push(id);
            clicar(&mut h, "Pular pergunta");
        }
    }
    assert_eq!(situacao_do_motor(&h), Situacao::Concluida);
    assert_eq!(visitadas, esperadas);
}

#[test]
fn erro_previsto_na_exploracao_mostra_diagnostico_e_reacao() {
    let aula = catalogo::aula_em_uso();
    let erro = aula
        .aula()
        .erro_previsto("e-esquece-dividir")
        .expect("erro previsto da piloto");
    let mut h = em_aula_em_uso(1280.0, 720.0);
    ir_para_pergunta(&mut h, T0 + 5.0, "ex-supor-coelhos");
    // Todos coelhos: 60 − 44 = 16 sobram; quem responde 16 acha o que sobra e não divide.
    campo(&h).type_text("16");
    h.run();
    foco(&mut h, Key::Enter);
    let _ = h.get_by_label("Ainda não.");
    let _ = h.get_by_label(&format!(
        "Diagnóstico — {}: {}",
        erro.tipo.nome(),
        erro.descricao
    ));
    // A reação planejada do professor é a fala da legenda e cabe na faixa.
    let faixa = retangulo(&h, ROTULO_FAIXA_AULA);
    assert!(faixa.contains_rect(retangulo(&h, &erro.reacao)));
}

/// Os métodos são explicados na lousa antes de qualquer pergunta sobre galinhas e coelhos: até chegar à primeira
/// (`ex-tabela`), o aluno só passou pelas três contas de cabeça da revisão, e as 8 linhas dos métodos, a conferência
/// e o segundo exemplo já estão escritos.
#[test]
fn metodos_na_lousa_antes_da_primeira_pergunta_do_problema() {
    let aula = catalogo::aula_em_uso();
    let quadro = &aula.aula().quadro;
    let mut h = em_aula_em_uso(1280.0, 720.0);
    let mut visitadas: Vec<String> = Vec::new();
    let mut t = T0 + 5.0;
    for _ in 0..200 {
        if pergunta_ativa(&h).as_deref() == Some("ex-tabela") {
            break;
        }
        t += 20.0;
        no_instante(&mut h, t);
        if let Some(id) = pergunta_ativa(&h)
            && id != "ex-tabela"
        {
            visitadas.push(id);
            clicar(&mut h, "Pular pergunta");
        }
    }
    assert_eq!(pergunta_ativa(&h).as_deref(), Some("ex-tabela"));
    assert_eq!(visitadas, ["r1", "r-35-vezes-4", "r-metade-de-94"]);

    let dos_metodos = quadro.regioes[1]
        .entradas
        .iter()
        .chain(&quadro.regioes[2].entradas);
    let outras = quadro.regioes[0]
        .entradas
        .iter()
        .filter(|e| e.id == "q-ancora-3" || e.id == "q-exemplo-2");
    let mut conferidas = 0;
    for entrada in dos_metodos.chain(outras) {
        assert!(
            na_lousa(&h, &entrada.texto),
            "`{}` não está na lousa",
            entrada.id
        );
        conferidas += 1;
    }
    assert_eq!(conferidas, 10);
}
