use clap::Parser;
use rutils::{colors_enabled, paint};
use std::{
    collections::HashSet,
    fs,
    io,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about = "A colorful directory tree viewer")]
struct Args {
    /// Root directory
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Maximum depth below the root (0 shows only the root)
    #[arg(short = 'L', long, default_value_t = usize::MAX)]
    level: usize,
    /// Include hidden files and directories
    #[arg(short, long)]
    all: bool,
    /// Show directories only
    #[arg(short = 'd', long)]
    dirs_only: bool,
    /// Follow symbolic links to directories (cycles are prevented)
    #[arg(short = 'f', long)]
    follow_links: bool,
    /// Disable ANSI colors
    #[arg(long)]
    no_color: bool,
    /// Do not print the final entry counts
    #[arg(long)]
    no_summary: bool,
}

#[derive(Default)]
struct Counts {
    directories: usize,
    files: usize,
}

fn display_name(path: &Path, is_dir: bool, is_symlink: bool, color: bool) -> String {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    if is_symlink {
        paint(format!("{name}@"), "36", color)
    } else if is_dir {
        paint(format!("{name}/"), "1;34", color)
    } else {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if [
            "rs", "toml", "py", "js", "ts", "go", "c", "h", "json", "yaml", "yml", "md",
        ]
        .contains(&extension.as_str())
        {
            paint(name, "36", color)
        } else {
            name.into_owned()
        }
    }
}

fn walk(
    directory: &Path,
    prefix: &str,
    depth: usize,
    args: &Args,
    color: bool,
    visited: &mut HashSet<PathBuf>,
    counts: &mut Counts,
) -> io::Result<()> {
    if depth >= args.level {
        return Ok(());
    }

    let mut entries = fs::read_dir(directory)?
        .collect::<io::Result<Vec<_>>>()?
        .into_iter()
        .filter(|entry| {
            args.all || !entry.file_name().to_string_lossy().starts_with('.')
        })
        .collect::<Vec<_>>();

    entries.sort_by_key(|entry| {
        let kind = entry.file_type().ok();
        let is_directory = kind.as_ref().is_some_and(|kind| kind.is_dir())
            || (args.follow_links
                && kind.as_ref().is_some_and(|kind| kind.is_symlink())
                && entry.path().is_dir());
        (!is_directory, entry.file_name())
    });

    if args.dirs_only {
        entries.retain(|entry| {
            let kind = entry.file_type().ok();
            kind.as_ref().is_some_and(|kind| kind.is_dir())
                || (args.follow_links
                    && kind.as_ref().is_some_and(|kind| kind.is_symlink())
                    && entry.path().is_dir())
        });
    }

    let total = entries.len();
    for (index, entry) in entries.into_iter().enumerate() {
        let is_last = index + 1 == total;
        let branch = if is_last { "└── " } else { "├── " };
        let kind = entry.file_type()?;
        let is_symlink = kind.is_symlink();
        let is_directory = kind.is_dir()
            || (is_symlink && args.follow_links && entry.path().is_dir());

        if is_directory {
            counts.directories += 1;
        } else {
            counts.files += 1;
        }

        let mut label = display_name(&entry.path(), is_directory, is_symlink, color);
        if is_symlink {
            let target = fs::read_link(entry.path()).unwrap_or_default();
            label.push_str(&format!(" -> {}", target.display()));
        }
        println!("{prefix}{branch}{label}");

        if is_directory && (!is_symlink || args.follow_links) {
            let canonical = fs::canonicalize(entry.path()).unwrap_or_else(|_| entry.path());
            if visited.insert(canonical) {
                let next_prefix = if is_last {
                    format!("{prefix}    ")
                } else {
                    format!("{prefix}│   ")
                };
                walk(
                    &entry.path(),
                    &next_prefix,
                    depth + 1,
                    args,
                    color,
                    visited,
                    counts,
                )?;
            }
        }
    }
    Ok(())
}

fn run(args: Args) -> io::Result<Counts> {
    if !args.path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a directory", args.path.display()),
        ));
    }
    let color = colors_enabled(args.no_color);
    let root = args.path.display().to_string();
    println!("{}", paint(root, "1", color));

    let mut counts = Counts::default();
    let mut visited = HashSet::new();
    visited.insert(fs::canonicalize(&args.path).unwrap_or_else(|_| args.path.clone()));
    walk(
        &args.path,
        "",
        0,
        &args,
        color,
        &mut visited,
        &mut counts,
    )?;
    if !args.no_summary {
        println!(
            "\n{} directories, {} files",
            counts.directories, counts.files
        );
    }
    Ok(counts)
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ttree: {error}");
            ExitCode::FAILURE
        }
    }
}
