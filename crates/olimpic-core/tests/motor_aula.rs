//! Testes de integração do motor da aula, com a fixture mínima (e não o catálogo, que muda na aula piloto).
//! Os tempos são diádicos, então as comparações são exatas.

use std::sync::Arc;

use olimpic_core::aula::{Aula, AulaValida, Passo, carregar};
use olimpic_core::motor::{
    EventoMotor, FIM_DA_AULA, Motor, Posicao, Situacao, Velocidade, quadro_em,
};

mod comum;

const T: f64 = 100.0;

fn aula() -> Arc<AulaValida> {
    Arc::new(carregar(&comum::minima_texto()).expect("a mínima é válida"))
}

fn motor() -> Motor {
    Motor::novo(aula(), T)
}

fn p(etapa: usize, passo: usize) -> Posicao {
    Posicao { etapa, passo }
}

fn passo(etapa: usize, passo: usize) -> EventoMotor {
    EventoMotor::Passo(p(etapa, passo))
}

/// Leva o motor até a pergunta r1 (posição (0,1)), no instante 106,5.
fn em_r1() -> Motor {
    let mut m = motor();
    m.avancar(106.5);
    assert_eq!(m.posicao(), p(0, 1));
    m
}

/// Anda de 0,25 em 0,25 s, pulando as perguntas, até chegar em `alvo`. Devolve o instante.
fn andar_ate(m: &mut Motor, mut t: f64, alvo: Posicao) -> f64 {
    for _ in 0..100_000 {
        if m.posicao() == alvo {
            return t;
        }
        t += 0.25;
        m.avancar(t);
        if m.situacao() == Situacao::AguardandoResposta && m.posicao() != alvo {
            m.seguir(t);
        }
    }
    panic!("não chegou em {alvo:?}: parou em {:?}", m.posicao());
}

/// O quadro como lista de (título, textos) para comparar nos testes.
fn textos(m: &Motor) -> Vec<(String, Vec<String>)> {
    m.quadro()
        .regioes
        .iter()
        .map(|r| {
            (
                r.titulo.to_string(),
                r.entradas.iter().map(|e| e.texto.to_string()).collect(),
            )
        })
        .collect()
}

#[test]
fn abertura_dura_3s_e_comeca_na_primeira_fala() {
    let mut m = motor();
    assert_eq!(m.situacao(), Situacao::Abertura);
    assert_eq!(m.avancar(102.999), []);
    assert_eq!(m.situacao(), Situacao::Abertura);
    assert_eq!(m.avancar(103.0), [passo(0, 0)]);
    assert_eq!(m.situacao(), Situacao::Andando);
    assert_eq!(m.posicao(), p(0, 0));
}

#[test]
fn para_na_pergunta() {
    let mut m = motor();
    m.avancar(103.0);
    assert_eq!(m.avancar(106.499), []);
    assert_eq!(m.posicao(), p(0, 0));
    assert_eq!(m.avancar(106.5), [passo(0, 1)]);
    assert_eq!(m.situacao(), Situacao::AguardandoResposta);
    assert_eq!(m.avancar(10_000.0), []);
    assert_eq!(m.posicao(), p(0, 1));
}

#[test]
fn salto_grande_atravessa_passos_e_para_na_primeira_pergunta() {
    let mut m = motor();
    assert_eq!(m.avancar(500.0), [passo(0, 0), passo(0, 1)]);
    assert_eq!(m.situacao(), Situacao::AguardandoResposta);
}

#[test]
fn relogio_defensivo() {
    let mut m = motor();
    m.avancar(104.0);
    let antes = m.clone();
    for ruim in [103.0, 0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(m.avancar(ruim), []);
        assert_eq!(m, antes, "agora = {ruim}");
    }
}

#[test]
fn pausa_congela_o_tempo() {
    let mut m = motor();
    m.avancar(103.0);
    assert_eq!(m.pausar(104.0), [EventoMotor::Pausada]);
    assert!(m.pausado());
    let antes = m.clone();
    assert_eq!(m.avancar(1000.0), []);
    assert_eq!(m.posicao(), antes.posicao());
    assert_eq!(m.progresso(), antes.progresso());
    assert_eq!(m.pausar(1000.0), [], "pausar de novo não emite nada");
    assert_eq!(m.continuar(1000.0), [EventoMotor::Retomada]);
    assert_eq!(m.continuar(1000.0), []);
    // A fala tinha 1 s dentro dela: faltam 2,5 s.
    assert_eq!(m.avancar(1002.499), []);
    assert_eq!(m.avancar(1002.5), [passo(0, 1)]);
}

