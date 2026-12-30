use std::collections::{HashMap, HashSet, VecDeque};

use crate::{LearningData, models::*};

pub fn validate(data: &LearningData) -> Vec<String> {
    let mut check = Validator::default();
    let milestones = check.register("milestone", data.milestones.iter().map(|item| &item.id));
    let competencies = check.register("competency", data.competencies.iter().map(|item| &item.id));
    let tasks = check.register("task", data.tasks.iter().map(|item| &item.id));
    let projects = check.register("project", data.projects.iter().map(|item| &item.id));
    let evidence = check.register("evidence", data.evidence.iter().map(|item| &item.id));
    check.register("resource", data.resources.iter().map(|item| &item.id));
    check.register(
        "deliverable",
        data.projects
            .iter()
            .flat_map(|project| project.deliverables.iter().map(|item| &item.id)),
    );

    for item in &data.milestones {
        check.required(
            &item.id,
            &[("title", &item.title), ("description", &item.description)],
        );
        check.required_list(&item.id, "objectives", &item.objectives);
        check.required_list(&item.id, "completion criteria", &item.completion_criteria);
        check.references(
            &item.id,
            "prerequisite milestone",
            &item.prerequisites,
            &milestones,
        );
        check.references(&item.id, "evidence", &item.evidence_ids, &evidence);
        check.evidence_required(
            &item.id,
            item.status == MilestoneStatus::Demonstrated,
            &item.evidence_ids,
        );
    }
    for item in &data.competencies {
        check.required(&item.id, &[("title", &item.title), ("topic", &item.topic)]);
        check.reference(&item.id, "milestone", &item.milestone_id, &milestones);
        check.references(&item.id, "evidence", &item.evidence_ids, &evidence);
        check.evidence_required(
            &item.id,
            item.status == CompetencyStatus::Demonstrated,
            &item.evidence_ids,
        );
    }
    for item in &data.tasks {
        check.required(
            &item.id,
            &[("title", &item.title), ("description", &item.description)],
        );
        check.required_list(&item.id, "acceptance criteria", &item.acceptance_criteria);
        check.reference(&item.id, "milestone", &item.milestone_id, &milestones);
        if let Some(id) = &item.project_id {
            check.reference(&item.id, "project", id, &projects);
        }
        check.references(&item.id, "competency", &item.competency_ids, &competencies);
        check.references(&item.id, "task dependency", &item.dependencies, &tasks);
        check.references(&item.id, "evidence", &item.evidence_ids, &evidence);
        if (item.status == TaskStatus::Completed) != item.completed_on.is_some() {
            check.errors.push(format!(
                "{}: completed_on must be set exactly when status is completed",
                item.id
            ));
        }
        if [item.completed_on, item.target_on]
            .into_iter()
            .flatten()
            .any(|date| date < item.created_on)
        {
            check.errors.push(format!(
                "{}: completion and target dates must be on or after created_on",
                item.id
            ));
        }
    }
    for item in &data.projects {
        check.required(
            &item.id,
            &[("title", &item.title), ("description", &item.description)],
        );
        check.required_list(&item.id, "objectives", &item.objectives);
        check.required_list(&item.id, "completion criteria", &item.completion_criteria);
        check.references(&item.id, "milestone", &item.milestone_ids, &milestones);
        check.references(&item.id, "competency", &item.competency_ids, &competencies);
        if !item.competency_ids.is_empty() && !item.competency_requirements.is_empty() {
            check.errors.push(format!(
                "{}: use competency_requirements or competency_ids",
                item.id
            ));
        }
        check.references(
            &item.id,
            "competency requirement",
            item.competency_requirements
                .iter()
                .map(|requirement| &requirement.competency_id),
            &competencies,
        );
        for requirement in &item.competency_requirements {
            let owner = format!("{}/{}", item.id, requirement.competency_id);
            check.required(
                &owner,
                &[("required evidence", &requirement.required_evidence)],
            );
            check.references(&owner, "evidence", &requirement.evidence_ids, &evidence);
            check.evidence_required(
                &owner,
                requirement.review_status.is_some(),
                &requirement.evidence_ids,
            );
        }
        check.references(&item.id, "evidence", &item.evidence_ids, &evidence);
        for url in [&item.repository_url, &item.demo_url].into_iter().flatten() {
            check.web_url(&item.id, url);
        }
        if item.status == ProjectStatus::Completed
            && (item.deliverables.is_empty()
                || item.deliverables.iter().any(|entry| !entry.completed))
        {
            check.errors.push(format!(
                "{}: a completed project needs completed deliverables",
                item.id
            ));
        }
        for entry in &item.deliverables {
            check.required(&entry.id, &[("title", &entry.title)]);
            check.references(&entry.id, "evidence", &entry.evidence_ids, &evidence);
            check.evidence_required(&entry.id, entry.completed, &entry.evidence_ids);
        }
    }
    for item in &data.resources {
        check.required(
            &item.id,
            &[("title", &item.title), ("domain", &item.domain)],
        );
        check.web_url(&item.id, &item.url);
        check.references(&item.id, "milestone", &item.milestone_ids, &milestones);
    }
    for item in &data.evidence {
        check.required(
            &item.id,
            &[("title", &item.title), ("description", &item.description)],
        );
        check.evidence_url(&item.id, &item.url);
    }
    let focus = &data.focus;
    check.required("focus", &[("objective", &focus.objective)]);
    check.reference(
        "focus",
        "active milestone",
        &focus.active_milestone_id,
        &milestones,
    );
    check.references(
        "focus",
        "review milestone",
        &focus.review_milestone_ids,
        &milestones,
    );
    check.reference("focus", "project", &focus.project_id, &projects);
    let completed_tasks = data
        .tasks
        .iter()
        .filter(|item| item.status == TaskStatus::Completed)
        .map(|item| item.id.as_str())
        .collect();
    for entry in &data.journal {
        let owner = format!("journal/{}", entry.date);
        check.required(&owner, &[("title", &entry.title)]);
        check.references(
            &owner,
            "milestone",
            &entry.references.milestone_ids,
            &milestones,
        );
        check.references(
            &owner,
            "competency",
            &entry.references.competency_ids,
            &competencies,
        );
        check.references(&owner, "project", &entry.references.project_ids, &projects);
        check.references(
            &owner,
            "completed task",
            &entry.references.completed_task_ids,
            &completed_tasks,
        );
        check.references(
            &owner,
            "evidence",
            &entry.references.evidence_ids,
            &evidence,
        );
    }
    check.acyclic(
        "task dependency",
        data.tasks
            .iter()
            .map(|item| (item.id.as_str(), item.dependencies.as_slice())),
    );
    check.acyclic(
        "milestone prerequisite",
        data.milestones
            .iter()
            .map(|item| (item.id.as_str(), item.prerequisites.as_slice())),
    );
    check.errors
}

