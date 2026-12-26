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
| `alpaca.run(command)` | A command for after the installation. **Alpaca can't undo what it does** |

Lua's `string`, `table` and `math` are there. `io`, `os`, `package`, `debug`, `load` and similar functions are not.

`alpaca build` finds mistakes in the way a script is written. Others, such as a wrong function name, show only when that
line runs, so try every path of your script. The user can stop a script that never ends with **Cancel** or Ctrl-C.
