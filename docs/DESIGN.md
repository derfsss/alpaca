# Alpaca: design

Draft 2, 26 December 2026. Stages 1 to 5 are built and tested on QEMU, and installing, updating and uninstalling also on an X5000. [Stages](#stages) says what is left.

Alpaca makes installers for AmigaOS 4. A developer describes a package in a text file, and Alpaca's builder turns it into
one compressed program. The user runs that program. It shows the pages, installs, and can undo and uninstall.

## Decisions

**Decided by the user, 26 December 2026**
- One self-running file that needs no other program, and pages that show more than plain text.
- The builder runs on Windows first. It can make the bare file, a small `.lha` with the file and its icon, or both.
- For all AmigaOS 4 developers, and for new software. Projects already in development are not targets for now.
- C and C++ use the image `walkero/amigagccondocker:os4-gcc15`, not the clib4 build image. We name it by
  its fixed tag, `os4-gcc15-3.7.0`, because the short tag can point to different versions.
- Settings in TOML, scripts in Lua 5.5.
- Protection bits are set when installing, so it doesn't matter where the package was built.
- A file that is already there with the right contents gets the right bits too. That is done after the decision, and isn't undone.
- MIT licence.
- The oldest system is AmigaOS 4.1 Final Edition Update 3.
- Records and the shared copy of the runtime live in `SYS:Alpaca`.
- Alpaca is not an OpenAmiga project.
- The X5000 is the only real test Amiga for now. The A1222 is not promised.
- Version 1.1 includes crash recovery, a record of what is installed, safe handling of shared libraries, a problem report,
  `alpaca check`, repeatable builds and file name conversion.

**Proposed, and not objected to**
- The installer in C with newlib, linked statically. The builder in Rust.
- ReAction for windows and buttons, with page contents drawn by Alpaca.
- The version 1.1 feature list below.

## What has been proved

On QEMU's AmigaOne with AmigaOS 4.1 Final Edition Update 3. These trials aren't in the repository.

| Question | Result |
|---|---|
| Can a program carry its package in its own file? | Yes. With 200 MB attached, the package isn't loaded into memory at the start |
| Can it be checked first? | Yes. The whole package was read in pieces, and one changed bit was found |
| Does Lua 5.5 work inside it? | Yes, with newlib and with Lua's file functions left out |
| Does a double-click on its icon start it? | Yes, with an icon made on the PC by `Installers\tools\mkinfo.py` |
| And without an icon? | Workbench shows it only with "Show All", and asks "Execute a file" first |
| Can a page show headings, bold, italic, colours, a transparent picture and links? | Yes, with clicks on links, a scroll bar and automatic line breaks |
| Does stage 1's installer keep bits, dates, comments and accented names? | Yes. Damaged copies were refused before anything was written |
| Can an installer be over 2 GB? | Yes. One of 2.35 GB was checked, unpacked and compared |
| Does our own build of Lua work? | Yes, and a script that never ends can be stopped |

| Is everything put back after a crash? | Yes. The installer was stopped at every step, and again at steps of the undoing, in over 2,600 cases, with files, a shared library, a variable, startup lines and icons. Another 660 cases on 30 December 2026 were for lines in `S:Startup-Sequence` and `S:Network-Startup` |
| And after a power cut? | Yes, on SFS on QEMU's disks. The machine was cut off at chosen steps and at random moments. An installer that didn't save its plan to the disk lost files in the same test, so the test can notice it |
| Do the window's pages work? | Yes: keyboard, mouse, wheel, resizing, links, stopping half way, updating, an older version |

**On the X5000** (26 December 2026, system on SFS, programs on NGF): `sample.txt` without its crash test, `actions.txt`,
`script.txt`, and installing and uninstalling through the window. Crashes and power cuts were only tried on QEMU.

**Later the same day, on QEMU:**

- **Other file systems:** `actions.txt`, `script.txt` and `sample.txt` with the program on FFS, FFS with long names, and
  JXFS. All 2,629 crash cases also came out right with the program on FFS with long names.
  `SYS:`, where Alpaca keeps its records and the plan for undoing, was always SFS.
- **Screens with 256 colours**, 800 x 600 and 640 x 480: every page except the short-lived "Installing". Texts and pictures were invisible at first, because
  such a screen needs a pen for each colour. Pictures are now made of 125 colours in a pattern.
- **Other alphabets:** Polish (ISO 8859-2) and Russian (Amiga-1251) in pages, lists, forms and buttons.
- **A download with IBrowse:** the installer and the `.lha` arrive unchanged, and both start.
- **2.35 GB again:** about 6 minutes to install and 2 to uninstall, with another machine busy on the same PC.

**After licences, templates, repair and AlpacaTrace were added, on QEMU:** all of the tests again, with the program on SFS:
2,931 crash cases, now with repair, and 18 power cuts, none wrong. The tests on the X5000, on other file systems and over
2 GB weren't repeated.

**After settings can be kept, copied, removed and converted, on QEMU with SFS** (26 December 2026): all scripts, the window
test, 3,985 cases with a failure or crash at every step, and 19 power cuts, among them three while uninstalling with a copy from one
volume to another. Not repeated with this: the X5000, other file systems, and the installer over 2 GB.

**After restarting was added, on QEMU with SFS** (26 December 2026): the same again with 3,985 crash cases, 19 power cuts and
17 checks of the rules for restarting, none wrong. Not repeated: the X5000, other file systems, and the installer over 2 GB.

**After files that belong to others were added, on QEMU with SFS** (27 December 2026): all scripts, the window test, 4,309 cases
with a failure or crash, now with a Kickstart file, an edited text, a copy and a removed file, and 17 power cuts, none wrong.
Two more cuts, with a runtime that saves nothing, went wrong as they have to. Not repeated: the X5000, other file systems,
and the installer over 2 GB. The seven new German texts still have to be checked with Google Translate.

**On the X5000 again** (27 December 2026, with catalogs and the languages as AmigaOS wants them, system on SFS, programs on NGF):
all eight scripts and the window test, and 4,311 cases with a failure or crash at every step, none wrong. After the last change to
the notes on the last page, `others.txt`, `settings.txt` and the crash cases were run once more, with the same result. No power cuts there.

**Version 1.2, on QEMU with SFS** (27 December 2026, with the next steps 1 to 7): all scripts, the window test, menu and dock entries, choices, log,
downloads (also with a failure at each of 13 steps), 5,687 cases with a failure or crash, and 20 power cuts, none wrong. Two more cuts, with a runtime that
saves nothing, went wrong as they have to. The older runtime 1.1 is updated, and refuses the newer records without changing them.
After the crash cases and power cuts, two small things changed, neither of them in the plan or the undoing: the drawer suggested for a component whose volume
isn't there (it never worked before), and optional files in the Shell. All scripts, choices and downloads were run again after that.
Not repeated: the X5000, other file systems, and the installer over 2 GB.

**Version 1.3** (27 December 2026). On QEMU with SFS: all scripts, the window test, menu and dock entries, web addresses, choices, log, downloads,
5,687 cases with a failure or crash, and 20 power cuts, none wrong. Of the cuts with a runtime that saves nothing, `noflush:decision` went wrong as it has to.
`noflush:before` went wrong only 3 times out of 5, probably because SFS sometimes writes its buffers by itself just before the cut (not looked into). So one right result of a cut before the
decision proves less than one from the decision on.
On the X5000: the eight `.txt` scripts, menu and dock entries, web addresses, choices, log, the window test, and 5,689 cases, none wrong. No downloads or power cuts there.

**Version 1.4** (28 December 2026): only how a file's version is found has changed. On QEMU with SFS: all scripts, the window test, menu and dock entries,
web addresses, choices, log and downloads, none wrong. Not repeated, as nothing in the plan's order, the journal or the undoing changed: failures and
crashes at every step, power cuts, the window with downloads, the X5000.
The graphics drivers' package was updated there, and the CPS-2 games were installed over a drawer without Alpaca.

**Version 1.5** (28 December 2026): unpacking, and updating an installation that was made without Alpaca or whose drawer was moved. On QEMU with SFS:
all scripts, the window test, menu and dock entries, web addresses, choices, log, downloads also in the window, languages, `earlier.py`, and
7,410 cases with a failure or crash, now also while taking over an old drawer and while following a moved one, none wrong. All 24 power cuts came right,
and the two with a runtime that saves nothing went wrong, as they have to. The new pages and questions in the window were looked at in pictures;
no script tests them. Not repeated: the X5000, and installers over 2 GB.

**Version 1.5 on the X5000 (28 December 2026):** all suites came right except one check in `choices.py`, "a failure leaves nothing behind"
(the others are fine). Its log had the right files, so a line of DevHub's own was probably taken for a file name; the script now only accepts
names inside the drawer. Repeated on QEMU with that, all of it came right; not repeated on the X5000. Crash series: the first round is complete (1,244 put back, 1,561 finished, none
wrong), and about half of the second (904 and 146, none wrong) before the machine was needed for something else. No power cuts there.

**Open:** a long `intro` on a form page isn't wrapped and makes the window wider. An unpacked or taken over icon doesn't get new tooltypes: icons
that are there stay the user's.

**Not tried yet:** a system volume that isn't SFS, power cuts with other file systems than SFS, a language whose alphabet the
Amiga isn't set up for, disks that can't keep protection bits or comments (FAT), and
the stack each way of starting gives.

## The parts

| Part | Runs on | Job |
|---|---|---|
| **Builder**, `alpaca` | Windows | Reads the settings, checks them, and writes the installer |
| **Runtime** | AmigaOS 4 | The program at the front of every installer. Shows pages, installs, undoes, uninstalls |
| **Checker**, `alpaca check` | Windows, with an optional test run on an Amiga | Tells the developer which files the package still needs |

The builder contains the finished runtime, so developers need neither a cross-compiler nor an Amiga to make a package.

## Settings file

`alpaca.toml` sits with the developer's project:

```toml
[package]
id = "org.example.mygame"       # never changes; updates and uninstall use it
name = "MyGame"
version = "1.1"
author = "A. Developer"
drawer = "MyGame"               # the user chooses where it goes

[look]
banner = "art/banner.png"
icon = "art/installer.png"

[[page]]
type = "text"
file = "pages/welcome.md"

[[page]]
type = "licence"
file = "LICENSE"

[[component]]
id = "game"
name = "Game files"
required = true
files = [{ from = "build/*", to = "{drawer}" }]

[[component]]
id = "music"
name = "Music"
files = [{ from = "music/*", to = "{drawer}/music" }]

[[requires]]
library = "clib4.library"
version = "2.5"

[output]
make = ["file", "lha"]
```

- Unknown settings are errors, so a typing mistake is never ignored.
- The builder converts the settings to a compact binary form. The runtime contains no TOML reader.

## Pages

**Built in:** text, licence, components, drawer, ready, progress, finish, and the developer's own forms. A form with
checkboxes does what other installers call tasks.

- Files that are missing but can be installed later have their own page, which the user has to agree to. Alpaca only looks at
  the files, in memory and on the disk. It doesn't open such a library, since that can start a lot, for example a graphics driver.
- A text for trademarks and copyright can stand under the progress bar.
- Text pages use a small part of Markdown: headings, bold, italic, lists, links and pictures.
- Every page scrolls when it has to. Text is never cut off.
- A required component is shown greyed out.
- The list of steps shows only the pages that this user will see.
- The builder decodes pictures and stores the pixels, so the runtime needs no picture reader or datatype.
- Texts can be given in several languages. A missing translation falls back to English.
- The language is the first one in the user's Locale preferences that is there. Empty places in that list are skipped, as
  `OpenCatalog()` does, and `english-british` counts as English.
- Alpaca's own words are built in, in English and German, because an installer is one file. `locale.library` adds other
  languages: `Alpaca.catalog` is opened in the usual way, and AmigaOS converts it to the character set of the Amiga. It
  comes before the built-in words of the same language, but not before a language that the user prefers. In a package that
  has texts in the user's language, only a catalog in that same language is used, so languages aren't mixed there.
- The number of a text in the catalog is made from the English text. So one catalog fits every version, and a changed text
  isn't found instead of being wrong. A text whose `%` signs differ is ignored, since it could crash the program.
- Page texts are stored as UTF-8. The runtime converts them to the character set of the user's Amiga, so a language shows
  correctly if that Amiga is set up for it. Signs it doesn't have become similar ones, or `?`.
- The user's own font is used. The experiment always used DejaVu Sans.

## Scripts

Lua runs at fixed points only: at the start, when a form is left, and when the changes are planned. The functions are in
[SCRIPTS.md](SCRIPTS.md).

- `io`, `os`, `package`, `debug`, `dofile`, `loadfile` and `load` are left out.
- A script never changes the system itself. Its `alpaca.*` functions add to the plan before the plan is saved. That makes
  undo, dry run and uninstall work for scripts too, without a script for uninstalling.
- `alpaca.run()` starts another program after the installation. Alpaca can't undo what that does.
- **Abort** also stops a script that never ends.
- The Lua source is kept in our repository and built into both the builder and the runtime. The SDK's own copy can change
  when the Docker image does.

## Package format

The runtime comes first, then the package, then a short trailer at the very end, which is how the runtime finds the rest.

- All sizes and positions are 64-bit, and numbers are big-endian.
- **Index:** one entry for each file. It holds the name, size, date, comment, protection bits, component and checksum.
- **Data:** compressed in blocks. Each has a SHA-256 of its compressed form, so the package can be checked without
  unpacking it. The runtime never needs more than a few blocks in memory.
- The checksum in the index is for the finished file, and is compared after writing it.
- The runtime reads the package with dos.library's 64-bit calls, not the C library's.
- The trailer holds a checksum of the index, and the format version.
- **Everything is checked before the first change to the disk.** A checksum finds damage. It doesn't prove who made the
  package: that needs signing, which comes later.
- The same input gives the same file, byte for byte. Dates come from the settings or the source files, never the clock.

**Compression is XZ (LZMA2)**, measured on 26 December 2026 with 33 MB of shared objects, documentation and game files:

| | Packed size | Unpacking on QEMU's AmigaOne |
|---|---|---|
| gzip | 12.5 MB | not measured |
| Zstandard, level 19 | 9.8 MB | 35 MB/s |
| **XZ, level 9 extreme, PowerPC filter** | **8.5 MB** | **10 MB/s** |

XZ is slower, but still unpacks this in about 3 seconds, and every user downloads less.

## Protection bits, names and dates

1. The builder never asks Windows for protection bits.
2. It chooses them from the contents: a program can be executed, and an AmigaDOS script gets the script bit. Everything
   else can be read, written and deleted.
3. Any file can be given its own bits in the settings.
4. The runtime writes the file, checks it, sets its date and comment, and sets the bits last. Then it reads them back.
5. Some disks can't store them. The user is then told.

File names are UTF-8 in the settings and 8-bit on AmigaOS. The builder converts them, and stops if a name can't be
converted, is too long, or matches another name when capitals are ignored.

## The `.lha`

It holds the installer and its icon, stored without compressing them again. The builder writes it, including the
protection bits. We test it by unpacking with both `LhA` and Workbench's Unarc.

Archives that `LhA` packed on an Amiga use level 1 headers with `A` as the system letter, and keep the protection bits in
the attribute byte. The builder writes the same.

## Installing safely

1. Check the package, disk space, system version, memory, and what the package requires.
2. Work out every change and show it on the Ready page. **A dry run stops here.**
3. For each change, write it to a journal on disk first, then make it. A replaced file is kept until the end.
4. If anything fails, or the user aborts, undo the journal in reverse order.
5. When all is done, write the record of the installation and remove the kept files.

If the Amiga crashes or loses power, the journal is still there. The next start offers to undo the unfinished installation.

**This is proved for SFS on QEMU only** (26 December 2026). AmigaOS's file system can lose a file that has just been written
when the machine stops suddenly. `FlushVolume` after writing the plan, and again before deciding, prevents that. A real disk
has a memory of its own, which QEMU doesn't copy. [JOURNAL.md](JOURNAL.md) has the details.

- A newer shared file is never replaced.
- A file the user has changed is kept.
- If the Amiga has to be restarted, the last page offers it. See below.

### The program's drawer goes with everything in it (decided 31 December 2026)

The user decided it: by default, uninstalling deletes the drawer and everything in it, whoever put it there, and the user is told before it starts to
copy what they need. Also decided: files of `[[settings]]` in the drawer can be copied first, but not be kept there; a drawer that Alpaca didn't make
loses only the program's files; the Shell stops without `AGREE`. The user can also choose to leave the drawer untouched and to delete it without Alpaca.

- `check_whole()` in `install.c` decides it from the record alone, so it works for what older versions installed too. The drawer has to be in the record's
  `made` lines. It is never done for an add-on, for a drawer with another program of Alpaca in it, or if the path leads somewhere else through a link.
- `sweep()` puts each file into the plan, so a failure or a power cut brings all of it back. Links are deleted at the very end (`l` in the plan), and
  nothing looks at what they lead to.
- A name that can't be in the plan (with a control character, or too long) stays, and so does its drawer. The user is told.

### What uninstalling does (decided 30 December 2026)

Built: the three kinds of package, remove/ask/keep, the things that Alpaca didn't install, `ENVARC:AppDir`, and Start with
Workbench, and lines in `S:Network-Startup` and `S:Startup-Sequence`. Also lines that scripts added, and files that they copied.

**Three kinds of package.** The developer chooses one:

| Uninstalling | For | What the user gets |
|---|---|---|
| By Alpaca (usual) | Most programs | The Uninstall icon, and `UNINSTALL` in the Shell |
| By the user | Developers who don't want an uninstaller | No icon. The last page and `INSTALLED` say that the user removes it by hand, and list what is outside the drawer |
| Not possible | What the Amiga may need to start | As `uninstall = false` today |

In the file it is `uninstall = true`, `"user"` or `false`. `false` keeps the meaning that it has had since 1.129. The record is
written in all three cases, because updating, checking and undoing need it. For `"user"`:

- **Everything in the drawer** (asked for by the user, 30 December 2026): a package that puts nothing outside the program's drawer is always of
  this kind. `only_drawer()` in `settings.rs` decides it from the settings, and counts everything that the user can choose. Scripts,
  commands, packs and downloads keep the uninstaller. The installer has a page of its own before "Ready", with the drawer and the
  `[[settings]]` in it. The user decided that settings in the drawer don't bring the uninstaller back.
- When an update of this kind follows a version with an uninstaller, the icon goes, and `SYS:Alpaca/Alpaca` too if nobody else needs it.
- `SYS:Alpaca/Alpaca` isn't installed for it, and `UNINSTALL` only shows the list of what is outside the drawer: files, assigns,
  startup lines, variables and entries, not only files.
- If its drawer is gone, the user has removed it. Then its record counts for nothing: a new installation can go anywhere, and
  that record is replaced. Uninstalling another package drops such a record too.
- It doesn't keep the program whose drawer it is in from being uninstalled.

**Remove, ask or keep.** For each thing outside the program's drawer: files, assigns, startup lines, variables, entries in menus,
AmiDock, the list of web programs and the programs that start with Workbench. Without a choice, everything is as before: entries, assigns and lines go, and shared files are asked
about, or stay in the Shell. *Remove*: it goes. A file in a place that all programs use still
is in the list for the user, ticked at first if nothing speaks against it. *Ask* is a tick box, with the developer's reason. *Keep* stays, and the
last page says so. In the Shell, what would be asked stays, and has a number for `REMOVE 1,3`. `REMOVE ALL` leaves what another
program uses, what was there before, and what has changed. If a package has any choice, its other shared files are in the same
list, so a file is only asked about once.

What needs the program's drawer can't be asked about or kept: an entry or a line without its program is of no use. The builder says so.
What stayed is asked about again after installing again, and then the user is told that it was there before.

The record has the choice, the reason in the language of the installation, and the things that Alpaca didn't install, because
`SYS:Alpaca/Alpaca` has nothing else to go by. These lines are only written if a package uses them, since an older Alpaca refuses a
record with lines that it doesn't know. If a new version no longer has an item with *ask* or *keep*, the update leaves it there and the
record keeps it, so that the question comes when uninstalling. Startup lines are different: they are always those of the new version,
because a line that was only changed would be there twice. A component that the user leaves out takes its entries with it, as before.

**Things that Alpaca didn't install.** The developer can list what the program itself or an older version made. The user sees
these apart from the rest, and none is ticked at first, because Alpaca can't know whose they are. The builder refuses what
belongs to AmigaOS. A drawer goes with all that is in it, except links.

**New kinds of change:**

- `ENVARC:AppDir`: AmigaOS writes a file for each program that was started, with the program's drawer in it. One is only
  removed if its name is that of a file that this package installed, and the drawer in it is that file's drawer. The entry has the name of the
  device (`DH0:Alpaca`), so the drawers are compared by their locks, before anything is removed. It goes from `ENV:` too.
- Start with Workbench: an entry in `ENVARC:Sys/wbstartup.prefs`, if the user agrees when installing. An icon in
  `SYS:WBStartup` wasn't started on AmigaOS 4.1 Final Edition Update 3 (tried once, on QEMU). If the file isn't built as expected, it isn't touched, because AmiDock and others are started from it.
- Lines in `S:User-Startup`, `S:Network-Startup` and `S:Startup-Sequence`, between marks. The user sees the lines and agrees. In
  `Startup-Sequence` the developer names the line that they go before or after. Without that line, nothing is changed. A copy of the old
  file is kept. Studio warns that a wrong line can keep the Amiga from starting. Without the named line, the rest is installed, and the
  last page shows the lines, so that the user can add them. If the user doesn't agree to the lines, a setting of the developer decides whether the rest
  is installed or nothing.
  Important files are never changed in place: a copy is changed, checked and saved to the disk, and then two renames put it in the old file's
  place, with nothing in between. Tried on QEMU: without `S:Startup-Sequence` an Amiga starts with a black screen, because
  `LoadMonDrvs` is in it. A power cut exactly between the two renames can still do that. Then the old file is in `S:` as `alpaca-old-1`
  or a similar name, and as `Startup-Sequence.before-alpaca`, and has to be renamed after starting from a CD.
  `S:User-Startup` is asked about with the other files in `S:`, as before, without showing the lines.
- Lines that a script adds to files of others are recorded, and taken out if they are still the same. If not, they stay and are listed.
  Lines that belong together are only taken out together, and only if they are there exactly once. A line that the script wrote in place of
  another one isn't taken out, because then both would be missing. The script says what the whole file should be, so Alpaca finds the added
  lines by comparing both texts. Tried with 200,000 random texts.
- Files that a script copied to a place outside the drawer are asked about, if nothing was there before.

### Files that belong to others

System software, such as a graphics driver, has to replace, change and remove files that it didn't install. Added on
27 December 2026 for that:

- `replace` says for each file what happens to one that is there already: only an older one is replaced, always, or never.
- A script can also edit a text file, copy a file, and remove one. It says what it wants, and Alpaca does it, so all of it
  can be undone.
- `backups = true` keeps every such file as `<name>.bak-<date>`. A drawer can only be removed with it.
- `place` gives the drawer a fixed place, for packages whose own drawer only has documents.
- `uninstall = false` is for what the Amiga may need to start.
- **The order protects the start of the Amiga.** A file in `SYS:Kickstart` that is there already is written beside the old one,
  and swapped only when everything else is on the disk. Then text files are changed, `Kicklayout` among them, and only then
  old files are removed. So `Kicklayout` never names a file that isn't there yet, or that has gone.
- One file can only be changed once in an installation.

## AmiUpdate (30 December 2026)

AmiUpdate unpacks an archive and runs the script `AutoInstall` in its root. If there is none, or if it fails, AmiUpdate keeps the archive, and the
user installs it by hand. So:

- A setting under `[output]` puts an `AutoInstall` into the `.lha`. It runs the installer without questions, and only as an update, in the drawer
  where the program is.
- The builder leaves `AutoInstall` out if the user has to agree to something, such as files in special drawers or startup lines. That makes
  AmiUpdate leave the installation to the user.
- A program that was installed without Alpaca is only updated if `[earlier]` finds it. Otherwise the script fails and nothing is changed.
- AmiUpdate's RollBack doesn't know these updates, because the installer copies the files itself and not with `CopyStore`.
- The script never uses `AGREE`. So if the package's script wants something in a special drawer, the installer refuses, and the user gets the archive.
- Not known: how AmiUpdate is told that a restart is needed.

## Restarting

`IExec->ColdReboot()` is the **warm** restart: it doesn't load the files in `SYS:Kickstart` again. `IExec->IceColdReboot()`
is the **cold** one. What decides, the strongest first:

1. The settings: `restart = "none"`, `"warm"` or `"cold"` for files, and `"warm"` or `"cold"` for the whole package. Or the
   script: `alpaca.restart()`.
2. A file in `SYS:Kickstart` was written: cold.
3. A file in `DEVS:Monitors`, `DEVS:DOSDrivers` or `SYS:WBStartup` was replaced: warm.
4. A library, device or class was replaced: Alpaca looks if the old version is still used, and only then offers a warm one.

On an **A1222** every warm restart becomes a cold one (`restart_here()`): after a warm one its Radeon card didn't start, in two of
two tries on one machine, and after a cold one it did. Tested so far only with an Amiga that pretends to be an A1222.

Only files that were really written count, so the same installation again asks for nothing. With 1 to 3 the last page has
only **Restart now**, and the user chooses the moment, so that they can save their work first. With 4 there is also **Later**.
The Shell never restarts by itself: it says that a restart is needed, or does it with `RESTART`.

**How Alpaca looks if an old library is still used.** After the installation it finds the library in exec's lists. If
nobody has it open, `RemLibrary()` removes it, because AmigaOS did that by itself only sometimes when we tried. That is not
enough: AmigaOS keeps files it has loaded for some minutes, and gave us the old library again when the new one was too much
like it (same size, and the same sections). So Alpaca waits two seconds, opens the new file, and compares the version it gets.
Devices are not opened, so if an old one was in memory, a restart is offered.

**What it doesn't see:** handlers in `L:`, shared objects in `SOBJS:` and programs that are running. Use `restart` for those.

**Tried on QEMU:** all rules, and a real warm restart. A cold restart stops QEMU for good, also without Alpaca.

**Tried on an X5000** (26 December 2026): both restarts, with `RESTART` in the Shell. The cold one went through the firmware
and the warm one didn't. After each, the installation was complete and could be uninstalled.

## Record and uninstall

Each installation leaves a record: its files with their checksums, assigns, startup lines, and the libraries it uses.

- One copy of the runtime is kept on the system. Each program's "Uninstall" icon starts it with that program's record, so
  uninstalling works after the installer has been deleted.
- **Shared libraries stay by default.** Alpaca can't know whether a program installed without it uses them. If Alpaca
  installed one and no other record uses it, the user may choose to remove it. *(Later: now they always stay.)*
- Records carry a format version. A newer runtime replaces an older shared copy, never the other way round, and it can
  always read older records.
- Files the user has changed or added are kept, and listed.
- **Repair** is installing the same version again, with changed files replaced. Files with settings that Alpaca wrote from
  a template, icons, saved variables and shared files stay as they are. Missing ones come back, also without repair.
  The record marks files with settings, so checking doesn't call them damaged. Builds from before 27 December 2026 can't
  read such a record: delete `SYS:Alpaca` on test machines that have one.
- Workbench keeps a drawer in use while its window is open. If the program's drawer is empty at the end, Alpaca asks
  Workbench to close the window, and then removes the drawer.
- A program that runs keeps its drawer in use, so Alpaca can't delete an empty `SYS:Alpaca` that it runs from. A command does it
  about a second after Alpaca has ended (the user, 1 January 2027). If anything is in the drawer, it stays.
- **The user's own files** (decided by the user, 26 December 2026) are the settings that Alpaca wrote and what `[[settings]]`
  names. Uninstalling keeps them, copies them to a new drawer and then removes them, or removes them, and asks which. Keeping
  is the default. The record has their names (`settings`), also those that only an older version had. A copy is in the plan
  like everything else: the originals are renamed, copied, and compared, and are only deleted after the decision. Links are never
  followed. A variable that was there before the installation isn't ours, so it stays, unless `[[settings]]` names it.
- **Files in places that all programs use** (decided by the user, 29 December 2026): the user is asked whether to remove them, and is
  told what speaks against it. Then it is their decision. Keeping is the default. The record has `shared` for ours and `found` for one
  that was there before and was the same. That is also how a file is known again that the user kept once. In the Shell they stay, or
  `SHARED REMOVE` removes those that are unchanged, ours, and in no other record. Files in `SYS:Kickstart` always stay.
- **Special drawers** (decided by the user, 29 December 2026): files may go anywhere on `SYS:`, but for each special drawer the user has to
  agree to the files that go there. `special.c` has the list: the drawers that AmigaOS needs to start or that all programs use, and the top of
  `SYS:`. The builder has the same one for the preview. What counts is where a file really goes, so `LIBS:`, `SYS:Libs` and a program's drawer
  in one of them are treated alike, and so are files that a script copies or edits, and the lines in `S:User-Startup`. Lines for `S:Startup-Sequence` and `S:Network-Startup`
  have their own question, which shows them. It asks after everything is
  worked out and before anything is changed, on one page of the window with all these drawers (decided by the user, 31 December 2026), and only about files that will be written. Without the user's agreement
  nothing is installed at all, because a program without its library is of no use. In the Shell `AGREE` says it for all of them, and without
  it the installer names them and stops: a script can't answer a question. The package has no setting for any of this.
- **Files for some Amigas** (`only_on`, decided by the user, 31 December 2026: all versions in one installer). `machine.c` asks AmigaOS for the
  machine, the family of the processor and AltiVec. It has no answer for SPE, so that is the family of the A1222's processor. `fit.c` decides
  once, before anything is chosen: what doesn't fit gets the number of a component that nobody can choose, so nothing else has to know about it.
  `LIST` and `EXTRACT` still have everything. Two builds of a library can have the same version, so the builder writes down which kind of
  instructions a file for a system place has, and the runtime looks into the one that is there (`file_code()`). In three builds of clib4 for the
  A1222 there are more than 5000 SPE instructions that AltiVec doesn't have too, and none in two others. An older usual library is replaced as always, and
  a newer one stays: usual programs, such as the installers themselves, ran on an A1222 too. Tested with an Amiga that pretends to be an A1222. What AmigaOS says was read on a real X5000 and A1222, and on a Sam460 and an AmigaOne in QEMU.
- **Converting settings** is `convert()` in a script. The record then has a sum of zeros for the file, so no later version takes
  it for unchanged and replaces it. The old file stays beside it until a different version is installed.

### Entries in the settings of other programs

`[[menu]]` changes `contextmenus.cfg` and `[[dock]]` changes `Sys/AmiDock.amiga.com.xml`, in `ENVARC:` and `ENV:`.

- The record has a line for each entry that is ours: `menu <program>`, a tab and the name, or `dock` in the same way. An entry
  that was there already isn't ours. One that is in the record but not in the file was taken out by the user, so it stays away.
- `ENVARC:` is changed by the journal, like other texts. `ENV:` isn't on a disk, so it is changed after the decision.
- After that a running AmiDock is told, through its ARexx port. With `OPEN` it reads its file in `ENVARC:` again. `ADDOBJECT`
  isn't used: AmiDock then writes the object itself, for a moment with the name of the file, and it can't remove one that way. A message to it needs the name `REXX`, or it is never answered.
- AmiDock writes its file again itself, so an object there is known by its program. A menu entry is known by the whole line.
- These entries and `[[autostart]]` have the program's complete path, not `APPDIR:<program>` (the user's decision, 2026-12-31). Tried on QEMU:
  AmiDock starts it rightly from `APPDIR:`, and so does the context menu, but without the small picture. A program in Workbench's
  start list gets `APPDIR:` itself as its current drawer, so it doesn't find files that it opens by a plain name.

