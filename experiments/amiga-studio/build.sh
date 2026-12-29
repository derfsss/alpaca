export PATH="$HOME/.cargo/bin:$PATH"; W=$HOME/alpaca-probe; H=$W/cargo-home; cd $W
export CARGO_HOME=$H ALPACA_VERSION=1.96 AMIGA_GCC_IMAGE=walkero/amigagccondocker:os4-gcc15
export CC_powerpc_unknown_amigaos=$W/ldgcc CFLAGS_powerpc_unknown_amigaos="-mcrt=clib4 -maix-struct-return" CARGO_TARGET_POWERPC_UNKNOWN_AMIGAOS_LINKER=$W/ldgcc
printf 'int __wrap_dirfd(void *d); int __wrap_dirfd(void *d) { (void)d; return 0; }\nint unlinkat(int d, const char *p, int f); int unlinkat(int d, const char *p, int f) { (void)d; (void)p; (void)f; return -1; }\n' > $W/wrap.c; $W/ldgcc -mcrt=clib4 -O2 -c $W/wrap.c -o $W/wrap.o
export CARGO_TARGET_POWERPC_UNKNOWN_AMIGAOS_RUSTFLAGS="-Clink-arg=-Wl,--wrap=dirfd -Clink-arg=$W/wrap.o"
rsync -a /mnt/c/msys64/home/rich_/Temp/Alpaca/os4/shim $W/
sed -i "s/AtomicU64/AtomicUsize/g; s/Found(u64/Found(usize/" studio/src/main.rs; grep -n "AtomicUsize\|\.look\|Found(u64" studio/src/main.rs | head -12
timeout ${1:-105} cargo +amigaos build --offline --release --target powerpc-unknown-amigaos -p alpaca -p alpaca-studio > $W/out2.txt 2>&1; echo "cargo $?"; grep -E "^error" -A9 $W/out2.txt | head -60; tail -2 $W/out2.txt | cut -c1-300
cp target/powerpc-unknown-amigaos/release/alpaca target/powerpc-unknown-amigaos/release/AlpacaStudio /mnt/c/msys64/home/rich_/Temp/Alpaca/os4/ 2>/dev/null; ls -la target/powerpc-unknown-amigaos/release/ | grep -i "alpaca" | grep rwx