#[test]
fn alternar_pausa_vai_e_volta() {
    let mut m = em_r1();
    assert_eq!(m.alternar_pausa(107.0), [EventoMotor::Pausada]);
    assert_eq!(m.alternar_pausa(108.0), [EventoMotor::Retomada]);
    assert!(!m.pausado());
}

#[test]
fn velocidade_divide_o_tempo() {
    let mut m = motor();
    m.mais_rapido(T);
    m.mais_rapido(T);
    m.mais_rapido(T);
    assert_eq!(m.velocidade(), Velocidade::Dobro);
    // Abertura: 3 s de aula são 1,5 s; a fala: 3,5 s de aula são 1,75 s.
    assert_eq!(m.avancar(103.249), [passo(0, 0)]);
    assert_eq!(m.avancar(103.25), [passo(0, 1)]);

    // Trocar no meio da fala: o tempo anterior conta a 1×.
    let mut m = motor();
    m.avancar(103.0);
    m.avancar(104.0);
    m.mais_rapido(104.0);
    m.mais_rapido(104.0);
    assert_eq!(m.avancar(105.249), []);
    assert_eq!(m.avancar(105.25), [passo(0, 1)]);

    // Mais lento: 0,5× dobra o tempo.
    let mut m = motor();
    m.mais_lento(T);
    assert_eq!(m.velocidade(), Velocidade::Metade);
    assert_eq!(m.avancar(105.999), []);
    assert_eq!(m.avancar(106.0), [passo(0, 0)]);
    m.proxima_velocidade(106.0);
    assert_eq!(m.velocidade(), Velocidade::Normal);
}

#[test]
fn pular_pergunta_segue_para_o_passo_seguinte() {
    let mut m = em_r1();
    assert_eq!(m.seguir(106.5), [passo(1, 0)]);
    assert_eq!(m.situacao(), Situacao::Andando);
    // "Este é o problema de hoje." tem 6 palavras: 3,0 s.
    assert_eq!(m.avancar(109.499), []);
    assert_eq!(m.avancar(109.5), [passo(1, 1)]);
    // Fora de uma pergunta, pular não faz nada.
    assert_eq!(m.seguir(109.5), []);
    assert_eq!(m.posicao(), p(1, 1));
}

#[test]
fn voltar_etapa_recomeca_ou_volta() {
    // 1. Meio da etapa: recomeça a etapa atual.
    let mut m = motor();
    m.avancar(500.0);
    m.seguir(500.0);
    m.avancar(500.0 + 3.0);
    assert_eq!(m.posicao(), p(1, 1));
    assert_eq!(m.voltar_etapa(503.5), [EventoMotor::Salto, passo(1, 0)]);
    assert_eq!(m.progresso(), 0.0);

    // 2. No 1º passo, com menos de 2 s: vai para o início da etapa anterior.
    assert_eq!(m.voltar_etapa(504.0), [EventoMotor::Salto, passo(0, 0)]);
    assert_eq!(m.posicao(), p(0, 0));

    // 2b. No 1º passo, com 2 s ou mais: recomeça a atual.
    let mut m = motor();
    m.avancar(500.0);
    m.seguir(500.0);
    assert_eq!(m.posicao(), p(1, 0));
    m.avancar(502.0);
    assert_eq!(m.voltar_etapa(502.0), [EventoMotor::Salto, passo(1, 0)]);
    assert_eq!(m.progresso(), 0.0);

    // 3. Na 1ª etapa, recomeça a 1ª (do meio dela e de uma pergunta).
    let mut m = motor();
    m.avancar(105.0);
    assert_eq!(m.voltar_etapa(105.0), [EventoMotor::Salto, passo(0, 0)]);
    let mut m = em_r1();
    assert_eq!(m.voltar_etapa(107.0), [EventoMotor::Salto, passo(0, 0)]);
    assert_eq!(m.situacao(), Situacao::Andando);

    // 4. Na abertura, não faz nada.
    let mut m = motor();
    m.avancar(101.0);
    let antes = m.clone();
    assert_eq!(m.voltar_etapa(101.0), []);
    assert_eq!(m, antes);

    // 5. Concluída: recomeça a última etapa (cujo 1º passo é uma pergunta).
    let mut m = motor();
    for _ in 0..7 {
        m.avancar_etapa(T);
    }
    assert_eq!(m.situacao(), Situacao::Concluida);
    assert_eq!(m.voltar_etapa(T), [EventoMotor::Salto, passo(5, 0)]);
    assert_eq!(m.situacao(), Situacao::AguardandoResposta);
}

