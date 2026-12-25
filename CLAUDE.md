# first-merge

> **first-merge**: understand any repo well enough to land your first contribution.

This file is the source of truth for the project: what it is, the decisions already made, and
what to build next.

## What the app is

A cross-platform desktop app (Linux, macOS, Windows) for **beginners who want to contribute to
open source**. Point it at a git repository and it helps you understand the project: its
history, merges, modules and architecture, and where to start.

Plenty of git GUIs already draw commit graphs (GitKraken, Sourcetree, gitk, lazygit). This app
is different because every feature answers one question: **"How do I understand this repo
well enough to make my first contribution?"**

## Decisions made

| Topic | Decision |
|---|---|
| Name | `first-merge` (display name: First Merge) |
| Language | Rust |
| Architecture | Cargo workspace: a UI-free `core` library plus front ends that use it |
| Git library | `gix` (gitoxide): pure Rust, so cross-platform builds are simpler, and fast on big repos |
| UI framework | **Not decided yet.** Build the core first. |
| License | Apache-2.0 |
| Scope | Read-only at first: no checkout, commit or push |

### UI options (still open)

- **GPUI** (`gpui` + `gpui_platform` 0.3 on crates.io; `gpui-component` for widgets): very
  fast and the framework Zed is built on, but young, thinly documented and its API changes
  often. On macOS, the `metal` shader compiler comes with full Xcode, not with the Command Line
  Tools. Without Xcode, enable `gpui_platform`'s `runtime_shaders` feature.
- **Tauri**: Rust backend with a web UI. The easiest way to get commit graphs and module maps,
  thanks to D3, Cytoscape and similar libraries.
- **egui / Iced**: pure Rust and better documented, so less time is lost fighting the
  framework.

Because the core is separate from the UI, this choice isn't permanent.

## Architecture rule

The project has two parts, the brain and the face:

- **`core/`** reads and analyzes git and returns plain Rust structs.
  **It must never import UI code** (`gpui`, `egui`, `tauri`...).
- **`cli/`** (and later **`app/`**) call the core and display the results.

Design rules for the core:

1. Return plain data (`Vec<CommitInfo>`...), never text formatted for display. Formatting is the UI's job.
2. Keep `gix` types out of the public API: convert them into our own structs in `model.rs`.
3. Keep functions synchronous. The UI decides what runs on a background thread.
4. Give anything that walks history a `limit` or paging option, because big repos have huge histories.
5. Use one crate-wide `Error` type (via `thiserror`) and a `Result<T>` alias.

## Layout

```
first-merge/
├── Cargo.toml                 ← workspace (done)
├── CLAUDE.md                  ← this file
├── core/                      ← package `first-merge-core`, used as `first_merge_core`
│   ├── src/
│   │   ├── lib.rs             ← public API, re-exports
│   │   ├── error.rs           ← Error enum + Result alias
│   │   ├── model.rs           ← RepoSummary, HeadState, BranchInfo, RemoteInfo, CommitInfo…
│   │   ├── repo.rs            ← Repo::open(), summary(): HEAD, branches, remotes
│   │   ├── commits.rs         ← walk history, changed files per commit
│   │   ├── merges.rs          ← merge commits: which branch, how many commits
│   │   ├── modules.rs         ← modules from Cargo.toml / package.json / go.mod / folders
│   │   ├── hotspots.rs        ← most-changed files, files that change together
│   │   ├── file_history.rs    ← history of one file (who, when, why)
│   │   └── onboarding.rs      ← CONTRIBUTING.md, README, tests, good starting files
│   └── tests/                 ← tests that build small temporary git repos
├── cli/                       ← package `first-merge-cli`, command `first-merge`
│   └── src/main.rs            ← subcommands: info, log, modules, hotspots…
└── app/                       ← (later) the desktop app
```

## Current state (as of 2026-12-24; check the actual files before relying on it)

