//! alpaca.toml. An unknown setting is an error, so a typing mistake is never ignored.
use crate::os::Show;
use crate::files::{check_part, shown};
use serde::Deserialize;
use std::path::Path;

/// The words of only_on: what the processor can do, and machines. runtime/src/machine.c has the same, and a test compares them.
pub const AMIGAS: [(&str, &str); 9] = [("altivec", "AltiVec"), ("spe", "SPE"), ("a1222", "A1222"), ("x5000", "X5000"), ("x1000", "X1000"), ("sam460", "Sam460"), ("sam440", "Sam440"), ("pegasos2", "Pegasos II"), ("amigaone", "AmigaOne")];
/// "A1222, AltiVec" from the words.
pub fn amigas(words: &[String]) -> String { words.iter().map(|w| AMIGAS.iter().find(|a| a.0 == *w).map_or(w.as_str(), |a| a.1)).collect::<Vec<_>>().join(", ") }
/// Amigas to look at in the preview, with what they have. The first stands for all that have none of the words.
pub const EXAMPLES: [(&str, &[&str]); 10] = [("Other Amigas", &[]), ("A1222", &["a1222", "spe"]), ("X5000", &["x5000"]), ("X1000", &["x1000", "altivec"]), ("Sam460", &["sam460"]), ("Sam440", &["sam440"]),
    ("Pegasos II, G4", &["pegasos2", "altivec"]), ("Pegasos II, G3", &["pegasos2"]), ("AmigaOne, G4", &["amigaone", "altivec"]), ("AmigaOne, G3", &["amigaone"])];
/// Is something with this only_on for an Amiga that has these?
pub fn fits(only_on: &[String], amiga: &[&str]) -> bool { only_on.is_empty() || only_on.iter().any(|w| amiga.contains(&w.as_str())) }
impl Settings {
    pub fn knows_amigas(&self) -> bool {
        !self.package.only_on.is_empty() || self.requires.iter().any(|r| !r.only_on.is_empty()) || self.components.iter().any(|c| !c.only_on.is_empty() || c.files.iter().any(|f| !f.only_on.is_empty()))
    }
}
/// One word, or a list.
fn only_on<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, expecting = "only_on needs a word such as \"a1222\", or a list of them")]
    enum Words { One(String), More(Vec<String>) }
    let l = match Words::deserialize(d)? { Words::One(w) => vec![w], Words::More(l) => l };
    let known = || AMIGAS.iter().map(|a| a.0).collect::<Vec<_>>().join(", ");
    if l.is_empty() { return Err(serde::de::Error::custom("only_on is empty: leave it out if it is for all Amigas")) }
    for (i, w) in l.iter().enumerate() {
        if !AMIGAS.iter().any(|a| a.0 == *w) { return Err(serde::de::Error::custom(format!("only_on: \"{w}\" isn't known. Use {}", known()))) }
        if l[..i].contains(w) { return Err(serde::de::Error::custom(format!("only_on has \"{w}\" twice"))) }
    }
    Ok(l)
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub package: Package,
    pub part_of: Option<PartOf>,
    pub earlier: Option<Earlier>,
    #[serde(default, rename = "drawer")]
    pub drawers: Vec<Drawer>,
    #[serde(default)]
    pub look: Look,
    #[serde(default, rename = "page")]
    pub pages: Vec<Page>,
    #[serde(default, rename = "icon")]
    pub icons: Vec<IconFor>,
    #[serde(default)]
    pub output: Output,
    #[serde(default, rename = "licence")]
    pub licences: Vec<Licence>,
    #[serde(default)]
    pub requires: Vec<Requires>,
    #[serde(default)]
    pub ignore: Vec<Ignore>,
    #[serde(default, rename = "assign")]
    pub assigns: Vec<Assign>,
    #[serde(default)]
    pub startup: Vec<Startup>,
    #[serde(default, rename = "variable")]
    pub variables: Vec<Variable>,
    #[serde(default)]
    pub run: Vec<Run>,
    #[serde(default)]
    pub write: Vec<Write>,
    #[serde(default)]
    pub convert: Vec<Convert>,
    #[serde(default)]
    pub settings: Vec<Own>,
    #[serde(default, rename = "menu")]
    pub menus: Vec<MenuEntry>,
    #[serde(default, rename = "dock")]
    pub docks: Vec<DockEntry>,
    #[serde(default, rename = "url")]
    pub urls: Vec<UrlEntry>,
    #[serde(default, rename = "autostart")]
    pub autostarts: Vec<Autostart>,
    #[serde(default, rename = "leftover")]
    pub leftovers: Vec<Leftover>,
    #[serde(default)]
    pub scripts: Scripts,
    #[serde(default, rename = "language")]
    pub languages: Vec<Language>,
    #[serde(default, rename = "component")]
    pub components: Vec<Component>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Package {
    /// The installer refuses to install on other Amigas.
    #[serde(default, deserialize_with = "only_on")]
    pub only_on: Vec<String>,
    pub id: String,
    pub name: String,
    pub version: String,
    pub drawer: String,
    /// Its drawer always goes here, for example "SYS:Documentation". Then the user isn't asked.
    pub place: Option<String>,
    /// The installer suggests this place for the drawer, for example "SYS:", and the user can choose another. Without it, it is Work:.
    pub suggest: Option<String>,
    /// Keep files of others that are replaced, changed or removed, as "<name>.bak-<date>".
    /// With "ask", the user chooses: beside the new files, in a drawer, or not at all.
    #[serde(default)]
    pub backups: Backups,
    /// true, "user" (no uninstaller: the user deletes it by hand), or false for what the Amiga may need to start.
    /// Without anything outside the program's drawer, true is the same as "user".
    #[serde(default)]
    pub uninstall: Uninstall,
    /// Given to every file. Without it each file keeps its own date.
    pub date: Option<toml::value::Datetime>,
    /// An icon in the drawer that uninstalls. Without this setting, there is one if there is any [[icon]].
    pub uninstall_icon: Option<bool>,
    /// A text about installing by hand. Only who unpacks the installer gets it. No page shows it, and it is never installed.
    pub manual: Option<String>,
    /// Alpaca writes that text itself, each time the installer is made. It also says how to remove everything by hand.
    #[serde(default)]
    pub instructions: bool,
    /// After every installation that changes something, and after uninstalling.
    #[serde(default)]
    pub restart: Restart,
}

