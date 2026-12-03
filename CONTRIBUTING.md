# Contributing to Linux Lab

Thank you for helping make terminal learning safer and clearer.

## Development workflow

1. Start from an up-to-date `main` branch.
2. Create a short-lived branch such as `feat/add-grep` or `fix/path-normalization`.
3. Keep commits small and describe one logical change in the imperative mood.
4. Add or update engine tests for every command or validation rule.
5. Open a pull request; do not deploy Pages from a feature branch.

## Required local checks

Run these commands from PowerShell before opening a pull request:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --locked -p linux-lab-engine
cargo check --locked -p linux-lab-wasm --target wasm32-unknown-unknown
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

For interface changes, also run the project-subpath preview and complete the lesson using only the keyboard:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\preview.ps1
```

Verify completion, reset, and completion again at `http://localhost:8080/linux-lab/`.

## Architectural rules

- Never execute a real shell command or read host files from the simulator.
- Keep parsing separate from command execution.
- Keep command semantics, virtual files, and validation in Rust.
- Model observable command behavior with standard output, standard error, and an exit code.
- Store lessons as data, separate from browser views.
- Validate the effect of a learner's work, not one exact command sequence.
- Add pipes and redirects only with explicit parser and execution tests.

## Pull requests

Explain the learner-visible outcome, architecture decisions, tests actually run, and any checks still pending on GitHub. A prepared workflow is not evidence that it passed remotely.
