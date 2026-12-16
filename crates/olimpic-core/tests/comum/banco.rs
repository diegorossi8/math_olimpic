//! Auxiliares dos lotes do banco (`banco/<id>.json`): ler a lista, ver a questão como uma [`Pergunta`] (para usar todos
//! os `confere_*` de [`super::aulas`] sem reescrevê-los) e conferir o que vale para qualquer lote (cobertura,
//! distribuição de tópicos, referências, glifos, reações, letras, dificuldade crescente). A macro
//! [`testes_gerais_do_lote`] junta essas conferências no `main.rs` de um lote: o lote declara só os **dados** (id,
//! estilo, tabela de tópicos, letras ou itens) e ganha os testes gerais. As **discursivas** (OBMEP 2ª
//! fase, OBM, OPM) entram item a item: [`item_como_pergunta`] vê o item como uma [`Pergunta`],
//! [`confere_item_numerico`] confere a resposta e os erros dele, [`confere_criterios`] a rubrica e
//! [`confere_solucao_por_item`] a solução comentada. O que é de **uma** questão (os dados, a conta e a regra de cada
//! erro) fica no teste do lote.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use olimpic_core::aula::{Alternativa, Numero, Pergunta, Resposta, UsoPergunta, aulas_da_pasta};
use olimpic_core::banco::{
    Estilo, Gabarito, Item, Lista, ListaValida, Questao, TipoCriterio, TipoQuestao, Valores,
    carregar, conferir_banco, listas_da_pasta,
};
use olimpic_core::catalogo::{PASTA_AULAS, PASTA_BANCO, mapa_curricular};
use olimpic_core::curriculo::MapaValido;
use olimpic_core::identidade::PROVAS_ALVO;
use olimpic_core::voz::MAX_CARACTERES_TRECHO;

use super::aulas::{
    ErroLigado, cita, confere_enunciado, confere_gabarito, erros_do_json, numeros_do_texto,
};
use super::{PREFIXO_OBSERVACAO, referencia_na_amostra};

/// A lista `banco/<id>.json`, já validada. Se for inválida, o teste para com a lista das violações.
pub fn lista_do_banco(id: &str) -> ListaValida {
    carregar(&texto_do_banco(id)).unwrap_or_else(|erros| {
        panic!(
            "a lista `{id}` é inválida: {}",
            erros
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        )
    })
}

/// O texto de `banco/<id>.json` (para conferir o arquivo como texto, como os glifos).
pub fn texto_do_banco(id: &str) -> String {
    let caminho = Path::new(PASTA_BANCO).join(format!("{id}.json"));
    std::fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()))
}

/// As questões da lista pelo id.
pub fn questoes_por_id(lista: &Lista) -> BTreeMap<&str, &Questao> {
    lista.questoes.iter().map(|q| (q.id.as_str(), q)).collect()
}

/// A questão objetiva como uma [`Pergunta`] de verificação: o gabarito é o da múltipla escolha e a explicação é a
/// solução inteira. É o que deixa usar **todos** os `confere_*` de `comum::aulas`. Pânico em questão discursiva.
pub fn como_pergunta(q: &Questao) -> Pergunta {
    let Gabarito::Objetiva(m) = &q.gabarito else {
        panic!("{}: questão discursiva não vira pergunta", q.id)
    };
    Pergunta {
        id: q.id.clone(),
        uso: UsoPergunta::Verificacao,
        enunciado: q.enunciado.clone(),
        resposta: Resposta::MultiplaEscolha(m.clone()),
        explicacao: q.solucao.join(" "),
        referencia: None,
        variacao: None,
        nivel: None,
    }
}

/// O id da questão `n` da lista `lista` (`obmep-f1-1-q07`).
pub fn id_da_questao(lista: &str, n: usize) -> String {
    format!("{lista}-q{n:02}")
}

/// A questão de id `id` da lista `lista`. Pânico se a lista não a tem.
pub fn questao_de(lista: &str, id: &str) -> Questao {
    lista_do_banco(lista)
        .lista()
        .questoes
        .iter()
        .find(|q| q.id == id)
        .unwrap_or_else(|| panic!("a lista não tem a questão {id}"))
        .clone()
}

/// A questão `n` da lista `lista` e a mesma como [`Pergunta`] (para os `confere_*` das aulas).
pub fn questao(lista: &str, n: usize) -> (Questao, Pergunta) {
    let q = questao_de(lista, &id_da_questao(lista, n));
    let p = como_pergunta(&q);
    (q, p)
}

/// Os erros do JSON são exatamente os da tabela do teste (id e valor, sem truncar). Os dois lados saem ordenados.
pub fn confere_erros_ligados(p: &Pergunta, mut tabela: Vec<ErroLigado>) {
    let chave = |e: &ErroLigado| (e.0.clone(), e.1.map(|n| n.to_string()));
    tabela.sort_by_key(chave);
    assert_eq!(
        erros_do_json(p),
        tabela,
        "{}: erros do JSON fora da regra de origem",
        p.id
    );
}

