# Package format, version 1

An installer is one file: the runtime (an AmigaOS program), the blocks, the index and the trailer. Nothing lies between
them. Numbers are unsigned and big-endian. Positions count from the start of the file.

A **string** is a 16-bit length, that many ISO 8859-1 characters, and a zero byte that the length doesn't count.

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
2. Strings: package id, name, version, drawer.
3. Number of blocks (4 bytes). For each: position (8), packed size (4), unpacked size (4), method (1), SHA-256 of the
   packed data (32).
4. Number of components (4 bytes). For each: id, name, description (strings), and flags (1): 1 required, 2 chosen at first.
5. Number of resources (4 bytes). For each: 0 for a page text or 1 for a picture (1), width and height (2 each, 0 for a
   text), size (4).
6. The banner (4 bytes): 1 more than the number of its resource, or 0 if there is none.
7. Number of pages (4 bytes). For each: kind (1): 1 text, 2 licence, 3 finish; title (string); number of its text (4).
8. Number of files (4 bytes). For each: name and comment (strings), number of its component (2), size (8), protection bits as AmigaOS has them (4),
   date in seconds since 1 January 1978 (4), SHA-256 of the contents (32).

Names use `/` between drawers and are always inside the chosen drawer.

## Blocks

The resources and then the files' contents, one after another in the order of the index, are cut into blocks of 4 MiB (the last may be smaller).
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
| `v`, `b` | Line of a plain text, empty line of a plain text |
| `i` | A picture. The rest of the line is the number of its resource |

Inside a line, byte 1 switches bold and byte 2 italic. A link is byte 3, the address, byte 4, the text, byte 5.
Pictures are rows of alpha, red, green and blue, one byte each.

Version 1 is not final until Alpaca 1.1 is released. Later stages add scripts and more to the index.
