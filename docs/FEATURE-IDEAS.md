# File Sutra: feature ideas from 10 open-source file tools

Source: README pages of 10 public repos, read through the GitHub API only.
Nothing was cloned or run. All README claims below are UNVERIFIED.
Effort: small = a few days, medium = 1-3 weeks, large = a month or more.

Already in File Sutra (not listed): auto organise by type, exact-duplicate
finder, cleanup of caches/installers/partial downloads with Trash and undo,
rename suggestions, large files list, external drives, animated view, JSON report.

## Ranked ideas

1. **Hardlink-aware duplicates and protected zones**
   - Source: FileSweep (dophuchoan/filesweep); Dupster and DiscReveal also mention safe-delete rules
   - Why it helps: AI model folders and app stores often share one physical file.
     Deleting a "copy" can break an app. Showing these as "0 B wasted" and never
     auto-ticking app folders prevents costly mistakes.
   - Effort: small
   - Claim status: unverified (README)

2. **Compare two folders (identical, different, only on one side, moved)**
   - Source: Multi-Finder (uteeddevelopers/Multi-Finder)
   - Why it helps: Checking a backup against the original is a common ordinary task.
     One view answers "is my backup complete?" and offers copy-missing in one step.
   - Effort: medium
   - Claim status: unverified (README)

3. **Choose which copy to keep by rule (oldest, newest, shortest path)**
   - Source: Dupster (karimz1/dupster)
   - Why it helps: Auto-tick needs a clear rule the user can pick, so they do not
     have to tick each group by hand. Keeps the decision with the user.
   - Effort: small
   - Claim status: unverified (README)

4. **Folder size treemap**
   - Source: Mojo File Organizer (mojouto3/mojo-file-organizer); DiscReveal also shows a size view
   - Why it helps: Blocks sized by space show at a glance where the disk went,
     more easily than a sorted list. Helps users decide what to clear.
   - Effort: medium
   - Claim status: unverified (README)

5. **Similar photo detection (near-duplicates)**
   - Source: NeatDisk (p145085/NeatDisk, listed as a Pro feature); Dupster compares photos
   - Why it helps: Phone photos and resized or re-saved copies are not exact
     duplicates, yet they fill disks. Finds them with a perceptual hash.
   - Effort: large
   - Claim status: unverified (README)

## Also noted (lower priority)

- Typed confirmation code before deletion, and an exportable removal report (LionOrganizer, Dupster). Small.
- Undo history log for organise runs (Local-AI-File-Organizer, smart_file_organizer). Small to medium.
- Flag files that were moved or deleted outside the app (LionOrganizer). Small.
- Empty-folder cleanup (Dupster, Local-AI-File-Organizer). Small.
- Scheduled cleanup through the OS task scheduler (Mojo, NeatDisk). Medium. Windows-only in those READMEs.
- Skipped on purpose: driver store and restore-point cleanup (NeatDisk). Too risky for an ordinary user.
