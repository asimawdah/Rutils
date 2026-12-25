# Contributing

Thanks for helping improve Rutils.

## Development setup

1. Install stable Rust with [rustup](https://rustup.rs/).
2. Clone the repository.
3. Run the checks before opening a pull request:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --bins
```

## Guidelines

- Keep each command focused and compatible with common Unix conventions.
- Preserve standard input/output behavior so commands work in pipelines.
- Respect `NO_COLOR` and provide a `--no-color` option for colorized commands.
- Add tests for new behavior and document every public option.
- Avoid claiming GNU compatibility unless behavior is verified against GNU coreutils.

Use conventional commit messages such as `feat: add size sorting`, `fix: avoid symlink loops`, and `docs: clarify installation`.
