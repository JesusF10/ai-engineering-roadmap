# AI Engineering Journey

A competency-driven learning roadmap, journal, and portfolio for applied AI engineering. Zola renders the static site from version-controlled Markdown and JSON. The Rust CLI validates learning records before the site builds.

## Local development

Use stable Rust with Cargo, Node.js 22 or later with npm, and Zola 0.22.1. See the [Zola release](https://github.com/getzola/zola/releases/tag/v0.22.1) for binaries.

```sh
npm ci
npm run dev
```

Open http://127.0.0.1:1111. The preview validates the records and compiles the frontend assets at startup. After editing Tailwind or TypeScript sources, run `npm run build:assets` in another terminal.

```sh
cargo run --locked --bin journey -- validate
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
npm run build
```

The production build validates records, compiles CSS and JavaScript, and writes the site to `public/`. Use `npm run build -- --base-url https://example.com/subpath` to verify a different hosting path.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/core/` | Typed records, file loading, and validation |
| `crates/cli/` | The `journey` command |
| `data/` | Milestones, competencies, tasks, projects, resources, evidence, and current focus |
| `content/` and `templates/` | Markdown pages and Zola templates |
| `assets/` | Tailwind CSS and TypeScript sources |

Learning statuses live in `data/`. Keep IDs stable and record progress only when there is supporting evidence. Journal entries use `content/journal/YYYY-MM-DD.md` with TOML front matter. Build outputs and compiled assets are generated locally.

Phase A includes the initial records, validation, and the overview, roadmap, and journal pages.
