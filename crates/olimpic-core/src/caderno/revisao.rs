//! A sessão de revisão do caderno de erros (metodologia 6.2, "refazer sem olhar"): a fila das páginas vencidas em
//! `hoje`, cada uma refeita com **uma** tentativa, e o resultado de cada uma aplicado à agenda. Só regras e textos; a
//! tela desenha a [`VisaoRevisao`] e traduz cliques em chamadas, e a data de hoje entra sempre de fora.
//!
//! # Decisões (conferidas pelos testes deste arquivo e de `tests/revisao_caderno.rs`)
//!
//! 1. **Fila:** [`SessaoDeRevisao::nova`] copia as páginas de [`CadernoErros::vencidas`] ordenadas por
//!    [`EntradaCaderno::proxima_revisao`] (a mais atrasada primeiro; empate: ordem de registro). A fila não muda
//!    enquanto a sessão existe. A tela passa só as páginas do aluno em foco (`CadernoErros::do_aluno`).
//! 2. **Gabarito da página:** [`gabarito_da_pagina`]. Página de aula: a pergunta da aula, com a resposta e os erros
//!    previstos dela. Página do banco ([`ID_DO_BANCO`]): a questão de mesmo id em qualquer lista, só se objetiva (a
//!    resposta vira múltipla escolha). Discursiva, aula que sumiu ou pergunta que mudou de id: sem gabarito.
//! 3. **Modos:** com gabarito, **automático**: alternativas ou campo numérico (as mesmas peças da aula,
//!    [`controles_da_resposta`]) e **uma** tentativa; entrada inválida (vazia, "abc", "1/0") não gasta a tentativa e
//!    mostra a mensagem de [`crate::avaliacao::ErroEntrada::mensagem`]. Sem gabarito, **autoavaliação**: a instrução e
//!    o botão "Ver a solução"; depois de ver, "Acertei sem consultar" e "Errei".
//! 4. **Resultado:** [`SessaoDeRevisao::responder`] (automático) e [`SessaoDeRevisao::marcar`] (autoavaliação, só
//!    depois de [`SessaoDeRevisao::ver_solucao`]) devolvem [`Revisada`]. Quem a aplica ao caderno é
//!    `Regencia::revisar` (que avisa que o caderno mudou); depois, [`SessaoDeRevisao::anotar`] acrescenta ao retorno a
//!    linha de [`linha_da_revisao`]. A sessão nunca muda o caderno sozinha.
//!    A regência só aplica a página que **ainda vence** em `hoje`: se ela já foi revista de passagem na aula (ou por
//!    outra sessão), `Regencia::revisar` devolve `None` e a agenda não anda duas vezes no mesmo dia.
//! 5. **Retorno ao aluno (linhas, nesta ordem):** automático: [`TITULO_CORRETO`] ou [`TITULO_ENCERRADA`], "Sua
//!    resposta: …", o diagnóstico (a fonte do "não previsto" é a da origem da página), "A resposta certa é …" (só
//!    errada), "Solução: …", "Ideia-chave: …" (se há) e a linha da revisão. Autoavaliação, depois de ver a solução:
//!    "Resposta certa: …", "Solução: …", "Ideia-chave: …"; depois de marcar, a linha da revisão.
//! 6. **Navegação:** [`SessaoDeRevisao::proxima`] só depois do resultado; depois da última a sessão termina e a visão
//!    mostra "Revisão concluída: {c} de {n} certas." em `linhas`. Fila vazia: [`VisaoRevisao::vazio`], com a data da
//!    próxima revisão se há página ativa com revisão futura.
//! 7. **Fora do escopo:** revisar antes do vencimento, escolher a página, guardar a sessão em andamento (cada resposta
//!    já grava a página; fechar a tela perde só a posição na fila).

use std::sync::Arc;

use super::{
    CadernoErros, ChaveCaderno, EntradaCaderno, ID_DO_BANCO, Revisao, linha_da_revisao,
    linhas_da_solucao,
};
use crate::aula::{AulaValida, ErroPrevisto, Resposta, erro_por_id};
use crate::avaliacao::{conferir, resposta_certa_de, texto_diagnostico_por};
use crate::banco::{Gabarito, ListaValida};
use crate::data::Data;
use crate::motor::atendimento::{
    BotaoAlternativa, EntradaAluno, ErroResposta, TITULO_CORRETO, TITULO_ENCERRADA, VisaoNumerica,
    controles_da_resposta, ler_entrada, linha_resposta_certa, linha_sua_resposta,
    mensagem_da_entrada,
};

