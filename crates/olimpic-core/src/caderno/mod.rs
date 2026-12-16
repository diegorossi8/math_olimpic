//! Caderno de erros (metodologia 6.2): uma entrada por (aluno, aula, pergunta), com agenda de revisões e saída do
//! ciclo depois de [`ACERTOS_PARA_SAIR`] acertos seguidos. Serializado em JSON versionado (o app o guarda no
//! navegador); a data de hoje entra sempre de fora.
//!
//! **Questões de prova e de treino** (o banco de problemas) entram pela mesma chave: `aula_id` é [`ID_DO_BANCO`] e
//! `pergunta_id` é o id da questão (único no banco inteiro; a mesma questão errada num simulado e depois num treino é a
//! **mesma página**, com mais uma ocorrência). As regras de quando uma questão entra, de quem assina a página e do que
//! vai em cada campo estão em [`provas`]. Os campos acrescentados para elas (`origem`, `ideia`, `outros_erros`) são
//! aditivos, com `#[serde(default)]`: os cadernos v1 já guardados continuam legíveis.
//!
//! **Diagnóstico:** `erro` é o erro principal da página (conta na contagem por tipo); `outros_erros` são os demais
//! erros que a questão revelou (aparecem na página, não mudam a contagem). Sem nenhum, a página é "não prevista":
//! "pela aula" se veio de aula, "pela questão" se veio de prova ou treino.
//!
//! **Revisão espaçada:** a sessão que refaz as páginas vencidas, sem olhar, está em [`revisao`].

mod provas;
pub mod revisao;

pub use provas::*;
pub use revisao::*;

use serde::{Deserialize, Serialize};

use crate::alunos::{self, Assinado, IdAluno};
use crate::aula::{ErroPrevisto, TipoErro, UsoPergunta};
use crate::avaliacao::{FonteDoErro, texto_diagnostico_por};
use crate::data::Data;

/// Dias até cada revisão, contados da base da agenda: +1 dia, +1 semana, +1 mês.
pub const REVISOES_DIAS: [u16; 3] = [1, 7, 30];
/// Como a agenda aparece para o aluno, na ordem de [`REVISOES_DIAS`].
pub const ROTULOS_REVISAO: [&str; 3] = ["+1 dia", "+1 semana", "+1 mês"];
/// Acertos seguidos nas revisões para a entrada sair do ciclo.
pub const ACERTOS_PARA_SAIR: u8 = 3;
/// Versão do formato guardado.
pub const VERSAO_CADERNO: u32 = 1;
/// Chave onde o app guarda o caderno (versionada).
pub const CHAVE_CADERNO: &str = "olimpic.caderno-de-erros.v1";
/// Chave onde o app guarda a cópia de um caderno que não conseguiu ler (nunca se apaga o dado do aluno).
pub const CHAVE_CADERNO_ILEGIVEL: &str = "olimpic.caderno-de-erros.v1.ilegivel";

/// Título da visão do caderno.
pub const TITULO_CADERNO: &str = "Caderno de erros";
/// Texto do caderno sem entradas ativas.
pub const CADERNO_VAZIO: &str = "Seu caderno de erros está vazio.";
/// Rótulo, na contagem por tipo, dos erros que a aula ou a questão não previu.
pub const ROTULO_NAO_PREVISTO: &str = "Não previsto";

/// De onde veio a página do caderno.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origem {
    /// Pergunta de uma aula.
    #[default]
    Aula,
    /// Questão de um simulado.
    Simulado,
    /// Questão de um treino.
    Treino,
}

impl Origem {
    /// Quem deixa de prever o erro quando a página não tem diagnóstico: a aula, ou a questão do banco.
    pub fn fonte(self) -> FonteDoErro {
        match self {
            Origem::Aula => FonteDoErro::Aula,
            Origem::Simulado | Origem::Treino => FonteDoErro::Questao,
        }
    }
}

/// Identifica uma entrada: o aluno (nome e id gravados), a aula e a pergunta. É a igualdade **exata** da assinatura da
/// página (ver a regra R3 em [`crate::alunos`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChaveCaderno {
    pub aluno: String,
    pub aluno_id: Option<IdAluno>,
    pub aula_id: String,
    pub pergunta_id: String,
}

/// Dados de um erro novo (cópias: a aula pode mudar depois).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NovoErro {
    pub aluno: String,
    /// O id do aluno (regra R1); `None` só nos testes e nos registros antigos.
    pub aluno_id: Option<IdAluno>,
    pub aula_id: String,
    pub aula_titulo: String,
    pub aula_topico: String,
    pub pergunta_id: String,
    /// O uso da pergunta na aula; questão de prova não tem.
    pub uso: Option<UsoPergunta>,
    pub enunciado: String,
    pub resposta_dada: String,
    pub resposta_certa: String,
    pub explicacao: String,
    /// `None` é um erro emergente (a aula ou a questão não o previu).
    pub erro: Option<ErroPrevisto>,
    pub origem: Origem,
    /// A ideia-chave da questão (as perguntas de aula não têm).
    pub ideia: Option<String>,
    /// Os outros erros previstos que a questão revelou, além de `erro`.
    pub outros_erros: Vec<ErroPrevisto>,
}

impl NovoErro {
    pub fn chave(&self) -> ChaveCaderno {
        ChaveCaderno {
            aluno: self.aluno.clone(),
            aluno_id: self.aluno_id,
            aula_id: self.aula_id.clone(),
            pergunta_id: self.pergunta_id.clone(),
        }
    }
}

