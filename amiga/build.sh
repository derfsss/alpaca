#!/bin/bash
# Builds alpaca for AmigaOS 4, in Linux or WSL with Docker. First amiga/toolchain.sh, and the runtime (runtime/Makefile).
#   amiga/build.sh <folder for the results>
# The work is done in ~/alpaca-amiga, because a Windows drive is slow from there. Nothing is downloaded: cargo's store has to have
# the crates of Cargo.lock. CRATES is the store to take them from, for example /mnt/c/Users/<name>/.cargo
set -euo pipefail
REPO=$(readlink -f "$(dirname "$0")/.."); OUT=$(readlink -f "$1"); W=$HOME/alpaca-amiga; TARGET=powerpc-unknown-amigaos
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME=$W/cargo-home AMIGA_GCC_IMAGE="${AMIGA_GCC_IMAGE:-clib4-dev:os4-gcc15}"
mkdir -p "$W/cargo-home/registry" "$W/src" "$OUT"
CRATES=${CRATES:-$HOME/.cargo}; rsync -a "$CRATES/registry/index" "$CRATES/registry/cache" "$W/cargo-home/registry/"
rsync -a --delete --exclude /.git --exclude /target --exclude /releases --exclude /Cargo.lock --exclude /Cargo.toml --exclude /patches "$REPO/" "$W/src/"

# The crate libc with AmigaOS in it, as Rust's standard library uses it, under the version that Cargo.lock asks for.
LIBC=$(ls -d "$HOME"/.cargo/git/checkouts/libc-*/4982c2d | head -1)
WANT=$(grep -A1 '^name = "libc"' "$REPO/Cargo.lock" | tr -d '\r' | sed -n 's/^version = "\(.*\)"/\1/p')
# The bindings for AmigaOS, from their own repository beside this one. A changed file gets the time of now: cargo compiles only
# what is newer than its last result, and another version of the crate can have older files.
rsync -a --no-times --checksum --delete --exclude .git --exclude target "${AMIGAOS4_CRATE:-$REPO/../rust-amigaos4-crate}/" "$W/rust-amigaos4-crate/"
mkdir -p "$W/src/patches/libc"; rsync -a --exclude .git --exclude .cargo-ok "$LIBC/" "$W/src/patches/libc/"
sed -i "0,/^version = .*/s//version = \"$WANT\"/" "$W/src/patches/libc/Cargo.toml"
{ sed 's/^members = .*/members = ["builder", "studio"]/' "$REPO/Cargo.toml"; printf '\n[patch.crates-io]\nlibc = { path = "patches/libc" }\neframe = { path = "amiga/window" }\nrfd = { path = "amiga/requesters" }\n\n[profile.release]\n# Never all symbols: AmigaOS does not start such a program.\nstrip = "debuginfo"\n'; } > "$W/src/Cargo.toml"
cp "$REPO/Cargo.lock" "$W/src/Cargo.lock"
# The window tests need the real eframe, so they are not built here.
sed -i '/^\[dev-dependencies\]/,/^$/d' "$W/src/studio/Cargo.toml"

# The same version as the program for Windows. There is no git in the copy.
[ -n "${ALPACA_VERSION:-}" ] || { echo "Set ALPACA_VERSION (and ALPACA_DATE), as in the program for Windows"; exit 1; }
export CC_powerpc_unknown_amigaos="$REPO/amiga/gcc" CARGO_TARGET_POWERPC_UNKNOWN_AMIGAOS_LINKER="$REPO/amiga/gcc"
# This toolchain returns small structures from C as gcc does with this option.
export CFLAGS_powerpc_unknown_amigaos="-mcrt=clib4 -maix-struct-return"
for p in src src/amiga/probe; do
    cd "$W/$p"; CARGO_TARGET_DIR="$W/target" cargo +amigaos-alpaca build --offline --release --target $TARGET
done
cp "$W/target/$TARGET/release/"{alpaca,AlpacaStudio,probe} "$OUT/"
# Messages about a crash name source files. Whose computer this was is nobody's business, so other letters go in its place, as many.
LC_ALL=C sed -i "s#$HOME/#/$(printf '%*s' $((${#HOME} - 1)) '' | tr ' ' x)/#g" "$OUT"/{alpaca,AlpacaStudio,probe}
! LC_ALL=C grep -aqF -e "$HOME" -e "/mnt/c/" "$OUT"/{alpaca,AlpacaStudio,probe} || { echo "error: a path of this computer is still in a program"; exit 1; }
ls -l "$OUT"/{alpaca,AlpacaStudio,probe}
