# Tests

`cargo test --release` tests the builder on Windows. The rest needs AmigaOS 4 machines from DevHub, booked, with a volume
`Test:`. `<T>` is a temporary folder.

| Test | What it proves | How |
|---|---|---|
| `sample.py`, `sample.txt` | Bits, dates, names, damaged installers, updating | `sample.py <T>/sample <alpaca.exe> <luatest>`; the installers go to `Test:s`, and those of `undo.py` to `Test:u` |
| `actions.py`, `actions.txt`, `script.txt` | Shared files, assigns, startup lines, variables, forms, scripts, languages | `actions.py <T>/actions <alpaca.exe>`; the files go to `Test:a` |
| `repair.txt` | Repairing, `VERIFY`, licences, templates | the installers of `undo.py` go to `Test:u`, those of `sample.py` to `Test:s`, that of `alpaca new <T>/Full full` to `Test:r/full` |
| `settings.txt` | Keeping, copying, removing and converting what is the user's | `v1`, `v2`, `user` and `treesum` of `undo.py` go to `Test:u` |
| `parts.py`, `parts.txt` | A program and two packs in one drawer, an empty drawer, three numbers in a version | `parts.py <T>/parts <alpaca.exe>`; the files go to `Test:p` |
| `amiupdate.py` | The archive for AmiUpdate, unpacked and run as AmiUpdate does it. AmiUpdate itself isn't used | `amiupdate.py <T>/amiupdate <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `edits.py` | What a script did to files of others, and what uninstalling takes back | `edits.py <T>/edits <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `startfiles.py` | Lines in `S:Startup-Sequence` and `S:Network-Startup`: agreeing, refusing, a missing place, updates, uninstalling, and a start with them. Needs a restore point | `startfiles.py <T>/startfiles <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `restart.py`, `restart.txt` | When a restart is needed, and which. The test runtime only says so; `real-warm` and `real-cold` do it | `restart.py <T>/restart <alpaca.exe>`; the files go to `Test:q`. A cold restart hangs QEMU. `uselib hold` crashes in CloseLibrary() when the file of its library was replaced meanwhile, also with a plain Copy and without Alpaca, so its crash window stays open: press Kill (`devhub close-crash <machine>`) and restart the machine before a test with windows |
| `others.py`, `others.txt` | Rules for files that are there already, backups, a fixed place, and scripts that edit, copy and remove | `others.py <T>/others <alpaca.exe> <test runtime>`; the files go to `Test:o` |
| `language.py`, `language.txt` | Catalogs, wrong ones too, other character sets, and the order of the preferred languages | `language.py <T>/l <ENVARC:Sys/locale.prefs of the machine> <catalogs/Alpaca.cd>`; see the start of `language.txt`. AmigaOS keeps catalogs in memory, so restart the machine before a second run |
| `shared.py` | What uninstalling does with files in `C:` and `LIBS:`: the Shell, the questions in the window, and a failure at every step | It does everything itself; see its start |
| `special.py` | The question before files go to special drawers such as `C:`, in the Shell and in the window | `special.py <T>/special <alpaca.exe> <runtime> <machine>`; it does everything itself |
| `drawer.py` | Packages with nothing outside the drawer: no uninstaller, a moved or deleted drawer, and updates from and to a version with one | `drawer.py <T>/drawer <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `uninstall.py` | Remove, ask or keep, with numbers in the Shell, updates that no longer have a thing, and what Alpaca did not install | `uninstall.py <T>/un <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `choices.py` | A component's own drawer, and replaced files beside the new ones, in a drawer or not kept | It does everything itself; see its start |
| `log.py` | The log, also after a failure and a crash, and new names for settings | It does everything itself; see its start. `runtime/tests/names.c` tests the names on the PC |
| `download.py`, `download_window.py` | Missing files that are downloaded, with every mistake a server can make | They do everything themselves, `download.py` first; this PC is the server (`server.py`), so only for emulated machines |
| `entries.py` | Entries in the context menu and in AmiDock, with the machine's real settings | It does everything itself; see its start. `runtime/tests/entries.c` tests the texts on the PC |
| `links.py` | Programs for web addresses, started by AmigaOS itself, and taking over a drawer that was installed without Alpaca | It does everything itself; see its start |
| `studio.py` | Installers made only with the forms of Alpaca Studio: every form has its effect, also in an update and an addon | `studio.py <T>/studio <alpaca.exe> <machine>`; it does everything itself, see its start |
| `whole.py` | Uninstalling with the whole drawer: what the user is told, `AGREE`, `KEEPDRAWER`, links, failures, what is never deleted, awkward files, and an installation by an older Alpaca | It does everything itself; see its start |
| `earlier.py` | Unpacking (`EXTRACT`), updating an installation that was made without Alpaca, a moved drawer, and programs that are running | It does everything itself; see its start |
| `both.py` | alpaca for AmigaOS makes the same installers as alpaca for Windows, byte for byte, and behaves in the Shell | `both.py <T>/both <alpaca.exe> <alpaca for AmigaOS> <machine>`, both of the same version (`amiga/README.md`) |
| `studio_amiga.py` | Alpaca Studio on an Amiga, with mouse and keys: opening, templates, building the same bytes as on Windows, ending, and how fast it shows a click | `studio_amiga.py <T>/window <alpaca.exe> <AlpacaStudio for AmigaOS> <machine>`; see its start |
| `trace.txt` | What AlpacaTrace sees and what it can't | `AlpacaTrace`, `opens` and its `.so` files from `build/runtime` go to `Test:tr`; see the start of `runtime/tests/opens.c` |
| `window.py` | Installing and uninstalling with mouse and keys | `window.py <machine> <installer of examples/weather> [<folder for pictures>]` |
| `question.py` | Alpaca's question window on small screens: rows of buttons, keys, a long text, and each button of the question before uninstalling | `question.py <T>/question <alpaca.exe> <runtime> <machine>`; see its start for the two helper programs |
| `lastone.py` | `SYS:Alpaca` goes with the last program that is uninstalled, from the Shell and from the window, and stays if anything is in it | `lastone.py <T>/last <alpaca.exe> <test runtime> <machine>`; it does everything itself |
| `undo.py`, `crash.py` | A failure or crash at every step, and again while undoing | `undo.py make <T>/undo ...`, then `crash.py <T>/undo <machine>...` |
| `cut.py` | Cutting the power | after `crash.py`, on a QEMU machine: see the start of the file |
| `big.py`, `big.txt` | An installer over 2 GB | see the start of the file |

Start from a clean machine: an interrupted installation from an earlier power cut makes `startup as before` and `drawer with an assign is undone` go wrong.
If `download.py` was stopped, delete `ENV:ALPACA#?` before the next run. It takes about 6 minutes.

`expect.py <script> <output>` counts the checks of a `.txt` script.

After a change to `journal.c` or `install.c`, all of them have to run again. The cuts that matter most:

    cut.py ... control install:before install:decision update:5:Test update:before update:decision \
               uninstall:before uninstall:decision remove:before repair:before repair:decision noflush:before noflush:decision \
               random:100 random:300 random:400 random:500 random:600 random:700

The two `noflush` cuts have to go wrong. `noflush:before` comes out right now and then, probably as SFS sometimes writes its buffers by itself; repeat it.

A crash alone isn't enough: only a restart runs `S:User-Startup`, and `update:before` once found a fault that way.

**On a real Amiga** the volume `Test:` may be something else: on the X5000 it is the system disk (`TEST:`). Make copies of the
`.txt` scripts with a drawer of your own in place of `Test:`, leave out the crash part of `sample.txt`, and compare
`S:User-Startup` with a copy on the PC afterwards. Look for leftovers with one `List` for each path: with several, it stops at the first that is missing.
