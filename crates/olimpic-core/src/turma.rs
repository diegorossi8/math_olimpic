//! A turma: quem é o **aluno em foco** e o progresso de cada aluno lado a lado (item 14).
//!
//! # Decisão de migração
//!
//! Os guardados `v1` (caderno de erros, histórico de provas e progresso da trilha) **não mudam** de chave, versão nem
//! forma, e nada é reescrito ao abrir o app. Cada registro traz o nome do aluno e, desde o item 16, o `aluno_id`; a
//! migração acontece **na leitura**: [`crate::alunos::dono_do_registro`] diz de quem é cada um (as regras R1 a R4 estão
//! em [`crate::alunos`]). Um registro antigo, sem id, é do aluno padrão de mesmo nome; qualquer outro nome (o `"Aluno"`
//! das provas feitas sem ninguém sentado) é de **Ana** ([`crate::alunos::DONO_DOS_REGISTROS_SEM_ALUNO`]), porque antes
//! do item 14 o app era de um aluno só e Ana é a 1ª da lista e o aluno em foco ao abrir. Daqui em diante nenhuma
//! gravação nova usa `"Aluno"`: a prova é assinada pelo aluno em foco (`ALUNO_SEM_CARTEIRA` fica só como a assinatura
//! antiga).
//!
//! # Regras (fonte única; os planos e as telas só citam estes números)
//!
//! - **F1 — Aluno em foco:** é de quem são a trilha, a revisão, a prontidão, o histórico, o caderno da sala e a prova.
//!   Ao abrir o app, é o 1º da lista do cadastro (Ana, na turma padrão).
//! - **F2 — A vez manda:** `ContagemIniciada { aluno }` e `AulaIniciada { aluno }` fazem `aluno` virar o foco. Por isso,
//!   com a fase da sessão diferente de `Aguardando`, o foco é sempre o protagonista.
//! - **F3 — Trocar o foco:** só com a sessão em `Aguardando` e só para um aluno do cadastro. Com a aula em
//!   andamento a troca é recusada (a exceção é escolher o próprio protagonista, que já é o foco) e o seletor mostra os
//!   outros alunos desabilitados, com a dica [`dica_da_vez`].
//! - **F4 — A aula de quem senta:** no `ContagemIniciada { aluno }`, a sala passa a dar a aula da vez **desse aluno**
//!   ([`TrilhaDaTurma::aula_da_vez`]), também quando a vez passa de um aluno a outro. Sem aula em andamento, a sala
//!   mostra a aula da vez do aluno em foco. A aula de agora não troca do início da contagem até o fim.
//! - **F5 — A escolha da aula é por aluno:** escolher uma aula na trilha de Bruno não muda a aula da vez de Ana.
//!   Concluir uma aula limpa só a escolha do dono da conclusão ([`TrilhaDaTurma::registrar`]).
//!
//! # O cartão de cada aluno
//!
//! [`visao_da_turma`] monta um [`CartaoDoAluno`] por aluno, com estas linhas, nesta ordem:
//! 1. o resumo da trilha ([`linha_do_resumo`]);
//! 2. a próxima aula ([`linha_da_proxima`]);
//! 3. `"Caderno de erros: {a} ativa(s) · {v} para revisar hoje"`;
//! 4. `"Provas feitas: {s} simulado(s) e {t} treino(s)"`;
//! 5. `"Última prova: "` e o cabeçalho da prova mais nova ([`cabecalho_do_registro`]), ou `"Última prova: nenhuma ainda."`;
//! 6. `"Última atividade: dd/mm/aaaa"`, a maior data entre as aulas, as provas e as páginas do caderno do aluno, ou
//!    `"Última atividade: nenhuma ainda."`.
//!
//! Cada cartão traz também o cadastro ([`EdicaoDoCartao`]): os botões "Renomear X" e "Remover X", o campo do novo nome ou
//! a confirmação da remoção (regras C5 a C7 de [`crate::cadastro`]). Depois dos cartões vêm o campo do aluno novo e o aviso
//! da turma cheia ou da aula em andamento ([`VisaoTurma`]).

use std::collections::BTreeMap;

