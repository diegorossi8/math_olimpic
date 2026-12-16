//! O cadastro da turma (item 16): quem são os alunos, com id estável, nome e cor. Pura: sem UI e sem relógio.
//!
//! # Regras (fonte única; os planos e as telas só citam estes números)
//!
//! - **C1:** de 1 a [`MAX_ALUNOS`] alunos ativos, na ordem de cadastro, cada um com id estável. `proximo_id` só cresce,
//!   e o id de um removido nunca volta.
//! - **C2:** sem guardado, a turma é [`alunos_padrao`], com `proximo_id = 4`.
//! - **C3:** o nome é normalizado (tira os espaços das pontas e junta os espaços seguidos num só) e depois tem de 1 a
//!   [`MAX_LETRAS_NOME`] caracteres, começa com letra e só tem letras (com acentos), espaço, `-`, `'` e `.`. Não pode
//!   repetir o nome de outro aluno ativo, sem diferenciar maiúsculas.
//! - **C4:** a cor é a 1ª da paleta que nenhum ativo usa. Ela não muda quando o aluno é renomeado nem quando outro
//!   aluno é removido.
//! - **C5:** renomear troca só o nome no cadastro (nenhum registro muda). Renomear para o mesmo nome não é mudança.
//! - **C6:** remover pede confirmação, recusa o último aluno e põe o removido em `removidos`. Os registros dele
//!   ficam guardados, só deixam de aparecer.
//! - **C7:** incluir, renomear e remover só valem com [`Fase::Aguardando`].
//! - **C8:** se o aluno em foco é removido, o foco vai para o 1º da lista ([`crate::turma::AlunoEmFoco::garantir_em`]).
//!
//! Os ids dos registros guardados (`aluno_id`) mandam em quem é dono do quê (ver [`crate::alunos`]): renomear nunca
//! perde progresso. O cadastro é guardado em JSON versionado (`{"versao":1,"proximo_id":4,"alunos":[…],"removidos":[]}`);
//! o que não dá para ler nunca se apaga (regra 9 de [`crate::motor::atendimento`]).

use serde::{Deserialize, Serialize};

use crate::alunos::{
    Aluno, Assinado, IdAluno, MAX_ALUNOS, NOME_DESCONHECIDO, PADRAO, alunos_padrao,
};
use crate::guardado::{self, ler_versionado};
use crate::sessao::Fase;

/// Quantos caracteres tem um nome, no máximo.
pub const MAX_LETRAS_NOME: usize = 20;
/// A versão do formato guardado.
pub const VERSAO_CADASTRO: u32 = 1;
/// A chave onde o app guarda o cadastro (versionada).
pub const CHAVE_CADASTRO: &str = "olimpic.cadastro-de-alunos.v1";
/// A chave onde o app guarda a cópia de um cadastro que não deu para ler (nada se apaga).
pub const CHAVE_CADASTRO_ILEGIVEL: &str = "olimpic.cadastro-de-alunos.v1.ilegivel";

/// A dica quando a turma não pode ser editada (aula em andamento).
pub const DICA_EDITAR_DEPOIS_DA_AULA: &str =
    "Cadastre, renomeie ou remova alunos depois que a aula acabar.";
pub const ROTULO_NOVO_ALUNO: &str = "Novo aluno:";
pub const DICA_NOME: &str = "Nome do aluno";
pub const ROTULO_INCLUIR: &str = "Adicionar aluno";
pub const ROTULO_SALVAR_NOME: &str = "Salvar nome";
pub const ROTULO_CANCELAR: &str = "Cancelar";

/// "Renomear Ana".
pub fn rotulo_renomear(nome: &str) -> String {
    format!("Renomear {nome}")
}

/// "Remover Ana".
pub fn rotulo_remover(nome: &str) -> String {
    format!("Remover {nome}")
}

/// O rótulo acessível do campo do aluno novo.
pub fn rotulo_campo_novo() -> String {
    "Nome do novo aluno".to_string()
}

/// "Novo nome de Ana".
pub fn rotulo_campo_renomear(nome: &str) -> String {
    format!("Novo nome de {nome}")
}

/// "Remover Bruno da turma?".
pub fn pergunta_remover(nome: &str) -> String {
    format!("Remover {nome} da turma?")
}

/// "Sim, remover Bruno".
pub fn rotulo_confirmar_remocao(nome: &str) -> String {
    format!("Sim, remover {nome}")
}

