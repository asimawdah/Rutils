use clap::{Parser, ValueEnum};
use rutils::{colors_enabled, human_size, paint};
use std::{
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
    /// Include hidden entries
    #[arg(short, long)]
    all: bool,
    /// Use long listing format
    #[arg(short, long)]
    long: bool,
    /// Format file sizes with binary units (long format only)
    #[arg(long)]
    human_readable: bool,
    /// Sort entries by name, size, time, or extension
    #[arg(long, value_enum, default_value_t = SortBy::Name)]
    sort: SortBy,
    /// Sort by size, largest first (alias for --sort size)
    #[arg(short = 'S', long, conflicts_with_all = ["time_sort", "sort"])]
    size_sort: bool,
    /// Sort by modification time, newest first (alias for --sort time)
    #[arg(short = 't', long, conflicts_with_all = ["size_sort", "sort"])]
    time_sort: bool,
    /// Keep directories grouped before files (enabled by default)
    #[arg(long = "no-dirs-first", action = clap::ArgAction::SetFalse, default_value_t = true)]
    dirs_first: bool,
    /// Do not use terminal colors
    #[arg(long)]
    no_color: bool,
    /// Directory to list
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn name_for(path: &Path, is_dir: bool, executable: bool, color: bool) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if is_dir {
        paint(format!("{name}/"), "1;34", color)
    } else if executable {
        paint(name, "1;32", color)
    } else {
        let extension = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if ["zip", "gz", "tar", "xz", "7z", "bz2"].contains(&extension.as_str()) {
            paint(name, "31", color)
        } else if ["png", "jpg", "jpeg", "gif", "svg", "webp"].contains(&extension.as_str()) {
            paint(name, "35", color)
        } else {
            name.into_owned()
        }
    }
}

fn modified(meta: &fs::Metadata) -> SystemTime {
    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH)
}

fn run(args: Args) -> io::Result<()> {
    let color = colors_enabled(args.no_color);
    let mut entries = fs::read_dir(&args.path)?
        .filter_map(Result::ok)
        .filter(|entry| args.all || !entry.file_name().to_string_lossy().starts_with('.'))
        .collect::<Vec<_>>();

    entries.sort_by(|left, right| {
        let left_meta = left.metadata().ok();
        let right_meta = right.metadata().ok();
        let left_dir = left_meta.as_ref().is_some_and(|meta| meta.is_dir());
        let right_dir = right_meta.as_ref().is_some_and(|meta| meta.is_dir());

        // Directories are consistently grouped before files.
        if args.dirs_first && left_dir != right_dir {
            return right_dir.cmp(&left_dir);
        }

        let sort_by = if args.size_sort {
            SortBy::Size
        } else if args.time_sort {
            SortBy::Time
        } else {
            args.sort
        };
        match sort_by {
            SortBy::Name => left.file_name().to_string_lossy().to_lowercase()
                .cmp(&right.file_name().to_string_lossy().to_lowercase()),
            SortBy::Size => right_meta.as_ref().map(|meta| meta.len()).unwrap_or(0)
                .cmp(&left_meta.as_ref().map(|meta| meta.len()).unwrap_or(0)),
            SortBy::Time => {
                let left_time = left_meta.as_ref().map(modified).unwrap_or(SystemTime::UNIX_EPOCH);
                let right_time = right_meta.as_ref().map(modified).unwrap_or(SystemTime::UNIX_EPOCH);
                right_time.cmp(&left_time)
            }
            SortBy::Extension => left.path().extension().cmp(&right.path().extension())
                .then_with(|| left.file_name().cmp(&right.file_name())),
        }
    });

    for entry in entries {
        let path = entry.path();
        let metadata = entry.metadata()?;
        let is_dir = metadata.is_dir();
        #[cfg(unix)]
        let executable = {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let executable = false;

        let name = name_for(&path, is_dir, executable, color);
        if args.long {
            #[cfg(unix)]
            let permissions = {
                use std::os::unix::fs::PermissionsExt;
                let mode = metadata.permissions().mode();
                let mut text = String::with_capacity(10);
                text.push(if is_dir { 'd' } else { '-' });
                for (bit, ch) in [(0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
                                  (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
                                  (0o004, 'r'), (0o002, 'w'), (0o001, 'x')] {
                    text.push(if mode & bit != 0 { ch } else { '-' });
                }
                text
            };
            #[cfg(not(unix))]
            let permissions = if metadata.permissions().readonly() { "r--r--r--".to_owned() } else { "rw-rw-rw-".to_owned() };

            let size = if args.human_readable { human_size(metadata.len()) } else { metadata.len().to_string() };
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