`[[url]]` adds a line to `launch-handler/URL/<PROTOCOL>.LH` for each protocol (launch-handler.doc). Its record line is `link <program>`,
a tab, the name, a tab and the protocol. What we found with launch-handler 53.39:

- It reads `ENV:`, and copies the file from `ENVARC:` if it isn't there. If that isn't there either, it makes it from `defaults`. So we
  start with the text in `defaults` too; otherwise the browsers that AmigaOS knows would be gone.
- It doesn't quote the program's path on the command line, so a drawer with a space doesn't work. AmigaOS's own entries have `APPDIR:<program>`, and so do ours.
  `APPDIR:` knows a program once it was loaded (appdir-handler.doc), so we load it with `LoadSeg()` after the decision. It takes AmigaOS up to
  two seconds to note that. After a crash just then, the program is found after its first start.
- `SYS:Prefs/URL` writes the file again, and puts a `;` before a line that the user switches off. An entry is known by its name and
  program, and one that is switched off counts as there.

### Taking over a drawer

The version of a file is that after `$VER:`. Without one, it is that in the text a library has for exec: its own name, the version and a date in brackets (since 1.4; `clib4.library` is such a library, and before that an old one was never replaced).

`replace = "always"` in the program's drawer replaces files of an installation without Alpaca. A file that is the same already is recorded as ours too (since 1.3).
Without that, the usual case, the same version again, would give an empty record: nothing to check, and nothing to uninstall.
Icons stay the user's, unless the line for the icon says `always` too.

