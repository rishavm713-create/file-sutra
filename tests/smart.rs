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
    let scan = scan(None, false).unwrap();
    apply(&scan.items, &[], None, &[]).unwrap();
    for wanted in [
        "Movies/Series/Dark/Dark.S01E02.1080p.mkv",
        "Documents/Resumes/Rishav CV.pdf",
        "Documents/Books/Clean Code 2nd Edition.pdf",
        "Movies/Films/Inception.2010.1080p.mp4",
        "Movies/clip.mp4",
        "Pictures/beach.jpg",
        "Documents/My Trip/passport.pdf",
    ] {
        assert!(home.join(wanted).is_file(), "{wanted}");
    }
    assert!(refresh_index() > 0);
    let hits = search("rishav cv", "Documents", false);
    assert!(hits.len() == 1 && hits[0].name == "Rishav CV.pdf");
    assert!(search("series dark", "", false).len() == 1, "folder words count too");
    assert!(search("rishav cv", "Videos", false).is_empty());
    let id = history().unwrap()[0].id.clone();
    undo(&id).unwrap();
    assert!(home.join("Downloads/PDFs/Rishav CV.pdf").is_file() && home.join("Desktop/beach.jpg").is_file());
    fs::remove_dir_all(base).unwrap();
}
