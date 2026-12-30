#!/bin/bash
# Builds alpaca for AmigaOS 4, in Linux or WSL with Docker. First amiga/toolchain.sh, and the runtime (runtime/Makefile).
#   amiga/build.sh <folder for the results>
# The work is done in ~/alpaca-amiga, because a Windows drive is slow from there. Nothing is downloaded: cargo's store has to have
# the crates of Cargo.lock. CRATES is the store to take them from, for example /mnt/c/Users/<name>/.cargo
set -euo pipefail
REPO=$(readlink -f "$(dirname "$0")/.."); OUT=$(readlink -f "$1"); W=$HOME/alpaca-amiga; TARGET=powerpc-unknown-amigaos
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME=$W/cargo-home AMIGA_GCC_IMAGE="${AMIGA_GCC_IMAGE:-alpaca-os4:clib4-os4depot-2.6}"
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
# The SDK has to be the one of the clib4.library that users have: see sdk-image.sh. The version number doesn't tell.
LIB=$(AMIGA_TOOL=sha256sum "$REPO/amiga/gcc" /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/lib/libpthread.a | cut -d' ' -f1)
[ "$LIB" = "${CLIB4_PTHREAD:-a8a4667f4677407698f8385e27239770e1df1e00acb68dd46c174d38418139c1}" ] || { echo "error: $AMIGA_GCC_IMAGE has another clib4 SDK than OS4Depot's 2.6. Make the image with amiga/sdk-image.sh"; exit 1; }
# Nothing stays that was made with another one.
[ "$(cat "$W/sdk" 2>/dev/null)" = "$LIB" ] || { rm -rf "$W/target/$TARGET" "$W/start"; echo "$LIB" > "$W/sdk"; }
# What is seen if clib4.library is missing: start/start.c in front of clib4's own start.
S=$W/start; G=$REPO/amiga/gcc; mkdir -p "$S"; cp "$REPO/amiga/start/start.c" "$S/"
OWN=$("$G" -mcrt=clib4 -### "$S/start.c" -o "$S/none" 2>&1 | grep -o '[^ "]*/crtbegin\.o' | head -1)
AMIGA_TOOL=ppc-amigaos-objcopy "$G" --redefine-sym _start=clib4_first --redefine-sym main=clib4_main "$OWN" "$S/clib4.o"
read -r V R <<< "$(LC_ALL=C grep -aoE 'clib4\.library [0-9]+\.[0-9]+' "$S/clib4.o" | head -1 | sed 's/.* //; s/\./ /')"
# The documents and the installer name this version too.
[ "$V.$R" = 2.6 ] || { echo "error: programs made with this clib4 need version $V.$R, and not 2.6"; exit 1; }
"$G" -mcrt=clib4 -O2 -Wall -Werror -Wno-pointer-sign -fno-builtin -msdata=none -DVERSION=$V -DREVISION=$R -c "$S/start.c" -o "$S/start.o"
AMIGA_TOOL=ppc-amigaos-ld "$G" -r "$S/clib4.o" "$S/start.o" -o "$S/new.o"
# cargo doesn't know this file, so after a change the programs are made again.
cmp -s "$S/new.o" "$S/crtbegin.o" || { cp "$S/new.o" "$S/crtbegin.o"; find "$W/src" -name main.rs -exec touch {} +; }
export AMIGA_START=$S/crtbegin.o:$OWN
for p in src src/amiga/probe; do
    cd "$W/$p"; CARGO_TARGET_DIR="$W/target" cargo +amigaos-alpaca build --offline --release --target $TARGET
done
cp "$W/target/$TARGET/release/"{alpaca,AlpacaStudio,probe} "$OUT/"
# Messages about a crash name source files. Whose computer this was is nobody's business, so other letters go in its place, as many.
LC_ALL=C sed -i "s#$HOME/#/$(printf '%*s' $((${#HOME} - 1)) '' | tr ' ' x)/#g" "$OUT"/{alpaca,AlpacaStudio,probe}
! LC_ALL=C grep -aqF -e "$HOME" -e "/mnt/c/" "$OUT"/{alpaca,AlpacaStudio,probe} || { echo "error: a path of this computer is still in a program"; exit 1; }
ls -l "$OUT"/{alpaca,AlpacaStudio,probe}
