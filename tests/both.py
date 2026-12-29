"""alpaca for AmigaOS does the same as alpaca for Windows: every template and example gives the same bytes on both systems.
Usage: both.py <folder> <alpaca.exe> <alpaca for AmigaOS> <DevHub machine>

Both programs have to be the same version, because it is in every installer. The machine has to be booked and running, with
clib4.library 2.6 or newer. Everything goes to RAM:alpaca-both and is deleted at the end."""
import binascii, os, re, shutil, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
d, alpaca, amiga = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/p')
AT = 'RAM:alpaca-both'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode('latin-1')
def script(*lines, limit=100):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n', encoding='latin-1').write('FailAt 21\n' + '\n'.join(lines) + '\n')
    return devhub('script', machine, '--ok', '21', '--limit', str(limit), f)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def pc(*a, cwd=d): return subprocess.run([alpaca, *a], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
def lha(files):
    """An archive without compression, with names in ISO 8859-1."""
    out = b''
    for name, data in files:
        crc = 0
        for b in data:
            crc ^= b
            for _ in range(8): crc = crc >> 1 ^ (0xa001 if crc & 1 else 0)
        n = name.encode('latin-1')
        h = b'-lh0-' + struct.pack('<IIIBBB', len(data), len(data), 0x5c210000, 0x20, 0, len(n)) + n + struct.pack('<H', crc)
        out += bytes([len(h), sum(h) & 255]) + h + data
    return out + b'\0'

# The packages: every template, the examples, and one with accents wherever a name can be.
templates = [t for t in os.listdir(here + '/builder/templates') if os.path.isdir(f'{here}/builder/templates/{t}')]
for t in templates:
    r = pc('new', f'p/My {t}', t); assert r.returncode == 0, r.stdout
for e in os.listdir(here + '/examples'): shutil.copytree(f'{here}/examples/{e}', f'{d}/p/{e}', ignore=lambda _, l: [x for x in l if x.startswith('Install_') or x.endswith('.lha')])
def put(name, data):
    f = f'{d}/p/Übung/{name}'; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(data)
put('Grüße.txt', b'x\n'); put('Café/été.txt', b'y\n'); put('Café/Ñandú/ÿ', b'z\n'); put('größe.md', '# Grüße\n\n![](bild/ä.png)\n'.encode())
shutil.copy(here + '/examples/pages/art/banner.png', f'{d}/ä.png'); put('bild/ä.png', open(f'{d}/ä.png', 'rb').read())
put('alpaca.toml', '''[package]
id = "org.alpaca.accents"
name = "Übung"
version = "1.1"
drawer = "Übung"
date = 2026-01-31
[[page]]
type = "text"
file = "größe.md"
[[component]]
id = "all"
name = "Alles"
required = true
files = [{ from = "Grüße.txt" }, { from = "Café/**", to = "{drawer}/Café" }]
'''.encode())
made = {}
for t in templates:      # as they are before they are built
    for f in [os.path.join(r, f) for r, _, l in os.walk(f'{d}/p/My {t}') for f in l]: made[os.path.relpath(f, d + '/p').replace('\\', '/')] = open(f, 'rb').read()
for p in os.listdir(d + '/p'):
    f = f'{d}/p/{p}/alpaca.toml'; s = open(f, encoding='utf-8', newline='').read()
    if not re.search('^date', s, re.M): open(f, 'w', encoding='utf-8', newline='').write(s.replace('[package]', '[package]\ndate = 2026-01-31', 1))
packages = sorted(os.listdir(d + '/p'))
send = [(os.path.relpath(os.path.join(r, f), d + '/p').replace('\\', '/'), open(os.path.join(r, f), 'rb').read()) for r, _, l in os.walk(d + '/p') for f in l]
open(d + '/send.lha', 'wb').write(lha(send))
def build(p):
    r = [pc('build', f'p/{p}/alpaca.toml', '-o', f'{d}/{p}.{k}') for k in ('file', 'lha')]
    return p, r, [pc('sum', f'{d}/{p}.{k}').stdout.decode().replace('\r', '').split() for k in ('file', 'lha')]
with ThreadPoolExecutor(6) as e: here_all = list(e.map(build, packages))

print(devhub('put', machine, f'{amiga}={AT}/alpaca', f'{d}/send.lha={AT}/send.lha').strip().split('\n')[-1])
r = script(f'MakeDir {AT}/p', f'C:LhA -q x {AT}/send.lha {AT}/p/', *[x for p in packages for x in (f'Echo "@@ {p}"', f'{AT}/alpaca build "{AT}/p/{p}/alpaca.toml" -o "{AT}/{p}.file"',
    f'{AT}/alpaca build "{AT}/p/{p}/alpaca.toml" -o "{AT}/{p}.lha"', f'{AT}/alpaca sum "{AT}/{p}.file"', f'{AT}/alpaca sum "{AT}/{p}.lha"')])
parts = dict((x.split('\n', 1) + [''])[:2] for x in r.split('@@ ')[1:])
for p, out, sums in here_all:
    if any(o.returncode for o in out): check(p + ' on Windows', False, out[0].stdout.decode()); continue
    got = re.findall(r'^(?:sha256 = "\w+"|size = \d+)', parts.get(p, ''), re.M)
    want = [' '.join(s[i:i + 3]) for s in sums for i in (0, 3)]
    check(f'{p}: the same installer and .lha', got == want and len(want) == 4, f'{want}\n{parts.get(p, r)[:1500]}')

# "new" on the Amiga, compared file by file.
r = script(*[f'{AT}/alpaca new "{AT}/n/My {t}" {t} >NIL:' for t in templates], *[x for n in made for x in (f'Echo "@@ {n}"', f'{AT}/alpaca sum "{AT}/n/{n}"')])
parts = dict((x.split('\n', 1) + [''])[:2] for x in r.split('@@ ')[1:])
import hashlib
bad = [n for n, b in made.items() if hashlib.sha256(b).hexdigest() not in parts.get(n, '')]
check(f'the {len(made)} files of the {len(templates)} templates are the same', not bad and made, f'{bad}\n{r[:800]}')

# What belongs to the Shell.
version = pc('--version').stdout.decode().strip()
r = script(f'CD "{AT}/p/Übung"', f'{AT}/alpaca build', 'Echo "@@"', f'{AT}/alpaca check', 'Echo "@@"', f'{AT}/alpaca build "Grüße/alpaca.toml"', 'Echo "@@ $RC"',
    'CD bild', f'{AT}/alpaca check /alpaca.toml', 'Echo "@@ $RC"', f'Version FILE {AT}/alpaca FULL', f'{AT}/alpaca --version', 'Echo "@@"', f'List "{AT}/p/Übung/Install_Übung" LFORMAT "%A"')
x = (r.split('@@') + [''] * 9)[:9]
check('it builds in the current drawer and names the file', 'Install_Übung: 4 files' in x[0], x[0])
check('check', 'missing' not in x[1] and 'rror' not in x[1], x[1])
check('an error names the file with its accents', 'Grüße/alpaca.toml: ' in x[2] and x[3].strip()[:2] in ('5 ', '1 ', '10', '20'), x[2] + x[3])
check('"/" is the drawer above', x[4].strip().startswith('0'), x[3] + x[4])
check('version', x[4].count(version) + x[4].count(version.split(' ')[1]) >= 2, x[4])
check('the installer may be started', '--rwed' in x[5], x[5])
r = script(f'"{AT}/p/Übung/Install_Übung" TO {AT}/x QUIET', f'List {AT}/x ALL NOHEAD LFORMAT "%N"')
check('and it installs its files with their names', all(n in r for n in ('Grüße.txt', 'été.txt', 'ÿ')), r)
script(f'Delete {AT} ALL QUIET FORCE')
print(f'{wrong} wrong'); sys.exit(wrong > 0)
