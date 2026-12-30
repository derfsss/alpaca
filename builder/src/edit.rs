//! Changes single settings in alpaca.toml and leaves everything else in it as it is: comments, order, and settings that the
//! program with the window doesn't show. No window code is here, so every kind of window can use it.
//!
//! A setting is named by its way through the file, for example "component.0.files.2.from".
use crate::os::Show;
use std::path::{Path, PathBuf};
use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum Val { Text(String), Yes(bool), Number(i64), Date(String), List(Vec<String>), /** A whole { a = 1, b = 2 } */ Table(Vec<(String, Val)>) }
impl From<&str> for Val { fn from(s: &str) -> Val { Val::Text(s.into()) } }
impl From<bool> for Val { fn from(b: bool) -> Val { Val::Yes(b) } }

impl Val {
    fn value(&self) -> Result<Value, String> {
        Ok(match self {
            Val::Text(s) => s.as_str().into(),
            Val::Yes(b) => (*b).into(),
            Val::Number(n) => (*n).into(),
            Val::Date(d) => Value::Datetime(toml_edit::Formatted::new(d.parse().map_err(|_| format!("\"{d}\" isn't a date like 2026-12-28"))?)),
            Val::List(l) => Value::Array(l.iter().collect()),
            Val::Table(l) => { let mut t = InlineTable::new(); for (k, v) in l { t.insert(k, v.value()?); } tidy(&mut t); Value::InlineTable(t) }
        })
    }
}

/// A new table goes after the tables that come before it here.
const ORDER: [&str; 26] = ["package", "part_of", "earlier", "output", "look", "language", "requires", "page", "licence", "component", "drawer", "icon", "write", "convert",
    "settings", "assign", "startup", "variable", "run", "menu", "dock", "autostart", "url", "leftover", "scripts", "ignore"];

enum Node<'a> { Table(&'a Table), Many(&'a ArrayOfTables), Value(&'a Value) }
enum NodeMut<'a> { Table(&'a mut Table), Many(&'a mut ArrayOfTables), Value(&'a mut Value) }

fn find<'a>(doc: &'a DocumentMut, path: &str) -> Option<Node<'a>> {
    path.split('.').try_fold(Node::Table(doc.as_table()), |at, part| {
        let item = |i: &'a Item| match i { Item::Table(t) => Some(Node::Table(t)), Item::ArrayOfTables(m) => Some(Node::Many(m)), Item::Value(v) => Some(Node::Value(v)), Item::None => None };
        match at {
            Node::Table(t) => item(t.get(part)?),
            Node::Many(m) => m.get(part.parse().ok()?).map(Node::Table),
            Node::Value(Value::InlineTable(t)) => t.get(part).map(Node::Value),
            Node::Value(Value::Array(a)) => a.get(part.parse().ok()?).map(Node::Value),
            Node::Value(_) => None,
        }
    })
}
fn find_mut<'a>(doc: &'a mut DocumentMut, path: &str) -> Option<NodeMut<'a>> {
    path.split('.').filter(|p| !p.is_empty()).try_fold(NodeMut::Table(doc.as_table_mut()), |at, part| match at {
        NodeMut::Table(t) => match t.get_mut(part)? { Item::Table(t) => Some(NodeMut::Table(t)), Item::ArrayOfTables(m) => Some(NodeMut::Many(m)), Item::Value(v) => Some(NodeMut::Value(v)), Item::None => None },
        NodeMut::Many(m) => m.get_mut(part.parse().ok()?).map(NodeMut::Table),
        NodeMut::Value(Value::InlineTable(t)) => t.get_mut(part).map(NodeMut::Value),
        NodeMut::Value(Value::Array(a)) => a.get_mut(part.parse().ok()?).map(NodeMut::Value),
        NodeMut::Value(_) => None,
    })
}

fn read(text: &str) -> Result<DocumentMut, String> { text.parse().map_err(|e: toml_edit::TomlError| e.to_string()) }
fn split(path: &str) -> (&str, &str) { path.rsplit_once('.').unwrap_or(("", path)) }
fn nothing(path: &str) -> String { format!("there is no {path}") }