/// true, false or "ask".
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Backups { Fixed(bool), Word(String) }
impl Default for Backups { fn default() -> Self { Backups::Fixed(false) } }

/// true, false or "user".
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Uninstall { Fixed(bool), Word(String) }
impl Default for Uninstall { fn default() -> Self { Uninstall::Fixed(true) } }
impl Uninstall {
    /// Alpaca does it, with its icon or in the Shell.
    pub fn by_alpaca(&self) -> bool { *self == Uninstall::Fixed(true) }
    pub fn by_user(&self) -> bool { matches!(self, Uninstall::Word(_)) }
}

impl Settings {
    /// What the user has to agree to in each installation, so that AmiUpdate can't do it alone. Then the archive has no AutoInstall, and
    /// AmiUpdate gives it to the user to install by hand.
    pub fn asks_the_user(&self) -> Option<String> {
        let files = self.components.iter().flat_map(|c| &c.files).map(|f| &f.to).chain(self.write.iter().map(|w| &w.file));
        if let Some((at, _)) = files.filter_map(|to| crate::places::special(to)).next() { return Some(format!("files in {at}")) }
        if !self.assigns.is_empty() { return Some("assigns, which are lines in S:User-Startup".into()) }
        self.startup.first().map(|l| format!("lines in {}", l.file.path()))
    }
    /// Whether everything is in the program's own drawer, so that deleting the drawer removes all of it. Any part that the user
    /// can choose counts. What a script or a command does isn't known here, and the drawer of a pack belongs to another program.
    pub fn only_drawer(&self) -> bool {
        let inside = |p: &str| !p.contains(':') && (!p.starts_with('{') || p == "{drawer}" || p.starts_with("{drawer}/"));
        self.package.uninstall != Uninstall::Fixed(false) && self.part_of.is_none() && self.scripts.file.is_none() && self.run.is_empty()
            && self.assigns.is_empty() && self.startup.is_empty() && self.variables.is_empty()
            && self.menus.is_empty() && self.docks.is_empty() && self.urls.is_empty() && self.autostarts.is_empty()
            && self.requires.iter().all(|r| r.download.is_none()) && self.components.iter().all(|c| c.drawer.is_none() && c.files.iter().all(|x| inside(&x.to)))
            && self.write.iter().map(|x| &x.file).chain(self.settings.iter().map(|x| &x.path)).chain(self.leftovers.iter().map(|x| &x.path))
                .chain(self.icons.iter().map(|x| &x.of)).chain(self.licences.iter().filter_map(|x| x.copy.as_ref())).all(|p| inside(p))
    }
    /// Alpaca uninstalls it, with its icon or in the Shell.
    pub fn by_alpaca(&self) -> bool { self.package.uninstall.by_alpaca() && !self.only_drawer() }
    /// It has no uninstaller, and the user deletes its drawer.
    pub fn by_user(&self) -> bool { self.package.uninstall.by_user() || self.only_drawer() }
}