### Finding an earlier installation

Decided by the user on 28 December 2026: what is found is a guess that is right most times and never certain, so the window selects **Update** but shows the
drawer, and the Shell stops and asks for `TO`. What we found on AmigaOS 4.1 Final Edition Update 3:

- `APPDIR:` has one drawer for each name: that of the program loaded last. The command `Version` loads a program too, so Alpaca only
  locks `APPDIR:<name>` and reads the version from the file itself.
- When the drawer was renamed or deleted, the lock fails. Nothing old has to be recognised.
- A drawer that belongs to the record of another package isn't taken.

A record whose drawer is gone can move: by up to eight of its files, more than half of them with the same contents. The made drawers
in the record get their new names, and entries and assigns are planned again. Uninstalling doesn't follow a moved drawer, it only says where it is.

A program is running if a process has its name (or runs it as a command) and its home drawer. AmigaOS doesn't lock a loaded program.

### Unpacking

It happens before the lock, the recovery and the script, so it writes nothing to `SYS:Alpaca` and works where installing is refused. Names come from the
package, never from the user's choices. After an error, only what was unpacked is deleted.

Unpacking on other computers comes with the program for making installers (the user, 28 December 2026).

### The log

`SYS:Alpaca/logs/<id>.txt` is made when the work starts, after the plan. Each line is written before its change is made, and the
file is closed after each line: a crash would leave an open file locked, and perhaps empty. That costs 1 to 2 ms for a file
(2,000 small files in QEMU: 5 to 7 instead of 3 to 4 seconds). The logs aren't in the journal, so undoing doesn't remove them.
After a failed first installation `SYS:Alpaca` therefore stays, with only the log in it.

