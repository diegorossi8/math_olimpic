//! Máquina de estados de quem está sentado onde. Pura: sem UI e sem relógio.
//!
//! Cada transição devolve [`Evento`]s; `crate::sessao` os consome (`Sentou` inicia a contagem de 5 s, `Levantou` a cancela).
//! Todos os textos visíveis desta funcionalidade ficam aqui.

use std::collections::BTreeMap;

use crate::alunos::{Aluno, IdAluno, NOME_DESCONHECIDO, alunos_padrao, nome_em};
use crate::sala::{Direcao, Grade, IdCarteira, ids_carteiras};

/// Dica mostrada ao passar o mouse no avatar.
pub const AJUDA_ALUNO: &str =
    "Arraste até uma carteira livre. Teclado: Enter pega, setas escolhem, Enter senta, L levanta.";

/// Onde um aluno está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    EmPe,
    Sentado(IdCarteira),
}

/// Fato ocorrido numa transição (contrato com a contagem de 5 s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Sentou {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
    Levantou {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
}

/// Motivo de um comando ter sido recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recusa {
    CarteiraOcupada { carteira: IdCarteira, por: IdAluno },
    CarteiraInexistente(IdCarteira),
    AlunoDesconhecido(IdAluno),
    JaEstaEmPe(IdAluno),
}

/// Escolha de carteira pelo teclado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Escolha {
    pub aluno: IdAluno,
    pub alvo: IdCarteira,
}

impl Escolha {
    /// Move o alvo um passo na grade.
    pub fn mover(self, grade: &Grade, d: Direcao) -> Escolha {
        Escolha {
            alvo: grade.vizinha(self.alvo, d),
            ..self
        }
    }
}

/// Estado da ocupação das carteiras.
#[derive(Debug, Clone, PartialEq)]
pub struct Ocupacao {
    alunos: Vec<Aluno>,
    sentados: BTreeMap<IdAluno, IdCarteira>,
}

fn sem_ids_repetidos(alunos: &[Aluno]) -> Vec<Aluno> {
    let mut unicos: Vec<Aluno> = Vec::with_capacity(alunos.len());
    for a in alunos {
        if unicos.iter().all(|u| u.id != a.id) {
            unicos.push(a.clone());
        }
    }
    unicos
}

impl Default for Ocupacao {
    fn default() -> Self {
        Ocupacao::com_alunos(&alunos_padrao())
    }
}

impl Ocupacao {
    /// Todos começam de pé; ids repetidos ficam só com o primeiro.
    pub fn com_alunos(alunos: &[Aluno]) -> Ocupacao {
        Ocupacao {
            alunos: sem_ids_repetidos(alunos),
            sentados: BTreeMap::new(),
        }
    }

    /// Troca a lista de alunos (o cadastro mudou). Quem continua na lista mantém a carteira; quem saiu deixa
    /// `sentados`. Ids repetidos ficam só com o primeiro.
    pub fn atualizar_alunos(&mut self, alunos: &[Aluno]) {
        self.alunos = sem_ids_repetidos(alunos);
        let alunos = &self.alunos;
        self.sentados
            .retain(|id, _| alunos.iter().any(|a| a.id == *id));
    }

    pub fn alunos(&self) -> &[Aluno] {
        &self.alunos
    }

    pub fn aluno(&self, id: IdAluno) -> Option<&Aluno> {
        self.alunos.iter().find(|a| a.id == id)
    }

    /// Índice do aluno na lista (define a vaga de espera).
    pub fn ordem(&self, id: IdAluno) -> Option<usize> {
        self.alunos.iter().position(|a| a.id == id)
    }

    pub fn situacao(&self, id: IdAluno) -> Option<Situacao> {
        self.aluno(id)?;
        Some(
            self.sentados
                .get(&id)
                .map_or(Situacao::EmPe, |c| Situacao::Sentado(*c)),
        )
    }

    /// O primeiro aluno sentado, na ordem de [`Ocupacao::alunos`] (quem assina a página do caderno de erros de uma
    /// prova).
    pub fn primeiro_sentado(&self) -> Option<&Aluno> {
        self.alunos
            .iter()
            .find(|a| self.sentados.contains_key(&a.id))
    }

    pub fn ocupante(&self, carteira: IdCarteira) -> Option<IdAluno> {
        self.sentados
            .iter()
            .find(|(_, c)| **c == carteira)
            .map(|(a, _)| *a)
    }