/// What uninstalling does with something outside the program's drawer.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    /// Without a question of its own. In a place that all programs use, the user still sees it first.
    Remove,
    /// The user decides, and it stays without a yes.
    Ask,
    Keep,
}

/// A file or drawer that the installer didn't make, but the program itself or an older version. Uninstalling asks about it.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Leftover {
    pub path: String,
    /// What it is, for the user who decides.
    pub reason: Option<String>,
}

/// A program in Workbench's context menu, if the user has the commodity ContextMenus.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct MenuEntry {
    pub name: String,
    pub program: String,
    /// The submenu it goes into, which has to be there. Without it, it is not in a submenu.
    #[serde(default)]
    pub submenu: String,
    /// The entry it stands before. Without it, or if there is none, it is the last one.
    #[serde(default)]
    pub before: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// A program or docky in AmiDock.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct DockEntry {
    pub name: String,
    pub program: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// A program that Workbench starts each time, as in SYS:Prefs/WBStartup.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Autostart {
    pub program: String,
    /// It has to be one that the user can leave out, because the user decides what starts with the Amiga.
    pub component: String,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// A program that opens web addresses, in the settings of launch-handler (SYS:Prefs/URL).
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct UrlEntry {
    pub name: String,
    pub program: String,
    #[serde(default = "web")]
    pub protocols: Vec<String>,
    /// {url} is the complete address, {address} the part after the protocol.
    #[serde(default = "whole_address")]
    pub arguments: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}
fn web() -> Vec<String> { ["http", "https", "www"].map(String::from).to_vec() }
fn whole_address() -> String { "\"{url}\"".into() }

/// The program whose drawer this package goes into, for example the game that a pack of levels is for.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct PartOf {
    /// The id in its package.
    pub id: String,
    pub name: String,
    /// A file in its drawer. Shows that it is there if it was installed without Alpaca.
    pub file: String,
}

/// How to find an installation that was made without Alpaca. All names are inside the program's drawer.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Earlier {
    /// The program, by the name it had then. AmigaOS remembers where one of this name was started last.
    pub program: String,
    /// Files that have to be there too, because two programs can have the same name.
    #[serde(default)]
    pub files: Vec<String>,
    /// Files and drawers that are no longer needed. A copy stays.
    #[serde(default)]
    pub remove: Vec<String>,
    /// The names of blocks in S:User-Startup that an older installer made (";BEGIN name").
    #[serde(default)]
    pub startup: Vec<String>,
}

/// A drawer that is made even if nothing is in it.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Drawer {
    pub path: String,
    pub component: Option<String>,
}

