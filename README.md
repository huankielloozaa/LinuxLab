# Linux Lab

Current version: `0.1.0-alpha.1`.

Linux Lab is a browser-based learning environment for the Linux terminal. It pairs a Polish lesson with a safe terminal simulator so learners can practice commands without touching their real shell or files.

The first lesson asks learners to create `notatki/linux.txt`. The terminal supports `pwd`, `ls`, `cd`, `mkdir`, `touch`, and `cat`, with keyboard history, progressive hints, and reset. The exercise accepts any supported sequence that creates the file at the requested path.

## Safety and scope

The engine runs a deterministic subset of Linux commands against an in-memory file system. It has no access to the host file system or shell. The current command set excludes pipes, redirects, quoting, globs, environment variables, permissions, processes, and networking.

## Architecture

```text
crates/engine     Parser, commands, virtual file system, lesson data, validation
crates/wasm       wasm-bindgen adapter and JSON transport for the browser
web/              HTML, CSS, and JavaScript for the lesson and terminal
scripts/          PowerShell build and preview commands
tools/dev-server  Loopback-only static server for local preview
```

The engine models each command result as `stdout`, `stderr`, and an exit code. Parsing and execution are separate modules. Lessons are Rust data with an initial state, goal, progressive hints, and an effect-based completion predicate.

The browser uses plain JavaScript for DOM rendering and keyboard input. This keeps the frontend build free of a JavaScript compilation step.

## Run locally on Windows

Install Git and Rust through `rustup`, then run these commands in PowerShell.

```powershell
git clone https://github.com/huankielloozaa/LinuxLab.git
Set-Location LinuxLab
cargo install wasm-pack --version 0.15.1 --locked
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\preview.ps1
```

The repository pins the Rust toolchain, components, and WASM target in `rust-toolchain.toml`. Open [the local preview](http://localhost:8080/linux-lab/). The preview serves assets under a nested path to exercise the relative URLs needed for project hosting. Press `Ctrl+C` to stop the server.

To create the static production build, run the following command.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

The static output is written to `dist/`.

## GitHub workflows

- [CI](.github/workflows/ci.yml) runs on pull requests and pushes to `main`. It checks formatting, Clippy, engine tests, WASM compilation, the production build, and asset loading under a nested URL.
- [Deploy GitHub Pages](.github/workflows/pages.yml) runs on manual dispatch from `main` and publishes the contents of `dist/`.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the planned features and release milestones.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The project is available under the [MIT License](LICENSE).