use crate::alunos::{Aluno, IdAluno, nome_em};
use crate::cadastro::{
    DICA_EDITAR_DEPOIS_DA_AULA, DICA_NOME, ModoDaEdicao, ROTULO_CANCELAR, ROTULO_INCLUIR,
    ROTULO_SALVAR_NOME, RecusaDoCadastro, edicao_permitida, linha_do_que_fica, pergunta_remover,
    pode_remover, rotulo_campo_novo, rotulo_campo_renomear, rotulo_confirmar_remocao,
    rotulo_remover, rotulo_renomear, turma_cheia,
};
use crate::caderno::{CadernoErros, Origem};
use crate::curriculo::MapaValido;
use crate::data::Data;
use crate::historico::{HistoricoDeProvas, cabecalho_do_registro};
use crate::sessao::{EventoSessao, Fase};
use crate::trilha::tela::{ContextoDoEstudo, rotulo_acessivel};
use crate::trilha::{
    Progresso, TrilhaDaTurma, linha_da_proxima, linha_do_resumo, progresso_do_resumo,
};

/// O rótulo do seletor de aluno.
pub const ROTULO_SELETOR: &str = "Aluno:";
/// A marca ao lado do nome do aluno em foco no cartão da turma.
pub const MARCA_EM_FOCO: &str = "(em foco)";
/// O título da aba da turma.
pub const TITULO_TURMA: &str = "Progresso da turma";

/// Por que o foco não trocou (regra F3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDoFoco {
    /// A aula está em andamento (contagem ou aula): `de` é quem está na vez.
    AulaEmAndamento { de: IdAluno },
    /// O id não é de nenhum aluno da lista.
    AlunoDesconhecido,
}

/// O aluno em foco (regras F1 a F3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlunoEmFoco(IdAluno);

impl Default for AlunoEmFoco {
    /// O 1º aluno da turma padrão (regra F1).
    fn default() -> Self {
        Self(crate::alunos::ID_ANA)
    }
}

/// Quem está na vez da aula, se a sessão não está `Aguardando`.
fn protagonista(fase: Fase) -> Option<IdAluno> {
    match fase {
        Fase::Aguardando => None,
        Fase::Contagem { aluno, .. } | Fase::AulaIniciada { aluno, .. } => Some(aluno),
    }
}

/// A regra F3: a troca para `aluno` vale com a sessão em `Aguardando` ou se `aluno` é quem está na vez.
fn aceita_trocar_para(aluno: IdAluno, fase: Fase) -> bool {
    protagonista(fase).is_none_or(|de| de == aluno)
}

/// A dica do seletor com a aula em andamento: "Ana está na vez da aula: troque de aluno depois que a aula acabar."
pub fn dica_da_vez(de: IdAluno, alunos: &[Aluno]) -> String {
    format!(
        "{} está na vez da aula: troque de aluno depois que a aula acabar.",
        nome_em(alunos, de)
    )
}

impl AlunoEmFoco {
    pub fn id(&self) -> IdAluno {
        self.0
    }

    pub fn nome(&self, alunos: &[Aluno]) -> String {
        nome_em(alunos, self.0).to_string()
    }

    /// Volta ao 1º da lista se o aluno em foco não está mais nela (regra C8 do cadastro).
    pub fn garantir_em(&mut self, alunos: &[Aluno]) {
        if alunos.iter().all(|a| a.id != self.0)
            && let Some(primeiro) = alunos.first()
        {
            self.0 = primeiro.id;
        }
    }

    /// Regra F2: quem inicia a contagem ou a aula vira o foco.
    pub fn reagir(&mut self, eventos: &[EventoSessao]) {
        for e in eventos {
            if let EventoSessao::ContagemIniciada { aluno, .. }
            | EventoSessao::AulaIniciada { aluno, .. } = e
            {
                self.0 = *aluno;
            }
        }
    }

    /// Regra F3: troca o foco para `aluno`, só com a sessão em `Aguardando` (ou para quem está na vez).
    pub fn escolher(
        &mut self,
        aluno: IdAluno,
        fase: Fase,
        alunos: &[Aluno],
    ) -> Result<(), RecusaDoFoco> {
        if alunos.iter().all(|a| a.id != aluno) {
            return Err(RecusaDoFoco::AlunoDesconhecido);
        }
        if !aceita_trocar_para(aluno, fase) {
            let de = protagonista(fase).unwrap_or(aluno);
            return Err(RecusaDoFoco::AulaEmAndamento { de });
        }
        self.0 = aluno;
        Ok(())
    }

    /// O seletor de aluno pronto para desenhar.
    pub fn seletor(&self, fase: Fase, alunos: &[Aluno]) -> VisaoSeletor {
        VisaoSeletor {
            rotulo: ROTULO_SELETOR,
            itens: alunos
                .iter()
                .map(|a| {
                    let selecionado = a.id == self.0;
                    ItemDoSeletor {
                        id: a.id,
                        nome: a.nome.clone(),
                        selecionado,
                        habilitado: aceita_trocar_para(a.id, fase),
                        rotulo_acessivel: rotulo_acessivel(&a.nome, selecionado),
                    }
                })
                .collect(),
            dica: protagonista(fase).map(|de| dica_da_vez(de, alunos)),
        }
    }
}

