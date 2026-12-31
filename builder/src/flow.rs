//! Everything that can happen in the installer, level by level: a level is one of its pages, and a case is what the user may meet
//! there. It follows make_steps(), walk() and plan() in runtime/src/window.c. No window code is here.
use crate::preview::{Body, Line, Row, Span, Step, fill};
use crate::settings::{Backups, FieldKind, PageKind, Restart, Settings};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Then { /** The next level */ Next, /** The installer ends */ End, /** The same page again */ Stay, /** Only back to an earlier page, or the end */ Back }
/// A requester over the page.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask { pub text: String, pub buttons: Vec<String> }
#[derive(Debug, Clone, PartialEq)]
pub struct Case {
    pub name: String,
    /// When it happens, and what it means.
    pub about: String,
    /// False if the page is left out.
    pub shown: bool,
    /// What the page shows then, if that is something else than usual.
    pub body: Option<Body>,
    /// The buttons in the middle and at the right, if they are others than usual. An empty one can't be pressed.
    pub next: Option<String>,
    pub cancel: Option<String>,
    pub ask: Option<Ask>,
    pub then: Then,
    /// The setting that it comes from, such as "page.1". None if Alpaca always does it.
    pub from: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    /// The number of its [[page]], if it is one of those.
    pub page: Option<usize>,
    /// Whether the page can be moved. Alpaca decides where the others are.
    pub moves: bool,
    pub title: String, /** What decides between the cases. Empty if there is only one. */ pub question: String, pub cases: Vec<Case>,
}
/// Where the page of a level goes in the list of [[page]] when it takes the place of another level: from, to.
pub fn moved(levels: &[Level], from: usize, to: usize) -> Option<(usize, usize)> {
    let own = |n: usize| levels.get(n).filter(|l| l.moves).and_then(|l| l.page);
    Some((own(from)?, own(to)?)).filter(|x| x.0 != x.1)
}

fn case(name: &str, about: &str, then: Then) -> Case { Case { name: name.into(), about: about.into(), shown: true, body: None, next: None, cancel: None, ask: None, then, from: None } }
fn plain(t: String) -> Vec<Span> { vec![Span { text: t, ..Default::default() }] }

/// The script without its comments, and the part of it that is one of the functions that Alpaca calls.
fn code(t: &str) -> String { t.lines().map(|l| l.split("--").next().unwrap()).collect::<Vec<_>>().join("\n") }
fn function<'a>(code: &'a str, name: &str) -> &'a str {
    let Some(at) = code.lines().scan(0, |n, l| { let at = *n; *n += l.len() + 1; Some((at, l)) }).find(|(_, l)| l.strip_prefix("function ").is_some_and(|l| l.trim_start().split('(').next().unwrap().trim() == name)).map(|x| x.0) else { return "" };
    let rest = &code[at..];
    &rest[..rest[1..].find("\nfunction ").into_iter().chain(rest[1..].find("\nlocal function ")).min().map_or(rest.len(), |n| n + 1)]
}
/// The text in the first call of alpaca.stop(), if it is written there.
fn stops(part: &str) -> Option<String> {
    let after = part.split_once("alpaca.stop(")?.1.trim_start();
    Some(after.strip_prefix('"').and_then(|t| t.split_once('"')).map_or("...".into(), |t| t.0.into()))
}

