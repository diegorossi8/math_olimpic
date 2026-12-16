//! Sessão da aula: contagem de 5 s ao sentar e início da aula. Máquina de estados pura: o relógio entra de fora,
//! em segundos (`f64`, a mesma unidade de `egui::InputState::time`). Todos os textos desta funcionalidade ficam aqui.
//!
//! Regras (conferidas pelos testes):
//! 1. **Fases:** `Aguardando` → `Contagem { aluno, carteira, inicio }` → `AulaIniciada { aluno, carteira }`.
//! 2. **Protagonista:** a sessão guarda os presentes em ordem de chegada, alimentada pelos eventos `Sentou` e
//!    `Levantou` de [`crate::ocupacao`]. A contagem e a aula são sempre do protagonista.
//! 3. **Sentou** em `Aguardando` faz esse aluno virar o protagonista e inicia a contagem (`inicio = agora`), com o
//!    evento `ContagemIniciada`.
//! 4. **Outro aluno senta** durante a contagem ou a aula: só entra na fila. A contagem não reinicia; sem evento.
//! 5. **O protagonista levanta durante a contagem:** `ContagemCancelada`. Se ainda houver alguém sentado, a contagem
//!    passa para o presente mais antigo e recomeça do 5 (`ContagemIniciada`); senão volta para `Aguardando`.
//!    Vale o invariante: `Aguardando` se e somente se ninguém está presente.
//! 6. **O protagonista levanta durante a aula:** `AulaEncerrada`, e depois vale a regra 5 (próximo presente ou
//!    `Aguardando`).
//! 7. **Quem não é o protagonista levanta:** sai da fila, sem evento.
//! 8. **Trocar de carteira** chega como `Levantou` seguido de `Sentou`. Sozinho, o aluno recomeça a contagem do 5 na
//!    carteira nova; com outros sentados, a contagem passa para o presente mais antigo e quem trocou vai para o fim.
//! 9. **Fim da contagem:** com `agora - inicio >= 5.0` a sessão emite `AulaIniciada` uma única vez, em
//!    [`Sessao::avancar`]. [`Sessao::registrar`] chama `avancar` antes de aplicar o evento: um levantar aos 5,5 s sem
//!    quadro intermediário produz `[AulaIniciada, AulaEncerrada]`, e não um cancelamento.
//! 10. **Relógio defensivo:** o `Relogio` de `crate::relogio` (o mesmo do motor da aula) começa em `0.0`; um `agora`
//!     não finito ou menor que o último vira o último.
//! 11. **Número visível:** `ceil(5 - decorrido)`, limitado a 1..=5 (0,0 e 0,999 dão 5; 1,0 dá 4; 4,99 dá 1).
//! 12. **Montagem dos testes:** `Levantou` de quem não está na fila é ignorado; `Sentou` de quem já está na fila só
//!     atualiza a carteira. Por isso alunos que já começam sentados na `Ocupacao` não disparam contagem.

use crate::alunos::IdAluno;
use crate::ocupacao::{Evento, Ocupacao, Situacao};
use crate::relogio::Relogio;
use crate::sala::IdCarteira;

/// Duração da contagem antes do início da aula, em segundos.
pub const DURACAO_CONTAGEM: f64 = 5.0;

/// Frase do professor ao começar a aula.
pub const CONVITE: &str = "Vamos começar.";

/// Em que ponto da sessão estamos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fase {
    Aguardando,
    Contagem {
        aluno: IdAluno,
        carteira: IdCarteira,
        /// Momento (segundos) em que a contagem começou.
        inicio: f64,
    },
    AulaIniciada {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
}

