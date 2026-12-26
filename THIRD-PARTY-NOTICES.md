# Other people's code

## In this repository

- `third_party/lua`: Lua 5.5.1 from <https://www.lua.org/ftp/lua-5.5.1.tar.gz>, without `luac.c`. MIT licence, at the end
  of `lua.h`. Copyright (C) 1994-2026 Lua.org, PUC-Rio. Tested, but not yet part of an installer.
- `third_party/xz-embedded`: the unpacker of XZ Embedded v20240322 from
  <https://github.com/tukaani-project/xz-embedded>. Its licence is in `COPYING`. Part of every installer.

## In the Windows builder

globset, liblzma, png, serde, sha2, toml, walkdir, and what they use (see `Cargo.lock`), each under its own licence. The full
list has to be written before the first release.