/// O que acontece com os registros de quem sai (os registros ficam guardados e escondidos).
pub fn linha_do_que_fica(nome: &str, aulas: usize, provas: usize, paginas: usize) -> String {
    format!(
        "{nome} tem {aulas} aula(s) feita(s), {provas} prova(s) e {paginas} página(s) no caderno de erros. Esses registros deixam de aparecer, mas continuam guardados neste navegador."
    )
}

/// Por que um nome não vale (regra C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDoNome {
    Vazio,
    Longo,
    ComecaSemLetra,
    Caractere(char),
}

/// Por que o cadastro recusou uma operação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecusaDoCadastro {
    Nome(ErroDoNome),
    /// Já há um aluno ativo com este nome (já normalizado).
    Repetido(String),
    TurmaCheia,
    UltimoAluno,
    AlunoDesconhecido,
    AulaEmAndamento,
    /// `proximo_id` chegou ao fim da faixa.
    SemIds,
}

impl RecusaDoCadastro {
    /// O texto mostrado ao usuário (lugar único).
    pub fn texto(&self) -> String {
        match self {
            RecusaDoCadastro::Nome(ErroDoNome::Vazio) => "Digite o nome do aluno.".to_string(),
            RecusaDoCadastro::Nome(ErroDoNome::Longo) => {
                format!("Use até {MAX_LETRAS_NOME} letras.")
            }
            RecusaDoCadastro::Nome(ErroDoNome::ComecaSemLetra) => {
                "O nome começa com uma letra.".to_string()
            }
            RecusaDoCadastro::Nome(ErroDoNome::Caractere(c)) => format!(
                "O nome só pode ter letras, espaço, hífen, apóstrofo e ponto: \"{c}\" não vale."
            ),
            RecusaDoCadastro::Repetido(nome) => format!("Já há um aluno chamado {nome}."),
            RecusaDoCadastro::TurmaCheia => {
                format!("A turma está completa: a sala comporta {MAX_ALUNOS} alunos.")
            }
            RecusaDoCadastro::UltimoAluno => "A turma precisa de pelo menos um aluno.".to_string(),
            RecusaDoCadastro::AlunoDesconhecido => NOME_DESCONHECIDO.to_string(),
            RecusaDoCadastro::AulaEmAndamento => DICA_EDITAR_DEPOIS_DA_AULA.to_string(),
            RecusaDoCadastro::SemIds => "Não há mais ids livres para alunos novos.".to_string(),
        }
    }
}

/// Normaliza o nome digitado (regra C3): tira os espaços das pontas, junta os espaços seguidos e confere o resto.
pub fn normalizar_nome(texto: &str) -> Result<String, ErroDoNome> {
    let nome = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(primeiro) = nome.chars().next() else {
        return Err(ErroDoNome::Vazio);
    };
    if nome.chars().count() > MAX_LETRAS_NOME {
        return Err(ErroDoNome::Longo);
    }
    if !primeiro.is_alphabetic() {
        return Err(ErroDoNome::ComecaSemLetra);
    }
    if let Some(c) = nome
        .chars()
        .find(|c| !(c.is_alphabetic() || matches!(c, ' ' | '-' | '\'' | '.')))
    {
        return Err(ErroDoNome::Caractere(c));
    }
    Ok(nome)
}

/// O maior `aluno_id` que algum dos `itens` guardados tem (para [`Cadastro::reservar_ids`]).
pub fn maior_id_assinado<T: Assinado>(itens: &[T]) -> Option<IdAluno> {
    itens.iter().filter_map(|i| i.assinatura().0).max()
}

fn mesmo_nome(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// A turma: os alunos ativos e os removidos (guardados para sempre; ver as regras C1 a C8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cadastro {
    alunos: Vec<Aluno>,
    removidos: Vec<Aluno>,
    proximo_id: u8,
}

impl Default for Cadastro {
    /// Regra C2.
    fn default() -> Self {
        Cadastro {
            alunos: alunos_padrao(),
            removidos: Vec::new(),
            proximo_id: PADRAO.len() as u8 + 1,
        }
    }
}

/// O cadastro só muda com a sala parada (regra C7).
pub fn edicao_permitida(fase: Fase) -> bool {
    matches!(fase, Fase::Aguardando)
}

/// A turma está no máximo de alunos ([`MAX_ALUNOS`]): não cabe mais ninguém (regra C4).
pub fn turma_cheia(alunos: &[Aluno]) -> bool {
    alunos.len() >= MAX_ALUNOS
}

/// Há mais de um aluno: tirar um não deixa a turma vazia (regra C6).
pub fn pode_remover(alunos: &[Aluno]) -> bool {
    alunos.len() > 1
}