/// For reading: the text as it is now.
pub struct Doc(DocumentMut);
impl Doc {
    pub fn new(text: &str) -> Result<Doc, String> { read(text).map(Doc) }
    pub fn has(&self, path: &str) -> bool { find(&self.0, path).is_some() }
    pub fn text(&self, path: &str) -> Option<String> {
        match find(&self.0, path)? {
            Node::Value(Value::String(s)) => Some(s.value().clone()),
            Node::Value(Value::Datetime(d)) => Some(d.value().to_string()),
            Node::Value(Value::Integer(n)) => Some(n.value().to_string()),
            _ => None,
        }
    }
    pub fn yes(&self, path: &str) -> Option<bool> { match find(&self.0, path)? { Node::Value(v) => v.as_bool(), _ => None } }
    pub fn list(&self, path: &str) -> Vec<String> {
        match find(&self.0, path) { Some(Node::Value(Value::Array(a))) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(), _ => Vec::new() }
    }
    /// The texts in a table with free names, such as translations. An empty path is the file itself.
    pub fn pairs(&self, path: &str) -> Vec<(String, String)> {
        let of = |t: &dyn toml_edit::TableLike| t.iter().filter_map(|(k, v)| Some((k.to_string(), v.as_str()?.to_string()))).collect();
        match if path.is_empty() { Some(Node::Table(self.0.as_table())) } else { find(&self.0, path) } { Some(Node::Table(t)) => of(t), Some(Node::Value(Value::InlineTable(t))) => of(t), _ => Vec::new() }
    }
    /// How many are in a list, of either form.
    pub fn count(&self, path: &str) -> usize {
        match find(&self.0, path) { Some(Node::Many(m)) => m.len(), Some(Node::Value(Value::Array(a))) => a.len(), _ => 0 }
    }
}

/// Puts in a new value, and keeps the comment behind the old one in its column.
fn replace(old: &mut Value, mut new: Value) {
    if let (Value::Array(a), Value::Array(b)) = (&mut *old, &new) { return change_list(a, b) }
    let raw = |r: Option<&toml_edit::RawString>| r.and_then(|r| r.as_str()).unwrap_or("").to_string();
    let (before, mut after) = (raw(old.decor().prefix()), raw(old.decor().suffix()));
    let bare = |v: &Value| v.clone().decorated("", "").to_string().chars().count();
    if let Some(at) = after.find('#') {
        let room = (at + bare(old)).saturating_sub(bare(&new)).max(1);
        after = " ".repeat(room) + &after[at..];
    }
    new.decor_mut().set_prefix(before);
    new.decor_mut().set_suffix(after);
    *old = new;
}

