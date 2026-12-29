use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;
use thiserror::Error;

use crate::models::*;

#[derive(Debug)]
pub struct LearningData {
    pub milestones: Vec<Milestone>,
    pub competencies: Vec<Competency>,
    pub tasks: Vec<Task>,
    pub projects: Vec<Project>,
    pub resources: Vec<Resource>,
    pub evidence: Vec<Evidence>,
    pub focus: Focus,
    pub journal: Vec<JournalMetadata>,
}

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid JSON in {path}: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("invalid journal front matter in {path}: {message}")]
    Journal { path: PathBuf, message: String },
}

impl LearningData {
    pub fn load(root: &Path) -> Result<Self, LoadError> {
        let data = root.join("data");
        Ok(Self {
            milestones: read_json(&data, "milestones.json")?,
            competencies: read_json(&data, "competencies.json")?,
            tasks: read_json(&data, "tasks.json")?,
            projects: read_json(&data, "projects.json")?,
            resources: read_json(&data, "resources.json")?,
            evidence: read_json(&data, "evidence.json")?,
            focus: read_json(&data, "focus.json")?,
            journal: read_journal(&root.join("content/journal"))?,
        })
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(data: &Path, file: &str) -> Result<T, LoadError> {
    let path = data.join(file);
    let contents = read(&path)?;
    serde_json::from_str(&contents).map_err(|source| LoadError::Json { path, source })
}

fn read(path: &Path) -> Result<String, LoadError> {
    fs::read_to_string(path).map_err(|source| LoadError::Read {
        path: path.to_owned(),
        source,
    })
}

fn read_journal(dir: &Path) -> Result<Vec<JournalMetadata>, LoadError> {
    #[derive(Deserialize)]
    struct FrontMatter {
        title: String,
        date: toml::value::Datetime,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        extra: JournalReferences,
    }

    let read_error = |source| LoadError::Read {
        path: dir.to_owned(),
        source,
    };
    let mut files = fs::read_dir(dir)
        .map_err(read_error)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(read_error)?;
    files.sort();
    files
        .iter()
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "md")
                && path.file_name().is_some_and(|name| name != "_index.md")
        })
        .map(|path| {
            let error = |message| LoadError::Journal {
                path: path.clone(),
                message,
            };
            let text = read(path)?;
            let mut lines = text.lines();
            if lines.next() != Some("+++") {
                return Err(error("expected opening +++ delimiter".into()));
            }
            let mut header = String::new();
            loop {
                match lines.next() {
                    Some("+++") => break,
                    Some(line) => {
                        header.push_str(line);
                        header.push('\n');
                    }
                    None => return Err(error("expected closing +++ delimiter".into())),
                }
            }
            let front: FrontMatter =
                toml::from_str(&header).map_err(|source| error(source.to_string()))?;
            let date_text = front.date.to_string();
            let date = date_text
                .parse()
                .map_err(|_| error("expected a YYYY-MM-DD date".into()))?;
            if path.file_stem().and_then(|name| name.to_str()) != Some(date_text.as_str()) {
                return Err(error("filename must match the front matter date".into()));
            }
            Ok(JournalMetadata {
                title: front.title,
                date,
                draft: front.draft,
                references: front.extra,
            })
        })
        .collect()
}
