use std::collections::HashSet;

use chrono::NaiveDate;

use crate::{
    LearningData,
    models::{Task, TaskStatus},
};

pub struct TaskCompletion {
    pub date: NaiveDate,
    pub evidence_ids: Vec<String>,
}

impl LearningData {
    pub fn next_tasks(&self) -> impl Iterator<Item = &Task> {
        let completed: HashSet<_> = self
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Completed)
            .map(|task| task.id.as_str())
            .collect();
        self.tasks.iter().filter(move |task| {
            matches!(task.status, TaskStatus::ToDo | TaskStatus::Queued)
                && (task.milestone_id == self.focus.active_milestone_id
                    || task.project_id.as_ref() == Some(&self.focus.project_id))
                && task
                    .dependencies
                    .iter()
                    .all(|id| completed.contains(id.as_str()))
        })
    }

    /// Plan a completion against validated records. An existing matching completion is a no-op.
    pub fn plan_task_completion(
        &self,
        id: &str,
        date: Option<NaiveDate>,
        today: NaiveDate,
        evidence: &[String],
    ) -> Result<Option<TaskCompletion>, String> {
        let task = self
            .tasks
            .iter()
            .find(|task| task.id == id)
            .ok_or_else(|| format!("Unknown task ID {id:?}"))?;
        if task.status == TaskStatus::Completed {
            if date.is_some_and(|date| Some(date) != task.completed_on)
                || evidence.iter().any(|id| !task.evidence_ids.contains(id))
            {
                return Err(format!("{id} is already completed with different details"));
            }
            return Ok(None);
        }
        if task.status == TaskStatus::Cancelled {
            return Err(format!("Cannot complete cancelled task {id}"));
        }

        let completion_date = date.unwrap_or(today);
        if completion_date < task.created_on {
            return Err(format!(
                "Cannot complete {id} before its creation date {}",
                task.created_on
            ));
        }
        for dependency in &task.dependencies {
            let required = self
                .tasks
                .iter()
                .find(|item| item.id == *dependency)
                .ok_or_else(|| {
                    format!("Cannot complete {id}: dependency {dependency} does not exist")
                })?;
            if required.status != TaskStatus::Completed {
                return Err(format!(
                    "Cannot complete {id}: dependency {dependency} is incomplete"
                ));
            }
            if required
                .completed_on
                .is_some_and(|date| date > completion_date)
            {
                return Err(format!(
                    "Cannot complete {id} before dependency {dependency} was completed"
                ));
            }
        }
        let mut evidence_ids = task.evidence_ids.clone();
        for reference in evidence {
            if !self.evidence.iter().any(|entry| entry.id == *reference) {
                return Err(format!("Unknown evidence ID {reference:?}"));
            }
            if !evidence_ids.contains(reference) {
                evidence_ids.push(reference.clone());
            }
        }

        Ok(Some(TaskCompletion {
            date: completion_date,
            evidence_ids,
        }))
    }
}
