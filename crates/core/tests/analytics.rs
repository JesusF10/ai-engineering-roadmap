use std::path::Path;

use journey_core::{
    Analytics, LearningData,
    models::{CompetencyStatus, Evidence, TaskStatus},
};

fn repository_data() -> LearningData {
    LearningData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("load learning records")
}

#[test]
fn excludes_cancelled_tasks_and_separates_evidence_from_journal_frequency() {
    let mut data = repository_data();
    data.tasks.truncate(3);
    data.tasks[0].status = TaskStatus::Completed;
    data.tasks[0].completed_on = Some("2027-01-04".parse().unwrap());
    data.tasks[1].status = TaskStatus::Cancelled;
    data.tasks[1].completed_on = None;
    data.tasks[2].status = TaskStatus::ToDo;
    data.tasks[2].completed_on = None;
    data.journal.truncate(1);
    data.journal[0].date = "2027-02-01".parse().unwrap();
    data.journal[0].draft = false;
    data.evidence.clear();

    let analytics = Analytics::from_learning_data(&data);
    assert_eq!(analytics.tasks.count, 1);
    assert_eq!(analytics.tasks.total, 2);
    assert_eq!(analytics.tasks.percent, Some(50.0));
    assert_eq!(analytics.monthly_history[0].month, "2027-02");
    assert_eq!(analytics.monthly_history[0].journal_entries, 1);
    assert_eq!(analytics.monthly_history[1].completed_tasks, 1);
    let calendar = analytics.activity_calendar.unwrap();
    assert_eq!(calendar.month, "2027-01");
    assert_eq!(calendar.leading_days, 4);
    assert_eq!(calendar.days[3].activity.completed_tasks, 1);
    assert_eq!(calendar.days[3].activity.evidence_records, 0);
}

#[test]
fn reports_the_latest_evidence_for_demonstrated_competencies() {
    let mut data = repository_data();
    data.competencies.truncate(2);
    data.competencies[0].status = CompetencyStatus::Demonstrated;
    data.competencies[0].evidence_ids = vec!["E-early".into(), "E-latest".into()];
    data.competencies[1].status = CompetencyStatus::Practiced;
    data.competencies[1].evidence_ids = vec!["E-latest".into()];
    data.evidence = [("E-early", "2027-01-03"), ("E-latest", "2027-01-08")]
        .into_iter()
        .map(|(id, date)| Evidence {
            id: id.into(),
            title: id.into(),
            description: String::new(),
            recorded_on: date.parse().unwrap(),
            url: "https://example.com".into(),
        })
        .collect();

    let analytics = Analytics::from_learning_data(&data);
    assert_eq!(analytics.competencies.count, 1);
    assert_eq!(analytics.competencies.total, 2);
    assert_eq!(analytics.competencies.percent, Some(50.0));
    assert_eq!(analytics.recent_evidence.len(), 1);
    assert_eq!(analytics.recent_evidence[0].evidence_title, "E-latest");
}

#[test]
fn leaves_progress_undefined_when_no_records_exist() {
    let mut data = repository_data();
    data.competencies.clear();
    data.tasks.clear();
    data.projects[0].deliverables.clear();
    data.evidence.clear();
    data.journal.clear();

    let analytics = Analytics::from_learning_data(&data);
    assert_eq!(analytics.competencies.percent, None);
    assert_eq!(analytics.tasks.percent, None);
    assert_eq!(analytics.projects[0].deliverables.percent, None);
    assert!(analytics.activity_calendar.is_none());
    assert!(analytics.monthly_history.is_empty());
}
