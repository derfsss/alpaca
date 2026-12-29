"""Writes the licence texts of everything linked into the programs: LICENCES-BUILDER.txt for alpaca.exe, LICENCES-STUDIO.txt for
AlpacaStudio.exe, and LICENCES-AMIGA.txt for both on AmigaOS. Studio shows its list in its About window. Run it after changing
Cargo.lock: on Windows, and for AmigaOS where amiga/build.sh runs, after that has been run once:
    python3 builder/licences.py amiga <folder of the Rust fork> <folder of clib4>

Of several licences the first of MIT, Apache 2.0 and the others is taken, if its text is there. A text with a copyright line is never
made up: without a file in the package only Apache 2.0 or Boost can be used, whose texts are the same for everyone. Anything else stops it."""
import glob, html, json, os, re, subprocess, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
AMIGA = sys.argv[1:2] == ['amiga']
work = os.path.expanduser('~/alpaca-amiga')
def cargo(cwd, *a, unpacked=False, **env):
    """Where the packages of a workspace are, and what the given one uses there: lines of name and version, licence, source.
    unpacked: look for them in cargo's store, since cargo metadata wants those of other systems too."""
    target = 'powerpc-unknown-amigaos' if AMIGA else 'x86_64-pc-windows-msvc'
    def run(*c): return subprocess.run(['cargo', *(['+amigaos-alpaca'] if AMIGA else []), *c], cwd=cwd, env=dict(os.environ, **env), stdout=subprocess.PIPE, encoding='utf-8', check=True).stdout
    def there():
        l = glob.glob(os.path.expanduser('~/.cargo/registry/src/*/*/')) + glob.glob(work + '/src/patches/libc/')
        return {(m[1], m[2]): d for d in l if (m := re.match(r'(.+?)-(\d.*)$', os.path.basename(d.rstrip('/'))))} | {('libc', 'git'): work + '/src/patches/libc'}
    meta = {'packages': []} if unpacked else json.loads(run('metadata', '--offline', '--format-version', '1', '--filter-platform', target))
    tree = run('tree', '--offline', '-e', 'normal', '--target', target, '--prefix', 'none', '-f', '{p}|{l}|{r}', *a)
    return there() if unpacked else {(p['name'], p['version']): os.path.dirname(p['manifest_path']) for p in meta['packages']}, sorted(set(re.sub(r' \(\*\)$', '', l) for l in tree.splitlines() if l))
def read(*path):
    return '\n'.join(l.rstrip() for l in open(os.path.join(*path), encoding='utf-8').read().strip().splitlines())
# Words that are only in this licence's text.
SIGNS = {'MIT': 'Permission is hereby granted, free of charge', 'Apache-2.0': 'Apache License', 'BSL-1.0': 'Boost Software License', 'Unicode-3.0': 'UNICODE LICENSE V3', 'Zlib': 'This software is provided \'as-is\'', 'ISC': 'Permission to use, copy, modify, and/or distribute this software for any purpose'}
SAME = ['Apache-2.0', 'BSL-1.0']
def of(d, part, name):
    """The licence that is taken, and its text."""
    if part == 'OFL-1.1' and name == 'epaint_default_fonts': return part, '\n\n'.join('The font ' + f + ':\n\n' + read(d, 'fonts', t) for f, t in (('Noto Emoji', 'OFL.txt'), ('Hack', 'Hack-Regular.txt'), ('emoji-icon-font', 'emoji-icon-font-mit-license.txt'), ('egui-icons', 'egui-icons.txt')))
    if part == 'Ubuntu-font-1.0' and name == 'epaint_default_fonts': return part, 'The font Ubuntu Light:\n\n' + read(d, 'fonts', 'UFL.txt')
    files = [n for n in sorted(os.listdir(d)) if re.match(r'(LICEN[CS]E|COPYING)', n, re.I) and os.path.isfile(os.path.join(d, n))]
    can = re.split(r' OR |/', part.strip('()'))
    for l in sorted(can, key=lambda l: list(SIGNS).index(l) if l in SIGNS else 99):
        hit = [n for n in files if l in SIGNS and SIGNS[l].lower() in ' '.join(read(d, n).split()).lower()]
        hit = [n for n in hit if l.split('-')[0].upper() in n.upper()] or hit
        if hit: return l, read(d, hit[0])
        if l in SAME: return l, read(root, 'builder/licences', l + '.txt')
    return None
