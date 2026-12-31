# Changelog

## Unreleased

### Added

- Set up the Rust workspace, Zola site, and Tailwind CSS and TypeScript builds.
- Added the initial learning records and journal entry, with `journey validate` for data and reference checks.
- Built the overview, roadmap, journal, filterable task list, and individual project tracking pages.
- Added competency status filtering, milestone objectives and prerequisites, and links between the roadmap, tasks, projects, and journal entries.
- Added a filterable learning resource library and a technical knowledge base for Markdown notes.
- Added site-wide search with shareable query links and results that link directly to learning records.
- Added `journey analytics generate` to validate source records and write a reproducible analytics snapshot.
- Added the learning analytics page and wired the overview and site builds to the generated snapshot.
- Added CLI commands to inspect current focus, progress, tasks, competencies, and projects, and to build the static site.
- Added dated journal drafts and task completion commands that preserve existing entries, validate dependencies and evidence, and support safe retries.
- Added GitHub Actions CI for Rust checks, the production build, and internal link and asset validation.
- Added GitHub Pages deployment from `main` using the artifact from the verified CI build.
- Documented the branch and commit workflow in [DEVELOPMET.md](DEVELOPMET.md).
- Added evidence links and review status to specification requirements, with direct links from the roadmap.
- Added 31 books with publisher links, reading notes, author search, and milestone associations.
- Added an eight-milestone reading guide and catalog source links for technical notes.
- Added a Roadmap.sh companion and competencies for model APIs, context engineering, evaluation, and LLM operations.

### Changed

- Reframed portfolio ideas as competency-based project specifications with evidence and acceptance criteria.
- Prioritized a deployed scientific retrieval and evaluation case study, with a single-estimator Python package for parallel practice.
- Queued follow-up tasks now appear in the overview and CLI when their dependencies are complete.
- Reviewed the first P4 planning evidence and clarified how to measure release latency and model cost.
- Queued the P1 environment and package setup tasks and clarified how P4 uses development and held-out evaluations.
