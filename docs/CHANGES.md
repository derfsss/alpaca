# What has changed for people who make packages

Newest first. The [README](../README.md) describes every setting, and [SCRIPTS.md](SCRIPTS.md) every function for scripts. The settings
themselves are `builder/src/settings.rs`: the builder refuses what isn't there. [FORMAT.md](FORMAT.md) is about the inside of an
installer, and nobody needs it to make a package.

## 1.174

Corrected:

- On a small screen, the question before uninstalling could be wider than the screen, with part of "Cancel" outside it. Alpaca's questions
  have a window of their own now: if the buttons don't fit into one row, they go into more, and a text that is too long can be scrolled.
- After the last program was uninstalled in the Shell, or with the list that `SYS:Alpaca/Alpaca` shows, the empty drawer `SYS:Alpaca` stayed.
  It is removed now, about a second after Alpaca has ended, if nothing at all is in it.

## 1.172

New:

- `RESULT <file>` for installers in the Shell: they write what happened, what the user would have to agree to, and whether a restart is
  needed, for a program that starts them. See the README, "The result for another program".
- `only_on` for files, components, `[[requires]]` and the package: one installer can have versions of a file for an A1222, for AltiVec and for
  all others. See the README, "Files for some Amigas". Studio has a list to tick, and its preview can show another Amiga.
- On an A1222, a usual library never replaces one that is made for its processor, also if both have the same version.
- `alpaca.is(word)` in scripts: is this Amiga an `"a1222"`, or does its processor have `"altivec"`? See `docs/SCRIPTS.md`.

Changed:

- Uninstalling deletes the program's drawer with everything in it, if Alpaca made that drawer. The window tells the user before, and in the Shell it
  needs `AGREE` if there is more in it than what was installed. **Scripts that uninstall may need `AGREE` now.** See the README, "Uninstalling deletes the
  program's drawer".
- The user can also leave the drawer and delete it later: **Leave the drawer** in the window, `KEEPDRAWER` in the Shell.
- `[[settings]]` in the program's drawer can be copied to another place, but not be kept in the drawer.
- All files for special drawers are on one page, which can be scrolled, instead of one question for each drawer.
- Drawers in `LIBS:`, such as `LIBS:Mesa`, have a milder text, because AmigaOS doesn't need them to start.
- On an A1222, a warm restart is a cold one, because a Radeon card didn't start again there after a warm one.

Fixed:

- A library that replaced one with the same version while a program was using it didn't offer a restart, so the old one stayed in use.

## 1.157

New:

- `[[autostart]]` with `program` and `component`: starts with Workbench, as in `SYS:Prefs/WBStartup`. It needs a component that can be left out.
- `[[startup]]` with `file = "Network-Startup"` or `"Startup-Sequence"`, there with `before` or `after`, and `needed`. The user sees the
  lines and has to agree. In the Shell: `AGREE`, or `NOSTARTUP` to install without them.
- `amiupdate = true` in `[output]`: the `.lha` gets an `AutoInstall` for AmiUpdate, if the user doesn't have to agree to anything. In the
  Shell: `UPDATE` only updates what is installed already.
- `package.uninstall = "user"`: no uninstaller. The last page lists what is outside the drawer.
- `uninstall = "remove"`, `"ask"` or `"keep"`, with `reason`, for each thing outside the drawer, and `[[leftover]]` with `path` and
  `reason` for files that the installer didn't make. In the Shell: `UNINSTALL <id> REMOVE 1,3` or `REMOVE ALL`.
- Uninstalling takes out the lines that a script added with `alpaca.edit()`, unless its third word is `"keep"`, and asks about files that
  `alpaca.copy()` made outside the program's drawer.
- Uninstalling also takes out AmigaOS's notes about the program in `ENVARC:AppDir`.
- Alpaca Studio shows its version in the title bar.
- After the user has moved the program's drawer, an update corrects its entries in menus, AmiDock and so on.

An older package is different when it is built again:

- If everything is in the program's drawer, there is no uninstaller and no Uninstall icon, also with `uninstall_icon = true`. A page before
  "Ready" says that the user can delete the drawer, and names the `[[settings]]` in it. A script, `[[run]]`, `[part_of]` or
  anything outside the drawer keeps the uninstaller.

## 1.135

- Alpaca Studio also exists for Windows as an archive. On AmigaOS it says what to do if clib4.library is missing, and uses the font of the user's preferences.
- 1.130 to 1.134 weren't released. 1.134 doesn't start from Workbench with some versions of clib4.library.

## 1.129, the first release on OS4Depot

New since 1.5:

- **Special drawers:** files can go anywhere on `SYS:`. The user has to agree to each special drawer, such as `C:` or `LIBS:`. In the Shell that is `AGREE`.
- **Uninstalling asks about files in shared places** such as `C:` and `LIBS:`. In the Shell: `SHARED REMOVE`.
- `known` in `[[page]]` and `[[licence]]`: well-known licences with their official text. `copy` in `[[licence]]`: the licence is installed as a file.
- `agree = false` in a licence `[[page]]`: a licence that nobody has to agree to. `copyright`, `source` and `notice` fill in what a known licence leaves open.
- `beside` in `[output]`: files that lie beside the installer in the `.lha`.
- `package.suggest`: the installer suggests this place, and the user can choose another.
- `package.instructions = true`: Alpaca writes the text for people who install by hand. `manual = "file"` is for a text of your own.
- `alpaca new <folder> <template>`: templates by kind of software. Alpaca Studio can unpack a finished installer.
- **Alpaca Studio,** with a form for every setting, a preview, a decision tree and templates, for Windows and AmigaOS 4.

An older package is different when it is built again:

- Versions are major.minor, or three numbers. The installer's own version is in Workbench's Information window.
- The Shell needs `AGREE` for special drawers too, not only for licences.

## Limits

- Oldest system: AmigaOS 4.1 Final Edition Update 3.
- Uninstalling doesn't take back what a `[[run]]` command did, or a script with `alpaca.run()`. It doesn't bring back files that a script removed or
  replaced, or lines that it changed.
- Lines can only be added to `S:Startup-Sequence` beside a line that is there exactly once, and not between `If` and `EndIf`.
- An update with files in special drawers, assigns or startup lines can't be installed by AmiUpdate itself, and its RollBack doesn't know
  Alpaca's updates.
- Studio's own window is only in English. Installers can have any language.
