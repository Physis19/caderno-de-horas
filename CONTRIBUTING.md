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

## Versões

O app segue o [SemVer](https://semver.org/lang/pt-BR/) (`maior.menor.correção`), pensando em quem usa e nos dados guardados:

| Mudança | Commit | Versão |
|---|---|---|
| Correção | `fix`, `perf` | 0.1.0 → 0.1.1 |
| Recurso novo | `feat` | 0.1.0 → 0.2.0 |
| Incompatível, como dados que a versão antiga não lê | `!` | 0.1.0 → 0.2.0 (a partir da 1.0.0, sobe o maior: 2.0.0) |
| Só os outros tipos | `docs`, `test`, `ci`… | não muda |

- A versão só sobe ao publicar, não a cada commit. Vale a maior mudança desde a última publicação.
- Cada publicação ganha uma tag com `v` na frente, como `v0.1.0`.

Para mudar o número, a partir da raiz do projeto:

1. Rode `npm version 0.2.0 --no-git-tag-version`, que atualiza `package.json` e `package-lock.json`. O `tauri.conf.json` lê a versão do `package.json`.
2. Ponha o mesmo número em `version`, no `src-tauri/Cargo.toml`.
3. Rode `cargo check` dentro de `src-tauri`, para atualizar o `Cargo.lock`.
4. Faça o commit dos quatro arquivos: `chore: prepara a versão 0.2.0`.

Para publicar, depois desses passos:

1. Escreva as notas em `docs/versoes/0.2.0.md`. Elas viram o texto da release.
2. Com tudo na `main` e o CI verde, crie e envie a tag: `git tag v0.2.0` e `git push origin v0.2.0`.

O GitHub Actions compila, testa e publica a release com os instaladores.

## Dependências

Ao mudar dependências do npm ou do Cargo, rode `node ferramentas/licencas.mjs` e inclua o `LICENCAS-DE-TERCEIROS.txt` no commit. O CI recusa o arquivo desatualizado.
