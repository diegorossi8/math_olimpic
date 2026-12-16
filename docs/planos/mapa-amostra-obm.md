# Plano: mapa-amostra-obm

**Item do roadmap:** 12 — Banco de problemas e simulados, onda 9 de `docs/planos/banco-lotes-2.md` ("Disponibilidade"):
ampliar a amostra da OBM Nível 1 no mapa curricular com edições anteriores a 2022, para o `banco-obm-2` ter 5
referências livres (hoje há 3).
**Tipo de entrega:** dados (rubrica `dados` de `docs/critic.md`)   **Data:** 2026-12-08

## Verificação feita pelo planejador (2026-12-08)
A OBM **teve** Nível 1 no mesmo formato antes de 2022. Na página
`https://www.obm.org.br/como-se-preparar/provas-e-gabaritos/` há um PDF do Nível 1 por ano, e os de 2018 a 2021 foram
baixados e lidos (texto com `pdftotext`):

| Ano | URL do PDF | Cabeçalho | Problemas |
|---|---|---|---|
| 2018 | `https://www.obm.org.br/content/uploads/2018/11/Prova_Nivel_1.pdf` | "40ª Olimpíada Brasileira de Matemática – Fase Única – Nível 1 (6º ou 7º ano)" | 5, discursivos, com itens |
| 2019 | `https://www.obm.org.br/content/uploads/2019/11/Prova_Nivel_1_OBM_2019.pdf` | "41ª Olimpíada Brasileira de Matemática – Fase Única - Nível 1 (6º e 7º ano)" | 5 |
| 2020 | `https://www.obm.org.br/content/uploads/2021/03/OBM_2020_Nivel1.pdf` | "42ª Olimpíada Brasileira de Matemática – Fase Única – Nível 1 (6º ou 7º ano)" | 5 |
| 2021 | `https://www.obm.org.br/content/uploads/2022/02/obm2021_nivel1.pdf` | "43ª Olimpíada Brasileira de Matemática – Nível 1 (6º ou 7º ano) – Primeiro dia", com link para enviar as soluções | 5 |

- 2021 diz "Primeiro dia", como o arquivo de 2024 que já está na amostra (`OBM2024_N1_Dia_1.pdf`); a página só tem
  este PDF do Nível 1 em 2021, com os 5 problemas da prova. Entra.
- **Ficam de fora:** 2017 (`Prova_Nivel_1_OBM_2017.pdf`, cabeçalho "39ª OBM – 3ª Fase – Nível 1") e as edições até 2016,
  em que a prova discursiva do Nível 1 era a 2ª ou a 3ª fase de uma olimpíada com várias fases. O plano comum pede o
  formato de hoje (fase única, problemas discursivos).
- Nenhuma questão da OBM de 2018 a 2021 é referência de aula ou do banco (conferido em 2026-12-08 nas referências de
  `aulas/*.json` e `banco/*.json`). Com as 4 edições, a OBM passa de **25** para **45** questões na amostra e de **3**
  para **23** livres (as 20 novas e 2022 Q1, 2025 Q5, 2026 Q5).

Não há **DECISÃO DO USUÁRIO**: a saída "reaproveitar questões de aulas ou fechar com um simulado da OBM" do plano comum
não é necessária.

## Objetivo
`curriculo/mapa-curricular.json` passa a ter as edições de 2018, 2019, 2020 e 2021 da OBM Nível 1 (4 fontes, 20
questões classificadas, cada uma com um tópico principal); os pesos da OBM passam a ser medidos em 45 questões e o
`banco-obm-2` (onda 10) escolhe as duas referências que faltam entre 20 questões novas e livres.

## Fora do escopo
- Código em `crates/olimpic-core/src/` (o validador, os pesos e o gerador do doc já tratam qualquer número de fontes),
  `crates/olimpic-app/`, `aulas/`, `banco/`, `tests/comum/`, `tests/banco_*`.
- Outras provas (OBMEP, Canguru, OPM): a ampliação delas fica para uma 3ª rodada (plano comum).
- Mudar tópicos, blocos, pré-requisitos, `aulas_previstas` ou evidências. Os pesos mudam (são medidos), a taxonomia
  não.
- Mexer na distribuição dos lotes: a ficha `docs/planos/banco-obm-2.md` (onda 10) recalcula a união com o `obm-1` sobre
  as 45 questões e escolhe as 2 referências novas.
