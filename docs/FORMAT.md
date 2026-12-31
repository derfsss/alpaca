# Package format, version 1

An installer is one file: the runtime (an AmigaOS program), the blocks, the index and the trailer. Nothing lies between
them. Numbers are unsigned and big-endian. Positions count from the start of the file.

A **string** is a 16-bit length, that many bytes, and a zero byte that the length doesn't count. Texts for the user are
UTF-8, and the runtime converts them to the character set of the user's Amiga. File names, comments, ids and lines for
AmigaOS are ISO 8859-1.

The first `$VER:` in the file is that of the package, for Workbench's Information window: the builder writes it into 128
bytes that the runtime has for it. The copy in `SYS:Alpaca` gets its original text back.

## Trailer: the last 72 bytes

| Bytes | Contents |
|---|---|
| 8 | `ALPACA01` |
| 8 | Where the blocks start, which is the size of the runtime |
| 8 | Where the index starts |
| 8 | Size of the index |
| 32 | SHA-256 of the index |
| 8 | `ALPACEND` |

## Index

1. Where the blocks start (8 bytes), as in the trailer. SHA-256 of the runtime (32 bytes).
2. Strings: package id, name, version, drawer, and the place that the drawer always goes to, or an empty string. Flags (1 byte):
   1 keep replaced files of others, 2 it can't be uninstalled, 4 the user chooses if and where they are kept, 8 the place is only suggested, and the user can choose another, 16 it has no uninstaller and the user deletes it by hand, 32 everything is in the program's drawer. Then strings: the id and name of the program whose drawer this package goes into, and a
   file in that drawer, or three empty strings.
3. Number of blocks (4 bytes). For each: position (8), packed size (4), unpacked size (4), method (1), SHA-256 of the
   packed data (32).
4. Number of components (4 bytes). For each: id, name, description (strings), flags (1): 1 required, 2 chosen at first,
   and the drawer that is suggested for it, if it has one of its own (string). The names of its files then begin with `{id}/`.
5. Number of resources (4 bytes). For each: 0 for a page text, 1 for a picture, 2 for the downloader (an AmigaOS program), 3 for the licences of what is in the downloader (a page text) (1), width and height (2 each, 0 for a
   text), size (4).
6. The banner (4 bytes): 1 more than the number of its resource, or 0 if there is none.
7. Number of pages (4 bytes). For each: kind (1): 1 text, 2 licence, 3 finish, 4 form, 5 a licence that is only shown with the licences, 6 the text under the progress bar; title (string); number of its text
   (4, and 0 for a form). A form goes on with a line of text (string) and its fields (1). For each field: kind (1): 1 text,
   2 yes or no, 3 choice; 1 if it can't be empty (1); id, label and default (strings); number of choices (1) and the
   choices (strings).
8. The script (4 bytes): 1 more than the number of its resource, or 0.
9. Number of languages (1 byte). For each: its names in AmigaOS with `|` between them (string); number of texts (4), and
   for each the original and the translation (strings); number of pages (4), and for each the number of the original text
   and of the translated one (4 each).