/// Um aluno no seletor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDoSeletor {
    pub id: IdAluno,
    pub nome: String,
    pub selecionado: bool,
    pub habilitado: bool,
    /// O que um leitor de tela lê ("Ana, selecionada").
    pub rotulo_acessivel: String,
}

/// O seletor de aluno em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoSeletor {
    pub rotulo: &'static str,
    pub itens: Vec<ItemDoSeletor>,
    /// Por que os outros alunos estão desabilitados, quando estão.
    pub dica: Option<String>,
}

/// O cartão de um aluno na aba da turma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CartaoDoAluno {
    pub id: IdAluno,
    /// O nome do aluno.
    pub titulo: String,
    /// As aulas dominadas sobre o total: a barra do cartão (a mesma conta da 1ª linha).
    pub progresso: Progresso,
    /// É o aluno em foco.
    pub em_foco: bool,
    /// As linhas do cartão, na ordem do doc do módulo.
    pub linhas: Vec<String>,
    /// "Ver a trilha de Ana".
    pub rotulo_botao: String,
    /// O botão vale (regra F3).
    pub habilitado: bool,
    /// Os botões do cadastro, o campo de renomear ou a confirmação de remover (regras C5 a C7).
    pub edicao: EdicaoDoCartao,
}

/// Um botão do cadastro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotaoDaTurma {
    pub rotulo: String,
    pub habilitado: bool,
}

/// Um campo de nome com o botão que o confirma (o aluno novo ou o novo nome de um aluno).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampoDoNome {
    pub rotulo_acessivel: String,
    pub dica: &'static str,
    pub rotulo_botao: &'static str,
    /// O botão que desiste (só ao renomear).
    pub cancelar: Option<&'static str>,
    /// Por que o nome digitado não valeu.
    pub mensagem: Option<String>,
}

/// O que o cartão de um aluno oferece do cadastro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdicaoDoCartao {
    Botoes {
        renomear: BotaoDaTurma,
        remover: BotaoDaTurma,
    },
    Renomeando(CampoDoNome),
    Removendo {
        pergunta: String,
        /// O que acontece com os registros de quem sai ([`linha_do_que_fica`]).
        linha: String,
        confirmar: String,
        cancelar: &'static str,
    },
}

/// A aba da turma em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoTurma {
    pub titulo: &'static str,
    pub cartoes: Vec<CartaoDoAluno>,
    /// O campo do aluno novo: só com nada em edição, com a turma por completar e a sessão em `Aguardando`.
    pub novo: Option<CampoDoNome>,
    /// A turma está cheia, ou a aula em andamento trava o cadastro.
    pub aviso: Option<String>,
}

/// A maior data entre as aulas, as provas e as páginas do caderno (já separadas por aluno).
fn ultima_atividade(
    trilha: &crate::trilha::ProgressoDaTrilha,
    historico: &HistoricoDeProvas,
    caderno: &CadernoErros,
) -> Option<Data> {
    let aulas = trilha.aulas().iter().map(|a| a.ultima_em);
    let provas = historico.provas().iter().map(|p| p.data);
    let paginas = caderno.entradas().iter().map(|e| e.base_agenda);
    aulas.chain(provas).chain(paginas).max()
}

/// O que o cartão de `a` oferece do cadastro (regras C5 a C7). `editavel` é a sessão em `Aguardando`.
fn edicao_do_cartao(
    a: &Aluno,
    ctx: &ContextoDoEstudo<'_>,
    editavel: bool,
    contagens: (usize, usize, usize),
) -> EdicaoDoCartao {
    let nome = &a.nome;
    let mensagem = ctx.edicao.mensagem.clone();
    match ctx.edicao.modo {
        ModoDaEdicao::Renomeando(id) if editavel && id == a.id => {
            EdicaoDoCartao::Renomeando(CampoDoNome {
                rotulo_acessivel: rotulo_campo_renomear(nome),
                dica: DICA_NOME,
                rotulo_botao: ROTULO_SALVAR_NOME,
                cancelar: Some(ROTULO_CANCELAR),
                mensagem,
            })
        }
        ModoDaEdicao::Removendo(id) if editavel && id == a.id => {
            let (aulas, provas, paginas) = contagens;
            EdicaoDoCartao::Removendo {
                pergunta: pergunta_remover(nome),
                linha: linha_do_que_fica(nome, aulas, provas, paginas),
                confirmar: rotulo_confirmar_remocao(nome),
                cancelar: ROTULO_CANCELAR,
            }
        }
        _ => EdicaoDoCartao::Botoes {
            renomear: BotaoDaTurma {
                rotulo: rotulo_renomear(nome),
                habilitado: editavel,
            },
            remover: BotaoDaTurma {
                rotulo: rotulo_remover(nome),
                habilitado: editavel && pode_remover(ctx.alunos),
            },
        },
    }
}

