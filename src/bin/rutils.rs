use clap::Parser;
use rich::{Console, Table};
use rutils::new_console;

/// Rutils: a collection of modern Unix-style command-line utilities.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// List all installed commands
    #[arg(short, long)]
    list: bool,
}

fn command_table() -> Table {
    let mut table = Table::new();
    table.add_column("Command");
    table.add_column("Description");
    table.add_row(&["lls", "Colorized directory listing"]);
    table.add_row(&["ccat", "Syntax-highlighted file output"]);
    table.add_row(&["ttree", "Directory tree viewer"]);
    table
}

fn main() {
    let args = Args::parse();
    let console: Console = new_console(false);

    console.print_str(&format!("[bold cyan]Rutils {}[/]", env!("CARGO_PKG_VERSION")));
    console.print_str("[dim]Modern Unix-style command-line utilities, written in Rust.[/]");

    if !args.list {
        console.print_str("");
        console.print_str("Commands:");
    }

    console.print(&command_table());

    if !args.list {
        console.print_str("");
        console.print_str("[dim]Run '<command> --help' for command-specific options.[/]");
        console.print_str("[dim]Run 'rutils --list' to list installed tools.[/]");
    }
}
