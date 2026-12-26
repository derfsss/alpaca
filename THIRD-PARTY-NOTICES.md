# Other people's code

## In this repository

- `third_party/lua`: Lua 5.5.1 from <https://www.lua.org/ftp/lua-5.5.1.tar.gz>, without `luac.c`. MIT licence, at the end
  of `lua.h`. Copyright (C) 1994-2026 Lua.org, PUC-Rio. Part of every installer (without
  its `os`, `io`, `package` and `debug` libraries), and of the builder.
- `third_party/xz-embedded`: the unpacker of XZ Embedded v20240322 from
  <https://github.com/tukaani-project/xz-embedded>. Its licence is in `COPYING`. Part of every installer.

## In the Windows builder

flate2, globset, liblzma, png, serde, sha2, toml, walkdir, and what they use. The full list with every licence text is
[LICENCES-BUILDER.txt](LICENCES-BUILDER.txt), written by `builder/licences.py`. It has to go with `alpaca.exe`.
