# Alpaca

Alpaca makes installers for AmigaOS 4. You describe your program in a text file, and Alpaca turns it into one compressed
program that installs it. The user needs nothing else.

> **Status:** early development, stage 3 of 6. Installers have a window with pages, and also work from the Shell: they
> install, update, undo and uninstall. It hasn't been tried on a real Amiga. Don't use it for a release.

The plan is in [docs/DESIGN.md](docs/DESIGN.md) and the file format in [docs/FORMAT.md](docs/FORMAT.md).
How changes are undone is in [docs/JOURNAL.md](docs/JOURNAL.md).

## Using it

On Windows, in a folder with an `alpaca.toml`:

    alpaca build

```toml
[package]
id = "org.example.mygame"
name = "MyGame"
version = "1.1"
drawer = "MyGame"
date = 2026-12-26            # optional: gives every file this date, so that builds are repeatable

[[component]]
id = "game"
name = "Game files"
files = [
  { from = "build/*" },
  { from = "music/**", to = "{drawer}/music" },
  { from = "scripts/start", protect = "srwed", comment = "Starts the game" },
]
```

Pages, pictures and a choice of components are optional. [examples/pages](examples/pages/alpaca.toml) has all of them.
Page texts are Markdown (`.md`: headings, bold, italic, lists, links, PNG pictures) or plain text.

`*` matches files in one folder, and `**` goes into folders too. Without `protect`, programs can be executed, AmigaDOS
scripts (they begin with `.KEY` or `.BRA`, or their name ends in `.script`) get the script bit, and everything else can be
read, written and deleted.

On AmigaOS 4.1 Final Edition Update 3 or newer, start the installer from Workbench, or without arguments from the Shell,
to get the window. With arguments it works in the Shell:

    MyGame-1.1-Install TO Work:MyGame          install
    MyGame-1.1-Install TO Work:MyGame COMPONENTS game,music      or COMPONENTS all
    MyGame-1.2-Install QUIET                   update it where it is; add OLDER to go back to an older version
    MyGame-1.2-Install DRYRUN                  show what would change
    MyGame-1.2-Install LIST                    show the files
    MyGame-1.2-Install CHECK                   check the installer itself
    SYS:Alpaca/Alpaca INSTALLED                show what Alpaca installed
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame

- If anything goes wrong, or you press Ctrl-C, everything is put back as it was. After a crash or a power cut, the next
  start of any Alpaca installer does that.
- A file that was there before and isn't part of an earlier version is never replaced: the installer stops.
- A file you changed is kept, both when updating and when uninstalling.

## Building

Needs Docker and Rust. In PowerShell:

    docker run --rm -v "${PWD}:/w" -w /w/runtime walkero/amigagccondocker:os4-gcc15-3.7.0 make
    cargo build --release
    cargo test --release

The first command builds the Amiga side, which the second puts inside `target\release\alpaca.exe`.

`tests/` holds the tests that run on an Amiga: `sample.py` makes an awkward package and damaged copies of it, and
`sample.txt` installs them. `undo.py` makes an installer fail and crash at every step. `big.py` and `big.txt` do the same for an installer over 2 GB.

## Licence

MIT, see [LICENSE](LICENSE). Other people's code is listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