- O comentário de `crates/olimpic-core/tests/banco_obm_1/main.rs:27` ("as 25 questões da OBM N1 na amostra") descreve
  como o `obm-1` foi distribuído e continua verdadeiro; não se toca (arquivo de outro lote).
- A ressalva `mapa-curricular` D9 (mensagem de edição repetida sem a fase, em `curriculo/validar.rs`): é código.

## Peças reaproveitadas
| O quê | Onde | Como será usado |
|---|---|---|
| Formato de `fontes[]` e `classificacao[]` e o validador (`prova-invalida`, `classificacao-incompleta`, `id-duplicado`) | `crates/olimpic-core/src/curriculo/{tipos.rs,validar.rs}` | Valida as 4 fontes e as 20 entradas; `mapa_do_repositorio_e_valido` falha se faltar uma questão de uma fonte |
| Gerador do bloco de tabelas | binário `doc-mapa-curricular` (`src/curriculo/doc.rs`) | Regenera o bloco entre as marcas de `docs/mapa-curricular.md`; nenhum número escrito à mão |
| Testes do mapa | `crates/olimpic-core/tests/curriculo.rs` (`amostra_tem_as_edicoes_do_plano`, `doc_do_mapa_em_dia`) | O primeiro passa a exigir 29 fontes e as 9 edições da OBM; o segundo prova que o doc foi regenerado |
| Fontes da OBM já no mapa (`obm-2022` … `obm-2026`) | `curriculo/mapa-curricular.json` | Molde exato das 4 novas (campos, `observacao`, ordem) |
| Critérios de classificação e tabela de casos ambíguos | `docs/mapa-curricular.md`, "Critérios de classificação" | Regras 1 a 5 para escolher o tópico; os casos com dois candidatos entram na tabela |

## Arquivos (lista fechada)
- `curriculo/mapa-curricular.json` (4 fontes e 20 entradas de classificação; edição à mão, sem reformatar nem
  reserializar o arquivo).
- `docs/mapa-curricular.md` (texto do levantamento, tabela de casos ambíguos e o bloco gerado).
- `crates/olimpic-core/tests/curriculo.rs` (só `amostra_tem_as_edicoes_do_plano`).

## Classificação proposta (o executor confere cada uma no PDF)
Tópico pela ideia decisiva da solução (critérios 1 e 2 do doc). O executor lê cada problema no PDF, inclusive as
figuras (`pdftoppm -r 80 -png`), e pode trocar o tópico de uma linha só com o motivo no commit e na tabela de casos
ambíguos.