/// Título da tela de revisão.
pub const TITULO_REVISAO: &str = "Revisão do caderno de erros";
/// Instrução do modo automático.
pub const INSTRUCAO_AUTOMATICA: &str = "Responda sem consultar: vale a 1ª tentativa.";
/// Instrução da autoavaliação.
pub const INSTRUCAO_AUTOAVALIACAO: &str = "Resolva no papel ou no rascunho, sem olhar a solução. Depois abra a solução e diga se acertou.";
/// Botão que abre a solução na autoavaliação.
pub const ROTULO_VER_SOLUCAO: &str = "Ver a solução";
/// Botão da autoavaliação: acertou sem consultar.
pub const ROTULO_ACERTEI: &str = "Acertei sem consultar";
/// Botão da autoavaliação: errou.
pub const ROTULO_ERREI: &str = "Errei";
/// Botão que segue para a próxima página.
pub const ROTULO_PROXIMA_QUESTAO: &str = "Próxima questão";
/// Botão que segue depois da última página.
pub const ROTULO_CONCLUIR_REVISAO: &str = "Concluir a revisão";
/// Texto da fila vazia.
pub const REVISAO_VAZIA: &str = "Nenhuma questão do caderno para revisar hoje.";

/// O que a conferência automática precisa saber de uma página: a resposta certa e os erros previstos (da aula ou da
/// questão do banco).
#[derive(Debug, Clone, PartialEq)]
pub struct GabaritoDaRevisao {
    pub resposta: Resposta,
    pub erros_previstos: Vec<ErroPrevisto>,
}

/// O gabarito conferível da página `e` (decisão 2): a pergunta da aula `e.aula_id` (`aula` a busca pelo id) ou a questão
/// objetiva de `banco`. `None` se não há como conferir (discursiva, aula ou pergunta que não existem mais).
pub fn gabarito_da_pagina(
    e: &EntradaCaderno,
    aula: impl Fn(&str) -> Option<Arc<AulaValida>>,
    banco: &[ListaValida],
) -> Option<GabaritoDaRevisao> {
    if e.aula_id == ID_DO_BANCO {
        let q = banco
            .iter()
            .flat_map(|l| &l.lista().questoes)
            .find(|q| q.id == e.pergunta_id)?;
        let Gabarito::Objetiva(mc) = &q.gabarito else {
            return None;
        };
        return Some(GabaritoDaRevisao {
            resposta: Resposta::MultiplaEscolha(mc.clone()),
            erros_previstos: q.erros_previstos.clone(),
        });
    }
    let valida = aula(&e.aula_id)?;
    let a = valida.aula();
    let (.., p) = a.perguntas().find(|(.., p)| p.id == e.pergunta_id)?;
    Some(GabaritoDaRevisao {
        resposta: p.resposta.clone(),
        erros_previstos: a.erros_previstos.clone(),
    })
}

/// O resultado de refazer uma página, ainda não aplicado ao caderno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revisada {
    pub chave: ChaveCaderno,
    pub acertou: bool,
}

/// O que o aluno pode pedir na tela de revisão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoDaRevisao {
    VerSolucao,
    Acertei,
    Errei,
    Proxima,
}

/// A tela de revisão, toda em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoRevisao {
    pub titulo: &'static str,
    /// "Questão 2 de 5"; `None` sem fila ou depois da última.
    pub progresso: Option<String>,
    /// O texto da fila vazia.
    pub vazio: Option<String>,
    /// "{aula} · revisão de +1 semana · prevista para 12/12/2026".
    pub cabecalho: Option<String>,
    pub instrucao: Option<&'static str>,
    pub enunciado: Option<String>,
    pub alternativas: Vec<BotaoAlternativa>,
    pub numerica: Option<VisaoNumerica>,
    pub mensagem_entrada: Option<String>,
    /// O retorno ao aluno (decisão 5) e, no fim, "Revisão concluída: …".
    pub linhas: Vec<String>,
    pub botoes: Vec<(AcaoDaRevisao, &'static str)>,
}

