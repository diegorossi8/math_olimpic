//! O progresso das aulas: uma [`AulaFeita`] por (aluno, aula), guardada em JSON versionado, e as consultas das regras
//! 2 a 5 do doc de [`crate::trilha`]. As consultas valem para os alunos que este progresso tem; para um aluno só, use
//! [`ProgressoDaTrilha::do_aluno`] (regra 8).

use serde::{Deserialize, Serialize};

use super::{AulaConcluida, SituacaoDaAula};
use crate::alunos::{self, Assinado, IdAluno, mesmo_dono};
use crate::curriculo::{MapaValido, Topico};
use crate::data::Data;
use crate::guardado::{self, ler_versionado};
use crate::motor::atendimento::Dominio;

/// A versão do arquivo guardado.
pub const VERSAO_PROGRESSO: u32 = 1;
/// A chave do progresso no armazenamento do navegador.
pub const CHAVE_PROGRESSO: &str = "olimpic.progresso-da-trilha.v1";
/// Onde o app guarda a cópia de um progresso que não deu para ler (nada se apaga).
pub const CHAVE_PROGRESSO_ILEGIVEL: &str = "olimpic.progresso-da-trilha.v1.ilegivel";

/// O que um aluno fez de uma aula.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AulaFeita {
    pub aluno: String,
    /// O id do aluno (regra R1). Registros `v1` antigos não o têm (regra R2); nada os reescreve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aluno_id: Option<IdAluno>,
    pub aula: String,
    /// Quantas vezes a aula foi feita (1ª vez e cada nova tentativa).
    pub tentativas: u32,
    /// O dia da última conclusão.
    pub ultima_em: Data,
    /// Acertos nos itens de saída da melhor conclusão.
    pub melhor_acertos: u32,
    /// Total de itens de saída dessa conclusão.
    pub total_saida: u32,
    /// O dia em que o domínio foi alcançado pela primeira vez; depois não muda nem some (regra 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominada_em: Option<Data>,
}

impl Assinado for AulaFeita {
    fn assinatura(&self) -> (Option<IdAluno>, &str) {
        (self.aluno_id, &self.aluno)
    }
}

/// O progresso de todas as aulas, na ordem em que cada (aluno, aula) apareceu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressoDaTrilha {
    aulas: Vec<AulaFeita>,
}

#[derive(Serialize)]
struct ArquivoGravado<'a> {
    versao: u32,
    aulas: &'a [AulaFeita],
}

#[derive(Deserialize)]
struct ArquivoLido {
    aulas: Vec<AulaFeita>,
}

/// O que se leu do guardado do progresso (a peça comum é [`crate::guardado::Leitura`]).
pub type Leitura = guardado::Leitura<ProgressoDaTrilha>;

/// Lê o progresso guardado (regra 9 de [`crate::motor::atendimento`]: o que não dá para ler nunca se apaga).
pub fn ler_guardado(texto: Option<&str>) -> Leitura {
    ler_versionado::<ArquivoLido>(texto, VERSAO_PROGRESSO, "progresso da trilha")
        .map(|a| ProgressoDaTrilha { aulas: a.aulas })
}

impl ProgressoDaTrilha {
    /// As aulas feitas, na ordem em que apareceram.
    pub fn aulas(&self) -> &[AulaFeita] {
        &self.aulas
    }

    /// O progresso só com as aulas de `aluno` (ver [`crate::alunos::dono_do_registro`]), na mesma ordem. É uma cópia:
    /// o progresso original não muda.
    pub fn do_aluno(&self, aluno: IdAluno) -> ProgressoDaTrilha {
        ProgressoDaTrilha {
            aulas: alunos::do_aluno(&self.aulas, aluno),
        }
    }

    /// O JSON guardado: `{"versao": 1, "aulas": [...]}`.
    pub fn para_json(&self) -> String {
        serde_json::to_string(&ArquivoGravado {
            versao: VERSAO_PROGRESSO,
            aulas: &self.aulas,
        })
        .expect("o progresso é serializável: só tem textos, números e datas")
    }

