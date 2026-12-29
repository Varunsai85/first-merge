# First Merge

**Understand any repo well enough to land your first contribution.**

## Why this exists

Contributing to open source is often described as a coding problem: learn the language, find a
"good first issue", open a pull request. For many beginners, the hard part comes earlier. You
clone a project, open the folder, and have no idea where to start.

- Which of these folders matter?
- What does this project look like on the inside, and how did it get that way?
- What does that merge in the history mean?
- Which files change all the time, and which are safe to touch first?

People who have worked on a project for years carry those answers in their heads. Newcomers have
to piece them together alone, and many give up before writing any code.

Much of what they need is already in the repository, in its history, its structure and its docs.
It's just hard to read when you're new.

## The idea

Point First Merge at a git repository and it helps you understand the project. There are already
plenty of good git tools for drawing commit graphs and managing branches. First Merge is built
around a different question:

> How do I understand this repo well enough to make my first contribution?

Every feature has to help answer it.

## What it will do

- **Map the repo:** show its modules, how big they are and how often they change.
- **Explain the history:** describe merges in plain words, not just lines on a graph.
- **Find the hotspots:** show the files that change most, and the ones that change together.
- **Suggest where to start:** bring together the contributing guide, tests and good starting files.
- **Tell a file's story:** show who changed it, when and why.
- **Explain git terms:** define words like HEAD, rebase and fast-forward where they appear.

## Principles

- **Beginners first.** If a feature needs git expertise to understand, it isn't finished.
- **Safe to explore.** It only reads your repo. It doesn't check out, commit or push.
- **Works offline.** The core app needs no account and no internet connection.
- **Cross-platform.** It's meant for Linux, macOS and Windows.

## Status

First Merge is at a very early stage. The rest of "What it will do" is still planned.

- **The desktop app** shows what to read before contributing and which files are good to start
  with, and opens them. So far it has only been tried on macOS.
- **The command-line tool** shows the same, plus where a repository's HEAD is pointing, its branches
  and remotes, its latest commits, what each merge brought in, the modules it's made of, the files
  that change most, and the history of any one file.

To try them, install [Rust](https://rustup.rs) and run this from the project folder:

```sh
cargo run -p first-merge-app -- /path/to/some/repo

cargo run -p first-merge-cli -- start --repo /path/to/some/repo
cargo run -p first-merge-cli -- info --repo /path/to/some/repo
cargo run -p first-merge-cli -- log --repo /path/to/some/repo
cargo run -p first-merge-cli -- merges --repo /path/to/some/repo
cargo run -p first-merge-cli -- modules --repo /path/to/some/repo
cargo run -p first-merge-cli -- hotspots --repo /path/to/some/repo
cargo run -p first-merge-cli -- history src/main.rs --repo /path/to/some/repo
```

## How it's built

First Merge is written in Rust and split into three parts:

- **`core/`** reads and analyzes git repositories. It contains no UI code.
- **`cli/`** is the terminal command that displays the results.
- **`app/`** is the desktop app, made with [GPUI Kit](https://gpui-kit.com).

## License

Apache-2.0
