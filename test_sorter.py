import tempfile
from pathlib import Path
import sorter

folder, trash = sorter.demo_folder().resolve(), Path(tempfile.mkdtemp()).resolve()
sorter.UNDO, sorter.LOG_DIR = trash / "undo.json", trash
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

# Claude storage: only old chats and caches are offered, and removal can be undone
import os, time
fake = Path(tempfile.mkdtemp()).resolve()
real = {k: os.environ.get(k) for k in ("HOME", "USERPROFILE", "APPDATA")}
os.environ.update(HOME=str(fake), USERPROFILE=str(fake), APPDATA=str(fake / "AppData"))
chats = fake / ".claude" / "projects" / "p"
(chats / "old" / "tool").mkdir(parents=True)
(chats / "memory").mkdir()
for f in (chats / "old.jsonl", chats / "old" / "tool" / "out.txt", chats / "new.jsonl", chats / "memory" / "MEMORY.md"):
    f.write_text("data")
os.utime(chats / "old.jsonl", (time.time() - 90 * 86400,) * 2)
found = sorter.claude_storage()
assert sorted(Path(i["path"]).name for i in found) == ["old", "old.jsonl"]
done = sorter.apply(found, [i["path"] for i in found], trash)
assert done["moved"] == 2 and not done["failed"] and (chats / "new.jsonl").exists()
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
