#!/usr/bin/env python3
"""File Sorter: tidies folders and external drives on your Mac, after showing you the plan.

Nothing leaves the computer. Files are never deleted: copies and ticked files go to the Trash,
every move is written to a log on the Desktop, and the last sort can be undone.
Usage: python3 sorter.py [--demo] [--no-open]
"""
import hashlib
import json
import os
import secrets
import shutil
import sys
import tempfile
import time
import webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

HERE = Path(__file__).resolve().parent
UNDO = HERE / "undo.json"
LOG_DIR = Path.home() / "Desktop"
VOLUMES = Path("/Volumes")
PORT = 8770
CATEGORIES = {
    "Photos": "jpg jpeg png gif heic webp tif tiff bmp raw cr2 nef arw svg avif",
    "Videos": "mp4 mov m4v avi mkv webm",
    "Audio": "mp3 wav m4a aac flac aiff ogg",
    "PDFs": "pdf",
    "Documents": "doc docx txt rtf md pages odt epub",
    "Sheets": "xls xlsx csv tsv numbers",
    "Slides": "ppt pptx key",
    "Design": "psd ai fig sketch prproj aep drp xd mogrt cube",
    "Archives": "zip rar 7z tar gz tgz bz2",
    "Installers": "dmg pkg iso exe msi apk",
    "Code": "py js ts jsx tsx html css json sh ipynb java c cpp swift go rs",
    "Fonts": "ttf otf woff woff2",
}
BY_EXT = {ext: name for name, exts in CATEGORIES.items() for ext in exts.split()}
OURS = [*CATEGORIES, "Screenshots", "Invoices", "Other"]
PARTIAL = {".crdownload", ".part", ".partial", ".download"}
IMAGES = {".jpg", ".jpeg", ".png", ".gif", ".webp"}
# folders that belong together are one thing: never opened, split or de-duplicated
BUNDLES = {".app", ".photoslibrary", ".fcpbundle", ".imovielibrary", ".musiclibrary",
           ".tvlibrary", ".framework", ".bundle", ".rtfd", ".logicx", ".band", ".sparsebundle"}
PROJECT_FILES = {"package.json", "Cargo.toml", "go.mod", "Makefile", "pyproject.toml"}
PROJECT_EXTS = {".prproj", ".aep", ".drp", ".xcodeproj", ".sln"}
DATALESS = 0x40000000  # macOS flag: the file is only in the cloud, reading it would download it


def category(path):
    name, ext = path.name.lower(), path.suffix.lower()
    if ext in IMAGES | {".heic"} and name.startswith(("screenshot", "screen shot")):
        return "Screenshots"
    if ext in IMAGES | {".pdf"} and ("invoice" in name or "receipt" in name):
        return "Invoices"
    return BY_EXT.get(ext.lstrip("."), "Other")


def check_folder(path):
    """Only ordinary folders in the home folder or on an external drive."""
    path = Path(path).expanduser().resolve()
    home = Path.home().resolve()
    if not path.is_dir():
        raise ValueError(f"That folder does not exist: {path}")
    if Path(tempfile.gettempdir()).resolve() not in path.parents and VOLUMES not in path.parents:
        if home not in path.parents:
            raise ValueError("Pick a folder like Downloads, or an external drive.")
        first = path.relative_to(home).parts[0]
        if first == "Library" or first.startswith("."):
            raise ValueError("System and hidden folders are off limits.")
    if (path / ".git").exists() or path.suffix.lower() in BUNDLES:
        raise ValueError(f"{path.name} belongs together (a project or app library). Leaving it alone.")
    return path


def places():
    home = Path.home()
    found = [home / n for n in ("Downloads", "Desktop", "Documents") if (home / n).is_dir()]
    if VOLUMES.is_dir():
        found += [p for p in sorted(VOLUMES.iterdir()) if p.is_dir() and p.resolve() != Path("/")]
    icloud = home / "Library/Mobile Documents/com~apple~CloudDocs"
    warn = ("Your Desktop or Documents sync with iCloud: moving files there also moves them "
            "on your other devices." if (icloud / "Documents").exists() or (icloud / "Desktop").exists() else "")
    return {"places": [str(p) for p in found], "warning": warn}