`[[convert]]` is done when the plan is made, and then is the same as `alpaca.convert()`. If the script converts the file, the
script's text is used.

### Drawers and backups that the user chooses

- A component with `drawer` has files called `{id}/name` in the package. They get their real names when the plan is made, and the
  record has those names. It also has `own <id> <drawer>` and `backups beside`, `none` or the drawer, for the next update.
- In its own drawer the rule is the same as in the program's: the installer stops at a file of somebody else.
- A drawer for replaced files gets a new drawer for each installation, `<program>-<date>`, and in it a drawer for each volume with
  the old paths. The copies are written and compared before anything is replaced, and undoing deletes them.
- A whole drawer that a script removes always stays beside, because renaming it is safe and copying it could need much space.

### Packages that share a drawer

`[part_of]` puts a package into the drawer of another one. Its own record has a line `home <id>`.

- The program's drawer comes from the program's record. Without one, the user chooses the drawer, and the file named in the
  settings has to be in it. So a pack also works with a program that was unpacked from an archive.
- With a record, another drawer is refused.
- An update of the pack stays where the pack is, even if the program is gone.
- The program can't be uninstalled while packages with its id in `home` are there, because they would be of no use. Alpaca
  names them. Nothing is uninstalled by itself.
- A drawer from `[[drawer]]` is made by the journal like any other, and is removed at the end only if it is empty.

