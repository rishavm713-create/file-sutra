#!/usr/bin/env python3
"""File Sutra: tidies folders and external drives on Mac and Windows, after showing you the plan.

Nothing leaves the computer. Files are never deleted: only the files you tick go to the Trash,
every move is written to a log on the Desktop, and any past sort can be undone.
Usage: python3 sorter.py [--demo] [--no-open] | --report [folder]  (report: JSON, changes nothing)
"""
import hashlib
import json
import os
import re
import secrets
import shutil
import sys
import tempfile
import time
import webbrowser
import zlib
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

HERE = Path(__file__).resolve().parent
HISTORY = HERE / "history"  # one file per sort
PROTECTED = HERE / "protected.json"
LOG_DIR = Path.home() / "Desktop"
VOLUMES = Path("/Volumes")
PORT = 8770
WINDOWS = os.name == "nt"
TRASH_NAME = "File Sutra Trash"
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
CATEGORIES["Documents"] += " gdoc"
CATEGORIES["Sheets"] += " gsheet"
CATEGORIES["Slides"] += " gslides"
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
DATALESS_WIN = 0x400000 | 0x1000  # the same for OneDrive on Windows
KEEP = {"desktop.ini", "thumbs.db"}
# passwords, certificates and wallets: never listed, moved or removed
IMPORTANT = {".kdbx", ".pem", ".p12", ".pfx", ".keychain", ".keychain-db", ".wallet", ".gpg", ".asc", ".ppk", ".ovpn", ".env"}
SECRET_NAME = re.compile(r"password|passwd|credential|secret|recovery|backup.?codes|id_rsa|id_ed25519|service.?account|licen[cs]e.?key", re.I)
# caches that hold things that are slow or impossible to get back are never ticked
MODEL_EXTS = {".gguf", ".safetensors", ".pt", ".pth", ".ckpt", ".onnx", ".mlmodel", ".tflite"}
MODEL_NAME = re.compile(r"huggingface|ollama|torch|whisper|model|pypoetry|virtualenv|lm.?studio|comfy|diffus|llama", re.I)
SHORTCUTS = {".lnk", ".url"}
SKIP_DIRS = {"$recycle.bin", "system volume information", "windows", "program files",
             "program files (x86)", "programdata", "appdata", TRASH_NAME.lower()}


def category(path):
    name, ext = path.name.lower(), path.suffix.lower()
    if ext in IMAGES | {".heic"} and name.startswith(("screenshot", "screen shot")):
        return "Screenshots"
    if ext in IMAGES | {".pdf"} and ("invoice" in name or "receipt" in name):
        return "Invoices"
    return BY_EXT.get(ext.lstrip("."), "Other")


def google_drive(path):
    """The Google Drive account folder (Mac desktop app) that path is inside, or None."""
    base = Path.home().resolve() / "Library" / "CloudStorage"
    if base not in path.parents:
        return None
    account = base / path.relative_to(base).parts[0]
    return account if account.name.startswith("GoogleDrive-") and path != account else None


def check_folder(path):
    """Only ordinary folders in the home folder, Google Drive or another drive."""
    path = Path(path).expanduser().resolve()
    home = Path.home().resolve()
    if not path.is_dir():
        raise ValueError(f"That folder does not exist: {path}")
    temp = Path(tempfile.gettempdir()).resolve()
    other_drive = path.drive != home.drive if WINDOWS else VOLUMES in path.parents
    if temp not in path.parents and not other_drive and not google_drive(path):
        if home not in path.parents:
            raise ValueError("Pick a folder like Downloads, or another drive.")
        first = path.relative_to(home).parts[0]
        if first in ("Library", "AppData") or first.startswith("."):
            raise ValueError("System and hidden folders are off limits.")
    if path.name.lower() in SKIP_DIRS:
        raise ValueError("System folders are off limits.")
    if (path / ".git").exists() or path.suffix.lower() in BUNDLES:
        raise ValueError(f"{path.name} belongs together (a project or app library). Leaving it alone.")
    return path


def drives():
    if WINDOWS:
        system = Path.home().drive.upper()
        return [Path(f"{c}:\\") for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
                if f"{c}:" != system and os.path.exists(f"{c}:\\")]
    if not VOLUMES.is_dir():
        return []
    return [p for p in sorted(VOLUMES.iterdir()) if p.is_dir() and p.resolve() != Path("/")]


