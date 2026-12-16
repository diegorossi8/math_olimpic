//! Auxiliares dos testes de tela (compartilhados por `cena_sala.rs`, `sentar_alunos.rs` e `contagem_inicio.rs`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, FontId, Key, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use olimpic_app::EstadoCena;
use olimpic_app::persistencia::ArmazemEmMemoria;
use olimpic_core::alunos::{ID_ANA, ID_BRUNO, ID_CLARA, IdAluno};
use olimpic_core::aula::{AulaValida, aulas_da_pasta, carregar};
use olimpic_core::avaliacao::rotulo_da_alternativa;
use olimpic_core::banco::{Gabarito, ListaValida, Questao};
use olimpic_core::cadastro::{Cadastro, ROTULO_INCLUIR};
use olimpic_core::caderno::CadernoErros;
use olimpic_core::catalogo::{self, PASTA_AULAS};
use olimpic_core::data::Data;
use olimpic_core::motor::Situacao as SituacaoMotor;
use olimpic_core::ocupacao::{Ocupacao, Situacao};
use olimpic_core::prova::SalaDeProva;
use olimpic_core::prova::visao::{
    ROTULO_COMECAR, ROTULO_CONFIRMAR_ENTREGA, ROTULO_ENTREGAR, ROTULO_PROVAS, VisaoEtapa,
};
use olimpic_core::sala::{self, IdCarteira, LayoutSala, Retangulo};
use olimpic_core::trilha::tela::ROTULO_ESTUDO;
use olimpic_core::trilha::{AulaConcluida, ProgressoDaTrilha};

/// O instante em que as telas de aula começam (a sessão e a aula andam a partir dele).
pub const T0: f64 = 100.0;

pub const ANA: IdAluno = ID_ANA;
pub const BRUNO: IdAluno = ID_BRUNO;
pub const CLARA: IdAluno = ID_CLARA;

pub fn c(n: u8) -> IdCarteira {
    IdCarteira(n)
}

pub fn cena(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    cena_com(largura, altura, EstadoCena::default())
}

pub fn cena_com(largura: f32, altura: f32, estado: EstadoCena) -> Harness<'static, EstadoCena> {
    // O mesmo tema do app, instalado antes do 1º quadro: as fontes (sem a reserva, a egui recusa desenhar "→" e afins),
    // a família em negrito e o estilo claro.
    let mut h = Harness::builder()
        .with_size(egui::vec2(largura, altura))
        .with_context_setup(olimpic_app::instalar_tema)
        .build_ui_state(olimpic_app::cena_sala, estado);
    h.run();
    h
}

pub fn retangulo(h: &Harness<'_, EstadoCena>, rotulo: &str) -> Rect {
    h.get_by_label(rotulo).rect()
}

/// Rótulo atual do aluno (muda quando ele senta ou levanta).
pub fn rotulo(h: &Harness<'_, EstadoCena>, aluno: IdAluno) -> String {
    h.state().ocupacao().rotulo_aluno(aluno)
}

pub fn aluno_rect(h: &Harness<'_, EstadoCena>, aluno: IdAluno) -> Rect {
    retangulo(h, &rotulo(h, aluno))
}

pub fn situacao(h: &Harness<'_, EstadoCena>, aluno: IdAluno) -> Option<Situacao> {
    h.state().ocupacao().situacao(aluno)
}

pub fn sentados(entradas: &[(IdAluno, u8)]) -> EstadoCena {
    let mut o = Ocupacao::default();
    for (aluno, carteira) in entradas {
        o.sentar(*aluno, c(*carteira)).expect("carteira livre");
    }
    EstadoCena::com_ocupacao(o)
}

