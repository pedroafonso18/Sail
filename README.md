<p align="center">
  <img src="sail.jpeg" alt="Sail logo" width="240">
</p>

<h1 align="center">Sail</h1>

<p align="center">
  <strong>A project, build, and dependency manager for C and C++, rebuilt in Rust.</strong>
</p>

<p align="center">
  <a href="README.pt-br.md">Versão em Português</a> •
  <a href="README.md">English Version</a>
</p>

---

## Overview

Sail brings project scaffolding, compilation, and dependency management together through a command-line interface and a single project manifest. Inspired by Cargo, it aims to simplify the workflow of building C and C++ applications with native compilers and Ninja.

Sail is the Rust rewrite of Docked. The project is currently under development, so some of the workflows described below are planned.

## Goals

- **Unified CLI** for initializing, building, and running projects.
- **Ninja builds** with incremental header dependency tracking.
- **C and C++ support** across multiple language standards.
- **Compiler detection** for GCC, Clang, and MSVC.
- **Git dependencies** declared in the project manifest.
- **Conventional layout** with source files in `src/` and build artifacts in `build/`.

## Building Sail

Install a Rust toolchain with Cargo. Ninja, Git, and a C or C++ compiler are needed for the intended project build workflow.

From the repository root:

```bash
cargo build
cargo test
cargo run -- --help
```

To build with optimizations, run `cargo build --release`. Cargo places the executable in `target/release/`.

## CLI

The CLI exposes `init` to create a project manifest and a starter source file.

```bash
cargo run -- init
cargo run -- init my-app --name my-app
cargo run -- init my-c-app --use-c
```

The planned workflow also includes `sail build` and `sail run` to compile and execute a project.

## Project manifest

The intended manifest is `sail.toml`. See [sail.example.toml](sail.example.toml) for an example. A typical C++ configuration looks like this.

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

The configuration model accepts `C` and `C++` for `language`, and `default`, `GCC`, `G++`, `CLANG`, or `MSVC` for `compiler`. The `standard` field is an integer such as `17` or `20`. Each dependency specifies a Git URL and revision through `git_tag`.

Build and run commands are not yet wired up.

## Intended build workflow

1. Read the project manifest and resolve Git dependencies.
2. Discover sources under `src/` and select compiler flags for the language and standard.
3. Generate `build/build.ninja` with incremental dependency rules.
4. Invoke Ninja to compile and link the executable under `build/`.

## Academic context

Docked was originally conceived and developed by **Pedro Afonso Silva da Costa** under the academic advisement of **Prof. Daniel Ricardo de Souza** at **Universidade Luterana do Brasil (Ulbra)**, Campus Torres/RS, in the Systems Analysis and Development program. Sail continues that work in Rust.

## License

This project is open source. Consult the repository for license details.