#[derive(Debug, Clone)]
struct Pagina {
    entrada: EntradaCaderno,
    gabarito: Option<GabaritoDaRevisao>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fase {
    /// Esperando a resposta (automático) ou a abertura da solução (autoavaliação).
    Aberta,
    /// Autoavaliação: a solução está à mostra e falta marcar.
    SolucaoVista,
    /// Há resultado; falta seguir.
    Resolvida,
}

/// A sessão de revisão: a fila e a posição nela.
#[derive(Debug, Clone)]
pub struct SessaoDeRevisao {
    fila: Vec<Pagina>,
    atual: usize,
    fase: Fase,
    certas: usize,
    /// A revisão futura mais próxima, para a fila vazia.
    proxima_data: Option<Data>,
    mensagem_entrada: Option<String>,
    linhas: Vec<String>,
    anotada: bool,
}

impl SessaoDeRevisao {
    /// A sessão das páginas vencidas em `hoje` (decisão 1); `gabarito` diz como conferir cada uma (veja
    /// [`gabarito_da_pagina`]).
    pub fn nova(
        caderno: &CadernoErros,
        hoje: Data,
        gabarito: impl Fn(&EntradaCaderno) -> Option<GabaritoDaRevisao>,
    ) -> SessaoDeRevisao {
        let mut vencidas: Vec<&EntradaCaderno> = caderno.vencidas(hoje).collect();
        vencidas.sort_by_key(|e| e.proxima_revisao());
        SessaoDeRevisao {
            fila: vencidas
                .into_iter()
                .map(|e| Pagina {
                    gabarito: gabarito(e),
                    entrada: e.clone(),
                })
                .collect(),
            atual: 0,
            fase: Fase::Aberta,
            certas: 0,
            proxima_data: caderno
                .ativas()
                .filter_map(EntradaCaderno::proxima_revisao)
                .min(),
            mensagem_entrada: None,
            linhas: Vec::new(),
            anotada: false,
        }
    }

    /// Quantas páginas a fila tem (fixo durante a sessão).
    pub fn total(&self) -> usize {
        self.fila.len()
    }

    /// Todas as páginas foram seguidas (ou a fila nasceu vazia).
    pub fn terminou(&self) -> bool {
        self.atual >= self.fila.len()
    }

    /// Quantas páginas foram refeitas certo até agora.
    pub fn certas(&self) -> usize {
        self.certas
    }

    fn pagina(&self) -> Option<&Pagina> {
        self.fila.get(self.atual)
    }

    /// A página atual é conferida pelo core (modo automático)?
    pub fn automatica(&self) -> bool {
        self.pagina().is_some_and(|p| p.gabarito.is_some())
    }

    /// Automático: confere a resposta (uma tentativa, decisão 3). Entrada inválida não gasta a tentativa.
    pub fn responder(&mut self, entrada: EntradaAluno) -> Result<Revisada, ErroResposta> {
        let pagina = self.fila.get(self.atual).ok_or(ErroResposta::SemPergunta)?;
        if self.fase == Fase::Resolvida {
            return Err(ErroResposta::Encerrada);
        }
        let gab = pagina.gabarito.as_ref().ok_or(ErroResposta::Descartada)?;
        let dada = ler_entrada(&gab.resposta, &entrada).inspect_err(|e| {
            if let Some(m) = mensagem_da_entrada(&entrada, e) {
                self.mensagem_entrada = Some(m);
            }
        })?;
        let c = conferir(&gab.resposta, &dada).map_err(|_| ErroResposta::Incompativel)?;
        let e = &pagina.entrada;
        let mut linhas = vec![
            if c.correta {
                TITULO_CORRETO
            } else {
                TITULO_ENCERRADA
            }
            .to_string(),
            linha_sua_resposta(&dada.texto_de(&gab.resposta)),
        ];
        if !c.correta {
            let erro = c.erro.and_then(|id| erro_por_id(&gab.erros_previstos, id));
            linhas.extend(texto_diagnostico_por(erro, e.origem.fonte()));
            linhas.push(linha_resposta_certa(&resposta_certa_de(&gab.resposta)));
        }
        linhas.extend(linhas_da_solucao(e));
        let revisada = Revisada {
            chave: e.chave(),
            acertou: c.correta,
        };
        self.mensagem_entrada = None;
        self.linhas = linhas;
        self.resolver(c.correta);
        Ok(revisada)
    }

