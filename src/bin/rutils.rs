use clap::Parser;

/// Rutils: a collection of modern Unix-style command-line utilities.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// List all installed commands
    #[arg(short, long)]
    list: bool,
}

fn main() {
    let args = Args::parse();
    println!("Rutils {}", env!("CARGO_PKG_VERSION"));
    println!("Modern Unix-style command-line utilities, written in Rust.\n");
    if args.list {
        println!("lls    Colorized directory listing");
        println!("ccat   Syntax-highlighted file output");
        println!("ttree  Directory tree viewer");
    } else {
        println!("Commands:");
        println!("  lls    List directory contents");
        println!("  ccat   Print files with syntax highlighting");
        println!("  ttree  Display directory trees");
        println!("\nRun '<command> --help' for command-specific options.");
        println!("Run 'rutils --list' to list installed tools.");
    }
}