#[test]
fn avancar_etapa_ate_concluir() {
    let mut m = motor();
    let mut todos = Vec::new();
    for i in 0..7 {
        let eventos = m.avancar_etapa(T);
        if i < 6 {
            assert_eq!(eventos, [EventoMotor::Salto, passo(i, 0)], "avanço {i}");
        } else {
            assert_eq!(eventos, [EventoMotor::Salto, EventoMotor::Concluida]);
        }
        todos.extend(eventos);
    }
    assert_eq!(
        todos
            .iter()
            .filter(|e| **e == EventoMotor::Concluida)
            .count(),
        1
    );
    assert_eq!(m.situacao(), Situacao::Concluida);
    assert_eq!(m.avancar_etapa(T), []);
    assert_eq!(m.avancar(10_000.0), []);
    assert_eq!(m.pausar(T), [], "não se pausa uma aula concluída");
    assert!(!m.pausado());
}

#[test]
fn chegar_ao_fim_andando_emite_concluida() {
    let mut m = motor();
    let mut t = T;
    let mut concluidas = 0;
    for _ in 0..100_000 {
        t += 0.25;
        for e in m.avancar(t).into_iter().chain(m.seguir(t)) {
            if e == EventoMotor::Concluida {
                concluidas += 1;
            }
        }
        if m.situacao() == Situacao::Concluida {
            break;
        }
    }
    assert_eq!(concluidas, 1);
    assert_eq!(m.posicao(), Posicao::fim(m.aula()));
    assert_eq!(m.progresso(), 1.0);
}

#[test]
fn comandos_respeitam_a_pausa() {
    let mut m = em_r1();
    m.pausar(107.0);
    assert_eq!(m.voltar_etapa(108.0), [EventoMotor::Salto, passo(0, 0)]);
    assert!(m.pausado());
    assert_eq!(m.avancar_etapa(109.0), [EventoMotor::Salto, passo(1, 0)]);
    assert!(m.pausado());
    // A pausa congela o relógio da aula mesmo depois dos saltos.
    assert_eq!(m.avancar(1000.0), []);
    assert_eq!(m.posicao(), p(1, 0));
    // Pular pergunta também funciona e mantém a pausa.
    let mut m = em_r1();
    m.pausar(107.0);
    assert_eq!(m.seguir(108.0), [passo(1, 0)]);
    assert!(m.pausado());
    assert_eq!(m.situacao(), Situacao::Andando);
}

#[test]
fn quadro_em_bate_com_a_simulacao() {
    let a = aula();
    let aula: &Aula = a.aula();
    // Todas as posições, mais o fim.
    let mut posicoes: Vec<Posicao> = aula.passos().map(|(e, s, _)| p(e, s)).collect();
    posicoes.push(Posicao::fim(aula));
    for pos in posicoes {
        // Implementação independente: ids aplicados passo a passo; depois, ordem planejada.
        let mut ids: Vec<&str> = Vec::new();
        for (e, s, passo) in aula.passos() {
            if p(e, s) >= pos {
                break;
            }
            match passo {
                Passo::Escrever(id) => ids.push(id),
                Passo::Apagar(id) => ids.retain(|x| x != id),
                _ => {}
            }
        }
        let mut esperado: Vec<(usize, usize, &str)> = Vec::new();
        for (r, regiao) in aula.quadro.regioes.iter().enumerate() {
            for (i, entrada) in regiao.entradas.iter().enumerate() {
                if ids.contains(&entrada.id.as_str()) {
                    esperado.push((r, i, entrada.texto.as_str()));
                }
            }
        }
        let real: Vec<(usize, usize, &str)> = quadro_em(aula, pos, 0.0)
            .regioes
            .iter()
            .flat_map(|r| {
                r.entradas.iter().map(move |e| {
                    assert!(e.completa);
                    (r.indice, e.indice, e.texto)
                })
            })
            .collect();
        assert_eq!(real, esperado, "posição {pos:?}");
    }
}

#[test]
fn escrever_revela_aos_poucos() {
    let a = aula();
    let aula = a.aula();
    let q = quadro_em(aula, p(1, 1), 0.5);
    assert_eq!(q.regioes.len(), 1);
    assert_eq!(q.regioes[0].titulo, "Problema-âncora");
    let entrada = &q.regioes[0].entradas[0];
    assert_eq!(entrada.texto, "Soma 20, d");
    assert!(!entrada.completa);
    let q = quadro_em(aula, p(1, 1), 1.0);
    assert_eq!(q.regioes[0].entradas[0].texto, "Soma 20, diferença 4");
    assert!(q.regioes[0].entradas[0].completa);
    assert!(quadro_em(aula, p(1, 1), 0.0).regioes.is_empty());
}

