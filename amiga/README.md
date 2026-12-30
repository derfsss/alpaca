# Building alpaca for AmigaOS 4

It needs Linux or WSL with Docker, rustup with a nightly toolchain (for cargo), and `rsync`.

All sources are public. The Docker image with gcc isn't: use your own with gcc 15 for AmigaOS 4 and any clib4, and give its name to
`sdk-image.sh` below. The Windows programs, and the installers that they build, need nothing of this.

0. `amiga/sdk-image.sh <clib4.lha> [<your image>]`, once: it makes the image `alpaca-os4:clib4-os4depot-2.6`, with the clib4 SDK of the
   archive on OS4Depot (development/library/misc/clib4.lha). Parts of clib4 are linked into each program and write into the library's
   data, so the SDK has to be from the same release as the library that users have. `build.sh` checks it.
1. `amiga/toolchain.sh <Rust fork>`: once, and after a change in the fork. It becomes the rustup toolchain `amigaos-alpaca`.
2. The runtime: see the main README.
3. `python release.py --amiga` on Windows builds the programs of both systems from a clean tree into `releases/<version>`. By hand:
   `ALPACA_VERSION=1.98 ALPACA_DATE=29.12.2026 amiga/build.sh <folder>` writes `alpaca`, `AlpacaStudio` and `probe` there. It takes
   the crate `amigaos4` from beside this repository, or from `AMIGAOS4_CRATE`.
4. On an Amiga, `probe` prints a line for each thing that Alpaca needs from Rust's standard library. Then, on Windows,
   `tests/both.py` compares all installers of both systems.

The program needs clib4.library 2.6 or newer. Finished installers need nothing. clib4's own start code ends a program without a word if the
library is missing. So `start/start.c` runs before it: it opens the library itself, and otherwise says what is missing, in the Shell or in a
requester. `build.sh` joins the two, and stops if the SDK's clib4 is another version than the text says.

| Part | Version |
|---|---|
| Rust | the fork [derfsss/rust](https://github.com/derfsss/rust/tree/amigaos-port), branch `amigaos-port` (2c7ab70af2), which is the one of AmigaLabs (e4c914f72a) with two more commits |
| Crate amigaos4 | [derfsss/rust-amigaos4-crate](https://github.com/derfsss/rust-amigaos4-crate), 3a9b015 |
| Crate libc | [AmigaLabs/libc](https://github.com/AmigaLabs/libc), 4982c2d, under the version number that Cargo.lock asks for |
| gcc and SDK | gcc 15.3.0 with the SDK of clib4 2.6 (28.12.2026) from OS4Depot, Docker image `alpaca-os4:clib4-os4depot-2.6` |

Studio's own source is the same on all systems. In place of two crates it gets a folder from here:

- `window` for `eframe`: the window with the user's font (`font.rs`), with AmigaOS's border and menus, mouse, keys, clipboard, dropped files, iconify, and a renderer that
  draws only what has changed (`paint.rs`, which is also tested on Windows). With `SetEnv STUDIO_TIMES RAM:times` Studio writes there how long each picture took.
  Rust ends a program that fails at once here, without cleaning up. So `window` closes the window itself and shows the reason: a window
  that stays has a title in memory that is gone, and the next program that lists the windows crashes. To see it, build with `STUDIO_FAILS=1`:
  then About fails in the main program, and each background job in its thread. A file `T:fail1` makes the main program fail at any time,
  also while a file requester is open, and `T:fail2` a thread.
- `requesters` for `rfd`: the file requesters of asl.library.

The two commits in Rust's standard library:

- "RAM:x" is a complete path, and `RAM:` is its volume (`Prefix::Volume`, like a drive on Windows).
- clib4 has no `dirfd` for a directory that is read, and no `unlinkat`, `renameat`, `linkat`, `mkdirat` and `chroot`. Rust uses
  what it has for such systems. Without this a program ended after reading a directory.

Names on AmigaOS are ISO 8859-1 and everything in Alpaca is UTF-8. `builder/src/os.rs` is the only place that converts, so use its `at()`
in place of `join()` for a name from a text, and its `show()` in place of `display()`.