    /// Registra uma conclusão em `hoje` (regra 7 do doc de [`crate::trilha`]).
    pub fn registrar(&mut self, c: &AulaConcluida, hoje: Data) {
        let alcancou = c.dominio == Dominio::Alcancado;
        let Some(feita) = self
            .aulas
            .iter_mut()
            .find(|f| mesmo_dono(&**f, c) && f.aula == c.aula_id)
        else {
            self.aulas.push(AulaFeita {
                aluno: c.aluno.clone(),
                aluno_id: c.aluno_id,
                aula: c.aula_id.clone(),
                tentativas: 1,
                ultima_em: hoje,
                melhor_acertos: c.acertos,
                total_saida: c.total,
                dominada_em: alcancou.then_some(hoje),
            });
            return;
        };
        feita.tentativas += u32::from(c.nova_tentativa);
        feita.ultima_em = hoje;
        if c.acertos > feita.melhor_acertos || c.total != feita.total_saida {
            feita.melhor_acertos = c.acertos;
            feita.total_saida = c.total;
        }
        if alcancou && feita.dominada_em.is_none() {
            feita.dominada_em = Some(hoje);
        }
    }

    fn da_aula<'a>(&'a self, aula_id: &'a str) -> impl Iterator<Item = &'a AulaFeita> {
        self.aulas.iter().filter(move |f| f.aula == aula_id)
    }

    /// Regra 2: alguma conclusão da aula alcançou o domínio.
    pub fn aula_dominada(&self, aula_id: &str) -> bool {
        self.dominada_em(aula_id).is_some()
    }

    /// O dia mais antigo em que a aula foi dominada.
    pub fn dominada_em(&self, aula_id: &str) -> Option<Data> {
        self.da_aula(aula_id).filter_map(|f| f.dominada_em).min()
    }

    /// As tentativas da aula, somadas entre os alunos.
    pub fn tentativas(&self, aula_id: &str) -> u32 {
        self.da_aula(aula_id).map(|f| f.tentativas).sum()
    }

    /// O melhor resultado da aula nos itens de saída: `(acertos, total)` do maior número de acertos.
    pub fn melhor(&self, aula_id: &str) -> Option<(u32, u32)> {
        self.da_aula(aula_id)
            .fold(None, |melhor: Option<(u32, u32)>, f| match melhor {
                Some((acertos, _)) if acertos >= f.melhor_acertos => melhor,
                _ => Some((f.melhor_acertos, f.total_saida)),
            })
    }

    /// Regra 3: o tópico tem ao menos uma aula e todas estão dominadas.
    pub fn topico_dominado(&self, topico: &Topico) -> bool {
        !topico.aulas.is_empty() && topico.aulas.iter().all(|a| self.aula_dominada(a))
    }

    /// Os pré-requisitos do tópico que ainda não estão dominados, na ordem de `pre_requisitos`.
    pub(super) fn pre_requisitos_faltando(
        &self,
        mapa: &MapaValido,
        topico: &Topico,
    ) -> Vec<String> {
        topico
            .pre_requisitos
            .iter()
            .filter(|id| !mapa.topico(id).is_some_and(|t| self.topico_dominado(t)))
            .cloned()
            .collect()
    }

    /// Regra 4: a situação da aula; `None` se nenhum tópico do mapa a lista.
    pub fn situacao(&self, mapa: &MapaValido, aula_id: &str) -> Option<SituacaoDaAula> {
        let topico = mapa.topico_da_aula(aula_id)?;
        if let Some(em) = self.dominada_em(aula_id) {
            return Some(SituacaoDaAula::Dominada { em });
        }
        let falta = self.pre_requisitos_faltando(mapa, topico);
        if !falta.is_empty() {
            return Some(SituacaoDaAula::BloqueadaPorTopico { falta });
        }
        let anterior = topico
            .aulas
            .iter()
            .take_while(|a| a.as_str() != aula_id)
            .find(|a| !self.aula_dominada(a));
        if let Some(anterior) = anterior {
            return Some(SituacaoDaAula::BloqueadaPelaAnterior {
                anterior: anterior.clone(),
            });
        }
        Some(SituacaoDaAula::Liberada {
            tentativas: self.tentativas(aula_id),
            melhor: self.melhor(aula_id),
        })
    }

