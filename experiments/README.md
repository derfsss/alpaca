# Experiments

Throwaway tests that proved the ideas behind Alpaca on 26 December 2026. Not product code.
Results are in `docs/DESIGN.md`, "What has been proved".

- `single-file/`: a program that reads a package attached to its own file, checks it, and runs a Lua script from it.
  Build: `ppc-amigaos-gcc -mcrt=newlib -O2 spike.c -o spike -llua55 -lz -lm`, strip it, then
  `python -I pack.py spike MyGame-Install 1`. It writes its Workbench log to `Test:alpaca/wb.log`.
- `page/`: a ReAction page with styled text, a picture, links and scrolling. Run `python -I art.py` first (it makes
  `banner.h`). Build: `ppc-amigaos-gcc -mcrt=newlib -O2 page.c -o page -lauto`. `pg1.png` shows the result.

Image: `walkero/amigagccondocker:os4-gcc15`.
