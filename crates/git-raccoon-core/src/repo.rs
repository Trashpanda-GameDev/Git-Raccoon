//! A repository's history and ref labels, laid out for the commit graph.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use git2::{Oid, Repository, Sort};

use crate::Result;
use crate::graph::{self, Edge};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RefKind {
    /// A detached HEAD.
    Head,
    Local,
    Remote,
    Tag,
    /// A stash ("stash@{0}"), shown above the commit it was made on.
    Stash,
}

#[derive(Debug, Clone)]
pub struct RefLabel {
    pub name: String,
    pub kind: RefKind,
    /// The checked-out branch, or the detached HEAD.
    pub is_head: bool,
}

#[derive(Debug)]
pub struct GraphCommit {
    pub id: String,
    pub parents: Vec<String>,
    pub summary: String,
    pub author: String,
    pub time: i64,
    pub refs: Vec<RefLabel>,
    pub column: usize,
    pub edges: Vec<Edge>,
}

/// Which branches the history is walked from: all (the default), only
/// some (a solo view), or all but some (hidden). Names as shown: `main`,
/// `origin/main`. A branch and its remote are one: naming either brings
/// the other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Focus {
    pub only: Vec<String>,
    pub hidden: Vec<String>,
}

impl Focus {
    pub fn is_all(&self) -> bool {
        self.only.is_empty() && self.hidden.is_empty()
    }
}

/// The full names of the refs a branch name stands for: the branch, and
/// its counterpart (a local branch's upstream, or the same name on a
/// remote; a remote branch's local branch).
pub fn branch_pair(repo: &Repository, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(local) = repo.find_branch(name, git2::BranchType::Local) {
        out.push(format!("refs/heads/{name}"));
        match local.upstream() {
            Ok(up) => {
                if let Some(n) = up.get().name() {
                    out.push(n.to_string());
                }
            }
            Err(_) => {
                // No upstream (or its remote is gone): the same name on a
                // remote.
                if let Ok(refs) = repo.references_glob(&format!("refs/remotes/*/{name}")) {
                    for r in refs.flatten() {
                        if let Some(n) = r.name()
                            && n.split('/').count() == name.split('/').count() + 3
                        {
                            out.push(n.to_string());
                        }
                    }
                }
            }
        }
    } else if repo.find_branch(name, git2::BranchType::Remote).is_ok() {
        let full = format!("refs/remotes/{name}");
        out.push(full.clone());
        // The local branches following it; else one of the same name.
        let mut followed = false;
        if let Ok(branches) = repo.branches(Some(git2::BranchType::Local)) {
            for (b, _) in branches.flatten() {
                if b.upstream()
                    .ok()
                    .and_then(|u| u.get().name().map(String::from))
                    == Some(full.clone())
                    && let Some(n) = b.get().name()
                {
                    out.push(n.to_string());
                    followed = true;
                }
            }
        }
        if !followed
            && let Some((_, short)) = name.split_once('/')
            && repo.find_branch(short, git2::BranchType::Local).is_ok()
        {
            out.push(format!("refs/heads/{short}"));
        }
    }
    out
}

/// The checked-out branch, if HEAD is on one.
pub fn head_branch(path: &str) -> Option<String> {
    let repo = Repository::discover(path).ok()?;
    let head = repo.head().ok()?;
    head.is_branch()
        .then(|| head.shorthand().map(String::from))
        .flatten()
}

/// The repository's main branch: the remote's default (`origin/HEAD`, by
/// its local branch when there is one), else `main` or `master`.
pub fn default_branch(path: &str) -> Option<String> {
    let repo = Repository::discover(path).ok()?;
    if let Ok(r) = repo.find_reference("refs/remotes/origin/HEAD")
        && let Some(target) = r.symbolic_target()
    {
        let short = target.trim_start_matches("refs/remotes/origin/");
        if repo.find_branch(short, git2::BranchType::Local).is_ok() {
            return Some(short.to_string());
        }
        return Some(format!("origin/{short}"));
    }
    ["main", "master"]
        .into_iter()
        .find(|n| repo.find_branch(n, git2::BranchType::Local).is_ok())
        .map(String::from)
}

