//! Os textos e as visões da sala de prova, todos em texto pronto para desenhar (a tela só pinta): a escolha do
//! simulado, a capa (o que o fiscal diria), a folha em andamento (relógio, grade de questões, enunciado, alternativas),
//! as confirmações e o resultado (nota, acertos por tópico, solução comentada e diagnóstico de cada questão).
//!
//! Tudo que é número vem da tabela de formatos ([`FormatoOficial`]) ou da prova; nada é digitado por estilo.

use super::nota::texto_da_nota;
use super::tempo::{linhas_do_tempo, relogio_acabando};
use super::treino::{PedidoTreino, minutos_proporcionais, tamanhos_do_treino, topicos_disponiveis};
use super::{Acerto, Modo, Prova, Resultado, ResultadoQuestao, Situacao, texto_do_tempo};
use crate::aula::{ErroPrevisto, Letra};
use crate::avaliacao::{FonteDoErro, rotulo_da_alternativa, texto_diagnostico_por};
use crate::banco::{
    Estilo, FormatoOficial, ListaValida, Questao, RegraDaNota, TipoQuestao, Valores,
    rotulo_de_minutos,
};
use crate::caderno::{questoes_para_o_caderno_objetiva, texto_do_caderno, titulo_do_treino};
use crate::curriculo::MapaValido;
use crate::discursiva::visao::{VisaoCorrecao, VisaoFolhaDiscursiva};
use crate::historico::VisaoHistorico;
use crate::motor::BotaoAlternativa;

/// Entrada da sala de prova, na faixa da aula (sem aula em andamento).
pub const ROTULO_PROVAS: &str = "Provas e simulados";
/// Nó de acessibilidade da sala de prova (a área toda).
pub const ROTULO_SALA_DE_PROVA: &str = "Sala de prova";
/// Nó de acessibilidade da folha, o papel dentro da sala de prova (com margem em volta).
pub const ROTULO_FOLHA_DE_PROVA: &str = "Folha da prova";
pub const ROTULO_VOLTAR_SALA: &str = "Voltar à sala";
pub const ROTULO_COMECAR: &str = "Começar a prova";
pub const ROTULO_ENTREGAR: &str = "Entregar";
pub const ROTULO_PAUSAR: &str = "Pausar";
pub const ROTULO_CONTINUAR: &str = "Continuar";
pub const ROTULO_LIMPAR: &str = "Limpar resposta";
pub const ROTULO_MARCAR: &str = "Marcar para revisar";
pub const ROTULO_DESMARCAR: &str = "Desmarcar";
pub const ROTULO_ANTERIOR: &str = "Anterior";
pub const ROTULO_PROXIMA: &str = "Próxima";
/// Botão da confirmação de entrega.
pub const ROTULO_CONFIRMAR_ENTREGA: &str = "Entregar a prova";
/// Botão da confirmação de saída da prova em andamento.
pub const ROTULO_CONFIRMAR_SAIDA: &str = "Sair sem entregar";
/// Botão que descarta a confirmação (o não destrutivo).
pub const ROTULO_VOLTAR_A_PROVA: &str = "Voltar à prova";
pub const TITULO_ESCOLHA: &str = "Simulados";
/// O bloco da escolha com um treino por estilo.
pub const TITULO_TREINOS: &str = "Treino por estilo ou tópico";
/// O botão da escolha que abre o histórico (o título da tela do histórico é o mesmo texto).
pub const ROTULO_HISTORICO: &str = crate::historico::TITULO_HISTORICO;
/// Na capa do treino: o treino sem filtro de tópico (a tela escreve a contagem depois).
pub const ROTULO_TODOS_OS_TOPICOS: &str = "Todos os tópicos";
pub const TITULO_TOPICO: &str = "Tópico";
pub const TITULO_QUANTIDADE: &str = "Quantas questões";
pub const ROTULO_COMECAR_TREINO: &str = "Começar o treino";
/// Antes do que o aluno escolheu na capa do treino.
pub const ROTULO_ESCOLHIDO: &str = "Escolhido:";
/// Dica do botão de entrada, na faixa da aula.
pub const DICA_PROVAS: &str = "Simulados completos e treinos, com relógio, como na prova de verdade, e o histórico das provas";
/// Na capa: volta à lista de simulados.
pub const ROTULO_VOLTAR_LISTA: &str = "Outros simulados";
/// Títulos das seções do resultado (a discursiva tem o seu, em `discursiva::visao`).
pub const TITULO_POR_TOPICO: &str = "Acertos por tópico";
pub const TITULO_QUESTOES: &str = "Questões (clique para ver a solução)";
/// A lista de simulados está vazia.
pub const SEM_SIMULADOS: &str = "Ainda não há simulado no banco.";
pub const PROVA_PAUSADA: &str = "Prova pausada";
/// Antes do relógio, no cabeçalho da folha.
pub const ROTULO_RELOGIO: &str = "Tempo restante:";
pub const AVISO_RECARREGAR: &str = "Recarregar a página perde a prova em andamento.";
/// Na capa da prova discursiva: como ela se faz e se corrige.
pub const AVISO_DISCURSIVA: &str = "Resolva no papel e digite só a resposta final de cada item; depois de entregar, você corrige a sua solução, critério a critério, com a solução comentada.";
pub use super::tempo::AVISO_TEMPO_ESGOTADO;
/// Texto da confirmação de saída da folha.
pub const TEXTO_CONFIRMAR_SAIDA: &str = "Sair sem entregar? A prova em andamento será perdida.";
/// O que o aluno vê no lugar da letra de uma questão em branco.
pub const EM_BRANCO: &str = "em branco";

/// "1 ponto", "3 pontos".
pub(crate) fn pontos(n: u32) -> String {
    if n == 1 {
        "1 ponto".to_string()
    } else {
        format!("{n} pontos")
    }
}

