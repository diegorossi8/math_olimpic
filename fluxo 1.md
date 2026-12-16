# Fluxo de trabalho com Claude Code — guia para replicar em qualquer projeto

Este é o fluxo que uso para construir funcionalidades com o Claude Code: um **orquestrador** que planeja, delega, revisa e
faz o merge, com **agentes** especializados, **crítico com nota**, **worktrees paralelos**, **controle de CPU/RAM** e
**retomada automática** quando o limite de uso acaba. Nada aqui depende da linguagem do projeto.

---

## 1. Ideia em uma frase

A sessão principal **não programa a feature**: ela escolhe o próximo item do roadmap, manda um agente **planejar**, outro
**executar** num branch isolado, um terceiro **criticar** (nota 0–100, passa com 90), roda o **portão** (format, lint,
testes, build), faz o **merge**, **registra** o que foi feito e **limpa** o que ficou rodando.

---

## 2. Arquivos que o projeto precisa ter

| Arquivo | Para que serve |
|---|---|
| `CLAUDE.md` | Regras do projeto. O Claude lê sempre; é onde mora este fluxo (copie a seção 4 daqui). |
| `ROADMAP.md` | **Só o que falta**, em ordem de prioridade (tabela "Ordem"). Tem a seção "Ressalvas pendentes". |
| `FEITO.md` | O que foi concluído: data, item, commit, nota do crítico, ressalvas. |
| `docs/planos/<feature>.md` | Um plano por funcionalidade, escrito pelo planejador. |
| `docs/critic.md` | Rubricas do crítico por tipo de entrega (código, UI, arte, dados…). |
| `.claude/agents/planejador.md` | Agente que planeja. |
| `.claude/agents/executor.md` | Agente que implementa. |
| `.claude/agents/critico.md` | Agente que revisa e dá nota. |
| `.claude/state/estado.md` | "Batimento" do trabalho em curso (fora do git). |
| `scripts/check.(sh|ps1)` | O **portão**: format + lint (warnings = erro) + testes + build. `--quick` sem o build final. |
| `scripts/resources.ps1` | Mede CPU/RAM; `-Wait` espera ficar abaixo de 90%; `-Leftovers` lista processos esquecidos. |
| `scripts/resume-after-limit.ps1` | Tarefa agendada de hora em hora que retoma a sessão depois do limite de uso. |
| `out/critic/` | Vereditos do crítico em JSON (fora do git). |

`.gitignore`: `out/`, `.claude/state/`, `.claude/settings.local.json` (e as pastas de build do projeto).

---

## 3. Os três agentes

Cada um é um arquivo Markdown em `.claude/agents/` com cabeçalho YAML. Modelo e esforço ficam **fixos** no agente.

| Agente | Modelo / esforço | Faz | Nunca faz |
|---|---|---|---|
| **planejador** | Opus, `high` | Lê `CLAUDE.md`, o código envolvido e o roadmap; escreve `docs/planos/<feature>.md` com objetivo, peças reaproveitadas, passos com testes, o que roda em paralelo (arquivos disjuntos), ordem de merge, **aceite verificável** (comandos e números) e riscos. | Editar código. |
| **executor** | Sonnet, `high` | Implementa o plano **só** no worktree/branch indicado, com testes; roda o portão rápido; faz commit; relata arquivos, testes, desvios do plano e pendências. | Fazer merge, remover o worktree, mexer em arquivos de outro branch paralelo. |
| **critico** | Opus, `high`, ferramentas só de leitura (`Read, Grep, Glob, Bash`) | Avalia com a rubrica do tipo de entrega, roda testes leves, sonda os casos de borda; devolve nota 0–100, defeitos (`blocker`/`major`/`minor`/`nit`, com arquivo e correção), `verifiedFixed`/`stillOpen`; grava o JSON em `out/critic/<feature>-<n>.json`. | Editar arquivos; receber a autoavaliação de quem fez. |

Exemplo de cabeçalho:

