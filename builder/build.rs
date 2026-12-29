// The finished runtime goes into the builder, so developers need no compiler and no Amiga.
use std::{env, path::Path};
include!("version.rs");
fn main() {
    println!("cargo:rustc-env=ALPACA_VERSION={}", version());
    println!("cargo:rustc-env=ALPACA_DATE={}", date());
    // Studio's files too: a change there makes the next number for both, unless the number is given.
    if env::var_os("ALPACA_VERSION").is_none() { for f in ["../studio/src", "../amiga"] { println!("cargo:rerun-if-changed={f}") } }
    for f in ["build.rs", "version.rs", "src", "licences", "templates", "../.git/logs/HEAD"] { if Path::new(f).exists() { println!("cargo:rerun-if-changed={f}") } }
    let from = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../build/runtime/alpaca-runtime");
    println!("cargo:rerun-if-changed={}", from.display());
    if !from.exists() {
        panic!("{} is missing. Build it first: see README.md, Building.", from.display());
    }
    let tracer = from.with_file_name("AlpacaTrace");
    println!("cargo:rerun-if-changed={}", tracer.display());
    if !tracer.exists() { panic!("{} is missing. Build it with the runtime", tracer.display()) }
    println!("cargo:rustc-env=ALPACA_TRACER={}", tracer.canonicalize().unwrap().display());
    let fetcher = from.with_file_name("alpaca-fetch");
    println!("cargo:rerun-if-changed={}", fetcher.display());
    if !fetcher.exists() { panic!("{} is missing. Build it with the runtime", fetcher.display()) }
    println!("cargo:rustc-env=ALPACA_FETCHER={}", fetcher.canonicalize().unwrap().display());
    // The runtime's own Lua, to check scripts with.
    let lua = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../third_party/lua");
    let files = std::fs::read_dir(&lua).unwrap().map(|f| f.unwrap().path());
    let mut files: Vec<_> = files.filter(|f| f.extension().is_some_and(|e| e == "c") && !f.ends_with("lua.c")).collect();
    files.sort();
    println!("cargo:rerun-if-changed={}", lua.display());
    cc::Build::new().files(files).include(&lua).warnings(false).compile("alpacalua");
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|t| t == "amigaos") { cc::Build::new().file("src/break.c").compile("alpacabreak"); }
    println!("cargo:rustc-env=ALPACA_RUNTIME={}", from.canonicalize().unwrap().display());
}
