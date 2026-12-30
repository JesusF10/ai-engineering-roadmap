use std::path::Path;

use journey_core::{LearningData, models::CompetencyStatus, validate};

fn repository_data() -> LearningData {
    LearningData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("load version-controlled learning records")
}

#[test]
fn repository_records_are_valid() {
    let errors = validate(&repository_data());
    assert!(errors.is_empty(), "{errors:#?}");
}

#[test]
fn rejects_duplicate_ids_across_entity_types() {
    let mut data = repository_data();
    data.tasks[0].id = data.projects[0].id.clone();
    let errors = validate(&data);
    assert!(errors.iter().any(|error| error.contains("duplicate ID")));
}

#[test]
fn rejects_invalid_references_even_when_id_exists_in_another_entity_type() {
    let mut data = repository_data();
    let project_id = data.projects[0].id.clone();
    data.competencies[0].milestone_id = project_id.clone();
    let errors = validate(&data);
    assert!(
        errors
            .iter()
            .any(|error| error.contains(&format!("unknown milestone {project_id:?}")))
    );
}

#[test]
fn rejects_circular_task_dependencies() {
    let mut data = repository_data();
    let first = data.tasks[0].id.clone();
    let second = data.tasks[1].id.clone();
    data.tasks[0].dependencies = vec![second];
    data.tasks[1].dependencies = vec![first];
    assert!(
        validate(&data)
            .iter()
            .any(|error| error == "task dependency graph contains a cycle")
    );
}

#[test]
fn rejects_demonstrated_competencies_without_evidence() {
    let mut data = repository_data();
    data.competencies[0].status = CompetencyStatus::Demonstrated;
    data.competencies[0].evidence_ids.clear();
    let message = format!(
        "{}: supporting evidence is required",
        data.competencies[0].id
    );
    assert!(validate(&data).contains(&message));
}

#[test]
fn rejects_invalid_statuses_and_dates_during_deserialization() {
    let data = repository_data();
    let mut task = serde_json::to_value(&data.tasks[0]).unwrap();
    task["status"] = "finished".into();
    assert!(serde_json::from_value::<journey_core::models::Task>(task.clone()).is_err());
    task["status"] = "to_do".into();
    task["created_on"] = "2026-02-30".into();
    assert!(serde_json::from_value::<journey_core::models::Task>(task).is_err());
}

#[test]
fn validates_competency_evidence_requirements_for_project_specs() {
    use journey_core::models::{CompetencyRequirement, EvidenceReview};

    let mut data = repository_data();
    let project = &mut data.projects[0];
    let id = project.id.clone();
    project.competency_ids.clear();
    project.competency_requirements = vec![
        CompetencyRequirement {
            competency_id: data.competencies[0].id.clone(),
            required_evidence: "An executable test verifies the behavior.".into(),
            evidence_ids: vec!["E-unknown".into()],
            review_status: None,
        },
        CompetencyRequirement {
            competency_id: "C-unknown".into(),
            required_evidence: " ".into(),
            evidence_ids: vec![],
            review_status: Some(EvidenceReview::Accepted),
        },
        CompetencyRequirement {
            competency_id: data.competencies[0].id.clone(),
            required_evidence: "Duplicate requirement.".into(),
            evidence_ids: vec![],
            review_status: None,
        },
    ];
    let errors = validate(&data);
    assert!(errors.contains(&format!(
        "{id}: unknown competency requirement \"C-unknown\""
    )));
    assert!(errors.contains(&format!("{id}/C-unknown: required evidence is required")));
    assert!(errors.contains(&format!("{id}/C-unknown: supporting evidence is required")));
    assert!(errors.contains(&format!(
        "{id}/{}: unknown evidence \"E-unknown\"",
        data.competencies[0].id
    )));
    assert!(errors.contains(&format!(
        "{id}: repeated competency requirement {:?}",
        data.competencies[0].id
    )));
}
