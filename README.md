# Rutils

**Modern Unix-style command-line utilities, written in Rust.**

Rutils brings useful terminal replacements together in one installable suite. Each command remains independently executable, while shared code keeps behavior and styling consistent.

> **Status: early development.** The first milestone focuses on `lls`, `ccat`, and `ttree`. GNU compatibility is not claimed.

## Terminal rendering

Rutils uses [rs-rich](https://crates.io/crates/rs-rich), a Rust port of Python's
Rich terminal-rendering library, for shared markup, styling, and table output.
The existing Syntect integration remains responsible for source-code
highlighting in `ccat`. `ttree` uses Rich's native tree renderer for nested
output and safely escapes markup-like file names.

## Commands

| Command | Description |
| --- | --- |
| `lls` | Colorized directory listing, sorting, long format, and Rich tables |
| `ccat` | Syntax-highlighted file output, line numbers, and stdin |
| `ttree` | Rich-rendered directory tree with depth limits and hidden-file support |
| `rutils` | Suite information and command discovery |

## Install all commands

Install Rust using [rustup](https://rustup.rs/), then run:

```bash
cargo install --git https://github.com/asimawdah/Rutils
```

**Access note:** this repository is public; the command can be installed directly from GitHub.

Or build from a local checkout:

```bash
git clone https://github.com/asimawdah/Rutils.git
cd Rutils
cargo install --path .
```

Cargo installs all four executables into `~/.cargo/bin`. Make sure this directory is in your `PATH`.

## Quick start

```bash
lls
lls -la --human-readable
lls -S ~/Downloads
lls --sort extension ~/projects
lls --table ~/projects

ccat src/bin/lls.rs
ccat -n Cargo.toml
git diff | ccat
ccat --raw image.png > image-copy.png

ttree .
ttree --level 2 --all
ttree --dirs-only ~/projects
ttree --level 1 --no-summary

rutils --list
```

## Command reference

### lls

```text
lls [OPTIONS] [PATH]

-a, --all              Include hidden entries
-l, --long             Show permissions and file sizes
    --human-readable   Format sizes using binary units
    --sort <MODE>      Sort by name, size, time, or extension
-S, --size-sort        Sort by size, largest first
-t, --time-sort        Sort by modification time, newest first
    --no-dirs-first    Disable directory grouping
    --table            Render entries as a Rich table
    --no-color         Disable ANSI colors
-h, --help             Print help
-V, --version          Print version
```

Directories are grouped before files by default. Symbolic links are marked with `@`; valid links are grouped by their target type. Use `--table` for a Rich-rendered table with entry type and human-readable size. Colors are enabled only for interactive terminals and are disabled when `NO_COLOR` is set.

### ccat

```text
ccat [OPTIONS] [FILES]...

-n, --line-numbers     Show line numbers
-H, --show-filename    Print a heading before each input
    --theme <THEME>    Select a bundled Syntect theme
    --language <NAME>  Force a syntax by name or extension
    --no-color         Disable ANSI colors
    --raw              Write input bytes unchanged
-h, --help             Print help
-V, --version          Print version
```

With no file arguments, `ccat` reads standard input. Use `-` to read stdin among multiple files. When syntax highlighting is active, files containing NUL bytes or invalid UTF-8 bypass text decoding. Raw and non-highlighted output is streamed to avoid buffering large files. Use `--raw` for byte-exact, cat-compatible output without headings or formatting. Syntax highlighting is provided by Syntect.

### ttree

```text
ttree [OPTIONS] [PATH]

-L, --level <N>       Maximum depth below the root (0 shows only root)
-a, --all             Include hidden entries
-d, --dirs-only       Show directories only
-f, --follow-links    Follow directory symlinks (cycle-safe)
    --no-color        Disable ANSI colors
    --no-summary      Hide the final entry counts
-h, --help            Print help
-V, --version         Print version
```

Symbolic links are shown with `@`. Directory symlinks are traversed only when `--follow-links` is supplied. Repeated canonical paths are not traversed again, preventing symlink cycles.

## Design principles

- One installation for the complete command suite.
- Independent binaries with predictable Unix-style behavior.
- Shared Rich-based terminal rendering, markup, and consistent styling.
- Respect `NO_COLOR`, pipes, standard input/output, and exit codes.
- Clear documentation, automated tests, and CI.
- Linux first; macOS and Windows support where platform APIs allow it.

## Development

Requirements: Rust 1.90 or newer and Cargo.

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --bins
```

## License

MIT. See [LICENSE](LICENSE).
