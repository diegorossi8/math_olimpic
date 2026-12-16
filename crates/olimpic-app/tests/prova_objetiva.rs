//! Testes de tela da sala de prova (egui_kittest, sem GPU), com relógio fixo por `no_instante`. Os textos e as regras
//! vêm do core; o conteúdo das questões (gabarito, erro previsto, figura) é lido do banco embutido, nunca digitado.

use eframe::egui::{FontId, Key, Modifiers, Pos2, Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::{EstadoCena, TECLAS_ALTERNATIVAS};
use olimpic_core::aula::Letra;
use olimpic_core::avaliacao::{rotulo_alternativa, texto_diagnostico};
use olimpic_core::banco::{Estilo, Gabarito, ListaValida, Questao};
use olimpic_core::catalogo::{self, BANCO_JSON};
use olimpic_core::prova::visao::{
    AVISO_TEMPO_ESGOTADO, PROVA_PAUSADA, ROTULO_ANTERIOR, ROTULO_COMECAR, ROTULO_CONFIRMAR_ENTREGA,
    ROTULO_CONFIRMAR_SAIDA, ROTULO_CONTINUAR, ROTULO_DESMARCAR, ROTULO_ENTREGAR,
    ROTULO_FOLHA_DE_PROVA, ROTULO_LIMPAR, ROTULO_MARCAR, ROTULO_PAUSAR, ROTULO_PROVAS,
    ROTULO_PROXIMA, ROTULO_SALA_DE_PROVA, ROTULO_VOLTAR_A_PROVA, ROTULO_VOLTAR_LISTA,
    ROTULO_VOLTAR_SALA, linhas_da_capa,
};
use olimpic_core::prova::{Prova, texto_do_tempo};
use olimpic_core::sala::ROTULO_LOUSA;

mod comum;
use comum::*;

const OBMEP: &str = "obmep-f1-1";
const CANGURU: &str = "canguru-1";

fn lista_obmep() -> ListaValida {
    lista_embutida(OBMEP).expect("o banco embutido tem o 1º simulado da OBMEP")
}

fn prova<'a>(h: &'a Harness<'_, EstadoCena>) -> &'a Prova {
    h.state()
        .sala_de_prova()
        .expect("a sala de prova está aberta")
        .prova()
        .expect("a prova começou")
}

fn tecla(letra: Letra) -> Key {
    TECLAS_ALTERNATIVAS
        .iter()
        .find(|(_, l)| *l == letra)
        .map(|(k, _)| *k)
        .expect("toda letra tem tecla")
}

fn certa(q: &Questao) -> Letra {
    match &q.gabarito {
        Gabarito::Objetiva(m) => m.correta,
        Gabarito::Discursiva(_) => panic!("{} não é objetiva", q.id),
    }
}

/// O botão da alternativa `letra` da questão `q`, como a tela o escreve ("B) 14").
fn rotulo_da(q: &Questao, letra: Letra) -> String {
    match &q.gabarito {
        Gabarito::Objetiva(m) => rotulo_alternativa(letra, &m.alternativas[letra.indice()].texto),
        Gabarito::Discursiva(_) => panic!("{} não é objetiva", q.id),
    }
}

#[test]
fn botao_de_provas_so_sem_aula() {
    let mut h = cena(900.0, 600.0);
    no_instante(&mut h, T0);
    assert!(h.query_by_label(ROTULO_PROVAS).is_some());
    let h = em_aula(900.0, 600.0);
    assert!(h.state().regencia().motor().is_some());
    assert!(sem_no(&h, ROTULO_PROVAS));
}

#[test]
fn abre_lista_e_capa_e_volta() {
    let mut h = na_sala_de_prova(900.0, 700.0);
    // A sala de prova é uma tela própria: a sala de aula some.
    assert!(h.query_by_label(ROTULO_SALA_DE_PROVA).is_some());
    assert!(sem_no(&h, ROTULO_LOUSA));
    let item = item_da_lista(OBMEP);
    assert!(
        item.contains("20 questões") && item.contains("2h30"),
        "{item}"
    );
    assert!(h.query_by_label(&item).is_some(), "falta o item `{item}`");

    clicar(&mut h, &item);
    for linha in linhas_da_capa(Estilo::ObmepF1.formato()) {
        assert!(
            h.query_by_label(&linha).is_some(),
            "falta a linha `{linha}`"
        );
    }
    // Da capa, "Voltar à sala" fecha direto, sem confirmação.
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(h.query_by_label(ROTULO_LOUSA).is_some());
    assert!(sem_no(&h, ROTULO_SALA_DE_PROVA));
    assert!(h.state().sala_de_prova().is_none());
}

#[test]
fn relogio_corre_e_pausa_congela() {
    let mut h = na_folha(OBMEP, 900.0, 700.0);
    assert!(h.query_by_label(&texto_do_tempo(9000.0)).is_some());
    no_instante(&mut h, T0 + 61.0);
    let aos_61 = texto_do_tempo(9000.0 - 61.0);
    assert!(
        h.query_by_label(&aos_61).is_some(),
        "falta o relógio {aos_61}"
    );

    clicar(&mut h, ROTULO_PAUSAR);
    no_instante(&mut h, T0 + 61.0 + 600.0);
    assert!(
        h.query_by_label(&aos_61).is_some(),
        "o relógio mudou na pausa"
    );
    assert!(h.query_by_label(PROVA_PAUSADA).is_some());
    assert!(
        !existe_com(&h, "A) "),
        "pausada, a folha não mostra alternativas"
    );

    clicar(&mut h, ROTULO_CONTINUAR);
    assert!(sem_no(&h, PROVA_PAUSADA));
    no_instante(&mut h, T0 + 61.0 + 600.0 + 60.0);
    assert!(
        h.query_by_label(&texto_do_tempo(9000.0 - 61.0 - 60.0))
            .is_some()
    );
    assert!(existe_com(&h, "A) "));
}

#[test]
fn responder_marcar_limpar_pela_grade_e_teclado() {
    let lista = lista_obmep();
    let q2 = lista.lista().questoes[1].clone();
    let mut h = na_folha(OBMEP, 900.0, 700.0);

    foco(&mut h, Key::Num3);
    assert_eq!(prova(&h).resposta(0), Some(Letra::C));
    assert!(h.query_by_label("Questão 1: respondida (C)").is_some());

    foco(&mut h, Key::ArrowRight);
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 1);
    clicar(&mut h, &rotulo_da(&q2, Letra::B));
    clicar(&mut h, ROTULO_MARCAR);
    assert_eq!(prova(&h).resposta(1), Some(Letra::B));
    assert!(
        h.query_by_label("Questão 2: respondida (B), marcada para revisar")
            .is_some()
    );
    assert!(h.query_by_label(ROTULO_DESMARCAR).is_some());

    clicar(&mut h, ROTULO_LIMPAR);
    assert_eq!(prova(&h).resposta(1), None);
    assert!(
        h.query_by_label("Questão 2: em branco, marcada para revisar")
            .is_some()
    );

    // Com Ctrl (Cmd) ou Alt a tecla não responde (livra os atalhos do navegador).
    for modificador in [Modifiers::COMMAND, Modifiers::ALT] {
        h.key_press_modifiers(modificador, Key::Num4);
        h.run();
        assert_eq!(prova(&h).resposta(1), None, "{modificador:?}");
    }

    // A grade leva a qualquer questão, e ← volta.
    clicar(&mut h, "Questão 5: em branco");
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 4);
    foco(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 3);
    // Nas pontas, os botões ficam desabilitados e as setas não passam.
    clicar(&mut h, "Questão 1: respondida (C)");
    foco(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 0);
    assert!(
        h.get_by_label(ROTULO_ANTERIOR)
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        !h.get_by_label(ROTULO_PROXIMA)
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn entregar_pede_confirmacao() {
    let mut h = na_folha(OBMEP, 900.0, 700.0);
    foco(&mut h, Key::Num1);

    clicar(&mut h, ROTULO_ENTREGAR);
    assert!(existe_com(&h, "19 questões em branco"));
    assert!(h.get_by_label(ROTULO_VOLTAR_A_PROVA).is_focused());
    clicar(&mut h, ROTULO_VOLTAR_A_PROVA);
    assert!(!existe_com(&h, "19 questões em branco"));
    assert!(prova(&h).resultado().is_none(), "voltar não entrega");

    clicar(&mut h, ROTULO_ENTREGAR);
    assert!(existe_com(&h, "19 questões em branco"));
    foco(&mut h, Key::Escape);
    assert!(!existe_com(&h, "19 questões em branco"));
    assert!(prova(&h).resultado().is_none(), "Esc não entrega");

    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    assert!(prova(&h).resultado().is_some());
    assert!(existe_com(&h, "Nota: "));
    assert!(sem_no(&h, ROTULO_ENTREGAR));
}

#[test]
fn resultado_tem_as_saidas_fixas_e_leva_a_outro_simulado() {
    // Na menor tela a lista de questões rola, mas as saídas ficam no alto, dentro da folha.
    let mut h = na_folha(OBMEP, 320.0, 360.0);
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    for rotulo in [ROTULO_VOLTAR_SALA, ROTULO_VOLTAR_LISTA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
    // "Outros simulados" volta à lista: o aluno escolhe outro sem passar pela sala.
    clicar(&mut h, ROTULO_VOLTAR_LISTA);
    assert!(h.query_by_label(&item_da_lista(OBMEP)).is_some());
    assert!(h.query_by_label(ROTULO_SALA_DE_PROVA).is_some());
    assert!(h.state().sala_de_prova().unwrap().prova().is_none());
    clicar_rolando(&mut h, &item_da_lista(OBMEP));
    clicar_rolando(&mut h, ROTULO_COMECAR);
    assert!(prova(&h).resultado().is_none(), "uma prova nova");
}

#[test]
fn sair_da_folha_pede_confirmacao() {
    let mut h = na_folha(OBMEP, 900.0, 700.0);
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(existe_com(&h, "A prova em andamento será perdida."));
    assert!(h.query_by_label(ROTULO_SALA_DE_PROVA).is_some());
    assert!(h.state().sala_de_prova().is_some());

    clicar(&mut h, ROTULO_VOLTAR_A_PROVA);
    assert!(!existe_com(&h, "A prova em andamento será perdida."));
    assert!(h.state().sala_de_prova().is_some());

    clicar(&mut h, ROTULO_VOLTAR_SALA);
    clicar(&mut h, ROTULO_CONFIRMAR_SAIDA);
    assert!(h.state().sala_de_prova().is_none());
    assert!(h.query_by_label(ROTULO_LOUSA).is_some());
}

#[test]
fn tempo_esgotado_entrega_sozinho() {
    let mut h = na_folha(OBMEP, 900.0, 700.0);
    clicar(&mut h, ROTULO_ENTREGAR);
    assert!(existe_com(&h, "questões em branco"));
    no_instante(&mut h, T0 + 9000.0);
    assert!(h.query_by_label(AVISO_TEMPO_ESGOTADO).is_some());
    assert!(!existe_com(&h, "questões em branco"), "a confirmação caiu");
    assert!(sem_no(&h, ROTULO_CONFIRMAR_ENTREGA));
    assert!(prova(&h).resultado().is_some());
}

#[test]
fn resultado_mostra_solucao_e_diagnostico() {
    let lista = lista_obmep();
    let q1 = &lista.lista().questoes[0];
    let Gabarito::Objetiva(gabarito) = &q1.gabarito else {
        panic!("objetiva");
    };
    // A 1ª alternativa errada ligada a um erro previsto da questão.
    let (letra, id_do_erro) = Letra::TODAS
        .into_iter()
        .zip(&gabarito.alternativas)
        .find_map(|(l, a)| {
            if l == gabarito.correta {
                return None;
            }
            a.erro.clone().map(|e| (l, e))
        })
        .expect("a questão liga uma alternativa errada a um erro previsto");
    let erro = q1
        .erros_previstos
        .iter()
        .find(|e| e.id == id_do_erro)
        .expect("o erro previsto existe");

    let mut h = na_folha(OBMEP, 900.0, 700.0);
    foco(&mut h, tecla(letra));
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    assert!(h.query_by_label("Nota: 0 de 20").is_some());

    // Fechada, a questão só mostra o cabeçalho.
    assert!(!existe_com(&h, "Diagnóstico"));
    // A lista de questões está abaixo da dobra: rola até o cabeçalho antes de abrir.
    h.get_by_label_contains("Questão 1 · errada").scroll_to_me();
    h.run();
    h.get_by_label_contains("Questão 1 · errada").click();
    h.run();
    // Na folha de 900x700 o resultado passa da altura: as linhas são buscadas na ordem da tela, rolando a folha (as de
    // fora da vista não existem na árvore de acessibilidade).
    let respostas = format!(
        "Sua resposta: {} · Resposta certa: {}",
        rotulo_da(q1, letra),
        rotulo_da(q1, gabarito.correta)
    );
    let ideia = format!("Ideia: {}", q1.ideia);
    let mut linhas = vec![respostas];
    linhas.extend(texto_diagnostico(Some(erro)));
    linhas.push("Solução:".to_string());
    linhas.push(ideia);
    for linha in linhas {
        assert!(rolar_ate_existir(&mut h, &linha, -60.0), "falta `{linha}`");
    }
}

#[test]
fn canguru_da_a_nota_da_regra_na_tela() {
    let Some(canguru) = lista_embutida(CANGURU) else {
        eprintln!("pulou: `{CANGURU}` ainda não está no banco embutido deste branch");
        return;
    };
    let mut h = na_folha(CANGURU, 900.0, 700.0);
    // 3 pontos: 6 certas, 1 errada, 1 em branco; 4 pontos: 5, 2, 1; 5 pontos: 3, 3, 2 (a nota do plano: 70,5).
    let faixas = [(6, 1), (5, 2), (3, 3)];
    let questoes = &canguru.lista().questoes;
    for (i, q) in questoes.iter().enumerate() {
        let (certas, erradas) = faixas[i / 8];
        let posicao = i % 8;
        let correta = certa(q);
        let errada = Letra::TODAS.into_iter().find(|l| *l != correta).unwrap();
        if posicao < certas {
            foco(&mut h, tecla(correta));
        } else if posicao < certas + erradas {
            foco(&mut h, tecla(errada));
        }
        if i + 1 < questoes.len() {
            foco(&mut h, Key::ArrowRight);
        }
    }
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    assert!(h.query_by_label("Nota: 70,5 de 120").is_some());
}

#[test]
fn figura_monoespacada_e_tela_minima() {
    let lista = lista_obmep();
    let figura = lista
        .lista()
        .questoes
        .first()
        .and_then(|q| q.figura.clone())
        .expect("a 1ª questão da OBMEP tem figura");
    let q1 = lista.lista().questoes[0].clone();
    let (largura, altura) = (320.0, 360.0);
    let h = na_folha(OBMEP, largura, altura);
    let figura_no = h.get_by_label(&figura);
    assert!(figura_no.rect().height() > 0.0);

    let janela = Rect::from_min_size(Pos2::ZERO, vec2(largura, altura));
    let sala = retangulo(&h, ROTULO_SALA_DE_PROVA);
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    assert!(janela.contains_rect(sala));
    assert!(
        sala.contains_rect(folha) && folha != sala,
        "a folha é o papel, com margem"
    );
    // Fixos no alto: o cabeçalho cabe inteiro na folha.
    for rotulo in [ROTULO_PAUSAR, ROTULO_ENTREGAR, ROTULO_VOLTAR_SALA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
    // O que rola na vertical fica dentro da folha na horizontal: grade, alternativas e botões.
    let mut rotulos: Vec<String> = (1..=20)
        .map(|n| format!("Questão {n}: em branco"))
        .collect();
    rotulos.extend(Letra::TODAS.iter().map(|l| rotulo_da(&q1, *l)));
    rotulos.extend(
        [
            ROTULO_LIMPAR,
            ROTULO_MARCAR,
            ROTULO_ANTERIOR,
            ROTULO_PROXIMA,
        ]
        .map(String::from),
    );
    for rotulo in &rotulos {
        let r = retangulo(&h, rotulo);
        assert!(
            r.min.x >= folha.min.x && r.max.x <= folha.max.x,
            "{rotulo}: {r:?} sai da folha {folha:?}"
        );
    }
    // A figura (mais larga que a folha, se for o caso) rola na horizontal: o canto dela fica dentro da folha.
    assert!(figura_no.rect().min.x >= folha.min.x);
}

#[test]
fn fontes_tem_glifo_de_todo_o_banco() {
    let h = cena(900.0, 600.0);
    let textos = BANCO_JSON
        .iter()
        .map(|&(nome, texto)| (nome.to_string(), texto.to_string()));
    assert_eq!(
        glifos_ausentes(&h.ctx, textos, FontId::proportional(14.0)),
        Vec::<(String, char)>::new(),
        "o texto do banco usa caracteres que a fonte proporcional não desenha"
    );
    let figuras: Vec<(String, String)> = catalogo::banco()
        .iter()
        .flat_map(|l| l.lista().questoes.iter())
        .filter_map(|q| Some((q.id.clone(), q.figura.clone()?)))
        .collect();
    assert!(!figuras.is_empty(), "o banco tem figuras");
    assert_eq!(
        glifos_ausentes(&h.ctx, figuras, FontId::monospace(14.0)),
        Vec::<(String, char)>::new(),
        "uma figura usa caracteres que a fonte monoespaçada não desenha"
    );
}
