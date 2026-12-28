// When this program was made and from what, for its About window: several copies with the same version can be told apart.
use std::{process::Command, time::{SystemTime, UNIX_EPOCH}};
fn git(l: &[&str]) -> Option<String> { let o = Command::new("git").args(l).output().ok()?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string()) }
fn main() {
    for f in ["build.rs", "src", "fonts", "Cargo.toml", "../builder/src", "../builder/licences", "../build/runtime", "../Cargo.lock", "../LICENCES-STUDIO.txt", "../.git/logs/HEAD"] {
        if std::path::Path::new(f).exists() { println!("cargo:rerun-if-changed={f}") }
    }
    let s = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (mut year, mut day) = (1970, s / 86400);
    let leap = |y: u64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    while day >= 365 + leap(year) as u64 { day -= 365 + leap(year) as u64; year += 1 }
    let mut month = 0;
    let long = [31, 28 + leap(year) as u64, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while day >= long[month] { day -= long[month]; month += 1 }
    let names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let from = git(&["rev-parse", "--short", "HEAD"]).map_or(String::new(), |h| format!(", {h}{}", if git(&["status", "--porcelain"]).is_none_or(|t| !t.is_empty()) { " with changes" } else { "" }));
    println!("cargo:rustc-env=STUDIO_MADE={} {} {year}, {:02}:{:02} UTC{from}", day + 1, names[month], s / 3600 % 24, s / 60 % 60);
}