## Licences

The user's rule of 29 December 2026: the program's own licence is shown whole; those of other code in it are installed as files, and
the installer only says where they are (`known::installed`). Alpaca Studio sets it up like that.

There are two kinds, and they are never mixed. The **package's** are its licence page, which the user agrees to, and
`[[licence]]`, for other people's code in it. **Alpaca's own** (Alpaca, Lua, XZ Embedded) are in the runtime, because
their terms ask for it in every copy. Of the C library only calls into AmigaOS's `newlib.library` are linked, and of GCC
only parts that its runtime exception frees. `runtime/src/ctype.c` keeps out the one piece of BSD code. `runtime/src/notices.c` is made from the original texts by a test, so it can't
differ from them. The "Licences..." button and `LICENCES` in the Shell show both under their own headings. Alpaca's never
appear on a page that the user has to agree to.

**Known licences** (the user, 28 December 2026: official texts from the official websites, with date and version).
`builder/licences/` has the texts, and `index.toml` says for each where it is from, the day it was read, the date the site gives it, and its SHA-256.

- `python builder/known.py` compares them with the websites, and `known.py write <id>` takes a new text over. It asks one after
  another: six requests at once to gnu.org got the PC refused for hours. A text never comes from anywhere else than the site in the index: its publisher's, and for MIT, BSD and ISC, which have none, the Open Source Initiative's.