/// Fato ocorrido numa transição da sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoSessao {
    ContagemIniciada {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
    ContagemCancelada {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
    /// Inicia o motor da aula (`motor::Regencia::reagir`).
    AulaIniciada {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
    AulaEncerrada {
        aluno: IdAluno,
        carteira: IdCarteira,
    },
}

/// O que a lousa mostra agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConteudoLousa {
    Identidade,
    Contagem {
        chamada: String,
        numero: u8,
    },
    Inicio {
        saudacao: String,
        convite: &'static str,
    },
}

/// Estado da sessão: fase, presentes em ordem de chegada e último instante visto.
#[derive(Debug, Clone, PartialEq)]
pub struct Sessao {
    fase: Fase,
    presentes: Vec<(IdAluno, IdCarteira)>,
    relogio: Relogio,
}

impl Default for Sessao {
    fn default() -> Self {
        Sessao {
            fase: Fase::Aguardando,
            presentes: Vec::new(),
            relogio: Relogio::default(),
        }
    }
}

impl Sessao {
    pub fn fase(&self) -> Fase {
        self.fase
    }

    /// Faz o tempo andar até `agora`; devolve `AulaIniciada` se a contagem terminou (regra 9).
    pub fn avancar(&mut self, agora: f64) -> Vec<EventoSessao> {
        let agora = self.relogio.marcar(agora);
        match self.fase {
            Fase::Contagem {
                aluno,
                carteira,
                inicio,
            } if agora - inicio >= DURACAO_CONTAGEM => {
                self.fase = Fase::AulaIniciada { aluno, carteira };
                vec![EventoSessao::AulaIniciada { aluno, carteira }]
            }
            _ => vec![],
        }
    }

    /// Aplica um evento de ocupação (regras 3 a 8 e 12), depois de avançar o relógio até `agora`.
    pub fn registrar(&mut self, evento: &Evento, agora: f64) -> Vec<EventoSessao> {
        let mut saida = self.avancar(agora);
        let agora = self.relogio.ultimo();
        match *evento {
            Evento::Sentou { aluno, carteira } => {
                if let Some(p) = self.presentes.iter_mut().find(|p| p.0 == aluno) {
                    p.1 = carteira;
                } else {
                    self.presentes.push((aluno, carteira));
                    if self.fase == Fase::Aguardando {
                        saida.extend(self.comecar(aluno, carteira, agora));
                    }
                }
            }
            Evento::Levantou { aluno, .. } => {
                let Some(pos) = self.presentes.iter().position(|p| p.0 == aluno) else {
                    return saida;
                };
                self.presentes.remove(pos);
                let encerrado = match self.fase {
                    Fase::Contagem {
                        aluno: a, carteira, ..
                    } if a == aluno => Some(EventoSessao::ContagemCancelada { aluno: a, carteira }),
                    Fase::AulaIniciada { aluno: a, carteira } if a == aluno => {
                        Some(EventoSessao::AulaEncerrada { aluno: a, carteira })
                    }
                    _ => None,
                };
                if let Some(e) = encerrado {
                    saida.push(e);
                    self.fase = Fase::Aguardando;
                    if let Some(&(proximo, carteira)) = self.presentes.first() {
                        saida.extend(self.comecar(proximo, carteira, agora));
                    }
                }
            }
        }
        saida
    }

    fn comecar(&mut self, aluno: IdAluno, carteira: IdCarteira, inicio: f64) -> [EventoSessao; 1] {
        self.fase = Fase::Contagem {
            aluno,
            carteira,
            inicio,
        };
        [EventoSessao::ContagemIniciada { aluno, carteira }]
    }

    /// Número da contagem em `agora` (regra 11); `None` fora de `Contagem`. Não muda o estado.
    pub fn numero(&self, agora: f64) -> Option<u8> {
        let Fase::Contagem { inicio, .. } = self.fase else {
            return None;
        };
        let decorrido = (self.relogio.ver(agora) - inicio).max(0.0);
        Some((DURACAO_CONTAGEM - decorrido).ceil().clamp(1.0, 5.0) as u8)
    }

    /// Segundos até o número da lousa mudar (para o repaint); só em `Contagem`, sempre em `[0.001, 1.0]`.
    pub fn ate_proxima_mudanca(&self, agora: f64) -> Option<f64> {
        let Fase::Contagem { inicio, .. } = self.fase else {
            return None;
        };
        let decorrido = (self.relogio.ver(agora) - inicio).max(0.0);
        let restante = DURACAO_CONTAGEM - decorrido;
        Some((restante - (restante.ceil() - 1.0)).clamp(0.001, 1.0))
    }

    /// O que a lousa deve mostrar em `agora` (Ana, a aula começa em 5 / Olá, Ana!).
    pub fn conteudo_lousa(&self, agora: f64, ocupacao: &Ocupacao) -> ConteudoLousa {
        match self.fase {
            Fase::Aguardando => ConteudoLousa::Identidade,
            Fase::Contagem { aluno, .. } => ConteudoLousa::Contagem {
                chamada: format!("{}, a aula começa em", ocupacao.nome(aluno)),
                numero: self.numero(agora).unwrap_or(1),
            },
            Fase::AulaIniciada { aluno, .. } => ConteudoLousa::Inicio {
                saudacao: format!("Olá, {}!", ocupacao.nome(aluno)),
                convite: CONVITE,
            },
        }
    }
}

/// Aviso para o evento, quando ele merece um (só cancelamento e encerramento). O trecho "levantou da
/// carteira" vem de `Ocupacao::descrever_evento` (fonte única do texto).
pub fn aviso(e: &EventoSessao, ocupacao: &Ocupacao) -> Option<String> {
    let (aluno, carteira, desfecho) = match *e {
        EventoSessao::ContagemCancelada { aluno, carteira } => {
            (aluno, carteira, "contagem cancelada")
        }
        EventoSessao::AulaEncerrada { aluno, carteira } => (aluno, carteira, "aula encerrada"),
        EventoSessao::ContagemIniciada { .. } | EventoSessao::AulaIniciada { .. } => return None,
    };
    let levantou = ocupacao.descrever_evento(&Evento::Levantou { aluno, carteira });
    Some(format!("{levantou}: {desfecho}"))
}

/// Aviso para os eventos de sessão de um mesmo comando (`ocupacao` já reflete o comando). O último aviso vence.
/// Uma troca de carteira chega como cancelamento (ou encerramento) seguido de nova contagem: se quem trocou
/// continua sentado na carteira `n`, o aviso diz isso e o desfecho, em vez de "levantou". O desfecho é
/// "contagem reiniciada" (a contagem recomeça com o mesmo aluno) ou "a contagem passou para {Y}"; no encerramento
/// da aula ganha o prefixo "aula encerrada, ". Quem levantou de verdade fica com o texto de [`aviso`].
pub fn aviso_lote(eventos: &[EventoSessao], ocupacao: &Ocupacao) -> Option<String> {
    let mut resultado = None;
    for (i, e) in eventos.iter().enumerate() {
        let (aluno, prefixo) = match *e {
            EventoSessao::ContagemCancelada { aluno, .. } => (aluno, ""),
            EventoSessao::AulaEncerrada { aluno, .. } => (aluno, "aula encerrada, "),
            EventoSessao::ContagemIniciada { .. } | EventoSessao::AulaIniciada { .. } => continue,
        };
        let aviso_do_evento = match (ocupacao.situacao(aluno), eventos.get(i + 1)) {
            (
                Some(Situacao::Sentado(n)),
                Some(&EventoSessao::ContagemIniciada { aluno: novo, .. }),
            ) => {
                let desfecho = if novo == aluno {
                    "contagem reiniciada".to_string()
                } else {
                    format!("a contagem passou para {}", ocupacao.nome(novo))
                };
                Some(format!(
                    "{} trocou para a carteira {}: {prefixo}{desfecho}",
                    ocupacao.nome(aluno),
                    n.0
                ))
            }
            (Some(Situacao::Sentado(_)), _) => None,
            _ => aviso(e, ocupacao),
        };
        resultado = aviso_do_evento.or(resultado);
    }
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alunos::{Aluno, alunos_padrao};
    use crate::teste_aux::Lcg;

    const ANA: IdAluno = IdAluno(1);
    const BRUNO: IdAluno = IdAluno(2);
    const CLARA: IdAluno = IdAluno(3);

    fn c(n: u8) -> IdCarteira {
        IdCarteira(n)
    }

    fn sentou(aluno: IdAluno, n: u8) -> Evento {
        Evento::Sentou {
            aluno,
            carteira: c(n),
        }
    }

    fn levantou(aluno: IdAluno, n: u8) -> Evento {
        Evento::Levantou {
            aluno,
            carteira: c(n),
        }
    }

    fn iniciada(aluno: IdAluno, n: u8) -> EventoSessao {
        EventoSessao::ContagemIniciada {
            aluno,
            carteira: c(n),
        }
    }

    fn cancelada(aluno: IdAluno, n: u8) -> EventoSessao {
        EventoSessao::ContagemCancelada {
            aluno,
            carteira: c(n),
        }
    }

    fn aula(aluno: IdAluno, n: u8) -> EventoSessao {
        EventoSessao::AulaIniciada {
            aluno,
            carteira: c(n),
        }
    }

    fn encerrada(aluno: IdAluno, n: u8) -> EventoSessao {
        EventoSessao::AulaEncerrada {
            aluno,
            carteira: c(n),
        }
    }

    /// Ana sentada na carteira 7 aos 10,0 s.
    fn com_ana() -> Sessao {
        let mut s = Sessao::default();
        assert_eq!(s.registrar(&sentou(ANA, 7), 10.0), [iniciada(ANA, 7)]);
        s
    }

    fn eh_contagem(s: &Sessao) -> bool {
        matches!(s.fase(), Fase::Contagem { .. })
    }

    #[test]
    fn inicio_aguardando() {
        assert_eq!(Sessao::default().fase(), Fase::Aguardando);
    }

    #[test]
    fn sentar_inicia_contagem_de_5() {
        let s = com_ana();
        assert_eq!(s.numero(10.0), Some(5));
        assert_eq!(
            s.fase(),
            Fase::Contagem {
                aluno: ANA,
                carteira: c(7),
                inicio: 10.0
            }
        );
    }

    #[test]
    fn numeros_de_5_a_1() {
        let s = com_ana();
        let vistos: Vec<Option<u8>> = [0.0, 0.5, 0.999, 1.0, 2.0, 3.0, 4.0, 4.99]
            .iter()
            .map(|d| s.numero(10.0 + d))
            .collect();
        let esperado: Vec<Option<u8>> = [5, 5, 5, 4, 3, 2, 1, 1].iter().map(|n| Some(*n)).collect();
        assert_eq!(vistos, esperado);
    }

    #[test]
    fn aos_4_99_ainda_conta() {
        let mut s = com_ana();
        assert_eq!(s.avancar(14.99), []);
        assert!(eh_contagem(&s));
    }

    #[test]
    fn aos_5_00_exatos_a_aula_comeca() {
        let mut s = com_ana();
        assert_eq!(s.avancar(15.0), [aula(ANA, 7)]);
        assert_eq!(s.numero(15.0), None);
        assert_eq!(
            s.fase(),
            Fase::AulaIniciada {
                aluno: ANA,
                carteira: c(7)
            }
        );
        assert_eq!(s.avancar(20.0), []);
    }

    #[test]
    fn levantar_aos_2s_cancela() {
        let mut s = com_ana();
        assert_eq!(s.registrar(&levantou(ANA, 7), 12.0), [cancelada(ANA, 7)]);
        assert_eq!(s.fase(), Fase::Aguardando);
        assert_eq!(s.avancar(100.0), []);
    }

    #[test]
    fn levantar_depois_de_5s_sem_quadro_inicia_e_encerra() {
        let mut s = com_ana();
        assert_eq!(
            s.registrar(&levantou(ANA, 7), 15.5),
            [aula(ANA, 7), encerrada(ANA, 7)]
        );
        assert_eq!(s.fase(), Fase::Aguardando);
    }

    #[test]
    fn outro_senta_durante_a_contagem_nao_reinicia() {
        let mut s = com_ana();
        assert_eq!(s.registrar(&sentou(BRUNO, 8), 11.0), []);
        assert_eq!(s.numero(11.0), Some(4));
        assert_eq!(s.avancar(15.0), [aula(ANA, 7)]);
    }

    #[test]
    fn contagem_passa_para_o_presente_mais_antigo() {
        let mut s = com_ana();
        s.registrar(&sentou(BRUNO, 8), 11.0);
        s.registrar(&sentou(CLARA, 9), 11.5);
        assert_eq!(
            s.registrar(&levantou(ANA, 7), 12.0),
            [cancelada(ANA, 7), iniciada(BRUNO, 8)]
        );
        assert_eq!(s.avancar(16.99), []);
        assert_eq!(s.avancar(17.0), [aula(BRUNO, 8)]);
    }

    #[test]
    fn outro_levanta_nao_afeta() {
        let mut s = com_ana();
        s.registrar(&sentou(BRUNO, 8), 11.0);
        assert_eq!(s.registrar(&levantou(BRUNO, 8), 12.0), []);
        assert_eq!(s.avancar(15.0), [aula(ANA, 7)]);
    }

    #[test]
    fn trocar_de_carteira_sozinho_reinicia() {
        let mut s = com_ana();
        let a = s.registrar(&levantou(ANA, 7), 12.0);
        let b = s.registrar(&sentou(ANA, 9), 12.0);
        assert_eq!([a, b].concat(), [cancelada(ANA, 7), iniciada(ANA, 9)]);
        assert_eq!(s.avancar(16.99), []);
        assert_eq!(s.avancar(17.0), [aula(ANA, 9)]);
    }

    #[test]
    fn trocar_de_carteira_com_outros_passa_a_vez() {
        let mut s = com_ana();
        s.registrar(&sentou(BRUNO, 8), 11.0);
        let a = s.registrar(&levantou(ANA, 7), 12.0);
        let b = s.registrar(&sentou(ANA, 9), 12.0);
        assert_eq!([a, b].concat(), [cancelada(ANA, 7), iniciada(BRUNO, 8)]);
        // Ana foi para o fim da fila: quando Bruno sair, a vez é dela.
        assert_eq!(
            s.registrar(&levantou(BRUNO, 8), 13.0),
            [cancelada(BRUNO, 8), iniciada(ANA, 9)]
        );
    }

    #[test]
    fn durante_a_aula() {
        let mut s = com_ana();
        s.avancar(15.0);
        assert_eq!(s.registrar(&sentou(BRUNO, 8), 16.0), []);
        assert_eq!(s.registrar(&levantou(BRUNO, 8), 17.0), []);
        assert_eq!(s.registrar(&sentou(CLARA, 9), 18.0), []);
        assert_eq!(
            s.registrar(&levantou(ANA, 7), 19.0),
            [encerrada(ANA, 7), iniciada(CLARA, 9)]
        );
        assert_eq!(
            s.registrar(&levantou(CLARA, 9), 19.5),
            [cancelada(CLARA, 9)]
        );
        assert_eq!(s.fase(), Fase::Aguardando);
        let mut s = com_ana();
        s.avancar(15.0);
        assert_eq!(s.registrar(&levantou(ANA, 7), 16.0), [encerrada(ANA, 7)]);
    }

    #[test]
    fn tempo_nao_volta_nem_aceita_nan() {
        let mut s = com_ana();
        s.avancar(15.0);
        let antes = s.clone();
        assert_eq!(s.avancar(3.0), []);
        assert_eq!(s, antes);

        let mut s = com_ana();
        let antes = s.fase();
        for ruim in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(s.avancar(ruim), []);
            assert_eq!(s.fase(), antes);
        }
        assert_eq!(s.numero(f64::NAN), Some(5));
        assert_eq!(s.numero(f64::INFINITY), Some(5));
        assert_eq!(s.numero(3.0), Some(5));
    }

    #[test]
    fn montagem_ignora_quem_nao_esta_na_fila() {
        let mut s = Sessao::default();
        assert_eq!(s.registrar(&levantou(ANA, 7), 5.0), []);
        assert_eq!(s.fase(), Fase::Aguardando);
        let mut s = com_ana();
        assert_eq!(s.registrar(&sentou(ANA, 9), 11.0), []);
        assert!(eh_contagem(&s));
    }

    #[test]
    fn ate_proxima_mudanca_entre_0_e_1() {
        let s = com_ana();
        let perto = |d: f64, esperado: f64| {
            let v = s.ate_proxima_mudanca(10.0 + d).expect("em contagem");
            assert!((v - esperado).abs() < 1e-9, "{d}: {v} != {esperado}");
        };
        perto(0.0, 1.0);
        perto(0.7, 0.3);
        perto(4.99, 0.01);
        perto(1.0, 1.0);
        let v = s.ate_proxima_mudanca(f64::NAN).unwrap();
        assert!((0.001..=1.0).contains(&v));
        assert_eq!(Sessao::default().ate_proxima_mudanca(10.0), None);
        let mut s = com_ana();
        s.avancar(15.0);
        assert_eq!(s.ate_proxima_mudanca(15.0), None);
    }

    #[test]
    fn textos_exatos() {
        let o = Ocupacao::default();
        let mut s = Sessao::default();
        assert_eq!(s.conteudo_lousa(1.0, &o), ConteudoLousa::Identidade);
        s.registrar(&sentou(ANA, 7), 10.0);
        assert_eq!(
            s.conteudo_lousa(11.0, &o),
            ConteudoLousa::Contagem {
                chamada: "Ana, a aula começa em".to_string(),
                numero: 4
            }
        );
        s.avancar(15.0);
        assert_eq!(
            s.conteudo_lousa(15.0, &o),
            ConteudoLousa::Inicio {
                saudacao: "Olá, Ana!".to_string(),
                convite: "Vamos começar."
            }
        );
        assert_eq!(CONVITE, "Vamos começar.");
        assert_eq!(
            aviso(&cancelada(ANA, 7), &o).as_deref(),
            Some("Ana levantou da carteira 7: contagem cancelada")
        );
        assert_eq!(
            aviso(&encerrada(BRUNO, 3), &o).as_deref(),
            Some("Bruno levantou da carteira 3: aula encerrada")
        );
        assert_eq!(aviso(&iniciada(ANA, 7), &o), None);
        assert_eq!(aviso(&aula(ANA, 7), &o), None);
        let x = IdAluno(99);
        assert_eq!(
            aviso(&cancelada(x, 1), &o).as_deref(),
            Some("Aluno desconhecido levantou da carteira 1: contagem cancelada")
        );
        let mut s = Sessao::default();
        s.registrar(&sentou(x, 1), 1.0);
        assert_eq!(
            s.conteudo_lousa(1.0, &o),
            ConteudoLousa::Contagem {
                chamada: "Aluno desconhecido, a aula começa em".to_string(),
                numero: 5
            }
        );
        // 25 alunos: o nome vem de `Ocupacao::nome`.
        let muitos: Vec<Aluno> = (1..=25)
            .map(|i| Aluno {
                id: IdAluno(i),
                ..alunos_padrao()[1].clone()
            })
            .collect();
        let o = Ocupacao::com_alunos(&muitos);
        assert_eq!(
            aviso(&cancelada(IdAluno(25), 24), &o).as_deref(),
            Some("Bruno levantou da carteira 24: contagem cancelada")
        );
    }

    #[test]
    fn aviso_de_troca_de_carteira() {
        let mut o = Ocupacao::default();
        let mut s = Sessao::default();
        o.sentar(ANA, c(7)).unwrap();
        s.registrar(&sentou(ANA, 7), 10.0);
        // Ana sozinha troca da 7 para a 9: levantou e sentou.
        let mut lote = Vec::new();
        for e in o.soltar(ANA, Some(c(9))).unwrap() {
            lote.extend(s.registrar(&e, 12.0));
        }
        assert_eq!(
            aviso_lote(&lote, &o).as_deref(),
            Some("Ana trocou para a carteira 9: contagem reiniciada")
        );
        // Levantar de verdade continua com o texto de sempre.
        let mut lote = Vec::new();
        for e in o.soltar(ANA, None).unwrap() {
            lote.extend(s.registrar(&e, 13.0));
        }
        assert_eq!(
            aviso_lote(&lote, &o).as_deref(),
            Some("Ana levantou da carteira 9: contagem cancelada")
        );
    }

    #[test]
    fn aviso_de_troca_com_outro_sentado_diz_quem_herdou() {
        let mut o = Ocupacao::default();
        let mut s = Sessao::default();
        o.sentar(ANA, c(7)).unwrap();
        s.registrar(&sentou(ANA, 7), 10.0);
        o.sentar(BRUNO, c(8)).unwrap();
        s.registrar(&sentou(BRUNO, 8), 11.0);
        let mut lote = Vec::new();
        for e in o.soltar(ANA, Some(c(9))).unwrap() {
            lote.extend(s.registrar(&e, 12.0));
        }
        assert_eq!(
            aviso_lote(&lote, &o).as_deref(),
            Some("Ana trocou para a carteira 9: a contagem passou para Bruno")
        );
    }

    #[test]
    fn aviso_de_troca_durante_a_aula() {
        let mut o = Ocupacao::default();
        let mut s = Sessao::default();
        o.sentar(ANA, c(7)).unwrap();
        s.registrar(&sentou(ANA, 7), 10.0);
        s.avancar(15.0);
        let mut lote = Vec::new();
        for e in o.soltar(ANA, Some(c(9))).unwrap() {
            lote.extend(s.registrar(&e, 16.0));
        }
        assert_eq!(
            aviso_lote(&lote, &o).as_deref(),
            Some("Ana trocou para a carteira 9: aula encerrada, contagem reiniciada")
        );
        assert_eq!(aviso_lote(&[], &o), None);
    }

    #[test]
    fn aviso_de_troca_com_outro_durante_a_aula() {
        let mut o = Ocupacao::default();
        let mut s = Sessao::default();
        o.sentar(ANA, c(7)).unwrap();
        s.registrar(&sentou(ANA, 7), 10.0);
        o.sentar(BRUNO, c(8)).unwrap();
        s.registrar(&sentou(BRUNO, 8), 11.0);
        s.avancar(15.0);
        let mut lote = Vec::new();
        for e in o.soltar(ANA, Some(c(9))).unwrap() {
            lote.extend(s.registrar(&e, 16.0));
        }
        assert_eq!(
            aviso_lote(&lote, &o).as_deref(),
            Some("Ana trocou para a carteira 9: aula encerrada, a contagem passou para Bruno")
        );
    }

    /// Resultado de uma sequência: todos os eventos da sessão, em ordem.
    fn sequencia(semente: u64) -> Vec<EventoSessao> {
        let alunos: Vec<Aluno> = (1..=4)
            .map(|i| Aluno {
                id: IdAluno(i),
                ..alunos_padrao()[0].clone()
            })
            .collect();
        let mut o = Ocupacao::com_alunos(&alunos);
        let mut s = Sessao::default();
        let mut rng = Lcg(semente);
        let mut t = 1000.0_f64;
        let mut inicio: Option<f64> = None;
        let (mut iniciadas, mut aulas) = (0, 0);
        let mut todos = Vec::new();
        for _ in 0..500 {
            t += rng.proximo(2001) as f64 / 1000.0;
            let aluno = IdAluno(1 + rng.proximo(4) as u8);
            let carteira = IdCarteira(rng.proximo(26) as u8);
            let resultado = match rng.proximo(3) {
                0 => o.sentar(aluno, carteira),
                1 => o.levantar(aluno).map(|e| vec![e]),
                _ => o.soltar(aluno, (rng.proximo(2) == 0).then_some(carteira)),
            };
            let mut saida: Vec<EventoSessao> = resultado
                .map(|evs| evs.iter().flat_map(|e| s.registrar(e, t)).collect())
                .unwrap_or_default();
            if rng.proximo(2) == 0 {
                saida.extend(s.avancar(t));
            }
            for e in &saida {
                match e {
                    EventoSessao::ContagemIniciada { .. } => {
                        iniciadas += 1;
                        inicio = Some(t);
                    }
                    EventoSessao::AulaIniciada { .. } => {
                        aulas += 1;
                        let i = inicio.expect("aula sem contagem");
                        assert!(t - i >= DURACAO_CONTAGEM, "aula aos {} de {i}", t - i);
                    }
                    EventoSessao::ContagemCancelada { .. } | EventoSessao::AulaEncerrada { .. } => {
                        inicio = None;
                    }
                }
            }
            todos.extend(saida);
            let sentados = o
                .alunos()
                .iter()
                .any(|a| matches!(o.situacao(a.id), Some(Situacao::Sentado(_))));
            assert_eq!(s.fase() == Fase::Aguardando, !sentados, "invariante (a)");
            if let Fase::Contagem {
                aluno, carteira, ..
            }
            | Fase::AulaIniciada { aluno, carteira } = s.fase()
            {
                assert_eq!(o.situacao(aluno), Some(Situacao::Sentado(carteira)));
            }
            assert!(aulas <= iniciadas);
        }
        assert!(
            iniciadas > 0 && aulas > 0,
            "a sequência não exercitou a aula"
        );
        todos
    }

    #[test]
    fn sequencia_aleatoria_preserva_invariantes() {
        assert_eq!(sequencia(12345), sequencia(12345));
        assert_eq!(sequencia(7), sequencia(7));
    }
}
