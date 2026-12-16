# Plano: aulas-numeros

**Item do roadmap:** 11 — Geração das aulas em lotes, **bloco 1** "Números e algarismos" (`aulas-numeros`): tópicos
`operacoes-e-calculo-esperto` (2 aulas) e `sistema-decimal-e-algarismos` (2 aulas).
**Tipo de entrega:** conteudo (+ codigo: auxiliares de teste comuns, teste genérico das aulas, testes de tela para todas
as aulas, `--progresso` no doc do mapa)   **Data:** 2026-12-06

**Procedimento comum:** `docs/planos/aulas-lotes.md` (estrutura da aula, falas, números, referências, aceite padrão).
Este plano só traz o que é do bloco 1 e a infraestrutura que os outros 14 blocos vão usar.

## Objetivo
1. Criar as ferramentas comuns do item 11, para que cada bloco seguinte só escreva aulas e as contas delas: os
   auxiliares de teste extraídos de `aula_piloto.rs`, um teste genérico que roda sobre toda aula de `aulas/`, os testes
   de tela que desenham todas as aulas, e o progresso das aulas sem conflito de merge.
2. Escrever as 4 aulas do bloco: `calculo-esperto`, `estimativa-e-limites`, `soma-dos-algarismos` e `contas-armadas`,
   com todas as contas conferidas por teste.

## Fora do escopo
- `AULA_EM_USO_JSON` e qualquer seleção de aula no app: ficam com o item 13. A sala continua dando a piloto.
- Mudar o formato da aula ou o validador (continuam 33 regras), o `Numero::ler` (que lê `1.200` como 1,2) e a voz
  (`voz.rs` só ganha um `pub`, ver passo 1).
- Mudar o texto da piloto (`aulas/galinhas-e-coelhos.json`): só o teste dela é refatorado.
- Ressalvas `fala-fluida` D7/D8, `interacao-aluno` D9, `quadro-rascunho` D8, `mapa-curricular` D8/D9,
  `metodos-antes-das-questoes` D9.
- `ROADMAP.md` e `FEITO.md` (são do orquestrador).

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Recalcular gabaritos e erros a partir dos dados | `crates/olimpic-core/tests/aula_piloto.rs` (`confere_gabarito`, `confere_distratores`, `numero_do_texto`, `alternativas`, `textos_das_alternativas`, `perguntas_por_id`, `textos_do_quadro`, `falas_da_exposicao`, `numeros_do_texto`, laço de `erros_numericos_recalculados`, `sequencia_de_variacao_segue_o_mini_roteiro_c`) | **Extraídos** para `tests/comum/aulas.rs` e generalizados (de `i64` para `Numero`; origem do erro por closure); a piloto passa a usá-los |
| Texto falado sem símbolo cru | `aula_piloto.rs::textos_falados_da_piloto_sem_simbolos_crus` | Movido para o teste genérico, sobre todas as aulas |
| Listar os `.json` de uma pasta | `src/bin/validar-aula.rs::jsons_da_pasta` e o laço de `tests/curriculo.rs::aulas_do_repositorio_estao_no_mapa` (duas cópias) | Viram `olimpic_core::aula::jsons_da_pasta` e `aulas_da_pasta`, num lugar só |
| Milhar com ponto | `voz.rs::tirar_milhar` (privada) | Fica `pub`; `numero_do_texto` a usa para ler `1.075` |
| Legenda cabe | `crates/olimpic-app/src/cena.rs::textos_da_legenda_da_aula_em_uso_cabem` | Generalizado para toda aula de `aulas/` |
| Quadro final cabe e glifos | `crates/olimpic-app/tests/motor_aula.rs::quadro_final_cabe_nas_regioes` e `fontes_tem_glifo_de_todo_texto_da_aula_em_uso` | Generalizados para toda aula |
| Sala com uma aula qualquer | `EstadoCena::com_aula` e `sentar_e_comecar` (`crates/olimpic-app/tests/comum/mod.rs`) | Novo `em_aula_de(aula, w, h)`; `em_aula` e `em_aula_em_uso` passam a chamá-lo |
| Soma de previstas e feitas, rótulo do bloco | `curriculo/doc.rs::soma_aulas` e a linha da tabela (d) | Reusados por `progresso`; o rótulo "N. nome (`id`)" vira `rotulo_bloco`, usado nas duas tabelas |
| Questões da amostra do tópico | `MapaValido::questoes_do_topico`, `topico_da_aula`, `Topico::evidencias` | O teste genérico confere que cada aula cita ao menos uma |
| Faixas de minutos da metodologia 4.2 | literal `[(3, 5), (3, 5), (10, 12), ...]` em `aula_piloto.rs::contagens_da_aula` | Vira `TipoEtapa::minutos_da_metodologia()` no core; o teste da piloto e o genérico usam |

## Decisões
1. **"Aulas feitas" sai do doc gerado** (tabelas (a) e (d)) e passa a ser derivada por `doc-mapa-curricular --progresso`.
   Motivo e alternativa: `aulas-lotes.md`, seção "Arquivos que cada bloco toca".
2. **Um binário de teste por bloco**, `crates/olimpic-core/tests/aulas_numeros/main.rs`, com um módulo por aula. São 15
   binários no fim, e não 50: cada binário de teste é um link a mais no portão. `main.rs` inclui os auxiliares com
   `#[path = "../comum/mod.rs"] mod comum;`.
3. **Regras de conteúdo no teste genérico, e não no validador**: elas valem para o curso (`aulas/`) e não para o formato.
   A fixture mínima não precisa cumpri-las, e o validador continua com 33 regras. A única que vira dado do core é a
   faixa de minutos, porque é número da metodologia (regra 2 do `CLAUDE.md`).
4. **Respostas numéricas abaixo de 1000** (o `Numero::ler` lê `1.200` como 1,2). Resultados maiores vão em múltipla
   escolha, com milhar `1.075`.

## Passos

### Infraestrutura (antes das aulas)

1. **Pasta de aulas no core.** Criar `crates/olimpic-core/src/aula/pasta.rs` com
   `pub fn jsons_da_pasta(pasta: &Path) -> Result<Vec<PathBuf>, String>`, movida de `bin/validar-aula.rs` sem mudar o
   comportamento (só os `.json` diretos, em ordem de nome), e
   `pub fn aulas_da_pasta(pasta: &Path) -> Result<Vec<(PathBuf, AulaValida)>, String>`. Esta última dá erro com o
   arquivo e as violações (`descrever_resultado`) se alguma aula for ilegível ou inválida. Fazer `mod pasta; pub use
   pasta::*;` em `aula/mod.rs`. Criar `pub const PASTA_AULAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../aulas");`
   em `crates/olimpic-core/src/catalogo.rs`, com doc dizendo que é só para testes e ferramentas, porque a sala embute a
   aula com `include_str!`. `bin/validar-aula.rs` passa a usar `aula::jsons_da_pasta`. `tests/curriculo.rs::aulas_do_repositorio_estao_no_mapa`
   passa a usar `aulas_da_pasta(Path::new(PASTA_AULAS))`. Em `voz.rs`, `tirar_milhar` vira `pub` (nome e corpo iguais).
   — arquivos: `crates/olimpic-core/src/aula/pasta.rs`, `crates/olimpic-core/src/aula/mod.rs`,
   `crates/olimpic-core/src/bin/validar-aula.rs`, `crates/olimpic-core/src/catalogo.rs`, `crates/olimpic-core/src/voz.rs`,
   `crates/olimpic-core/tests/curriculo.rs`
   — teste: unitários em `pasta.rs` (ordem de nome, ignora `.txt` e subpasta, erro cita o arquivo inválido, gravando
   numa pasta em `env!("CARGO_TARGET_TMPDIR")`) e `catalogo::tests::pasta_aulas_tem_a_piloto`. Sem o passo, as funções
   não existem e nada compila. `validar_aula.rs::pasta_valida_so_os_json_diretos_em_ordem_de_nome` continua passando
   (prova que o comportamento não mudou).

2. **Faixas de minutos no core.** `impl TipoEtapa { pub fn minutos_da_metodologia(self) -> RangeInclusive<u8> }` em
   `crates/olimpic-core/src/aula/tipos.rs`: revisão 3..=5, âncora 3..=5, exploração 10..=12, variação 10..=12, síntese
   2..=3, prática individual 5..=8 (metodologia 4.2, citar no doc).
   — arquivos: `crates/olimpic-core/src/aula/tipos.rs`
   — teste: unitário `minutos_da_metodologia_somam_entre_33_e_45` (a soma dos mínimos é 33 e a dos máximos é 45 =
   `AULA_MINUTOS_MAX`). `aula_piloto.rs::contagens_da_aula` passa a usar o método no lugar do literal.

