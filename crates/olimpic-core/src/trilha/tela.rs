//! A tela de estudo em texto, pronta para desenhar: o título, a barra de abas, o aviso e o conteúdo da aba. São quatro
//! abas ([`Aba`]): a **Trilha** ([`VisaoTrilha`]), a **Revisão** do caderno de erros (a [`SessaoDeRevisao`] das páginas
//! vencidas hoje, refeitas sem consulta), a **Prontidão** por prova ([`VisaoProntidao`]) e a **Turma** (o cartão de
//! cada aluno do cadastro, com os botões de renomear e remover, e o campo do aluno novo, [`VisaoTurma`]). Os textos da tela e do botão que a abre moram aqui (nenhum no app). O estado é a aba
//! aberta (com a sessão da revisão, o painel da prontidão ou a turma, que nascem ao abrir a aba) e o aviso; a trilha da
//! turma, o mapa, os títulos e o [`ContextoDoEstudo`] (o aluno em foco, o caderno, o histórico, o banco, a data de
//! hoje, os alunos do cadastro e a edição da turma) entram de fora, como parâmetros.
//!
//! A Trilha, a Revisão, o rótulo "Revisão (n)" e a Prontidão usam **só os dados do aluno em foco**
//! ([`ContextoDoEstudo::aluno`]); a Turma mostra todos. Trocar o aluno remonta a aba aberta
//! ([`TelaDeEstudo::reabrir`]).
//!
//! A tela cobre a sala, como a sala de prova (o rótulo de "Voltar à sala" é o mesmo,
//! [`crate::prova::ROTULO_VOLTAR_SALA`]). Escolher uma aula não a inicia: só a deixa como aula da vez
//! ([`TrilhaDaTurma::escolher`]); quem a inicia é o aluno, ao sentar numa carteira.
//!
//! # Revisão
//!
//! Abrir a aba monta a fila de **hoje** (a cada abertura; reabrir a aba já aberta não a reinicia). Cada resultado
//! ([`TelaDeEstudo::responder_revisao`], [`TelaDeEstudo::marcar_revisao`]) é aplicado ao caderno pela regência
//! (`Regencia::revisar`, que avisa que o caderno mudou, e o app o grava) e a linha da agenda entra no retorno.
//! O rótulo da aba traz quantas páginas vencem hoje no momento do desenho: "Revisão (3)".

use std::collections::BTreeMap;

use super::{COMO_COMECAR, TrilhaDaTurma, VisaoTrilha, visao};
use crate::alunos::{Aluno, IdAluno};
use crate::banco::ListaValida;
use crate::cadastro::EdicaoDaTurma;
use crate::caderno::{CadernoErros, Revisada, SessaoDeRevisao, VisaoRevisao, gabarito_da_pagina};
use crate::catalogo;
use crate::curriculo::MapaValido;
use crate::data::Data;
use crate::historico::HistoricoDeProvas;
use crate::motor::{EntradaAluno, ErroResposta, Regencia};
use crate::prontidao::{self, VisaoProntidao};
use crate::sessao::Fase;
use crate::turma::{VisaoTurma, visao_da_turma};

/// O botão da sala (2ª linha da grade da aula) que abre a tela de estudo.
pub const ROTULO_ESTUDO: &str = "Trilha de estudo";
/// Dica do botão de entrada.
pub const DICA_ESTUDO: &str = concat!(
    "A trilha das aulas, a revisão do caderno de erros, ",
    "a prontidão por prova e o progresso da turma."
);
/// Título da tela.
pub const TITULO_ESTUDO: &str = "Trilha de estudo";
/// Nó de acessibilidade da tela de estudo (a área toda).
pub const ROTULO_SALA_DE_ESTUDO: &str = "Sala de estudo";
/// Nó de acessibilidade da folha da tela de estudo.
pub const ROTULO_FOLHA_DE_ESTUDO: &str = "Folha de estudo";
/// O aviso quando o aluno tenta escolher uma aula que ainda não está liberada.
pub const AVISO_BLOQUEADA: &str = "Esta aula ainda está bloqueada.";
/// O que se diz, depois do título, quando a escolha acontece com a aula em andamento (a contagem já começou ou a aula
/// já roda): a escolhida só vira a aula da sala quando a de agora acabar.
pub const AVISO_A_AULA_SEGUE: &str = "A aula de agora segue; a escolhida começa depois dela.";

/// As abas da tela de estudo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Aba {
    #[default]
    Trilha,
    Revisao,
    Prontidao,
    Turma,
}

