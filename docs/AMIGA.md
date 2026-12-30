# The AmigaOS 4 versions of alpaca and Alpaca Studio

Plan of 29 December 2026, after the user approved the Windows versions (1.96). How to build is in `amiga/README.md`.

## What the trial showed

On QEMU's AmigaOne with clib4.library 2.6, with the sources of 1.96 (this trial isn't in the repository):

| Question | Result |
|---|---|
| Does the builder compile? | Yes, without a change to its source. Only the crate `libc` has to be the Amiga one |
| Does it make the same installer? | Yes, `examples/weather` is byte for byte the one from Windows. Only this package was tried |
| Does Studio compile? | Yes, with stand-ins for the window and the file requesters, and one 64-bit counter made smaller |
| Does it draw correctly? | Yes: the start page and an open package with its preview |
| Is it fast enough? | Its own work is about 20 to 60 ms for each picture. Filling all of a 1400 x 800 window took 140 ms for the start page and 500 to 750 ms with a preview, with a simple renderer |

Not tried: a real window, mouse and keyboard, a real Amiga, screens with 256 colours, large packages, how much memory it needs.

## Decisions

The user decided all three on 29 December 2026.

1. **Studio's window:** a real AmigaOS window with its border, its menus and AmigaOS's own file requesters; what is
   inside is drawn by Studio, as on Windows. One program then serves both systems, and all window tests count for both. It looks
   like ReAction but doesn't follow the user's GUI preferences. Not chosen: a second interface made of ReAction gadgets:
   about 2,500 lines written again, every later change made twice, and preview and tree still have to be drawn by us.
2. **clib4:** Rust's standard library needs clib4.library, 2.6 or newer. So `alpaca` and Studio need it on the developer's Amiga.
   **Finished installers don't change:** they still need nothing.
3. **The Rust toolchain:** the two changes in its standard library are made here, on a branch of their own in the user's Rust fork.

## Stages

1. **The toolchain.** In Rust's standard library: closing a directory must not ask for a descriptor that clib4 doesn't have
   (`DirStream`), and `RAM:x` is a complete path (`std::path::absolute` puts the current directory before it). Link with the SDK
   of clib4 2.6: with the older one, a program without an error stream can't start threads, and `unlinkat` is missing.
   A build script, and the versions of all parts written down.
   *Done on 29 December 2026. `unlinkat` and four other functions are missing in clib4 2.6 too, so Rust now does without them.*
2. **`alpaca` for the Shell.** Paths with volumes and assigns; names in the Amiga's character set; `$VER:` and `$STACK:`; Ctrl-C. Proof: the
   builder's tests, and every example and template gives the same bytes on both systems.
   *Built on 29 December 2026, and `tests/both.py` passes on QEMU: the templates, the examples and a package with accents give the same
   bytes. Not yet: the builder's own tests on the Amiga, the X5000, and an `alpaca.toml` that an Amiga editor saved in ISO 8859-1 (it is refused,
   because the file has to be UTF-8).*
3. **Studio's window.** An AmigaOS window that gives mouse, keys, size, the menus and dropped files to Studio and shows its picture. File
   requesters from asl.library. Clipboard. Screens with 256 colours. Iconify.
   *Done on 29 December 2026, tried by hand on QEMU: menus and their keys, requesters, copy and paste, undo, dropped files, the wheel, iconify,
   the question about unsaved changes, 256 colours, and an installer built there. The same started from Workbench. It ends with nothing left open, also after Ctrl-C.
   Tried on 30 December 2026: accents typed with a dead key (events with the two keys before, sent through input.device; NotePad gets the same letters),
   the History submenu, and a fault while a file requester is open, in the main program and in a thread.*
4. **Speed.** Draw only what has changed, and nothing while nothing happens. Measured on the X5000. Goal: a click or a key shows its
   result within 100 ms. This is the largest risk, so a simple version of it comes together with stage 3, before the details.
   *Done: the X5000 (clib4 2.6, a 1920 x 1080 screen) shows every one of 40 presses of the mouse within 92 ms, half of them within 5 ms. The first
   picture takes 48 ms and opening a small package 117 ms. Only that small example was measured.
   On QEMU, 29 December 2026, started from Workbench: 0.6 seconds for the first picture; of 40 presses of the mouse half were shown within 18 ms and
   the slowest took 214 ms (the first visit of a page).*
5. **What only the Amiga can do.** Start the finished installer from Studio; open a drawer in Workbench; `PROGDIR:Templates`; settings in `ENVARC:`;
   fonts and `LOCALE:` as they belong.
   *Done: "Start it" and "Open its folder" after a build, the settings in `ENVARC:AlpacaStudio`, `Templates` beside the program, its own icon
   from its installer, and long jobs at priority -3, so that the rest of the Amiga goes on. Since 30 December 2026 Studio has the font and the
   size of the user's screen (`window/src/font.rs`). Its own DejaVu Sans is used in that size if the font has no file that can be read, such as Topaz
   or a Type 1 font. The preview keeps the usual font. Studio's texts are only in English, on both systems, so there is nothing for `LOCALE:` yet.*
6. **Tests.** Studio's window tests on both systems, the 40 checks of `tests/studio.py`, QEMU and the X5000.
   *`tests/studio_amiga.py` uses Studio with mouse and keys and compares what it builds with Windows. The window tests themselves need a part of
   egui that isn't there on AmigaOS, so they run on Windows only, and one of them draws with the Amiga's renderer. `tests/studio.py` tests
   the installers: those are the same bytes on both systems, so it needn't run twice.*
7. **Their own installer**, made with Alpaca: both programs, their documents, clib4.library as a requirement. Then it becomes a template (the user's idea).
   *Done: `Installers/alpaca-studio/alpaca`, with its own test, and the template `suite`. Released with 1.129. From the next version the archive also has the Windows version, as a .zip beside the installer.*

After stage 2 and after stage 4 there is something to try, and the user decides whether it goes on.