/// Arrasta com um movimento intermediário (para passar do limiar de arraste) e solta em `para`.
/// Chama `antes_de_soltar` com o ponteiro já sobre `para`.
pub fn arrastar(
    h: &mut Harness<'_, EstadoCena>,
    de: Pos2,
    para: Pos2,
    antes_de_soltar: impl FnOnce(&Harness<'_, EstadoCena>),
) {
    h.drag_at(de);
    h.run();
    h.hover_at(de + vec2(12.0, 12.0));
    h.run();
    h.hover_at(para);
    h.run();
    antes_de_soltar(h);
    h.drop_at(para);
    h.run();
}

pub fn foco(h: &mut Harness<'_, EstadoCena>, key: Key) {
    h.key_press(key);
    h.run();
}

/// Fixa o relógio da UI em `t` segundos e roda. O `RawInput::take` do egui preserva `time`, então o relógio fica
/// congelado em `t` até a próxima chamada (os passos do `Harness` não somam o `step_dt`).
pub fn no_instante(h: &mut Harness<'_, EstadoCena>, t: f64) {
    h.input_mut().time = Some(t);
    h.run();
}

/// Atraso até o próximo repaint que o egui pediu no último quadro.
pub fn atraso_de_repaint(h: &Harness<'_, EstadoCena>) -> Duration {
    h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

/// Tab, Enter, Enter: o aluno em foco senta na primeira carteira livre, sem ponteiro sobre os avatares.
pub fn sentar_pelo_teclado(h: &mut Harness<'_, EstadoCena>) {
    foco(h, Key::Tab);
    foco(h, Key::Enter);
    foco(h, Key::Enter);
}

/// O nó de `texto` está inteiro dentro da lousa.
pub fn na_lousa(h: &Harness<'_, EstadoCena>, texto: &str) -> bool {
    let lousa = retangulo(h, sala::ROTULO_LOUSA);
    lousa.contains_rect(retangulo(h, texto))
}

/// Faixa do aviso na tela.
pub fn faixa_do_aviso(h: &Harness<'_, EstadoCena>) -> Rect {
    let (l, origem) = layout_na_tela(h);
    na_tela(origem, &l.aviso)
}

/// Não há nó com este rótulo.
pub fn sem_no(h: &Harness<'_, EstadoCena>, texto: &str) -> bool {
    // Um texto pode ter mais de um nó (o cartão e o seu título, a barra de progresso e o seu rótulo): "não há nenhum".
    h.query_all_by_label(texto).next().is_none()
}

/// O layout do core para a sala que o `Harness` desenhou e o canto dela na tela (o painel central tem margem; o
/// layout usa coordenadas relativas ao canto da sala). A origem sai do nó `ROTULO_SALA`, e a posição da lousa
/// confere o resultado.
pub fn layout_na_tela(h: &Harness<'_, EstadoCena>) -> (LayoutSala, Pos2) {
    let area = retangulo(h, sala::ROTULO_SALA);
    let l = sala::layout_sala(area.width(), area.height());
    assert!((retangulo(h, sala::ROTULO_LOUSA).min.x - (area.min.x + l.lousa.x)).abs() < 0.5);
    (l, area.min)
}

/// Um retângulo do core em coordenadas da tela, a partir do canto da sala (`origem`, de [`layout_na_tela`]).
pub fn na_tela(origem: Pos2, r: &Retangulo) -> Rect {
    Rect::from_min_size(origem + vec2(r.x, r.y), vec2(r.largura, r.altura))
}

/// Clica no nó com este rótulo e deixa a tela assentar.
pub fn clicar(h: &mut Harness<'_, EstadoCena>, rotulo: &str) {
    h.get_by_label(rotulo).click();
    h.run();
}

/// Como [`clicar`], para o nó que pode estar fora da vista (numa área que rola): leva o nó à vista antes de clicar.
pub fn clicar_rolando(h: &mut Harness<'_, EstadoCena>, rotulo: &str) {
    h.get_by_label(rotulo).scroll_to_me();
    h.run();
    clicar(h, rotulo);
}

/// Rola a área sob o ponteiro com a roda do mouse (`passo` px por vez; negativo = para baixo) até o nó com o rótulo
/// existir na árvore (o que está fora da vista não existe nela). Devolve se achou.
pub fn rolar_ate_existir(h: &mut Harness<'_, EstadoCena>, rotulo: &str, passo: f32) -> bool {
    for _ in 0..200 {
        if h.query_by_label(rotulo).is_some() {
            return true;
        }
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, passo),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(3);
    }
    h.query_by_label(rotulo).is_some()
}

/// A fixture mínima (a aula dos testes de mecânica): um carregador só para os testes do app.
pub fn aula_minima() -> Arc<AulaValida> {
    let caminho = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../olimpic-core/tests/fixtures/aulas/minima.json");
    let texto = std::fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()));
    Arc::new(carregar(&texto).expect("a fixture mínima é válida"))
}

/// Ana senta, e a aula do `estado` começa: ela sentou em T0; a aula começa em T0 + 5 (o motor começa nesse quadro) e a
/// 1ª fala em T0 + 8.
fn sentar_e_comecar(largura: f32, altura: f32, estado: EstadoCena) -> Harness<'static, EstadoCena> {
    let mut h = cena_com(largura, altura, estado);
    no_instante(&mut h, T0);
    sentar_pelo_teclado(&mut h);
    no_instante(&mut h, T0 + 5.0);
    h
}