| Fonte | Q | Tópico | Por quê (estrutura, sem enunciado) | Ambíguo com |
|---|---|---|---|---|
| `obm-2018` | 1 | `perimetro-e-area` | quadrado montado com 4 retângulos iguais e um quadrado no meio; o perímetro do retângulo dá o lado do quadrado grande | `areas-por-decomposicao` |
| `obm-2018` | 2 | `divisao-e-restos` | sequência em que cada termo é o resto da divisão por 9 do produto dos dois anteriores; termos distantes pelo ciclo | — |
| `obm-2018` | 3 | `maximos-e-minimos` | corrente de elos cortada para pagar um elo por dia com troco; menor número de cortes, com construção e prova | `sistema-decimal-e-algarismos` |
| `obm-2018` | 4 | `principio-multiplicativo` | passes de bola entre 4 crianças que voltam à primeira depois de n passes | `contagem-por-casos-e-conjuntos` |
| `obm-2018` | 5 | `visao-espacial` | cubo n × n × n que se pinta camada a camada a partir de um vértice; quantos cubinhos recebem cada número | `contagem-por-listagem`, `padroes-e-sequencias` |
| `obm-2019` | 1 | `operacoes-e-calculo-esperto` | soma de três potências de 2 com total dado; casos | `logica-e-deducao` |
| `obm-2019` | 2 | `principio-multiplicativo` | fichas de três cores em casas de um tabuleiro; contagens com e sem restrição de vizinhança | `contagem-por-casos-e-conjuntos` |
| `obm-2019` | 3 | `padroes-e-sequencias` | números em espiral por camadas num quadriculado; último número de uma camada e posição de um número grande | — |
| `obm-2019` | 4 | `equacoes-e-balancas` | números de 0 a 10 em barras que se cruzam com somas iguais; valores possíveis de uma soma | — |
| `obm-2019` | 5 | `perimetro-e-area` | retângulos e quadrados com vértices na malha e um número dado de pontos no interior | `multiplos-e-divisores` |
| `obm-2020` | 1 | `areas-por-decomposicao` | retângulo dividido em três triângulos; áreas por partes e um novo retângulo sobre a diagonal | — |
| `obm-2020` | 2 | `visao-espacial` | dado que rola sobre um tabuleiro de casas; faces visíveis no fim | — |
| `obm-2020` | 3 | `divisao-e-restos` | soma dos algarismos de uma dízima periódica; quantas casas para atingir um total, pelo ciclo | `decimais` |
| `obm-2020` | 4 | `primos-e-fatoracao` | lista de primos com lacunas e números cujos pares de algarismos vizinhos são primos | `logica-e-deducao` |
| `obm-2020` | 5 | `paridade` | reta que corta lados de um polígono simples; quantos lados uma reta pode cortar | — |
| `obm-2021` | 1 | `sistema-decimal-e-algarismos` | números cuja soma dos algarismos é um quadrado perfeito; o menor acima de um valor e o maior sem algarismo repetido | — |
| `obm-2021` | 2 | `multiplos-e-divisores` | triplas em que cada número divide o seguinte, com soma limitada | `contagem-por-listagem` |
| `obm-2021` | 3 | `perimetro-e-area` | dois terrenos de mesma área com um muro na frente; perímetros, área de uma faixa e divisão em áreas iguais | — |
| `obm-2021` | 4 | `primos-e-fatoracao` | armários trocados por alunos que dobram o número; os abertos no fim pela fatoração | `paridade` |
| `obm-2021` | 5 | `maximos-e-minimos` | menor número de teclas para testar todas as senhas de um cofre, com exemplo e prova | `contagem-por-casos-e-conjuntos` |

Resultado esperado na coluna da OBM (45 questões): `sistema-decimal-e-algarismos` 5; `maximos-e-minimos` 4;
`perimetro-e-area` 4; `visao-espacial`, `figuras-e-angulos`, `torneios-e-pontuacao`, `contagem-por-listagem`,
`primos-e-fatoracao`, `multiplos-e-divisores` 3 cada; `areas-por-decomposicao`, `paridade`, `divisao-e-restos`,
`principio-multiplicativo` 2 cada; `galinhas-e-coelhos`, `quebra-cabecas-visuais`, `jogos-e-estrategias`,
`operacoes-e-calculo-esperto`, `padroes-e-sequencias`, `equacoes-e-balancas` 1 cada. Se o executor trocar um tópico, a
contagem muda junto e o commit diz qual.

## Passos
1. **Fontes e classificação no JSON** — arquivo: `curriculo/mapa-curricular.json`.
   - Em `fontes[]`, **antes** de `obm-2022` (ordem por ano), 4 objetos no molde de `obm-2022` (mesmos campos, mesma
     indentação): `id` `obm-2018` … `obm-2021`, `prova` `"OBM"`, `nivel` `"Nível 1"`, `ano`, `questoes` 5, `acesso`
     `"publico"`, `onde` = a URL da tabela "Verificação", `observacao`: 2018 e 2020 `"Fase única, Nível 1 (6º ou 7º
     ano); página https://www.obm.org.br/como-se-preparar/provas-e-gabaritos/"`; 2019 o mesmo com "(6º e 7º ano)", como
     no cabeçalho; 2021 `"Nível 1 (6º ou 7º ano), prova única de 5 problemas; o cabeçalho diz \"Primeiro dia\", como o
     arquivo de 2024; página https://www.obm.org.br/como-se-preparar/provas-e-gabaritos/"`. Sem `fase` (como as
     outras da OBM).
   - Em `classificacao[]`, **antes** da linha `{"fonte": "obm-2022", "questao": 1, …}`, as 20 linhas da tabela acima, no
     formato de uma linha por questão (`{"fonte": "obm-2018", "questao": 1, "topico": "perimetro-e-area"},`), em ordem de
     fonte e questão.
   - Teste: `cargo test -p olimpic-core --test curriculo mapa_do_repositorio_e_valido` → passa (com as fontes e sem as
     20 linhas, falha com `classificacao-incompleta`; com uma fonte repetida, `prova-invalida`).
