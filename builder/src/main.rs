use alpaca::os::{self, At, Show};
use std::path::Path;
use std::process::ExitCode;

/// AmigaOS looks for these in the file, for the stack and for "version alpaca", and takes the first ones. The Amiga programs in
/// here have their own, so these stand before all other data. --version prints it, which also keeps it in the program.
const TEXT: &str = concat!("\0$STACK: 1000000\0$VER: alpaca ", env!("ALPACA_VERSION"), env!("ALPACA_DATE"), "\0");
#[cfg_attr(target_os = "amigaos", unsafe(link_section = ".text.alpaca_version"))]
static VERSION: [u8; TEXT.len()] = *TEXT.as_bytes().first_chunk().unwrap();

// On AmigaOS the output isn't UTF-8.
macro_rules! print { ($($t:tt)*) => { os::say(&format!($($t)*), false) } }
macro_rules! println { ($($t:tt)*) => { os::say(&(format!($($t)*) + "\n"), false) } }
macro_rules! eprintln { ($($t:tt)*) => { os::say(&(format!($($t)*) + "\n"), true) } }

const HELP: &str = concat!("Alpaca ", env!("ALPACA_VERSION"), ": creates installers for AmigaOS 4 software

  alpaca new <folder> [<template>]            start a package for this kind of software
  alpaca build [<alpaca.toml>] [-o <file>]    make the installer, or an .lha with it and its icon
  alpaca check [<alpaca.toml>]                which files does the package still need?
         ... --trace <file>                   and what did a test run on an Amiga open?
  alpaca templates                            the kinds of software that \"new\" knows
  alpaca instructions [alpaca.toml]           the text about installing and removing it by hand
  alpaca licences                             the licences that Alpaca knows, with their texts
  alpaca tracer [-o <file>]                   write AlpacaTrace, the Amiga program for that test run
  alpaca sum <file>                           the checksum and size of a file, for a download
  alpaca --version | --help");

fn run() -> Result<(), String> {
    let args: Vec<String> = os::arguments();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // For our own tests: another runtime instead of the built-in one.
    let (words, runtime) = match words[..] {
        [ref rest @ .., "--runtime", file] => (rest.to_vec(), Some(std::fs::read(os::path(file)).map_err(|e| format!("{file}: {e}"))?)),
        _ => (words, None),
    };
    let (settings, out) = match words[..] {
        ["--version"] => { println!("{}", String::from_utf8_lossy(std::hint::black_box(&VERSION)).trim_matches('\0').rsplit("$VER: ").next().unwrap()); return Ok(()) }
        [] | ["--help"] => { println!("{HELP}"); return Ok(()) }
        ["templates"] => { for t in &alpaca::new::TEMPLATES { println!("{:<12}{}", t.name, t.about) } return Ok(()) }
        ["instructions"] => { print!("{}", alpaca::instructions(Path::new("alpaca.toml"))?); return Ok(()) }
        ["instructions", file] => { print!("{}", alpaca::instructions(&os::path(file))?); return Ok(()) }
        ["licences"] => { licences(); return Ok(()) }
        ["check"] => return check("alpaca.toml", None),
        ["check", "--trace", t] => return check("alpaca.toml", Some(t)),
        ["check", s] if !s.starts_with('-') => return check(s, None),
        ["check", s, "--trace", t] if !s.starts_with('-') => return check(s, Some(t)),
        ["new", folder] if !folder.starts_with('-') => return new(folder, "simple"),
        ["new", folder, template] if !folder.starts_with('-') => return new(folder, template),
        ["sum", file] => return sum(file),
        ["tracer"] => return tracer("AlpacaTrace"),
        ["tracer", "-o", o] => return tracer(o),
        ["build"] => ("alpaca.toml", None),
        ["build", "-o", o] => ("alpaca.toml", Some(o)),
        ["build", s] if !s.starts_with('-') => (s, None),
        ["build", s, "-o", o] if !s.starts_with('-') => (s, Some(o)),
        _ => return Err(format!("I don't understand that.\n\n{HELP}")),
    };
    let (sum, written) = alpaca::write(&os::path(settings), runtime.as_deref().unwrap_or(alpaca::RUNTIME), out.map(os::path).as_deref())?;
    for (file, size) in written { println!("{}: {} file{}, {} bytes, packed into {size}", file.show(), sum.files, if sum.files == 1 { "" } else { "s" }, sum.unpacked) }
    if let Some(n) = sum.note { println!("note: {n}") }
    Ok(())
}

fn new(folder: &str, template: &str) -> Result<(), String> {
    for f in alpaca::new::new(&os::path(folder), template)? { println!("{}", os::path(folder).at(f).show()) }
    println!("\nPut your files in, change alpaca.toml, and run \"alpaca build\" in {folder}.");
    Ok(())
}

fn licences() {
    println!("For known = \"...\" in a [[page]] of type \"licence\" or a [[licence]]:\n");
    for k in alpaca::known::all() {
        let names = if k.asks_later() { format!("{0}-or-later, {0}-only", k.id) } else { k.id.clone() };
        let asks: Vec<_> = [(k.asks_copyright(), "copyright"), (k.asks_source(), "source")].iter().filter(|a| a.0).map(|a| a.1).collect();
        println!("{names}\n    {}, by {}\n    {}{}", k.title(), k.by, k.origin(), if asks.is_empty() { String::new() } else { format!("\n    It needs {}", asks.join(" and ")) });
    }
}

fn sum(file: &str) -> Result<(), String> {
    let data = std::fs::read(os::path(file)).map_err(|e| format!("{file}: {e}"))?;
    println!("sha256 = \"{}\"\nsize = {}", alpaca::format::sha256(&data), data.len());
    Ok(())
}

fn tracer(file: &str) -> Result<(), String> {
    std::fs::write(os::path(file), alpaca::TRACER).and_then(|_| os::program(&os::path(file))).map_err(|e| format!("{file}: {e}"))?;
    println!("{file}: copy it to a test Amiga, never to a user's. Install the package there, start the Amiga again, and run\n  AlpacaTrace TO RAM:seen.txt <its program>\nThen, here: alpaca check --trace seen.txt");
    Ok(())
}

fn check(settings: &str, trace: Option<&str>) -> Result<(), String> {
    let (text, missing) = alpaca::check::report(&alpaca::check(&os::path(settings), trace.map(os::path).as_deref())?);
    print!("{text}");
    if missing > 0 { Err(format!("{missing} missing")) } else { Ok(()) }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("alpaca: {e}"); ExitCode::FAILURE }
    }
}
