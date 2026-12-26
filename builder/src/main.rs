use alpaca::settings::Kind;
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Alpaca 1.1: makes self-running installers for AmigaOS 4

  alpaca build [<alpaca.toml>] [-o <file>]    make the installer, or an .lha with it and its icon
  alpaca check [<alpaca.toml>]                which files does the package still need?
  alpaca --version | --help";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // For our own tests: another runtime instead of the built-in one.
    let (words, runtime) = match words[..] {
        [ref rest @ .., "--runtime", file] => (rest.to_vec(), Some(std::fs::read(file).map_err(|e| format!("{file}: {e}"))?)),
        _ => (words, None),
    };
    let (settings, out) = match words[..] {
        ["--version"] => { println!("alpaca 1.1"); return Ok(()) }
        [] | ["--help"] => { println!("{HELP}"); return Ok(()) }
        ["check"] => return check("alpaca.toml"),
        ["check", s] if !s.starts_with('-') => return check(s),
        ["build"] => ("alpaca.toml", None),
        ["build", "-o", o] => ("alpaca.toml", Some(o)),
        ["build", s] if !s.starts_with('-') => (s, None),
        ["build", s, "-o", o] if !s.starts_with('-') => (s, Some(o)),
        _ => return Err(format!("I don't understand that.\n\n{HELP}")),
    };
    let settings = PathBuf::from(settings);
    let (s, data, sum) = alpaca::build(&settings, runtime.as_deref().unwrap_or(alpaca::RUNTIME))?;
    let name = format!("{}-{}-Install", s.package.name.replace([' ', '/', ':', '\\'], "-"), s.package.version);
    let folder = settings.parent().unwrap_or("".as_ref());
    // With -o there is one file, and its name says what it is.
    let make = match out {
        Some(o) => vec![(if o.to_ascii_lowercase().ends_with(".lha") { Kind::Lha } else { Kind::File }, PathBuf::from(o))],
        None => s.output.make.iter().map(|k| (*k, folder.join(if *k == Kind::Lha { format!("{name}.lha") } else { name.clone() }))).collect(),
    };
    for (kind, file) in make {
        let archive;
        let bytes = if kind == Kind::File { &data } else { archive = alpaca::archive(&s, folder, &name, &data)?; &archive };
        std::fs::write(&file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        println!("{}: {} files, {} bytes, packed into {}", file.display(), sum.files, sum.unpacked, bytes.len());
    }
    Ok(())
}

fn check(settings: &str) -> Result<(), String> {
    let (text, missing) = alpaca::check::report(&alpaca::check(settings.as_ref())?);
    print!("{text}");
    if missing > 0 { Err(format!("{missing} missing")) } else { Ok(()) }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("alpaca: {e}"); ExitCode::FAILURE }
    }
}
