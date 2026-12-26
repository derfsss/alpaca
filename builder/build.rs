// The finished runtime goes into the builder, so developers need no compiler and no Amiga.
use std::{env, path::Path};
fn main() {
    let from = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../build/runtime/alpaca-runtime");
    println!("cargo:rerun-if-changed={}", from.display());
    if !from.exists() {
        panic!("{} is missing. Build it first: see README.md, Building.", from.display());
    }
    println!("cargo:rustc-env=ALPACA_RUNTIME={}", from.canonicalize().unwrap().display());
}
