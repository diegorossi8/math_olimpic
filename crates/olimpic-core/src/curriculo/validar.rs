//! O validador: confere um [`MapaCurricular`] e devolve **todas** as violações, na ordem do documento.
//!
//! Ordem dos erros: versão, áreas, tópicos (com as evidências e as aulas de cada um), blocos, fontes, classificação
//! e, por fim, as regras globais (ciclos de pré-requisito, tópicos sem fonte, provas sem amostra, cobertura dos
//! blocos, ordem de ensino, aulas por bloco e aulas repetidas). Os conjuntos e mapas de ids servem só para consulta;
//! a saída nunca depende da ordem de iteração deles.

use std::collections::{HashMap, HashSet};

use super::erro::{ErroCurriculo, RegraCurriculo};
use super::tipos::*;
use super::{AULAS_POR_BLOCO_MAX, VERSAO_FORMATO};
use crate::aula::Referencia;
use crate::identidade::{PROVAS_ALVO, prova_alvo};
use crate::validacao::{Coletor, EspacoDeIds};

/// Um id de exemplo e o que o espaço de ids do mapa não admite, para as mensagens de `id-invalido` e `id-duplicado`.
const ID_EXEMPLO: &str = "soma-e-diferenca";
const ID_REPETIDO: &str = "áreas, tópicos, blocos, fontes e evidências não repetem ids";

/// Valida o mapa. Lista vazia = mapa válido.
pub fn validar(mapa: &MapaCurricular) -> Vec<ErroCurriculo> {
    let mut v = Validador::novo(mapa);
    v.raiz();
    v.areas();
    v.topicos();
    v.blocos();
    v.fontes();
    v.classificacao();
    v.globais();
    v.c.terminar()
}

struct Validador<'a> {
    mapa: &'a MapaCurricular,
    c: Coletor<RegraCurriculo>,
    /// Espaço único de ids (áreas, tópicos, blocos, fontes e evidências).
    ids: EspacoDeIds<'a>,
    areas: HashSet<&'a str>,
    /// Id do tópico → índice da primeira declaração.
    topicos: HashMap<&'a str, usize>,
    /// Id da fonte → índice da primeira declaração.
    fontes: HashMap<&'a str, usize>,
}

