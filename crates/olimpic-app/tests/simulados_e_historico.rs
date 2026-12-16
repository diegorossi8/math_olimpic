//! Testes de tela da escolha com treinos, da capa do treino e do histórico de provas (egui_kittest, sem GPU), com
//! relógio fixo por `no_instante` e a data de `dia()`. Questões, notas e textos esperados vêm sempre do core
//! (`sortear`, `quantidades`, `linhas_da_capa_do_treino`, `historico::visao`); o conteúdo das questões é lido do banco
//! embutido, nunca digitado aqui.

use std::collections::BTreeSet;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use olimpic_app::EstadoCena;
use olimpic_app::persistencia;
use olimpic_core::avaliacao::rotulo_da_alternativa;
use olimpic_core::banco::{Estilo, Gabarito, Questao, TipoQuestao, rotulo_de_minutos};
use olimpic_core::caderno::{Origem, titulo_do_treino};
use olimpic_core::catalogo;
use olimpic_core::discursiva::AVISO_AUTOAVALIACAO;
use olimpic_core::discursiva::visao::{ROTULO_CONCLUIR, ROTULO_CONFIRMAR_CONCLUSAO};
use olimpic_core::historico::{self, VisaoHistorico};
use olimpic_core::prova::treino::{
    PedidoTreino, minutos_proporcionais, quantidades, questoes_disponiveis, semente_do_instante,
    sortear, topicos_disponiveis,
};
use olimpic_core::prova::visao::{
    ROTULO_COMECAR_TREINO, ROTULO_CONFIRMAR_ENTREGA, ROTULO_CONTINUAR, ROTULO_ENTREGAR,
    ROTULO_FOLHA_DE_PROVA, ROTULO_HISTORICO, ROTULO_PAUSAR, ROTULO_PROVAS, ROTULO_VOLTAR_LISTA,
    ROTULO_VOLTAR_SALA, TITULO_TREINOS, VisaoCapaDoTreino, VisaoEtapa, linhas_da_capa_do_treino,
};
use olimpic_core::prova::{Etapa, SalaDeProva, texto_do_tempo};

mod comum;
use comum::*;

const OBMEP: &str = "obmep-f1-1";

/// A sala de prova aberta na escolha, com o dia de `dia()` e o relógio em `T0`.
fn na_escolha(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    na_escolha_com(largura, altura, EstadoCena::default())
}

fn na_escolha_com(
    largura: f32,
    altura: f32,
    mut estado: EstadoCena,
) -> Harness<'static, EstadoCena> {
    estado.definir_hoje(dia());
    let mut h = cena_com(largura, altura, estado);
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_PROVAS);
    h
}

fn sala<'a>(h: &'a Harness<'_, EstadoCena>) -> &'a SalaDeProva {
    h.state()
        .sala_de_prova()
        .expect("a sala de prova está aberta")
}

/// A capa do treino que a tela está mostrando, como o core a descreve.
fn capa_do_treino(h: &Harness<'_, EstadoCena>) -> VisaoCapaDoTreino {
    match sala(h).visao(T0, &catalogo::mapa_curricular()).etapa {
        VisaoEtapa::CapaDoTreino(v) => v,
        outra => panic!("esperava a capa do treino, veio {outra:?}"),
    }
}

/// O histórico que a tela está mostrando, como o core o descreve (da prova mais recente à mais antiga).
fn visao_do_historico(h: &Harness<'_, EstadoCena>) -> VisaoHistorico {
    let nome = h.state().foco().nome(h.state().ocupacao().alunos());
    historico::visao(h.state().historico(), &catalogo::mapa_curricular(), &nome)
}

/// O texto do botão do treino do `estilo` na escolha.
fn botao_do_treino(estilo: Estilo) -> String {
    titulo_do_treino(estilo)
}

