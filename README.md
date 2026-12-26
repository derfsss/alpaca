# Alpaca

Alpaca makes installers for AmigaOS 4. You describe your program in a text file, and Alpaca turns it into one compressed
program that installs it. The user needs nothing else.

> **Status:** early development, stage 1 of 6. Installers unpack a program into a drawer from the Shell, with the right
> protection bits, dates and comments. There are no windows, no undo and no uninstall yet. Don't use it for a release.

The plan is in [docs/DESIGN.md](docs/DESIGN.md) and the file format in [docs/FORMAT.md](docs/FORMAT.md).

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

`*` matches files in one folder, and `**` goes into folders too. Without `protect`, programs can be executed, AmigaDOS
scripts (they begin with `.KEY` or `.BRA`, or their name ends in `.script`) get the script bit, and everything else can be
read, written and deleted.

On AmigaOS 4.1 Final Edition Update 3 or newer:

    MyGame-1.1-Install TO Work:MyGame
    MyGame-1.1-Install LIST
    MyGame-1.1-Install CHECK

It never replaces a file that is already there.

## Building

Needs Docker and Rust. In PowerShell:

    docker run --rm -v "${PWD}:/w" -w /w/runtime walkero/amigagccondocker:os4-gcc15-3.7.0 make
    cargo build --release
    cargo test --release

The first command builds the Amiga side, which the second puts inside `target\release\alpaca.exe`.

`tests/` holds the tests that run on an Amiga: `sample.py` makes an awkward package and damaged copies of it, and
`sample.txt` installs them. `big.py` and `big.txt` do the same for an installer over 2 GB.

## Licence

MIT, see [LICENSE](LICENSE). Other people's code is listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