impl Aba {
    /// Todas as abas, na ordem da barra.
    pub const TODAS: [Aba; 4] = [Aba::Trilha, Aba::Revisao, Aba::Prontidao, Aba::Turma];

    /// O rótulo da aba; `vencidas` é quantas páginas do caderno vencem hoje (só a revisão o mostra).
    pub fn rotulo(self, vencidas: usize) -> String {
        match self {
            Aba::Trilha => "Trilha".to_owned(),
            Aba::Revisao => format!("Revisão ({vencidas})"),
            Aba::Prontidao => "Prontidão".to_owned(),
            Aba::Turma => "Turma".to_owned(),
        }
    }
}

/// Um botão da barra de abas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDaBarra {
    pub aba: Aba,
    pub rotulo: String,
    pub selecionada: bool,
}

/// O rótulo que um leitor de tela lê: o do item aberto diz que está selecionado ("Revisão (2), selecionada"). Serve à
/// barra de abas e ao seletor de aluno.
pub fn rotulo_acessivel(rotulo: &str, selecionado: bool) -> String {
    if selecionado {
        format!("{rotulo}, selecionada")
    } else {
        rotulo.to_owned()
    }
}

impl ItemDaBarra {
    /// O rótulo que um leitor de tela lê: o da aba aberta diz que está selecionada ("Revisão (2), selecionada").
    pub fn rotulo_acessivel(&self) -> String {
        rotulo_acessivel(&self.rotulo, self.selecionada)
    }
}

/// O que a tela de estudo precisa saber além da trilha: o aluno em foco e a fase da sessão (a turma diz quem pode
/// trocar), o caderno de erros e o histórico das provas **de todos** (a tela separa os do aluno), o banco de questões
/// (para conferir as páginas do banco) e o dia de hoje.
#[derive(Debug, Clone, Copy)]
pub struct ContextoDoEstudo<'a> {
    pub aluno: IdAluno,
    pub fase: Fase,
    pub caderno: &'a CadernoErros,
    pub historico: &'a HistoricoDeProvas,
    pub banco: &'a [ListaValida],
    pub hoje: Data,
    /// Os alunos do cadastro (a aba Turma faz um cartão por aluno).
    pub alunos: &'a [Aluno],
    /// O que a aba Turma está editando do cadastro.
    pub edicao: &'a EdicaoDaTurma,
}

/// O conteúdo da aba aberta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConteudoDoEstudo {
    Trilha(VisaoTrilha),
    Revisao(VisaoRevisao),
    Prontidao(VisaoProntidao),
    Turma(VisaoTurma),
}

/// A tela de estudo inteira, em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisaoTelaDeEstudo {
    pub titulo: &'static str,
    /// Os botões da barra, na ordem de [`Aba::TODAS`].
    pub abas: Vec<ItemDaBarra>,
    pub aviso: Option<String>,
    pub conteudo: ConteudoDoEstudo,
}

/// A aba aberta e o que ela guarda.
#[derive(Debug, Clone, Default)]
enum Aberta {
    #[default]
    Trilha,
    Revisao(SessaoDeRevisao),
    Prontidao(VisaoProntidao),
    Turma(VisaoTurma),
}

/// O que a tela de estudo guarda: a aba aberta e o último aviso. Nasce ao abrir a tela (na Trilha) e some ao
/// fechá-la.
#[derive(Debug, Clone, Default)]
pub struct TelaDeEstudo {
    aberta: Aberta,
    pub aviso: Option<String>,
}

impl TelaDeEstudo {
    /// A aba aberta.
    pub fn aba(&self) -> Aba {
        match self.aberta {
            Aberta::Trilha => Aba::Trilha,
            Aberta::Revisao(_) => Aba::Revisao,
            Aberta::Prontidao(_) => Aba::Prontidao,
            Aberta::Turma(_) => Aba::Turma,
        }
    }

    /// O aluno em foco (`aluno`) escolhe uma aula da lista: a trilha dele a aceita (liberada ou dominada) ou a recusa;
    /// o aviso diz o que aconteceu. `titulos` é o id → título da aula (`catalogo::titulos_das_aulas`). `em_andamento`:
    /// a contagem já começou ou a aula já roda; a escolha vale para a próxima aula e o aviso diz isso
    /// ([`AVISO_A_AULA_SEGUE`]).
    pub fn escolher_aula(
        &mut self,
        trilha: &mut TrilhaDaTurma,
        mapa: &MapaValido,
        titulos: &BTreeMap<String, String>,
        aluno: IdAluno,
        aula_id: &str,
        em_andamento: bool,
    ) {
        self.aviso = Some(match trilha.escolher(mapa, aluno, aula_id) {
            Ok(()) => format!(
                "Aula escolhida: {}. {}",
                titulos.get(aula_id).map_or(aula_id, String::as_str),
                if em_andamento {
                    AVISO_A_AULA_SEGUE
                } else {
                    COMO_COMECAR
                }
            ),
            Err(_) => AVISO_BLOQUEADA.to_owned(),
        });
    }

