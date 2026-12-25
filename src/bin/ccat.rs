use clap::Parser;
use rich::Console;
use rutils::{colors_enabled, new_console, paint};
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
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
    #[arg(short = 'n', long, conflicts_with = "raw")]
    line_numbers: bool,
    /// Print a filename heading before each input
    #[arg(short = 'H', long, conflicts_with = "raw")]
    show_filename: bool,
    /// Select a bundled Syntect theme
    #[arg(long, default_value = "base16-ocean.dark")]
    theme: String,
    /// Force a syntax by name or extension
    #[arg(long)]
    language: Option<String>,
    /// Disable ANSI colors
    #[arg(long)]
    no_color: bool,
    /// Write input bytes unchanged (cat-compatible output)
    #[arg(long, conflicts_with_all = ["line_numbers", "show_filename", "language"])]
    raw: bool,
}

fn open_input(name: &str) -> io::Result<Box<dyn Read>> {
    if name == "-" {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(File::open(name)?))
    }
}

fn copy_input(input: &mut dyn Read) -> io::Result<()> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    io::copy(input, &mut output)?;
    output.flush()
}

fn number_lines(input: &mut dyn Read) -> io::Result<()> {
    let mut reader = BufReader::new(input);
    let stdout = io::stdout();
    let mut output = stdout.lock();
    let mut line = Vec::new();
    let mut line_number = 1usize;

    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        write!(output, "{line_number:>4} | ")?;
        output.write_all(&line)?;
        line_number += 1;
    }
    output.flush()
}

fn render_colored(
    name: &str,
    bytes: &[u8],
    args: &Args,
    syntaxes: &SyntaxSet,
    themes: &ThemeSet,
    console: &Console,
) -> Result<(), String> {
    let stdout = io::stdout();
    let mut output = stdout.lock();

    // Preserve binary and non-UTF-8 files instead of corrupting them via decoding.
    let source = match std::str::from_utf8(bytes) {
        Ok(source) if !bytes.contains(&0) => source,
        _ => {
            output.write_all(bytes).map_err(|error| error.to_string())?;
            return output.flush().map_err(|error| error.to_string());
        }
    };

    let syntax = if let Some(language) = &args.language {
        syntaxes
            .find_syntax_by_name(language)
            .or_else(|| syntaxes.find_syntax_by_extension(language))
            .ok_or_else(|| format!("unknown language: {language}"))?
    } else {
        syntaxes
            .find_syntax_for_file(name)
            .ok()
            .flatten()
            .unwrap_or_else(|| syntaxes.find_syntax_plain_text())
    };
    let theme = themes.themes.get(&args.theme).ok_or_else(|| {
        format!(
            "unknown theme '{}'; available themes: {}",
            args.theme,
            themes.themes.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;
    let mut highlighter = HighlightLines::new(syntax, theme);

    for (index, line) in LinesWithEndings::from(source).enumerate() {
        let regions = highlighter
            .highlight_line(line, syntaxes)
            .map_err(|error| error.to_string())?;
        let highlighted = as_24_bit_terminal_escaped(&regions, false);
        if args.line_numbers {
            write!(
                output,
                "{} ",
                paint(format!("{:>4} │", index + 1), "2", console)
            )
            .map_err(|error| error.to_string())?;
        }
        write!(output, "{highlighted}").map_err(|error| error.to_string())?;
    }
    output.flush().map_err(|error| error.to_string())
}

fn process_file(
    name: &str,
    args: &Args,
    color: bool,
    syntaxes: &SyntaxSet,
    themes: &ThemeSet,
    console: &Console,
) -> io::Result<()> {
    let mut input = open_input(name)?;

    if args.raw || (!color && !args.line_numbers) {
        return copy_input(&mut input);
    }

    if !color {
        return number_lines(&mut input);
    }

    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes)?;
    render_colored(name, &bytes, args, syntaxes, themes, console).map_err(io::Error::other)
}

fn main() -> ExitCode {
    let args = Args::parse();
    let files = if args.files.is_empty() {
        vec!["-".to_owned()]
    } else {
        args.files.clone()
    };
    let console = new_console(args.no_color);
    let color = colors_enabled(&console);
    let syntaxes = SyntaxSet::load_defaults_newlines();
    let themes = ThemeSet::load_defaults();
    let mut failed = false;

    for name in &files {
        if args.show_filename {
            println!("{}", paint(format!("── {name} ──"), "2", &console));
        }

        if let Err(error) = process_file(name, &args, color, &syntaxes, &themes, &console) {
            eprintln!("ccat: {name}: {error}");
            failed = true;
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
