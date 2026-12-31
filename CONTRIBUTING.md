# Contributing to rInstaller

Thank you for your interest in contributing to **rInstaller**!

## Development Setup

1. Install the latest stable Rust toolchain via [rustup](https://rustup.rs/).
2. On Linux, install GUI development libraries if building with `--features gui`:
   ```bash
   sudo apt-get update && sudo apt-get install -y pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev
   ```
3. Build and run tests:
   ```bash
   cargo test --workspace
   cargo build --release -p rinstaller-packer
   cargo build --release -p rinstaller-stub -p rinstaller-control --features gui
   ```

## Before Submitting a Pull Request

Please make sure all CI checks pass locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p rinstaller-ui -p rinstaller-stub -p rinstaller-control --features gui -- -D warnings
cargo test --workspace
```

- Follow [Conventional Commits](https://www.conventionalcommits.org/) for commit messages (`feat:`, `fix:`, `docs:`, `chore:`).
- Keep changes focused and add unit tests in `crates/rinstaller-core/tests/` or crate test modules for new behavior.

## License

By contributing, you agree that your contributions will be dual-licensed under **MIT OR Apache-2.0**.