/// Which restarts there can be, as in runtime/src/restart.c.
#[derive(Default)]
struct Restarts { /** After every installation that changes something */ always: Option<bool>, /** Depending on what is installed or replaced. true: a cold one */ maybe: Option<bool>, /** A library that may still be in memory */ old: Option<String> }
fn restarts(s: &Settings) -> Restarts {
    let cold = |r| match r { Restart::Cold => Some(true), Restart::Warm => Some(false), _ => None };
    let mut out = Restarts { always: cold(s.package.restart), ..Default::default() };
    for c in &s.components {
        for f in &c.files {
            let to = f.to.to_ascii_lowercase();
            let within = |l: &[&str]| l.iter().any(|d| to.starts_with(d));
            let kind = if f.restart != Restart::Auto { cold(f.restart) } else if within(&["sys:kickstart"]) && s.package.restart != Restart::None { Some(true) } else { None };
            // None is less than a warm one, and that less than a cold one.
            if c.required || s.components.len() == 1 { out.always = out.always.max(kind) } else { out.maybe = out.maybe.max(kind) }
            if f.restart != Restart::Auto || s.package.restart == Restart::None { continue }
            if within(&["devs:monitors", "sys:devs/monitors", "devs:dosdrivers", "sys:devs/dosdrivers", "sys:wbstartup"]) { out.maybe = out.maybe.max(Some(false)) }
            let name = f.from.rsplit('/').next().unwrap();
            let library = [".library", ".gadget", ".image", ".class", ".datatype", ".device"].iter().any(|e| name.to_ascii_lowercase().ends_with(e));
            if out.old.is_none() && (library || name.contains('*') && within(&["libs:", "sys:libs", "sys:classes", "classes:"])) { out.old = Some(if name.contains('*') { "example.library".into() } else { name.into() }) }
        }
    }
    if out.maybe <= out.always { out.maybe = None }
    out
}

