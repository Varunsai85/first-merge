//! Helping a beginner find where to start.

use crate::error::Result;
use crate::model::{GuideFile, GuideKind};
use crate::modules::split_path;
use crate::repo::Repo;

impl Repo {
    /// Lists the files to read before contributing, in the order to read them.
    ///
    /// Looks at the files in the latest commit. A repo with no such files gives an empty list.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`](crate::error::Error::Read) if the files can't be read.
    pub fn guides(&self) -> Result<Vec<GuideFile>> {
        let mut guides = Vec::new();
        for path in self.files()? {
            if let Some(kind) = guide_kind(&path) {
                guides.push(GuideFile { kind, path });
            }
        }

        guides.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.path.cmp(&b.path)));
        Ok(guides)
    }
}

/// Tells which kind of guide the file at `path` is, or `None` if it isn't one.
///
/// - Only the top-level folder, `.github` and `docs` count. A README deeper down describes just
///   one part of the project.
/// - Upper and lower case don't matter.
/// - The extension must be `md`, `txt` or `rst`, or there must be none.
/// - A license can also be called `LICENCE` or `COPYING`, and can have an ending that starts with
///   `-`, such as `LICENSE-MIT`.
fn guide_kind(path: &str) -> Option<GuideKind> {
    let (folder, name) = split_path(path);
    if !["", ".github", "docs"].contains(&folder) {
        return None;
    }

    let name = name.to_lowercase();

    let (stem, ext) = name.rsplit_once(".").unwrap_or((name.as_str(), ""));

    if !["", "md", "txt", "rst"].contains(&ext) {
        return None;
    }

    match stem {
        "contributing" => Some(GuideKind::Contributing),
        "readme" => Some(GuideKind::Readme),
        "code_of_conduct" => Some(GuideKind::CodeOfConduct),
        "pull_request_template" => Some(GuideKind::PullRequestTemplate),
        "license" | "licence" | "copying" => Some(GuideKind::License),
        _ if stem.starts_with("licence-") || stem.starts_with("license-") => {
            Some(GuideKind::License)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that every one of `paths` is recognised as `expected`.
    fn check(paths: &[&str], expected: Option<GuideKind>) {
        for path in paths {
            assert_eq!(guide_kind(path), expected, "kind of {path}");
        }
    }

    #[test]
    fn recognises_each_kind() {
        check(&["CONTRIBUTING.md"], Some(GuideKind::Contributing));
        check(&["README.md"], Some(GuideKind::Readme));
        check(&["LICENSE"], Some(GuideKind::License));
        check(&["CODE_OF_CONDUCT.md"], Some(GuideKind::CodeOfConduct));
        let template = Some(GuideKind::PullRequestTemplate);
        check(&["PULL_REQUEST_TEMPLATE.md"], template);
    }

    #[test]
    fn case_does_not_matter() {
        check(&["readme.md", "Readme.MD"], Some(GuideKind::Readme));
    }

    #[test]
    fn extension_must_be_text_or_missing() {
        let readmes = ["README", "README.txt", "README.rst"];
        check(&readmes, Some(GuideKind::Readme));
        check(&["license.rs", "readme.py", "README.zh-CN.md"], None);
    }

    #[test]
    fn only_some_folders_count() {
        let guides = [".github/CONTRIBUTING.md", "docs/CONTRIBUTING.md"];
        check(&guides, Some(GuideKind::Contributing));
        check(&["core/README.md", "docs/api/README.md"], None);
    }

    #[test]
    fn license_has_several_names() {
        let licenses = ["LICENCE.md", "COPYING", "LICENSE-MIT", "LICENSE-APACHE.txt"];
        check(&licenses, Some(GuideKind::License));
    }

    #[test]
    fn other_files_are_not_guides() {
        check(&["Cargo.toml", "licenses.md", ".gitignore", "docs"], None);
    }
}