/// Uma questão errada no caderno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntradaCaderno {
    pub aluno: String,
    /// O id do aluno que assinou a página (regra R1). Páginas `v1` antigas não o têm (regra R2); nada as reescreve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aluno_id: Option<IdAluno>,
    pub aula_id: String,
    pub aula_titulo: String,
    pub aula_topico: String,
    pub pergunta_id: String,
    /// Cadernos antigos sempre o gravaram; questão de prova não tem.
    #[serde(default)]
    pub uso: Option<UsoPergunta>,
    pub enunciado: String,
    pub resposta_dada: String,
    pub resposta_certa: String,
    pub explicacao: String,
    pub erro: Option<ErroPrevisto>,
    #[serde(default)]
    pub origem: Origem,
    #[serde(default)]
    pub ideia: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outros_erros: Vec<ErroPrevisto>,
    pub registrada_em: Data,
    /// De onde a agenda conta: o dia do último erro.
    pub base_agenda: Data,
    pub acertos_seguidos: u8,
    /// Quantas vezes errou (1 no primeiro erro).
    pub ocorrencias: u32,
    /// Quando saiu do ciclo de revisão; `None` enquanto está ativa.
    pub saiu_em: Option<Data>,
}

impl EntradaCaderno {
    /// É a página de `aluno` (por [`Assinado::dono`]) nesta questão (regra R3: uma página por aluno e questão).
    fn eh_pagina_de(&self, aluno: IdAluno, aula_id: &str, pergunta_id: &str) -> bool {
        self.dono() == aluno && self.aula_id == aula_id && self.pergunta_id == pergunta_id
    }

    pub fn chave(&self) -> ChaveCaderno {
        ChaveCaderno {
            aluno: self.aluno.clone(),
            aluno_id: self.aluno_id,
            aula_id: self.aula_id.clone(),
            pergunta_id: self.pergunta_id.clone(),
        }
    }

    pub fn ativa(&self) -> bool {
        self.saiu_em.is_none()
    }

    /// A próxima revisão: `base_agenda + REVISOES_DIAS[acertos_seguidos]`; `None` se a entrada saiu do ciclo.
    pub fn proxima_revisao(&self) -> Option<Data> {
        if !self.ativa() {
            return None;
        }
        let dias = REVISOES_DIAS.get(usize::from(self.acertos_seguidos))?;
        Some(self.base_agenda.mais_dias(*dias))
    }

    /// Como a próxima revisão aparece para o aluno ("+1 semana"); vazio se a entrada saiu do ciclo.
    pub fn rotulo_da_revisao(&self) -> &'static str {
        ROTULOS_REVISAO
            .get(usize::from(self.acertos_seguidos))
            .copied()
            .unwrap_or("")
    }

    /// Ativa e com a próxima revisão para hoje ou já passada: o predicado único de vencimento.
    fn vencida_em(&self, hoje: Data) -> bool {
        self.proxima_revisao().is_some_and(|d| d <= hoje)
    }

    fn tem_chave(&self, chave: &ChaveCaderno) -> bool {
        self.aluno == chave.aluno
            && self.aluno_id == chave.aluno_id
            && self.aula_id == chave.aula_id
            && self.pergunta_id == chave.pergunta_id
    }
}

impl Assinado for EntradaCaderno {
    fn assinatura(&self) -> (Option<IdAluno>, &str) {
        (self.aluno_id, &self.aluno)
    }
}

impl Assinado for NovoErro {
    fn assinatura(&self) -> (Option<IdAluno>, &str) {
        (self.aluno_id, &self.aluno)
    }
}

/// O resultado de uma revisão certa ou errada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revisao {
    pub acertos_seguidos: u8,
    /// A entrada saiu do ciclo nesta revisão.
    pub saiu: bool,
}

/// A linha que conta ao aluno o resultado de uma revisão (fonte única: a revisão de passagem da aula e a sessão de
/// revisão do caderno): "Revisão do caderno de erros: 1 de 3 acertos seguidos.", "Esta questão saiu do caderno de
/// erros (3 acertos seguidos)." ou, se errou (zero acertos seguidos), a volta da contagem.
pub fn linha_da_revisao(r: Revisao) -> String {
    if r.saiu {
        format!("Esta questão saiu do caderno de erros ({ACERTOS_PARA_SAIR} acertos seguidos).")
    } else if r.acertos_seguidos == 0 {
        format!(
            "Revisão do caderno de erros: a contagem voltou a 0; nova revisão em {}.",
            ROTULOS_REVISAO[0]
        )
    } else {
        format!(
            "Revisão do caderno de erros: {} de {ACERTOS_PARA_SAIR} acertos seguidos.",
            r.acertos_seguidos
        )
    }
}

/// O caderno: as entradas na ordem em que foram registradas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CadernoErros {
    entradas: Vec<EntradaCaderno>,
}

impl CadernoErros {
    pub fn entradas(&self) -> &[EntradaCaderno] {
        &self.entradas
    }

    pub fn buscar(&self, chave: &ChaveCaderno) -> Option<&EntradaCaderno> {
        self.entradas.iter().find(|e| e.tem_chave(chave))
    }

    /// As entradas que ainda estão no ciclo de revisão, na ordem de registro.
    pub fn ativas(&self) -> impl Iterator<Item = &EntradaCaderno> {
        self.entradas.iter().filter(|e| e.ativa())
    }

    pub fn quantidade_ativas(&self) -> usize {
        self.ativas().count()
    }

    /// O caderno só com as páginas de `aluno` (ver [`crate::alunos::dono_do_registro`]), na mesma ordem. É uma cópia:
    /// o caderno original não muda.
    pub fn do_aluno(&self, aluno: IdAluno) -> CadernoErros {
        CadernoErros {
            entradas: alunos::do_aluno(&self.entradas, aluno),
        }
    }

