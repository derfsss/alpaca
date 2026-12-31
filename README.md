# Alpaca

Alpaca Studio creates installers for AmigaOS 4 software. Choose your files, design the pages, and build one file that your
users can double-click to install your program, and to remove it later.

**New here?** The [guide for beginners](guide/AlpacaStudio.md) shows how to build your first installer in a few steps.

There are two programs, for Windows and for AmigaOS 4, and both make the same installers:

- **Alpaca Studio** has a window. It needs no knowledge of programming.
- **alpaca** is for the command line. You describe your program in a text file, `alpaca.toml`. The rest of this page is about that.

> **Status:** ready for releases. Every version is tested on QEMU, and 1.3 was also tested on an X5000. What was tested, and
> what nobody has tried yet, is in [docs/DESIGN.md](docs/DESIGN.md).

The plan is in [docs/DESIGN.md](docs/DESIGN.md) and the file format in [docs/FORMAT.md](docs/FORMAT.md).
How changes are undone is in [docs/JOURNAL.md](docs/JOURNAL.md), and scripts are in [docs/SCRIPTS.md](docs/SCRIPTS.md).

## Why an installer

Many Amiga programs have always been easy to install: unpack the `.lha` archive, and drag the program's drawer to where you want it. Everything the program needs is in that drawer, which programs know as `PROGDIR:`. To remove the program, you delete the drawer.

That still works, and if your program is one of these, a plain archive is enough. But other programs need files or settings outside their own drawer. That is nothing new. These places have been part of AmigaOS since long before AmigaOS 4:

| What | Where it goes |
|---|---|
| Shared libraries | `LIBS:` |
| Shell commands | `C:` |
| Device drivers | `DEVS:` |
| Handlers and file systems | `L:` |
| Fonts | `FONTS:` |
| Datatypes, gadgets and other classes | `CLASSES:` |
| Translations | `LOCALE:Catalogs`, in a drawer for each language |
| Saved settings | `ENVARC:` |
| Assigns and commands for each start of the Amiga | lines in `S:User-Startup`, or in `S:Network-Startup` and `S:Startup-Sequence` |

AmigaOS 4 added more:

| What | Where it goes |
|---|---|
| Shared objects (`.so` files) | `SOBJS:` |
| Kickstart modules | `SYS:Kickstart`, with a line in `Kicklayout` |
| Dockies for AmiDock | `SYS:Utilities/Dockies` |
| Entries in Workbench's context menu | its settings in `ENVARC:` |

So there is more to get right today than there used to be, and copying by hand makes mistakes easy. A file in the wrong place means that the program doesn't start. An old library copied over a newer one can break other programs. And when the program's drawer is deleted, everything outside it stays behind.

Alpaca puts each file in its place, keeps a newer library that is already there (unless you set it to always replace), and remembers what it did. So it can also remove it again.

## Compared with the standard Installer

AmigaOS has its own installer program, called Installer. It runs a script that the developer writes. It is a good tool, and many programs use it. This is what an installer built with Alpaca does better:

- **No programming.** Installer needs a script in its own language. In Alpaca Studio you choose files and fill in forms. A script is possible, but most programs don't need one.
- **One file.** Installer needs the script and all files unpacked beside it. An Alpaca installer is a single compressed file that the user double-clicks.
- **Better pages.** The text that a script shows in Installer is plain, and lines that don't fit on a page are left out. Alpaca pages have headings, bold text, pictures and links, and long text scrolls. You see every page in the preview while you write it.
- **Everything is put back.** If something goes wrong or the user cancels, Alpaca restores the files and settings that it had changed. After a power cut, the next start of any installer made with Alpaca does this. With Installer, every script has to do this itself.
- **Uninstalling is built in.** Your program can have an Uninstall icon. It removes what was installed, and asks what to do with the user's settings. Installer has no function for this. If everything is in the program's own drawer, no uninstaller is needed: the installer tells the user to delete the drawer.
- **Safe updates.** Alpaca remembers what it installed. An update replaces the old files, removes those that are no longer needed, and keeps files that the user has changed.
- **Every file is checked.** After copying, each file is read again and compared. Later, the user can check the whole installation in the Shell.
- **Clear about what is missing.** Before it changes anything, the installer lists the libraries that the user still needs, and says where to get them.
- **The user stays in control.** Nothing goes into a special drawer such as `LIBS:` or `C:` until the user has seen the list of files and agreed to it.

**When Installer is the better choice:** if your program is also for AmigaOS 3, or for a version before AmigaOS 4.1 Final Edition Update 3. Alpaca's installers don't run there. Installer is also part of AmigaOS, so it adds nothing to your package, while each Alpaca installer has about 800 KB of its own.

## Using alpaca

    alpaca new MyGame            start with a folder that can be built at once
    alpaca new MyGame game       the same for a game

`alpaca templates` lists all of them. Each can be built as it is, and its comments say what to change:

