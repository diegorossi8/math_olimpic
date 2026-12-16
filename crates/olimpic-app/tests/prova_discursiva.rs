//! Testes de tela da prova discursiva na sala de prova (egui_kittest, sem GPU), com relógio fixo por `no_instante`.
//! Os textos e as regras vêm do core; o conteúdo das questões (respostas, critérios, pontos) é lido do banco embutido,
//! nunca digitado aqui. O que depende da OBM pula com mensagem enquanto ela não estiver no banco embutido.

use eframe::egui::{Key, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_core::aula::Resposta;
use olimpic_core::avaliacao::{ErroEntrada, RespostaDada, resposta_certa_de};
use olimpic_core::banco::{Criterio, Estilo, Item, ListaValida, Questao, TipoCriterio};
use olimpic_core::catalogo;
use olimpic_core::discursiva::resultado::{AVISO_AUTOAVALIACAO, texto_dos_pendentes};
use olimpic_core::discursiva::visao::{
    ROTULO_CONCLUIR, ROTULO_CONFIRMAR_CONCLUSAO, ROTULO_CONFIRMAR_SAIDA_CORRECAO,
    ROTULO_VER_SOLUCAO, ROTULO_VOLTAR_A_CORRECAO, SO_NO_PAPEL, TEXTO_CONFIRMAR_SAIDA_CORRECAO,
};
use olimpic_core::discursiva::{FolhaDiscursiva, Marca};
use olimpic_core::prova::nota::texto_da_nota;
use olimpic_core::prova::texto_do_tempo;
use olimpic_core::prova::visao::{
    AVISO_TEMPO_ESGOTADO, PROVA_PAUSADA, ROTULO_CONFIRMAR_ENTREGA, ROTULO_CONTINUAR,
    ROTULO_ENTREGAR, ROTULO_FOLHA_DE_PROVA, ROTULO_PAUSAR, ROTULO_VOLTAR_A_PROVA,
    ROTULO_VOLTAR_SALA, linhas_da_capa,
};
use olimpic_core::sala::ROTULO_LOUSA;

mod comum;
use comum::*;

const OBMEP_F2: &str = "obmep-f2-1";
const OBM: &str = "obm-1";
/// A duração da OBMEP 2ª fase, em segundos (3h).
const DURACAO: f64 = 10800.0;

fn lista_f2() -> ListaValida {
    lista_embutida(OBMEP_F2).expect("o banco embutido tem o 1º simulado da OBMEP 2ª fase")
}

fn itens(q: &Questao) -> &[Item] {
    q.discursiva().expect("questão discursiva").itens.as_slice()
}

/// O texto que o aluno digita para acertar o item (o valor da resposta, sem a unidade); `None` se não tem campo.
fn certa_do_item(item: &Item) -> Option<String> {
    match &item.resposta {
        Some(Resposta::Numerica(n)) => Some(n.valor.to_string()),
        _ => None,
    }
}

fn pontos_do(item: &Item, tipo: TipoCriterio) -> u32 {
    item.criterios
        .iter()
        .filter(|c| c.tipo == tipo)
        .map(|c| c.pontos)
        .sum()
}

/// Os critérios de justificativa da questão, como a correção os numera: (item, número dentro do item, critério).
fn justificativas(q: &Questao) -> Vec<(&Item, usize, &Criterio)> {
    itens(q)
        .iter()
        .flat_map(|item| {
            item.criterios
                .iter()
                .filter(|c| c.tipo == TipoCriterio::Justificativa)
                .enumerate()
                .map(move |(n, c)| (item, n + 1, c))
        })
        .collect()
}

fn folha_da<'a>(h: &'a Harness<'_, EstadoCena>) -> &'a FolhaDiscursiva {
    h.state()
        .sala_de_prova()
        .expect("a sala de prova está aberta")
        .folha_discursiva()
        .expect("a prova discursiva começou")
}

/// O rótulo do título da correção.
fn titulo_da_correcao() -> String {
    format!("Correção — {}", Estilo::ObmepF2.formato().rotulo)
}

/// Entrega a prova (sem respostas) pela confirmação e chega à correção, na questão 1.
fn na_correcao(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let mut h = na_folha(OBMEP_F2, largura, altura);
    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    let _ = h.get_by_label(&titulo_da_correcao());
    h
}

/// Entre o rótulo da prova (`rotulo`) e a OBM do banco embutido: a OBM pode ainda não ter chegado a este branch.
fn obm() -> Option<ListaValida> {
    let lista = lista_embutida(OBM);
    if lista.is_none() {
        eprintln!("pulou a parte da OBM: `{OBM}` ainda não está no banco embutido deste branch");
    }
    lista
}

#[test]
fn lista_e_capa_das_discursivas() {
    let mut h = na_sala_de_prova(900.0, 800.0);
    let item = item_da_lista(OBMEP_F2);
    assert!(item.contains("6 questões") && item.contains("3h"), "{item}");
    assert!(h.query_by_label(&item).is_some(), "falta o item `{item}`");
    clicar(&mut h, &item);
    for linha in linhas_da_capa(Estilo::ObmepF2.formato()) {
        assert!(
            h.query_by_label(&linha).is_some(),
            "falta a linha `{linha}`"
        );
    }
    // A capa avisa como a correção funciona (texto do core).
    assert!(existe_com(&h, "corrige a sua solução"));

    if obm().is_some() {
        let mut h = na_sala_de_prova(900.0, 800.0);
        let item = item_da_lista(OBM);
        assert!(item.contains("4h30"), "{item}");
        clicar(&mut h, &item);
        for linha in linhas_da_capa(Estilo::Obm.formato()) {
            assert!(
                h.query_by_label(&linha).is_some(),
                "falta a linha `{linha}`"
            );
        }
        assert!(h.query_by_label("Duração: 4h30").is_some());
    }
}

#[test]
fn folha_tem_um_campo_por_resposta_final() {
    let lista = lista_f2();
    let questoes = &lista.lista().questoes;
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    no_instante(&mut h, T0 + 61.0);
    assert!(
        h.query_by_label(&texto_do_tempo(DURACAO - 61.0)).is_some(),
        "falta o relógio"
    );
    let com_campo = |q: &Questao| {
        itens(q)
            .iter()
            .filter(|i| certa_do_item(i).is_some())
            .count()
    };
    assert_eq!(campos(&h).len(), com_campo(&questoes[0]));
    for item in itens(&questoes[0])
        .iter()
        .filter(|i| certa_do_item(i).is_some())
    {
        assert!(
            existe_com(&h, &format!("Resposta final do item {}", item.id)),
            "falta o rótulo do campo do item {}",
            item.id
        );
    }
    // A 1ª questão com item sem resposta final mostra a linha própria no lugar do campo.
    let (n, q) = questoes
        .iter()
        .enumerate()
        .find(|(_, q)| itens(q).iter().any(|i| i.resposta.is_none()))
        .expect("o banco tem item sem resposta final");
    assert!(sem_no(&h, SO_NO_PAPEL), "a questão 1 só tem campos");
    clicar(
        &mut h,
        &format!("Questão {}: respostas finais 0 de {}", n + 1, com_campo(q)),
    );
    assert!(h.query_by_label(SO_NO_PAPEL).is_some());
    assert_eq!(campos(&h).len(), com_campo(q));
}

#[test]
fn digitar_guarda_e_texto_invalido_avisa() {
    let lista = lista_f2();
    let q1 = &lista.lista().questoes[0];
    let certa_a = certa_do_item(&itens(q1)[0]).expect("o item a tem resposta final");
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);

    digitar(&mut h, 0, &certa_a);
    let dada = folha_da(&h).prova().resposta(0, "a").cloned();
    match dada {
        Some(RespostaDada::Numero { valor, .. }) => assert_eq!(valor.to_string(), certa_a),
        outra => panic!("a resposta do item a devia estar guardada: {outra:?}"),
    }

    // Texto que não é número: com o foco no campo não há mensagem; ao tirar o foco, ela aparece.
    let mensagem = ErroEntrada::NaoENumero.mensagem("abc");
    digitar(&mut h, 1, "abc");
    assert_eq!(folha_da(&h).texto(0, 1), "abc");
    assert!(
        sem_no(&h, &mensagem),
        "a mensagem espera o campo largar o foco"
    );
    foco(&mut h, Key::Tab);
    assert!(h.query_by_label(&mensagem).is_some(), "falta `{mensagem}`");
    assert!(folha_da(&h).prova().resposta(0, "b").is_none());

    // Corrigido o texto, a mensagem some e a resposta fica guardada.
    campos(&h)[1].focus();
    h.run();
    for _ in 0..3 {
        foco(&mut h, Key::Backspace);
    }
    digitar(&mut h, 1, &certa_do_item(&itens(q1)[1]).unwrap());
    foco(&mut h, Key::Tab);
    assert!(sem_no(&h, &mensagem));
    assert!(folha_da(&h).prova().resposta(0, "b").is_some());
}

