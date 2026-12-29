// The version as on the Amiga: major.minor, where minor is the number of commits. With changes that aren't committed yet it is
// the number that the next commit will have, so what was tested and then committed has the right one.
fn git(l: &[&str]) -> Option<String> { let o = std::process::Command::new("git").args(l).output().ok()?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string()) }
const MAJOR: u32 = 1;
fn version() -> String {
    println!("cargo:rerun-if-env-changed=ALPACA_VERSION");
    if let Ok(v) = std::env::var("ALPACA_VERSION") { return v }
    let whole = git(&["rev-parse", "--is-shallow-repository"]).is_some_and(|t| t == "false");
    let Some(n) = git(&["rev-list", "--count", "HEAD"]).filter(|_| whole).and_then(|t| t.parse::<u32>().ok()) else {
        panic!("The version is the number of commits, and git can't tell it here. Use a full clone, or set ALPACA_VERSION, for example to {MAJOR}.100")
    };
    format!("{MAJOR}.{}", n + changes() as u32)
}
fn changes() -> bool { git(&["status", "--porcelain"]).is_none_or(|t| !t.is_empty()) }
// The day of the last commit as AmigaOS writes it, for "version alpaca". ALPACA_DATE is for a build without git.
#[allow(dead_code)]
fn date() -> String {
    println!("cargo:rerun-if-env-changed=ALPACA_DATE");
    let day = std::env::var("ALPACA_DATE").ok().or_else(|| git(&["log", "-1", "--format=%cd", "--date=format:%d.%m.%Y"]).filter(|t| !t.is_empty()));
    day.map_or(String::new(), |t| format!(" ({})", t.split('.').map(|n| n.trim_start_matches('0')).collect::<Vec<_>>().join(".")))
}
