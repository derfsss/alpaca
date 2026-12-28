"""Writes LICENCES-BUILDER.txt: the licence texts of everything linked into alpaca.exe. Run it after changing Cargo.lock."""
import json, os, re, subprocess, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tree = subprocess.run(['cargo', 'tree', '--offline', '-p', 'alpaca', '-e', 'normal', '--prefix', 'none', '-f', '{p}|{l}|{r}'], cwd=root, capture_output=True, text=True, check=True).stdout
meta = json.loads(subprocess.run(['cargo', 'metadata', '--offline', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc'], cwd=root, capture_output=True, encoding='utf-8', check=True).stdout)
where = {(p['name'], p['version']): os.path.dirname(p['manifest_path']) for p in meta['packages']}
texts, missing = {}, []
for line in sorted(set(re.sub(r' \(\*\)$', '', l) for l in tree.splitlines() if l)):
    what, licence, source = line.split('|')
    name, version = what.split()[:2]; version = version[1:]
    if name == 'alpaca': continue
    d = where[name, version]
    names = [n for n in sorted(os.listdir(d)) if re.match(r'(LICEN[CS]E|COPYING)', n, re.I) and os.path.isfile(os.path.join(d, n))]
    mit = [n for n in names if 'MIT' in n.upper()] or [n for n in names if 'Permission is hereby granted, free of charge' in ' '.join(open(os.path.join(d, n), encoding='utf-8').read().split())]
    if 'MIT' not in licence or not mit: missing.append(line + ' ' + str(names)); continue
    text = '\n'.join(l.rstrip() for l in open(os.path.join(d, mit[0]), encoding='utf-8').read().strip().splitlines())
    if 'Unicode-3.0' in licence:
        text += '\n\n' + '\n'.join(l.rstrip() for l in open(os.path.join(d, 'LICENSE-UNICODE'), encoding='utf-8').read().strip().splitlines())
    if name == 'liblzma-sys':
        text += '\n\nliblzma itself (XZ Utils):\n\n' + open(os.path.join(d, 'xz', 'COPYING.0BSD'), encoding='utf-8').read().strip()
    texts.setdefault(text, []).append(f'{name} {version}  {source}')
if missing: sys.exit('No MIT licence text found for:\n' + '\n'.join(missing))
out = 'The Windows program alpaca.exe contains these parts, each used under the licence below it.\nThe Rust standard library is also in it: MIT or Apache 2.0, https://github.com/rust-lang/rust\n'
for text, users in sorted(texts.items(), key=lambda t: t[1]): out += '\n' + '=' * 100 + '\n' + '\n'.join(users) + '\n\n' + text + '\n'
open(os.path.join(root, 'LICENCES-BUILDER.txt'), 'w', encoding='utf-8', newline='\n').write(out)
print(sum(map(len, texts.values())), 'parts,', len(texts), 'texts')