    /// Monta a aba `aba` para o aluno de `ctx`: a revisão, a fila das páginas dele vencidas hoje; a prontidão, o painel
    /// de agora com os dados dele (não muda enquanto o aluno lê); a turma, o cartão de cada aluno.
    fn montar(
        aba: Aba,
        trilha: &TrilhaDaTurma,
        mapa: &MapaValido,
        titulos: &BTreeMap<String, String>,
        ctx: &ContextoDoEstudo,
    ) -> Aberta {
        let caderno = ctx.caderno.do_aluno(ctx.aluno);
        match aba {
            Aba::Trilha => Aberta::Trilha,
            Aba::Revisao => Aberta::Revisao(SessaoDeRevisao::nova(&caderno, ctx.hoje, |e| {
                gabarito_da_pagina(e, catalogo::aula, ctx.banco)
            })),
            Aba::Prontidao => {
                let p = prontidao::prontidao(
                    mapa,
                    &trilha.do_aluno(ctx.aluno),
                    &ctx.historico.do_aluno(ctx.aluno),
                    &caderno,
                    ctx.hoje,
                );
                Aberta::Prontidao(prontidao::visao(&p, mapa, titulos))
            }
            Aba::Turma => Aberta::Turma(visao_da_turma(mapa, trilha, titulos, ctx)),
        }
    }

    /// Abre a aba `aba` (a já aberta fica como está: a revisão em andamento não recomeça). O aviso da trilha some.
    pub fn abrir_aba(
        &mut self,
        aba: Aba,
        trilha: &TrilhaDaTurma,
        mapa: &MapaValido,
        titulos: &BTreeMap<String, String>,
        ctx: &ContextoDoEstudo,
    ) {
        if aba == self.aba() {
            return;
        }
        self.aviso = None;
        self.aberta = Self::montar(aba, trilha, mapa, titulos, ctx);
    }

    /// O aluno em foco mudou: remonta a aba aberta com os dados do aluno novo (a revisão recomeça pela fila dele) e o
    /// aviso, que era da trilha do outro, some.
    pub fn reabrir(
        &mut self,
        trilha: &TrilhaDaTurma,
        mapa: &MapaValido,
        titulos: &BTreeMap<String, String>,
        ctx: &ContextoDoEstudo,
    ) {
        self.aviso = None;
        self.aberta = Self::montar(self.aba(), trilha, mapa, titulos, ctx);
    }

    /// A revisão aberta tem alternativas na tela (as teclas 1 a 5 respondem).
    pub fn revisao_com_alternativas(&self) -> bool {
        matches!(&self.aberta, Aberta::Revisao(s) if !s.visao().alternativas.is_empty())
    }

    /// Revisão: o aluno responde a página atual (uma tentativa). Aceita a resposta, o caderno é atualizado pela
    /// `regencia` e o retorno ganha a linha da agenda. Entrada inválida (ou fora da revisão) devolve o erro e nada muda.
    pub fn responder_revisao(
        &mut self,
        entrada: EntradaAluno,
        regencia: &mut Regencia,
        hoje: Data,
    ) -> Result<(), ErroResposta> {
        let Aberta::Revisao(sessao) = &mut self.aberta else {
            return Err(ErroResposta::SemPergunta);
        };
        let revisada = sessao.responder(entrada)?;
        aplicar(sessao, &revisada, regencia, hoje);
        Ok(())
    }

    /// Revisão, autoavaliação: abre a solução da página atual.
    pub fn ver_solucao_da_revisao(&mut self) -> bool {
        match &mut self.aberta {
            Aberta::Revisao(sessao) => sessao.ver_solucao(),
            _ => false,
        }
    }

    /// Revisão, autoavaliação: o aluno diz se acertou sem consultar (só depois de ver a solução); o caderno é
    /// atualizado pela `regencia`.
    pub fn marcar_revisao(&mut self, acertou: bool, regencia: &mut Regencia, hoje: Data) {
        let Aberta::Revisao(sessao) = &mut self.aberta else {
            return;
        };
        if let Some(revisada) = sessao.marcar(acertou) {
            aplicar(sessao, &revisada, regencia, hoje);
        }
    }

