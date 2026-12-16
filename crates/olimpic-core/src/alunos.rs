//! Alunos da sala: identidade, nome e cor da camiseta (única fonte; o app só converte a cor).
//!
//! # De quem é cada registro (itens 14 e 16)
//!
//! Os guardados `v1` (caderno, histórico e progresso) trazem o **nome** do aluno em cada registro e, desde o item 16,
//! um `aluno_id` opcional. Nada dos registros antigos é reescrito: a migração acontece **na leitura**, por
//! [`dono_do_registro`]. As regras:
//!
//! - **R1:** todo registro novo leva `aluno_id = Some(id)` e o nome de hoje.
//! - **R2:** um registro sem `aluno_id` (os `v1` de antes) é do aluno **padrão** de mesmo nome, por uma tabela
//!   **congelada** ([`PADRAO`]): Ana → 1, Bruno → 2, Clara → 3. Qualquer outro nome ("Aluno", "Aluno 9", "") é de
//!   [`DONO_DOS_REGISTROS_SEM_ALUNO`] (Ana). A tabela não olha os nomes atuais do cadastro: renomear Bruno para "Beto"
//!   mantém os registros antigos de "Bruno" com o id 2, e um aluno novo chamado "Bruno" (id 4) não os herda.
//! - **R3:** há **uma página por aluno e questão** e **uma `AulaFeita` por aluno e aula**. Para achar o registro
//!   existente, a busca compara o **dono** ([`mesmo_dono`]) e não o nome, e o registro achado **mantém a assinatura**
//!   que já tinha.
//! - **R4:** a tela mostra o **nome de hoje** (o do cadastro) e não o nome gravado.
//!
//! [`do_aluno`] é o filtro único que os três guardados usam.

use serde::{Deserialize, Serialize};

/// Identificador de um aluno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IdAluno(pub u8);

/// Cor RGB (sem dependência de interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// Quantos alunos a turma comporta (o limite real é a área de espera da sala).
pub const MAX_ALUNOS: usize = 8;

/// Cores das camiseta, uma por vaga da turma. São escuras, para a inicial em branco ter contraste. As três primeiras
/// são as de Ana, Bruno e Clara.
pub const PALETA_CAMISETAS: [Rgb; MAX_ALUNOS] = [
    Rgb(0x6A, 0x3F, 0xA0),
    Rgb(0x9C, 0x4A, 0x1A),
    Rgb(0x0F, 0x66, 0x70),
    Rgb(0x1F, 0x4E, 0x9C),
    Rgb(0x2E, 0x6B, 0x2E),
    Rgb(0xA0, 0x23, 0x4A),
    Rgb(0x6B, 0x5A, 0x00),
    Rgb(0x3D, 0x4F, 0x5C),
];

/// Um aluno da sala.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aluno {
    pub id: IdAluno,
    pub nome: String,
    /// Índice em [`PALETA_CAMISETAS`]: a cor da camiseta, parte da identidade do aluno.
    pub cor: u8,
}

impl Aluno {
    /// Primeira letra do nome (desenhada na camiseta).
    pub fn inicial(&self) -> char {
        self.nome.chars().next().unwrap_or('?')
    }

    /// A cor da camiseta (índice `cor` na paleta; um índice fora dela usa a última cor).
    pub fn camiseta(&self) -> Rgb {
        PALETA_CAMISETAS[usize::from(self.cor).min(MAX_ALUNOS - 1)]
    }
}

pub const ID_ANA: IdAluno = IdAluno(1);
pub const ID_BRUNO: IdAluno = IdAluno(2);
pub const ID_CLARA: IdAluno = IdAluno(3);

/// A turma padrão (sem cadastro guardado) e a tabela **congelada** da regra R2.
pub const PADRAO: [(IdAluno, &str); 3] =
    [(ID_ANA, "Ana"), (ID_BRUNO, "Bruno"), (ID_CLARA, "Clara")];

