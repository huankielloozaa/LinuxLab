# Linux Lab [![CI status](https://github.com/huankielloozaa/LinuxLab/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/huankielloozaa/LinuxLab/actions/workflows/ci.yml)

Learn Linux terminal basics with eight guided lessons, three practice tasks, and a final mission in Polish. The terminal runs in your browser on a simulated file system, so you can start without installing anything.

**[▶ Open Linux Lab demo](https://huankielloozaa.github.io/LinuxLab/)**

[![Linux Lab showing the first Polish lesson and a successfully created file in the terminal](docs/images/linux-lab-preview.png)](https://huankielloozaa.github.io/LinuxLab/)

## What you'll practice

1. **Files and directories** — create `notatki/linux.txt` using commands such as `mkdir` and `touch`.
2. **Copying files** — use `cp` to copy `linux.txt` to `linux-kopia.txt` and keep the original.
3. **Searching text** — use `grep` to find the lines containing `ERROR` in a log file.
4. **Changing directories** — navigate to a nested directory with `cd`.
5. **Listing files** — use `ls` to see what's inside another directory.
6. **Reading a file** — display a short instruction file with `cat`.
7. **Organizing notes** — create nested directories and put two files in the right place.
8. **Archiving a report** — copy a report into an existing directory and keep the original.

After the lessons, use a parent path without changing directories, rename and reveal a hidden file, and find regular log files by name. In the final mission, locate a nested build log and display its errors.

Each exercise includes progressive hints and a reset button. Linux Lab checks the resulting files, terminal output, or both.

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

### Safety and scope

The engine runs a deterministic subset of Linux commands against an in-memory file system. It has no access to the host file system or shell. Practice supports file moves with `mv`, hidden entries with `ls -a`, and `find -type f -name` with exact names or suffix patterns such as `'*.log'`. General shell quoting and glob expansion, pipes, redirects, environment variables, permissions, processes, and networking are outside the simulator's scope.

## Roadmap

The current version is `0.1.0-alpha.1`. See [ROADMAP.md](ROADMAP.md) for the planned features and release milestones.

## GitHub workflows

- [CI](.github/workflows/ci.yml) runs on pull requests and pushes to `main`. It checks formatting, Clippy, engine tests, WASM compilation, the production build, and asset loading under a nested URL.
- [Deploy GitHub Pages](.github/workflows/pages.yml) publishes the build automatically on pushes to `main`. See [the Windows publishing shortcut](CONTRIBUTING.md#publish-on-windows) to commit and push in one command.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The project is available under the [MIT License](LICENSE).
