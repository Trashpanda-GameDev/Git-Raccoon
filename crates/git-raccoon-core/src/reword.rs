//! Changing a commit's message: the checked-out commit is amended (message
//! only), an older one on the checked-out branch is reworded by a one-step
//! rebase, through the user's own `git`.

use std::collections::HashSet;

use git2::{BranchType, Oid, Repository, Sort};

use crate::merge::{InProgress, in_progress};
use crate::{Error, Result, cli};

/// What changing a commit's message would do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Effects {
    /// The checked-out branch.
    pub branch: String,
    /// It's the checked-out commit (amended; nothing after it changes).
    pub is_head: bool,
    /// Remote branches that have it already (pushing will need force).
    pub pushed: Vec<String>,
    /// The commits after it on the branch, which get new SHAs too.
    pub after: usize,
    /// Other local branches pointing at it or a commit after it: these can
    /// move with it.
    pub stacked: Vec<String>,
    /// Other local branches that have it further back: they keep the old one.
    pub keep_old: Vec<String>,
    /// This Git can move the stacked branches (2.38 and later).
    pub can_move: bool,
}

/// Why a commit's message can't be changed here, or what changing it does.
pub fn effects(path: &str, id: &str) -> std::result::Result<Effects, String> {
    effects_of(path, id).map_err(|e| match e {
        Error::Unsupported(why) => why,
        e => e.to_string(),
    })
}

fn effects_of(path: &str, id: &str) -> Result<Effects> {
    let no = |why: &str| Err(Error::Unsupported(why.to_string()));
    if let Some(state) = in_progress(path)? {
        return match state.what {
            InProgress::Bisect => no("Finish the search for the commit that broke it first."),
            what => no(&format!("Finish or abort the {} first.", what.noun())),
        };
    }
    let repo = Repository::discover(path)?;
    let head = repo.head()?;
    if !head.is_branch() {
        return no("No branch is checked out.");
    }
    let branch = head.shorthand().unwrap_or_default().to_string();
    let head = head.peel_to_commit()?.id();
    let id = repo.revparse_single(id)?.peel_to_commit()?.id();
    let local = local_branches(&repo)?;
    if id != head && !repo.graph_descendant_of(head, id)? {
        let elsewhere: Vec<&String> = local
            .iter()
            .filter(|(_, tip)| *tip == id || repo.graph_descendant_of(*tip, id).unwrap_or(false))
            .map(|(name, _)| name)
            .collect();
        return match elsewhere.first() {
            Some(other) => no(&format!("Check out {other} to edit its messages.")),
            None => no("It isn't on the checked-out branch."),
        };
    }
    // The commits rewritten: it and those after it (oldest first).
    let mut rewritten = vec![id];
    if id != head {
        if repo.find_commit(id)?.parent_count() > 1 {
            return no(&format!(
                "It's a merge: editing it on {branch} would mean redoing the merge."
            ));
        }
        let mut walk = repo.revwalk()?;
        walk.push(head)?;
        walk.hide(id)?;
        walk.set_sorting(Sort::TOPOLOGICAL | Sort::REVERSE)?;
        for c in walk {
            let c = c?;
            if repo.find_commit(c)?.parent_count() > 1 {
                return no(&format!(
                    "A merge comes after it on {branch}: editing it there would mean redoing the merge."
                ));
            }
            rewritten.push(c);
        }
    }
    let rewritten_set: HashSet<Oid> = rewritten.iter().copied().collect();
    let (mut stacked, mut keep_old) = (Vec::new(), Vec::new());
    for (name, tip) in &local {
        if *name == branch {
            continue;
        }
        if rewritten_set.contains(tip) {
            stacked.push(name.clone());
        } else if repo.graph_descendant_of(*tip, id)? {
            keep_old.push(name.clone());
        }
    }
    let mut pushed = Vec::new();
    for b in repo.branches(Some(BranchType::Remote))? {
        let (b, _) = b?;
        let (Some(name), Some(tip)) = (b.name()?, b.get().target()) else {
            continue;
        };
        if name.ends_with("/HEAD") {
            continue;
        }
        if tip == id || repo.graph_descendant_of(tip, id)? {
            pushed.push(name.to_string());
        }
    }
    Ok(Effects {
        branch,
        is_head: id == head,
        pushed,
        after: rewritten.len() - 1,
        stacked,
        keep_old,
        can_move: can_update_refs(path),
    })
}

