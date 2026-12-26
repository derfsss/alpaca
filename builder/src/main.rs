use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Alpaca 1.1: makes self-running installers for AmigaOS 4

  alpaca build [<alpaca.toml>] [-o <file>]    make the installer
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
        ["build"] => ("alpaca.toml", None),
        ["build", "-o", o] => ("alpaca.toml", Some(o)),
        ["build", s] if !s.starts_with('-') => (s, None),
        ["build", s, "-o", o] if !s.starts_with('-') => (s, Some(o)),
        _ => return Err(format!("I don't understand that.\n\n{HELP}")),
    };
    let settings = PathBuf::from(settings);
    let (s, data, sum) = alpaca::build(&settings, runtime.as_deref().unwrap_or(alpaca::RUNTIME))?;
    let name = format!("{}-{}-Install", s.package.name.replace([' ', '/', ':', '\\'], "-"), s.package.version);
    let out = out.map(PathBuf::from).unwrap_or_else(|| settings.parent().unwrap_or("".as_ref()).join(name));
    std::fs::write(&out, &data).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{}: {} files, {} bytes, packed into {}", out.display(), sum.files, sum.unpacked, data.len());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("alpaca: {e}"); ExitCode::FAILURE }
    }
}
