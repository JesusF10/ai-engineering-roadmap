use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

macro_rules! statuses {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($variant),+ }
    };
}

statuses!(MilestoneStatus {
    NotStarted,
    Review,
    InProgress,
    Demonstrated,
    Blocked
});
statuses!(CompetencyStatus {
    NotStarted,
    Review,
    InProgress,
    Practiced,
    Demonstrated,
    Blocked
});
statuses!(TaskStatus {
    Backlog,
    Queued,
    ToDo,
    InProgress,
    Blocked,
    Completed,
    Cancelled
});
statuses!(ProjectStatus {
    Proposed,
    Planned,
    InProgress,
    Blocked,
    Completed,
    Archived
});
statuses!(EvidenceReview {
    Accepted,
    NeedsRevision
});
statuses!(Priority { Low, Medium, High });
statuses!(ResourceFormat {
    Book,
    Course,
    Documentation,
    ResearchPaper,
    Repository,
    Article,
    Tutorial,
    Video
});

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Milestone {
    pub id: String,
    pub title: String,
    pub description: String,
    pub objectives: Vec<String>,
    pub prerequisites: Vec<String>,
    pub completion_criteria: Vec<String>,
    pub status: MilestoneStatus,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Competency {
    pub id: String,
    pub milestone_id: String,
    pub topic: String,
    pub title: String,
    pub status: CompetencyStatus,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub milestone_id: String,
    pub competency_ids: Vec<String>,
    pub project_id: Option<String>,
    pub dependencies: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub created_on: NaiveDate,
    pub completed_on: Option<NaiveDate>,
    pub target_on: Option<NaiveDate>,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: String,
    pub objectives: Vec<String>,
    pub technologies: Vec<String>,
    pub milestone_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub competency_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub competency_requirements: Vec<CompetencyRequirement>,
    pub status: ProjectStatus,
    pub deliverables: Vec<Deliverable>,
    pub completion_criteria: Vec<String>,
    pub repository_url: Option<String>,
    pub demo_url: Option<String>,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
    pub architecture_notes: Option<String>,
    pub evaluation_results: Option<String>,
    pub lessons_learned: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetencyRequirement {
    pub competency_id: String,
    pub required_evidence: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_status: Option<EvidenceReview>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deliverable {
    pub id: String,
    pub title: String,
    pub completed: bool,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub id: String,
    pub title: String,
    pub url: String,
    pub domain: String,
    pub topics: Vec<String>,
    pub milestone_ids: Vec<String>,
    pub format: ResourceFormat,
    pub priority: Priority,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    pub publication_year: Option<u16>,
    pub reading_note: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub id: String,
    pub title: String,
    pub description: String,
    pub recorded_on: NaiveDate,
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Focus {
    pub active_milestone_id: String,
    pub review_milestone_ids: Vec<String>,
    pub project_id: String,
    pub objective: String,
    pub considerations: Vec<String>,
}

#[derive(Debug)]
pub struct JournalMetadata {
    pub title: String,
    pub date: NaiveDate,
    pub draft: bool,
    pub references: JournalReferences,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct JournalReferences {
    #[serde(default)]
    pub milestone_ids: Vec<String>,
    #[serde(default)]
    pub competency_ids: Vec<String>,
    #[serde(default)]
    pub project_ids: Vec<String>,
    #[serde(default)]
    pub completed_task_ids: Vec<String>,
    #[serde(default)]
    pub evidence_ids: Vec<String>,
}