#[test]
fn pausa_esconde_os_campos_e_congela_o_relogio() {
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    no_instante(&mut h, T0 + 10.0);
    assert!(!campos(&h).is_empty());
    clicar(&mut h, ROTULO_PAUSAR);
    assert!(h.query_by_label(PROVA_PAUSADA).is_some());
    assert!(campos(&h).is_empty(), "pausada, a folha não mostra campos");
    let aos_10 = texto_do_tempo(DURACAO - 10.0);
    no_instante(&mut h, T0 + 610.0);
    assert!(
        h.query_by_label(&aos_10).is_some(),
        "o relógio mudou na pausa"
    );

    clicar(&mut h, ROTULO_CONTINUAR);
    assert!(sem_no(&h, PROVA_PAUSADA));
    assert!(!campos(&h).is_empty());
    no_instante(&mut h, T0 + 670.0);
    assert!(
        h.query_by_label(&texto_do_tempo(DURACAO - 70.0)).is_some(),
        "depois de continuar o relógio volta a correr"
    );
}

#[test]
fn teclado_navega_sem_roubar_o_campo() {
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    campos(&h)[0].focus();
    h.run();
    assert!(campos(&h)[0].is_focused());
    foco(&mut h, Key::ArrowRight);
    assert_eq!(
        h.state().sala_de_prova().unwrap().atual(),
        0,
        "→ com o campo em foco"
    );
    digitar(&mut h, 0, "3");
    assert_eq!(folha_da(&h).texto(0, 0), "3", "o 3 vira texto do campo");
    assert!(folha_da(&h).prova().resposta(0, "a").is_some());
    // Esc solta o foco; sem foco as setas navegam.
    foco(&mut h, Key::Escape);
    assert!(!campos(&h)[0].is_focused());
    foco(&mut h, Key::ArrowRight);
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 1);
    foco(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().sala_de_prova().unwrap().atual(), 0);
    // As teclas 1 a 5 não fazem nada na discursiva.
    foco(&mut h, Key::Num2);
    assert_eq!(folha_da(&h).texto(0, 0), "3");
}