3. **Auxiliares comuns e piloto refatorada.** Criar `crates/olimpic-core/tests/comum/aulas.rs` e acrescentar
   `pub mod aulas;` em `tests/comum/mod.rs`. Funções, todas `pub`:
   - `aula_do_curso(id) -> AulaValida`, que lê `PASTA_AULAS/<id>.json` e, se a aula for inválida, para com a lista dos erros; e `texto_da_aula(id)`;
   - `perguntas_por_id`, `alternativas`, `textos_das_alternativas` (vindas da piloto, sem mudança);
   - `inteiro`, `razao`; `com_milhar(n: i64) -> String` (`1075` → `"1.075"`; abaixo de 1000, sem ponto);
     `numero_do_texto(t)`: troca `−` por `-`, aplica `voz::tirar_milhar` e chama `Numero::ler`;
   - `confere_gabarito(p, esperado: Option<Numero>)`: é a semântica da piloto. A correta diz o número, nenhuma outra
     diz o mesmo, `None` exige "Nenhum…" e a explicação cita a resposta, aceitando `n` ou `com_milhar(n)`. Também
     `confere_gabarito_texto(p, texto)`, para a múltipla escolha cuja correta não é número (pares, expressões);
   - `confere_distratores(p, satisfaz: impl Fn(&Numero) -> bool)`: toda alternativa numérica errada falha na conta;
   - `valores_de_erro(p) -> Vec<(String, Numero)>` (os `erros` numéricos e as alternativas com `erro` e número) e
     `confere_erros(p, origem: impl Fn(&str, &Numero) -> bool) -> usize`;
   - `confere_cobertura(aula, ids)`: os ids da tabela são exatamente os das perguntas;
   - `textos_do_quadro`, `confere_quadro(aula, id, trecho)`, `falas_da_exposicao`, `confere_falas(falas, trechos)`,
     `numeros_do_texto`;
   - `confere_variacao(aula, esperado: &[(&str, &[CategoriaVariacao], PadraoMarton, FormatoVariacao)])`;
   - `contagem_por_uso(aula) -> BTreeMap<String, usize>`.

   Refatorar `crates/olimpic-core/tests/aula_piloto.rs` para usá-los: apagar as cópias locais e manter só o que é das
   galinhas (`Dados`, `CASOS`, `EXPRESSOES_V7`, `EQUACOES_EX` e os testes da exposição). Corrigir a ressalva D10: as
   perguntas da revisão viram `Conta(CABECAS * 2)`, `Conta(CABECAS * 4)` e `Conta(PATAS / 2)`, o que exige mover as
   constantes para o topo. Remover `textos_falados_da_piloto_sem_simbolos_crus`, que vai para o passo 4. As asserções
   numéricas ficam iguais: `CASOS.len() == 24`, 54 valores de erro e `(outras, esquecidas) == (12, 10)`.
   — arquivos: `crates/olimpic-core/tests/comum/mod.rs`, `crates/olimpic-core/tests/comum/aulas.rs`,
   `crates/olimpic-core/tests/aula_piloto.rs`
   — teste: `cargo test -p olimpic-core --test aula_piloto` passa com 9 testes. São os 10 de antes, menos o movido.
   `com_milhar` e `numero_do_texto` ganham o teste `auxiliares_de_numero` no teste genérico (passo 4): `1.075` → 1075,
   `1.001.000` → 1001000, `4,5` → 9/2, `−5` → −5, `com_milhar(999)` = "999", `com_milhar(1075)` = "1.075". Sem o
   milhar, a múltipla escolha `"1.075"` do bloco seria lida como 1,075 e o `confere_gabarito` falharia.

4. **Teste genérico `crates/olimpic-core/tests/aulas_do_curso.rs`.** Ele roda sobre `aulas_da_pasta(PASTA_AULAS)`.
   Cada regra é uma função `fn <regra>(aula: &Aula, mapa: &MapaValido) -> Vec<String>`, que devolve os problemas, e há
   um `#[test]` por regra, rodando sobre todas as aulas:
   - `nome_do_arquivo_e_o_id`;
   - `minutos_na_faixa_da_metodologia` (`minutos_da_metodologia`);
   - `ancora_sem_pergunta`;
   - `exposicao_antes_das_perguntas`: antes da 1ª pergunta da exploração há ao menos `EXPOSICAO_FALAS_MIN = 10` falas e
     `EXPOSICAO_ESCRITAS_MIN = 2` `escrever`, e nenhum `escrever` vem depois dela;
   - `falas_curtas_e_voz_sem_simbolo_cru`: o que veio da piloto, com `fala` e `reacao` até `MAX_CARACTERES_TRECHO`;
   - `letras_e_siglas_na_voz`: depois de `texto_falado`, nenhum token de 2 ou mais maiúsculas ASCII fora de
     `SIGLAS = ["OBMEP", "OBM", "OPM"]` e nenhuma letra ASCII colada antes de um dígito (`C7`);
   - `gabaritos_coerentes`: na múltipla escolha com correta numérica, nenhuma errada diz o mesmo número; a explicação
     cita a resposta inteira (`n` ou `com_milhar(n)`); resposta numérica com |valor| < 1000;
   - `referencias_reais_e_da_amostra`: toda referência tem `questao`; a `observacao` começa com `"Só a estrutura:"`; ao
     menos uma referência é uma questão de `questoes_do_topico` do tópico da aula (mesma prova, ano, fase e número)
     ou uma `evidencias` dele;
   - `variacao_no_tamanho_pedido`: no máximo `VARIACAO_PEDIDA_MAX` itens, com a exceção explícita
     `EXCECOES_VARIACAO = ["galinhas-e-coelhos"]` (8 itens, aprovados no ROADMAP).

   Mais um `#[test] cada_regra_acusa_o_defeito`: parte da piloto (`aula_do_curso("galinhas-e-coelhos")`), muda um
   campo por caso e confere que **só** a regra certa reclama. Os casos são: pergunta na âncora; exploração com 9
   minutos; fala de 101 caracteres; fala com "C7"; observação sem o prefixo; referências trocadas por uma questão fora
   da amostra do tópico; resposta numérica 1200; `escrever` depois da 1ª pergunta da exploração.
   — arquivos: `crates/olimpic-core/tests/aulas_do_curso.rs`
   — teste: ele próprio. `cada_regra_acusa_o_defeito` falha se alguma regra não pega o defeito dela. As demais passam
   com a piloto. Se a piloto falhar numa regra, ajusta-se a lista (`SIGLAS`) com justificativa no commit, e não o texto
   da piloto.

5. **Testes de tela para todas as aulas.** Em `crates/olimpic-app/tests/comum/mod.rs`: `pub fn aulas_do_curso() ->
   Vec<Arc<AulaValida>>`, via `aulas_da_pasta(Path::new(catalogo::PASTA_AULAS))`, e `pub fn em_aula_de(aula, w, h)`.
   `em_aula` e `em_aula_em_uso` passam a chamá-lo. Em `crates/olimpic-app/tests/motor_aula.rs`,
   `quadro_final_cabe_nas_regioes` vira `quadro_final_de_cada_aula_cabe_nas_regioes`: para cada aula e cada resolução de
   referência, avança até `Concluida` e confere título e entradas. `fontes_tem_glifo_de_todo_texto_da_aula_em_uso` vira
   `fontes_tem_glifo_de_todo_texto_das_aulas`, sobre o texto de cada `.json` de `jsons_da_pasta`. Em
   `crates/olimpic-app/src/cena.rs`, `textos_da_legenda_da_aula_em_uso_cabem` vira `textos_da_legenda_das_aulas_cabem`,
   com a mesma regra da menor tela, para cada aula de `aulas_da_pasta(Path::new(catalogo::PASTA_AULAS))`. Cada teste
   confere que percorreu tantas aulas quantos `.json` há na pasta.
   — arquivos: `crates/olimpic-app/tests/comum/mod.rs`, `crates/olimpic-app/tests/motor_aula.rs`,
   `crates/olimpic-app/src/cena.rs`
   — teste: os três renomeados. Antes do passo eles só olhavam a piloto, e uma entrada longa demais numa aula nova
   passaria. A prova de que agora percorrem tudo é a asserção "aulas percorridas = `.json` da pasta" (5 depois do
   bloco). Além disso, o executor põe uma vez uma fala de 3 linhas numa aula nova, vê o teste da legenda falhar, desfaz
   a mudança e anota isso no commit.