/// One entry of a list, with the lines above it and the comment behind it.
struct Part { value: Value, before: String, after: String }
struct Parts { open: String, parts: Vec<Part>, end: String, lines: bool }
impl Parts {
    fn new(a: &Array) -> Parts {
        let raw = |r: Option<&toml_edit::RawString>| r.and_then(|r| r.as_str()).unwrap_or("").to_string();
        let cut = |s: &str| { let (h, r) = s.split_at(s.find('\n').unwrap_or(0)); (h.to_string(), r.to_string()) };
        let mut p = Parts { open: String::new(), parts: Vec::new(), end: String::new(), lines: false };
        for v in a.iter() {
            let before = raw(v.decor().prefix());
            let (head, rest) = cut(&before);
            match p.parts.last_mut() { Some(last) => last.after += &head, None => p.open = head }
            let behind = raw(v.decor().suffix());
            let (after, end) = if behind.contains('\n') { cut(&behind) } else { (behind, String::new()) };
            p.end = end;
            p.parts.push(Part { value: v.clone().decorated("", ""), before: rest, after });
        }
        let tail = raw(Some(a.trailing()));
        let (head, rest) = cut(&tail);
        match p.parts.last_mut() { Some(last) => last.after += &head, None => p.open = head }
        p.end += &rest;
        p.lines = p.end.contains('\n') || p.parts.iter().any(|x| x.before.contains('\n'));
        if !p.lines && let Some(last) = p.parts.last_mut() { p.end = std::mem::take(&mut last.after) }
        for x in &mut p.parts { if x.after.trim().is_empty() { x.after.clear() } }
        p
    }
    fn new_part(&self, value: Value) -> Part {
        let indent = self.parts.last().and_then(|x| x.before.rsplit_once('\n')).map_or("  ", |x| x.1);
        Part { value, before: if self.lines { format!("\n{indent}") } else { " ".into() }, after: String::new() }
    }
    fn array(self, old: &Array) -> Array {
        let mut a = Array::new();
        let first = old.get(0).and_then(|v| v.decor().prefix()?.as_str()).unwrap_or("").to_string();
        let (mut carry, count) = (self.open, self.parts.len());
        for (i, x) in self.parts.into_iter().enumerate() {
            let before = if self.lines { x.before } else if i == 0 { first.clone() } else { " ".into() };
            a.push_formatted(x.value.decorated(std::mem::take(&mut carry) + &before, ""));
            carry = x.after;
        }
        a.set_trailing_comma(self.lines && count > 0);
        a.set_trailing(carry + &self.end);
        *a.decor_mut() = old.decor().clone();
        a
    }
}
/// Texts that stay in the list keep their lines and comments.
fn change_list(old: &mut Array, new: &Array) {
    let text = |v: &Value| v.as_str().map(String::from);
    if old.iter().map(text).eq(new.iter().map(text)) { return }
    let mut p = Parts::new(old);
    let mut have: Vec<Option<Part>> = std::mem::take(&mut p.parts).into_iter().map(Some).collect();
    let fresh = Parts { open: String::new(), parts: have.iter().flatten().last().map(|x| Part { value: x.value.clone(), before: x.before.clone(), after: String::new() }).into_iter().collect(), end: String::new(), lines: p.lines };
    p.parts = new.iter().map(|v| have.iter_mut().find(|x| x.as_ref().is_some_and(|x| text(&x.value) == text(v))).and_then(Option::take).unwrap_or_else(|| fresh.new_part(v.clone().decorated("", "")))).collect();
    *old = p.array(old);
}

/// Every table in the file with its place in it.
fn each(t: &mut Table, f: &mut dyn FnMut(&mut Table)) {
    f(t);
    for (_, i) in t.iter_mut() { match i { Item::Table(t) => each(t, f), Item::ArrayOfTables(m) => for t in m.iter_mut() { each(t, f) }, _ => {} } }
}
fn places(t: &mut Table) -> Vec<isize> { let mut l = Vec::new(); each(t, &mut |t| l.extend(t.position())); l }

/// Finds the place for a new table at the top level, and makes room there.
fn make_room(doc: &mut DocumentMut, name: &str) -> isize {
    let rank = |n: &str| ORDER.iter().position(|o| *o == n).unwrap_or(ORDER.len());
    let mut after = 0;
    for (k, i) in doc.as_table_mut().iter_mut() {
        if rank(k.get()) > rank(name) { continue }
        let mut look = |t: &mut Table| after = places(t).into_iter().fold(after, isize::max);
        match i { Item::Table(t) => look(t), Item::ArrayOfTables(m) => m.iter_mut().for_each(look), _ => {} }
    }
    each(doc.as_table_mut(), &mut |t| if let Some(p) = t.position().filter(|p| *p > after) { t.set_position(Some(p + 1)) });
    after + 1
}
fn new_table(position: Option<isize>) -> Table { let mut t = Table::new(); t.set_position(position); t.decor_mut().set_prefix("\n"); t }