def places():
    home = Path.home()
    found = [base / n for base in (home, home / "OneDrive") for n in ("Downloads", "Desktop", "Documents")
             if (base / n).is_dir()]
    icloud = home / "Library/Mobile Documents/com~apple~CloudDocs"
    synced = (icloud / "Documents").exists() or (icloud / "Desktop").exists() or (home / "OneDrive" / "Desktop").exists()
    warn = ("Your Desktop or Documents sync online (iCloud or OneDrive): moving files there also "
            "moves them on your other devices." if synced else "")
    gdrive = sorted((home / "Library" / "CloudStorage").glob("GoogleDrive-*/My Drive"))
    if gdrive:
        warn += " Moving files in Google Drive also moves them online and on your other devices."
    return {"places": [str(p) for p in found + gdrive + drives()], "warning": warn.strip()}


def is_project(folder, names):
    return (".git" in names or bool(PROJECT_FILES & set(names))
            or any(Path(n).suffix.lower() in PROJECT_EXTS for n in names))


def walk(root, deep, keep=()):
    """Loose files of root, plus files in subfolders when deep. Projects, bundles and protected skipped."""
    system = Path.home().resolve()  # its Library folder belongs to macOS and apps
    for folder, dirs, names in os.walk(root):
        folder = Path(folder)
        if folder != root and is_project(folder, names + dirs):
            dirs.clear()
            continue
        dirs[:] = [d for d in dirs if deep and not d.startswith(".") and d.lower() not in SKIP_DIRS
                   and Path(d).suffix.lower() not in BUNDLES and not is_protected(folder / d, keep)
                   and not (folder == system and d == "Library")]
        for n in sorted(names):
            p = folder / n
            if (not n.startswith(".") and n.lower() not in KEEP and not SECRET_NAME.search(n) and p.suffix.lower() not in SHORTCUTS | IMPORTANT
                    and p.is_file() and not p.is_symlink() and not is_protected(p, keep)):
                yield p


def online_only(path):
    st = path.stat()
    return bool(getattr(st, "st_flags", 0) & DATALESS or getattr(st, "st_file_attributes", 0) & DATALESS_WIN)


def digest(path, limit=None):
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(limit or 1 << 20):
            h.update(chunk)
            if limit:
                break
    return h.digest()


def grouped(group, key):
    def read(entry):
        try:
            return None if online_only(entry[1]) else key(entry[1])
        except OSError:
            return None
    out = {}
    # several files at once: reading them is what takes the time
    # USB sticks and hard disks get slower when asked for several files at once
    fast = [e for e in group if VOLUMES not in e[1].parents]
    slow = [e for e in group if VOLUMES in e[1].parents]
    with ThreadPoolExecutor(8) as pool:
        for entry, k in zip(fast + slow, list(pool.map(read, fast)) + [read(e) for e in slow]):
            if k is not None:
                out.setdefault(k, []).append(entry)
    return [g for g in out.values() if len(g) > 1]


def duplicates(files):
    """Byte-identical copies, as {copy: the one that stays}. A filed copy beats a loose one."""
    extra = {}
    same_size = [f for f in files if f[1].stat().st_size]
    for stage in (lambda p: p.stat().st_size,
                  lambda p: (p.stat().st_size, digest(p, 1 << 16))):
        same_size = [f for group in grouped(same_size, stage) for f in group]
    for same in grouped(same_size, lambda p: (p.stat().st_size, digest(p))):
        same.sort(key=lambda g: (g[1].parent == g[0], len(g[1].name), g[1].name))
        keeper = same[0][1]
        extra.update({p: keeper for _, p in same[1:] if not keeper.samefile(p)})
    return extra


