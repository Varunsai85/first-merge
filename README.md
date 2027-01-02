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
- **macOS first.** Linux and Windows are longer-term goals.

## Status

First Merge is at an early stage.

- **The desktop app** opens with an overview of local branches, configured remotes,
  module sizes and recent commits. Use the sidebar to filter these lists, explore merges,
  browse frequently changed files or find guides and starter files. Open a file to see
  its contents and recent history together.
- **Learn → Small contributions** lets you read a commit message, predict the change,
  reveal the diff and look for tests. It checks the latest 100 commits for single-parent
  changes with at most three text files and 50 added and removed lines combined. It skips
  known lockfiles, submodules and files over 256 KiB. Size alone cannot tell you how
  difficult a change was.
- **The command-line tool** provides repository analysis in the terminal.

## Preview the UI in Xcode

Open `macos/FirstMerge.xcodeproj` in Xcode 16 or newer. Choose **First Merge Previews**
and **My Mac**. Open `Sources/Workspace.swift`, choose **Editor → Canvas** and click
**Resume** if the canvas is paused. Use the preview tabs to switch screens or
click through the sidebar in live mode. Editing SwiftUI views refreshes the preview.

- `Workspace.swift` covers the sidebar pages and an empty repository.
- `FirstMerge.swift`, `Overview.swift` and `Rows.swift` show the welcome, overview and onboarding screens.
- `Reader.swift` previews Markdown, source code and file history. `CommitPage.swift` previews a diff.

Press **⌘R** in Xcode to run the sample workspace in its own window. This scheme uses
`Previews/Sample.swift` and requires no Rust build. Use the build script below to open
real repositories and test the Rust integration.

## Run on macOS

Use macOS 14 or later, [Rust](https://rustup.rs) and the Apple Command Line Tools
with Swift 6. From the project folder, build and open the native app.

```sh
./macos/build.sh
open "target/First Merge.app"
```

Use the palette button in the toolbar to choose Light (default), Dark or System.
System follows macOS. The app and the sample app remember their choices separately.

Press ⌘O to choose a repository. To open a specific folder at launch, run
`open -n "target/First Merge.app" --args "$PWD"`. Module and file data reflect the latest commit. Press ⌘R to refresh.
Toggle the clock button to show or hide up to 30 changes.
Select a commit under Recent changes to see its diff for just the open file.
Choose Latest file to return to the current committed version.

On Overview, hover over the activity chart to see daily counts. Click a bar to filter
the commits below it, then click it again to clear the date. The chart uses up to 100
recent commits and ends on the latest commit date. Open a diff directly from Overview
or Merges. In lists, press ⌘F to filter and use the arrow to reverse the order.

Select a row in Commits to inspect its diff and full message. Choose another commit
in the lower-right list to switch in place. Drag either divider to resize the panes.
Diffs compare against the first parent. The initial commit starts from an empty tree.
Renames appear as deletions and additions. Binary files, non-UTF-8 files and files larger
than 1 MiB show a notice instead of a text diff.

The build targets the current Mac architecture and uses an ad hoc signature for local use.
A public download still needs a Developer ID signature and notarization.

Run `cargo test` for the default Rust packages and `./macos/test.sh` for Swift integration
checks against this checkout.

## Try the CLI

With Rust installed, run these commands from the project folder.

```sh
cargo run -p first-merge-cli -- start --repo /path/to/some/repo
cargo run -p first-merge-cli -- info --repo /path/to/some/repo
cargo run -p first-merge-cli -- log --repo /path/to/some/repo
cargo run -p first-merge-cli -- merges --repo /path/to/some/repo
cargo run -p first-merge-cli -- modules --repo /path/to/some/repo
cargo run -p first-merge-cli -- hotspots --repo /path/to/some/repo
cargo run -p first-merge-cli -- history src/main.rs --repo /path/to/some/repo
```

## How it's built

The native Mac app and the CLI share a Rust library.

- **`core/`** reads and analyzes git repositories. It contains no UI code.
- **`cli/`** is the terminal command that displays the results.
- **`macos/Sources/`** contains the SwiftUI app.
- **`macos/bridge/`** links the Rust library into Swift via a C interface with JSON responses.

## License

Apache-2.0
