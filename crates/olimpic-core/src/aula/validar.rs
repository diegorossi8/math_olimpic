//! O validador: confere uma [`Aula`] contra a metodologia e devolve **todas** as violações, na ordem do documento.
//!
//! Ordem dos erros: raiz, plano, referências, erros previstos, quadro, etapas (os passos em ordem) e, por fim, as
//! regras globais (duração da aula, variação, erros previstos sem uso, saída, níveis da prática, referências sem uso
//! e quadro incompleto). Os conjuntos de
//! ids servem só para consulta; a saída nunca depende da ordem de iteração de um mapa.

use std::collections::HashSet;

use super::erro::{ErroAula, Regra};
use super::resposta::{
    DeErrosPrevistos, ErrosApontados, conferir_erros_previstos, conferir_resposta,
};
use super::tipos::*;
use super::{
    AULA_MINUTOS_MAX, AULA_MINUTOS_MIN, ERROS_PREVISTOS_MIN, ERROS_PREVISTOS_PEDIDOS_MAX,
    ORDEM_ETAPAS, PAUSA_MAX_S, SAIDA_MIN, VARIACAO_MAX, VARIACAO_MIN, VARIACAO_PEDIDA_MAX,
    VERSAO_FORMATO,
};
use crate::validacao::{Coletor, EspacoDeIds};

/// Um id de exemplo e o que o espaço de ids da aula não admite, para as mensagens de `id-invalido` e `id-duplicado`.
const ID_EXEMPLO: &str = "q-ancora-1";
const ID_REPETIDO: &str = "cada id aparece uma só vez na aula";

/// Valida a aula. Lista vazia = aula válida.
pub fn validar(aula: &Aula) -> Vec<ErroAula> {
    let mut v = Validador::novo(aula);
    v.raiz();
    v.plano();
    v.referencias();
    v.erros_previstos();
    v.quadro();
    v.etapas();
    v.globais();
    v.c.terminar()
}

struct Validador<'a> {
    aula: &'a Aula,
    c: Coletor<Regra>,
    /// Espaço único de ids (referências, erros, regiões, entradas e perguntas).
    ids: EspacoDeIds<'a>,
    referencias: HashSet<&'a str>,
    erros: ErrosApontados<'a>,
    entradas: HashSet<&'a str>,
    referencias_usadas: HashSet<&'a str>,
    /// Entradas escritas antes do primeiro `apagar` (ou até o fim, se nunca apaga).
    escritas_validas: HashSet<&'a str>,
    escritas: HashSet<&'a str>,
    apagadas: HashSet<&'a str>,
    apagou: bool,
}

impl<'a> Validador<'a> {
    fn novo(aula: &'a Aula) -> Self {
        Self {
            aula,
            c: Coletor::novo(),
            ids: EspacoDeIds::novo(),
            referencias: aula.referencias.iter().map(|r| r.id.as_str()).collect(),
            erros: ErrosApontados::novo(aula.erros_previstos.iter().map(|e| e.id.as_str())),
            entradas: aula
                .quadro
                .regioes
                .iter()
                .flat_map(|r| &r.entradas)
                .map(|e| e.id.as_str())
                .collect(),
            referencias_usadas: HashSet::new(),
            escritas_validas: HashSet::new(),
            escritas: HashSet::new(),
            apagadas: HashSet::new(),
            apagou: false,
        }
    }

    fn raiz(&mut self) {
        let a = self.aula;
        self.c.versao(a.versao_formato, VERSAO_FORMATO);
        self.c.id("id", &a.id, "soma-e-diferenca");
        self.c
            .texto("titulo", &a.titulo, "o título da aula não pode ficar vazio");
        self.c
            .texto("topico", &a.topico, "o tópico da aula não pode ficar vazio");
    }

    fn plano(&mut self) {
        let p = &self.aula.plano;
        let campos = [
            ("ponto_central", &p.ponto_central, "o ponto central (重点)"),
            ("ponto_dificil", &p.ponto_dificil, "o ponto difícil (难点)"),
            ("ponto_chave", &p.ponto_chave, "o ponto-chave (关键)"),
            ("pre_requisito", &p.pre_requisito, "o pré-requisito"),
        ];
        for (campo, valor, nome) in campos {
            self.c.texto(
                format!("plano.{campo}"),
                valor,
                &format!("{nome} do plano não pode ficar vazio (metodologia 2.4 e 6.3)"),
            );
        }
    }