/// A mesma pergunta com o `sufixo` (a unidade, o "ª coluna") tirado do fim de cada alternativa, para que
/// `numero_do_texto` leia o número. Pânico se alguma alternativa não termina com o sufixo.
pub fn sem_sufixo(p: &Pergunta, sufixo: &str) -> Pergunta {
    let mut copia = p.clone();
    let Resposta::MultiplaEscolha(m) = &mut copia.resposta else {
        panic!("{}: não é múltipla escolha", p.id)
    };
    for a in &mut m.alternativas {
        let Alternativa { texto, .. } = a;
        *texto = texto
            .strip_suffix(sufixo)
            .unwrap_or_else(|| panic!("{}: `{texto}` não termina com `{sufixo}`", p.id))
            .to_string();
    }
    copia
}

/// Cada questão da lista está na tabela do teste (`ids`, sem repetir) e cada id da tabela é uma questão da lista.
pub fn confere_cobertura_do_banco(lista: &Lista, ids: &[&str]) {
    let da_tabela: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(da_tabela.len(), ids.len(), "id repetido na tabela do teste");
    let da_lista: BTreeSet<&str> = lista.questoes.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(
        da_lista, da_tabela,
        "questões da lista e da tabela do teste divergem"
    );
}

/// A lista tem exatamente as questões `ids`, **na ordem** do simulado (a questão `n` é a de índice `n - 1`).
pub fn confere_questoes_em_ordem(lista: &Lista, ids: &[&str]) {
    confere_cobertura_do_banco(lista, ids);
    let ordem: Vec<&str> = lista.questoes.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ordem, ids, "questões fora da ordem do simulado");
}

/// Os ids das questões do simulado oficial do `estilo` na lista `lista`, na ordem: `<lista>-q01`... nas objetivas e
/// `<lista>-q1`... nas discursivas (a regra sai do tipo do formato do estilo).
pub fn ids_do_simulado(lista: &str, estilo: Estilo) -> Vec<String> {
    let formato = estilo.formato();
    (1..=formato.questoes)
        .map(|n| match formato.tipo {
            TipoQuestao::Objetiva => id_da_questao(lista, n),
            TipoQuestao::Discursiva => format!("{lista}-q{n}"),
        })
        .collect()
}

/// O estilo do simulado oficial que a lista é (pânico se não é um simulado).
fn estilo_do_simulado(lista: &Lista) -> Estilo {
    lista
        .simulado
        .unwrap_or_else(|| panic!("a lista `{}` não é um simulado", lista.id))
}

/// A lista tem exatamente as questões do simulado oficial do seu estilo, **na ordem** (a questão `n` é a de índice
/// `n - 1`), com os ids de [`ids_do_simulado`].
pub fn confere_cobertura_em_ordem(lista: &Lista) {
    let ids = ids_do_simulado(&lista.id, estilo_do_simulado(lista));
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    confere_questoes_em_ordem(lista, &ids);
}

/// Todas as listas de `banco/` juntas, a de id `id` entre elas, conferem com o mapa curricular (tópicos existentes e
/// nenhum id repetido entre listas).
pub fn confere_banco_inteiro(id: &str) {
    let listas: Vec<ListaValida> = listas_da_pasta(Path::new(PASTA_BANCO))
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    assert!(
        listas.iter().any(|l| l.lista().id == id),
        "a pasta não tem a lista `{id}`"
    );
    assert_eq!(conferir_banco(&listas, &mapa_curricular()), vec![]);
}

/// A contagem de questões por tópico é a da tabela `(tópico, quantas)`; nenhum tópico fora da tabela.
pub fn confere_topicos(lista: &Lista, tabela: &[(&str, usize)]) {
    let mut contagem: BTreeMap<&str, usize> = BTreeMap::new();
    for q in &lista.questoes {
        *contagem.entry(q.topico.as_str()).or_default() += 1;
    }
    let esperado: BTreeMap<&str, usize> = tabela.iter().copied().collect();
    assert_eq!(esperado.len(), tabela.len(), "tópico repetido na tabela");
    assert_eq!(contagem, esperado, "questões por tópico fora da tabela");
}

/// A contagem por tópico é a da tabela e a questão `n` é do tópico da `n`-ésima vaga: a tabela está na ordem da prova e
/// cada linha `(tópico, quantas)` vale `quantas` questões seguidas (um tópico de duas questões seguidas é `("t", 2)`).
pub fn confere_topicos_em_ordem(lista: &Lista, tabela: &[(&str, usize)]) {
    confere_topicos(lista, tabela);
    let ordem: Vec<&str> = lista.questoes.iter().map(|q| q.topico.as_str()).collect();
    let da_tabela: Vec<&str> = tabela
        .iter()
        .flat_map(|&(topico, quantas)| std::iter::repeat_n(topico, quantas))
        .collect();
    assert_eq!(ordem, da_tabela, "tópicos fora da ordem da tabela");
}