- Dependencies are added, and the command is named `first-merge`.
- `first-merge info` works: HEAD, branches and remotes (`repo.rs`).
- `first-merge log` works: latest commits (`commits.rs`).
- `first-merge merges` works: merge commits and what they brought in (`merges.rs`).
- `first-merge modules` works: folders with a package file (`modules.rs`).
  Package files mark the modules; file extensions decide their languages.
- `first-merge hotspots` works: most-changed files (`hotspots.rs`).
- `first-merge history <file>` works: the commits that changed one file
  (`file_history.rs`).
- The CLI's arguments and commands are in `cli/src/cli.rs`, its text formatting in `format.rs`.
- Core tests build temporary git repos; shared helpers are in `core/tests/common/mod.rs`.

## Next steps

### 1. Add dependencies (done)

### 2. Build the core, one small step at a time

Check each step from the CLI and with `cargo test`.

1. **`model.rs` + `error.rs` + `repo.rs`**: open a repo (`gix::discover` works from a
   subfolder too) and report HEAD (on a branch / unborn / detached), local branches and remotes.
   CLI: `first-merge info`.
2. **`commits.rs`**: list the latest N commits (`first-merge log`).
3. **`merges.rs`**: mark merge commits and explain them, for example
   "merged `feature/x` (5 commits) into `main`".
4. **`modules.rs`**: the module tree (`first-merge modules`).
5. **`hotspots.rs` + `file_history.rs`**: change counts and the history of one file.
6. **`onboarding.rs`**: the "where do I start?" helpers.

Useful gix calls for step 1: `gix::discover(path)`, `repo.head()`
(`referent_name()`, `id()`), `repo.references()?.local_branches()?`,
`reference.peel_to_id()`, `repo.remote_names()`, `repo.find_remote(name)?.url(Direction::Fetch)`,
`repo.workdir()`, `repo.git_dir()`.
**Check these against the gix version you actually install:** its API changes between releases.

### 3. Later: the app

Once the core covers steps 1 to 3, pick the UI and add `app/`. Planned app features, roughly in
priority order:

1. **Repo map**: modules with size, how often they change, and who maintains them.
2. **History with plain explanations**: commit graph; clicking a merge explains it in words.
3. **Hotspots**: most-changed files and files that change together (the real architecture).
4. **"Where do I start?" panel**: CONTRIBUTING.md, recent small PRs, files with tests.
5. **File history**: who changed it, when, why, and the PR link if one can be found.
6. **Glossary tooltips**: HEAD, branch, merge commit, fast-forward, rebase, tag.

Optional later: GitHub API integration ("good first issue", PR links) and LLM summaries of
modules. The core app must work offline and without accounts.

Performance notes for the app: do git work in a background task, show commits in a
virtualized list (GPUI's `uniform_list` or the equivalent), and consider caching results
(for example in SQLite) for big repos. Leave drawing the commit graph (lanes, colours) until
a flat list already works, since it's the hardest UI part.

Packaging later: `.app`/`.dmg` on macOS, `.msi` on Windows, AppImage/`.deb` on Linux
(`cargo-packager` or `cargo-bundle`, or Tauri's bundler if Tauri is chosen).

## Naming conventions

| Thing | Convention | Example |
|---|---|---|
| Packages | kebab-case | `first-merge-core` |
| Crate in code | snake_case | `use first_merge_core::Repo;` |
| Command | kebab-case | `first-merge` |
| Modules, files, functions, variables | snake_case | `file_history.rs`, `load_commits` |
| Structs, enums, traits, variants | UpperCamelCase | `CommitInfo`, `HeadState::Detached` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_COMMITS` |

## How to work on this project

- **Claude writes the routine code; the owner writes the parts that need thinking.** Leave those
  as a `todo!()` with tests and hints, then stop and ask.
- **"Give me the code" means in the chat.** For the owner's parts, show the code there and don't
  edit the file, so the owner can type it in.
- **Stop at each commit.** The owner makes the commits.
- When asked to review, check the code against the architecture rule and the core design
  rules above.
- Commit and push only when asked.

## Commands

```sh
cargo build
cargo test
cargo clippy
cargo run -p first-merge-cli -- info --repo /path/to/some/repo
```
