use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate};
use serde::Serialize;

use crate::{
    LearningData,
    models::{Competency, CompetencyStatus, Priority, TaskStatus},
};

#[derive(Serialize)]
pub struct Analytics<'a> {
    pub competencies: Progress,
    pub tasks: Progress,
    pub next_tasks: Vec<NextTask<'a>>,
    pub competency_statuses: Vec<StatusCount>,
    pub milestones: Vec<MilestoneProgress<'a>>,
    pub projects: Vec<ProjectProgress<'a>>,
    pub monthly_history: Vec<MonthlyActivity>,
    pub activity_calendar: Option<ActivityCalendar>,
    pub recent_evidence: Vec<DemonstratedEvidence<'a>>,
}

#[derive(Serialize)]
pub struct NextTask<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub priority: Priority,
}

#[derive(Serialize)]
pub struct Progress {
    pub count: usize,
    pub total: usize,
    pub percent: Option<f64>,
}

impl Progress {
    fn new(count: usize, total: usize) -> Self {
        Self {
            count,
            total,
            percent: (total > 0).then(|| (count as f64 / total as f64 * 1000.0).round() / 10.0),
        }
    }
}

#[derive(Serialize)]
pub struct StatusCount {
    pub status: CompetencyStatus,
    pub count: usize,
}

#[derive(Serialize)]
pub struct MilestoneProgress<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub competencies: Progress,
    pub completed_tasks: usize,
}

#[derive(Serialize)]
pub struct ProjectProgress<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub deliverables: Progress,
}

#[derive(Default, Serialize)]
pub struct MonthlyActivity {
    pub month: String,
    pub completed_tasks: usize,
    pub journal_entries: usize,
}

#[derive(Default, Serialize)]
pub struct DailyActivity {
    pub completed_tasks: usize,
    pub evidence_records: usize,
}

#[derive(Serialize)]
pub struct ActivityCalendar {
    pub month: String,
    pub leading_days: usize,
    pub days: Vec<CalendarDay>,
}

#[derive(Serialize)]
pub struct CalendarDay {
    pub date: NaiveDate,
    pub day: u32,
    pub activity: DailyActivity,
}

#[derive(Serialize)]
pub struct DemonstratedEvidence<'a> {
    pub competency_id: &'a str,
    pub competency_title: &'a str,
    pub recorded_on: NaiveDate,
    pub evidence_title: &'a str,
    pub evidence_url: &'a str,
}

impl<'a> Analytics<'a> {
    pub fn from_learning_data(data: &'a LearningData) -> Self {
        let mut monthly = BTreeMap::<(i32, u32), MonthlyActivity>::new();
        let mut daily = BTreeMap::<NaiveDate, DailyActivity>::new();

        let completed_tasks: Vec<_> = data
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Completed)
            .collect();
        for task in &completed_tasks {
            if let Some(date) = task.completed_on {
                month_entry(&mut monthly, date).completed_tasks += 1;
                daily.entry(date).or_default().completed_tasks += 1;
            }
        }
        for entry in data.journal.iter().filter(|entry| !entry.draft) {
            month_entry(&mut monthly, entry.date).journal_entries += 1;
        }
        for entry in &data.evidence {
            daily.entry(entry.recorded_on).or_default().evidence_records += 1;
        }

        let competency_statuses = [
            CompetencyStatus::NotStarted,
            CompetencyStatus::Review,
            CompetencyStatus::InProgress,
            CompetencyStatus::Practiced,
            CompetencyStatus::Demonstrated,
            CompetencyStatus::Blocked,
        ]
        .into_iter()
        .map(|status| StatusCount {
            status,
            count: data
                .competencies
                .iter()
                .filter(|skill| skill.status == status)
                .count(),
        })
        .collect();

        let milestones = data
            .milestones
            .iter()
            .map(|milestone| MilestoneProgress {
                id: &milestone.id,
                title: &milestone.title,
                competencies: competency_progress(
                    data.competencies
                        .iter()
                        .filter(|skill| skill.milestone_id == milestone.id),
                ),
                completed_tasks: completed_tasks
                    .iter()
                    .filter(|task| task.milestone_id == milestone.id)
                    .count(),
            })
            .collect();

        let projects = data
            .projects
            .iter()
            .map(|project| ProjectProgress {
                id: &project.id,
                title: &project.title,
                deliverables: Progress::new(
                    project
                        .deliverables
                        .iter()
                        .filter(|item| item.completed)
                        .count(),
                    project.deliverables.len(),
                ),
            })
            .collect();

        Self {
            competencies: competency_progress(data.competencies.iter()),
            tasks: Progress::new(
                completed_tasks.len(),
                data.tasks
                    .iter()
                    .filter(|task| task.status != TaskStatus::Cancelled)
                    .count(),
            ),
            next_tasks: data
                .next_tasks()
                .map(|task| NextTask {
                    id: &task.id,
                    title: &task.title,
                    priority: task.priority,
                })
                .collect(),
            competency_statuses,
            milestones,
            projects,
            monthly_history: monthly.into_values().rev().collect(),
            activity_calendar: latest_calendar_month(daily),
            recent_evidence: recent_evidence(data),
        }
    }
}

fn competency_progress<'a>(skills: impl Iterator<Item = &'a Competency>) -> Progress {
    let mut demonstrated = 0;
    let mut total = 0;
    for skill in skills {
        total += 1;
        if skill.status == CompetencyStatus::Demonstrated {
            demonstrated += 1;
        }
    }
    Progress::new(demonstrated, total)
}

fn month_entry(
    monthly: &mut BTreeMap<(i32, u32), MonthlyActivity>,
    date: NaiveDate,
) -> &mut MonthlyActivity {
    monthly
        .entry((date.year(), date.month()))
        .or_insert_with(|| MonthlyActivity {
            month: date.format("%Y-%m").to_string(),
            ..MonthlyActivity::default()
        })
}

fn latest_calendar_month(
    mut daily: BTreeMap<NaiveDate, DailyActivity>,
) -> Option<ActivityCalendar> {
    let (&latest, _) = daily.last_key_value()?;
    let first = latest.with_day(1)?;
    let days = std::iter::successors(Some(first), |date| date.succ_opt())
        .take_while(|date| date.month() == first.month())
        .map(|date| CalendarDay {
            date,
            day: date.day(),
            activity: daily.remove(&date).unwrap_or_default(),
        })
        .collect();

    Some(ActivityCalendar {
        month: first.format("%Y-%m").to_string(),
        leading_days: first.weekday().num_days_from_monday() as usize,
        days,
    })
}

fn recent_evidence(data: &LearningData) -> Vec<DemonstratedEvidence<'_>> {
    let evidence: HashMap<_, _> = data
        .evidence
        .iter()
        .map(|entry| (entry.id.as_str(), entry))
        .collect();
    let mut recent: Vec<_> = data
        .competencies
        .iter()
        .filter(|skill| skill.status == CompetencyStatus::Demonstrated)
        .filter_map(|skill| {
            let entry = skill
                .evidence_ids
                .iter()
                .filter_map(|id| evidence.get(id.as_str()))
                .max_by_key(|entry| (entry.recorded_on, entry.id.as_str()))?;
            Some(DemonstratedEvidence {
                competency_id: &skill.id,
                competency_title: &skill.title,
                recorded_on: entry.recorded_on,
                evidence_title: &entry.title,
                evidence_url: &entry.url,
            })
        })
        .collect();
    recent.sort_unstable_by(|left, right| {
        right
            .recorded_on
            .cmp(&left.recorded_on)
            .then(left.competency_id.cmp(right.competency_id))
    });
    recent.truncate(6);
    recent
}
