//! Turns the core's plain data into text for the terminal.

use first_merge_core::model::{
    GuideKind, HeadState, Hotspot, Language, MergeInfo, ModuleInfo, StarterFile,
};

/// Describes where HEAD is in plain words.
pub fn head(state: &HeadState) -> String {
    match state {
        HeadState::Branch { name } => format!("on branch {name}"),
        HeadState::Unborn { name } => format!("on branch {name} (no commits yet)"),
        HeadState::Detached { commit } => format!("detached at commit {commit}"),
    }
}

/// Explains a merge in plain words, or shows its title if the branch isn't known.
pub fn merge(merge: &MergeInfo) -> String {
    let count = match merge.commit_count {
        1 => String::from("1 commit"),
        count => format!("{count} commits"),
    };

    match &merge.source_branch {
        Some(branch) => format!("merged {branch} ({count})"),
        None => format!("{} ({count})", merge.commit.title),
    }
}

/// Describes a module on one line: its size, folder and languages.
pub fn module(module: &ModuleInfo) -> String {
    let folder = match module.path.as_str() {
        "" => "(top level)",
        path => path,
    };
    let unit = match module.file_count {
        1 => "file ",
        _ => "files",
    };

    let count = module.file_count;
    let line = format!("{count:>5} {unit}  {folder}");
    if module.languages.is_empty() {
        return line;
    }

    let mut languages = Vec::new();
    for language in &module.languages {
        languages.push(language_name(*language).to_string());
    }
    format!("{line} ({})", short_list(&languages, 3))
}

/// Describes a file on one line: how often it changed, and its path.
pub fn hotspot(hotspot: &Hotspot) -> String {
    let unit = match hotspot.change_count {
        1 => "change ",
        _ => "changes",
    };
    format!("{:>5} {unit}  {}", hotspot.change_count, hotspot.path)
}

/// Describes on one line what a kind of guide is for, and which files are of that kind.
pub fn guides(kind: GuideKind, files: &[String]) -> String {
    let purpose = match kind {
        GuideKind::Contributing => "How to contribute",
        GuideKind::Readme => "What the project is",
        GuideKind::License => "License",
        GuideKind::CodeOfConduct => "Code of conduct",
        GuideKind::PullRequestTemplate => "Pull request template",
    };
    format!("{purpose:<22} : {}", short_list(files, 3))
}

/// Describes a good first file on one line: its size, how often it changed, and its path.
pub fn starter(file: &StarterFile) -> String {
    let unit = match file.change_count {
        1 => "change ",
        _ => "changes",
    };
    format!(
        "{:>5} lines  {:>5} {unit}  {}",
        file.line_count, file.change_count, file.path
    )
}

/// The name to show for a language.
fn language_name(language: Language) -> &'static str {
    match language {
        Language::C => "C",
        Language::Cpp => "C++",
        Language::Go => "Go",
        Language::Java => "Java",
        Language::JavaScript => "JavaScript",
        Language::Kotlin => "Kotlin",
        Language::Lua => "Lua",
        Language::Python => "Python",
        Language::Rust => "Rust",
        Language::Shell => "Shell",
        Language::TypeScript => "TypeScript",
    }
}