/// Which restart the Amiga needs. A warm one doesn't load the files in SYS:Kickstart again.
#[derive(Deserialize, Debug, Default, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Restart {
    /// Alpaca finds out.
    #[default]
    Auto = 0,
    None = 1,
    Warm = 2,
    Cold = 3,
}

/// What happens to a file that is there already and isn't this package's.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Replace {
    /// Only an older version, by the "$VER:" in both. The default outside the drawer.
    Older = 0,
    Always = 1,
    Never = 2,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct IconFor {
    /// {drawer} itself, a file or drawer in it, or one in a system place, like "SYS:Prefs/MyPrefs".
    #[serde(rename = "for")]
    pub of: String,
    pub picture: String,
    pub selected: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<crate::icon::Type>,
    #[serde(default)]
    pub tool: String,
    #[serde(default)]
    pub tooltypes: Vec<String>,
    pub stack: Option<u32>,
    pub component: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind { File, Lha }

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Output {
    #[serde(default = "a_file")]
    pub make: Vec<Kind>,
    /// In the name of the installer, in place of the drawer: Install_<name>.
    pub name: Option<String>,
    /// Files that lie beside the installer in the .lha, such as a text to read first. They aren't installed.
    #[serde(default)]
    pub beside: Vec<String>,
    /// The .lha gets the script AutoInstall, so that AmiUpdate can install an update by itself.
    #[serde(default)]
    pub amiupdate: bool,
}
fn a_file() -> Vec<Kind> { vec![Kind::File] }
impl Default for Output {
    fn default() -> Self { Output { make: a_file(), name: None, beside: Vec::new(), amiupdate: false } }
}

#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub banner: Option<String>,
    /// The icon of the installer itself, in the .lha.
    pub icon: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    Text = 1,
    Licence = 2,
    /// Shown at the end, when everything is installed.
    Finish = 3,
    /// Questions from the developer.
    Form = 4,
    /// Not a page of its own, but shown with the licences: [[licence]].
    #[serde(skip)]
    Notice = 5,
    /// Not a page of its own: a text under the progress bar, for trademarks and copyright. It is also shown with the licences.
    Progress = 6,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Page {
    #[serde(rename = "type")]
    pub kind: PageKind,
    pub file: Option<String>,
    pub title: Option<String>,
    /// A licence that Alpaca knows, by its SPDX name, such as GPL-3.0-or-later. Then file isn't needed.
    pub known: Option<String>,
    /// The year and the holder: 2026 Your Name
    pub copyright: Option<String>,
    /// Where the source code is: a web address, or a place in the package.
    pub source: Option<String>,
    /// The NOTICE file that belongs to it. Only for the Apache License.
    pub notice: Option<String>,
    /// The text is also installed as this file: {drawer}/LICENCE
    pub copy: Option<String>,
    /// For a licence: the user has to agree to it. With false, it is only shown.
    #[serde(default = "yes")]
    pub agree: bool,
    /// For a form: a line above the questions.
    pub intro: Option<String>,
    #[serde(default, rename = "field")]
    pub fields: Vec<Field>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    Text = 1,
    /// "yes" or "no"
    Check = 2,
    Choice = 3,
}

/// {id} stands for the answer in assigns, startup lines, variables, commands and written files.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: FieldKind,
    #[serde(default)]
    pub default: String,
    #[serde(default)]
    pub choices: Vec<String>,
    /// A text that can't be left empty.
    #[serde(default)]
    pub required: bool,
}

/// A small text file, made when installing.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Write {
    pub file: String,
    pub text: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// Settings that have other names since an older version.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Convert {
    pub file: String,
    /// Between a name and its value: "=", another character, or " " for spaces and tabs.
    #[serde(default = "equals")]
    pub separator: String,
    /// "old name" = "new name", or "" if the setting goes away.
    pub names: std::collections::BTreeMap<String, String>,
    pub component: Option<String>,
}
fn equals() -> String { "=".into() }

