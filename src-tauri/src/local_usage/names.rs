//! Project names from the folders the tools were working in.
//!
//! Claude Code files a transcript under a folder named after the working
//! directory with every character other than a letter or digit replaced by
//! `-`. That name cannot be turned back into a path (`a-b` and `a b` look the
//! same), so the real path comes from the `cwd` the transcript records, and
//! the folder name only tells which ancestor of that `cwd` the session was
//! started in.

/// The folder name Claude Code files a working directory under.
pub fn sanitize(path: &str) -> String {
    path.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// Claude Code's own worktrees live inside the repository at
/// `.claude/worktrees/<name>`; their work belongs to that repository.
const WORKTREE_FOLDER: &str = "--claude-worktrees-";

/// The transcript folder of the repository a worktree belongs to, or the
/// folder itself.
pub fn fold_key(key: &str) -> &str {
    key.find(WORKTREE_FOLDER).map_or(key, |at| &key[..at])
}

/// The repository a path inside a Claude Code worktree belongs to.
pub fn fold_worktree(path: &str) -> &str {
    for marker in ["\\.claude\\worktrees\\", "/.claude/worktrees/"] {
        if let Some(at) = path.find(marker) {
            return &path[..at];
        }
    }
    path
}

/// The directory a transcript folder stands for: the ancestor of one of the
/// recorded `cwd`s whose folder name is `key`. `None` when no `cwd` fits,
/// for example when Claude Code shortened a very long name.
pub fn root_for_key<'a>(key: &str, cwds: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let key = fold_key(key);
    cwds.into_iter().find_map(|cwd| {
        let cwd = fold_worktree(cwd);
        ancestors(cwd)
            .find(|candidate| sanitize(candidate) == key)
            .map(str::to_owned)
    })
}

/// `C:\a\b`, then `C:\a`, then `C:` (separators of either kind).
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    let trimmed = path.trim_end_matches(['\\', '/']);
    std::iter::successors(Some(trimmed), |current| {
        current
            .rfind(['\\', '/'])
            .map(|at| current[..at].trim_end_matches(['\\', '/']))
            .filter(|parent| !parent.is_empty())
    })
}

/// The last part of a path: the name a person calls the project by.
pub fn base_name(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['\\', '/']);
    trimmed
        .rfind(['\\', '/'])
        .map_or(trimmed, |at| &trimmed[at + 1..])
}

/// The folder above `path`, to tell two projects of the same name apart.
pub fn parent_name(path: &str) -> Option<&str> {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let at = trimmed.rfind(['\\', '/'])?;
    let parent = base_name(&trimmed[..at]);
    (!parent.is_empty() && !parent.ends_with(':')).then_some(parent)
}

/// Paths on Windows compare without regard to case.
pub fn same_path_key(path: &str) -> String {
    fold_worktree(path)
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_folders_as_claude_code_does() {
        assert_eq!(
            sanitize(r"C:\Users\me\Acme Co - Web Shop\WebShop"),
            "C--Users-me-Acme-Co---Web-Shop-WebShop"
        );
    }

    #[test]
    fn finds_the_project_root_among_subfolders() {
        let cwds = [
            r"C:\Users\me\code\shop-api\frontend\src",
            r"C:\Users\me\code\shop-api",
        ];
        assert_eq!(
            root_for_key("C--Users-me-code-shop-api", cwds).as_deref(),
            Some(r"C:\Users\me\code\shop-api")
        );
    }

    #[test]
    fn a_session_that_only_ran_in_a_subfolder_still_finds_its_root() {
        let cwds = [r"C:\work\shop\backend\api"];
        assert_eq!(
            root_for_key("C--work-shop", cwds).as_deref(),
            Some(r"C:\work\shop")
        );
    }

    #[test]
    fn worktrees_fold_into_their_repository() {
        assert_eq!(
            fold_key("C--work-shop--claude-worktrees-fix-login-2d4d6b"),
            "C--work-shop"
        );
        let cwds = [r"C:\work\shop\.claude\worktrees\fix-login-2d4d6b"];
        assert_eq!(
            root_for_key("C--work-shop--claude-worktrees-fix-login-2d4d6b", cwds).as_deref(),
            Some(r"C:\work\shop")
        );
    }

    #[test]
    fn no_root_when_no_cwd_fits() {
        assert_eq!(root_for_key("C--elsewhere", [r"C:\work\shop"]), None);
    }

    #[test]
    fn base_and_parent_names() {
        assert_eq!(base_name(r"C:\work\shop\"), "shop");
        assert_eq!(base_name("/home/me/shop"), "shop");
        assert_eq!(parent_name(r"C:\work\shop"), Some("work"));
        assert_eq!(parent_name(r"C:\shop"), None);
    }

    #[test]
    fn paths_compare_without_case_or_separator_style() {
        assert_eq!(
            same_path_key(r"C:\Work\Shop\"),
            same_path_key("c:/work/shop")
        );
    }
}
