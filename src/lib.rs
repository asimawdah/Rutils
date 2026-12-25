//! Shared helpers for the Rutils command suite.
//!
//! Terminal styling and renderable output are provided by `rs-rich`, a Rust
//! port of Python's Rich library.

use rich::Console;

/// Build a console that respects the CLI flag and the NO_COLOR convention.
///
/// Rutils treats even an empty NO_COLOR variable as opting out, preserving the
/// behavior of earlier releases.
pub fn new_console(disabled: bool) -> Console {
    let disable_color = disabled || std::env::var_os("NO_COLOR").is_some();
    Console::builder().no_color(disable_color).build()
}

/// Whether this console can emit ANSI colors to its output stream.
pub fn colors_enabled(console: &Console) -> bool {
    console.is_terminal() && console.color_system().is_some() && !console.no_color()
}

/// Render text using one of the suite's semantic styles.
///
/// The accepted codes keep existing command output stable while mapping them
/// to Rich markup. Brackets in filenames and other user-controlled text are
/// escaped so they cannot be interpreted as markup.
pub fn paint(value: impl AsRef<str>, code: &str, console: &Console) -> String {
    let style = match code {
        "36" => "cyan",
        "1;34" => "bold blue",
        "1;32" => "bold green",
        "31" => "red",
        "35" => "magenta",
        "2" => "dim",
        "1" => "bold",
        _ => return value.as_ref().to_owned(),
    };

    let escaped = value.as_ref().replace('[', "[[");
    console.render_str_to_string(&format!("[{style}]{escaped}[/]"))
}

/// Format a byte count using binary units.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::{human_size, new_console, paint};

    #[test]
    fn formats_bytes_without_rounding() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(512), "512 B");
    }

    #[test]
    fn formats_binary_units() {
        assert_eq!(human_size(1024), "1.0 KiB");
        assert_eq!(human_size(1024 * 1024), "1.0 MiB");
    }

    #[test]
    fn plain_console_preserves_markup_like_user_text() {
        let console = new_console(true);
        assert_eq!(
            paint("[bold red]file.rs", "36", &console),
            "[bold red]file.rs"
        );
    }
}