#[test]
fn entregar_pede_confirmacao_e_abre_a_correcao() {
    let lista = lista_f2();
    let questoes = &lista.lista().questoes;
    let q1 = &questoes[0];
    let item_a = &itens(q1)[0];
    let pedidas: usize = questoes
        .iter()
        .map(|q| {
            itens(q)
                .iter()
                .filter(|i| certa_do_item(i).is_some())
                .count()
        })
        .sum();
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    digitar(&mut h, 0, &certa_do_item(item_a).unwrap());

    clicar(&mut h, ROTULO_ENTREGAR);
    let sala = h.state().sala_de_prova().unwrap();
    let confirmacao = sala
        .visao(T0, &catalogo::mapa_curricular())
        .confirmacao
        .expect("a confirmação está aberta");
    assert!(
        confirmacao.texto.contains(&format!(
            "{} de {pedidas} respostas finais em branco",
            pedidas - 1
        )),
        "{}",
        confirmacao.texto
    );
    assert!(h.query_by_label(&confirmacao.texto).is_some());
    assert!(h.get_by_label(ROTULO_VOLTAR_A_PROVA).is_focused());
    clicar(&mut h, ROTULO_VOLTAR_A_PROVA);
    assert!(h.query_by_label(&confirmacao.texto).is_none());
    assert!(folha_da(&h).encerramento().is_none(), "voltar não entrega");

    clicar(&mut h, ROTULO_ENTREGAR);
    clicar(&mut h, ROTULO_CONFIRMAR_ENTREGA);
    let _ = h.get_by_label(&titulo_da_correcao());
    assert!(
        sem_no(&h, ROTULO_ENTREGAR),
        "na correção não há mais entrega"
    );
    assert!(campos(&h).is_empty());
    // A conferência do item a: cumprido, com os pontos do critério `resposta` lidos do JSON.
    let certa = resposta_certa_de(item_a.resposta.as_ref().unwrap());
    let pontos = pontos_do(item_a, TipoCriterio::Resposta);
    let linha = format!("a) Sua resposta: {certa} · Resposta certa: {certa} · cumprido: +{pontos}");
    assert!(h.query_by_label(&linha).is_some(), "falta `{linha}`");
}

