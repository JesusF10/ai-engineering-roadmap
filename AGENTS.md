# Repository Guidelines

## Project Structure

AI Engineering Journey is a competency-driven learning roadmap, journal, and portfolio. Zola builds the static site from version-controlled Markdown and JSON. The Rust `journey` CLI validates records, reports progress, and generates analytics.

Put domain models, validation, and analytics in `crates/core/` and CLI commands in `crates/cli/`. Keep authoritative learning records in `data/`, Markdown content in `content/`, and Tera templates in `templates/`. Use `assets/` for Tailwind and TypeScript source files and `static/` for site assets. Place Rust integration tests under the relevant crate's `tests/` directory.

## Build and Development

Run `git diff --check` before submitting documentation changes. Run these commands from the repository root.

- `cargo fmt --all -- --check` checks Rust formatting. `cargo clippy --locked --workspace --all-targets -- -D warnings` runs Rust lint checks.
- `cargo test --locked --workspace` runs Rust unit and integration tests.
- After `npm ci`, use `npm run dev` for local preview or `npm run build` for the production site. Both generate validated analytics and compile assets before running Zola. The GitHub Pages workflow verifies and deploys builds from `main`.

## Style and Testing

Use rustfmt defaults, including four-space indentation, with `snake_case` for Rust modules and functions. Use `YYYY-MM-DD.md` for journal entries. Keep domain logic out of templates and use base-URL-aware links for GitHub Pages.

Name Rust tests after the behavior they verify, such as `rejects_duplicate_task_ids`. Cover invalid references, task dependencies, progress calculations, and journal history preservation. For site changes, check internal navigation and direct page links under the deployment subpath.

## Commits and Pull Requests

Use short, imperative commit subjects such as `Add task validation`. Describe the change, list checks run, link relevant issues, and include screenshots for visible changes.

## Learning Data and Privacy

Keep progress competency-driven and record achievements only when supported by evidence. Preserve prior journal entries and user-authored notes. Keep credentials, private datasets, and confidential academic material outside the repository.

For a learning update, inspect the current focus with `journey status` and check for an existing journal entry for the reported date. Use `journey journal new --date YYYY-MM-DD` to create a draft when needed. Record the reported work and link any supplied evidence. Remove `draft = true` when the entry is ready for the site and journal counts.

Update tasks, competency statuses, deliverables, and focus when the check-in supports the change. Use `journey tasks complete TASK_ID` once the acceptance criteria are met and dependencies are complete. Finish with `journey validate` and `journey analytics generate`. Run `journey` from the workspace by replacing `journey` in each example with `cargo run --locked --bin journey --`.
