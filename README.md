# AI Engineering Journey

A competency-driven learning roadmap, journal, and portfolio for applied AI engineering. Zola renders the static site from version-controlled Markdown and JSON. The Rust CLI validates learning records before the site builds.

## Start here

Check [current focus](data/focus.json) or run `cargo run --locked --bin journey -- status` to see the active milestone, project, and tasks ready to start. The [reading guide](content/resources/reading-guide.md) pairs milestones with books and practice ideas. The [Roadmap.sh companion](content/resources/roadmap-sh.md) suggests topics to revisit while working on projects.

## What the roadmap covers

Each milestone defines objectives, prerequisites, and completion criteria. Tasks make the work actionable, and evidence such as tests, evaluation reports, or deployed artifacts supports competency progress. The roadmap moves at the pace of demonstrated work, with no fixed schedule.

| Milestone | Focus |
| --- | --- |
| M1 · Python & Software Engineering | Typed, modular Python, packaging, and reproducible tests |
| M2 · Mathematics & Statistical Learning | Loss functions, gradients, numerical behavior, and generalization |
| M3 · Classical Machine Learning | Baselines, held-out evaluation, model comparisons, and error analysis |
| M4 · Deep Learning | Neural network training, optimization, and failure analysis |
| M5 · Backend Engineering & System Design | Validated inference APIs, service tests, and deployment |
| M6 · Generative AI & LLM Engineering | Retrieval, grounded responses, and evaluation |
| M7 · AI Infrastructure & MLOps | Automated delivery, monitoring, cost measurement, and rollback |
| M8 · Professional AI Systems | Requirements, architecture trade-offs, and an evidence-backed case study |

## Key files

| Path | What to find there |
| --- | --- |
| [`data/focus.json`](data/focus.json) | Current milestone, parallel review, project, and objective |
| [`data/milestones.json`](data/milestones.json) and [`data/competencies.json`](data/competencies.json) | Roadmap structure, milestone completion criteria, and individual skill statuses |
| [`data/tasks.json`](data/tasks.json) | Work queue, dependencies, acceptance criteria, and task completion records |
| [`data/projects.json`](data/projects.json) and [`content/projects/`](content/projects/) | Portfolio specifications, deliverables, and project-specific evidence requirements |
| [`data/evidence.json`](data/evidence.json) | Links to artifacts that support recorded progress |
| [`data/resources.json`](data/resources.json) | Books and other resources linked to roadmap topics |
| [`content/journal/`](content/journal/) and [`content/knowledge/`](content/knowledge/) | Dated learning check-ins and technical reference notes |
| [`AGENTS.md`](AGENTS.md) and [`DEVELOPMET.md`](DEVELOPMET.md) | Repository maintenance, local checks, and deployment workflow |

## Local development

Use stable Rust with Cargo, Node.js 22 or later with npm, and Zola 0.22.1. See the [Zola release](https://github.com/getzola/zola/releases/tag/v0.22.1) for binaries.

```sh
npm ci
npm run dev
```

Open http://127.0.0.1:1111. The preview validates the records, generates analytics, and compiles the frontend assets at startup. After editing Tailwind or TypeScript sources, run `npm run build:assets` in another terminal. Run `npm run analytics` after editing learning records to refresh the snapshot.

```sh
cargo run --locked --bin journey -- validate
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
npm run build
```

The production build validates records, generates `data/generated/analytics.json`, compiles CSS and JavaScript, and writes the site to `public/`. Use `npm run build -- --base-url https://example.com/subpath` to verify a different hosting path.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/core/` | Typed records, file loading, and validation |
| `crates/cli/` | The `journey` command |
| `templates/` and `zola.toml` | Zola page layouts and site configuration |
| `assets/` | Tailwind CSS and TypeScript sources |

Learning statuses live in `data/`. Keep IDs stable and record progress only when there is supporting evidence. Journal entries use `content/journal/YYYY-MM-DD.md` with TOML front matter. Build outputs and compiled assets are generated locally.

## Journey CLI

Run the commands from the repository root. Prefix each example with `cargo run --locked --bin journey --` to run it directly from the workspace.

```sh
journey status
journey progress
journey tasks list
journey tasks show T-create-repository
journey skills list
journey skills show C-M3-linear-regression
journey projects list
journey validate
journey analytics generate
journey build
```

The `show` commands print JSON records. `journey build` runs the same pipeline as `npm run build`. If running from another directory, pass `--root /path/to/ai-engineering-roadmap`.

### Record a learning update

Use `journey journal new --date YYYY-MM-DD` to create a draft for the date you report. If a file already exists for that date, update it in place. Add the reported activities and evidence, then remove `draft = true` when the entry is ready for the site and journal counts.

Use `journey tasks complete T-create-repository` once the task meets its acceptance criteria. The command uses your local date, or you can pass `--date YYYY-MM-DD`. Supply `--evidence E-ID` for an existing evidence record. A task can be completed when its dependencies are complete and it has not been cancelled. After the update, run `journey validate` and `journey analytics generate` to refresh the snapshot or run `journey build` to verify the site as well.

## Using the site

The overview and `journey status` show **Next tasks** from the active milestone or current project. A task marked `to_do` or `queued` appears when all its dependencies are complete. Use `queued` for planned follow-up work and `backlog` for work you’re deliberately deferring.

The Analytics page shows demonstrated competencies, project deliverables, completed tasks, and journal frequency. Its activity calendar reflects task completions and recorded evidence. A journal entry on its own contributes only to journal frequency.

Use the Tasks page to filter by status, priority, milestone, or project. The URL carries the selected filters so the view can be reopened or shared. Task and project links lead back to their related records on the site.

The Knowledge base supports book notes linked to their sources, competencies, and projects.

## Project specifications

The project pages describe required capabilities, acceptance criteria, and artifacts. Each competency has a specific evidence requirement. Mark a competency demonstrated when you can substantiate it with evidence from the implementation.

Attach submitted evidence to the matching requirement with `evidence_ids`. The site shows it as pending review until you set `review_status` to `accepted` or `needs_revision`. Reviewing an artifact leaves the competency's overall status to be assessed separately.

Use a public HTTP(S) URL for external evidence or a content reference such as `@/projects/P4.md#first-release-scope` for an artifact on this site.

P4 is the first case study planned for deployment. Start by preparing a versioned corpus manifest for the two photoelectric-effect sources in the [P4 specification](content/projects/P4.md#candidate-corpus). Record source URLs, revisions, attribution, any adaptations, and stable passage IDs. Use the corpus to define the evaluation before tuning retrieval. Keep P1 to one tested estimator for parallel practice. P3 covers deeper model training as a separate learning track.

Develop each implementation in its own GitHub repository, which may be under a different account. Choose the implementation name when you create that repository. Add `repository_url` to the specification once the repository exists.

When adding a specification to `data/projects.json`, use a descriptive capability as the title. Give each `competency_requirements` entry a `competency_id` and `required_evidence`. Add a Markdown page under `content/projects/` named after its ID, such as `P1.md`. Set `extra.project_id` to that ID and give the page a lowercase slug.

For branch and commit conventions, see [DEVELOPMET.md](DEVELOPMET.md). Project changes are recorded in [CHANGELOG.md](CHANGELOG.md).