/// How many commits all branches, remote branches, tags and HEAD reach
/// (to say "9 of 3,100" in a solo view).
pub fn count_all(path: &str) -> Option<usize> {
    crate::cli::run(
        path,
        &[
            "rev-list",
            "--count",
            "--branches",
            "--remotes",
            "--tags",
            "HEAD",
        ],
        None,
    )
    .ok()?
    .trim()
    .parse()
    .ok()
}

/// One page of the graph, `commits[i]` being row `offset + i`.
#[derive(Debug)]
pub struct GraphPage {
    /// Identifies the history this page came from; changes on every reload.
    pub snapshot: u64,
    pub offset: usize,
    pub commits: Vec<GraphCommit>,
    /// Number of commits in the whole history.
    pub total: usize,
    /// Number of lanes the whole graph needs.
    pub width: usize,
    /// Checked-out branch name (even before its first commit), or `None`
    /// when HEAD is detached.
    pub branch: Option<String>,
    /// Absolute path of the working directory (or git dir if bare).
    pub path: String,
}

/// The full commit order and graph layout of a repository, computed once so
/// pages of it can be served cheaply as the user scrolls.
pub struct History {
    pub snapshot: u64,
    git_dir: std::path::PathBuf,
    path: String,
    branch: Option<String>,
    /// The commit HEAD points at, if any.
    head: Option<Oid>,
    ids: Vec<Oid>,
    index: HashMap<Oid, usize, BuildHasherDefault<OidHasher>>,
    layout: graph::Layout,
    labels: HashMap<Oid, Vec<RefLabel>>,
    /// In a solo view: the branches shown (`main`, `origin/main`), each
    /// with its counterpart. Empty when everything is.
    pub solo: Vec<String>,
}

/// Hashes commit ids, which are already random: their first bytes will do.
#[derive(Default)]
pub struct OidHasher(u64);

impl Hasher for OidHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for (i, b) in bytes.iter().take(8).enumerate() {
            self.0 ^= u64::from(*b) << (i * 8);
        }
    }

    // The length an array is hashed with says nothing: every id is 20 bytes.
    fn write_usize(&mut self, _: usize) {}
}

/// Histories this big get Git's commit-graph cache, if they lack one.
const COMMIT_GRAPH_AT: usize = 50_000;

/// Every commit reachable from `tips`, newest first (parents after
/// children), with its parents, from `git rev-list`.
fn walk_with_git(path: &str, tips: &[Oid]) -> Result<Vec<(Oid, Vec<Oid>)>> {
    let mut pairs = Vec::new();
    if tips.is_empty() {
        return Ok(pairs);
    }
    let input: String = tips.iter().map(|t| format!("{t}\n")).collect();
    crate::cli::run_lines(
        path,
        &["rev-list", "--date-order", "--parents", "--stdin"],
        &input,
        &mut |line| {
            let mut ids = line.split(' ').map(Oid::from_str);
            if let Some(id) = ids.next() {
                let parents = ids.collect::<std::result::Result<Vec<_>, _>>()?;
                pairs.push((id?, parents));
            }
            Ok(())
        },
    )?;
    Ok(pairs)
}

/// Writes Git's commit-graph cache in the background if the repository
/// has none, so the next walk is faster. (Git writes the same file itself
/// during `git gc` and `git maintenance`.)
fn offer_commit_graph(git_dir: &std::path::Path, path: &str) {
    let info = git_dir.join("objects").join("info");
    if info.join("commit-graph").exists() || info.join("commit-graphs").exists() {
        return;
    }
    let path = path.to_string();
    std::thread::spawn(move || {
        let _ = crate::cli::run(&path, &["commit-graph", "write", "--reachable"], None);
    });
}

