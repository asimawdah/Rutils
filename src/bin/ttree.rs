use clap::Parser;
use rich::{Console, Tree};
use rutils::new_console;
use std::{
    collections::HashSet,
    fs::{self, DirEntry},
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

struct TreeEntry {
    entry: DirEntry,
    is_dir: bool,
    is_symlink: bool,
}

/// Escape user-controlled labels before passing them to Rich's markup parser.
fn tree_label(value: &str, style: Option<&str>) -> String {
    let escaped = value.replace('[', "[[");
    match style {
        Some(style) => format!("[{style}]{escaped}[/]"),
        None => escaped,
    }
}

fn read_entries(directory: &Path, args: &Args) -> io::Result<Vec<TreeEntry>> {
    let raw_entries = fs::read_dir(directory)?.collect::<io::Result<Vec<_>>>()?;
    let mut entries = raw_entries
        .into_iter()
        .filter(|entry| args.all || !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| {
            let file_type = entry.file_type()?;
            let is_symlink = file_type.is_symlink();
            let is_dir = file_type.is_dir()
                || (args.follow_links && is_symlink && entry.path().is_dir());

            Ok(TreeEntry {
                entry,
                is_dir,
                is_symlink,
            })
        })
        .collect::<io::Result<Vec<_>>>()?;

    if args.dirs_only {
        entries.retain(|entry| entry.is_dir);
    }
    Ok(entries)
}

fn walk(
    parent: &mut Tree,
    directory: &Path,
    depth: usize,
    args: &Args,
    visited: &mut HashSet<PathBuf>,
    counts: &mut Counts,
) -> io::Result<()> {
    if depth >= args.level {
        return Ok(());
    }

    let mut entries = read_entries(directory, args)?;
    entries.sort_by_key(|entry| (!entry.is_dir, entry.entry.file_name()));

    for item in entries {
        if item.is_dir {
            counts.directories += 1;
        } else {
            counts.files += 1;
        }

        let path = item.entry.path();
        let mut label = item.entry.file_name().to_string_lossy().into_owned();
        if item.is_symlink {
            label.push('@');
            let target = fs::read_link(&path)?;
            label.push_str(&format!(" -> {}", target.display()));
        } else if item.is_dir {
            label.push('/');
        }

        let style = if item.is_symlink {
            Some("cyan")
        } else if item.is_dir {
            Some("bold blue")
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
                Some("cyan")
            } else {
                None
            }
        };

        {
            let child = parent.add(tree_label(&label, style));
            if item.is_dir && (!item.is_symlink || args.follow_links) {
                let canonical = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                if visited.insert(canonical) {
                    walk(child, &path, depth + 1, args, visited, counts)?;
                }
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

    let console: Console = new_console(args.no_color);
    let root = args.path.display().to_string();
    let mut tree = Tree::new(tree_label(&root, Some("bold"))).guide_style("dim");

    let mut counts = Counts::default();
    let mut visited = HashSet::new();
    visited.insert(fs::canonicalize(&args.path).unwrap_or_else(|_| args.path.clone()));
    walk(
        &mut tree,
        &args.path,
        0,
        &args,
        &mut visited,
        &mut counts,
    )?;

    console.print(&tree);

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