| Template | For |
|---|---|
| `simple`, `choices`, `full` | A single program; a program with optional parts; an example with most features |
| `workbench` | A program for Workbench, with settings and icons |
| `game` | A game with extra data and saved games |
| `command` | A command for the Shell |
| `library` | A shared library, with files for programmers |
| `port` | A free program by somebody else, with its licence and source code |
| `addon` | Something for a program that is there already |
| `documents` | A manual or other documents |
| `suite` | A program for Workbench with commands for the Shell, as Alpaca itself |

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
| Files beside the installer in the `.lha`, such as a text to read first | `beside = ["ReadMe.txt"]` in `[output]` | |
| Updates with AmiUpdate | `amiupdate = true` in `[output]` | [below](#updates-with-amiupdate) |
| Assigns, startup lines, variables, small text files, commands | `[[assign]]`, `[[startup]]`, `[[variable]]`, `[[write]]`, `[[run]]` | [weather](examples/weather/alpaca.toml) |
| Lines in `S:Startup-Sequence` or `S:Network-Startup` | `[[startup]]` with `file` | [below](#lines-in-startup-files) |
| Settings and saved work that stay the user's own | `[[settings]]` with `path` | [template](builder/templates/full/alpaca.toml) |
| A library or memory that the user must have | `[[requires]]` | [weather](examples/weather/alpaca.toml) |
| Files that the user can also install later | `[[requires]]` with `later = true` | [below](#files-that-are-missing) |
| Copyright and trademarks | a `[[page]]` with `type = "progress"` | [below](#copyright-and-trademarks) |
| A document that opens from the last page | a link in its text: `[Read me]({drawer}/ReadMe)` | [pages](examples/pages/finish.md) |
| New names for the user's settings | `[[convert]]` with `file` and `names` | [below](#settings-with-new-names) |
| An entry in Workbench's context menu, or in AmiDock | `[[menu]]`, `[[dock]]` with `name` and `program` | [below](#the-context-menu-and-amidock) |
| What uninstalling removes, asks about or keeps | `uninstall` and `reason` for the item, `[[leftover]]` | [below](#what-uninstalling-does-with-each-thing) |
| A program that starts with Workbench | `[[autostart]]` with `program` and `component` | [below](#starting-with-workbench) |
| A browser or another program that opens addresses | `[[url]]` with `name` and `program` | [below](#programs-for-web-addresses) |
| A well-known licence, with its official text | `known` in `[[page]]` or `[[licence]]` | [below](#well-known-licences) |
| Licences of other people's code in your program | `[[licence]]` with `name`, `file` and `copy` | [template](builder/templates/simple/alpaca.toml) |
| Settings of an older version in a new form | `alpaca.convert()` in a script | [how](docs/SCRIPTS.md#when-a-new-version-has-other-settings) |
| A restart at the end, warm or cold | `restart` in `[package]` or for files, or `alpaca.restart()` | [rules](docs/DESIGN.md#restarting) |
| Updating an installation that was made without Alpaca | `[earlier]` with `program` | [below](#an-installation-without-alpaca) |
| A text for people who install by hand | `instructions = true` or `manual = "manual.txt"` in `[package]` | [at the end of the next part](#installers-in-the-shell) |
| A pack that goes into the drawer of another program | `[part_of]` with `id`, `name` and `file` | [below](#a-program-and-its-packs) |
| An empty drawer | `[[drawer]]` with `path` | [below](#a-program-and-its-packs) |
| Files that may replace others, and backups of those | `replace` for files, `backups` in `[package]` | [below](#files-that-are-there-already) |
| A change to a file of AmigaOS, or removing old files | `alpaca.edit()`, `alpaca.remove()` in a script | [how](docs/SCRIPTS.md#files-that-belong-to-others) |
| Decisions in Lua | `[scripts]` | [weather](examples/weather/alpaca.toml) |

`alpaca build` makes `Install_<drawer>`. Its version is in Workbench's Information window, not in its name. The `.lha` has the
version in its name. With `name = "MyLevels"` under `[output]` it is `Install_MyLevels`. Versions have two numbers or three: 1.1 or 2.7.1.

Page texts are Markdown (`.md`: headings, bold, italic, lists, numbered lists, links, PNG pictures) or plain text, where lines that
were only broken because they were full are joined. A file can also go to a
system place, with for example `to = "LIBS:"`. It replaces only an older version, by the `$VER:` text or a library's
own version. Uninstalling asks the user whether to remove it too, and says that other programs may need it, whether it was there
before, whether it has changed, and which other programs installed with Alpaca use it. Files in `SYS:Kickstart` always stay.

Without `to`, a file goes to the program's own drawer. AmigaOS 4.1 keeps these kinds of files elsewhere, and Alpaca Studio
suggests the place when a file's name tells its kind (marked *):

| Files | `to` |
|---|---|
| Shell commands | `C:` |
| Libraries * | `LIBS:` |
| Shared objects (.so) * | `SOBJS:` |
| Classes for windows (.class) | `CLASSES:` |
| Gadget classes * | `CLASSES:Gadgets` |
| Image classes (.image) | `CLASSES:Images` |
| Datatypes * | `CLASSES:DataTypes` |
| Devices * | `DEVS:` |
| Devices for network cards | `DEVS:Networks` |
| Sound drivers for AHI * | `DEVS:AHI` |
| The sound modes of those drivers | `DEVS:AudioModes` |
| What a datatype recognises | `DEVS:DataTypes` |
| Drives that are mounted at the start | `DEVS:DOSDrivers` |
| Keyboard layouts | `DEVS:KeyMaps` |
| Monitor files of graphics cards | `DEVS:Monitors` |
| Printer drivers | `DEVS:Printers` |
| USB class drivers * | `DEVS:USB/fdclasses` |
| Handlers and file systems * | `L:` |
| Fonts (.font) * | `FONTS:` |
| TrueType files of fonts | `FONTS:_TrueType` |
| Translations: a drawer for each language * | `LOCALE:Catalogs` |
| Help: a drawer for each language | `LOCALE:Help` |
| MUI classes * | `MUI:Libs/mui` |
| Shell scripts | `S:` |
| ARexx scripts | `REXX:` |
| Settings | `ENVARC:` |
| Programs for settings | `SYS:Prefs` |
| Commodities | `SYS:Utilities/Commodities` |
| Dockies for AmiDock * | `SYS:Utilities/Dockies` |
| Screen blankers * | `SYS:Utilities/Blankers` |
| Drives that the user mounts | `SYS:Storage/DOSDrivers` |
| Kickstart modules * | `SYS:Kickstart` |
| Other places on the system volume | `SYS:` |

A library or a shared object that only your program uses can stay in your program's drawer.

Files can go anywhere on `SYS:`. Some drawers there are special, because AmigaOS needs them to start or all programs use them:
`C`, `Classes`, `Devs`, `Kickstart`, `L`, `Libs`, `S`, `SObjs` and `System`, with everything in them, and the top of `SYS:` itself. Before
the installer writes to one of these, it says which files go there and what can go wrong, and the user has to agree. All these
drawers are on one page, which can be scrolled, also with files that a script copies or changes, and about `S:User-Startup`. If the user doesn't agree, nothing is changed. You don't
have to do anything for this, and a package can't turn it off. In the Shell, the user has to add `AGREE`. Lines for `S:Startup-Sequence` and
`S:Network-Startup` have a [question of their own](#lines-in-startup-files), which shows the lines.

Alpaca's own words are there in English and German. For another language, put them in your `texts` file with your own:
every line of [de.toml](builder/texts/de.toml) can be translated there, and what you leave out stays English. Page texts
and `texts` files are UTF-8. The user sees them in the character set of their Amiga, so Russian, for example, needs an
Amiga set up for Russian.

Users can also add a language for Alpaca's own words themselves, for all installers and for the copy of Alpaca that
uninstalls: with a catalog in `LOCALE:Catalogs`, as for other programs. See [catalogs](catalogs/README.md).

An `[[icon]]` is a PNG picture and its settings, or a finished `.info` file, which stays as it is.

### Files that are missing

Without a file from `[[requires]]` nothing is installed. If the user can install it afterwards, say so:

```toml
[[requires]]
library = "some.library"        # or file = "FONTS:some.font"
version = "2.5"                 # can be left out
later = true
note = "in [some.lha on OS4Depot](https://os4depot.net/...)"    # what it is, or where to get it
```

If anything like that is missing, a page before the choice of the drawer lists it, and the user has to press "I agree" to
install the program anyway and those files later. The last page lists the names of the files that are still missing. In the Shell the installation
stops, unless `LATER` is given.

If the program works without it, except for one part, say so with `optional = true`, and name that part in `note`. The page then
doesn't say that the program can't be used before the file is there, and in the Shell the installation goes on without `LATER`.

The installer can also get such a file from the internet, if the user wants that:

```toml
[[requires]]
library = "some.library"
version = "2.5"
later = true
download = { from = "https://os4depot.net/share/library/misc/some.lha", sha256 = "...", size = 123456, file = "some/Libs/some.library" }
```

- Download the file yourself, look at it, and let `alpaca sum some.lha` show its `sha256` and `size`. The installer accepts only
  exactly this file. When the author puts a new version at the same address, make a new installer.
- `file` is the name in the archive (anything that `xadmaster.library` can read). Leave it out if the download is the file itself.
- It goes to `LIBS:`, or for a `file` to its own name. `to = "LIBS:..."` says otherwise.
- The page with the missing files then has a **Download** button. Nothing is downloaded without it, and the user can still
  agree to install the files later. In the Shell it is `DOWNLOAD`.
- Such an installer is about 2 MB larger, because the downloader (libcurl and OpenSSL) is in it. It needs no AmiSSL.
- Read the licence of what you let people download: this isn't distributing it, but your users get it through your installer.

### Files that are there already

In the program's own drawer, the installer stops at a file that isn't from an earlier version. Outside it, an older version
is replaced and anything else stays. A file can say otherwise:

```toml
{ from = "x.library", to = "LIBS:", replace = "older" }       # the usual rule outside the drawer
{ from = "x", to = "C:", replace = "always" }                 # it is ours, whatever version is there
{ from = "mygame", replace = "always" }                       # takes over a drawer that was installed without Alpaca
{ from = "default.prefs", to = "ENVARC:x", replace = "never" }  # only if there is none
```

If the program was distributed without Alpaca before, use `[earlier]` (next section), which does this for the whole drawer.
With `replace = "always"` for each file, the user has to find the old drawer.
From then on these files belong to the installation, also those that are the same already, so updating, checking and uninstalling work as usual.
Everything else in the drawer stays, icons too. With `backups = true` (below), a copy of each file that is really replaced is kept beside the new one.

### An installation without Alpaca

If your program was distributed in another way before, tell the installer how to recognise it:

```toml
[earlier]
program = "MyGame"                    # its name in the old drawer
files = ["data/levels.dat"]           # these have to be there too. Other programs can have the same name
remove = ["Install-MyGame", "Tools"]  # files and drawers that nobody needs any more
startup = ["MyGame"]                  # blocks that the old installer made in S:User-Startup (";BEGIN MyGame")
```

- AmigaOS remembers in `APPDIR:` where a program of this name was started last. The installer looks there, and then in `Work:`, `SYS:` and
  `SYS:Utilities`. It is only a guess, so all of `files` have to be there, and the window shows the drawer it found. **Update** is already
  selected, and the user can choose another drawer instead.
- In the Shell the installer doesn't trust a guess: it stops and names the drawer, and the user adds `TO`.
- In such a drawer your files replace the old ones. A copy of each file that was different stays beside it as `<name>.bak-<date>`, also of
  what is in `remove`. Everything else in the drawer stays, icons too. A drawer without these files is still refused.
- If the program there has a newer `$VER:` than yours, the user is asked first. In the Shell this needs `OLDER`.
- The old startup lines go when the drawer is taken over, not when the program is installed beside it.
- Startup lines without `;BEGIN` and `;END` can't be recognised, so they stay.

An installation by Alpaca whose drawer was moved or renamed is found in the same way, without any setting, and by the contents of its files. The update then goes on in the new place.

The installer suggests a drawer on `Work:`, or on `SYS:` if there is no `Work:`. For a program that people expect somewhere else, name
the place in `[package]`; the user can still choose another:

```toml
suggest = "SYS:"                # with drawer = "Python3" this is SYS:Python3. If the volume isn't there, it is Work: as usual
```

Three settings in `[package]` are for system software such as drivers:

```toml
backups = true                  # files of others that are replaced, changed or removed stay as <name>.bak-<date>.
                                # With "ask", the user chooses: beside the new ones, in a drawer, or not at all
place = "SYS:Documentation"     # the drawer always goes here, so the user isn't asked
uninstall = false               # the Amiga may not start without it, so Alpaca refuses to uninstall it
# uninstall = "user"            # no uninstaller: the user deletes it by hand, and the last page says what is outside its drawer
```

### Settings with new names

An update never replaces settings that the user changed. If only the names of settings are different in your new version, list
them, and the user's values stay:

```toml
[[convert]]
file = "{drawer}/game.cfg"
names = { speed = "SPEED", name = "PLAYER", oldthing = "" }    # "" takes the setting out
separator = "="                 # the usual one. " " stands for spaces and tabs
```

It is for text files with one setting in each line. The old file stays beside the new one, for example as `game.cfg.1.1`. If the
values are different too, use [`alpaca.convert()`](docs/SCRIPTS.md#when-a-new-version-has-other-settings) in a script.

### The log

Each installation writes what it does to `SYS:Alpaca/logs/<id>.txt`, line by line, so the log is there after a failure or a crash
too. The one before it is `<id>.txt.old`. Uninstalling removes both. If something goes wrong for one of your users, ask for this file.

### A component with a drawer of its own

An SDK, for example, needn't be in the program's drawer. The user can choose its drawer, and `drawer` is the first suggestion:

```toml
[[component]]
id = "sdk"
name = "Files for developers"
drawer = "SDK:local/mylib"
files = [{ from = "sdk/**", to = "{component}" }]
```

If the Amiga has no `SDK:`, the suggestion is a drawer in `Work:` or `SYS:`. An update suggests the drawer that was chosen last time.
The installer stops at a file there that isn't from an earlier
version, unless the line says `replace = "always"` or `"never"`. In a script, `alpaca.drawer("sdk")` is this drawer. In the Shell, the choices are `DRAWERS "sdk=Work:SDK"` and `BACKUPS BESIDE`, `NONE`
or a drawer.

### Well-known licences

Alpaca has the official texts of GPL 2 and 3, LGPL 2.1 and 3, AGPL 3, MPL 2, Apache, MIT, BSD, ISC, zlib, Boost, Unlicense and Creative Commons.
`alpaca licences` lists them, with the version, the publisher, and the day on which the text was read there. GPL 2 and
LGPL 2.1 are copies from the GNU C library for now:

```toml
[[page]]
type = "licence"
known = "GPL-3.0-or-later"      # in place of file. GNU licences need -or-later or -only: may people use later versions?
copyright = "2026 Your Name"
source = "https://example.org/mygame"   # or a place in the package: {drawer}/Source
copy = "{drawer}/LICENCE"       # optional: the text is also installed as this file
agree = false                   # optional: it is shown, but the user doesn't have to agree to it
```

What a licence asks for has to be there, or `alpaca build` stops: `copyright` for most, and `source` for GPL, LGPL, AGPL and
MPL. If `source` is a place in the package, there have to be files. The Apache License can have `notice`, the program's NOTICE
file. All but `agree` work in `[[licence]]` too. The text itself is never changed, except that curly quotation marks become straight
ones, because an Amiga doesn't have them. What belongs to your program is above it, and only
the short licences, such as MIT, have the year and the name in the place that is meant for them. This helps you to
keep to a licence, but it isn't legal advice.

### Copyright and trademarks

A page of type `progress` is not a page of its own: its text stands under the progress bar while the files are installed.
A small package is installed in seconds, so the text is also shown behind "Licences...". Keep it short, because it can't be
scrolled under the bar.

### The context menu and AmiDock

```toml
[[menu]]
name = "My Prefs"
program = "SYS:Prefs/MyPrefs"
submenu = "Preferences"         # it has to be there. Without this line, the entry isn't in a submenu
before = "GUI"                  # without this line, it is the last one

[[dock]]
name = "MyDocky"
program = "{drawer}/MyDocky.docky"
```

The menu is that of the commodity ContextMenus. A program can have one entry in each. Both can have a `component`. Uninstalling takes only these entries out again.
What the user renamed stays, and what the user took out doesn't come back with an update. If there is no place for an entry, the
rest is installed all the same. AmiDock needs an icon for a program that isn't a `.docky`.

### Starting with Workbench

```toml
[[component]]
id = "autostart"
name = "Start with the Amiga"
selected = false
files = []

[[autostart]]
program = "{drawer}/MyProgram"
component = "autostart"
```

This adds the program to the list in `SYS:Prefs/WBStartup`. The user decides what starts with their Amiga, so it needs a component
that can be left out. If the program doesn't end by itself, its icon needs the tool type `DONOTWAIT`.

### Lines in startup files

```toml
[[startup]]                               # at the end of S:User-Startup
line = 'Run >NIL: "{drawer}/MyServer"'

[[startup]]
file = "Network-Startup"                  # at the end of S:Network-Startup, when the network is there
line = 'Run >NIL: "{drawer}/MyServer" NET'

[[startup]]
file = "Startup-Sequence"
before = "LoadWB"                         # or after = "..."
line = "C:MyPatch >NIL:"
needed = true
```

Use `S:User-Startup` if you can. A wrong line in `S:Startup-Sequence` can keep the user's Amiga from starting.

- For `Network-Startup` and `Startup-Sequence`, the user sees the exact lines and has to agree. In the Shell that is `AGREE`, and
  `NOSTARTUP` installs without the lines.
- If the user doesn't agree, the rest is installed, and the last page shows the lines so that the user can add them. With `needed = true`
  nothing is installed.
- `before` and `after` name the beginning of a line. If the user's `S:Startup-Sequence` doesn't have it exactly once, or if it is between
  `If` and `EndIf`, the file stays as it is. The rest is installed, and the last page shows the line and where it belongs.
- Alpaca changes a copy, checks it, and only then puts it in the old file's place. The old file is kept as
  `S:Startup-Sequence.before-alpaca` or `S:Network-Startup.before-alpaca`, always as it was before the last change.
- Uninstalling takes the lines out again.

### Updates with AmiUpdate

```toml
[output]
make = ["lha"]
amiupdate = true
```

The `.lha` gets the script `AutoInstall`. AmiUpdate unpacks the archive and runs that script, and the installer updates the program
where it is installed, without any question. It keeps the user's settings, components and answers.

- If the user has to agree to something, the archive gets no `AutoInstall`: files in special drawers such as `LIBS:`, assigns, and lines in
  startup files. AmiUpdate then keeps the archive, and the user installs it by hand. `alpaca build` and Studio say so.
- The same happens if the update can't be done, for example because the program is running, a library is missing, or a script wants to change
  something in a special drawer. Nothing is changed then.
- It only updates. A program that was installed without Alpaca is updated if you describe it in `[earlier]` and it is found in exactly one
  place.
- AmiUpdate's RollBack doesn't know these updates.
- In your program's entry in AmiUpdate's database, give `APPDIR:MyProgram` as its path, with the name of your program's file. It leads to where the user last started
  the program, also after its drawer was moved. Only something in the system's own drawers, such as `C:` or `LIBS:`, gets its real path.
- Nothing asks for a restart. If your update needs one, tell the users.

`Install_MyGame UPDATE` does the same in the Shell.

### Files for some Amigas

One installer can have several versions of a file, and each Amiga gets the one that it can use:

```toml
[[component]]
id = "main"
name = "MyProgram"
required = true
files = [
    { from = "build/MyProgram" },                                                  # for all others
    { from = "build-altivec/MyProgram", only_on = "altivec" },
    { from = "libs/x.library", to = "LIBS:" },
    { from = "libs-a1222/x.library", to = "LIBS:", only_on = "spe" },
]
```

`only_on` is one of these words, or a list of them, and then one is enough:

| Word | Which Amigas |
|---|---|
| `altivec` | Those whose processor has AltiVec |
| `spe` | Those whose processor has SPE instead of the usual instructions for numbers with a fraction: the A1222 |
| `a1222`, `x5000`, `x1000`, `sam460`, `sam440`, `pegasos2`, `amigaone` | These machines |

- Say what the file needs, not which machine you have: `altivec` also fits Amigas that you didn't think of.
- The first version in the settings that fits is taken, and the one without `only_on` only if no other fits. If there is none for an Amiga, the
  file is left out there, and the installer says so. `alpaca check` tells you.
- All versions of a file have to be in the same component.
- A `[[component]]` with `only_on` can only be chosen on these Amigas. The others show it with the reason, if there is something else to choose. A `[[requires]]` with it is only
  needed there. With `only_on` in `[package]`, the installer refuses to install on other Amigas.
- `LIST` shows everything. `EXTRACT` and Unpack put such files in drawers of their own, such as `Only for A1222`.
- In a script, `alpaca.is("altivec")` asks the same.
- All this needs an Alpaca newer than 1.157.

**Libraries for the A1222** often have the same version number as those for other Amigas. So Alpaca looks into the files. On an A1222 it doesn't
put a usual library over one with SPE instructions, and it replaces a usual one by yours with SPE if both have the same version. `alpaca check`
also tells you if a file has SPE instructions and no `only_on`, because other Amigas crash with it.

### Programs that are only in their own drawer

If a package puts nothing outside the program's drawer, it has no uninstaller and no Uninstall icon. The installer has a page before
"Ready" that says so: to uninstall the program, delete its drawer, with the place that the user has chosen. The last page says it again.

- Alpaca decides this by itself. Files, assigns, startup lines, variables, entries in menus, AmiDock, `SYS:Prefs/WBStartup` or
  `SYS:Prefs/URL`, and `[[leftover]]` are outside, also if they belong to a component that the user can leave out.
- A package with a script, with `[[run]]` or with `[part_of]` always has its uninstaller, because Alpaca can't know that deleting the drawer is enough.
- Deleting the drawer deletes the user's settings and saved files in it too. List them in `[[settings]]`: then the page names them, so
  that the user can copy them first.
- If an older version had something outside and the user kept it, the last page lists it.

### Uninstalling deletes the program's drawer

The drawer goes with everything in it, also what the program made later or the user put there. Before anything starts, the user is told:

- The window names the drawer and the files that the installer didn't make or that have been changed, and says to copy them to another place first.
  Files that the installer wrote (`[[write]]`) count only if they have been changed. For what is in `[[settings]]`, Alpaca offers to make this copy itself.
- In the Shell, uninstalling stops if there are such files or settings, also with `QUIET`, and changes nothing. With `AGREE` it goes on.
  `SETTINGS <new drawer>` copies the settings first. `DRYRUN` shows everything.
- The user can also choose **Leave the drawer** (`KEEPDRAWER` in the Shell). Then only what is outside the drawer is removed, such as entries, startup lines and
  files in `LIBS:`. Everything in the drawer stays, and the user deletes it.
- Of a link in the drawer only the link is deleted, not what it leads to.

Only the program's own files go, and the rest of the drawer stays:

- if the drawer was there before the program was installed, because then other things can be in it. Alpaca says so
- if another program that was installed with Alpaca is in it
- if the package is an add-on (`[part_of]`), because the drawer belongs to another program.

Alpaca 1.157 and older leave everything that they didn't install.

### What uninstalling does with each thing

Uninstalling removes the program and its entries, assigns and startup lines. It asks about files in places that all programs use, and
about the user's settings. For each thing outside the program's drawer you can choose something else:

```toml
files = [ { from = "my.library", to = "LIBS:", uninstall = "ask", reason = "MyOtherGame needs it too" } ]

[[variable]]
name = "MyGame/language"
value = "english"
uninstall = "remove"

[[leftover]]                              # not made by the installer, but by the program or an older version
path = "ENVARC:MyGameOld"
reason = "The settings of version 1"
```

| `uninstall` | What happens |
|---|---|
| `"remove"` | It is removed. For a file in a place that all programs use, the user sees it first, ticked if nothing speaks against it |
| `"ask"` | The user can tick it. Without that it stays |
| `"keep"` | It stays, and the user is told so |

It works for files, `[[write]]`, `[[assign]]`, `[[startup]]`, `[[variable]]`, `[[menu]]`, `[[dock]]`, `[[autostart]]` and `[[url]]`. `reason` is
what the user reads beside it. What needs the program's drawer always goes with the program, so there only `"remove"` is possible.

- Lines that a script added to files of others are taken out too, if nobody has changed them. See [SCRIPTS.md](docs/SCRIPTS.md#files-that-belong-to-others).
- The user sees everything in one list, and what is in `[[leftover]]` apart from the rest. Nothing there is ticked at first.
- `[[leftover]]` takes files and drawers, a drawer with everything in it. Alpaca refuses those that belong to AmigaOS.
- In the Shell, what would be asked stays. `UNINSTALL <id> DRYRUN` shows each with a number, and `REMOVE 1,3` or `REMOVE ALL` removes it too.
  `ALL` leaves what another program uses, what was there before, and what has changed since.
- If a new version of your program no longer has something with `"ask"` or `"keep"`, updating leaves it there, and uninstalling still
  knows it. Assigns and startup lines are always those of the new version.

### Programs for web addresses

```toml
[[url]]
name = "My Browser"                       # as AmigaOS shows it when it asks which program to use
program = "{drawer}/MyBrowser"
protocols = ["http", "https", "www"]      # these, if the line isn't there. Also "mailto", "file" or one of your own
arguments = 'URL="{url}"'                 # what your program is started with. "{url}" if the line isn't there
```

This adds the program to the settings that `SYS:Prefs/URL` shows. AmigaOS uses them when a program opens an address, such as
`URL:https://...`. The programs that are there stay. If there is more than one, AmigaOS asks the user.

- `{url}` is the whole address. `{address}` is only the part after the protocol, for example for `MAILTO={address}`.
- `www` is for addresses without a protocol, such as `www.example.com`. They get `http://`.
- The program's name can't have spaces, because AmigaOS starts it as `APPDIR:MyBrowser`. Its drawer can.
- A program that the user has there already, also switched off, isn't added again. Uninstalling takes out only yours.
- Your package can have a name or program only once for each protocol.

### A program and its packs

Something large, such as levels or languages, can have an installer of its own that puts it into the program's drawer:

```toml
[part_of]
id = "org.example.mygame"       # the id in the program's own package
name = "MyGame"                 # for sentences like "MyGame is not in this drawer"
file = "MyGame"                 # a file in the program's drawer
```

The user isn't asked for a drawer if Alpaca installed the program. Otherwise the user shows where the program is, and `file`
has to be there. Without the program the pack isn't installed. The program can only be uninstalled after its packs.

Each package needs its own names for its files, so put `LICENSE`, for example, only into the program's package. The packs
can still show it with `[[licence]]`. If the program needs a drawer that is empty at first, its package makes it:

```toml
[[drawer]]
path = "{drawer}/levels"
```

A drawer in which the user keeps files of their own can be one too. Uninstalling removes it only if it is empty.

### Checking a package

    alpaca check

tells you which files are still missing: shared objects that your programs need, and libraries, classes and devices whose
names are in them. `alpaca build` refuses to make an installer without a shared object that a program can't start without.

A test run finds more, such as plug-ins and data files. `alpaca tracer` writes `AlpacaTrace`, a program for your test Amiga.
Install your package there, start the Amiga again, and use as much of your program as you can:

    AlpacaTrace TO RAM:seen.txt Work:MyGame/MyGame

Copy `seen.txt` to the computer on which you build your package. `alpaca check --trace seen.txt` then lists what the program opened that isn't in the package, and
what it looked for in vain. WAIT 10 before the command goes on for 10 seconds after it ends. AlpacaTrace changes AmigaOS
while it runs, so don't use it on an Amiga that matters, or together with a similar tool.

`AlpacaTrace TO RAM:seen.txt WATCH` starts nothing. After it has said "AlpacaTrace watches", it notes what every program opens
that starts from then on, until Ctrl-C (or 24 hours). This is for other tools that start the programs. The file begins with
`ALPACA-WATCH 1`. Its lines have tabs between: what, `ok` or `no`, the name as asked for, the full name, the program, its
process ID and that of its parent.

The licence of your program is shown whole. **Licences of other people's code** in it can be very long, so the rule is: install
them as files, and the installer only says where they are. `copy = "{drawer}/Licences/zlib"` in `[[licence]]` does that, and so does
a file that one of the required components installs anyway. A text that isn't installed is shown whole, and `alpaca check` says so.
A link to the file can be on the last page.

The installer shows licences behind its "Licences..." button: first those of your package, then, under a heading of their own,
those of Alpaca and what is in it. You don't have to do anything for the second kind.

`*` matches files in one folder, and `**` goes into folders too. Without `protect`, programs can be executed, AmigaDOS
scripts (they begin with `.KEY` or `.BRA`, or their name ends in `.script`) get the script bit, and everything else can be
read, written and deleted.

### Installers in the Shell

On AmigaOS 4.1 Final Edition Update 3 or newer, start the installer from Workbench, or without arguments from the Shell,
to get the window. With arguments it works in the Shell:

    Install_MyGame TO Work:MyGame          install
    Install_MyGame TO Work:MyGame COMPONENTS game,music      or COMPONENTS all
    Install_MyGame QUIET                   update it where it is; add OLDER to go back to an older version
    Install_MyGame TO Work:MyGame SET "town=Bath;start=yes"      answer the questions
    Install_MyGame REPAIR                  replace changed or damaged files of the same version
    Install_MyGame RESTART                 and restart the Amiga afterwards, if that is needed
    Install_MyGame TO Work:MyGame LATER    install it although files are missing that the user installs later
    Install_MyGame TO Work:MyGame DOWNLOAD get missing files from the internet, if the package says from where
    Install_MyGame LICENCES                show all licences
    Install_MyGame DRYRUN                  show what would change
    Install_MyGame LIST                    show the files
    Install_MyGame CHECK                   check the installer itself
    Install_MyGame EXTRACT Work:Files      only unpack the files, into a new or empty drawer
    Install_MyGame EXTRACT RAM: FILES x.library       only this one, or a pattern such as "#?.library"
    Install_MyGame AGREE                   agree to files in special drawers, such as LIBS:, and to lines in startup files (DRYRUN shows them)
    Install_MyGame UPDATE                  only if it is installed already
    Install_MyGame NOSTARTUP               without lines in S:Startup-Sequence and S:Network-Startup
    Install_MyGame RUNNING                 update it although the program is running
    Install_MyGame DRYRUN RESULT RAM:r     also write the result into a file, for a program that reads it (see below)
    SYS:Alpaca/Alpaca INSTALLED                show what Alpaca installed
    SYS:Alpaca/Alpaca VERIFY org.example.mygame     are its files complete and unchanged?
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame                   stops if its drawer has more in it than what was installed
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame AGREE             deletes its drawer with everything in it. Settings in ENVARC: stay
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame KEEPDRAWER        leaves its drawer as it is. The user deletes it
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame SETTINGS REMOVE
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame SHARED REMOVE     also its files in C:, LIBS: and so on, which stay otherwise
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame REMOVE ALL        also what its settings mark with uninstall = "remove" or "ask"
    SYS:Alpaca/Alpaca UNINSTALL org.example.mygame SETTINGS Work:Saved/MyGame      copy them there, then remove them

- The exit code is 0 if everything was done, and 20 if not. The reason is in the output, in the user's language.
- `RESULT <file>` is for programs that start installers. See [below](#the-result-for-another-program).
- **Unpack...** in the window, or `EXTRACT`, gets the files out without installing anything. That also works on an Amiga that the
  program can't be installed on. The program is in its own drawer, files for `LIBS:` are in `System/LIBS`, and those of a component with its own drawer in
  `Components/<id>`. A single file goes straight into the drawer. Bits, dates and comments are kept, and nothing is ever replaced.
  The Uninstall icon is left out, because it only works after an installation.
- `Manual installation.txt` is then there too. It says where each file belongs and what else the installer would do. With
  `instructions = true` in `[package]`, Alpaca writes a complete one each time the installer is made: what the program needs, how to install
  it step by step, and how to remove it. `alpaca instructions` shows it. Or write your own, with `manual = "manual.txt"`, if people should know
  why each file is needed. It isn't shown or installed anywhere else.
- If a program that is replaced or removed is running, the installer says so first.
- If the Amiga has to be restarted before everything works, the last page offers it. Alpaca finds that out by itself for
  files in `SYS:Kickstart`, for replaced monitors, DOSDrivers and `SYS:WBStartup` programs, and for libraries whose old version
  is still in use. For anything else say it in the settings, for example `{ from = "x", to = "L:", restart = "warm" }`.
- If anything goes wrong, or you press Ctrl-C, everything is put back as it was. After a crash or a power cut, the next
  start of any Alpaca installer does that.
- When an installation has failed, `RAM:<drawer>-problem.txt` tells the author what happened. The user's answers are not in it.
- A file that was there before and isn't part of an earlier version is never replaced: the installer stops.
- A file you changed is kept when updating. Only repairing replaces it, and in the window you are
  asked first. Settings files that Alpaca wrote stay even then.
- Uninstalling deletes the program's drawer with everything in it. See [below](#uninstalling-deletes-the-programs-drawer).
- Uninstalling asks what to do with the user's settings: copy them to a new drawer first, or remove them too. Those outside the program's
  drawer can also be kept, and in the Shell they stay unless you add `SETTINGS`. They are the files Alpaca wrote (`[[write]]`, `[[variable]]`) and everything in the
  files and drawers that `[[settings]]` names, such as saved games. A copy has the same drawers inside, so putting settings back
  means copying them into the program's drawer. What was in `ENVARC:` is in its drawer `ENVARC`. A variable that was there
  before the installation always stays, since it may belong to another program, unless `[[settings]]` names it.

### The result for another program

With `RESULT <file>`, the installer writes what happened into this file. It works when installing, when uninstalling, and with `DRYRUN`,
and only in the Shell. Each line is `name=value`, always all of them and in this order:

| Name | Value |
|---|---|
| `result` | `done`; `uptodate`: this version was there already, and no file had to be changed; `refused`: nothing was changed; `failed`: it was started, and then put back. With `DRYRUN`: `possible`, `uptodate` or `refused`, never `done` |
| `dryrun` | `yes` or `no` |
| `id`, `version` | The package's. When uninstalling, `version` is empty |
| `installed` | The version that was there before, or empty |
| `drawer` | The program's drawer, or empty if that isn't known yet |
| `needs` | What has to be added, with commas between them: `AGREE`, `LATER`, `RUNNING`, `OLDER`, `SET` (an answer is missing), `TO` (no drawer was given). Empty if that wouldn't help, see `reason` |
| `restart` | `no`, `warm` or `cold`. With `DRYRUN` it is what is known before: a library that is still in use is only noticed afterwards |
| `reason` | Why it was refused or has failed, on one line. It is for people: in the user's language, and the text can change |
| `alpaca` | The version of the installer's own program |

- The file is made empty at the start. If it is still empty at the end, the installer didn't get to its end, for example because of a crash.
- `AGREE`, `LATER`, `RUNNING` and `OLDER` are decisions of the user. Show them the output of `DRYRUN` and ask, before you add one of them.
- Ask with `DRYRUN` first: it names everything that is needed at once. Only after `SET` or `TO` there can be more, so ask again then. Its exit code can
  be 0 although something is needed.
- Installers made before Alpaca 1.159 don't know `RESULT`, and do nothing then (exit code 20). The file has
  `$VER: Alpaca runtime` with the version in it. `SYS:Alpaca/Alpaca`, which uninstalls, is as new as the newest installer that was used.
- The text is in the character set of the Amiga. New lines may be added at the end later.

## With a window

`AlpacaStudio.exe`, and `AlpacaStudio` on an Amiga, do the same without a command line:

- **New installer** asks for the kind of software, the name, the licence and the folder with the program's files, and makes a package that can be built.
- **Open template** lists the templates in the folder `Templates` beside the program, and starts a new package as a copy of one.
  Alpaca's own are put there the first time, and new ones after an update. Put your own beside them: a folder with an `alpaca.toml` in it, or a `.toml` file alone.
  **Save as template** puts a copy of the open package there. With `@NAME@` in its texts, a template has the new program's name there.
- **History** has the last five files that were opened, saved or unpacked.
- **Open a package** shows its settings in forms, with the installer's pages beside them, nearly as they look on an Amiga.
  "All settings" is `alpaca.toml` itself. Your comments stay.
- **Files** has "Batch", which adds everything in a folder at once, with the folders in it.
- **Languages** lists the texts that aren't translated yet, and the preview shows your translations before you save them.
- **Script** adds the functions that Alpaca calls, and says at once if Lua can't read what you wrote.
- **Preview** (F5, or in the menu "Installer") goes through the installer's pages in the whole window. Above the page is
  what it is and when it appears. The arrows below it go up and down through the levels (level 1 is the first page), and left
  and right through everything that can happen on that level, for example that an older copy was found, or that it failed.
- **Tree** (F6) shows the same as a decision tree. Point at a box to read about it, and double-click it to see its page.
  The key at the bottom explains the shapes and colours. Press Tree again to go back. A click chooses a box for the buttons above
  the tree: "Edit" opens the settings behind it, and your own pages can be added, removed and moved, also with the mouse. Alpaca
  decides where its own pages are, such as the one for the drawer.
- **Undo** and **Redo** (Ctrl+Z and Ctrl+Y, or the toolbar) work everywhere, also in the tree and after saving. Each action is one
  step, and Studio goes back to the section where it was made.
- **About** in the Project menu shows the version, when this copy was made and from what, and the licences of everything in it.
- **Stop** in the last line of the window ends the making of a large installer, and so does closing Studio. Nothing is left behind.
- **Unpack an installer** gets the files out of an installer that Alpaca made, or out of an `.lha` with one, without an Amiga.

## On an Amiga

`alpaca` and `AlpacaStudio` are also there for AmigaOS 4.1 Final Edition Update 3, and make the same installers, byte for byte. They need
clib4.library 2.6 or newer. How they are built is in [amiga/README.md](amiga/README.md).

## Building

Needs Docker and Rust. In PowerShell:

    docker run --rm -v "${PWD}:/w" -w /w/runtime walkero/amigagccondocker:os4-gcc15-3.7.0 make
    cargo build --release
    cargo test --release

Versions are as on the Amiga: major.minor, and minor is the number of commits. `alpaca --version`, Studio's About window and the
Amiga side show it. The Amiga side has the number of the last commit that changed it. Build a release from a clean, full clone.

The first command builds the Amiga side, which the second puts inside `target\release\alpaca.exe`.

`tests/` holds the tests that run on an Amiga: `sample.py` makes an awkward package and damaged copies of it, and
`sample.txt` installs them. `actions.py`, `actions.txt` and `script.txt` do the same for changes to the system, forms and
scripts. `cut.py` cuts the power of a QEMU machine. `undo.py` makes an installer fail and crash at every step. `big.py` and `big.txt` do the same for an installer over 2 GB.

The changes from version to version are in [CHANGES.md](docs/CHANGES.md).

## Licence

MIT, see [LICENSE](LICENSE). Other people's code is listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Gifts

Alpaca is free. If you would like to send a gift, please use
[paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