    /// Regra única de "pode sentar": usada pelo comando e pelo destaque verde/vermelho.
    pub fn pode_sentar(&self, aluno: IdAluno, carteira: IdCarteira) -> Result<(), Recusa> {
        if self.aluno(aluno).is_none() {
            return Err(Recusa::AlunoDesconhecido(aluno));
        }
        if !carteira.existe() {
            return Err(Recusa::CarteiraInexistente(carteira));
        }
        match self.ocupante(carteira) {
            Some(por) if por != aluno => Err(Recusa::CarteiraOcupada { carteira, por }),
            _ => Ok(()),
        }
    }

    /// Senta o aluno. Recusa não muda o estado; sentar onde já está não gera evento.
    pub fn sentar(&mut self, aluno: IdAluno, carteira: IdCarteira) -> Result<Vec<Evento>, Recusa> {
        self.pode_sentar(aluno, carteira)?;
        let antiga = self.sentados.get(&aluno).copied();
        if antiga == Some(carteira) {
            return Ok(vec![]);
        }
        let mut eventos = Vec::with_capacity(2);
        if let Some(antiga) = antiga {
            eventos.push(Evento::Levantou {
                aluno,
                carteira: antiga,
            });
        }
        self.sentados.insert(aluno, carteira);
        eventos.push(Evento::Sentou { aluno, carteira });
        Ok(eventos)
    }

    pub fn levantar(&mut self, aluno: IdAluno) -> Result<Evento, Recusa> {
        if self.aluno(aluno).is_none() {
            return Err(Recusa::AlunoDesconhecido(aluno));
        }
        match self.sentados.remove(&aluno) {
            Some(carteira) => Ok(Evento::Levantou { aluno, carteira }),
            None => Err(Recusa::JaEstaEmPe(aluno)),
        }
    }

    /// Fim do arraste: `Some(c)` tenta sentar; `None` (fora das carteiras) levanta quem estava sentado.
    pub fn soltar(
        &mut self,
        aluno: IdAluno,
        alvo: Option<IdCarteira>,
    ) -> Result<Vec<Evento>, Recusa> {
        match alvo {
            Some(carteira) => self.sentar(aluno, carteira),
            None => match self.levantar(aluno) {
                Ok(evento) => Ok(vec![evento]),
                Err(Recusa::JaEstaEmPe(_)) => Ok(vec![]),
                Err(r) => Err(r),
            },
        }
    }

    /// Alvo inicial: a carteira do aluno, senão a primeira livre, senão a 1.
    pub fn iniciar_escolha(&self, aluno: IdAluno) -> Option<Escolha> {
        let situacao = self.situacao(aluno)?;
        let alvo = match situacao {
            Situacao::Sentado(c) => c,
            Situacao::EmPe => ids_carteiras()
                .find(|c| self.ocupante(*c).is_none())
                .unwrap_or(IdCarteira(1)),
        };
        Some(Escolha { aluno, alvo })
    }

    pub fn confirmar(&mut self, e: &Escolha) -> Result<Vec<Evento>, Recusa> {
        self.sentar(e.aluno, e.alvo)
    }

    /// Nome do aluno, ou [`NOME_DESCONHECIDO`] para um id que não existe (fonte única dos textos).
    pub fn nome(&self, id: IdAluno) -> &str {
        nome_em(&self.alunos, id)
    }

    /// `"Ana, em pé"` ou `"Ana, na carteira 7"` (o nó de acessibilidade do aluno).
    pub fn rotulo_aluno(&self, id: IdAluno) -> String {
        let nome = self.nome(id);
        match self.situacao(id) {
            Some(Situacao::Sentado(c)) => format!("{nome}, na carteira {}", c.0),
            _ => format!("{nome}, em pé"),
        }
    }

    pub fn descrever_evento(&self, e: &Evento) -> String {
        match e {
            Evento::Sentou { aluno, carteira } => {
                format!("{} sentou na carteira {}", self.nome(*aluno), carteira.0)
            }
            Evento::Levantou { aluno, carteira } => {
                format!("{} levantou da carteira {}", self.nome(*aluno), carteira.0)
            }
        }
    }