    /// Autoavaliação: abre a solução. `false` se a página é conferida pelo core ou a solução já está aberta.
    pub fn ver_solucao(&mut self) -> bool {
        let Some(p) = self.pagina() else {
            return false;
        };
        if p.gabarito.is_some() || self.fase != Fase::Aberta {
            return false;
        }
        let e = &p.entrada;
        let mut linhas = vec![format!("Resposta certa: {}", e.resposta_certa)];
        linhas.extend(linhas_da_solucao(e));
        self.linhas = linhas;
        self.fase = Fase::SolucaoVista;
        true
    }

    /// Autoavaliação: o aluno diz se acertou sem consultar. `None` antes de ver a solução (ou depois de marcar).
    pub fn marcar(&mut self, acertou: bool) -> Option<Revisada> {
        if self.fase != Fase::SolucaoVista {
            return None;
        }
        let chave = self.pagina()?.entrada.chave();
        self.resolver(acertou);
        Some(Revisada { chave, acertou })
    }

    fn resolver(&mut self, acertou: bool) {
        self.fase = Fase::Resolvida;
        self.anotada = false;
        self.certas += usize::from(acertou);
    }

    /// Acrescenta ao retorno a linha do que a agenda fez (decisão 4), com o que `Regencia::revisar` devolveu. Só depois
    /// do resultado e uma vez só.
    pub fn anotar(&mut self, revisao: Option<Revisao>) {
        if self.fase != Fase::Resolvida || self.anotada {
            return;
        }
        if let Some(r) = revisao {
            self.linhas.push(linha_da_revisao(r));
            self.anotada = true;
        }
    }

    /// Segue para a próxima página; `false` antes do resultado ou com a sessão terminada.
    pub fn proxima(&mut self) -> bool {
        if self.fase != Fase::Resolvida || self.terminou() {
            return false;
        }
        self.atual += 1;
        self.fase = Fase::Aberta;
        self.mensagem_entrada = None;
        self.anotada = false;
        self.linhas = if self.terminou() {
            vec![format!(
                "Revisão concluída: {} de {} certas.",
                self.certas,
                self.fila.len()
            )]
        } else {
            Vec::new()
        };
        true
    }