```markdown
---
name: critico
description: Revisor independente. Avalia uma entrega com nota 0–100; 90 passa. Nunca edita arquivos.
model: opus
effort: high
tools: Read, Grep, Glob, Bash
---
(instruções: ler docs/critic.md, rubrica do tipo, formato do veredito JSON, critérios obrigatórios…)
```

---

## 4. O fluxo, etapa por etapa (cole no `CLAUDE.md`)

| # | Etapa | Quem | Saída / condição para avançar |
|---|---|---|---|
| 0 | **Preparar** | orquestrador | Próximo item do `ROADMAP.md` (na ordem da tabela). `estado.md` com `status: em-andamento`. Tarefa de retomada registrada. CPU/RAM abaixo de 90%. |
| 1 | **Planejar** | planejador | `docs/planos/<feature>.md`. O orquestrador confere se respeita as regras do projeto antes de seguir. |
| 2 | **Executar** | executor | Código + testes no worktree `../<projeto>-wt/<feature>`, branch `feat/<feature>`; portão rápido passando. |
| 3 | **Criticar** | critico | Nota ≥ 90 passa. Se < 90: o executor corrige **só os defeitos** → nova rodada. Até **3 rodadas**; se a 3ª não passar, **aprova com ressalvas**: os defeitos abertos vão para "Ressalvas pendentes" do `ROADMAP.md` (com o arquivo do veredito) e o trabalho segue — não trava. |
| 4 | **Portão** | orquestrador | Portão **completo** no worktree. Falhou → volta ao executor (não conta como rodada do crítico). |
| 5 | **Merge** | orquestrador | `git merge --no-ff feat/<feature>` no `main`, **um branch por vez**; portão rápido de novo no `main` depois de cada merge; remover worktree e branch. |
| 6 | **Registrar** | orquestrador | Item **sai** do `ROADMAP.md` e **entra** no `FEITO.md` (data, commit, nota, ressalvas). "Feito" = mergeado **e** testado no `main`. |
| 7 | **Limpar** | orquestrador | `resources.ps1 -Leftovers`: encerrar servidores, navegadores headless e builds órfãos **que a sessão iniciou**. Processo de outra origem: **perguntar antes** de matar. `estado.md` → `status: ocioso` se não há próximo item. |

Diagrama:

```
ROADMAP ─► planejador ─► plano ─► executor (worktree) ─► critico ──<90──► executor corrige (máx. 3 rodadas)
                                                            │ ≥90 (ou 3ª rodada: aprova com ressalvas)
                                                            ▼
                                portão completo ─► merge no main ─► portão rápido ─► FEITO.md ─► limpar
```

---

## 5. Regras que valem o tempo todo

### Paralelismo e recursos
- Trabalho em paralelo **só** em worktrees/branches separados (`git worktree add ../<projeto>-wt/<feature> -b feat/<feature>`),
  com **arquivos disjuntos** definidos no plano. Merge **sequencial**, na ordem do plano.
- **Nunca passar de 90% de CPU ou RAM.** Antes de lançar agente ou build pesado: `resources.ps1 -Wait`.
  No máximo **3 agentes pesados** ao mesmo tempo; limite de jobs do compilador (ex.: `cargo` com 6 jobs em 8 núcleos).

### Limite de uso (o "cron")
- No início de qualquer trabalho de mais de uma etapa: `resume-after-limit.ps1 -Register` → cria uma tarefa agendada do
  Windows **de hora em hora** (`schtasks /SC HOURLY`).
- A cada mudança de etapa, o orquestrador **reescreve `.claude/state/estado.md`**: `status`, item, etapa (0–7), rodada do
  crítico, worktrees/branches, agentes em curso, **próximo passo exato**. Esse arquivo é o batimento e o handoff.
- A tarefa, a cada hora:
  1. `status: ocioso` (ou sem arquivo) → remove a si mesma;
  2. arquivo modificado há < 60 min → sessão viva, não faz nada;
  3. testa se o Claude responde (`claude -p "Responda apenas: OK" --model haiku`); se ainda limitado, registra no log e sai;
  4. se voltou: `claude --continue -p "<leia estado.md e CLAUDE.md e continue de onde parou>" --permission-mode auto`.