/// `n` com a palavra no singular ou no plural: "1 questão", "2 questões".
pub(crate) fn quantas(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

/// "1 a 8", ou só "5" se a faixa tem uma questão.
fn intervalo(de: usize, ate: usize) -> String {
    if de == ate {
        de.to_string()
    } else {
        format!("{de} a {ate}")
    }
}

/// Como a prova distribui os pontos (a frase dos valores da capa).
pub(crate) fn linha_dos_valores(valores: &Valores) -> String {
    match *valores {
        Valores::Fixo(v) => format!("Cada questão vale {}", pontos(v)),
        Valores::PorFaixa(faixas) => {
            let mut inicio = 1;
            let partes: Vec<String> = faixas
                .iter()
                .enumerate()
                .map(|(i, &(valor, n))| {
                    let ate = inicio + n - 1;
                    let faixa = intervalo(inicio, ate);
                    inicio = ate + 1;
                    let valor = if i == 0 {
                        pontos(valor)
                    } else {
                        valor.to_string()
                    };
                    match i {
                        0 if n == 1 => format!("Questão {faixa} vale {valor}"),
                        0 => format!("Questões {faixa} valem {valor}"),
                        _ if n == 1 => format!("{faixa} vale {valor}"),
                        _ => format!("{faixa} valem {valor}"),
                    }
                })
                .collect();
            partes.join(", ")
        }
        Valores::Crescente { min, max } => format!("As questões valem de {min} a {}", pontos(max)),
    }
}

/// A regra da nota, dita como o fiscal diria.
pub(crate) fn linha_da_regra(f: &FormatoOficial) -> String {
    match f.nota {
        RegraDaNota::Soma if f.tipo == TipoQuestao::Discursiva => {
            "A nota é a soma dos pontos dos critérios cumpridos em todas as questões".to_string()
        }
        RegraDaNota::Soma if f.valores == Valores::Fixo(1) => {
            "A nota é o número de acertos".to_string()
        }
        RegraDaNota::Soma => "A nota é a soma dos pontos das questões certas".to_string(),
        RegraDaNota::ComDesconto {
            desconto_pct,
            bonus,
        } => format!(
            "{}; somam-se {}",
            frase_do_desconto(desconto_pct),
            pontos(bonus)
        ),
        RegraDaNota::MelhoresN(n) => format!("Valem só as {n} maiores notas"),
    }
}

/// "Resposta errada perde 25% do valor; em branco vale 0": a parte da regra com desconto que vale em toda prova.
fn frase_do_desconto(desconto_pct: u32) -> String {
    format!("Resposta errada perde {desconto_pct}% do valor; em branco vale 0")
}

/// Como o treino distribui os pontos: o treino mistura as posições da prova (as questões vêm em ordem de valor), então
/// a prova por faixas só diz quais valores existem, sem dizer em que questões.
fn linha_dos_valores_do_treino(valores: &Valores) -> String {
    let Valores::PorFaixa(faixas) = valores else {
        return linha_dos_valores(valores);
    };
    let mut vistos: Vec<u32> = Vec::new();
    for &(valor, _) in *faixas {
        if !vistos.contains(&valor) {
            vistos.push(valor);
        }
    }
    let (ultimo, anteriores) = vistos.split_last().expect("uma faixa ao menos");
    if anteriores.is_empty() {
        return format!("Cada questão vale {}", pontos(*ultimo));
    }
    let anteriores: Vec<String> = anteriores.iter().map(u32::to_string).collect();
    format!(
        "As questões valem {} ou {}",
        anteriores.join(", "),
        pontos(*ultimo)
    )
}

/// As linhas da capa de uma prova, derivadas da tabela do formato oficial: o número de questões, o tempo, os valores,
/// a regra da nota, a calculadora e o aviso de que recarregar a página perde a prova.
pub fn linhas_da_capa(f: &FormatoOficial) -> Vec<String> {
    let questoes = match f.tipo {
        TipoQuestao::Objetiva => {
            format!(
                "{} questões de múltipla escolha (A a E), uma certa",
                f.questoes
            )
        }
        TipoQuestao::Discursiva => format!("{} questões discursivas", f.questoes),
    };
    let mut linhas = vec![
        questoes,
        format!("Duração: {}", f.duracao_rotulo()),
        linha_dos_valores(&f.valores),
        linha_da_regra(f),
    ];
    linhas.extend(linhas_finais(f));
    linhas
}

/// O fim das duas capas: a calculadora, o aviso da prova discursiva e o de que recarregar a página perde a prova.
fn linhas_finais(f: &FormatoOficial) -> Vec<String> {
    let mut linhas = vec![format!(
        "Calculadora: {}",
        if f.calculadora {
            "permitida"
        } else {
            "não permitida"
        }
    )];
    if f.tipo == TipoQuestao::Discursiva {
        linhas.push(AVISO_DISCURSIVA.to_string());
    }
    linhas.push(AVISO_RECARREGAR.to_string());
    linhas
}

/// A regra da nota **do treino** de `n` questões: a do simulado, salvo onde o treino muda (o Canguru não soma os pontos
/// de partida, e a frase diz isso numa linha só; a OPM com poucas questões conta todas).
fn linhas_da_regra_do_treino(f: &FormatoOficial, n: usize) -> Vec<String> {
    match f.nota {
        RegraDaNota::ComDesconto {
            desconto_pct,
            bonus,
        } => vec![format!(
            "{}; no treino não se somam os {} de partida",
            frase_do_desconto(desconto_pct),
            pontos(bonus)
        )],
        RegraDaNota::MelhoresN(melhores) if n <= melhores => vec![format!(
            "Todas as questões contam (no simulado, só as {melhores} maiores notas)"
        )],
        _ => vec![linha_da_regra(f)],
    }
}

/// As linhas da capa de um treino de `n` questões do `estilo`: o tamanho, o tempo proporcional (com o da prova
/// oficial), os valores, a regra do treino, a calculadora e os avisos. Montadas pelas mesmas peças da capa do simulado.
pub fn linhas_da_capa_do_treino(estilo: Estilo, n: usize) -> Vec<String> {
    let f = estilo.formato();
    let sorteadas = if n == 1 { "sorteada" } else { "sorteadas" };
    let questoes = match f.tipo {
        TipoQuestao::Objetiva => format!(
            "{} de múltipla escolha (A a E), {sorteadas} do banco",
            quantas(n, "questão", "questões")
        ),
        TipoQuestao::Discursiva => format!(
            "{} {}, {sorteadas} do banco",
            quantas(n, "questão", "questões"),
            if n == 1 { "discursiva" } else { "discursivas" }
        ),
    };
    let mut linhas = vec![
        questoes,
        format!(
            "Duração: {} (a prova oficial tem {} para {})",
            rotulo_de_minutos(minutos_proporcionais(f, n)),
            f.duracao_rotulo(),
            quantas(f.questoes, "questão", "questões")
        ),
        linha_dos_valores_do_treino(&f.valores),
    ];
    linhas.extend(linhas_da_regra_do_treino(f, n));
    linhas.extend(linhas_finais(f));
    linhas
}

/// A lista de simulados para escolher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoEscolha {
    pub titulo: &'static str,
    /// "Simulado 1 – OBMEP Nível 1, 1ª fase · 20 questões · 2h30", um por simulado.
    pub itens: Vec<String>,
    /// O texto de quando não há simulado.
    pub vazio: Option<&'static str>,
    /// O título do bloco dos treinos.
    pub titulo_treinos: &'static str,
    /// "Treino — OBMEP Nível 1 — 1ª fase": um por estilo que tem questão no banco, na ordem de [`Estilo::TODOS`].
    pub treinos: Vec<String>,
    /// O botão do histórico de provas.
    pub rotulo_historico: &'static str,
}