/// Na escolha, abre a capa do treino do `estilo` (o botão pode estar fora da vista).
fn abrir_capa_do_treino(h: &mut Harness<'_, EstadoCena>, estilo: Estilo) {
    clicar_rolando(h, &botao_do_treino(estilo));
    assert_eq!(sala(h).etapa(), Etapa::CapaDoTreino);
}

/// Começa o treino da capa em `t`.
fn comecar_treino(h: &mut Harness<'_, EstadoCena>, t: f64) {
    no_instante(h, t);
    clicar_rolando(h, ROTULO_COMECAR_TREINO);
    assert_eq!(sala(h).etapa(), Etapa::Folha);
}

fn entregar(h: &mut Harness<'_, EstadoCena>) {
    clicar(h, ROTULO_ENTREGAR);
    clicar(h, ROTULO_CONFIRMAR_ENTREGA);
}

fn concluir_a_correcao(h: &mut Harness<'_, EstadoCena>) {
    clicar_rolando(h, ROTULO_CONCLUIR);
    clicar(h, ROTULO_CONFIRMAR_CONCLUSAO);
}

#[test]
fn cada_simulado_mostra_o_tempo_oficial() {
    // Tela alta: a lista dos simulados, os treinos e o histórico cabem sem rolar.
    let h = na_escolha(900.0, 1400.0);
    let banco = SalaDeProva::nova(catalogo::banco());
    let mut duracoes = BTreeSet::new();
    let mut estilos = BTreeSet::new();
    for lista in banco.simulados() {
        let l = lista.lista();
        let estilo = l.simulado.expect("simulado");
        let rotulo = estilo.formato().duracao_rotulo();
        let item = item_da_lista(&l.id);
        assert!(
            item.ends_with(&format!("· {rotulo}")),
            "`{item}` diz a duração oficial {rotulo}"
        );
        let _ = h.get_by_label(&item);
        duracoes.insert(rotulo);
        estilos.insert(estilo.codigo());
    }
    assert_eq!(
        estilos.len(),
        Estilo::TODOS.len(),
        "os 5 estilos têm simulado"
    );
    let esperadas: Vec<String> = Estilo::TODOS
        .iter()
        .map(|e| e.formato().duracao_rotulo())
        .collect();
    assert_eq!(duracoes, esperadas.into_iter().collect::<BTreeSet<_>>());
}

#[test]
fn escolha_tem_um_treino_por_estilo_e_o_historico() {
    let h = na_escolha(900.0, 1400.0);
    let _ = h.get_by_label(TITULO_TREINOS);
    let estilos = sala(&h).treinos();
    assert_eq!(estilos, Estilo::TODOS, "o banco embutido tem os 5 estilos");
    for estilo in estilos {
        let _ = h.get_by_label(&botao_do_treino(estilo));
    }
    let _ = h.get_by_label(ROTULO_HISTORICO);
    let _ = h.get_by_label(ROTULO_VOLTAR_SALA);
    // Cada botão leva à capa do estilo dele e começa a prova do tipo certo (objetiva ou discursiva).
    for estilo in Estilo::TODOS {
        let mut h = na_escolha(900.0, 1400.0);
        abrir_capa_do_treino(&mut h, estilo);
        assert_eq!(capa_do_treino(&h).titulo, titulo_do_treino(estilo));
        comecar_treino(&mut h, T0);
        let discursiva = estilo.formato().tipo == TipoQuestao::Discursiva;
        assert_eq!(
            sala(&h).folha_discursiva().is_some(),
            discursiva,
            "{estilo:?}"
        );
        assert_eq!(sala(&h).prova().is_some(), !discursiva, "{estilo:?}");
    }
}