def plan(roots, deep=False):
    """Everything that would happen. Reads only."""
    found, keep = {}, [Path(k) for k in protected()]
    for root in roots:
        if is_protected(root, keep):
            raise ValueError(f"{root.name} is protected. Remove it from the protected list first.")
        for p in walk(root, deep, keep):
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
        elif size == 0:
            item["note"] = "Empty file"
        elif p.parent == root:
            item.update(action="move", to=str(root / cat))
        if not item["note"] and cat == "Installers":
            item["note"] = "Old installer"
        items.append(item)
    for root in roots:
        for p in empty_folders(root, deep, keep):
            items.append({"path": str(p), "root": str(root), "name": p.name, "size": 0, "cat": "Empty folders",
                          "action": "empty", "to": "", "note": "Empty folder"})
    return items


def size_of(path):
    if path.is_file():
        return path.stat().st_size
    total, todo = 0, [path]
    while todo:
        try:
            with os.scandir(todo.pop()) as entries:
                for e in entries:
                    if e.is_dir(follow_symlinks=False):
                        todo.append(e.path)
                    else:
                        total += e.stat(follow_symlinks=False).st_size
        except OSError:
            pass
    return total


def claude_storage(days=30, min_cache=10_000_000):
    """App caches, temp files and Claude's space. Lists only; memory, settings and skills are never offered."""
    home = Path.home()
    app = (Path(os.environ.get("APPDATA", home / "AppData/Roaming")) if WINDOWS
           else home / "Library/Application Support") / "Claude"
    items = []

    keep = [Path(k) for k in protected()]

    def add(path, cat, note, action="stay"):
        if is_protected(path.resolve(), keep) or any(path.resolve() in k.parents for k in keep):
            return
        try:
            size = size_of(path)
        except OSError:
            return
        if size:
            items.append({"path": str(path), "root": str(path.parent), "name": path.name, "size": size,
                          "cat": cat, "action": action, "to": "", "note": note})

    old = time.time() - days * 86400
    for chat in (home / ".claude" / "projects").glob("*/*.jsonl"):
        # a chat is its log plus a folder of the same name
        extra = chat.with_suffix("")
        try:
            if chat.stat().st_mtime > old:
                continue
        except OSError:
            continue
        for p in [chat] + ([extra] if extra.is_dir() else []):
            add(p, "Old chats", f"Chat older than {days} days. It cannot be resumed once removed")
    for name in ("Cache", "Code Cache", "GPUCache", "DawnGraphiteCache", "DawnWebGPUCache"):
        add(app / name, "Caches", "Cache, rebuilt by itself. Quit Claude first")
    add(home / ".claude" / "debug", "Caches", "Old error logs")
    if WINDOWS:
        caches = Path(os.environ.get("LOCALAPPDATA", home / "AppData/Local")) / "Temp"
    else:
        caches = home / "Library" / "Caches"
    try:
        entries = sorted(caches.iterdir())
    except OSError:
        entries = []
    for path in entries:
        # Apple's own caches belong to the system; recent temp files may be in use
        try:
            if (path.is_symlink() or path.name.startswith(("com.apple.", ".")) or path.name == "CloudKit"
                    or (WINDOWS and path.stat().st_mtime > time.time() - 86400) or size_of(path) < min_cache):
                continue
        except OSError:
            continue
        add(path, "App caches", "Cache, usually rebuilt or downloaded again. Quit that app first")
    add(app / "vm_bundles", "Claude's computer", "Shown for information. Claude needs it", "info")
    return items


def is_backup_drive(path):
    return (path / "Backups.backupdb").exists() or (path / "backup_manifest.plist").exists()


def whole_storage(min_copy=1_000_000, top=150):
    """Your files on this computer and other drives, never system files. Lists only, moves nothing."""
    home = Path.home().resolve()
    keep = [Path(k) for k in protected()]
    found, sizes = {}, {}
    for root in [home] + [d for d in drives() if not is_backup_drive(d)]:
        for p in walk(root, True, keep):
            try:
                sizes[p] = p.stat().st_size
                found[p] = root
            except OSError:
                pass
    copies = duplicates([(root, p) for p, root in found.items() if sizes[p] >= min_copy])
    biggest = set(sorted(sizes, key=sizes.get, reverse=True)[:top])
    items = []
    for p, root in found.items():
        cat, note = category(p), ""
        if p in copies:
            note = f"Exact copy. Keeping {copies[p]}"
        elif p.suffix.lower() in PARTIAL:
            note = "Unfinished download"
        elif cat == "Installers":
            note = "Old installer"
        if note or p in biggest:
            items.append({"path": str(p), "root": str(root), "name": p.name, "size": sizes[p], "cat": cat,
                          "action": "trash" if p in copies else "stay", "to": "", "note": note})
    disk = shutil.disk_usage(home)
    return {"items": items + claude_storage(), "scanned": len(found), "used": disk.used, "total": disk.total}