/// Uma opção da capa do treino (um tópico ou um tamanho).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpcaoTreino {
    /// "Frações (2 questões)", "5 questões · 38 min".
    pub texto: String,
    /// O que a tela repassa à sala ao clicar: num tópico, o argumento de [`crate::prova::SalaDeProva::escolher_topico`]
    /// (`None` na opção "todos os tópicos"); num tamanho, o de [`crate::prova::SalaDeProva::escolher_quantidade`].
    pub indice: Option<usize>,
    pub escolhida: bool,
    /// O texto com o estado também em palavras ("... (escolhido)"), para a acessibilidade: nunca só a cor ou o realce.
    pub rotulo_acessivel: String,
}

impl OpcaoTreino {
    fn nova(texto: String, indice: Option<usize>, escolhida: bool) -> Self {
        let rotulo_acessivel = if escolhida {
            format!("{texto} (escolhido)")
        } else {
            texto.clone()
        };
        OpcaoTreino {
            texto,
            indice,
            escolhida,
            rotulo_acessivel,
        }
    }
}

/// A capa de um treino: o que o aluno pode escolher e o que o treino terá.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCapaDoTreino {
    /// "Treino — OBMEP Nível 1 — 1ª fase".
    pub titulo: String,
    pub titulo_topicos: &'static str,
    /// "Todos os tópicos (20 questões)" e um por tópico com questão do estilo.
    pub topicos: Vec<OpcaoTreino>,
    pub titulo_quantidades: &'static str,
    /// "5 questões · 38 min", "10 questões · 1h15".
    pub quantidades: Vec<OpcaoTreino>,
    /// "Escolhido: Frações · 5 questões · 38 min": o estado em texto.
    pub escolhido: String,
    /// As linhas de [`linhas_da_capa_do_treino`] para o tamanho escolhido.
    pub linhas: Vec<String>,
}

/// A capa de um simulado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCapa {
    pub titulo: String,
    pub linhas: Vec<String>,
}

/// Uma questão na grade de questões da folha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CelulaGrade {
    /// O número da questão, de 1.
    pub numero: usize,
    /// "Questão 3: respondida (C), marcada para revisar": o estado em texto, nunca só em cor.
    pub rotulo_acessivel: String,
    /// O que o botão escreve: o número, a letra marcada e "?" se marcada para revisar ("3", "3C", "3?", "3C?").
    pub texto_visivel: String,
    pub situacao: Situacao,
    /// É a questão que está na folha.
    pub atual: bool,
}

/// A folha da prova em andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoFolha {
    /// "OBMEP Nível 1 — 1ª fase · Questão 3 de 20".
    pub cabecalho: String,
    /// O tempo que falta, "2:29:59".
    pub relogio: String,
    /// Faltam 5 minutos ou menos (e a prova não está pausada): o relógio avisa.
    pub relogio_acabando: bool,
    /// "18 de 24 respondidas · 2 marcadas".
    pub contagem: String,
    pub grade: Vec<CelulaGrade>,
    /// "Questão 3 · 3 pontos".
    pub titulo_questao: String,
    pub enunciado: String,
    /// Texto monoespaçado, uma linha por linha da figura.
    pub figura: Option<String>,
    /// As alternativas A a E (`habilitado` é falso com a prova pausada).
    pub alternativas: Vec<BotaoAlternativa>,
    /// A alternativa marcada na questão atual.
    pub marcada: Option<Letra>,
    /// "Marcar para revisar" ou "Desmarcar".
    pub rotulo_marcar: &'static str,
    /// "Pausar" ou "Continuar".
    pub rotulo_pausa: &'static str,
    pub pausada: bool,
    /// Há questão antes e depois da atual (os botões "Anterior" e "Próxima" só valem com ela).
    pub tem_anterior: bool,
    pub tem_proxima: bool,
}

/// O pedido de confirmação (entregar ou sair).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoConfirmacao {
    pub texto: String,
    pub confirmar: &'static str,
    pub voltar: &'static str,
}

/// Uma questão no resultado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemResultado {
    /// "Questão 3 · errada · −0,75".
    pub cabecalho: String,
    /// Resposta dada e certa, diagnóstico (nas erradas), solução passo a passo e ideia-chave.
    pub linhas: Vec<String>,
    /// O aluno abriu a questão (as linhas aparecem).
    pub aberto: bool,
}

/// O resultado de uma prova entregue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoResultado {
    pub titulo: String,
    /// "Nota: 70,5 de 120".
    pub nota: String,
    /// Acertos, tempo usado, tempo esgotado e pausa.
    pub linhas: Vec<String>,
    /// O título da seção por tópico ("Acertos por tópico" na objetiva, "Pontos por tópico" na discursiva).
    pub titulo_por_topico: &'static str,
    /// "Lógica e dedução: 3 de 5".
    pub por_topico: Vec<String>,
    pub itens: Vec<ItemResultado>,
}

/// A tela da etapa em que a sala de prova está.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisaoEtapa {
    Escolha(VisaoEscolha),
    Capa(VisaoCapa),
    /// A capa de um treino: tópico e tamanho a escolher.
    CapaDoTreino(VisaoCapaDoTreino),
    /// A lista das provas já feitas.
    Historico(VisaoHistorico),
    Folha(VisaoFolha),
    /// A folha da prova discursiva (campos de resposta final).
    FolhaDiscursiva(VisaoFolhaDiscursiva),
    /// A autoavaliação da prova discursiva, depois de entregue.
    Correcao(VisaoCorrecao),
    Resultado(VisaoResultado),
}

/// A sala de prova inteira: a tela da etapa e, por cima dela, a confirmação aberta (na folha e na correção).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoSalaDeProva {
    pub etapa: VisaoEtapa,
    pub confirmacao: Option<VisaoConfirmacao>,
}

