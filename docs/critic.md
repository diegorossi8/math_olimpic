# Rubricas do crítico

O crítico (`.claude/agents/critico.md`) escolhe a rubrica pelo **tipo de entrega** declarado no plano
(`docs/planos/<feature>.md`). Em toda rubrica os pesos somam **100** e a nota final é a soma das notas dos critérios.

- **Limiar:** 90 para todos os tipos.
- Um defeito `blocker` reprova a entrega (`pass: false`) mesmo com nota ≥ 90.
- `scripts/critic-verdict.sh save` valida o JSON (pesos = 100, soma dos critérios = `score`, severidades válidas) e
  **recalcula** `pass`. Veredito inválido volta ao crítico.

## Critérios obrigatórios (valem em toda rubrica)

| Critério | Falha típica | Severidade mínima |
|---|---|---|
| Testes que **falhariam sem a funcionalidade** | Teste que só chama a função sem verificar o resultado; teste de algo que já existia | major |
| **Nada duplicado** (`engines`) | Fórmula copiada, lista paralela, constante repetida, componente clonado com 1 diferença | major |
| Regras do `CLAUDE.md` | Commit fora do branch, arquivo de outro executor alterado, `--no-verify` | blocker |
| Vocabulário do projeto | Nomes que contradizem os termos já usados no código e nos docs | minor |
| Aceite do plano | Comando do aceite falha ou número diferente do esperado | blocker |

## Tipo `codigo` — feature de código

| id | Peso | O que avaliar |
|---|---|---|
| `tests` | 30 | Cobertura do comportamento novo, casos de borda, testes que falhariam sem a feature, determinismo dos testes |
| `invariants` | 25 | Regras de negócio e invariantes preservadas; erros tratados; nada quebrado fora do escopo |
| `determinism` | 15 | Mesma entrada → mesma saída; sem dependência de relógio, ordem de hash, rede ou aleatoriedade sem semente |
| `plausibilidade` | 20 | A solução resolve o problema real do item do roadmap, de forma simples, sem excesso de engenharia |
| `conventions` | 10 | Estilo, nomes, estrutura de pastas e vocabulário do projeto; reuso (`engines`) |

## Tipo `ui` — interface

| id | Peso | O que avaliar |
|---|---|---|
| `task-flow` | 30 | O usuário completa a tarefa sem becos sem saída; número de passos; atalhos e voltar |
| `legibilidade` | 20 | Hierarquia visual, contraste (WCAG AA), tamanhos, leitura em tela pequena |
| `feedback` | 20 | Estados de carregando, vazio, erro e sucesso; confirmação antes de ação destrutiva |
| `textos` | 15 | Textos claros, em português correto, consistentes com o resto da interface |
| `consistencia` | 15 | Reuso de componentes, cores e espaçamentos do design existente (um lugar para mudar cada regra) |

## Tipo `ferramenta` — CLI, script, automação

| id | Peso | O que avaliar |
|---|---|---|
| `tests` | 30 | Testes dos caminhos feliz e de erro; códigos de saída |
| `determinism` | 20 | Idempotência; mesma entrada → mesma saída; seguro rodar duas vezes |
| `contratos` | 20 | Argumentos, saídas e formatos documentados e estáveis; `--help` correto |
| `erros` | 15 | Mensagens de erro dizem o que houve e o que fazer; nada falha em silêncio |
| `reuso` | 15 | Usa o que já existe; nada duplicado |

## Tipo `conteudo` — documento, material didático, texto

| id | Peso | O que avaliar |
|---|---|---|
| `precisao` | 30 | Fatos, números e termos corretos e verificáveis; nada inventado; ressalvas onde há incerteza |
| `estrutura` | 20 | Ordem lógica, títulos que dizem o que vem, sem repetição entre seções |
| `exemplos` | 20 | Exemplos concretos, corretos (contas conferidas) e que ilustram o ponto da seção |
| `clareza` | 15 | Frases diretas, termos definidos antes do uso, público-alvo respeitado |
| `fontes` | 15 | Referências reais e localizáveis; citações atribuídas corretamente |

## Tipo `dados` — dados, migrações, conteúdo estruturado

| id | Peso | O que avaliar |
|---|---|---|
| `validade` | 30 | Esquema respeitado; tipos, unidades e faixas válidos; validação automatizada |
| `integridade` | 25 | Referências consistentes; sem duplicatas; migração reversível ou com backup |
| `plausibilidade` | 20 | Valores fazem sentido no domínio; amostras conferidas |
| `rastreabilidade` | 15 | Origem e transformação documentadas |
| `reuso` | 10 | Uma fonte da verdade; nada copiado à mão entre arquivos |

## Como adicionar um tipo

Acrescente uma seção `## Tipo \`<nome>\`` com tabela `id | Peso | O que avaliar` somando 100 e cite o tipo no plano.