    /// Revisão: segue para a próxima página (`false` antes do resultado ou fora da revisão).
    pub fn proxima_revisao(&mut self) -> bool {
        match &mut self.aberta {
            Aberta::Revisao(sessao) => sessao.proxima(),
            _ => false,
        }
    }

    /// A tela em texto. O rótulo da revisão conta as vencidas de `ctx.hoje` neste momento.
    pub fn visao(
        &self,
        trilha: &TrilhaDaTurma,
        mapa: &MapaValido,
        titulos: &BTreeMap<String, String>,
        ctx: &ContextoDoEstudo,
    ) -> VisaoTelaDeEstudo {
        let vencidas = ctx.caderno.do_aluno(ctx.aluno).vencidas(ctx.hoje).count();
        let aberta = self.aba();
        VisaoTelaDeEstudo {
            titulo: TITULO_ESTUDO,
            abas: Aba::TODAS
                .into_iter()
                .map(|aba| ItemDaBarra {
                    aba,
                    rotulo: aba.rotulo(vencidas),
                    selecionada: aba == aberta,
                })
                .collect(),
            aviso: self.aviso.clone(),
            conteudo: match &self.aberta {
                Aberta::Trilha => {
                    ConteudoDoEstudo::Trilha(visao(&trilha.do_aluno(ctx.aluno), mapa, titulos))
                }
                Aberta::Revisao(sessao) => ConteudoDoEstudo::Revisao(sessao.visao()),
                Aberta::Prontidao(v) => ConteudoDoEstudo::Prontidao(v.clone()),
                Aberta::Turma(v) => ConteudoDoEstudo::Turma(v.clone()),
            },
        }
    }
}

