# ROADMAP

Só o que **falta**, em ordem de prioridade. O orquestrador pega sempre a primeira linha da tabela.
Ao concluir, o item **sai daqui** e entra no `FEITO.md`.

## Visão do produto

**Olimpic** é um preparatório para olimpíadas de matemática do **6º ano**, apresentado como um **gêmeo digital de uma
sala de aula**. O usuário põe um aluno numa carteira, e um professor virtual dá a aula na lousa seguindo a
metodologia de `metodologia.md`: ensino de domínio, teoria da variação (*biànshì*), antecipação de erros e caderno de erros.

**Meta:** dar ao aluno que completar o preparatório a **maior chance possível** de medalha. Isso inclui cobrir 100% dos
tópicos cobrados, usar problemas no nível das provas, praticar com o relógio e revisar os erros até o domínio.
Nenhum curso pode garantir medalha, então o produto mede e mostra a prontidão do aluno, sem prometer resultado.

**Provas-alvo (6º ano):**

| Prova | Nível que cobre o 6º ano | Formato |
|---|---|---|
| OBMEP | Nível 1 (6º e 7º anos) | 1ª fase: múltipla escolha; 2ª fase: discursiva |
| Canguru de Matemática Brasil | Nível E (5º e 6º anos) | Múltipla escolha, questões de 3, 4 e 5 pontos |
| OBM | Nível 1 | Discursiva |
| Outras regionais (ex.: OPM – Olimpíada Paulista de Matemática) | Categoria do 6º ano | Varia |

**Regra de conteúdo:** os problemas são **originais**, no estilo e no nível das provas, e cada um traz a referência da
prova e do ano que o inspirou. Não se copiam enunciados oficiais na íntegra, porque as provas têm direitos de autor.
Gabaritos e contas são conferidos pelo crítico, com a rubrica `conteudo`.

**Stack (decidida pelo usuário: Rust):** workspace Cargo com dois crates:
- `olimpic-core`: lógica pura, sem interface gráfica e 100% testável com `cargo test`. Contém o layout da sala
  (proporções), as carteiras, o ato de sentar, a contagem regressiva, o esquema das aulas (serde + validação) e o
  motor da aula.
- `olimpic-app`: interface com **egui/eframe**, compilada para **WebAssembly** e aberta no navegador (build com `trunk`).

A interface roda no navegador (o projeto roda no Windows nativo, sem WSL); o mesmo
código também compila como app nativo. As aulas ficam em arquivos JSON validados pelo `olimpic-core`.

### Requisitos da sala (itens 2 a 4)

- **Lousa** grande na frente da sala, ocupando **1/3 da tela** (cerca de 33% da altura da janela, ±2%) em qualquer
  resolução a partir de 1280×720. O professor fica ao lado dela.
- **Carteiras** em fileiras, viradas para a lousa, nos 2/3 restantes da tela.
- **Alunos** são avatares que o usuário **move** (arrastar e soltar; o teclado também deve funcionar). Ao soltar
  um aluno numa carteira livre, ele **senta**.
- Quando o aluno senta, aparece uma **contagem de 5 segundos** e, ao fim dela, o professor **começa a aula**.
  Se o aluno levantar durante a contagem, ela é cancelada.

### Requisitos da aula (itens 5 a 7)

A aula segue a estrutura da seção 4.2 de `metodologia.md`, com as etapas: revisão → problema-âncora → exploração
guiada → prática com variação → síntese → prática individual. Ela também usa:

- **Quadro planejado** (*bǎnshū*): a lousa vai sendo preenchida e, no fim, mostra a estrutura inteira da aula, sem
  apagar nada no meio.
- **Sequência de variação** (seção 2.2): cada item tem uma função declarada (o que muda e o que permanece), e a
  sequência inclui caso não padrão, contraexemplo, inversão e generalização.
- **Erros previstos** (seção 2.4): para cada erro, a reação planejada do professor.
- **Perguntas ao aluno** durante a aula, com feedback, e **itens de saída** no fim.
- **Caderno de erros** (seção 6.2): toda questão errada vai para o caderno, com o diagnóstico.

## Ordem

| Ordem | Item | Esforço | Por que |
|---|---|---|---|

Esforço: P (horas), M (1 dia), G (vários dias). Nome da feature = item em kebab-case, definido na etapa 0.

## Ressalvas pendentes

Defeitos que ficaram abertos após 3 rodadas do crítico (aprovação com ressalvas). Tratar antes de itens novos
quando forem `major`.

| Feature | Defeito | Severidade | Veredito | Descrição |
|---|---|---|---|---|
| — | — | — | — | (nenhuma ressalva pendente) |
