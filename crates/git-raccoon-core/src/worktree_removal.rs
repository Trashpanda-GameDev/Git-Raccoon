//! Removing a worktree without taking anything else with it.
//!
//! A worktree's folder can hold links to elsewhere: `npm link`, workspaces,
//! pnpm, or a `file:../game` dependency put a symbolic link (a junction, on
//! Windows) inside `node_modules`, often to the main repository itself. A
//! removal that follows such a link deletes what it points to. So here:
//! links are found without following any, cut as links, and only then is
//! the folder moved to the Recycle Bin (or the Trash). Nothing that should
//! outlive the worktree is removed with it: a folder holding the main
//! repository, another worktree, or a repository open elsewhere is refused.

use std::path::{Path, PathBuf};

use crate::{Error, Result, cli, modules};

/// What removing a worktree would take, or why it can't be removed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    pub folder: String,
    /// The branch checked out in it (it stays).
    pub branch: Option<String>,
    /// Changes not committed: changed, untracked, and ignored files (as
    /// Git lists them; an ignored folder is one entry ending in `/`).
    pub changed: Vec<String>,
    pub untracked: Vec<String>,
    pub ignored: Vec<String>,
    /// Links inside it (path in the folder, where it points): cut, never
    /// followed.
    pub links: Vec<(String, String)>,
    /// Other Git repositories inside it (paths in the folder): removed
    /// with it.
    pub nested: Vec<String>,
    /// Why it can't be removed, if it can't.
    pub refused: Option<String>,
}

/// Where a removed worktree's folder goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discard {
    /// The Recycle Bin, or the Trash: it can be put back.
    RecycleBin,
    /// Deleted for good (when the Recycle Bin can't take it).
    Permanently,
}

/// What removing the worktree at `folder` of the repository at `repo` would
/// take. `keep`: other folders that mustn't go with it (repositories open
/// elsewhere).
pub fn plan(repo: &str, folder: &str, keep: &[String]) -> Result<Plan> {
    let all = modules::worktrees(repo)?;
    let this = all.iter().find(|w| same(&w.path, folder)).ok_or_else(|| {
        Error::Unsupported(format!("{folder} isn't a worktree of this repository"))
    })?;
    let mut plan = Plan {
        folder: this.path.clone(),
        branch: this.branch.clone(),
        ..Plan::default()
    };
    let root = PathBuf::from(&this.path);
    if this.main {
        plan.refused = Some("It's the repository's main folder.".into());
        return Ok(plan);
    }
    if this.locked {
        plan.refused = Some("It's locked (git worktree lock): unlock it first.".into());
        return Ok(plan);
    }
    // What mustn't go with it: the main folder, the other worktrees, and
    // whatever else is open.
    let mut protected: Vec<(String, &str)> = all
        .iter()
        .filter(|w| !same(&w.path, &this.path))
        .map(|w| {
            let what = if w.main {
                "the repository's main folder"
            } else {
                "another worktree"
            };
            (w.path.clone(), what)
        })
        .collect();
    protected.extend(
        keep.iter()
            .map(|k| (k.clone(), "a repository open in Git Raccoon")),
    );
    for (path, what) in &protected {
        if inside(Path::new(path), &root) {
            plan.refused = Some(format!(
                "It contains {what}, {path}: removing it would remove that too."
            ));
            return Ok(plan);
        }
    }
    if root.exists() {
        (plan.links, plan.nested) = walk(&root)?;
        let status = cli::run(&this.path, &["status", "--porcelain", "--ignored"], None)?;
        for line in status.lines() {
            let Some((code, path)) = line.split_at_checked(3) else {
                continue;
            };
            match code.trim() {
                "??" => plan.untracked.push(path.to_string()),
                "!!" => plan.ignored.push(path.to_string()),
                _ => plan.changed.push(path.to_string()),
            }
        }
    }
    Ok(plan)
}

