interface SearchRecord {
  title: string;
  url: string;
  kind: string;
  description: string;
  titleKey: string;
  textKey: string;
}

const search = document.querySelector<HTMLElement>("[data-site-search]");
const index = document.querySelector<HTMLTemplateElement>("[data-search-index]");
const form = search?.querySelector("form");
const field = form?.querySelector<HTMLInputElement>("input[name=q]");
const status = search?.querySelector<HTMLElement>("[data-search-status]");
const results = search?.querySelector<HTMLUListElement>("[data-search-results]");

if (search && index && form && field && status && results) {
  const records = [...index.content.querySelectorAll("a")].map(toRecord);
  const render = () => renderResults(field.value, records, status, results);
  const restoreQuery = () => {
    const url = new URL(location.href);
    field.value = (url.searchParams.get("q") ?? "").slice(0, field.maxLength);
    render();
  };
  field.addEventListener("input", () => {
    const url = new URL(location.href);
    const query = field.value.trim();
    if (query) {
      url.searchParams.set("q", query);
    } else {
      url.searchParams.delete("q");
    }
    history.replaceState(null, "", url);
    render();
  });
  form.addEventListener("submit", (event) => event.preventDefault());
  window.addEventListener("popstate", restoreQuery);
  search.hidden = false;
  restoreQuery();
}

function normalize(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

function toRecord(link: HTMLAnchorElement): SearchRecord {
  const title = link.textContent.trim();
  const { kind = "", description = "", keywords = "" } = link.dataset;
  return {
    title,
    url: link.href,
    kind,
    description,
    titleKey: normalize(title),
    textKey: normalize([title, kind, description, keywords].join(" ")),
  };
}

function renderResults(
  query: string,
  records: SearchRecord[],
  status: HTMLElement,
  results: HTMLUListElement,
): void {
  const phrase = normalize(query.trim());
  const terms = phrase.split(/\s+/).filter(Boolean);
  if (terms.length === 0) {
    results.replaceChildren();
    status.textContent = "Search the roadmap, tasks, projects, journal, notes, and resources.";
    return;
  }

  const matches = records.filter(({ textKey }) => terms.every((term) => textKey.includes(term)));
  const score = ({ titleKey }: SearchRecord): number =>
    Number(titleKey.startsWith(phrase)) * 2 + Number(terms.every((term) => titleKey.includes(term)));
  matches.sort((left, right) => score(right) - score(left) || left.title.localeCompare(right.title));

  const limit = 30;
  results.replaceChildren(...matches.slice(0, limit).map(resultItem));
  if (matches.length === 0) {
    status.textContent = "No matching records.";
  } else if (matches.length > limit) {
    status.textContent = `Showing ${limit} of ${matches.length} matches. Refine your search to see more specific results.`;
  } else {
    status.textContent = matches.length === 1 ? "1 match" : `${matches.length} matches`;
  }
}

function resultItem(record: SearchRecord): HTMLLIElement {
  const item = document.createElement("li");
  item.className = "panel";

  const link = document.createElement("a");
  link.href = record.url;
  link.textContent = record.title;

  const summary = document.createElement("p");
  summary.textContent = record.description ? `${record.kind} · ${record.description}` : record.kind;
  summary.className = "mt-2 text-sm text-muted";

  item.append(link, summary);
  return item;
}
