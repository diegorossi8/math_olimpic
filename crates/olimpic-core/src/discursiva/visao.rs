//! Os textos e as visões da prova discursiva na sala de prova, todos em texto pronto para desenhar (a tela só pinta):
//! a folha com os campos de resposta final, a correção (conferência automática, solução comentada e autoavaliação
//! critério a critério), o resultado e as confirmações. As regras vêm da [`FolhaDiscursiva`] e do
//! [`ResultadoDiscursivo`]; nada de conta ou de texto de domínio mora na tela.

use super::folha::FolhaDiscursiva;
use super::resultado::{AVISO_AUTOAVALIACAO, SituacaoCriterio, texto_dos_pendentes};
use super::{Marca, ResultadoDiscursivo};
use crate::aula::Resposta;
use crate::avaliacao::{
    FonteDoErro, RespostaDada, dica_entrada, resposta_certa_de, texto_diagnostico_por,
};
use crate::banco::{Questao, TipoCriterio};
use crate::caderno::{questoes_para_o_caderno_discursiva, texto_do_caderno};
use crate::curriculo::MapaValido;
use crate::prova::tempo::{linhas_do_tempo, relogio_acabando};
use crate::prova::texto_do_tempo;
use crate::prova::visao::{
    CelulaGrade, EM_BRANCO, ItemResultado, ROTULO_CONFIRMAR_ENTREGA, ROTULO_VOLTAR_A_PROVA,
    VisaoConfirmacao, VisaoResultado, cabecalho_da_questao, linha_do_topico, linhas_da_solucao,
    pontos, quantas, rotulo_da_pausa, sua_resposta, texto_dos_pontos, titulo_da_questao,
    titulo_e_nota_do_resultado,
};
use crate::prova::{Situacao, nota};

/// Rótulo do campo de uma resposta final (o nó de acessibilidade é "Resposta final do item a").
pub const ROTULO_RESPOSTA_FINAL: &str = "Resposta final";
/// No lugar do campo, num item sem resposta final.
pub const SO_NO_PAPEL: &str = "Sem resposta final: a justificativa vai no papel.";
pub const ROTULO_VER_SOLUCAO: &str = "Ver a solução comentada";
pub const ROTULO_CUMPRI: &str = "Cumpri";
pub const ROTULO_NAO_CUMPRI: &str = "Não cumpri";
/// Na correção: pede a confirmação de conclusão.
pub const ROTULO_CONCLUIR: &str = "Concluir a correção";
/// Botão da confirmação de conclusão.
pub const ROTULO_CONFIRMAR_CONCLUSAO: &str = "Concluir";
/// Botão que descarta as confirmações da correção (o não destrutivo).
pub const ROTULO_VOLTAR_A_CORRECAO: &str = "Voltar à correção";
pub const AVISO_CORRECAO: &str =
    "Confira a sua solução com a solução comentada e marque, critério a critério, o que ela tem.";
/// Texto da confirmação de saída da correção.
pub const TEXTO_CONFIRMAR_SAIDA_CORRECAO: &str =
    "Sair sem concluir? A correção em andamento será perdida.";
/// Botão da confirmação de saída da correção.
pub const ROTULO_CONFIRMAR_SAIDA_CORRECAO: &str = "Sair sem concluir";
pub const TITULO_PONTOS_POR_TOPICO: &str = "Pontos por tópico";
/// A correção não tem mais critério sem marca.
pub const TODOS_MARCADOS: &str = "Todos os critérios foram marcados.";

/// O campo de resposta final de um item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCampo {
    /// O que está escrito.
    pub texto: String,
    /// A dica do campo vazio ("8, -3, 3/4 ou 0,75").
    pub dica: String,
    pub unidade: Option<String>,
    /// A mensagem do texto que não é número (a tela a mostra quando o campo não tem o foco).
    pub mensagem: Option<String>,
    /// "Resposta final do item a".
    pub rotulo_acessivel: String,
}

/// Um item na folha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoItemFolha {
    /// "a) · 19 pontos".
    pub titulo: String,
    pub enunciado: String,
    /// `None`: o item não tem resposta final (a tela escreve [`SO_NO_PAPEL`]).
    pub campo: Option<VisaoCampo>,
}

