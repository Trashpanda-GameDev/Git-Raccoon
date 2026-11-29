//! With real merge tools installed: CI installs some on Windows, macOS and
//! Linux and names them in `GIT_RACCOON_REAL_TOOLS` ("kdiff3,meld"). Each
//! is found where that system installs it, and KDiff3 merges for real
//! through its preset. Without the variable these do nothing.

use std::time::{Duration, Instant};

use git_raccoon_core::tools::{Places, Role, Vars, find, preset_by_id};

/// The tools this machine has installed, by preset id.
fn installed() -> Vec<String> {
    std::env::var("GIT_RACCOON_REAL_TOOLS")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[test]
fn finds_the_installed_tools() {
    let places = Places::here();
    for id in installed() {
        let preset = preset_by_id(&id).unwrap_or_else(|| panic!("no preset {id}"));
        let found = find(preset, &places)
            .unwrap_or_else(|| panic!("{} is installed but wasn't found", preset.name));
        assert!(found.program.exists(), "{}", found.program.display());
        println!("{}: {}", preset.name, found.program.display());
    }
}

#[test]
fn kdiff3_merges_through_its_preset() {
    if !installed().iter().any(|t| t == "kdiff3") {
        return;
    }
    let found = find(preset_by_id("kdiff3").unwrap(), &Places::here()).unwrap();
    let dir = std::env::temp_dir().join(format!("git-raccoon-real-kdiff3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_string_lossy().to_string()
    };
    // Each side changed a different line: it merges without asking.
    let vars = Vars {
        base: file("notes.BASE.txt", "one\ntwo\nthree\nfour\nfive\n"),
        local: file("notes.LOCAL.txt", "ONE\ntwo\nthree\nfour\nfive\n"),
        remote: file("notes.REMOTE.txt", "one\ntwo\nthree\nfour\nFIVE\n"),
        merged: dir.join("notes.txt").to_string_lossy().to_string(),
        file: "notes.txt".into(),
        line: 1,
    };
    let run = found.run(Role::Merge, &vars).unwrap();
    // As Git Raccoon starts it, plus --auto: with nothing left to decide,
    // it saves and quits without showing its window.
    let mut child = std::process::Command::new(&run.program)
        .args(&run.args)
        .arg("--auto")
        .env("QT_QPA_PLATFORM", "offscreen")
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            panic!("KDiff3 didn't finish");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(status.success(), "KDiff3: {status}");
    let merged = std::fs::read_to_string(&vars.merged)
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(merged, "ONE\ntwo\nthree\nfour\nFIVE\n");
    let _ = std::fs::remove_dir_all(&dir);
}
