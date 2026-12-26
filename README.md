# Alpaca

Alpaca makes installers for AmigaOS 4. You describe your program in a text file, and Alpaca turns it into one compressed
program that installs it. The user needs nothing else.

> **Status:** early development. It is tested on QEMU, and installing and uninstalling also on an X5000. Don't use it for
> a release.

The plan is in [docs/DESIGN.md](docs/DESIGN.md) and the file format in [docs/FORMAT.md](docs/FORMAT.md).
How changes are undone is in [docs/JOURNAL.md](docs/JOURNAL.md), and scripts are in [docs/SCRIPTS.md](docs/SCRIPTS.md).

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

Everything else is optional:

| To have this | Write | Example |
|---|---|---|
| Pages with styled text, pictures and a licence | `[[page]]`, `[look]` | [pages](examples/pages/alpaca.toml) |
| A choice of components | more `[[component]]` | [pages](examples/pages/alpaca.toml) |
| Your own questions | `[[page]]` with `type = "form"` | [weather](examples/weather/alpaca.toml) |
| Other languages | `[[language]]` | [weather](examples/weather/alpaca.toml) |
| Icons, and one that uninstalls | `[[icon]]` | [weather](examples/weather/alpaca.toml) |
| An `.lha` with the installer and its icon | `[output]` | [weather](examples/weather/alpaca.toml) |
| Assigns, startup lines, variables, small text files, commands | `[[assign]]`, `[[startup]]`, `[[variable]]`, `[[write]]`, `[[run]]` | [weather](examples/weather/alpaca.toml) |
| A library or memory that the user must have | `[[requires]]` | [weather](examples/weather/alpaca.toml) |
| Decisions in Lua | `[scripts]` | [weather](examples/weather/alpaca.toml) |

Page texts are Markdown (`.md`: headings, bold, italic, lists, links, PNG pictures) or plain text. A file can also go to a
system place, with for example `to = "LIBS:"`. It replaces only an older version, and stays when the program is uninstalled.

Alpaca's own words are there in English and German. For another language, put them in your `texts` file with your own:
every line of [de.toml](builder/texts/de.toml) can be translated there, and what you leave out stays English. Page texts
and `texts` files are UTF-8. The user sees them in the character set of their Amiga, so Russian, for example, needs an
Amiga set up for Russian. Uninstalling is done by the copy of Alpaca on the user's disk, which speaks English and German.

    alpaca check

tells you which files are still missing: shared objects that your programs need, and libraries, classes and devices whose
names are in them. `alpaca build` refuses to make an installer without a shared object that a program can't start without.

`*` matches files in one folder, and `**` goes into folders too. Without `protect`, programs can be executed, AmigaDOS
scripts (they begin with `.KEY` or `.BRA`, or their name ends in `.script`) get the script bit, and everything else can be
read, written and deleted.

On AmigaOS 4.1 Final Edition Update 3 or newer, start the installer from Workbench, or without arguments from the Shell,
to get the window. With arguments it works in the Shell:

    MyGame-1.1-Install TO Work:MyGame          install
    MyGame-1.1-Install TO Work:MyGame COMPONENTS game,music      or COMPONENTS all
    MyGame-1.2-Install QUIET                   update it where it is; add OLDER to go back to an older version
    MyGame-1.1-Install TO Work:MyGame SET "town=Bath;start=yes"      answer the questions
    MyGame-1.2-Install DRYRUN                  show what would change
    MyGame-1.2-Install LIST                    show the files
    MyGame-1.2-Install CHECK                   check the installer itself
    SYS:Alpaca/Alpaca INSTALLED                show what Alpaca installed
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame

- If anything goes wrong, or you press Ctrl-C, everything is put back as it was. After a crash or a power cut, the next
  start of any Alpaca installer does that.
- When an installation has failed, `RAM:<drawer>-problem.txt` tells the author what happened. The user's answers are not in it.
- A file that was there before and isn't part of an earlier version is never replaced: the installer stops.
- A file you changed is kept, both when updating and when uninstalling.

## Building

Needs Docker and Rust. In PowerShell:

    docker run --rm -v "${PWD}:/w" -w /w/runtime walkero/amigagccondocker:os4-gcc15-3.7.0 make
    cargo build --release
    cargo test --release

The first command builds the Amiga side, which the second puts inside `target\release\alpaca.exe`.

`tests/` holds the tests that run on an Amiga: `sample.py` makes an awkward package and damaged copies of it, and
`sample.txt` installs them. `actions.py`, `actions.txt` and `script.txt` do the same for changes to the system, forms and
scripts. `cut.py` cuts the power of a QEMU machine. `undo.py` makes an installer fail and crash at every step. `big.py` and `big.txt` do the same for an installer over 2 GB.

## Licence

MIT, see [LICENSE](LICENSE). Other people's code is listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Gifts

Alpaca is free. If you would like to send a gift, please use
[paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