def auto(only=None):
    """One scan for everything: what can be cleaned, and how Downloads and Desktop would be tidied.
    Only clearly safe things are marked "tick". Nothing changes until the user confirms."""
    home = Path.home().resolve()
    tidy = [only] if only else [home / n for n in ("Downloads", "Desktop") if (home / n).is_dir()]
    result = {"items": [], "scanned": 0, "used": 0, "total": 0} if only else whole_storage()
    by_path = {i["path"]: i for i in result["items"]}
    keep = [Path(k) for k in protected()]
    tidy = [t for t in tidy if not is_protected(t, keep)]
    # moving media that a project file next to it links to would break the project
    linked = {str(t) for t in tidy if any(p.suffix.lower() in PROJECT_EXTS for p in t.iterdir())}
    for item in plan(tidy):
        known = by_path.get(item["path"])
        if item["root"] in linked and item["action"] == "move":
            item["action"] = "stay"
        if not known:
            by_path[item["path"]] = item
        elif item["action"] != "stay":
            known.update(action=item["action"], to=item["to"], note=known["note"] or item["note"])
    tick_safe(list(by_path.values()), tuple(str(t) + os.sep for t in tidy))
    result["items"] = list(by_path.values())
    result["scanned"] = max(result["scanned"], len(result["items"]))
    return result


def holds_keepsakes(path):
    """True for a cache with AI models or a Python environment inside."""
    if MODEL_NAME.search(path.name):
        return True
    for _, _, files in os.walk(path):
        if any(f == "pyvenv.cfg" or os.path.splitext(f)[1].lower() in MODEL_EXTS for f in files):
            return True
    return False


def tick_safe(items, places):
    """Mark what is clearly safe. A kept copy, anything beside a project and model caches stay unticked."""
    keepers = {i["note"].split("Keeping ", 1)[1] for i in items if "Keeping " in i["note"]}
    projects = {}
    for item in items:
        path = Path(item["path"])
        if item["path"] in keepers:
            # two scans can each pick the other copy: the kept one is never removed
            item["action"] = "stay" if item["action"] == "trash" else item["action"]
            item["tick"] = False
        elif item["cat"] in ("App caches", "Caches"):
            item["tick"] = not holds_keepsakes(path)
            if not item["tick"]:
                item["note"] = "Holds downloaded models or environments. Slow to get back"
        else:
            folder = path.parent
            if folder not in projects:
                try:
                    projects[folder] = any(p.suffix.lower() in PROJECT_EXTS for p in folder.iterdir())
                except OSError:
                    projects[folder] = True
            here = item["path"].startswith(places) if places else False
            item["tick"] = not projects[folder] and here and (
                item["action"] in ("trash", "empty")
                or item["note"] in ("Unfinished download", "Old installer", "Empty file"))


def free_name(target):
    n, candidate = 2, target
    while candidate.exists():
        candidate = target.with_name(f"{target.stem} {n}{target.suffix}")
        n += 1
    return candidate


def trash_for(path):
    """A Trash on the same disk, so nothing is copied across drives and nothing is deleted for good."""
    if WINDOWS:
        # USB drives have no Recycle Bin, so deleting there would be permanent: use a folder instead
        home = Path.home()
        return (home if path.drive == home.drive else Path(path.anchor)) / TRASH_NAME
    if account := google_drive(path):
        # moving out of Drive would download the file, so keep the Trash folder inside Drive
        return account / path.relative_to(account).parts[0] / TRASH_NAME
    if VOLUMES in path.parents:
        drive = VOLUMES / path.relative_to(VOLUMES).parts[0]
        return drive / ".Trashes" / str(os.getuid())
    return Path.home() / ".Trash"


def journal_lines(path):
    out = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            out.append(json.loads(line))
        except ValueError:
            pass  # a half-written last line must not lose the rest
    return out