/// Os alunos de [`PADRAO`], com a cor igual ao índice.
pub fn alunos_padrao() -> Vec<Aluno> {
    PADRAO
        .iter()
        .enumerate()
        .map(|(i, (id, nome))| Aluno {
            id: *id,
            nome: (*nome).to_string(),
            cor: i as u8,
        })
        .collect()
}

/// Quem fica com os registros sem `aluno_id` cujo nome não é de nenhum aluno padrão (ver o doc do módulo): Ana.
pub const DONO_DOS_REGISTROS_SEM_ALUNO: IdAluno = ID_ANA;

/// O dono de um registro guardado: o `id`, se há (R1); senão o aluno padrão de mesmo `nome` ou, se não há,
/// [`DONO_DOS_REGISTROS_SEM_ALUNO`] (R2). Lugar único desta regra.
pub fn dono_do_registro(id: Option<IdAluno>, nome: &str) -> IdAluno {
    id.unwrap_or_else(|| {
        PADRAO
            .iter()
            .find(|(_, n)| *n == nome)
            .map_or(DONO_DOS_REGISTROS_SEM_ALUNO, |(i, _)| *i)
    })
}

/// O nome mostrado para um id que não é de nenhum aluno (lugar único do texto).
pub const NOME_DESCONHECIDO: &str = "Aluno desconhecido";

/// O nome do aluno com este id em `alunos`, ou [`NOME_DESCONHECIDO`] para um id que não existe.
pub fn nome_em(alunos: &[Aluno], id: IdAluno) -> &str {
    alunos
        .iter()
        .find(|a| a.id == id)
        .map_or(NOME_DESCONHECIDO, |a| a.nome.as_str())
}

/// O nome embaixo do avatar em pé: até 10 caracteres, o nome inteiro; senão, se a 1ª palavra tem até 8 caracteres e há
/// uma 2ª, `"{1ª} {inicial da 2ª}."`; senão, os 9 primeiros caracteres e `"…"`.
pub fn rotulo_curto(nome: &str) -> String {
    if nome.chars().count() <= 10 {
        return nome.to_string();
    }
    let mut palavras = nome.split_whitespace();
    if let (Some(primeira), Some(segunda)) = (palavras.next(), palavras.next())
        && primeira.chars().count() <= 8
        && let Some(inicial) = segunda.chars().next()
    {
        return format!("{primeira} {inicial}.");
    }
    let mut curto: String = nome.chars().take(9).collect();
    curto.push('…');
    curto
}

/// Um registro guardado que traz a assinatura do aluno: o `aluno_id` (se há) e o nome gravado.
pub trait Assinado {
    fn assinatura(&self) -> (Option<IdAluno>, &str);

    /// O dono do registro (ver [`dono_do_registro`]).
    fn dono(&self) -> IdAluno {
        let (id, nome) = self.assinatura();
        dono_do_registro(id, nome)
    }
}

/// Os dois registros são do mesmo dono (regra R3).
pub fn mesmo_dono(a: &impl Assinado, b: &impl Assinado) -> bool {
    a.dono() == b.dono()
}

