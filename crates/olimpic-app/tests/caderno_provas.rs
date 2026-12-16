//! Testes de tela do caderno de erros alimentado pelas provas (egui_kittest, sem GPU): os erros do simulado objetivo
//! e da correção discursiva vão ao caderno uma vez, o resultado diz quantos foram e o caderno aparece na sala. Os
//! textos e as regras vêm do core; o conteúdo das questões é lido do banco embutido, nunca digitado aqui.

use egui_kittest::kittest::Queryable as _;
use olimpic_core::aula::Resposta;
use olimpic_core::avaliacao::rotulo_da_alternativa;
use olimpic_core::banco::{Gabarito, Questao};
use olimpic_core::caderno::{ID_DO_BANCO, Origem, texto_do_caderno};
use olimpic_core::discursiva::visao::{
    ROTULO_CONCLUIR, ROTULO_CONFIRMAR_CONCLUSAO, ROTULO_CONFIRMAR_SAIDA_CORRECAO,
};
use olimpic_core::prova::visao::{ROTULO_CONFIRMAR_ENTREGA, ROTULO_ENTREGAR, ROTULO_VOLTAR_SALA};

mod comum;
use comum::*;

const OBMEP_F1: &str = "obmep-f1-1";
const OBMEP_F2: &str = "obmep-f2-1";

fn primeira_questao(id_da_lista: &str) -> Questao {
    lista_embutida(id_da_lista)
        .expect("o banco embutido tem o simulado")
        .lista()
        .questoes[0]
        .clone()
}

#[test]
fn simulado_objetivo_manda_a_errada_ao_caderno() {
    let q01 = primeira_questao(OBMEP_F1);
    let Gabarito::Objetiva(m) = &q01.gabarito else {
        panic!("objetiva");
    };
    let errada = primeira_errada(&q01);
    let mut h = na_folha(OBMEP_F1, 900.0, 800.0);
    entregar_com_a_q01_errada(&mut h, &q01);

    let linha = texto_do_caderno(1);
    assert_eq!(linha, "1 questão foi para o caderno de erros.");
    assert!(h.query_by_label(&linha).is_some(), "falta `{linha}`");
    let entradas = h.state().caderno().entradas();
    assert_eq!(entradas.len(), 1);
    let e = &entradas[0];
    assert_eq!(e.aluno, "Ana");
    assert_eq!(e.aula_id, ID_DO_BANCO);
    assert_eq!(e.pergunta_id, q01.id);
    assert_eq!(e.origem, Origem::Simulado);
    assert_eq!(
        e.erro.as_ref().map(|x| x.id.as_str()),
        m.erro_de(errada),
        "o erro da alternativa marcada"
    );
    assert_eq!(e.resposta_dada, rotulo_da_alternativa(m, errada));
    assert!(h.state_mut().tomar_caderno_mudou());
    assert!(!h.state_mut().tomar_caderno_mudou());

    // De volta à sala, o botão conta a página, e o caderno mostra o enunciado e a ideia-chave.
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    clicar(&mut h, "Caderno de erros (1)");
    let enunciado = format!("Enunciado: {}", q01.enunciado);
    assert!(h.query_by_label(&enunciado).is_some(), "falta o enunciado");
    let ideia = format!("Ideia-chave: {}", q01.ideia);
    assert!(h.query_by_label(&ideia).is_some(), "falta `{ideia}`");
}

#[test]
fn aluno_em_foco_assina_a_pagina() {
    let q01 = primeira_questao(OBMEP_F1);
    let mut h = cena(900.0, 800.0);
    no_instante(&mut h, T0);
    clicar(&mut h, olimpic_core::prova::visao::ROTULO_PROVAS);
    escolher_aluno(&mut h, "Bruno");
    abrir_simulado(&mut h, &item_da_lista(OBMEP_F1), T0);
    entregar_com_a_q01_errada(&mut h, &q01);
    let entradas = h.state().caderno().entradas();
    assert_eq!(entradas.len(), 1);
    assert_eq!(entradas[0].aluno, "Bruno");
}

#[test]
fn correcao_discursiva_manda_a_questao_ao_caderno() {
    let q1 = primeira_questao(OBMEP_F2);
    let item_a = &q1.discursiva().expect("discursiva").itens[0];
    let Some(Resposta::Numerica(n)) = &item_a.resposta else {
        panic!("o item a tem resposta numérica");
    };
    let errada = n.valor.to_string().parse::<i64>().expect("inteiro") + 1;
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    digitar(&mut h, 0, &errada.to_string());
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    assert!(
        h.state().caderno().entradas().is_empty(),
        "ainda na correção"
    );
    clicar(&mut h, ROTULO_CONCLUIR);
    clicar(&mut h, ROTULO_CONFIRMAR_CONCLUSAO);

    let linha = texto_do_caderno(1);
    assert!(h.query_by_label(&linha).is_some(), "falta `{linha}`");
    let entradas = h.state().caderno().entradas();
    assert_eq!(entradas.len(), 1);
    assert_eq!(entradas[0].pergunta_id, q1.id);
    assert_eq!(entradas[0].origem, Origem::Simulado);
    assert!(
        entradas[0]
            .resposta_dada
            .starts_with(&format!("a) {errada}"))
    );
}

#[test]
fn sair_da_correcao_sem_concluir_nao_grava() {
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    digitar(&mut h, 0, "999");
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    clicar(&mut h, ROTULO_CONFIRMAR_SAIDA_CORRECAO);
    assert!(h.state().sala_de_prova().is_none());
    assert!(h.state().caderno().entradas().is_empty());
    assert!(!h.state_mut().tomar_caderno_mudou());
}
