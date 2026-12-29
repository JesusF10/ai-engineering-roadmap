const board = document.querySelector("[data-task-board]");
const form = board?.querySelector<HTMLFormElement>("[data-task-filters]");
const count = board?.querySelector<HTMLElement>("[data-task-count]");
const empty = board?.querySelector<HTMLElement>("[data-task-empty]");

if (form && count && empty) {
  initializeFilters(form, count, empty, [...document.querySelectorAll<HTMLElement>("[data-task]")]);
}

function initializeFilters(
  form: HTMLFormElement,
  count: HTMLElement,
  empty: HTMLElement,
  tasks: HTMLElement[],
): void {
  const selects = [...form.querySelectorAll("select")];

  if (tasks.length === 0) {
    return;
  }

  function render(): void {
    let visible = 0;
    for (const task of tasks) {
      task.hidden = selects.some(({ name, value }) => value !== "" && task.dataset[name] !== value);
      if (!task.hidden) {
        visible += 1;
      }
    }
    count.textContent = `${visible} of ${tasks.length} tasks`;
    empty.hidden = visible !== 0;
  }

  function updateUrl(clearHash: boolean): void {
    const url = new URL(location.href);
    for (const { name, value } of selects) {
      if (value) {
        url.searchParams.set(name, value);
      } else {
        url.searchParams.delete(name);
      }
    }
    if (clearHash) {
      url.hash = "";
    }
    if (url.href !== location.href) {
      history.replaceState(null, "", url);
    }
  }

  function restoreFromUrl(): void {
    const url = new URL(location.href);
    const target = tasks.find(({ id }) => `#${id}` === url.hash);
    for (const select of selects) {
      const value = url.searchParams.get(select.name) ?? "";
      const valid = [...select.options].some((option) => option.value === value);
      const matchesTarget = !target || value === "" || target.dataset[select.name] === value;
      select.value = valid && matchesTarget ? value : "";
    }
    render();
    updateUrl(false);
    if (target) {
      target.scrollIntoView();
    }
  }

  form.addEventListener("change", () => {
    render();
    updateUrl(true);
  });
  form.addEventListener("reset", (event) => {
    event.preventDefault();
    selects.forEach((select) => {
      select.value = "";
    });
    render();
    updateUrl(true);
  });
  window.addEventListener("hashchange", restoreFromUrl);
  window.addEventListener("popstate", restoreFromUrl);

  form.hidden = false;
  count.hidden = false;
  restoreFromUrl();
}
