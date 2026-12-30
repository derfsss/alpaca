"""Makes an awkward sample package and damaged copies of it. Usage: sample.py <folder> <alpaca.exe> <luatest>"""
import hashlib, os, random, shutil, subprocess, sys
d, alpaca, prog = map(os.path.abspath, sys.argv[1:])
shutil.rmtree(d, ignore_errors=True)
def put(n, b):
    p = os.path.join(d, 'src', n); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'wb').write(b)
r = random.Random(1)
put('prog', open(prog, 'rb').read())
put('start', b'.KEY name\nEcho "script ran <name>"\n')
put('noise.bin', r.randbytes(9_000_000))                 # does not compress, and crosses blocks
put('empty', b'')
put('docs/caf\u00e9/L\u00edesmich.txt', b'text\n' * 50_000)
put('docs/deep/er/and/deeper/x', b'x')
put('locked', b'read only\n')
open(os.path.join(d, 'alpaca.toml'), 'w', encoding='utf-8', newline='\n').write('''[package]
id = "org.alpaca.sample"
name = "Sample"
version = "1.1"
drawer = "Sample"
date = 2026-12-26T10:20:30
[[component]]
id = "files"
name = "Everything"
files = [
  { from = "src/*[!d]" },
  { from = "src/docs/**", to = "{drawer}/docs" },
  { from = "src/locked", to = "{drawer}/set", protect = "r", comment = "Caf\u00e9 comment" },
]
[[leftover]]
path = "ENVARC:alpacatest-none"
''')
out = os.path.join(d, 'good')
subprocess.run([alpaca, 'build', os.path.join(d, 'alpaca.toml'), '-o', out], check=True)
b = open(out, 'rb').read()
# Version 1.2 changes only the last file, so an update has to skip the blocks before it.
put('locked', b'now different\n')
toml = open(os.path.join(d, 'alpaca.toml'), encoding='utf-8').read().replace('"1.1"', '"1.2"')
open(os.path.join(d, 'newer.toml'), 'w', encoding='utf-8', newline='\n').write(toml)
subprocess.run([alpaca, 'build', os.path.join(d, 'newer.toml'), '-o', os.path.join(d, 'newer')], check=True)
def bad(n, at): open(os.path.join(d, n), 'wb').write(b[:at] + bytes([b[at] ^ 1]) + b[at + 1:])
bad('bad-runtime', b.index(b'Permission is hereby granted'));   # a text: damaged code may crash before it checks itself
bad('bad-block', len(b) // 2); bad('bad-index', len(b) - 100); bad('bad-trailer', len(b) - 50)
open(os.path.join(d, 'cut'), 'wb').write(b[:-1000])
for root, _, fs in os.walk(os.path.join(d, 'src')):
    for f in sorted(fs): p = os.path.join(root, f); print(hashlib.sha256(open(p, 'rb').read()).hexdigest()[:16], os.path.getsize(p), os.path.relpath(p, d))
