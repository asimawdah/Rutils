# Rutils

**Modern Unix-style command-line utilities, written in Rust.**

Rutils brings useful terminal replacements together in one installable suite. Each command remains independently executable, while shared code keeps behavior and styling consistent.

> **Status: early development.** The first milestone focuses on three commands: `lls`, `ccat`, and `ttree`. Rutils does not claim full GNU compatibility.

## Included commands

| Command | Description |
| --- | --- |
| `lls` | Colorized directory listing, sorting, and long format |
| `ccat` | Syntax-highlighted file output, line numbers, and stdin |
| `ttree` | Directory tree with depth limits and hidden-file support |
| `rutils` | Suite information and command discovery |

## Install all commands

Install Rust using [rustup](https://rustup.rs/), then run:

```bash
cargo install --git https://github.com/asimawdah/Rutils
```

Or build from a local checkout:

```bash
git clone https://github.com/asimawdah/Rutils.git
cd Rutils
cargo install --path .
```

Cargo installs the executables into `~/.cargo/bin`. Make sure this directory is in your `PATH`.

## Quick start

```bash
lls
lls -lah
lls --sort size ~/Downloads

ccat src/bin/lls.rs
ccat -n Cargo.toml
git diff | ccat

ttree .
ttree --level 2 --all
ttree --dirs-only ~/projects

rutils --help
```

## Design principles

- One installation for the complete command suite.
- Independent binaries with predictable Unix-style behavior.
- Shared terminal/color helpers and consistent conventions.
- Respect `NO_COLOR`, pipes, standard input/output, and exit codes.
- Clear documentation, automated tests, and CI.
- Linux first; macOS and Windows support where platform APIs allow it.

## Development

Requirements: stable Rust and Cargo.

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --bins
```

## License

MIT. See [LICENSE](LICENSE).
