//! A trilha de estudo: a sequência das aulas pelo mapa curricular, o domínio por aula e por tópico e a aula da vez.
//! Só guarda e calcula; a tela de estudo (item 13, feature D) desenha a [`VisaoTrilha`].
//!
//! # Regras (fonte única; os planos e as telas só citam estes números)
//!
//! 1. **Ordem das aulas:** a dos tópicos em [`MapaValido::ordem_de_ensino`] e, dentro do tópico, a de `Topico::aulas`
//!    ([`MapaValido::aulas_em_ordem`]).
//! 2. **Aula dominada:** alguma conclusão dela com [`Dominio::Alcancado`]. O domínio **não se perde**: a retenção é
//!    cuidada pela revisão do caderno de erros.
//! 3. **Tópico dominado:** tem ao menos uma aula e todas as suas aulas estão dominadas. Tópico sem aula nunca é
//!    dominado (e, por isso, bloqueia os que dependem dele).
//! 4. **Aula liberada:** todos os pré-requisitos do tópico dela estão dominados **e** as aulas anteriores do mesmo
//!    tópico estão dominadas. Aula dominada continua escolhível (refazer): ver [`SituacaoDaAula`].
//! 5. **Próxima aula:** a 1ª aula, na ordem da regra 1, ainda não dominada. Pela regra 4 e pela validação do mapa
//!    (todo tópico vem depois dos seus pré-requisitos), ela está sempre liberada.
//! 6. **Aula da vez:** a escolhida pelo aluno na tela da trilha, senão a próxima. A escolha some quando aquela aula é
//!    concluída. Com tudo dominado não há aula da vez.
//! 7. **Conclusão:** quando o motor chega a `Concluida`, a regência entrega **uma** [`AulaConcluida`]. Voltar etapa e
//!    concluir de novo na mesma aula entrega outra, com `nova_tentativa = false`: não conta tentativa, mas pode dar o
//!    domínio a quem respondeu depois.
//! 8. **Por aluno:** cada consulta vale para **um** aluno. Os registros guardam o nome e o id do aluno
//!    e [`crate::alunos::dono_do_registro`] diz de quem é cada um (sem id, o nome de fora da turma padrão é de Ana). [`TrilhaDaTurma`]
//!    guarda o progresso de todos e a aula escolhida de cada um, e entrega a [`Trilha`] de cada aluno.
//!
//! Tempo e semente entram de fora: a data é o parâmetro `hoje`; nada aqui sorteia.
//!
//! # Formato guardado (versão 1)
//!
//! `{"versao": 1, "aulas": [...]}`. Cada aula é uma [`AulaFeita`], com campos em `snake_case`: `aluno`, `aula`,
//! `tentativas`, `ultima_em` (`aaaa-mm-dd`), `melhor_acertos`, `total_saida` e `dominada_em` (`aaaa-mm-dd`; ausente
//! enquanto a aula não foi dominada). Campo novo entra depois com `#[serde(default)]`, sem mudar a versão. Um arquivo
//! que não dá para ler (JSON quebrado ou de outra versão) **nunca é apagado**: ver [`crate::guardado`]. A escolha da
//! aula da vez **não** é guardada.

pub mod progresso;
pub mod tela;
pub mod turma;
pub mod visao;

pub use progresso::{
    AulaFeita, CHAVE_PROGRESSO, CHAVE_PROGRESSO_ILEGIVEL, Leitura, ProgressoDaTrilha,
    VERSAO_PROGRESSO, ler_guardado,
};
pub use tela::{
    Aba, ConteudoDoEstudo, ContextoDoEstudo, ItemDaBarra, TelaDeEstudo, VisaoTelaDeEstudo,
};
pub use turma::TrilhaDaTurma;
pub use visao::{
    AulaDaTrilha, BlocoDaTrilha, COMO_COMECAR, Progresso, SituacaoNaLista, TRILHA_CONCLUIDA,
    TopicoDaTrilha, VisaoTrilha, linha_da_proxima, linha_do_resumo, progresso_do_resumo, visao,
};

use crate::alunos::{Assinado, IdAluno};
use crate::curriculo::MapaValido;
use crate::data::Data;
use crate::motor::atendimento::Dominio;

/// O que a regência entrega quando a aula chega ao fim (regra 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AulaConcluida {
    pub aluno: String,
    /// O id do aluno (regra R1); `None` só nos testes e nos registros antigos.
    pub aluno_id: Option<IdAluno>,
    pub aula_id: String,
    /// Itens de saída certos.
    pub acertos: u32,
    /// Itens de saída da aula.
    pub total: u32,
    pub dominio: Dominio,
    /// `false` ao concluir de novo a mesma aula sem refazê-la (voltar etapa).
    pub nova_tentativa: bool,
}

impl Assinado for AulaConcluida {
    fn assinatura(&self) -> (Option<IdAluno>, &str) {
        (self.aluno_id, &self.aluno)
    }
}