/// Joins `items` with commas, showing at most `max` of them.
///
/// If some are left out, the text ends with how many: `a, b and 3 more`.
/// An empty list becomes `none`.
pub fn short_list(items: &[String], max: usize) -> String {
    if items.is_empty() {
        return "none".to_string();
    }

    if items.len() <= max {
        return items.join(", ");
    }

    format!(
        "{} and {} more",
        items[..max].join(", "),
        (items.len() - max)
    )
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const MONTH: i64 = 30 * DAY;
const YEAR: i64 = 365 * DAY;

/// Describes how long ago something happened, given the number of seconds since then.
///
/// Uses the largest unit that fits and drops the rest, so 90 minutes is `1 hour ago`.
/// A month counts as 30 days and a year as 365. Anything under a minute is `just now`, and so
/// is a negative number, which happens when another computer's clock runs ahead.
pub fn time_ago(seconds: i64) -> String {
    if seconds >= YEAR {
        return ago(seconds / YEAR, "year");
    }
    if seconds >= MONTH {
        return ago(seconds / MONTH, "month");
    }
    if seconds >= DAY {
        return ago(seconds / DAY, "day");
    }
    if seconds >= HOUR {
        return ago(seconds / HOUR, "hour");
    }
    if seconds >= MINUTE {
        return ago(seconds / MINUTE, "minute");
    }

    String::from("just now")
}

/// Writes a count and its unit, adding an `s` when needed: `1 hour ago`, `5 hours ago`.
fn ago(count: i64, unit: &str) -> String {
    if count == 1 {
        format!("1 {unit} ago")
    } else {
        format!("{count} {unit}s ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use first_merge_core::model::CommitInfo;

    /// Builds a `Vec<String>` from string literals, to keep the tests short.
    fn list(items: &[&str]) -> Vec<String> {
        let mut result = Vec::new();
        for item in items {
            result.push(item.to_string());
        }
        result
    }

    #[test]
    fn empty_list_says_none() {
        assert_eq!(short_list(&[], 5), "none");
    }

    #[test]
    fn single_item_has_no_comma() {
        assert_eq!(short_list(&list(&["main"]), 5), "main");
    }

    #[test]
    fn shows_everything_when_it_fits() {
        assert_eq!(short_list(&list(&["a", "b", "c"]), 5), "a, b, c");
    }

    #[test]
    fn exactly_max_items_leaves_nothing_out() {
        assert_eq!(short_list(&list(&["a", "b", "c"]), 3), "a, b, c");
    }

    #[test]
    fn counts_the_items_left_out() {
        let items = list(&["a", "b", "c", "d", "e"]);
        assert_eq!(short_list(&items, 2), "a, b and 3 more");
    }

    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;

    #[test]
    fn under_a_minute_is_just_now() {
        assert_eq!(time_ago(0), "just now");
        assert_eq!(time_ago(59), "just now");
    }

    #[test]
    fn time_in_the_future_is_just_now() {
        assert_eq!(time_ago(-5 * HOUR), "just now");
    }

    #[test]
    fn one_of_a_unit_is_singular() {
        assert_eq!(time_ago(MINUTE), "1 minute ago");
        assert_eq!(time_ago(HOUR), "1 hour ago");
        assert_eq!(time_ago(DAY), "1 day ago");
        assert_eq!(time_ago(30 * DAY), "1 month ago");
        assert_eq!(time_ago(365 * DAY), "1 year ago");
    }

    #[test]
    fn several_of_a_unit_is_plural() {
        assert_eq!(time_ago(2 * MINUTE), "2 minutes ago");
        assert_eq!(time_ago(5 * HOUR), "5 hours ago");
        assert_eq!(time_ago(3 * DAY), "3 days ago");
        assert_eq!(time_ago(90 * DAY), "3 months ago");
        assert_eq!(time_ago(800 * DAY), "2 years ago");
    }

    #[test]
    fn just_below_the_next_unit_stays_in_the_smaller_one() {
        assert_eq!(time_ago(HOUR - 1), "59 minutes ago");
        assert_eq!(time_ago(DAY - 1), "23 hours ago");
        assert_eq!(time_ago(30 * DAY - 1), "29 days ago");
        assert_eq!(time_ago(365 * DAY - 1), "12 months ago");
    }
    /// Builds a merge titled `Release 2.0`.
    fn release(source_branch: Option<&str>, commit_count: usize) -> MergeInfo {
        MergeInfo {
            commit: CommitInfo {
                id: String::from("1234567890"),
                short_id: String::from("1234567"),
                title: String::from("Release 2.0"),
                author: String::from("Test"),
                timestamp: 0,
            },
            source_branch: source_branch.map(String::from),
            commit_count,
        }
    }

    #[test]
    fn merge_names_the_branch_and_counts_commits() {
        assert_eq!(merge(&release(Some("dev"), 1)), "merged dev (1 commit)");
        assert_eq!(merge(&release(Some("dev"), 5)), "merged dev (5 commits)");
    }

    #[test]
    fn merge_without_a_branch_shows_the_title() {
        assert_eq!(merge(&release(None, 2)), "Release 2.0 (2 commits)");
    }
    #[test]
    fn module_shows_size_folder_and_languages() {
        let mut info = ModuleInfo {
            path: String::from("web"),
            languages: vec![Language::JavaScript, Language::Rust],
            file_count: 12,
        };
        assert_eq!(module(&info), "   12 files  web (JavaScript, Rust)");

        info.path = String::new();
        info.languages = Vec::new();
        info.file_count = 1;
        assert_eq!(module(&info), "    1 file   (top level)");
    }
    #[test]
    fn guides_show_purpose_and_files() {
        let files = list(&["LICENSE-APACHE", "LICENSE-MIT"]);
        let expected = "License                : LICENSE-APACHE, LICENSE-MIT";
        assert_eq!(guides(GuideKind::License, &files), expected);

        let expected = "Code of conduct        : none";
        assert_eq!(guides(GuideKind::CodeOfConduct, &[]), expected);
    }
    #[test]
    fn starter_shows_size_changes_and_path() {
        let mut file = StarterFile {
            path: String::from("src/args.go"),
            line_count: 144,
            change_count: 13,
            has_tests: true,
        };
        assert_eq!(starter(&file), "  144 lines     13 changes  src/args.go");

        file.change_count = 1;
        assert_eq!(starter(&file), "  144 lines      1 change   src/args.go");
    }
    #[test]
    fn hotspot_shows_count_and_path() {
        let mut info = Hotspot {
            path: String::from("src/main.rs"),
            change_count: 12,
        };
        assert_eq!(hotspot(&info), "   12 changes  src/main.rs");

        info.change_count = 1;
        assert_eq!(hotspot(&info), "    1 change   src/main.rs");
    }
}