/// Sets a value, or removes it. A table such as [look] is made if it isn't there.
pub fn set(text: &str, path: &str, to: Option<&Val>) -> Result<String, String> {
    let mut doc = read(text)?;
    let (table, key) = split(path);
    if to.is_some() && !table.is_empty() && !table.contains('.') && !doc.contains_key(table) {
        let at = make_room(&mut doc, table);
        doc.insert(table, Item::Table(new_table(Some(at))));
    }
    let new = to.map(Val::value).transpose()?;
    match (find_mut(&mut doc, table).ok_or_else(|| nothing(table))?, new) {
        (NodeMut::Table(t), None) => { t.remove(key); }
        (NodeMut::Table(t), Some(v)) => match t.get_mut(key) { Some(Item::Value(old)) => replace(old, v), _ => { t.insert(key, Item::Value(v)); } },
        (NodeMut::Value(Value::InlineTable(t)), None) => { t.remove(key); if t.iter().count() > 0 { tidy(t) } }
        (NodeMut::Value(Value::InlineTable(t)), Some(v)) => match t.get_mut(key) { Some(old) => replace(old, v), None => { t.insert(key, v); tidy(t) } },
        _ => return Err(nothing(table)),
    }
    Ok(doc.to_string())
}
/// Sets or removes a text by its name in a file that has only such lines. The name can have dots and spaces, as in a translation.
pub fn set_key(text: &str, key: &str, to: Option<&str>) -> Result<String, String> {
    let mut doc = read(text)?;
    match (to, doc.get_mut(key)) {
        (None, _) => { doc.remove(key); }
        (Some(v), Some(Item::Value(old))) => replace(old, v.into()),
        (Some(v), _) => {
            let first = doc.is_empty();
            doc.insert(key, toml_edit::value(v));
            // Comments in a file without any line stay above the first one.
            if first && let Some(top) = doc.trailing().as_str().map(String::from) && let Some(mut k) = doc.key_mut(key) { k.leaf_decor_mut().set_prefix(top); doc.set_trailing("") }
        }
    }
    Ok(doc.to_string())
}
/// { a = 1, b = 2 } after a key came or went. An inline table has no comments.
fn tidy(t: &mut InlineTable) {
    let count = t.iter().count();
    for (i, (_, v)) in t.iter_mut().enumerate() { v.decor_mut().set_prefix(" "); v.decor_mut().set_suffix(if i + 1 == count { " " } else { "" }) }
    for (mut k, _) in t.iter_mut() { k.leaf_decor_mut().set_prefix(" "); k.leaf_decor_mut().set_suffix(" ") }
}

/// Adds one to a list, at its end: a [[table]], or { } in a list that is written that way.
pub fn add(text: &str, list: &str, values: &[(&str, Val)]) -> Result<String, String> {
    let mut doc = read(text)?;
    let (parent, key) = split(list);
    let top = parent.is_empty();
    let place = (top && !doc.contains_key(key)).then(|| make_room(&mut doc, key));
    let mut t = new_table(place);
    for (k, v) in values { t.insert(k, Item::Value(v.value()?)); }
    let inline = |t: Table| { let mut t = t.into_inline_table(); tidy(&mut t); Value::InlineTable(t) };
    match find_mut(&mut doc, list) {
        Some(NodeMut::Many(m)) => m.push(t),
        Some(NodeMut::Value(Value::Array(a))) => { let mut p = Parts::new(a); let x = p.new_part(inline(t)); p.parts.push(x); *a = p.array(a) }
        Some(_) => return Err(format!("{list} isn't a list")),
        None => match find_mut(&mut doc, parent) {
            Some(NodeMut::Table(owner)) if key == "files" => { let a = Array::from_iter([inline(t)]); owner.insert(key, Item::Value(Value::Array(a))); }
            Some(NodeMut::Table(owner)) => { let mut m = ArrayOfTables::new(); m.push(t); owner.insert(key, Item::ArrayOfTables(m)); }
            _ => return Err(nothing(parent)),
        },
    }
    Ok(doc.to_string())
}

