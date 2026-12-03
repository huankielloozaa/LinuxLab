# Contributing to Linux Lab

## Development workflow

1. Start from an up-to-date `main` branch.
2. Create a short-lived branch such as `feat/add-grep` or `fix/path-normalization`.
3. Keep commits small and describe one logical change in the imperative mood.
4. Open a pull request against `main`.

## Publish on Windows

If you maintain the repository and can push directly to `main`, run this from the repository root on that branch:

```powershell
.\publish.cmd
```

The script shows your changes and asks for a commit message before committing and pushing. It includes tracked changes and already staged files. To publish a new file, stage it with `git add` first. GitHub Actions rebuilds and publishes the site after the push. You can follow the deployment in [Actions](https://github.com/huankielloozaa/LinuxLab/actions/workflows/pages.yml).

## Required local checks

Set up the Windows toolchain using the [README](README.md), then run these checks from the repository root.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked -p linux-lab-engine
cargo check --locked -p linux-lab-wasm --target wasm32-unknown-unknown
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build.ps1
```

For interface changes, open the local preview and complete an affected lesson using only the keyboard. Check that reset restores the initial state and that you can complete the lesson again.

## Engine changes

Keep command execution confined to the virtual file system. For new syntax or command behavior, cover valid input and expected errors in parser or engine tests as applicable. When changing a lesson, test the resulting file tree or command output and include alternative valid solutions where relevant. See the [architecture overview](README.md#architecture) for the module boundaries.

## Pull requests

Describe the behavior that changes, why it changes, and which checks you ran.