/// Todas as aulas de `aulas/` (as do curso, já validadas), na ordem de nome do arquivo.
pub fn aulas_do_curso() -> Vec<Arc<AulaValida>> {
    aulas_da_pasta(Path::new(PASTA_AULAS))
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|(_, aula)| Arc::new(aula))
        .collect()
}

/// A sala com a aula dada, sem caderno de erros: Ana senta em T0; a aula começa em T0 + 5 e a 1ª fala em T0 + 8.
pub fn em_aula_de(
    aula: Arc<AulaValida>,
    largura: f32,
    altura: f32,
) -> Harness<'static, EstadoCena> {
    sentar_e_comecar(
        largura,
        altura,
        EstadoCena::com_aula(aula, CadernoErros::default()),
    )
}

/// Aula de mecânica: a sala com a fixture mínima. Ana sentou em T0; a aula começa em T0 + 5 e a 1ª fala em T0 + 8.
pub fn em_aula(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    em_aula_de(aula_minima(), largura, altura)
}

/// A sala com a aula em uso (a piloto), nos mesmos instantes de [`em_aula`].
pub fn em_aula_em_uso(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    em_aula_de(catalogo::aula_em_uso(), largura, altura)
}

/// O dia de hoje dos testes de interação (a data entra de fora; a tela nunca lê o relógio).
pub fn dia() -> Data {
    olimpic_app::vitrine::data_da_vitrine()
}

/// Armazenamento em memória no lugar do localStorage.
pub fn armazem() -> ArmazemEmMemoria {
    ArmazemEmMemoria::default()
}

/// Como [`em_aula`], com a data fixa e o caderno de erros dado (`EstadoCena::com_aula`, fixture mínima).
pub fn em_aula_com(
    largura: f32,
    altura: f32,
    caderno: CadernoErros,
) -> Harness<'static, EstadoCena> {
    let mut estado = EstadoCena::com_aula(aula_minima(), caderno);
    estado.definir_hoje(dia());
    sentar_e_comecar(largura, altura, estado)
}

/// A pergunta em que o motor está parado, se há.
pub fn pergunta_ativa(h: &Harness<'_, EstadoCena>) -> Option<String> {
    olimpic_app::vitrine::pergunta_ativa(h.state()).map(|p| p.id.clone())
}

/// Anda o relógio e clica em "Pular pergunta" até a pergunta ativa ser `id`. Devolve o instante.
pub fn ir_para_pergunta(h: &mut Harness<'_, EstadoCena>, mut t: f64, id: &str) -> f64 {
    for _ in 0..200 {
        if pergunta_ativa(h).as_deref() == Some(id) {
            return t;
        }
        t += 20.0;
        no_instante(h, t);
        if pergunta_ativa(h).is_some_and(|p| p != id) {
            clicar(h, "Pular pergunta");
        }
    }
    panic!("não cheguei à pergunta {id}");
}

/// O campo da resposta numérica (o único campo de texto da tela).
pub fn campo<'a>(h: &'a Harness<'_, EstadoCena>) -> egui_kittest::Node<'a> {
    h.get_by_role(Role::TextInput)
}

/// Os caracteres de `textos` (nome da fonte do texto e o texto: um arquivo JSON, uma figura...) que a `familia` de
/// fontes de `ctx` não desenha, cada um com o nome do texto onde aparece. Sem controle (quebra de linha) nem espaço.
pub fn glifos_ausentes(
    ctx: &egui::Context,
    textos: impl IntoIterator<Item = (String, String)>,
    familia: FontId,
) -> Vec<(String, char)> {
    let mut ausentes = Vec::new();
    for (nome, texto) in textos {
        for c in texto
            .chars()
            .filter(|c| !c.is_control() && !c.is_whitespace())
        {
            let tem = ctx.fonts_mut(|f| f.has_glyph(&familia, c));
            if !tem && !ausentes.contains(&(nome.clone(), c)) {
                ausentes.push((nome.clone(), c));
            }
        }
    }
    ausentes
}

/// A sala vazia, em `T0`, com a sala de prova aberta (clica "Provas e simulados"): na lista de simulados.
pub fn na_sala_de_prova(largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let mut h = cena(largura, altura);
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_PROVAS);
    h
}