#[test]
fn treino_objetivo_do_comeco_ao_historico() {
    let banco = catalogo::banco();
    let mut h = na_escolha(900.0, 1000.0);
    abrir_capa_do_treino(&mut h, Estilo::ObmepF1);
    let v = capa_do_treino(&h);
    assert_eq!(v.titulo, titulo_do_treino(Estilo::ObmepF1));
    // Tamanhos e tempo proporcional vêm do core: 5 e 10 questões da OBMEP.
    let formato = Estilo::ObmepF1.formato();
    let disponiveis = questoes_disponiveis(&banco, Estilo::ObmepF1, None).len();
    let tamanhos = quantidades(formato, disponiveis);
    assert_eq!(tamanhos.len(), 2);
    for (opcao, n) in v.quantidades.iter().zip(&tamanhos) {
        let minutos = rotulo_de_minutos(minutos_proporcionais(formato, *n));
        assert!(
            opcao.texto.ends_with(&format!("· {minutos}")),
            "{}",
            opcao.texto
        );
        let _ = h.get_by_label(&opcao.rotulo_acessivel);
    }
    for linha in v.linhas.iter().chain([&v.escolhido]) {
        let _ = h.get_by_label(linha);
    }
    assert_eq!(
        v.linhas,
        linhas_da_capa_do_treino(Estilo::ObmepF1, tamanhos[0])
    );

    comecar_treino(&mut h, T0 + 10.0);
    let n = tamanhos[0];
    let cabecalho = format!("{} · Questão 1 de {n}", formato.rotulo);
    let _ = h.get_by_label(&cabecalho);
    let duracao = minutos_proporcionais(formato, n) as f64 * 60.0;
    let _ = h.get_by_label(&texto_do_tempo(duracao));

    // Erra a 1ª questão do sorteio, entrega.
    let pedido = PedidoTreino {
        estilo: Estilo::ObmepF1,
        topico: None,
        quantidade: n,
    };
    let semente = semente_do_instante(T0 + 10.0, dia());
    let sorteio = sortear(&banco, &pedido, semente).expect("sorteio");
    let ids: Vec<String> = sorteio.iter().map(|q| q.id.clone()).collect();
    let q1 = &sorteio[0];
    let Gabarito::Objetiva(m) = &q1.gabarito else {
        panic!("objetiva");
    };
    clicar(&mut h, &rotulo_da_alternativa(m, primeira_errada(q1)));
    entregar(&mut h);

    let provas = h.state().historico().provas();
    assert_eq!(provas.len(), 1);
    let r = &provas[0];
    assert_eq!(r.origem, Origem::Treino);
    assert_eq!(r.lista, None);
    assert_eq!(r.questoes, ids, "as questões do sorteio da semente");
    assert_eq!(r.titulo, titulo_do_treino(Estilo::ObmepF1));
    assert_eq!(r.data, dia());
    assert!(h.state_mut().tomar_historico_mudou());
    assert!(!h.state_mut().tomar_historico_mudou());
    // O caderno recebeu a errada, com a origem "treino" e o título do treino.
    let entradas = h.state().caderno().entradas();
    assert_eq!(entradas.len(), 1);
    assert_eq!(entradas[0].origem, Origem::Treino);
    assert_eq!(entradas[0].aula_titulo, titulo_do_treino(Estilo::ObmepF1));
    assert_eq!(entradas[0].pergunta_id, q1.id);
}

#[test]
fn treino_por_topico_so_traz_o_topico() {
    let banco = catalogo::banco();
    let mut h = na_escolha(900.0, 1000.0);
    abrir_capa_do_treino(&mut h, Estilo::ObmepF1);
    let v = capa_do_treino(&h);
    let topicos = topicos_disponiveis(&banco, Estilo::ObmepF1);
    assert_eq!(v.topicos.len(), topicos.len() + 1, "todos e um por tópico");
    let (id_do_topico, _) = &topicos[0];
    clicar_rolando(&mut h, &v.topicos[1].texto);
    let v = capa_do_treino(&h);
    assert!(v.topicos[1].escolhida && !v.topicos[0].escolhida);
    assert!(
        v.escolhido
            .contains(&v.topicos[1].texto[..v.topicos[1].texto.find(" (").unwrap()])
    );
    let _ = h.get_by_label(&v.escolhido);
    comecar_treino(&mut h, T0);
    let questoes: Vec<Questao> = {
        let p = sala(&h).prova().expect("treino objetivo");
        p.questoes().to_vec()
    };
    assert!(!questoes.is_empty());
    assert!(questoes.iter().all(|q| &q.topico == id_do_topico));
    entregar(&mut h);
    let r = &h.state().historico().provas()[0];
    assert_eq!(r.topico.as_deref(), Some(id_do_topico.as_str()));
}

