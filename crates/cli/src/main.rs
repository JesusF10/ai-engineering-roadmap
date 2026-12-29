mod reports;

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
    /// Show the current focus and tasks ready to start
    Status,
    /// Show competency, task, and deliverable progress
    Progress,
    /// Browse learning tasks
    Tasks {
        #[command(subcommand)]
        command: TasksCommand,
    },
    /// Browse roadmap competencies
    Skills {
        #[command(subcommand)]
        command: SkillsCommand,
    },
    /// Browse tracked projects
    Projects {
        #[command(subcommand)]
        command: ProjectsCommand,
    },
    /// Validate learning data and journal references
    Validate,
    /// Build the static site using the repository's npm pipeline
    Build,
    /// Work with generated learning analytics
    Analytics {
        #[command(subcommand)]
        command: AnalyticsCommand,
    },
}

#[derive(Subcommand)]
enum TasksCommand {
    /// List tasks with their statuses
    List,
    /// Print a task record as JSON
    Show { task_id: String },
}

#[derive(Subcommand)]
enum SkillsCommand {
    /// List competencies with their statuses and milestones
    List,
    /// Print a competency record as JSON
    Show { skill_id: String },
}

#[derive(Subcommand)]
enum ProjectsCommand {
    /// List project IDs, statuses, and titles
    List,
}

#[derive(Subcommand)]
enum AnalyticsCommand {
    /// Validate learning data and generate data/generated/analytics.json
    Generate,
}

fn main() -> ExitCode {
    let args = Args::parse();
    if matches!(args.command, Command::Build) {
        return build_site(&args.root);
    }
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
        Command::Status => reports::status(&data),
        Command::Progress => reports::progress(&data),
        Command::Tasks {
            command: TasksCommand::List,
        } => {
            for item in &data.tasks {
                println!("{}\t{:?}\t{}", item.id, item.status, item.title);
            }
        }
        Command::Tasks {
            command: TasksCommand::Show { task_id },
        } => {
            let Some(item) = data.tasks.iter().find(|item| item.id == task_id) else {
                eprintln!("Unknown task ID {task_id:?}");
                return ExitCode::FAILURE;
            };
            println!(
                "{}",
                serde_json::to_string_pretty(item).expect("serializable task")
            );
        }
        Command::Skills {
            command: SkillsCommand::List,
        } => {
            for item in &data.competencies {
                println!(
                    "{}\t{}\t{:?}\t{}",
                    item.id, item.milestone_id, item.status, item.title
                );
            }
        }
        Command::Skills {
            command: SkillsCommand::Show { skill_id },
        } => {
            let Some(item) = data.competencies.iter().find(|item| item.id == skill_id) else {
                eprintln!("Unknown competency ID {skill_id:?}");
                return ExitCode::FAILURE;
            };
            println!(
                "{}",
                serde_json::to_string_pretty(item).expect("serializable competency")
            );
        }
        Command::Projects {
            command: ProjectsCommand::List,
        } => {
            for item in &data.projects {
                println!("{}\t{:?}\t{}", item.id, item.status, item.title);
            }
        }
        Command::Validate => print_validation_summary(&data),
        Command::Build => unreachable!("build runs before loading records"),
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

fn build_site(root: &Path) -> ExitCode {
    match std::process::Command::new("npm")
        .args(["run", "build"])
        .current_dir(root)
        .status()
    {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Cannot start npm build in {}: {error}", root.display());
            ExitCode::FAILURE
        }
    }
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