/// Puts each stash just above the commit it was made on (drawn as a short
/// branch from it; its other parents, git's own bookkeeping of the index
/// and untracked files, are left out), and labels it.
fn with_stashes(
    repo: &Repository,
    pairs: Vec<(Oid, Vec<Oid>)>,
    labels: &mut HashMap<Oid, Vec<RefLabel>>,
) -> Vec<(Oid, Vec<Oid>)> {
    let Ok(log) = repo.reflog("refs/stash") else {
        return pairs;
    };
    // Stashes by the commit they were made on, newest first.
    let mut on: HashMap<Oid, Vec<Oid>> = HashMap::new();
    for (i, entry) in log.iter().enumerate() {
        let id = entry.id_new();
        let Ok(parent) = repo.find_commit(id).and_then(|c| c.parent_id(0)) else {
            continue;
        };
        on.entry(parent).or_default().push(id);
        labels.entry(id).or_default().push(RefLabel {
            name: format!("stash@{{{i}}}"),
            kind: RefKind::Stash,
            is_head: false,
        });
    }
    if on.is_empty() {
        return pairs;
    }
    let mut out = Vec::with_capacity(pairs.len() + log.len());
    for pair in pairs {
        if let Some(stashes) = on.remove(&pair.0) {
            out.extend(stashes.into_iter().map(|s| (s, vec![pair.0])));
        }
        out.push(pair);
    }
    // Stashes on commits beyond what's shown aren't labelled either.
    for stashes in on.into_values() {
        for s in stashes {
            labels.remove(&s);
        }
    }
    out
}

impl History {
    /// Walks every commit reachable from any branch, remote branch, tag or
    /// HEAD, newest first, and lays out the graph.
    pub fn load(path: &str, snapshot: u64) -> Result<History> {
        Self::load_focused(path, snapshot, &Focus::default())
    }

    /// [`History::load`], from the branches `focus` names (or all but the
    /// ones it hides). Names that no longer exist are passed over; with
    /// none of a solo view's left, it's everything.
    pub fn load_focused(path: &str, snapshot: u64, focus: &Focus) -> Result<History> {
        let repo = Repository::discover(path)?;
        let only: std::collections::HashSet<String> = focus
            .only
            .iter()
            .flat_map(|n| branch_pair(&repo, n))
            .collect();
        let hidden: std::collections::HashSet<String> = focus
            .hidden
            .iter()
            .flat_map(|n| branch_pair(&repo, n))
            .collect();
        let walked = |full: &str| {
            if only.is_empty() {
                !hidden.contains(full)
            } else {
                only.contains(full)
            }
        };
        let head = repo.head().ok();
        let head_branch = match &head {
            Some(h) => h.is_branch().then(|| h.name().map(String::from)).flatten(),
            // No commits yet: HEAD still names the branch they'll go on.
            None => repo
                .find_reference("HEAD")
                .ok()
                .and_then(|r| r.symbolic_target().map(String::from)),
        };

        let mut walk = repo.revwalk()?;
        walk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME)?;

        let mut labels: HashMap<Oid, Vec<RefLabel>> = HashMap::new();
        let mut tips: Vec<Oid> = Vec::new();
        for reference in repo.references()? {
            let reference = reference?;
            if reference.symbolic_target().is_some() {
                continue; // e.g. refs/remotes/origin/HEAD
            }
            let kind = if reference.is_branch() {
                RefKind::Local
            } else if reference.is_remote() {
                RefKind::Remote
            } else if reference.is_tag() {
                RefKind::Tag
            } else {
                continue; // notes, stash, etc.
            };
            let Ok(commit) = reference.peel_to_commit() else {
                continue; // tags on trees or blobs
            };
            // Labelled whether walked or not: shown when their commit is.
            if walked(reference.name().unwrap_or_default()) {
                walk.push(commit.id())?;
                tips.push(commit.id());
            }
            labels.entry(commit.id()).or_default().push(RefLabel {
                name: reference.shorthand().unwrap_or_default().to_string(),
                kind,
                is_head: kind == RefKind::Local
                    && reference.name().map(String::from) == head_branch,
            });
        }

        let head_walked =
            only.is_empty() || head_branch.as_deref().is_some_and(|b| only.contains(b));
        if let Some(head) = head.as_ref()
            && let Some(id) = head.target()
        {
            if head_walked {
                walk.push(id)?;
                tips.push(id);
            }
            if !head.is_branch() {
                labels.entry(id).or_default().push(RefLabel {
                    name: "HEAD".into(),
                    kind: RefKind::Head,
                    is_head: true,
                });
            }
        }
        for refs in labels.values_mut() {
            refs.sort_by(|a, b| {
                b.is_head
                    .cmp(&a.is_head)
                    .then(a.kind.cmp(&b.kind))
                    .then(a.name.cmp(&b.name))
            });
        }