/// Os `itens` que são de `aluno` (por [`Assinado::dono`]), na ordem original.
pub fn do_aluno<T: Assinado + Clone>(itens: &[T], aluno: IdAluno) -> Vec<T> {
    itens
        .iter()
        .filter(|i| i.dono() == aluno)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sorteio::Lcg;

    #[derive(Clone, PartialEq, Debug)]
    struct Item(usize, Option<IdAluno>, &'static str);

    impl Assinado for Item {
        fn assinatura(&self) -> (Option<IdAluno>, &str) {
            (self.1, self.2)
        }
    }

    #[test]
    fn dono_do_registro_com_e_sem_id() {
        for (id, nome, dono) in [
            (Some(7), "Ana", 7),
            (None, "Bruno", 2),
            (None, "Clara", 3),
            (None, "Aluno", 1),
            (None, "Aluno 9", 1),
            (None, "", 1),
            (None, "ana", 1),
            (None, "Davi", 1),
        ] {
            assert_eq!(
                dono_do_registro(id.map(IdAluno), nome),
                IdAluno(dono),
                "{nome:?}"
            );
        }
    }

    #[test]
    fn nome_em_e_desconhecido() {
        let alunos = alunos_padrao();
        assert_eq!(nome_em(&alunos, IdAluno(3)), "Clara");
        assert_eq!(nome_em(&alunos, IdAluno(9)), NOME_DESCONHECIDO);
    }

    #[test]
    fn do_aluno_particiona_sem_perder() {
        const NOMES: [&str; 5] = ["Ana", "Bruno", "Clara", "Aluno", "Zé"];
        let mut lcg = Lcg(7);
        let itens: Vec<Item> = (0..200)
            .map(|i| {
                let sorteio = lcg.proximo(6) as u8;
                let id = (sorteio > 0).then_some(IdAluno(sorteio));
                Item(i, id, NOMES[lcg.proximo(NOMES.len() as u64) as usize])
            })
            .collect();
        let ids: Vec<IdAluno> = (1..=5).map(IdAluno).collect();
        let partes: Vec<Vec<Item>> = ids.iter().map(|a| do_aluno(&itens, *a)).collect();
        assert_eq!(partes.iter().map(Vec::len).sum::<usize>(), 200);
        for i in &itens {
            let donos = partes.iter().filter(|p| p.contains(i)).count();
            assert_eq!(donos, 1, "o item {} cai em exatamente um aluno", i.0);
        }
        for p in &partes {
            assert!(
                p.windows(2).all(|w| w[0].0 < w[1].0),
                "a ordem relativa se mantém"
            );
        }
    }

    #[test]
    fn mesmo_dono_pelo_dono_e_nao_pelo_nome() {
        let a = Item(0, None, "Ana");
        let b = Item(1, Some(ID_ANA), "Marina");
        let c = Item(2, Some(IdAluno(4)), "Ana");
        assert!(mesmo_dono(&a, &b));
        assert!(!mesmo_dono(&a, &c));
    }

    #[test]
    fn paleta_distinta_e_cheia() {
        for (i, a) in PALETA_CAMISETAS.iter().enumerate() {
            for b in &PALETA_CAMISETAS[i + 1..] {
                assert_ne!(a, b);
            }
        }
        assert_eq!(PALETA_CAMISETAS[0], Rgb(0x6A, 0x3F, 0xA0));
        assert_eq!(PALETA_CAMISETAS[1], Rgb(0x9C, 0x4A, 0x1A));
        assert_eq!(PALETA_CAMISETAS[2], Rgb(0x0F, 0x66, 0x70));
    }

    #[test]
    fn alunos_padrao_ids_nomes_cores() {
        let alunos = alunos_padrao();
        let ids: Vec<u8> = alunos.iter().map(|a| a.id.0).collect();
        let nomes: Vec<&str> = alunos.iter().map(|a| a.nome.as_str()).collect();
        let cores: Vec<u8> = alunos.iter().map(|a| a.cor).collect();
        assert_eq!(ids, [1, 2, 3]);
        assert_eq!(nomes, ["Ana", "Bruno", "Clara"]);
        assert_eq!(cores, [0, 1, 2]);
        assert_eq!(alunos[1].camiseta(), PALETA_CAMISETAS[1]);
    }

    #[test]
    fn rotulo_curto_casos() {
        for (nome, esperado) in [
            ("Ana", "Ana"),
            ("Maria Eduarda", "Maria E."),
            ("Ana Beatriz Souza", "Ana B."),
            ("Maximiliano", "Maximilia…"),
            ("Maximiliano Souza", "Maximilia…"),
            ("João Pedro", "João Pedro"),
        ] {
            assert_eq!(rotulo_curto(nome), esperado, "{nome:?}");
        }
    }

    #[test]
    fn inicial_do_nome() {
        let iniciais: Vec<char> = alunos_padrao().iter().map(Aluno::inicial).collect();
        assert_eq!(iniciais, ['A', 'B', 'C']);
    }
}
