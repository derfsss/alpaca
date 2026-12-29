# Other people's code

## In this repository

- `third_party/lua`: Lua 5.5.1 from <https://www.lua.org/ftp/lua-5.5.1.tar.gz>, without `luac.c`. MIT licence, at the end
  of `lua.h`. Copyright (C) 1994-2026 Lua.org, PUC-Rio. Part of every installer (without
  its `os`, `io`, `package` and `debug` libraries), and of the builder.
- `third_party/xz-embedded`: the unpacker of XZ Embedded v20240322 from
  <https://github.com/tukaani-project/xz-embedded>. Its licence is in `COPYING`. Part of every installer.
- `third_party/downloader`: only the licences of what is linked into the downloader, `alpaca-fetch`: curl 8.21.0, OpenSSL 3.5.7
  (Apache License 2.0) and zlib 1.3.2, as they are in the compiler's image `walkero/amigagccondocker:os4-gcc15-3.7.0`. Part of
  every installer that can download something, which shows these licences too, and so of the builder.

- `third_party/rust`: only the licences of two parts of Rust's standard library, which is in every program that is written in Rust.

## In the Windows builder

What every installer has, Rust's standard library, flate2, globset, liblzma, png, serde, sha2, toml, walkdir, and what they use. The full list with every licence text is
[LICENCES-BUILDER.txt](LICENCES-BUILDER.txt), written by `builder/licences.py`. It has to go with `alpaca.exe`.

## In Alpaca Studio

The builder with everything above, egui, wgpu, winit, rfd, and what they use, and the font DejaVu Sans 2.37. The full list is
[LICENCES-STUDIO.txt](LICENCES-STUDIO.txt), written by the same script. It is inside `AlpacaStudio.exe`: Project, About.

## In the programs for AmigaOS

`alpaca` and `AlpacaStudio` have the same parts without wgpu and winit, and also the crate amigaos4 and the start of clib4. The full list is
[LICENCES-AMIGA.txt](LICENCES-AMIGA.txt), written by `builder/licences.py amiga`. It has to go with them. Studio has it in Project, About.

All programs for AmigaOS, also the runtime in each installer, have small parts of GCC's own library `libgcc` in them. It is under the GPL 3 with
the GCC Runtime Library Exception, which allows this under any licence and asks for no notice in the program.
