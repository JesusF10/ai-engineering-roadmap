use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use serde_json::{Value, json};
use tempfile::TempDir;

fn fixture() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fs::create_dir(root.join("data")).unwrap();
    fs::create_dir_all(root.join("content/journal")).unwrap();
    let tasks = [
        ("T-first", "to_do", vec![]),
        ("T-dependent", "queued", vec!["T-first"]),
        ("T-independent", "in_progress", vec![]),
        ("T-cancelled", "cancelled", vec![]),
        ("T-deferred", "backlog", vec!["T-first"]),
    ]
    .map(|(id, status, dependencies)| {
        json!({
            "id": id,
            "title": id,
            "description": "Fixture task",
            "status": status,
            "priority": "medium",
            "milestone_id": "M1",
            "competency_ids": [],
            "dependencies": dependencies,
            "acceptance_criteria": ["Fixture check"],
            "created_on": "2026-03-01"
        })
    });
    for (name, value) in [
        (
            "milestones",
            json!([{
                "id": "M1", "title": "Fixture milestone", "description": "Fixture description",
                "objectives": ["Objective"], "prerequisites": [], "completion_criteria": ["Criterion"],
                "status": "not_started"
            }]),
        ),
        (
            "projects",
            json!([{
                "id": "P1", "title": "Fixture project", "description": "Fixture description",
                "objectives": ["Objective"], "technologies": [], "milestone_ids": ["M1"],
                "competency_ids": [], "status": "proposed", "deliverables": [], "completion_criteria": ["Criterion"]
            }]),
        ),
        (
            "focus",
            json!({
                "active_milestone_id": "M1", "review_milestone_ids": [], "project_id": "P1",
                "objective": "Fixture objective", "considerations": []
            }),
        ),
        (
            "evidence",
            json!([{
                "id": "E-first", "title": "Fixture evidence", "description": "Fixture description",
                "recorded_on": "2026-03-03", "url": "https://example.com/evidence"
            }]),
        ),
        ("tasks", json!(tasks)),
        ("competencies", json!([])),
        ("resources", json!([])),
    ] {
        fs::write(
            root.join(format!("data/{name}.json")),
            serde_json::to_string_pretty(&value).unwrap() + "\n",
        )
        .unwrap();
    }
    directory
}

fn journey(root: &Path, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_journey"));
    command.arg("--root").arg(root).args(arguments);
    command
}

fn success(root: &Path, arguments: &[&str]) {
    let result = journey(root, arguments).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn assert_failed(output: Output, message: &str) {
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(message), "{error}");
}

#[test]
fn journal_drafts_preserve_existing_entries_and_do_not_count_as_published() {
    let directory = fixture();
    let root = directory.path();
    let date = "2026-03-03";
    let args = ["journal", "new", "--date", date];
    success(root, &args);
    let path = root.join("content/journal/2026-03-03.md");
    let draft = fs::read_to_string(&path).unwrap();
    assert!(draft.contains("date = 2026-03-03\ndraft = true"));
    let authored = draft + "\nUser-authored reflection.\n";
    fs::write(&path, &authored).unwrap();
    assert_failed(journey(root, &args).output().unwrap(), "already exists");
    assert_eq!(fs::read_to_string(&path).unwrap(), authored);
    assert_failed(
        journey(root, &["journal", "new", "--date", "2026-02-30"])
            .output()
            .unwrap(),
        "valid date",
    );

    success(root, &["analytics", "generate"]);
    let snapshot = root.join("data/generated/analytics.json");
    let analytics: Value = serde_json::from_slice(&fs::read(&snapshot).unwrap()).unwrap();
    assert_eq!(analytics["monthly_history"], json!([]));
    fs::write(&path, authored.replace("draft = true\n", "")).unwrap();
    success(root, &["analytics", "generate"]);
    let analytics: Value = serde_json::from_slice(&fs::read(&snapshot).unwrap()).unwrap();
    assert_eq!(analytics["monthly_history"][0]["journal_entries"], 1);
}

