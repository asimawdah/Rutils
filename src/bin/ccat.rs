use clap::Parser;
use rutils::{colors_enabled, paint};
use std::{
    fs,
    io::{self, Read, Write},
    process::ExitCode,
};
use syntect::{
    easy::HighlightLines,
    highlighting::ThemeSet,
    parsing::SyntaxSet,
    util::{as_24_bit_terminal_escaped, LinesWithEndings},
};

#[derive(Parser)]
#[command(version, about = "Print files with syntax highlighting")]
struct Args {
    /// Files to display; use - for standard input
    files: Vec<String>,
    /// Show line numbers
    #[arg(short = 'n', long)]
    line_numbers: bool,
    /// Select a bundled Syntect theme
    #[arg(long, default_value = "base16-ocean.dark")]
    theme: String,
    /// Force a syntax by name or extension
    #[arg(long)]
    language: Option<String>,
    /// Disable ANSI colors
    #[arg(long)]
    no_color: bool,
    /// Write input bytes unchanged
    #[arg(long)]
    raw: bool,
}

fn read_bytes(name: &str) -> io::Result<Vec<u8>> {
    if name == "-" {
        let mut bytes = Vec::new();
        io::stdin().read_to_end(&mut bytes)?;
        Ok(bytes)
    } else {
        fs::read(name)
    }
}

fn render(name: &str, bytes: &[u8], args: &Args, syntaxes: &SyntaxSet, themes: &ThemeSet) -> Result<(), String> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    if args.raw || (!colors_enabled(args.no_color) && !args.line_numbers) {
        output.write_all(bytes).map_err(|error| error.to_string())?;
        return Ok(());
    }

    let source = String::from_utf8_lossy(bytes);
    if !colors_enabled(args.no_color) {
        for (index, line) in LinesWithEndings::from(source.as_ref()).enumerate() {
            if args.line_numbers {
                write!(output, "{:>4} | ", index + 1).map_err(|error| error.to_string())?;
            }
            write!(output, "{line}").map_err(|error| error.to_string())?;
        }
        return output.flush().map_err(|error| error.to_string());
    }

    let syntax = if let Some(language) = &args.language {
        syntaxes
            .find_syntax_by_name(language)
            .or_else(|| syntaxes.find_syntax_by_extension(language))
            .ok_or_else(|| format!("unknown language: {language}"))?
    } else {
        syntaxes.find_syntax_for_file(name).ok().flatten()
            .unwrap_or_else(|| syntaxes.find_syntax_plain_text())
    };
    let theme = themes.themes.get(&args.theme).ok_or_else(|| {
        format!("unknown theme '{}'; available themes: {}", args.theme,
            themes.themes.keys().cloned().collect::<Vec<_>>().join(", "))
    })?;
    let mut highlighter = HighlightLines::new(syntax, theme);

    for (index, line) in LinesWithEndings::from(source.as_ref()).enumerate() {
        let regions = highlighter.highlight_line(line, syntaxes).map_err(|error| error.to_string())?;
        let highlighted = as_24_bit_terminal_escaped(&regions, false);
        if args.line_numbers {
            write!(output, "{} ", paint(format!("{:>4} │", index + 1), "2", true))
                .map_err(|error| error.to_string())?;
        }
        write!(output, "{highlighted}").map_err(|error| error.to_string())?;
    }
    output.flush().map_err(|error| error.to_string())
}

fn main() -> ExitCode {
    let args = Args::parse();
    let files = if args.files.is_empty() { vec!["-".to_owned()] } else { args.files.clone() };
    let syntaxes = SyntaxSet::load_defaults_newlines();
    let themes = ThemeSet::load_defaults();
    let mut failed = false;

    for (index, name) in files.iter().enumerate() {
        if files.len() > 1 {
            if index > 0 { println!(); }
            println!("{}", paint(format!("── {name} ──"), "2", colors_enabled(args.no_color)));
        }

        let bytes = match read_bytes(name) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("ccat: {name}: {error}");
                failed = true;
                continue;
            }
        };
        if let Err(error) = render(name, &bytes, &args, &syntaxes, &themes) {
            eprintln!("ccat: {name}: {error}");
            failed = true;
        }
    }

    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
