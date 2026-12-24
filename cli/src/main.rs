use first_merge_core::repo::Repo;
use std::path::Path;

fn main() {
    let path = Path::new(".");

    match Repo::open(path) {
        Ok(repo) => println!("State of HEAD in the Repo: {:?}", repo.head_state()),
        Err(e) => println!("Caused error while opening the Repo: {e}"),
    }
}
