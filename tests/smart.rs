//! A pretend home only: real drives are never looked at.
use filesutra::*;
use std::{env, fs};

#[test]
fn files_go_to_their_right_home() {
    let base = resolve(&temp_folder("sutra-smart-").unwrap());
    let home = base.join("home");
    let put = |p: &str, body: &str| {
        let p = home.join(p);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    };
    put("Downloads/Dark.S01E02.1080p.mkv", "a");
    put("Downloads/PDFs/Rishav CV.pdf", "bb");
    put("Downloads/PDFs/Clean Code 2nd Edition.pdf", "ccc");
    put("Movies/Inception.2010.1080p.mp4", "dddd");
    put("Movies/clip.mp4", "eeeee");
    put("Desktop/beach.jpg", "ffffff");
    put("Documents/My Trip/passport.pdf", "ggggggg");
    let film = fs::OpenOptions::new().write(true).open(home.join("Movies/Inception.2010.1080p.mp4")).unwrap();
    film.set_len(400_000_000).unwrap();
    fs::create_dir_all(home.join("Pictures")).unwrap();
    env::set_var("HOME", &home);
    env::set_var("USERPROFILE", &home);
    {
        let mut c = CONFIG.write().unwrap();
        c.no_drives = true;
        c.history = Some(base.join("history"));
        c.log_dir = Some(base.join("logs"));
        c.protected = Some(base.join("protected.json"));
    }
    let today = chrono::Local::now();
    let goa = home.join("Pictures").join(today.format("%Y").to_string()).join(today.format("%Y-%m-%d Goa").to_string());
    fs::create_dir_all(&goa).unwrap();
    put("Desktop/sea.jpg", "g");
    let scan = scan(None, false).unwrap();
    apply(&scan.items, &[], None, &[]).unwrap();
    for wanted in [
        "Movies/Series/Dark/Season 1/Dark.S01E02.1080p.mkv",
        "Documents/Resumes/Rishav CV.pdf",
        "Documents/Books/Clean Code 2nd Edition.pdf",
        "Movies/Films/Inception.2010.1080p.mp4",
        "Documents/My Trip/passport.pdf",
    ] {
        assert!(home.join(wanted).is_file(), "{wanted}");
    }
    assert!(refresh_index() > 0);
    let hits = search("rishav cv", "Documents", false);
    assert!(hits.len() == 1 && hits[0].name == "Rishav CV.pdf");
    assert!(search("series dark", "", false).len() == 1, "folder words count too");
    assert!(search("rishav cv", "Videos", false).is_empty());
    // photos and own clips are filed by year and month
    let month = chrono::Local::now().format("%Y/%m %B").to_string();
    assert!(goa.join("clip.mp4").is_file() && !home.join("Pictures").join(&month).exists());
    assert!(goa.join("beach.jpg").is_file() && goa.join("sea.jpg").is_file(), "joins the event you already have");
    let id = history().unwrap()[0].id.clone();
    undo(&id).unwrap();
    assert!(home.join("Downloads/PDFs/Rishav CV.pdf").is_file() && home.join("Desktop/beach.jpg").is_file());
    // what the breaker found
    put("Documents/Budget (2023).xlsx", "x1");
    put("Downloads/Show.S01E02.mkv", "x2");
    put("Downloads/Show.S01E02.en.srt", "x3");
    put("Desktop/package.json", "{}");
    put("Desktop/hero_image.png", "x4");
    let again = filesutra::scan(None, false).unwrap();
    apply(&again.items, &[], None, &[]).unwrap();
    assert!(home.join("Movies/Series/Show/Season 1/Show.S01E02.en.srt").is_file(), "subtitle follows");
    assert!(home.join("Desktop/hero_image.png").is_file(), "a project stays whole");
    let new = names(None).unwrap();
    assert!(!new.iter().any(|n| n.name.contains("2023") || n.name.contains("Show") || n.name.contains("hero")), "{new:?}");
    fs::rename(home.join("Movies/Series"), home.join("Movies/Elsewhere")).unwrap();
    undo("").unwrap();
    fs::rename(home.join("Movies/Elsewhere"), home.join("Movies/Series")).unwrap();
    undo("").unwrap();
    assert!(home.join("Downloads/Show.S01E02.mkv").is_file(), "undo remembered it");
    // a linked folder must never be followed, in or out
    #[cfg(unix)]
    {
        put("Private/CV resume.pdf", "p");
        std::os::unix::fs::symlink(home.join("Private"), home.join("Downloads/Code")).unwrap();
        let linked = filesutra::scan(None, false).unwrap();
        apply(&linked.items, &[], None, &[]).unwrap();
        assert!(home.join("Private/CV resume.pdf").is_file());
    }
    fs::write(base.join("protected.json"), "{broken").unwrap();
    assert!(filesutra::scan(None, false).unwrap().items.iter().all(|i| i.action != "move"), "a damaged list protects all");
    fs::remove_dir_all(base).unwrap();
}