/// Toda referência é da prova, do nível e da fase do estilo da questão, diz a questão, tem a observação com o prefixo
/// "Só a estrutura:" e é uma questão da amostra (ou evidência) do tópico.
pub fn confere_referencias(lista: &Lista, mapa: &MapaValido) {
    for q in &lista.questoes {
        let r = &q.referencia;
        let formato = q.estilo.formato();
        let nivel = PROVAS_ALVO
            .iter()
            .find(|p| p.nome == formato.prova)
            .map(|p| p.nivel);
        assert_eq!(r.prova, formato.prova, "{}: prova da referência", q.id);
        assert_eq!(
            Some(r.nivel.as_str()),
            nivel,
            "{}: nível da referência",
            q.id
        );
        assert_eq!(r.fase, formato.fase, "{}: fase da referência", q.id);
        assert!(
            r.questao.is_some(),
            "{}: a referência não diz a questão",
            q.id
        );
        assert!(
            r.observacao.starts_with(PREFIXO_OBSERVACAO),
            "{}: a observação não começa com \"{PREFIXO_OBSERVACAO}\"",
            q.id
        );
        assert!(
            referencia_na_amostra(mapa, &q.topico, r),
            "{}: a referência não é da amostra (nem evidência) do tópico `{}`",
            q.id,
            q.topico
        );
    }
}

/// As referências já usadas nas aulas do curso: `(prova, ano, fase, questão)`.
pub fn referencias_das_aulas() -> BTreeSet<(String, u16, Option<u8>, u16)> {
    aulas_da_pasta(Path::new(PASTA_AULAS))
        .unwrap_or_else(|e| panic!("{e}"))
        .iter()
        .flat_map(|(_, a)| a.aula().referencias.clone())
        .filter_map(|r| Some((r.prova, r.ano, r.fase, r.questao?)))
        .collect()
}

/// A chave de uma referência: `(prova, ano, fase, questão)`.
type ChaveDaReferencia = (String, u16, Option<u8>, u16);

fn chave_da_referencia(q: &Questao) -> ChaveDaReferencia {
    let r = &q.referencia;
    (r.prova.clone(), r.ano, r.fase, r.questao.unwrap_or(0))
}

/// As referências `(prova, ano, fase, questão)` citadas por mais de uma questão das `listas` (na mesma lista ou em
/// listas diferentes), cada uma com os ids das questões que a citam.
fn repeticoes<'a>(
    listas: impl IntoIterator<Item = &'a Lista>,
) -> Vec<(ChaveDaReferencia, Vec<&'a str>)> {
    let mut citadas: BTreeMap<ChaveDaReferencia, Vec<&str>> = BTreeMap::new();
    for q in listas.into_iter().flat_map(|l| &l.questoes) {
        citadas
            .entry(chave_da_referencia(q))
            .or_default()
            .push(&q.id);
    }
    citadas
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .collect()
}

fn mensagem_da_repeticao(chave: &ChaveDaReferencia, ids: &[&str]) -> String {
    format!("a referência {chave:?} é citada por {}", ids.join(" e "))
}

/// Uma mensagem por referência `(prova, ano, fase, questão)` citada por duas questões (na mesma lista ou em listas
/// diferentes), com os ids das questões que a citam. Vazio se todas as referências são distintas.
pub fn referencias_repetidas<'a>(listas: impl IntoIterator<Item = &'a Lista>) -> Vec<String> {
    repeticoes(listas)
        .iter()
        .map(|(chave, ids)| mensagem_da_repeticao(chave, ids))
        .collect()
}

/// Nenhuma referência da lista é referência de uma aula nem de outra questão do banco (a própria lista e as demais de
/// `banco/`): o banco treina com questões que o aluno ainda não viu, nem em aula nem em outro simulado.
pub fn confere_ineditas(lista: &Lista) {
    let das_aulas = referencias_das_aulas();
    assert!(!das_aulas.is_empty(), "nenhuma referência nas aulas");
    for q in &lista.questoes {
        let chave = chave_da_referencia(q);
        assert!(
            !das_aulas.contains(&chave),
            "{}: a referência {chave:?} já é de uma aula",
            q.id
        );
    }
    let outras: Vec<ListaValida> = listas_da_pasta(Path::new(PASTA_BANCO))
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|(_, l)| l)
        .filter(|l| l.lista().id != lista.id)
        .collect();
    let outras: Vec<&Lista> = outras.iter().map(ListaValida::lista).collect();
    confere_ineditas_no_banco(lista, &outras);
}

/// Nenhuma referência da `lista` é citada por outra questão dela nem por uma questão das `outras` listas. Repetição
/// que só envolve as outras listas não é da `lista` (quem a acusa é o teste do lote delas).
pub fn confere_ineditas_no_banco(lista: &Lista, outras: &[&Lista]) {
    let minhas: BTreeSet<&str> = lista.questoes.iter().map(|q| q.id.as_str()).collect();
    let todas = std::iter::once(lista).chain(outras.iter().copied());
    let suas: Vec<String> = repeticoes(todas)
        .iter()
        .filter(|(_, ids)| ids.iter().any(|id| minhas.contains(id)))
        .map(|(chave, ids)| mensagem_da_repeticao(chave, ids))
        .collect();
    assert_eq!(suas, Vec::<String>::new(), "referência que o banco já usa");
}