#[test]
fn treino_discursivo_tem_tempo_proporcional() {
    let mut h = na_escolha(900.0, 1400.0);
    abrir_capa_do_treino(&mut h, Estilo::Obm);
    let v = capa_do_treino(&h);
    let formato = Estilo::Obm.formato();
    let n = v
        .quantidades
        .iter()
        .position(|o| o.escolhida)
        .map(|i| {
            let disponiveis = questoes_disponiveis(&catalogo::banco(), Estilo::Obm, None).len();
            quantidades(formato, disponiveis)[i]
        })
        .expect("um tamanho escolhido");
    assert_eq!(n, 2);
    assert_eq!(v.linhas, linhas_da_capa_do_treino(Estilo::Obm, n));
    comecar_treino(&mut h, T0);
    // 2 de 5 questões de 4h30: 1h48.
    let _ = h.get_by_label(&texto_do_tempo(6480.0));
    entregar(&mut h);
    concluir_a_correcao(&mut h);
    let r = &h.state().historico().provas()[0];
    assert_eq!(r.origem, Origem::Treino);
    assert_eq!(r.estilo, Estilo::Obm);
    assert!(r.pendentes > 0, "ninguém marcou os critérios");
    // No histórico, aberto, o aviso da autoavaliação.
    clicar(&mut h, ROTULO_VOLTAR_LISTA);
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    let item = visao_do_historico(&h).itens[0].clone();
    clicar(&mut h, &item.cabecalho);
    let _ = h.get_by_label(AVISO_AUTOAVALIACAO);
    for linha in &item.linhas {
        let _ = h.get_by_label(linha);
    }
}

/// Faz o simulado da OBMEP 1ª fase com uma pausa, entrega, e volta à escolha.
fn simulado_com_pausa(h: &mut Harness<'_, EstadoCena>) {
    abrir_simulado(h, &item_da_lista(OBMEP), T0);
    no_instante(h, T0 + 10.0);
    clicar(h, ROTULO_PAUSAR);
    no_instante(h, T0 + 20.0);
    clicar(h, ROTULO_CONTINUAR);
    no_instante(h, T0 + 30.0);
    entregar(h);
    clicar(h, ROTULO_VOLTAR_LISTA);
}

#[test]
fn simulado_vai_ao_historico_e_a_tela_mostra() {
    let mut h = na_escolha(900.0, 1000.0);
    simulado_com_pausa(&mut h);
    assert_eq!(h.state().historico().provas().len(), 1);
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    assert_eq!(sala(&h).etapa(), Etapa::Historico);
    let v = visao_do_historico(&h);
    assert_eq!(v.itens.len(), 1);
    let cabecalho = &v.itens[0].cabecalho;
    assert!(cabecalho.starts_with(&dia().to_string()), "{cabecalho}");
    clicar(&mut h, cabecalho);
    for linha in &v.itens[0].linhas {
        let _ = h.get_by_label(linha);
    }
    let _ = h.get_by_label("Feito com pausa (1)");
    // "Outros simulados" volta à escolha.
    clicar(&mut h, ROTULO_VOLTAR_LISTA);
    assert_eq!(sala(&h).etapa(), Etapa::Escolha);
}

#[test]
fn historico_vazio_diz_que_nao_ha_provas() {
    let mut h = na_escolha(900.0, 1000.0);
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    let v = visao_do_historico(&h);
    let vazio = v.vazio.expect("sem provas feitas");
    let _ = h.get_by_label(vazio);
    let _ = h.get_by_label(v.titulo);
    assert_eq!(vazio, historico::HISTORICO_VAZIO);
}

