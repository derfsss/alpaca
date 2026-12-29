# alpaca and Alpaca Studio on AmigaOS 4, a trial (29 December 2026)

Not part of the product. `eframe` and `rfd` are stand-ins that let Studio compile without a window: it draws some frames on the
CPU, measures them and writes the last one as a picture. `prepare.sh` and `build.sh` are the commands that were used, in WSL with
the `amigaos` Rust toolchain, on a copy of this repository. They have paths of one PC and stubs that must not be in a real
program. Results: `docs/AMIGA.md`.