/// Todo caractere não ASCII do texto aparece em alguma aula (`aulas/*.json`): o conjunto de glifos vem das aulas, que o
/// teste de fontes do app já cobre. Vale até o banco ter o teste de glifos próprio.
pub fn confere_glifos(texto_do_json: &str) {
    let mut das_aulas = BTreeSet::new();
    let pasta =
        std::fs::read_dir(PASTA_AULAS).unwrap_or_else(|e| panic!("não li {PASTA_AULAS}: {e}"));
    for entrada in pasta {
        let caminho = entrada.expect("entrada da pasta").path();
        if caminho.extension().is_some_and(|e| e == "json") {
            let texto = std::fs::read_to_string(&caminho)
                .unwrap_or_else(|e| panic!("não li {}: {e}", caminho.display()));
            das_aulas.extend(texto.chars().filter(|c| !c.is_ascii()));
        }
    }
    assert!(
        !das_aulas.is_empty(),
        "as aulas não têm nenhum glifo não ASCII"
    );
    let ausentes: BTreeSet<char> = texto_do_json
        .chars()
        .filter(|c| !c.is_ascii() && !das_aulas.contains(c))
        .collect();
    assert!(
        ausentes.is_empty(),
        "glifos que nenhuma aula usa: {ausentes:?}"
    );
}

/// Toda `reacao` de erro previsto cabe numa fala (até `MAX_CARACTERES_TRECHO` caracteres).
pub fn confere_reacoes(lista: &Lista) {
    for q in &lista.questoes {
        for e in &q.erros_previstos {
            let n = e.reacao.chars().count();
            assert!(
                n <= MAX_CARACTERES_TRECHO,
                "{}/{}: a reação tem {n} caracteres (máximo {MAX_CARACTERES_TRECHO})",
                q.id,
                e.id
            );
        }
    }
}

/// O índice (de 0, A) da letra correta da questão objetiva.
pub fn letra_da_correta(q: &Questao) -> usize {
    match &q.gabarito {
        Gabarito::Objetiva(m) => m.correta.indice(),
        Gabarito::Discursiva(_) => panic!("{}: discursiva não tem letra", q.id),
    }
}

/// Cada letra (A a E) é a correta em `esperado[letra]` questões objetivas da lista e nenhuma letra repete 3 vezes
/// seguidas (o aluno não adivinha pelo padrão).
pub fn confere_letras(lista: &Lista, esperado: [usize; 5]) {
    let letras: Vec<usize> = lista.questoes.iter().map(letra_da_correta).collect();
    let mut contagem = [0_usize; 5];
    for &l in &letras {
        contagem[l] += 1;
    }
    assert_eq!(contagem, esperado, "letras corretas (A a E)");
    assert!(
        letras.windows(3).all(|j| !(j[0] == j[1] && j[1] == j[2])),
        "mesma letra três vezes seguidas: {letras:?}"
    );
}

/// A dificuldade cresce ao longo do simulado: o número da questão de referência na prova oficial não decresce (a OBMEP
/// ordena a prova por dificuldade).
pub fn confere_dificuldade_crescente(lista: &Lista) {
    let numeros: Vec<u16> = lista
        .questoes
        .iter()
        .map(|q| q.referencia.questao.expect("a referência diz a questão"))
        .collect();
    assert!(
        numeros.windows(2).all(|j| j[0] <= j[1]),
        "números fora de ordem: {numeros:?}"
    );
}

/// A ordem de dificuldade do simulado. Se o formato do estilo tem faixas de valor (`Valores::PorFaixa`, o Canguru), a
/// referência da posição *i* é uma questão da faixa de *i* na prova real (faixas lidas do formato: 1 a 8, 9 a 16...);
/// senão, [`confere_dificuldade_crescente`].
pub fn confere_ordem_de_dificuldade(lista: &Lista) {
    let Valores::PorFaixa(faixas) = estilo_do_simulado(lista).formato().valores else {
        return confere_dificuldade_crescente(lista);
    };
    let mut posicao = 0;
    for &(_, quantas) in faixas {
        let faixa = posicao + 1..=posicao + quantas;
        for q in &lista.questoes[posicao..posicao + quantas] {
            let numero = usize::from(q.referencia.questao.expect("a referência diz a questão"));
            assert!(
                faixa.contains(&numero),
                "{}: a referência é a questão {numero}, fora da faixa {faixa:?}",
                q.id
            );
        }
        posicao += quantas;
    }
}

/// Os dados de referência que são de **um** lote, quando ele os declara (lista vazia = nada a conferir):
/// `referencias` é `(ano, questão)` de cada questão, na ordem do simulado; `anos` são os anos de prova permitidos.
pub fn confere_dados_das_referencias(lista: &Lista, referencias: &[(u16, u16)], anos: &[u16]) {
    if !referencias.is_empty() {
        let usadas: Vec<(u16, u16)> = lista
            .questoes
            .iter()
            .map(|q| (q.referencia.ano, q.referencia.questao.expect("questão")))
            .collect();
        assert_eq!(usadas, referencias, "referências fora da tabela do lote");
    }
    if !anos.is_empty() {
        for q in &lista.questoes {
            assert!(
                anos.contains(&q.referencia.ano),
                "{}: ano {} fora de {anos:?}",
                q.id,
                q.referencia.ano
            );
        }
    }
}