/// Na lista de simulados: escolhe o simulado de rótulo `rotulo_do_item` e começa a prova em `t`.
pub fn abrir_simulado(h: &mut Harness<'_, EstadoCena>, rotulo_do_item: &str, t: f64) {
    no_instante(h, t);
    // Numa tela baixa a lista rola, e o item pode ficar fora da vista; a capa também rola, e o botão idem.
    clicar_rolando(h, rotulo_do_item);
    clicar_rolando(h, ROTULO_COMECAR);
}

/// Na folha do simulado da OBMEP 1ª fase, marca a 1ª alternativa errada da q01, entrega e confirma.
pub fn entregar_com_a_q01_errada(h: &mut Harness<'_, EstadoCena>, q01: &Questao) {
    let Gabarito::Objetiva(m) = &q01.gabarito else {
        panic!("objetiva");
    };
    let errada = primeira_errada(q01);
    clicar(h, &rotulo_da_alternativa(m, errada));
    clicar(h, ROTULO_ENTREGAR);
    clicar(h, ROTULO_CONFIRMAR_ENTREGA);
}

/// A 1ª alternativa que não é a certa da questão objetiva.
pub fn primeira_errada(q: &Questao) -> olimpic_core::aula::Letra {
    use olimpic_core::aula::Letra;
    let Gabarito::Objetiva(m) = &q.gabarito else {
        panic!("{} não é objetiva", q.id);
    };
    Letra::TODAS
        .into_iter()
        .find(|l| *l != m.correta && l.indice() < m.alternativas.len())
        .expect("toda objetiva tem uma errada")
}

/// A lista do banco embutido com este id, se o banco a tem.
pub fn lista_embutida(id: &str) -> Option<ListaValida> {
    catalogo::banco()
        .iter()
        .find(|l| l.lista().id == id)
        .cloned()
}

/// O texto do botão da lista de simulados, como o core o escreve.
pub fn item_da_lista(id: &str) -> String {
    let sala = SalaDeProva::nova(catalogo::banco());
    let posicao = sala
        .simulados()
        .iter()
        .position(|l| l.lista().id == id)
        .unwrap_or_else(|| panic!("`{id}` não é um simulado do banco"));
    match sala.visao(T0, &catalogo::mapa_curricular()).etapa {
        VisaoEtapa::Escolha(v) => v.itens[posicao].clone(),
        outra => panic!("{outra:?}"),
    }
}

/// A sala de prova com o simulado `id` começado em `T0`.
pub fn na_folha(id: &str, largura: f32, altura: f32) -> Harness<'static, EstadoCena> {
    let mut h = na_sala_de_prova(largura, altura);
    abrir_simulado(&mut h, &item_da_lista(id), T0);
    h
}

/// Há nó cujo rótulo contém `trecho`.
pub fn existe_com(h: &Harness<'_, EstadoCena>, trecho: &str) -> bool {
    // Pode haver mais de um nó com o trecho (o cartão e o seu título, a barra de progresso e o seu rótulo).
    h.query_all_by_label_contains(trecho).next().is_some()
}

/// O nó com este rótulo está desabilitado.
pub fn desabilitado(h: &Harness<'_, EstadoCena>, rotulo: &str) -> bool {
    h.get_by_label(rotulo).accesskit_node().is_disabled()
}

/// Os campos de texto da tela, na ordem em que aparecem.
pub fn campos<'a>(h: &'a Harness<'_, EstadoCena>) -> Vec<egui_kittest::Node<'a>> {
    h.query_all_by_role(Role::TextInput).collect()
}

/// Digita `texto` no campo `i` (na ordem da tela) e deixa a tela assentar.
pub fn digitar(h: &mut Harness<'_, EstadoCena>, i: usize, texto: &str) {
    campos(h)[i].focus();
    h.run();
    campos(h)[i].type_text(texto);
    h.run();
}

/// A sala com a trilha ligada e, de cada aluno (pelo nome que assina o registro), as aulas já dominadas (a data fixa de
/// [`dia`]).
pub fn com_trilha_por_aluno(alunos: &[(&str, &[&str])]) -> EstadoCena {
    let mut progresso = ProgressoDaTrilha::default();
    for (aluno, dominadas) in alunos {
        for aula in *dominadas {
            progresso.registrar(
                &AulaConcluida {
                    aluno: (*aluno).into(),
                    aluno_id: None,
                    aula_id: (*aula).into(),
                    acertos: 3,
                    total: 3,
                    dominio: olimpic_core::motor::Dominio::Alcancado,
                    nova_tentativa: true,
                },
                dia(),
            );
        }
    }
    let mut estado = EstadoCena::default().com_trilha(progresso);
    estado.definir_hoje(dia());
    estado
}