/// A folha da prova discursiva em andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoFolhaDiscursiva {
    /// "OBMEP Nível 1 — 2ª fase · Questão 3 de 6".
    pub cabecalho: String,
    /// O tempo que falta, "2:59:59".
    pub relogio: String,
    /// Faltam 5 minutos ou menos (e a prova não está pausada): o relógio avisa.
    pub relogio_acabando: bool,
    /// "Respostas finais: 8 de 17".
    pub contagem: String,
    pub grade: Vec<CelulaGrade>,
    /// "Questão 2 · 50 pontos".
    pub titulo_questao: String,
    pub enunciado: String,
    pub figura: Option<String>,
    pub itens: Vec<VisaoItemFolha>,
    /// "Pausar" ou "Continuar".
    pub rotulo_pausa: &'static str,
    pub pausada: bool,
    pub tem_anterior: bool,
    pub tem_proxima: bool,
}

/// Um critério de justificativa na correção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCriterio {
    /// "a) Mostra que … · 6 pontos: sem autoavaliação": a situação sempre em texto.
    pub texto: String,
    pub marca: Option<Marca>,
    /// "Cumpri o critério 2 do item a".
    pub rotulo_cumpri: String,
    /// "Não cumpri o critério 2 do item a".
    pub rotulo_nao_cumpri: String,
}

/// A correção de uma questão (depois de entregue).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCorrecao {
    /// "Correção — OBMEP Nível 1 — 2ª fase".
    pub titulo: String,
    pub aviso: &'static str,
    /// "Critérios sem autoavaliação: 12" ou [`TODOS_MARCADOS`].
    pub contagem: String,
    pub grade: Vec<CelulaGrade>,
    pub titulo_questao: String,
    pub enunciado: String,
    pub figura: Option<String>,
    /// Uma linha por item com resposta final: "a) Sua resposta: 12 · Resposta certa: 12 · cumprido: +4".
    pub conferencias: Vec<String>,
    /// O aluno abriu a solução desta questão.
    pub solucao_vista: bool,
    /// "Solução:", os passos e a ideia; vazia até ver a solução.
    pub solucao: Vec<String>,
    /// Os critérios de justificativa; vazia até ver a solução.
    pub criterios: Vec<VisaoCriterio>,
    pub tem_anterior: bool,
    pub tem_proxima: bool,
}

/// Os pontos que um critério deu, como o aluno os lê ([`texto_dos_pontos`]): "+4" se cumprido, "0" nos demais.
fn texto_dos_pontos_do_criterio(situacao: SituacaoCriterio, valor: u32) -> String {
    let levou = if situacao == SituacaoCriterio::Cumprido {
        valor
    } else {
        0
    };
    texto_dos_pontos(&nota::em_centesimos(i64::from(levou) * 100))
}

pub(crate) fn rubrica(questao: &Questao) -> &[crate::banco::Item] {
    questao.discursiva().map_or(&[], |d| d.itens.as_slice())
}

/// A resposta final de um item como o aluno a lê: o texto dado (com a unidade do `gabarito`) ou "em branco".
pub(crate) fn resposta_do_item(dada: Option<&RespostaDada>, gabarito: &Resposta) -> String {
    dada.map_or_else(|| EM_BRANCO.to_string(), |d| d.texto_de(gabarito))
}

/// O gabarito numérico do item: só ele tem campo de resposta final.
fn numerica(item: &crate::banco::Item) -> Option<&crate::aula::RespostaNumerica> {
    match &item.resposta {
        Some(Resposta::Numerica(n)) => Some(n),
        _ => None,
    }
}