/// Removes one of a list with the comment directly above it, or a whole table such as [earlier].
pub fn remove(text: &str, path: &str) -> Result<String, String> {
    let mut doc = read(text)?;
    let (list, last) = split(path);
    let gone = match find_mut(&mut doc, list) {
        Some(NodeMut::Value(Value::Array(a))) => {
            let i = last.parse().ok().filter(|i| *i < a.len()).ok_or_else(|| nothing(path))?;
            let mut p = Parts::new(a);
            p.parts.remove(i);
            *a = p.array(a);
            return Ok(doc.to_string());
        }
        Some(NodeMut::Many(m)) => { let i = last.parse().ok().filter(|i| *i < m.len()).ok_or_else(|| nothing(path))?; let t = m.remove(i); if m.is_empty() { let (owner, key) = split(list); if let Some(NodeMut::Table(o)) = find_mut(&mut doc, owner) { o.remove(key); } } t }
        Some(NodeMut::Table(t)) => match t.remove(last) { Some(Item::Table(t)) => t, Some(_) => return Ok(doc.to_string()), None => return Err(nothing(path)) },
        _ => return Err(nothing(path)),
    };
    // What stands above it after an empty line is about something else.
    let above = gone.decor().prefix().and_then(|r| r.as_str()).unwrap_or("").to_string();
    if let Some(i) = above.trim_end().rfind("\n\n").map(|i| i + 1).or((above.ends_with("\n\n")).then(|| above.len() - 1)).filter(|i| above[..*i].contains('#')) {
        let keep = &above[..i];
        let from = gone.position().unwrap_or(0);
        let next = places(doc.as_table_mut()).into_iter().filter(|p| *p > from).min();
        match next {
            Some(n) => each(doc.as_table_mut(), &mut |t| if t.position() == Some(n) { let old = t.decor().prefix().and_then(|r| r.as_str()).unwrap_or("").to_string(); t.decor_mut().set_prefix(format!("{keep}{old}")) }),
            None => { let old = doc.trailing().as_str().unwrap_or("").to_string(); doc.set_trailing(format!("{keep}{old}")) }
        }
    }
    Ok(doc.to_string())
}

/// Exchanges one of a list with the next one.
pub fn swap(text: &str, list: &str, i: usize) -> Result<String, String> {
    let mut doc = read(text)?;
    match find_mut(&mut doc, list) {
        Some(NodeMut::Value(Value::Array(a))) if i + 1 < a.len() => { let mut p = Parts::new(a); p.parts.swap(i, i + 1); *a = p.array(a) }
        Some(NodeMut::Many(m)) if i + 1 < m.len() => {
            let (mut b, mut a) = (m.remove(i + 1), m.remove(i));
            let mut all = [places(&mut a), places(&mut b)].concat();
            all.sort_unstable();
            let mut all = all.into_iter();
            for t in [&mut b, &mut a] { each(t, &mut |t| if t.position().is_some() { t.set_position(all.next()) }) }
            m.insert(i, b);
            m.insert(i + 1, a);
        }
        _ => return Err(nothing(&format!("{list}.{}", i + 1))),
    }
    Ok(doc.to_string())
}

/// Moves one of a list to another place in it. The others keep their order.
pub fn shift(text: &str, list: &str, from: usize, to: usize) -> Result<String, String> {
    let steps: Vec<usize> = if from < to { (from..to).collect() } else { (to..from).rev().collect() };
    steps.into_iter().try_fold(text.to_string(), |t, i| swap(&t, list, i))
}

/* ---- text files ---- */

