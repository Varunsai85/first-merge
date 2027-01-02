//! Short examples from the current branch's history.
use crate::commits::describe;
use crate::error::Result;
use crate::hotspots::is_lock_file;
use crate::model::{BlobText, SmallChange};
use crate::onboarding::is_test_file;
use crate::repo::{Repo, read_error};
use gix_imara_diff::{Algorithm, Diff, InternedInput};

impl Repo {
    /// Inspect up to `limit` recent commits for single-parent text changes
    /// touching at most three files and 50 added and removed lines combined.
    pub fn small_changes(&self, limit: usize) -> Result<Vec<SmallChange>> {
        let Some(history) = self.history()? else {
            return Ok(Vec::new());
        };
        let mut examples = Vec::new();
        'commits: for entry in history.take(limit) {
            let entry = entry.map_err(read_error)?;
            if entry.parent_ids().count() != 1 {
                continue;
            }
            let commit = entry.object().map_err(read_error)?;
            let files = self.commit_detail(&commit.id().to_string())?.files;
            if files.len() > 3 || files.iter().any(|f| f.submodule || is_lock_file(&f.path)) {
                continue;
            }

            let (mut added, mut removed) = (0, 0);
            for file in &files {
                let mut sides = [String::new(), String::new()];
                for (side, id) in sides.iter_mut().zip([&file.before, &file.after]) {
                    if let Some(id) = id {
                        let BlobText::Text(text) = self.blob_text(id, 256 * 1024)? else {
                            continue 'commits;
                        };
                        *side = text;
                    }
                }
                let input = InternedInput::new(sides[0].as_str(), sides[1].as_str());
                let mut diff = Diff::compute(Algorithm::Histogram, &input);
                diff.postprocess_lines(&input);
                added += diff.count_additions() as usize;
                removed += diff.count_removals() as usize;
                if added + removed > 50 {
                    continue 'commits;
                }
            }
            if added + removed > 0 {
                let paths: Vec<_> = files.into_iter().map(|file| file.path).collect();
                let tests = paths
                    .iter()
                    .filter(|p| is_test_file(p) || is_test_file(&p.to_ascii_lowercase()))
                    .cloned()
                    .collect();
                examples.push(SmallChange {
                    commit: describe(&commit)?,
                    paths,
                    tests,
                    added,
                    removed,
                });
            }
        }
        Ok(examples)
    }
}
