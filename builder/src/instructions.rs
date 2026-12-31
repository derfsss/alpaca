//! Writes the text about installing and removing a package by hand, from its settings. Who unpacks the installer gets it.
use crate::actions::version;
use crate::files::Entry;
use crate::settings::{Restart, Settings, StartFile};

/// For places with more files than this, the text only says where their names are.
const MANY: usize = 60;

/// In lines that fit.
fn wrapped(t: &str) -> String {
    let mut out = String::new();
    let mut n = 0;
    for w in t.split(' ') {
        if n > 0 && n + w.chars().count() > 70 { out.push('\n'); n = 0 } else if n > 0 { out.push(' '); n += 1 }
        out += w;
        n += w.chars().count();
    }
    out
}

pub fn text(s: &Settings, files: &[Entry]) -> String {
    let p = &s.package;
    let top = if ["system", "components"].contains(&p.drawer.to_lowercase().as_str()) { "Program" } else { &p.drawer };
    let name = |f: &Entry| f.name.iter().map(|b| *b as char).collect::<String>();
    let only = |c: &Option<String>| c.as_ref().and_then(|id| s.components.iter().find(|c| c.id == *id)).filter(|c| !c.required).map_or(String::new(), |c| format!("   (only for \"{}\")", c.name));
    let of = |n: usize| s.components.get(n).filter(|c| !c.required).map_or(String::new(), |c| format!("   (only for \"{}\")", c.name));
    // In the drawer it is only a name. Anywhere else it is complete.
    let drawer = |f: &str| if f.contains(':') || f.starts_with("{drawer}") { f.to_string() } else { format!("{{drawer}}/{f}") };
    let list = |l: Vec<String>| l.into_iter().map(|l| format!("     {}\n", l.replace('\n', "\n       "))).collect::<String>();

    let mut system: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for f in files {
        let n = name(f);
        let Some((place, _)) = n.split_once(':') else { continue };
        let mut line = (n.clone(), of(f.component));
        if !f.only_on.is_empty() { line.1 += &format!("   (only for {})", crate::settings::amigas(&f.only_on)) }
        match system.iter_mut().find(|x| x.0 == place) { Some(x) => x.1.push(line), None => system.push((place.to_string(), vec![line])) }
    }
    let inside = files.iter().any(|f| !f.name.contains(&b':') && !f.name.starts_with(b"{"));
    let icon = files.iter().any(|f| f.name == b"{drawer}.info");
    let own: Vec<_> = s.components.iter().filter(|c| c.drawer.is_some()).collect();
    let names = |all: &[(String, Vec<(String, String)>)]| all.iter().flat_map(|(place, l)| {
        if l.len() > MANY { vec![format!("{place}: {} files. Their names are in System/{place}", l.len())] } else { l.iter().map(|x| format!("{}{}", x.0, x.1)).collect() }
    }).collect::<Vec<_>>();

    // ---- what it needs
    let mut need = Vec::new();
    for r in &s.requires {
        if let Some(m) = r.memory { need.push(format!("{m} MB of memory")) }
        let Some(what) = r.library.as_ref().or(r.file.as_ref()) else { continue };
        let mut l = what.clone();
        if let Some(v) = &r.version { l += &format!(" {v} or newer") }
        if r.optional { l += " (it also works without)" }
        if !r.only_on.is_empty() { l += &format!(" (only for {})", crate::settings::amigas(&r.only_on)) }
        if let Some(d) = &r.download { l += &format!("\n{}", d.from) }
        need.push(l);
    }

    // ---- installing
    let mut steps: Vec<String> = Vec::new();
    if let Some(h) = &s.part_of { steps.push(format!("{} has to be there already. The drawer it is in is called {{drawer}} below.\n", h.name)) }
    if inside || icon {
        let what = if s.part_of.is_some() { format!("Copy everything in \"{top}\" into {{drawer}}.\n") } else {
            let to = p.place.as_ref().map_or(p.suggest.as_ref().map_or("a place that you like".into(), |x| format!("a place that you like, for example {x}")), |x| format!("{x}{}", if x.ends_with(':') { "" } else { "/" }));
            format!("Copy the drawer \"{top}\"{} to\n   {to}. Its new place is called {{drawer}} below.\n", if icon { format!(" and \"{top}.info\"") } else { String::new() })
        };
        steps.push(what);
    }
    for c in &own { steps.push(format!("Copy what is in \"Components/{}\" to {}, or to another place you like.{}\n", c.id, c.drawer.as_deref().unwrap_or(""), if c.required { String::new() } else { format!("\n   This is \"{}\", which is optional.", c.name) })) }
    if files.iter().any(|f| !f.only_on.is_empty()) { steps.push("A drawer whose name begins with \"Only for\" has files for some Amigas. If yours is\n   one of them, copy these too, after the others and over them.\n".into()) }
    if !system.is_empty() {
        let mut t = String::from("Copy the files in \"System\" to these places. If a file is there already, compare\n   the versions first: never replace a newer one by an older one, and keep a copy\n   of each file that you replace.\n");
        t += &list(names(&system));
        let known: Vec<_> = files.iter().filter(|f| f.name.contains(&b':')).filter_map(|f| { let v = version(&f.data, &f.name); (!v.is_empty()).then(|| format!("{} {}", name(f), String::from_utf8_lossy(&v))) }).collect();
        if !known.is_empty() && known.len() <= MANY { t += "   The versions in this package:\n"; t += &list(known) }
        steps.push(t);
    }
    let optional: Vec<_> = s.components.iter().enumerate().filter(|(_, c)| !c.required && c.drawer.is_none()).collect();
    for (i, c) in optional {
        let l: Vec<_> = files.iter().filter(|f| f.component == i && !f.name.contains(&b':')).map(|f| drawer(&name(f))).collect();
        if l.is_empty() { continue }
        let n = l.len();
        steps.push(format!("\"{}\" is optional. If you don't want it, delete {}:\n{}", c.name, if n > 1 { "these files again" } else { "this file again" }, if n > MANY { list(vec![format!("{n} files. \"File details.txt\" has their names")]) } else { list(l) }));
    }
    if let Some(e) = &s.earlier && !e.remove.is_empty() { steps.push(format!("If an older version is in the drawer, delete these from it:\n{}", list(e.remove.iter().map(|f| drawer(f)).collect()))) }
    if !s.drawers.is_empty() { steps.push(format!("Make these drawers, if they aren't there:\n{}", list(s.drawers.iter().map(|d| format!("{}{}", d.path, only(&d.component))).collect()))) }
    if !s.write.is_empty() { steps.push(format!("Make these text files:\n{}", list(s.write.iter().map(|w| format!("{}{}\n{}", w.file, only(&w.component), w.text.trim_end())).collect()))) }
    for c in &s.convert { steps.push(format!("If you have settings of an older version in {}, some names in it are new:\n{}", c.file, list(c.names.iter().map(|(a, b)| if b.is_empty() { format!("{a} isn't used any more") } else { format!("{a} is now {b}") }).collect()))) }
    let mut startup: Vec<String> = s.assigns.iter().map(|a| format!("Assign {}: \"{}\"{}", a.name.trim_end_matches(':'), a.path, only(&a.component))).collect();
    startup.extend(s.startup.iter().filter(|l| l.file == StartFile::User).map(|l| format!("{}{}", l.line, only(&l.component))));
    let others: Vec<String> = s.startup.iter().filter(|l| l.file != StartFile::User).map(|l| format!("{}{}\n  in {}{}", l.line, only(&l.component), l.file.path(), match (&l.before, &l.after) { (Some(b), _) => format!(", before the line {b}"), (_, Some(a)) => format!(", after the line {a}"), _ => ", at the end".into() })).collect();
    if !startup.is_empty() { steps.push(format!("Add {} at the end of S:User-Startup:\n{}", if startup.len() == 1 { "this line" } else { "these lines" }, list(startup.clone()))) }
    if !others.is_empty() { steps.push(format!("Add these to files that start the Amiga. Keep a copy of each file first, because a\n   wrong line can keep the Amiga from starting:\n{}", list(others.clone()))) }
    if !s.variables.is_empty() { steps.push(format!("Set these variables, in ENV: and ENVARC: both:\n{}", list(s.variables.iter().map(|v| format!("{} = {}{}", v.name, v.value, only(&v.component))).collect()))) }
    if !s.menus.is_empty() { steps.push(format!("If you like, add this to Workbench's context menu:\n{}", list(s.menus.iter().map(|m| format!("{}: {}{}", m.name, m.program, only(&m.component))).collect()))) }
    if !s.docks.is_empty() { steps.push(format!("If you like, add this to AmiDock, by dropping its icon there:\n{}", list(s.docks.iter().map(|m| format!("{}: {}{}", m.name, m.program, only(&m.component))).collect()))) }
    if !s.autostarts.is_empty() { steps.push(format!("If you want it to start with the Amiga, add this in SYS:Prefs/WBStartup:\n{}", list(s.autostarts.iter().map(|m| m.program.clone()).collect()))) }
    if !s.urls.is_empty() { steps.push(format!("If you like, add this in SYS:Prefs/URL, so that it opens addresses:\n{}", list(s.urls.iter().map(|m| format!("{}: {} ({}){}", m.name, m.program, m.protocols.join(", "), only(&m.component))).collect()))) }
    if !s.run.is_empty() { steps.push(format!("Enter {} in a Shell:\n{}", if s.run.len() == 1 { "this command" } else { "these commands" }, list(s.run.iter().map(|r| format!("{}{}", r.command, only(&r.component))).collect()))) }
    let cold = p.restart == Restart::Cold || s.components.iter().any(|c| c.files.iter().any(|f| f.restart == Restart::Cold));
    let restart = cold || p.restart == Restart::Warm || p.restart != Restart::None && (!system.is_empty() || !s.startup.is_empty() || !s.assigns.is_empty());
    let again = if cold { "Switch the Amiga off and on again.\n" } else { "Restart the Amiga, so that it uses the changes.\n" };
    if restart { steps.push(again.into()) }

    // ---- removing
    let mut undo: Vec<String> = Vec::new();
    undo.push("Quit the program, if it is running.\n".into());
    if !startup.is_empty() { undo.push(format!("Delete {} from S:User-Startup:\n{}", if startup.len() == 1 { "this line" } else { "these lines" }, list(startup))) }
    if !others.is_empty() { undo.push(format!("Delete these from the files that start the Amiga:\n{}", list(others))) }
    if !s.variables.is_empty() { undo.push(format!("Delete these variables:\n{}", list(s.variables.iter().flat_map(|v| [format!("ENV:{}", v.name), format!("ENVARC:{}", v.name)]).collect()))) }
    let mut places: Vec<String> = Vec::new();
    if !s.menus.is_empty() { places.push("Workbench's context menu".into()) }
    if !s.docks.is_empty() { places.push("AmiDock".into()) }
    if !s.autostarts.is_empty() { places.push("SYS:Prefs/WBStartup".into()) }
    if !s.urls.is_empty() { places.push("SYS:Prefs/URL".into()) }
    if !places.is_empty() { undo.push(format!("Take its entries out again. They are in:\n{}", list(places))) }
    let mut others = names(&system);
    others.extend(s.write.iter().filter(|w| !w.file.starts_with("{drawer}")).map(|w| w.file.clone()));
    if !others.is_empty() { undo.push(format!("Delete these files, but not those that another program needs too. If you\n   kept a copy of an older file, put it back:\n{}", list(others))) }
    let settings: Vec<_> = s.settings.iter().map(|x| x.path.clone()).collect();
    if !settings.is_empty() { undo.push(format!("These are your own settings and files. Copy them to another place if you want\n   to keep them, or delete them:\n{}", list(settings))) }
    let told = |letter: u8, what: &str| {
        let l: Vec<_> = crate::actions::choices(s, files).unwrap_or_default().into_iter().filter(|a| a.b[0] == letter).map(|a| {
            let key: String = a.b[1..].iter().map(|b| *b as char).collect();
            let name = match key.split_once('\t') { Some((_, n)) => format!("{n}, in {}", if key.starts_with("menu") { "the context menu" } else if key.starts_with("dock") { "AmiDock" } else if key.starts_with("auto") { "SYS:Prefs/WBStartup" } else { "SYS:Prefs/URL" }), None => ["line ", "nets ", "seqs "].iter().find_map(|k| key.strip_prefix(k)).map_or(key.clone(), String::from) };
            let why = String::from_utf8_lossy(&a.a).into_owned();
            if why.is_empty() { name } else { format!("{name}\n{}", wrapped(&why)) }
        }).collect();
        (!l.is_empty()).then(|| format!("{what}:\n{}", list(l)))
    };
    undo.extend([(b'k', "Leave these where they are"), (b'a', "Think about these before you delete them"), (b'x', "The program or an older version may have made these. Delete them only if\n   nothing else needs them")].iter().filter_map(|x| told(x.0, x.1)));
    if s.part_of.is_some() {
        let l: Vec<_> = files.iter().filter(|f| !f.name.contains(&b':') && !f.name.starts_with(b"{")).map(|f| drawer(&name(f))).collect();
        if !l.is_empty() { undo.push(format!("Delete only these files of it. The rest belongs to {}:\n{}", s.part_of.as_ref().unwrap().name, if l.len() > MANY { list(vec![format!("{} files. \"File details.txt\" has their names", l.len())]) } else { list(l) })) }
    } else if inside || icon { undo.push(format!("Look whether anything of your own is in {{drawer}}. Then delete the drawer{}.\n", if icon { " and its icon" } else { "" })) }
    for c in &own { undo.push(format!("Delete the drawer to which you copied \"Components/{}\", if nothing else is in it.\n", c.id)) }
    if restart { undo.push(if cold { again.into() } else { "Restart the Amiga.\n".to_string() }) }

    // ---- together
    let numbered = |l: Vec<String>| l.into_iter().enumerate().map(|(i, t)| format!("{}{}. {t}\n", if i < 9 { " " } else { "" }, i + 1)).collect::<String>().replace("\n   ", "\n    ");
    let mut t = format!("{} {}: installing and removing it by hand\n\nThe installer does all of this by itself. This text is for people who unpacked it\nand want to copy the files themselves.\n\n", p.name, p.version);
    if !need.is_empty() { t += "WHAT IT NEEDS\n\n"; t += &list(need); t.push('\n') }
    t += "INSTALLING\n\n";
    t += &numbered(steps);
    if s.scripts.file.is_some() { t += "The installer also has a script, which can do more, depending on the Amiga. That\ncan't be described here, so use the installer if you can.\n\n" }
    t += "REMOVING\n\n";
    if s.by_user() {
        t += "There is no uninstaller, also if the installer did the work.\n\n";
        t += &numbered(undo);
    } else if s.by_alpaca() {
        let icon = p.uninstall_icon.unwrap_or(!s.icons.is_empty());
        t += &format!("Only do this if you installed it by hand. If the installer did it, start\n{}.\nIt knows what was changed.\n\n", if icon { "\"Uninstall\" in the program's drawer, or the program Alpaca in SYS:Alpaca" } else { "the program Alpaca in the drawer SYS:Alpaca" });
        t += &numbered(undo);
    } else { t += "This package isn't made to be removed, because the Amiga may need it to start.\nDon't delete its files unless you know what replaces them.\n\n" }
    if t.contains("{drawer}") { t += &format!("{{drawer}} is the place of the program's drawer{}.", if p.place.is_none() && s.part_of.is_none() { format!(", for example {}{top}", p.suggest.as_ref().map_or("Work:".into(), |x| if x.ends_with(':') { x.clone() } else { format!("{x}/") })) } else { String::new() }) }
    if s.pages.iter().any(|p| p.fields.iter().any(|f| t.contains(&format!("{{{}}}", f.id)))) { t += "\nAnother word in { } is an answer that you would give to the installer:\n"; t += &list(s.pages.iter().flat_map(|p| &p.fields).filter(|f| t.contains(&format!("{{{}}}", f.id))).map(|f| format!("{{{}}}  {}", f.id, f.label.replace('_', ""))).collect()) }
    t.trim_end().to_string() + "\n"
}
