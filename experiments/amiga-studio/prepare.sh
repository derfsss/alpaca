export PATH="$HOME/.cargo/bin:$PATH"; W=$HOME/alpaca-probe; P=/mnt/c/msys64/home/rich_/Projects; H=$W/cargo-home
mkdir -p $H/registry; du -sh /mnt/c/Users/rich_/.cargo/registry/{index,cache}
rsync -a /mnt/c/Users/rich_/.cargo/registry/index /mnt/c/Users/rich_/.cargo/registry/cache $H/registry/
mkdir -p $W/patches; rsync -a $P/harper-os4/patches/libc $W/patches/; cp $P/rust-amigaos4-crate/tools/ppc-amigaos-gcc $W/ldgcc; chmod +x $W/ldgcc
cd $W; printf '[workspace]\nresolver = "3"\nmembers = ["builder"]\n[patch.crates-io]\nlibc = { path = "patches/libc" }\n[profile.release]\nstrip = "debuginfo"\n' > Cargo.toml
export CARGO_HOME=$H ALPACA_VERSION=1.96 AMIGA_GCC_IMAGE=walkero/amigagccondocker:os4-gcc15
export CC_powerpc_unknown_amigaos=$W/ldgcc CFLAGS_powerpc_unknown_amigaos="-mcrt=clib4 -maix-struct-return" CARGO_TARGET_POWERPC_UNKNOWN_AMIGAOS_LINKER=$W/ldgcc
docker images walkero/amigagccondocker --format '{{.Tag}}'
cargo +amigaos build --offline --release --target powerpc-unknown-amigaos -p alpaca > $W/out.txt 2>&1; echo "cargo $?"; grep -E "^(error|warning)" -A8 $W/out.txt | head -60; tail -5 $W/out.txt | cut -c1-400; ls -la target/powerpc-unknown-amigaos/release/ | head