/// A lista de `listas` (simulados objetivos e discursivos) e os `treinos` (estilos com questão no banco).
pub(super) fn visao_escolha(listas: &[&ListaValida], treinos: &[Estilo]) -> VisaoEscolha {
    let itens: Vec<String> = listas
        .iter()
        .filter_map(|l| {
            let l = l.lista();
            let f = l.simulado?.formato();
            Some(format!(
                "{} · {} · {}",
                l.titulo,
                quantas(f.questoes, "questão", "questões"),
                f.duracao_rotulo()
            ))
        })
        .collect();
    VisaoEscolha {
        titulo: TITULO_ESCOLHA,
        vazio: itens.is_empty().then_some(SEM_SIMULADOS),
        itens,
        titulo_treinos: TITULO_TREINOS,
        treinos: treinos.iter().map(|&e| titulo_do_treino(e)).collect(),
        rotulo_historico: ROTULO_HISTORICO,
    }
}

/// "5 questões · 38 min": um tamanho de treino com o tempo proporcional.
fn texto_do_tamanho(estilo: Estilo, n: usize) -> String {
    format!(
        "{} · {}",
        quantas(n, "questão", "questões"),
        rotulo_de_minutos(minutos_proporcionais(estilo.formato(), n))
    )
}

/// A capa do treino `pedido` sobre as `listas` do banco; `mapa` dá o nome dos tópicos.
pub(super) fn visao_capa_do_treino(
    listas: &[ListaValida],
    pedido: &PedidoTreino,
    mapa: &MapaValido,
) -> VisaoCapaDoTreino {
    let estilo = pedido.estilo;
    let topicos = topicos_disponiveis(listas, estilo);
    let todas: usize = topicos.iter().map(|(_, n)| n).sum();
    let mut opcoes = vec![OpcaoTreino::nova(
        format!(
            "{ROTULO_TODOS_OS_TOPICOS} ({})",
            quantas(todas, "questão", "questões")
        ),
        None,
        pedido.topico.is_none(),
    )];
    opcoes.extend(topicos.iter().enumerate().map(|(i, (t, n))| {
        OpcaoTreino::nova(
            format!(
                "{} ({})",
                mapa.nome_do_topico(t),
                quantas(*n, "questão", "questões")
            ),
            Some(i),
            pedido.topico.as_deref() == Some(t.as_str()),
        )
    }));
    let quantidades = tamanhos_do_treino(listas, estilo, pedido.topico.as_deref())
        .into_iter()
        .enumerate()
        .map(|(i, n)| {
            OpcaoTreino::nova(texto_do_tamanho(estilo, n), Some(i), n == pedido.quantidade)
        })
        .collect();
    let nome_do_topico = pedido
        .topico
        .as_deref()
        .map_or(ROTULO_TODOS_OS_TOPICOS, |t| mapa.nome_do_topico(t));
    VisaoCapaDoTreino {
        titulo: titulo_do_treino(estilo),
        titulo_topicos: TITULO_TOPICO,
        topicos: opcoes,
        titulo_quantidades: TITULO_QUANTIDADE,
        quantidades,
        escolhido: format!(
            "{ROTULO_ESCOLHIDO} {nome_do_topico} · {}",
            texto_do_tamanho(estilo, pedido.quantidade)
        ),
        linhas: linhas_da_capa_do_treino(estilo, pedido.quantidade),
    }
}

/// A capa do simulado `lista` (que tem de ser um simulado: o formato vem do estilo dele).
pub(super) fn visao_capa(lista: &ListaValida) -> VisaoCapa {
    let l = lista.lista();
    VisaoCapa {
        titulo: l.titulo.clone(),
        linhas: l
            .simulado
            .map(|e| linhas_da_capa(e.formato()))
            .unwrap_or_default(),
    }
}

fn marcada_para_revisar(s: Situacao) -> bool {
    matches!(s, Situacao::MarcadaEmBranco | Situacao::MarcadaRespondida)
}

/// "Questão 3: respondida (C), marcada para revisar".
fn rotulo_da_celula(numero: usize, resposta: Option<Letra>, situacao: Situacao) -> String {
    let estado = match resposta {
        Some(l) => format!("respondida ({})", l.nome()),
        None => EM_BRANCO.to_string(),
    };
    let revisar = if marcada_para_revisar(situacao) {
        ", marcada para revisar"
    } else {
        ""
    };
    format!("Questão {numero}: {estado}{revisar}")
}

/// "3", "3C", "3?" ou "3C?": o estado também à vista no botão, não só na cor.
fn texto_da_celula(numero: usize, resposta: Option<Letra>, situacao: Situacao) -> String {
    let letra = resposta.map_or("", Letra::nome);
    let revisar = if marcada_para_revisar(situacao) {
        "?"
    } else {
        ""
    };
    format!("{numero}{letra}{revisar}")
}

/// A folha da `prova` na questão `atual` (de 0), no instante `agora`.
pub(super) fn visao_folha(prova: &Prova, atual: usize, agora: f64) -> VisaoFolha {
    let total = prova.questoes().len();
    let questao = &prova.questoes()[atual];
    let situacoes: Vec<Situacao> = (0..total)
        .map(|i| prova.situacao(i).unwrap_or(Situacao::EmBranco))
        .collect();
    let marcadas = situacoes
        .iter()
        .filter(|s| marcada_para_revisar(**s))
        .count();
    let grade = (0..total)
        .map(|i| CelulaGrade {
            numero: i + 1,
            rotulo_acessivel: rotulo_da_celula(i + 1, prova.resposta(i), situacoes[i]),
            texto_visivel: texto_da_celula(i + 1, prova.resposta(i), situacoes[i]),
            situacao: situacoes[i],
            atual: i == atual,
        })
        .collect();
    let pausada = prova.pausada();
    let alternativas = alternativas_da(&prova.gabaritos[atual].alternativas, !pausada);
    let mut contagem = format!("{} de {total} respondidas", prova.respondidas());
    if marcadas > 0 {
        contagem.push_str(&format!(" · {}", quantas(marcadas, "marcada", "marcadas")));
    }
    VisaoFolha {
        cabecalho: cabecalho_da_questao(prova.estilo(), atual, total),
        relogio: texto_do_tempo(prova.restante(agora)),
        relogio_acabando: relogio_acabando(prova.restante(agora), pausada),
        contagem,
        grade,
        titulo_questao: titulo_da_questao(atual, questao.valor),
        enunciado: questao.enunciado.clone(),
        figura: questao.figura.clone(),
        alternativas,
        marcada: prova.resposta(atual),
        rotulo_marcar: if marcada_para_revisar(situacoes[atual]) {
            ROTULO_DESMARCAR
        } else {
            ROTULO_MARCAR
        },
        rotulo_pausa: rotulo_da_pausa(pausada),
        pausada,
        tem_anterior: atual > 0,
        tem_proxima: atual + 1 < total,
    }
}