- Ao terminar tudo: `status: ocioso` (a tarefa se apaga na próxima hora) ou `-Unregister`.

### Modo silencioso
- O orquestrador **não narra** o que está fazendo. Fala só ao **concluir**: resumo curto (o que mudou, onde, resultado dos
  testes) — ou o que faltou e **por quê**. Exceção: pergunta quando a decisão é genuinamente do usuário.

### Não repetir (reuso)
- Antes de escrever código, procurar o módulo/engine que já faz aquilo. Se um padrão aparece pela **segunda vez**, extrair
  para um lugar único e reutilizar nos dois. Mudar uma regra/cor/componente deve exigir mexer em **um** lugar.
- O crítico cobra isso (critério `engines` na rubrica): cópia de fórmula, lista paralela ou constante repetida é defeito.

### Commits e git
- Commits só no branch da feature; merge só pelo orquestrador; nunca `--no-verify`.
- Junções/links simbólicos dentro de worktrees: **nunca** apagar recursivamente (no Windows use
  `[System.IO.Directory]::Delete(path, $false)`), senão apaga o alvo.

---

## 6. O crítico em detalhe

- **Limiar 90** para tudo. Um `blocker` zera o `pass` mesmo com nota alta.
- Rubrica por tipo em `docs/critic.md`, com pesos que somam 100. Exemplos:
  - **Feature de código:** tests 30 · invariants 25 · determinism 15 · plausibilidade 20 · conventions 10.
  - **UI:** task-flow 30 · legibilidade 20 · feedback de estado 20 · textos 15 · consistência 15.
  - **Ferramenta/CLI:** tests 30 · determinismo 20 · contratos 20 · mensagens de erro 15 · reuso 15.
- Critérios obrigatórios em toda entrega: testes que **falhariam sem a funcionalidade**, nada duplicado, regras do
  `CLAUDE.md` respeitadas, vocabulário do projeto.
- Veredito JSON (resumo):

```json
{ "kind": "tool", "name": "<feature>", "iteration": 1, "threshold": 90, "score": 88, "pass": false,
  "criteria": [ { "id": "tests", "weight": 30, "score": 27, "note": "…" } ],
  "blockers": [],
  "defects": [ { "id": "D1", "severity": "major", "where": { "file": "src/x.rs", "line": 42 },
                 "description": "…", "fix": "…" } ],
  "verifiedFixed": [], "stillOpen": ["D1"] }
```

- Na rodada seguinte o crítico recebe o veredito anterior e confere **cada defeito** (`verifiedFixed`/`stillOpen`) e
  procura regressões novas. O executor corrige **só** o que está no veredito.
- O crítico pode errar: se o executor contestar com evidência, o crítico verifica e retira o defeito.

---

## 7. Como adotar em outro projeto (passo a passo)

1. Copie para o projeto novo: `.claude/agents/{planejador,executor,critico}.md`, `scripts/resources.ps1`,
   `scripts/resume-after-limit.ps1`, `docs/critic.md` (ajuste as rubricas), e a seção 4–5 deste arquivo para o `CLAUDE.md`.
2. Troque nos agentes o nome do projeto, os comandos de teste/lint/build e as regras de arquitetura.
3. Crie o portão `scripts/check.sh` (ou `.ps1`) do projeto: format, lint com warnings como erro, testes, build;
   `--quick` sem as etapas lentas.
4. Escreva o `ROADMAP.md` com uma tabela "Ordem | Item | Esforço | Por que" e uma seção "Ressalvas pendentes"; crie o `FEITO.md` vazio.
5. Adicione `out/` e `.claude/state/` ao `.gitignore`.
6. Peça ao Claude: *"siga o fluxo do CLAUDE.md e faça o próximo item do ROADMAP"*. Ele registra a tarefa de retomada,
   chama os agentes e só volta a falar ao concluir.

**Pré-requisitos:** Claude Code (CLI ou extensão), git, PowerShell (Windows) para os scripts de recurso e retomada
— em Linux/macOS troque `schtasks` por `cron` e `Win32_PerfFormattedData` por `top`/`free`.
