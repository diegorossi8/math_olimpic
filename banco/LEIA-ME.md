# banco/

Listas de questões no estilo das provas-alvo (OBMEP 1ª e 2ª fase, Canguru, OBM, OPM), uma lista por arquivo
`banco/<id>.json`. O nome do arquivo é o `id` da lista. Uma lista marcada com `simulado` é uma prova completa; as outras
alimentam o treino. Conteúdo original, no estilo das provas, com a referência da prova que inspirou cada questão (nunca o
enunciado oficial).

- **Validar:** `cargo test -p olimpic-core --test banco` confere todas as listas desta pasta (formato, formato oficial dos
  simulados e tópicos do mapa curricular).
- **Formato:** campos, espaços de id, regras e formato oficial de cada prova (número de questões, tempo, valores, nota,
  fontes e suposições) estão no doc do módulo, `crates/olimpic-core/src/banco/mod.rs`. Aqui não se repete.
- **Lista para copiar:** `crates/olimpic-core/tests/fixtures/banco/minima.json` (uma objetiva e uma discursiva).
- **Lotes de conteúdo:** o procedimento e a divisão dos lotes estão em `docs/planos/banco-e-simulados.md`.