pub fn levels(s: &Settings, script: Option<&str>, steps: &[Step], tr: &dyn Fn(&str) -> String) -> Vec<Level> {
    use Then::*;
    let button = |t: &str| tr(t).replace('_', "");
    let ask = |text: String, buttons: &str| Some(Ask { text, buttons: tr(buttons).split('|').map(String::from).collect() });
    let away = |name: &str, about: &str, then| Case { shown: false, ..case(name, about, then) };
    let name = s.package.name.as_str();
    let script = script.map(code).unwrap_or_default();
    let refuses = stops(function(&script, "check"));
    let quit = "\"Cancel\" ends the installer, and nothing has been changed.";
    let page = |title: &str, lines: Vec<String>| Some(Body::Text(std::iter::once(Line::Title(plain(title.into()))).chain(lines.into_iter().map(|l| Line::Text(plain(l)))).collect()));
    let later: Vec<_> = s.requires.iter().filter(|r| r.later).collect();
    let choices = s.components.iter().any(|c| c.drawer.is_some()) || matches!(&s.package.backups, Backups::Word(_));
    let last = steps.len().saturating_sub(1);
    let mut out: Vec<Level> = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let kind = step.page.map(|n| s.pages[n].kind);
        let mut cases = Vec::new();
        let mut question = "";
        if i == last {
            question = "Did it work?";
            let must = |cold: bool| if cold { format!("{} {}", tr("The Amiga needs a cold restart to finish the installation, as if it was switched off and on. Save your work in other programs first."), tr("If nothing happens for a minute after that, switch the Amiga off and on again. Alpaca has finished.")) } else { tr("The Amiga has to be restarted to finish the installation. Save your work in other programs first.") };
            let with = |text: String| match &step.body {
                Body::Text(l) => { let mut l = l.clone(); let at = l.iter().position(|x| matches!(x, Line::Title(_) | Line::Heading(_))).map_or(1, |n| n + 2).min(l.len()); l.insert(at, Line::Text(plain(text))); Some(Body::Text(l)) }
                _ => None,
            };
            let needs = |name: &str, about: &str, cold| Case { body: with(must(cold)), next: Some(button("_Restart now")), cancel: Some(String::new()), ..case(name, &format!("{about} There is no \"Later\", but the user still chooses the moment."), End) };
            let r = restarts(s);
            if let Some(cold) = r.always { cases.push(needs("Installed, with a restart", "Everything is installed, and because of the settings or the files the Amiga has to be restarted. If it was all there already and nothing was changed, the page only has \"Close\".", cold)) }
            else { cases.push(case("Installed", "Everything is installed, and the user closes the installer.", End)) }
            if let Some(cold) = r.maybe { cases.push(needs("Restart needed", if cold { "A file was installed that the Amiga only loads after a cold restart." } else { "Something was installed or replaced that the Amiga only uses after a restart." }, cold)) }
            if r.always.is_none() && script.contains("alpaca.restart(") { cases.push(needs("The script wants a restart", "The script can ask for a restart: alpaca.restart().", script.contains("alpaca.restart(\"cold\""))) }
            if let Some(f) = r.old.filter(|_| r.always.is_none()) { cases.push(Case { body: with(fill(&tr("This Amiga may still use the old version of: %.600s. After a restart it uses the new one. Save your work in other programs first."), &[&f])), next: Some(button("_Restart now")), cancel: Some(button("_Later")), ..case("Restart useful", "In an update: a library was replaced while the Amiga still has the old one in memory. The user can restart now or later.", End) }) }
            let failed = |why: String| page(&tr("Not installed"), vec![why]);
            cases.push(Case { body: failed(format!("{}: Work:", tr("There is not enough free space on"))), cancel: Some(String::new()), ..case("It failed", "Something went wrong while installing, for example a full disk. Everything was put back as it was, and the page says why.", End) });
            cases.push(Case { body: failed(tr("Stopped.")), cancel: Some(String::new()), ..case("The user stopped it", "The user pressed \"Cancel\" while the files were installed. Everything was put back as it was.", End) });
        } else if i + 1 == last {
            cases.push(case("Installing", "The files are installed. \"Cancel\" stops it, and then everything is put back as it was.", Next));
        } else if i + 2 == last {
            question = "Can it be installed?";
            cases.push(case("New installation", &format!("The installer has worked out every change, but hasn't made any yet. \"Install\" starts it. {quit}"), Next));
            if let Body::Text(l) = &step.body {
                let mut l = l.clone();
                l[0] = Line::Title(plain(fill(&tr("Ready to update to %s %s"), &[name, &s.package.version])));
                cases.push(Case { body: Some(Body::Text(l)), ..case("Update", "An older version is there. Files that the user changed and settings are kept. How many files are replaced depends on that version.", Next) });
            }
            let mut newer: Vec<String> = s.package.version.split('.').map(String::from).collect();
            if let Some(n) = newer[0].parse::<u32>().ok() { newer[0] = (n + 1).to_string() }
            cases.push(Case { ask: ask(fill(&tr("Version %.40s is installed, and it is newer.\nThis installer has version %.40s."), &[&newer.join("."), &s.package.version]), "Install the older version|Cancel"), ..case("A newer version is there", "The user decides whether the older one replaces it. \"Cancel\" ends the installer.", Next) });
            cases.push(Case { ask: ask(fill(&tr("Files that are not as they were installed: %lu. They may be damaged, or you changed them.\nPut them back as they were? Your changes to them would be lost."), &["1"]), "Repair|Keep them"), ..case("Installed files were changed", "The same or an older version is there, and some of its files are different now. The user decides whether they are repaired.", Next) });
            let mut asked: Vec<(String, &str, Vec<&str>)> = Vec::new();
            let files = s.components.iter().flat_map(|c| &c.files).map(|f| (f.to.as_str(), f.from.rsplit('/').next().unwrap()));
            let startup = format!("User-Startup{}", tr(" (is changed)"));
            let written = s.write.iter().map(|w| w.file.split_at(w.file.rfind(['/', ':']).map_or(0, |i| i + 1)));
            for (to, file) in files.chain(written).chain((s.startup.iter().any(|l| l.file == crate::settings::StartFile::User) || !s.assigns.is_empty()).then_some(("S:", &*startup))) {
                let Some((at, why)) = crate::places::special(to) else { continue };
                match asked.iter_mut().find(|a| a.0 == at) { Some(a) => a.2.push(file), None => asked.push((at, why, vec![file])) }
            }
            if !asked.is_empty() {
                let mut page = vec![Line::Title(plain(tr("Special drawers"))), Line::Text(plain(fill(&tr("%.200s installs files in drawers that AmigaOS or other programs use. Please look at them before you agree."), &[name])))];
                for (at, why, l) in &asked {
                    page.push(Line::Heading(plain(at.clone())));
                    page.extend(l.iter().map(|f| Line::Item(plain(f.to_string()))));
                    page.push(Line::Text(plain(tr(why))));
                }
                page.push(Line::Text(plain(tr("Nothing has been changed yet. If you don't agree, nothing is installed."))));
                cases.push(Case { body: Some(Body::Text(page)), next: Some(button("I _agree")), ..case("Files for special drawers", "After \"Install\". AmigaOS or other programs use these drawers, so the user has to agree. Alpaca shows this page by itself, and it can be scrolled. \"Back\" goes back, and nothing has been changed.", Next) });
            }
            for file in [crate::settings::StartFile::Network, crate::settings::StartFile::Sequence] {
                let l: Vec<_> = s.startup.iter().filter(|l| l.file == file).collect();
                if l.is_empty() { continue }
                let mut lines = String::new();
                for x in &l {
                    let at = match (&x.before, &x.after) { (Some(b), _) => fill(&tr("Before the line \"%s\":"), &[b.trim()]) + "\n", (_, Some(a)) => fill(&tr("After the line \"%s\":"), &[a.trim()]) + "\n", _ => String::new() };
                    if !lines.contains(&at) { lines += &at }
                    lines += &format!("{}\n", x.line);
                }
                let needed = l.iter().any(|x| x.needed);
                cases.push(Case { ask: ask(fill(&tr("%.100s adds lines to %s:\n\n%.2500s\nYour Amiga runs this file each time it starts. A wrong line can keep it from starting. The old file is kept as %s.before-alpaca.\n\nDo you agree?"), &[name, file.path(), &lines, file.path()]), if needed { "I agree|Cancel" } else { "I agree|Install without them|Cancel" }), ..case(&format!("Lines for {}", file.path()), if needed { "After \"Install\". The program needs these lines, so without the user's yes nothing is installed." } else { "After \"Install\". Without the user's yes the rest is installed, and the last page shows the lines, so that the user can add them." }, Next) });
            }
            cases.push(Case { ask: ask(fill(&tr("These programs are running, and should be ended first:\n%.500s"), &[name]), "They are ended|Go on anyway|Cancel"), ..case("The program is running", "After \"Install\", if a program is running that would be replaced or removed.", Next) });
            cases.push(Case { body: page(&tr("This can't be installed"), vec![format!("{}: Work:", tr("There is not enough free space on"))]), next: Some(String::new()), ..case("It can't be installed", &format!("The page says why, for example too little space{}{}. The user can go back and choose something else, or cancel.", if s.requires.iter().any(|r| !r.later) { ", or a library or memory that is missing" } else { "" }, if script.contains("alpaca.stop(") { ", or what the script found" } else { "" }), Back) });
        } else if i + 3 == last && s.only_drawer() {
            cases.push(case("Uninstalling", &format!("Everything is in the program's drawer, so there is no uninstaller. This page says how to remove the program, and which files are the user's own. {quit}"), Next));
        } else if matches!(step.body, Body::Parts(..)) {
            cases.push(case("Components", &format!("The user chooses what is installed. In an update, what was chosen last time is chosen again. {quit}"), Next));
        } else if let Body::Drawer(rows) = &step.body {
            question = "Is it on this Amiga already?";
            if let Some(h) = &s.part_of {
                question = "Is the other program there?";
                cases.push(case(&format!("{} wasn't found", h.name), &format!("The user shows where {} is. {quit}", h.name), Next));
                let about = format!("Alpaca installed {}, so its drawer is known.", h.name);
                cases.push(if choices { case(&format!("{} was found", h.name), &about, Next) } else { away(&format!("{} was found", h.name), &about, Next) });
            } else if s.package.place.is_some() {
                question = "";
                cases.push(case("Drawers", &format!("Its own drawer always has the same place. The user chooses the rest. {quit}"), Next));
            } else {
                cases.push(case("Not there yet", &format!("The user chooses the drawer. {quit}"), Next));
                let about = "Alpaca installed it before, so its drawer is known and stays the same.";
                cases.push(if choices { case("Alpaca installed it", about, Next) } else { away("Alpaca installed it", about, Next) });
                let place = rows.iter().find_map(|r| if let Row::Drawer(d) = r { Some(d.clone()) } else { None }).unwrap_or_default();
                let found = [Row::Label(tr("This seems to be installed already. Please check if it is the right one:")), Row::Choice(fill(&tr("Update the one in %.300s"), &[&place]))];
                cases.push(Case { body: Some(Body::Drawer(found.into_iter().chain(rows.iter().cloned()).collect())), ..case("A copy was found", if s.earlier.is_some() { "It was installed without Alpaca, or its drawer was moved. \"Update\" is chosen already, but the user checks it, because it is only a guess." } else { "Its drawer was moved since Alpaca installed it. \"Update\" is chosen already, but the user checks it, because it is only a guess." }, Next) });
            }
        } else if kind.is_none() {
            question = "Does the Amiga have the files it needs?";
            let needed = later.iter().any(|r| !r.optional);
            cases.push(case("Files are missing", &format!("The page lists them. To go on, the user has to agree to install them later. {}", if needed { "Without them the program doesn't work." } else { "The program also works without them." }), Next));
            cases.push(away("Nothing is missing", "All the files are there.", Next));
            if later.iter().any(|r| r.download.is_some()) {
                let mut l = vec![Line::Title(plain(tr("Nothing is missing"))), Line::Text(plain(tr("All the files it needs are there now."))), Line::Text(plain(tr("These were downloaded, and will be installed with the program:")))];
                l.extend(later.iter().filter(|r| r.download.is_some()).map(|r| Line::Item(plain(r.library.clone().or(r.file.clone()).unwrap_or_default()))));
                cases.push(Case { body: Some(Body::Text(l)), next: Some(button("_Next")), ..case("They were downloaded", "The user pressed \"Download\" on the page with the missing files, and all of them came.", Next) });
            }
            cases.push(away("The user doesn't agree", "The user presses \"Cancel\". The installer ends, and nothing has been changed.", End));
        } else if kind == Some(PageKind::Licence) && s.pages[step.page.unwrap()].agree {
            question = "Does the user agree?";
            cases.push(case("The user agrees", "The licence. Only \"I agree\" goes on.", Next));
            cases.push(away("The user doesn't agree", "The user presses \"Cancel\". The installer ends, and nothing has been changed.", End));
        } else if kind == Some(PageKind::Form) {
            cases.push(case("As usual", &format!("Your own questions, with the usual answers. In an update they have the answers from last time. {quit}"), Next));
            if let Some(f) = s.pages[step.page.unwrap()].fields.iter().find(|f| f.required && f.kind == FieldKind::Text) {
                question = "Are the answers complete?";
                cases.push(Case { ask: ask(fill(&tr("Please fill in \"%.100s\"."), &[&tr(&f.label)]), "OK"), ..case("An answer is missing", "This question needs an answer. The user stays on this page.", Stay) });
            }
            if let Some(t) = &refuses {
                question = "Are the answers right?";
                cases.push(Case { ask: ask(tr(t), "OK"), ..case("The script refuses an answer", "The script looks at the answers: check(). The user stays on this page.", Stay) });
            }
            // With the name of a question, or with something that is only known on the Amiga.
            let fields = &s.pages[step.page.unwrap()].fields;
            if script.split("alpaca.skip(").skip(1).any(|t| t.trim_start().strip_prefix('"').is_none_or(|t| fields.iter().any(|f| t.split('"').next() == Some(&f.id)))) {
                if question.is_empty() { question = "Is this page needed?" }
                cases.push(away("The script leaves it out", "The script can decide that nobody has to be asked: alpaca.skip().", Next));
            }
        } else {
            cases.push(case("As usual", &format!("{} {quit}", if kind == Some(PageKind::Licence) { "The licence. The user doesn't have to agree to it." } else { "Something to read." }), Next));
        }
        // The settings behind them. What is left without one, Alpaca always does.
        for c in &mut cases {
            let page = || Some(step.page.map_or("page".into(), |n| format!("page.{n}")));
            c.from = match c.name.as_str() {
                n if n.starts_with("The script") => Some("scripts.file".into()),
                "It failed" | "The user stopped it" => None,
                "Installed" => page(),
                "Installed, with a restart" if s.package.restart != Restart::Auto => Some("package.restart".into()),
                _ if i == last => Some("component".into()),
                _ if i + 1 == last => page(),
                _ if i + 2 == last => None,
                _ if i + 3 == last && s.only_drawer() => Some("package.uninstall".into()),
                _ if matches!(step.body, Body::Parts(..)) => Some("component".into()),
                n if matches!(step.body, Body::Drawer(_)) => Some(if s.part_of.is_some() { "part_of" } else if s.package.place.is_some() { "package.place" } else { match n { "A copy was found" => "earlier", "Alpaca installed it" => "package.id", _ => "package.drawer" } }.into()),
                _ if kind.is_none() => Some("requires".into()),
                "An answer is missing" => step.page.and_then(|n| s.pages[n].fields.iter().position(|f| f.required && f.kind == FieldKind::Text).map(|f| format!("page.{n}.field.{f}"))),
                _ => page(),
            };
        }
        // Before the first page.
        if i == 0 {
            if question.is_empty() { question = "Can the installer start?" }
            cases.push(Case { ask: ask(tr("An earlier installation was interrupted, so it was undone first."), "OK"), ..case("An earlier one was interrupted", "The Amiga crashed or was switched off during an earlier installation. It is undone, and then this one begins.", Next) });
            cases.push(Case { ask: ask(format!("{}: SYS:Alpaca", tr("Another installation is running, or this drawer can't be used")), "Unpack the files|Close"), ..case("Another one is running", "Only one installation at a time. The files can still be unpacked.", End) });
            if let Some(t) = stops(function(&script, "start")) { cases.push(Case { ask: ask(tr(&t), "Unpack the files|Close"), from: Some("scripts.file".into()), ..case("The script stops it", "The script looks at the Amiga first: start(). The files can still be unpacked.", End) }) }
            if !s.package.only_on.is_empty() { cases.push(Case { ask: ask(fill(&tr("%.200s can't be installed on this Amiga. It is only for: %.200s"), &[&s.package.name, &crate::settings::amigas(&s.package.only_on)]), "Unpack the files|Close"), from: Some("package.only_on".into()), ..case("It isn't for this Amiga", "The package is only for some Amigas. On the others the files can still be unpacked.", End) }) }
            cases.push(Case { ask: ask(tr("This installer is damaged or incomplete. Please download it again."), "OK"), ..case("The installer is damaged", "For example because its download wasn't complete. Nothing can be installed or unpacked.", End) });
        }
        out.push(Level { page: step.page, moves: i + 2 < last && step.page.is_some(), title: step.title.clone(), question: if cases.len() > 1 { question.into() } else { String::new() }, cases });
    }
    out
}

#[cfg(test)]
mod tests {
    /// What the Amiga shows has the words of the runtime.
    #[test]
    fn the_words_are_those_of_the_runtime() {
        let known = crate::language::own("de");
        let here = include_str!("flow.rs").split("#[cfg(test)]").next().unwrap().replace("\\n", "\n").replace("\\\"", "\u{1}");
        let mut n = 0;
        for (start, l) in ["tr(\"", "button(\"", "), \""].iter().flat_map(|s| here.split(s).skip(1).map(move |l| (*s, l))) {
            let t = l.split('"').next().unwrap().replace('\u{1}', "\"");
            if start == "), \"" && !t.contains('|') { continue }
            assert!(known.contains_key(&t), "the runtime doesn't say \"{t}\"");
            n += 1;
        }
        assert!(n > 25, "{n}");
    }
}