/// Local branches and the commits they point at, by name.
fn local_branches(repo: &Repository) -> Result<Vec<(String, Oid)>> {
    let mut out = Vec::new();
    for b in repo.branches(Some(BranchType::Local))? {
        let (b, _) = b?;
        if let (Some(name), Some(tip)) = (b.name()?, b.get().target()) {
            out.push((name.to_string(), tip));
        }
    }
    out.sort();
    Ok(out)
}

/// Whether this Git's rebase can move other branches (`--update-refs`,
/// Git 2.38).
fn can_update_refs(path: &str) -> bool {
    static CAN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CAN.get_or_init(|| git_is_new_enough(path))
}

fn git_is_new_enough(path: &str) -> bool {
    let Ok(out) = cli::run(path, &["--version"], None) else {
        return false;
    };
    let mut numbers = out
        .split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or_default()
        .split('.')
        .map(|n| n.parse::<u32>().unwrap_or(0));
    let (major, minor) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    (major, minor) >= (2, 38)
}

/// Gives commit `id` the message `message`, and returns its new SHA. With
/// `move_stacked`, local branches pointing at it or after it move along.
/// Nothing is left half done: a hook refusing the message undoes it.
pub fn reword(path: &str, id: &str, message: &str, move_stacked: bool) -> Result<String> {
    if message.lines().next().unwrap_or_default().trim().is_empty() {
        return Err(Error::Unsupported("the summary can't be empty".into()));
    }
    let effects = effects_of(path, id)?;
    let repo = Repository::discover(path)?;
    let id = repo.revparse_single(id)?.peel_to_commit()?.id();
    let old_tips: Vec<(String, Oid)> = local_branches(&repo)?
        .into_iter()
        .filter(|(name, _)| effects.stacked.contains(name))
        .collect();
    let dir = scratch()?;
    let file = dir.join("message.txt");
    std::fs::write(&file, message).map_err(|e| prepare(&e))?;
    let file_arg = file.to_string_lossy().to_string();
    if effects.is_head {
        // Message only: what's staged stays staged.
        cli::run(
            path,
            &[
                "commit",
                "--amend",
                "--only",
                "--quiet",
                "--cleanup=strip",
                "-F",
                &file_arg,
            ],
            None,
        )?;
        let new = Repository::discover(path)?.head()?.peel_to_commit()?.id();
        if move_stacked {
            for (name, _) in old_tips.iter().filter(|(_, tip)| *tip == id) {
                cli::run(
                    path,
                    &[
                        "update-ref",
                        &format!("refs/heads/{name}"),
                        &new.to_string(),
                        &id.to_string(),
                    ],
                    None,
                )?;
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        return Ok(new.to_string());
    }

    // An older commit: a rebase from its parent, picking each commit, with
    // the new message put on the one.
    let move_them = move_stacked && effects.can_move && !old_tips.is_empty();
    let mut walk = repo.revwalk()?;
    walk.push(repo.head()?.peel_to_commit()?.id())?;
    walk.hide(id)?;
    walk.set_sorting(Sort::TOPOLOGICAL | Sort::REVERSE)?;
    let mut todo = String::new();
    let line = |c: Oid, todo: &mut String| {
        todo.push_str(&format!("pick {c}\n"));
        if c == id {
            todo.push_str(&format!(
                "exec git commit --amend --quiet --cleanup=strip -F {}\n",
                quoted(&file)
            ));
        }
        if move_them {
            for (name, _) in old_tips.iter().filter(|(_, tip)| *tip == c) {
                todo.push_str(&format!("update-ref refs/heads/{name}\n"));
            }
        }
    };
    line(id, &mut todo);
    for c in walk {
        line(c?, &mut todo);
    }
    let plan = dir.join("todo");
    std::fs::write(&plan, todo).map_err(|e| prepare(&e))?;
    let editor = format!("cp {}", quoted(&plan));
    let parent = repo.find_commit(id)?.parent_ids().next();
    let base = parent.map(|p| p.to_string());
    let mut args = vec!["rebase", "-i", "--autostash"];
    if move_them {
        args.push("--update-refs");
    }
    match &base {
        Some(b) => args.push(b),
        None => args.push("--root"),
    }
    let result = cli::run_env(path, &args, None, &[("GIT_SEQUENCE_EDITOR", &editor)]);
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = result {
        // A hook turned the message down, say: back to how it was.
        if in_progress(path)?.is_some() {
            let _ = cli::run(path, &["rebase", "--abort"], None);
        }
        return Err(e);
    }
    let new = cli::run(
        path,
        &["rev-parse", &format!("HEAD~{}", effects.after)],
        None,
    )?;
    Ok(new.trim().to_string())
}

/// Moves branch `name` from `expected` to `to` (refused if it's moved
/// since), as undoing an edit puts branches that moved along back.
pub fn move_branch(path: &str, name: &str, expected: &str, to: &str) -> Result<()> {
    cli::run(
        path,
        &["update-ref", &format!("refs/heads/{name}"), to, expected],
        None,
    )
    .map(drop)
    .map_err(|_| Error::Stale(name.to_string()))
}

fn prepare(e: &std::io::Error) -> Error {
    Error::Unsupported(format!("can't prepare the new message: {e}"))
}

/// Where this run's files go.
fn scratch() -> Result<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!(
        "git-raccoon-reword-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    std::fs::create_dir_all(&dir).map_err(|e| prepare(&e))?;
    Ok(dir)
}

/// A path for git's shell, which wants forward slashes, single-quoted.
fn quoted(path: &std::path::Path) -> String {
    format!(
        "'{}'",
        path.to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "'\\''")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merge::tests::{git, identity};
    use crate::testutil::TempRepo;

    fn rev(t: &TempRepo, what: &str) -> String {
        cli::run(t.path(), &["rev-parse", what], None)
            .unwrap()
            .trim()
            .to_string()
    }

    fn message(t: &TempRepo, what: &str) -> String {
        cli::run(t.path(), &["log", "-1", "--format=%B", what], None)
            .unwrap()
            .trim()
            .to_string()
    }

    /// a, b, c, d on main, each adding a file.
    fn repo() -> TempRepo {
        let t = TempRepo::new();
        identity(&t);
        git(&t, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        for n in ["a", "b", "c", "d"] {
            t.write(&format!("{n}.txt"), format!("{n}\n"));
            git(&t, &["add", "."]);
            git(&t, &["commit", "-q", "-m", n]);
        }
        t
    }

    #[test]
    fn rewords_the_checked_out_commit_leaving_whats_staged() {
        let t = repo();
        t.write("staged.txt", "staged\n");
        git(&t, &["add", "staged.txt"]);
        let effects = effects(t.path(), "HEAD").unwrap();
        assert!(effects.is_head);
        assert_eq!(effects.after, 0);
        let new = reword(t.path(), "HEAD", "d, better\n\nwith a body", false).unwrap();
        assert_eq!(new, rev(&t, "HEAD"));
        assert_eq!(message(&t, "HEAD"), "d, better\n\nwith a body");
        let staged = cli::run(t.path(), &["diff", "--cached", "--name-only"], None).unwrap();
        assert_eq!(staged.trim(), "staged.txt", "still staged, not folded in");
        let files = cli::run(
            t.path(),
            &["show", "--name-only", "--format=", "HEAD"],
            None,
        )
        .unwrap();
        assert_eq!(files.trim(), "d.txt");
    }

    #[test]
    fn rewords_an_older_commit_and_the_first() {
        let t = repo();
        t.write("a.txt", "changed, not committed\n");
        let b = rev(&t, "HEAD~2");
        let effects = effects(t.path(), &b).unwrap();
        assert!(!effects.is_head);
        assert_eq!(effects.after, 2);
        let new = reword(t.path(), &b, "b, reworded", false).unwrap();
        assert_eq!(new, rev(&t, "HEAD~2"));
        assert_eq!(message(&t, "HEAD~2"), "b, reworded");
        assert_eq!(message(&t, "HEAD"), "d");
        assert_eq!(message(&t, "HEAD~1"), "c");
        assert_eq!(
            std::fs::read_to_string(t.dir.join("a.txt")).unwrap(),
            "changed, not committed\n",
            "uncommitted changes put back"
        );
        // The first commit of all.
        let first = rev(&t, "HEAD~3");
        reword(t.path(), &first, "a, the first", false).unwrap();
        assert_eq!(message(&t, "HEAD~3"), "a, the first");
        assert_eq!(message(&t, "HEAD~2"), "b, reworded");
    }

    #[test]
    fn says_who_else_has_it_and_moves_stacked_branches() {
        let t = repo();
        let b = rev(&t, "HEAD~2");
        // "stacked" points at c (rewritten); "older" branched off from b
        // with a commit of its own (keeps the old b).
        git(&t, &["branch", "stacked", "HEAD~1"]);
        git(&t, &["checkout", "-q", "-b", "older", &b]);
        t.write("o.txt", "o\n");
        git(&t, &["add", "."]);
        git(&t, &["commit", "-q", "-m", "o"]);
        git(&t, &["checkout", "-q", "main"]);
        let effects = effects(t.path(), &b).unwrap();
        assert_eq!(effects.stacked, ["stacked"]);
        assert_eq!(effects.keep_old, ["older"]);
        assert!(effects.pushed.is_empty());
        if effects.can_move {
            reword(t.path(), &b, "b, reworded", true).unwrap();
            assert_eq!(rev(&t, "stacked"), rev(&t, "main~1"), "moved along");
            assert_eq!(message(&t, "stacked~1"), "b, reworded");
        }
        assert_eq!(message(&t, "older~1"), "b", "keeps the old one");
    }

    #[test]
    fn says_why_it_cant() {
        let t = repo();
        let b = rev(&t, "HEAD~2");
        // Only on another branch.
        git(&t, &["checkout", "-q", "-b", "side", "HEAD~1"]);
        t.write("s.txt", "s\n");
        git(&t, &["add", "."]);
        git(&t, &["commit", "-q", "-m", "s"]);
        let s = rev(&t, "HEAD");
        git(&t, &["checkout", "-q", "main"]);
        assert_eq!(
            effects(t.path(), &s).unwrap_err(),
            "Check out side to edit its messages."
        );
        // A merge after it.
        git(&t, &["merge", "-q", "--no-ff", "-m", "merge side", "side"]);
        let why = effects(t.path(), &b).unwrap_err();
        assert!(why.starts_with("A merge comes after it on main"), "{why}");
        assert!(
            effects(t.path(), "HEAD").is_ok(),
            "the merge itself can be amended"
        );
        // No branch.
        git(&t, &["checkout", "-q", "--detach"]);
        assert_eq!(
            effects(t.path(), "HEAD").unwrap_err(),
            "No branch is checked out."
        );
        git(&t, &["checkout", "-q", "main"]);
        // An empty summary.
        assert!(reword(t.path(), "HEAD", "  \nbody", false).is_err());
    }

    #[test]
    fn a_hook_turning_it_down_leaves_it_as_it_was() {
        let t = repo();
        let hooks = t.dir.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        let hook = hooks.join("commit-msg");
        std::fs::write(&hook, "#!/bin/sh\necho 'no, thanks' >&2\nexit 1\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let before = rev(&t, "HEAD");
        let b = rev(&t, "HEAD~2");
        assert!(reword(t.path(), &b, "b, reworded", false).is_err());
        assert!(
            in_progress(t.path()).unwrap().is_none(),
            "not left half done"
        );
        assert_eq!(rev(&t, "HEAD"), before);
        assert!(reword(t.path(), "HEAD", "d, reworded", false).is_err());
        assert_eq!(rev(&t, "HEAD"), before);
    }

    #[test]
    fn knows_whats_pushed() {
        let t = repo();
        let up = rev(&t, "HEAD~1");
        git(&t, &["update-ref", "refs/remotes/origin/main", &up]);
        let e = effects(t.path(), "HEAD~2").unwrap();
        assert_eq!(e.pushed, ["origin/main"]);
        assert!(effects(t.path(), "HEAD").unwrap().pushed.is_empty());
    }
}
