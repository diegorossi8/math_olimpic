//! A trilha da turma: o progresso de **todos** os alunos (o que se grava) e a aula escolhida de **cada** um (regra 8
//! do doc de [`crate::trilha`]). Quem consulta pede a [`Trilha`] de um aluno com [`TrilhaDaTurma::do_aluno`]: as
//! consultas de [`Trilha`] e de [`crate::trilha::visao`] seguem como são, só que sobre os dados de um aluno.

use std::collections::BTreeMap;

use super::{AulaConcluida, ProgressoDaTrilha, RecusaDaTrilha, Trilha, escolha_resiste};
use crate::alunos::{Assinado, IdAluno};
use crate::curriculo::MapaValido;
use crate::data::Data;

/// O progresso de todos os alunos, a aula escolhida de cada um e se algo para guardar mudou.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TrilhaDaTurma {
    progresso: ProgressoDaTrilha,
    escolhidas: BTreeMap<IdAluno, String>,
    mudou: bool,
}

impl TrilhaDaTurma {
    pub fn nova(progresso: ProgressoDaTrilha) -> Self {
        Self {
            progresso,
            escolhidas: BTreeMap::new(),
            mudou: false,
        }
    }

    /// O progresso de todos os alunos (é o que o app grava).
    pub fn progresso(&self) -> &ProgressoDaTrilha {
        &self.progresso
    }

    /// A trilha de `aluno`: o progresso dele e a aula que ele escolheu.
    pub fn do_aluno(&self, aluno: IdAluno) -> Trilha {
        Trilha::nova(self.progresso.do_aluno(aluno))
            .com_escolhida(self.escolhidas.get(&aluno).cloned())
    }

    /// Escolhe a aula da vez de `aluno` (regra F5): quem julga é a trilha dele, então uma aula que só outro aluno
    /// liberou é recusada. Não liga `mudou`: a escolha não é guardada.
    pub fn escolher(
        &mut self,
        mapa: &MapaValido,
        aluno: IdAluno,
        aula_id: &str,
    ) -> Result<(), RecusaDaTrilha> {
        self.do_aluno(aluno).escolher(mapa, aula_id)?;
        self.escolhidas.insert(aluno, aula_id.to_owned());
        Ok(())
    }

    /// A aula da vez de `aluno` (regra 6 de [`crate::trilha`]): a escolhida por ele, senão a próxima dele.
    pub fn aula_da_vez(&self, mapa: &MapaValido, aluno: IdAluno) -> Option<String> {
        self.do_aluno(aluno).aula_da_vez(mapa).map(str::to_owned)
    }

    /// Registra a conclusão no progresso de todos e limpa só a escolha do dono dela, se era esta aula.
    pub fn registrar(&mut self, c: &AulaConcluida, hoje: Data) {
        self.progresso.registrar(c, hoje);
        let dono = c.dono();
        if !escolha_resiste(self.escolhidas.get(&dono).map(String::as_str), c) {
            self.escolhidas.remove(&dono);
        }
        self.mudou = true;
    }

    /// Diz se o progresso mudou desde a última vez que perguntaram, e zera a pergunta (o app grava quando é `true`).
    pub fn tomar_mudou(&mut self) -> bool {
        std::mem::take(&mut self.mudou)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::atendimento::Dominio;
    use crate::teste_aux::{concluida, dia, dominada, mapa_minimo};
    use crate::trilha::SituacaoDaAula;

    const ANA: IdAluno = IdAluno(1);
    const BRUNO: IdAluno = IdAluno(2);

    #[test]
    fn cada_aluno_tem_a_sua_aula_da_vez() {
        let mapa = mapa_minimo();
        let mut t = TrilhaDaTurma::default();
        t.registrar(&dominada("Ana", "aula-a"), dia(5));
        assert_eq!(t.aula_da_vez(&mapa, ANA), None);
        assert_eq!(t.aula_da_vez(&mapa, BRUNO).as_deref(), Some("aula-a"));
    }

    #[test]
    fn escolha_e_por_aluno() {
        let mapa = mapa_minimo();
        let mut t = TrilhaDaTurma::default();
        t.registrar(&dominada("Ana", "aula-a"), dia(5));
        // Ana dominou tudo: refazer é escolhível para ela; para Bruno a aula está liberada.
        t.escolher(&mapa, BRUNO, "aula-a").expect("liberada");
        assert_eq!(t.aula_da_vez(&mapa, BRUNO).as_deref(), Some("aula-a"));
        assert_eq!(t.aula_da_vez(&mapa, ANA), None, "a de Ana não muda");
        assert_eq!(t.do_aluno(ANA).escolhida(), None);
        assert_eq!(t.do_aluno(BRUNO).escolhida(), Some("aula-a"));

        // Uma aula que só Ana liberou: Bruno não tem a anterior dominada, e a recusa vem da trilha dele.
        let mut dados = mapa_minimo().mapa().clone();
        dados.topicos[0].aulas.push("aula-a2".into());
        let mapa = MapaValido::novo(dados).expect("tópico A com duas aulas");
        assert_eq!(t.escolher(&mapa, ANA, "aula-a2"), Ok(()));
        assert_eq!(
            t.escolher(&mapa, BRUNO, "aula-a2"),
            Err(RecusaDaTrilha::Bloqueada(
                SituacaoDaAula::BloqueadaPelaAnterior {
                    anterior: "aula-a".into()
                }
            ))
        );
        assert_eq!(
            t.do_aluno(BRUNO).escolhida(),
            Some("aula-a"),
            "a de Bruno não mudou"
        );
    }

    #[test]
    fn registrar_limpa_so_a_escolha_do_dono() {
        let mapa = mapa_minimo();
        let mut t = TrilhaDaTurma::default();
        t.escolher(&mapa, ANA, "aula-a").unwrap();
        t.escolher(&mapa, BRUNO, "aula-a").unwrap();
        t.registrar(
            &concluida("Bruno", "aula-a", 1, Dominio::NaoAlcancado),
            dia(6),
        );
        assert_eq!(t.do_aluno(BRUNO).escolhida(), None);
        assert_eq!(t.do_aluno(ANA).escolhida(), Some("aula-a"));
    }

    #[test]
    fn registro_sem_aluno_conta_para_ana() {
        let mapa = mapa_minimo();
        let mut t = TrilhaDaTurma::default();
        t.registrar(&dominada("Aluno", "aula-a"), dia(5));
        assert!(t.do_aluno(ANA).progresso().aula_dominada("aula-a"));
        assert!(!t.do_aluno(BRUNO).progresso().aula_dominada("aula-a"));
        assert_eq!(t.aula_da_vez(&mapa, ANA), None);
        assert_eq!(t.aula_da_vez(&mapa, BRUNO).as_deref(), Some("aula-a"));
        assert_eq!(
            t.progresso().aulas()[0].aluno,
            "Aluno",
            "o nome gravado não muda"
        );
    }

    #[test]
    fn mudou_so_ao_registrar() {
        let mapa = mapa_minimo();
        let mut t = TrilhaDaTurma::default();
        t.escolher(&mapa, BRUNO, "aula-a").unwrap();
        assert!(!t.tomar_mudou());
        t.registrar(&dominada("Ana", "aula-a"), dia(5));
        assert!(t.tomar_mudou());
        assert!(!t.tomar_mudou());
    }
}