#[test]
fn historico_e_lido_de_volta() {
    let mut h = na_escolha(900.0, 1000.0);
    simulado_com_pausa(&mut h);
    let mut armazem = armazem();
    persistencia::salvar_historico(&mut armazem, h.state().historico());
    let carregado = persistencia::carregar(Some(&armazem));
    assert_eq!(&carregado.historico, h.state().historico());
    assert!(carregado.ilegiveis.is_empty());
    // Uma sessão nova, com o que foi lido: o mesmo item na tela do histórico.
    let estado = EstadoCena::com_guardados(carregado.caderno, carregado.historico);
    let mut h2 = na_escolha_com(900.0, 1000.0, estado);
    clicar_rolando(&mut h2, ROTULO_HISTORICO);
    let item = visao_do_historico(&h2).itens[0].cabecalho.clone();
    assert_eq!(item, visao_do_historico(&h).itens[0].cabecalho);
    let _ = h2.get_by_label(&item);
}

#[test]
fn sair_da_correcao_sem_concluir_nao_registra() {
    let mut h = na_escolha(900.0, 1000.0);
    abrir_simulado(&mut h, &item_da_lista("obmep-f2-1"), T0);
    entregar(&mut h);
    assert_eq!(sala(&h).etapa(), Etapa::Correcao);
    clicar(&mut h, ROTULO_VOLTAR_SALA);
    clicar(
        &mut h,
        olimpic_core::discursiva::visao::ROTULO_CONFIRMAR_SAIDA_CORRECAO,
    );
    assert!(h.state().sala_de_prova().is_none());
    assert!(h.state().historico().provas().is_empty());
    assert!(!h.state_mut().tomar_historico_mudou());
}

#[test]
fn tela_minima_da_capa_do_treino_e_do_historico() {
    let (largura, altura) = (320.0, 360.0);
    let mut h = na_escolha(largura, altura);
    simulado_com_pausa(&mut h);
    let dentro = |h: &Harness<'_, EstadoCena>, rotulos: Vec<String>| {
        let folha = retangulo(h, ROTULO_FOLHA_DE_PROVA);
        for rotulo in &rotulos {
            let r = retangulo(h, rotulo);
            assert!(
                r.min.x >= folha.min.x && r.max.x <= folha.max.x,
                "{rotulo}: {r:?} sai da folha {folha:?}"
            );
        }
    };
    // O histórico: as saídas ficam fixas no alto, dentro da folha; os itens, na horizontal.
    clicar_rolando(&mut h, ROTULO_HISTORICO);
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    for rotulo in [ROTULO_VOLTAR_SALA, ROTULO_VOLTAR_LISTA] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
    let cabecalhos: Vec<String> = visao_do_historico(&h)
        .itens
        .iter()
        .map(|i| i.cabecalho.clone())
        .collect();
    dentro(&h, cabecalhos);
    // A capa do treino: opções, "Começar o treino" e as saídas.
    clicar(&mut h, ROTULO_VOLTAR_LISTA);
    abrir_capa_do_treino(&mut h, Estilo::Canguru);
    let v = capa_do_treino(&h);
    let rotulos: Vec<String> = v
        .topicos
        .iter()
        .chain(&v.quantidades)
        .map(|o| o.rotulo_acessivel.clone())
        .collect();
    dentro(&h, rotulos);
    // Fixos no alto, fora da rolagem e sem rolar: as saídas, o que ficou escolhido e "Começar o treino" cabem inteiros
    // na folha (na vertical também).
    let folha = retangulo(&h, ROTULO_FOLHA_DE_PROVA);
    for rotulo in [
        ROTULO_VOLTAR_SALA,
        ROTULO_VOLTAR_LISTA,
        ROTULO_COMECAR_TREINO,
        v.escolhido.as_str(),
    ] {
        let r = retangulo(&h, rotulo);
        assert!(
            folha.contains_rect(r),
            "{rotulo}: {r:?} fora da folha {folha:?}"
        );
    }
}
