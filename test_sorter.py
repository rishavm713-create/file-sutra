import os
import tempfile
from pathlib import Path
import sorter

folder, trash = sorter.demo_folder().resolve(), Path(tempfile.mkdtemp()).resolve()
sorter.HISTORY, sorter.LOG_DIR, sorter.PROTECTED = trash / "history", trash, trash / "protected.json"
(folder / "filed").mkdir()
(folder / "filed" / "keep.pdf").write_bytes((folder / "sample-14.pdf").read_bytes())
(folder / "project").mkdir()
(folder / "project" / "package.json").write_text("{}")
(folder / "project" / "copy.pdf").write_bytes((folder / "sample-26.pdf").read_bytes())
(folder / "game.lnk").write_text("shortcut")
(folder / "big-a.bin").write_bytes(b"a" * 100000 + b"1")
(folder / "big-b.bin").write_bytes(b"a" * 100000 + b"2")
snapshot = lambda: {p: p.read_bytes() for p in folder.rglob("*") if p.is_file()}
before = snapshot()

items = sorter.plan([sorter.check_folder(folder)], deep=True)
by = {Path(i["path"]).name: i for i in items}
assert snapshot() == before, "planning must not change anything"
assert by["sample-02 (copy).pdf"]["action"] == "trash"
assert by["sample-14.pdf"]["action"] == "trash", "the filed copy stays"
assert by["keep.pdf"]["action"] == "stay" and by["sample-26.pdf"]["action"] == "move"
assert "copy.pdf" not in by and "game.lnk" not in by, "projects and shortcuts are left alone"
assert by["big-a.bin"]["action"] == by["big-b.bin"]["action"] == "move", "differ only at the end"
assert by["setup.crdownload"]["action"] == "stay" and by["Screenshot-001.png"]["cat"] == "Screenshots"

result = sorter.apply(items, [], trash, skip=[i["path"] for i in items])
assert result["moved"] == 0 and snapshot() == before, "nothing happens without a tick"
result = sorter.apply(items, [str(folder / "sample-07.dmg")], trash, skip=[str(folder / "sample-01.mp3")])
assert (folder / "sample-01.mp3").exists() and (folder / "sample-02 (copy).pdf").exists(), "unticked stays"
assert not result["failed"] and result["freed"] > 0
assert Path(result["log"]).read_text(encoding="utf-8").count("\n") == result["moved"]
assert (folder / "PDFs" / "sample-02.pdf").exists() and (trash / "sample-07.dmg").exists()
assert sorter.undo()["left"] == 0 and snapshot() == before and trash.exists()
assert sorter.trash_for(folder / "x").name in (".Trash", sorter.TRASH_NAME)
for bad in (Path.home(), Path.home() / "Library", Path.home() / "AppData", folder / "project" / "nope"):
    try:
        sorter.check_folder(bad)
        raise AssertionError(f"accepted {bad}")
    except ValueError:
        pass

# empty folders: offered, removed only when ticked, and only while still empty
(folder / "hollow").mkdir()
(folder / "filled-later").mkdir()
items = sorter.plan([folder])
empty = {Path(i["path"]).name: i["path"] for i in items if i["action"] == "empty"}
assert set(empty) == {"hollow", "filled-later"}
stay = [i["path"] for i in items]
(folder / "filled-later" / "new.txt").write_text("x")
done = sorter.apply(items, list(empty.values()), trash, skip=stay)
assert done["moved"] == 1 and len(done["failed"]) == 1 and not (folder / "hollow").exists()
assert sorter.undo()["restored"] == 1 and (folder / "hollow").is_dir()

# protected folders and files are never listed, and cannot be scanned
sorter.set_protected([str(folder / "filed"), str(folder / "sample-01.mp3")])
names = {Path(i["path"]).name for i in sorter.plan([folder], deep=True)}
assert "keep.pdf" not in names and "sample-01.mp3" not in names and "sample-13.mp3" in names
try:
    sorter.plan([folder / "filed"])
    raise AssertionError("scanned a protected folder")