        // Git's own walk is several times faster on big histories (and uses
        // its commit-graph cache, if there is one). Without git, libgit2's.
        let workdir = repo.workdir().unwrap_or_else(|| repo.path());
        let pairs = match walk_with_git(&workdir.to_string_lossy(), &tips) {
            Ok(pairs) => pairs,
            Err(_) => {
                let mut pairs: Vec<(Oid, Vec<Oid>)> = Vec::new();
                for id in walk {
                    let id = id?;
                    let commit = repo.find_commit(id)?;
                    pairs.push((id, commit.parent_ids().collect()));
                }
                pairs
            }
        };
        if pairs.len() >= COMMIT_GRAPH_AT {
            offer_commit_graph(repo.path(), &workdir.to_string_lossy());
        }
        // The checked-out commit on the left.
        let checked_out = head.as_ref().and_then(git2::Reference::target);
        let pairs = with_stashes(&repo, pairs, &mut labels);
        let layout = graph::layout(&pairs, checked_out.as_ref());
        let ids: Vec<Oid> = pairs.into_iter().map(|(id, _)| id).collect();
        let mut index = HashMap::with_capacity_and_hasher(ids.len(), BuildHasherDefault::default());
        index.extend(ids.iter().enumerate().map(|(i, id)| (*id, i)));

