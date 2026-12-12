import tempfile
from pathlib import Path
import sorter

folder, trash = sorter.demo_folder().resolve(), Path(tempfile.mkdtemp())
sorter.UNDO, sorter.LOG_DIR = trash.parent / "sorter-test-undo.json", trash
(folder / "movie.crdownload").write_text("half")
(folder / "Screenshot 1.png").write_text("shot")
(folder / "filed").mkdir()
(folder / "filed" / "keep.pdf").write_bytes((folder / "sample-18.pdf").read_bytes())
(folder / "project").mkdir()
(folder / "project" / "package.json").write_text("{}")
(folder / "project" / "copy.pdf").write_bytes((folder / "sample-32.pdf").read_bytes())
snapshot = lambda: {p: p.read_bytes() for p in folder.rglob("*") if p.is_file()}
before = snapshot()

items = sorter.plan([sorter.check_folder(folder)], deep=True)
by = {Path(i["path"]).name: i for i in items}
assert snapshot() == before, "planning must not change anything"
assert by["sample-04 (copy).pdf"]["action"] == "trash"
assert by["sample-18.pdf"]["action"] == "trash", "the filed copy stays"
assert by["keep.pdf"]["action"] == "stay" and by["sample-32.pdf"]["action"] == "move"
assert "copy.pdf" not in by, "projects are left alone"
assert by["movie.crdownload"]["action"] == "stay" and by["Screenshot 1.png"]["cat"] == "Screenshots"

result = sorter.apply(items, [str(folder / "sample-09.dmg")], trash)
assert not result["failed"] and result["freed"] > 0 and Path(result["log"]).read_text().count("\n") == result["moved"]
assert (folder / "PDFs" / "sample-04.pdf").exists() and (trash / "sample-09.dmg").exists()
assert sorter.undo()["left"] == 0 and snapshot() == before and trash.exists()
assert sorter.trash_for(Path("/Volumes/USB/a/b.jpg")).parts[:4] == ("/", "Volumes", "USB", ".Trashes")
(folder / "repo" / ".git").mkdir(parents=True)
for bad in (Path.home(), Path.home() / "Library", Path("/"), folder / "repo"):
    try:
        sorter.check_folder(bad)
        raise AssertionError(f"accepted {bad}")
    except ValueError:
        pass
print("PASS")
