#!/bin/bash
# Builds the Rust toolchain for the AmigaOS versions, in Linux or WSL. It takes long the first time.
#   amiga/toolchain.sh <folder of the Rust fork, on the branch amigaos-volumes-in-paths>
# It becomes the rustup toolchain "amigaos-alpaca". Other toolchains stay as they are.
set -euo pipefail
SRC=$(readlink -f "$1"); HOST=x86_64-unknown-linux-gnu
export PATH="$HOME/.cargo/bin:$SRC/amiga/bin:$PATH" BOOTSTRAP_SKIP_TARGET_SANITY=1
cd "$SRC"
[ -f bootstrap.toml ] || cp amiga/bootstrap.toml.example bootstrap.toml
./x build -j "${JOBS:-8}" compiler/rustc
# Both targets in one call: each call keeps only the targets that it names.
./x build -j "${JOBS:-8}" library/std library/proc_macro library/test --target $HOST,powerpc-unknown-amigaos
rustup toolchain link amigaos-alpaca "$SRC/build/$HOST/stage1"
git log -1 --format='toolchain amigaos-alpaca: %h %s'