/// O primeiro dado opcional da macro [`testes_gerais_do_lote`], ou a lista vazia (lote que não declara o dado).
pub fn ou_vazio<'a, T>(opcional: &[&'a [T]]) -> &'a [T] {
    opcional.first().copied().unwrap_or(&[])
}

/// A referência da amostra do mapa ([`confere_referencias`]), inédita ([`confere_ineditas`]) e com os dados do lote
/// ([`confere_dados_das_referencias`]).
pub fn confere_referencias_do_lote(lista: &Lista, referencias: &[(u16, u16)], anos: &[u16]) {
    confere_referencias(lista, &mapa_curricular());
    confere_ineditas(lista);
    confere_dados_das_referencias(lista, referencias, anos);
}

// ---------------------------------------------------------------------------------------------------------------
// Questões discursivas
// ---------------------------------------------------------------------------------------------------------------

/// Os itens da questão discursiva. Pânico em questão objetiva (o inverso de [`como_pergunta`]).
pub fn itens(q: &Questao) -> &[Item] {
    match &q.gabarito {
        Gabarito::Discursiva(d) => &d.itens,
        Gabarito::Objetiva(_) => panic!("{}: questão objetiva não tem itens", q.id),
    }
}

/// O item `id` da questão discursiva. Pânico se não existe.
fn item_da_questao<'a>(q: &'a Questao, item: &str) -> &'a Item {
    itens(q)
        .iter()
        .find(|i| i.id == item)
        .unwrap_or_else(|| panic!("{}: não tem o item `{item}`", q.id))
}

/// Os passos da `solucao` que são do item (começam com `"(x) "`), na ordem.
pub fn passos_do_item<'a>(q: &'a Questao, item: &str) -> Vec<&'a str> {
    let rotulo = format!("({item}) ");
    q.solucao
        .iter()
        .map(String::as_str)
        .filter(|p| p.starts_with(&rotulo))
        .collect()
}

/// Em toda discursiva da lista, todo passo da solução começa com `"(x) "` de um item da questão, os rótulos aparecem na
/// ordem dos itens e todo item tem ao menos um passo.
pub fn confere_solucao_por_item(lista: &Lista) {
    for q in lista
        .questoes
        .iter()
        .filter(|q| matches!(q.gabarito, Gabarito::Discursiva(_)))
    {
        let rotulos: Vec<String> = itens(q).iter().map(|i| format!("({}) ", i.id)).collect();
        let mut ultimo = 0;
        for passo in &q.solucao {
            let posicao = rotulos
                .iter()
                .position(|r| passo.starts_with(r.as_str()))
                .unwrap_or_else(|| {
                    panic!(
                        "{}: o passo `{passo}` não começa com o rótulo de um item",
                        q.id
                    )
                });
            assert!(
                posicao >= ultimo,
                "{}: o passo `{passo}` está fora da ordem dos itens",
                q.id
            );
            ultimo = posicao;
        }
        for i in itens(q) {
            assert!(
                !passos_do_item(q, &i.id).is_empty(),
                "{}: o item `{}` não tem passo na solução",
                q.id,
                i.id
            );
        }
    }
}

/// O item como uma [`Pergunta`] de verificação: `id` = `"<questão>/<item>"`, enunciado = o da questão, uma linha e o do
/// item, resposta = a do item e explicação = os passos dele. É o que deixa usar `confere_gabarito`, `erros_do_json`,
/// `cita` e `confere_enunciado` das aulas sem reescrevê-los. Pânico se o item não tem `resposta`.
pub fn item_como_pergunta(q: &Questao, item: &str) -> Pergunta {
    let i = item_da_questao(q, item);
    Pergunta {
        id: format!("{}/{}", q.id, i.id),
        uso: UsoPergunta::Verificacao,
        enunciado: format!("{}\n{}", q.enunciado, i.enunciado),
        resposta: i
            .resposta
            .clone()
            .unwrap_or_else(|| panic!("{}/{item}: o item não tem `resposta`", q.id)),
        explicacao: passos_do_item(q, item).join(" "),
        referencia: None,
        variacao: None,
        nivel: None,
    }
}

/// A questão discursiva `n` da lista `lista` (as discursivas têm ids `<lista>-q1`, sem zero à esquerda).
pub fn questao_discursiva(lista: &str, n: usize) -> Questao {
    questao_de(lista, &format!("{lista}-q{n}"))
}

/// A resposta numérica de um item é `esperado` (aceita, sem tolerância, a explicação cita), os erros ligados a ele são
/// exatamente os da tabela (id e valor), nenhum deles é a própria resposta, a `descricao` de cada erro com valor o cita
/// e o enunciado (da questão e do item) cita cada um dos `dados`.
pub fn confere_item_numerico(
    q: &Questao,
    item: &str,
    esperado: Numero,
    erros: Vec<ErroLigado>,
    dados: &[&str],
) {
    let p = item_como_pergunta(q, item);
    confere_gabarito(&p, Some(esperado));
    for (id, valor) in &erros {
        let Some(valor) = valor else { continue };
        assert_ne!(
            *valor, esperado,
            "{}: o erro `{id}` é a resposta certa",
            p.id
        );
        let previsto = q
            .erros_previstos
            .iter()
            .find(|e| &e.id == id)
            .unwrap_or_else(|| panic!("{}: o erro `{id}` não está nos previstos", p.id));
        assert!(
            cita(&previsto.descricao, valor),
            "{}: a descrição de `{id}` não cita o valor {valor}: {}",
            p.id,
            previsto.descricao
        );
    }
    confere_erros_ligados(&p, erros);
    confere_enunciado(&p, dados);
}