- **GPL 2 and LGPL 2.1 are copies for now** (the user, 28 December 2026: from a project on GitHub "in the meantime"), because gnu.org couldn't be reached.
  They are glibc's, a project of the FSF, from one fixed commit (`via` in the index), with the same words as Ubuntu's copies. GCC's are older: they still
  have the FSF's postal address. `known.py write GPL-2.0 LGPL-2.1` compares them with gnu.org and removes `via`.
- MIT, BSD, ISC and zlib have only a web page. The text is taken out of it, with a mark where the year and the name go.
- The names are those of SPDX. "GPL-3.0" alone is refused, because only the author can say if later versions are allowed.
- With `agree = false` the builder makes an ordinary page and an entry behind "Licences...". The runtime didn't have to change.
- LGPL 3 consists of additions to GPL 3, so both texts are shown.
- Curly quotation marks become straight ones, as in every text: ISO 8859-1 doesn't have them.
- A test compares every word on the page and in the installed file with the original.
- Tried on QEMU with the longest text (LGPL 3 and GPL 3): scrolled to the last line, with and without agreeing, "Licences...", `LICENCES`,
  and the installed file, which has every word and goes away when uninstalling.
- `builder/src/known.rs` says which licence asks for what. The window only shows it.

## Problem report

When an installation has failed, everything is put back first. Then a text file `RAM:<drawer>-problem.txt` is written for
the user to send to the author: the package, the error, the drawer and its disk, memory, versions of the main libraries,
and the last lines of what was done. Neither the answers given on the pages nor the messages of the
package's script are in it. Nothing is sent by Alpaca itself.

## Finding missing files

`alpaca check` builds a list from the first three of these sources, and says what needs each file. The fourth needs an Amiga:

| Source | Finds | How sure |
|---|---|---|
| The program's list of shared objects | `.so` files | Certain |
| Names in the program's text | Libraries, classes, gadgets, devices, datatypes | Only a hint |
| What each found `.so` needs itself | More `.so` files | Certain |
| A test run on a clean Amiga | What the program really opened, plug-ins and data included | Only what that run used |

For each one the developer chooses: **include** it, **require** it, or **ignore** it with a reason. Files that come with
AmigaOS are left out, using a list made from two installation CDs. The build stops while a certain one is undecided. Hints
only show in `alpaca check`, because a program may name a library that it can do without.

`alpaca check` also reports a missing `$VER`, a missing licence, and debug information left in a program.