def move(src, dst_dir, journal, name=""):
    dst_dir.mkdir(parents=True, exist_ok=True)
    # a change of capitals only is the same file to the disk, so it needs no new number
    same = name and name.lower() == src.name.lower() and src.parent == dst_dir
    dst = dst_dir / name if same else free_name(dst_dir / (name or src.name))
    shutil.move(str(src), str(dst))
    # appended after every file, so Undo still works if a later move fails
    with journal.open("a", encoding="utf-8") as f:
        f.write(json.dumps([str(src), str(dst)]) + "\n")
    return dst


RENAMABLE = {"Photos", "Screenshots", "Videos", "Audio", "PDFs", "Documents", "Sheets", "Slides", "Invoices"}
CAMERA = re.compile(r"^(IMG|VID|DSC|DSCN|MVI|PXL)[-_ ]?[\d_]*?(\d{3,})$", re.I)
SCREEN = re.compile(r"^(screenshot|screen shot|whatsapp image|whatsapp video)\b", re.I)


def better_name(path):
    """A cleaner name worked out from the old one and the file's date, or "" to leave it alone."""
    if category(path) not in RENAMABLE:
        return ""
    stem = path.stem
    when = time.localtime(path.stat().st_mtime)
    camera = CAMERA.match(stem)
    if camera:
        kind = "Video" if category(path) == "Videos" else "Photo"
        stem = f"{time.strftime('%Y-%m-%d', when)} {kind} {camera.group(2)}"
    elif SCREEN.match(stem):
        kind = "Screenshot" if stem.lower().startswith("screen") else "WhatsApp"
        stem = f"{time.strftime('%Y-%m-%d', when)} {kind} {time.strftime('%H.%M', when)}"
    else:
        stem = re.sub(r"(\s*\(\d+\)|\s+copy(\s*\d+)?)+$", "", stem, flags=re.I)
        stem = re.sub(r"[\s_]+|%20", " ", stem).strip(" -.")
    new = stem + path.suffix.lower()
    return new if stem and new != path.name else ""


def names(only=None):
    """Rename suggestions for Downloads and Desktop and the type folders inside them."""
    home = Path.home().resolve()
    roots = [only] if only else [home / n for n in ("Downloads", "Desktop") if (home / n).is_dir()]
    keep = [Path(k) for k in protected()]
    out = []
    for root in roots:
        for folder in [root] + [root / n for n in OURS if (root / n).is_dir()]:
            entries = list(folder.iterdir())
            # renaming media that a project file links to would break the project
            if any(p.suffix.lower() in PROJECT_EXTS for p in entries) or is_protected(folder, keep):
                continue
            for p in sorted(entries):
                if p.is_file() and not p.is_symlink() and not p.name.startswith(".") and not is_protected(p, keep):
                    new = better_name(p)
                    if new:
                        out.append({"path": str(p), "name": p.name, "new": new})
    return out


def rename(suggestions, chosen):
    """Rename the ticked files, in the history like any other step, so Undo works."""
    HISTORY.mkdir(exist_ok=True)
    journal = HISTORY / f"{time.strftime('%Y%m%d-%H%M%S')}-{time.time_ns()}.jsonl"
    done, failed, chosen = 0, [], set(chosen)
    for item in suggestions:
        if item["path"] in chosen:
            src = Path(item["path"])
            try:
                move(src, src.parent, journal, item["new"])
                done += 1
            except OSError as e:
                failed.append(f"{src.name}: {e.strerror or e}")
    return {"renamed": done, "failed": failed}


