//! A aplicação da prova objetiva pela API pública: a nota do Canguru com números fixos, a abertura de todo simulado
//! objetivo (os montados aqui e os do banco embutido), o treino sorteado e uma prova inteira com relógio injetado.

mod comum;

use comum::banco_minima_texto;
use comum::fixtures::{canguru, lista, objetiva};
use olimpic_core::aula::Letra;
use olimpic_core::banco::Estilo;
use olimpic_core::banco::{ListaValida, TipoQuestao, carregar};
use olimpic_core::catalogo::banco;
use olimpic_core::prova::nota::{Acerto, texto_da_nota};
use olimpic_core::prova::treino::{PedidoTreino, questoes_disponiveis, sortear};
use olimpic_core::prova::{ErroProva, MotivoEntrega, Prova, texto_do_tempo};

fn simulado_obmep() -> ListaValida {
    let questoes = (1..=20)
        .map(|i| objetiva(&format!("sim-q{i:02}")))
        .collect();
    carregar(&lista(Some("obmep-f1"), questoes)).expect("simulado da OBMEP válido")
}

fn simulado_canguru() -> ListaValida {
    let valores = {
        let f = Estilo::Canguru.formato();
        f.valores.do_simulado(f.questoes).unwrap()
    };
    let questoes = valores
        .into_iter()
        .enumerate()
        .map(|(i, v)| canguru(i + 1, v))
        .collect();
    carregar(&lista(Some("canguru"), questoes)).expect("simulado do Canguru válido")
}

#[test]
fn nota_do_canguru_com_numeros_fixos() {
    // As 24 respostas do plano: por faixa de 8 questões, (certas, erradas) e o resto em branco.
    //   3 pontos: 6 certas, 1 errada, 1 em branco = 17,25
    //   4 pontos: 5 certas, 2 erradas, 1 em branco = 18
    //   5 pontos: 3 certas, 3 erradas, 2 em branco = 11,25
    // 46,5 de questões + 24 de bônus = 70,5.
    let mut prova = Prova::simulado(&simulado_canguru(), 0.0).expect("abre");
    for (faixa, (certas, erradas)) in [(6, 1), (5, 2), (3, 3)].into_iter().enumerate() {
        for k in 0..certas {
            prova.responder(faixa * 8 + k, Letra::A, 1.0).unwrap();
        }
        for k in certas..certas + erradas {
            prova.responder(faixa * 8 + k, Letra::D, 1.0).unwrap();
        }
    }
    let resultado = prova.entregar(600.0).expect("entrega");
    assert_eq!(texto_da_nota(&resultado.nota), "70,5");
    assert_eq!(texto_da_nota(&resultado.nota_maxima), "120");
    assert_eq!(resultado.acertos(), 14);
    assert_eq!(resultado.segundos_usados, 600.0);
    assert_eq!(resultado.motivo, MotivoEntrega::Entregue);
    let erradas = resultado
        .questoes
        .iter()
        .filter(|q| q.acerto == Acerto::Errado)
        .count();
    assert_eq!(erradas, 6);
}

#[test]
fn todo_simulado_objetivo_embutido_abre() {
    let mut listas: Vec<ListaValida> = banco().iter().cloned().collect();
    // Os montados aqui valem mesmo com o banco embutido ainda vazio.
    listas.extend([simulado_obmep(), simulado_canguru()]);
    let mut abertos = 0;
    for l in &listas {
        let Some(estilo) = l.lista().simulado else {
            continue;
        };
        if estilo.formato().tipo != TipoQuestao::Objetiva {
            continue;
        }
        let formato = estilo.formato();
        let mut prova =
            Prova::simulado(l, 10.0).unwrap_or_else(|e| panic!("{}: {e}", l.lista().id));
        assert_eq!(prova.questoes().len(), formato.questoes);
        assert_eq!(prova.duracao(), f64::from(formato.minutos) * 60.0);
        assert_eq!(
            texto_do_tempo(prova.restante(10.0)),
            texto_do_tempo(f64::from(formato.minutos) * 60.0)
        );
        let r = prova.entregar(20.0).expect("entrega em branco");
        let esperada = if estilo == Estilo::Canguru { "24" } else { "0" };
        assert_eq!(texto_da_nota(&r.nota), esperada, "{}", l.lista().id);
        assert_eq!(r.acertos(), 0);
        abertos += 1;
    }
    assert!(abertos >= 2, "os simulados montados aqui precisam abrir");
}

#[test]
fn treino_do_banco_embutido_e_deterministico() {
    let listas: Vec<ListaValida> = banco().iter().cloned().collect();
    let pedido = PedidoTreino {
        estilo: Estilo::ObmepF1,
        topico: None,
        quantidade: 5,
    };
    let disponiveis = questoes_disponiveis(&listas, Estilo::ObmepF1, None).len();
    if disponiveis >= 5 {
        let a = sortear(&listas, &pedido, 2026).expect("sorteia");
        let b = sortear(&listas, &pedido, 2026).expect("sorteia de novo");
        let ids = |qs: &[olimpic_core::banco::Questao]| -> Vec<String> {
            qs.iter().map(|q| q.id.clone()).collect()
        };
        assert_eq!(ids(&a), ids(&b));
        assert_eq!(a.len(), 5);
    } else {
        assert_eq!(
            sortear(&listas, &pedido, 2026),
            Err(ErroProva::PoucasQuestoes {
                pedidas: 5,
                disponiveis
            })
        );
    }
    // Com o simulado montado aqui sempre há o que sortear, e o treino abre com o tempo proporcional.
    let todas = [simulado_obmep()];
    let qs = sortear(&todas, &pedido, 7).expect("sorteia");
    let prova = Prova::treino(Estilo::ObmepF1, qs, 0.0).expect("abre");
    assert_eq!(prova.duracao(), 38.0 * 60.0);
}

#[test]
fn prova_inteira_com_relogio() {
    let minima = carregar(&banco_minima_texto()).expect("a mínima do banco é válida");
    let pedido = PedidoTreino {
        estilo: Estilo::ObmepF1,
        topico: None,
        quantidade: 1,
    };
    let qs = sortear(std::slice::from_ref(&minima), &pedido, 1).expect("há uma objetiva");
    let mut prova = Prova::treino(Estilo::ObmepF1, qs, 500.0).expect("abre");
    assert_eq!(prova.duracao(), 8.0 * 60.0);
    prova.responder(0, Letra::A, 530.0).expect("responde");
    let r = prova.entregar(560.0).expect("entrega");
    assert_eq!(r.acertos(), 1);
    assert_eq!(r.segundos_usados, 60.0);
    assert_eq!(texto_da_nota(&r.nota), "1");
    assert_eq!(prova.entregar(570.0), Err(ErroProva::Encerrada));
}
