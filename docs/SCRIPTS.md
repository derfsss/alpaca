# Scripts

An installer can have one Lua 5.5 script:

```toml
[scripts]
file = "install.lua"
```

Most installers don't need one. Assigns, startup lines, variables, small text files and commands can all be written in
`alpaca.toml`, and `{town}` there stands for the answer to the question with the id `town`. Use a script to decide
something. `examples/weather` has both.

## When it runs

| Function | When | Typical use |
|---|---|---|
| `start()` | Before the first page | Refuse an unsuitable Amiga, or choose components |
| `check()` | When the user leaves a form with **Next**. From the Shell, once | Look at the answers |
| `plan()` | When the changes are listed, before anything is changed | Add to the plan |

All three are optional.

**`plan()` can run more than once:** the window runs it for the Ready page and again when the installation starts. That does
no harm, because a script never changes anything itself. It adds to the plan, and Alpaca carries that out. So a dry run,
undoing, updating and uninstalling work for a script's changes too, with nothing more to write.

## Functions

| Function | Result |
|---|---|
| `alpaca.value(field)` | The answer to a question. A checkbox gives `"yes"` or `"no"` |
| `alpaca.set(field, answer)` | |
| `alpaca.selected(component)` | true or false |
| `alpaca.select(component, yes)` | Only in `start()` and `check()` |
| `alpaca.drawer()` | The drawer. Only in `plan()`, otherwise nil |
| `alpaca.installed()` | The version that is installed now, or nil |
| `alpaca.exists(path)` | `"file"`, `"drawer"` or false |
| `alpaca.read(path)` | A text file as a string, or nil |
| `alpaca.file_version(path)` | For example `"53.12"`, or nil |
| `alpaca.library(name)` | The version of a library, or nil if this Amiga doesn't have it |
| `alpaca.compare(a, b)` | Compares versions: less than 0, 0, or more than 0 |
| `alpaca.memory()` | All memory, in MB |
| `alpaca.get_variable(name)` | A variable of AmigaOS, or nil |
| `alpaca.size(path)` | The size of a file in bytes, or nil |
| `alpaca.contains(path, text)` | true if this text is somewhere in the file, which can be a program |
| `alpaca.list(drawer)` | The names of everything in a drawer, as a table |
| `alpaca.cards()` | The graphics cards, as a table of texts such as `"1002:67ef"` (vendor and device), or nil if that can't be found out |
| `alpaca.machine()` | The name of the Amiga, and the number of its processor type (`GCIT_Model` in AmigaOS's `exec/exectags.h`) |
| `alpaca.is(word)` | true if this Amiga is that machine, or its processor can do that: `"altivec"`, `"spe"` (the A1222's own instructions), `"a1222"`, `"x5000"`, `"x1000"`, `"sam460"`, `"sam440"`, `"pegasos2"`, `"amigaone"`. Another word is an error. Not in 1.157 and older: there the script stops with "attempt to call a nil value" when it comes to this line |
| `alpaca.lock(component, yes)` | As `select()`, and the user can't change it. Only in `start()` and `check()` |
| `alpaca.describe(component, text)` | Another description, for example why it is locked |
| `alpaca.need(name, yes)` | Is this file of `[[requires]]` with `later = true` missing or not? Instead of comparing versions, for example when only one version is right. A download then replaces what is there. Only in `start()` |
| `alpaca.skip(field)` | Leaves out the form that has this question. Only in `start()`. The answer is then the default, or what `set()` gave |
| `alpaca.say(text)` | Shows a line on the Ready page and at the end |
| `alpaca.stop(text)` | Stops. In `check()`, the user sees the text and stays on the page |

Only in `plan()`:

| Function | Adds to the plan |
|---|---|
| `alpaca.assign(name [, path])` | An assign, by default to the drawer. It is also made at every start of the Amiga |
| `alpaca.startup(line)` | A line in `S:User-Startup` |
| `alpaca.variable(name, value)` | A variable in `ENV:` and `ENVARC:` |
| `alpaca.write(file, text)` | A text file, in the drawer or for example `ENVARC:myapp/settings`. A file that is there with other contents, and isn't from Alpaca or was changed, is kept |
| `alpaca.convert(file, text)` | New contents for a settings file that is there, also if the user changed it. See below |
| `alpaca.replace(file)` | A file of the package, named as in the package, is written whatever version is there. Also `ENVARC:name` after `variable("name", ...)` |
| `alpaca.edit(path, text [, "keep"])` | New contents for a text file that belongs to others. With `"keep"`, uninstalling leaves the change. See below |
| `alpaca.copy(from, to)` | Copies a file of this Amiga |
| `alpaca.remove(path)` | Removes a file. A drawer too, if the package has `backups = true` |
| `alpaca.backup(path)` | With `backups = "ask"`: the old file stays beside the new one, even if the user wants no backups |
| `alpaca.no_backup(path)` | With `backups = true`: what this package replaces or removes there isn't kept as `.bak-date`. Undoing still works |
| `alpaca.run(command)` | A command for after the installation. **Alpaca can't undo what it does** |
| `alpaca.restart(kind)` | The Amiga has to be restarted afterwards: `"warm"`, or `"cold"` for files in `SYS:Kickstart` |

## When a new version has other settings

An update never replaces a settings file that the user changed. If your program can't read its old settings any more, convert
them: read the old file, map each setting to its new one, and give the result to `alpaca.convert()`. If only names are
different, you don't need a script: see `[[convert]]` in the [README](../README.md#settings-with-new-names).

```lua
-- Version 1.1 had lines like "speed 2". Now it is SPEED=fast.
local speeds = { ["1"] = "slow", ["2"] = "normal", ["3"] = "fast" }

function plan()
  local file = "settings/game.cfg"
  local old = alpaca.read(alpaca.drawer() .. "/" .. file)
  if not old or old:find("^FORMAT=2") then return end          -- none, or converted already
  local new = "FORMAT=2\n"
  for key, value in old:gmatch("(%S+) ([^\r\n]*)") do
    if key == "speed" then new = new .. "SPEED=" .. (speeds[value] or "normal") .. "\n"
    elseif key == "name" then new = new .. "PLAYER=" .. value .. "\n" end
  end
  alpaca.convert(file, new)
end
```

- Look at what is in the file, as here, not only at `alpaca.installed()`. After uninstalling, old settings can still be there
  while nothing is installed. The user may also skip a version.
- The old file stays beside the new one, for example as `game.cfg.1.1`, until another version is installed.
- It is part of the plan: a dry run shows it, and if anything goes wrong the old file is back.
- It is for text files. For others, let your program convert them when it starts, or use `[[run]]`, which can't be undone.

## Files that belong to others

Sometimes an installer has to change a file of AmigaOS or remove what an old installer left. `edit()`, `copy()` and `remove()`
do that as part of the plan: a dry run lists it, and if anything goes wrong or the power fails, it is undone.

```lua
function plan()
  local list = alpaca.read("DEVS:mylist")
  if list and not list:find("mydevice", 1, true) then alpaca.edit("DEVS:mylist", list .. "mydevice\n") end
  alpaca.remove("LIBS:myoldname.library")
end
```

- Take paths with the complete name. A file can be changed only once by the same installer. That includes `S:User-Startup`,
  which Alpaca changes itself when the package has assigns or startup lines.
- For lines in `S:Startup-Sequence` or `S:Network-Startup`, use `[[startup]]` in the settings file and not `edit()`. Then the user sees the exact
  lines, the old file is kept, and nothing is changed if the right place is missing. See the [README](../README.md#lines-in-startup-files).
- With `backups = true` in `[package]`, the old file stays as `<name>.bak-<date>`.
- **Uninstalling takes out the lines that `edit()` added.** If the user has changed them since, or they are there more than once, they stay, and
  the user sees which. Lines that the script changed or removed stay as they are, and the user is told so.
- A file that `copy()` made in a place outside the program's drawer is asked about when uninstalling, like the package's own files there. If a
  file was there before, it isn't.
- Uninstalling doesn't bring back what `remove()` removed or `copy()` replaced. With `backups = true` the user has the old file.
- Alpaca first writes all new files, then changes texts, then removes. So a text never names a file that isn't there yet.
- Change only the lines you know, and leave everything else as it is. Test the script on copies of real files.

Lua's `string`, `table` and `math` are there. `io`, `os`, `package`, `debug`, `load` and similar functions are not.

`alpaca build` finds mistakes in the way a script is written. Others, such as a wrong function name, show only when that
line runs, so try every path of your script. The user can stop a script that never ends with **Cancel** or Ctrl-C.