**The test run.** `AlpacaTrace` is a separate Amiga program, never part of an installer. It replaces the functions that open
things (Open, FOpen, Lock, LoadSeg, OpenLibrary, OpenDevice, OpenClass, DLOpen) while one command runs, and writes down
what processes ask for that weren't there before. So it sees programs that the command starts, but also anything else
that starts meanwhile. Those lines carry the program's name, and `alpaca check` shows it, because a program that Workbench
started for yours looks the same. With `WATCH` it notes every process that begins after it, with its ID. The builder compares its file with the package. Proved with a program whose opens we know
(`runtime/tests/opens.c`), also when that program is stopped or crashes. After a crash in
the middle of an open, the file is complete, but AlpacaTrace stays in memory until a restart. It doesn't see:

- what a library opens for itself while AmigaOS loads it, because another process does that,
- a library, device or class that was in memory already is seen by its name only, not which file it came from. So the
  Amiga should be freshly started,
- 68k programs, which weren't tried.

The comparison takes every file on the system disk that isn't a library or the like for AmigaOS's own. So a font or a tool
that you once added there isn't reported. Hence the clean Amiga.

A name that failed in one place and worked in another isn't reported. Nor are variables, icons, translations, and what
the program wrote itself.

## Version 1.1

**In:** the pages above, languages, styled text and pictures, component choice, dry run, files and drawers, icons, assigns,
variables, startup lines, small text files, running programs, scripts, all the safety steps, update, uninstall, installing
from the Shell without questions, problem report, command-line builder and checker.

**Added since:** the test run that finds missing files, repair and checking, starter templates, licences in the installer,
lines in the other startup files, the script for AmiUpdate,
files that belong to others, Kickstart modules, the "Installed with Alpaca" window, a program in several installers, catalogs.

**Next** (the user, 27 December 2026): what was missing when the graphics drivers were packaged, see "Next steps" below. After
that, the graphics drivers' package gets what had to be left out.

**Later:** links between files, themes, sound, passwords, signing, online updates, OS4Depot output, automatic install tests.

**Not planned:** encrypted packages.

## Stages

Each stage ends with something that runs, tested on QEMU.

| Stage | Result |
|---|---|
| 1 | The builder makes a file that unpacks to a drawer, with correct bits and checks. Compression is chosen, our own Lua is built, and a file over 2 GB is tried |
| 2 | Journal, undo, crash recovery, record and uninstall, all from the Shell |
| 3 | Pages: text, licence, components, drawer, ready, progress, finish |
| 4 | Scripts, own forms, languages, assigns, startup and the other actions |
| 5 | `alpaca check`, and the `.lha` |
| 6 | Real Amigas, documentation, first public version |

Undo comes before the pages because everything else depends on it. In stage 2 we also cut the machine's power half
way through installing, on purpose, many times.

## Next steps

Planned on 27 December 2026. Each step ends with its own test, German texts and documentation. Steps 2 to 4 change the journal or the
record, so the whole crash series and the power cuts run once after step 4, and again after step 6.

