use alpaca::settings::Kind;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = concat!("Alpaca ", env!("CARGO_PKG_VERSION"), ": makes self-running installers for AmigaOS 4

  alpaca new <folder> [<template>]            start a package: simple, choices or full
  alpaca build [<alpaca.toml>] [-o <file>]    make the installer, or an .lha with it and its icon
  alpaca check [<alpaca.toml>]                which files does the package still need?
         ... --trace <file>                   and what did a test run on an Amiga open?
  alpaca tracer [-o <file>]                   write AlpacaTrace, the Amiga program for that test run
  alpaca sum <file>                           the checksum and size of a file, for a download
  alpaca --version | --help");

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // For our own tests: another runtime instead of the built-in one.
    let (words, runtime) = match words[..] {
        [ref rest @ .., "--runtime", file] => (rest.to_vec(), Some(std::fs::read(file).map_err(|e| format!("{file}: {e}"))?)),
        _ => (words, None),
    };
    let (settings, out) = match words[..] {
        ["--version"] => { println!("alpaca {}", env!("CARGO_PKG_VERSION")); return Ok(()) }
        [] | ["--help"] => { println!("{HELP}"); return Ok(()) }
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
    let settings = PathBuf::from(settings);
    let (s, data, sum) = alpaca::build(&settings, runtime.as_deref().unwrap_or(alpaca::RUNTIME))?;
    let name = format!("{}-{}-Install", s.output.name.as_ref().unwrap_or(&s.package.name).replace([' ', '/', ':', '\\'], "-"), s.package.version);
    let installer = alpaca::format::installer_name(&s);
    let folder = alpaca::folder_of(&settings);
    // With -o there is one file, and its name says what it is.
    let make = match out {
        Some(o) => vec![(if o.to_ascii_lowercase().ends_with(".lha") { Kind::Lha } else { Kind::File }, PathBuf::from(o))],
        None => s.output.make.iter().map(|k| (*k, folder.join(if *k == Kind::Lha { format!("{name}.lha") } else { installer.clone() }))).collect(),
    };
    for (kind, file) in make {
        let archive;
        let bytes = if kind == Kind::File { &data } else { archive = alpaca::archive(&s, folder, &installer, &data)?; &archive };
        std::fs::write(&file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        println!("{}: {} files, {} bytes, packed into {}", file.display(), sum.files, sum.unpacked, bytes.len());
    }
    Ok(())
}

fn new(folder: &str, template: &str) -> Result<(), String> {
    for f in alpaca::new::new(folder.as_ref(), template)? { println!("{}", std::path::Path::new(folder).join(f).display()) }
    println!("\nPut your files in, change alpaca.toml, and run \"alpaca build\" in {folder}.");
    Ok(())
}

fn sum(file: &str) -> Result<(), String> {
    let data = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    println!("sha256 = \"{}\"\nsize = {}", alpaca::format::sha256(&data), data.len());
    Ok(())
}

fn tracer(file: &str) -> Result<(), String> {
    std::fs::write(file, alpaca::TRACER).map_err(|e| format!("{file}: {e}"))?;
    println!("{file}: copy it to a test Amiga, never to a user's. Install the package there, start the Amiga again, and run\n  AlpacaTrace TO RAM:seen.txt <its program>\nThen, here: alpaca check --trace seen.txt");
    Ok(())
}

fn check(settings: &str, trace: Option<&str>) -> Result<(), String> {
    let (text, missing) = alpaca::check::report(&alpaca::check(settings.as_ref(), trace.map(AsRef::as_ref))?);
    print!("{text}");
    if missing > 0 { Err(format!("{missing} missing")) } else { Ok(()) }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("alpaca: {e}"); ExitCode::FAILURE }
    }
}