/// Os botões A a E (o mesmo tipo e a mesma montagem da aula: [`BotaoAlternativa::novo`]).
fn alternativas_da(
    alternativas: &[crate::aula::Alternativa],
    habilitado: bool,
) -> Vec<BotaoAlternativa> {
    Letra::TODAS
        .iter()
        .zip(alternativas)
        .map(|(letra, alt)| BotaoAlternativa::novo(*letra, &alt.texto, habilitado))
        .collect()
}

/// "Entregar a prova? 19 questões em branco · 2 marcadas para revisar. ..."
pub(super) fn confirmacao_de_entrega(prova: &Prova) -> VisaoConfirmacao {
    let total = prova.questoes().len();
    let brancas = total - prova.respondidas();
    let marcadas = (0..total)
        .filter_map(|i| prova.situacao(i))
        .filter(|s| marcada_para_revisar(*s))
        .count();
    let mut partes = vec![if brancas == 0 {
        "Todas as questões têm resposta".to_string()
    } else {
        format!("{} em branco", quantas(brancas, "questão", "questões"))
    }];
    if marcadas > 0 {
        partes.push(format!(
            "{} para revisar",
            quantas(marcadas, "marcada", "marcadas")
        ));
    }
    VisaoConfirmacao {
        texto: format!(
            "Entregar a prova? {}. Depois de entregue, ela não pode ser mudada.",
            partes.join(" · ")
        ),
        confirmar: ROTULO_CONFIRMAR_ENTREGA,
        voltar: ROTULO_VOLTAR_A_PROVA,
    }
}

pub(super) fn confirmacao_de_saida() -> VisaoConfirmacao {
    VisaoConfirmacao {
        texto: TEXTO_CONFIRMAR_SAIDA.to_string(),
        confirmar: ROTULO_CONFIRMAR_SAIDA,
        voltar: ROTULO_VOLTAR_A_PROVA,
    }
}

/// Os pontos de uma questão como o aluno os lê: "+1", "−0,75", "0" (o sinal de menos tipográfico).
pub(crate) fn texto_dos_pontos(n: &crate::aula::Numero) -> String {
    let t = texto_da_nota(n);
    if let Some(sem_sinal) = t.strip_prefix('-') {
        format!("−{sem_sinal}")
    } else if t == "0" {
        t
    } else {
        format!("+{t}")
    }
}

/// "Sua resposta: 12 · Resposta certa: 12" (a conferência da objetiva, da correção e do resultado discursivo).
pub(crate) fn sua_resposta(dada: &str, certa: &str) -> String {
    format!("Sua resposta: {dada} · Resposta certa: {certa}")
}

/// "Solução:", os passos numerados e "Ideia: …" de uma questão.
pub(crate) fn linhas_da_solucao(questao: &Questao) -> Vec<String> {
    let mut linhas = vec!["Solução:".to_string()];
    linhas.extend(
        questao
            .solucao
            .iter()
            .enumerate()
            .map(|(n, passo)| format!("{}. {passo}", n + 1)),
    );
    linhas.push(format!("Ideia: {}", questao.ideia));
    linhas
}

fn erro_previsto<'a>(questao: &'a Questao, id: Option<&str>) -> Option<&'a ErroPrevisto> {
    let id = id?;
    questao.erro_previsto(id)
}

fn item_do_resultado(
    i: usize,
    questao: &Questao,
    gabarito: &crate::aula::MultiplaEscolha,
    r: &ResultadoQuestao,
    aberto: bool,
) -> ItemResultado {
    let situacao = match r.acerto {
        Acerto::Certo => "certa",
        Acerto::Errado => "errada",
        Acerto::EmBranco => EM_BRANCO,
    };
    let alternativa = |letra: Letra| rotulo_da_alternativa(gabarito, letra);
    let dada = r
        .resposta
        .map_or_else(|| EM_BRANCO.to_string(), alternativa);
    let mut linhas = vec![sua_resposta(&dada, &alternativa(r.correta))];
    if r.acerto == Acerto::Errado {
        linhas.extend(texto_diagnostico_por(
            erro_previsto(questao, r.erro.as_deref()),
            FonteDoErro::Questao,
        ));
    }
    linhas.extend(linhas_da_solucao(questao));
    ItemResultado {
        cabecalho: format!(
            "Questão {} · {situacao} · {}",
            i + 1,
            texto_dos_pontos(&r.pontos)
        ),
        linhas,
        aberto,
    }
}

/// O resultado de `prova` (já entregue). `aberto`: a questão (de 0) que o aluno abriu. `mapa` dá o nome dos tópicos.
pub(super) fn visao_resultado(
    prova: &Prova,
    resultado: &Resultado,
    aberto: Option<usize>,
    mapa: &MapaValido,
) -> VisaoResultado {
    let mut linhas = vec![format!(
        "Acertos: {} de {}",
        resultado.acertos(),
        resultado.questoes.len()
    )];
    linhas.extend(linhas_do_tempo(&resultado.encerramento()));
    linhas.push(texto_do_caderno(
        questoes_para_o_caderno_objetiva(resultado).len(),
    ));
    let por_topico = resultado
        .por_topico
        .iter()
        .map(|t| linha_do_topico(mapa, &t.topico, t.certas as u32, t.total as u32))
        .collect();
    let itens = resultado
        .questoes
        .iter()
        .enumerate()
        .map(|(i, r)| {
            item_do_resultado(
                i,
                &prova.questoes()[i],
                &prova.gabaritos[i],
                r,
                aberto == Some(i),
            )
        })
        .collect();
    let (titulo, nota) = titulo_e_nota_do_resultado(
        resultado.modo,
        resultado.estilo,
        &resultado.nota,
        &resultado.nota_maxima,
    );
    VisaoResultado {
        titulo,
        nota,
        linhas,
        titulo_por_topico: TITULO_POR_TOPICO,
        por_topico,
        itens,
    }
}