    /// A 1ª página de `aluno` para a questão (`aula_id`, `pergunta_id`), qualquer que seja a assinatura gravada nela
    /// (regra R3: uma página por aluno e questão).
    pub fn pagina_de(
        &self,
        aluno: IdAluno,
        aula_id: &str,
        pergunta_id: &str,
    ) -> Option<&EntradaCaderno> {
        self.entradas
            .iter()
            .find(|e| e.eh_pagina_de(aluno, aula_id, pergunta_id))
    }

    /// A entrada de `chave` está ativa e com a revisão para hoje ou já passada.
    pub fn vencida(&self, chave: &ChaveCaderno, hoje: Data) -> bool {
        self.buscar(chave).is_some_and(|e| e.vencida_em(hoje))
    }

    /// As ativas cuja próxima revisão é hoje ou já passou.
    pub fn vencidas(&self, hoje: Data) -> impl Iterator<Item = &EntradaCaderno> {
        self.entradas.iter().filter(move |e| e.vencida_em(hoje))
    }

    /// Registra um erro. Primeiro erro da pergunta: entrada nova, agendada para +1 dia (devolve `true`). Erro numa
    /// pergunta que já está no caderno: zera os acertos seguidos, reinicia a agenda hoje, conta mais uma ocorrência,
    /// guarda a resposta nova, o diagnóstico (`erro` e `outros_erros`), a origem e o título do último lugar onde
    /// errou e, se a entrada tinha saído, volta a ativá-la (devolve `false`).
    pub fn registrar_erro(&mut self, dados: NovoErro, hoje: Data) -> bool {
        let dono = dados.dono();
        if let Some(e) = self
            .entradas
            .iter_mut()
            .find(|e| e.eh_pagina_de(dono, &dados.aula_id, &dados.pergunta_id))
        {
            e.resposta_dada = dados.resposta_dada;
            e.erro = dados.erro;
            e.outros_erros = dados.outros_erros;
            e.origem = dados.origem;
            e.aula_titulo = dados.aula_titulo;
            e.acertos_seguidos = 0;
            e.base_agenda = hoje;
            e.ocorrencias += 1;
            e.saiu_em = None;
            return false;
        }
        self.entradas.push(EntradaCaderno {
            aluno: dados.aluno,
            aluno_id: dados.aluno_id,
            aula_id: dados.aula_id,
            aula_titulo: dados.aula_titulo,
            aula_topico: dados.aula_topico,
            pergunta_id: dados.pergunta_id,
            uso: dados.uso,
            enunciado: dados.enunciado,
            resposta_dada: dados.resposta_dada,
            resposta_certa: dados.resposta_certa,
            explicacao: dados.explicacao,
            erro: dados.erro,
            origem: dados.origem,
            ideia: dados.ideia,
            outros_erros: dados.outros_erros,
            registrada_em: hoje,
            base_agenda: hoje,
            acertos_seguidos: 0,
            ocorrencias: 1,
            saiu_em: None,
        });
        true
    }

    /// Registra o resultado de uma revisão. Certa: mais um acerto seguido, e ao chegar a [`ACERTOS_PARA_SAIR`] a
    /// entrada sai do ciclo (fica no caderno, fora da lista ativa). Errada: zera os acertos, reinicia a agenda hoje e
    /// conta mais uma ocorrência. `None` se a entrada não existe ou já saiu do ciclo.
    pub fn registrar_revisao(
        &mut self,
        chave: &ChaveCaderno,
        acertou: bool,
        hoje: Data,
    ) -> Option<Revisao> {
        let e = self
            .entradas
            .iter_mut()
            .find(|e| e.tem_chave(chave) && e.ativa())?;
        if acertou {
            e.acertos_seguidos += 1;
            if e.acertos_seguidos >= ACERTOS_PARA_SAIR {
                e.saiu_em = Some(hoje);
            }
        } else {
            e.acertos_seguidos = 0;
            e.base_agenda = hoje;
            e.ocorrencias += 1;
        }
        Some(Revisao {
            acertos_seguidos: e.acertos_seguidos,
            saiu: e.saiu_em.is_some(),
        })
    }

    /// Entradas ativas por tipo de erro, na ordem de [`TipoErro::TODOS`] e por fim os não previstos (`None`).
    pub fn contagem_por_tipo(&self) -> Vec<(Option<TipoErro>, usize)> {
        let conta = |tipo: Option<TipoErro>| {
            self.ativas()
                .filter(|e| e.erro.as_ref().map(|x| x.tipo) == tipo)
                .count()
        };
        TipoErro::TODOS
            .iter()
            .map(|t| Some(*t))
            .chain(std::iter::once(None))
            .map(|t| (t, conta(t)))
            .collect()
    }

    /// O JSON guardado: `{"versao": 1, "entradas": [...]}`.
    pub fn para_json(&self) -> String {
        serde_json::to_string(&ArquivoGravado {
            versao: VERSAO_CADERNO,
            entradas: &self.entradas,
        })
        .expect("o caderno é serializável: só tem textos, números e datas")
    }
}

#[derive(Serialize)]
struct ArquivoGravado<'a> {
    versao: u32,
    entradas: &'a [EntradaCaderno],
}

#[derive(Deserialize)]
struct ArquivoLido {
    entradas: Vec<EntradaCaderno>,
}

/// O que se leu do guardado do caderno (a peça comum é [`crate::guardado::Leitura`]).
pub type Leitura = crate::guardado::Leitura<CadernoErros>;