/// A sala com a trilha ligada e as aulas `dominadas` já dominadas por Ana.
pub fn com_trilha_de(dominadas: &[&str]) -> EstadoCena {
    com_trilha_por_aluno(&[("Ana", dominadas)])
}

/// Com a aula rodando, avança etapa por etapa (tecla A) até o motor concluí-la.
pub fn concluir_a_aula(h: &mut Harness<'_, EstadoCena>) {
    let concluida = |h: &Harness<'_, EstadoCena>| {
        h.state().regencia().motor().map(|m| m.situacao()) == Some(SituacaoMotor::Concluida)
    };
    for _ in 0..200 {
        if concluida(h) {
            return;
        }
        foco(h, Key::A);
    }
    assert!(concluida(h), "a aula não chegou ao fim");
}

/// Arrasta o avatar de `aluno` até a carteira `carteira` e deixa a tela assentar.
pub fn sentar(h: &mut Harness<'_, EstadoCena>, aluno: IdAluno, carteira: u8) {
    let de = aluno_rect(h, aluno).center();
    let para = retangulo(h, &c(carteira).rotulo()).center();
    arrastar(h, de, para, |_| {});
}

/// Clica no botão do aluno `nome` no seletor.
pub fn escolher_aluno(h: &mut Harness<'_, EstadoCena>, nome: &str) {
    clicar(h, nome);
}

/// A sala de `estado`, em `T0`, com a tela de estudo aberta (clica "Trilha de estudo").
pub fn abrir_estudo(largura: f32, altura: f32, estado: EstadoCena) -> Harness<'static, EstadoCena> {
    let mut h = cena_com(largura, altura, estado);
    no_instante(&mut h, T0);
    clicar(&mut h, ROTULO_ESTUDO);
    h
}

/// A sala vazia, em `T0`, com a tela de estudo aberta, nas aulas dominadas dadas.
pub fn na_tela_de_estudo(
    largura: f32,
    altura: f32,
    dominadas: &[&str],
) -> Harness<'static, EstadoCena> {
    abrir_estudo(largura, altura, com_trilha_de(dominadas))
}

/// A pergunta numérica da aula em uso (a piloto) que a revisão usa e a resposta certa dela, escrita como o aluno digita.
pub fn pergunta_da_piloto() -> (String, String) {
    let aula = catalogo::aula_em_uso();
    let (.., p) = aula
        .aula()
        .perguntas()
        .next()
        .expect("a piloto tem perguntas");
    let certa = olimpic_core::avaliacao::resposta_certa_de(&p.resposta);
    (p.id.clone(), certa)
}

/// A questão do banco embutido com este id.
pub fn questao_do_banco(id: &str) -> olimpic_core::banco::Questao {
    catalogo::banco()
        .iter()
        .flat_map(|l| l.lista().questoes.clone())
        .find(|q| q.id == id)
        .unwrap_or_else(|| panic!("o banco não tem {id}"))
}

/// A página do caderno de uma pergunta de aula (a piloto) ou de uma questão do banco, como o caderno a guarda.
fn pagina_para_revisar(
    aula_id: &str,
    titulo: &str,
    pergunta: &str,
    origem: olimpic_core::caderno::Origem,
) -> olimpic_core::caderno::NovoErro {
    olimpic_core::caderno::NovoErro {
        aluno: "Ana".into(),
        aula_id: aula_id.into(),
        aula_titulo: titulo.into(),
        aula_topico: "operacoes".into(),
        pergunta_id: pergunta.into(),
        enunciado: format!("Enunciado de {pergunta}"),
        resposta_dada: "em branco".into(),
        resposta_certa: "ver a solução".into(),
        explicacao: "Veja o passo a passo.".into(),
        origem,
        ..Default::default()
    }
}

/// O dia anterior a `hoje`.
pub fn vespera(hoje: Data) -> Data {
    Data::de_dias(i64::from(hoje.dias()) - 1).expect("data válida")
}

