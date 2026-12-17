# Git Raccoon user guide

Git Raccoon shows your project's history as a graph, and lets you do everyday Git work with buttons, menus and drag and drop. It runs your own `git` underneath, so your hooks, signing, SSH keys and credential helpers work just as they do on the command line.

- [Quick start](#quick-start)
- [Installing](#installing)
- [Opening a repository](#opening-a-repository)
- [The window](#the-window)
- [Committing](#committing)
- [Branches and tags](#branches-and-tags)
- [Syncing with a remote](#syncing-with-a-remote)
- [Pull requests, merge requests and issues](#pull-requests-merge-requests-and-issues)
- [Merging, rebasing and conflicts](#merging-rebasing-and-conflicts)
- [Rewriting history](#rewriting-history)
- [Looking back: file history and blame](#looking-back-file-history-and-blame)
- [Undo](#undo)
- [Tabs, submodules and worktrees](#tabs-submodules-and-worktrees)
- [AI agents](#ai-agents)
- [Keyboard and the command palette](#keyboard-and-the-command-palette)
- [Themes and settings](#themes-and-settings)
- [Updates, feedback and crash reports](#updates-feedback-and-crash-reports)
- [Troubleshooting](#troubleshooting)

## Quick start

1. **Open a repository** from the welcome screen, or clone one.
2. **Click the `// WIP` row** at the top of the graph to see your changes.
3. **Stage** files, write a summary, and press **Commit** (Ctrl+Enter).
4. **Push** from the toolbar.

Made a mistake? **Ctrl+Z** undoes most things. Can't find something? **Ctrl+K** opens the command palette, where every action is a few letters away.

## Installing

Download the installer for your system from the [releases page](https://github.com/Trashpanda-GameDev/Git-Raccoon/releases). Git Raccoon needs [Git](https://git-scm.com) installed.

| System | Download | First run |
| --- | --- | --- |
| Windows | `GitRaccoon-win-Setup.exe` | If Windows warns about an unknown publisher: *More info* › *Run anyway*. |
| macOS (Apple Silicon) | the `.pkg` installer | Right-click Git Raccoon in Applications › *Open* (or allow it in *System Settings › Privacy & Security*). |
| Linux | the `.AppImage` | Make it executable (`chmod +x`) and run it. |

On Windows, it installs just for you (no administrator needed), into any folder you choose, and uninstalls from *Settings › Apps*. Once installed, it [keeps itself up to date](#updates-feedback-and-crash-reports).

## Opening a repository

The welcome screen offers:

- **Open a repository…**: pick its folder (or any folder inside it).
- **Clone a repository…**: paste a URL, or pick one of your repositories from a signed-in GitHub or GitLab account.
- **New repository…**: made on this computer, or on GitHub or GitLab too.
- **Recent** repositories, one click away.

Your open repositories come back the next time you start Git Raccoon.

### Cloning options

- **Shallow clone**: only the latest commit, not the history before it.
- **Sparse checkout**: only the folders you name (and the files at the top).

A progress bar shows while it clones, with a Cancel button.

### New repository options

Give it a name, a folder and its first branch's name. You can also add:

- a **.gitignore template** and a **License**;
- **Git LFS**, for large files;
- on GitHub or GitLab: a description, **Public** or **Private**, and whether to clone it here.

The extras go in a first commit, which is pushed when the repository is made on a forge.

## The window

| Part | What it shows |
| --- | --- |
| **Sidebar** (left) | Branches, remotes, tags, stashes, worktrees, submodules, and pull requests and issues. |
| **Graph** (middle) | Every commit, newest first, with branch lines and labels. |
| **Details pane** (right) | The selected commit, or your working changes. |
| **Toolbar** (top) | Repositories, the current branch, Branch, Fetch, Pull, Push, Undo, search, the command palette and settings. |

### The graph

- **Click** a commit to see it. **Double-click** a branch label to check it out.
- **Right-click** a label or commit for everything you can do with it.
- A **cloud** after a branch name means the remote's copy is at the same commit.
- **"main +2"** means more labels: point at it to see them all.
- When there are many branches side by side, the graph scrolls sideways (Shift+wheel, or the bar under *Graph*).

Moving around:

| Keys | Go to |
| --- | --- |
| ↑ / ↓, Page Up / Down | The next commits |
| Shift+↓ / Shift+↑ | Along the selected commit's branch |
| Ctrl+↓ / Ctrl+↑ | The next commit with a label |
| Home / End | The newest / oldest commit |
| Ctrl+H | The checked-out commit |

### The sidebar

- **Click** an item to jump to its commit. The **filter** box at the top narrows the lists; its **×** (or Esc) clears it.
- **Click a heading** to collapse its section (it stays collapsed for that repository, after a restart too); **drag the line** between sections to resize them.
- **Drag a branch** onto another to merge it; near the top or bottom of a section, the list scrolls to reach the rest.
- **Right-click a heading** to hide sections you don't use (also in Settings › Appearance › Sidebar).
- **Right-click a folder** of branches (`feature/` in `feature/a`, `feature/b`) for what can be done to all the branches in it, as when they're all picked (Ctrl+click or Shift+click): delete them, here or on the remote.
- **Right-click a local branch › Pin to top** to keep it at the top of *Local* (pinned branches are listed by name, with a pin); *Unpin* puts it back.

### Showing only some branches

**Right-click a branch › Show only this branch** (in the sidebar, or its label on the graph) narrows the graph to it: its commits, all the way back, and nothing newer from other branches. A branch and its remote are one: picking `feature` or `origin/feature` shows both. A bar above the graph says what's shown ("Showing only feature/cache · 9 of 3,100 commits"), with **+ main** to add the default branch back in (to see where it started and what it has gained since), **+ Add a branch**, and **Show everything**. *Show this branch too* puts another beside it; *Take it out of the solo view* drops one. In the sidebar, the branches shown are marked ◎ and the rest dimmed.

- **Current branch only** (the ◎ button beside the branch name in the toolbar, or the command palette) shows just what's checked out, and follows it when you switch.
- **Hide this branch** does the opposite: everything but it (bots' branches, old releases). The bar lists what's hidden, with *Show them again*. The checked-out branch can't be hidden.
- **Going to a commit that isn't shown** (a SHA clicked in the terminal, a request's commit, a search's answer) shows everything for the moment, with *Back to the branches you chose*.

What's shown is remembered for each repository, after a restart too.

### Columns and panes

- **Drag** the edge of the sidebar or details pane to resize it.
- **Drag a column heading** (Graph, Commit message, Author…) to move it; drag its edge to resize, or double-click the edge to fit.
- **Right-click a heading** to put the columns back as they were.

### Diffs

Click a file to see its diff. Switch between:

- **Unified** or **Split** (side by side: drag the line between the sides to give one more room, double-click it for half each);
- **Changes** (with a few lines around them) or **Whole file**.

Diffs have syntax highlighting, the changed words marked, and image previews. Long lines scroll sideways.

A changed image can be compared three ways: **Side by side**, **Swipe** (one frame, with a line you drag across it: the old version on its left, the new on its right) and **Onion skin** (the new version laid over the old, with a slider for how much of each shows). The choice is kept. Images show this way in pull/merge requests too, and when opening a new one.

With a file open, **↑** and **↓** open the previous or next file in its list (a commit's files, or the staged or unstaged changes).

### Search

**Ctrl+F** finds commits by message, author or SHA, or by the files they touch (the file button). **Enter** and **Shift+Enter** go through the matches; **Esc** closes it. The whole history is searched, as you type, without building an index first.

**Filters** narrow it down, here and in a [file's history](#looking-back-file-history-and-blame) (the funnel button lists them); a commit has to match them all, and the words typed besides:

| Filter | Finds commits |
| --- | --- |
| `author:ada` | written by someone whose name or email has "ada" in it |
| `committer:ada` | committed by them |
| `message:cache` | with "cache" in the message |
| `sha:3f2a` | whose SHA starts with 3f2a |
| `path:src/ui` | that changed a file whose path has src/ui in it |
| `after:2026-11-01` | written on or after that day |
| `before:2026-11` | written before that month |
| `date:2026-11-23` | written on that day (or in that month, or year: `date:2026`) |

Dates can also be `today`, `yesterday`, or ago: `after:3d`, `after:2w`, `after:6m`, `after:1y`. Put words with spaces in quotes: `author:"Ada Lovelace"`.

## Committing

When you have changes, a **`// WIP`** row sits at the top of the graph. Click it to see them in the details pane.

1. **Stage** what you want to commit: a file's button, or pick several (Ctrl+click, Shift+click) and right-click.
2. Write a **summary** (it turns amber past 50 characters, red past 72) and, if you like, a description.
3. **Commit**, or press Ctrl+Enter. It's committed as the [profile](#profiles) in use, shown above the button.

You can also type the summary straight into the `// WIP` row.

### Staging parts of a file

Open a file's diff, then:

- **A hunk:** its **Stage hunk** button.
- **Some lines:** click a line, Shift+click or drag for a range, Ctrl+click to add one, then right-click › **Stage selection**.

Right-click › **Copy** (or Ctrl+C) copies the picked lines. **Esc** lets go of them.

### Other things you can do

- **Amend last commit**: replace the last commit (it warns if that one is already pushed).
- **Stash**: put your changes aside. When some are staged, only those go. Right-click a stash (sidebar or graph) to apply, pop or delete it.
- **Discard**: throw changes away. Discarded files go to the Recycle Bin or Trash, so they can be recovered.
- **Ignore**: right-click new files to add them to `.gitignore`.
- **Folder view**: the tree button shows files in their folders instead of by path.

The unstaged and staged lists share the pane: drag the line between them, or click a heading to fold one away.

Your hooks run as usual. If one refuses the commit, its message is shown and your commit message is kept.

## Branches and tags

Right-click a branch, in the sidebar or on the graph:

- **Check out** (or double-click it)
- **Create branch here**, **Rename**, **Set upstream**
- **Merge into…**, **Rebase onto…**
- **Open a pull request…** (when signed in to its forge)
- **Delete…**

The **+** next to *Local* makes a new branch. Right-click a commit to make a branch or tag there, or to check that commit out. Tags can be lightweight, or annotated with a message.

### Deleting

**Delete…** asks where, with a checkbox for each place: *Local*, and each remote that has it.

- If a branch has commits that aren't anywhere else, it asks again first.
- **Undo** puts it back wherever it was deleted, remotes included.

To delete **several branches**, Ctrl+click (Cmd+click on a Mac) or Shift+click them in the sidebar, then right-click.

> **Your work is protected.** If uncommitted changes are in the way of a checkout, Git Raccoon offers to stash them first.

## Syncing with a remote

| Button | What it does |
| --- | --- |
| **Fetch** | Gets new commits from every remote, without changing your branches. |
| **Pull** | Brings the upstream's new commits into your branch. |
| **Push** | Sends your commits. |

Progress shows in the toolbar, with a Cancel button. The **arrow** beside each button picks another remote, and sets its options (remembered).

### Fetch

Git Raccoon also **fetches on its own** every 10 minutes. Change that in Settings › Git (1 to 60 minutes, or 0 for never). It never asks for a password then: a remote that needs one is left for you.

Options in the arrow menu:

- **Prune** (on to start with): removes remote branches deleted there.
- **Force**: lets fetched refs overwrite local ones, even where that loses commits. It asks first.

### Pull

By default, Pull only **fast-forwards**. If both sides have new commits, it asks whether to **merge** or **rebase**. Your uncommitted changes are put aside and back. Afterwards the branch's new commit is selected and scrolled into view, to see what came in.

Options in the arrow menu:

- **When both sides have new commits:** fast-forward only (and ask), fast-forward or else merge, or rebase.
- **Your uncommitted changes:** put aside and back, left as they are (Git may refuse), or discarded (it asks first).

### Push

- **A new branch:** a bar asks where it goes (the same name on `origin`, to start with). From then on it pushes and pulls there.
- **The remote has commits you don't:** it offers to pull first, or to **force push**. Force pushes are always *with lease*, so they never delete commits you haven't seen.

### Remotes and remote branches

- **+** next to *Remote* adds one (and fetches it). Right-click one to edit or remove it.
- Right-click a remote branch › **Delete…** deletes it on the remote, for everyone (Undo puts it back).

### Passwords and keys

Git Raccoon uses your existing Git setup: Git Credential Manager, other credential helpers, and your SSH agent. When Git needs a password, passphrase or a new host confirmed, it asks in a dialog. If you're [signed in to the forge](#signing-in), that account answers for you. For SSH, see [SSH](#ssh).

## SSH

SSH lets Git sign in to GitHub, GitLab and other hosts with a key on your computer instead of a password. Git Raccoon runs your own `ssh` and keeps your own setup: your `~/.ssh/config`, your agent and your `core.sshCommand` always win, and nothing outside `~/.ssh` and your repository's remotes is changed, and nothing without saying so first.

### Setting it up

**Set up SSH for GitHub/GitLab** does everything in one window, for an account you're [signed in to](#signing-in): a key (one you have, or a new one), remembered by the agent, added to your account, a connection test, and (from a repository) its remote switched to SSH. Steps already done are ticked and skipped; each says what it changes first, and each can be done by hand instead (*Copy it and add it myself*, then *Check again*). Open it from **Settings › SSH**, the clone dialog, a remote's menu (*Set up SSH…*), or an SSH error.

### Settings › SSH

![Settings › SSH: a key not yet in the agent, the agent, and trusted hosts matching their published keys.](../site/screenshots/ssh-settings.png)

- **Your keys** in `~/.ssh` (and those your `~/.ssh/config` names), each with its type, fingerprint and comment, whether it's **in the agent**, and on which of your accounts. *Copy public key*, *Add to the agent* (its passphrase is asked in the app), *Add to GitHub/GitLab*, *Show in folder*.
- **Create a key…** makes an ed25519 key in `~/.ssh` (with a passphrase, or none after a warning), never replacing one, and can add a `~/.ssh/config` entry for a host, shown first. **Use an existing key…** adds one from elsewhere to the agent, or uses it for a host.
- **The agent**: which one (OpenSSH's, macOS's, 1Password, GnuPG's, Windows'), whether it's running, and **Add keys to the agent when they're first used**, so you type a passphrase once (it adds `AddKeysToAgent` to `~/.ssh/config`; turning it off removes only that).
- **Hosts** SSH trusts (from `known_hosts`), marked when they match the keys GitHub and GitLab.com publish, and **Test connections** to your accounts' hosts ("Signed in to github.com as rocky.", or exactly why not).

To add keys to an account, GitHub needs a sign-in that may manage SSH keys: signing in now asks for that, and an older sign-in is offered a fresh one when it's needed.

### Trusting a host

The first time SSH connects to a host, it asks whether to trust its key. Git Raccoon checks it against the keys the host publishes: "This is GitHub's published key", or a red warning when it isn't one (someone may be between you and the host: cancel, and try another network). For hosts that don't publish their keys where the app can check, compare the fingerprint with what whoever runs it says.

When a host's key has **changed** since you trusted it, SSH refuses to connect. *Test connections* says what that can mean, checks the new key, and offers to replace the old one only when the new one is the published one.

### When SSH fails

![A push GitLab refused: the checks, and the fixes.](../site/screenshots/ssh-error.png)

When a fetch, pull or push fails over SSH, Git Raccoon tests the connection and checks your keys, the agent and your account, then says what's wrong, with the checks it made, and offers the fix: *Add the key to GitHub and retry*, *Add it to the agent and retry*, *Check the host's key and retry*, *Use port 443* (GitHub, when a firewall blocks SSH's usual port), *Use HTTPS for origin instead*, or *Set up SSH…*. A background fetch that fails this way only says so in Fetch's tip.

### SSH or HTTPS

- **Cloning** one of your repositories offers *Connect with SSH / HTTPS*, choosing SSH when your key already works with that forge.
- **A remote's menu** (right-click it in the sidebar) has *Use SSH instead* or *Use HTTPS instead*, *Use port 443* for GitHub, and *Test connection*. A changed address shows both first, and **Undo** puts it back.

### On Windows

Windows has two SSH setups: Git for Windows' own `ssh`, and Windows' OpenSSH with its agent service. Git uses its own, which can't see keys loaded in Windows' agent (so it asks for the passphrase every time). When your keys are in Windows' agent, Git Raccoon's own Git uses Windows' `ssh`; Settings › SSH says so, and offers **Use it for Git everywhere too** (which sets `core.sshCommand`). When Windows' agent service is turned off, it shows the PowerShell line that turns it on (as an administrator).

## Profiles

A **profile** is who you commit as (a name and email) and which accounts push, pull and show requests: one for work and one for your own projects, say. One is in use at a time, for the whole app.

- **Switch** from the chip at the top right (the profile's colour and initial), or the command palette (*Switch profile to…*).
- **Commits** made in Git Raccoon use the profile's name and email; your Git config isn't changed. With either left empty, Git's own are used.
- **Accounts:** pushing, pulling, pull/merge requests, issues and cloning use the profile's account for that forge. An account in no profile stays signed in, but isn't used.
- **The commit box** says who you're committing as (click it to switch). When the repository is on the space of one of your accounts that only another profile has (`github.com/rockyraccoon/…` while *Work* is in use), it warns, with *Switch to Personal*.

![Settings › Profiles](../site/screenshots/profiles.png)

**Settings › Profiles** (or *Manage profiles…* in the switcher) lists them; pick one to change its name, colour, name and email, and accounts. A profile has at most one account per forge: ticking another swaps it in. One account can be in several profiles (one GitHub account for both, with a different email each). *Sign in to another account…* signs in and adds it to that profile. Changes are saved as you type; *Duplicate*, *Delete profile…* and *Use this profile* are at the bottom.

The first time you run a version with profiles, a **Default** profile is made from your Git name and email, with every account you're signed in to, so nothing changes until you add a second one.

## Pull requests, merge requests and issues

For a repository on **GitHub**, **GitLab.com** or a **self-managed GitLab**, the sidebar lists its open pull requests (merge requests on GitLab) and issues, newest first. When there are more than 50, **Load more** at the end of the list shows the next ones.

### Signing in

1. Open **Settings › Accounts › Add account…** (or *Sign in* in the sidebar).
2. Pick GitHub, GitLab.com or Self-managed GitLab (with its address).
3. Approve the code in your browser. Or choose **Use a token instead**, and **Make a token…** opens the page to create one.

You can be signed in to several forges at once, and to several accounts on one; the [profile](#profiles) in use says which is used. Settings › Accounts says which profiles use each account, and signing out says which lose it. Tokens are kept in your system's keychain, never in the settings file.

> **Self-managed GitLab with the browser** needs Git Raccoon registered once on the server (GitLab 17.2 or later): choose *Use the browser instead* › **Make an app…**, untick *Confidential*, tick `api`, and paste its **Application ID** back in.

### A request's view

Click a request to open it in place of the graph. **Esc** goes back.

The header shows its state, branches, checks, approvals and unresolved threads. Below it are three tabs:

- **Conversation**: the description and comments (as formatted Markdown, images included), reviews, checks, and threads with the code they're about.
- **Commits**: **Show them in the graph** marks them there (a bar takes you back). Click one to go straight to it.
- **Changes**: each file's diff, with comment threads under their lines. **Reply**, **Resolve** or **Unresolve** them there. The arrows by the file's name (or **Alt+↑** / **Alt+↓**) go to the previous or next thread, across files. Switch to **Split**, **Whole file** or **Blame**, as in any diff (Git Raccoon fetches the request's commits in the background for these, without making a branch).

### Reviewing

Your comments are **drafts** until you finish the review, then they're all sent at once.

- **On a line:** the **+** beside it, or right-click › *Comment on this line*.
- **On several lines:** pick them (click, Shift+click or drag), then right-click › *Comment on selection*.
- **Replies** and **comments on the whole request** are drafts too.

When you're done, press **Finish review**: add a summary if you like, choose **Comment**, **Approve** or **Request changes**, and send. (GitLab can't *request changes* through its API.)

Drafts can be edited or deleted. They're kept on GitHub (in your pending review) or GitLab (as draft notes) as you write them, so they're there on the website or another computer too, and drafts started there show up here. Comments on the whole request stay on your computer until you finish, as GitHub can't hold them in a review.

Your own posted comments have a pencil (edit) and a bin (delete) beside them.

**Reactions**: the emoji people reacted with show under the request's description and under each comment, with how many ("👍 2"; one without an emoji here shows its name, ":party_parrot: 1"). Yours are highlighted. Click one to add yours, or click yours to take it back; the smiley button adds another (👍 👎 😄 🎉 😕 ❤ 🚀 👀, the ones GitHub takes). Reactions are sent straight away, not kept for your review.

### Suggested changes

A suggestion shows the lines it would change and what they'd become.

- **On GitLab:** **Apply** commits it to the request's branch. Tick *Apply with others* to apply several in one commit.
- **On GitHub:** **Apply here** changes the file on the request's branch, once it's checked out. You commit and push it.

To suggest one yourself, pick lines in Changes and right-click › **Suggest a change**.

### Merging

**Merge** offers the methods the repository allows (merge commit, squash, rebase, or fast-forward on GitLab), the commit message, and *Delete the branch after merging*. If it can't be merged yet, it says why. When it's behind its target, **Update branch** (GitHub) or **Rebase onto…** (GitLab) brings it up to date.

### Checking out

**Check out ▾** puts you on the request's branch, or in a **new worktree** beside this folder, which opens in a tab. A request from a fork gets a branch of its own (`pr/12` or `mr/12`), which follows the request, so Pull brings its new commits.

- **Uncommitted changes in the way?** It asks: put them aside and check out, use a worktree instead, or cancel.
- **On its branch,** the header offers **Pull the latest** and **Back to…** the branch you were on. Changes put aside come back with you.

### Opening a new request

Use the **+** next to *Pull requests*, or right-click any local branch › **Open a pull request…**. It opens in place of the graph, like a request, with **Description**, **Commits** and **Changes** tabs.

- Pick the branch it goes into. The window shows its commits and the files it changes (click one for its diff), and warns if it won't merge cleanly.
- The title and description are filled in from its commits, or from the repository's template.
- Pick **reviewers**, **assignees** and **labels** from the project's own.
- Not pushed yet? **Push and open** does both, even for a branch that isn't checked out.

After you push a new branch, a bar offers to open a request for it.

**It's kept until it's opened**, one for each branch, so you can work on several and come back to them, after a restart too:

- **Close**, **×** or Esc closes it and keeps it, as you left it. It's under **Not opened yet**, at the top of the sidebar's requests, and its branch has a ✎. Click it, or right-click the branch › **Continue the pull request…**, to carry on.
- **Discard…** throws it away, after asking; so does *Discard its pull request…* on the branch's menu.
- Opening it removes it. If a request is already open from the branch (opened elsewhere), it says so, with *Show it*.
- If the branch is deleted, it's marked *branch gone*, and can only be thrown away.
- Each tab has its own: switching tabs and back, it's where you left it. A tab's name shows how many are waiting there.
- One an agent prepared is tagged with its name, until you change it.

### Opening pages on the forge

Right-click a commit, branch, remote, tag, request or issue › **Open on GitHub/GitLab**, or copy its link.

**Issues** open in the details pane. The lists reload when you fetch or refresh.

## Merging, rebasing and conflicts

- **Merge:** right-click a branch › *Merge into…*, or **drag** it onto another branch (in the sidebar or on the graph).
- **Rebase:** right-click a branch › *Rebase onto…*. It warns if your commits are already pushed.
- **Before you start**, the question says whether it would conflict, and in which files ("This will conflict in 2 files: …"), or that it goes in cleanly. This is worked out without touching your files. A pull that merges or rebases asks first only when, as of your last fetch, it would conflict.

### Conflicts

If changes conflict, the conflicts take the place of the history:

- **The bar at the top** says what's going on ("Rebasing feature/login onto main · commit 3 of 5: *Remember the last user*"), with **Continue** (once nothing's left), **Abort**, **Skip this commit** (rebases), and **Show history** to look at the graph meanwhile.
- **Every file** is listed with how it conflicts: **Resolve…** opens one (or **Next conflict**); a file deleted on one side and changed on the other is settled with **Keep main's** or **Delete it**.
- **Resolved files** stay in the list: **Review** shows the result, **Undo** brings the conflict back.

Sides are named by their branch (*main*, *feature/login*), not "ours" and "theirs", which swap meaning between a merge and a rebase.

In a file, each conflict shows three versions side by side: **Before** (what both sides started from) and each side's, with the commit that changed it. To resolve it:

- **Take main** or **Take feature/login** for one side, or **Both ▾** in either order;
- or tick the lines you want from any of the three (they go into the result in the order you tick them), and touch up the **Result** below them, then **Use this result**;
- or **Edit** the whole file yourself, or take one side's **Whole file**.

**Ctrl+↑ / Ctrl+↓** move between conflicts. When none are left, **Mark resolved**.

**Panes** (the two-column button in the editor's header; the one beside it goes back to cards) show the file another way, taking the whole window (the side panels come back when you close it): each side's whole file next to each other, with the commit it's from, and below them the **Output**, the file as it will be saved. Tick a conflict with the box on its first line, or click single lines; the box in a side's header takes that side in every conflict. The output's bar says which conflict you're on, with ▲ ▼ to move. **Save** writes every conflict you chose; the ones you didn't stay conflicts. Drag the line above the output to give either part more room. The view you used last is remembered.

**Remember how I resolve conflicts** (*Settings › Git › Conflicts*, off to start with) uses Git's own `rerere` for Git Raccoon's Git, leaving your Git config alone. When a conflict you've resolved comes back (often in a long rebase, or merging main again), it's resolved the same way and listed as **resolved as before**: **Review** it, or **Redo by hand** to bring the conflict back. It still needs **Mark resolved**, so nothing goes through unchecked.

**Ask an agent** (when one is connected in Settings › Agents) gives you a request to paste to it. It reads the conflicts and proposes the whole file, with its reasoning; that shows in place of the conflicts, and nothing is written until you choose **Use this** (undoable), **Edit it** first, or **Discard**.

**Why?** shows, above the conflict in focus, the commits on each side that changed its lines (in a rebase, the commit being applied), with their messages, who made them and when, and the pull/merge request they came in with when the message says so. **Show these commits** marks them in the graph (**Back to** the file from there). When it's clear what happened (a rename on one side, lines only added on the other), a hint says so.

## Merge tools, diff tools and an editor

Other programs can do some of the work: a **merge tool** for conflicts, a **diff tool** for changes, and an **editor** for files. Choose them in **Settings › Tools**:

- **Merge tool:** *Git config default* (your Git's own `merge.tool`, named, as in "Git config default (KDiff3)"), *Built in only*, one of those found on this computer (KDiff3, Meld, Beyond Compare, P4Merge, WinMerge, Visual Studio Code, JetBrains' IDEs such as Rider), or a *Custom command…* with `$BASE`, `$LOCAL` (yours), `$REMOTE` (theirs) and `$MERGED` (the file to save into). These are Git Raccoon's own settings; your Git config is left alone.
- **Diff tool:** *Use the merge tool* (to start with), *Built in only*, one of the list, or a command with `$LOCAL` and `$REMOTE`.
- **Editor:** *None*, one found here (VS Code, Sublime Text, Notepad++, Zed, JetBrains' IDEs), or a command with `$FILE` and `$LINE`.

**Opening a conflict in the merge tool:** **Open in KDiff3** in the conflict editor's header (the ▾ beside it lists the others found here), or on a file's row in the conflicts overview. The three versions are written out beside the file and the tool starts on them; a bar says it's open, with **Bring KDiff3 forward** and **Stop waiting**. When you save and close it there, its result comes back into the conflict editor to check before you **Mark resolved**. A tool that closes without saving changes nothing, and says so.

**Open in the diff tool** and **Open in editor** are in a diff's title bar (a commit's file or your working changes); the editor opens the file at the line you picked, or the first change. A pull/merge request's **Changes** has the diff tool too, and the conflict editor opens the file in the editor at the conflict you're on. **Right-click a file** in a list (your changes, a commit's files, the conflicted files) for **Open in editor**, and **Show in Explorer** (Finder on macOS, the file manager on Linux) to see it on disk, selected; a folder of your changes has *Show in Explorer* too. The command palette has *Open this file in …* for the file whose diff is open.

### A tool for some files

Some files are best merged by a tool made for them: Unity's scenes and prefabs by **UnityYAMLMerge**, say. In **Settings › Tools › For some files** (with the repository open), **Add a rule…**, or **Unity's files…** to fill in Unity's text assets:

- **Files:** names like `*.unity *.prefab *.asset *.meta` (as in `.gitattributes`; `Assets/**/*.prefab` for a folder).
- **Tool**, and **when:** *Automatically while merging* (the tool merges what it can during the merge itself; only what it can't is left as a conflict), or *When I open the file* (*Open in…* in the conflict editor uses it for these files). Automatically is for tools that can merge on their own, like UnityYAMLMerge.
- **For:** *Just me* keeps it on this computer (`.git/info/attributes`); *Everyone on this repository* adds the lines to `.gitattributes`, for you to commit. Either way, the command that runs the tool stays in your own `.git/config`, since its path is this computer's.

What it writes is shown before anything is saved, and **Test on a sample** tries the tool on a file here (merging it with itself). Rules are listed with **Change** and **Remove**; removing one takes out exactly its lines.

The rule runs through Git's own *merge driver*, `git-raccoon merge-driver …`, so merging from a terminal uses it too. **UnityYAMLMerge comes from the project's own Unity**: the version in `ProjectSettings/ProjectVersion.txt`, found among Unity Hub's editors (wherever Hub installs them) each time it runs, so upgrading Unity doesn't break the rule. If that version isn't installed, or the tool can't merge a file, the file is left as Git's usual conflict, never half-merged.

**After a merge,** the conflicts overview says what the tools did: "UnityYAMLMerge merged 3 files on its own" (**Review them** in the working changes before committing), and, for a file a tool left as a conflict, why (such as "the project's Unity, 2022.3.12f1, isn't installed"), with **Open in UnityYAMLMerge** on its row. Agents see the same in `get_conflicts`.

## Rewriting history

Right-click a commit in the graph:

| Action | What it does |
| --- | --- |
| **Cherry-pick onto…** | Copies its changes onto your branch. |
| **Revert this commit** | Adds a commit that undoes it. |
| **Reset… to here** | Moves your branch back: *soft* keeps the changes staged, *mixed* keeps them in your files, *hard* discards them. |
| **Edit message** | Puts the cursor in its message, to edit (below). |
| **Interactive rebase from here** | Opens a planner: drag commits to reorder, and **Pick**, **Reword**, **Squash**, **Fixup** or **Drop** each one. |

### Editing a commit's message

A commit's summary and description, in its details, are where you edit them: click in either and type (or right-click the commit › **Edit message**, or *Edit this commit's message* in the command palette). They look like plain text until you point at them. Nothing changes until you **Apply** (Ctrl+Enter); **Discard** (Esc) puts the message back.

Once it's changed, it says what applying will do: that the commit is already pushed (so pushing afterwards needs a force push, which Push offers, always with lease), that the commits after it get new SHAs too, and which other branches have it. Branches pointing at it or a commit after it can **move along** (on by default; Git 2.38 or later); branches that only share it further back keep the old message.

- **The checked-out commit** is amended, message only: what you've staged stays staged.
- **An older commit** on the checked-out branch is reworded by a rebase from it, your uncommitted changes put aside and back. The repository's first commit works too.
- An edit you haven't applied is kept while you look at other commits (a dot marks it in the graph).
- **Undo** puts the old message back.

Some messages can't be edited here, and hovering one (🔒) says why: a merge comes after it on the branch, it's only on another branch (check that one out), no branch is checked out, or a merge, rebase or search is in progress. Several messages at once: the interactive rebase planner's **Reword**.

## Looking back: file history and blame

In any diff, turn on:

- **History**: every commit that changed the file (following renames), down the side. Click one to see its change. The box at its top (or **Ctrl+F**) searches it: words find commits by message, author, SHA or the files they changed, and the [search filters](#search) work here too, such as `author:ada before:2026-06` or `path:tests`.
- **Blame**: who last changed each line, and when. Click a commit to go to it. It's most useful with **Whole file**.

They can be on together, and are remembered.

## Finding which commit broke something

When something worked before and doesn't now, Git Raccoon can find the commit that broke it (Git's bisect), by checking out commits in between and halving the range each time.

1. **Right-click the commit where it's broken** (usually the newest; a branch's or tag's label too) › **Find which commit broke something…**, or use the command palette.
2. **Say where it last worked:** the latest tag below it is suggested; type any tag, branch or commit instead. The window says how many commits are in between, and about how many steps it'll take, or why the commit chosen won't do (it has to be older, in the broken one's history).
3. **Start, I'll test each one.** Uncommitted changes are put aside first, and brought back at the end.

![Finding the commit that broke it](../site/screenshots/bisect.png)

**Testing by hand:** a bar above the graph says which commit is checked out and what's left. Build and try it (*Open a terminal here* helps), then answer **It works** or **It's broken**, or **Skip this one** when it can't be tested (it doesn't build, say). The graph marks the commits still in question, each answer (✓ works, ✗ broken, – skipped) and the one being tested; *So far* lists the answers, and *Undo last answer* takes the last one back. While a search goes on, checking out, committing, merging or rebasing first offer to stop it.

**Testing with a command:** give one in the start window (or *Test with a command…* in the bar), like `cargo test session::` or `npm test`. It runs in the repository's folder on each commit: exit 0 means it works, 125 that it can't be tested, anything else that it's broken (as `git bisect run` reads it). Each step shows its result, time and output, and *Stop* keeps the answers so far, to go on by hand. A step can be given a time limit; one that runs over is skipped. The command is remembered for the repository.

**The answer:** "Found it in 4 steps", with the first broken commit (its message, author, files and the request it came with), how it was found, and *Show it in the history*, *Revert it…*, *Create a branch here…*, *Copy a summary* (for an issue) and, with an agent connected, *Ask an agent why*. You're back where you started, with your changes. When skipped commits leave it uncertain, the commits it could be are listed.

**Other questions:** it's not only for breakages. Under *Looking for*, choose *When something changed* (old and new behaviour), or your own words ("fast" and "slow"): the buttons and answers use them.

**Picking up:** a search started in a terminal (`git bisect start`, even with `--term-new`/`--term-old`), or before Git Raccoon was closed, shows in the same bar; answers given in the terminal show up too. **Stop** always goes back to where the search started.

**Agents** (Settings › Agents) can start a search (asking you first), answer for the commit being tested, run a test command on each commit, and read where it stands; the bar says when an agent is answering.

## Undo

After most actions, the toolbar shows exactly what **Undo** would do ("Undo commit 'Fix the thing'"). Press it, or **Ctrl+Z**.

It covers commits, amends, checkouts, merges, rebases, cherry-picks, reverts, resets, branch and tag changes, and stashes. It checks nothing has changed since, so it never throws away newer work.

## Tabs, submodules and worktrees

- **Tabs:** each repository opens in its own tab. Ctrl+T opens one, Ctrl+W closes it, Ctrl+Tab switches. Drag tabs to reorder them.
- **Submodules:** listed in the sidebar. Right-click to open one in a tab, or update it. **+** adds one: give its URL, and the folder to put it in. It's cloned there and staged with `.gitmodules`, ready to commit.
- **Worktrees** (extra working folders of the same repository): **+** adds one; right-click to open or remove it.
  - **A branch checked out in another worktree** is marked in the sidebar (point at it for where). Git keeps a branch in one worktree at a time, so checking it out here offers **Open that worktree**, or **Check out its commit here** (without the branch).
  - **Removing a worktree is safe**: first it says what would go (changes not committed, links inside it, other repositories inside it), then its folder goes to the Recycle Bin (the Trash on macOS and Linux), so it can be put back. Its branch and commits stay.
  - **Links inside it are never followed**: `npm link`, workspaces, pnpm and `file:` dependencies put links (junctions, on Windows) in `node_modules`, often to the main repository. They're removed as links; what they point to is never touched.
  - **What must stay is never removed with it**: a worktree whose folder holds the main repository, another worktree, or a repository open in a tab can't be removed, and a new worktree can't be made in a folder that holds the repository or another worktree.
- **Git LFS:** repositories using it show an *LFS* badge (amber if git-lfs isn't installed).

## AI agents

Agents such as Claude Code, Claude Desktop or Cursor can work with Git Raccoon through MCP (the Model Context Protocol). It's off unless you turn it on.

1. **Turn it on:** *Settings › Agents › Let AI agents connect.*
2. **Add Git Raccoon to the agent:** the same page has the command (for Claude Code) and the config (for the others), with copy buttons. The agent runs `git-raccoon mcp`, which reaches the app while it's open.

What an agent can do:

- **Read, freely:** the repositories open here, what you're looking at, status, history and search, commits and diffs, branches, tags and stashes, and pull/merge requests with their threads.
- **Show you things:** select a commit, open a request or a repository, or prepare new requests for you to check and open (title, description, labels, reviewers and assignees, whether it's a draft, and on GitLab whether its branch is deleted and its commits squashed when it's merged). They can prepare several side by side, for any branch, without bringing them to the front: they wait under *Not opened yet*. Opening one is always your step.
- **Change things, once you allow it:** stage, commit, branches, checkout, stash, tags, merge, fetch, pull and push, and [finding which commit broke something](#finding-which-commit-broke-something). Each change asks you: *Allow*, *Allow for this session*, or *Deny*. Discarding changes asks every time. Pushes never force, and pulls never throw changes away.
- **Propose conflict resolutions:** they read the conflicts in progress and propose a file's resolution with their reasoning; you choose whether to use it (see *Conflicts*).
- **Comment on requests, as drafts:** comments and replies go into your drafts; you send them when you finish your review. Resolving a thread, and setting the open request's labels, ask you first.

A robot in the toolbar shows while an agent is connected. Agents can only connect from this computer, with a key the app keeps beside its settings.

## Keyboard and the command palette

**Ctrl+K** opens the command palette: type a few letters to find any action, or a branch to check out, merge or go to. On macOS, use Cmd for Ctrl.

| Action | Shortcut |
| --- | --- |
| Command palette | Ctrl+K |
| Settings | Ctrl+, |
| Open repository | Ctrl+O |
| New tab / Close tab | Ctrl+T / Ctrl+W |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Search commits | Ctrl+F |
| Undo | Ctrl+Z |
| Fetch / Pull / Push | Ctrl+Shift+F / D / U |
| Show working changes | Ctrl+Shift+W |
| Write a commit message | Ctrl+Shift+M |
| Stage all / Unstage all | Ctrl+Shift+S / A |
| Stash | Ctrl+Shift+H |
| New branch / New tag | Ctrl+Shift+B / T |
| Zoom in / out / reset | Ctrl++ / Ctrl+- / Ctrl+0 (or Ctrl+scroll) |
| Refresh | F5 |
| Open a terminal here | Ctrl+` |

Moving around the graph has [keys of its own](#the-graph).

**A terminal** (the toolbar button, or Ctrl+`) opens in the repository's folder, for anything Git Raccoon doesn't do; see [The terminal](#the-terminal).

### The terminal

Git Raccoon has a terminal of its own, along the bottom under the graph. **Ctrl+`** (or the toolbar's terminal button, or *Open a terminal here*) shows it, and gives it the keyboard; Ctrl+` again, while you're typing in it, hides it (it keeps running).

- **One for each repository tab**, started in its folder; it keeps running while another tab is in front. **+** opens another in the same tab (tests in one, Git in the other); right-click one's tab to close it. ⤢ gives it the whole window; drag its top edge to make it taller or shorter.
- **It's a real terminal:** colours, full-screen programs (vim, less, htop), scrollback (the mouse wheel), selecting with the mouse (double-click a word, triple-click a line), copying and pasting. **Ctrl+C** copies what's selected, and with nothing selected interrupts the program, as terminals do. While it has the keyboard, keys are the program's: Ctrl+K and Ctrl+F too.
- **It's like Git Raccoon's own Git:** commits made in it are by your profile (the header says which: "committing as Work"), and Git's sign-in questions are answered with your signed-in accounts. What you do there shows in the graph at once.
- **Ctrl+click** (⌘+click on a Mac) a commit's SHA to show it in the graph, a `file:line` to open it in your editor at the line ([Settings › Tools › Editor](#merge-tools-diff-tools-and-an-editor)), or a link to open it in your browser. They're underlined when the pointer is over them.
- **When an operation fails**, the error offers **Run it in the terminal**: the Git command it stands for, at the prompt, to run yourself and see all Git says (**Show the command** says what it is).
- **While finding which commit broke something**, *Test with a command…* › **Run it in the terminal** runs Git's own `git bisect run` there, its output as it goes.

**Settings › Tools › Terminal** chooses which terminal Ctrl+` opens: **Built in** (this one), **The system's own** (a window of its own), or **Custom command…** (`{path}` stands for the folder). For the built-in one, **Shell** says which to run: your usual one (`$SHELL`, or PowerShell on Windows), or another with its arguments (`bash -l`, `pwsh`, Git Bash).

## Themes and settings

**Settings** (the gear, or Ctrl+,) applies changes as you make them. **Search settings** (Ctrl+F) finds any setting, and **Reset to defaults** puts a section back.

| Section | What's there |
| --- | --- |
| **Appearance** | Light, dark or match system; the look; interface size (90–150% here, 50–200% with Ctrl+plus and Ctrl+minus); how the graph's lines bend; the sidebar's sections. |
| **Git** | How Pull and Fetch behave; how often to fetch in the background; whether pushing sends your tags too; diff and file list defaults. |
| **Profiles** | Who you commit as, and which accounts push, pull and show requests, for each profile ([Profiles](#profiles)). |
| **Accounts** | Your GitHub and GitLab accounts. |
| **SSH** | Your SSH keys, the agent, trusted hosts, and setting it all up ([SSH](#ssh)). |
| **Agents** | Letting AI agents connect over MCP, and setting them up ([AI agents](#ai-agents)). |
| **Tools** | The merge tool, diff tool and editor; tools for some files; the terminal (built in, the system's, or your own) and its shell; and where new clones go. |
| **Updates and privacy** | Automatic updates, **Check for updates now**, and clearing recent repositories. |
| **About** | The version, what's new, feedback, and licenses. |

### Your own themes

Under the looks, **New theme** opens the editor:

- Pick a colour for each part (surfaces, text, accent, changes, graph lines), for the dark and the light version.
- The app changes as you edit.
- If text would be hard to read, it says so; **Make it readable** fixes it.

**Export…** saves a theme as a small `.json` file to share; **Import…** adds one.

## Updates, feedback and crash reports

- **Updates:** Git Raccoon checks for a new version at start and every half hour, and downloads it in the background. When it's ready, press **Restart to update**; your tabs and settings are kept. To check now: Settings › Updates and privacy › **Check for updates now**.
- **What's new:** shown after each update (and again from the command palette).
- **Feedback:** the speech-bubble button sends a bug report, feedback or an idea, as a public issue on GitHub. Signed in to GitHub, it's posted as you; otherwise it's posted anonymously, and you can add how to reach you. You can include a screenshot (shown to you first).
- **Crash reports:** if Git Raccoon hits a bug, it writes a report on your computer. Nothing is sent: next time, it shows you the report and lets you choose whether to post it.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| "Git isn't installed, or isn't on PATH." | Install [Git](https://git-scm.com), then restart Git Raccoon. |
| Fetching or pushing asks for a password every time. | Set up a credential helper (Git Credential Manager comes with Git for Windows), or use SSH: *Set up SSH for GitHub/GitLab* in Settings › SSH. |
| SSH asks for the passphrase every time. | Add the key to the agent (Settings › SSH), and turn on *Add keys to the agent when they're first used*. On Windows, see [On Windows](#on-windows). |
| "Permission denied (publickey)" | The SSH error says which part is missing (a key, the agent, your account) and offers the fix. Or test it in Settings › SSH. |
| Port 22 is blocked (at work, say). | For GitHub, *Use port 443* in the SSH error or the remote's menu; otherwise *Use HTTPS instead*. |
| The window flickers, shows old or black patches, or stays blank. | Usually the graphics driver. Git Raccoon draws with the integrated graphics card when there's a choice, and on Windows through DirectX 12. To try another way, start it with `WGPU_POWER_PREF=high` (the other graphics card) or `WGPU_BACKEND=vulkan`, `dx12` or `gl` set; in PowerShell: `$env:WGPU_BACKEND="vulkan"; & "path\to\git-raccoon.exe"`. If one fixes it, please say so with the feedback button. |
| The window closed and Git Raccoon started again, saying the graphics card went away. | Windows reset the graphics driver, or the computer woke from sleep or switched graphics cards. It saves and starts again, with your tabs as they were. If it keeps happening (3 times in 10 minutes), it reports a crash instead. |
| "Password authentication is not supported" (GitHub) | Sign in to GitHub in Settings › Accounts, or use a personal access token as the password. Remove an old saved password from your credential helper. |
| "Not owned by current user" / "dubious ownership" | Git doesn't trust the folder. Its message shows the `git config --global --add safe.directory …` command that fixes it. |
| SSH asks whether to trust a host. | The question checks its key against the one GitHub or GitLab.com publishes; for other hosts, compare the fingerprint with what whoever runs it says. |
| "Remote host identification has changed" | Don't connect until it's checked: *Test connections* in Settings › SSH checks the new key and replaces the old one only when it's the published one. |
| Large files show as small text files. | The repository uses Git LFS: install [git-lfs](https://git-lfs.com) and run `git lfs pull`. |
| Something else went wrong. | The error banner shows Git's own message. If it looks like a bug, please [report it](https://github.com/Trashpanda-GameDev/Git-Raccoon/issues). |