/// "Continuar" com a prova pausada, "Pausar" com ela correndo: o botão de pausa das duas folhas.
pub(crate) fn rotulo_da_pausa(pausada: bool) -> &'static str {
    if pausada {
        ROTULO_CONTINUAR
    } else {
        ROTULO_PAUSAR
    }
}

/// "OBMEP Nível 1 — 1ª fase · Questão 3 de 20": o cabeçalho da folha das duas provas.
pub(crate) fn cabecalho_da_questao(estilo: Estilo, atual: usize, total: usize) -> String {
    format!(
        "{} · Questão {} de {total}",
        estilo.formato().rotulo,
        atual + 1
    )
}

/// "Questão 3 · 3 pontos": o título da questão na folha e na correção das duas provas.
pub(crate) fn titulo_da_questao(atual: usize, valor: u32) -> String {
    format!("Questão {} · {}", atual + 1, pontos(valor))
}

/// "Lógica e dedução: 3 de 5": o placar de um tópico no resultado e no histórico (acertos na objetiva, pontos na
/// discursiva).
pub(crate) fn linha_do_topico(mapa: &MapaValido, topico: &str, obtido: u32, total: u32) -> String {
    format!("{}: {obtido} de {total}", mapa.nome_do_topico(topico))
}

/// "Nota: 70,5 de 120".
pub(crate) fn linha_da_nota(
    nota: &crate::aula::Numero,
    nota_maxima: &crate::aula::Numero,
) -> String {
    format!(
        "Nota: {} de {}",
        texto_da_nota(nota),
        texto_da_nota(nota_maxima)
    )
}