    /// A tela, no estado de agora.
    pub fn visao(&self) -> VisaoRevisao {
        let mut v = VisaoRevisao {
            titulo: TITULO_REVISAO,
            progresso: None,
            vazio: None,
            cabecalho: None,
            instrucao: None,
            enunciado: None,
            alternativas: Vec::new(),
            numerica: None,
            mensagem_entrada: self.mensagem_entrada.clone(),
            linhas: self.linhas.clone(),
            botoes: Vec::new(),
        };
        let Some(p) = self.pagina() else {
            if self.fila.is_empty() {
                v.vazio = Some(match self.proxima_data {
                    Some(d) => format!("{REVISAO_VAZIA} Próxima revisão: {d}."),
                    None => REVISAO_VAZIA.to_string(),
                });
            }
            return v;
        };
        let e = &p.entrada;
        v.progresso = Some(format!("Questão {} de {}", self.atual + 1, self.fila.len()));
        let rotulo = e.rotulo_da_revisao();
        v.cabecalho = Some(match e.proxima_revisao() {
            Some(d) => format!(
                "{} · revisão de {rotulo} · prevista para {d}",
                e.aula_titulo
            ),
            None => e.aula_titulo.clone(),
        });
        v.enunciado = Some(e.enunciado.clone());
        if self.fase != Fase::Resolvida {
            v.instrucao = Some(if p.gabarito.is_some() {
                INSTRUCAO_AUTOMATICA
            } else {
                INSTRUCAO_AUTOAVALIACAO
            });
        }
        v.botoes = match (self.fase, &p.gabarito) {
            (Fase::Aberta, Some(gab)) => {
                (v.alternativas, v.numerica) = controles_da_resposta(&gab.resposta, &[]);
                Vec::new()
            }
            (Fase::Aberta, None) => vec![(AcaoDaRevisao::VerSolucao, ROTULO_VER_SOLUCAO)],
            (Fase::SolucaoVista, _) => vec![
                (AcaoDaRevisao::Acertei, ROTULO_ACERTEI),
                (AcaoDaRevisao::Errei, ROTULO_ERREI),
            ],
            (Fase::Resolvida, _) => vec![(
                AcaoDaRevisao::Proxima,
                if self.atual + 1 == self.fila.len() {
                    ROTULO_CONCLUIR_REVISAO
                } else {
                    ROTULO_PROXIMA_QUESTAO
                },
            )],
        };
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aula::Letra;
    use crate::caderno::NovoErro;
    use crate::teste_aux::{banco_minima, dia, minima};

    /// Uma página de aula (a pergunta `pergunta` da mínima) errada em `quando`.
    fn erro_da_aula(pergunta: &str) -> NovoErro {
        NovoErro {
            aluno: "Ana".into(),
            aula_id: minima().aula().id.clone(),
            aula_titulo: "Soma e diferença".into(),
            aula_topico: "Problemas-tipo".into(),
            pergunta_id: pergunta.into(),
            enunciado: format!("Enunciado de {pergunta}"),
            resposta_dada: "10".into(),
            resposta_certa: "12".into(),
            explicacao: "Tire a diferença e divida o resto por 2.".into(),
            ..Default::default()
        }
    }

    fn erro_do_banco(pergunta: &str) -> NovoErro {
        NovoErro {
            aluno: "Ana".into(),
            aula_id: ID_DO_BANCO.into(),
            aula_titulo: "Simulado".into(),
            aula_topico: "topico-a".into(),
            pergunta_id: pergunta.into(),
            enunciado: "Quanto é 6 + 6 × 7?".into(),
            resposta_dada: "B) 84".into(),
            resposta_certa: "A) 48".into(),
            explicacao: "Primeiro a multiplicação.".into(),
            origem: super::super::Origem::Simulado,
            ideia: Some("A multiplicação vem antes da soma.".into()),
            ..Default::default()
        }
    }

    fn da_minima(id: &str) -> Option<Arc<AulaValida>> {
        (id == minima().aula().id).then(minima)
    }

    fn gabarito(e: &EntradaCaderno) -> Option<GabaritoDaRevisao> {
        gabarito_da_pagina(e, da_minima, &[banco_minima()])
    }

    fn sessao(erros: Vec<(NovoErro, u8)>, hoje: Data) -> (SessaoDeRevisao, CadernoErros) {
        let mut c = CadernoErros::default();
        for (e, d) in erros {
            c.registrar_erro(e, dia(d));
        }
        (SessaoDeRevisao::nova(&c, hoje, gabarito), c)
    }

    fn entrada_da(c: &CadernoErros, pergunta: &str) -> EntradaCaderno {
        c.entradas()
            .iter()
            .find(|e| e.pergunta_id == pergunta)
            .cloned()
            .unwrap()
    }

    #[test]
    fn gabarito_de_pagina_de_aula() {
        let mut c = CadernoErros::default();
        c.registrar_erro(erro_da_aula("a1"), dia(5));
        let g = gabarito(&entrada_da(&c, "a1")).unwrap();
        let aula = minima();
        let (.., p) = aula
            .aula()
            .perguntas()
            .find(|(.., p)| p.id == "a1")
            .unwrap();
        assert_eq!(g.resposta, p.resposta);
        assert_eq!(g.erros_previstos, aula.aula().erros_previstos);
        assert!(g.erros_previstos.iter().any(|e| e.id == "e-soma-metade"));
    }

    #[test]
    fn gabarito_do_banco_objetiva() {
        let mut c = CadernoErros::default();
        c.registrar_erro(erro_do_banco("minima-q1"), dia(5));
        let g = gabarito(&entrada_da(&c, "minima-q1")).unwrap();
        let lista = banco_minima();
        let q = &lista.lista().questoes[0];
        let Gabarito::Objetiva(mc) = &q.gabarito else {
            panic!("a 1ª questão é objetiva")
        };
        assert_eq!(g.resposta, Resposta::MultiplaEscolha(mc.clone()));
        assert_eq!(g.erros_previstos, q.erros_previstos);
    }

    #[test]
    fn discursiva_e_aula_sumida_sem_gabarito() {
        let mut c = CadernoErros::default();
        c.registrar_erro(erro_do_banco("minima-q2"), dia(5));
        c.registrar_erro(erro_do_banco("nao-existe"), dia(5));
        c.registrar_erro(erro_da_aula("pergunta-que-sumiu"), dia(5));
        let mut outra_aula = erro_da_aula("a1");
        outra_aula.aula_id = "aula-que-sumiu".into();
        c.registrar_erro(outra_aula, dia(5));
        assert!(c.entradas().len() == 4);
        for e in c.entradas() {
            assert_eq!(gabarito(e), None, "{}", e.pergunta_id);
        }
    }

    #[test]
    fn fila_so_vencidas_da_mais_atrasada() {
        // Vencem em 02/12 (a1), 04/12 (v2) e 06/12 (v4): hoje, 05/12, só as duas primeiras.
        let (s, _) = sessao(
            vec![
                (erro_da_aula("v2"), 3),
                (erro_da_aula("a1"), 1),
                (erro_da_aula("v4"), 5),
            ],
            dia(5),
        );
        assert_eq!(s.total(), 2);
        let ids: Vec<&str> = s
            .fila
            .iter()
            .map(|p| p.entrada.pergunta_id.as_str())
            .collect();
        assert_eq!(ids, ["a1", "v2"]);
    }

    #[test]
    fn empate_fica_na_ordem_de_registro() {
        // As duas vencem em 03/12; "v2" foi registrada antes de "a1" (ordem que não é a alfabética).
        let (s, _) = sessao(
            vec![(erro_da_aula("v2"), 2), (erro_da_aula("a1"), 2)],
            dia(5),
        );
        let ids: Vec<&str> = s
            .fila
            .iter()
            .map(|p| p.entrada.pergunta_id.as_str())
            .collect();
        assert_eq!(ids, ["v2", "a1"]);
    }

    #[test]
    fn automatica_uma_tentativa() {
        let (mut s, _) = sessao(vec![(erro_da_aula("a1"), 5)], dia(6));
        assert!(s.automatica());
        let r = s.responder(EntradaAluno::Texto("10".into())).unwrap();
        assert!(!r.acertou);
        assert_eq!(r.chave.pergunta_id, "a1");
        assert_eq!(
            s.responder(EntradaAluno::Texto("12".into())),
            Err(ErroResposta::Encerrada)
        );
        assert_eq!(s.certas(), 0);
    }

    #[test]
    fn entrada_invalida_nao_gasta() {
        let (mut s, _) = sessao(vec![(erro_da_aula("a1"), 5)], dia(6));
        assert_eq!(
            s.responder(EntradaAluno::Texto("abc".into())),
            Err(ErroResposta::Entrada(
                crate::avaliacao::ErroEntrada::NaoENumero
            ))
        );
        let v = s.visao();
        assert_eq!(
            v.mensagem_entrada.as_deref(),
            Some("Não entendi “abc”. Escreva um número como 8, -3, 3/4 ou 0,75.")
        );
        assert!(v.numerica.is_some(), "o campo continua à espera");
        assert_eq!(
            s.responder(EntradaAluno::Letra(Letra::A)),
            Err(ErroResposta::Incompativel)
        );
        let r = s.responder(EntradaAluno::Texto("12".into())).unwrap();
        assert!(r.acertou);
        assert_eq!(s.visao().mensagem_entrada, None);
        assert_eq!(s.certas(), 1);
    }

    #[test]
    fn autoavaliacao_so_depois_da_solucao() {
        let (mut s, _) = sessao(vec![(erro_do_banco("minima-q2"), 5)], dia(6));
        assert!(!s.automatica());
        assert_eq!(s.marcar(true), None, "antes de ver a solução");
        assert_eq!(
            s.responder(EntradaAluno::Texto("12".into())),
            Err(ErroResposta::Descartada)
        );
        assert!(s.ver_solucao());
        assert!(!s.ver_solucao(), "já está aberta");
        let r = s.marcar(false).unwrap();
        assert!(!r.acertou);
        assert_eq!(r.chave.pergunta_id, "minima-q2");
        assert_eq!(s.marcar(true), None, "só uma marca por página");
    }

    #[test]
    fn retorno_textos_exatos_automatico() {
        let (mut s, _) = sessao(vec![(erro_do_banco("minima-q1"), 5)], dia(6));
        let v = s.visao();
        assert_eq!(
            v.instrucao,
            Some("Responda sem consultar: vale a 1ª tentativa.")
        );
        assert_eq!(v.alternativas.len(), 5);
        assert!(v.alternativas.iter().all(|b| b.habilitado));
        assert_eq!(v.numerica, None);
        assert!(v.botoes.is_empty());
        // "B" é a alternativa que revela o erro previsto `e-ordem`.
        s.responder(EntradaAluno::Letra(Letra::B)).unwrap();
        s.anotar(Some(Revisao {
            acertos_seguidos: 0,
            saiu: false,
        }));
        let v = s.visao();
        assert_eq!(
            v.linhas,
            [
                "Não foi desta vez.",
                "Sua resposta: B) 84",
                "Diagnóstico — Execução: Soma antes de multiplicar.",
                "Por quê: Lê a conta da esquerda para a direita.",
                "A resposta certa é A) 48.",
                "Solução: Primeiro a multiplicação.",
                "Ideia-chave: A multiplicação vem antes da soma.",
                "Revisão do caderno de erros: a contagem voltou a 0; nova revisão em +1 dia.",
            ]
        );
        assert_eq!(v.instrucao, None);
        assert_eq!(v.botoes, [(AcaoDaRevisao::Proxima, "Concluir a revisão")]);
        // Letra que não revela erro previsto: "não previsto pela questão" (origem simulado).
        let (mut s, _) = sessao(vec![(erro_do_banco("minima-q1"), 5)], dia(6));
        s.responder(EntradaAluno::Letra(Letra::C)).unwrap();
        assert_eq!(
            s.visao().linhas[2],
            "Diagnóstico: erro não previsto pela questão. Em que passo o raciocínio deixou de valer?"
        );
        // Acerto: sem diagnóstico nem "resposta certa".
        let (mut s, _) = sessao(vec![(erro_do_banco("minima-q1"), 5)], dia(6));
        s.responder(EntradaAluno::Letra(Letra::A)).unwrap();
        assert_eq!(
            s.visao().linhas,
            [
                "Correto!",
                "Sua resposta: A) 48",
                "Solução: Primeiro a multiplicação.",
                "Ideia-chave: A multiplicação vem antes da soma.",
            ]
        );
    }

    #[test]
    fn retorno_textos_exatos_autoavaliacao() {
        let (mut s, _) = sessao(vec![(erro_do_banco("minima-q2"), 5)], dia(6));
        let v = s.visao();
        assert_eq!(
            v.cabecalho.as_deref(),
            Some("Simulado · revisão de +1 dia · prevista para 06/12/2026")
        );
        assert_eq!(
            v.instrucao,
            Some(
                "Resolva no papel ou no rascunho, sem olhar a solução. Depois abra a solução e diga se acertou."
            )
        );
        assert_eq!(v.botoes, [(AcaoDaRevisao::VerSolucao, "Ver a solução")]);
        assert!(v.linhas.is_empty() && v.alternativas.is_empty() && v.numerica.is_none());
        s.ver_solucao();
        let v = s.visao();
        assert_eq!(
            v.linhas,
            [
                "Resposta certa: A) 48",
                "Solução: Primeiro a multiplicação.",
                "Ideia-chave: A multiplicação vem antes da soma.",
            ]
        );
        assert_eq!(
            v.botoes,
            [
                (AcaoDaRevisao::Acertei, "Acertei sem consultar"),
                (AcaoDaRevisao::Errei, "Errei"),
            ]
        );
        s.marcar(true).unwrap();
        s.anotar(Some(Revisao {
            acertos_seguidos: 1,
            saiu: false,
        }));
        let v = s.visao();
        assert_eq!(
            v.linhas.last().map(String::as_str),
            Some("Revisão do caderno de erros: 1 de 3 acertos seguidos.")
        );
        assert_eq!(v.linhas.len(), 4);
    }

    #[test]
    fn anotar_poe_a_linha_da_revisao() {
        let (mut s, _) = sessao(vec![(erro_da_aula("a1"), 5)], dia(6));
        let saiu = Some(Revisao {
            acertos_seguidos: 3,
            saiu: true,
        });
        s.anotar(saiu);
        assert!(s.visao().linhas.is_empty(), "antes do resultado não anota");
        s.responder(EntradaAluno::Texto("12".into())).unwrap();
        let n = s.visao().linhas.len();
        s.anotar(None);
        assert_eq!(s.visao().linhas.len(), n, "sem revisão não há linha");
        s.anotar(saiu);
        s.anotar(saiu);
        let linhas = s.visao().linhas;
        assert_eq!(linhas.len(), n + 1, "uma vez só");
        assert_eq!(
            linhas.last().map(String::as_str),
            Some("Esta questão saiu do caderno de erros (3 acertos seguidos).")
        );
    }

    #[test]
    fn navegacao_e_fim() {
        let (mut s, _) = sessao(
            vec![(erro_da_aula("a1"), 3), (erro_da_aula("v2"), 4)],
            dia(6),
        );
        assert!(!s.proxima(), "sem resultado não segue");
        assert_eq!(s.visao().progresso.as_deref(), Some("Questão 1 de 2"));
        s.responder(EntradaAluno::Texto("12".into())).unwrap();
        assert_eq!(
            s.visao().botoes,
            [(AcaoDaRevisao::Proxima, "Próxima questão")]
        );
        assert!(s.proxima());
        assert_eq!(s.visao().progresso.as_deref(), Some("Questão 2 de 2"));
        assert_eq!(s.visao().linhas, Vec::<String>::new());
        s.responder(EntradaAluno::Letra(Letra::E)).unwrap();
        assert!(!s.terminou());
        assert!(s.proxima());
        assert!(s.terminou());
        assert!(!s.proxima());
        let v = s.visao();
        assert_eq!(v.progresso, None);
        assert_eq!(v.enunciado, None);
        assert_eq!(v.vazio, None);
        assert_eq!(v.linhas, ["Revisão concluída: 2 de 2 certas."]);
        assert!(v.botoes.is_empty());
        assert_eq!(
            s.responder(EntradaAluno::Texto("12".into())),
            Err(ErroResposta::SemPergunta)
        );
    }

    #[test]
    fn fim_conta_so_as_certas() {
        let (mut s, _) = sessao(
            vec![(erro_da_aula("a1"), 3), (erro_do_banco("minima-q2"), 4)],
            dia(6),
        );
        s.responder(EntradaAluno::Texto("12".into())).unwrap();
        s.proxima();
        s.ver_solucao();
        s.marcar(false).unwrap();
        s.proxima();
        assert_eq!(s.visao().linhas, ["Revisão concluída: 1 de 2 certas."]);
    }

    #[test]
    fn vazia_com_proxima_data() {
        // Registrada em 05/12 → vence em 06/12.
        let (s, _) = sessao(vec![(erro_da_aula("a1"), 5)], dia(5));
        assert_eq!(s.total(), 0);
        let v = s.visao();
        assert_eq!(
            v.vazio.as_deref(),
            Some("Nenhuma questão do caderno para revisar hoje. Próxima revisão: 06/12/2026.")
        );
        assert_eq!(v.progresso, None);
        assert!(s.terminou());
        // Sem página ativa: só a frase.
        let vazio = SessaoDeRevisao::nova(&CadernoErros::default(), dia(5), gabarito);
        assert_eq!(
            vazio.visao().vazio.as_deref(),
            Some("Nenhuma questão do caderno para revisar hoje.")
        );
    }

    #[test]
    fn cabecalho_usa_o_rotulo_da_agenda() {
        let mut c = CadernoErros::default();
        c.registrar_erro(erro_da_aula("a1"), dia(1));
        let chave = entrada_da(&c, "a1").chave();
        c.registrar_revisao(&chave, true, dia(2));
        let s = SessaoDeRevisao::nova(&c, dia(9), gabarito);
        assert_eq!(
            s.visao().cabecalho.as_deref(),
            Some("Soma e diferença · revisão de +1 semana · prevista para 08/12/2026")
        );
    }
}