impl Cadastro {
    /// Os alunos ativos, na ordem de cadastro.
    pub fn alunos(&self) -> &[Aluno] {
        &self.alunos
    }

    pub fn aluno(&self, id: IdAluno) -> Option<&Aluno> {
        self.alunos.iter().find(|a| a.id == id)
    }

    /// Os alunos removidos, na ordem em que saíram (seus registros continuam guardados).
    pub fn removidos(&self) -> &[Aluno] {
        &self.removidos
    }

    fn so_aguardando(fase: Fase) -> Result<(), RecusaDoCadastro> {
        if edicao_permitida(fase) {
            Ok(())
        } else {
            Err(RecusaDoCadastro::AulaEmAndamento)
        }
    }

    /// Inclui um aluno com o nome digitado (regras C1, C3, C4 e C7) e devolve o id dele.
    pub fn incluir(&mut self, texto: &str, fase: Fase) -> Result<IdAluno, RecusaDoCadastro> {
        Self::so_aguardando(fase)?;
        if turma_cheia(&self.alunos) {
            return Err(RecusaDoCadastro::TurmaCheia);
        }
        let nome = normalizar_nome(texto).map_err(RecusaDoCadastro::Nome)?;
        if self.alunos.iter().any(|a| mesmo_nome(&a.nome, &nome)) {
            return Err(RecusaDoCadastro::Repetido(nome));
        }
        if self.proximo_id == u8::MAX {
            return Err(RecusaDoCadastro::SemIds);
        }
        let cor = (0..MAX_ALUNOS as u8)
            .find(|c| self.alunos.iter().all(|a| a.cor != *c))
            .expect("com menos de MAX_ALUNOS alunos sobra uma cor da paleta");
        let id = IdAluno(self.proximo_id);
        self.proximo_id += 1;
        self.alunos.push(Aluno { id, nome, cor });
        Ok(id)
    }

    /// Renomeia o aluno (regras C3, C5 e C7). O `bool` diz se mudou: o mesmo nome não é mudança.
    pub fn renomear(
        &mut self,
        id: IdAluno,
        texto: &str,
        fase: Fase,
    ) -> Result<bool, RecusaDoCadastro> {
        Self::so_aguardando(fase)?;
        let atual = self
            .aluno(id)
            .ok_or(RecusaDoCadastro::AlunoDesconhecido)?
            .nome
            .clone();
        let nome = normalizar_nome(texto).map_err(RecusaDoCadastro::Nome)?;
        if nome == atual {
            return Ok(false);
        }
        if self
            .alunos
            .iter()
            .any(|a| a.id != id && mesmo_nome(&a.nome, &nome))
        {
            return Err(RecusaDoCadastro::Repetido(nome));
        }
        if let Some(a) = self.alunos.iter_mut().find(|a| a.id == id) {
            a.nome = nome;
        }
        Ok(true)
    }

    /// Remove o aluno da lista ativa (regras C6 e C7). Os registros dele não mudam.
    pub fn remover(&mut self, id: IdAluno, fase: Fase) -> Result<(), RecusaDoCadastro> {
        Self::so_aguardando(fase)?;
        let posicao = self
            .alunos
            .iter()
            .position(|a| a.id == id)
            .ok_or(RecusaDoCadastro::AlunoDesconhecido)?;
        if !pode_remover(&self.alunos) {
            return Err(RecusaDoCadastro::UltimoAluno);
        }
        let saiu = self.alunos.remove(posicao);
        self.removidos.push(saiu);
        Ok(())
    }

    /// Faz `proximo_id` passar do `maior` id de qualquer registro guardado (regra C1): um aluno novo nunca herda os
    /// registros de um id antigo, nem com o cadastro ilegível.
    pub fn reservar_ids(&mut self, maior: Option<IdAluno>) {
        if let Some(m) = maior {
            self.proximo_id = self.proximo_id.max(m.0.saturating_add(1));
        }
    }

    /// O JSON guardado: `{"versao":1,"proximo_id":4,"alunos":[{"id":1,"nome":"Ana","cor":0},…],"removidos":[]}`.
    pub fn para_json(&self) -> String {
        serde_json::to_string(&ArquivoGravado {
            versao: VERSAO_CADASTRO,
            proximo_id: self.proximo_id,
            alunos: &self.alunos,
            removidos: &self.removidos,
        })
        .expect("o cadastro é serializável: só tem textos e números")
    }
}

#[derive(Serialize)]
struct ArquivoGravado<'a> {
    versao: u32,
    proximo_id: u8,
    alunos: &'a [Aluno],
    removidos: &'a [Aluno],
}

