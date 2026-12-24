//! Turns the core's plain data into text for the terminal.

use first_merge_core::model::HeadState;

/// Describes where HEAD is in plain words.
pub fn head(state: &HeadState) -> String {
    match state {
        HeadState::Branch { name } => format!("on branch {name}"),
        HeadState::Unborn { name } => format!("on branch {name} (no commits yet)"),
        HeadState::Detached { commit } => format!("detached at commit {commit}"),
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
        &items[..max].join(", "),
        (items.len() - max)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