#[derive(Default)]
struct Validator<'a> {
    ids: HashSet<&'a str>,
    errors: Vec<String>,
}

impl<'a> Validator<'a> {
    fn register(
        &mut self,
        kind: &str,
        entries: impl Iterator<Item = &'a String>,
    ) -> HashSet<&'a str> {
        entries
            .map(|id| {
                if id.is_empty()
                    || !id.as_bytes()[0].is_ascii_alphanumeric()
                    || !id
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                {
                    self.errors.push(format!("{kind}: invalid ID {id:?}"));
                }
                if !self.ids.insert(id) {
                    self.errors.push(format!("{kind}: duplicate ID {id:?}"));
                }
                id.as_str()
            })
            .collect()
    }

    fn required(&mut self, owner: &str, fields: &[(&str, &str)]) {
        for (field, value) in fields {
            if value.trim().is_empty() {
                self.errors.push(format!("{owner}: {field} is required"));
            }
        }
    }

    fn required_list(&mut self, owner: &str, field: &str, values: &[String]) {
        if values.is_empty() || values.iter().any(|value| value.trim().is_empty()) {
            self.errors
                .push(format!("{owner}: {field} must contain nonempty entries"));
        }
    }

    fn reference(&mut self, owner: &str, kind: &str, id: &str, allowed: &HashSet<&str>) {
        if !allowed.contains(id) {
            self.errors.push(format!("{owner}: unknown {kind} {id:?}"));
        }
    }

    fn references<'id>(
        &mut self,
        owner: &str,
        kind: &str,
        ids: impl IntoIterator<Item = &'id String>,
        allowed: &HashSet<&str>,
    ) {
        let mut seen = HashSet::new();
        for id in ids {
            self.reference(owner, kind, id, allowed);
            if !seen.insert(id) {
                self.errors.push(format!("{owner}: repeated {kind} {id:?}"));
            }
        }
    }

    fn evidence_required(&mut self, owner: &str, required: bool, ids: &[String]) {
        if required && ids.is_empty() {
            self.errors
                .push(format!("{owner}: supporting evidence is required"));
        }
    }

    fn web_url(&mut self, owner: &str, value: &str) {
        if !url::Url::parse(value)
            .is_ok_and(|url| matches!(url.scheme(), "https" | "http") && url.has_host())
        {
            self.errors
                .push(format!("{owner}: expected an HTTP(S) URL, got {value:?}"));
        }
    }

    fn evidence_url(&mut self, owner: &str, value: &str) {
        let Some(location) = value.strip_prefix("@/") else {
            self.web_url(owner, value);
            return;
        };
        let (path, fragment) = location.split_once('#').unwrap_or((location, ""));
        if !path.ends_with(".md")
            || path.contains(['\\', '?'])
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || fragment.contains('#')
        {
            self.errors
                .push(format!("{owner}: invalid evidence content link {value:?}"));
        }
    }

    fn acyclic<'graph>(
        &mut self,
        kind: &str,
        entries: impl Iterator<Item = (&'graph str, &'graph [String])>,
    ) {
        let entries: Vec<_> = entries.collect();
        let mut remaining: HashMap<_, _> = entries.iter().map(|(id, _)| (*id, 0usize)).collect();
        if remaining.len() != entries.len() {
            return;
        }
        let mut dependents = HashMap::<_, Vec<_>>::new();
        for &(id, dependencies) in &entries {
            for dependency in dependencies {
                if remaining.contains_key(dependency.as_str()) {
                    *remaining.get_mut(id).expect("registered graph node") += 1;
                    dependents.entry(dependency.as_str()).or_default().push(id);
                }
            }
        }
        let mut ready: VecDeque<_> = remaining
            .iter()
            .filter(|(_, count)| **count == 0)
            .map(|(&id, _)| id)
            .collect();
        let mut visited = 0;
        while let Some(id) = ready.pop_front() {
            visited += 1;
            for &dependent in dependents.get(id).into_iter().flatten() {
                let count = remaining.get_mut(dependent).expect("registered dependent");
                *count -= 1;
                if *count == 0 {
                    ready.push_back(dependent);
                }
            }
        }
        if visited != entries.len() {
            self.errors.push(format!("{kind} graph contains a cycle"));
        }
    }
}