/// Onde uma aula está na trilha (regra 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SituacaoDaAula {
    Dominada {
        em: Data,
    },
    Liberada {
        /// Tentativas somadas dos alunos.
        tentativas: u32,
        /// `(acertos, total)` do melhor resultado nos itens de saída.
        melhor: Option<(u32, u32)>,
    },
    BloqueadaPorTopico {
        /// Ids dos pré-requisitos do tópico ainda não dominados, na ordem do mapa.
        falta: Vec<String>,
    },
    BloqueadaPelaAnterior {
        /// A aula do mesmo tópico que falta dominar antes desta.
        anterior: String,
    },
}

impl SituacaoDaAula {
    /// Regra 4: o aluno pode escolher a aula se ela está dominada (refazer) ou liberada. Lugar único desta regra.
    pub fn escolhivel(&self) -> bool {
        matches!(self, Self::Dominada { .. } | Self::Liberada { .. })
    }
}

/// Por que a trilha recusou escolher uma aula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecusaDaTrilha {
    /// Nenhum tópico do mapa lista a aula.
    Inexistente,
    Bloqueada(SituacaoDaAula),
}

/// A trilha em uso: o progresso, a aula escolhida (regra 6) e se algo para guardar mudou.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trilha {
    progresso: ProgressoDaTrilha,
    escolhida: Option<String>,
    mudou: bool,
}

impl Trilha {
    pub fn nova(progresso: ProgressoDaTrilha) -> Self {
        Self {
            progresso,
            escolhida: None,
            mudou: false,
        }
    }

    pub fn progresso(&self) -> &ProgressoDaTrilha {
        &self.progresso
    }

    /// A mesma trilha com a escolha dada (quem monta a trilha de um aluno a partir da `TrilhaDaTurma`).
    pub(super) fn com_escolhida(self, escolhida: Option<String>) -> Trilha {
        Trilha { escolhida, ..self }
    }

    pub fn escolhida(&self) -> Option<&str> {
        self.escolhida.as_deref()
    }

    /// Escolhe a aula da vez: aceita aula liberada ou dominada (refazer); recusa a inexistente e a bloqueada. Não liga
    /// `mudou`: a escolha não é guardada.
    pub fn escolher(&mut self, mapa: &MapaValido, aula_id: &str) -> Result<(), RecusaDaTrilha> {
        match self.progresso.situacao(mapa, aula_id) {
            None => Err(RecusaDaTrilha::Inexistente),
            Some(s) if !s.escolhivel() => Err(RecusaDaTrilha::Bloqueada(s)),
            Some(_) => {
                self.escolhida = Some(aula_id.to_owned());
                Ok(())
            }
        }
    }

    /// Regra 6: a escolhida, senão a próxima aula.
    pub fn aula_da_vez<'a>(&'a self, mapa: &'a MapaValido) -> Option<&'a str> {
        self.escolhida
            .as_deref()
            .or_else(|| self.progresso.proxima_aula(mapa))
    }

    /// Registra a conclusão de uma aula: a escolha some se era esta aula.
    pub fn registrar(&mut self, c: &AulaConcluida, hoje: Data) {
        self.progresso.registrar(c, hoje);
        if !escolha_resiste(self.escolhida.as_deref(), c) {
            self.escolhida = None;
        }
        self.mudou = true;
    }

    /// Diz se o progresso mudou desde a última vez que perguntaram, e zera a pergunta (o app grava quando é `true`).
    pub fn tomar_mudou(&mut self) -> bool {
        std::mem::take(&mut self.mudou)
    }
}

