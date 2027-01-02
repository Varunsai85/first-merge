//! Small C ABI for Swift. All repository access goes through first-merge-core.
use first_merge_core::{
    files::resolve_link,
    model::{BlobText, CommitInfo, HeadState, Language},
    repo::Repo,
};
use serde_json::{Value, json};
use std::ffi::{CStr, CString, c_char};
use std::sync::LazyLock;
use syntect::{
    easy::HighlightLines, highlighting::ThemeSet, parsing::SyntaxSet, util::LinesWithEndings,
};

fn commit(c: &CommitInfo) -> Value {
    json!({"id":c.id,"shortID":c.short_id,"title":c.title,"author":c.author,"timestamp":c.timestamp})
}

fn patch(repo: &Repo, pair: &str) -> Result<Value, Box<dyn std::error::Error>> {
    use gix_imara_diff::{Algorithm, BasicLineDiffPrinter, Diff, InternedInput, UnifiedDiffConfig};

    let (before, after) = pair.split_once(':').ok_or("Missing blob pair")?;
    let mut sides = [String::new(), String::new()];
    for (side, id) in sides.iter_mut().zip([before, after]) {
        if !id.is_empty() {
            match repo.blob_text(id, 1024 * 1024)? {
                BlobText::Text(text) => *side = text,
                BlobText::Binary => return Ok(json!({"reason": "binary"})),
                BlobText::TooLarge => return Ok(json!({"reason": "large"})),
            }
        }
    }
    let input = InternedInput::new(sides[0].as_str(), sides[1].as_str());
    let mut diff = Diff::compute(Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);
    let text = diff
        .unified_diff(
            &BasicLineDiffPrinter(&input.interner),
            UnifiedDiffConfig::default(),
            &input,
        )
        .to_string();
    Ok(json!({"text":text, "added":diff.count_additions(), "removed":diff.count_removals()}))
}

fn query(operation: &str, root: &str, file: &str) -> Result<Value, Box<dyn std::error::Error>> {
    if operation == "resolve" {
        return Ok(json!(resolve_link(root, file)));
    }
    let repo = Repo::open(root.as_ref())?;
    Ok(match operation {
        "open" => {
            let head = match repo.head_state()? {
                HeadState::Branch { name } => json!({"branch": name}),
                HeadState::Unborn { name } => json!({"branch": name, "unborn": true}),
                HeadState::Detached { commit } => json!({"commit": commit}),
            };
            let branches: Vec<_> = repo.branches()?.into_iter().map(|b| b.name).collect();
            let remotes: Vec<_> = repo
                .remotes()?
                .iter()
                .map(|r| json!({"name":r.name,"url":r.url}))
                .collect();
            json!({"root": repo.path(), "head": head, "branches": branches, "remotes": remotes})
        }
        "start" => {
            let guides: Vec<_> = repo
                .guides()?
                .iter()
                .map(|g| json!({"path": g.path, "kind": format!("{:?}", g.kind)}))
                .collect();
            let starters: Vec<_> = repo
                .starter_files(1000)?
                .iter()
                .take(8)
                .map(|f| json!({"path": f.path, "lines": f.line_count, "changes": f.change_count}))
                .collect();
            json!({"guides": guides, "starters": starters})
        }
        "modules" => json!(
            repo.modules()?
                .iter()
                .map(|m| {
                    let languages: Vec<_> = m
                        .languages
                        .iter()
                        .map(|l| match l {
                            Language::Cpp => "C++".to_owned(),
                            _ => format!("{l:?}"),
                        })
                        .collect();
                    json!({"path":m.path,"languages":languages,"files":m.file_count})
                })
                .collect::<Vec<_>>()
        ),
        "hotspots" => json!(
            repo.hotspots(500)?
                .iter()
                .map(|h| json!({
                    "path":h.path, "changes":h.change_count
                }))
                .collect::<Vec<_>>()
        ),
        "merges" => json!(
            repo.merges(50)?
                .iter()
                .map(|m| json!({
                    "commit":commit(&m.commit),"branch":m.source_branch,"count":m.commit_count
                }))
                .collect::<Vec<_>>()
        ),
        "examples" => json!(
            repo.small_changes(100)?
                .iter()
                .map(|c| json!({
                    "commit":commit(&c.commit), "paths":c.paths, "tests":c.tests,
                    "added":c.added, "removed":c.removed
                }))
                .collect::<Vec<_>>()
        ),
        "detail" => {
            let detail = repo.commit_detail(file)?;
            let files: Vec<_> = detail
                .files
                .iter()
                .map(|f| {
                    json!({
                        "path":f.path, "before":f.before, "after":f.after, "submodule":f.submodule
                    })
                })
                .collect();
            json!({"message":detail.message, "parent":detail.parent, "files":files})
        }
        "patch" => patch(&repo, file)?,
        "commits" => json!(repo.commits(100)?.iter().map(commit).collect::<Vec<_>>()),
        "history" => json!(
            repo.file_history(file, 30)?
                .iter()
                .map(commit)
                .collect::<Vec<_>>()
        ),
        "markdown" | "light" | "dark" => {
            let text = repo
                .read_file(file)?
                .ok_or("No text file at this path in the latest commit.")?;
            let spans = if operation == "markdown" || text.len() > 256 * 1024 {
                vec![]
            } else {
                highlight(file, &text, operation == "dark").unwrap_or_default()
            };
            json!({"text": text, "spans": spans})
        }
        _ => return Err("Unknown request".into()),
    })
}

// NSAttributedString ranges count UTF-16 code units.
fn highlight(file: &str, text: &str, dark: bool) -> Option<Vec<(usize, u32)>> {
    static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
    static THEMES: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);
    let syntax = SYNTAXES.find_syntax_by_extension(file.rsplit('.').next()?)?;
    let theme = if dark {
        "base16-ocean.dark"
    } else {
        "InspiredGitHub"
    };
    let mut highlighter = HighlightLines::new(syntax, THEMES.themes.get(theme)?);
    let mut spans = Vec::new();
    for line in LinesWithEndings::from(text) {
        for (style, part) in highlighter.highlight_line(line, &SYNTAXES).ok()? {
            let c = style.foreground;
            spans.push((
                part.encode_utf16().count(),
                u32::from_be_bytes([0, c.r, c.g, c.b]),
            ));
        }
    }
    Some(spans)
}

/// # Safety
/// All three pointers must remain valid NUL-terminated UTF-8 strings during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fm_query(
    op: *const c_char,
    root: *const c_char,
    file: *const c_char,
) -> *mut c_char {
    let response = std::panic::catch_unwind(|| {
        let [op, root, file] =
            [op, root, file].map(|p| unsafe { CStr::from_ptr(p) }.to_string_lossy());
        match query(&op, &root, &file) {
            Ok(data) => json!({"value": data}),
            Err(error) => json!({"error": error.to_string()}),
        }
    })
    .unwrap_or_else(|_| json!({"error":"Rust could not complete this request."}));
    CString::new(response.to_string())
        .expect("JSON escapes NUL")
        .into_raw()
}

/// # Safety
/// Pass an outstanding pointer returned by fm_query exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fm_free(response: *mut c_char) {
    unsafe { drop(CString::from_raw(response)) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn highlight_uses_utf16_offsets() {
        let source = "fn main() { /* 🌱 */ }\n";
        for dark in [true, false] {
            let spans = super::highlight("main.rs", source, dark).unwrap();
            assert_eq!(
                spans.iter().map(|s| s.0).sum::<usize>(),
                source.encode_utf16().count()
            );
        }
    }
}
