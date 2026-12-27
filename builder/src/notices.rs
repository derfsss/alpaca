//! The licences of what is in every installer: Alpaca itself and the code of others in it. They are not those of the
//! package. runtime/src/notices.c is made from the original texts, so it can't differ from them.

const PARTS: [(&str, &str); 3] = [
    ("Alpaca", include_str!("../../LICENSE")),
    ("Lua", include_str!("../../third_party/lua/lua.h")),
    ("XZ Embedded", include_str!("../../third_party/xz-embedded/COPYING")),
];

/// The licence in this text, as paragraphs. In lua.h it is the last comment, which begins with "Copyright".
fn paragraphs(name: &str, text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let text = if name == "Lua" { &text[text.rfind("* Copyright").expect("the licence in lua.h")..text.rfind("*****/").unwrap()] } else { &text };
    let lines = text.lines().map(|l| l.trim_start_matches('*').trim_end_matches('*').trim());
    let mut out = vec![String::new()];
    for l in lines {
        let p = out.last_mut().unwrap();
        if l.is_empty() { if !p.is_empty() { out.push(String::new()) } }
        else { if !p.is_empty() { p.push(' ') } p.push_str(l) }
    }
    out.retain(|p| !p.is_empty());
    out
}

/// Those of the downloader, which is only in some packages. As a page text.
pub fn downloader() -> Vec<u8> {
    let mut out = String::new();
    for (name, text) in [("curl", include_str!("../../third_party/downloader/curl.txt")), ("OpenSSL", include_str!("../../third_party/downloader/openssl.txt")), ("zlib", include_str!("../../third_party/downloader/zlib.txt"))] {
        out += &format!("H{name}\n");
        for p in paragraphs(name, text) { out += &format!("p{p}\n") }
    }
    out.into_bytes()
}

/// In the form of docs/FORMAT.md, "Page text".
pub fn source() -> String {
    let mut out = "/* Made from LICENSE and third_party by \"ALPACA_WRITE=1 cargo test\": the licences of Alpaca and what is in it. */\n#include \"notices.h\"\nconst char alpaca_notices[] =\n".to_string();
    for (name, text) in PARTS {
        out += &format!("    \"H{name}\\n\"\n");
        for p in paragraphs(name, text) {
            assert!(p.is_ascii());
            out += &format!("    \"p{}\\n\"\n", p.replace('\\', "\\\\").replace('"', "\\\""));
        }
    }
    out + "    ;\n"
}
