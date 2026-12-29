use std::{
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use journey_core::{Analytics, LearningData, validate};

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
    /// Work with generated learning analytics
    Analytics {
        #[command(subcommand)]
        command: AnalyticsCommand,
    },
}

#[derive(Subcommand)]
enum AnalyticsCommand {
    /// Validate learning data and generate data/generated/analytics.json
    Generate,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let data = match LearningData::load(&args.root) {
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

    match args.command {
        Command::Validate => print_validation_summary(&data),
        Command::Analytics {
            command: AnalyticsCommand::Generate,
        } => {
            let path = args.root.join("data/generated/analytics.json");
            if let Err(error) = write_analytics(&path, &Analytics::from_learning_data(&data)) {
                eprintln!("Cannot generate {}: {error}", path.display());
                return ExitCode::FAILURE;
            }
            println!("Generated {}", path.display());
        }
    }
    ExitCode::SUCCESS
}

fn print_validation_summary(data: &LearningData) {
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
}

fn write_analytics(path: &Path, analytics: &Analytics<'_>) -> io::Result<()> {
    use io::Write;

    let dir = path
        .parent()
        .expect("generated analytics path has a parent");
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut file, analytics)?;
    file.write_all(b"\n")?;
    file.persist(path)?;
    Ok(())
}
