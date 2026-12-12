//! One test on purpose: it changes HOME, so nothing may run beside it.
//! Everything happens in temp folders with a pretend home; real drives are never looked at.
use filesutra::*;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

fn set_home(home: &Path) {
    for (var, sub) in [("HOME", ""), ("USERPROFILE", ""), ("APPDATA", "AppData"), ("LOCALAPPDATA", "Local")] {
        env::set_var(var, home.join(sub));
    }
}

fn set_temp(dir: &Path) {
    for var in ["TMPDIR", "TMP", "TEMP"] {
        env::set_var(var, dir);
    }
}

fn temp() -> PathBuf {
    resolve(&temp_folder("sutra-test-").unwrap())
}

fn put(path: PathBuf, body: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(snapshot(&p));
        } else {
            out.insert(p.clone(), fs::read(&p).unwrap());
        }
    }
    out
}

fn by(items: &[Item]) -> BTreeMap<String, Item> {
    items.iter().map(|i| (i.name.clone(), i.clone())).collect()
}

fn paths(items: &[Item]) -> Vec<String> {
    items.iter().map(|i| i.path.clone()).collect()
}

fn s(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

fn age(path: &Path, days: u64) {
    let mut open = fs::OpenOptions::new();
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(open.write(true), 0x0200_0000);
    #[cfg(not(windows))]
    open.read(true);
    let when = SystemTime::now() - Duration::from_secs(days * 86400);
    open.open(path).unwrap().set_times(fs::FileTimes::new().set_modified(when)).unwrap();
}

#[test]
fn parity_with_python() {
    let base = temp();
    let pretend_home = base.join("home");
    for d in ["Library", "AppData"] {
        fs::create_dir_all(pretend_home.join(d)).unwrap();
    }
    CONFIG.write().unwrap().no_drives = true;
    set_home(&pretend_home);
    let real_temp = env::temp_dir();

    let folder = resolve(&demo_folder().unwrap());
    let trash = temp();
    {
        let mut c = CONFIG.write().unwrap();
        c.history = Some(trash.join("history"));
        c.protected = Some(trash.join("protected.json"));
        c.log_dir = Some(trash.clone());
    }
    put(folder.join("filed/keep.pdf"), fs::read(folder.join("sample-14.pdf")).unwrap());
    put(folder.join("project/package.json"), "{}");
    put(folder.join("project/copy.pdf"), fs::read(folder.join("sample-26.pdf")).unwrap());
    put(folder.join("game.lnk"), "shortcut");
    put(folder.join("big-a.bin"), ["a".repeat(100000).as_str(), "1"].concat());
    put(folder.join("big-b.bin"), ["a".repeat(100000).as_str(), "2"].concat());
    let before = snapshot(&folder);

    let items = plan(&[check_folder(&folder).unwrap()], true).unwrap();
    let b = by(&items);
    assert_eq!(snapshot(&folder), before, "planning must not change anything");
    assert_eq!(b["sample-02 (copy).pdf"].action, "trash");
    assert_eq!(b["sample-14.pdf"].action, "trash", "the filed copy stays");
    assert!(b["keep.pdf"].action == "stay" && b["sample-26.pdf"].action == "move");
    assert!(!b.contains_key("copy.pdf") && !b.contains_key("game.lnk"), "projects and shortcuts are left alone");
    assert!(b["big-a.bin"].action == "move" && b["big-b.bin"].action == "move", "differ only at the end");
    assert!(b["setup.crdownload"].action == "stay" && b["Screenshot-001.png"].cat == "Screenshots");

    let result = apply(&items, &[], Some(&trash), &paths(&items)).unwrap();
    assert!(result.moved == 0 && snapshot(&folder) == before, "nothing happens without a tick");
    let result = apply(&items, &[s(folder.join("sample-07.dmg"))], Some(&trash), &[s(folder.join("sample-01.mp3"))]).unwrap();
    assert!(folder.join("sample-01.mp3").exists() && folder.join("sample-02 (copy).pdf").exists(), "unticked stays");
    assert!(result.failed.is_empty() && result.freed > 0);
    assert_eq!(fs::read_to_string(&result.log).unwrap().matches('\n').count(), result.moved);
    assert!(folder.join("PDFs/sample-02.pdf").exists() && trash.join("sample-07.dmg").exists());
    assert!(undo("").unwrap().left == 0 && snapshot(&folder) == before && trash.exists());
    let bin = trash_for(&folder.join("x"));
    assert!([".Trash", TRASH_NAME].contains(&bin.file_name().unwrap().to_str().unwrap()));
    set_temp(&base.join("no-temp")); // the pretend home sits in the temp folder
    for bad in [pretend_home.clone(), pretend_home.join("Library"), pretend_home.join("AppData"), folder.join("project/nope")] {
        assert!(check_folder(&bad).is_err(), "accepted {}", bad.display());
    }
    set_temp(&real_temp);

    // empty folders: offered, removed only when ticked, and only while still empty
    fs::create_dir(folder.join("hollow")).unwrap();
    fs::create_dir(folder.join("filled-later")).unwrap();
    let items = plan(std::slice::from_ref(&folder), false).unwrap();
    let empty: BTreeMap<_, _> = items.iter().filter(|i| i.action == "empty").map(|i| (i.name.as_str(), i.path.clone())).collect();
    assert_eq!(empty.keys().copied().collect::<Vec<_>>(), ["filled-later", "hollow"]);
    let stay = paths(&items);
    put(folder.join("filled-later/new.txt"), "x");
    let done = apply(&items, &empty.values().cloned().collect::<Vec<_>>(), Some(&trash), &stay).unwrap();
    assert!(done.moved == 1 && done.failed.len() == 1 && !folder.join("hollow").exists());
    assert!(undo("").unwrap().restored == 1 && folder.join("hollow").is_dir());

    // protected folders and files are never listed, and cannot be scanned
    set_protected(&[s(folder.join("filed")), s(folder.join("sample-01.mp3"))]).unwrap();
    let b = by(&plan(std::slice::from_ref(&folder), true).unwrap());
    assert!(!b.contains_key("keep.pdf") && !b.contains_key("sample-01.mp3") && b.contains_key("sample-13.mp3"));
    assert!(plan(&[folder.join("filed")], false).is_err(), "scanned a protected folder");
    set_protected(&[]).unwrap();

    // history: an older sort can be undone on its own
    let before = snapshot(&folder);
    let items = plan(std::slice::from_ref(&folder), false).unwrap();
    let moves: Vec<Item> = items.into_iter().filter(|i| i.action == "move").collect();
    for one in &moves[..2] {
        apply(std::slice::from_ref(one), &[], Some(&trash), &[]).unwrap();
    }
    let past = history().unwrap();
    assert_eq!(past.iter().map(|h| h.count).collect::<Vec<_>>(), [1, 1]);
    assert_eq!(undo(&past[1].id).unwrap().restored, 1);
    assert!(Path::new(&moves[0].path).exists() && !Path::new(&moves[1].path).exists());
    assert_eq!(undo("").unwrap().restored, 1);
    assert!(snapshot(&folder) == before && history().unwrap().is_empty());

    // whole storage: home files are listed, system Library is not, and nothing can be moved without a tick
    let pretend = temp();
    set_home(&pretend);
    for rel in ["Movies/a.mp4", "Desktop/a copy.mp4", "Library/secret.mp4"] {
        put(pretend.join(rel), "v".repeat(2000));
    }
    let r = whole_storage(1, 150);
    assert!(r.scanned == 2 && r.items.iter().filter(|i| i.action == "trash").count() == 1);
    assert!(!r.items.iter().any(|i| i.path.contains("secret")) && !r.items.iter().any(|i| i.action == "move"));
    assert_eq!(apply(&r.items, &[], Some(&trash), &[]).unwrap().moved, 0);

    // the one-button scan ticks only safe things, and never moves files that sit beside a project
    let boxed = temp();
    put(boxed.join("vault.kdbx"), "secret");
    for name in ["a.pdf", "a copy.pdf", "x.crdownload", "photo.jpg"] {
        put(boxed.join(name), if name.ends_with("pdf") { "same" } else { name });
    }
    let got = by(&auto(Some(&boxed)).unwrap().items);
    assert!(!got.contains_key("vault.kdbx"), "password files are never touched");
    let tick = |n: &str| got[n].tick == Some(true);
    assert!(tick("a copy.pdf") && tick("x.crdownload") && !tick("photo.jpg"));
    assert_eq!(got["photo.jpg"].action, "move");
    put(boxed.join("edit.prproj"), "p");
    // what the project links to stays put, papers are still sorted
    let beside = by(&auto(Some(&boxed)).unwrap().items);
    assert!(beside["photo.jpg"].action == "stay" && beside["edit.prproj"].action == "stay");
    assert!(beside.values().filter(|i| i.action == "move").all(|i| matches!(i.cat.as_str(), "PDFs" | "Documents" | "Sheets" | "Slides" | "Invoices" | "Archives" | "Installers")));

    fs::remove_file(boxed.join("edit.prproj")).unwrap();
    let names_in = |d: &Path| snapshot(d).into_keys().collect::<Vec<_>>();
    let before_report = names_in(&boxed);
    let told = report(boxed.to_str().unwrap()).unwrap();
    assert!(told["would_organise"].as_u64() > Some(0) && !told["safe_to_delete"].as_array().unwrap().is_empty());
    assert_eq!(names_in(&boxed), before_report);

    // better names: suggested only where it helps, renamed only when ticked, and undoable
    let tidy = temp();
    for n in ["IMG_20240101_1234.JPG", "my_report (1).pdf", "fine name.pdf", "snake_case.py"] {
        put(tidy.join(n), n);
    }
    let found = names(Some(&tidy)).unwrap();
    let hints: BTreeMap<_, _> = found.iter().map(|h| (h.name.as_str(), h)).collect();
    assert_eq!(hints["my_report (1).pdf"].new, "my report.pdf");
    assert!(hints["IMG_20240101_1234.JPG"].new.ends_with("Photo 1234.jpg"));
    assert_eq!(hints.keys().copied().collect::<Vec<_>>(), ["IMG_20240101_1234.JPG", "my_report (1).pdf"]);
    assert_eq!(rename(&found, &[hints["my_report (1).pdf"].path.clone()]).unwrap().renamed, 1);
    assert!(tidy.join("my report.pdf").exists() && tidy.join("IMG_20240101_1234.JPG").exists());
    assert!(undo("").unwrap().restored == 1 && tidy.join("my_report (1).pdf").exists());

    // audit fixes: a kept copy is never ticked, secrets are never listed, model caches stay unticked
    let box2 = temp();
    for n in ["app.dmg", "app copy.dmg", "passwords.txt", "Holiday.JPG"] {
        put(box2.join(n), if n.ends_with("dmg") { "same" } else { n });
    }
    let got = by(&auto(Some(&box2)).unwrap().items);
    assert!(got["app.dmg"].tick == Some(false) && got["app copy.dmg"].tick == Some(true) && !got.contains_key("passwords.txt"));
    put(box2.join("c/w.gguf"), "m");
    assert!(holds_keepsakes(&box2.join("c")));
    let listed = |d: &Path| fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>();
    assert_eq!(rename(&names(Some(&box2)).unwrap(), &[s(box2.join("Holiday.JPG"))]).unwrap().renamed, 1);
    assert!(listed(&box2).contains(&"Holiday.jpg".to_string()));
    assert!(undo("").unwrap().restored == 1 && listed(&box2).contains(&"Holiday.JPG".to_string()));

    // a journal left by the Python version, with a half-written line and a file already emptied from the Trash
    let old = temp();
    let line = |a: &str, b: &str| serde_json::to_string(&[s(old.join(a)), s(old.join(b))]).unwrap() + "\n";
    put(old.join("moved.txt"), "x");
    put(old.join("history/20250101-000000-1.jsonl"), line("back.txt", "moved.txt") + &line("lost.txt", "emptied.txt") + "[\"half");
    CONFIG.write().unwrap().old_history = Some(old.join("history"));
    assert_eq!(history().unwrap()[0].count, 2);
    let undone = undo("").unwrap();
    assert!(undone.restored == 1 && undone.left == 1 && old.join("back.txt").exists());
    assert!(history().unwrap().is_empty());
    CONFIG.write().unwrap().old_history = None;

    // Claude storage: only old chats and caches are offered, and removal can be undone
    let fake = temp();
    set_home(&fake);
    let cache = fake.join(if cfg!(windows) { "Local/Temp" } else { "Library/Caches" });
    for name in ["some.app", "com.apple.thing"] {
        put(cache.join(name).join("blob"), "x".repeat(100));
        age(&cache.join(name), 90);
    }
    let chats = fake.join(".claude/projects/p");
    for f in ["old.jsonl", "old/tool/out.txt", "new.jsonl", "memory/MEMORY.md"] {
        put(chats.join(f), "data");
    }
    age(&chats.join("old.jsonl"), 90);
    let found = claude_storage(30, 1);
    let mut listed: Vec<&str> = found.iter().map(|i| i.name.as_str()).collect();
    listed.sort();
    assert_eq!(listed, ["old", "old.jsonl", "some.app"]);
    let done = apply(&found, &paths(&found), Some(&trash), &[]).unwrap();
    assert!(done.moved == 3 && done.failed.is_empty() && chats.join("new.jsonl").exists());
    assert!(undo("").unwrap().left == 0 && chats.join("old/tool/out.txt").exists());

    // Google Drive on a Mac, in a pretend home folder
    let home = temp();
    set_home(&home);
    let mine = home.join("Library/CloudStorage/GoogleDrive-a@example.com/My Drive");
    fs::create_dir_all(mine.join("Trip")).unwrap();
    set_temp(&home.join("no-temp"));
    assert_eq!(check_folder(&mine).unwrap(), mine);
    assert!(check_folder(mine.join("Trip")).is_ok());
    let expect = if cfg!(windows) { home.join(TRASH_NAME) } else { mine.join(TRASH_NAME) };
    assert_eq!(trash_for(&mine.join("Trip/a.jpg")), expect);
    assert!(places()["places"].as_array().unwrap().iter().any(|p| p.as_str().is_some_and(|s| std::path::Path::new(s) == mine)));
    for bad in [home.join("Library"), mine.parent().unwrap().to_path_buf()] {
        assert!(check_folder(&bad).is_err(), "accepted {}", bad.display());
    }
    set_temp(&real_temp);
}