/// A resposta inteira do item não é nenhum dos números escritos no enunciado (da questão e do item): quem copia um dado
/// não acerta por acaso. Não vale para a resposta que é elemento de uma lista dada ou número de uma pergunta.
pub fn confere_resposta_fora_dos_dados(q: &Questao, item: &str, esperado: i64) {
    let p = item_como_pergunta(q, item);
    assert!(
        !numeros_do_texto(&p.enunciado).contains(&esperado),
        "{}: a resposta {esperado} aparece no enunciado",
        p.id
    );
}

/// A resposta numérica do item tem a `unidade` dada (os itens de resposta com unidade a mostram junto do campo).
pub fn confere_unidade(q: &Questao, item: &str, unidade: &str) {
    let Resposta::Numerica(n) = &item_da_questao(q, item)
        .resposta
        .as_ref()
        .unwrap_or_else(|| panic!("{}/{item}: o item não tem `resposta`", q.id))
    else {
        panic!("{}/{item}: a resposta não é numérica", q.id)
    };
    assert_eq!(n.unidade.as_deref(), Some(unidade), "{}/{item}", q.id);
}

/// Nenhuma `reacao` de erro previsto tem algarismo: ela vale para toda pergunta ligada ao erro, sem dado da questão.
pub fn confere_reacoes_sem_numero(lista: &Lista) {
    for q in &lista.questoes {
        for e in &q.erros_previstos {
            assert!(
                !e.reacao.chars().any(|c| c.is_ascii_digit()),
                "{}/{}: a reação cita número: {}",
                q.id,
                e.id,
                e.reacao
            );
        }
    }
}

/// Um critério esperado de um item: (id, tipo, pontos, erro revelado quando não é cumprido).
pub type CriterioEsperado = (&'static str, TipoCriterio, u32, Option<&'static str>);

/// Os critérios do item são exatamente `esperados` (id, tipo, pontos e erro), na ordem.
pub fn confere_criterios(q: &Questao, item: &str, esperados: &[CriterioEsperado]) {
    let do_json: Vec<(String, TipoCriterio, u32, Option<String>)> = item_da_questao(q, item)
        .criterios
        .iter()
        .map(|c| (c.id.clone(), c.tipo, c.pontos, c.erro.clone()))
        .collect();
    let da_tabela: Vec<(String, TipoCriterio, u32, Option<String>)> = esperados
        .iter()
        .map(|&(id, tipo, pontos, erro)| (id.to_string(), tipo, pontos, erro.map(str::to_string)))
        .collect();
    assert_eq!(
        do_json, da_tabela,
        "{}/{item}: critérios fora da tabela",
        q.id
    );
}

/// O único valor que `valores` assume: pânico se está vazio ou se assume dois valores diferentes. Serve às provas por
/// força bruta de "em todo caso a resposta é a mesma".
pub fn mesmo_valor<T: Ord + std::fmt::Debug>(valores: impl IntoIterator<Item = T>) -> T {
    let distintos: BTreeSet<T> = valores.into_iter().collect();
    assert!(
        distintos.len() == 1,
        "esperava um só valor em todos os casos: {distintos:?}"
    );
    distintos.into_iter().next().expect("um valor")
}

/// O tipo de critério da resposta final e o da justificativa, para as tabelas de critérios.
pub const R: TipoCriterio = TipoCriterio::Resposta;
pub const J: TipoCriterio = TipoCriterio::Justificativa;

/// Os itens da questão são exatamente os da tabela `(id do item, critérios)`, na ordem, e cada item tem exatamente os
/// critérios dela. Serve a questões com qualquer número de itens.
pub fn confere_criterios_dos_itens(q: &Questao, esperados: &[(&str, &[CriterioEsperado])]) {
    let ids: Vec<&str> = itens(q).iter().map(|i| i.id.as_str()).collect();
    let da_tabela: Vec<&str> = esperados.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, da_tabela, "{}: itens fora da tabela", q.id);
    for (item, criterios) in esperados {
        confere_criterios(q, item, criterios);
    }
}

/// Os critérios dos três itens (`a`, `b`, `c`) da questão discursiva `n` da lista `lista` são exatamente os das tabelas.
pub fn confere_criterios_da_questao(
    lista: &str,
    n: usize,
    a: &[CriterioEsperado],
    b: &[CriterioEsperado],
    c: &[CriterioEsperado],
) {
    confere_criterios_dos_itens(
        &questao_discursiva(lista, n),
        &[("a", a), ("b", b), ("c", c)],
    );
}