/// Leva o resultado ao caderno (pela regência) e a linha da agenda ao retorno da sessão.
fn aplicar(sessao: &mut SessaoDeRevisao, revisada: &Revisada, regencia: &mut Regencia, hoje: Data) {
    let revisao = regencia.revisar(revisada, hoje);
    sessao.anotar(revisao);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::alunos::alunos_padrao;
    use crate::aula::Letra;
    use crate::caderno::{ID_DO_BANCO, NovoErro, Origem};
    use crate::catalogo;
    use crate::prontidao::AVISO_PRONTIDAO;
    use crate::teste_aux::minima;
    use crate::teste_aux::{dia, dominada};
    use crate::trilha::ProgressoDaTrilha;

    const ANA: IdAluno = IdAluno(1);
    const BRUNO: IdAluno = IdAluno(2);

    /// A regência com o caderno de 3 páginas vencidas em `dia(5)` (registradas em 03/12): a objetiva e a discursiva do
    /// banco embutido e uma pergunta da aula mínima (que o catálogo não tem: autoavaliação).
    fn regencia_com_vencidas() -> Regencia {
        let pagina = |aula_id: &str, pergunta: &str| NovoErro {
            aluno: "Ana".into(),
            aula_id: aula_id.into(),
            aula_titulo: "Aula de teste".into(),
            aula_topico: "topico-a".into(),
            pergunta_id: pergunta.into(),
            enunciado: format!("Enunciado de {pergunta}"),
            resposta_dada: "10".into(),
            resposta_certa: "12".into(),
            explicacao: "Tire a diferença e divida o resto por 2.".into(),
            origem: if aula_id == ID_DO_BANCO {
                Origem::Simulado
            } else {
                Origem::Aula
            },
            ..Default::default()
        };
        let mut caderno = CadernoErros::default();
        for e in [
            pagina(ID_DO_BANCO, "obmep-f1-1-q01"),
            pagina(ID_DO_BANCO, "obmep-f2-1-q1"),
            pagina(&minima().aula().id, "a1"),
        ] {
            caderno.registrar_erro(e, dia(3));
        }
        Regencia::com_caderno(minima(), caderno)
    }

    /// O que a tela precisa de fora, para os testes: o mapa, os títulos, o banco e o histórico vazio.
    struct Fora {
        trilha: TrilhaDaTurma,
        aluno: IdAluno,
        mapa: Arc<MapaValido>,
        titulos: Arc<BTreeMap<String, String>>,
        banco: Arc<[ListaValida]>,
        historico: HistoricoDeProvas,
        alunos: Vec<Aluno>,
        edicao: EdicaoDaTurma,
    }

    impl Fora {
        fn nova() -> Fora {
            Fora {
                trilha: TrilhaDaTurma::default(),
                aluno: ANA,
                mapa: catalogo::mapa_curricular(),
                titulos: catalogo::titulos_das_aulas(),
                banco: catalogo::banco(),
                historico: HistoricoDeProvas::default(),
                alunos: alunos_padrao(),
                edicao: EdicaoDaTurma::default(),
            }
        }

        fn ctx<'a>(&'a self, regencia: &'a Regencia, hoje: Data) -> ContextoDoEstudo<'a> {
            ContextoDoEstudo {
                aluno: self.aluno,
                fase: Fase::Aguardando,
                caderno: regencia.atendimento().caderno(),
                historico: &self.historico,
                banco: &self.banco,
                hoje,
                alunos: &self.alunos,
                edicao: &self.edicao,
            }
        }

        fn abrir(&self, tela: &mut TelaDeEstudo, aba: Aba, regencia: &Regencia, hoje: Data) {
            let ctx = self.ctx(regencia, hoje);
            tela.abrir_aba(aba, &self.trilha, &self.mapa, &self.titulos, &ctx);
        }

        fn visao(&self, tela: &TelaDeEstudo, regencia: &Regencia, hoje: Data) -> VisaoTelaDeEstudo {
            let ctx = self.ctx(regencia, hoje);
            tela.visao(&self.trilha, &self.mapa, &self.titulos, &ctx)
        }
    }

    fn rotulos(v: &VisaoTelaDeEstudo) -> Vec<(&str, bool)> {
        v.abas
            .iter()
            .map(|i| (i.rotulo.as_str(), i.selecionada))
            .collect()
    }

    #[test]
    fn abas_com_turma_e_rotulo_com_vencidas() {
        let fora = Fora::nova();
        let (cheia, vazia) = (regencia_com_vencidas(), Regencia::nova(minima()));
        let tela = TelaDeEstudo::default();
        let v = fora.visao(&tela, &cheia, dia(5));
        assert_eq!(v.titulo, "Trilha de estudo");
        assert_eq!(
            rotulos(&v),
            [
                ("Trilha", true),
                ("Revisão (3)", false),
                ("Prontidão", false),
                ("Turma", false)
            ]
        );
        assert_eq!(v.abas.iter().map(|i| i.aba).collect::<Vec<_>>(), Aba::TODAS);
        assert_eq!(v.aviso, None);
        assert_eq!(
            v.conteudo,
            ConteudoDoEstudo::Trilha(visao(&fora.trilha.do_aluno(ANA), &fora.mapa, &fora.titulos))
        );
        assert_eq!(v.abas[0].rotulo_acessivel(), "Trilha, selecionada");
        assert_eq!(v.abas[1].rotulo_acessivel(), "Revisão (3)");
        // A contagem é a do momento: no dia da página ainda não vence, e sem caderno é zero.
        assert_eq!(
            fora.visao(&tela, &cheia, dia(4)).abas[1].rotulo,
            "Revisão (3)"
        );
        assert_eq!(
            fora.visao(&tela, &cheia, dia(3)).abas[1].rotulo,
            "Revisão (0)"
        );
        assert_eq!(
            fora.visao(&tela, &vazia, dia(5)).abas[1].rotulo,
            "Revisão (0)"
        );
    }

    #[test]
    fn abrir_revisao_monta_a_fila_de_hoje() {
        let fora = Fora::nova();
        let mut regencia = regencia_com_vencidas();
        let mut tela = TelaDeEstudo::default();
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        assert_eq!(tela.aba(), Aba::Revisao);
        let v = fora.visao(&tela, &regencia, dia(5));
        assert_eq!(rotulos(&v)[1], ("Revisão (3)", true));
        let ConteudoDoEstudo::Revisao(r) = v.conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(r.progresso.as_deref(), Some("Questão 1 de 3"));
        assert_eq!(r.alternativas.len(), 5, "a 1ª é a objetiva do banco");
        assert!(tela.revisao_com_alternativas());

        // Acertar a objetiva grava a agenda e o retorno diz o que a agenda fez.
        assert_eq!(
            tela.responder_revisao(EntradaAluno::Letra(Letra::C), &mut regencia, dia(5)),
            Ok(())
        );
        assert!(regencia.tomar_caderno_mudou());
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(
            r.linhas.last().map(String::as_str),
            Some("Revisão do caderno de erros: 1 de 3 acertos seguidos.")
        );
        assert!(!tela.revisao_com_alternativas(), "já respondida");
        assert!(tela.proxima_revisao());
        assert!(!tela.proxima_revisao(), "falta o resultado da 2ª");

        // A aba mostra agora 2 vencidas; sair e abrir de novo monta a fila de agora (2), não a antiga (3).
        assert_eq!(
            fora.visao(&tela, &regencia, dia(5)).abas[1].rotulo,
            "Revisão (2)"
        );
        fora.abrir(&mut tela, Aba::Trilha, &regencia, dia(5));
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(r.progresso.as_deref(), Some("Questão 1 de 2"));
    }

    #[test]
    fn reabrir_a_aba_aberta_nao_reinicia_a_revisao() {
        let fora = Fora::nova();
        let mut regencia = regencia_com_vencidas();
        let mut tela = TelaDeEstudo::default();
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        tela.responder_revisao(EntradaAluno::Letra(Letra::C), &mut regencia, dia(5))
            .expect("tentativa");
        assert!(tela.proxima_revisao());
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(r.progresso.as_deref(), Some("Questão 2 de 3"));
    }

    #[test]
    fn revisao_entrada_invalida_e_autoavaliacao() {
        let fora = Fora::nova();
        let mut regencia = regencia_com_vencidas();
        let mut tela = TelaDeEstudo::default();
        // Fora da revisão nada responde.
        assert_eq!(
            tela.responder_revisao(EntradaAluno::Letra(Letra::C), &mut regencia, dia(5)),
            Err(ErroResposta::SemPergunta)
        );
        assert!(!tela.ver_solucao_da_revisao() && !tela.proxima_revisao());
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        // A 1ª é de alternativas: texto não vale, e não gasta a tentativa.
        assert!(
            tela.responder_revisao(EntradaAluno::Texto("abc".into()), &mut regencia, dia(5))
                .is_err()
        );
        assert!(!regencia.tomar_caderno_mudou());
        // A 2ª e a 3ª (discursiva do banco e pergunta de aula sem gabarito) são autoavaliação.
        tela.responder_revisao(EntradaAluno::Letra(Letra::C), &mut regencia, dia(5))
            .expect("tentativa");
        assert!(tela.proxima_revisao());
        assert!(!tela.revisao_com_alternativas());
        // Marcar antes de ver a solução não vale.
        let antes = regencia.atendimento().caderno().clone();
        tela.marcar_revisao(true, &mut regencia, dia(5));
        assert_eq!(regencia.atendimento().caderno(), &antes);
        assert!(tela.ver_solucao_da_revisao());
        tela.marcar_revisao(false, &mut regencia, dia(5));
        let e = regencia
            .atendimento()
            .caderno()
            .entradas()
            .iter()
            .find(|e| e.pergunta_id == "obmep-f2-1-q1")
            .expect("a página segue no caderno");
        assert_eq!(e.acertos_seguidos, 0);
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(
            r.linhas.last().map(String::as_str),
            Some("Revisão do caderno de erros: a contagem voltou a 0; nova revisão em +1 dia.")
        );
    }

    #[test]
    fn abrir_prontidao_tem_4_cartoes_e_o_aviso() {
        let fora = Fora::nova();
        let regencia = regencia_com_vencidas();
        let mut tela = TelaDeEstudo {
            aviso: Some("sobra da trilha".into()),
            ..Default::default()
        };
        fora.abrir(&mut tela, Aba::Prontidao, &regencia, dia(5));
        assert_eq!(tela.aba(), Aba::Prontidao);
        let v = fora.visao(&tela, &regencia, dia(5));
        assert_eq!(
            v.aviso, None,
            "o aviso da trilha não segue para a prontidão"
        );
        assert_eq!(rotulos(&v)[2], ("Prontidão", true));
        let ConteudoDoEstudo::Prontidao(p) = v.conteudo else {
            panic!("a aba aberta é a prontidão")
        };
        assert_eq!(p.aviso, AVISO_PRONTIDAO);
        let titulos: Vec<&str> = p.cartoes.iter().map(|c| c.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "OBMEP — Nível 1",
                "Canguru de Matemática Brasil — Nível E",
                "OBM — Nível 1",
                "OPM — Categoria do 6º ano"
            ]
        );
        // O painel é o do core para este caderno: com 3 páginas vencidas o 1º passo é revisar.
        let esperado = prontidao::visao(
            &prontidao::prontidao(
                &fora.mapa,
                &fora.trilha.do_aluno(ANA),
                &fora.historico,
                regencia.atendimento().caderno(),
                dia(5),
            ),
            &fora.mapa,
            &fora.titulos,
        );
        assert_eq!(p, esperado);
        assert!(
            p.cartoes[0]
                .linhas
                .iter()
                .any(|l| l.contains("revise as 3 questões do caderno de erros"))
        );
    }

    #[test]
    fn escolher_liberada_da_aviso() {
        let (mapa, titulos) = (catalogo::mapa_curricular(), catalogo::titulos_das_aulas());
        let mut trilha = TrilhaDaTurma::default();
        let mut tela = TelaDeEstudo::default();
        tela.escolher_aula(&mut trilha, &mapa, &titulos, ANA, "calculo-esperto", false);
        assert_eq!(
            tela.aviso.as_deref(),
            Some(
                "Aula escolhida: Cálculo esperto: agrupar, distribuir e compensar. Para começar a aula, arraste um aluno até uma carteira."
            )
        );
        assert_eq!(trilha.do_aluno(ANA).escolhida(), Some("calculo-esperto"));
        let fora = Fora::nova();
        let regencia = Regencia::nova(minima());
        assert_eq!(
            fora.visao(&tela, &regencia, dia(5)).aviso,
            tela.aviso,
            "a visão leva o aviso"
        );
    }

    #[test]
    fn escolher_com_aula_em_andamento_diz_que_a_de_agora_segue() {
        let (mapa, titulos) = (catalogo::mapa_curricular(), catalogo::titulos_das_aulas());
        let mut trilha = TrilhaDaTurma::default();
        let mut tela = TelaDeEstudo::default();
        tela.escolher_aula(&mut trilha, &mapa, &titulos, ANA, "calculo-esperto", true);
        assert_eq!(
            tela.aviso.as_deref(),
            Some(
                "Aula escolhida: Cálculo esperto: agrupar, distribuir e compensar. A aula de agora segue; a escolhida começa depois dela."
            )
        );
        assert_eq!(trilha.do_aluno(ANA).escolhida(), Some("calculo-esperto"));
        // A recusa não depende de haver aula em andamento.
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            ANA,
            "galinhas-e-coelhos",
            true,
        );
        assert_eq!(tela.aviso.as_deref(), Some(AVISO_BLOQUEADA));
    }

    #[test]
    fn escolher_bloqueada_da_aviso() {
        let (mapa, titulos) = (catalogo::mapa_curricular(), catalogo::titulos_das_aulas());
        let mut trilha = TrilhaDaTurma::default();
        let mut tela = TelaDeEstudo::default();
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            ANA,
            "galinhas-e-coelhos",
            false,
        );
        assert_eq!(
            tela.aviso.as_deref(),
            Some("Esta aula ainda está bloqueada.")
        );
        assert_eq!(trilha.do_aluno(ANA).escolhida(), None);
        // Uma aula inexistente também é recusada, sem mexer na trilha.
        tela.escolher_aula(&mut trilha, &mapa, &titulos, ANA, "nao-existe", false);
        assert_eq!(tela.aviso.as_deref(), Some(AVISO_BLOQUEADA));
        // Depois de dominar os pré-requisitos, a mesma aula é aceita.
        let mut progresso = ProgressoDaTrilha::default();
        for a in ["calculo-esperto", "estimativa-e-limites"] {
            progresso.registrar(&dominada("Ana", a), dia(1));
        }
        let mut trilha = TrilhaDaTurma::nova(progresso);
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            ANA,
            "galinhas-e-coelhos",
            false,
        );
        assert_eq!(
            tela.aviso.as_deref(),
            Some(
                "Aula escolhida: Galinhas e coelhos: quatro métodos. Para começar a aula, arraste um aluno até uma carteira."
            )
        );
    }

    /// A regência com 2 páginas vencidas de Ana e 1 de Bruno (registradas em `dia(3)`).
    fn regencia_de_ana_e_bruno() -> Regencia {
        let pagina = |aluno: &str, pergunta: &str| NovoErro {
            aluno: aluno.into(),
            aula_id: ID_DO_BANCO.into(),
            pergunta_id: pergunta.into(),
            origem: Origem::Simulado,
            ..Default::default()
        };
        let mut caderno = CadernoErros::default();
        for e in [
            pagina("Ana", "obmep-f1-1-q01"),
            pagina("Ana", "obmep-f2-1-q1"),
            pagina("Bruno", "obmep-f1-1-q01"),
        ] {
            caderno.registrar_erro(e, dia(3));
        }
        Regencia::com_caderno(minima(), caderno)
    }

    #[test]
    fn revisao_e_prontidao_so_do_aluno() {
        let mut fora = Fora::nova();
        fora.aluno = BRUNO;
        let regencia = regencia_de_ana_e_bruno();
        let mut tela = TelaDeEstudo::default();
        let v = fora.visao(&tela, &regencia, dia(5));
        assert_eq!(rotulos(&v)[1], ("Revisão (1)", false));
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(r.progresso.as_deref(), Some("Questão 1 de 1"));
        fora.abrir(&mut tela, Aba::Prontidao, &regencia, dia(5));
        let ConteudoDoEstudo::Prontidao(p) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a prontidão")
        };
        assert!(
            p.cartoes[0]
                .linhas
                .iter()
                .any(|l| l.contains("revise a questão do caderno de erros")),
            "a prontidão de Bruno vê 1 página, não 3"
        );
        fora.aluno = ANA;
        assert_eq!(
            rotulos(&fora.visao(&tela, &regencia, dia(5)))[1],
            ("Revisão (2)", false)
        );
    }

    #[test]
    fn abas_com_turma() {
        let fora = Fora::nova();
        let regencia = regencia_de_ana_e_bruno();
        let mut tela = TelaDeEstudo::default();
        let v = fora.visao(&tela, &regencia, dia(5));
        assert_eq!(
            rotulos(&v),
            [
                ("Trilha", true),
                ("Revisão (2)", false),
                ("Prontidão", false),
                ("Turma", false)
            ]
        );
        fora.abrir(&mut tela, Aba::Turma, &regencia, dia(5));
        assert_eq!(tela.aba(), Aba::Turma);
        let v = fora.visao(&tela, &regencia, dia(5));
        assert_eq!(rotulos(&v)[3], ("Turma", true));
        let ConteudoDoEstudo::Turma(t) = v.conteudo else {
            panic!("a aba aberta é a turma")
        };
        assert_eq!(t.cartoes.len(), 3);
        assert!(t.cartoes[0].em_foco);
        assert_eq!(
            t.cartoes[0].linhas[2],
            "Caderno de erros: 2 ativa(s) · 2 para revisar hoje"
        );
        assert_eq!(
            t.cartoes[1].linhas[2],
            "Caderno de erros: 1 ativa(s) · 1 para revisar hoje"
        );
    }

    #[test]
    fn reabrir_troca_a_fila() {
        let mut fora = Fora::nova();
        let regencia = regencia_de_ana_e_bruno();
        let mut tela = TelaDeEstudo::default();
        fora.abrir(&mut tela, Aba::Revisao, &regencia, dia(5));
        tela.aviso = Some("sobra".into());
        fora.aluno = BRUNO;
        let ctx = fora.ctx(&regencia, dia(5));
        tela.reabrir(&fora.trilha, &fora.mapa, &fora.titulos, &ctx);
        assert_eq!(tela.aba(), Aba::Revisao, "segue na mesma aba");
        assert_eq!(tela.aviso, None);
        let ConteudoDoEstudo::Revisao(r) = fora.visao(&tela, &regencia, dia(5)).conteudo else {
            panic!("a aba aberta é a revisão")
        };
        assert_eq!(r.progresso.as_deref(), Some("Questão 1 de 1"));
    }

    #[test]
    fn escolher_aula_e_por_aluno() {
        let (mapa, titulos) = (catalogo::mapa_curricular(), catalogo::titulos_das_aulas());
        let mut trilha = TrilhaDaTurma::default();
        let mut tela = TelaDeEstudo::default();
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            BRUNO,
            "calculo-esperto",
            false,
        );
        assert_eq!(trilha.do_aluno(BRUNO).escolhida(), Some("calculo-esperto"));
        assert_eq!(trilha.do_aluno(ANA).escolhida(), None);
        // Uma aula que só Ana liberou é recusada na trilha de Bruno.
        for a in ["calculo-esperto", "estimativa-e-limites"] {
            trilha.registrar(&dominada("Ana", a), dia(1));
        }
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            BRUNO,
            "galinhas-e-coelhos",
            false,
        );
        assert_eq!(tela.aviso.as_deref(), Some(AVISO_BLOQUEADA));
        tela.escolher_aula(
            &mut trilha,
            &mapa,
            &titulos,
            ANA,
            "galinhas-e-coelhos",
            false,
        );
        assert_eq!(trilha.do_aluno(ANA).escolhida(), Some("galinhas-e-coelhos"));
        assert_eq!(trilha.do_aluno(BRUNO).escolhida(), Some("calculo-esperto"));
    }
}
