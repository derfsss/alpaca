"""Writes the licence texts of everything linked into the Windows programs: LICENCES-BUILDER.txt for alpaca.exe, and
LICENCES-STUDIO.txt for AlpacaStudio.exe, which shows it in its About window. Run it after changing Cargo.lock.

Of several licences the first of MIT, Apache 2.0 and the others is taken, if its text is there. A text with a copyright line is never
made up: without a file in the package only Apache 2.0 or Boost can be used, whose texts are the same for everyone. Anything else stops it."""
import json, os, re, subprocess, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
meta = json.loads(subprocess.run(['cargo', 'metadata', '--offline', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc'], cwd=root, capture_output=True, encoding='utf-8', check=True).stdout)
where = {(p['name'], p['version']): os.path.dirname(p['manifest_path']) for p in meta['packages']}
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
def write(package, program, to, more):
    tree = subprocess.run(['cargo', 'tree', '--offline', '-p', package, '-e', 'normal', '--target', 'x86_64-pc-windows-msvc', '--prefix', 'none', '-f', '{p}|{l}|{r}'], cwd=root, capture_output=True, text=True, check=True).stdout
    texts, missing = {}, []
    for line in sorted(set(re.sub(r' \(\*\)$', '', l) for l in tree.splitlines() if l)):
        what, licence, source = line.split('|')
        name, version = what.split()[:2]; version = version[1:]
        if name in ('alpaca', 'alpaca-studio'): continue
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
    out = f'The Windows program {program} contains these parts, each used under the licence below it.\nThe Rust standard library is also in it: MIT or Apache 2.0, https://github.com/rust-lang/rust\n'
    for text, users in sorted(texts.items(), key=lambda t: t[1]): out += '\n' + '=' * 100 + '\n' + '\n'.join(users) + '\n\n' + text + '\n'
    open(os.path.join(root, to), 'w', encoding='utf-8', newline='\n').write(out)
    print(to, sum(map(len, texts.values())), 'parts,', len(texts), 'texts')
write('alpaca', 'alpaca.exe', 'LICENCES-BUILDER.txt', [])
lua = read(root, 'third_party/lua/lua.h'); lua = re.sub(r'(?m)^\* ?', '', lua[lua.rindex('* Copyright (C)'):lua.rindex('*' * 70)]).strip().rstrip('*').strip()
write('alpaca-studio', 'AlpacaStudio.exe', 'LICENCES-STUDIO.txt', [
    ('Rust-standard-library ' + re.search(r'channel = "(.+?)"', read(root, 'rust-toolchain.toml'))[1] + '  https://github.com/rust-lang/rust', read(root, 'builder/licences/Apache-2.0.txt')),
    ('Lua 5.5.1  https://www.lua.org', lua),
    ('XZ-Embedded 20240322  https://github.com/tukaani-project/xz-embedded', read(root, 'third_party/xz-embedded/COPYING')),
    ('curl 8.21.0  https://curl.se', read(root, 'third_party/downloader/curl.txt')),
    ('OpenSSL 3.5.7  https://openssl.org', read(root, 'third_party/downloader/openssl.txt')),
    ('zlib 1.3.2  https://zlib.net', read(root, 'third_party/downloader/zlib.txt')),
    ('DejaVu-Sans 2.37  https://dejavu-fonts.github.io', read(root, 'studio/fonts/LICENCE-DejaVu.txt'))])