/// Cada trecho de `contas` (montado com `format!` a partir dos dados do teste) está nos passos da solução do item.
pub fn confere_solucao_do_item(lista: &str, n: usize, item: &str, contas: &[String]) {
    let q = questao_discursiva(lista, n);
    let texto = passos_do_item(&q, item).join(" ");
    for conta in contas {
        assert!(
            texto.contains(conta.as_str()),
            "{} ({item}): a solução não traz `{conta}`: {texto}",
            q.id
        );
    }
}

/// A lista é o simulado oficial do `estilo`: o estilo, o número de questões, o tipo e os valores vêm de
/// `estilo.formato()` (nada digitado no teste) e toda questão é do estilo.
pub fn confere_formato_do_simulado(lista: &Lista, estilo: Estilo) {
    assert_eq!(lista.simulado, Some(estilo));
    let formato = estilo.formato();
    assert_eq!(lista.questoes.len(), formato.questoes);
    for q in &lista.questoes {
        assert_eq!(q.estilo, estilo, "{}", q.id);
        assert_eq!(q.tipo(), formato.tipo, "{}", q.id);
    }
    let valores: Vec<u32> = lista.questoes.iter().map(|q| q.valor).collect();
    assert_eq!(formato.valores.conferir_simulado(&valores), Ok(()));
}

/// A lista é o simulado oficial objetivo do `estilo` ([`confere_formato_do_simulado`], com questões objetivas).
pub fn confere_simulado_objetivo(lista: &Lista, estilo: Estilo) {
    assert_eq!(estilo.formato().tipo, TipoQuestao::Objetiva, "{estilo:?}");
    confere_formato_do_simulado(lista, estilo);
}

/// Quantos itens cada questão do simulado discursivo tem: o mesmo número em todas (`3`) ou um por questão
/// (`[1, 1, 2, 2, 2, 2, 3]`).
pub trait ItensPorQuestao {
    fn por_questao(&self, questoes: usize) -> Vec<usize>;
}

impl ItensPorQuestao for usize {
    fn por_questao(&self, questoes: usize) -> Vec<usize> {
        vec![*self; questoes]
    }
}

impl<const N: usize> ItensPorQuestao for [usize; N] {
    fn por_questao(&self, _: usize) -> Vec<usize> {
        self.to_vec()
    }
}

/// A lista é o simulado oficial discursivo do `estilo` ([`confere_formato_do_simulado`], com questões discursivas) e
/// cada questão tem o número de itens de `quantos_itens`, com ids `a`, `b`, `c`... na ordem.
pub fn confere_simulado_discursivo(
    lista: &Lista,
    estilo: Estilo,
    quantos_itens: impl ItensPorQuestao,
) {
    assert_eq!(estilo.formato().tipo, TipoQuestao::Discursiva, "{estilo:?}");
    confere_formato_do_simulado(lista, estilo);
    let por_questao = quantos_itens.por_questao(lista.questoes.len());
    assert_eq!(por_questao.len(), lista.questoes.len(), "itens por questão");
    for (q, &n) in lista.questoes.iter().zip(&por_questao) {
        let esperados: Vec<String> = ('a'..='z').take(n).map(String::from).collect();
        assert_eq!(esperados.len(), n, "itens demais");
        let ids: Vec<String> = itens(q).iter().map(|i| i.id.clone()).collect();
        assert_eq!(ids, esperados, "{}: ids dos itens", q.id);
    }
}

/// Em toda questão da lista o item *i* soma `pontos_dos_itens[i]` pontos (todos os critérios) e o critério `resposta`
/// do item *i*, se houver, vale `pontos_da_resposta[i]`. Devolve os itens **sem** `resposta` (`"<questão>/<item>"`): a
/// contagem de itens com e sem resposta é dado de cada lote.
pub fn confere_rubrica(
    lista: &Lista,
    pontos_dos_itens: &[u32],
    pontos_da_resposta: &[u32],
) -> Vec<String> {
    assert_eq!(pontos_dos_itens.len(), pontos_da_resposta.len());
    let mut sem_resposta = Vec::new();
    for q in &lista.questoes {
        let pontos: Vec<u32> = itens(q)
            .iter()
            .map(|i| i.criterios.iter().map(|c| c.pontos).sum())
            .collect();
        assert_eq!(pontos, pontos_dos_itens, "{}: pontos por item", q.id);
        for (i, da_resposta) in itens(q).iter().zip(pontos_da_resposta) {
            if i.resposta.is_none() {
                sem_resposta.push(format!("{}/{}", q.id, i.id));
            }
            for c in i.criterios.iter().filter(|c| c.tipo == R) {
                assert_eq!(c.pontos, *da_resposta, "{}/{}: {}", q.id, i.id, c.id);
            }
        }
    }
    sem_resposta
}

// ---------------------------------------------------------------------------------------------------------------
// As conferências gerais de um lote
// ---------------------------------------------------------------------------------------------------------------