/// A célula da grade da folha: "Questão 2: respostas finais 1 de 3" e o texto "2 1/3".
fn celula_da_folha(folha: &FolhaDiscursiva, q: usize, atual: bool) -> CelulaGrade {
    let prova = folha.prova();
    let itens = rubrica(&prova.questoes()[q]);
    let pedidas = itens.iter().filter(|i| i.resposta.is_some()).count();
    let dadas = itens
        .iter()
        .filter(|i| prova.resposta(q, &i.id).is_some())
        .count();
    let numero = q + 1;
    let (rotulo_acessivel, texto_visivel) = if pedidas == 0 {
        (
            format!("Questão {numero}: sem resposta final, só justificativa"),
            numero.to_string(),
        )
    } else if dadas == 0 {
        (
            format!("Questão {numero}: respostas finais 0 de {pedidas}"),
            numero.to_string(),
        )
    } else {
        (
            format!("Questão {numero}: respostas finais {dadas} de {pedidas}"),
            format!("{numero} {dadas}/{pedidas}"),
        )
    };
    CelulaGrade {
        numero,
        rotulo_acessivel,
        texto_visivel,
        situacao: if dadas > 0 {
            Situacao::Respondida
        } else {
            Situacao::EmBranco
        },
        atual,
    }
}

/// A célula da grade da correção: "Questão 2: 3 critérios sem autoavaliação" / "Questão 2: corrigida".
fn celula_da_correcao(folha: &FolhaDiscursiva, q: usize, atual: bool) -> CelulaGrade {
    let numero = q + 1;
    let pendentes = folha.pendentes_da_questao(q);
    let (rotulo_acessivel, texto_visivel, situacao) = if pendentes == 0 {
        (
            format!("Questão {numero}: corrigida"),
            format!("{numero} ok"),
            Situacao::Respondida,
        )
    } else {
        (
            format!(
                "Questão {numero}: {} sem autoavaliação",
                quantas(pendentes, "critério", "critérios")
            ),
            format!("{numero} ({pendentes})"),
            Situacao::EmBranco,
        )
    };
    CelulaGrade {
        numero,
        rotulo_acessivel,
        texto_visivel,
        situacao,
        atual,
    }
}

/// A folha da `folha` na questão `atual` (de 0), no instante `agora`.
pub(crate) fn visao_folha_discursiva(
    folha: &FolhaDiscursiva,
    atual: usize,
    agora: f64,
) -> VisaoFolhaDiscursiva {
    let prova = folha.prova();
    let total = prova.questoes().len();
    let questao = &prova.questoes()[atual];
    let itens = rubrica(questao)
        .iter()
        .enumerate()
        .map(|(j, item)| {
            let valor: u32 = item.criterios.iter().map(|c| c.pontos).sum();
            VisaoItemFolha {
                titulo: format!("{}) · {}", item.id, pontos(valor)),
                enunciado: item.enunciado.clone(),
                campo: numerica(item).map(|n| VisaoCampo {
                    texto: folha.texto(atual, j).to_string(),
                    dica: dica_entrada(),
                    unidade: n.unidade.clone().filter(|u| !u.trim().is_empty()),
                    mensagem: folha.mensagem(atual, j).map(str::to_string),
                    rotulo_acessivel: format!("{ROTULO_RESPOSTA_FINAL} do item {}", item.id),
                }),
            }
        })
        .collect();
    let pausada = folha.pausada();
    VisaoFolhaDiscursiva {
        cabecalho: cabecalho_da_questao(prova.estilo(), atual, total),
        relogio: texto_do_tempo(folha.restante(agora)),
        relogio_acabando: relogio_acabando(folha.restante(agora), pausada),
        contagem: format!(
            "Respostas finais: {} de {}",
            prova.respondidos(),
            prova.com_resposta_final()
        ),
        grade: (0..total)
            .map(|i| celula_da_folha(folha, i, i == atual))
            .collect(),
        titulo_questao: titulo_da_questao(atual, questao.valor),
        enunciado: questao.enunciado.clone(),
        figura: questao.figura.clone(),
        itens,
        rotulo_pausa: rotulo_da_pausa(pausada),
        pausada,
        tem_anterior: atual > 0,
        tem_proxima: atual + 1 < total,
    }
}