/// Lê o caderno guardado (regra 9 de [`crate::motor::atendimento`]).
pub fn ler_guardado(texto: Option<&str>) -> Leitura {
    crate::guardado::ler_versionado::<ArquivoLido>(texto, VERSAO_CADERNO, "caderno").map(|a| {
        CadernoErros {
            entradas: a.entradas,
        }
    })
}

/// Uma entrada pronta para desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemCaderno {
    pub cabecalho: String,
    pub linhas: Vec<String>,
}

/// A tela do caderno, toda em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoCaderno {
    pub titulo: &'static str,
    /// "{a} ativa(s) · {d} dominada(s)".
    pub resumo: String,
    /// "Conceito: 2", só dos tipos que aparecem.
    pub por_tipo: Vec<String>,
    /// O texto de caderno sem entradas ativas.
    pub vazio: Option<&'static str>,
    pub itens: Vec<ItemCaderno>,
}

/// "Solução: …" e, se há, "Ideia-chave: …" de uma página: no caderno e na sessão de revisão.
pub(crate) fn linhas_da_solucao(e: &EntradaCaderno) -> Vec<String> {
    let mut linhas = vec![format!("Solução: {}", e.explicacao)];
    if let Some(ideia) = &e.ideia {
        linhas.push(format!("Ideia-chave: {ideia}"));
    }
    linhas
}

fn item(e: &EntradaCaderno, hoje: Data, nome_do_aluno: &str) -> ItemCaderno {
    let cabecalho = format!(
        "{} · {} · {} · {}",
        nome_do_aluno, e.aula_titulo, e.aula_topico, e.registrada_em
    );
    let mut linhas = vec![
        format!("Enunciado: {}", e.enunciado),
        format!(
            "Sua resposta: {} · Resposta certa: {}",
            e.resposta_dada, e.resposta_certa
        ),
    ];
    let fonte = e.origem.fonte();
    linhas.extend(texto_diagnostico_por(e.erro.as_ref(), fonte));
    for outro in &e.outros_erros {
        linhas.extend(texto_diagnostico_por(Some(outro), fonte));
    }
    linhas.extend(linhas_da_solucao(e));
    if let Some(proxima) = e.proxima_revisao() {
        let rotulo = e.rotulo_da_revisao();
        let vencida = if hoje > proxima { " — vencida" } else { "" };
        linhas.push(format!(
            "Acertos seguidos: {} de {ACERTOS_PARA_SAIR} · próxima revisão: {proxima} ({rotulo}){vencida}",
            e.acertos_seguidos
        ));
    }
    ItemCaderno { cabecalho, linhas }
}

