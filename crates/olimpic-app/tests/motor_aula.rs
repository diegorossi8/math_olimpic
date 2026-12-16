//! Testes de tela do motor da aula (egui_kittest, sem GPU), com relógio simulado. Textos, tempos e regras vêm do
//! core; aqui só se confere o que aparece na tela e o que os botões e as teclas fazem.

use std::path::Path;

use eframe::egui::{FontId, Key, Rect, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::{ATALHOS, EstadoCena};
use olimpic_core::aula::jsons_da_pasta;
use olimpic_core::catalogo;
use olimpic_core::identidade;
use olimpic_core::motor::{Comando, PedidoVoz, Situacao};
use olimpic_core::sala::{self, ROTULO_FAIXA_AULA, ROTULO_LOUSA, Retangulo};
use olimpic_core::voz::{AVISO_SEM_VOZ_PT_BR, VozDisponivel};

mod comum;
use comum::*;

const T0: f64 = 100.0;
/// As telas mais apertadas para o quadro final, tiradas das resoluções de referência: a paisagem de menor área e a
/// retrato de menor área.
fn telas_apertadas() -> [(f32, f32); 2] {
    let menor = |paisagem: bool| {
        *sala::RESOLUCOES_DE_REFERENCIA
            .iter()
            .filter(|(w, h)| (w > h) == paisagem)
            .min_by(|a, b| (a.0 * a.1).total_cmp(&(b.0 * b.1)))
            .expect("há uma tela de cada orientação")
    };
    [menor(true), menor(false)]
}
// As constantes abaixo são da fixture mínima (`em_aula`); `quadro_final_de_cada_aula_cabe_nas_regioes` e os glifos
// usam todas as aulas de `aulas/`.
const TITULO: &str = "Soma e diferença (fixture mínima de teste)";
const PRIMEIRA_FALA: &str = "Antes de começar, vamos lembrar de metades.";
const ENUNCIADO_R1: &str = "Pergunta: Quanto é metade de 16?";
const ANCORA: &str = "Soma 20, diferença 4";
const METODO_1: &str = "20 − 4 = 16; 16 ÷ 2 = 8 (menor)";
const METODO_2: &str = "maior = 8 + 4 = 12";

fn situacao_do_motor(h: &Harness<'_, EstadoCena>) -> Situacao {
    h.state()
        .regencia()
        .motor()
        .expect("a aula roda")
        .situacao()
}

/// A fatia planejada de uma entrada do quadro, em coordenadas da tela.
fn fatia(h: &Harness<'_, EstadoCena>, regiao: usize, entrada: usize) -> Rect {
    let (l, origem) = layout_na_tela(h);
    let area = Retangulo {
        x: 0.0,
        y: 0.0,
        largura: l.quadro.largura,
        altura: l.quadro.altura,
    };
    let plano = h
        .state()
        .regencia()
        .motor()
        .expect("a aula roda")
        .layout_quadro(&area);
    let f = plano.regioes[regiao].entradas[entrada];
    na_tela(
        origem,
        &Retangulo {
            x: l.quadro.x + f.x,
            y: l.quadro.y + f.y,
            ..f
        },
    )
}

#[test]
fn aula_comeca_com_saudacao_e_segue_para_a_fala() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 7.9);
    assert!(na_lousa(&h, "Olá, Ana!"));
    assert!(sem_no(&h, PRIMEIRA_FALA));
    let _ = h.get_by_label(ROTULO_FAIXA_AULA);
    no_instante(&mut h, T0 + 8.0);
    let faixa = retangulo(&h, ROTULO_FAIXA_AULA);
    assert!(faixa.contains_rect(retangulo(&h, PRIMEIRA_FALA)));
    assert!(na_lousa(&h, TITULO));
    assert!(sem_no(&h, "Olá, Ana!"));
}

#[test]
fn para_na_pergunta_e_pular_segue() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 200.0);
    let motor_estado = h.state().regencia().motor().unwrap().estado();
    assert!(
        motor_estado.ends_with("Aguardando resposta"),
        "{motor_estado}"
    );
    let _ = h.get_by_label(ENUNCIADO_R1);
    let _ = h.get_by_label(&motor_estado);
    clicar(&mut h, "Pular pergunta");
    let _ = h.get_by_label("Este é o problema de hoje.");
    assert!(sem_no(&h, ENUNCIADO_R1));
}

#[test]
fn escreve_na_regiao_planejada() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 200.0);
    clicar(&mut h, "Pular pergunta");
    // A fala dura 3,0 s e a escrita, 2,5 s.
    no_instante(&mut h, T0 + 200.0 + 3.0 + 2.5);
    let entrada = retangulo(&h, ANCORA);
    let alvo = fatia(&h, 0, 0);
    assert!(
        alvo.expand(0.5).contains_rect(entrada),
        "{entrada:?} fora da fatia {alvo:?}"
    );
    assert!(na_lousa(&h, "Problema-âncora"));
    assert!(sem_no(&h, "Método"));
}

