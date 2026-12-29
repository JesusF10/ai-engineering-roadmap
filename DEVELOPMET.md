# Development Guide

Follow the [README](README.md) for toolchain requirements and local preview commands. Run commands from the repository root.

## Branches and commits

- Start each feature or fix from its intended base on a dedicated branch. Use names such as `feature/roadmap-journal` or `fix/journal-links`.
- Commit each meaningful, verified change separately. Use an imperative subject such as `Link journal entries to the roadmap`. Stage the files that belong to the change.
- Add user-visible changes under **Unreleased** in [CHANGELOG.md](CHANGELOG.md). Move those entries to a dated version heading when a release is tagged.
- When opening a pull request, summarize the change and list the checks you ran. Include screenshots for visible changes when useful.

## Checks before committing

For Rust or learning-record changes, run:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked --bin journey -- validate
```

For changes that affect the site, run `npm run build` and check the relevant pages and links under the GitHub Pages repository subpath. Test interactive features in a browser. Run `git diff --cached --check` after staging.

## Technical notes

Write technical reference notes in `content/knowledge/` as Markdown with TOML front matter. Set `title` and optionally `description`. Use `[extra]` for `category`, `competency_ids`, and `project_ids` when they apply. The site builds the contents from Markdown headings and uses the linked records from `data/`.

## Project repositories

Develop each portfolio project in its own GitHub repository. Keep learning records and progress updates here, and link to the project's repository through `repository_url` in `data/projects.json`.

## GitHub Actions

Local checks are available now. The Phase D plan covers continuous integration and GitHub Pages deployment.
