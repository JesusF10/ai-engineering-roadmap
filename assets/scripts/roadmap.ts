const milestones = [...document.querySelectorAll<HTMLDetailsElement>("details[data-milestone]")];
const controls = document.querySelector<HTMLElement>("[data-roadmap-controls]");
const filter = controls?.querySelector<HTMLSelectElement>("[data-competency-filter]");
const count = document.querySelector<HTMLElement>("[data-roadmap-count]");
const empty = document.querySelector<HTMLElement>("[data-roadmap-empty]");

if (controls && filter && count && empty) {
  controls.hidden = false;

  for (const button of controls.querySelectorAll<HTMLButtonElement>("[data-roadmap-action]")) {
    button.addEventListener("click", () => {
      const open = button.dataset.roadmapAction === "expand";
      for (const milestone of milestones) {
        if (!milestone.hidden) {
          milestone.open = open;
        }
      }
    });
  }

  filter.addEventListener("change", () => applyFilter(filter.value, count, empty));

  function revealLinkedMilestone(): void {
    const target = document.getElementById(location.hash.slice(1));
    const milestone = target?.closest<HTMLDetailsElement>("details[data-milestone]");
    if (!target || !milestone) {
      return;
    }
    if (filter && count && empty && (target.hidden || milestone.hidden)) {
      filter.value = "";
      applyFilter("", count, empty);
    }
    milestone.open = true;
    target.scrollIntoView();
  }

  revealLinkedMilestone();
  window.addEventListener("hashchange", revealLinkedMilestone);
}

function applyFilter(
  status: string,
  count: HTMLElement,
  empty: HTMLElement,
): void {
  let visible = 0;
  for (const milestone of milestones) {
    let milestoneMatches = 0;
    for (const topic of milestone.querySelectorAll<HTMLElement>("[data-roadmap-topic]")) {
      let topicMatches = 0;
      for (const competency of topic.querySelectorAll<HTMLElement>("[data-competency-status]")) {
        competency.hidden = status !== "" && competency.dataset.competencyStatus !== status;
        if (!competency.hidden) {
          topicMatches += 1;
        }
      }
      topic.hidden = status !== "" && topicMatches === 0;
      milestoneMatches += topicMatches;
    }
    milestone.hidden = status !== "" && milestoneMatches === 0;
    if (status !== "" && !milestone.hidden) {
      milestone.open = true;
    }
    visible += milestoneMatches;
  }

  const noun = visible === 1 ? "competency" : "competencies";
  count.textContent = status ? `${visible} matching ${noun}` : "";
  empty.hidden = status === "" || visible !== 0;
}