#[test]
fn escrita_aparece_letra_a_letra() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 200.0);
    clicar(&mut h, "Pular pergunta");
    no_instante(&mut h, T0 + 200.0 + 3.0 + 1.25);
    assert!(sem_no(&h, ANCORA));
    let _ = h.get_by_label("Soma 20, d");
    let alvo = fatia(&h, 0, 0);
    assert!(alvo.expand(0.5).contains_rect(retangulo(&h, "Soma 20, d")));
}

#[test]
fn pausar_pelo_botao_e_pelo_teclado() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 8.5);
    assert!(sem_no(&h, "Continuar"));
    clicar(&mut h, "Pausar");
    let _ = h.get_by_label("Continuar");
    assert!(sem_no(&h, "Pausar"));
    no_instante(&mut h, T0 + 108.5);
    let _ = h.get_by_label(PRIMEIRA_FALA);
    assert!(h.state().regencia().motor().unwrap().pausado());
    foco(&mut h, Key::P);
    let _ = h.get_by_label("Pausar");
    assert!(!h.state().regencia().motor().unwrap().pausado());
    foco(&mut h, Key::P);
    let _ = h.get_by_label("Continuar");
}

#[test]
fn velocidade_pelo_botao_e_teclado() {
    let mut h = em_aula(1280.0, 720.0);
    clicar(&mut h, "Velocidade 1×");
    let _ = h.get_by_label("Velocidade 1,5×");
    foco(&mut h, Key::Minus);
    let _ = h.get_by_label("Velocidade 1×");
    foco(&mut h, Key::Plus);
    foco(&mut h, Key::Plus);
    let _ = h.get_by_label("Velocidade 2×");
    foco(&mut h, Key::Equals);
    let _ = h.get_by_label("Velocidade 2×");
}

#[test]
fn voltar_e_avancar_etapa_recompoem_a_lousa() {
    let mut h = em_aula(1280.0, 720.0);
    for _ in 0..3 {
        foco(&mut h, Key::A);
    }
    // Exploração: só a âncora, escrita nas etapas anteriores.
    assert!(na_lousa(&h, ANCORA));
    assert!(sem_no(&h, METODO_1));
    // Anda até o fim da exploração (29,625 s): as duas entradas do método.
    no_instante(&mut h, T0 + 5.0 + 30.0);
    assert!(na_lousa(&h, METODO_1));
    assert!(na_lousa(&h, METODO_2));
    // V uma vez: início da exploração (só a âncora). V de novo, menos de 2 s depois: início da âncora (vazio).
    foco(&mut h, Key::V);
    assert!(na_lousa(&h, ANCORA));
    assert!(sem_no(&h, METODO_1));
    assert!(sem_no(&h, METODO_2));
    foco(&mut h, Key::V);
    for texto in [ANCORA, METODO_1, METODO_2] {
        assert!(sem_no(&h, texto), "{texto}");
    }
    assert!(sem_no(&h, "Problema-âncora"));
}

#[test]
fn levantar_encerra_a_aula_e_esvazia_a_faixa() {
    let mut h = em_aula(1280.0, 720.0);
    no_instante(&mut h, T0 + 10.0);
    let _ = h.get_by_label("Pausar");
    let _ = h.get_by_label(ROTULO_FAIXA_AULA);
    foco(&mut h, Key::L);
    assert!(sem_no(&h, "Pausar"));
    assert!(sem_no(&h, ROTULO_FAIXA_AULA));
    assert!(sem_no(&h, PRIMEIRA_FALA));
    assert!(h.state().regencia().motor().is_none());
    assert!(na_lousa(&h, identidade::NOME_APP));
}

