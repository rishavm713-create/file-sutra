# Performance baseline, 2026-12-12

Machine: Apple M3, 16 GB, macOS 27.2.1, Python 3.15.2. Files were synthetic, on the internal SSD, with a
temporary HOME. Just-written files are in the disk cache, so these are **warm-cache** times; a first real
scan will be slower.

Data: 20,000 files of 4 KB in 100 folders (every 10th a copy), 2,000 loose 1-5 byte files, 20 files of
50 MB (10 identical pairs). 22,020 files.

| Step | Best of 3 | First run |
|---|---|---|
| Walk only | 0.18 s | 0.18 s |
| Plan, deep, hashing all sizes (2,010 copies) | 3.43 s | 3.62 s |
| `whole_storage` (hashes only files of 1 MB or more) | 0.42 s | 0.55 s |
| `auto` (the one-button scan) | 0.73 s | 0.88 s |
| `names` | 0.03 s | 0.04 s |
| Move 2,000 files | 0.31 s (once) | |
| Undo 2,000 moves | 0.18 s (once) | |

Peak memory of the whole run: 273 MB (macOS reports bytes). `auto` returned 2,150 items, 0.86 MB of JSON.
Not measured: the web page, USB drives, Windows, cold cache.

Earlier measurement on the owner's Mac (not repeated here): full scan of about 70,000 files, 38 s.
The gap to the numbers above suggests real disk reads and macOS folders dominate; this is an estimate.

## Commands
Tests: `python3 test_sorter.py` (PASS).

Benchmark: save as `bench.py` outside the repo and run `python3 -B bench.py /path/to/File-Sutra`.

```python
import os, sys, tempfile, time, shutil
from pathlib import Path
sys.path.insert(0, sys.argv[1])
W = Path(tempfile.mkdtemp()).resolve(); H = W / "home"; H.mkdir()
os.environ["HOME"] = os.environ["USERPROFILE"] = str(H)
import sorter
sorter.drives = lambda: []
sorter.HISTORY, sorter.LOG_DIR, sorter.PROTECTED = W / "history", W, W / "p.json"
D = H / "Downloads"
for i in range(20000):
    f = D / f"d{i%100:02}" / f"f{i}.dat"; f.parent.mkdir(parents=True, exist_ok=True)
    f.write_bytes((f"{i-1 if i%10 == 9 else i:08}" * 512).encode())
for i in range(10):
    blob = os.urandom(1 << 20) * 50
    for c in "ab": (H / f"big{i}{c}.mov").write_bytes(blob)
for i in range(2000): (D / f"loose{i}.txt").write_text(str(i))
def timed(label, fn, n=3):
    ts = []
    for _ in range(n):
        t = time.perf_counter(); fn(); ts.append(time.perf_counter() - t)
    print(label, round(min(ts), 2), round(ts[0], 2))
timed("walk", lambda: list(sorter.walk(H, True)))
timed("plan", lambda: sorter.plan([H], deep=True))
timed("whole_storage", sorter.whole_storage)
timed("auto", sorter.auto)
timed("names", sorter.names)
items = sorter.plan([D])
timed("apply", lambda: sorter.apply(items), 1)
timed("undo", sorter.undo, 1)
shutil.rmtree(W)
```