| Step | What | How |
|---|---|---|
| 1 (done) | Open a document from the last page, with a link in its text (the user's idea, instead of a button). AlpacaTrace names the current drawer when a file with a short name isn't found | Workbench's `OpenWorkbenchObjectA()`, which does what a double-click does. It must also work when the page has only **Restart now** |
| 2 (done) | Entries in texts that belong to others: the Workbench context menu (`contextmenus.cfg`) and AmiDock (`AmiDock.amiga.com.xml`) | One function for both, below |
| 3 (done) | The user chooses if replaced files are kept, and where. Also the drawer of a component, for example an SDK | On another volume the file is copied and compared before the old one goes. The copies keep their path, so equal names don't meet. The record has the place |
| 4 (done) | A log of the installation, and a plain list of old and new setting names (no script needed) | The log is written as the changes are made, and stays after a failure |
| 5 (done) | Try out downloading, before it is designed | What we found is below, "Downloading" |
| 6 (done) | Download a missing file | Only when the user agrees. The package has the address and the archive's SHA-256; anything else is refused. The file then goes through the plan like the others. Without a network, the page for missing files stays as it is |
| 7 (done) | The graphics drivers' package again | The context menu, GPUDocky, the introduction's link, MiniGL 2.24, the choices for backups and the SDK, the log, and a text for virtio-gpu. It needed four more things: `alpaca.need()`, `alpaca.backup()`, `optional = true`, and `replace = "never"` in a component's drawer. Tested on QEMU, and as an update on the X5000 with version 1.3 |

Added after that, in version 1.3 (the user, 27 December 2026): programs for web addresses (`[[url]]`), and taking over a drawer that was
installed without Alpaca.

**Entries in other programs' texts (step 2):**

- The record has the entry itself, not the old text. Uninstalling takes out only our entry, because the user may have changed the
  menu or the dock since. An entry the user changed stays.
- An entry that is there already, also from another installer, is left alone and isn't ours.
- `ENVARC:` and `ENV:` are both changed. An unknown layout is left alone, and the user is told.
- A running AmiDock is told only after the decision that the installation is complete, so undoing never has to take it back.

**Downloading (steps 5 and 6):**

- `libcurl.a` with OpenSSL linked in (the user's idea), instead of AmiSSL. With AmiSSL 5.27 and the SDK's headers our own test crashed inside
  `SSL_CTX_new()`; with libcurl everything worked the first time, and no AmiSSL has to be installed.
- It is a program of its own, `alpaca-fetch` (7.3 MB, 2 MB packed), and only packages with a download contain it. A crash or a
  hang in it doesn't take the installer along: the runtime sees that there is no sign of life for a minute.
- **The checksum decides, not the certificate.** With a wrong clock, OpenSSL refuses every server ("not yet valid"), and old
  systems have old certificates. The package has the SHA-256 and the size, so a false server can't bring in anything. Someone
  on the way could see which file is downloaded, and nothing more.
- Tried against `tests/server.py`: redirects, chunks, a loop, 404, half a file, a file that is too large, another file, a
  server that hangs, no server, no such name, Cancel at any time. And once from OS4Depot, which redirects to a mirror.
- Downloads go to `RAM:Alpaca-downloads`, or to `SYS:Alpaca/downloads` when memory is short. The next Alpaca deletes what a crash left.
- **Why not on the disk:** AmigaOS can freeze when files are written and deleted often on a system disk that is nearly full. The program that
  writes then loops inside SmartFilesystem and holds its lock. It also happened on a new test machine with nothing but AmigaOS's own `Copy`
  and `Delete` (1 GB, 95% full, after fewer than 60 to 150 rounds). On a disk with room it never did. Alpaca can't prevent
  that, but it writes as little to `SYS:` as it can.

**Old installations:** the new version has to read the records and journals that today's version wrote. The graphics drivers on the
X5000 have such a record, so updating from it is one of the tests.

**Not part of Alpaca:** a text for virtio-gpu needs only `alpaca.cards()` in the package's script. The debug archives are packages of
their own.

## Rules

- **Clean room.** For how today's Installer behaves, use only `RE_Work\clean`, never the decompiled code beside it.
- Test data comes from small packages we make ourselves. The packages in live tester rounds are not touched.
- Alpaca's own versions are major.minor and start at 1.1. A package can have any major.minor version, also 0.159 for a beta.
- The runtime sets its own stack size, since the Shell, Workbench and a file without an icon may each give a different one.
- Every installer contains Alpaca, Lua and the unpacking code, so the runtime can show their licence notices. The
  repository lists them in `THIRD-PARTY-NOTICES.md`.

## Risks

- **A1222.** Its processor lacks the normal floating-point unit, and Lua uses floating point. One runtime for all machines
  is untested there, and our other A1222 builds use GCC 6 or our own GCC 7.5 (`SDK-Review\REVIEW.md`). We ask those
  projects, and need a tester, before we promise it.
- **Workbench without an icon.** The bare file works, but not as neatly. The `.lha` avoids this.
- **Size.** The runtime is part of every installer. The two experiments were 330 KB and 276 KB, so we aim for under 1 MB.

## The program with a window (started 28 December 2026)

The user approved the name "Alpaca Studio" and wants it to look like a ReAction program (2026-12-28): `studio/src/react.rs` draws the window's frame, gadgets, lists and requesters itself, with sizes and colours measured from pictures of AmigaOS 4 and no graphics taken from it. The user's decisions: Windows first, a native AmigaOS 4
version later (and Linux or macOS if wanted); a list of sections, the settings, and the installer's page beside them; forms for
the common settings first; a program of its own beside `alpaca.exe`. It also unpacks installers, for people without an Amiga.

- **Everything that isn't drawing is in the builder's library** (`edit`, `unpack`, `preview`, `new`, `write`), so that the
  AmigaOS version only needs another window. `studio/src/project.rs` has no window in it either.
- **The settings file is the only copy.** A form changes one value in the text of `alpaca.toml`, and everything is read from the
  text again. Comments, order and settings without a form stay as they are. "All settings" is the text itself.
- Undo goes through the settings and the pages' texts in the order in which they were changed.
- **Nothing is written before Save**, Check or Make. A file that another program changed meanwhile is never replaced without a
  question.
- **The preview** comes from the same code that packs the pages, drawn with the sizes measured on pictures of AmigaOS 4.1. It
  shows what an Amiga without the required files shows. A user's Amiga can have other fonts and colours: it is only nearly right.
- Files are looked for in a thread, 0.3 seconds after the last key, and checking, building and unpacking run in threads too.
- Its tests press the real buttons without a screen: `cargo test -p alpaca-studio`. With `STUDIO_PICTURES=<folder>` they also
  write pictures, and `ALPACA_PACKAGES=<file;file>` adds packages, which are only read.

- **Levels and cases** (`builder/src/flow.rs`, asked for by the user on 2026-12-28): a level is a page of the installer, and its
  cases are everything that can happen there, for this package only. The arrows under the preview go through them, and the
  decision tree draws them, level 1 at the top. It follows `make_steps()`, `walk()` and `plan()` in `runtime/src/window.c`: a new
  decision there belongs in it too, and so do the rules in `restart.c`. For a script it looks at the text for `alpaca.stop`, `skip` and `restart`.
  Left out: failures before the first page such as an unreadable record, and a download that fails (a message, and the same page again).
- **Instructions for doing it by hand** (`[package] instructions`, `builder/src/instructions.rs`): written from the settings when
  building, for installing and removing. People get them when they unpack the installer.
- **The identifier's first part** is remembered in `%APPDATA%\Alpaca Studio\studio.toml`, so that it is written only once.
- **Menus** in a line under the title, because Windows has no menu bar at the top of the screen. What each does is in one place, also for the keys.

- **Every setting has a form** since 2026-12-28 (`forms.rs`, `system.rs`, `words.rs`). A test compares `settings.rs` with the fields
  that are really drawn, so a new setting without one is found. Values that belong together, such as a
  download's address, size and checksum, come and go in one step. Size and checksum are read from a file that the user downloaded:
  Studio itself never uses the network. Translations are changed in a table, and the preview shows them before they are saved.
- **Batch** (the user's wish, 2026-12-28) adds one or more folders with everything in them, as `folder/**`.
- **On an Amiga** (2026-12-28, QEMU, `tests/studio.py`): packages made only with the forms were installed, updated and uninstalled from
  the Shell, with an addon, a download and a batch of 300 files; 40 checks, none wrong. The window was only opened in German.
  It showed that a second entry for the same program in the menu, AmiDock or a protocol never appears. The builder refuses that now.

- **Undo in every section** (the user's wish, 2026-12-28): what changes while one picture of the window is made is one step, in
  whatever files, so a form needs nothing of its own for it (`Project::begin`, `end`). A step remembers what the window showed, and
  Undo goes back there, except in "All settings". A pause of a second ends a step of typing. The keys are taken before a text field
  sees them, because it only knows about itself.
- **Changing the tree** (2026-12-28; the user chose "a click selects"): `flow.rs` says for each level whether it moves, and for each
  case which setting it comes from, so an AmigaOS version can have the same. Only the package's own pages have an order. The
  runtime decides about all others, and about every case, so those have no place that could be changed: "Edit" opens their setting.

- **Templates and history** (the user's wish, 2026-12-28): `Templates` is in the program's own folder, as `PROGDIR:Templates` will be on
  the Amiga, or in Studio's settings folder if nothing can be written there. A template is copied and never opened itself, so it
  can't be spoiled by mistake. "Save as template" copies the whole package folder, so files outside it get their complete paths. "Open" starts in the program's folder.
- **Versions** (the user's wish, 2026-12-28): major.minor, where minor is the number of commits, from `builder/version.rs` and
  `runtime/Makefile`. Uncommitted changes count as the next commit. 1.5 was the last version with a number of its own; the first with
  a new one is 1.94, which is higher, so shared copies in `SYS:Alpaca` are still replaced by newer ones (tried on QEMU both ways: 1.94 replaces 1.5, and
  1.5 leaves 1.94 alone).
- **Icon** (the user's choice, 2026-12-28): the alpaca in the box, `studio/art/make.py`. `studio/build.rs` puts it and the version
  into the program without a resource compiler.
- **About** (the user's wish, 2026-12-28, after an old copy was mistaken for the new one twice): `studio/build.rs` puts the time and
  the commit into the program. The licences are LICENCES-STUDIO.txt, from `builder/licences.py`, which stops if a part has no text.

**The AmigaOS 4 versions** are planned in [AMIGA.md](AMIGA.md).

**With them** (the user's idea, 2026-12-28): Alpaca and Studio get an installer made with Alpaca, and that package
becomes one of the templates.

**Still missing:** before anyone else gets it: Rust's standard library is listed with the Apache licence only, and the
toolchain's `share/doc/rust/COPYRIGHT-library.html` names the other parts in it.
