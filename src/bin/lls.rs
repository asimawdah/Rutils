use clap::{Parser, ValueEnum};
use rich::{Console, Table};
use rutils::{human_size, new_console, paint};
use std::{
    ffi::OsString,
    fs,
    io,
    path::{Path, PathBuf},
    process::ExitCode,
    time::SystemTime,
};

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SortBy {
    Name,
    Size,
    Time,
    Extension,
}

#[derive(Parser)]
#[command(version, about = "A colorful, human-friendly directory listing tool")]
struct Args {
    /// Include hidden entries (names beginning with a dot)
    #[arg(short, long)]
    all: bool,
    /// Use long listing format
    #[arg(short, long)]
    long: bool,
    /// Format file sizes with binary units (long format only)
    #[arg(long)]
    human_readable: bool,
    /// Sort entries by name, size, time, or extension
    #[arg(long, value_enum)]
    sort: Option<SortBy>,
    /// Sort by size, largest first
    #[arg(short = 'S', long, conflicts_with_all = ["time_sort", "sort"])]
    size_sort: bool,
    /// Sort by modification time, newest first
    #[arg(short = 't', long, conflicts_with_all = ["size_sort", "sort"])]
    time_sort: bool,
    /// Disable grouping directories before files
    #[arg(long = "no-dirs-first", action = clap::ArgAction::SetFalse, default_value_t = true)]
    dirs_first: bool,
    /// Render entries as a Rich table
    #[arg(long, conflicts_with = "long")]
    table: bool,
    /// Disable ANSI colors
    #[arg(long)]
    no_color: bool,
    /// File or directory to list
    #[arg(default_value = ".")]
    path: PathBuf,
}

struct ListingEntry {
    name: OsString,
    path: PathBuf,
    metadata: fs::Metadata,
    is_dir: bool,
    is_symlink: bool,
}

fn modified(metadata: &fs::Metadata) -> SystemTime {
    metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH)
}

fn display_name(entry: &ListingEntry, console: &Console) -> String {
    let name = entry.name.to_string_lossy().into_owned();
    if entry.is_symlink {
        paint(format!("{name}@"), "36", console)
    } else if entry.is_dir {
        paint(format!("{name}/"), "1;34", console)
    } else {
        #[cfg(unix)]
        let executable = {
            use std::os::unix::fs::PermissionsExt;
            entry.metadata.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let executable = false;

        if executable {
            return paint(name, "1;32", console);
        }

        let extension = entry
            .path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ["zip", "gz", "tar", "xz", "7z", "bz2"].contains(&extension.as_str()) {
            paint(name, "31", console)
        } else if ["png", "jpg", "jpeg", "gif", "svg", "webp"].contains(&extension.as_str()) {
            paint(name, "35", console)
        } else {
            name
        }
    }
}

fn collect_entries(args: &Args) -> io::Result<Vec<ListingEntry>> {
    if !args.path.is_dir() {
        let path = args.path.clone();
        let file_type = fs::symlink_metadata(&path)?.file_type();
        let metadata = fs::metadata(&path).or_else(|_| fs::symlink_metadata(&path))?;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_os_string();
        return Ok(vec![ListingEntry {
            name,
            path,
            is_dir: metadata.is_dir(),
            is_symlink: file_type.is_symlink(),
            metadata,
        }]);
    }

    let mut entries = Vec::new();
    for result in fs::read_dir(&args.path)? {
        let entry = result?;
        let name = entry.file_name();
        if !args.all && name.to_string_lossy().starts_with('.') {
            continue;
        }

        let path = entry.path();
        let file_type = entry.file_type()?;
        // Follow valid symlinks for sorting and directory grouping. Fall back
        // to symlink metadata so broken links can still be listed.
        let metadata = fs::metadata(&path).or_else(|_| fs::symlink_metadata(&path))?;

        entries.push(ListingEntry {
            name,
            path,
            is_dir: metadata.is_dir(),
            is_symlink: file_type.is_symlink(),
            metadata,
        });
    }

    Ok(entries)
}

fn run(args: Args) -> io::Result<()> {
    let console = new_console(args.no_color);
    let mut entries = collect_entries(&args)?;

    entries.sort_by(|left, right| {
        if args.dirs_first && left.is_dir != right.is_dir {
            return right.is_dir.cmp(&left.is_dir);
        }

        let sort_by = if args.size_sort {
            SortBy::Size
        } else if args.time_sort {
            SortBy::Time
        } else {
            args.sort.unwrap_or(SortBy::Name)
        };

        match sort_by {
            SortBy::Name => left
                .name
                .to_string_lossy()
                .to_lowercase()
                .cmp(&right.name.to_string_lossy().to_lowercase()),
            SortBy::Size => right.metadata.len().cmp(&left.metadata.len()),
            SortBy::Time => modified(&right.metadata).cmp(&modified(&left.metadata)),
            SortBy::Extension => left
                .path
                .extension()
                .cmp(&right.path.extension())
                .then_with(|| left.name.cmp(&right.name)),
        }
    });

    if args.table {
        let mut table = Table::new().title("Directory listing");
        table.add_column("Name");
        table.add_column("Type");
        table.add_column("Size");

        for entry in &entries {
            let name = entry.name.to_string_lossy().into_owned();
            let kind = if entry.is_symlink {
                "Symlink"
            } else if entry.is_dir {
                "Directory"
            } else {
                "File"
            };
            let size = human_size(entry.metadata.len());
            table.add_row(&[&name, kind, &size]);
        }

        console.print(&table);
        return Ok(());
    }

    for entry in entries {
        let name = display_name(&entry, &console);
        if args.long {
            #[cfg(unix)]
            let permissions = {
                use std::os::unix::fs::PermissionsExt;
                let mode = entry.metadata.permissions().mode();
                let mut text = String::with_capacity(10);
                text.push(if entry.is_symlink {
                    'l'
                } else if entry.is_dir {
                    'd'
                } else {
                    '-'
                });
                for bit in [
                    0o400, 0o200, 0o100, 0o040, 0o020, 0o010, 0o004, 0o002, 0o001,
                ] {
                    let mask = if bit & 0o444 != 0 {
                        'r'
                    } else if bit & 0o222 != 0 {
                        'w'
                    } else {
                        'x'
                    };
                    text.push(if mode & bit != 0 { mask } else { '-' });
                }
                text
            };
            #[cfg(not(unix))]
            let permissions = if entry.metadata.permissions().readonly() {
                "r--r--r--".to_owned()
            } else {
                "rw-rw-rw-".to_owned()
            };

            let size = if args.human_readable {
                human_size(entry.metadata.len())
            } else {
                entry.metadata.len().to_string()
            };
            println!("{permissions} {:>10} {name}", size);
        } else {
            println!("{name}");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lls: {error}");
            ExitCode::FAILURE
        }
    }
}