    pub fn descrever_recusa(&self, r: &Recusa) -> String {
        match r {
            Recusa::CarteiraOcupada { carteira, por } => {
                format!(
                    "A carteira {} está ocupada por {}",
                    carteira.0,
                    self.nome(*por)
                )
            }
            Recusa::CarteiraInexistente(c) => format!("A carteira {} não existe", c.0),
            Recusa::AlunoDesconhecido(_) => NOME_DESCONHECIDO.to_string(),
            Recusa::JaEstaEmPe(a) => format!("{} já está em pé", self.nome(*a)),
        }
    }

    pub fn descrever_escolha(&self, e: &Escolha) -> String {
        let situacao = match self.pode_sentar(e.aluno, e.alvo) {
            Ok(()) => "livre".to_string(),
            Err(Recusa::CarteiraOcupada { por, .. }) => format!("ocupada por {}", self.nome(por)),
            Err(r) => self.descrever_recusa(&r),
        };
        format!(
            "{}: carteira {} ({situacao}). Setas mudam, Enter senta, Esc cancela.",
            self.nome(e.aluno),
            e.alvo.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste_aux::Lcg;

    const ANA: IdAluno = IdAluno(1);
    const BRUNO: IdAluno = IdAluno(2);

    fn c(n: u8) -> IdCarteira {
        IdCarteira(n)
    }

    fn grade() -> Grade {
        Grade {
            colunas: 6,
            fileiras: 4,
        }
    }

    #[test]
    fn inicio_todos_em_pe_e_carteiras_livres() {
        let o = Ocupacao::default();
        assert_eq!(o.alunos().len(), 3);
        for a in o.alunos() {
            assert_eq!(o.situacao(a.id), Some(Situacao::EmPe));
        }
        for id in ids_carteiras() {
            assert_eq!(o.ocupante(id), None);
        }
    }

    #[test]
    fn sentar_em_carteira_livre_gera_sentou() {
        let mut o = Ocupacao::default();
        assert_eq!(
            o.sentar(ANA, c(7)),
            Ok(vec![Evento::Sentou {
                aluno: ANA,
                carteira: c(7)
            }])
        );
        assert_eq!(o.ocupante(c(7)), Some(ANA));
    }

    #[test]
    fn carteira_ocupada_recusa_sem_mudar_estado() {
        let mut o = Ocupacao::default();
        o.sentar(BRUNO, c(7)).unwrap();
        let antes = o.clone();
        assert_eq!(
            o.sentar(ANA, c(7)),
            Err(Recusa::CarteiraOcupada {
                carteira: c(7),
                por: BRUNO
            })
        );
        assert_eq!(o, antes);
    }

    #[test]
    fn sentar_na_propria_carteira_nao_gera_evento() {
        let mut o = Ocupacao::default();
        o.sentar(ANA, c(7)).unwrap();
        assert_eq!(o.sentar(ANA, c(7)), Ok(vec![]));
        assert_eq!(o.situacao(ANA), Some(Situacao::Sentado(c(7))));
    }

    #[test]
    fn trocar_de_carteira_gera_levantou_e_sentou() {
        let mut o = Ocupacao::default();
        o.sentar(ANA, c(7)).unwrap();
        assert_eq!(
            o.sentar(ANA, c(9)),
            Ok(vec![
                Evento::Levantou {
                    aluno: ANA,
                    carteira: c(7)
                },
                Evento::Sentou {
                    aluno: ANA,
                    carteira: c(9)
                }
            ])
        );
        assert_eq!(o.ocupante(c(7)), None);
        assert_eq!(o.ocupante(c(9)), Some(ANA));
    }

    #[test]
    fn levantar_libera_a_carteira() {
        let mut o = Ocupacao::default();
        o.sentar(ANA, c(7)).unwrap();
        assert_eq!(
            o.levantar(ANA),
            Ok(Evento::Levantou {
                aluno: ANA,
                carteira: c(7)
            })
        );
        assert_eq!(o.situacao(ANA), Some(Situacao::EmPe));
        assert_eq!(o.ocupante(c(7)), None);
    }

    #[test]
    fn levantar_quem_esta_em_pe_recusa() {
        let mut o = Ocupacao::default();
        assert_eq!(o.levantar(ANA), Err(Recusa::JaEstaEmPe(ANA)));
    }

    #[test]
    fn carteira_inexistente_recusa() {
        let mut o = Ocupacao::default();
        for n in [0, 25] {
            assert_eq!(o.sentar(ANA, c(n)), Err(Recusa::CarteiraInexistente(c(n))));
        }
        assert_eq!(o.situacao(ANA), Some(Situacao::EmPe));
    }

    #[test]
    fn aluno_desconhecido_recusa() {
        let mut o = Ocupacao::default();
        let x = IdAluno(99);
        assert_eq!(o.sentar(x, c(1)), Err(Recusa::AlunoDesconhecido(x)));
        assert_eq!(o.levantar(x), Err(Recusa::AlunoDesconhecido(x)));
        assert_eq!(o.soltar(x, None), Err(Recusa::AlunoDesconhecido(x)));
        assert_eq!(o.soltar(x, Some(c(1))), Err(Recusa::AlunoDesconhecido(x)));
        assert_eq!(o.iniciar_escolha(x), None);
    }

    #[test]
    fn soltar_fora_levanta_ou_nao_faz_nada() {
        let mut o = Ocupacao::default();
        assert_eq!(o.soltar(ANA, None), Ok(vec![]));
        o.sentar(ANA, c(7)).unwrap();
        assert_eq!(
            o.soltar(ANA, None),
            Ok(vec![Evento::Levantou {
                aluno: ANA,
                carteira: c(7)
            }])
        );
        assert_eq!(o.situacao(ANA), Some(Situacao::EmPe));
    }

    #[test]
    fn soltar_em_ocupada_mantem_na_carteira_antiga() {
        let mut o = Ocupacao::default();
        o.sentar(ANA, c(3)).unwrap();
        o.sentar(BRUNO, c(7)).unwrap();
        assert_eq!(
            o.soltar(ANA, Some(c(7))),
            Err(Recusa::CarteiraOcupada {
                carteira: c(7),
                por: BRUNO
            })
        );
        assert_eq!(o.situacao(ANA), Some(Situacao::Sentado(c(3))));
    }

    #[test]
    fn escolha_alvo_inicial_e_movimento() {
        let mut o = Ocupacao::default();
        assert_eq!(o.iniciar_escolha(ANA).map(|e| e.alvo), Some(c(1)));
        o.sentar(BRUNO, c(1)).unwrap();
        assert_eq!(o.iniciar_escolha(ANA).map(|e| e.alvo), Some(c(2)));
        o.sentar(ANA, c(9)).unwrap();
        assert_eq!(o.iniciar_escolha(ANA).map(|e| e.alvo), Some(c(9)));

        let lotada: Vec<Aluno> = (1..=25)
            .map(|i| Aluno {
                id: IdAluno(i),
                ..alunos_padrao()[0].clone()
            })
            .collect();
        let mut cheia = Ocupacao::com_alunos(&lotada);
        for i in 1..=24 {
            cheia.sentar(IdAluno(i), c(i)).unwrap();
        }
        assert_eq!(
            cheia.iniciar_escolha(IdAluno(25)).map(|e| e.alvo),
            Some(c(1))
        );

        let e = Escolha {
            aluno: ANA,
            alvo: c(2),
        };
        assert_eq!(e.mover(&grade(), Direcao::Baixo).alvo, c(8));
        let mut o = Ocupacao::default();
        let e = o.iniciar_escolha(ANA).unwrap();
        assert_eq!(
            o.confirmar(&e),
            Ok(vec![Evento::Sentou {
                aluno: ANA,
                carteira: c(1)
            }])
        );
    }

    #[test]
    fn com_alunos_ignora_id_repetido() {
        let repetido = Aluno {
            nome: "Outra".to_string(),
            ..alunos_padrao()[0].clone()
        };
        let o = Ocupacao::com_alunos(&[alunos_padrao()[0].clone(), repetido]);
        assert_eq!(o.alunos().len(), 1);
        assert_eq!(o.aluno(ANA).map(|a| a.nome.as_str()), Some("Ana"));
    }

    #[test]
    fn atualizar_alunos_mantem_quem_fica() {
        let mut o = Ocupacao::default();
        o.sentar(ANA, c(3)).unwrap();
        o.sentar(BRUNO, c(5)).unwrap();
        let davi = Aluno {
            id: IdAluno(4),
            nome: "Davi".to_string(),
            cor: 3,
        };
        let mut nova = alunos_padrao();
        nova.remove(1);
        nova.push(davi);
        o.atualizar_alunos(&nova);
        assert_eq!(o.situacao(ANA), Some(Situacao::Sentado(c(3))));
        assert_eq!(o.situacao(BRUNO), None);
        assert_eq!(o.ocupante(c(5)), None);
        assert_eq!(o.situacao(IdAluno(4)), Some(Situacao::EmPe));
        assert_eq!(o.pode_sentar(IdAluno(4), c(5)), Ok(()));
    }

    #[test]
    fn textos_exatos() {
        let mut o = Ocupacao::default();
        assert_eq!(o.rotulo_aluno(ANA), "Ana, em pé");
        o.sentar(ANA, c(7)).unwrap();
        assert_eq!(o.rotulo_aluno(ANA), "Ana, na carteira 7");
        let sentou = Evento::Sentou {
            aluno: ANA,
            carteira: c(7),
        };
        let levantou = Evento::Levantou {
            aluno: ANA,
            carteira: c(7),
        };
        assert_eq!(o.descrever_evento(&sentou), "Ana sentou na carteira 7");
        assert_eq!(o.descrever_evento(&levantou), "Ana levantou da carteira 7");
        assert_eq!(
            o.descrever_recusa(&Recusa::CarteiraOcupada {
                carteira: c(7),
                por: BRUNO
            }),
            "A carteira 7 está ocupada por Bruno"
        );
        assert_eq!(
            o.descrever_recusa(&Recusa::CarteiraInexistente(c(25))),
            "A carteira 25 não existe"
        );
        assert_eq!(
            o.descrever_recusa(&Recusa::AlunoDesconhecido(IdAluno(99))),
            NOME_DESCONHECIDO
        );
        assert_eq!(
            o.descrever_recusa(&Recusa::JaEstaEmPe(ANA)),
            "Ana já está em pé"
        );
        let livre = Escolha {
            aluno: BRUNO,
            alvo: c(8),
        };
        assert_eq!(
            o.descrever_escolha(&livre),
            "Bruno: carteira 8 (livre). Setas mudam, Enter senta, Esc cancela."
        );
        let ocupada = Escolha {
            aluno: BRUNO,
            alvo: c(7),
        };
        assert_eq!(
            o.descrever_escolha(&ocupada),
            "Bruno: carteira 7 (ocupada por Ana). Setas mudam, Enter senta, Esc cancela."
        );
        assert_eq!(
            AJUDA_ALUNO,
            "Arraste até uma carteira livre. Teclado: Enter pega, setas escolhem, Enter senta, L levanta."
        );
    }

    fn conferir(o: &Ocupacao) {
        let mut ocupadas = std::collections::BTreeSet::new();
        for a in o.alunos() {
            if let Some(Situacao::Sentado(cart)) = o.situacao(a.id) {
                assert!(ocupadas.insert(cart), "carteira {cart:?} com dois alunos");
                assert_eq!(o.ocupante(cart), Some(a.id));
            }
        }
        for id in ids_carteiras() {
            if let Some(a) = o.ocupante(id) {
                assert_eq!(o.situacao(a), Some(Situacao::Sentado(id)));
            }
        }
    }

    fn sequencia(semente: u64) -> Ocupacao {
        let alunos: Vec<Aluno> = (1..=4)
            .map(|i| Aluno {
                id: IdAluno(i),
                ..alunos_padrao()[0].clone()
            })
            .collect();
        let mut o = Ocupacao::com_alunos(&alunos);
        let mut rng = Lcg(semente);
        let (mut sentou, mut levantou) = (0_i64, 0_i64);
        for _ in 0..500 {
            let aluno = IdAluno(1 + rng.proximo(4) as u8);
            let carteira = IdCarteira(rng.proximo(26) as u8);
            let antes = o.clone();
            let resultado = match rng.proximo(3) {
                0 => o.sentar(aluno, carteira),
                1 => o.levantar(aluno).map(|e| vec![e]),
                _ => o.soltar(aluno, (rng.proximo(2) == 0).then_some(carteira)),
            };
            match resultado {
                Ok(eventos) => {
                    for e in eventos {
                        match e {
                            Evento::Sentou { .. } => sentou += 1,
                            Evento::Levantou { .. } => levantou += 1,
                        }
                    }
                }
                Err(_) => assert_eq!(o, antes, "recusa mudou o estado"),
            }
            conferir(&o);
            let sentados = o
                .alunos()
                .iter()
                .filter(|a| matches!(o.situacao(a.id), Some(Situacao::Sentado(_))))
                .count();
            assert_eq!(sentou - levantou, sentados as i64);
        }
        o
    }

    #[test]
    fn sequencia_longa_preserva_invariantes() {
        assert_eq!(sequencia(12345), sequencia(12345));
    }
}