/// Monta a tela do caderno: as ativas, da revisão mais antiga para a mais nova (as vencidas vêm primeiro). O cabeçalho
/// de cada página mostra o **nome de hoje** do aluno (`nome_do_aluno`, regra R4) e não o nome gravado na página.
pub fn visao(caderno: &CadernoErros, hoje: Data, nome_do_aluno: &str) -> VisaoCaderno {
    let mut ativas: Vec<&EntradaCaderno> = caderno.ativas().collect();
    ativas.sort_by_key(|e| e.proxima_revisao());
    let dominadas = caderno.entradas().len() - ativas.len();
    let por_tipo = caderno
        .contagem_por_tipo()
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(tipo, n)| format!("{}: {n}", tipo.map_or(ROTULO_NAO_PREVISTO, TipoErro::nome)))
        .collect();
    VisaoCaderno {
        titulo: TITULO_CADERNO,
        resumo: format!("{} ativa(s) · {dominadas} dominada(s)", ativas.len()),
        por_tipo,
        vazio: ativas.is_empty().then_some(CADERNO_VAZIO),
        itens: ativas
            .into_iter()
            .map(|e| item(e, hoje, nome_do_aluno))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::dia;

    fn erro_previsto(tipo: TipoErro) -> ErroPrevisto {
        ErroPrevisto {
            id: "e-1".into(),
            tipo,
            descricao: "Divide a soma por 2".into(),
            origem: "Ignora a diferença".into(),
            reacao: "Testar 10 e 10".into(),
        }
    }

    fn erro_com_id(id: &str, tipo: TipoErro) -> ErroPrevisto {
        ErroPrevisto {
            id: id.into(),
            descricao: format!("Descrição de {id}"),
            origem: format!("Origem de {id}"),
            ..erro_previsto(tipo)
        }
    }

    /// Uma página de simulado com dois diagnósticos e a ideia-chave.
    fn novo_de_simulado(pergunta: &str) -> NovoErro {
        NovoErro {
            aluno: "Aluno".into(),
            aluno_id: None,
            aula_id: ID_DO_BANCO.into(),
            aula_titulo: "Simulado de teste".into(),
            aula_topico: "topico-a".into(),
            pergunta_id: pergunta.into(),
            uso: None,
            enunciado: "Quanto é o dobro de 6?".into(),
            resposta_dada: "a) 36".into(),
            resposta_certa: "a) 12".into(),
            explicacao: "6 × 2 = 12.".into(),
            erro: Some(erro_com_id("e-x", TipoErro::Conceito)),
            origem: Origem::Simulado,
            ideia: Some("Dobrar é multiplicar por 2.".into()),
            outros_erros: vec![erro_com_id("e-y", TipoErro::Estrategia)],
        }
    }

    fn chave_do_banco(pergunta: &str) -> ChaveCaderno {
        ChaveCaderno {
            aluno: "Aluno".into(),
            aluno_id: None,
            aula_id: ID_DO_BANCO.into(),
            pergunta_id: pergunta.into(),
        }
    }

    fn novo(pergunta: &str, erro: Option<ErroPrevisto>) -> NovoErro {
        NovoErro {
            aluno: "Ana".into(),
            aula_id: "aula-1".into(),
            aula_titulo: "Soma e diferença".into(),
            aula_topico: "Barras".into(),
            pergunta_id: pergunta.into(),
            uso: Some(UsoPergunta::Ancora),
            enunciado: "Qual é o maior?".into(),
            resposta_dada: "10".into(),
            resposta_certa: "12".into(),
            explicacao: "20 − 4 = 16.".into(),
            erro,
            ..Default::default()
        }
    }

    fn chave(pergunta: &str) -> ChaveCaderno {
        ChaveCaderno {
            aluno: "Ana".into(),
            aluno_id: None,
            aula_id: "aula-1".into(),
            pergunta_id: pergunta.into(),
        }
    }

    #[test]
    fn primeiro_erro_cria_e_agenda_mais_1_dia() {
        let mut c = CadernoErros::default();
        assert!(c.registrar_erro(novo("a1", Some(erro_previsto(TipoErro::Conceito))), dia(5)));
        let e = c.buscar(&chave("a1")).unwrap();
        assert_eq!(e.ocorrencias, 1);
        assert_eq!(e.acertos_seguidos, 0);
        assert_eq!(e.registrada_em, dia(5));
        assert_eq!(e.proxima_revisao(), Some(dia(6)));
        assert!(e.ativa());
        assert_eq!(c.quantidade_ativas(), 1);
        assert_eq!(c.vencidas(dia(5)).count(), 0);
        assert_eq!(c.vencidas(dia(6)).count(), 1);
    }

    #[test]
    fn agenda_1_7_30_a_partir_da_base() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", None), dia(5));
        let k = chave("a1");
        let proxima = |c: &CadernoErros| c.buscar(&k).unwrap().proxima_revisao();
        assert_eq!(proxima(&c), Some(dia(5).mais_dias(1)));
        c.registrar_revisao(&k, true, dia(6));
        assert_eq!(proxima(&c), Some(dia(5).mais_dias(7)));
        c.registrar_revisao(&k, true, dia(12));
        assert_eq!(proxima(&c), Some(dia(5).mais_dias(30)));
        assert_eq!(proxima(&c).unwrap().to_string(), "04/01/2027");
    }

    #[test]
    fn tres_acertos_seguidos_saem() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", None), dia(5));
        let k = chave("a1");
        assert_eq!(
            c.registrar_revisao(&k, true, dia(6)),
            Some(Revisao {
                acertos_seguidos: 1,
                saiu: false
            })
        );
        c.registrar_revisao(&k, true, dia(12));
        assert_eq!(
            c.registrar_revisao(&k, true, dia(20)),
            Some(Revisao {
                acertos_seguidos: 3,
                saiu: true
            })
        );
        let e = c.buscar(&k).unwrap();
        assert_eq!(e.saiu_em, Some(dia(20)));
        assert_eq!(e.proxima_revisao(), None);
        assert_eq!(c.quantidade_ativas(), 0);
        assert_eq!(c.entradas().len(), 1);
        // Fora do ciclo, não há mais revisão a registrar.
        assert_eq!(c.registrar_revisao(&k, true, dia(21)), None);
        assert_eq!(c.registrar_revisao(&chave("outra"), true, dia(21)), None);
    }

    #[test]
    fn erro_na_revisao_zera_e_reagenda() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", None), dia(5));
        let k = chave("a1");
        c.registrar_revisao(&k, true, dia(6));
        assert_eq!(
            c.registrar_revisao(&k, false, dia(12)),
            Some(Revisao {
                acertos_seguidos: 0,
                saiu: false
            })
        );
        let e = c.buscar(&k).unwrap();
        assert_eq!(e.acertos_seguidos, 0);
        assert_eq!(e.base_agenda, dia(12));
        assert_eq!(e.ocorrencias, 2);
        assert_eq!(e.registrada_em, dia(5));
        assert_eq!(e.proxima_revisao(), Some(dia(13)));
    }

    #[test]
    fn novo_erro_em_entrada_que_saiu_reativa() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", None), dia(5));
        let k = chave("a1");
        for d in [6, 12, 20] {
            c.registrar_revisao(&k, true, dia(d));
        }
        assert_eq!(c.quantidade_ativas(), 0);
        let mut de_novo = novo("a1", Some(erro_previsto(TipoErro::Execucao)));
        de_novo.resposta_dada = "24".into();
        assert!(!c.registrar_erro(de_novo, dia(25)));
        let e = c.buscar(&k).unwrap();
        assert!(e.ativa());
        assert_eq!(e.saiu_em, None);
        assert_eq!(e.acertos_seguidos, 0);
        assert_eq!(e.base_agenda, dia(25));
        assert_eq!(e.ocorrencias, 2);
        assert_eq!(e.resposta_dada, "24");
        assert_eq!(e.erro.as_ref().map(|x| x.tipo), Some(TipoErro::Execucao));
        assert_eq!(e.proxima_revisao(), Some(dia(26)));
    }

    #[test]
    fn nao_duplica_a_mesma_chave() {
        let mut c = CadernoErros::default();
        assert!(c.registrar_erro(novo("a1", None), dia(5)));
        assert!(!c.registrar_erro(novo("a1", None), dia(5)));
        assert!(c.registrar_erro(novo("a2", None), dia(5)));
        let mut outro_aluno = novo("a1", None);
        outro_aluno.aluno = "Bruno".into();
        assert!(c.registrar_erro(outro_aluno, dia(5)));
        assert_eq!(c.entradas().len(), 3);
        let ordem: Vec<&str> = c
            .entradas()
            .iter()
            .map(|e| e.pergunta_id.as_str())
            .collect();
        assert_eq!(ordem, ["a1", "a2", "a1"]);
    }

    #[test]
    fn serde_ida_e_volta() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", Some(erro_previsto(TipoErro::Conceito))), dia(5));
        c.registrar_erro(novo("a2", None), dia(5));
        c.registrar_revisao(&chave("a2"), true, dia(6));
        let json = c.para_json();
        assert!(json.starts_with(r#"{"versao":1,"entradas":["#), "{json}");
        assert!(json.contains(r#""registrada_em":"2026-12-05""#), "{json}");
        assert_eq!(ler_guardado(Some(&json)), Leitura::Lido(c));
        let vazio = CadernoErros::default();
        assert_eq!(ler_guardado(Some(&vazio.para_json())), Leitura::Lido(vazio));
    }

    #[test]
    fn ilegivel_por_json_e_por_versao() {
        for texto in [
            "{",
            "",
            "[]",
            r#"{"versao": 2, "entradas": []}"#,
            r#"{"versao": 1}"#,
            r#"{"versao": 1, "entradas": [{"aluno": "Ana"}]}"#,
        ] {
            assert!(
                matches!(ler_guardado(Some(texto)), Leitura::Ilegivel { .. }),
                "{texto}"
            );
        }
        let Leitura::Ilegivel { motivo } = ler_guardado(Some(r#"{"versao": 2, "entradas": []}"#))
        else {
            panic!("a versão 2 não é legível");
        };
        assert_eq!(motivo, "versão 2 do caderno; este app lê a versão 1");
    }

    #[test]
    fn ausente_e_vazio() {
        assert_eq!(ler_guardado(None), Leitura::Vazio);
    }

    #[test]
    fn contagem_por_tipo() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", Some(erro_previsto(TipoErro::Conceito))), dia(5));
        c.registrar_erro(novo("a2", Some(erro_previsto(TipoErro::Conceito))), dia(5));
        c.registrar_erro(novo("a3", Some(erro_previsto(TipoErro::Execucao))), dia(5));
        c.registrar_erro(novo("a4", None), dia(5));
        let conta = c.contagem_por_tipo();
        assert_eq!(conta.len(), 6);
        assert_eq!(
            conta,
            [
                (Some(TipoErro::Leitura), 0),
                (Some(TipoErro::Conceito), 2),
                (Some(TipoErro::Estrategia), 0),
                (Some(TipoErro::Execucao), 1),
                (Some(TipoErro::Verificacao), 0),
                (None, 1),
            ]
        );
        // Quem saiu do ciclo não conta.
        for d in [6, 12, 20] {
            c.registrar_revisao(&chave("a3"), true, dia(d));
        }
        assert_eq!(c.contagem_por_tipo()[3], (Some(TipoErro::Execucao), 0));
    }

    #[test]
    fn visao_textos_exatos() {
        let vazia = visao(&CadernoErros::default(), dia(5), "Ana");
        assert_eq!(vazia.titulo, "Caderno de erros");
        assert_eq!(vazia.resumo, "0 ativa(s) · 0 dominada(s)");
        assert_eq!(vazia.vazio, Some("Seu caderno de erros está vazio."));
        assert!(vazia.itens.is_empty() && vazia.por_tipo.is_empty());

        let mut c = CadernoErros::default();
        // a2 é a mais antiga (vencida em 06/12); a1 vence em 10/12.
        c.registrar_erro(novo("a1", Some(erro_previsto(TipoErro::Conceito))), dia(9));
        c.registrar_erro(novo("a2", None), dia(5));
        let v = visao(&c, dia(8), "Ana");
        assert_eq!(v.resumo, "2 ativa(s) · 0 dominada(s)");
        assert_eq!(v.vazio, None);
        assert_eq!(v.por_tipo, ["Conceito: 1", "Não previsto: 1"]);
        assert_eq!(v.itens.len(), 2);
        assert_eq!(
            v.itens[0],
            ItemCaderno {
                cabecalho: "Ana · Soma e diferença · Barras · 05/12/2026".into(),
                linhas: vec![
                    "Enunciado: Qual é o maior?".into(),
                    "Sua resposta: 10 · Resposta certa: 12".into(),
                    "Diagnóstico: erro não previsto pela aula. Em que passo o raciocínio deixou de valer?".into(),
                    "Solução: 20 − 4 = 16.".into(),
                    "Acertos seguidos: 0 de 3 · próxima revisão: 06/12/2026 (+1 dia) — vencida".into(),
                ],
            }
        );
        assert_eq!(
            v.itens[1].linhas[2..4],
            [
                "Diagnóstico — Conceito: Divide a soma por 2".to_string(),
                "Por quê: Ignora a diferença".to_string(),
            ]
        );
        assert_eq!(
            v.itens[1].linhas[5],
            "Acertos seguidos: 0 de 3 · próxima revisão: 10/12/2026 (+1 dia)"
        );
        // No dia do vencimento ainda não é "vencida".
        let hoje = visao(&c, dia(10), "Ana");
        assert!(!hoje.itens[1].linhas[5].ends_with("vencida"));
        assert!(hoje.itens[0].linhas[4].ends_with("vencida"));
        // Dominada: sai da lista e entra na contagem de dominadas.
        for d in [6, 12, 20] {
            c.registrar_revisao(&chave("a2"), true, dia(d));
        }
        let v = visao(&c, dia(21), "Ana");
        assert_eq!(v.resumo, "1 ativa(s) · 1 dominada(s)");
        assert_eq!(v.itens.len(), 1);
    }

    /// O JSON que o app gravava antes das provas: página de aula, sem `origem`, `ideia` nem `outros_erros`.
    const CADERNO_V1_ANTIGO: &str = r#"{"versao":1,"entradas":[{"aluno":"Ana","aula_id":"aula-1","aula_titulo":"Soma e diferença","aula_topico":"Barras","pergunta_id":"a1","uso":"ancora","enunciado":"Qual é o maior?","resposta_dada":"10","resposta_certa":"12","explicacao":"20 − 4 = 16.","erro":{"id":"e-1","tipo":"conceito","descricao":"Divide a soma por 2","origem":"Ignora a diferença","reacao":"Testar 10 e 10"},"registrada_em":"2026-12-05","base_agenda":"2026-12-05","acertos_seguidos":0,"ocorrencias":1,"saiu_em":null}]}"#;

    #[test]
    fn do_aluno_separa_as_paginas() {
        let mut c = CadernoErros::default();
        for (aluno, pergunta) in [
            ("Ana", "a1"),
            ("Bruno", "b1"),
            ("Ana", "a2"),
            ("Aluno", "x1"),
        ] {
            let mut dados = novo(pergunta, None);
            dados.aluno = aluno.into();
            assert!(c.registrar_erro(dados, dia(5)));
        }
        let antes = c.para_json();
        let quantas = |a: u8| c.do_aluno(IdAluno(a)).quantidade_ativas();
        assert_eq!((quantas(1), quantas(2), quantas(3)), (3, 1, 0));
        let ordem: Vec<String> = c
            .do_aluno(IdAluno(1))
            .entradas()
            .iter()
            .map(|e| e.pergunta_id.clone())
            .collect();
        assert_eq!(ordem, ["a1", "a2", "x1"]);
        // As páginas vencem amanhã de cada erro: no dia 10, a visão de Bruno conta só a dele.
        assert_eq!(c.vencidas(dia(10)).count(), 4);
        assert_eq!(c.do_aluno(IdAluno(2)).vencidas(dia(10)).count(), 1);
        assert_eq!(c.do_aluno(IdAluno(3)).vencidas(dia(10)).count(), 0);
        assert_eq!(c.para_json(), antes, "o caderno inteiro não muda");
    }

    #[test]
    fn pagina_nova_leva_o_id_e_a_antiga_nao() {
        let mut c = CadernoErros::default();
        let mut dados = novo("p1", None);
        dados.aluno = "Davi".into();
        dados.aluno_id = Some(IdAluno(4));
        c.registrar_erro(dados, dia(5));
        assert!(
            c.para_json().contains(r#""aluno_id":4"#),
            "{}",
            c.para_json()
        );
        let Leitura::Lido(antigo) = ler_guardado(Some(CADERNO_V1_ANTIGO)) else {
            panic!("o caderno v1 antigo deve ser legível");
        };
        assert_eq!(antigo.entradas()[0].aluno_id, None);
        assert!(!antigo.para_json().contains("aluno_id"));
        assert_eq!(antigo.para_json(), CADERNO_V1_ANTIGO.replace(r#""erro":{"id":"e-1","tipo":"conceito","descricao":"Divide a soma por 2","origem":"Ignora a diferença","reacao":"Testar 10 e 10"},"registrada_em""#, r#""erro":{"id":"e-1","tipo":"conceito","descricao":"Divide a soma por 2","origem":"Ignora a diferença","reacao":"Testar 10 e 10"},"origem":"aula","ideia":null,"registrada_em""#));
    }

    #[test]
    fn registrar_erro_junta_pelo_dono() {
        let Leitura::Lido(mut c) = ler_guardado(Some(CADERNO_V1_ANTIGO)) else {
            panic!("o caderno v1 antigo deve ser legível");
        };
        let mut dados = novo("a1", None);
        dados.aluno = "Marina".into();
        dados.aluno_id = Some(IdAluno(1));
        assert!(
            !c.registrar_erro(dados.clone(), dia(6)),
            "a página já existe"
        );
        assert_eq!(c.entradas().len(), 1);
        let e = &c.entradas()[0];
        assert_eq!(e.ocorrencias, 2);
        assert_eq!((e.aluno.as_str(), e.aluno_id), ("Ana", None));
        // Outro aluno (id 4) na mesma questão ganha a própria página, mesmo com o nome "Ana".
        dados.aluno = "Ana".into();
        dados.aluno_id = Some(IdAluno(4));
        assert!(c.registrar_erro(dados, dia(6)));
        assert_eq!(c.entradas().len(), 2);
        // A página achada por dono mantém a chave exata, e `pagina_de` a encontra.
        let achada = c.pagina_de(IdAluno(1), "aula-1", "a1").expect("de Ana");
        assert_eq!(achada.chave(), chave("a1"));
    }

    #[test]
    fn visao_mostra_o_nome_de_hoje() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo("a1", None), dia(5));
        let v = visao(&c, dia(8), "Marina");
        assert!(
            v.itens[0].cabecalho.starts_with("Marina · "),
            "{}",
            v.itens[0].cabecalho
        );
        assert_eq!(c.entradas()[0].aluno, "Ana");
    }

    #[test]
    fn le_caderno_v1_de_antes_das_provas() {
        let Leitura::Lido(c) = ler_guardado(Some(CADERNO_V1_ANTIGO)) else {
            panic!("o caderno v1 antigo deve ser legível");
        };
        let e = c.buscar(&chave("a1")).expect("a página de aula");
        assert_eq!(e.origem, Origem::Aula);
        assert_eq!(e.ideia, None);
        assert!(e.outros_erros.is_empty());
        assert_eq!(e.uso, Some(UsoPergunta::Ancora));
        assert_eq!(e.erro.as_ref().map(|x| x.tipo), Some(TipoErro::Conceito));
        // Regravado, a página de aula não escreve `outros_erros`; ler de novo dá a mesma coisa.
        let json = c.para_json();
        assert!(!json.contains("outros_erros"), "{json}");
        assert_eq!(ler_guardado(Some(&json)), Leitura::Lido(c));
    }

    #[test]
    fn serde_de_pagina_de_simulado() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo_de_simulado("sim-q1"), dia(5));
        c.registrar_erro(novo("a1", None), dia(5));
        let json = c.para_json();
        assert!(json.contains(r#""origem":"simulado""#), "{json}");
        assert!(json.contains(r#""outros_erros":[{"id":"e-y""#), "{json}");
        assert!(
            json.contains(r#""ideia":"Dobrar é multiplicar por 2.""#),
            "{json}"
        );
        assert_eq!(
            json.matches("outros_erros").count(),
            1,
            "só a página de prova"
        );
        assert_eq!(ler_guardado(Some(&json)), Leitura::Lido(c));
    }

    #[test]
    fn erro_de_novo_atualiza_origem_titulo_e_diagnosticos() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo_de_simulado("sim-q1"), dia(5));
        let mut treino = novo_de_simulado("sim-q1");
        treino.origem = Origem::Treino;
        treino.aula_titulo = "Treino — OPM — 6º e 7º anos".into();
        treino.erro = Some(erro_com_id("e-y", TipoErro::Estrategia));
        treino.outros_erros = Vec::new();
        assert!(!c.registrar_erro(treino, dia(9)));
        let e = c.buscar(&chave_do_banco("sim-q1")).unwrap();
        assert_eq!(e.origem, Origem::Treino);
        assert_eq!(e.aula_titulo, "Treino — OPM — 6º e 7º anos");
        assert_eq!(e.erro.as_ref().map(|x| x.id.as_str()), Some("e-y"));
        assert!(e.outros_erros.is_empty());
        assert_eq!(e.ocorrencias, 2);
        assert_eq!(e.base_agenda, dia(9));
        assert_eq!(c.entradas().len(), 1);
    }

    #[test]
    fn visao_de_pagina_de_prova() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo_de_simulado("sim-q1"), dia(5));
        let v = visao(&c, dia(5), "Aluno");
        assert_eq!(
            v.itens[0],
            ItemCaderno {
                cabecalho: "Aluno · Simulado de teste · topico-a · 05/12/2026".into(),
                linhas: vec![
                    "Enunciado: Quanto é o dobro de 6?".into(),
                    "Sua resposta: a) 36 · Resposta certa: a) 12".into(),
                    "Diagnóstico — Conceito: Descrição de e-x".into(),
                    "Por quê: Origem de e-x".into(),
                    "Diagnóstico — Estratégia: Descrição de e-y".into(),
                    "Por quê: Origem de e-y".into(),
                    "Solução: 6 × 2 = 12.".into(),
                    "Ideia-chave: Dobrar é multiplicar por 2.".into(),
                    "Acertos seguidos: 0 de 3 · próxima revisão: 06/12/2026 (+1 dia)".into(),
                ],
            }
        );
        // Sem erro previsto, a página de prova diz "pela questão"; a de aula continua "pela aula".
        let mut sem = novo_de_simulado("sim-q2");
        sem.erro = None;
        sem.outros_erros = Vec::new();
        c.registrar_erro(sem, dia(5));
        c.registrar_erro(novo("a1", None), dia(5));
        let v = visao(&c, dia(5), "Ana");
        assert_eq!(
            v.itens[1].linhas[2],
            "Diagnóstico: erro não previsto pela questão. Em que passo o raciocínio deixou de valer?"
        );
        assert_eq!(
            v.itens[2].linhas[2],
            "Diagnóstico: erro não previsto pela aula. Em que passo o raciocínio deixou de valer?"
        );
        assert!(
            v.itens[2]
                .linhas
                .iter()
                .all(|l| !l.starts_with("Ideia-chave"))
        );
    }

    #[test]
    fn contagem_por_tipo_conta_so_o_principal() {
        let mut c = CadernoErros::default();
        c.registrar_erro(novo_de_simulado("sim-q1"), dia(5));
        let conta = c.contagem_por_tipo();
        assert_eq!(conta[1], (Some(TipoErro::Conceito), 1));
        assert_eq!(
            conta[2],
            (Some(TipoErro::Estrategia), 0),
            "só o principal conta"
        );
        assert_eq!(visao(&c, dia(5), "Ana").por_tipo, ["Conceito: 1"]);
    }

    #[test]
    fn linha_da_revisao_tres_casos() {
        let r = |acertos_seguidos, saiu| Revisao {
            acertos_seguidos,
            saiu,
        };
        assert_eq!(
            linha_da_revisao(r(1, false)),
            "Revisão do caderno de erros: 1 de 3 acertos seguidos."
        );
        assert_eq!(
            linha_da_revisao(r(3, true)),
            "Esta questão saiu do caderno de erros (3 acertos seguidos)."
        );
        assert_eq!(
            linha_da_revisao(r(0, false)),
            "Revisão do caderno de erros: a contagem voltou a 0; nova revisão em +1 dia."
        );
    }
}