/// A turma para a tela: um cartão por aluno de `ctx.alunos`, com o cadastro (regras C5 a C7). `titulos` é o id da aula
/// → título.
pub fn visao_da_turma(
    mapa: &MapaValido,
    trilha: &TrilhaDaTurma,
    titulos: &BTreeMap<String, String>,
    ctx: &ContextoDoEstudo<'_>,
) -> VisaoTurma {
    let editavel = edicao_permitida(ctx.fase);
    let cartoes = ctx
        .alunos
        .iter()
        .map(|a| {
            let da_trilha = trilha.do_aluno(a.id);
            let do_caderno = ctx.caderno.do_aluno(a.id);
            let do_historico = ctx.historico.do_aluno(a.id);
            let conta = |o: Origem| {
                do_historico
                    .provas()
                    .iter()
                    .filter(|p| p.origem == o)
                    .count()
            };
            let linhas = vec![
                linha_do_resumo(da_trilha.progresso(), mapa),
                linha_da_proxima(&da_trilha, mapa, titulos),
                format!(
                    "Caderno de erros: {} ativa(s) · {} para revisar hoje",
                    do_caderno.quantidade_ativas(),
                    do_caderno.vencidas(ctx.hoje).count()
                ),
                format!(
                    "Provas feitas: {} simulado(s) e {} treino(s)",
                    conta(Origem::Simulado),
                    conta(Origem::Treino)
                ),
                do_historico.provas().last().map_or_else(
                    || "Última prova: nenhuma ainda.".to_owned(),
                    |p| format!("Última prova: {}", cabecalho_do_registro(p, mapa)),
                ),
                ultima_atividade(da_trilha.progresso(), &do_historico, &do_caderno).map_or_else(
                    || "Última atividade: nenhuma ainda.".to_owned(),
                    |d| format!("Última atividade: {d}"),
                ),
            ];
            let contagens = (
                da_trilha.progresso().aulas().len(),
                do_historico.provas().len(),
                do_caderno.entradas().len(),
            );
            CartaoDoAluno {
                id: a.id,
                titulo: a.nome.clone(),
                progresso: progresso_do_resumo(da_trilha.progresso(), mapa),
                em_foco: a.id == ctx.aluno,
                linhas,
                rotulo_botao: format!("Ver a trilha de {}", a.nome),
                habilitado: aceita_trocar_para(a.id, ctx.fase),
                edicao: edicao_do_cartao(a, ctx, editavel, contagens),
            }
        })
        .collect();
    let cheia = turma_cheia(ctx.alunos);
    let novo =
        (editavel && !cheia && ctx.edicao.modo == ModoDaEdicao::Nenhum).then(|| CampoDoNome {
            rotulo_acessivel: rotulo_campo_novo(),
            dica: DICA_NOME,
            rotulo_botao: ROTULO_INCLUIR,
            cancelar: None,
            mensagem: ctx.edicao.mensagem.clone(),
        });
    let aviso = if !editavel {
        Some(DICA_EDITAR_DEPOIS_DA_AULA.to_string())
    } else if cheia {
        Some(RecusaDoCadastro::TurmaCheia.texto())
    } else {
        None
    };
    VisaoTurma {
        titulo: TITULO_TURMA,
        cartoes,
        novo,
        aviso,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alunos::{IdAluno, MAX_ALUNOS, alunos_padrao};
    use crate::cadastro::EdicaoDaTurma;
    use crate::caderno::NovoErro;
    use crate::historico::HistoricoDeProvas;
    use crate::historico::{self, Leitura};
    use crate::motor::atendimento::Dominio;
    use crate::sala::IdCarteira;
    use crate::teste_aux::{concluida, dia, dominada, mapa_minimo};

    const ANA: IdAluno = IdAluno(1);
    const BRUNO: IdAluno = IdAluno(2);
    const CLARA: IdAluno = IdAluno(3);
    const C1: IdCarteira = IdCarteira(1);

    fn contagem(aluno: IdAluno) -> Fase {
        Fase::Contagem {
            aluno,
            carteira: C1,
            inicio: 0.0,
        }
    }

    #[test]
    fn foco_comeca_em_ana() {
        let f = AlunoEmFoco::default();
        assert_eq!((f.id(), f.nome(&alunos_padrao())), (ANA, "Ana".to_string()));
    }

    #[test]
    fn contagem_e_aula_puxam_o_foco() {
        let mut f = AlunoEmFoco::default();
        f.reagir(&[EventoSessao::ContagemIniciada {
            aluno: BRUNO,
            carteira: C1,
        }]);
        assert_eq!(f.id(), BRUNO);
        f.reagir(&[EventoSessao::AulaIniciada {
            aluno: CLARA,
            carteira: C1,
        }]);
        assert_eq!(f.id(), CLARA);
        f.reagir(&[
            EventoSessao::ContagemCancelada {
                aluno: ANA,
                carteira: C1,
            },
            EventoSessao::AulaEncerrada {
                aluno: ANA,
                carteira: C1,
            },
        ]);
        assert_eq!(f.id(), CLARA, "cancelar e encerrar não mudam o foco");
    }

    #[test]
    fn trocar_so_em_aguardando() {
        let mut f = AlunoEmFoco::default();
        assert_eq!(
            f.escolher(CLARA, Fase::Aguardando, &alunos_padrao()),
            Ok(())
        );
        assert_eq!(f.id(), CLARA);
        f.reagir(&[EventoSessao::ContagemIniciada {
            aluno: BRUNO,
            carteira: C1,
        }]);
        assert_eq!(
            f.escolher(ANA, contagem(BRUNO), &alunos_padrao()),
            Err(RecusaDoFoco::AulaEmAndamento { de: BRUNO })
        );
        assert_eq!(f.id(), BRUNO, "o foco fica");
        assert_eq!(f.escolher(BRUNO, contagem(BRUNO), &alunos_padrao()), Ok(()));
        assert_eq!(
            f.escolher(IdAluno(9), Fase::Aguardando, &alunos_padrao()),
            Err(RecusaDoFoco::AlunoDesconhecido)
        );
        assert_eq!(f.id(), BRUNO);
    }

    /// Os itens do seletor como tuplas (nome, selecionado, habilitado, rótulo acessível).
    fn resumo(v: &VisaoSeletor) -> Vec<(&str, bool, bool, &str)> {
        v.itens
            .iter()
            .map(|i| {
                (
                    i.nome.as_str(),
                    i.selecionado,
                    i.habilitado,
                    i.rotulo_acessivel.as_str(),
                )
            })
            .collect()
    }

    #[test]
    fn seletor_textos_exatos() {
        let mut f = AlunoEmFoco::default();
        let v = f.seletor(Fase::Aguardando, &alunos_padrao());
        assert_eq!(v.rotulo, "Aluno:");
        let itens = resumo(&v);
        assert_eq!(
            itens,
            [
                ("Ana", true, true, "Ana, selecionada"),
                ("Bruno", false, true, "Bruno"),
                ("Clara", false, true, "Clara"),
            ]
        );
        assert_eq!(v.dica, None);

        f.reagir(&[EventoSessao::ContagemIniciada {
            aluno: BRUNO,
            carteira: C1,
        }]);
        let v = f.seletor(contagem(BRUNO), &alunos_padrao());
        let itens = resumo(&v);
        assert_eq!(
            itens,
            [
                ("Ana", false, false, "Ana"),
                ("Bruno", true, true, "Bruno, selecionada"),
                ("Clara", false, false, "Clara"),
            ]
        );
        assert_eq!(
            v.dica.as_deref(),
            Some("Bruno está na vez da aula: troque de aluno depois que a aula acabar.")
        );
    }

    /// O simulado de Ana (08/12) e o treino de Bruno (11/12, depois de qualquer outra atividade dele).
    const PROVAS_DA_TURMA: &str = concat!(
        r#"{"versao":1,"provas":["#,
        r#"{"aluno":"Ana","data":"2026-12-08","origem":"simulado","estilo":"obmep-f1","#,
        r#""lista":"sim-1","titulo":"Simulado 1","questoes":["q1"],"nota":"14","nota_maxima":"20","#,
        r#""segundos_usados":1000,"motivo":"entregue","pausas":0,"por_topico":[]},"#,
        r#"{"aluno":"Bruno","data":"2026-12-11","origem":"treino","estilo":"obmep-f1","#,
        r#""lista":"tre-1","titulo":"Treino 1","questoes":["q1"],"nota":"7","nota_maxima":"10","#,
        r#""segundos_usados":500,"motivo":"entregue","pausas":0,"por_topico":[]}]}"#
    );

    fn pagina(aluno: &str, pergunta: &str) -> NovoErro {
        NovoErro {
            aluno: aluno.into(),
            aula_id: "aula-a".into(),
            pergunta_id: pergunta.into(),
            ..Default::default()
        }
    }

    #[test]
    fn visao_da_turma_textos_exatos() {
        let mapa = mapa_minimo();
        let titulos = BTreeMap::from([("aula-a".to_owned(), "Aula A".to_owned())]);
        let mut trilha = TrilhaDaTurma::default();
        trilha.registrar(&dominada("Ana", "aula-a"), dia(5));
        // Bruno escolheu a aula A (a escolha não se guarda, mas o cartão mostra); Clara tentou e não dominou.
        trilha.escolher(&mapa, BRUNO, "aula-a").expect("liberada");
        trilha.registrar(
            &concluida("Clara", "aula-a", 1, Dominio::NaoAlcancado),
            dia(9),
        );
        let mut caderno = CadernoErros::default();
        // A de Ana vence em 10; a "Aluno" (que conta para Ana) vence em 11.
        caderno.registrar_erro(pagina("Ana", "p1"), dia(9));
        caderno.registrar_erro(pagina("Aluno", "p2"), dia(10));
        let Leitura::Lido(historico) = historico::ler_guardado(Some(PROVAS_DA_TURMA)) else {
            panic!("o histórico v1 é legível");
        };
        let foco = AlunoEmFoco::default().id();
        let alunos = alunos_padrao();
        let edicao = EdicaoDaTurma::default();
        let ctx = |fase| ContextoDoEstudo {
            aluno: foco,
            fase,
            caderno: &caderno,
            historico: &historico,
            banco: &[],
            hoje: dia(10),
            alunos: &alunos,
            edicao: &edicao,
        };
        let v = visao_da_turma(&mapa, &trilha, &titulos, &ctx(Fase::Aguardando));
        assert_eq!(v.titulo, "Progresso da turma");
        let nomes: Vec<_> = v.cartoes.iter().map(|c| c.titulo.as_str()).collect();
        assert_eq!(nomes, ["Ana", "Bruno", "Clara"]);
        assert_eq!(
            v.cartoes[0].linhas,
            [
                "Tópicos dominados: 1 de 3 · Aulas dominadas: 1 de 1",
                "Todas as aulas da trilha foram dominadas. Continue com a revisão do caderno e os simulados.",
                "Caderno de erros: 2 ativa(s) · 1 para revisar hoje",
                "Provas feitas: 1 simulado(s) e 0 treino(s)",
                "Última prova: 08/12/2026 · Simulado 1 · Nota: 14 de 20",
                "Última atividade: 10/12/2026",
            ]
        );
        // Bruno: aula escolhida, 1 treino e a última atividade é a prova (11/12), a mais recente dele.
        assert_eq!(
            v.cartoes[1].linhas,
            [
                "Tópicos dominados: 0 de 3 · Aulas dominadas: 0 de 1",
                "Aula escolhida: Aula A",
                "Caderno de erros: 0 ativa(s) · 0 para revisar hoje",
                "Provas feitas: 0 simulado(s) e 1 treino(s)",
                "Última prova: 11/12/2026 · Treino 1 · Nota: 7 de 10",
                "Última atividade: 11/12/2026",
            ]
        );
        // Clara: sem provas nem páginas, a última atividade é a aula (09/12).
        assert_eq!(
            v.cartoes[2].linhas,
            [
                "Tópicos dominados: 0 de 3 · Aulas dominadas: 0 de 1",
                "Próxima aula: Aula A",
                "Caderno de erros: 0 ativa(s) · 0 para revisar hoje",
                "Provas feitas: 0 simulado(s) e 0 treino(s)",
                "Última prova: nenhuma ainda.",
                "Última atividade: 09/12/2026",
            ]
        );
        let botoes: Vec<_> = v.cartoes.iter().map(|c| c.rotulo_botao.as_str()).collect();
        assert_eq!(
            botoes,
            [
                "Ver a trilha de Ana",
                "Ver a trilha de Bruno",
                "Ver a trilha de Clara"
            ]
        );
        assert_eq!(
            v.cartoes
                .iter()
                .map(|c| (c.em_foco, c.habilitado))
                .collect::<Vec<_>>(),
            [(true, true), (false, true), (false, true)]
        );

        // Com a aula de Bruno em andamento, só o cartão dele vale (regra F3).
        let v = visao_da_turma(&mapa, &trilha, &titulos, &ctx(contagem(BRUNO)));
        let habilitados: Vec<_> = v.cartoes.iter().map(|c| c.habilitado).collect();
        assert_eq!(habilitados, [false, true, false]);
    }

    #[test]
    fn seletor_com_quatro_alunos() {
        let mut alunos = alunos_padrao();
        alunos.push(Aluno {
            id: IdAluno(4),
            nome: "Davi".to_string(),
            cor: 3,
        });
        let f = AlunoEmFoco::default();
        let v = f.seletor(Fase::Aguardando, &alunos);
        let itens = resumo(&v);
        assert_eq!(itens.len(), 4);
        assert_eq!(itens[3], ("Davi", false, true, "Davi"));
        assert_eq!(
            itens.iter().map(|i| i.0).collect::<Vec<_>>(),
            ["Ana", "Bruno", "Clara", "Davi"]
        );
        assert_eq!(
            dica_da_vez(IdAluno(4), &alunos),
            "Davi está na vez da aula: troque de aluno depois que a aula acabar."
        );
    }

    #[test]
    fn garantir_em_volta_ao_primeiro() {
        let mut alunos = alunos_padrao();
        let mut f = AlunoEmFoco::default();
        f.escolher(CLARA, Fase::Aguardando, &alunos).unwrap();
        f.garantir_em(&alunos);
        assert_eq!(f.id(), CLARA, "quem está na lista fica");
        alunos.remove(2);
        f.garantir_em(&alunos);
        assert_eq!(f.id(), ANA);
        f.garantir_em(&[]);
        assert_eq!(f.id(), ANA, "lista vazia não muda o foco");
    }

    /// A turma de `alunos` com a `edicao` e a `fase`, sem nenhum registro (cartões zerados).
    fn turma_de(alunos: &[Aluno], edicao: &EdicaoDaTurma, fase: Fase) -> VisaoTurma {
        let caderno = CadernoErros::default();
        let historico = HistoricoDeProvas::default();
        let ctx = ContextoDoEstudo {
            aluno: ANA,
            fase,
            caderno: &caderno,
            historico: &historico,
            banco: &[],
            hoje: dia(10),
            alunos,
            edicao,
        };
        visao_da_turma(
            &mapa_minimo(),
            &TrilhaDaTurma::default(),
            &BTreeMap::new(),
            &ctx,
        )
    }

    #[test]
    fn progresso_do_cartao_do_aluno() {
        let mapa = mapa_minimo();
        let mut trilha = TrilhaDaTurma::default();
        trilha.registrar(&dominada("Ana", "aula-a"), dia(5));
        let caderno = CadernoErros::default();
        let historico = HistoricoDeProvas::default();
        let alunos = alunos_padrao();
        let edicao = EdicaoDaTurma::default();
        let ctx = ContextoDoEstudo {
            aluno: ANA,
            fase: Fase::Aguardando,
            caderno: &caderno,
            historico: &historico,
            banco: &[],
            hoje: dia(10),
            alunos: &alunos,
            edicao: &edicao,
        };
        let v = visao_da_turma(&mapa, &trilha, &BTreeMap::new(), &ctx);
        // Ana dominou a única aula; Bruno e Clara, nenhuma. A barra sai da mesma conta da 1ª linha.
        let barras: Vec<(u32, u32)> = v
            .cartoes
            .iter()
            .map(|c| (c.progresso.feitos, c.progresso.total))
            .collect();
        assert_eq!(barras, [(1, 1), (0, 1), (0, 1)]);
        assert_eq!(v.cartoes[0].progresso.fracao(), 1.0);
        assert!(v.cartoes[0].linhas[0].ends_with("Aulas dominadas: 1 de 1"));
    }

    fn botoes(c: &CartaoDoAluno) -> (&BotaoDaTurma, &BotaoDaTurma) {
        match &c.edicao {
            EdicaoDoCartao::Botoes { renomear, remover } => (renomear, remover),
            outra => panic!("esperava os botões, veio {outra:?}"),
        }
    }

    #[test]
    fn cartoes_com_botoes_do_cadastro() {
        let v = turma_de(
            &alunos_padrao(),
            &EdicaoDaTurma::default(),
            Fase::Aguardando,
        );
        let rotulos: Vec<(&str, &str, bool, bool)> = v
            .cartoes
            .iter()
            .map(|c| {
                let (r, x) = botoes(c);
                (
                    r.rotulo.as_str(),
                    x.rotulo.as_str(),
                    r.habilitado,
                    x.habilitado,
                )
            })
            .collect();
        assert_eq!(
            rotulos,
            [
                ("Renomear Ana", "Remover Ana", true, true),
                ("Renomear Bruno", "Remover Bruno", true, true),
                ("Renomear Clara", "Remover Clara", true, true),
            ]
        );
        let novo = v.novo.expect("há lugar para mais um");
        assert_eq!(novo.rotulo_acessivel, "Nome do novo aluno");
        assert_eq!(
            (novo.dica, novo.rotulo_botao, novo.cancelar, novo.mensagem),
            ("Nome do aluno", "Adicionar aluno", None, None)
        );
        assert_eq!(v.aviso, None);
    }

    #[test]
    fn um_aluno_so_nao_remove() {
        let v = turma_de(
            &alunos_padrao()[..1],
            &EdicaoDaTurma::default(),
            Fase::Aguardando,
        );
        let (renomear, remover) = botoes(&v.cartoes[0]);
        assert!(renomear.habilitado);
        assert!(!remover.habilitado);
    }

    #[test]
    fn renomeando_mostra_o_campo() {
        let mut e = EdicaoDaTurma::default();
        e.pedir_renomear(BRUNO);
        let v = turma_de(&alunos_padrao(), &e, Fase::Aguardando);
        assert_eq!(
            v.cartoes[1].edicao,
            EdicaoDoCartao::Renomeando(CampoDoNome {
                rotulo_acessivel: "Novo nome de Bruno".to_string(),
                dica: "Nome do aluno",
                rotulo_botao: "Salvar nome",
                cancelar: Some("Cancelar"),
                mensagem: None,
            })
        );
        botoes(&v.cartoes[0]);
        botoes(&v.cartoes[2]);
        assert_eq!(v.novo, None, "com uma edição aberta não há campo novo");
        // A recusa aparece no campo.
        e.mensagem = Some("Digite o nome do aluno.".to_string());
        let v = turma_de(&alunos_padrao(), &e, Fase::Aguardando);
        let EdicaoDoCartao::Renomeando(campo) = &v.cartoes[1].edicao else {
            panic!("renomeando");
        };
        assert_eq!(campo.mensagem.as_deref(), Some("Digite o nome do aluno."));
    }

    #[test]
    fn removendo_textos_exatos() {
        let mut trilha = TrilhaDaTurma::default();
        trilha.registrar(&dominada("Bruno", "aula-a"), dia(5));
        let mut caderno = CadernoErros::default();
        caderno.registrar_erro(pagina("Bruno", "p1"), dia(6));
        caderno.registrar_erro(pagina("Bruno", "p2"), dia(6));
        let Leitura::Lido(historico) = historico::ler_guardado(Some(PROVAS_DA_TURMA)) else {
            panic!("o histórico v1 é legível");
        };
        let mut e = EdicaoDaTurma::default();
        e.pedir_remover(BRUNO);
        let alunos = alunos_padrao();
        let ctx = ContextoDoEstudo {
            aluno: ANA,
            fase: Fase::Aguardando,
            caderno: &caderno,
            historico: &historico,
            banco: &[],
            hoje: dia(10),
            alunos: &alunos,
            edicao: &e,
        };
        let v = visao_da_turma(&mapa_minimo(), &trilha, &BTreeMap::new(), &ctx);
        assert_eq!(
            v.cartoes[1].edicao,
            EdicaoDoCartao::Removendo {
                pergunta: "Remover Bruno da turma?".to_string(),
                linha: "Bruno tem 1 aula(s) feita(s), 1 prova(s) e 2 página(s) no caderno de erros. Esses registros deixam de aparecer, mas continuam guardados neste navegador.".to_string(),
                confirmar: "Sim, remover Bruno".to_string(),
                cancelar: "Cancelar",
            }
        );
        botoes(&v.cartoes[0]);
    }

    #[test]
    fn turma_cheia_sem_campo_novo() {
        let alunos: Vec<Aluno> = (1..=MAX_ALUNOS as u8)
            .map(|i| Aluno {
                id: IdAluno(i),
                nome: format!("Aluno{}", "x".repeat(usize::from(i))),
                cor: i - 1,
            })
            .collect();
        let v = turma_de(&alunos, &EdicaoDaTurma::default(), Fase::Aguardando);
        assert_eq!(v.cartoes.len(), 8);
        assert_eq!(v.novo, None);
        assert_eq!(
            v.aviso.as_deref(),
            Some("A turma está completa: a sala comporta 8 alunos.")
        );
    }

    #[test]
    fn fora_de_aguardando_trava_o_cadastro() {
        let mut e = EdicaoDaTurma::default();
        e.pedir_renomear(BRUNO);
        let v = turma_de(&alunos_padrao(), &e, contagem(ANA));
        assert_eq!(v.novo, None);
        assert_eq!(
            v.aviso.as_deref(),
            Some("Cadastre, renomeie ou remova alunos depois que a aula acabar.")
        );
        for c in &v.cartoes {
            let (renomear, remover) = botoes(c);
            assert!(!renomear.habilitado && !remover.habilitado, "{}", c.titulo);
        }
    }
}