def write(package, program, to, more, cwd=root, **env):
    where, tree = cargo(cwd, '-p', package, **env)
    texts, missing = {}, []
    for line in tree:
        what, licence, source = line.split('|')
        name, version = what.split()[:2]; version = version[1:]
        if name in ('alpaca', 'alpaca-studio') or f'{work}/src/amiga/' in what: continue
        d = where[name, version]
        got = [of(d, p, name) for p in licence.split(' AND ')]
        if None in got: missing.append(line); continue
        text = '\n\n'.join(dict.fromkeys(t for _, t in got))
        notes = [n for n in sorted(os.listdir(d)) if n.upper().startswith('NOTICE')]
        for n in notes: text += '\n\n' + read(d, n)
        if name == 'liblzma-sys': text += '\n\nliblzma itself (XZ Utils):\n\n' + read(d, 'xz', 'COPYING.0BSD')
        texts.setdefault(text, []).append(f'{name} {version}  {source}')
    if missing: sys.exit('No licence text found for:\n' + '\n'.join(missing))
    for name, text in more: texts.setdefault(text, []).append(name)
    out = f'{program} these parts, each used under the licence below it.\n'
    for text, users in sorted(texts.items(), key=lambda t: t[1]): out += '\n' + '=' * 100 + '\n' + '\n'.join(users) + '\n\n' + text + '\n'
    open(os.path.join(root, to), 'w', encoding='utf-8', newline='\n').write(out)
    print(to, sum(map(len, texts.values())), 'parts,', len(texts), 'texts')
RUST = '  https://github.com/rust-lang/rust'
def standard():
    """Rust's standard library, and the parts of others that are in it. Their names begin with Rust-std."""
    if AMIGA:
        library = os.path.join(sys.argv[2], 'library')
        version = read(sys.argv[2], 'src/version') + '-amigaos'
        where, tree = cargo(library, '-p', 'std', '--features', 'backtrace', '--locked', unpacked=True, RUSTC_BOOTSTRAP='1')
        l = []
        for line in tree:
            what, licence, source = line.split('|')
            name, v = what.split()[:2]; v = v[1:]
            if v == '0.0.0' or name.startswith('rustc-std-workspace') or name in ('compiler_builtins', 'std_detect'): continue
            got = of(where[name, 'git' if name == 'libc' else v], licence, name)
            if not got: sys.exit('No licence text found for ' + line)
            l.append((f'Rust-std:{name} {v}  {source}', got[1]))
    else:
        version = re.search(r'channel = "(.+?)"', read(root, 'rust-toolchain.toml'))[1]
        doc = subprocess.run(['rustc', '--print', 'sysroot'], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
        doc = read(doc, 'share/doc/rust/COPYRIGHT-library.html')
        def part(name):
            """The newest of this name in Rust's own list. That list is for all systems and tools."""
            at = [m for m in re.finditer(r'<h3>\W*' + name + r'-(\d[\w.]*)</h3>', doc)][-1]
            here = doc[at.end():]; here = here[:here.index('<h3>')]
            text = re.search(r'LICENSE-MIT</code></summary>\s*<pre>(.*?)</pre>', here, re.S)[1]
            return f'Rust-std:{name} {at[1]}  https://crates.io/crates/{name}', '\n'.join(l.rstrip() for l in html.unescape(text).strip().splitlines())
        l = [part(n) for n in ('cfg-if', 'hashbrown', 'rustc-demangle')]
    return [('Rust-standard-library ' + version + RUST, read(root, 'builder/licences/Apache-2.0.txt')),
            ('Rust-std:compiler-builtins ' + version + '  https://github.com/rust-lang/compiler-builtins', read(root, 'third_party/rust/compiler-builtins.txt')),
            ('Rust-std:Unicode-tables ' + version + '  https://www.unicode.org', read(root, 'third_party/rust/unicode.txt')), *l]
STD = standard()
lua = read(root, 'third_party/lua/lua.h'); lua = re.sub(r'(?m)^\* ?', '', lua[lua.rindex('* Copyright (C)'):lua.rindex('*' * 70)]).strip().rstrip('*').strip()
BUILDER = STD + [
    ('Lua 5.5.1  https://www.lua.org', lua),
    ('XZ-Embedded 20240322  https://github.com/tukaani-project/xz-embedded', read(root, 'third_party/xz-embedded/COPYING')),
    ('curl 8.21.0  https://curl.se', read(root, 'third_party/downloader/curl.txt')),
    ('OpenSSL 3.5.7  https://openssl.org', read(root, 'third_party/downloader/openssl.txt')),
    ('zlib 1.3.2  https://zlib.net', read(root, 'third_party/downloader/zlib.txt'))]
STUDIO = BUILDER + [('DejaVu-Sans 2.37  https://dejavu-fonts.github.io', read(root, 'studio/fonts/LICENCE-DejaVu.txt'))]
if AMIGA:
    clib = [('clib4 2.6  https://github.com/AmigaLabs/clib4', read(sys.argv[3], 'LICENSE')),
        ('clib4 2.6, its threads  https://github.com/AmigaLabs/clib4', read(sys.argv[3], 'library/pthread/pthread.c').split('/*', 1)[1].split('*/')[0].split('\n\n', 1)[1])]
    write('alpaca-studio', 'The AmigaOS programs AlpacaStudio and alpaca contain', 'LICENCES-AMIGA.txt', STUDIO + clib, work + '/src', CARGO_HOME=work + '/cargo-home')
else:
    write('alpaca', 'The Windows program alpaca.exe contains', 'LICENCES-BUILDER.txt', BUILDER)
    write('alpaca-studio', 'The Windows program AlpacaStudio.exe contains', 'LICENCES-STUDIO.txt', STUDIO)