/// A text file that is being changed. In here its lines end with \n, and it is saved as it was.
#[derive(Debug, Default)]
pub struct TextFile {
    pub path: PathBuf,
    text: String,
    saved: String,
    windows_lines: bool,
    mark: bool,
    latin1: bool,
    disk: Option<Vec<u8>>,
    undo: Vec<String>,
    redo: Vec<String>,
    typing: Option<String>,
}
impl TextFile {
    /// A file that isn't there yet is empty, and saving makes it.
    pub fn open(path: &Path) -> Result<TextFile, String> {
        let disk = match std::fs::read(path) { Ok(b) => Some(b), Err(e) if e.kind() == std::io::ErrorKind::NotFound => None, Err(e) => return Err(format!("{}: {e}", path.show())) };
        let mut f = TextFile { path: path.into(), ..Default::default() };
        f.take(disk);
        Ok(f)
    }
    fn take(&mut self, disk: Option<Vec<u8>>) {
        let b = disk.clone().unwrap_or_default();
        self.latin1 = std::str::from_utf8(&b).is_err();
        let t = String::from_utf8(b).unwrap_or_else(|e| e.into_bytes().iter().map(|b| *b as char).collect());
        self.mark = t.starts_with('\u{feff}');
        let t = t.trim_start_matches('\u{feff}');
        self.windows_lines = t.matches("\r\n").count() * 2 > t.matches('\n').count();
        self.text = t.replace("\r\n", "\n");
        self.saved = self.text.clone();
        self.disk = disk;
    }
    pub fn text(&self) -> &str { &self.text }
    pub fn on_disk(&self) -> bool { self.disk.is_some() }
    pub fn changed(&self) -> bool { self.text != self.saved || self.disk.is_none() && !self.text.is_empty() }
    /// what: changes with the same name after each other are undone together, for example the letters typed into a field.
    pub fn change(&mut self, what: &str, text: String) {
        if text == self.text { return }
        if what.is_empty() || self.typing.as_deref() != Some(what) { self.undo.push(self.text.clone()) }
        self.typing = Some(what.into()).filter(|w: &String| !w.is_empty());
        self.redo.clear();
        self.text = text;
    }
    pub fn stop_typing(&mut self) { self.typing = None }
    pub fn undo_steps(&self) -> usize { self.undo.len() }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    pub fn undo(&mut self) { if let Some(t) = self.undo.pop() { self.redo.push(std::mem::replace(&mut self.text, t)); self.typing = None } }
    pub fn redo(&mut self) { if let Some(t) = self.redo.pop() { self.undo.push(std::mem::replace(&mut self.text, t)); self.typing = None } }
    /// Has another program changed or deleted it since it was read or saved?
    pub fn changed_outside(&self) -> bool { std::fs::read(&self.path).ok() != self.disk }
    /// Reads it again. That can be undone.
    pub fn reload(&mut self) -> Result<(), String> {
        let new = TextFile::open(&self.path)?;
        if new.text != self.text { self.undo.push(self.text.clone()); self.redo.clear() }
        self.typing = None;
        self.take(new.disk);
        Ok(())
    }
    /// The bytes of the file as they would be saved.
    pub fn bytes(&self) -> Vec<u8> {
        if self.text == self.saved && let Some(d) = &self.disk { return d.clone() }
        let t = if self.windows_lines { self.text.replace('\n', "\r\n") } else { self.text.clone() };
        if self.latin1 && t.chars().all(|c| (c as u32) < 256) { return t.chars().map(|c| c as u8).collect() }
        if self.mark { format!("\u{feff}{t}").into_bytes() } else { t.into_bytes() }
    }
    /// over: also if another program changed it. It is written beside the old one first, so a failure can't damage that.
    pub fn save(&mut self, over: bool) -> Result<(), String> {
        let whom = |e: std::io::Error| format!("{}: {e}", self.path.show());
        if !over && self.changed_outside() { return Err(format!("{} was changed by another program", self.path.show())) }
        let b = self.bytes();
        if let Some(d) = self.path.parent().filter(|d| !d.as_os_str().is_empty()) { std::fs::create_dir_all(d).map_err(whom)? }
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".alpaca-new");
        let new = self.path.with_file_name(name);
        std::fs::write(&new, &b).and_then(|_| std::fs::rename(&new, &self.path)).map_err(|e| { let _ = std::fs::remove_file(&new); whom(e) })?;
        self.saved = self.text.clone();
        self.disk = Some(b);
        self.typing = None;
        Ok(())
    }
}