    fn referencias(&mut self) {
        let aula = self.aula;
        for (i, r) in aula.referencias.iter().enumerate() {
            let base = format!("referencias[{i}]");
            self.c.registrar_id(
                &mut self.ids,
                format!("{base}.id"),
                &r.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c
                .prova(Regra::ReferenciaProva, &base, &r.prova, &r.nivel, r.ano);
            self.c.texto(
                format!("{base}.observacao"),
                &r.observacao,
                "diga o que foi aproveitado da prova (a estrutura, não o enunciado)",
            );
        }
    }

    fn erros_previstos(&mut self) {
        let aula = self.aula;
        let complemento = format!(
            " (a metodologia 6.3 pede de {ERROS_PREVISTOS_MIN} a {ERROS_PREVISTOS_PEDIDOS_MAX}; o formato aceita mais)"
        );
        conferir_erros_previstos(
            &mut self.c,
            &mut self.ids,
            &DeErrosPrevistos {
                caminho: "erros_previstos",
                exemplo_de_id: ID_EXEMPLO,
                repetido: ID_REPETIDO,
                minimo: ERROS_PREVISTOS_MIN,
                sujeito: "a aula",
                complemento: &complemento,
            },
            &aula.erros_previstos,
        );
    }

    fn quadro(&mut self) {
        let aula = self.aula;
        if aula.quadro.regioes.is_empty() {
            self.c.erro(
                Regra::RegiaoVazia,
                "quadro.regioes",
                "o quadro não tem nenhuma região (metodologia 4.2)",
            );
        }
        for (i, r) in aula.quadro.regioes.iter().enumerate() {
            let base = format!("quadro.regioes[{i}]");
            self.c.registrar_id(
                &mut self.ids,
                format!("{base}.id"),
                &r.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c.texto(
                format!("{base}.titulo"),
                &r.titulo,
                "o título da região do quadro não pode ficar vazio",
            );
            if r.entradas.is_empty() {
                self.c.erro(
                    Regra::RegiaoVazia,
                    format!("{base}.entradas"),
                    format!(
                        "a região `{}` não tem nenhuma entrada (metodologia 4.2)",
                        r.id
                    ),
                );
            }
            for (j, e) in r.entradas.iter().enumerate() {
                self.c.registrar_id(
                    &mut self.ids,
                    format!("{base}.entradas[{j}].id"),
                    &e.id,
                    ID_EXEMPLO,
                    ID_REPETIDO,
                );
                self.c.texto(
                    format!("{base}.entradas[{j}].texto"),
                    &e.texto,
                    "o texto da entrada do quadro não pode ficar vazio",
                );
            }
        }
    }

    /// O passo que vem depois de (`i`, `j`), mesmo na etapa seguinte.
    fn seguinte(&self, i: usize, j: usize) -> Option<&'a Passo> {
        let etapas = &self.aula.etapas;
        etapas[i]
            .passos
            .get(j + 1)
            .or_else(|| etapas[i + 1..].iter().find_map(|e| e.passos.first()))
    }

    fn etapas(&mut self) {
        let aula = self.aula;
        let encontradas: Vec<TipoEtapa> = aula.etapas.iter().map(|e| e.etapa).collect();
        if encontradas != ORDEM_ETAPAS {
            let nomes = |l: &[TipoEtapa]| -> String {
                if l.is_empty() {
                    "nenhuma".to_string()
                } else {
                    l.iter().map(|e| e.nome()).collect::<Vec<_>>().join(", ")
                }
            };
            self.c.erro(
                Regra::EtapasOrdem,
                "etapas",
                format!(
                    "esperadas {} etapas nesta ordem: {}; encontradas: {} (metodologia 4.2)",
                    ORDEM_ETAPAS.len(),
                    nomes(&ORDEM_ETAPAS),
                    nomes(&encontradas)
                ),
            );
        }
        for (i, etapa) in aula.etapas.iter().enumerate() {
            let base = format!("etapas[{i}]");
            let nome = etapa.etapa.nome();
            if etapa.minutos == 0 {
                self.c.erro(
                    Regra::EtapaMinutos,
                    format!("{base}.minutos"),
                    format!("a etapa {nome} precisa de ao menos 1 minuto (metodologia 4.2)"),
                );
            }
            if etapa.passos.is_empty() {
                self.c.erro(
                    Regra::EtapaVazia,
                    format!("{base}.passos"),
                    format!("a etapa {nome} não tem nenhum passo (metodologia 4.2)"),
                );
            }
            for (j, passo) in etapa.passos.iter().enumerate() {
                self.passo(i, j, etapa.etapa, passo);
            }
            if etapa.passos.is_empty() {
                continue;
            }
            self.regras_da_etapa(i, etapa);
        }
    }

    /// Regras 10 a 12 (revisão, quadro e âncora), que olham a etapa inteira (a etapa vazia já foi acusada).
    fn regras_da_etapa(&mut self, i: usize, etapa: &'a Etapa) {
        let base = format!("etapas[{i}]");
        let nome = etapa.etapa.nome();
        let perguntas = etapa
            .passos
            .iter()
            .filter(|p| matches!(p, Passo::Pergunta(_)))
            .count();
        if etapa.etapa == TipoEtapa::Revisao && perguntas == 0 {
            self.c.erro(
                Regra::RevisaoSemPergunta,
                base.clone(),
                "a revisão não tem nenhuma pergunta: ela recupera o pré-requisito de forma ativa (metodologia 4.2 e 6.3)",
            );
        }
        if etapa.etapa.exige_escrita()
            && !etapa.passos.iter().any(|p| matches!(p, Passo::Escrever(_)))
        {
            self.c.erro(
                Regra::EtapaSemQuadro,
                base.clone(),
                format!("a etapa {nome} não escreve nada no quadro (metodologia 4.2)"),
            );
        }
        if etapa.etapa == TipoEtapa::Ancora {
            let ancoras = etapa
                .passos
                .iter()
                .filter(|p| matches!(p, Passo::Pergunta(q) if q.uso == UsoPergunta::Ancora))
                .count();
            if ancoras > 1 {
                self.c.erro(
                    Regra::AncoraUnica,
                    base,
                    format!("a etapa {nome} tem {ancoras} perguntas de uso `ancora`; aceita no máximo 1: o problema-âncora pode ser só apresentado e resolvido pelo professor (metodologia 4.2)"),
                );
            }
        }
    }

    fn passo(&mut self, i: usize, j: usize, tipo: TipoEtapa, passo: &'a Passo) {
        let base = format!("etapas[{i}].passos[{j}]");
        match passo {
            Passo::Fala(t) => {
                self.c
                    .texto(format!("{base}.fala"), t, "a fala não pode ficar vazia")
            }
            Passo::Pausa(s) => {
                if *s == 0 || *s > PAUSA_MAX_S {
                    self.c.erro(
                        Regra::PausaDuracao,
                        format!("{base}.pausa"),
                        format!("pausa de {s} s fora de 1 a {PAUSA_MAX_S} s"),
                    );
                }
            }
            Passo::Escrever(id) => {
                if !self.entradas.contains(id.as_str()) {
                    self.c.erro(
                        Regra::ReferenciaInexistente,
                        format!("{base}.escrever"),
                        format!("a entrada `{id}` não existe no quadro"),
                    );
                } else if !self.escritas.insert(id) {
                    self.c.erro(
                        Regra::QuadroReescrito,
                        format!("{base}.escrever"),
                        format!("a entrada `{id}` já foi escrita; cada entrada aparece uma vez no quadro planejado; para um conteúdo novo, planeje outra entrada (metodologia 4.2)"),
                    );
                } else if !self.apagou {
                    self.escritas_validas.insert(id);
                }
            }
            Passo::Apagar(id) => {
                self.apagou = true;
                if !self.entradas.contains(id.as_str()) {
                    self.c.erro(
                        Regra::ReferenciaInexistente,
                        format!("{base}.apagar"),
                        format!("a entrada `{id}` não existe no quadro"),
                    );
                } else if !self.apagadas.insert(id) {
                    self.c.erro(
                        Regra::QuadroReescrito,
                        format!("{base}.apagar"),
                        format!("a entrada `{id}` já foi apagada; cada entrada se apaga uma só vez (metodologia 4.2)"),
                    );
                }
                if self
                    .seguinte(i, j)
                    .is_some_and(|p| !matches!(p, Passo::Apagar(_)))
                {
                    self.c.erro(
                        Regra::QuadroApagadoNoMeio,
                        format!("{base}.apagar"),
                        "o quadro planejado não se apaga no meio da aula; só depois do último passo (metodologia 4.2)",
                    );
                }
            }
            Passo::Pergunta(q) => self.pergunta(tipo, &format!("{base}.pergunta"), q),
        }
    }

    fn pergunta(&mut self, tipo: TipoEtapa, base: &str, q: &'a Pergunta) {
        self.c.registrar_id(
            &mut self.ids,
            format!("{base}.id"),
            &q.id,
            ID_EXEMPLO,
            ID_REPETIDO,
        );
        self.c.texto(
            format!("{base}.enunciado"),
            &q.enunciado,
            "a pergunta precisa de enunciado",
        );
        self.c.texto(
            format!("{base}.explicacao"),
            &q.explicacao,
            "a pergunta precisa de explicação (a conta ou o raciocínio do gabarito)",
        );
        if !tipo.usos_permitidos().contains(&q.uso) {
            self.c.erro(
                Regra::UsoForaDaEtapa,
                format!("{base}.uso"),
                format!(
                    "uso `{}` não cabe na etapa {} (metodologia 4.2); aceitos: {}",
                    q.uso.codigo(),
                    tipo.nome(),
                    tipo.usos_permitidos()
                        .iter()
                        .map(|u| u.codigo())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
        }
        match &q.referencia {
            Some(r) if self.referencias.contains(r.as_str()) => {
                self.referencias_usadas.insert(r);
            }
            Some(r) => self.c.erro(
                Regra::ReferenciaInexistente,
                format!("{base}.referencia"),
                format!("a referência `{r}` não foi declarada em `referencias`"),
            ),
            None if matches!(q.uso, UsoPergunta::Ancora | UsoPergunta::Pratica) => self.c.erro(
                Regra::ReferenciaAusente,
                base,
                format!(
                    "a pergunta de uso `{}` precisa de `referencia`: a prova que a inspirou",
                    q.uso.codigo()
                ),
            ),
            None => {}
        }
        self.campos_do_uso(base, q);
        conferir_resposta(
            &mut self.c,
            &mut self.erros,
            &format!("{base}.resposta"),
            &q.resposta,
        );
    }

    /// Regra `campo-do-uso` e os textos da variação.
    fn campos_do_uso(&mut self, base: &str, q: &Pergunta) {
        match (&q.variacao, q.uso == UsoPergunta::Variacao) {
            (None, true) => self.c.erro(
                Regra::CampoDoUso,
                base,
                "o item da sequência de variação não declara a função (`variacao`) (metodologia 2.2)",
            ),
            (Some(_), false) => self.c.erro(
                Regra::CampoDoUso,
                format!("{base}.variacao"),
                format!("`variacao` só cabe em pergunta de uso `variacao`, não `{}`", q.uso.codigo()),
            ),
            (Some(v), true) => {
                if v.categorias.is_empty() {
                    self.c.erro(
                        Regra::CampoDoUso,
                        format!("{base}.variacao.categorias"),
                        "o item de variação precisa de ao menos uma categoria (metodologia 2.2 e 6.3)",
                    );
                }
                let v_base = format!("{base}.variacao");
                self.c.texto(format!("{v_base}.funcao"), &v.funcao, "o item de variação precisa declarar a sua função (metodologia 2.2)");
                self.c.texto(format!("{v_base}.muda"), &v.muda, "diga o que muda neste item da variação (metodologia 2.2)");
                self.c.texto(format!("{v_base}.permanece"), &v.permanece, "diga o que permanece neste item da variação (metodologia 2.2)");
            }
            (None, false) => {}
        }
        match (q.nivel, q.uso == UsoPergunta::Pratica) {
            (None, true) => self.c.erro(
                Regra::CampoDoUso,
                base,
                format!(
                    "a pergunta de prática precisa de `nivel`: {} (metodologia 6.3)",
                    niveis_da_pratica()
                ),
            ),
            (Some(_), false) => self.c.erro(
                Regra::CampoDoUso,
                format!("{base}.nivel"),
                format!(
                    "`nivel` só cabe em pergunta de uso `pratica`, não `{}`",
                    q.uso.codigo()
                ),
            ),
            _ => {}
        }
    }

    /// Regras que olham a aula inteira.
    fn globais(&mut self) {
        let aula = self.aula;
        let etapa_de = |tipo: TipoEtapa| {
            aula.etapas
                .iter()
                .position(|e| e.etapa == tipo)
                .map(|i| format!("etapas[{i}]"))
        };
        let minutos: u32 = aula.etapas.iter().map(|e| u32::from(e.minutos)).sum();
        if !(AULA_MINUTOS_MIN..=AULA_MINUTOS_MAX).contains(&minutos) {
            self.c.erro(
                Regra::AulaDuracao,
                "etapas",
                format!("as etapas somam {minutos} minuto(s); a aula tem de {AULA_MINUTOS_MIN} a {AULA_MINUTOS_MAX} (metodologia 4.2)"),
            );
        }
        self.variacao(etapa_de(TipoEtapa::Variacao).unwrap_or_else(|| "etapas".to_string()));

        for (i, e) in aula.erros_previstos.iter().enumerate() {
            if !self.erros.usado(&e.id) {
                self.c.erro(
                    Regra::ErroPrevistoSemUso,
                    format!("erros_previstos[{i}]"),
                    format!("o erro previsto `{}` não é apontado por nenhuma alternativa nem resposta numérica; ele existe para ser detectado (metodologia 2.4)", e.id),
                );
            }
        }
        let saidas = aula
            .perguntas()
            .filter(|(_, _, q)| q.uso == UsoPergunta::Saida)
            .count();
        if saidas < SAIDA_MIN {
            self.c.erro(
                Regra::SaidaQuantidade,
                etapa_de(TipoEtapa::PraticaIndividual).unwrap_or_else(|| "etapas".to_string()),
                format!("a aula tem {saidas} item(ns) de saída; precisa de ao menos {SAIDA_MIN} (metodologia 6.3)"),
            );
        }
        let caminho_pratica =
            etapa_de(TipoEtapa::PraticaIndividual).unwrap_or_else(|| "etapas".to_string());
        for nivel in NivelPratica::TODOS {
            let cobre = aula
                .perguntas()
                .any(|(_, _, q)| q.uso == UsoPergunta::Pratica && q.nivel == Some(nivel));
            if !cobre {
                self.c.erro(
                    Regra::PraticaNiveis,
                    caminho_pratica.clone(),
                    format!(
                        "a tarefa individual não tem nenhuma pergunta de prática no nível `{}`: ela cobre {} sobre o mesmo conceito (metodologia 6.3)",
                        nivel.codigo(),
                        niveis_da_pratica()
                    ),
                );
            }
        }
        for (i, r) in aula.referencias.iter().enumerate() {
            if !self.referencias_usadas.contains(r.id.as_str()) {
                self.c.erro(
                    Regra::ReferenciaSemUso,
                    format!("referencias[{i}]"),
                    format!("a referência `{}` não é usada por nenhuma pergunta", r.id),
                );
            }
        }
        let quando = if self.apagou {
            "antes do primeiro apagar"
        } else {
            "antes do fim da aula"
        };
        for (i, r) in aula.quadro.regioes.iter().enumerate() {
            for (j, e) in r.entradas.iter().enumerate() {
                if !self.escritas_validas.contains(e.id.as_str()) {
                    self.c.erro(
                        Regra::QuadroIncompleto,
                        format!("quadro.regioes[{i}].entradas[{j}]"),
                        format!("a entrada `{}` do quadro planejado não foi escrita {quando}; o quadro final mostra a estrutura inteira (metodologia 4.2 e 6.3)", e.id),
                    );
                }
            }
        }
    }

    /// Regras 16 a 18 sobre a sequência de variação.
    fn variacao(&mut self, caminho: String) {
        let aula = self.aula;
        let itens: Vec<(usize, usize, &Pergunta)> = aula
            .perguntas()
            .filter(|(_, _, q)| q.uso == UsoPergunta::Variacao)
            .collect();
        if !(VARIACAO_MIN..=VARIACAO_MAX).contains(&itens.len()) {
            self.c.erro(
                Regra::VariacaoQuantidade,
                caminho.clone(),
                format!("a sequência de variação tem {} item(ns); use de {VARIACAO_MIN} a {VARIACAO_MAX} (a metodologia 6.3 pede de {VARIACAO_MIN} a {VARIACAO_PEDIDA_MAX}; o formato aceita até {VARIACAO_MAX} por causa da aula piloto, ROADMAP)", itens.len()),
            );
        }
        let Some(&(ui, uj, ultimo)) = itens.last() else {
            return;
        };
        let tem = |cat: &[CategoriaVariacao]| {
            itens.iter().any(|(_, _, q)| {
                q.variacao
                    .as_ref()
                    .is_some_and(|v| v.categorias.iter().any(|c| cat.contains(c)))
            })
        };
        // Impossibilidade conta como contraexemplo (é o caso em que a afirmação falha); o caso-limite é à parte.
        let exigidos: [(&[CategoriaVariacao], &str, &str); 5] = [
            (
                &[CategoriaVariacao::NaoPadrao],
                "nenhum item não padrão",
                "2.2 e 6.3",
            ),
            (
                &[
                    CategoriaVariacao::Contraexemplo,
                    CategoriaVariacao::Impossibilidade,
                ],
                "nenhum contraexemplo nem item de impossibilidade",
                "2.2 e 6.3",
            ),
            (
                &[CategoriaVariacao::CasoLimite],
                "nenhum caso-limite",
                "2.2 e 6.2",
            ),
            (
                &[CategoriaVariacao::Inversao],
                "nenhum item de inversão",
                "2.2 e 6.3",
            ),
            (
                &[CategoriaVariacao::Generalizacao],
                "nenhum item de generalização",
                "2.2 e 6.3",
            ),
        ];
        for (categorias, falta, secao) in exigidos {
            if !tem(categorias) {
                self.c.erro(
                    Regra::VariacaoCobertura,
                    caminho.clone(),
                    format!("a sequência de variação não tem {falta} (metodologia {secao})"),
                );
            }
        }
        let termina_em_generalizacao = ultimo
            .variacao
            .as_ref()
            .is_some_and(|v| v.categorias.contains(&CategoriaVariacao::Generalizacao));
        if !termina_em_generalizacao {
            self.c.erro(
                Regra::VariacaoFinal,
                format!("etapas[{ui}].passos[{uj}].pergunta"),
                "o último item da sequência de variação não é uma generalização: a sequência termina em generalização (metodologia 2.2)",
            );
        }
    }
}

/// Os níveis da tarefa, pelo nome do JSON: `base, variacao e extensao`.
fn niveis_da_pratica() -> String {
    let nomes: Vec<String> = NivelPratica::TODOS.iter().map(|n| n.codigo()).collect();
    match nomes.split_last() {
        Some((ultimo, resto)) => format!("{} e {ultimo}", resto.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMA: &str = include_str!("../../tests/fixtures/aulas/minima.json");

    fn minima() -> Aula {
        serde_json::from_str(MINIMA).expect("a fixture mínima deve ler")
    }

    fn regras(erros: &[ErroAula]) -> Vec<&'static str> {
        erros.iter().map(|e| e.regra.codigo()).collect()
    }

    #[test]
    fn minima_nao_tem_erros() {
        assert_eq!(validar(&minima()), vec![]);
    }

    #[test]
    fn mensagens_exatas() {
        let mut a = minima();
        // Sem inversão: a V3 passa a ser só `padrao`.
        let Passo::Pergunta(v3) = &mut a.etapas[3].passos[4] else {
            panic!("v3")
        };
        v3.variacao.as_mut().unwrap().categorias = vec![CategoriaVariacao::Padrao];
        let erros = validar(&a);
        assert_eq!(erros.len(), 1, "{erros:?}");
        assert_eq!(erros[0].regra, Regra::VariacaoCobertura);
        assert_eq!(erros[0].caminho, "etapas[3]");
        assert_eq!(
            erros[0].mensagem,
            "a sequência de variação não tem nenhum item de inversão (metodologia 2.2 e 6.3)"
        );

        // Apagar no meio: logo depois da âncora.
        let mut a = minima();
        a.etapas[1]
            .passos
            .insert(2, Passo::Apagar("q-ancora-1".into()));
        let erros = validar(&a);
        let e = erros
            .iter()
            .find(|e| e.regra == Regra::QuadroApagadoNoMeio)
            .expect("apagar no meio");
        assert_eq!(e.caminho, "etapas[1].passos[2].apagar");
        assert_eq!(
            e.mensagem,
            "o quadro planejado não se apaga no meio da aula; só depois do último passo (metodologia 4.2)"
        );

        // Etapas trocadas.
        let mut a = minima();
        a.etapas.swap(1, 2);
        let erros = validar(&a);
        assert_eq!(erros.len(), 1, "{erros:?}");
        assert_eq!(
            erros[0].mensagem,
            "esperadas 6 etapas nesta ordem: Revisão, Problema-âncora, Exploração guiada, Prática com variação, Síntese, Prática individual; encontradas: Revisão, Exploração guiada, Problema-âncora, Prática com variação, Síntese, Prática individual (metodologia 4.2)"
        );
    }

    #[test]
    fn ancora_sem_pergunta_e_valida_se_escreve_o_problema() {
        // (a) a pergunta da âncora deixa de ser de uso `ancora`.
        let mut a = minima();
        let Passo::Pergunta(a1) = &mut a.etapas[1].passos[2] else {
            panic!("a1")
        };
        a1.uso = UsoPergunta::Verificacao;
        assert_eq!(validar(&a), vec![]);

        // (b) a pergunta da âncora some: o professor só apresenta e resolve o problema.
        let mut a = minima();
        a.etapas[1].passos.remove(2);
        assert_eq!(validar(&a), vec![]);
    }

    #[test]
    fn ancora_sem_escrever_acusa_etapa_sem_quadro() {
        // O `escrever` do problema vai para o começo da exploração: a âncora fica sem quadro.
        let mut a = minima();
        let escrever = a.etapas[1].passos.remove(1);
        a.etapas[2].passos.insert(0, escrever);
        let erros = validar(&a);
        assert_eq!(regras(&erros), ["etapa-sem-quadro"], "{erros:?}");
        assert_eq!(erros[0].caminho, "etapas[1]");
    }

    #[test]
    fn mesma_entrada_mesmos_erros() {
        let mut a = minima();
        a.titulo.clear();
        a.topico.clear();
        a.plano.ponto_chave = " ".into();
        a.erros_previstos[0].reacao.clear();
        a.etapas[1].minutos += a.etapas[0].minutos; // a soma continua 40: só `etapa-minutos` dispara
        a.etapas[0].minutos = 0;
        let primeira = validar(&a);
        assert_eq!(primeira.len(), 5, "{primeira:?}");
        assert_eq!(primeira, validar(&a));
        assert_eq!(
            regras(&primeira),
            [
                "texto-vazio",
                "texto-vazio",
                "texto-vazio",
                "texto-vazio",
                "etapa-minutos"
            ]
        );
    }

    #[test]
    fn varios_erros_de_uma_vez() {
        let mut a = minima();
        a.erros_previstos[0].reacao.clear();
        a.etapas[5].passos.remove(2); // s3
        let erros = validar(&a);
        let r = regras(&erros);
        assert!(
            r.contains(&"texto-vazio") && r.contains(&"saida-quantidade"),
            "{erros:?}"
        );
        // s3 apontava os dois erros previstos que o resto da aula também aponta: sem colaterais.
        assert_eq!(erros.len(), 2, "{erros:?}");
    }

    #[test]
    fn sem_variacao_nao_ha_cascata_de_cobertura() {
        let mut a = minima();
        a.etapas[3]
            .passos
            .retain(|p| !matches!(p, Passo::Pergunta(_)));
        let erros = validar(&a);
        assert_eq!(regras(&erros), ["variacao-quantidade"]);
    }

    #[test]
    fn duracao_aceita_de_40_a_45_minutos() {
        let com = |extra: i16| {
            let mut a = minima();
            a.etapas[0].minutos = (i16::from(a.etapas[0].minutos) + extra) as u8;
            regras(&validar(&a))
        };
        assert_eq!(
            minima()
                .etapas
                .iter()
                .map(|e| u32::from(e.minutos))
                .sum::<u32>(),
            40
        );
        assert!(com(0).is_empty());
        assert!(com(5).is_empty(), "45 minutos ainda vale");
        assert_eq!(com(6), ["aula-duracao"], "46 minutos passa do limite");
        assert_eq!(com(-1), ["aula-duracao"], "39 minutos fica abaixo");
    }

    #[test]
    fn niveis_da_tarefa_um_erro_por_nivel_faltante() {
        let mut a = minima();
        for passo in &mut a.etapas[5].passos {
            if let Passo::Pergunta(q) = passo
                && q.uso == UsoPergunta::Pratica
            {
                q.nivel = Some(NivelPratica::Base);
            }
        }
        let erros = validar(&a);
        assert_eq!(regras(&erros), ["pratica-niveis", "pratica-niveis"]);
        assert_eq!(erros[0].caminho, "etapas[5]");
        assert_eq!(
            erros[0].mensagem,
            "a tarefa individual não tem nenhuma pergunta de prática no nível `variacao`: ela cobre base, variacao e extensao sobre o mesmo conceito (metodologia 6.3)"
        );
        assert!(
            erros[1].mensagem.contains("`extensao`"),
            "{}",
            erros[1].mensagem
        );
    }

    #[test]
    fn mensagens_distinguem_a_metodologia_do_formato() {
        // 6.3 pede de 4 a 6 itens e de 2 a 3 erros; o formato aceita até 8 itens e mais erros.
        let mut a = minima();
        a.etapas[3].passos.truncate(2); // só v1
        let erros = validar(&a);
        let m = &erros
            .iter()
            .find(|e| e.regra == Regra::VariacaoQuantidade)
            .expect("quantidade")
            .mensagem;
        assert!(m.contains("a metodologia 6.3 pede de 4 a 6"), "{m}");
        assert!(m.contains("o formato aceita até 8"), "{m}");

        let mut a = minima();
        a.erros_previstos.truncate(1);
        let erros = validar(&a);
        let m = &erros
            .iter()
            .find(|e| e.regra == Regra::ErrosPrevistosQuantidade)
            .expect("erros previstos")
            .mensagem;
        assert!(m.contains("a metodologia 6.3 pede de 2 a 3"), "{m}");
        assert!(m.contains("o formato aceita mais"), "{m}");
    }

    #[test]
    fn quadro_reescrito_nao_manda_apagar_e_escrever_de_novo() {
        let mut a = minima();
        a.etapas[4]
            .passos
            .push(Passo::Escrever("q-metodo-1".into()));
        let erros = validar(&a);
        assert_eq!(regras(&erros), ["quadro-reescrito"]);
        let m = &erros[0].mensagem;
        assert!(
            m.contains("cada entrada aparece uma vez no quadro planejado"),
            "{m}"
        );
        assert!(m.contains("planeje outra entrada"), "{m}");
        assert!(!m.contains("apagar e escrever"), "{m}");
    }

    #[test]
    fn nivel_da_referencia_e_o_da_prova() {
        let mut a = minima();
        a.referencias[0].nivel = "Nível 3".into();
        let erros = validar(&a);
        assert_eq!(regras(&erros), ["referencia-prova"]);
        assert_eq!(erros[0].caminho, "referencias[0].nivel");
        assert_eq!(
            erros[0].mensagem,
            "nível `Nível 3` não é o da prova-alvo OBMEP; esperado: `Nível 1`"
        );
    }
}
