use journey_core::{Analytics, LearningData, models::TaskStatus};

pub fn status(data: &LearningData) {
    let milestone = &data.focus.active_milestone_id;
    let project = &data.focus.project_id;
    let active = data
        .milestones
        .iter()
        .find(|item| &item.id == milestone)
        .expect("validated focus milestone");
    let current = data
        .projects
        .iter()
        .find(|item| &item.id == project)
        .expect("validated focus project");

    println!("Current milestone   {}  {}", active.id, active.title);
    println!("Current project     {}  {}", current.id, current.title);
    println!("Current objective   {}", data.focus.objective);
    for review in &data.milestones {
        if data.focus.review_milestone_ids.contains(&review.id) {
            println!("Parallel review     {}  {}", review.id, review.title);
        }
    }

    println!("\nNext tasks");
    let mut ready = data
        .tasks
        .iter()
        .filter(|task| {
            task.status == TaskStatus::ToDo
                && (&task.milestone_id == milestone || task.project_id.as_ref() == Some(project))
                && task.dependencies.iter().all(|dependency| {
                    data.tasks
                        .iter()
                        .any(|item| item.id == *dependency && item.status == TaskStatus::Completed)
                })
        })
        .peekable();
    if ready.peek().is_none() {
        println!("No tasks are ready to start in the current focus.");
    }
    for task in ready {
        println!("{}  {}", task.id, task.title);
    }
}

pub fn progress(data: &LearningData) {
    let analytics = Analytics::from_learning_data(data);
    print_metric("Competencies demonstrated", &analytics.competencies);
    print_metric("Tasks completed", &analytics.tasks);
    println!("\nCompetencies by milestone");
    for milestone in &analytics.milestones {
        print_metric(milestone.title, &milestone.competencies);
    }
    println!("\nDeliverables by project");
    for project in &analytics.projects {
        print_metric(project.title, &project.deliverables);
    }
}

fn print_metric(label: &str, value: &journey_core::Progress) {
    if let Some(percent) = value.percent {
        println!("{label}  {}/{} ({percent}%)", value.count, value.total);
    } else {
        println!("{label}  No records");
    }
}