/// A correção da `folha` (entregue) na questão `atual` (de 0).
pub(crate) fn visao_correcao(folha: &FolhaDiscursiva, atual: usize) -> VisaoCorrecao {
    let prova = folha.prova();
    let total = prova.questoes().len();
    let questao = &prova.questoes()[atual];
    let mut conferencias = Vec::new();
    for item in rubrica(questao) {
        let (Some(gabarito), Some(conferida)) =
            (&item.resposta, prova.conferencia(atual, &item.id))
        else {
            continue;
        };
        let valor = item
            .criterios
            .iter()
            .find(|c| c.tipo == TipoCriterio::Resposta)
            .map_or(0, |c| c.pontos);
        let dada = resposta_do_item(prova.resposta(atual, &item.id), gabarito);
        conferencias.push(format!(
            "{}) {} · {}: {}",
            item.id,
            sua_resposta(&dada, &resposta_certa_de(gabarito)),
            conferida.situacao.rotulo(),
            texto_dos_pontos_do_criterio(conferida.situacao, valor)
        ));
    }
    let vista = prova.solucao_vista(atual);
    let criterios = if vista {
        folha
            .criterios_da_questao(atual)
            .iter()
            .map(|c| {
                let marca = prova.marca(atual, &c.criterio.id);
                let situacao = SituacaoCriterio::da_marca(marca);
                VisaoCriterio {
                    texto: format!(
                        "{}) {} · {}: {}",
                        c.item.id,
                        c.criterio.descricao,
                        pontos(c.criterio.pontos),
                        situacao.rotulo()
                    ),
                    marca,
                    rotulo_cumpri: format!(
                        "{ROTULO_CUMPRI} o critério {} do item {}",
                        c.numero, c.item.id
                    ),
                    rotulo_nao_cumpri: format!(
                        "{ROTULO_NAO_CUMPRI} o critério {} do item {}",
                        c.numero, c.item.id
                    ),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let pendentes = prova.pendentes();
    VisaoCorrecao {
        titulo: format!("Correção — {}", prova.estilo().formato().rotulo),
        aviso: AVISO_CORRECAO,
        contagem: if pendentes == 0 {
            TODOS_MARCADOS.to_string()
        } else {
            format!("Critérios sem autoavaliação: {pendentes}")
        },
        grade: (0..total)
            .map(|i| celula_da_correcao(folha, i, i == atual))
            .collect(),
        titulo_questao: titulo_da_questao(atual, questao.valor),
        enunciado: questao.enunciado.clone(),
        figura: questao.figura.clone(),
        conferencias,
        solucao_vista: vista,
        solucao: if vista {
            linhas_da_solucao(questao)
        } else {
            Vec::new()
        },
        criterios,
        tem_anterior: atual > 0,
        tem_proxima: atual + 1 < total,
    }
}

/// As linhas de uma questão aberta no resultado: a conferência de cada item, cada critério com a situação e os
/// pontos, o diagnóstico de cada erro revelado e a solução com a ideia.
fn linhas_da_questao(
    questao: &Questao,
    r: &super::ResultadoQuestaoDiscursiva,
    erros: &[super::ErroDaProva],
) -> Vec<String> {
    let mut linhas = Vec::new();
    for (item, resultado) in rubrica(questao).iter().zip(&r.itens) {
        if let Some(gabarito) = &item.resposta {
            let dada = resposta_do_item(resultado.resposta.as_ref(), gabarito);
            linhas.push(format!(
                "{}) {}",
                item.id,
                sua_resposta(&dada, &resposta_certa_de(gabarito))
            ));
        }
        for (criterio, c) in item.criterios.iter().zip(&resultado.criterios) {
            linhas.push(format!(
                "{}) {} · {}, {}",
                item.id,
                criterio.descricao,
                c.situacao.rotulo(),
                texto_dos_pontos_do_criterio(c.situacao, c.valor)
            ));
        }
    }
    for erro in erros.iter().filter(|e| e.questao == r.id) {
        linhas.extend(texto_diagnostico_por(
            questao.erro_previsto(&erro.erro),
            FonteDoErro::Questao,
        ));
    }
    linhas.extend(linhas_da_solucao(questao));
    linhas
}

/// O resultado da `folha` concluída. `aberto`: a questão (de 0) que o aluno abriu. `mapa` dá o nome dos tópicos.
pub(crate) fn visao_resultado_discursivo(
    folha: &FolhaDiscursiva,
    resultado: &ResultadoDiscursivo,
    aberto: Option<usize>,
    mapa: &MapaValido,
) -> VisaoResultado {
    let mut linhas = folha.encerramento().map_or_else(Vec::new, linhas_do_tempo);
    linhas.push(texto_do_caderno(
        questoes_para_o_caderno_discursiva(resultado).len(),
    ));
    linhas.push(AVISO_AUTOAVALIACAO.to_string());
    linhas.extend(texto_dos_pendentes(resultado.pendentes));
    let por_topico = resultado
        .por_topico()
        .iter()
        .map(|(topico, obtido, total)| linha_do_topico(mapa, topico, *obtido, *total))
        .collect();
    let erros = resultado.erros();
    let itens = resultado
        .questoes
        .iter()
        .enumerate()
        .zip(folha.prova().questoes())
        .map(|((i, r), questao)| ItemResultado {
            cabecalho: format!("Questão {} · {} de {}", i + 1, r.pontos, pontos(r.valor)),
            linhas: linhas_da_questao(questao, r, &erros),
            aberto: aberto == Some(i),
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
        titulo_por_topico: TITULO_PONTOS_POR_TOPICO,
        por_topico,
        itens,
    }
}

/// "Entregar a prova? 9 de 17 respostas finais em branco · 1 com texto que não é número (vale como em branco). ..."
pub(crate) fn confirmacao_de_entrega_discursiva(folha: &FolhaDiscursiva) -> VisaoConfirmacao {
    let prova = folha.prova();
    let pedidas = prova.com_resposta_final();
    let brancas = pedidas - prova.respondidos();
    let mut partes = vec![if brancas == 0 {
        "Todas as respostas finais foram digitadas".to_string()
    } else {
        format!("{brancas} de {pedidas} respostas finais em branco")
    }];
    match folha.invalidos() {
        0 => {}
        1 => partes.push("1 com texto que não é número (vale como em branco)".to_string()),
        n => partes.push(format!(
            "{n} com texto que não é número (valem como em branco)"
        )),
    }
    VisaoConfirmacao {
        texto: format!(
            "Entregar a prova? {}. Depois de entregue, você corrige a sua solução com a solução comentada.",
            partes.join(" · ")
        ),
        confirmar: ROTULO_CONFIRMAR_ENTREGA,
        voltar: ROTULO_VOLTAR_A_PROVA,
    }
}

/// "Concluir a correção? 3 critérios ficaram sem autoavaliação e valeram 0. ..."
pub(crate) fn confirmacao_de_conclusao(folha: &FolhaDiscursiva) -> VisaoConfirmacao {
    let situacao = texto_dos_pendentes(folha.prova().pendentes())
        .unwrap_or_else(|| TODOS_MARCADOS.to_string());
    VisaoConfirmacao {
        texto: format!(
            "Concluir a correção? {situacao} Depois de concluída, ela não pode ser mudada."
        ),
        confirmar: ROTULO_CONFIRMAR_CONCLUSAO,
        voltar: ROTULO_VOLTAR_A_CORRECAO,
    }
}

pub(crate) fn confirmacao_de_saida_da_correcao() -> VisaoConfirmacao {
    VisaoConfirmacao {
        texto: TEXTO_CONFIRMAR_SAIDA_CORRECAO.to_string(),
        confirmar: ROTULO_CONFIRMAR_SAIDA_CORRECAO,
        voltar: ROTULO_VOLTAR_A_CORRECAO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avaliacao::texto_diagnostico;
    use crate::banco::Estilo;
    use crate::catalogo::{banco, mapa_curricular};
    use crate::prova::nota::texto_da_nota;
    use crate::teste_aux::simulado_de_teste;
    use Marca::{Cumprido as Sim, NaoCumprido as Nao};

    const T0: f64 = 1000.0;

    fn folha() -> FolhaDiscursiva {
        FolhaDiscursiva::simulado(&simulado_de_teste(Estilo::ObmepF2), T0).expect("abre")
    }

    fn entregue() -> FolhaDiscursiva {
        let mut f = folha();
        f.entregar(T0 + 1.0).unwrap();
        f
    }

    #[test]
    fn folha_mostra_itens_campos_e_grade() {
        let mut f = folha();
        f.digitar(0, 0, "12", T0 + 1.0).unwrap();
        let v = visao_folha_discursiva(&f, 0, T0 + 61.0);
        assert_eq!(v.cabecalho, "OBMEP Nível 1 — 2ª fase · Questão 1 de 6");
        assert_eq!(v.relogio, texto_do_tempo(10800.0 - 61.0));
        assert_eq!(v.contagem, "Respostas finais: 1 de 6");
        assert_eq!(v.titulo_questao, "Questão 1 · 20 pontos");
        assert!(v.figura.is_some());
        assert_eq!(v.itens.len(), 2);
        assert_eq!(v.itens[0].titulo, "a) · 19 pontos");
        assert_eq!(v.itens[1].titulo, "b) · 1 ponto");
        let campo = v.itens[0].campo.as_ref().expect("o item a tem campo");
        assert_eq!(campo.texto, "12");
        assert_eq!(campo.dica, dica_entrada());
        assert_eq!(campo.rotulo_acessivel, "Resposta final do item a");
        assert_eq!(campo.unidade, None);
        assert!(v.itens[1].campo.is_none(), "o item b é só justificativa");
        assert_eq!(
            v.grade[0].rotulo_acessivel,
            "Questão 1: respostas finais 1 de 1"
        );
        assert_eq!(v.grade[0].texto_visivel, "1 1/1");
        assert_eq!(v.grade[0].situacao, Situacao::Respondida);
        assert!(v.grade[0].atual);
        assert_eq!(
            v.grade[1].rotulo_acessivel,
            "Questão 2: respostas finais 0 de 1"
        );
        assert_eq!(v.grade[1].texto_visivel, "2");
        assert_eq!(v.grade[1].situacao, Situacao::EmBranco);
        assert!(!v.grade[1].atual);
        assert!(!v.pausada && !v.tem_anterior && v.tem_proxima);
        assert_eq!(v.rotulo_pausa, "Pausar");
        // A mensagem do texto inválido vai ao campo.
        f.digitar(0, 0, "abc", T0 + 2.0).unwrap();
        let v = visao_folha_discursiva(&f, 0, T0 + 61.0);
        let campo = v.itens[0].campo.as_ref().unwrap();
        assert_eq!(
            campo.mensagem.as_deref(),
            Some(
                crate::avaliacao::ErroEntrada::NaoENumero
                    .mensagem("abc")
                    .as_str()
            )
        );
        assert_eq!(
            v.grade[0].situacao,
            Situacao::EmBranco,
            "o texto inválido não conta como resposta"
        );
        // Pausada.
        f.pausar(T0 + 3.0).unwrap();
        let v = visao_folha_discursiva(&f, 5, T0 + 700.0);
        assert!(v.pausada && v.tem_anterior && !v.tem_proxima);
        assert_eq!(v.rotulo_pausa, "Continuar");
        assert_eq!(v.relogio, texto_do_tempo(10800.0 - 3.0));
    }

    #[test]
    fn correcao_esconde_criterios_ate_ver_a_solucao() {
        let mut f = entregue();
        let v = visao_correcao(&f, 0);
        assert_eq!(v.titulo, "Correção — OBMEP Nível 1 — 2ª fase");
        assert_eq!(v.aviso, AVISO_CORRECAO);
        assert!(!v.solucao_vista && v.solucao.is_empty() && v.criterios.is_empty());
        assert_eq!(v.contagem, "Critérios sem autoavaliação: 12");
        assert_eq!(
            v.conferencias,
            ["a) Sua resposta: em branco · Resposta certa: 12 · em branco: 0"]
        );
        assert_eq!(
            v.grade[0].rotulo_acessivel,
            "Questão 1: 2 critérios sem autoavaliação"
        );
        assert_eq!(v.grade[0].texto_visivel, "1 (2)");
        f.ver_solucao(0).unwrap();
        let v = visao_correcao(&f, 0);
        assert!(v.solucao_vista);
        assert_eq!(v.solucao[0], "Solução:");
        assert_eq!(v.solucao[1], "1. O dobro de 6 é 6 × 2 = 12.");
        assert_eq!(
            v.solucao.last().unwrap(),
            "Ideia: Dobrar é multiplicar por 2."
        );
        assert_eq!(v.criterios.len(), 2);
        assert_eq!(
            v.criterios[0].rotulo_cumpri,
            "Cumpri o critério 1 do item a"
        );
        assert_eq!(
            v.criterios[1].rotulo_nao_cumpri,
            "Não cumpri o critério 1 do item b"
        );
        assert_eq!(v.criterios[0].marca, None);
    }

    #[test]
    fn criterio_diz_a_situacao_em_texto() {
        let mut f = entregue();
        f.ver_solucao(0).unwrap();
        let texto = |f: &FolhaDiscursiva, k: usize| visao_correcao(f, 0).criterios[k].texto.clone();
        assert_eq!(
            texto(&f, 0),
            "a) Mostra que 6 × 2 = 12. · 18 pontos: sem autoavaliação"
        );
        f.marcar(0, "a-conta", Sim).unwrap();
        assert_eq!(
            texto(&f, 0),
            "a) Mostra que 6 × 2 = 12. · 18 pontos: cumprido"
        );
        assert_eq!(visao_correcao(&f, 0).criterios[0].marca, Some(Sim));
        f.marcar(0, "a-conta", Nao).unwrap();
        assert_eq!(
            texto(&f, 0),
            "a) Mostra que 6 × 2 = 12. · 18 pontos: não cumprido"
        );
        assert_eq!(
            texto(&f, 1),
            "b) Explica que 2 × n é múltiplo de 2. · 1 ponto: sem autoavaliação"
        );
        f.marcar(0, "b-prova", Sim).unwrap();
        assert_eq!(
            visao_correcao(&f, 0).grade[0].rotulo_acessivel,
            "Questão 1: corrigida"
        );
        assert_eq!(visao_correcao(&f, 0).grade[0].texto_visivel, "1 ok");
    }

    /// O caso do plano da prova discursiva: respostas "12", "12", "36", "36", "", "12/1" e as marcas dele (nota 60 de 120).
    fn concluida_do_plano() -> FolhaDiscursiva {
        let mut f = folha();
        for (q, r) in ["12", "12", "36", "36", "", "12/1"].iter().enumerate() {
            f.digitar(q, 0, r, T0 + 1.0).unwrap();
        }
        f.entregar(T0 + 2.0).unwrap();
        for q in 0..6 {
            f.ver_solucao(q).unwrap();
        }
        for (q, c, m) in [
            (0, "a-conta", Sim),
            (0, "b-prova", Sim),
            (1, "a-conta", Nao),
            (1, "b-prova", Sim),
            (2, "a-conta", Sim),
            (3, "a-conta", Nao),
            (3, "b-prova", Nao),
            (5, "a-conta", Sim),
            (5, "b-prova", Sim),
        ] {
            f.marcar(q, c, m).unwrap();
        }
        f.concluir().unwrap();
        f
    }

    #[test]
    fn resultado_discursivo_com_numeros_fixos() {
        let f = concluida_do_plano();
        let r = f.prova().resultado().expect("concluída").clone();
        let v = visao_resultado_discursivo(&f, &r, Some(1), &mapa_curricular());
        assert_eq!(v.titulo, "Resultado — OBMEP Nível 1 — 2ª fase");
        assert_eq!(v.nota, "Nota: 60 de 120");
        assert_eq!(v.linhas[0], "Tempo usado: 0:00:02");
        assert!(v.linhas.contains(&AVISO_AUTOAVALIACAO.to_string()));
        assert!(
            v.linhas
                .contains(&"3 critérios ficaram sem autoavaliação e valeram 0.".to_string())
        );
        assert_eq!(v.titulo_por_topico, TITULO_PONTOS_POR_TOPICO);
        // topico-a nas questões 1, 3 e 5 (20 + 18 + 0 de 60); topico-b nas 2, 4 e 6 (2 + 0 + 20 de 60).
        assert_eq!(v.por_topico, ["topico-a: 38 de 60", "topico-b: 22 de 60"]);
        assert_eq!(v.itens.len(), 6);
        assert_eq!(v.itens[1].cabecalho, "Questão 2 · 2 de 20 pontos");
        assert!(v.itens[1].aberto && !v.itens[0].aberto);
        let linhas = &v.itens[1].linhas;
        assert!(linhas.contains(&"a) Sua resposta: 12 · Resposta certa: 12".to_string()));
        assert!(
            linhas.contains(&"a) Mostra que 6 × 2 = 12. · não cumprido, 0".to_string()),
            "{linhas:?}"
        );
        assert!(linhas.contains(&"a) Responde 12. · cumprido, +1".to_string()));
        // O erro `e-x` revelado pelo critério não cumprido da questão 2 e a solução com a ideia.
        let q2 = &f.prova().questoes()[1];
        for l in texto_diagnostico(q2.erro_previsto("e-x")) {
            assert!(linhas.contains(&l), "falta `{l}`");
        }
        assert!(linhas.contains(&"Solução:".to_string()));
        assert!(linhas.contains(&format!("Ideia: {}", q2.ideia)));
        // A questão 3 (resposta 36) mostra a conferência errada.
        assert!(
            v.itens[2]
                .linhas
                .contains(&"a) Sua resposta: 36 · Resposta certa: 12".to_string())
        );
        assert_eq!(texto_da_nota(&r.nota), "60");
    }

    #[test]
    fn confirmacoes_discursivas() {
        let mut f = folha();
        f.digitar(0, 0, "12", T0 + 1.0).unwrap();
        f.digitar(1, 0, "abc", T0 + 2.0).unwrap();
        let c = confirmacao_de_entrega_discursiva(&f);
        assert_eq!(
            c.texto,
            "Entregar a prova? 5 de 6 respostas finais em branco · 1 com texto que não é número (vale como em branco). Depois de entregue, você corrige a sua solução com a solução comentada."
        );
        assert_eq!(
            (c.confirmar, c.voltar),
            (ROTULO_CONFIRMAR_ENTREGA, ROTULO_VOLTAR_A_PROVA)
        );
        f.digitar(2, 0, "x", T0 + 3.0).unwrap();
        assert!(
            confirmacao_de_entrega_discursiva(&f)
                .texto
                .contains("2 com texto que não é número (valem como em branco)")
        );
        for q in 0..6 {
            f.digitar(q, 0, "12", T0 + 4.0).unwrap();
        }
        assert!(
            confirmacao_de_entrega_discursiva(&f)
                .texto
                .contains("Todas as respostas finais foram digitadas.")
        );
        f.entregar(T0 + 5.0).unwrap();
        let c = confirmacao_de_conclusao(&f);
        assert_eq!(
            c.texto,
            "Concluir a correção? 12 critérios ficaram sem autoavaliação e valeram 0. Depois de concluída, ela não pode ser mudada."
        );
        assert_eq!(
            (c.confirmar, c.voltar),
            (ROTULO_CONFIRMAR_CONCLUSAO, ROTULO_VOLTAR_A_CORRECAO)
        );
        for q in 0..6 {
            f.ver_solucao(q).unwrap();
            f.marcar(q, "a-conta", Sim).unwrap();
            f.marcar(q, "b-prova", Sim).unwrap();
        }
        assert!(confirmacao_de_conclusao(&f).texto.contains(TODOS_MARCADOS));
        assert_eq!(visao_correcao(&f, 0).contagem, TODOS_MARCADOS);
        let s = confirmacao_de_saida_da_correcao();
        assert_eq!(s.texto, TEXTO_CONFIRMAR_SAIDA_CORRECAO);
        assert_eq!(
            (s.confirmar, s.voltar),
            (ROTULO_CONFIRMAR_SAIDA_CORRECAO, ROTULO_VOLTAR_A_CORRECAO)
        );
    }

    #[test]
    fn nenhum_item_discursivo_do_banco_e_de_alternativas() {
        // A folha só desenha campo numérico: item com resposta de múltipla escolha viraria feature própria.
        let mut itens = 0;
        for lista in banco().iter() {
            for q in &lista.lista().questoes {
                for item in rubrica(q) {
                    itens += 1;
                    assert!(
                        !matches!(item.resposta, Some(Resposta::MultiplaEscolha(_))),
                        "{}: o item `{}` tem resposta de múltipla escolha",
                        q.id,
                        item.id
                    );
                }
            }
        }
        assert!(itens > 0, "o banco tem questões discursivas");
    }
}