def is_project(folder, names):
    return (".git" in names or bool(PROJECT_FILES & set(names))
            or any(Path(n).suffix.lower() in PROJECT_EXTS for n in names))


def walk(root, deep):
    """Loose files of root, plus files in subfolders when deep. Projects and bundles are skipped."""
    for folder, dirs, names in os.walk(root):
        folder = Path(folder)
        if folder != root and is_project(folder, names + dirs):
            dirs.clear()
            continue
        dirs[:] = [d for d in dirs if deep and not d.startswith(".") and d != "$RECYCLE.BIN"
                   and Path(d).suffix.lower() not in BUNDLES]
        for n in sorted(names):
            p = folder / n
            if not n.startswith(".") and p.is_file() and not p.is_symlink():
                yield p


def online_only(path):
    return bool(getattr(path.stat(), "st_flags", 0) & DATALESS)


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return h.digest()


def duplicates(files):
    """Byte-identical copies, as {copy: the one that stays}. A filed copy beats a loose one."""
    by_size = {}
    for root, p in files:
        by_size.setdefault(p.stat().st_size, []).append((root, p))
    extra = {}
    for size, group in by_size.items():
        if size == 0 or len(group) < 2:
            continue
        seen = {}
        for root, p in sorted(group, key=lambda g: (g[1].parent == g[0], len(g[1].name), g[1].name)):
            try:
                if online_only(p):
                    continue
                keeper = seen.setdefault(digest(p), p)
            except OSError:
                continue
            if keeper != p and not keeper.samefile(p):
                extra[p] = keeper
    return extra


def plan(roots, deep=False):
    """Everything that would happen. Reads only."""
    found = {}
    for root in roots:
        for p in walk(root, deep):
            found.setdefault(p, root)
    copies = duplicates([(root, p) for p, root in found.items()])
    items = []
    for p, root in found.items():
        size, cat = p.stat().st_size, category(p)
        item = {"path": str(p), "root": str(root), "name": p.name, "size": size, "cat": cat,
                "action": "stay", "to": "", "note": ""}
        if p in copies:
            item.update(action="trash", note=f"Exact copy. Keeping {copies[p]}")
        elif p.suffix.lower() in PARTIAL:
            item["note"] = "Unfinished download"
        elif p.parent == root:
            item.update(action="move", to=str(root / cat))
        if not item["note"] and cat == "Installers":
            item["note"] = "Old installer"
        items.append(item)
    return items


def free_name(target):
    n, candidate = 2, target
    while candidate.exists():
        candidate = target.with_name(f"{target.stem} {n}{target.suffix}")
        n += 1
    return candidate


def trash_for(path):
    """The Trash on the same disk, so it shows in Finder and nothing is copied across drives."""
    if VOLUMES in path.parents:
        drive = VOLUMES / path.relative_to(VOLUMES).parts[0]
        return drive / ".Trashes" / str(os.getuid())
    return Path.home() / ".Trash"


def move(src, dst_dir, log):
    dst_dir.mkdir(parents=True, exist_ok=True)
    dst = free_name(dst_dir / src.name)
    shutil.move(str(src), str(dst))
    log.append([str(src), str(dst)])
    # saved after every file so Undo still works if a later move fails
    UNDO.write_text(json.dumps(log))


def apply(items, extra_trash=(), trash_dir=None):
    """Carry out the plan the user saw. extra_trash: files the user ticked."""
    log, failed, freed = [], [], 0
    log_file = LOG_DIR / f"cleanup-log-{time.strftime('%Y%m%d-%H%M%S')}.txt"
    ticked = set(extra_trash)
    for item in items:
        src = Path(item["path"])
        binned = item["action"] == "trash" or item["path"] in ticked
        if not binned and item["action"] != "move":
            continue
        try:
            if src.stat().st_size != item["size"]:
                raise OSError("it changed after the scan")
            move(src, (trash_dir or trash_for(src)) if binned else Path(item["to"]), log)
        except OSError as e:
            failed.append(f"{src.name}: {e.strerror or e}")
            continue
        freed += item["size"] if binned else 0
        with log_file.open("a") as f:
            f.write(f"{'TRASHED' if binned else 'MOVED'}\t{log[-1][0]}\t->\t{log[-1][1]}\n")
    return {"moved": len(log), "failed": failed, "freed": freed, "log": str(log_file) if log else ""}


