# Como contribuir

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/pt-br/v1.0.0/):

```text
tipo(escopo opcional): descrição curta
```

| Tipo | Para |
|---|---|
| `feat` | Recurso novo |
| `fix` | Correção de defeito |
| `docs` | Documentação |
| `style` | Formatação do código, sem mudar o que ele faz |
| `refactor` | Reorganização, sem recurso novo nem correção |
| `perf` | Desempenho |
| `test` | Testes |
| `build` | Dependências e empacotamento |
| `ci` | GitHub Actions |
| `chore` | Manutenção que não cabe nos outros |
| `revert` | Desfazer um commit |

- Tipo em inglês e descrição em português, começando com verbo no presente, em minúscula e sem ponto final.
- Mudança incompatível, como no formato dos dados: `!` antes dos dois-pontos e um rodapé `BREAKING CHANGE:` explicando.

```text
feat(bandeja): mostra o tempo ao lado do ícone
fix: mantém a hora de saída se o PC desligar
feat(dados)!: muda o formato da exportação
```

## Branches

Use os mesmos tipos, com a descrição em minúsculas, sem acentos e separada por hífens:

```text
tipo/descricao-curta
```

Exemplos: `feat/meta-semanal`, `fix/icone-invisivel`, `docs/prints-no-readme`. A exceção é `main`, a principal.