#[test]
fn completion_checks_dependencies_dates_and_evidence_and_is_safe_to_retry() {
    let directory = fixture();
    let root = directory.path();
    let path = root.join("data/tasks.json");
    let before = fs::read(&path).unwrap();
    for (id, date, evidence, diagnostic) in [
        (
            "T-dependent",
            "2026-03-03",
            "E-first",
            "dependency T-first is incomplete",
        ),
        (
            "T-first",
            "2026-02-28",
            "E-first",
            "before its creation date",
        ),
        ("T-first", "2026-03-03", "E-missing", "Unknown evidence ID"),
        ("T-cancelled", "2026-03-03", "E-first", "cancelled task"),
    ] {
        assert_failed(
            journey(
                root,
                &[
                    "tasks",
                    "complete",
                    id,
                    "--date",
                    date,
                    "--evidence",
                    evidence,
                ],
            )
            .output()
            .unwrap(),
            diagnostic,
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    let complete = [
        "tasks",
        "complete",
        "T-first",
        "--date",
        "2026-03-03",
        "--evidence",
        "E-first",
    ];
    success(root, &complete);
    let updated = fs::read(&path).unwrap();
    success(root, &complete);
    assert_eq!(fs::read(&path).unwrap(), updated);
    let original: Value = serde_json::from_slice(&before).unwrap();
    let records: Value = serde_json::from_slice(&updated).unwrap();
    assert_eq!(records[0]["status"], "completed");
    assert_eq!(records[0]["completed_on"], "2026-03-03");
    assert_eq!(records[0]["evidence_ids"], json!(["E-first"]));
    assert_eq!(
        records.as_array().unwrap()[1..],
        original.as_array().unwrap()[1..]
    );

    assert_failed(
        journey(
            root,
            &["tasks", "complete", "T-dependent", "--date", "2026-03-02"],
        )
        .output()
        .unwrap(),
        "before dependency T-first",
    );
    success(
        root,
        &["tasks", "complete", "T-dependent", "--date", "2026-03-03"],
    );
    success(root, &["validate"]);
}

#[test]
fn concurrent_completions_keep_both_updates() {
    let directory = fixture();
    let root = directory.path();
    let mut first = journey(
        root,
        &["tasks", "complete", "T-first", "--date", "2026-03-03"],
    )
    .spawn()
    .unwrap();
    let mut second = journey(
        root,
        &["tasks", "complete", "T-independent", "--date", "2026-03-03"],
    )
    .spawn()
    .unwrap();
    assert!(first.wait().unwrap().success());
    assert!(second.wait().unwrap().success());

    let saved = fs::read(root.join("data/tasks.json")).unwrap();
    let tasks: Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(tasks[0]["status"], "completed");
    assert_eq!(tasks[2]["status"], "completed");
}

#[test]
fn completion_unlocks_only_queued_follow_ups_for_the_site_and_cli() {
    let directory = fixture();
    let root = directory.path();

    let initial = journey(root, &["status"]).output().unwrap();
    assert!(initial.status.success());
    let initial = String::from_utf8(initial.stdout).unwrap();
    assert!(initial.contains("T-first"));
    assert!(!initial.contains("T-dependent"));

    success(
        root,
        &["tasks", "complete", "T-first", "--date", "2026-03-03"],
    );
    let current = journey(root, &["status"]).output().unwrap();
    assert!(current.status.success());
    let current = String::from_utf8(current.stdout).unwrap();
    assert!(current.contains("T-dependent"));
    assert!(!current.contains("T-deferred"));

    success(root, &["analytics", "generate"]);
    let snapshot = fs::read(root.join("data/generated/analytics.json")).unwrap();
    let analytics: Value = serde_json::from_slice(&snapshot).unwrap();
    assert_eq!(analytics["next_tasks"].as_array().unwrap().len(), 1);
    assert_eq!(analytics["next_tasks"][0]["id"], "T-dependent");
}