#[derive(Deserialize)]
struct ArquivoLido {
    proximo_id: u8,
    alunos: Vec<Aluno>,
    #[serde(default)]
    removidos: Vec<Aluno>,
}

/// O que se leu do guardado do cadastro (a peça comum é [`crate::guardado::Leitura`]).
pub type Leitura = guardado::Leitura<Cadastro>;

/// O que há de errado com o cadastro lido, se há.
fn defeito(a: &ArquivoLido) -> Option<String> {
    if a.alunos.is_empty() {
        return Some("cadastro sem alunos".to_string());
    }
    if a.alunos.len() > MAX_ALUNOS {
        return Some(format!(
            "cadastro com {} alunos; o máximo é {MAX_ALUNOS}",
            a.alunos.len()
        ));
    }
    let todos: Vec<&Aluno> = a.alunos.iter().chain(&a.removidos).collect();
    for (i, x) in todos.iter().enumerate() {
        if todos[..i].iter().any(|y| y.id == x.id) {
            return Some(format!("id {} repetido", x.id.0));
        }
    }
    for (i, x) in a.alunos.iter().enumerate() {
        match normalizar_nome(&x.nome) {
            Ok(n) if n == x.nome => {}
            _ => return Some(format!("nome inválido: {:?}", x.nome)),
        }
        if a.alunos[..i].iter().any(|y| mesmo_nome(&y.nome, &x.nome)) {
            return Some(format!("nome repetido: {:?}", x.nome));
        }
        if usize::from(x.cor) >= MAX_ALUNOS {
            return Some(format!("cor {} fora da paleta", x.cor));
        }
        if a.alunos[..i].iter().any(|y| y.cor == x.cor) {
            return Some(format!("cor {} repetida", x.cor));
        }
    }
    let maior = todos.iter().map(|x| x.id.0).max().unwrap_or(0);
    if a.proximo_id <= maior {
        return Some(format!(
            "proximo_id {} não passa do maior id ({maior})",
            a.proximo_id
        ));
    }
    None
}

/// Lê o cadastro guardado (regra 9 de [`crate::motor::atendimento`]: o que não dá para ler nunca se apaga).
pub fn ler_guardado(texto: Option<&str>) -> Leitura {
    match ler_versionado::<ArquivoLido>(texto, VERSAO_CADASTRO, "cadastro de alunos") {
        guardado::Leitura::Vazio => Leitura::Vazio,
        guardado::Leitura::Ilegivel { motivo } => Leitura::Ilegivel { motivo },
        guardado::Leitura::Lido(a) => match defeito(&a) {
            Some(motivo) => Leitura::Ilegivel { motivo },
            None => Leitura::Lido(Cadastro {
                alunos: a.alunos,
                removidos: a.removidos,
                proximo_id: a.proximo_id,
            }),
        },
    }
}

/// O que a aba da turma está fazendo com o cadastro.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ModoDaEdicao {
    #[default]
    Nenhum,
    Renomeando(IdAluno),
    Removendo(IdAluno),
}

/// A edição da aba Turma: o modo e a mensagem de recusa. Cada ato devolve `true` se o cadastro mudou.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EdicaoDaTurma {
    pub modo: ModoDaEdicao,
    pub mensagem: Option<String>,
}

impl EdicaoDaTurma {
    pub fn pedir_renomear(&mut self, id: IdAluno) {
        *self = EdicaoDaTurma {
            modo: ModoDaEdicao::Renomeando(id),
            mensagem: None,
        };
    }

    pub fn pedir_remover(&mut self, id: IdAluno) {
        *self = EdicaoDaTurma {
            modo: ModoDaEdicao::Removendo(id),
            mensagem: None,
        };
    }

    pub fn cancelar(&mut self) {
        *self = EdicaoDaTurma::default();
    }

    /// Guarda a mensagem da recusa (e fica no modo) ou volta a `Nenhum`.
    fn terminar<T>(&mut self, r: Result<T, RecusaDoCadastro>) -> Option<T> {
        match r {
            Ok(v) => {
                self.cancelar();
                Some(v)
            }
            Err(e) => {
                self.mensagem = Some(e.texto());
                None
            }
        }
    }

    /// Inclui o aluno de nome `texto`.
    pub fn incluir(&mut self, cad: &mut Cadastro, texto: &str, fase: Fase) -> bool {
        self.terminar(cad.incluir(texto, fase)).is_some()
    }