#[test]
fn voltar_recompoe_o_quadro_exatamente() {
    let mut m = motor();
    let t = andar_ate(&mut m, T, p(3, 0)) + 1.0;
    m.avancar(t);
    assert_eq!(m.posicao(), p(3, 0));
    let tudo = textos(&m);
    assert_eq!(tudo.len(), 2);
    assert_eq!(
        tudo[1].1,
        ["20 − 4 = 16; 16 ÷ 2 = 8 (menor)", "maior = 8 + 4 = 12"]
    );

    // Voltar uma vez: início da exploração, só "Soma 20, diferença 4".
    m.voltar_etapa(t);
    assert_eq!(m.posicao(), p(2, 0));
    assert_eq!(
        textos(&m),
        [(
            "Problema-âncora".to_string(),
            vec!["Soma 20, diferença 4".to_string()]
        )]
    );
    assert_eq!(m.quadro(), quadro_em(m.aula(), m.posicao(), 0.0));

    // Voltar de novo (menos de 2 s depois): início da âncora, quadro vazio.
    m.voltar_etapa(t);
    assert_eq!(m.posicao(), p(1, 0));
    assert!(textos(&m).is_empty());
    assert_eq!(m.quadro(), quadro_em(m.aula(), m.posicao(), 0.0));
}

#[test]
fn avancar_etapa_recompoe_sem_ter_passado() {
    let mut m = motor();
    for _ in 0..4 {
        m.avancar_etapa(T);
    }
    assert_eq!(m.posicao(), p(3, 0));
    assert_eq!(m.quadro(), quadro_em(m.aula(), p(3, 0), 0.0));
    let q = textos(&m);
    assert_eq!(
        q[0],
        (
            "Problema-âncora".to_string(),
            vec!["Soma 20, diferença 4".to_string()]
        )
    );
    assert_eq!(q[1].1.len(), 2);
    assert_eq!(q.len(), 2);
}

#[test]
fn legenda_e_estado() {
    let mut m = motor();
    assert_eq!(m.legenda(), None);
    assert_eq!(m.estado(), "Abertura da aula");
    assert!(!m.mostra_quadro());

    m.avancar(103.0);
    assert!(m.mostra_quadro());
    assert_eq!(
        m.legenda().as_deref(),
        Some("Antes de começar, vamos lembrar de metades.")
    );
    assert_eq!(m.estado(), "Etapa 1 de 6: Revisão");

    m.avancar(106.5);
    assert_eq!(
        m.legenda().as_deref(),
        Some("Pergunta: Quanto é metade de 16?")
    );
    assert_eq!(m.estado(), "Etapa 1 de 6: Revisão · Aguardando resposta");

    m.seguir(106.5);
    m.avancar(109.5);
    assert_eq!(m.posicao(), p(1, 1));
    assert_eq!(m.legenda().as_deref(), Some("Este é o problema de hoje."));
    assert_eq!(m.estado(), "Etapa 2 de 6: Problema-âncora");

    m.pausar(110.0);
    assert_eq!(m.estado(), "Etapa 2 de 6: Problema-âncora · Pausada");
    assert_eq!(m.legenda().as_deref(), Some("Este é o problema de hoje."));

    let mut m = motor();
    for _ in 0..7 {
        m.avancar_etapa(T);
    }
    assert_eq!(m.legenda().as_deref(), Some(FIM_DA_AULA));
    assert_eq!(m.estado(), "Aula concluída");
}

#[test]
fn legenda_herda_a_fala_da_mesma_etapa() {
    let mut m = motor();
    let t = andar_ate(&mut m, T, p(2, 1));
    assert_eq!(
        m.legenda().as_deref(),
        Some("Tirando a diferença, sobram duas barras iguais.")
    );
    // Uma pergunta mostra o próprio enunciado, não a fala da etapa anterior. (Sem fala antes na etapa, um
    // `escrever` ou uma pausa ficam sem legenda: teste `legenda_sem_fala_anterior_na_etapa_fica_vazia`, do motor.)
    let t = andar_ate(&mut m, t, p(5, 0));
    assert_eq!(
        m.legenda().as_deref(),
        Some("Pergunta: Soma 30, diferença 6: qual é o maior?")
    );
    assert!(t > T);
}
