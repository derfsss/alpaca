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
4. Number of files (4 bytes). For each: name and comment (strings), size (8), protection bits as AmigaOS has them (4),
   date in seconds since 1 January 1978 (4), SHA-256 of the contents (32).

Names use `/` between drawers and are always inside the chosen drawer.

## Blocks

The files' contents, one after another in the order of the index, are cut into blocks of 4 MiB (the last may be smaller).
The runtime accepts blocks up to 16 MiB. Each block is packed by itself:

| Method | Meaning |
|---|---|
| 0 | Stored |
| 1 | An XZ stream with LZMA2, with or without the PowerPC filter, and no check of its own |

The builder uses whichever is smallest.

## Checks

The runtime refuses the installer unless every checksum, size and position fits. It does that before it writes anything.
The checksums cover the whole file, the runtime included. They find damage, but don't prove who made the package.

Version 1 is not final until Alpaca 1.1 is released. Later stages add components, pages and scripts to the index.
