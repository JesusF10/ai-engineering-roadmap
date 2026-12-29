# Repository Guidelines

## Project Structure

AI Engineering Journey is a personal learning roadmap and portfolio. The repository is at the specification stage. `README.md` introduces the project, and `PROMPT.md` describes the planned Zola site and Rust CLI.

As the project is scaffolded, put domain models, validation, and analytics in `crates/core/` and CLI commands in `crates/cli/`. Keep version-controlled learning records in `data/`, Markdown content in `content/`, and Tera templates in `templates/`. Use `assets/` for Tailwind and TypeScript source files and `static/` for site assets. Place Rust integration tests under the relevant crate's `tests/` directory.

## Build and Development

Run `git diff --check` before submitting documentation changes. Once the Cargo workspace and Zola configuration exist, use these commands from the repository root.

- `cargo fmt --all -- --check` checks Rust formatting. `cargo clippy --workspace --all-targets` runs Rust lint checks.
- `cargo test --workspace` runs Rust unit and integration tests.
- `zola serve` previews the site locally. `zola build` generates the static site after data validation, analytics generation, and asset compilation.

## Style and Testing

Use rustfmt defaults, including four-space indentation, with `snake_case` for Rust modules and functions. Use `YYYY-MM-DD.md` for journal entries. Keep domain logic out of templates and use base-URL-aware links for GitHub Pages.

Name Rust tests after the behavior they verify, such as `rejects_duplicate_task_ids`. Cover invalid references, task dependencies, progress calculations, and journal history preservation. For site changes, check internal navigation and direct page links under the deployment subpath.

## Commits and Pull Requests

Git history currently contains only `Initial commit`. Use short, imperative subjects such as `Add task validation`. Describe the change, list checks run, link relevant issues, and include screenshots for visible changes.

## Learning Data and Privacy

Keep progress competency-driven and record achievements only when supported by evidence. Preserve prior journal entries and user-authored notes. Keep credentials, private datasets, and confidential academic material outside the repository.
