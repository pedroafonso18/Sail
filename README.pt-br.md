<p align="center">
  <img src="sail.jpeg" alt="Logo do Sail" width="240">
</p>

<h1 align="center">Sail</h1>

<p align="center">
  <strong>Um gerenciador de projetos, compilação e dependências para C e C++, reescrito em Rust.</strong>
</p>

<p align="center">
  <a href="README.pt-br.md">Versão em Português</a> •
  <a href="README.md">English Version</a>
</p>

---

## Visão geral

O Sail reúne a criação de projetos, a compilação e o gerenciamento de dependências em uma interface de linha de comando e um único manifesto. Inspirado no Cargo, o projeto busca simplificar o desenvolvimento de aplicações C e C++ com compiladores nativos e Ninja.

O Sail é a reescrita do Docked em Rust. O projeto está em desenvolvimento e parte dos fluxos descritos abaixo ainda está planejada.

## Objetivos

- **CLI unificada** para inicializar, compilar e executar projetos.
- **Compilação com Ninja** e rastreamento incremental de dependências de cabeçalhos.
- **Suporte a C e C++** em diferentes padrões das linguagens.
- **Detecção de compiladores** GCC, Clang e MSVC.
- **Dependências Git** declaradas no manifesto do projeto.
- **Estrutura convencional** com fontes em `src/` e artefatos em `build/`.

## Compilar o Sail

Instale a cadeia de ferramentas Rust com Cargo. Ninja, Git e um compilador C ou C++ serão necessários para o fluxo de compilação de projetos previsto.

Na raiz do repositório:

```bash
cargo build
cargo test
cargo run -- --help
```

Para compilar com otimizações, execute `cargo build --release`. O Cargo coloca o executável em `target/release/`.

## CLI

A CLI oferece o comando `init` para criar o manifesto e o arquivo-fonte inicial.

```bash
cargo run -- init
cargo run -- init my-app --name my-app
cargo run -- init my-c-app --use-c
```

O fluxo planejado também inclui `sail build` e `sail run` para compilar e executar o projeto.

## Manifesto do projeto

O manifesto previsto é `sail.toml`. Consulte [sail.example.toml](sail.example.toml) para ver um exemplo. Uma configuração típica para C++ tem a seguinte forma.

```toml
[project]
name = "my-app"
version = 1.0
language = "C++"
compiler = "default"
standard = 20
link_flags = []
include_dirs = []

[[dependencies]]
name = "googletest"
git_url = "https://github.com/google/googletest.git"
git_tag = "v1.14.0"
```

O modelo de configuração aceita `C` e `C++` em `language`, e `default`, `GCC`, `G++`, `CLANG` ou `MSVC` em `compiler`. O campo `standard` é um inteiro, como `17` ou `20`. Cada dependência informa a URL Git e a revisão em `git_tag`.

Os comandos de compilação e execução ainda não estão disponíveis na CLI.

## Fluxo de compilação planejado

1. Ler o manifesto e resolver as dependências Git.
2. Encontrar os fontes em `src/` e selecionar as flags para a linguagem e o padrão.
3. Gerar `build/build.ninja` com regras de dependência incremental.
4. Invocar o Ninja para compilar e vincular o executável em `build/`.

## Contexto acadêmico

O Docked foi originalmente concebido e desenvolvido por **Pedro Afonso Silva da Costa** sob orientação do **Prof. Me. Daniel Ricardo de Souza**, no curso de Análise e Desenvolvimento de Sistemas da **Universidade Luterana do Brasil (Ulbra)**, Campus Torres/RS. O Sail dá continuidade a esse trabalho em Rust.

## Licença

Este projeto é de código aberto. Consulte o repositório para obter informações sobre a licença.