/// Removes the worktree at `folder`: checked again as [`plan`] does (and
/// refused the same way), its links cut, the folder moved to the Recycle
/// Bin (or deleted, if asked), and Git told it's gone. Its branch stays.
/// When the Recycle Bin can't take it, nothing is removed and the error
/// says so ([`Error::Trash`]).
pub fn remove(repo: &str, folder: &str, keep: &[String], discard: Discard) -> Result<()> {
    let plan = plan(repo, folder, keep)?;
    if let Some(why) = plan.refused {
        return Err(Error::Unsupported(format!(
            "the worktree wasn't removed. {why}"
        )));
    }
    let root = PathBuf::from(&plan.folder);
    // Where Git keeps its record of the worktree (`.git/worktrees/<name>`),
    // read before the folder goes.
    let record = admin_dir(repo, &root);
    if root.exists() {
        // The links first, as links: what they point to is never touched.
        for (link, _) in &plan.links {
            cut(&root.join(link))?;
        }
        // None left (one made meanwhile, say): stop rather than follow it.
        let (left, _) = walk(&root)?;
        if let Some((link, _)) = left.first() {
            return Err(Error::Unsupported(format!(
                "the worktree wasn't removed: it still has a link ({link})"
            )));
        }
        match discard {
            Discard::RecycleBin => {
                trash::delete(&root).map_err(|e| Error::Trash(e.to_string()))?;
            }
            Discard::Permanently => std::fs::remove_dir_all(&root)
                .map_err(|e| Error::Unsupported(format!("couldn't delete {}: {e}", plan.folder)))?,
        }
    }
    match record {
        Some(dir) => std::fs::remove_dir_all(&dir).or_else(|e| {
            if dir.exists() {
                Err(Error::Unsupported(format!(
                    "the folder went, but Git's record of it couldn't be removed: {e}"
                )))
            } else {
                Ok(())
            }
        }),
        // No record found: Git forgets worktrees whose folder is gone.
        None => cli::run(repo, &["worktree", "prune"], None).map(drop),
    }
}

/// Git's record of the worktree at `root`: the folder its `.git` file
/// names, when it's in this repository's `worktrees` folder (and only then).
fn admin_dir(repo: &str, root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join(".git")).ok()?;
    let gitdir = PathBuf::from(text.trim().strip_prefix("gitdir:")?.trim());
    let common = cli::run(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        None,
    )
    .ok()?;
    let worktrees = PathBuf::from(common.trim()).join("worktrees");
    let (gitdir, worktrees) = (canonical(&gitdir), canonical(&worktrees));
    (gitdir.parent() == Some(worktrees.as_path())).then_some(gitdir)
}

/// Links in a folder (path in it, where it points), and the other Git
/// repositories in it (paths in it).
type Found = (Vec<(String, String)>, Vec<String>);