def apply(items, trash=(), trash_dir=None, skip=()):
    """Carry out the plan the user saw. Only ticked files (trash) go to the Trash; skip stays put."""
    HISTORY.mkdir(exist_ok=True)
    journal = HISTORY / f"{time.strftime('%Y%m%d-%H%M%S')}-{time.time_ns()}.jsonl"
    moved, failed, freed = 0, [], 0
    log_file = (LOG_DIR if LOG_DIR.is_dir() else Path.home()) / f"cleanup-log-{time.strftime('%Y%m%d-%H%M%S')}.txt"
    ticked, skip = set(trash), set(skip)
    for item in items:
        src = Path(item["path"])
        binned = item["path"] in ticked and item["action"] != "info"
        if not binned and (item["action"] != "move" or item["path"] in skip):
            continue
        try:
            if item["action"] == "empty" and not is_empty(src):
                raise OSError("it is no longer empty")
            if src.is_file() and src.stat().st_size != item["size"]:
                raise OSError("it changed after the scan")
            dst = move(src, (trash_dir or trash_for(src)) if binned else Path(item["to"]), journal)
        except OSError as e:
            failed.append(f"{src.name}: {e.strerror or e}")
            continue
        moved += 1
        freed += item["size"] if binned else 0
        with log_file.open("a", encoding="utf-8") as f:
            f.write(f"{'TRASHED' if binned else 'MOVED'}\t{src}\t->\t{dst}\n")
    return {"moved": moved, "failed": failed, "freed": freed, "log": str(log_file) if moved else ""}


def history():
    """Past sorts that can still be undone, newest first."""
    if not HISTORY.is_dir():
        return []
    out = []
    for journal in sorted(HISTORY.glob("*.jsonl"), key=lambda p: p.stem.split("-")[-1].zfill(24), reverse=True):
        moves = journal_lines(journal)
        if moves:
            day, clock = (journal.stem.split("-") + ["", ""])[:2]
            out.append({"id": journal.stem, "count": len(moves), "folder": str(Path(moves[0][0]).parent),
                        "when": f"{day[:4]}-{day[4:6]}-{day[6:]} {clock[:2]}:{clock[2:4]}"})
    return out


def undo(entry=""):
    """Put one sort back: the one named, or the newest."""
    past = [h["id"] for h in history()]
    entry = entry or (past[0] if past else "")
    if entry not in past:
        raise ValueError("Nothing to undo.")
    journal = HISTORY / f"{entry}.jsonl"
    log, left, gone = journal_lines(journal), [], 0
    for src, dst in reversed(log):
        src, dst = Path(src), Path(dst)
        if not os.path.lexists(dst):
            gone += 1  # the Trash was emptied: nothing left to put back
            continue
        try:
            if src.exists() and not (dst.parent == src.parent and src.samefile(dst)):
                raise OSError("a new file has that name")
            src.parent.mkdir(parents=True, exist_ok=True)
            shutil.move(str(dst), str(src))
        except OSError:
            left.append([str(src), str(dst)])
    for parent in {Path(dst).parent for _, dst in log}:
        # only our own type folders, never the Trash
        if parent.name in OURS and parent.is_dir() and not any(parent.iterdir()):
            parent.rmdir()
    if left:
        journal.write_text("".join(json.dumps(m) + "\n" for m in left[::-1]), encoding="utf-8")
    else:
        journal.unlink()
    return {"restored": len(log) - len(left) - gone, "left": len(left) + gone}


