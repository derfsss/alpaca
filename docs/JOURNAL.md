# Undoing changes

Alpaca either makes all of a package's changes or none, also after a crash or a power cut.

## In what order

1. **Look.** The installer is checked, the files that are there are compared, and the plan is made. Nothing is changed.
2. **Plan.** The complete plan is written to `SYS:Alpaca/journals/<number>.undo` and saved to the disk with `FlushVolume`.
3. **Change.** New drawers are made. Files to be replaced or removed are renamed to `alpaca-old-<number>` in their own
   drawer. New files are written, read back and compared. Files in `SYS:Kickstart` are written beside the old ones, because
   the Amiga may need them to start. When everything new is on the disk, they take their places, then texts such as
   `S:User-Startup` change, and then goes what a script removes. The record is written.
4. **Save.** Every volume that was changed is flushed.
5. **Decide.** The plan is renamed to `<number>.done`. This is the moment that counts.
6. **Finish.** The old files are deleted, and then the plan. With `backups = true`, files of others got a name like
   `x.library.bak-20261227` instead, and those stay.

If something fails before step 5, the plan is undone backwards. If the computer stops, the next start of any Alpaca
installer, or of `SYS:Alpaca/Alpaca`, looks for plans first: it undoes an `.undo` plan and finishes a `.done` plan. Both can
be interrupted and started again. A plan whose checksum is wrong was never finished, so nothing had been changed yet, and it
is deleted. A plan that can't be read for another reason is kept, and Alpaca stops.

If a disk in the plan is missing, Alpaca stops and asks for it. `FORGET` gives up that plan.

## Files

A plan begins with `ALPACA-JOURNAL 1`, a record with `ALPACA-RECORD 1`. Both end with a line `end` and the SHA-256 of
everything before it. Each line of a plan is a change: its kind, the protection bits, the path, a tab, and the new name of
the old file.

| Kind | Change | To undo it |
|---|---|---|
| `d` | Make a drawer | Delete it, if it is empty |
| `n` | Make a file | Delete it |
| `o` | Rename a file, and perhaps write a new one in its place | Delete the new one, rename the old one back, restore its bits |
| `e` | Give a file a new text: it is written beside the file first, so that the file is missing only for a moment | As for `o` |
| `r` | At the end, delete a drawer if it is empty | Nothing |
| `l` | At the end, delete a link, and not what it leads to | Nothing |

A record, `SYS:Alpaca/records/<package id>`, has the name, version and drawer, the chosen components, the answers to the
developer's questions, the drawers that Alpaca made, the SHA-256 of every file, the shared files, the assigns, and whether
there are lines in `S:User-Startup` (`startup`), `S:Network-Startup` (`startnet`) and `S:Startup-Sequence` (`startseq`). `added`, `also` and `edited` are what a script changed in texts of others,
and `copied` is a file that it copied. Those lines stand between `;BEGIN <package id>` and `;END <package id>`.

## What isn't in the plan

- Assigns and variables in `ENV:` exist only in memory. They are set after step 5. After a crash, they are there at the next
  start of the Amiga, from `S:User-Startup` and `ENVARC:`.
- Commands from `[[run]]` run after step 5. Alpaca can't undo them.
- `S:Startup-Sequence` and `S:Network-Startup` are written beside the old ones and saved to the disk before two renames replace them.
  If the power fails between the two renames of `S:Startup-Sequence`, the Amiga starts with a black screen. Starting from a CD and
  renaming `S:Startup-Sequence.before-alpaca` to `S:Startup-Sequence` puts that right.
- If the power fails in the short moment in which `S:User-Startup` is being replaced, the Amiga starts without it once. The
  next start of an Alpaca installer puts it back.

## A drawer that is in use

After a power cut just before step 5, `S:User-Startup` already has the new lines, so the Amiga makes the assigns of an
installation that then has to be undone, and AmigaOS doesn't delete a drawer with an assign to it. An open Workbench window
does the same. So if a drawer that Alpaca made is empty but in use, Alpaca removes the assigns to exactly that drawer, and
then asks Workbench to close its window. A drawer with something in it stays.

`SYS:Alpaca/busy` is held open while Alpaca works, so that only one installation runs at a time.