        Ok(History {
            snapshot,
            git_dir: repo.path().to_path_buf(),
            path: workdir.display().to_string(),
            branch: head_branch.map(|n| n.trim_start_matches("refs/heads/").to_string()),
            head: head.as_ref().and_then(|h| h.target()),
            ids,
            index,
            layout,
            labels,
            solo: {
                let mut solo: Vec<String> = only
                    .iter()
                    .map(|n| {
                        n.trim_start_matches("refs/heads/")
                            .trim_start_matches("refs/remotes/")
                            .to_string()
                    })
                    .collect();
                solo.sort();
                solo
            },
        })
    }

    /// Absolute path of the working directory (or git dir if bare).
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Checked-out branch name (even before its first commit), or `None`
    /// when HEAD is detached.
    /// The row of the commit HEAD points at.
    pub fn head_row(&self) -> Option<usize> {
        self.head.and_then(|id| self.index.get(&id).copied())
    }

    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    /// Number of lanes the whole graph needs.
    pub fn width(&self) -> usize {
        self.layout.width
    }

    /// Commit ids in row order.
    pub fn ids(&self) -> &[Oid] {
        &self.ids
    }

    pub fn open_repo(&self) -> Result<Repository> {
        Ok(Repository::open(&self.git_dir)?)
    }

    pub fn total(&self) -> usize {
        self.ids.len()
    }

    /// How many of the rows are commits (not stashes, shown beside theirs).
    pub fn commits(&self) -> usize {
        let stashes = self
            .labels
            .values()
            .filter(|l| l.iter().any(|r| r.kind == RefKind::Stash))
            .count();
        self.ids.len().saturating_sub(stashes)
    }

    /// The row of a commit, if it is in the history.
    pub fn locate(&self, id: &str) -> Option<usize> {
        Oid::from_str(id)
            .ok()
            .and_then(|id| self.index.get(&id).copied())
    }

    /// Rows `offset .. offset + limit` (clamped to the history's end).
    pub fn page(&self, offset: usize, limit: usize) -> Result<GraphPage> {
        let repo = self.open_repo()?;
        let start = offset.min(self.ids.len());
        let end = offset.saturating_add(limit).min(self.ids.len());
        let mut commits = Vec::with_capacity(end - start);
        for row in start..end {
            let commit = repo.find_commit(self.ids[row])?;
            let layout = &self.layout.rows[row];
            commits.push(GraphCommit {
                id: commit.id().to_string(),
                parents: commit.parent_ids().map(|p| p.to_string()).collect(),
                summary: commit.summary().unwrap_or_default().to_string(),
                author: commit.author().name().unwrap_or_default().to_string(),
                time: commit.time().seconds(),
                refs: self.labels.get(&commit.id()).cloned().unwrap_or_default(),
                column: layout.column,
                edges: layout.edges.to_vec(),
            });
        }
        Ok(GraphPage {
            snapshot: self.snapshot,
            offset: start,
            commits,
            total: self.ids.len(),
            width: self.layout.width,
            branch: self.branch.clone(),
            path: self.path.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempRepo;

    /// libgit2's walk: the fallback when git can't be run.
    fn libgit2_walk(path: &str) -> Vec<(Oid, Vec<Oid>)> {
        let repo = Repository::open(path).unwrap();
        let mut walk = repo.revwalk().unwrap();
        walk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME).unwrap();
        walk.push_glob("refs/*").unwrap();
        walk.map(|id| {
            let id = id.unwrap();
            (id, repo.find_commit(id).unwrap().parent_ids().collect())
        })
        .collect()
    }

    fn tips(path: &str) -> Vec<Oid> {
        let repo = Repository::open(path).unwrap();
        repo.references()
            .unwrap()
            .filter_map(|r| r.ok()?.peel_to_commit().ok().map(|c| c.id()))
            .collect()
    }

    /// Branches and merges, each commit a minute after the last (or all at
    /// once, with `same_time`).
    fn branchy(same_time: bool) -> TempRepo {
        let t = TempRepo::new();
        let run = |n: u64, args: &[&str]| {
            let date = format!(
                "{} +0000",
                1_600_000_000 + if same_time { 0 } else { n * 60 }
            );
            crate::cli::run_env(
                t.path(),
                args,
                None,
                &[
                    ("GIT_AUTHOR_DATE", &date),
                    ("GIT_COMMITTER_DATE", &date),
                    ("GIT_AUTHOR_NAME", "R"),
                    ("GIT_AUTHOR_EMAIL", "r@example.com"),
                    ("GIT_COMMITTER_NAME", "R"),
                    ("GIT_COMMITTER_EMAIL", "r@example.com"),
                ],
            )
            .unwrap();
        };
        let mut n = 0;
        let commit = |n: &mut u64, msg: &str| {
            *n += 1;
            run(*n, &["commit", "-q", "--allow-empty", "-m", msg]);
        };
        commit(&mut n, "base");
        for round in 0..4 {
            let branch = format!("f{round}");
            crate::cli::run(t.path(), &["switch", "-q", "-c", &branch], None).unwrap();
            commit(&mut n, "feature a");
            commit(&mut n, "feature b");
            crate::cli::run(t.path(), &["switch", "-q", "-"], None).unwrap();
            commit(&mut n, "main");
            n += 1;
            run(n, &["merge", "-q", "--no-ff", "--no-edit", &branch]);
        }
        t
    }

    #[test]
    fn git_and_libgit2_walk_alike() {
        // Distinct times: exactly the same order.
        let t = branchy(false);
        let ours = walk_with_git(t.path(), &tips(t.path())).unwrap();
        assert_eq!(ours.len(), 1 + 4 * 4);
        assert_eq!(ours, libgit2_walk(t.path()));

        // All at once (as after a rebase): the same commits, children first.
        let t = branchy(true);
        let ours = walk_with_git(t.path(), &tips(t.path())).unwrap();
        let mut a: Vec<Oid> = ours.iter().map(|p| p.0).collect();
        let mut b: Vec<Oid> = libgit2_walk(t.path()).iter().map(|p| p.0).collect();
        let row: HashMap<Oid, usize> = a.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        for (id, parents) in &ours {
            for p in parents {
                assert!(row[p] > row[id], "a parent comes after its child");
            }
        }
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn walks_all_branches_and_labels_refs() {
        let t = TempRepo::new();
        let base = t.commit(Some("HEAD"), "base", &[]);
        let main = t.commit(Some("HEAD"), "on main", &[base]);
        let feature = t.commit(Some("refs/heads/feature"), "on feature", &[base]);
        t.repo
            .tag_lightweight("v1", &t.repo.find_object(base, None).unwrap(), false)
            .unwrap();

        let g = History::load(t.path(), 1).unwrap().page(0, 100).unwrap();
        let branch = g.branch.clone().unwrap();
        assert!(branch == "master" || branch == "main", "{branch}");

        let summaries: Vec<_> = g.commits.iter().map(|c| c.summary.as_str()).collect();
        assert_eq!(summaries.len(), 3);
        assert_eq!(summaries[2], "base");
        assert_eq!(g.width, 2);

        let by_id = |id: Oid| g.commits.iter().find(|c| c.id == id.to_string()).unwrap();
        let main_refs = &by_id(main).refs;
        assert_eq!(main_refs.len(), 1);
        assert!(main_refs[0].is_head && main_refs[0].kind == RefKind::Local);
        assert_eq!(by_id(feature).refs[0].name, "feature");
        assert!(!by_id(feature).refs[0].is_head);
        assert_eq!(by_id(base).refs[0].kind, RefKind::Tag);
    }

    #[test]
    fn names_the_branch_of_an_empty_repository() {
        let t = TempRepo::new();
        t.repo.set_head("refs/heads/trunk").unwrap();
        let h = History::load(t.path(), 1).unwrap();
        assert_eq!(h.total(), 0);
        assert_eq!(h.branch(), Some("trunk"));
    }

    #[test]
    fn detached_head_gets_a_head_label() {
        let t = TempRepo::new();
        let first = t.commit(Some("HEAD"), "first", &[]);
        t.commit(Some("HEAD"), "second", &[first]);
        t.repo.set_head_detached(first).unwrap();

        let g = History::load(t.path(), 1).unwrap().page(0, 100).unwrap();
        assert_eq!(g.branch, None);
        let refs = &g.commits[1].refs;
        assert_eq!(refs[0].kind, RefKind::Head);
    }

    #[test]
    fn stashes_sit_just_above_the_commit_they_were_made_on() {
        let t = TempRepo::new();
        t.write("a.txt", "one");
        t.commit_all("first");
        t.write("a.txt", "two");
        t.commit_all("second");
        t.write("a.txt", "half-done");
        crate::stash::save(t.path(), "half-done", false, false).unwrap();
        t.write("a.txt", "again");
        crate::stash::save(t.path(), "again", false, false).unwrap();

        let g = History::load(t.path(), 1).unwrap().page(0, 100).unwrap();
        let rows: Vec<(String, Vec<String>)> = g
            .commits
            .iter()
            .map(|c| {
                let refs = c.refs.iter().map(|r| r.name.clone()).collect();
                (c.summary.clone(), refs)
            })
            .collect();
        // The newest stash first, then the older, then the commit they were
        // made on; git's index commits don't show.
        assert_eq!(rows.len(), 4, "{rows:?}");
        assert_eq!(rows[0].1, ["stash@{0}"]);
        assert!(rows[0].0.contains("again"), "{rows:?}");
        assert_eq!(rows[1].1, ["stash@{1}"]);
        assert_eq!(rows[2].0, "second");
        assert_eq!(rows[3].0, "first");
        assert_eq!(g.commits[0].refs[0].kind, RefKind::Stash);
        // The checked-out line stays on the left; stashes branch off it.
        assert_eq!(g.commits[2].column, 0);
        assert!(g.commits[0].column > 0 && g.commits[1].column > 0);
    }

    #[test]
    fn empty_repo_has_no_commits() {
        let t = TempRepo::new();
        let g = History::load(t.path(), 1).unwrap().page(0, 100).unwrap();
        assert!(g.commits.is_empty());
        assert_eq!(g.width, 0);
    }
}

#[cfg(test)]
mod paging_tests {
    use super::*;
    use crate::testutil::TempRepo;

    #[test]
    fn pages_cover_the_history_and_locate_finds_rows() {
        let t = TempRepo::new();
        let mut ids = Vec::new();
        for i in 0..25 {
            let parents: Vec<Oid> = ids.last().copied().into_iter().collect();
            ids.push(t.commit(Some("HEAD"), &format!("commit {i}"), &parents));
        }
        let h = History::load(t.path(), 7).unwrap();
        assert_eq!(h.total(), 25);

        let first = h.page(0, 10).unwrap();
        let last = h.page(20, 10).unwrap();
        assert_eq!(
            (first.snapshot, first.total, first.commits.len()),
            (7, 25, 10)
        );
        assert_eq!((last.offset, last.commits.len()), (20, 5));
        assert_eq!(first.commits[0].summary, "commit 24");
        assert_eq!(last.commits[4].summary, "commit 0");
        // The edge out of row 9 still points down to row 10.
        assert_eq!(first.commits[9].edges.len(), 1);

        assert_eq!(h.locate(&ids[0].to_string()), Some(24));
        assert_eq!(h.head_row(), Some(0));
        assert_eq!(h.locate("0000000000000000000000000000000000000000"), None);
        assert_eq!(h.locate("not a sha"), None);
        assert!(h.page(100, 10).unwrap().commits.is_empty());
    }

    #[test]
    fn walks_only_the_branches_in_a_solo_view() {
        let t = TempRepo::new();
        crate::merge::tests::identity(&t);
        let git = |args: &[&str]| crate::merge::tests::git(&t, args);
        git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
        for (file, msg) in [("a", "a"), ("b", "b")] {
            t.write(file, file);
            git(&["add", "."]);
            git(&["commit", "-q", "-m", msg]);
        }
        git(&["tag", "v1"]);
        git(&["checkout", "-q", "-b", "feature"]);
        for (file, msg) in [("f1", "f1"), ("f2", "f2")] {
            t.write(file, file);
            git(&["add", "."]);
            git(&["commit", "-q", "-m", msg]);
        }
        // Its remote one commit behind, and set as its upstream.
        git(&["update-ref", "refs/remotes/origin/feature", "HEAD~1"]);
        git(&["config", "branch.feature.remote", "origin"]);
        git(&["config", "branch.feature.merge", "refs/heads/feature"]);
        git(&["checkout", "-q", "main"]);
        t.write("m", "m");
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "main moves on"]);
        git(&["checkout", "-q", "-b", "other", "main~1"]);
        t.write("o", "o");
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "other"]);
        git(&["checkout", "-q", "main"]);
        let summaries = |focus: &Focus| {
            let h = History::load_focused(t.path(), 1, focus).unwrap();
            let page = h.page(0, 100).unwrap();
            (
                page.commits
                    .iter()
                    .map(|c| c.summary.clone())
                    .collect::<Vec<_>>(),
                h.solo.clone(),
                page.commits
                    .iter()
                    .flat_map(|c| c.refs.iter().map(|r| r.name.clone()))
                    .collect::<Vec<_>>(),
            )
        };
        let everything = summaries(&Focus::default()).0;
        assert_eq!(everything.len(), 6);

        // The branch, here and on origin, either way round.
        for name in ["feature", "origin/feature"] {
            let (shown, solo, labels) = summaries(&Focus {
                only: vec![name.into()],
                hidden: vec![],
            });
            assert_eq!(shown, ["f2", "f1", "b", "a"], "{name}");
            assert_eq!(solo, ["feature", "origin/feature"]);
            assert!(
                labels.contains(&"v1".to_string()),
                "labels on what's shown stay"
            );
            assert!(
                !labels.contains(&"main".to_string()),
                "main's newer commit isn't shown"
            );
        }
        // Two side by side; with the checked-out one, HEAD too.
        let (shown, _, _) = summaries(&Focus {
            only: vec!["feature".into(), "main".into()],
            hidden: vec![],
        });
        assert_eq!(shown.len(), 5);
        assert!(!shown.contains(&"other".to_string()));
        // Hidden: everything but it.
        let (shown, solo, _) = summaries(&Focus {
            only: vec![],
            hidden: vec!["other".into()],
        });
        assert_eq!(shown.len(), 5);
        assert!(!shown.contains(&"other".to_string()));
        assert!(solo.is_empty());
        // Gone since: everything.
        let (shown, _, _) = summaries(&Focus {
            only: vec!["gone".into()],
            hidden: vec![],
        });
        assert_eq!(shown.len(), 6);
        assert_eq!(count_all(t.path()), Some(6));
    }
}
