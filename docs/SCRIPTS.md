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
| `alpaca.say(text)` | Shows a line on the Ready page and at the end |
| `alpaca.stop(text)` | Stops. In `check()`, the user sees the text and stays on the page |

Only in `plan()`:

| Function | Adds to the plan |
|---|---|
| `alpaca.assign(name [, path])` | An assign, by default to the drawer. It is also made at every start of the Amiga |
| `alpaca.startup(line)` | A line in `S:User-Startup` |
| `alpaca.variable(name, value)` | A variable in `ENV:` and `ENVARC:` |
| `alpaca.write(file, text)` | A text file, in the drawer or for example `ENVARC:myapp/settings` |
| `alpaca.convert(file, text)` | New contents for a settings file that is there, also if the user changed it. See below |
| `alpaca.run(command)` | A command for after the installation. **Alpaca can't undo what it does** |
| `alpaca.restart(kind)` | The Amiga has to be restarted afterwards: `"warm"`, or `"cold"` for files in `SYS:Kickstart` |

## When a new version has other settings

An update never replaces a settings file that the user changed. If your program can't read its old settings any more, convert
them: read the old file, map each setting to its new one, and give the result to `alpaca.convert()`.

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

Lua's `string`, `table` and `math` are there. `io`, `os`, `package`, `debug`, `load` and similar functions are not.

`alpaca build` finds mistakes in the way a script is written. Others, such as a wrong function name, show only when that
line runs, so try every path of your script. The user can stop a script that never ends with **Cancel** or Ctrl-C.