/// O título do resultado e a nota ("Nota: 70,5 de 120") das duas provas. O título do simulado é "Resultado — OBMEP
/// Nível 1 — 1ª fase"; o do treino leva o título do treino: "Resultado — Treino — OBMEP Nível 1 — 1ª fase".
pub(crate) fn titulo_e_nota_do_resultado(
    modo: Modo,
    estilo: Estilo,
    nota: &crate::aula::Numero,
    nota_maxima: &crate::aula::Numero,
) -> (String, String) {
    let prova = match modo {
        Modo::Simulado => estilo.formato().rotulo.to_string(),
        Modo::Treino => titulo_do_treino(estilo),
    };
    (
        format!("Resultado — {prova}"),
        linha_da_nota(nota, nota_maxima),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Letra;
    use crate::avaliacao::texto_diagnostico;
    use crate::banco::Estilo;
    use crate::catalogo::mapa_curricular;
    use crate::teste_aux::simulado_de_teste;

    const T0: f64 = 1000.0;

    #[test]
    fn capa_do_canguru_e_da_obmep() {
        assert_eq!(
            linhas_da_capa(Estilo::ObmepF1.formato()),
            [
                "20 questões de múltipla escolha (A a E), uma certa",
                "Duração: 2h30",
                "Cada questão vale 1 ponto",
                "A nota é o número de acertos",
                "Calculadora: não permitida",
                AVISO_RECARREGAR,
            ]
        );
        assert_eq!(
            linhas_da_capa(Estilo::Canguru.formato()),
            [
                "24 questões de múltipla escolha (A a E), uma certa",
                "Duração: 1h40",
                "Questões 1 a 8 valem 3 pontos, 9 a 16 valem 4, 17 a 24 valem 5",
                "Resposta errada perde 25% do valor; em branco vale 0; somam-se 24 pontos",
                "Calculadora: não permitida",
                AVISO_RECARREGAR,
            ]
        );
    }

    #[test]
    fn capa_das_discursivas() {
        let soma = "A nota é a soma dos pontos dos critérios cumpridos em todas as questões";
        assert_eq!(
            linhas_da_capa(Estilo::ObmepF2.formato()),
            [
                "6 questões discursivas",
                "Duração: 3h",
                "Cada questão vale 20 pontos",
                soma,
                "Calculadora: não permitida",
                AVISO_DISCURSIVA,
                AVISO_RECARREGAR,
            ]
        );
        assert_eq!(
            linhas_da_capa(Estilo::Obm.formato()),
            [
                "5 questões discursivas",
                "Duração: 4h30",
                "Cada questão vale 50 pontos",
                soma,
                "Calculadora: não permitida",
                AVISO_DISCURSIVA,
                AVISO_RECARREGAR,
            ]
        );
        assert_eq!(
            linhas_da_capa(Estilo::Opm.formato()),
            [
                "7 questões discursivas",
                "Duração: 4h30",
                "As questões valem de 2 a 6 pontos",
                "Valem só as 5 maiores notas",
                "Calculadora: permitida",
                AVISO_DISCURSIVA,
                AVISO_RECARREGAR,
            ]
        );
    }

    #[test]
    fn capa_segue_a_tabela_e_nao_o_estilo() {
        // Os mesmos números e frases, com outra tabela: a capa muda sem mexer no código dela.
        let mut f = *Estilo::ObmepF1.formato();
        f.questoes = 30;
        f.minutos = 60;
        f.calculadora = true;
        f.valores = Valores::Fixo(2);
        f.nota = RegraDaNota::Soma;
        let capa = linhas_da_capa(&f);
        assert_eq!(
            capa[0],
            "30 questões de múltipla escolha (A a E), uma certa"
        );
        assert_eq!(capa[1], "Duração: 1h");
        assert_eq!(capa[2], "Cada questão vale 2 pontos");
        assert_eq!(capa[3], "A nota é a soma dos pontos das questões certas");
        assert_eq!(capa[4], "Calculadora: permitida");
    }

    #[test]
    fn escolha_diz_titulo_questoes_e_tempo() {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let v = visao_escolha(&[&lista], &[]);
        assert_eq!(
            v.itens,
            ["Simulado de teste · 20 questões · 2h30".to_string()]
        );
        assert_eq!(v.vazio, None);
        assert_eq!(visao_escolha(&[], &[]).vazio, Some(SEM_SIMULADOS));
        assert!(v.treinos.is_empty());
        let com_treinos = visao_escolha(&[&lista], &[Estilo::ObmepF1, Estilo::Opm]);
        assert_eq!(
            com_treinos.treinos,
            [
                "Treino — OBMEP Nível 1 — 1ª fase",
                "Treino — OPM — 6º e 7º anos"
            ]
        );
        assert_eq!(com_treinos.titulo_treinos, TITULO_TREINOS);
        assert_eq!(com_treinos.rotulo_historico, ROTULO_HISTORICO);
        assert_eq!(ROTULO_HISTORICO, "Histórico de provas");
    }

    #[test]
    fn titulo_do_resultado_diz_se_e_treino() {
        let (um, vinte) = (
            crate::aula::Numero::inteiro(1).unwrap(),
            crate::aula::Numero::inteiro(20).unwrap(),
        );
        let (simulado, nota) =
            titulo_e_nota_do_resultado(Modo::Simulado, Estilo::ObmepF1, &um, &vinte);
        assert_eq!(simulado, "Resultado — OBMEP Nível 1 — 1ª fase");
        assert_eq!(nota, "Nota: 1 de 20");
        let (treino, _) = titulo_e_nota_do_resultado(Modo::Treino, Estilo::ObmepF1, &um, &vinte);
        assert_eq!(treino, "Resultado — Treino — OBMEP Nível 1 — 1ª fase");
        assert!(DICA_PROVAS.contains("treinos") && DICA_PROVAS.contains("histórico"));
    }

    #[test]
    fn capa_do_treino_linhas_exatas() {
        // OBMEP 1ª fase, 5 de 20 questões: um quarto do tempo, a regra do simulado.
        assert_eq!(
            linhas_da_capa_do_treino(Estilo::ObmepF1, 5),
            [
                "5 questões de múltipla escolha (A a E), sorteadas do banco",
                "Duração: 38 min (a prova oficial tem 2h30 para 20 questões)",
                "Cada questão vale 1 ponto",
                "A nota é o número de acertos",
                "Calculadora: não permitida",
                "Recarregar a página perde a prova em andamento.",
            ]
        );
        // Canguru, 6 de 24: sem posições de faixa (o treino vem em ordem de valor) e sem o bônus de partida.
        assert_eq!(
            linhas_da_capa_do_treino(Estilo::Canguru, 6),
            [
                "6 questões de múltipla escolha (A a E), sorteadas do banco",
                "Duração: 25 min (a prova oficial tem 1h40 para 24 questões)",
                "As questões valem 3, 4 ou 5 pontos",
                "Resposta errada perde 25% do valor; em branco vale 0; no treino não se somam os 24 pontos de partida",
                "Calculadora: não permitida",
                "Recarregar a página perde a prova em andamento.",
            ]
        );
        // OPM, 2 de 7: com 5 ou menos, todas contam; com mais, vale a regra das 5 maiores notas.
        let opm = linhas_da_capa_do_treino(Estilo::Opm, 2);
        assert_eq!(
            opm,
            [
                "2 questões discursivas, sorteadas do banco",
                "Duração: 1h18 (a prova oficial tem 4h30 para 7 questões)",
                "As questões valem de 2 a 6 pontos",
                "Todas as questões contam (no simulado, só as 5 maiores notas)",
                "Calculadora: permitida",
                AVISO_DISCURSIVA,
                "Recarregar a página perde a prova em andamento.",
            ]
        );
        assert!(
            linhas_da_capa_do_treino(Estilo::Opm, 6)
                .contains(&"Valem só as 5 maiores notas".to_string())
        );
        // Uma questão só: concordância no singular.
        assert_eq!(
            linhas_da_capa_do_treino(Estilo::ObmepF1, 1)[0],
            "1 questão de múltipla escolha (A a E), sorteada do banco"
        );
        assert_eq!(
            linhas_da_capa_do_treino(Estilo::Obm, 1)[0],
            "1 questão discursiva, sorteada do banco"
        );
        // Todo estilo e tamanho de capa leva a regra e o tempo proporcional da própria tabela.
        for estilo in Estilo::TODOS {
            let n = estilo.formato().questoes;
            let linhas = linhas_da_capa_do_treino(estilo, n);
            assert!(
                linhas[1].starts_with(&format!("Duração: {}", estilo.formato().duracao_rotulo()))
            );
        }
    }

    #[test]
    fn grade_diz_o_estado_em_texto() {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        p.responder(0, Letra::C, T0).unwrap();
        p.marcar(1, T0).unwrap();
        p.responder(2, Letra::B, T0).unwrap();
        p.marcar(2, T0).unwrap();
        let f = visao_folha(&p, 1, T0);
        let rotulos: Vec<&str> = f
            .grade
            .iter()
            .take(4)
            .map(|c| c.rotulo_acessivel.as_str())
            .collect();
        assert_eq!(
            rotulos,
            [
                "Questão 1: respondida (C)",
                "Questão 2: em branco, marcada para revisar",
                "Questão 3: respondida (B), marcada para revisar",
                "Questão 4: em branco",
            ]
        );
        let visiveis: Vec<&str> = f
            .grade
            .iter()
            .take(4)
            .map(|c| c.texto_visivel.as_str())
            .collect();
        assert_eq!(visiveis, ["1C", "2?", "3B?", "4"]);
        assert_eq!(f.grade.iter().filter(|c| c.atual).count(), 1);
        assert!(f.grade[1].atual);
        assert_eq!(f.contagem, "2 de 20 respondidas · 2 marcadas");
        assert_eq!(f.rotulo_marcar, ROTULO_DESMARCAR);
        assert_eq!(f.cabecalho, "OBMEP Nível 1 — 1ª fase · Questão 2 de 20");
        assert_eq!(f.titulo_questao, "Questão 2 · 1 ponto");
        assert_eq!(f.alternativas.len(), 5);
        assert_eq!(f.alternativas[2].dica, "Tecla 3");
        assert!(f.alternativas.iter().all(|a| a.habilitado));
        assert!(f.tem_anterior && f.tem_proxima);
        assert!(!visao_folha(&p, 0, T0).tem_anterior);
        assert!(!visao_folha(&p, 19, T0).tem_proxima);
        let sem_marca = visao_folha(&p, 3, T0);
        assert_eq!(sem_marca.rotulo_marcar, ROTULO_MARCAR);
        assert_eq!(sem_marca.marcada, None);
    }

    #[test]
    fn pausada_desabilita_as_alternativas_e_troca_o_rotulo() {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        p.pausar(T0 + 5.0).unwrap();
        let f = visao_folha(&p, 0, T0 + 50.0);
        assert!(f.pausada);
        assert_eq!(f.rotulo_pausa, ROTULO_CONTINUAR);
        assert!(f.alternativas.iter().all(|a| !a.habilitado));
        assert_eq!(f.relogio, texto_do_tempo(9000.0 - 5.0));
    }

    /// As 24 respostas de `canguru_vinte_e_quatro_respostas_conhecidas`: A é a certa e B a errada do simulado de teste.
    fn respostas_do_canguru() -> Vec<Option<Letra>> {
        let grupo = |certas: usize, erradas: usize, brancas: usize| {
            let mut g = vec![Some(Letra::A); certas];
            g.extend(vec![Some(Letra::B); erradas]);
            g.extend(vec![None; brancas]);
            g
        };
        let mut todas = grupo(6, 1, 1);
        todas.extend(grupo(5, 2, 1));
        todas.extend(grupo(3, 3, 2));
        todas
    }

    #[test]
    fn nota_e_tempo_do_resultado() {
        let lista = simulado_de_teste(Estilo::Canguru);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        for (i, r) in respostas_do_canguru().into_iter().enumerate() {
            if let Some(letra) = r {
                p.responder(i, letra, T0).unwrap();
            }
        }
        p.pausar(T0 + 10.0).unwrap();
        p.retomar(T0 + 100.0).unwrap();
        let resultado = p.entregar(T0 + 4400.0 + 90.0).unwrap();
        let v = visao_resultado(&p, &resultado, None, &mapa_curricular());
        assert_eq!(v.nota, "Nota: 70,5 de 120");
        assert_eq!(v.linhas[0], "Acertos: 14 de 24");
        // 4490 − 90 de pausa = 4400 s = 1:13:20
        assert_eq!(v.linhas[1], "Tempo usado: 1:13:20");
        assert_eq!(v.linhas[2], "Feito com pausa (1)");
        // As erradas do canguru de teste vão para o caderno; a linha vem depois das do tempo.
        assert_eq!(
            v.linhas[3],
            texto_do_caderno(questoes_para_o_caderno_objetiva(&resultado).len())
        );
        assert!(v.linhas[3].contains("caderno de erros"), "{:?}", v.linhas);
        assert_eq!(v.linhas.len(), 4);
        // 24 questões, alternando dois tópicos que o mapa não conhece: cai no id.
        assert_eq!(v.por_topico, ["topico-a: 8 de 12", "topico-b: 6 de 12"]);
    }

    #[test]
    fn tempo_esgotado_tem_a_linha_propria_e_sem_pausa_nao_diz_pausa() {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        let resultado = p.atualizar(T0 + 9000.0).expect("esgotou");
        let v = visao_resultado(&p, &resultado, None, &mapa_curricular());
        assert!(v.linhas.contains(&AVISO_TEMPO_ESGOTADO.to_string()));
        assert!(v.linhas.iter().all(|l| !l.starts_with("Feito com pausa")));
        assert_eq!(v.linhas[1], "Tempo usado: 2:30:00");
        assert_eq!(v.nota, "Nota: 0 de 20");
    }

    #[test]
    fn resultado_tem_solucao_ideia_e_diagnostico() {
        let lista = simulado_de_teste(Estilo::Canguru);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        p.responder(0, Letra::A, T0).unwrap(); // certa
        p.responder(1, Letra::B, T0).unwrap(); // errada, com erro previsto (e-ordem)
        p.responder(2, Letra::C, T0).unwrap(); // errada, sem erro previsto
        let resultado = p.entregar(T0 + 60.0).unwrap();
        let v = visao_resultado(&p, &resultado, Some(1), &mapa_curricular());
        let questao = &p.questoes()[1];
        let previsto = &questao.erros_previstos[0];
        assert_eq!(previsto.id, "e-ordem");

        let certa = &v.itens[0];
        assert_eq!(certa.cabecalho, "Questão 1 · certa · +3");
        assert!(certa.linhas[0].starts_with("Sua resposta: A) "));
        assert!(certa.linhas.iter().all(|l| !l.starts_with("Diagnóstico")));
        assert!(certa.linhas.contains(&"Solução:".to_string()));
        assert!(!certa.aberto);

        let errada = &v.itens[1];
        assert!(errada.aberto);
        assert_eq!(errada.cabecalho, "Questão 2 · errada · −0,75");
        assert!(errada.linhas[0].starts_with("Sua resposta: B) "));
        assert!(errada.linhas[0].contains(" · Resposta certa: A) "));
        for linha in texto_diagnostico(Some(previsto)) {
            assert!(errada.linhas.contains(&linha), "falta {linha}");
        }
        assert!(errada.linhas.contains(&"Solução:".to_string()));
        assert_eq!(
            errada.linhas.last().unwrap(),
            &format!("Ideia: {}", questao.ideia)
        );
        let passos: Vec<&String> = errada
            .linhas
            .iter()
            .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
            .collect();
        assert_eq!(passos.len(), questao.solucao.len());
        assert!(passos[0].starts_with("1. "));

        // Errada sem erro previsto: o mesmo texto de erro não previsto, dizendo que é "pela questão".
        let nao_previsto = &v.itens[2];
        for linha in texto_diagnostico_por(None, FonteDoErro::Questao) {
            assert!(nao_previsto.linhas.contains(&linha), "falta {linha}");
        }

        // Em branco: sem diagnóstico, e a resposta diz "em branco".
        let branca = &v.itens[3];
        assert_eq!(branca.cabecalho, "Questão 4 · em branco · 0");
        assert!(branca.linhas[0].starts_with("Sua resposta: em branco · Resposta certa: A) "));
        assert!(branca.linhas.iter().all(|l| !l.starts_with("Diagnóstico")));
    }

    #[test]
    fn confirmacoes_contam_brancas_e_marcadas() {
        let lista = simulado_de_teste(Estilo::ObmepF1);
        let mut p = Prova::simulado(&lista, T0).unwrap();
        p.responder(0, Letra::A, T0).unwrap();
        p.marcar(0, T0).unwrap();
        p.marcar(5, T0).unwrap();
        let v = confirmacao_de_entrega(&p);
        assert!(v.texto.contains("19 questões em branco"), "{}", v.texto);
        assert!(v.texto.contains("2 marcadas para revisar"), "{}", v.texto);
        assert_eq!(
            (v.confirmar, v.voltar),
            (ROTULO_CONFIRMAR_ENTREGA, ROTULO_VOLTAR_A_PROVA)
        );
        for i in 0..20 {
            p.responder(i, Letra::A, T0).unwrap();
        }
        let v = confirmacao_de_entrega(&p);
        assert!(
            v.texto.contains("Todas as questões têm resposta"),
            "{}",
            v.texto
        );
        let saida = confirmacao_de_saida();
        assert!(saida.texto.contains("A prova em andamento será perdida."));
        assert_eq!(saida.confirmar, ROTULO_CONFIRMAR_SAIDA);
    }
}