/// A file or drawer that is the user's own: settings, saved games. Uninstalling offers to copy it first. Outside the program's drawer it can also be kept.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Own {
    pub path: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Scripts {
    pub file: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Language {
    /// Two letters, like de. A page welcome.md is then translated by welcome.de.md.
    pub code: String,
    /// "English text" = "translation"
    pub texts: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The user can't leave it out.
    #[serde(default)]
    pub required: bool,
    /// Whether an optional component is chosen at first.
    #[serde(default = "yes")]
    pub selected: bool,
    /// It has a drawer of its own, called {component} in "to". This is the first suggestion, and the user can choose another.
    pub drawer: Option<String>,
    /// Only these Amigas can use it. The others show it, but it can't be chosen.
    #[serde(default, deserialize_with = "only_on")]
    pub only_on: Vec<String>,
    pub files: Vec<Files>,
}

/// The licence of somebody else's code in the package.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Licence {
    pub name: String,
    pub file: Option<String>,
    /// A licence that Alpaca knows, by its SPDX name, such as GPL-3.0-or-later. Then file isn't needed.
    pub known: Option<String>,
    /// The year and the holder: 2026 Your Name
    pub copyright: Option<String>,
    /// Where the source code is: a web address, or a place in the package.
    pub source: Option<String>,
    /// The NOTICE file that belongs to it. Only for the Apache License.
    pub notice: Option<String>,
    /// The text is also installed as this file: {drawer}/Licences/zlib. The installer then only says where it is.
    pub copy: Option<String>,
}

/// A file that alpaca check found, and that isn't needed.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Ignore {
    pub name: String,
    pub reason: String,
}

/// Checked before anything is changed: a library, or memory in MB.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Requires {
    pub library: Option<String>,
    pub version: Option<String>,
    pub memory: Option<u32>,
    /// A file that isn't a library, for example "FONTS:x.font". Only with later.
    pub file: Option<String>,
    /// The user may install it afterwards, but has to agree to that on a page that lists what is missing.
    #[serde(default)]
    pub later: bool,
    /// The program works without it, except for something that note names. Only with later.
    #[serde(default)]
    pub optional: bool,
    /// What it is, or where to get it. It can have a link.
    pub note: Option<String>,
    /// Alpaca can get it from the internet, if the user wants that. Only with later.
    pub download: Option<Download>,
    /// Only these Amigas need it.
    #[serde(default, deserialize_with = "only_on")]
    pub only_on: Vec<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Download {
    pub from: String,
    pub sha256: String,
    pub size: u64,
    /// Its name in the archive. Without it, the download is the file itself.
    pub file: Option<String>,
    /// Where it goes, if that isn't LIBS: or the name in file.
    pub to: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Assign {
    pub name: String,
    #[serde(default = "drawer")]
    pub path: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// The files that an Amiga runs when it starts.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Default)]
pub enum StartFile { #[default] #[serde(rename = "User-Startup")] User, #[serde(rename = "Network-Startup")] Network, #[serde(rename = "Startup-Sequence")] Sequence }
impl StartFile {
    pub fn path(self) -> &'static str { match self { Self::User => "S:User-Startup", Self::Network => "S:Network-Startup", Self::Sequence => "S:Startup-Sequence" } }
}
/// A line for one of these files.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Startup {
    pub line: String,
    #[serde(default)]
    pub file: StartFile,
    /// In Startup-Sequence: the line of AmigaOS that it goes before or after.
    pub before: Option<String>,
    pub after: Option<String>,
    /// The program can't do without it: if the user doesn't agree, nothing is installed. Not for User-Startup.
    #[serde(default)]
    pub needed: bool,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub component: Option<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

/// A command for after the installation. Alpaca can't undo what it does.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub command: String,
    pub component: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Files {
    pub from: String,
    #[serde(default = "drawer")]
    pub to: String,
    pub protect: Option<String>,
    /// If one of these files is written.
    #[serde(default)]
    pub restart: Restart,
    pub replace: Option<Replace>,
    #[serde(default)]
    pub comment: String,
    /// Only for these Amigas. Another entry can give the same name without it, for all others, or with other words.
    #[serde(default, deserialize_with = "only_on")]
    pub only_on: Vec<String>,
    /// What uninstalling does with it, if it is outside the program's drawer. The user sees reason.
    pub uninstall: Option<Choice>,
    pub reason: Option<String>,
}

fn yes() -> bool {
    true
}

fn drawer() -> String {
    "{drawer}".into()
}

pub fn read(path: &Path) -> Result<Settings, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.show()))?;
    parse(&text).map_err(|e| format!("{}: {e}", path.show()))
}

