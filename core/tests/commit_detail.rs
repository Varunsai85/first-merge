mod common;

use common::{empty_repo, git, write};
use first_merge_core::{model::BlobText, repo::Repo};

#[test]
fn deleted_files_keep_their_historical_contents() {
    let folder = empty_repo();
    let root = folder.path();
    write(root, "src/a.txt", "past\n");
    write(root, "binary", "a\0b");
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "Initial"]);
    git(root, &["rm", "src/a.txt", "binary"]);
    git(root, &["commit", "-m", "Remove"]);
    write(root, "src/a.txt", "working copy");
    let repo = Repo::open(root).unwrap();
    let commits = repo.commits(2).unwrap();
    let removed = repo.commit_detail(&commits[0].id).unwrap();
    assert_eq!(removed.parent.as_deref(), Some(commits[1].id.as_str()));
    assert_eq!(removed.files.len(), 2);
    for file in removed.files {
        assert!(file.after.is_none());
        let id = file.before.unwrap();
        assert!(matches!(
            repo.blob_text(&id, 1).unwrap(),
            BlobText::TooLarge
        ));
        match file.path.as_str() {
            "binary" => assert!(matches!(repo.blob_text(&id, 10).unwrap(), BlobText::Binary)),
            "src/a.txt" => assert!(
                matches!(repo.blob_text(&id, 10).unwrap(), BlobText::Text(s) if s == "past\n")
            ),
            _ => panic!("unexpected file"),
        }
    }
}

#[test]
fn empty_commit_and_invalid_id() {
    let folder = common::repo_with_commit();
    let repo = Repo::open(folder.path()).unwrap();
    let commit = &repo.commits(1).unwrap()[0];
    let detail = repo.commit_detail(&commit.id).unwrap();
    assert!(detail.parent.is_none());
    assert!(detail.files.is_empty());
    assert!(repo.commit_detail("invalid").is_err());
}