def protected():
    try:
        return json.loads(PROTECTED.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []


def is_protected(path, keep):
    return any(k == path or k in path.parents for k in keep)


def set_protected(paths):
    clean = []
    for raw in paths:
        if not raw.strip():
            continue
        path = Path(raw.strip()).expanduser().resolve()
        if not path.exists():
            raise ValueError(f"That does not exist: {path}")
        clean.append(str(path))
    PROTECTED.write_text(json.dumps(sorted(set(clean))), encoding="utf-8")
    return protected()


def is_empty(path):
    """A folder with nothing in it but the files computers make by themselves."""
    return path.is_dir() and not path.is_symlink() and all(
        n.lower() in KEEP | {".ds_store"} for n in os.listdir(path))


def empty_folders(root, deep, keep):
    for folder, dirs, names in os.walk(root):
        folder = Path(folder)
        if folder != root:
            if is_project(folder, names + dirs):
                dirs.clear()
                continue
            if is_empty(folder) and folder.name not in OURS:
                yield folder
            if not deep:
                dirs.clear()
                continue
        dirs[:] = [d for d in dirs if not d.startswith(".") and d.lower() not in SKIP_DIRS
                   and Path(d).suffix.lower() not in BUNDLES and not is_protected(folder / d, keep)]


class Handler(BaseHTTPRequestHandler):
    token = secrets.token_urlsafe(16)
    items = []  # the last plan shown; only these files can be moved or previewed
    suggested = []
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
            page = (HERE / "index.html").read_text(encoding="utf-8")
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
            if self.path == "/auto":
                only = data.get("folder") or (self.start[0] if self.start else "")
                result = auto(check_folder(only) if only else None)
                Handler.items = result["items"]
                return self.reply(200, result)
            if self.path == "/sort":
                result = apply(Handler.items, data.get("trash", []), skip=data.get("skip", []))
                # what is still where it was can be offered again
                Handler.items = [i for i in Handler.items if Path(i["path"]).exists()]
                return self.reply(200, result)
            if self.path == "/undo":
                return self.reply(200, undo(data.get("id", "")))
            if self.path == "/names":
                Handler.suggested = names(check_folder(self.start[0]) if self.start else None)
                return self.reply(200, {"names": Handler.suggested})
            if self.path == "/rename":
                result, Handler.suggested = rename(Handler.suggested, data.get("paths", [])), []
                return self.reply(200, result)
            if self.path == "/history":
                return self.reply(200, {"history": history()})
            if self.path == "/protected":
                paths = set_protected(data["paths"]) if "paths" in data else protected()
                Handler.items = []  # an old plan may list something that is now protected
                return self.reply(200, {"paths": paths})
            self.reply(404, {"error": "Not found"})
        except (ValueError, OSError) as e:
            self.reply(400, {"error": str(e)})

    def log_message(self, *args):
        pass


def png(top, bottom, size=64):
    """A small gradient picture for the demo, made without any library."""
    rows = b"".join(b"\0" + bytes(int(a + (z - a) * y / size) for a, z in zip(top, bottom)) * size for y in range(size))
    def chunk(kind, data):
        return len(data).to_bytes(4, "big") + kind + data + zlib.crc32(kind + data).to_bytes(4, "big")
    head = size.to_bytes(4, "big") * 2 + bytes([8, 2, 0, 0, 0])
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b"")


def demo_folder():
    folder = Path(tempfile.mkdtemp(prefix="sorter-demo-")) / "Downloads"
    folder.mkdir()
    rgb = lambda n: (n * 67 % 200 + 40, n * 131 % 200 + 40, n * 29 % 200 + 40)
    for i in range(150):
        name = ["holiday", "Screenshot", "portrait"][i % 3]
        (folder / f"{name}-{i:03}.png").write_bytes(png(rgb(i), rgb(i + 3)))
    exts = "mp4 mp3 pdf docx xlsx pptx zip dmg psd py ttf xyz".split()
    for i in range(96):
        ext = exts[i % len(exts)]
        (folder / f"sample-{i:02}.{ext}").write_bytes(f"{i}".encode() * (i + 1) * 500)
    shutil.copy(folder / "sample-02.pdf", folder / "sample-02 (copy).pdf")
    (folder / "setup.crdownload").write_text("half")
    return folder


def report(folder=""):
    """What a scan found, as plain data for scripts and coding agents. Changes nothing."""
    result = auto(check_folder(folder) if folder else None)
    items = result["items"]
    safe = sorted((i for i in items if i["tick"]), key=lambda i: -i["size"])
    return {"files_checked": result["scanned"], "safe_to_delete_bytes": sum(i["size"] for i in safe),
            "safe_to_delete": [{k: i[k] for k in ("path", "size", "note", "cat")} for i in safe[:100]],
            "would_organise": sum(i["action"] == "move" for i in items)}


def main():
    global LOG_DIR, HISTORY, PROTECTED
    if "--report" in sys.argv:
        rest = sys.argv[sys.argv.index("--report") + 1:]
        print(json.dumps(report(rest[0] if rest else ""), indent=2))
        return
    if "--demo" in sys.argv:
        Handler.start = [str(demo_folder())]
        LOG_DIR = Path(tempfile.mkdtemp(prefix="sorter-demo-data-"))
        HISTORY, PROTECTED = LOG_DIR / "history", LOG_DIR / "protected.json"
    server = ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    print(f"File Sutra is running: http://127.0.0.1:{PORT}  (close this window to stop)")
    if "--no-open" not in sys.argv:
        webbrowser.open(f"http://127.0.0.1:{PORT}")
    server.serve_forever()


if __name__ == "__main__":
    main()
