# Plano: mapa-curricular

**Item do roadmap:** 10 — Mapa curricular olímpico do 6º ano: levantamento dos tópicos cobrados na OBMEP N1, no
Canguru E, na OBM N1 e na OPM (aritmética e divisibilidade, frações e porcentagem, contagem e combinatória, lógica,
padrões e sequências, geometria plana e áreas, problemas-tipo da seção 3.3, paridade, casa dos pombos etc.), com o peso
de cada um nas provas recentes e a ordem de ensino (pré-requisitos). Saída em `docs/mapa-curricular.md` e num JSON
consumido pelo core.
**Tipo de entrega:** dados (rubrica `dados`; a parte de código, com tipos, validador, cálculo dos pesos, geração do
doc e testes, também passa pelos critérios obrigatórios e pela rubrica `codigo`)   **Data:** 2026-12-06

## Objetivo
O preparatório passa a ter o "conteúdo todo" definido com evidência: `curriculo/mapa-curricular.json` lista os tópicos,
os pré-requisitos, os blocos do item 11 e **a classificação de cada questão** de 25 provas reais (5 edições recentes de
cada prova-alvo). O core valida o mapa (grafo acíclico, todo tópico com fonte, toda prova classificada por inteiro,
blocos em ordem de ensino, toda aula de `aulas/` mapeada) e **calcula** os pesos. O `docs/mapa-curricular.md`
explica o método, e as tabelas dele são geradas pelo core e conferidas por teste, sem números copiados à mão.

## Fora do escopo
- Tela no app (trilha, painel de prontidão): item 13. Aqui o core só expõe `catalogo::mapa_curricular()`.
- Escrever aulas (item 11), problemas ou simulados (item 12).
- Copiar enunciado oficial. O JSON e o doc guardam só prova, ano, fase, número da questão e tópico. Quando um texto
  descreve uma questão (`observacao` de evidência), ele diz a **estrutura**, como na aula piloto.
