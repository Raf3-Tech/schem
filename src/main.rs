mod ast;
mod error;
mod parser;
mod validator;
mod emitter;

use std::fs;
use std::path::PathBuf;
use clap::{Parser, Subcommand};
use colored::Colorize;

use error::DiagLevel;

#[derive(Parser)]
#[command(
    name = "schem",
    version = "0.1.0",
    about = "A human- and LLM-readable DSL for PCB schematics",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a .schem file for errors without emitting any output
    Check {
        #[arg(help = "Path to the .schem file")]
        file: PathBuf,
    },

    /// Compile a .schem file to a KiCad netlist (.net)
    Build {
        #[arg(help = "Path to the .schem file")]
        file: PathBuf,

        #[arg(short, long, help = "Output path (defaults to <input>.net)")]
        output: Option<PathBuf>,
    },

    /// Pretty-print the parsed AST (useful for debugging the DSL)
    Dump {
        #[arg(help = "Path to the .schem file")]
        file: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Check { file }          => cmd_check(&file),
        Command::Build { file, output }  => cmd_build(&file, output),
        Command::Dump  { file }          => cmd_dump(&file),
    }
}

// ── check ─────────────────────────────────────────────────────────────────

fn cmd_check(path: &PathBuf) {
    let source = read_file(path);
    let schem  = parse_or_exit(&source, path);
    let report = validator::validate(&schem);

    print_diagnostics(path, &report.diagnostics);

    if report.has_errors() {
        eprintln!("\n{}", "schem: check failed".red().bold());
        std::process::exit(1);
    } else if report.diagnostics.is_empty() {
        println!("{} {}", "✓".green().bold(), format!("{} — no issues found", path.display()).bold());
    } else {
        println!(
            "\n{} {} (with {} warning(s))",
            "✓".yellow().bold(),
            path.display(),
            report.diagnostics.len()
        );
    }
}

// ── build ─────────────────────────────────────────────────────────────────

fn cmd_build(path: &PathBuf, output: Option<PathBuf>) {
    let source = read_file(path);
    let schem  = parse_or_exit(&source, path);
    let report = validator::validate(&schem);

    print_diagnostics(path, &report.diagnostics);

    if report.has_errors() {
        eprintln!("\n{}", "schem: build failed due to errors above".red().bold());
        std::process::exit(1);
    }

    let netlist = match emitter::kicad_net::emit(&schem) {
        Ok(n)  => n,
        Err(e) => {
            eprintln!("{}: {}", "emit error".red().bold(), e);
            std::process::exit(1);
        }
    };

    let out_path = output.unwrap_or_else(|| path.with_extension("net"));
    fs::write(&out_path, &netlist).unwrap_or_else(|e| {
        eprintln!("{}: {}", "write error".red().bold(), e);
        std::process::exit(1);
    });

    println!(
        "{} {} → {}",
        "✓".green().bold(),
        path.display(),
        out_path.display()
    );
    println!(
        "  {} nets  •  {} components  •  {} constraints",
        schem.nets.len(),
        schem.components.len(),
        schem.constraints.len()
    );
}

// ── dump ──────────────────────────────────────────────────────────────────

fn cmd_dump(path: &PathBuf) {
    let source = read_file(path);
    let schem  = parse_or_exit(&source, path);
    println!("{:#?}", schem);
}

// ── helpers ───────────────────────────────────────────────────────────────

fn read_file(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{}: {}: {}", "error".red().bold(), path.display(), e);
        std::process::exit(1);
    })
}

fn parse_or_exit(source: &str, path: &PathBuf) -> ast::Schematic {
    match parser::parse(source) {
        Ok(s)  => s,
        Err(e) => {
            eprintln!("{}: {}: {}", "parse error".red().bold(), path.display(), e);
            std::process::exit(1);
        }
    }
}

fn print_diagnostics(path: &PathBuf, diags: &[error::Diagnostic]) {
    for d in diags {
        let label = match d.level {
            DiagLevel::Error   => "error".red().bold(),
            DiagLevel::Warning => "warning".yellow().bold(),
        };
        eprintln!("{}: {}: {}", label, path.display(), d.message);
    }
}