#[test]
fn criterios_so_depois_da_solucao_e_marcar_de_novo_desfaz() {
    let lista = lista_f2();
    let q1 = &lista.lista().questoes[0];
    let (item, numero, criterio) = justificativas(q1).into_iter().next().expect("há critério");
    let cumpri = format!("Cumpri o critério {numero} do item {}", item.id);
    let linha = |situacao: &str| {
        format!(
            "{}) {} · {} pontos: {situacao}",
            item.id, criterio.descricao, criterio.pontos
        )
    };
    let mut h = na_correcao(900.0, 800.0);
    assert!(sem_no(&h, &cumpri), "os critérios esperam a solução");
    assert!(sem_no(&h, &linha("sem autoavaliação")));
    clicar(&mut h, ROTULO_VER_SOLUCAO);
    assert!(sem_no(&h, ROTULO_VER_SOLUCAO));
    assert!(
        h.query_by_label(&format!("1. {}", q1.solucao[0])).is_some(),
        "falta o 1º passo da solução"
    );
    assert!(h.query_by_label(&linha("sem autoavaliação")).is_some());

    clicar_rolando(&mut h, &cumpri);
    assert!(h.query_by_label(&linha("cumprido")).is_some());
    assert_eq!(
        folha_da(&h).prova().marca(0, &criterio.id),
        Some(Marca::Cumprido)
    );
    clicar_rolando(&mut h, &cumpri);
    assert!(
        h.query_by_label(&linha("sem autoavaliação")).is_some(),
        "de novo desfaz"
    );
    assert_eq!(folha_da(&h).prova().marca(0, &criterio.id), None);

    let nao_cumpri = format!("Não cumpri o critério {numero} do item {}", item.id);
    clicar_rolando(&mut h, &nao_cumpri);
    assert!(h.query_by_label(&linha("não cumprido")).is_some());
    clicar_rolando(&mut h, &cumpri);
    assert_eq!(
        folha_da(&h).prova().marca(0, &criterio.id),
        Some(Marca::Cumprido),
        "trocar a marca vale"
    );
}

#[test]
fn concluir_mostra_a_nota_do_core() {
    let lista = lista_f2();
    let questoes = &lista.lista().questoes;
    let q1 = &questoes[0];
    let mut h = na_correcao(900.0, 800.0);
    clicar(&mut h, ROTULO_VER_SOLUCAO);
    for (item, numero, _) in justificativas(q1) {
        clicar_rolando(
            &mut h,
            &format!("Cumpri o critério {numero} do item {}", item.id),
        );
    }
    // A confirmação traz o aviso dos pendentes (os critérios das outras cinco questões).
    let pendentes = folha_da(&h).prova().pendentes();
    let das_outras: usize = questoes[1..].iter().map(|q| justificativas(q).len()).sum();
    assert_eq!(pendentes, das_outras);
    clicar(&mut h, ROTULO_CONCLUIR);
    let aviso = texto_dos_pendentes(pendentes).expect("há pendentes");
    assert!(existe_com(&h, &aviso), "falta `{aviso}` na confirmação");
    clicar(&mut h, ROTULO_CONFIRMAR_CONCLUSAO);

    // A nota é a do core e é a soma, lida do JSON, dos critérios cumpridos (só os de justificativa da questão 1).
    let esperado: u32 = justificativas(q1).iter().map(|(_, _, c)| c.pontos).sum();
    let resultado = folha_da(&h).prova().resultado().expect("concluída");
    assert_eq!(texto_da_nota(&resultado.nota), esperado.to_string());
    let nota = format!("Nota: {esperado} de 120");
    assert!(h.query_by_label(&nota).is_some(), "falta `{nota}`");
    assert!(h.query_by_label(AVISO_AUTOAVALIACAO).is_some());
    assert!(existe_com(&h, &aviso));

    // O item 1 aberto mostra a linha de um critério e a solução.
    assert!(sem_no(&h, "Solução:"));
    h.get_by_label_contains("Questão 1 · ").click();
    h.run();
    let (item, _, criterio) = justificativas(q1).into_iter().next().unwrap();
    let linha = format!(
        "{}) {} · cumprido, +{}",
        item.id, criterio.descricao, criterio.pontos
    );
    assert!(h.query_by_label(&linha).is_some(), "falta `{linha}`");
    assert!(h.query_by_label("Solução:").is_some());
}