impl<'a> Validador<'a> {
    fn novo(mapa: &'a MapaCurricular) -> Self {
        let primeiros = |ids: Vec<&'a str>| {
            let mut m = HashMap::new();
            for (i, id) in ids.into_iter().enumerate() {
                m.entry(id).or_insert(i);
            }
            m
        };
        Self {
            mapa,
            c: Coletor::novo(),
            ids: EspacoDeIds::novo(),
            areas: mapa.areas.iter().map(|a| a.id.as_str()).collect(),
            topicos: primeiros(mapa.topicos.iter().map(|t| t.id.as_str()).collect()),
            fontes: primeiros(mapa.fontes.iter().map(|f| f.id.as_str()).collect()),
        }
    }

    fn raiz(&mut self) {
        self.c.versao(self.mapa.versao_formato, VERSAO_FORMATO);
    }

    fn areas(&mut self) {
        let mapa = self.mapa;
        for (i, a) in mapa.areas.iter().enumerate() {
            self.c.registrar_id(
                &mut self.ids,
                format!("areas[{i}].id"),
                &a.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c.texto(
                format!("areas[{i}].nome"),
                &a.nome,
                "o nome da área não pode ficar vazio",
            );
        }
    }

    fn topicos(&mut self) {
        let mapa = self.mapa;
        for (i, t) in mapa.topicos.iter().enumerate() {
            let base = format!("topicos[{i}]");
            self.c.registrar_id(
                &mut self.ids,
                format!("{base}.id"),
                &t.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c.texto(
                format!("{base}.nome"),
                &t.nome,
                "o nome do tópico não pode ficar vazio",
            );
            self.c.texto(
                format!("{base}.descricao"),
                &t.descricao,
                "descreva o que o tópico ensina",
            );
            if !self.areas.contains(t.area.as_str()) {
                self.c.erro(
                    RegraCurriculo::ReferenciaInexistente,
                    format!("{base}.area"),
                    format!("a área `{}` não existe", t.area),
                );
            }
            for (k, p) in t.pre_requisitos.iter().enumerate() {
                if !self.topicos.contains_key(p.as_str()) {
                    self.c.erro(
                        RegraCurriculo::ReferenciaInexistente,
                        format!("{base}.pre_requisitos[{k}]"),
                        format!("o pré-requisito `{p}` não é um tópico"),
                    );
                }
            }
            for (j, e) in t.evidencias.iter().enumerate() {
                self.evidencia(&format!("{base}.evidencias[{j}]"), e);
            }
            if t.aulas_previstas == 0 {
                self.c.erro(
                    RegraCurriculo::AulasPrevistas,
                    format!("{base}.aulas_previstas"),
                    "todo tópico prevê ao menos 1 aula",
                );
            }
            if t.aulas.len() as u64 > u64::from(t.aulas_previstas) {
                self.c.erro(
                    RegraCurriculo::AulasPrevistas,
                    format!("{base}.aulas"),
                    format!(
                        "o tópico lista {} aulas, mais do que as {} previstas",
                        t.aulas.len(),
                        t.aulas_previstas
                    ),
                );
            }
        }
    }

    fn evidencia(&mut self, base: &str, e: &'a Referencia) {
        self.c.registrar_id(
            &mut self.ids,
            format!("{base}.id"),
            &e.id,
            ID_EXEMPLO,
            ID_REPETIDO,
        );
        self.c.prova(
            RegraCurriculo::ProvaInvalida,
            base,
            &e.prova,
            &e.nivel,
            e.ano,
        );
        if e.questao.is_none() {
            self.c.erro(
                RegraCurriculo::ProvaInvalida,
                format!("{base}.questao"),
                "a evidência precisa do número da questão",
            );
        }
        self.c.texto(
            format!("{base}.observacao"),
            &e.observacao,
            "diga só a estrutura da questão, nunca o enunciado",
        );
    }

    fn blocos(&mut self) {
        let mapa = self.mapa;
        let mut vistos: HashSet<&str> = HashSet::new();
        for (b, bloco) in mapa.blocos.iter().enumerate() {
            let base = format!("blocos[{b}]");
            self.c.registrar_id(
                &mut self.ids,
                format!("{base}.id"),
                &bloco.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c.texto(
                format!("{base}.nome"),
                &bloco.nome,
                "o nome do bloco não pode ficar vazio",
            );
            if bloco.topicos.is_empty() {
                self.c.erro(
                    RegraCurriculo::BlocoCobertura,
                    format!("{base}.topicos"),
                    "bloco sem tópicos",
                );
            }
            for (k, t) in bloco.topicos.iter().enumerate() {
                let caminho = format!("{base}.topicos[{k}]");
                if !self.topicos.contains_key(t.as_str()) {
                    self.c.erro(
                        RegraCurriculo::ReferenciaInexistente,
                        caminho,
                        format!("o tópico `{t}` não existe"),
                    );
                } else if !vistos.insert(t.as_str()) {
                    self.c.erro(
                        RegraCurriculo::BlocoCobertura,
                        caminho,
                        format!("o tópico `{t}` já está em um bloco: cada tópico entra em um só"),
                    );
                }
            }
        }
    }

    fn fontes(&mut self) {
        let mapa = self.mapa;
        let mut edicoes: HashSet<(&str, u16, Option<u8>)> = HashSet::new();
        for (i, f) in mapa.fontes.iter().enumerate() {
            let base = format!("fontes[{i}]");
            self.c.registrar_id(
                &mut self.ids,
                format!("{base}.id"),
                &f.id,
                ID_EXEMPLO,
                ID_REPETIDO,
            );
            self.c.prova(
                RegraCurriculo::ProvaInvalida,
                &base,
                &f.prova,
                &f.nivel,
                f.ano,
            );
            if let Some(alvo) = prova_alvo(&f.prova) {
                let ok = match f.fase {
                    None => alvo.fases.is_empty(),
                    Some(n) => alvo.fases.contains(&n),
                };
                if !ok {
                    self.c.erro(
                        RegraCurriculo::ProvaInvalida,
                        format!("{base}.fase"),
                        match f.fase {
                            None => format!(
                                "a prova {} precisa da fase (uma de {:?})",
                                alvo.nome, alvo.fases
                            ),
                            Some(n) if alvo.fases.is_empty() => {
                                format!("a prova {} tem fase única; tire a fase {n}", alvo.nome)
                            }
                            Some(n) => format!(
                                "fase {n} inexistente na prova {}; fases: {:?}",
                                alvo.nome, alvo.fases
                            ),
                        },
                    );
                }
            }
            if !edicoes.insert((f.prova.as_str(), f.ano, f.fase)) {
                let fase = f.fase.map(|n| format!(" fase {n}")).unwrap_or_default();
                self.c.erro(
                    RegraCurriculo::ProvaInvalida,
                    format!("{base}.ano"),
                    format!(
                        "edição repetida: {} {}{} já está nas fontes (mesma prova, ano e fase)",
                        f.prova, f.ano, fase
                    ),
                );
            }
            self.c.texto(
                format!("{base}.onde"),
                &f.onde,
                "diga onde a prova está (URL ou arquivo em provas/)",
            );
            if f.acesso == Acesso::Publico
                && !f.onde.trim().is_empty()
                && !(f.onde.starts_with("http://") || f.onde.starts_with("https://"))
            {
                self.c.erro(
                    RegraCurriculo::ProvaInvalida,
                    format!("{base}.onde"),
                    "fonte pública precisa de uma URL que comece com http:// ou https://",
                );
            }
            self.c.texto(
                format!("{base}.observacao"),
                &f.observacao,
                "diga o caderno ou o nível da prova que foi lido",
            );
            if f.questoes == 0 {
                self.c.erro(
                    RegraCurriculo::ClassificacaoIncompleta,
                    format!("{base}.questoes"),
                    "a fonte precisa ter ao menos 1 questão",
                );
            }
        }
    }

    fn classificacao(&mut self) {
        let mapa = self.mapa;
        // Por fonte: as questões já classificadas.
        let mut feitas: HashMap<usize, HashSet<u32>> = HashMap::new();
        for (i, c) in mapa.classificacao.iter().enumerate() {
            let base = format!("classificacao[{i}]");
            if !self.topicos.contains_key(c.topico.as_str()) {
                self.c.erro(
                    RegraCurriculo::ReferenciaInexistente,
                    format!("{base}.topico"),
                    format!("o tópico `{}` não existe", c.topico),
                );
            }
            let Some(&fi) = self.fontes.get(c.fonte.as_str()) else {
                self.c.erro(
                    RegraCurriculo::ReferenciaInexistente,
                    format!("{base}.fonte"),
                    format!("a fonte `{}` não existe", c.fonte),
                );
                continue;
            };
            let total = mapa.fontes[fi].questoes;
            if c.questao == 0 || c.questao > total {
                self.c.erro(
                    RegraCurriculo::ClassificacaoIncompleta,
                    format!("{base}.questao"),
                    format!(
                        "a questão {} está fora da faixa 1 a {total} da fonte `{}`",
                        c.questao, c.fonte
                    ),
                );
            } else if !feitas.entry(fi).or_default().insert(c.questao) {
                self.c.erro(
                    RegraCurriculo::ClassificacaoIncompleta,
                    format!("{base}.questao"),
                    format!(
                        "a questão {} da fonte `{}` já foi classificada: um tópico por questão",
                        c.questao, c.fonte
                    ),
                );
            }
        }
        for (i, f) in mapa.fontes.iter().enumerate() {
            if self.fontes.get(f.id.as_str()) != Some(&i) {
                continue; // fonte duplicada: já acusada em `id-duplicado`
            }
            let vazio = HashSet::new();
            let feitas = feitas.get(&i).unwrap_or(&vazio);
            let faltam: Vec<String> = (1..=f.questoes)
                .filter(|q| !feitas.contains(q))
                .map(|q| q.to_string())
                .collect();
            if f.questoes > 0 && !faltam.is_empty() {
                self.c.erro(
                    RegraCurriculo::ClassificacaoIncompleta,
                    format!("fontes[{i}].questoes"),
                    format!(
                        "falta classificar {} de {} questões da fonte `{}`: {}",
                        faltam.len(),
                        f.questoes,
                        f.id,
                        faltam.join(", ")
                    ),
                );
            }
        }
    }

    fn globais(&mut self) {
        self.ciclos();
        self.topicos_sem_fonte();
        for p in &PROVAS_ALVO {
            if !self.mapa.fontes.iter().any(|f| f.prova == p.nome) {
                self.c.erro(
                    RegraCurriculo::ProvaSemAmostra,
                    "fontes",
                    format!(
                        "a prova-alvo {} não tem nenhuma fonte: classifique ao menos uma edição",
                        p.nome
                    ),
                );
            }
        }
        self.cobertura_e_ordem();
        self.aulas_por_bloco();
        self.aulas_repetidas();
    }

    /// Regra `pre-requisito-ciclo`: DFS em ordem de declaração; cada aresta de volta acusa um ciclo.
    fn ciclos(&mut self) {
        #[derive(Clone, Copy, PartialEq)]
        enum Cor {
            Branco,
            Cinza,
            Preto,
        }
        let mapa = self.mapa;
        let mut cor = vec![Cor::Branco; mapa.topicos.len()];
        let mut caminho: Vec<usize> = Vec::new();
        let mut achados: Vec<(usize, usize, String)> = Vec::new();

        fn visitar(
            u: usize,
            mapa: &MapaCurricular,
            primeiros: &HashMap<&str, usize>,
            cor: &mut [Cor],
            caminho: &mut Vec<usize>,
            achados: &mut Vec<(usize, usize, String)>,
        ) {
            cor[u] = Cor::Cinza;
            caminho.push(u);
            for (k, p) in mapa.topicos[u].pre_requisitos.iter().enumerate() {
                let Some(&v) = primeiros.get(p.as_str()) else {
                    continue;
                };
                match cor[v] {
                    Cor::Branco => visitar(v, mapa, primeiros, cor, caminho, achados),
                    Cor::Cinza => {
                        let inicio = caminho.iter().position(|&n| n == v).unwrap_or(0);
                        let mut ids: Vec<&str> = caminho[inicio..]
                            .iter()
                            .map(|&n| mapa.topicos[n].id.as_str())
                            .collect();
                        ids.push(mapa.topicos[v].id.as_str());
                        achados.push((u, k, ids.join(" → ")));
                    }
                    Cor::Preto => {}
                }
            }
            caminho.pop();
            cor[u] = Cor::Preto;
        }

        for u in 0..mapa.topicos.len() {
            if cor[u] == Cor::Branco {
                visitar(u, mapa, &self.topicos, &mut cor, &mut caminho, &mut achados);
            }
        }
        for (u, k, texto) in achados {
            self.c.erro(
                RegraCurriculo::PreRequisitoCiclo,
                format!("topicos[{u}].pre_requisitos[{k}]"),
                format!("ciclo de pré-requisitos: {texto}"),
            );
        }
    }

    fn topicos_sem_fonte(&mut self) {
        let mapa = self.mapa;
        let com_questao: HashSet<&str> = mapa
            .classificacao
            .iter()
            .map(|c| c.topico.as_str())
            .collect();
        for (i, t) in mapa.topicos.iter().enumerate() {
            if t.evidencias.is_empty() && !com_questao.contains(t.id.as_str()) {
                self.c.erro(
                    RegraCurriculo::TopicoSemFonte,
                    format!("topicos[{i}]"),
                    format!(
                        "o tópico `{}` não tem questão classificada nem evidência: ache uma questão real ou retire o tópico",
                        t.id
                    ),
                );
            }
        }
    }

    /// Regras `bloco-cobertura` (tópico em nenhum bloco) e `ordem-de-ensino`.
    fn cobertura_e_ordem(&mut self) {
        let mapa = self.mapa;
        // Posição de cada tópico na ordem de ensino (primeira ocorrência).
        let mut posicao: HashMap<&str, usize> = HashMap::new();
        for (n, id) in mapa
            .blocos
            .iter()
            .flat_map(|b| b.topicos.iter())
            .enumerate()
        {
            posicao.entry(id.as_str()).or_insert(n);
        }
        for (i, t) in mapa.topicos.iter().enumerate() {
            if !posicao.contains_key(t.id.as_str()) {
                self.c.erro(
                    RegraCurriculo::BlocoCobertura,
                    format!("topicos[{i}]"),
                    format!("o tópico `{}` não está em nenhum bloco", t.id),
                );
            }
        }
        let mut n = 0usize;
        for (b, bloco) in mapa.blocos.iter().enumerate() {
            for (k, id) in bloco.topicos.iter().enumerate() {
                let aqui = n;
                n += 1;
                let Some(&i) = self.topicos.get(id.as_str()) else {
                    continue;
                };
                for p in &mapa.topicos[i].pre_requisitos {
                    if p == id {
                        continue; // o próprio tópico: já é ciclo
                    }
                    if posicao.get(p.as_str()).is_some_and(|&pp| pp > aqui) {
                        self.c.erro(
                            RegraCurriculo::OrdemDeEnsino,
                            format!("blocos[{b}].topicos[{k}]"),
                            format!("o tópico `{id}` vem antes do seu pré-requisito `{p}`"),
                        );
                    }
                }
            }
        }
    }

    fn aulas_por_bloco(&mut self) {
        let mapa = self.mapa;
        for (b, bloco) in mapa.blocos.iter().enumerate() {
            let soma: u64 = bloco
                .topicos
                .iter()
                .filter_map(|id| self.topicos.get(id.as_str()))
                .map(|&i| u64::from(mapa.topicos[i].aulas_previstas))
                .sum();
            if soma > AULAS_POR_BLOCO_MAX as u64 {
                self.c.erro(
                    RegraCurriculo::AulasPrevistas,
                    format!("blocos[{b}]"),
                    format!(
                        "o bloco `{}` prevê {soma} aulas; o máximo por bloco é {AULAS_POR_BLOCO_MAX}",
                        bloco.id
                    ),
                );
            }
        }
    }

    fn aulas_repetidas(&mut self) {
        let mapa = self.mapa;
        let mut dono: HashMap<&str, &str> = HashMap::new();
        for (i, t) in mapa.topicos.iter().enumerate() {
            for (j, a) in t.aulas.iter().enumerate() {
                if let Some(outro) = dono.insert(a.as_str(), t.id.as_str()) {
                    self.c.erro(
                        RegraCurriculo::AulaRepetida,
                        format!("topicos[{i}].aulas[{j}]"),
                        format!(
                            "a aula `{a}` já é do tópico `{outro}`: cada aula tem um tópico só"
                        ),
                    );
                }
            }
        }
    }
}