def undo():
    if not UNDO.exists():
        raise ValueError("Nothing to undo.")
    log, left = json.loads(UNDO.read_text()), []
    for src, dst in reversed(log):
        src, dst = Path(src), Path(dst)
        try:
            if src.exists():
                raise OSError("a new file has that name")
            shutil.move(str(dst), str(src))
        except OSError:
            left.append([str(src), str(dst)])
    for parent in {Path(dst).parent for _, dst in log}:
        # only our own type folders, never the Trash
        if parent.name in OURS and parent.is_dir() and not any(parent.iterdir()):
            parent.rmdir()
    if left:
        UNDO.write_text(json.dumps(left[::-1]))
    else:
        UNDO.unlink()
    return {"restored": len(log) - len(left), "left": len(left)}


class Handler(BaseHTTPRequestHandler):
    token = secrets.token_urlsafe(16)
    items = []  # the last plan shown; only these files can be moved or previewed
    start = []

    def reply(self, code, body, kind="application/json"):
        data = body if isinstance(body, bytes) else (body if isinstance(body, str) else json.dumps(body)).encode()
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def local(self):
        return self.headers.get("Host") in (f"127.0.0.1:{PORT}", f"localhost:{PORT}")

    def do_GET(self):
        url = urlparse(self.path)
        query = parse_qs(url.query)
        if not self.local():
            return self.reply(404, {"error": "Not found"})
        if url.path == "/":
            page = (HERE / "index.html").read_text()
            page = page.replace("__TOKEN__", self.token).replace("__START__", json.dumps(self.start).replace("<", "\\u003c"))
            return self.reply(200, page, "text/html; charset=utf-8")
        if url.path == "/thumb" and query.get("t") == [self.token]:
            try:
                p = Path(self.items[int(query["i"][0])]["path"])
                if p.suffix.lower() in IMAGES and not online_only(p):
                    return self.reply(200, p.read_bytes(), "image/" + p.suffix.lower().lstrip(".").replace("jpg", "jpeg"))
            except (OSError, ValueError, IndexError, KeyError):
                pass
        self.reply(404, {"error": "Not found"})

    def do_POST(self):
        # the token stops other web pages from moving files through this server
        if not self.local() or self.headers.get("X-Token") != self.token:
            return self.reply(403, {"error": "Refresh the page and try again."})
        try:
            data = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or "{}")
            if self.path == "/places":
                return self.reply(200, places())
            if self.path == "/scan":
                roots = [check_folder(f) for f in data.get("folders", []) if f.strip()]
                if not roots:
                    raise ValueError("Pick at least one folder or drive.")
                Handler.items = plan(roots, bool(data.get("deep")))
                return self.reply(200, {"items": Handler.items})
            if self.path == "/sort":
                result, Handler.items = apply(Handler.items, data.get("trash", [])), []
                return self.reply(200, result)
            if self.path == "/undo":
                return self.reply(200, undo())
            self.reply(404, {"error": "Not found"})
        except (ValueError, OSError) as e:
            self.reply(400, {"error": str(e)})

    def log_message(self, *args):
        pass


def demo_folder():
    folder = Path(tempfile.mkdtemp(prefix="sorter-demo-"))
    exts = "jpg png mp4 mp3 pdf docx xlsx pptx zip dmg psd py ttf xyz".split()
    for i in range(90):
        ext = exts[i % len(exts)]
        (folder / f"sample-{i:02}.{ext}").write_bytes(f"{i}".encode() * (i + 1) * 500)
    shutil.copy(folder / "sample-04.pdf", folder / "sample-04 (copy).pdf")
    return folder


def main():
    global LOG_DIR
    if "--demo" in sys.argv:
        Handler.start = [str(demo_folder())]
        LOG_DIR = Path(tempfile.gettempdir())
    server = ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    print(f"File Sorter is running: http://127.0.0.1:{PORT}  (close this window to stop)")
    if "--no-open" not in sys.argv:
        webbrowser.open(f"http://127.0.0.1:{PORT}")
    server.serve_forever()


if __name__ == "__main__":
    main()