#[test]
fn controles_e_legenda_dentro_da_faixa() {
    for (w, hh) in sala::RESOLUCOES_DE_REFERENCIA {
        let mut h = em_aula(w, hh);
        no_instante(&mut h, T0 + 8.0);
        let (l, origem) = layout_na_tela(&h);
        let na_tela = |r: &Retangulo| na_tela(origem, r);
        let faixa = na_tela(&l.faixa_aula);
        for rotulo in [
            "Voltar etapa",
            "Pausar",
            "Avançar etapa",
            "Velocidade 1×",
            "Pular pergunta",
            "Ligar voz",
        ] {
            let r = retangulo(&h, rotulo);
            assert!(
                faixa.expand(0.5).contains_rect(r),
                "{w}x{hh}: {rotulo} {r:?} fora de {faixa:?}"
            );
            for n in 1..=24 {
                let c = retangulo(&h, &sala::IdCarteira(n).rotulo());
                let i = r.intersect(c);
                assert!(
                    i.width().max(0.0) * i.height().max(0.0) <= 0.5,
                    "{w}x{hh}: {rotulo} cobre a carteira {n}"
                );
            }
        }
        let legenda = retangulo(&h, PRIMEIRA_FALA);
        assert!(
            na_tela(&l.legenda).expand(0.5).contains_rect(legenda),
            "{w}x{hh}: legenda {legenda:?} fora de {:?}",
            na_tela(&l.legenda)
        );
        let estado = h.state().regencia().motor().unwrap().estado();
        assert!(
            na_tela(&l.estado_aula)
                .expand(0.5)
                .contains_rect(retangulo(&h, &estado)),
            "{w}x{hh}: estado fora do lugar"
        );
    }
}

#[test]
fn quadro_final_de_cada_aula_cabe_nas_regioes() {
    let aulas = aulas_do_curso();
    assert_eq!(
        aulas.len(),
        jsons_da_pasta(Path::new(catalogo::PASTA_AULAS))
            .unwrap()
            .len()
    );
    let apertadas = telas_apertadas();
    for aula in &aulas {
        let id = &aula.aula().id;
        // A aula vai ao fim uma vez só e a mesma tela é redimensionada. O layout não depende da aula, só o tamanho
        // dos textos: toda aula é conferida nas duas telas mais apertadas (a menor paisagem e a retrato); a aula em
        // uso, em todas as resoluções de referência.
        let resolucoes: Vec<(f32, f32)> = if *id == catalogo::aula_em_uso().aula().id {
            sala::RESOLUCOES_DE_REFERENCIA.to_vec()
        } else {
            apertadas.to_vec()
        };
        let mut h = em_aula_de(aula.clone(), apertadas[0].0, apertadas[0].1);
        for _ in 0..7 {
            foco(&mut h, Key::A);
        }
        assert_eq!(situacao_do_motor(&h), Situacao::Concluida, "{id}");
        for (w, hh) in resolucoes {
            h.set_size(vec2(w, hh));
            h.run();
            let lousa = retangulo(&h, ROTULO_LOUSA);
            for (r, regiao) in aula.aula().quadro.regioes.iter().enumerate() {
                assert!(
                    na_lousa(&h, &regiao.titulo),
                    "{id} {w}x{hh}: título {}",
                    regiao.titulo
                );
                for (e, entrada) in regiao.entradas.iter().enumerate() {
                    let no = retangulo(&h, &entrada.texto);
                    let alvo = fatia(&h, r, e);
                    assert!(
                        alvo.expand(0.5).contains_rect(no),
                        "{id} {w}x{hh}: {:?} {no:?} fora da fatia {alvo:?}",
                        entrada.texto
                    );
                    assert!(
                        lousa.contains_rect(no),
                        "{id} {w}x{hh}: {:?} fora da lousa",
                        entrada.texto
                    );
                }
            }
        }
    }
}

#[test]
fn voz_liga_e_pede_fala() {
    let mut h = em_aula(1280.0, 720.0);
    assert_eq!(h.state_mut().drenar_pedidos_voz(), []);
    clicar(&mut h, "Ligar voz");
    let _ = h.get_by_label("Desligar voz");
    assert!(sem_no(&h, "Ligar voz"));
    assert_eq!(h.state_mut().drenar_pedidos_voz(), []);
    // A próxima fala (a 1ª) gera `Falar`.
    no_instante(&mut h, T0 + 8.0);
    let pedidos = h.state_mut().drenar_pedidos_voz();
    assert!(
        matches!(
            pedidos.as_slice(),
            [PedidoVoz::Falar { trechos, taxa, voz: None, .. }]
                if trechos == &[PRIMEIRA_FALA.to_string()] && *taxa == 1.0
        ),
        "{pedidos:?}"
    );
    clicar(&mut h, "Pausar");
    assert_eq!(h.state_mut().drenar_pedidos_voz(), [PedidoVoz::Calar]);
    // Desligada, não pede mais nada além de calar.
    foco(&mut h, Key::F);
    assert_eq!(h.state_mut().drenar_pedidos_voz(), [PedidoVoz::Calar]);
    foco(&mut h, Key::P);
    foco(&mut h, Key::A);
    assert_eq!(h.state_mut().drenar_pedidos_voz(), []);
}