    /// Regra 5: a primeira aula, na ordem do curso, ainda não dominada.
    pub fn proxima_aula<'m>(&self, mapa: &'m MapaValido) -> Option<&'m str> {
        mapa.aulas_em_ordem()
            .into_iter()
            .map(|(_, aula)| aula)
            .find(|a| !self.aula_dominada(a))
    }

    /// Os tópicos dominados, na ordem de ensino.
    pub fn topicos_dominados<'m>(&self, mapa: &'m MapaValido) -> Vec<&'m Topico> {
        mapa.ordem_de_ensino()
            .into_iter()
            .filter(|t| self.topico_dominado(t))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::{concluida, dia};

    fn feita(p: &ProgressoDaTrilha) -> &AulaFeita {
        &p.aulas()[0]
    }

    #[test]
    fn primeira_conclusao_cria_com_uma_tentativa() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(5),
        );
        assert_eq!(p.aulas().len(), 1);
        let f = feita(&p);
        assert_eq!((f.tentativas, f.ultima_em), (1, dia(5)));
        assert_eq!((f.melhor_acertos, f.total_saida), (1, 3));
        assert_eq!(f.dominada_em, None);
        assert!(!p.aula_dominada("aula-a"));
    }

    #[test]
    fn nova_tentativa_falsa_nao_conta() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(5),
        );
        let mut c = concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado);
        c.nova_tentativa = false;
        p.registrar(&c, dia(6));
        assert_eq!((feita(&p).tentativas, feita(&p).ultima_em), (1, dia(6)));
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(7),
        );
        assert_eq!(feita(&p).tentativas, 2);
        assert_eq!(p.aulas().len(), 1);
    }

    #[test]
    fn melhor_resultado_so_sobe() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(5),
        );
        p.registrar(
            &concluida("Ana", "aula-a", 0, Dominio::NaoAlcancado),
            dia(6),
        );
        assert_eq!(p.melhor("aula-a"), Some((1, 3)));
        p.registrar(
            &concluida("Ana", "aula-a", 2, Dominio::NaoAlcancado),
            dia(7),
        );
        assert_eq!(p.melhor("aula-a"), Some((2, 3)));
        // Se o total dos itens de saída mudou, o resultado novo substitui o antigo.
        let mut c = concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado);
        c.total = 4;
        p.registrar(&c, dia(8));
        assert_eq!(p.melhor("aula-a"), Some((1, 4)));
        assert_eq!(p.melhor("outra"), None);
    }

    #[test]
    fn dominio_fica_na_primeira_vez_e_nao_some() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        p.registrar(
            &concluida("Ana", "aula-a", 0, Dominio::NaoAlcancado),
            dia(6),
        );
        p.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(7));
        assert_eq!(feita(&p).dominada_em, Some(dia(5)));
        assert_eq!(p.dominada_em("aula-a"), Some(dia(5)));
        assert!(p.aula_dominada("aula-a"));
    }

    #[test]
    fn do_aluno_separa_as_aulas() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(&concluida("Ana", "aula-a", 3, Dominio::Alcancado), dia(5));
        p.registrar(
            &concluida("Bruno", "aula-a", 1, Dominio::NaoAlcancado),
            dia(6),
        );
        let antes = p.para_json();
        assert!(
            p.aula_dominada("aula-a"),
            "o progresso inteiro diz dominada"
        );
        assert!(!p.do_aluno(IdAluno(2)).aula_dominada("aula-a"));
        assert!(p.do_aluno(IdAluno(1)).aula_dominada("aula-a"));
        assert_eq!(p.do_aluno(IdAluno(2)).aulas().len(), 1);
        assert!(p.do_aluno(IdAluno(3)).aulas().is_empty());
        assert_eq!(p.para_json(), antes);
    }

    #[test]
    fn registrar_junta_pelo_dono() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(5),
        );
        let mut nova = concluida("Marina", "aula-a", 3, Dominio::Alcancado);
        nova.aluno_id = Some(IdAluno(1));
        p.registrar(&nova, dia(6));
        assert_eq!(p.aulas().len(), 1);
        assert_eq!(p.aulas()[0].tentativas, 2);
        assert_eq!(p.aulas()[0].aluno, "Ana", "a assinatura antiga se mantém");
        assert_eq!(p.aulas()[0].aluno_id, None);
        assert!(!p.para_json().contains("aluno_id"));
    }

    #[test]
    fn soma_os_alunos() {
        let mut p = ProgressoDaTrilha::default();
        p.registrar(
            &concluida("Ana", "aula-a", 1, Dominio::NaoAlcancado),
            dia(5),
        );
        assert!(!p.aula_dominada("aula-a"));
        p.registrar(&concluida("Bruno", "aula-a", 3, Dominio::Alcancado), dia(6));
        assert_eq!(p.aulas().len(), 2);
        assert!(p.aula_dominada("aula-a"));
        assert_eq!(p.dominada_em("aula-a"), Some(dia(6)));
        assert_eq!(p.tentativas("aula-a"), 2);
        assert_eq!(p.melhor("aula-a"), Some((3, 3)));
    }

    const JSON: &str = r#"{"versao":1,"aulas":[{"aluno":"Ana","aula":"aula-a","tentativas":1,"ultima_em":"2026-12-05","melhor_acertos":2,"total_saida":3,"dominada_em":"2026-12-05"}]}"#;

    #[test]
    fn serde_ida_e_volta_com_json_literal() {
        let guardado::Leitura::Lido(p) = ler_guardado(Some(JSON)) else {
            panic!("o JSON da versão 1 tem de ser legível");
        };
        assert_eq!(p.dominada_em("aula-a"), Some(dia(5)));
        assert_eq!(p.melhor("aula-a"), Some((2, 3)));
        assert_eq!(p.para_json(), JSON);
        // Sem domínio, a chave `dominada_em` não aparece; e o JSON sem ela continua legível.
        let sem = JSON.replace(r#","dominada_em":"2026-12-05""#, "");
        let guardado::Leitura::Lido(p) = ler_guardado(Some(&sem)) else {
            panic!("dominada_em é opcional");
        };
        assert!(!p.aula_dominada("aula-a"));
        assert_eq!(p.para_json(), sem);
        assert!(!sem.contains("dominada_em"));
    }

    #[test]
    fn ilegivel_por_json_e_por_versao() {
        for texto in ["{", "", r#"{"versao": 1}"#] {
            assert!(
                matches!(
                    ler_guardado(Some(texto)),
                    guardado::Leitura::Ilegivel { .. }
                ),
                "{texto}"
            );
        }
        let guardado::Leitura::Ilegivel { motivo } =
            ler_guardado(Some(r#"{"versao": 2, "aulas": []}"#))
        else {
            panic!("a versão 2 não é legível");
        };
        assert_eq!(
            motivo,
            "versão 2 do progresso da trilha; este app lê a versão 1"
        );
    }

    #[test]
    fn ausente_e_vazio() {
        assert_eq!(ler_guardado(None), guardado::Leitura::Vazio);
        let vazio = ProgressoDaTrilha::default();
        assert_eq!(vazio.para_json(), r#"{"versao":1,"aulas":[]}"#);
        assert_eq!(
            ler_guardado(Some(&vazio.para_json())),
            guardado::Leitura::Lido(vazio)
        );
    }
}