pub fn parse(text: &str) -> Result<Settings, String> {
    let s: Settings = toml::from_str(text).map_err(|e| e.to_string())?;
    let p = &s.package;
    if p.id.is_empty() || !p.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b)) {
        return Err(format!("package.id \"{}\": use only a-z, 0-9, dots and hyphens, for example org.example.mygame", p.id));
    }
    // The id is also the name of the record on the Amiga, next to the names Alpaca gives to old files.
    if p.id.len() > 100 || p.id.starts_with("alpaca-old-") {
        return Err(format!("package.id \"{}\": it can't be longer than 100 characters or start with alpaca-old-", p.id));
    }
    if !is_version(&p.version) {
        return Err(format!("package.version \"{}\": AmigaOS versions are major.minor, for example 1.1 or 0.159. A third number is possible: 2.7.1", p.version));
    }
    if p.name.is_empty() {
        return Err("package.name is empty".into());
    }
    shown(&p.name)?;
    check_part(&p.drawer)?;
    if let Some(at) = &p.place {
        let wrong = || format!("package.place \"{at}\": use a system place, for example SYS:Documentation");
        let (volume, rest) = at.split_once(':').ok_or_else(wrong)?;
        if !crate::actions::PLACES.contains(&format!("{volume}:").as_str()) { return Err(wrong()) }
        if !rest.is_empty() { for part in rest.split('/') { check_part(part)?; } }
        if s.part_of.is_some() { return Err("package.place can't be used together with [part_of]".into()) }
    }
    if let Some(at) = &p.suggest {
        let wrong = || format!("package.suggest \"{at}\": use a volume or an assign, or a drawer there, for example SYS: or Work:Games");
        let (volume, rest) = at.split_once(':').filter(|x| !x.0.is_empty()).ok_or_else(wrong)?;
        for part in std::iter::once(volume).chain(rest.split('/').filter(|_| !rest.is_empty())) { check_part(part).map_err(|_| wrong())?; }
        if at.len() > 200 { return Err(wrong()) }
        if p.place.is_some() || s.part_of.is_some() { return Err("package.suggest can't be used together with package.place or [part_of], because their drawer is known".into()) }
    }
    if let Some(e) = &s.earlier {
        if p.place.is_some() || s.part_of.is_some() { return Err("[earlier] can't be used together with package.place or [part_of], because their drawer is known".into()) }
        for name in [&e.program].into_iter().chain(&e.files).chain(&e.remove) {
            for part in name.split('/') { check_part(part).map_err(|_| format!("[earlier] \"{name}\": it has to be a name inside the program's drawer"))?; }
        }
        if e.program.rsplit('/').next().unwrap().len() > 100 { return Err("[earlier] program has a name that is too long".into()) }
        if let Some(n) = e.startup.iter().find(|n| n.trim().is_empty() || n.trim() != n.as_str() || n.len() > 100 || n.as_str() == p.id) { return Err(format!("[earlier] startup \"{n}\": use the name that stands after ;BEGIN")) }
    }
    if matches!(&p.backups, Backups::Word(w) if w != "ask") { return Err("package.backups can be true, false or \"ask\"".into()) }
    if p.instructions && p.manual.is_some() { return Err("package.instructions lets Alpaca write the text that package.manual has. Use only one of them".into()) }
    if matches!(&p.uninstall, Uninstall::Word(w) if w != "user") { return Err("package.uninstall can be true, false or \"user\"".into()) }
    if !p.uninstall.by_alpaca() && p.uninstall_icon == Some(true) { return Err("package.uninstall_icon needs uninstall = true".into()) }
    if let Some(n) = &s.output.name { check_part(&format!("Install_{n}"))?; }
    let installer = crate::format::installer_name(&s).to_lowercase();
    let mut names = vec![format!("{installer}.info"), installer];
    for b in &s.output.beside {
        let n = b.rsplit(['/', '\\']).next().unwrap();
        check_part(n).map_err(|e| format!("output.beside: {e}"))?;
        if names.contains(&n.to_lowercase()) { return Err(format!("output.beside: the .lha already has a file named \"{n}\"")) }
        names.push(n.to_lowercase());
    }
    if let Some(h) = &s.part_of {
        if h.id == p.id || h.id.is_empty() { return Err(format!("part_of id \"{}\": it has to be the id of another package", h.id)) }
        if h.name.is_empty() { return Err("part_of name is empty".into()) }
        shown(&h.name)?;
        for part in h.file.split('/') { check_part(part)?; }
    }
    if s.components.is_empty() {
        return Err("there is no [[component]], so nothing would be installed".into());
    }
    if s.pages.iter().filter(|p| p.kind == PageKind::Finish).count() > 1 {
        return Err("there can be only one page of type \"finish\"".into());
    }
    if s.pages.iter().filter(|p| p.kind == PageKind::Progress).count() > 1 {
        return Err("there can be only one page of type \"progress\"".into());
    }
    let mut fields = std::collections::HashSet::new();
    for p in &s.pages {
        let form = p.kind == PageKind::Form;
        if p.kind != PageKind::Licence && (p.known.is_some() || !p.agree) { return Err("known and agree are only for a page of type \"licence\"".into()) }
        one_text(&p.file, [&p.known, &p.copyright, &p.source, &p.notice, &p.copy], "[[page]]", form)?;
        if form == p.fields.is_empty() { return Err("a page of type \"form\" needs [[page.field]], and only that type can have it".into()) }
        if p.fields.len() > 8 { return Err("a form can have 8 fields. Make another page for the rest".into()) }
        for f in &p.fields {
            if f.id.is_empty() || f.id.len() > 40 || !f.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || f.id == "drawer" {
                return Err(format!("field id \"{}\": use only a-z, 0-9 and hyphens, and not \"drawer\"", f.id));
            }
            if !fields.insert(&f.id) { return Err(format!("two fields have the id \"{}\"", f.id)) }
            shown(&f.label)?;
            let good = match f.kind {
                FieldKind::Text => f.choices.is_empty(),
                FieldKind::Check => f.choices.is_empty() && ["", "yes", "no"].contains(&f.default.as_str()),
                FieldKind::Choice => (2..=30).contains(&f.choices.len()) && (f.default.is_empty() || f.choices.contains(&f.default)),
            };
            if !good { return Err(format!("field \"{}\": a choice needs 2 to 30 choices with the default among them, and a check is \"yes\" or \"no\"", f.id)) }
        }
    }
    for l in &s.licences {
        if l.name.trim().is_empty() { return Err(format!("[[licence]] {}: say what it is for in name", l.file.as_deref().or(l.known.as_deref()).unwrap_or_default())) }
        shown(&l.name)?;
        one_text(&l.file, [&l.known, &l.copyright, &l.source, &l.notice, if l.file.is_some() { &None } else { &l.copy }], "[[licence]]", false)?;
        if let Some(c) = &l.copy { crate::known::place(c)?; }
    }
    for t in crate::known::terms(&s) { t.check()?; }
    for i in &s.ignore { if i.reason.trim().is_empty() { return Err(format!("[[ignore]] {}: say why it isn't needed", i.name)) } }
    for l in &s.languages { crate::language::names(&l.code)?; }
    let mut seen = std::collections::HashSet::new();
    if s.components.iter().filter(|c| c.drawer.is_some()).count() > 8 { return Err("no more than 8 components can have a drawer of their own".into()) }
    for c in &s.components {
        if let Some(d) = &c.drawer {
            let good = d.split_once(':').is_some_and(|(v, r)| !v.is_empty() && !r.contains(':') && !r.ends_with('/'));
            if !good || d.len() > 200 { return Err(format!("component \"{}\": drawer \"{d}\" has to be a complete name, for example Work:SDK", c.id)) }
            crate::files::amiga_text(d)?;
        }
        if !seen.insert(&c.id) {
            return Err(format!("two components have the id \"{}\"", c.id));
        }
        if c.id.is_empty() || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || c.id == "all" {
            return Err(format!("component id \"{}\": use only a-z, 0-9 and hyphens, and not \"all\"", c.id));
        }
        shown(&c.name)?;
        shown(&c.description)?;
        // Such as "Start with the Amiga": then something else has to belong to it.
        let of = |x: &Option<String>| x.as_deref() == Some(c.id.as_str());
        let more = s.autostarts.iter().any(|x| x.component == c.id) || s.menus.iter().any(|x| of(&x.component)) || s.docks.iter().any(|x| of(&x.component)) || s.urls.iter().any(|x| of(&x.component))
            || s.assigns.iter().any(|x| of(&x.component)) || s.startup.iter().any(|x| of(&x.component)) || s.variables.iter().any(|x| of(&x.component));
        if c.files.is_empty() && !more {
            return Err(format!("component \"{}\" has no files", c.id));
        }
    }
    Ok(s)
}