except ValueError:
    pass
sorter.set_protected([])

# history: an older sort can be undone on its own
before = snapshot()
items = sorter.plan([folder])
moves = [i for i in items if i["action"] == "move"]
for one in moves[:2]:
    sorter.apply([one], (), trash)
past = sorter.history()
assert [h["count"] for h in past] == [1, 1]
assert sorter.undo(past[1]["id"])["restored"] == 1 and Path(moves[0]["path"]).exists() and not Path(moves[1]["path"]).exists()
assert sorter.undo()["restored"] == 1 and snapshot() == before and sorter.history() == []

# whole storage: home files are listed, system Library is not, and nothing can be moved without a tick
import os
pretend = Path(tempfile.mkdtemp()).resolve()
saved = {k: os.environ.get(k) for k in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA")}
os.environ.update(HOME=str(pretend), USERPROFILE=str(pretend), APPDATA=str(pretend / "A"), LOCALAPPDATA=str(pretend / "L"))
sorter.drives = lambda: []
for rel in ("Movies/a.mp4", "Desktop/a copy.mp4", "Library/secret.mp4"):
    (pretend / rel).parent.mkdir(parents=True, exist_ok=True)
    (pretend / rel).write_bytes(b"v" * 2000)
r = sorter.whole_storage(min_copy=1)
assert r["scanned"] == 2 and sum(i["action"] == "trash" for i in r["items"]) == 1
assert not any("secret" in i["path"] for i in r["items"]) and not any(i["action"] == "move" for i in r["items"])
assert sorter.apply(r["items"], (), trash)["moved"] == 0
for k, v in saved.items():
    os.environ.pop(k) if v is None else os.environ.__setitem__(k, v)

# the one-button scan ticks only safe things, and never moves files that sit beside a project
box = Path(tempfile.mkdtemp()).resolve()
(box / "vault.kdbx").write_text("secret")
for name in ("a.pdf", "a copy.pdf", "x.crdownload", "photo.jpg"):
    (box / name).write_text("same" if name.endswith("pdf") else name)
got = {Path(i["path"]).name: i for i in sorter.auto(box)["items"]}
assert "vault.kdbx" not in got, "password files are never touched"
assert got["a copy.pdf"]["tick"] and got["x.crdownload"]["tick"] and not got["photo.jpg"]["tick"]
assert got["photo.jpg"]["action"] == "move"
(box / "edit.prproj").write_text("p")
assert not any(i["action"] == "move" for i in sorter.auto(box)["items"])

(box / "edit.prproj").unlink()
before_report = sorted(p.name for p in box.iterdir())
told = sorter.report(str(box))
assert told["would_organise"] and told["safe_to_delete"] and sorted(p.name for p in box.iterdir()) == before_report

# better names: suggested only where it helps, renamed only when ticked, and undoable
tidy = Path(tempfile.mkdtemp()).resolve()
for n in ("IMG_20240101_1234.JPG", "my_report (1).pdf", "fine name.pdf", "snake_case.py"):
    (tidy / n).write_text(n)
hints = {h["name"]: h for h in sorter.names(tidy)}
assert hints["my_report (1).pdf"]["new"] == "my report.pdf" and hints["IMG_20240101_1234.JPG"]["new"].endswith("Photo 1234.jpg")
assert set(hints) == {"IMG_20240101_1234.JPG", "my_report (1).pdf"}
assert sorter.rename(list(hints.values()), [hints["my_report (1).pdf"]["path"]])["renamed"] == 1
assert (tidy / "my report.pdf").exists() and (tidy / "IMG_20240101_1234.JPG").exists()
assert sorter.undo()["restored"] == 1 and (tidy / "my_report (1).pdf").exists()

# audit fixes: a kept copy is never ticked, secrets are never listed, model caches stay unticked
box2 = Path(tempfile.mkdtemp()).resolve()
for n in ("app.dmg", "app copy.dmg", "passwords.txt", "Holiday.JPG"):
    (box2 / n).write_text("same" if n.endswith("dmg") else n)
got = {Path(i["path"]).name: i for i in sorter.auto(box2)["items"]}
assert not got["app.dmg"]["tick"] and got["app copy.dmg"]["tick"] and "passwords.txt" not in got
(box2 / "c").mkdir()
(box2 / "c" / "w.gguf").write_text("m")
assert sorter.holds_keepsakes(box2 / "c")
assert sorter.rename(sorter.names(box2), [str(box2 / "Holiday.JPG")])["renamed"] == 1
assert "Holiday.jpg" in os.listdir(box2) and sorter.undo()["restored"] == 1 and "Holiday.JPG" in os.listdir(box2)

# Claude storage: only old chats and caches are offered, and removal can be undone
import os, time
fake = Path(tempfile.mkdtemp()).resolve()
real = {k: os.environ.get(k) for k in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA")}
os.environ.update(HOME=str(fake), USERPROFILE=str(fake), APPDATA=str(fake / "AppData"), LOCALAPPDATA=str(fake / "Local"))
cache = fake / ("Local/Temp" if sorter.WINDOWS else "Library/Caches")
for name in ("some.app", "com.apple.thing"):
    (cache / name).mkdir(parents=True)
    (cache / name / "blob").write_bytes(b"x" * 100)
    os.utime(cache / name, (time.time() - 90 * 86400,) * 2)
chats = fake / ".claude" / "projects" / "p"
(chats / "old" / "tool").mkdir(parents=True)
(chats / "memory").mkdir()
for f in (chats / "old.jsonl", chats / "old" / "tool" / "out.txt", chats / "new.jsonl", chats / "memory" / "MEMORY.md"):
    f.write_text("data")
os.utime(chats / "old.jsonl", (time.time() - 90 * 86400,) * 2)
found = sorter.claude_storage(min_cache=1)
assert sorted(Path(i["path"]).name for i in found) == ["old", "old.jsonl", "some.app"]
done = sorter.apply(found, [i["path"] for i in found], trash)
assert done["moved"] == 3 and not done["failed"] and (chats / "new.jsonl").exists()
assert sorter.undo()["left"] == 0 and (chats / "old" / "tool" / "out.txt").exists()
for k, v in real.items():
    os.environ.pop(k) if v is None else os.environ.__setitem__(k, v)

# Google Drive on a Mac, in a pretend home folder
import os
home = Path(tempfile.mkdtemp()).resolve()
os.environ["HOME"] = os.environ["USERPROFILE"] = str(home)
mine = home / "Library" / "CloudStorage" / "GoogleDrive-a@example.com" / "My Drive"
(mine / "Trip").mkdir(parents=True)
sorter.tempfile.gettempdir = lambda: str(home / "no-temp")
assert sorter.check_folder(mine) == mine and sorter.check_folder(mine / "Trip")
assert sorter.trash_for(mine / "Trip" / "a.jpg") == (home / sorter.TRASH_NAME if sorter.WINDOWS else mine / sorter.TRASH_NAME)
assert str(mine) in sorter.places()["places"]
for bad in (home / "Library", mine.parent):
    try:
        sorter.check_folder(bad)
        raise AssertionError(f"accepted {bad}")
    except ValueError:
        pass
print("PASS")


# UI safety regression: opening the app may scan, but must never move or preselect files.
ui = Path(__file__).with_name("index.html").read_text(encoding="utf-8")
scan_ui = ui.split('$("scan").onclick = run(async () => {', 1)[1].split('});\n\n$("sort").onclick', 1)[0]
assert 'post("/sort"' not in scan_ui, "the first-run scan must not execute file operations"
assert 'const box = check(f, false);' in ui, "file operations must start with no files selected"
assert '$("organize").onclick' in ui, "organising must have a separate explicit action"
assert 'moves.map(f => row(f.path, "→ " + f.to, check(f, false)))' in ui, "moves must be unselected and show full source and destination paths"