- Versionar PDFs de prova. `provas/` já está no `.gitignore` (commit 3c8ac27) e nenhum `.pdf` entra no git.
- Mudar o rótulo `"Categoria do 6º ano"` da OPM em `identidade::PROVAS_ALVO`. O nome real do nível ("Nível α, 6º e
  7º anos") vai na `observacao` das fontes da OPM.
- Estimativas sem amostra. Como as quatro provas têm provas reais acessíveis, todo peso é medido e o formato não
  aceita peso estimado.
- Classificar por "ideia" (invariante, caso extremo etc., metodologia 6.2). Fica para o item 12, se for útil.

## Fontes (conferidas pelo planejador em 2026-12-06)

| Prova | Edições da amostra | Onde | Questões por prova | Total |
|---|---|---|---|---|
| OBMEP N1, 1ª fase | 2019, 2022, 2023, 2024, 2025. São as 5 mais recentes com a prova N1 da 1ª fase publicada: 2020 foi cancelada e `provas-2021.htm` só tem a 2ª fase | `https://www.obmep.org.br/provas-AAAA.htm` (links do Google Drive). Em 2024 e 2025 há **5 cadernos** do N1 com questões diferentes entre si. Usar o **1º link "PROVA" do Nível 1** e anotar o id do Drive em `onde` (2025: `10amPdrx4OVcfmGoQwQ0RHxvj5J_RN9ui`) | 20 (conferir) | 100 |
| OBMEP N1, 2ª fase | 2021, 2022, 2023, 2024, 2025 | mesma página, bloco "2ª FASE → PROVAS → NÍVEL 1" (2025: Drive `1zgEC42MpOvoNDaY2bK-_GSOPZ2lT18Mu`, 6 questões conferidas) | 6 | 30 |
| OBM N1 | 2022, 2023, 2024, 2025, 2026 (fase única, sem `fase`) | `https://www.obm.org.br/como-se-preparar/provas-e-gabaritos/`: `content/uploads/2022/11/obm2022_nivel1.pdf`, `2023/10/Nivel_1_OBM_2023.pdf`, `2024/10/OBM2024_N1_Dia_1.pdf`, `2025/10/prova_obm_2025_nivel_1.pdf`, `2026/10/prova-2026-nivel_1.pdf` | 5 (conferido em 2022, 2023, 2025 e 2026; em 2024 o executor confere) | 25 |
| OPM (6º e 7º anos) | 2020, 2021, 2022, 2023, 2024 (fase única) | `http://opm.mat.br/provas` → `http://opm.mat.br/static/archive/opm_AAAA_1.pdf`. O `https` falha por certificado; usar `http`. O PDF tem os três níveis: classificar **só** o bloco "Nível α (6º e 7º anos do Ensino Fundamental)" | 7 ("Nesta prova há 7 problemas") | 35 |
| Canguru E | 2022, 2023, 2024, 2025, 2026 | **Arquivos do usuário** em `/mnt/c/Olimpic/provas/`, fora do git e **ausentes do worktree**: ler pelo caminho absoluto. `Prova+Nível+E+2022.pdf`, `Prova+Nível+E+2023.pdf`, `ProvaE_PT.pdf` (é a de **2024**: cabeçalho "Kangourou Sans Frontières 2024 – Nível E"), `02_Nivel_E_CANGURU2025_PROVA_PORT.pdf`, `F_02_Nivel_E_CANGURU2026_PROVA_PORT.pdf`. Original atrás de formulário em `cangurudematematicabrasil.com.br/pt-br/o-concurso/provas-anteriores` | 24 (conferido nas 5: 1–8 de 3 pontos, 9–16 de 4, 17–24 de 5) | 120 |

Total esperado: **25 fontes e 310 questões classificadas**. Se a contagem real de uma prova diferir do esperado, o
JSON registra o número real e o doc explica por quê.

Como ler os PDFs:
- Os públicos são baixados para `<worktree>/provas/`, que o `.gitignore` já ignora. Para o Drive, usar
  `curl -sSL 'https://drive.google.com/uc?export=download&id=<ID>' -o provas/<nome>.pdf`. Os do Canguru ficam onde
  estão.
- Texto: `pdftotext -layout <pdf> <scratchpad>/<nome>.txt`, com saída no scratchpad e nunca no repositório.
- **Canguru 2025:** o texto é desenhado em curvas e o `pdftotext` só devolve números soltos. Ler as 6 páginas com a
  ferramenta Read (`pages: "1-6"`); a 1ª tem as questões 1 a 5 e a 6ª, as questões 21 a 24.
- Muitas questões do Canguru dependem da figura ("qual peça completa", vistas, caminhos). Quando o texto não basta,
  ler a página com Read.
- `Prova+Nível+E+2021.pdf` também está na pasta. O metadado diz "nível p", mas o cabeçalho diz "Prova Nível E". Ele
  **não entra na amostra**, que fica com 5 edições como as outras provas. Pode servir de `evidencias` de um tópico.

## Formato do JSON (`curriculo/mapa-curricular.json`)

```json
{
  "versao_formato": 1,
  "areas": [{ "id": "problemas-tipo", "nome": "Problemas-tipo (metodologia 3.3)" }],
  "topicos": [{
    "id": "galinhas-e-coelhos",
    "nome": "Galinhas e coelhos (dois tipos, dois totais)",
    "area": "problemas-tipo",
    "descricao": "Suposição: supor todos de um tipo e dividir a diferença pelo efeito de cada troca",
    "pre_requisitos": ["operacoes-e-calculo-esperto"],
    "aulas_previstas": 1,
    "aulas": ["galinhas-e-coelhos"],
    "evidencias": [{ "id": "ev-obm-2014-n1-q7", "prova": "OBM", "nivel": "Nível 1", "ano": 2014, "fase": 1,
                     "questao": 7, "observacao": "Só a estrutura: duas moedas, quantidade e valor totais" }]
  }],
  "blocos": [{ "id": "aulas-problemas-tipo-1", "nome": "Problemas-tipo I", "topicos": ["soma-e-diferenca", "galinhas-e-coelhos"] }],
  "fontes": [{ "id": "obmep-2025-f1", "prova": "OBMEP", "nivel": "Nível 1", "ano": 2025, "fase": 1, "questoes": 20,
               "acesso": "publico", "onde": "https://drive.google.com/file/d/10amPdrx4OVcfmGoQwQ0RHxvj5J_RN9ui/view",
               "observacao": "1º caderno do Nível 1 em provas-2025.htm" }],
  "classificacao": [{ "fonte": "obmep-2025-f1", "questao": 1, "topico": "contagem-por-listagem" }]
}
```

- `evidencias` é opcional (padrão `[]`) e usa **o mesmo tipo** `aula::Referencia`, então uma aula do item 11 pode
  copiar a referência. Só é preciso quando o tópico não tem questão classificada na amostra.
- `acesso`: `publico` (com `onde` em `http://` ou `https://`) ou `arquivo_do_usuario` (com `onde` apontando o
  arquivo em `provas/` e a página oficial de origem).
- `classificacao` leva uma entrada por questão, com **um tópico principal**. A questão discursiva com itens (a), (b),
  (c) conta uma vez. Recomenda-se uma entrada por linha no arquivo.
- **Ordem de ensino = blocos em ordem, e os tópicos de cada bloco em ordem.** Não existe outra lista de ordem, para
  haver uma fonte só.

## Taxonomia inicial (ponto de partida do executor)

36 tópicos em 8 áreas e 12 blocos, com 46 aulas previstas e no máximo 4 por bloco. O executor **pode** dividir,
juntar ou criar tópicos quando a classificação mostrar 3 ou mais questões sem lugar claro. Também pode mudar
`aulas_previstas` e a ordem dos blocos de acordo com os pesos. Toda mudança fica em "Decisões de classificação" no doc.
O id `galinhas-e-coelhos` não muda. Tópico sem nenhuma questão na amostra **e** sem `evidencias` reais é **retirado**
e listado no doc como "descartado por falta de evidência", em vez de ganhar uma fonte inventada.

| Bloco (ordem) | Tópico (id: pré-requisitos; aulas previstas) |
|---|---|
| 1 `aulas-numeros` | `operacoes-e-calculo-esperto`: —; 2 · `sistema-decimal-e-algarismos`: operacoes; 2 |
| 2 `aulas-problemas-tipo-1` | `soma-e-diferenca`: operacoes; 1 · `galinhas-e-coelhos`: operacoes; 1 (já feita) · `sobra-e-falta`: soma-e-diferenca; 1 · `plantio-de-arvores` (intervalos e extremos): operacoes; 1 |
| 3 `aulas-padroes-e-equacoes` | `padroes-e-sequencias`: operacoes; 2 · `equacoes-e-balancas`: operacoes; 1 · `de-tras-para-frente` (raciocínio inverso, metodologia 3.2): operacoes; 1 |
| 4 `aulas-divisibilidade` | `multiplos-e-divisores`: operacoes, sistema-decimal; 2 · `primos-e-fatoracao`: multiplos; 1 · `paridade`: multiplos; 1 |
| 5 `aulas-restos-e-medidas` | `mmc-e-mdc`: primos; 1 · `divisao-e-restos` (ciclos, calendário, último algarismo): multiplos, padroes; 1 · `medidas-tempo-e-dinheiro`: operacoes; 1 |
| 6 `aulas-contagem` | `contagem-por-listagem` (enumeração ordenada, árvore): —; 1 · `principio-multiplicativo`: listagem; 2 · `casa-dos-pombos`: listagem; 1 |
| 7 `aulas-logica` | `logica-e-deducao` (verdade e mentira, tabelas de possibilidades): —; 2 · `jogos-e-estrategias`: paridade, logica; 1 · `contagem-por-casos-e-conjuntos` (complementar, diagramas): multiplicativo; 1 |
| 8 `aulas-geometria-1` | `figuras-e-angulos`: —; 1 · `perimetro-e-area`: operacoes; 2 · `quebra-cabecas-visuais` (encaixe de peças, caminhos, labirintos, nós): figuras; 1 |
| 9 `aulas-fracoes` | `fracoes`: mmc-e-mdc; 2 · `decimais`: fracoes, sistema-decimal; 1 · `porcentagem`: fracoes, decimais; 1 |
| 10 `aulas-proporcao` | `razao-e-proporcao` (regra de três, escala, velocidade): fracoes; 2 · `tabelas-graficos-e-media`: decimais; 1 · `soma-e-razao` (soma ou diferença e razão): soma-e-diferenca; 1 |
| 11 `aulas-problemas-tipo-2` | `idades`: soma-e-razao; 1 · `encontro-e-perseguicao`: razao; 1 · `trabalho-conjunto`: fracoes, razao; 1 |
| 12 `aulas-geometria-2` | `areas-por-decomposicao`: perimetro-e-area, figuras; 2 · `simetria-e-transformacoes` (reflexão, rotação, dobraduras): figuras; 1 · `visao-espacial` (cubos, vistas, planificações, dados): perimetro-e-area; 1 |

Áreas: `numeros`, `divisibilidade`, `fracoes` (frações, proporção e dados), `algebra` (padrões e pensamento
algébrico), `problemas-tipo`, `contagem`, `logica`, `geometria`.

**Critérios de classificação** (vão para o doc): (1) o tópico é o da **ideia decisiva** da solução, e não o do
contexto (um relógio resolvido por resto vai para `divisao-e-restos`; dinheiro resolvido por suposição vai para
`galinhas-e-coelhos`); (2) se há duas ideias, vale a do passo que a maioria dos alunos erraria; (3) os casos ambíguos
(no máximo ~20) entram numa lista no doc, com a questão (prova/ano/nº), os tópicos candidatos e a escolha, sem
enunciado.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| `aula::Referencia` | `crates/olimpic-core/src/aula/tipos.rs` | Tipo das `evidencias` de um tópico (mesmo JSON das referências das aulas) |
| Checagem prova/nível/ano | `aula/validar.rs` (bloco `Regra::ReferenciaProva`, linhas ~160–193) + `ANO_MIN`/`ANO_MAX` de `aula/mod.rs` | **Extraída** (passo 1) para `identidade::conferir_prova`, usada pelo validador de aula e pelo do currículo |
| `id_valido` | `aula/validar.rs:20` (privada) | **Movida** (passo 1) para `crate::validacao::id_valido`, usada pelos dois validadores |
| Macro `regras!`, `ErroAula`, `de_serde`, `de_json_sobrando`, `traduzir_serde`, `traduzir_sintaxe` | `aula/erro.rs` | **Generalizados** (passo 1) em `crate::validacao`: `regras!` recebe o nome do enum; `ErroValidacao<R>`; `ler_json<T>`. `ErroAula` vira `pub type ErroAula = ErroValidacao<Regra>` |
| `PROVAS_ALVO` | `crates/olimpic-core/src/identidade.rs` | Lista das 4 provas: a regra `prova-sem-amostra` e as colunas da tabela de pesos vêm dela |
| Padrão de fixtures por remendos | `crates/olimpic-core/tests/comum/mod.rs` (`Remendo`, `aplicar_remendos`) + `tests/formato_aula.rs` | Fixtures inválidas do currículo sobre um `minimo.json`, com os testes `cada_invalido_da_exatamente_o_erro_esperado` e `cada_regra_tem_fixture` |
| Catálogo com `include_str!` | `crates/olimpic-core/src/catalogo.rs` | `MAPA_CURRICULAR_JSON` e `mapa_curricular()`, no mesmo padrão de `AULA_EM_USO_JSON` |
| Leitura da pasta `aulas/` em teste | `tests/validar_aula.rs::aulas_do_repositorio_sao_validas` | Mesmo jeito de achar a raiz e listar os `.json` para cruzar as aulas com o mapa |

## Passos

1. **Extrair o que o validador de aula e o do currículo vão compartilhar (sem mudar comportamento)**. Arquivos:
   `crates/olimpic-core/src/validacao.rs` (novo), `src/lib.rs`, `src/aula/erro.rs`, `src/aula/mod.rs`,
   `src/aula/validar.rs`, `src/identidade.rs`.
   - Em `validacao.rs` ficam: `pub struct ErroValidacao<R> { caminho, regra, mensagem }`, com `novo` e `Display`
     iguais aos de hoje; a macro `regras!` com o nome do enum como 1º argumento (`regras! { Regra; Json => "json", …; }`,
     exportada com `pub(crate) use`); `pub(crate) fn ler_json<T: DeserializeOwned>(texto) -> Result<T, (String, String)>`
     (caminho e mensagem já traduzidos, juntando `de_serde`, `de_json_sobrando` e o `de.end()` de `aula::carregar`);
     `pub(crate) fn id_valido`. Os testes de tradução saem de `aula/erro.rs` e vêm para cá sem mudança.
   - Em `identidade.rs` ficam: `ANO_MIN`/`ANO_MAX`, movidos de `aula/mod.rs` e reexportados lá com
     `pub use crate::identidade::{ANO_MAX, ANO_MIN};`; `pub fn prova_alvo(nome) -> Option<&'static ProvaAlvo>`; e
     `pub fn conferir_prova(prova, nivel, ano) -> Vec<(CampoProva, String)>` (`CampoProva::{Prova, Nivel, Ano}`), com
     as **mesmas mensagens** de hoje. `validar.rs` passa a usá-la.
   - Teste: os 33 testes de fixture de `tests/formato_aula.rs` e `tests/validar_aula.rs` continuam passando sem
     mudança (prova de que o comportamento não mudou). São novos os testes de `identidade::conferir_prova`
     (`OBMEP/Nível 1/2025` → vazio; `"Canguru"` → `Prova`; `OBM/"Nível 2"` → `Nivel` com "esperado: `Nível 1`";
     ano 1900 → `Ano`). Eles falham sem a função.

2. **Tipos, carga e validador do currículo**. Arquivos: `crates/olimpic-core/src/curriculo/{mod.rs,tipos.rs,erro.rs,validar.rs}`
   (novos), `src/lib.rs` (`pub mod curriculo;`), `crates/olimpic-core/tests/curriculo.rs` (novo),
   `tests/fixtures/curriculo/minimo.json` (novo), `tests/fixtures/curriculos-invalidos/<regra>-<n>.json` (novos).
   - `mod.rs` documenta o formato, como `aula/mod.rs` faz, e é o único lugar que o descreve. Ele tem
     `VERSAO_FORMATO = 1`, `AULAS_POR_BLOCO_MAX = 4`, `pub fn carregar(texto) -> Result<MapaValido, Vec<ErroCurriculo>>`
     e `MapaValido` (só nasce validado), com `mapa()`, `ordem_de_ensino()` (tópicos dos blocos achatados),
     `topico(id)`, `questoes_do_topico(id)` e `topico_da_aula(id_aula)`.
   - Tipos com `#[serde(deny_unknown_fields)]`: `MapaCurricular`, `Area`, `Topico`, `Bloco`, `Fonte`,
     `Acesso { Publico, ArquivoDoUsuario }` (`snake_case`), `Classificacao`. Os ids seguem `validacao::id_valido`.
   - `erro.rs`: `regras! { RegraCurriculo; … }` e `pub type ErroCurriculo = ErroValidacao<RegraCurriculo>`. São 17 regras:
     `json`, `versao-formato`, `id-invalido`, `id-duplicado` (áreas, tópicos, blocos, fontes e evidências num espaço
     só), `texto-vazio`, `referencia-inexistente` (área, pré-requisito, tópico de bloco, fonte e tópico da
     classificação), `pre-requisito-ciclo` (inclusive um tópico que é pré-requisito de si; a mensagem mostra o ciclo
     `a → b → a`), `topico-sem-fonte` (nenhuma questão classificada e nenhuma evidência), `prova-invalida` (de
     `identidade::conferir_prova`; evidência sem `questao`; fonte `publico` sem `onde` em http/https),
     `classificacao-incompleta` (fonte com `questoes` = 0, ou questões classificadas diferentes de exatamente
     `1..=questoes`: falta, repetida ou fora da faixa), `prova-sem-amostra` (prova-alvo sem nenhuma fonte),
     `bloco-cobertura` (tópico em nenhum bloco ou em dois; bloco vazio), `ordem-de-ensino` (tópico antes de um
     pré-requisito na ordem dos blocos), `aulas-previstas` (`aulas_previstas` = 0, mais `aulas` do que previstas, ou
     bloco com soma acima de `AULAS_POR_BLOCO_MAX`), `aula-repetida` (mesma aula em dois tópicos), `aula-nao-mapeada`
     e `aula-inexistente`. As duas últimas só saem de `conferir_aulas` (passo 4).
   - O validador devolve **todos** os erros, em ordem determinística (ordem do documento; conjuntos só para consulta,
     nunca para iterar a saída). O ciclo é achado por DFS em ordem de declaração.
   - Testes em `tests/curriculo.rs`: `minimo_e_valido`; `minimo_ida_e_volta` (serializar e carregar de novo);
     `cada_invalido_da_exatamente_o_erro_esperado` (fixtures por remendos, como em `formato_aula.rs`);
     `cada_regra_tem_fixture` (cobre as 15 regras do `validar`; `aula-nao-mapeada` e `aula-inexistente` ficam no
     passo 4; `assert_eq!(RegraCurriculo::TODAS.len(), 17)`); `fixtures_com_a_regra_principal_no_nome`. O
     `minimo.json` tem 2 áreas, 3 tópicos (um com pré-requisito), 2 blocos, **4 fontes (uma por prova-alvo)** de 2
     questões cada e 1 evidência. São pelo menos 15 fixtures inválidas, uma por regra, e uma delas é o ciclo
     `a → b → a`. Cada fixture falha se a regra não existir.

3. **Pesos e geração do doc**. Arquivos: `crates/olimpic-core/src/curriculo/pesos.rs`, `src/curriculo/doc.rs` (novos).
   - `pesos.rs`: `pub struct Peso { questoes: u32, total: u32 }` por (tópico, prova-alvo), em que total é a soma das
     `questoes` das fontes daquela prova; `MapaValido::peso(topico, prova) -> Peso`; `peso_geral_decimos(topico) -> u32`,
     a **média simples** dos percentuais das 4 provas, em décimos de ponto percentual e com aritmética inteira exata
     (`u128`: numerador Σ qₚ·Πₖ≠ₚ tₖ, denominador n·Πtₖ, arredondamento meio para cima). Tem uma função só,
     `formatar_decimos(d) -> String` (`123` → `"12,3%"`), que serve às duas colunas.
   - `doc.rs`: `pub fn bloco_gerado(&MapaValido) -> String` em Markdown, com as seções (a) tópicos por área (id, nome,
     descrição, pré-requisitos, aulas previstas e já feitas); (b) peso por prova (`q/t (p%)` por prova-alvo, mais a
     coluna geral, em ordem de ensino); (c) tópicos do maior para o menor peso geral (empate pelo id); (d) ordem de
     ensino e blocos do item 11 (bloco, tópicos, aulas previstas e feitas); (e) questões da amostra por tópico
     (`OBMEP 2025 F1 Q1`, `Canguru 2024 Q3`…), para o item 11 achar referências; (f) fontes (id, prova, ano, fase,
     questões, acesso, onde). Os marcadores são as constantes `MARCA_INICIO`/`MARCA_FIM`:
     `<!-- início do bloco gerado por olimpic_core::curriculo::doc — não editar à mão -->` e
     `<!-- fim do bloco gerado -->`.
   - Testes unitários: `formatar_decimos` (0 → `"0,0%"`, 123 → `"12,3%"`, 1000 → `"100,0%"`); percentual 1/3 → 333,
     2/3 → 667, 1/8 → 125 (meio para cima); no mínimo, a soma das `questoes` de todos os tópicos é igual ao total de
     cada prova; o peso geral de um caso feito à mão (1/2, 1/4, 0/2, 2/2 → média 43,75% → 438); `bloco_gerado` do
     mínimo contém as 6 seções e começa e termina nos marcadores; duas chamadas dão o mesmo texto. Sem `pesos.rs`, os
     testes não compilam; com a média errada, o 438 falha.

4. **Catálogo e cruzamento com `aulas/`**. Arquivos: `crates/olimpic-core/src/catalogo.rs`,
   `src/curriculo/mod.rs` (`conferir_aulas`), `aulas/LEIA-ME.md`, `tests/curriculo.rs`.
   - `catalogo.rs`: `pub const MAPA_CURRICULAR_JSON: &str = include_str!("../../../curriculo/mapa-curricular.json");`
     e `pub fn mapa_curricular() -> Arc<MapaValido>`, com o `expect` no estilo de `aula_em_uso`.
   - `pub fn conferir_aulas(mapa: &MapaValido, ids_das_aulas: &[&str]) -> Vec<ErroCurriculo>`: devolve
     `aula-nao-mapeada` (aula da pasta fora de todo `topicos[].aulas`) e `aula-inexistente` (id no mapa sem arquivo),
     em ordem.
   - `aulas/LEIA-ME.md` ganha um parágrafo: toda aula nova entra em `topicos[].aulas` do mapa, no tópico certo, e o
     teste `aulas_do_repositorio_estao_no_mapa` confere.
   - Testes: unitários de `conferir_aulas` (id sobrando → `aula-nao-mapeada`; id faltando → `aula-inexistente`);
     `mapa_do_repositorio_e_valido` (`catalogo::mapa_curricular()`); `aulas_do_repositorio_estao_no_mapa` (lê
     `aulas/*.json`, carrega com `aula::carregar`, pega `aula().id` e espera `conferir_aulas` vazio);
     `aula_piloto_no_topico_galinhas_e_coelhos` (`topico_da_aula("galinhas-e-coelhos")` → tópico `galinhas-e-coelhos`,
     área `problemas-tipo`). Sem o passo, `mapa_curricular` não existe e os testes não compilam; sem a aula no mapa,
     o teste do cruzamento falha.

5. **Levantamento: classificar as 310 questões e escrever o JSON real**. Arquivos:
   `curriculo/mapa-curricular.json` (novo). Os PDFs são baixados para `<worktree>/provas/`, que é ignorado.
   - Baixar os PDFs públicos da tabela "Fontes" e ler os do Canguru em `/mnt/c/Olimpic/provas/`, só para leitura.
   - Para cada fonte, ler **todas** as questões e dar a cada uma o tópico principal pelos critérios acima. Montar
     `fontes` (25, com `onde` e `observacao` dizendo o caderno ou o nível) e `classificacao`.
   - Ajustar a taxonomia e os blocos à evidência (ver "Taxonomia inicial"). Para cada tópico sem questão na amostra,
     achar uma `evidencias` real (prova, ano e número conferidos no PDF oficial; pode ser edição mais antiga ou o
     Canguru 2021) ou retirar o tópico.
   - `galinhas-e-coelhos` tem `"aulas": ["galinhas-e-coelhos"]`.
   - Teste: `mapa_do_repositorio_e_valido` e `aulas_do_repositorio_estao_no_mapa` (passo 4) passam a valer para o mapa
     real. É novo o `amostra_tem_as_edicoes_do_plano`: 25 fontes; OBMEP com 10 (5 de `fase: 1` e 5 de `fase: 2`),
     OBM com 5, OPM com 5 e Canguru com 5; as 5 do Canguru com `questoes == 24`, `acesso == ArquivoDoUsuario` e anos
     2022 a 2026. Ele falha se faltar uma prova ou edição.

6. **Escrever `docs/mapa-curricular.md`**. Arquivos: `docs/mapa-curricular.md` (novo), `tests/curriculo.rs`.
   - A parte escrita à mão tem: para que serve (item 11: um bloco = uma feature `aulas-…`; item 13: domínio por
     tópico); como foi levantado (tabela das fontes deste plano, data, regra de um tópico principal, a 2ª fase
     contando uma vez por questão, cadernos da OBMEP, nível α da OPM, a origem dos PDFs do Canguru e o motivo de não
     versionar); critérios de classificação; casos ambíguos; decisões sobre a taxonomia e tópicos descartados; como
     ler os pesos (unidades diferentes por prova; a OBM tem só 25 questões, então o peso dela é ruidoso; a coluna
     geral dá o mesmo voto a cada prova); como atualizar (nova edição: baixar, acrescentar a fonte, classificar e
     colar o bloco). **Nenhum número de peso escrito à mão** fora do bloco gerado. Os nomes de tópicos no texto
     usam o id entre crases.
   - O bloco gerado fica entre `MARCA_INICIO` e `MARCA_FIM`.
   - Teste `doc_do_mapa_em_dia`: lê `docs/mapa-curricular.md` (raiz via `CARGO_MANIFEST_DIR`/../..), recorta entre os
     marcadores (incluídos) e compara com `bloco_gerado(&mapa_curricular())`. Se diferir, a mensagem de falha traz o
     bloco esperado inteiro, para colar. Ele falha se alguém mexer no JSON sem regenerar o doc, ou se editar o bloco
     à mão.

7. **Portão** — `bash scripts/check.sh --quick` no worktree e conferência de que `git ls-files '*.pdf'` sai vazio.
   Commit `feat(mapa-curricular): …`.

## Paralelismo
Sequencial. O JSON real (passo 5) só pode ser validado com o código dos passos 1 a 4, e o doc (passo 6) é gerado
desse JSON. Separar código e levantamento em dois worktrees exigiria rebase de um branch sobre o outro, o que o fluxo
não permite. O levantamento é leitura (pouca CPU), então um executor só cabe no limite de recursos.

## Ordem de merge
feat/mapa-curricular

## Aceite verificável
- [ ] `cargo test -p olimpic-core --test curriculo` passa, com pelo menos: `minimo_e_valido`,
      `cada_invalido_da_exatamente_o_erro_esperado`, `cada_regra_tem_fixture` (`RegraCurriculo::TODAS.len() == 17`),
      `mapa_do_repositorio_e_valido`, `aulas_do_repositorio_estao_no_mapa`,
      `aula_piloto_no_topico_galinhas_e_coelhos`, `amostra_tem_as_edicoes_do_plano` e `doc_do_mapa_em_dia`.
- [ ] `cargo test -p olimpic-core --test formato_aula --test validar_aula` passa sem mudança nas fixtures
      (`git diff main...HEAD -- crates/olimpic-core/tests/fixtures/aulas-invalidas` vazio; `Regra::TODAS.len() == 33`).
- [ ] `jq '.fontes | length' curriculo/mapa-curricular.json` → `25`;
      `jq '[.fontes[].questoes] | add' curriculo/mapa-curricular.json` → igual a `jq '.classificacao | length' …`,
      esperado **310** (se diferir, o doc explica a prova que mudou);
      `jq '[.fontes[] | select(.prova=="Canguru de Matemática Brasil") | .questoes] | add' …` → `120`.
- [ ] Bloco gerado em dia: `doc_do_mapa_em_dia` passa e `grep -c 'início do bloco gerado' docs/mapa-curricular.md` → `1`.
- [ ] Grafo acíclico e ordem de ensino válida no mapa real (conferido por `mapa_do_repositorio_e_valido`; a fixture
      `pre-requisito-ciclo-1.json` prova que a regra pega ciclo).
- [ ] Todo tópico com fonte: `jq '[.topicos[] | select((.evidencias // []) | length == 0) | .id] as $sem | [.classificacao[].topico] | unique as $com | $sem - $com' curriculo/mapa-curricular.json` → `[]`.
- [ ] Nenhum enunciado copiado: no JSON, os únicos textos sobre questões são `observacao` de evidências e fontes,
      todos com "Só a estrutura" ou com a descrição do caderno ou nível. O crítico confere por amostra contra os PDFs.
- [ ] `git ls-files '*.pdf'` → vazio; `git status --porcelain provas/` → vazio.
- [ ] `bash scripts/check.sh` passa (portão completo; o `include_str!` do JSON entra no build WASM).
- [ ] O crítico sorteia pelo menos 10 linhas de `classificacao` (pelo menos 2 por prova), confere no PDF e acha o
      tópico plausível pelos critérios do doc.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Classificação subjetiva ou apressada em 310 questões | alta | Critérios escritos no doc, regra da ideia decisiva, lista de ambíguos e conferência por amostra pelo crítico. O peso é por tópico agregado, então um erro isolado muda pouco |
| Refatoração do passo 1 muda uma mensagem ou caminho do validador de aula | média | As 33 fixtures comparam regra e caminho exatos; as mensagens de `conferir_prova` são copiadas literalmente; os testes de tradução são movidos sem edição |
| Canguru 2025 sem texto extraível | certa | Ler as 6 páginas com Read (`pages`), como o planejador conferiu (as questões 1–5 na pág. 1 e 21–24 na pág. 6) |
| OBMEP 2024/2025 com 5 cadernos diferentes | certa | Usar sempre o 1º caderno listado e gravar o id do Drive em `onde` |
| Pasta `provas/` ausente no worktree | certa | Ler o Canguru pelo caminho absoluto `/mnt/c/Olimpic/provas/` (só leitura) e baixar os públicos para `<worktree>/provas/` (ignorada) |
| PDF ou texto de prova commitado por engano | baixa | `provas/` no `.gitignore`; textos do `pdftotext` vão para o scratchpad; o aceite confere `git ls-files '*.pdf'` |
| Site fora do ar (o `https` da OPM falha; a home da OPM dá erro de banco) | média | Usar os links `http://opm.mat.br/static/archive/…` conferidos. Se um PDF cair, usar a edição anterior e registrar no doc |
| Doc com CRLF quebra a comparação | baixa | `.gitattributes` já força LF; o teste compara depois de normalizar `\r\n` |
| Bloco com aulas demais para uma feature do item 11 | média | `AULAS_POR_BLOCO_MAX = 4` como regra do validador; ajustar exige mudar uma constante |

## Ressalvas pendentes afetadas
Nenhuma. O passo 1 mexe em `aula/erro.rs`, `aula/validar.rs` e `identidade.rs`, mas nenhuma ressalva aberta mora
nesses trechos. Elas ficam no caderno (interacao-aluno D9), em `voz.rs` (fala-fluida D7 e D8), na aula piloto e no
teste dela (metodos-antes-das-questoes D9 e D10) e em `rascunho.rs` (quadro-rascunho D8).