2. **Teste das edições** — arquivo: `crates/olimpic-core/tests/curriculo.rs`, só `amostra_tem_as_edicoes_do_plano`:
   `fontes.len()` 25 → 29; `obm.len()` 5 → 9; anos da OBM `[2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026]`; o
   resto (OBMEP, OPM, Canguru, 5 arquivos do usuário, `fase` vazia e 5 questões na OBM) fica igual.
   - Teste: `cargo test -p olimpic-core --test curriculo` → 17 passed (o mesmo número de hoje). Sem o passo 1, o teste
     acusa 25 ≠ 29.
3. **Doc do mapa** — arquivo: `docs/mapa-curricular.md`.
   - Bloco gerado: `source scripts/cargo-env.sh && cargo run -q -p olimpic-core --bin doc-mapa-curricular` e troca de tudo
     entre `<!-- início do bloco gerado … -->` e `<!-- fim do bloco gerado -->` (inclusive as marcas) pela saída, sem
     editar número à mão. O teste `doc_do_mapa_em_dia` prova que bateu.
   - Texto feito à mão (fora do bloco):
     - "Como foi levantado": "25 edições de prova, 5 de cada prova-alvo" → 29 edições, 5 de cada prova-alvo e 9 da OBM,
       com uma frase: "a OBM foi ampliada em 2026-12-08 com 2018 a 2021, para o banco de simulados ter questões ainda não
       usadas em aulas".
     - Tabela de edições: linha da OBM com "2018 a 2026 (9 edições)".
     - Bullet **OBM**: "A OBM só tem 25 questões na amostra" → 45; acrescentar por que 2017 e antes ficaram de fora (a
       prova discursiva do Nível 1 era a 3ª fase de uma olimpíada com várias fases) e que 2021 tem o cabeçalho "Primeiro
       dia".
     - "Evidências fora da amostra": "amostra de 25 edições" → 29 (as três continuam sem questão na amostra: nenhuma das
       20 novas é de `casa-dos-pombos`, `idades` ou `encontro-e-perseguicao`).
   - **Casos ambíguos:** uma linha para cada questão da tabela acima com a coluna "Ambíguo com" preenchida (8 linhas),
     no formato da tabela (`| OBM 2018, Q4 | \`principio-multiplicativo\`, \`contagem-por-casos-e-conjuntos\` | <escolha e
     motivo> |`), antes de "OBM 2022, Q3" e em ordem de ano e questão. Na mesma tabela, move a linha "OBMEP 2022, 1ª fase,
     Q19" para antes de "OBMEP 2022, 2ª fase, Q3" (ordem prova → ano → fase → questão): resolve a ressalva
     `mapa-curricular` D8.
   - Teste: `cargo test -p olimpic-core --test curriculo doc_do_mapa_em_dia bin_doc_mapa_curricular_imprime_o_bloco_gerado`
     → passa (sem a regeneração, falha com o bloco esperado na mensagem).
4. **Commit** no branch `feat/mapa-amostra-obm`: `feat(mapa-amostra-obm): amostra da OBM com 2018 a 2021`. Corpo com uma
   linha por questão nova: `obm-AAAA qN: <tópico>; lido em <URL>; <ambíguo com X: motivo | sem ambiguidade>`, toda troca
   de tópico em relação a este plano (antigo, novo, motivo) e "resolve a ressalva mapa-curricular D8".

## Paralelismo
Roda em paralelo com `banco-obmep-f2-2` (onda 9), cada um no seu worktree, com arquivos disjuntos:
- `../Olimpic-wt/mapa-amostra-obm`: `curriculo/mapa-curricular.json`, `docs/mapa-curricular.md`,
  `crates/olimpic-core/tests/curriculo.rs`.
- `../Olimpic-wt/banco-obmep-f2-2`: `banco/obmep-f2-2.json`, `crates/olimpic-core/tests/banco_obmep_f2_2/`.

O lote da OBMEP cita só a 2ª fase da OBMEP, que esta feature não muda. Não depende da onda 8 (os lotes de lá não leem a
amostra da OBM). Os dois são agentes pesados: com a onda 8 ocupando as 2 vagas, esperam `scripts/resources.sh --wait`.