/// Every link in `root` and every other Git repository in it, found
/// without following any link.
fn walk(root: &Path) -> Result<Found> {
    let (mut links, mut nested) = (Vec::new(), Vec::new());
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        let entries = std::fs::read_dir(&dir)
            .map_err(|e| Error::Unsupported(format!("couldn't look in {}: {e}", dir.display())))?;
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if is_link(&meta) {
                let to = std::fs::read_link(&path).map_or_else(
                    |_| "somewhere else".to_string(),
                    |t| t.display().to_string(),
                );
                links.push((rel, to));
            } else if meta.is_dir() {
                if path.file_name().is_some_and(|n| n == ".git") {
                    // A repository's own Git folder: nothing of ours in it.
                    if dir != root {
                        nested.push(
                            dir.strip_prefix(root)
                                .unwrap_or(&dir)
                                .to_string_lossy()
                                .replace('\\', "/"),
                        );
                    }
                    continue;
                }
                todo.push(path);
            } else if path.file_name().is_some_and(|n| n == ".git") && dir != root {
                // A worktree or submodule of another repository.
                nested.push(
                    dir.strip_prefix(root)
                        .unwrap_or(&dir)
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    links.sort();
    nested.sort();
    nested.dedup();
    Ok((links, nested))
}

/// A symbolic link, or on Windows any reparse point (junctions included).
fn is_link(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

/// Removes a link itself (never what it points to).
fn cut(link: &Path) -> Result<()> {
    let failed = |e: std::io::Error| {
        Error::Unsupported(format!("couldn't remove the link {}: {e}", link.display()))
    };
    #[cfg(windows)]
    {
        // A link to a folder (or a junction) is removed as a folder: that
        // takes the link, and leaves the folder it points to as it is.
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
        let meta = std::fs::symlink_metadata(link).map_err(failed)?;
        if meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY != 0 {
            return std::fs::remove_dir(link).map_err(failed);
        }
    }
    std::fs::remove_file(link).map_err(failed)
}

fn canonical(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// `inner` is `outer`, or inside it.
fn inside(inner: &Path, outer: &Path) -> bool {
    canonical(inner).starts_with(canonical(outer))
}

fn same(a: &str, b: &str) -> bool {
    canonical(Path::new(a)) == canonical(Path::new(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempRepo;

    /// A repository with a worktree on a new branch, beside it.
    fn with_worktree() -> (TempRepo, PathBuf) {
        let t = TempRepo::new();
        t.write("a", "1");
        t.commit_all("first");
        let wt = PathBuf::from(format!("{}-wt", t.path().trim_end_matches(['/', '\\'])));
        let _ = std::fs::remove_dir_all(&wt);
        modules::add_worktree(t.path(), &wt.to_string_lossy(), "side", true, "HEAD").unwrap();
        (t, wt)
    }

    fn listed(t: &TempRepo, wt: &Path) -> bool {
        modules::worktrees(t.path())
            .unwrap()
            .iter()
            .any(|w| same(&w.path, &wt.to_string_lossy()))
    }

    #[cfg(unix)]
    #[test]
    fn cuts_a_link_to_the_main_repository_and_keeps_what_it_points_to() {
        let (t, wt) = with_worktree();
        // As `npm link` or a file: dependency would: node_modules/game is a
        // link to the main repository.
        std::fs::create_dir_all(wt.join("node_modules")).unwrap();
        std::os::unix::fs::symlink(t.path(), wt.join("node_modules/game")).unwrap();
        std::fs::write(wt.join("notes.txt"), "mine").unwrap();
        let folder = wt.to_string_lossy().to_string();

        let p = plan(t.path(), &folder, &[]).unwrap();
        assert_eq!(p.refused, None);
        assert_eq!(p.branch.as_deref(), Some("side"));
        assert_eq!(p.links.len(), 1, "{:?}", p.links);
        assert_eq!(p.links[0].0, "node_modules/game");
        assert!(p.untracked.iter().any(|u| u == "notes.txt"), "{p:?}");

        remove(t.path(), &folder, &[], Discard::Permanently).unwrap();
        assert!(!wt.exists(), "the worktree's folder is gone");
        assert!(!listed(&t, &wt), "and Git forgot it");
        // The main repository, which the link pointed to, is untouched.
        assert_eq!(std::fs::read_to_string(t.dir.join("a")).unwrap(), "1");
        assert!(t.dir.join(".git").exists());
        // Its branch stays.
        assert!(t.repo.find_branch("side", git2::BranchType::Local).is_ok());
    }

    #[cfg(windows)]
    #[test]
    fn cuts_a_junction_to_the_main_repository_and_keeps_what_it_points_to() {
        let (t, wt) = with_worktree();
        std::fs::create_dir_all(wt.join("node_modules")).unwrap();
        let junction = wt.join("node_modules").join("game");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&t.dir)
            .output()
            .unwrap();
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
        let folder = wt.to_string_lossy().to_string();

        let p = plan(t.path(), &folder, &[]).unwrap();
        assert_eq!(
            p.links.len(),
            1,
            "the junction is seen as a link: {:?}",
            p.links
        );

        remove(t.path(), &folder, &[], Discard::Permanently).unwrap();
        assert!(!wt.exists());
        assert!(!listed(&t, &wt));
        assert_eq!(std::fs::read_to_string(t.dir.join("a")).unwrap(), "1");
        assert!(t.dir.join(".git").exists());
    }

    #[test]
    fn lists_repositories_inside_and_removes_them_with_it() {
        let (t, wt) = with_worktree();
        let inner = wt.join("Packages").join("tools");
        git2::Repository::init(&inner).unwrap();
        std::fs::write(inner.join("x"), "x").unwrap();
        let folder = wt.to_string_lossy().to_string();
        let p = plan(t.path(), &folder, &[]).unwrap();
        assert_eq!(
            p.refused, None,
            "a package's own repository doesn't stop it"
        );
        assert_eq!(p.nested, vec!["Packages/tools".to_string()]);
        remove(t.path(), &folder, &[], Discard::Permanently).unwrap();
        assert!(!wt.exists());
    }

    #[test]
    fn refuses_a_folder_holding_what_must_stay() {
        let (t, wt) = with_worktree();
        let folder = wt.to_string_lossy().to_string();
        // A repository open elsewhere, inside the worktree's folder.
        let open = wt.join("open-elsewhere");
        git2::Repository::init(&open).unwrap();
        let keep = vec![open.to_string_lossy().to_string()];
        let p = plan(t.path(), &folder, &keep).unwrap();
        assert!(
            p.refused
                .as_deref()
                .is_some_and(|r| r.contains("a repository open in Git Raccoon")),
            "{p:?}"
        );
        let err = remove(t.path(), &folder, &keep, Discard::Permanently).unwrap_err();
        assert!(err.to_string().contains("wasn't removed"), "{err}");
        assert!(open.join(".git").exists(), "nothing was removed");
        assert!(listed(&t, &wt));
        // The main folder itself can't be removed.
        let main = plan(t.path(), t.path(), &[]).unwrap();
        assert!(
            main.refused
                .as_deref()
                .is_some_and(|r| r.contains("main folder"))
        );
        let _ = std::fs::remove_dir_all(&wt);
    }
}