/// O caderno com 3 páginas que vencem em `hoje` (registradas na véspera, revisão em +1 dia), nesta ordem: a pergunta
/// da piloto (numérica), a objetiva `obmep-f1-1-q01` e a discursiva `obmep-f2-1-q1` do banco.
pub fn caderno_com_vencidas(hoje: Data) -> CadernoErros {
    use olimpic_core::caderno::{ID_DO_BANCO, Origem};
    let (piloto, _) = pergunta_da_piloto();
    let aula = catalogo::aula_em_uso();
    let mut caderno = CadernoErros::default();
    for pagina in [
        pagina_para_revisar(&aula.aula().id, &aula.aula().titulo, &piloto, Origem::Aula),
        pagina_para_revisar(ID_DO_BANCO, "Simulado", "obmep-f1-1-q01", Origem::Simulado),
        pagina_para_revisar(ID_DO_BANCO, "Simulado", "obmep-f2-1-q1", Origem::Simulado),
    ] {
        caderno.registrar_erro(pagina, vespera(hoje));
    }
    caderno
}

/// O caderno com as `n` primeiras perguntas numéricas da piloto, vencidas em `hoje`, e a resposta certa de cada uma
/// (na ordem do caderno).
pub fn caderno_com_numericas(hoje: Data, n: usize) -> (CadernoErros, Vec<String>) {
    use olimpic_core::aula::Resposta;
    use olimpic_core::caderno::Origem;
    let aula = catalogo::aula_em_uso();
    let mut caderno = CadernoErros::default();
    let mut certas = Vec::new();
    let numericas = aula
        .aula()
        .perguntas()
        .filter(|(.., p)| matches!(p.resposta, Resposta::Numerica(_)))
        .take(n);
    for (.., p) in numericas {
        let pagina = pagina_para_revisar(&aula.aula().id, &aula.aula().titulo, &p.id, Origem::Aula);
        caderno.registrar_erro(pagina, vespera(hoje));
        certas.push(olimpic_core::avaliacao::resposta_certa_de(&p.resposta));
    }
    assert_eq!(certas.len(), n, "a piloto tem {n} perguntas numéricas");
    (caderno, certas)
}

/// A sala com a trilha ligada (vazia), o `caderno` e o `historico` dados e a data fixa de [`dia`], em `T0`, com a tela
/// de estudo aberta (na Trilha).
pub fn no_estudo_com(
    largura: f32,
    altura: f32,
    caderno: CadernoErros,
    historico: olimpic_core::historico::HistoricoDeProvas,
) -> Harness<'static, EstadoCena> {
    let mut estado = EstadoCena::com_guardados(caderno, historico).com_trilha(Default::default());
    estado.definir_hoje(dia());
    abrir_estudo(largura, altura, estado)
}

/// O cadastro com a turma padrão (Ana, Bruno e Clara) e mais os alunos `extras`, incluídos como o core os inclui.
pub fn cadastro_com(extras: &[&str]) -> Cadastro {
    let mut cadastro = Cadastro::default();
    for nome in extras {
        cadastro
            .incluir(nome, olimpic_core::sessao::Fase::Aguardando)
            .unwrap_or_else(|e| panic!("{nome}: {}", e.texto()));
    }
    cadastro
}

/// A sala com a trilha ligada (vazia), a data fixa de [`dia`] e a turma padrão mais os alunos `extras`
/// ([`cadastro_com`], aplicado por `com_cadastro`).
pub fn com_turma(extras: &[&str]) -> EstadoCena {
    let mut estado = EstadoCena::default()
        .com_cadastro(cadastro_com(extras))
        .com_trilha(Default::default());
    estado.definir_hoje(dia());
    estado
}

/// Na sala em `T0`, abre a tela de estudo e a aba "Turma".
pub fn abrir_turma(h: &mut Harness<'_, EstadoCena>) {
    no_instante(h, T0);
    clicar(h, ROTULO_ESTUDO);
    clicar(h, "Turma");
}

/// Na aba "Turma": digita `nome` no campo do aluno novo e clica "Adicionar aluno" (rolando, se preciso).
pub fn cadastrar(h: &mut Harness<'_, EstadoCena>, nome: &str) {
    digitar(h, 0, nome);
    clicar_rolando(h, ROTULO_INCLUIR);
}

/// Quantos nós têm exatamente este rótulo, sem contar a barra de progresso (que repete o texto do resumo para o leitor
/// de tela: o texto é um nó só).
pub fn quantos(h: &Harness<'_, EstadoCena>, rotulo: &str) -> usize {
    h.query_all_by_label(rotulo)
        .filter(|n| n.accesskit_node().role() != Role::ProgressIndicator)
        .count()
}