## Ordem de merge
(onda 8: feat/banco-obmep-f1-2 → feat/banco-canguru-2) → feat/banco-obmep-f2-2 → feat/mapa-amostra-obm

Arquivos disjuntos: se esta feature passar primeiro pelo crítico e pelo portão, pode entrar antes; quem vier depois faz
`git merge main` no worktree e roda `scripts/wt.sh gate` de novo. O `banco-obm-2` (onda 10) só começa depois deste merge.

## Aceite verificável
Todos no worktree, depois de `source scripts/cargo-env.sh`.
- [ ] `cargo test -p olimpic-core --test curriculo` → 17 passed, 0 failed.
- [ ] `python3 -c "import json;m=json.load(open('curriculo/mapa-curricular.json'));f=[x for x in m['fontes'] if x['prova']=='OBM'];print(len(m['fontes']),[x['ano'] for x in f],sum(1 for c in m['classificacao'] if c['fonte'].startswith('obm-')),len(m['classificacao']))"`
      → `29 [2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026] 45 330`.
- [ ] Questões livres da OBM (nem aula nem banco):
      `python3 -c "import json,glob;u={(r['ano'],r.get('questao')) for f in glob.glob('aulas/*.json') for r in json.load(open(f)).get('referencias',[]) if r['prova']=='OBM'}|{(q['referencia']['ano'],q['referencia']['questao']) for f in glob.glob('banco/*.json') for q in json.load(open(f))['questoes'] if q['referencia']['prova']=='OBM'};m=json.load(open('curriculo/mapa-curricular.json'));l=[(int(c['fonte'][4:]),c['questao']) for c in m['classificacao'] if c['fonte'].startswith('obm-') and (int(c['fonte'][4:]),c['questao']) not in u];print(len(l))"`
      → `23`.
- [ ] `cargo test -p olimpic-core --test aulas_do_curso --test banco --test banco_obm_1` → passa (referências das aulas
      e dos simulados continuam na amostra).
- [ ] `cargo test -p olimpic-app --test simulados_e_historico` → passa (nomes de tópicos do mapa).
- [ ] `cargo run -q -p olimpic-core --bin doc-mapa-curricular | diff - <(sed -n '/<!-- início do bloco gerado/,/<!-- fim do bloco gerado -->/p' docs/mapa-curricular.md)`
      → sem diferença.
- [ ] `grep -n "25 edições\|25 questões na amostra" docs/mapa-curricular.md` → nada.
- [ ] `git diff --stat main...HEAD` → só os 3 arquivos da lista fechada.
- [ ] `bash scripts/check.sh --quick` passa (o completo roda na etapa 4).
- [ ] Crítico (`dados`): abre os 4 PDFs, confere que cada um é a prova do Nível 1 em fase única com 5 problemas, que
      cada tópico segue os critérios do doc, que os casos ambíguos estão na tabela e que nada do enunciado foi copiado
      para o JSON ou o doc.

## Riscos e mitigação
| Risco | Probabilidade | Mitigação |
|---|---|---|
| Classificação discutível (OBM tem problemas com várias ideias) | média | Tabela com o motivo e os candidatos; casos ambíguos no doc; o executor lê cada PDF e o crítico confere |
| JSON reformatado por ferramenta (diff gigante, conflito com outros planos) | baixa | Edição à mão nos dois pontos de inserção; `git diff --stat` mostra só as linhas novas no JSON |
| Os pesos mudam e o leitor acha que a taxonomia mudou | baixa | Frase no doc: a amostra da OBM foi ampliada; tópicos, blocos e aulas previstas não mudam |
| Lote da onda 10 usar a disponibilidade antiga (3 livres) | baixa | A ficha do `banco-obm-2` é escrita depois deste merge e recalcula sobre as 45 questões |
| Link da OBM mudar de endereço | baixa | URLs conferidas em 2026-12-08; o `onde` guarda a URL e a `observacao` a página que lista as provas |

## Ressalvas pendentes afetadas
- `mapa-curricular` **D8** (linha OBMEP 2022 F1 Q19 fora de ordem na tabela de ambíguos): **resolvida** no passo 3, que
  já edita a tabela.
- `mapa-curricular` D9: não muda (é código de `curriculo/validar.rs`, fora do escopo).
