const milestones = document.querySelectorAll<HTMLDetailsElement>("details[data-milestone]");

for (const button of document.querySelectorAll<HTMLButtonElement>("button[data-roadmap-action]")) {
  button.hidden = false;
  button.addEventListener("click", () => {
    const open = button.dataset.roadmapAction === "expand";
    for (const milestone of milestones) {
      milestone.open = open;
    }
  });
}

function openLinkedMilestone(): void {
  const id = location.hash.slice(1);
  const target = document.getElementById(id);
  const milestone = target?.closest("details[data-milestone]");
  if (milestone instanceof HTMLDetailsElement) {
    milestone.open = true;
    target?.scrollIntoView();
  }
}

openLinkedMilestone();
window.addEventListener("hashchange", openLinkedMilestone);
