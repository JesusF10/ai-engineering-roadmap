const filters = document.querySelector<HTMLElement>("[data-resource-filters]");
const count = document.querySelector<HTMLElement>("[data-resource-count]");
const empty = document.querySelector<HTMLElement>("[data-resource-empty]");

if (filters && count && empty) {
  initializeFilters(filters, count, empty);
}

function initializeFilters(filters: HTMLElement, count: HTMLElement, empty: HTMLElement): void {
  const selects = [...filters.querySelectorAll<HTMLSelectElement>("select[name]")];
  const groups = [...document.querySelectorAll<HTMLElement>("[data-resource-group]")];
  const resources = [...document.querySelectorAll<HTMLElement>("[data-resource]")];

  function render(): void {
    for (const resource of resources) {
      resource.hidden = selects.some(({ name, value }) => {
        if (!value) {
          return false;
        }
        if (name === "topic" || name === "milestone") {
          return !resource.querySelector(`[data-${name}="${CSS.escape(value)}"]`);
        }
        return resource.dataset[name] !== value;
      });
    }
    for (const group of groups) {
      group.hidden = !group.querySelector("[data-resource]:not([hidden])");
    }
    const visible = resources.filter((resource) => !resource.hidden).length;
    count.textContent = `${visible} of ${resources.length} resources`;
    empty.hidden = visible > 0;
  }

  filters.addEventListener("change", render);
  filters.querySelector("[data-resource-reset]")?.addEventListener("click", () => {
    for (const select of selects) {
      select.value = "";
    }
    render();
  });

  filters.hidden = false;
  render();
}