/// A regra "a escolha some se era esta aula": diz se a aula `escolhida` (se há) continua escolhida depois de `c`.
/// Lugar único, usado por [`Trilha`] e por [`turma::TrilhaDaTurma`].
pub(super) fn escolha_resiste(escolhida: Option<&str>, c: &AulaConcluida) -> bool {
    escolhida != Some(c.aula_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::{concluida, dia, dominada, mapa_minimo};

    #[test]
    fn sem_progresso_so_a_aula_a_liberada() {
        let mapa = mapa_minimo();
        let p = ProgressoDaTrilha::default();
        assert_eq!(
            p.situacao(&mapa, "aula-a"),
            Some(SituacaoDaAula::Liberada {
                tentativas: 0,
                melhor: None
            })
        );
        assert_eq!(p.proxima_aula(&mapa), Some("aula-a"));
        assert_eq!(p.situacao(&mapa, "nao-existe"), None);
    }

    #[test]
    fn topico_sem_aula_nunca_dominado_e_bloqueia() {
        let mapa = mapa_minimo();
        let mut p = ProgressoDaTrilha::default();
        p.registrar(&dominada("Ana", "aula-a"), dia(5));
        let (a, b) = (
            mapa.topico("topico-a").unwrap(),
            mapa.topico("topico-b").unwrap(),
        );
        assert!(p.topico_dominado(a));
        assert!(!p.topico_dominado(b));
        assert_eq!(p.topicos_dominados(&mapa), vec![a]);
        assert_eq!(p.proxima_aula(&mapa), None);
    }

    #[test]
    fn escolher_recusa_inexistente_e_bloqueada() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        assert_eq!(
            t.escolher(&mapa, "nao-existe"),
            Err(RecusaDaTrilha::Inexistente)
        );
        assert_eq!(t.escolhida(), None);
        // Uma aula bloqueada por tópico, montada num mapa em que `aula-a` depende do tópico sem aula.
        let mut dados = mapa.mapa().clone();
        dados.topicos[0].pre_requisitos = vec!["topico-b".into()];
        dados.topicos[1].pre_requisitos.clear();
        dados.blocos[0].topicos = vec!["topico-b".into(), "topico-a".into()];
        let mapa = MapaValido::novo(dados).expect("mapa com a ordem trocada");
        assert_eq!(
            t.escolher(&mapa, "aula-a"),
            Err(RecusaDaTrilha::Bloqueada(
                SituacaoDaAula::BloqueadaPorTopico {
                    falta: vec!["topico-b".into()]
                }
            ))
        );
        assert_eq!(t.escolhida(), None);
    }

    #[test]
    fn escolha_vale_ate_concluir_aquela_aula() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        t.escolher(&mapa, "aula-a").expect("liberada");
        assert_eq!(t.aula_da_vez(&mapa), Some("aula-a"));
        // Dominada continua escolhível; concluir outra aula mantém a escolha.
        t.registrar(&dominada("Ana", "outra-aula"), dia(5));
        assert_eq!(t.escolhida(), Some("aula-a"));
        t.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(6),
        );
        assert_eq!(t.escolhida(), None);
        assert_eq!(t.aula_da_vez(&mapa), Some("aula-a"));
        t.registrar(&dominada("Ana", "aula-a"), dia(7));
        assert_eq!(t.aula_da_vez(&mapa), None);
        t.escolher(&mapa, "aula-a").expect("dominada é escolhível");
        assert_eq!(t.aula_da_vez(&mapa), Some("aula-a"));
    }

    #[test]
    fn registrar_liga_mudou_e_escolher_nao() {
        let mapa = mapa_minimo();
        let mut t = Trilha::default();
        t.escolher(&mapa, "aula-a").unwrap();
        assert!(!t.tomar_mudou());
        t.registrar(&dominada("Ana", "aula-a"), dia(5));
        assert!(t.tomar_mudou());
        assert!(!t.tomar_mudou());
    }

    /// A fixture mínima com uma 2ª aula no tópico A.
    fn mapa_com_duas_aulas() -> MapaValido {
        let mut dados = mapa_minimo().mapa().clone();
        dados.topicos[0].aulas.push("aula-a2".into());
        MapaValido::novo(dados).expect("tópico A com duas aulas")
    }

    #[test]
    fn escolher_recusa_a_aula_que_espera_a_anterior() {
        let mapa = mapa_com_duas_aulas();
        let mut t = Trilha::default();
        assert_eq!(
            t.escolher(&mapa, "aula-a2"),
            Err(RecusaDaTrilha::Bloqueada(
                SituacaoDaAula::BloqueadaPelaAnterior {
                    anterior: "aula-a".into()
                }
            ))
        );
        assert_eq!(t.escolhida(), None);
        t.registrar(&dominada("Ana", "aula-a"), dia(5));
        assert_eq!(t.escolher(&mapa, "aula-a2"), Ok(()));
    }

    #[test]
    fn so_dominada_e_liberada_sao_escolhiveis() {
        let em = dia(5);
        assert!(SituacaoDaAula::Dominada { em }.escolhivel());
        assert!(
            SituacaoDaAula::Liberada {
                tentativas: 0,
                melhor: None
            }
            .escolhivel()
        );
        assert!(!SituacaoDaAula::BloqueadaPorTopico { falta: vec![] }.escolhivel());
        assert!(
            !SituacaoDaAula::BloqueadaPelaAnterior {
                anterior: "x".into()
            }
            .escolhivel()
        );
    }

    #[test]
    fn pelo_mesmo_topico_a_aula_seguinte_espera_a_anterior() {
        let mapa = mapa_com_duas_aulas();
        let mut p = ProgressoDaTrilha::default();
        assert_eq!(
            p.situacao(&mapa, "aula-a2"),
            Some(SituacaoDaAula::BloqueadaPelaAnterior {
                anterior: "aula-a".into()
            })
        );
        p.registrar(&dominada("Ana", "aula-a"), dia(5));
        assert!(matches!(
            p.situacao(&mapa, "aula-a2"),
            Some(SituacaoDaAula::Liberada { .. })
        ));
        assert_eq!(p.proxima_aula(&mapa), Some("aula-a2"));
    }
}
