//! Turns the core's plain data into words for the window.

use first_merge_core::model::{GuideKind, HeadState};
use std::path::Path;

/// How many characters of a commit ID to show.
const SHORT_ID: usize = 7;

/// The repo's name: the last part of its path.
pub fn repo_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

/// Describes where HEAD is, in a few words.
pub fn head(state: &HeadState) -> String {
    match state {
        HeadState::Branch { name } => name.clone(),
        HeadState::Unborn { name } => format!("{name} (no commits yet)"),
        HeadState::Detached { commit } => {
            let short: String = commit.chars().take(SHORT_ID).collect();
            format!("detached at {short}")
        }
    }
}

/// Writes a count and its unit, adding an `s` when needed: `1 line`, `5 lines`.
pub fn count(count: usize, unit: &str) -> String {
    match count {
        1 => format!("1 {unit}"),
        _ => format!("{count} {unit}s"),
    }
}

/// Splits a path into its folder, ending in `/`, and its file name.
pub fn split_folder(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(slash) => path.split_at(slash + 1),
        None => ("", path),
    }
}

/// A short title for a kind of guide, and why a beginner should read it.
pub fn guide(kind: GuideKind) -> (&'static str, &'static str) {
    match kind {
        GuideKind::Contributing => (
            "How to contribute",
            "The project's own rules: how to set it up, test it and send a change.",
        ),
        GuideKind::Readme => (
            "What the project is",
            "What it does, who it's for and how to run it.",
        ),
        GuideKind::License => ("License", "What others may do with the code."),
        GuideKind::CodeOfConduct => (
            "Code of conduct",
            "How people here are expected to treat each other.",
        ),
        GuideKind::PullRequestTemplate => (
            "Pull request template",
            "What to write when you propose a change.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_name_is_the_last_folder() {
        assert_eq!(repo_name(Path::new("/code/first-merge")), "first-merge");
        assert_eq!(repo_name(Path::new("/code/first-merge/")), "first-merge");
        assert_eq!(repo_name(Path::new("/")), "/");
    }

    #[test]
    fn head_is_described_in_a_few_words() {
        let name = String::from("main");
        assert_eq!(head(&HeadState::Branch { name: name.clone() }), "main");
        assert_eq!(head(&HeadState::Unborn { name }), "main (no commits yet)");

        let commit = String::from("1234567890abcdef");
        let detached = HeadState::Detached { commit };
        assert_eq!(head(&detached), "detached at 1234567");
    }

    #[test]
    fn only_one_is_singular() {
        assert_eq!(count(0, "line"), "0 lines");
        assert_eq!(count(1, "line"), "1 line");
        assert_eq!(count(2, "line"), "2 lines");
    }

    #[test]
    fn folder_keeps_its_slash() {
        assert_eq!(split_folder("core/src/repo.rs"), ("core/src/", "repo.rs"));
        assert_eq!(split_folder("build.rs"), ("", "build.rs"));
    }
}