6. **Progresso fora do doc.** Em `crates/olimpic-core/src/curriculo/doc.rs`, tirar a coluna "Aulas feitas" das tabelas
   (a) e (d) e o "feitas" da linha **Total** (fica `| **Total** | 36 tópicos | 50 |`). Extrair
   `fn rotulo_bloco(n, b) -> String` ("1. Números e algarismos (`aulas-numeros`)"). Criar
   `pub fn progresso(mapa: &MapaValido) -> String`: uma tabela `| Bloco | Aulas previstas | Aulas feitas | Aulas |`,
   uma linha por bloco (ids das aulas em código, ou `—`), mais a linha `| **Total** | P | F | |`, usando `soma_aulas` e
   `rotulo_bloco`. Em `crates/olimpic-core/src/bin/doc-mapa-curricular.rs`: sem argumento, imprime o bloco, como hoje;
   com `--progresso`, imprime `progresso`; com `--help`, mostra o uso; qualquer outro argumento vai para o stderr com o uso
   e sai com código 2. Regenerar o bloco de `docs/mapa-curricular.md` e trocar as frases que citam a coluna (seção
   "Decisões sobre a taxonomia", item "Aulas previstas"; "Como atualizar") pelo comando `--progresso`.
   — arquivos: `crates/olimpic-core/src/curriculo/doc.rs`, `crates/olimpic-core/src/bin/doc-mapa-curricular.rs`,
   `crates/olimpic-core/tests/curriculo.rs`, `docs/mapa-curricular.md`
   — teste: unitário `progresso_do_minimo` (fixture `curriculo/minimo.json`): contém
   `| 1. Primeiro bloco (\`bloco-1\`) | 3 | 1 | \`aula-a\` |`, `| 2. Segundo bloco (\`bloco-2\`) | 1 | 0 | — |` e
   `| **Total** | 4 | 1 | |`. Unitário `bloco_gerado_nao_tem_aulas_feitas` (o texto não contém "Aulas feitas"). Em
   `tests/curriculo.rs`: `bin_doc_mapa_curricular_progresso` (a saída é `progresso(&mapa_curricular())`) e
   `bin_doc_mapa_curricular_argumento_desconhecido` (código 2 e "uso" no stderr). `doc_do_mapa_em_dia` continua
   valendo e falha se o doc não for regenerado.

### As 4 aulas (cada passo: JSON + id no mapa + módulo de teste, no mesmo commit)

O teste do bloco é `crates/olimpic-core/tests/aulas_numeros/main.rs`, com `#[path = "../comum/mod.rs"] mod comum;` e
`mod calculo_esperto; mod estimativa_e_limites; mod soma_dos_algarismos; mod contas_armadas;`. Cada módulo tem os testes
`gabaritos_recalculados`, `erros_recalculados`, `contas_da_exposicao`, `sequencia_de_variacao` e `contagens`, como
descrito em `aulas-lotes.md` ("Contas conferidas por teste"), e as contas da tabela de cada aula abaixo. Os ids entram
em `curriculo/mapa-curricular.json` nesta ordem: `operacoes-e-calculo-esperto.aulas = ["calculo-esperto",
"estimativa-e-limites"]` e `sistema-decimal-e-algarismos.aulas = ["soma-dos-algarismos", "contas-armadas"]`.

7. **Aula `calculo-esperto`** (seção "Aula 1" abaixo) — arquivos: `aulas/calculo-esperto.json`,
   `curriculo/mapa-curricular.json`, `crates/olimpic-core/tests/aulas_numeros/main.rs`,
   `crates/olimpic-core/tests/aulas_numeros/calculo_esperto.rs` — teste: `cargo test -p olimpic-core --test aulas_numeros
   calculo_esperto`. Sem a aula, `aula_do_curso` para; com um distrator trocado, `erros_recalculados` falha.
8. **Aula `estimativa-e-limites`** (Aula 2) — arquivos: `aulas/estimativa-e-limites.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_numeros/main.rs`, `crates/olimpic-core/tests/aulas_numeros/estimativa_e_limites.rs`
   — teste: `... --test aulas_numeros estimativa_e_limites`.
9. **Aula `soma-dos-algarismos`** (Aula 3) — arquivos: `aulas/soma-dos-algarismos.json`, `curriculo/mapa-curricular.json`,
   `crates/olimpic-core/tests/aulas_numeros/main.rs`, `crates/olimpic-core/tests/aulas_numeros/soma_dos_algarismos.rs`
   — teste: `... --test aulas_numeros soma_dos_algarismos`.
10. **Aula `contas-armadas`** (Aula 4) — arquivos: `aulas/contas-armadas.json`, `curriculo/mapa-curricular.json`,
    `crates/olimpic-core/tests/aulas_numeros/main.rs`, `crates/olimpic-core/tests/aulas_numeros/contas_armadas.rs`
    — teste: `... --test aulas_numeros contas_armadas`.

11. **LEIA-ME das aulas.** Em `aulas/LEIA-ME.md`, a seção "Qual aula a sala dá" diz que as aulas novas não aparecem na
    sala até o item 13. Uma seção nova, "Como escrever uma aula do curso", aponta para `docs/planos/aulas-lotes.md` e
    lista o teste genérico, a pasta de teste por bloco, os auxiliares e as regras de números (abaixo de 1000; milhar na
    múltipla escolha) e de letras (consoantes separadas). A seção "Falas e voz" troca o nome dos testes renomeados.
    — arquivos: `aulas/LEIA-ME.md` — teste: nenhum (doc). O crítico confere que os nomes de teste citados existem
    (`grep`).

12. **Portão.** `bash scripts/check.sh --quick` no worktree e depois o completo (`scripts/wt.sh gate aulas-numeros`, que
    é feito pelo orquestrador).

## As aulas do bloco

Todas: 42 min (4, 3, 12, 12, 3, 8), 20 perguntas (8 de verificação, 6 de variação, 3 de saída e 3 de prática), âncora
sem pergunta, exposição com ao menos 10 falas e um `escrever` por método antes da 1ª pergunta, e 4 regiões no quadro.
Os textos das falas são do executor, dentro das regras de `aulas-lotes.md`. **Os números abaixo não mudam.** Quem
mudar um número tem de atualizar a tabela de contas no teste e justificar no commit.

### Aula 1 — `calculo-esperto`: "Cálculo esperto: agrupar, distribuir e compensar"
- **topico:** "Operações e cálculo esperto: propriedades que encurtam a conta".
- **plano:** central: antes de armar a conta, olhe os números: agrupe o que dá 10, 100 ou 1.000, distribua a
  multiplicação pelas parcelas e compense o que arredondou. Difícil: corrigir pelo **grupo inteiro** (99 × 8 é 800 − 8,
  e não 800 − 1) e multiplicar **todas** as parcelas (25 × (20 + 8)). Chave: ler a multiplicação como grupos iguais
  (99 grupos de 8 = 100 grupos de 8 menos 1 grupo de 8). Pré-requisito: tabuada, × e ÷ por 10 e 100, 25 × 4 = 100.
- **Revisão:** `r-25-vezes-4` 25 × 4 = 100; `r-100-vezes-9` 100 × 9 = 900; `r-25-vezes-6` 25 × 6 = 150.
- **Âncora:** uma escola comprou 25 caixas com 36 lápis cada uma. Quantos lápis? (25 × 36).
- **Exposição (no problema-âncora):** agrupar: 36 = 4 × 9, 25 × 4 × 9 = 100 × 9 = 900. Distribuir: 25 × 30 + 25 × 6 =
  750 + 150 = 900. Compensar: 25 × 40 − 25 × 4 = 1.000 − 100 = 900. Dobro e metade: 50 × 18 = 100 × 9 = 900.
  **Incógnita variada:** 25 × n = 900, com n = 900 ÷ 100 × 4 = 9 × 4 = 36 (dividir por 25 é dividir por 100 e
  multiplicar por 4). **Segundo exemplo:** 99 × 8 = 800 − 8 = 792 ("menos um grupo de 8, e não menos 1").
