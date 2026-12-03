# Linux Lab

Linux Lab is a browser-based learning environment for the Linux terminal. It pairs a Polish lesson with a safe terminal simulator so learners can practice commands without touching their real shell or files.

The MVP teaches one complete task: create `notatki/linux.txt`. It supports `pwd`, `ls`, `cd`, `mkdir`, `touch`, and `cat`, command history, progressive hints, reset, and completion based on the resulting virtual file tree rather than an exact command string.

## Safety and scope

Linux Lab is a deterministic simulator, not Bash. The engine never starts a shell or external program, never reads the host file system, and keeps all exercise files in memory. Unsupported syntax receives an explicit message. Pipes, redirects, quoting, globs, environment variables, permissions, processes, and networking are outside the MVP.

This boundary is deliberate: lessons should be repeatable, testable, and safe. A later stage can add syntax only when its parser, execution semantics, and validation are covered by tests.

## Architecture

```text
crates/engine   Parser, commands, virtual file system, lesson data, validation
crates/wasm     Thin wasm-bindgen adapter and JSON transport for the browser
web/            Accessible HTML/CSS and minimal JavaScript view/controller
scripts/        PowerShell production build and project-subpath preview
tools/dev-server  Loopback-only static server for local preview
```

The engine models each command result as `stdout`, `stderr`, and an exit code. Parsing and execution are separate modules. Lessons are Rust data with an initial state, goal, progressive hints, and an effect-based completion predicate.

The frontend uses JavaScript rather than TypeScript because it contains only a small DOM adapter. Avoiding a JavaScript compilation toolchain keeps the boundary clear: command behavior, file-system state, and exercise validation belong in Rust.

## Prerequisites on Windows

- Git
- Rust 1.99.1 through `rustup`
- `wasm-pack` 0.15.1

From a PowerShell prompt, after installing Git and Rust:

```powershell
rustup target add wasm32-unknown-unknown --toolchain 1.99.1-x86_64-pc-windows-msvc
cargo install wasm-pack --version 0.15.1 --locked
```

## Run from a fresh checkout in PowerShell

Open PowerShell in the repository root and run:

```powershell
cargo test --locked -p linux-lab-engine
cargo clippy --workspace --all-targets -- -D warnings
cargo check --locked -p linux-lab-wasm --target wasm32-unknown-unknown
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\preview.ps1
```

Open `http://localhost:8080/linux-lab/`. The preview intentionally uses the project subpath expected on GitHub Pages. Stop the server with `Ctrl+C`.

For a production-only build:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

The static output is written to `dist/`.

## GitHub workflows

- `CI` runs for pull requests and pushes to `main`. It checks formatting, Clippy, engine tests, WASM compilation, the production build, and the static assets under `/linux-lab/`.
- `Deploy GitHub Pages` is manual (`workflow_dispatch`) and uploads only `dist/`. It is prepared but must not be run until Pages and publication are explicitly approved.

A local pass does not imply a GitHub pass. Until the workflows run in the connected repository, their status is **prepared, not remotely verified**.

## Connect this repository to GitHub

Create an empty GitHub repository with the visibility you choose. Do not initialize it with files. Then replace the placeholder below with the URL GitHub gives you:

```powershell
git remote add origin 'YOUR_GITHUB_REPOSITORY_URL'
git remote -v
git push -u origin main
git push -u origin feat/mvp-terminal
```

After local review, push both branches and open a pull request from `feat/mvp-terminal` to `main`. Enable Pages and run its workflow only after publication is approved.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the MVP scope and the next three stages.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The project is available under the [MIT License](LICENSE).
