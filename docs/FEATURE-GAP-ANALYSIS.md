# Feature gap analysis, 2026-12-12

Sources are the files and URLs listed per repo in `COMPETITIVE-AUDIT.md`. Short names: MC = baturox/mac-cleaner,
Mole = tw93/Mole, AIFS = hyperfield/ai-file-sorter, FM = keithhb33/FileMind, Kip = piedol/kipimo.

## We already have

| Feature | Us | Others |
|---|---|---|
| Scan without changing anything | sorter.py:201, 309 | Mole `--dry-run` (README) |
| Preview, confirm, undo | sorter.py:509, index.html:260 | AIFS `UndoManager.cpp`, FM README |
| Trash instead of delete | sorter.py:377 | Kip `trash.rs` (MC, Mole can delete for good) |
| Byte-exact duplicates | sorter.py:187 | ft `scanner.go` |
| Organise by type, clean up names | sorter.py:68, 411 | AIFS, FM (with AI) |
| Protect list | sorter.py:548 (no button in our page) | MC `Safety.swift`, Mole whitelist |
| JSON report for agents | sorter.py:689 | MC MCP server, LucidDesk CLI |
| Mac and Windows, external drives | sorter.py:107 | Mole, ft |
| No dependencies, no AI, no upload | README | none of the eight states all three |

## We lack, worth doing (safety first)

| Gap | Seen in | Effort |
|---|---|---|
| Built-in never-touch list for credentials and keys | MC `Safety.swift`, Mole `SECURITY_AUDIT.md` | Small |
| Models, test browsers, very large items start unticked | Kip README | Small |
| Skip caches of apps that are running | Kip README | Medium |
| Recognise build folders and virtual environments | MC README, Mole `purge` | Small |
| Git state check before offering a clone | MC `Git.swift` | Medium |
| Readable list of past actions in the app | MC `History.swift`, Mole `mo history` | Small |
| Show and edit protected folders in the page | MC README | Small |
| Tagged releases with checksums, pinned installer | MC, Mole, LucidDesk releases | Small |

## We lack, later or optional

| Gap | Seen in | Note |
|---|---|---|
| Disk usage map | MC, Kip `crates/space`, ft, Mole analyze | Read only, safe to add |
| Folder filters (size, type, exclude) | ft README | Cheap |
| Custom sorting rules | AIFS whitelists | No AI needed |
| App uninstaller with leftovers | Mole, Kip, MC | High risk; not now |
| Startup items, system monitor | Kip, Mole | Outside our purpose |
| AI or content-based sorting | AIFS, FM, LAIFO | Breaks "no AI, no dependencies" |
| Signed desktop app, self-update | MC, Kip, LucidDesk | Costs developer accounts |

## Our edge
One click to open, no installation beyond Python, Mac and Windows, pendrives, and never a permanent delete.
The edge is only real once the safety items in `SAFETY-AUDIT.md` are fixed: MC, Kip and Mole all document
protections for keys or AI models that we do not have.