10. Number of actions (4 bytes). For each: kind (1), number of its component or 65535 for always (2), and two strings:

    | Kind | First | Second |
    |---|---|---|
    | 1 assign | Name | Path |
    | 2 startup line | | Line |
    | 3 variable | Name | Value |
    | 4 command | | Command |
    | 5 needs a library | Name | Oldest version |
    | 6 needs memory | | MB |
    | 7 text file | Name | Contents |
    | 8 the user's own | Name of a file or drawer | |
    | 9 restart | | `warm` or `cold` |
    | 10 drawer | Path in the program's drawer | |
    | 11 needed, but can be installed later | Name of a library, or a complete name with `:` | Lowest version (0.0 for any); then, after a space, a note in the form of a page text, in UTF-8 |
    | 22 started with Workbench | Name of the program | The program |
    | 12 entry in the context menu | Name | Program, submenu and the entry it stands before, a line for each; the last two can be empty |
    | 13 entry in AmiDock | Name | Program |
    | 14 new names for settings | File | The character between name and value (a space for spaces and tabs), then a line for each: old name, tab, new name or nothing |
    | 15 download for a kind 11 | The same first string as there | Lines: address, SHA-256, size in bytes, the name in the archive or nothing, the complete name that it is installed as |
    | 16 the program works without a kind 11 | The same first string as there | Empty |
    | 17 program for web addresses | Name | Lines: `APPDIR:` and the program's name, protocol in capitals, arguments as `CMDFORMAT` has them, complete path of the program. One of these for each protocol |

    | 18 file of an earlier installation, made without Alpaca | Name in its drawer; the first is the program | For the program its version in this package, or empty |
    | 19 file or drawer that an earlier installation had | Name in its drawer | |
    | 20 startup lines of an earlier installer | The name after `;BEGIN` | |
    | 21 text about installing by hand, only written when unpacking | | The text |

    | 24 line for another startup file | `n` for S:Network-Startup or `s` for S:Startup-Sequence; `!` if the program needs it, else `-`; for `s` also `b` before or `a` after, and the beginning of the line there | The line |
    | 23 what uninstalling does with one thing | The reason for the user, in UTF-8, or empty | A letter: `a` ask, `k` keep, `r` remove, `x` ask about something that the installer doesn't make. Then the thing, as it is in the record: a complete name, `line `, `nets ` or `seqs ` and a line of S:User-Startup, S:Network-Startup or S:Startup-Sequence, or `menu `, `dock `, `auto `, `link ` with program, tab and name |

    | 25 only for some Amigas | What: `f` and the number of a file, `c` and that of a component, `a` and that of an action, all from 0, or `p0` for the package | Words with spaces between them, one of which has to fit: see `only_on` in the README. Of several files with the same name, the first of these that fits is taken, else the one without |
    | 26 kind of instructions | `f` and the number of a file for a system place | `s` SPE, `f` the usual ones for numbers with a fraction |

    In the second string of 1, 2, 3, 4, 7, 12, 13, 17, 23 and 24, `{drawer}` and `{id of a field}` are filled in on the Amiga.
11. Number of files (4 bytes). For each: name and comment (strings), its version if it is a shared file (string), number of its component (2), size (8), protection bits as AmigaOS has them (4),
   date in seconds since 1 January 1978 (4), the restart it needs (1): 0 the runtime finds out, 1 none, 2 warm, 3 cold; what happens to a file of somebody else (1): 0 replace an older version, 1 replace it always, 2 never; SHA-256 of the contents (32).

Names use `/` between drawers. They are inside the chosen drawer, or start with one of `C:` `CLASSES:` `DEVS:` `ENVARC:`
`FONTS:` `HELP:` `KEYMAPS:` `L:` `LIBS:` `LOCALE:` `MUI:` `PRINTERS:` `REXX:` `S:` `SDK:` `SOBJS:` `SYS:`. Those are shared files: a newer or unknown one that is
there already is not replaced, unless the file says so, and uninstalling asks the user about them.

## Blocks

The resources and then the files' contents, one after another in the order of the index, are cut into blocks of 4 MiB (the last may be smaller).
The builder adds a resource of 1 to 3 bytes that nothing uses when the programs would not start at a multiple of 4: PowerPC
code is packed up to 8% smaller there.
The runtime accepts blocks up to 16 MiB. Each block is packed by itself:

| Method | Meaning |
|---|---|
| 0 | Stored |
| 1 | An XZ stream with LZMA2, with or without the PowerPC filter, and no check of its own |

The builder uses whichever is smallest.

## Checks

The runtime refuses the installer unless every checksum, size and position fits. It does that before it writes anything.
The checksums cover the whole file, the runtime included. They find damage, but don't prove who made the package.

## Page text

Lines that end with a line feed. The first letter of each says what it is:

| Letter | Line |
|---|---|
| `h`, `H` | Large heading, heading |
| `p`, `l` | Paragraph, list item |
| `n` | Item of a numbered list: the number, a dot, a space, the text |
| `v`, `b` | Line of a plain text, empty line of a plain text |
| `i` | A picture. The rest of the line is the number of its resource |

Inside a line, byte 1 switches bold and byte 2 italic. A link is byte 3, the address (or on the last page a document, `{drawer}/name` or a name in a system place), byte 4, the text, byte 5.
Pictures are rows of alpha, red, green and blue, one byte each.

Version 1 is not final until Alpaca 1.1 is released.