/// A page or licence has either a file or a known licence, and only that one has the rest of these.
fn one_text(file: &Option<String>, known: [&Option<String>; 5], of: &str, form: bool) -> Result<(), String> {
    if form && file.is_some() { return Err("a page of type \"form\" has fields, not a file".into()) }
    if file.is_some() && known[0].is_some() { return Err(format!("a {of} can't have both file and known")) }
    if file.is_none() && known[0].is_none() && !form { return Err(format!("a {of} needs a file")) }
    if known[0].is_none() && known.iter().any(|k| k.is_some()) { return Err(format!("{of}: copyright, source, notice and copy are only for a licence with known")) }
    Ok(())
}

/// 0.159 is fine for a beta. 0.0 means that there is no version.
fn is_version(v: &str) -> bool {
    let part = |s: &str| !s.is_empty() && (s == "0" || !s.starts_with('0')) && s.len() < 6 && s.bytes().all(|b| b.is_ascii_digit());
    let n = v.split('.').count();
    v != "0.0" && v != "0.0.0" && (n == 2 || n == 3) && v.split('.').all(part)
}

/// Seconds since 1 January 1978, as AmigaOS counts them.
pub fn amiga_date(d: &toml::value::Datetime) -> Result<u32, String> {
    let date = d.date.ok_or("package.date needs a day, for example 2026-12-26")?;
    let (y, m, day) = (date.year as i64, date.month as i64, date.day as i64);
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 + (m2 * 306 + 5) / 10 + day - 1 - 722_390;
    let t = d.time.map_or(0, |t| t.hour as i64 * 3600 + t.minute as i64 * 60 + t.second as i64);
    u32::try_from(days * 86400 + t).map_err(|_| "package.date must be between 1978 and 2114".into())
}

/// A date as MS-DOS stored it, in an .lha.
#[derive(Debug, Clone, Copy)]
pub struct DosDate(pub u32);
pub fn dos_date(d: Option<&toml::value::Datetime>) -> Result<DosDate, String> {
    let Some(d) = d else { return Ok(DosDate((46 << 9 | 1 << 5 | 1) << 16)) }; // no date is given, so always the same one
    let date = d.date.ok_or("package.date needs a day, for example 2026-12-26")?;
    let t = d.time.map_or(0, |t| (t.hour as u32) << 11 | (t.minute as u32) << 5 | t.second as u32 / 2);
    let year = (date.year as u32).checked_sub(1980).filter(|y| *y < 128).ok_or("package.date is too early for an .lha")?;
    Ok(DosDate((year << 9 | (date.month as u32) << 5 | date.day as u32) << 16 | t))
}