#[test]
fn tempo_esgotado_vai_a_correcao() {
    let mut h = na_folha(OBMEP_F2, 900.0, 800.0);
    clicar(&mut h, ROTULO_ENTREGAR);
    assert!(h.query_by_label(ROTULO_CONFIRMAR_ENTREGA).is_some());
    no_instante(&mut h, T0 + DURACAO);
    let _ = h.get_by_label(&titulo_da_correcao());
    assert!(sem_no(&h, ROTULO_CONFIRMAR_ENTREGA), "a confirmação caiu");
    clicar(&mut h, ROTULO_CONCLUIR);
    clicar(&mut h, ROTULO_CONFIRMAR_CONCLUSAO);
    assert!(h.query_by_label(AVISO_TEMPO_ESGOTADO).is_some());
}

#[test]
fn sair_da_correcao_pede_confirmacao() {
    let mut h = na_correcao(900.0, 800.0);
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    assert!(h.query_by_label(TEXTO_CONFIRMAR_SAIDA_CORRECAO).is_some());
    assert!(
        h.state().sala_de_prova().is_some(),
        "ainda na sala de prova"
    );
    clicar(&mut h, ROTULO_VOLTAR_A_CORRECAO);
    assert!(sem_no(&h, TEXTO_CONFIRMAR_SAIDA_CORRECAO));
    assert!(h.state().sala_de_prova().is_some());

    clicar(&mut h, ROTULO_VOLTAR_SALA);
    clicar(&mut h, ROTULO_CONFIRMAR_SAIDA_CORRECAO);
    assert!(h.state().sala_de_prova().is_none());
    assert!(h.query_by_label(ROTULO_LOUSA).is_some());
}

/// Todo botão da tela cabe na folha na horizontal.
fn botoes_dentro_da_folha(h: &Harness<'_, EstadoCena>) {
    let folha = retangulo(h, ROTULO_FOLHA_DE_PROVA);
    let botoes: Vec<_> = h.query_all_by_role(Role::Button).collect();
    assert!(!botoes.is_empty());
    for b in botoes {
        let r = b.rect();
        assert!(
            r.min.x >= folha.min.x && r.max.x <= folha.max.x,
            "botão {:?}: {r:?} sai da folha {folha:?}",
            b.accesskit_node().label()
        );
    }
}

#[test]
fn tela_minima_da_folha_e_da_correcao() {
    let (largura, altura) = (320.0, 360.0);
    let h = na_folha(OBMEP_F2, largura, altura);
    let janela = Rect::from_min_size(Default::default(), vec2(largura, altura));
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    assert!(janela.contains_rect(folha));
    // Fixos no alto: o cabeçalho cabe inteiro na folha.
    for rotulo in [ROTULO_PAUSAR, ROTULO_ENTREGAR, ROTULO_VOLTAR_SALA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
    // O que rola na vertical fica dentro da folha na horizontal: campos, grade e botões.
    let campos_da_tela = campos(&h);
    assert!(!campos_da_tela.is_empty());
    for c in campos_da_tela {
        let r = c.rect();
        assert!(
            r.min.x >= folha.min.x && r.max.x <= folha.max.x,
            "campo {r:?} sai da folha {folha:?}"
        );
    }
    botoes_dentro_da_folha(&h);

    // A correção, com a solução aberta: critérios, "Cumpri" e "Não cumpri" também cabem, e as saídas ficam no alto.
    let mut h = na_correcao(largura, altura);
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    for rotulo in [ROTULO_CONCLUIR, ROTULO_VOLTAR_SALA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
    clicar_rolando(&mut h, ROTULO_VER_SOLUCAO);
    assert!(existe_com(&h, "Cumpri o critério 1 do item a"));
    assert!(existe_com(&h, "Não cumpri o critério 1 do item a"));
    botoes_dentro_da_folha(&h);
    for rotulo in [ROTULO_CONCLUIR, ROTULO_VOLTAR_SALA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
}