- **Exploração (25 × 28):** `ex-agrupar` (numérica, 28 = 4 × 7) → 700; `ex-distribuir` (múltipla escolha, "qual conta
  é igual a 25 × 28?") → "25 × 20 + 25 × 8"; `ex-compensar` (numérica, partindo de 25 × 30) → 700; `ex-inversa`
  (numérica, "25 vezes um número dá 700") → 28.
- **Variação:** `v-25-vezes-16` 25 × 16 → 400 [padrao; separacao; um_problema_muitas_variacoes];
  `v-125-vezes-24` 125 × 24 → "3.000" [nao_padrao; separacao; um_problema_muitas_variacoes]; `v-conta-da-bia` "Bia
  fez 25 × 43 = 25 × 40 + 3 = 1.003; quanto é de verdade?" → "1.075" [contraexemplo; contraste;
  um_problema_muitas_variacoes]; `v-compensacao-some` 99 × 8 + 8 → 800 [caso_limite; contraste;
  um_problema_muitas_variacoes]; `v-fator-que-falta` "25 vezes um número dá 800" → 32 [inversao; separacao;
  um_problema_muitas_variacoes]; `v-99-vezes-n` "para qualquer n, 99 × n é igual a" → "100 × n − n" [generalizacao;
  generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "agrupe: 25 × 4 = 100 e 125 × 8 = 1.000" e "distribua todas as parcelas; compense o grupo
  inteiro"; `sv-4-3-25` 4 × 3 × 25 → 300.
- **Saída:** `s-25-vezes-24` → 600; `s-99-vezes-7` (múltipla escolha) → "693"; `s-junta-os-25` 12 × 25 + 8 × 25 → 500.
- **Prática:** `p-mil-vezes-mil-e-um` (base, múltipla escolha) 1.000 × 1.001 → "1.001.000"; `p-idades` (variação,
  múltipla escolha) "seis irmãos têm 2, 4, 7, 9, 11 e 13 anos; quatro deles somam 30; quais as idades dos outros dois?" →
  "7 e 9" (agrupar em pares: 2 + 13, 4 + 11, 7 + 9); `p-estantes` (extensão) "fileiras de 25 cadeiras; tiraram uma
  fileira inteira e depois a 4ª cadeira de cada fileira que sobrou, 12 cadeiras; quantas sobraram?" → 288.
- **Erros previstos:** `e-agrupa-somando` (conceito: 25 × 4 × 7 vira 25 × 4 + 7); `e-distribui-so-um` (conceito:
  multiplica só uma parcela); `e-valor-da-casa` (conceito: 28 lido como 2 + 8); `e-compensa-errado` (execução: corrige 1
  em vez de 1 grupo); `e-desfaz-errado` (estratégia: desfaz a multiplicação subtraindo, ou divide só por 100).
- **Referências:** `ref-obmep-2022-n1-q1` (OBMEP, Nível 1, 2022, fase 1, Q1; "Só a estrutura: produto de dois números
  redondos vizinhos, com a resposta lida por extenso") → `p-mil-vezes-mil-e-um`; `ref-canguru-2022-e-q10` (Canguru de
  Matemática Brasil, Nível E, 2022, Q10; "Só a estrutura: idades de seis pessoas e a soma de quatro delas; achar as outras
  duas pelo total menos a parte") → `p-idades`; `ref-obmep-2024-n1-q6` (OBMEP, Nível 1, 2024, fase 1, Q6; "Só a
  estrutura: fileiras com o mesmo número de cadeiras, retirada de uma fileira e de uma cadeira por fileira; contar o que
  sobra") → `p-estantes`. As três estão na amostra do tópico.
- **Quadro:** "Problema" (`q-ancora-1` 25 × 36, `q-ancora-2` 900 lápis, `q-inversa` 25 × n = 900 → n = 36,
  `q-exemplo-2` 99 × 8 = 792); "Quatro jeitos" (`q-agrupar`, `q-distribuir`, `q-compensar`, `q-dobro-metade`);
  "Variações" (`q-var-cuidado` "25 × 43 = 25 × 40 + 25 × 3", `q-var-geral` "99 × n = 100 × n − n"); "Síntese"
  (`q-sint-1`, `q-sint-2`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros (origem recalculada) |
|---|---|---|---|---|---|
| r-25-vezes-4 / r-100-vezes-9 / r-25-vezes-6 | num | 25·4, 100·9, 25·6 | 100 / 900 / 150 | conta em Rust; são as peças da exposição (o teste confere que 100, 900 e 150 aparecem nas falas da exposição) | — |
| ex-agrupar | num | 25 × 28, 28 = 4·7 | 700 | 25·28 e 25·4·7 iguais | 107 = 25·4 + 7 (e-agrupa-somando) |
| ex-distribuir | ME | 25 × 28 | "25 × 20 + 25 × 8" | cada alternativa é uma closure; só a correta dá 25·28 | "25 × 20 + 8" = 508 e "20 × 28 + 5" = 565 (e-distribui-so-um); "25 × 2 + 25 × 8" = 250 (e-valor-da-casa); "25 × 20 × 8" = 4000 (sem erro) |
| ex-compensar | num | 25·30 − 25·2 | 700 | igual a 25·28 | 748 = 25·30 − 2 (e-compensa-errado) |
| ex-inversa | num | 25·n = 700 | 28 | busca n em 0..=1000: único | 675 = 700 − 25 e 7 = 700 ÷ 100 (e-desfaz-errado) |
| v-25-vezes-16 | num | 25 × 16 | 400 | conta | 104 = 25·4 + 4 (e-agrupa-somando) |
| v-125-vezes-24 | ME | 125 × 24 | "3.000" | 125·24; 125·8 = 1000 | "1.003" = 125·8 + 3 (e-agrupa-somando); "2.504" = 125·20 + 4 (e-distribui-so-um); "750" = 125·2 + 125·4 (e-valor-da-casa); "3.125" = 125·25 (sem erro) |
| v-conta-da-bia | ME | 25 × 43 | "1.075" | conta | "1.003" = 25·40 + 3 e "1.043" = 25·40 + 43 (e-distribui-so-um); "175" = 25·4 + 25·3 (e-valor-da-casa); "1.100" = 25·44 (sem erro) |
| v-compensacao-some | num | 99·8 + 8 | 800 | igual a 100·8 | 807 = (800 − 1) + 8 (e-compensa-errado) |
| v-fator-que-falta | num | 25·n = 800 | 32 | busca | 775 = 800 − 25 e 8 = 800 ÷ 100 (e-desfaz-errado) |
| v-99-vezes-n | ME | 99·n | "100 × n − n" | closures para n em 0..=200: a correta sempre dá 99n; cada errada falha em algum n | "100 × n − 1" (e-compensa-errado); "100 × n − 99", "99 × 100 − n", "100 × n + n" (sem erro) |
| sv-4-3-25 | num | 4·3·25 | 300 | igual a 3·(4·25) | — |
| s-25-vezes-24 | num | 25 × 24 | 600 | conta | 106 = 25·4 + 6 (e-agrupa-somando) |
| s-99-vezes-7 | ME | 99 × 7 | "693" | conta | "699" = 700 − 1 (e-compensa-errado); "707", "630", "792" (sem erro) |
| s-junta-os-25 | num | 12·25 + 8·25 | 500 | igual a (12 + 8)·25 | 308 = 12·25 + 8 (e-distribui-so-um) |
| p-mil-vezes-mil-e-um | ME | 1000 × 1001 | "1.001.000" | conta | "1.000.001" = 1000·1000 + 1 (e-compensa-errado); "101.000", "10.001.000", "1.100.000" (sem erro) |
| p-idades | ME | {2, 4, 7, 9, 11, 13}, 4 somam 30 | "7 e 9" | enumera os subconjuntos de 4 com soma 30: um só ({2, 4, 11, 13}); o par que sobra é {7, 9}; nenhuma errada é esse par | "2 e 13", "4 e 11", "9 e 11", "4 e 13" (sem erro) |
| p-estantes | num | fileiras de 25; sobra 1 cadeira tirada por fileira = 12 | 288 | fileiras que sobraram = 12 e iniciais = 13; 13·25 − 25 − 12 = 12·24 | 300 = 12·25 e 313 = 13·25 − 12 (sem erro previsto) |

Contas da exposição conferidas em falas e quadro (montadas com `format!` e `com_milhar`): "25 × 4 × 9 = 100 × 9 = 900",
"25 × 30 + 25 × 6 = 750 + 150 = 900", "25 × 40 − 25 × 4 = 1.000 − 100 = 900", "50 × 18 = 100 × 9 = 900",
"900 ÷ 100 = 9", "9 × 4 = 36", "800 − 8 = 792".

### Aula 2 — `estimativa-e-limites`: "Estimar e cercar: o menor e o maior total"
- **topico:** "Operações e cálculo esperto: estimativa e limites".
- **plano:** central: quando não dá para saber o valor exato, cerque-o: monte o menor e o maior caso permitidos; só o que
  fica entre eles pode ser a resposta. Difícil: respeitar as condições. Se **exatamente** 3 caixas têm 3, as outras não
  podem ter 3, e o menor caso usa 4. Chave: montar de propósito os dois extremos, como na suposição: tudo no mínimo
  permitido, depois tudo no máximo permitido. Pré-requisito: multiplicar e somar de cabeça até 100; arredondar.
- **Revisão:** `r-fixas` 2 × 8 + 3 × 3 = 25; `r-5-vezes-4` = 20; `r-5-vezes-7` = 35.
- **Âncora:** uma loja tem 10 caixas de bombons, cada uma com 3 a 8. Exatamente 2 caixas têm 8 e exatamente 3 têm 3.
  Quantos bombons a loja pode ter?
- **Exposição:** menor caso: 25 + 5 × 4 = 45 (as outras 5 caixas têm no mínimo 4). Maior caso: 25 + 5 × 7 = 60 (no
  máximo 7). Entre os dois: trocando um bombom por vez, todos os totais de 45 a 60, que são 16. **Incógnita variada:**
  com total 60, cada uma das outras tem 7; com total 45, cada uma tem 4. **Estimar uma conta:** 51 × 19 fica entre
  50 × 19 = 950 e 51 × 20 = 1.020 e termina em 9 (1 × 9). Entre 869, 969, 1.069 e 9.690, só 969 serve. **Segundo
  exemplo:** 6 sacos, de 1 a 5 balas, exatamente 1 com 5: de 5 + 5 × 1 = 10 a 5 + 5 × 4 = 25.
- **Exploração (álbum de 8 páginas, de 1 a 5 figurinhas, exatamente 1 página com 5 e exatamente 2 com 1):**
  `ex-menor` → 17; `ex-maior` → 27; `ex-qual-pode` (múltipla escolha 12, 16, 24, 28, 32) → "24"; `ex-estimar` (múltipla
  escolha: qual destes é 49 × 21?) → "1.029".
- **Variação:** `v-livros` 20 alunos, de 1 a 4 livros, exatamente 3 com 4 e 5 com 1: maior total → 53 [padrao,
  mudanca_de_contexto; generalizacao; muitos_problemas_uma_solucao]; `v-pelo-menos` 10 caixas de 3 a 8, exatamente 2 com
  8 e **pelo menos** 3 com 3: menor total → 40 [nao_padrao; contraste; um_problema_muitas_variacoes];
  `v-total-impossivel` caixas da âncora: qual total é impossível (45, 50, 55, 60, 62) → "62" [impossibilidade;
  contraste; um_problema_muitas_variacoes]; `v-total-maximo` caixas da âncora com total 60: quantos bombons tem cada uma
  das outras 5? → 7 [caso_limite; separacao; um_problema_muitas_variacoes]; `v-quantas-com-8` 10 caixas de 3 a 8,
  exatamente 3 com 3, menor total 41: quantas têm 8? → 1 [inversao; separacao; um_problema_muitas_variacoes];
  `v-n-caixas` n caixas (n ≥ 5) como na âncora: maior total → "25 + 7 × (n − 5)" [generalizacao; generalizacao;
  muitos_problemas_uma_solucao].
- **Síntese:** quadro "menor caso: tudo no mínimo permitido" e "maior caso: tudo no máximo permitido";
  `sv-8-caixas` 8 caixas de 2 a 6, exatamente 1 com 6: maior total → 41.
- **Saída:** `s-potes-menor` 12 potes de 2 a 9 balas, exatamente 4 com 9 e 2 com 2: menor total → 58; `s-potes-possivel`
  (múltipla escolha 52, 56, 70, 89, 94) → "70"; `s-31-vezes-29` (múltipla escolha) → "899".
- **Prática:** `p-gols` (base, múltipla escolha) 9 times, de 1 a 7 gols, exatamente 2 com 7 e 1 com 1: qual total pode ser
  (20, 26, 40, 52, 63) → "40"; `p-maior-conta` (variação) "use 1, 4, 6 e 9, cada um uma vez: primeiro mais segundo,
  menos terceiro, mais quarto; qual o maior resultado?" → 18; `p-kits` (extensão) "um kit tem 1 caderno, 2 lápis e 3
  borrachas; há 9 cadernos, 16 lápis e 20 borrachas; quantos kits completos?" → 6.
- **Erros previstos:** `e-condicao-mal-lida` (leitura: ignora "exatamente" ou lê "pelo menos" como "exatamente");
  `e-extremo-trocado` (estratégia: monta o maior caso onde pedia o menor, subtrai o número errado, usa o maior limite);
  `e-estimativa-como-resposta` (verificação: responde a estimativa redonda).
- **Referências:** `ref-obmep-2023-n1-q14` (OBMEP, Nível 1, 2023, fase 1, Q14; "Só a estrutura: quantidade por mês entre
  um mínimo e um máximo, com quantos meses têm exatamente o mínimo e o máximo; qual total é possível") → `p-gols`;
  `ref-canguru-2025-e-q2` (Canguru, Nível E, 2025, Q2; "Só a estrutura: quatro algarismos dados nas caixas de uma conta
  com somas e uma subtração; a ordem que dá o maior resultado") → `p-maior-conta`; `ref-canguru-2026-e-q2` (Canguru,
  Nível E, 2026, Q2; "Só a estrutura: montar caixas iguais com objetos de uma caixa grande; o objeto mais escasso limita")
  → `p-kits`. As três estão na amostra do tópico.
- **Quadro:** "Problema" (`q-ancora-1`, `q-ancora-2`, `q-inversa` "total 60 → as outras têm 7", `q-exemplo-2` "6
  sacos: de 10 a 25"); "Cercar" (`q-menor`, `q-maior`, `q-entre` "de 45 a 60: 16 totais", `q-estimar` "51 × 19: entre
  950 e 1.020 → 969"); "Variações" (`q-var-pelo-menos`, `q-var-impossivel`); "Síntese" (`q-sint-1`, `q-sint-2`). Não usar
  `≈` no quadro sem o teste de glifos passar.

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-fixas / r-5-vezes-4 / r-5-vezes-7 | num | 2·8 + 3·3, 5·4, 5·7 | 25 / 20 / 35 | conta | — |
| ex-menor | num | 8 páginas, 1 a 5; exatamente 1 com 5 e 2 com 1 | 17 | enumera as 5 restantes em 2..=4 (3^5) | 12 = 5 + 2 + 5·1 (e-condicao-mal-lida); 27 (e-extremo-trocado) |
| ex-maior | num | idem | 27 | idem, máximo | 32 = 5 + 2 + 5·5 (e-condicao-mal-lida); 17 (e-extremo-trocado) |
| ex-qual-pode | ME | idem | "24" | o conjunto enumerado é 17..=27; só a correta está nele | "12", "32" (e-condicao-mal-lida); "16", "28" (sem erro) |
| ex-estimar | ME | 49 × 21 | "1.029" | 49·21; está entre 49·20 e 50·21 e termina em 9; só a correta cumpre as duas coisas | "1.000" (e-estimativa-como-resposta); "929", "1.021", "1.129" (sem erro) |
| v-livros | num | 20 alunos, 1 a 4; exatamente 3 com 4 e 5 com 1 | 53 | enumera as 12 restantes em 2..=3 (2^12) | 65 = 17 + 12·4 (e-condicao-mal-lida) |
| v-pelo-menos | num | 10 caixas, 3 a 8; exatamente 2 com 8; ao menos 3 com 3 | 40 | enumera as 8 restantes em 3..=7 (5^8) com ao menos 3 iguais a 3 | 45 = como na âncora (e-condicao-mal-lida) |
| v-total-impossivel | ME | âncora | "62" | os totais possíveis da âncora (enumerados: 45..=60); só a correta fica fora | — |
| v-total-maximo | num | âncora, total 60 | 7 | toda distribuição enumerada com total 60 tem as 5 caixas com 7 | 4 (e-extremo-trocado) |
| v-quantas-com-8 | num | 10 caixas, 3 a 8; exatamente 3 com 3; menor total 41 | 1 | para k = 0..=7, menor total enumerado; só k = 1 dá 41 | — |
| v-n-caixas | ME | n caixas, âncora | "25 + 7 × (n − 5)" | closures contra o máximo enumerado para n = 5..=9; cada errada falha em algum n | "25 + 8 × (n − 5)" e "8 × n" (e-condicao-mal-lida); "25 + 4 × (n − 5)" (e-extremo-trocado); "7 × n" (sem erro) |
| sv-8-caixas | num | 8 caixas, 2 a 6; exatamente 1 com 6 | 41 | enumera as 7 restantes em 2..=5 | 48 = 8·6 (e-condicao-mal-lida) |
| s-potes-menor | num | 12 potes, 2 a 9; exatamente 4 com 9 e 2 com 2 | 58 | enumera as 6 restantes em 3..=8 | 52 = 40 + 6·2 (e-condicao-mal-lida) |
| s-potes-possivel | ME | idem | "70" | possíveis 58..=88 | "52", "94" = 40 + 6·9 (e-condicao-mal-lida); "56", "89" (sem erro) |
| s-31-vezes-29 | ME | 31 × 29 | "899" | 31·29; está entre 30·29 e 31·30 e termina em 9 | "900" (e-estimativa-como-resposta); "839", "891", "999" (sem erro) |
| p-gols | ME | 9 times, 1 a 7; exatamente 2 com 7 e 1 com 1 | "40" | possíveis 27..=51 | "63" = 9·7 (e-condicao-mal-lida); "20", "26", "52" (sem erro) |
| p-maior-conta | num | 1, 4, 6, 9 em a + b − c + d | 18 | máximo sobre as 24 permutações | 2 = 1 + 4 + 6 − 9 (e-extremo-trocado) |
| p-kits | num | precisa 1, 2, 3; tem 9, 16, 20 | 6 | maior k com k ≤ 9, 2k ≤ 16, 3k ≤ 20 (laço), igual a min(9, 8, 6) | 9 = o maior dos limites (e-extremo-trocado) |

Exposição conferida: "2 × 8 + 3 × 3 = 25", "25 + 5 × 4 = 45", "25 + 5 × 7 = 60", "16" (= 60 − 45 + 1, enumerado),
"50 × 19 = 950", "51 × 20 = 1.020", "969", "de 10 a 25" (segundo exemplo, enumerado).

### Aula 3 — `soma-dos-algarismos`: "Soma dos algarismos: o menor e o maior número"
- **topico:** "Sistema decimal e algarismos: soma dos algarismos".
- **plano:** central: para o menor número com uma soma de algarismos dada, use o menor número de algarismos e ponha os 9
  no fim; para o maior com uma quantidade fixa de algarismos, ponha os 9 no começo. Difícil: menos algarismos dão um número
  menor; quem decide a comparação é o 1º algarismo, que não pode ser 0. Chave: dividir a soma por 9: o quociente diz
  quantos 9 e o resto vai na frente (25 = 2 × 9 + 7 → 799). Pré-requisito: valor posicional, comparar números, divisão
  com resto.
- **Revisão:** `r-7-9-9` 7 + 9 + 9 = 25; `r-quantos-9` "quantas vezes o 9 cabe em 25?" = 2; `r-resto` resto de 25 ÷ 9
  = 7.
- **Âncora:** qual é o menor número cuja soma dos algarismos é 25?
- **Exposição:** quantos algarismos: dois somam no máximo 18 < 25, então são 3. Primeiro algarismo o menor possível:
  25 − 18 = 7, então 799. Pela divisão: 25 = 2 × 9 + 7, o resto na frente e dois 9 atrás. Conferindo pela lista: com 1º
  algarismo de 1 a 6, no máximo 6 + 9 + 9 = 24; com 7, só 799. **Incógnita variada (o outro extremo):** maior de 3
  algarismos com soma 25: 997; menor de 4 algarismos: 1.699. **Segundo exemplo:** soma 20 → menor 299 e maior de 3
  algarismos 992.
- **Exploração (soma 22):** `ex-quantos` → 3; `ex-menor` → 499; `ex-maior` (3 algarismos) → 994; `ex-inversa` "o menor
  número com uma certa soma é 599; qual a soma?" → 23.
- **Variação:** `v-soma-30` (múltipla escolha) → "3.999" [padrao; separacao; um_problema_muitas_variacoes];
  `v-diferentes` menor com soma 25 e algarismos todos diferentes (múltipla escolha) → "1.789" [nao_padrao; separacao;
  um_problema_muitas_variacoes]; `v-maior-com-soma-menor` "qual par mostra que um número maior pode ter soma dos
  algarismos menor?" → "200 e 199" [contraexemplo; contraste; um_problema_muitas_variacoes]; `v-soma-18` → 99 (resto 0:
  nada de zero na frente) [caso_limite; contraste; um_problema_muitas_variacoes]; `v-de-993` "993 é o maior de 3
  algarismos com sua soma; qual o menor número com a mesma soma?" → 399 [inversao; separacao;
  um_problema_muitas_variacoes]; `v-regra` "para S = 9 × q + r, com r de 1 a 8, o menor número com soma S é" → "r
  seguido de q noves" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "menor: poucos algarismos, 9 no fim" e "maior: 9 no começo"; `sv-maior-4-algarismos` (múltipla
  escolha) maior de 4 algarismos com soma 30 → "9.993".
- **Saída:** `s-soma-26` → 899; `s-maior-17` (múltipla escolha) maior de 3 algarismos com soma 17 → "980"; `s-soma-27` →
  999.
- **Prática:** `p-depois-de-2030` (base, múltipla escolha) menor número maior que 2.030 com soma 16 → "2.059";
  `p-ate-2026` (variação) maior soma dos algarismos entre 1 e 2.026 → 28; `p-quantos-25` (extensão) quantos números de 3
  algarismos têm soma 25 → 6.
- **Erros previstos:** `e-esquece-o-resto` (execução: 22 ÷ 9 dá 2 noves e esquece o resto); `e-ordem-das-casas`
  (conceito: põe os 9 do lado errado); `e-algarismos-demais` (estratégia: usa mais algarismos que o necessário).
- **Referências:** `ref-obm-2024-n1-q1` (OBM, Nível 1, 2024, Q1; "Só a estrutura: soma dos algarismos de um número com
  uma condição; o menor número acima de um dado com a propriedade") → `p-depois-de-2030`; `ref-obm-2026-n1-q2` (OBM,
  Nível 1, 2026, Q2; "Só a estrutura: a maior soma dos algarismos de um número até um limite") → `p-ate-2026`;
  `ref-obm-2022-n1-q2` (OBM, Nível 1, 2022, Q2; "Só a estrutura: números de 3 algarismos com uma condição sobre os
  algarismos; existência e os maiores") → `p-quantos-25`. As três estão na amostra do tópico.
- **Quadro:** "Problema" (`q-ancora-1`, `q-ancora-2` 799, `q-maior` 997, `q-exemplo-2` 299 e 992); "Menor número"
  (`q-quantos`, `q-primeiro`, `q-divisao`, `q-lista`); "Variações" (`q-var-diferentes` 1.789, `q-var-resto-zero` 99);
  "Síntese" (`q-sint-1`, `q-sint-2`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-7-9-9 / r-quantos-9 / r-resto | num | 25 e 9 | 25 / 2 / 7 | conta e `divmod` | — |
| ex-quantos | num | soma 22 | 3 | algarismos do menor número com soma 22 (força bruta) | 2 = 22 ÷ 9 sem o resto (e-esquece-o-resto) |
| ex-menor | num | soma 22 | 499 | força bruta (1º n com soma 22) e pela divisão (22 = 2·9 + 4) | 994 (e-ordem-das-casas); 1399 = menor de 4 algarismos (e-algarismos-demais) |
| ex-maior | num | soma 22, 3 algarismos | 994 | força bruta de 999 para baixo | 499 (e-ordem-das-casas) |
| ex-inversa | num | 599 | 23 | soma(599); e 599 é o menor com soma 23 (força bruta) | — |
| v-soma-30 | ME | soma 30 | "3.999" | força bruta | "9.993" (e-ordem-das-casas); "399", "6.699", "39.999" (sem erro) |
| v-diferentes | ME | soma 25, algarismos distintos | "1.789" | força bruta com filtro de distintos | "9.871" (e-ordem-das-casas); "799", "1.699", "789" (sem erro) |
| v-maior-com-soma-menor | ME | pares | "200 e 199" | para cada par (a, b): a > b e soma(a) < soma(b) só no correto | "199 e 99", "300 e 30", "91 e 19", "55 e 46" |
| v-soma-18 | num | soma 18 | 99 | força bruta | 189 (e-algarismos-demais); 990 (e-ordem-das-casas) |
| v-de-993 | num | 993 | 399 | soma(993) = 21; 993 é o maior de 3 algarismos com 21 e 399 é o menor com 21 (força bruta) | — |
| v-regra | ME | S = 9q + r | "r seguido de q noves" | closures (q, r) → número contra a força bruta para S de 1 a 44, S não múltiplo de 9; cada errada falha em algum S | "q noves seguidos de r" (e-ordem-das-casas); "q seguido de r", "r seguido de q", "q noves" (sem erro) |
| sv-maior-4-algarismos | ME | soma 30, 4 algarismos | "9.993" | força bruta de 9999 para baixo | "3.999" (e-ordem-das-casas); "9.930", "9.990", "8.994" (sem erro) |
| s-soma-26 | num | soma 26 | 899 | força bruta | 998 (e-ordem-das-casas) |
| s-maior-17 | ME | soma 17, 3 algarismos | "980" | força bruta | "89" (e-ordem-das-casas: dá o menor); "971", "962", "908" (sem erro) |
| s-soma-27 | num | soma 27 | 999 | força bruta | — |
| p-depois-de-2030 | ME | > 2030, soma 16 | "2.059" | 1º n > 2030 com soma 16 | "2.068", "2.095", "2.149", "2.036" (sem erro) |
| p-ate-2026 | num | 1..=2026 | 28 | máximo das somas | 36 = 9 + 9 + 9 + 9 (sem erro) |
| p-quantos-25 | num | 3 algarismos, soma 25 | 6 | conta de 100 a 999 | 3 (sem erro) |

A força bruta usa uma tabela de somas dos algarismos de 0 a 99.999, calculada uma vez no módulo (S ≤ 44 cabe em 5
algarismos). Exposição conferida: "25 − 18 = 7", "25 = 2 × 9 + 7", "799", "6 + 9 + 9 = 24", "997", "1.699", "299",
"992".

### Aula 4 — `contas-armadas`: "Contas armadas com algarismos escondidos"
- **topico:** "Sistema decimal e algarismos: contas armadas com letras".
- **plano:** central: numa conta armada com algarismos escondidos, vá coluna por coluna e use o vai-um; um número de dois
  algarismos B C vale 10 × B + C. Difícil: lembrar do vai-um que entra em cada coluna e do que sai dela; numa soma de duas
  parcelas ele é no máximo 1. Chave: o algarismo a mais do resultado só pode ser o vai-um, e B C + C B = 11 × (B + C).
  Pré-requisito: armar soma e subtração com vai-um e empréstimo; dezena e unidade.
- **Letras:** só consoantes e, nos textos falados, separadas por espaço ("B C + C B = D B D", "4 B + C 6 = 103"). No
  quadro fica a forma compacta. "Letras diferentes são algarismos diferentes" vai escrito no enunciado sempre que valer.
  O teste confere que as contas de algarismos escondidos têm a mesma solução única com e sem essa condição.
- **Revisão:** `r-8-mais-7` = 15; `r-1-6-9` 1 + 6 + 9 = 16; `r-quarenta-e-sete` 10 × 4 + 7 = 47.
- **Âncora:** na conta B C + C B = D B D, letras diferentes são algarismos diferentes. Quais são os números?
- **Exposição:** pela maior ordem: duas parcelas de 2 algarismos dão menos de 200, então D = 1. Unidades: C + B termina
  em 1, então C + B = 11 e vai 1. Dezenas: B + C + 1 = 12, escreve 2 (B = 2) e vai 1 (D = 1), então C = 9: 29 + 92 =
  121. Valor posicional: B C + C B = 11 × (B + C) = 121, então B + C = 11. **Incógnita variada:** conferir pela conta
  inversa: 121 − 92 = 29. **Segundo exemplo:** 6 B + C 7 = 145: B + 7 termina em 5, então B = 8 e vai 1; 6 + C + 1 = 14,
  então C = 7: 68 + 77 = 145. Uma fala manda armar a conta no rascunho.
- **Exploração (4 B + C 6 = 103):** `ex-unidades` B → 7; `ex-dezenas` C → 5; `ex-valor` (múltipla escolha) "B C + C B =
  154; quanto é B + C?" → "14"; `ex-inversa` "um número somado com 38 dá 105; qual é?" → 67.
- **Variação:** `v-5b-c8` 5 B + C 8 = 121, C → 6 [padrao; separacao; um_problema_muitas_variacoes]; `v-subtracao`
  7 B − C 6 = 29, C → 4 [nao_padrao; separacao; um_problema_muitas_variacoes]; `v-150` B C + C B = 150 (múltipla
  escolha) → "Nenhum: não existem algarismos assim" [impossibilidade; contraste; um_problema_muitas_variacoes];
  `v-maior-soma` maior B C + C B com B ≠ C → 187 [caso_limite; contraste; um_problema_muitas_variacoes]; `v-de-13` "B +
  C = 13; quanto dá B C + C B?" → 143 [inversao; separacao; um_problema_muitas_variacoes]; `v-sempre-11` "para
  quaisquer B e C, B C + C B é igual a" → "11 × (B + C)" [generalizacao; generalizacao; muitos_problemas_uma_solucao].
- **Síntese:** quadro "BC = 10 × B + C" e "vai-um: no máximo 1 com duas parcelas"; `sv-176` "B C + C B = 176; quanto é
  B + C?" → 16.
- **Saída:** `s-3b-c4` 3 B + C 4 = 81, B → 7; `s-143` (múltipla escolha) "B C + C B = 143 e C = 4; qual é o número B
  C?" → "94"; `s-mais-58` "um número somado com 58 dá 123" → 65.
- **Prática:** `p-cartoes` (base) "três números somam 150; uma mancha apagou três algarismos e ficou 3 B, C 5 e D 2;
  quanto é B + C + D?" → 14; `p-cinco-letras` (variação) "B C D + F G = 1.040, letras diferentes são algarismos
  diferentes e nenhum é zero; quanto é B + C + D + F + G?" → 32; `p-divisao` (extensão) "use 1, 3, 5, 7 e 9, cada um uma
  vez: dois formam o dividendo, dois o divisor e um o quociente de uma divisão exata; qual é o quociente?" → 3.
- **Erros previstos:** `e-esquece-vai-um` (execução: esquece o vai-um ou o empréstimo); `e-subtrai-ao-contrario`
  (execução: em cada coluna faz o maior menos o menor, sem emprestar); `e-valor-da-casa` (conceito: lê B C como B + C);
  `e-desfaz-errado` (estratégia: desfaz a soma somando); `e-ignora-condicao` (leitura: esquece que letras diferentes são
  algarismos diferentes).
- **Referências:** `ref-obmep-2025-n1-q14` (OBMEP, Nível 1, 2025, fase 1, Q14; "Só a estrutura: soma armada com letras,
  algarismos distintos e não nulos; pede a soma das letras") → `p-cinco-letras`; `ref-canguru-2024-e-q17` (Canguru,
  Nível E, 2024, Q17; "Só a estrutura: três números com algarismos apagados e a soma conhecida; pede a soma dos apagados")
  → `p-cartoes`; `ref-obmep-2024-n1-q10` (OBMEP, Nível 1, 2024, fase 1, Q10; "Só a estrutura: cinco algarismos
  distribuídos numa divisão exata de um número de dois algarismos por outro; pede o quociente") → `p-divisao`. As duas
  primeiras estão na amostra do tópico; a terceira, na de `operacoes-e-calculo-esperto`.
- **Quadro:** "Problema" (`q-ancora-1` "BC + CB = DBD", `q-ancora-2` "letras diferentes, algarismos diferentes",
  `q-conferir` "121 − 92 = 29", `q-exemplo-2` "6B + C7 = 145: B = 8, C = 7"); "Coluna por coluna" (`q-maior-ordem`
  "menos de 200: D = 1", `q-unidades` "C + B = 11, vai 1", `q-dezenas` "11 + 1 = 12: B = 2, C = 9", `q-valor` "BC + CB
  = 11 × (B + C)"); "Variações" (`q-var-emprestimo` "o empréstimo é o vai-um da subtração", `q-var-impossivel` "150
  não é múltiplo de 11"); "Síntese" (`q-sint-1`, `q-sint-2`).

| Pergunta | Tipo | Dados | Gabarito | Como o teste recalcula | Distratores e erros |
|---|---|---|---|---|---|
| r-8-mais-7 / r-1-6-9 / r-quarenta-e-sete | num | — | 15 / 16 / 47 | conta | — |
| ex-unidades | num | 4B + C6 = 103 | 7 | enumera B em 0..=9 e C em 1..=9: solução única (7, 5), com e sem algarismos distintos | 3 = 6 − 3 (e-subtrai-ao-contrario) |
| ex-dezenas | num | idem | 5 | idem | 6 = 10 − 4, sem o vai-um (e-esquece-vai-um) |
| ex-valor | ME | BC + CB = 154 | "14" | enumera B, C em 1..=9: toda solução tem B + C = 14 | "77" = 154 ÷ 2 (e-valor-da-casa); "10", "15", "7" (sem erro) |
| ex-inversa | num | n + 38 = 105 | 67 | busca n | 143 = 105 + 38 (e-desfaz-errado); 133 = `sem_emprestar(105, 38)` (e-subtrai-ao-contrario) |
| v-5b-c8 | num | 5B + C8 = 121 | 6 | solução única (3, 6) | 7 = 12 − 5, sem o vai-um (e-esquece-vai-um) |
| v-subtracao | num | 7B − C6 = 29 | 4 | solução única (5, 4) | 5 = 7 − 2, sem o empréstimo (e-esquece-vai-um) |
| v-150 | ME | BC + CB = 150 | "Nenhum: …" | nenhuma solução em 1..=9; 150 % 11 ≠ 0 | "75" (e-valor-da-casa); "15", "6", "14" (sem erro) |
| v-maior-soma | num | B ≠ C | 187 | máximo enumerado | 198 = 99 + 99 (e-ignora-condicao) |
| v-de-13 | num | B + C = 13 | 143 | todo par com B + C = 13 dá 143 | 26 = 2·13 (e-valor-da-casa) |
| v-sempre-11 | ME | BC + CB | "11 × (B + C)" | closures para B, C em 1..=9; cada errada falha em algum par | "2 × (B + C)" (e-valor-da-casa); "10 × (B + C)", "11 × B + C", "B × C + C × B" (sem erro) |
| sv-176 | num | BC + CB = 176 | 16 | toda solução tem B + C = 16 | 88 = 176 ÷ 2 (e-valor-da-casa) |
| s-3b-c4 | num | 3B + C4 = 81 | 7 | solução única (7, 4) | 3 = 4 − 1 (e-subtrai-ao-contrario) |
| s-143 | ME | BC + CB = 143, C = 4 | "94" | enumeração | "49", "13", "71", "104" (sem erro) |
| s-mais-58 | num | n + 58 = 123 | 65 | busca | 181 = 123 + 58 (e-desfaz-errado); 135 = `sem_emprestar(123, 58)` (e-subtrai-ao-contrario) |
| p-cartoes | num | 3B + C5 + D2 = 150 | 14 | enumera B em 0..=9 e C, D em 1..=9: B + C + D é sempre 14 (com e sem distintos) | 15: na coluna das dezenas, sem o vai-um (e-esquece-vai-um) |
| p-cinco-letras | num | BCD + FG = 1040, distintos, 1..=9 | 32 | permutações: 12 soluções, todas com soma 32 | 33: C + F = 14, sem o vai-um (e-esquece-vai-um); 23 (sem erro) |
| p-divisao | num | {1, 3, 5, 7, 9} | 3 | 120 permutações: só 57 ÷ 19 = 3 | — |

`sem_emprestar(a, b)` fica no módulo da aula: em cada coluna, |algarismo de a − algarismo de b|. Exposição conferida:
"29 + 92 = 121", "C + B = 11", "11 + 1 = 12", "121 − 92 = 29", "68 + 77 = 145", "6 + 7 + 1 = 14". O teste também
confere que nenhum texto falado desta aula tem um par de letras coladas (regra genérica) e que o `texto_falado` de
"B C + C B = D B D" é "bê cê mais cê bê é igual a dê bê dê".

## Paralelismo
**Sequencial**, num worktree só (`../Olimpic-wt/aulas-numeros`, branch `feat/aulas-numeros`). Os passos 7 a 10 dependem
dos auxiliares (passo 3) e do teste genérico (passo 4). O passo 5 depende de `aulas_da_pasta` (passo 1). Os passos de
infraestrutura mexem em arquivos que os outros blocos vão só usar. Este bloco tem de ser mergeado **antes** de qualquer
outro bloco começar (`aulas-lotes.md`, "Paralelismo e ordem").

## Ordem de merge
feat/aulas-numeros

## Aceite verificável
Comandos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo run -q -p olimpic-core --bin validar-aula -- aulas` → 5 linhas `ok:` (calculo-esperto, contas-armadas,
      estimativa-e-limites, galinhas-e-coelhos, soma-dos-algarismos), as 4 novas com "(6 etapas, … passos, 20 perguntas)";
      saída 0.
- [ ] `cargo test -p olimpic-core --test aulas_numeros` → 20 testes passam (5 por aula).
- [ ] `cargo test -p olimpic-core --test aulas_do_curso` → 11 testes passam (9 regras, `cada_regra_acusa_o_defeito` e
      `auxiliares_de_numero`), sobre as 5 aulas.
- [ ] `cargo test -p olimpic-core --test aula_piloto` → 9 testes passam; `grep -c "fn confere_gabarito\|fn numero_do_texto\|fn perguntas_por_id" crates/olimpic-core/tests/aula_piloto.rs` → 0.
- [ ] `cargo test -p olimpic-core --test curriculo` → passa, com `bin_doc_mapa_curricular_progresso` e
      `bin_doc_mapa_curricular_argumento_desconhecido`.
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular -- --progresso` → linha
      `| 1. Números e algarismos (\`aulas-numeros\`) | 4 | 4 | \`calculo-esperto\`, \`estimativa-e-limites\`, \`soma-dos-algarismos\`, \`contas-armadas\` |`
      e `| **Total** | 50 | 5 | |`.
- [ ] `grep -c "Aulas feitas" docs/mapa-curricular.md` → 0.
- [ ] `cargo test -p olimpic-app` → passa, com `textos_da_legenda_das_aulas_cabem`,
      `quadro_final_de_cada_aula_cabe_nas_regioes` e `fontes_tem_glifo_de_todo_texto_das_aulas` percorrendo 5 aulas.
- [ ] `grep -rn "jsons_da_pasta" crates/olimpic-core/src/bin/validar-aula.rs` → só o uso (`aula::jsons_da_pasta`), sem `fn`.
- [ ] `git diff main --stat -- crates/olimpic-core/src/catalogo.rs` → só a constante `PASTA_AULAS` e o teste dela
      (`AULA_EM_USO_JSON` continua sendo a piloto).
- [ ] `bash scripts/check.sh` passa (portão completo).
- [ ] Crítico (`conteudo`): toda conta das 4 tabelas confere; as 9 referências (3 por aula nas aulas 1 a 3 e 3 na aula 4)
      são as questões citadas e a `observacao` bate com a estrutura delas; nenhum enunciado copia a prova (comparar,
      por exemplo, `estimativa-e-limites` com a OBMEP 2023 F1 Q14 e `contas-armadas` com a OBMEP 2025 F1 Q14).

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| A piloto falha em alguma regra nova do teste genérico (sigla, prefixo "Só a estrutura:", fala longa) | baixa | Conferido no plano: as referências da piloto começam com o prefixo, as falas têm até 100 caracteres e as siglas são OBMEP e OBM. Se falhar, ajustar a lista, nunca o texto da piloto |
| `#[path]` em `tests/aulas_numeros/main.rs` não acha `comum/aulas.rs` | baixa | Um `mod.rs` carregado por `#[path]` resolve os filhos na pasta dele (`tests/comum/`); se não der, `#[path = "../comum/aulas.rs"] mod aulas;` dentro de `comum` |
| Entrada do quadro longa demais nas resoluções de referência | média | O teste de tela pega; encurtar o texto (os números ficam) |
| Teste de tela fica lento com mais aulas | baixa | Medir o tempo do `cargo test -p olimpic-app` antes e depois e anotar no commit; ressalva se passar de 2 min |
| Distrator "sem erro" coincide com o gabarito em outra leitura | baixa | `confere_distratores` e a força bruta de cada aula |
| Voz lê mal "B C" ou "4 B" | baixa | Asserção explícita de `texto_falado` na aula 4; regra genérica de letras coladas |
| A remoção da coluna "Aulas feitas" desagrada ao usuário | baixa | `--progresso` mostra o mesmo dado; a alternativa (blocos em sequência) está em `aulas-lotes.md` |

## Ressalvas pendentes afetadas
- **Resolve** `metodos-antes-das-questoes` D10: a revisão de `aula_piloto.rs` passa a usar `CABECAS` e `PATAS`.
- Nenhuma outra é resolvida nem piorada. `fala-fluida` D7 continua aberta, e `voz.rs` só ganha o `pub` de `tirar_milhar`.

## Registro da execução

- Contagens reais (D8 de `out/critic/aulas-numeros-1.json`): `aulas_numeros` tem **24** testes e `aulas_do_curso` **12**
  (extras legítimos: `letras_na_voz`, `sem_emprestar_e_a_subtracao_ao_contrario`,
  `a_condicao_de_algarismos_diferentes_nao_muda_a_solucao`, `tabela_de_somas_confere`,
  `permutacoes_enumera_todas_sem_repetir`); as rodadas de correção podem mudar esses números.
