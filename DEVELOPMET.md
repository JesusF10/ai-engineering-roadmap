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

For changes that affect the site, run `npm run build` and `python3 scripts/check_site.py` with Python 3.11 or later. The checker uses the base URL from `zola.toml` and verifies local pages, anchors, and referenced assets. If you override the base URL during the build, pass the same URL to the checker with `--base-url`. Test interactive features in a browser. Run `git diff --cached --check` after staging.

## Technical notes

Write technical reference notes in `content/knowledge/` as Markdown with TOML front matter. Set `title` and optionally `description`. Use `[extra]` for `category`, `competency_ids`, `project_ids`, and `resource_ids` when they apply. The site builds the contents from Markdown headings and uses the linked records from `data/`.

For a book note, cite the edition and chapter or page. Explain an idea in your own words, describe where you applied it, and record the result and one limitation. Use an ID from `data/resources.json` to link the book, for example `resource_ids = ["R-book-evals-for-ai-engineers"]`.

## Project repositories

Develop each portfolio project in its own GitHub repository. Keep learning records and progress updates here, and link to the project's repository through `repository_url` in `data/projects.json`.

## CI and GitHub Pages

CI runs on pull requests and pushes to branches other than `main`. The Pages workflow runs the same checks on `main` and deploys the checked `public/` directory after they pass.

In the GitHub repository, open **Settings → Pages** and set **Build and deployment → Source** to **GitHub Actions**. After the workflow is on `main`, a push to `main` starts deployment. To rerun it manually, open **Actions → Deploy GitHub Pages → Run workflow** and select `main`. [GitHub Pages workflow documentation](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)

The site URL is configured in `zola.toml`. Update `base_url` if the repository path or custom domain changes.