/// Gera no `main.rs` de um lote os `#[test]` que valem para **todo** lote do banco, cada um uma linha que chama uma
/// função de [`comum::banco`](self); o lote declara só os dados. `$id` é o id da lista (`banco/<id>.json`), `$estilo` o
/// [`Estilo`] do simulado e `$topicos` a tabela `[(tópico, quantas); N]`.
///
/// ```ignore
/// testes_gerais_do_lote!(objetivo: ID, Estilo::ObmepF1, TOPICOS, letras = [4; 5]);
/// testes_gerais_do_lote!(discursivo: ID, Estilo::Obm, TOPICOS, itens = 3, referencias = REFERENCIAS);
/// ```
///
/// - `objetivo`: `letras` é a contagem esperada de respostas corretas por letra (A a E). A contagem por tópico não
///   depende da ordem (a distribuição vem do peso do tópico na prova).
/// - `discursivo`: `itens` é o número de itens de cada questão (`3`) ou um por questão (`[1, 1, 2, 2, 2, 2, 3]`). A
///   tabela de tópicos vale na ordem da prova, e as reações não citam número.
/// - Opcionais, nos dois: `referencias = [(ano, questão); N]` (a referência de cada questão, na ordem do simulado) e
///   `anos = [ano, ...]` (os anos de prova permitidos), que são dados do lote.
///
/// Os testes têm nome fixo: `lista_e_simulado_oficial`, `cobre_as_questoes_em_ordem`, `topicos_seguem_a_tabela`,
/// `referencias_da_amostra_e_ineditas`, `ordem_de_dificuldade`, `glifos_das_aulas`, `reacoes_curtas`,
/// `banco_confere_com_o_mapa` e `letras_do_gabarito` (objetivo) ou `solucao_por_item` (discursivo).
#[macro_export]
macro_rules! testes_gerais_do_lote {
    (@comuns $id:expr, [$($referencias:expr)?], [$($anos:expr)?]) => {
        #[test]
        fn cobre_as_questoes_em_ordem() {
            $crate::comum::banco::confere_cobertura_em_ordem(
                $crate::comum::banco::lista_do_banco($id).lista(),
            );
        }

        #[test]
        fn referencias_da_amostra_e_ineditas() {
            $crate::comum::banco::confere_referencias_do_lote(
                $crate::comum::banco::lista_do_banco($id).lista(),
                $crate::comum::banco::ou_vazio(&[$(&$referencias[..])?]),
                $crate::comum::banco::ou_vazio(&[$(&$anos[..])?]),
            );
        }

        #[test]
        fn ordem_de_dificuldade() {
            $crate::comum::banco::confere_ordem_de_dificuldade(
                $crate::comum::banco::lista_do_banco($id).lista(),
            );
        }

        #[test]
        fn glifos_das_aulas() {
            $crate::comum::banco::confere_glifos(&$crate::comum::banco::texto_do_banco($id));
        }

        #[test]
        fn banco_confere_com_o_mapa() {
            $crate::comum::banco::confere_banco_inteiro($id);
        }
    };
    (objetivo: $id:expr, $estilo:expr, $topicos:expr, letras = $letras:expr
        $(, referencias = $referencias:expr)? $(, anos = $anos:expr)? $(,)?) => {
        $crate::testes_gerais_do_lote!(@comuns $id, [$($referencias)?], [$($anos)?]);

        #[test]
        fn lista_e_simulado_oficial() {
            let v = $crate::comum::banco::lista_do_banco($id);
            assert_eq!(v.lista().id, $id);
            $crate::comum::banco::confere_simulado_objetivo(v.lista(), $estilo);
        }

        #[test]
        fn topicos_seguem_a_tabela() {
            $crate::comum::banco::confere_topicos(
                $crate::comum::banco::lista_do_banco($id).lista(),
                &$topicos,
            );
        }

        #[test]
        fn reacoes_curtas() {
            $crate::comum::banco::confere_reacoes($crate::comum::banco::lista_do_banco($id).lista());
        }

        #[test]
        fn letras_do_gabarito() {
            $crate::comum::banco::confere_letras(
                $crate::comum::banco::lista_do_banco($id).lista(),
                $letras,
            );
        }
    };
    (discursivo: $id:expr, $estilo:expr, $topicos:expr, itens = $itens:expr
        $(, referencias = $referencias:expr)? $(, anos = $anos:expr)? $(,)?) => {
        $crate::testes_gerais_do_lote!(@comuns $id, [$($referencias)?], [$($anos)?]);

        #[test]
        fn lista_e_simulado_oficial() {
            let v = $crate::comum::banco::lista_do_banco($id);
            assert_eq!(v.lista().id, $id);
            $crate::comum::banco::confere_simulado_discursivo(v.lista(), $estilo, $itens);
        }

        #[test]
        fn topicos_seguem_a_tabela() {
            $crate::comum::banco::confere_topicos_em_ordem(
                $crate::comum::banco::lista_do_banco($id).lista(),
                &$topicos,
            );
        }

        #[test]
        fn reacoes_curtas() {
            let v = $crate::comum::banco::lista_do_banco($id);
            $crate::comum::banco::confere_reacoes(v.lista());
            $crate::comum::banco::confere_reacoes_sem_numero(v.lista());
        }

        #[test]
        fn solucao_por_item() {
            $crate::comum::banco::confere_solucao_por_item(
                $crate::comum::banco::lista_do_banco($id).lista(),
            );
        }
    };
}