    /// Salva o nome do aluno que está sendo renomeado.
    pub fn salvar_nome(&mut self, cad: &mut Cadastro, texto: &str, fase: Fase) -> bool {
        let ModoDaEdicao::Renomeando(id) = self.modo else {
            return false;
        };
        self.terminar(cad.renomear(id, texto, fase)) == Some(true)
    }

    /// Confirma a remoção do aluno que está sendo removido.
    pub fn confirmar_remocao(&mut self, cad: &mut Cadastro, fase: Fase) -> bool {
        let ModoDaEdicao::Removendo(id) = self.modo else {
            return false;
        };
        self.terminar(cad.remover(id, fase)).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alunos::{ID_ANA, ID_BRUNO, ID_CLARA, PALETA_CAMISETAS};
    use crate::sala::IdCarteira;

    const AGUARDANDO: Fase = Fase::Aguardando;

    fn cadastro_com(nomes: &[&str]) -> Cadastro {
        let mut c = Cadastro::default();
        for n in nomes {
            c.incluir(n, AGUARDANDO).expect("cabe");
        }
        c
    }

    #[test]
    fn normalizar_nome_casos() {
        assert_eq!(
            normalizar_nome("  maria   eduarda "),
            Ok("maria eduarda".to_string())
        );
        assert_eq!(normalizar_nome(""), Err(ErroDoNome::Vazio));
        assert_eq!(normalizar_nome("   "), Err(ErroDoNome::Vazio));
        assert_eq!(normalizar_nome(&"a".repeat(21)), Err(ErroDoNome::Longo));
        assert!(normalizar_nome(&"a".repeat(20)).is_ok());
        assert_eq!(normalizar_nome("-Ana"), Err(ErroDoNome::ComecaSemLetra));
        assert_eq!(normalizar_nome("Ana2"), Err(ErroDoNome::Caractere('2')));
        for bom in ["D'Ávila", "Ana-Clara", "Ana B."] {
            assert_eq!(normalizar_nome(bom), Ok(bom.to_string()), "{bom}");
        }
    }

    #[test]
    fn incluir_ate_o_limite() {
        let mut c = Cadastro::default();
        for (i, nome) in ["Davi", "Eva", "Gil", "Hugo", "Iris"].iter().enumerate() {
            let id = c.incluir(nome, AGUARDANDO).unwrap();
            assert_eq!(id, IdAluno(4 + i as u8));
            assert_eq!(c.aluno(id).unwrap().cor, 3 + i as u8);
        }
        assert_eq!(c.alunos().len(), MAX_ALUNOS);
        assert_eq!(
            c.incluir("Jaco", AGUARDANDO),
            Err(RecusaDoCadastro::TurmaCheia)
        );
        assert_eq!(c.alunos().len(), MAX_ALUNOS);
    }

    #[test]
    fn repetido_sem_diferenciar_maiusculas() {
        let mut c = Cadastro::default();
        assert_eq!(
            c.incluir("ana", AGUARDANDO),
            Err(RecusaDoCadastro::Repetido("ana".to_string()))
        );
        assert_eq!(c.alunos().len(), 3);
    }

    #[test]
    fn ids_nunca_voltam() {
        let mut c = Cadastro::default();
        let davi = c.incluir("Davi", AGUARDANDO).unwrap();
        assert_eq!(davi, IdAluno(4));
        c.remover(davi, AGUARDANDO).unwrap();
        assert_eq!(c.incluir("Eva", AGUARDANDO), Ok(IdAluno(5)));
        assert_eq!(c.removidos().len(), 1);
        assert_eq!(c.removidos()[0].nome, "Davi");
    }

    #[test]
    fn cor_livre_e_estavel() {
        let mut c = Cadastro::default();
        c.remover(ID_BRUNO, AGUARDANDO).unwrap();
        let davi = c.incluir("Davi", AGUARDANDO).unwrap();
        assert_eq!(c.aluno(davi).unwrap().cor, 1);
        assert_eq!(c.aluno(ID_CLARA).unwrap().cor, 2);
        assert_eq!(c.aluno(davi).unwrap().camiseta(), PALETA_CAMISETAS[1]);
    }

    #[test]
    fn renomear_mantem_id_cor_e_posicao() {
        let mut c = Cadastro::default();
        assert_eq!(c.renomear(ID_BRUNO, "  Beto  ", AGUARDANDO), Ok(true));
        let nomes: Vec<(u8, &str, u8)> = c
            .alunos()
            .iter()
            .map(|a| (a.id.0, a.nome.as_str(), a.cor))
            .collect();
        assert_eq!(nomes, [(1, "Ana", 0), (2, "Beto", 1), (3, "Clara", 2)]);
        // Mudar só a caixa do próprio nome vale.
        assert_eq!(c.renomear(ID_BRUNO, "BETO", AGUARDANDO), Ok(true));
        assert_eq!(
            c.renomear(IdAluno(9), "Zé", AGUARDANDO),
            Err(RecusaDoCadastro::AlunoDesconhecido)
        );
    }

    #[test]
    fn renomear_para_o_mesmo_nome_nao_muda() {
        let mut c = Cadastro::default();
        let antes = c.clone();
        assert_eq!(c.renomear(ID_ANA, " Ana ", AGUARDANDO), Ok(false));
        assert_eq!(c, antes);
    }

    #[test]
    fn renomear_para_o_nome_de_outro_e_recusado() {
        let mut c = Cadastro::default();
        let antes = c.clone();
        assert_eq!(
            c.renomear(ID_ANA, "bruno", AGUARDANDO),
            Err(RecusaDoCadastro::Repetido("bruno".to_string()))
        );
        assert_eq!(c, antes);
    }

    #[test]
    fn remover_o_ultimo_e_recusado() {
        let mut c = Cadastro::default();
        c.remover(ID_BRUNO, AGUARDANDO).unwrap();
        c.remover(ID_CLARA, AGUARDANDO).unwrap();
        assert_eq!(
            c.remover(ID_ANA, AGUARDANDO),
            Err(RecusaDoCadastro::UltimoAluno)
        );
        assert_eq!(c.alunos().len(), 1);
        assert_eq!(c.removidos().len(), 2);
        assert_eq!(
            c.remover(IdAluno(9), AGUARDANDO),
            Err(RecusaDoCadastro::AlunoDesconhecido)
        );
    }

    #[test]
    fn fora_de_aguardando_tudo_recusado() {
        let mut c = Cadastro::default();
        let antes = c.clone();
        let fases = [
            Fase::Contagem {
                aluno: ID_ANA,
                carteira: IdCarteira(1),
                inicio: 0.0,
            },
            Fase::AulaIniciada {
                aluno: ID_ANA,
                carteira: IdCarteira(1),
            },
        ];
        for fase in fases {
            let recusa = RecusaDoCadastro::AulaEmAndamento;
            assert_eq!(c.incluir("Davi", fase), Err(recusa.clone()));
            assert_eq!(c.renomear(ID_ANA, "Marina", fase), Err(recusa.clone()));
            assert_eq!(c.remover(ID_BRUNO, fase), Err(recusa));
            assert_eq!(c, antes);
        }
    }

    #[test]
    fn reservar_ids_pula_os_dos_registros() {
        let mut c = Cadastro::default();
        c.reservar_ids(Some(IdAluno(9)));
        assert_eq!(c.incluir("Davi", AGUARDANDO), Ok(IdAluno(10)));
        c.reservar_ids(Some(IdAluno(2)));
        c.reservar_ids(None);
        assert_eq!(c.incluir("Eva", AGUARDANDO), Ok(IdAluno(11)));
    }

    #[test]
    fn sem_ids_livres() {
        let mut c = Cadastro::default();
        c.reservar_ids(Some(IdAluno(u8::MAX)));
        assert_eq!(c.incluir("Davi", AGUARDANDO), Err(RecusaDoCadastro::SemIds));
    }

    const PADRAO_JSON: &str = r#"{"versao":1,"proximo_id":4,"alunos":[{"id":1,"nome":"Ana","cor":0},{"id":2,"nome":"Bruno","cor":1},{"id":3,"nome":"Clara","cor":2}],"removidos":[]}"#;

    #[test]
    fn json_ida_e_volta() {
        assert_eq!(Cadastro::default().para_json(), PADRAO_JSON);
        let mut c = cadastro_com(&["Davi", "Eva"]);
        c.remover(ID_BRUNO, AGUARDANDO).unwrap();
        let json = c.para_json();
        assert!(json.contains(r#""removidos":[{"id":2,"nome":"Bruno","cor":1}]"#));
        assert_eq!(ler_guardado(Some(&json)), Leitura::Lido(c));
        assert_eq!(
            ler_guardado(Some(PADRAO_JSON)),
            Leitura::Lido(Cadastro::default())
        );
    }

    fn ilegivel(json: &str) -> String {
        match ler_guardado(Some(json)) {
            Leitura::Ilegivel { motivo } => motivo,
            outra => panic!("esperava ilegível, veio {outra:?} para {json}"),
        }
    }

    #[test]
    fn ler_guardado_vazio_e_ilegiveis() {
        assert_eq!(ler_guardado(None), Leitura::Vazio);
        ilegivel("{");
        ilegivel("");
        ilegivel(r#"{"versao":1}"#);
        assert_eq!(
            ilegivel(&PADRAO_JSON.replace(r#""versao":1"#, r#""versao":2"#)),
            "versão 2 do cadastro de alunos; este app lê a versão 1"
        );
        let arquivo = |alunos: &str, removidos: &str, proximo: u8| {
            format!(
                r#"{{"versao":1,"proximo_id":{proximo},"alunos":[{alunos}],"removidos":[{removidos}]}}"#
            )
        };
        let ana = r#"{"id":1,"nome":"Ana","cor":0}"#;
        // Lista vazia.
        assert_eq!(ilegivel(&arquivo("", "", 4)), "cadastro sem alunos");
        // Mais que o máximo.
        let nove: Vec<String> = (1..=9)
            .map(|i| format!(r#"{{"id":{i},"nome":"A{}","cor":0}}"#, "b".repeat(i)))
            .collect();
        assert!(ilegivel(&arquivo(&nove.join(","), "", 20)).contains("9 alunos"));
        // Id repetido entre ativos e removidos.
        assert_eq!(
            ilegivel(&arquivo(ana, r#"{"id":1,"nome":"Zé","cor":3}"#, 4)),
            "id 1 repetido"
        );
        // Nome inválido (inclusive não normalizado) e repetido sem diferenciar maiúsculas.
        for nome in ["A9", " Ana"] {
            let alunos = format!(r#"{{"id":1,"nome":"{nome}","cor":0}}"#);
            assert!(ilegivel(&arquivo(&alunos, "", 4)).contains("nome inválido"));
        }
        let repetidos = format!(r#"{ana},{{"id":2,"nome":"ANA","cor":1}}"#);
        assert!(ilegivel(&arquivo(&repetidos, "", 4)).contains("nome repetido"));
        // Cor fora da paleta e repetida.
        assert_eq!(
            ilegivel(&arquivo(r#"{"id":1,"nome":"Ana","cor":8}"#, "", 4)),
            "cor 8 fora da paleta"
        );
        let mesma_cor = format!(r#"{ana},{{"id":2,"nome":"Bia","cor":0}}"#);
        assert_eq!(ilegivel(&arquivo(&mesma_cor, "", 4)), "cor 0 repetida");
        // proximo_id que não passa do maior id (também o de um removido).
        assert!(ilegivel(&arquivo(ana, "", 1)).contains("proximo_id"));
        let ze = r#"{"id":5,"nome":"Zé","cor":3}"#;
        assert!(ilegivel(&arquivo(ana, ze, 5)).contains("proximo_id"));
        assert!(matches!(
            ler_guardado(Some(&arquivo(ana, ze, 6))),
            Leitura::Lido(_)
        ));
    }

    #[test]
    fn edicao_fluxo() {
        let mut c = Cadastro::default();
        let mut e = EdicaoDaTurma::default();
        e.pedir_renomear(ID_BRUNO);
        assert_eq!(e.modo, ModoDaEdicao::Renomeando(ID_BRUNO));
        assert!(!e.salvar_nome(&mut c, "Ana", AGUARDANDO));
        assert_eq!(e.modo, ModoDaEdicao::Renomeando(ID_BRUNO));
        assert_eq!(e.mensagem.as_deref(), Some("Já há um aluno chamado Ana."));
        assert!(!e.salvar_nome(&mut c, "", AGUARDANDO));
        assert_eq!(e.mensagem.as_deref(), Some("Digite o nome do aluno."));
        assert!(e.salvar_nome(&mut c, "Beto", AGUARDANDO));
        assert_eq!(e, EdicaoDaTurma::default());
        assert_eq!(c.aluno(ID_BRUNO).unwrap().nome, "Beto");
        // O mesmo nome volta a Nenhum sem mudar o cadastro.
        e.pedir_renomear(ID_BRUNO);
        assert!(!e.salvar_nome(&mut c, "Beto", AGUARDANDO));
        assert_eq!(e, EdicaoDaTurma::default());
        // Cancelar limpa a mensagem.
        e.pedir_renomear(ID_ANA);
        e.salvar_nome(&mut c, "", AGUARDANDO);
        assert!(e.mensagem.is_some());
        e.cancelar();
        assert_eq!(e, EdicaoDaTurma::default());
        // Sem pedir, salvar e confirmar não fazem nada.
        assert!(!e.salvar_nome(&mut c, "Zé", AGUARDANDO));
        assert!(!e.confirmar_remocao(&mut c, AGUARDANDO));
        // Remover: pedir, confirmar.
        e.pedir_remover(ID_CLARA);
        assert!(e.confirmar_remocao(&mut c, AGUARDANDO));
        assert_eq!(c.alunos().len(), 2);
        assert_eq!(e, EdicaoDaTurma::default());
        // Incluir recusado guarda a mensagem; incluir válido limpa.
        assert!(!e.incluir(&mut c, "Ana", AGUARDANDO));
        assert!(e.mensagem.is_some());
        assert!(e.incluir(&mut c, "Davi", AGUARDANDO));
        assert_eq!(e, EdicaoDaTurma::default());
    }

    #[test]
    fn textos_exatos() {
        let t = |r: RecusaDoCadastro| r.texto();
        assert_eq!(
            t(RecusaDoCadastro::Nome(ErroDoNome::Vazio)),
            "Digite o nome do aluno."
        );
        assert_eq!(
            t(RecusaDoCadastro::Nome(ErroDoNome::Longo)),
            "Use até 20 letras."
        );
        assert_eq!(
            t(RecusaDoCadastro::Nome(ErroDoNome::ComecaSemLetra)),
            "O nome começa com uma letra."
        );
        assert_eq!(
            t(RecusaDoCadastro::Nome(ErroDoNome::Caractere('2'))),
            "O nome só pode ter letras, espaço, hífen, apóstrofo e ponto: \"2\" não vale."
        );
        assert_eq!(
            t(RecusaDoCadastro::Repetido("Ana".to_string())),
            "Já há um aluno chamado Ana."
        );
        assert_eq!(
            t(RecusaDoCadastro::TurmaCheia),
            "A turma está completa: a sala comporta 8 alunos."
        );
        assert_eq!(
            t(RecusaDoCadastro::UltimoAluno),
            "A turma precisa de pelo menos um aluno."
        );
        assert_eq!(t(RecusaDoCadastro::AlunoDesconhecido), NOME_DESCONHECIDO);
        assert_eq!(
            t(RecusaDoCadastro::AulaEmAndamento),
            "Cadastre, renomeie ou remova alunos depois que a aula acabar."
        );
        assert_eq!(
            t(RecusaDoCadastro::SemIds),
            "Não há mais ids livres para alunos novos."
        );
        assert_eq!(rotulo_renomear("Ana"), "Renomear Ana");
        assert_eq!(rotulo_remover("Ana"), "Remover Ana");
        assert_eq!(rotulo_campo_novo(), "Nome do novo aluno");
        assert_eq!(rotulo_campo_renomear("Ana"), "Novo nome de Ana");
        assert_eq!(pergunta_remover("Bruno"), "Remover Bruno da turma?");
        assert_eq!(rotulo_confirmar_remocao("Bruno"), "Sim, remover Bruno");
        assert_eq!(
            linha_do_que_fica("Bruno", 2, 1, 3),
            "Bruno tem 2 aula(s) feita(s), 1 prova(s) e 3 página(s) no caderno de erros. Esses registros deixam de aparecer, mas continuam guardados neste navegador."
        );
        assert_eq!(
            (
                ROTULO_NOVO_ALUNO,
                DICA_NOME,
                ROTULO_INCLUIR,
                ROTULO_SALVAR_NOME,
                ROTULO_CANCELAR
            ),
            (
                "Novo aluno:",
                "Nome do aluno",
                "Adicionar aluno",
                "Salvar nome",
                "Cancelar"
            )
        );
        assert_eq!(CHAVE_CADASTRO, "olimpic.cadastro-de-alunos.v1");
        assert_eq!(
            CHAVE_CADASTRO_ILEGIVEL,
            "olimpic.cadastro-de-alunos.v1.ilegivel"
        );
    }

    #[test]
    fn maior_id_assinado_dos_registros() {
        use crate::trilha::AulaConcluida;
        let nova = |id| AulaConcluida {
            aluno: "X".into(),
            aluno_id: id,
            aula_id: "a".into(),
            acertos: 0,
            total: 0,
            dominio: crate::motor::atendimento::Dominio::Alcancado,
            nova_tentativa: true,
        };
        assert_eq!(maior_id_assinado::<AulaConcluida>(&[]), None);
        assert_eq!(maior_id_assinado(&[nova(None), nova(None)]), None);
        assert_eq!(
            maior_id_assinado(&[nova(Some(IdAluno(2))), nova(None), nova(Some(IdAluno(9)))]),
            Some(IdAluno(9))
        );
    }
}
