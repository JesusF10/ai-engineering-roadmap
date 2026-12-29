use std::{
    error::Error,
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

use chrono::{Local, NaiveDate};
use journey_core::models::TaskStatus;
use serde_json::{Value, json};

use crate::load_validated;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn parse_date(value: &str) -> std::result::Result<NaiveDate, String> {
    let invalid = || format!("expected a valid date in YYYY-MM-DD format, got {value:?}");
    let date = value.parse::<NaiveDate>().map_err(|_| invalid())?;
    if value.len() != 10 || date.to_string() != value {
        return Err(invalid());
    }
    Ok(date)
}

pub fn new_journal(root: &Path, date: NaiveDate) -> Result<()> {
    load_validated(root)?;
    let dir = root.join("content/journal");
    let path = dir.join(format!("{date}.md"));
    let mut draft = tempfile::NamedTempFile::new_in(&dir)?;
    write!(
        draft,
        r#"+++
title = "Learning journal for {date}"
date = {date}
draft = true
+++

## Activities

## Evidence

## Reflections

## Next steps
"#
    )?;
    draft.as_file().sync_all()?;
    draft.persist_noclobber(&path).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            format!("A journal entry already exists at {}", path.display())
        } else {
            format!("Cannot create {}: {}", path.display(), error.error)
        }
    })?;
    println!("Created draft {}", path.display());
    Ok(())
}

pub fn complete_task(
    root: &Path,
    id: &str,
    date: Option<NaiveDate>,
    evidence: &[String],
) -> Result<()> {
    let dir = root.join("data");
    let path = dir.join("tasks.json");
    // Keep the lock on a separate file so replacing tasks.json never changes the lock inode.
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(".tasks.lock"))?;
    lock.lock()?;

    let original = fs::read(&path)?;
    let data = load_validated(root)?;
    let Some(completion) =
        data.plan_task_completion(id, date, Local::now().date_naive(), evidence)?
    else {
        println!("{id} is already completed");
        return Ok(());
    };

    let mut records: Vec<Value> = serde_json::from_slice(&original)?;
    let record = records
        .iter_mut()
        .find(|value| value["id"] == id)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("{id} is missing from {}", path.display()))?;
    record.insert("status".into(), json!(TaskStatus::Completed));
    record.insert("completed_on".into(), json!(completion.date));
    if !completion.evidence_ids.is_empty() {
        record.insert("evidence_ids".into(), json!(completion.evidence_ids));
    }

    let mut updated = tempfile::NamedTempFile::new_in(&dir)?;
    updated
        .as_file()
        .set_permissions(fs::metadata(&path)?.permissions())?;
    serde_json::to_writer_pretty(&mut updated, &records)?;
    updated.write_all(b"\n")?;
    updated.as_file().sync_all()?;
    if fs::read(&path)? != original {
        return Err(format!(
            "{} changed during the update. Retry the command.",
            path.display()
        )
        .into());
    }
    updated.persist(&path)?;
    println!("Completed {id} on {}", completion.date);
    Ok(())
}
