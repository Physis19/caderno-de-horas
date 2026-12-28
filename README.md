# Caderno de horas

Um registro de horas de estudo por disciplina: minimalista, aconchegante e offline. Para Linux e Windows.

| Papel | Abajur, durante uma sessão |
|---|---|
| ![Tela principal no tema papel: total de horas da disciplina e quadradinhos com o estudo por dia](docs/imagens/papel.png) | ![Sessão em andamento no tema abajur: só a luminária acesa, o cronômetro e os botões](docs/imagens/abajur.png) |

> Primeira versão em testes.

## O que faz

- Cronômetro com pausa e total de horas por disciplina
- Descarte de uma sessão em pausa, com opção de desfazer
- Quadradinhos com o estudo de cada dia, inclusive de períodos anteriores
- Lançamento manual e correção de sessões, com opção de desfazer
- Arquivamento de disciplinas, sem perder as horas
- Pergunta se deve descontar o tempo quando você sai e esquece o cronômetro ligado
- Tempo e controles no ícone da barra do sistema
- Exportação e importação dos dados em JSON
- Temas papel e abajur: clique na luminária

Não tem conta, servidor nem telemetria: os dados ficam em um arquivo SQLite no seu computador.

No GNOME, o ícone da barra pode precisar da extensão AppIndicator, e o tempo ao lado dele só aparece com ela. Com a extensão Unite, o ícone pode aparecer duplicado. A detecção de inatividade no Linux foi feita para X11; em Wayland, só a suspensão do computador é percebida com segurança.

## Baixar

Os instaladores ficam na [página de versões](https://github.com/Physis19/caderno-de-horas/releases/latest):

- **Windows:** o arquivo `.exe`. Ele não tem assinatura digital, então o sistema pode avisar que o editor é desconhecido.
- **Debian, Ubuntu e derivados:** o arquivo `.deb`.

## Desenvolvimento

Requer Node.js 24, Rust e os [pré-requisitos do Tauri](https://tauri.app/start/prerequisites/) para o seu sistema. No Linux, também `libxss-dev`.

```bash
npm install
npm run tauri dev
```

Para ver só a interface no navegador, sem Rust: `npm run dev`. Nesse modo, os dados ficam no navegador.

Testes da parte nativa: `cargo test`, dentro de `src-tauri`.

| Pasta | Conteúdo |
|---|---|
| `src/componentes` | Peças da interface |
| `src/dados` | Única porta da interface para os dados |
| `src/telas` | Telas do app |
| `src/temas` | Cores e troca de tema |
| `src-tauri` | Parte nativa, em Rust |

Os instaladores são gerados pelo GitHub Actions. Não distribua os compilados na sua máquina: eles podem conter caminhos com o seu nome de usuário.

Commits e branches seguem Conventional Commits: veja [como contribuir](CONTRIBUTING.md).

## Licença

Código sob a [licença MIT](LICENSE). A fonte Newsreader usa a [SIL Open Font License 1.1](public/licencas/Newsreader-OFL.txt). As bibliotecas incluídas no app e suas licenças estão em [LICENCAS-DE-TERCEIROS.txt](LICENCAS-DE-TERCEIROS.txt).