/// Com a voz ligada, a legenda fica na fala até o navegador avisar que ela terminou (sem a espera, aos 3,5 s a
/// aula já teria passado para a pergunta), e o fim da fala segue a aula no mesmo quadro.
#[test]
fn fim_da_fala_segue_a_aula_no_mesmo_quadro() {
    let mut h = em_aula(1280.0, 720.0);
    clicar(&mut h, "Ligar voz");
    no_instante(&mut h, T0 + 8.0);
    let Some(PedidoVoz::Falar { id, .. }) = h.state_mut().drenar_pedidos_voz().into_iter().next()
    else {
        panic!("a 1ª fala devia pedir `Falar`");
    };
    no_instante(&mut h, T0 + 15.0);
    let _ = h.get_by_label(PRIMEIRA_FALA);
    assert!(sem_no(&h, ENUNCIADO_R1));
    h.state_mut().fim_da_fala(id, T0 + 15.0);
    h.run();
    let faixa = retangulo(&h, ROTULO_FAIXA_AULA);
    assert!(faixa.contains_rect(retangulo(&h, ENUNCIADO_R1)));
    assert!(sem_no(&h, PRIMEIRA_FALA));
}

/// O aviso "sem voz pt-BR" aparece só com a voz ligada e cabe na faixa do aviso, em todas as telas.
#[test]
fn aviso_de_voz_cabe_na_faixa() {
    let voz_ingles = VozDisponivel {
        nome: "Google US English".into(),
        idioma: "en-US".into(),
        local: false,
    };
    for (w, hh) in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (720.0, 1280.0),
        (320.0, 360.0),
    ] {
        let mut h = em_aula(w, hh);
        h.state_mut()
            .informar_vozes(std::slice::from_ref(&voz_ingles));
        h.run();
        assert!(sem_no(&h, AVISO_SEM_VOZ_PT_BR), "{w}x{hh}: voz desligada");
        foco(&mut h, Key::F);
        let texto = retangulo(&h, AVISO_SEM_VOZ_PT_BR);
        let faixa = faixa_do_aviso(&h);
        assert!(
            faixa.expand(0.5).contains_rect(texto),
            "{w}x{hh}: {texto:?} fora de {faixa:?}"
        );
    }
}

#[test]
fn atalhos_batem_com_o_core() {
    for (tecla, comando) in ATALHOS {
        if tecla == Key::Equals {
            // Alternativa de `+`: a mesma tecla sem o Shift.
            assert_eq!(comando, Comando::MaisRapido);
            continue;
        }
        assert_eq!(
            comando.atalho(),
            Some(tecla.symbol_or_name()),
            "{comando:?}"
        );
    }
    for comando in Comando::TODOS {
        if comando.atalho().is_some() {
            assert!(
                ATALHOS.iter().any(|(_, c)| *c == comando),
                "{comando:?} tem atalho no core e nenhuma tecla"
            );
        }
    }
}

#[test]
fn tab_chega_aos_avatares_antes_dos_botoes() {
    let mut h = em_aula(1280.0, 720.0);
    // Um clique no canto vazio da área de espera tira o foco de Ana; o 1º Tab volta a ela, e não a um botão.
    let espera = retangulo(&h, sala::ROTULO_ESPERA);
    let canto = espera.min + vec2(2.0, 2.0);
    h.drag_at(canto);
    h.run();
    h.drop_at(canto);
    h.run();
    foco(&mut h, Key::Tab);
    assert!(h.get_by_label(&rotulo(&h, ANA)).is_focused());
    for b in ["Voltar etapa", "Pausar", "Avançar etapa", "Pular pergunta"] {
        assert!(!h.get_by_label(b).is_focused(), "{b}");
    }
}

#[test]
fn fontes_tem_glifo_de_todo_texto_das_aulas() {
    // Sem a reserva, a fonte padrão não tem "→": o teste só tem sentido se a instalação é que o resolve.
    let padrao = eframe::egui::Context::default();
    assert!(!padrao.fonts_mut(|f| f.has_glyph(&FontId::proportional(14.0), '→')));
    let h = cena(900.0, 600.0);
    // Todo o JSON das aulas de `aulas/` (títulos, falas, entradas do quadro, perguntas).
    let arquivos = jsons_da_pasta(Path::new(catalogo::PASTA_AULAS)).expect("pasta de aulas");
    assert!(!arquivos.is_empty());
    let textos = arquivos.iter().map(|arquivo| {
        (
            arquivo.file_stem().unwrap().to_string_lossy().into_owned(),
            std::fs::read_to_string(arquivo).expect("ler aula"),
        )
    });
    assert_eq!(
        glifos_ausentes(&h.ctx, textos, FontId::proportional(14.0)),
        Vec::<(String, char)>::new()
    );
    // Símbolos que a aula piloto usa.
    for c in "→×÷≠≤≥−√".chars() {
        assert!(
            h.ctx
                .fonts_mut(|f| f.has_glyph(&FontId::proportional(14.0), c)),
            "sem glifo para {c}"
        );
    }
}
