use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use journey_core::{LearningData, validate};

#[derive(Parser)]
#[command(
    version,
    about = "Maintain the AI Engineering Journey learning records"
)]
struct Args {
    #[arg(long, global = true, default_value = ".", help = "Repository root")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate learning data and journal references
    Validate,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match args.command {
        Command::Validate => validate_repository(args.root),
    }
}

fn validate_repository(root: PathBuf) -> ExitCode {
    let data = match LearningData::load(&root) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let errors = validate(&data);
    if !errors.is_empty() {
        eprintln!("Validation failed with {} issue(s):", errors.len());
        for error in errors {
            eprintln!("- {error}");
        }
        return ExitCode::FAILURE;
    }
    println!(
        "Validated {} milestones, {} competencies, {} tasks, {} projects, {} resources, {} evidence records, and {} journal entries.",
        data.milestones.len(),
        data.competencies.len(),
        data.tasks.len(),
        data.projects.len(),
        data.resources.len(),
        data.evidence.len(),
        data.journal.len()
    );
    ExitCode::SUCCESS
}
