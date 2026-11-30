//! Version-Control: the one Schemify plugin for git, Jujutsu, Mercurial, Subversion and
//! Perforce. Schemify has no version control of its own; this package is installed from the
//! store (granted `spawn:` for each program, `read_project`, `write_project` and `commands`).
//!
//! On `Load` the plugin asks each system whether the project is one of its working copies
//! ([`ORDER`]), then runs the shared driver (`schemify_vcs::driver`) over the first that
//! answers yes: the Source control pane, the Explorer's marks, diffs and the `vcs.*`
//! convention. For git it adds `git.setup`, the semantic merge driver.
//!
//! Contents: `mod plugin` (events; wasm only), `const ORDER`, `fn decide`, `fn with_merge_lines`.

#![allow(
    missing_docs,
    reason = "guest::export! writes the ABI's undocumented exports"
)]
#![deny(unsafe_code)]
// not `forbid`: the SDK's `export!` allows `unsafe(no_mangle)`
// Natively only the tests build (the events are wasm only), so the pure parts look unused.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[cfg(target_arch = "wasm32")]
mod plugin;

use schemify_vcs::Backend;
use schemify_vcs::backends::{GIT, HG, JJ, P4, SVN};

/// The systems in the order they win a project: Jujutsu before git (a colocated repository
/// is both, and its owner works in Jujutsu), Perforce last (its detect may reach a server).
pub(crate) const ORDER: [&Backend; 5] = [&JJ, &GIT, &HG, &SVN, &P4];

/// The backend [`ORDER`] picks from the detect results so far (`Some(true)`: the project is a
/// working copy of that system). `None` until the answer is settled: an earlier system has not
/// answered yet. No system claims the project: git, whose pane then says it is no working copy.
pub(crate) fn decide(found: &[Option<bool>; 5]) -> Option<&'static Backend> {
    for (row, answer) in ORDER.iter().zip(found) {
        match answer {
            None => return None,
            Some(true) => return Some(*row),
            Some(false) => {}
        }
    }
    Some(&GIT)
}

/// `text` (a `.gitattributes`) with a `*.<ext> merge=schemify` line for each design file kind
/// it lacks; lines are only added.
pub(crate) fn with_merge_lines(text: &str) -> String {
    let mut text = text.to_owned();
    let before = text.len();
    for ext in ["shprim", "shcomp", "shbench"] {
        let line = format!("*.{ext} merge=schemify");
        if text.lines().any(|l| l.trim() == line) {
            continue;
        }
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&line);
        text.push('\n');
    }
    assert!(text.len() >= before, "lines are only added");
    text
}

#[cfg(test)]
mod tests {
    use super::{ORDER, decide};

    /// The first system in [`ORDER`] that answers yes wins, once every earlier one said no;
    /// a slow earlier one holds the decision, a later one never does.
    #[test]
    fn the_first_yes_in_order_wins() {
        let names = |f: [Option<bool>; 5]| decide(&f).map(|b| b.name);
        let (y, n) = (Some(true), Some(false));
        assert_eq!(names([None; 5]), None);
        assert_eq!(names([n, y, None, None, None]), Some("git"));
        assert_eq!(names([y, y, y, y, y]), Some("jj"));
        assert_eq!(names([None, y, y, y, y]), None);
        assert_eq!(names([n, n, n, y, None]), Some("svn"));
        assert_eq!(names([n, n, n, n, y]), Some("p4"));
        assert_eq!(names([n; 5]), Some("git"));
        let order: Vec<_> = ORDER.iter().map(|b| b.name).collect();
        assert_eq!(order, ["jj", "git", "hg", "svn", "p4"]);
    }

    /// `git.setup` only adds the lines a `.gitattributes` lacks, after a missing final newline.
    #[test]
    fn merge_lines_are_added_once() {
        let all = "*.shprim merge=schemify\n*.shcomp merge=schemify\n*.shbench merge=schemify\n";
        assert_eq!(super::with_merge_lines(""), all);
        assert_eq!(super::with_merge_lines(all), all);
        assert_eq!(
            super::with_merge_lines("*.png binary\n*.shcomp merge=schemify"),
            "*.png binary\n*.shcomp merge=schemify\n*.shprim merge=schemify\n*.shbench merge=schemify\n"
        );
    }
}
