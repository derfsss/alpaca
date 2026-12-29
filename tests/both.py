"""alpaca for AmigaOS does the same as alpaca for Windows: every template and example gives the same bytes on both systems.
Usage: both.py <folder> <alpaca.exe> <alpaca for AmigaOS> <DevHub machine>

Both programs have to be the same version, because it is in every installer. The machine has to be booked and running, with
clib4.library 2.6 or newer. Everything goes to RAM:alpaca-both and is deleted at the end."""
import hashlib, os, re, shutil, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
d, alpaca, amiga = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/p')
AT = 'RAM:alpaca-both'
wrong = 0
sys.stdout.reconfigure(encoding='utf-8')

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode('utf-8', 'replace')
def script(*lines, limit=100):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n', encoding='latin-1').write('FailAt 21\n' + '\n'.join(lines) + '\n')
    return devhub('script', machine, '--ok', '21', '--limit', str(limit), f)
def parts(*commands):
    """Runs them and gives what each wrote. All goes through one file, because the Shell's own output comes later than that of a program."""
    lines = [f'Delete {AT}/log QUIET']
    for i, c in enumerate(commands):
        name, _, rest = c.partition(' ')
        lines += [f'{name} >>{AT}/log *>>{AT}/log {rest}', f'Echo >>{AT}/log "*N@@ $RC"']
    r = script(*lines, f'Type {AT}/log')
    l = (r.split('@@ ') + [''] * len(commands))[:len(commands) + 1]
    # What a command wrote, and after the mark its result.
    return [(l[i].split('\n', 1)[-1] if i else l[0], l[i + 1].split('\n')[0].strip()) for i in range(len(commands))]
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
put('Grüße.txt', b'x\n'); put('Café/été.txt', b'y\n'); put('Café/Ñandú/þ', b'z\n'); put('größe.md', '# Grüße\n\n![](bild/ä.png)\n'.encode())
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
id = "main"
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
script(f'MakeDir {AT}/p', f'C:LhA -q x {AT}/send.lha {AT}/p/')
r = parts(*[f'{AT}/alpaca {c}' for p in packages for c in (f'build "{AT}/p/{p}/alpaca.toml" -o "{AT}/{p}.file"', f'build "{AT}/p/{p}/alpaca.toml" -o "{AT}/{p}.lha"',
    f'sum "{AT}/{p}.file"', f'sum "{AT}/{p}.lha"')])
for n, (p, out, sums) in enumerate(here_all):
    there = r[n * 4:n * 4 + 4]
    if any(o.returncode for o in out): check(p + ' on Windows', False, out[0].stdout.decode()); continue
    check(f'{p}: the same installer and .lha', all(s and x[0].split() == s for s, x in zip(sums, there[2:])), f'{sums}\n{there}')

# "new" on the Amiga, compared file by file.
r = parts(*[f'{AT}/alpaca new "{AT}/n/My {t}" {t}' for t in templates], *[f'{AT}/alpaca sum "{AT}/n/{n}"' for n in made])[len(templates):]
bad = [n for (n, b), x in zip(made.items(), r) if hashlib.sha256(b).hexdigest() not in x[0]]
check(f'the {len(made)} files of the {len(templates)} templates are the same', not bad and made, f'{bad}\n{r[:3]}')

# What belongs to the Shell.
version = pc('--version').stdout.decode().strip()
x = parts(f'CD "{AT}/p/Übung"', f'{AT}/alpaca build', f'{AT}/alpaca check', f'{AT}/alpaca build "Grüße/alpaca.toml"', 'CD bild', f'{AT}/alpaca check /alpaca.toml',
    f'Version FILE {AT}/alpaca FULL', f'{AT}/alpaca --version', f'List "{AT}/p/Übung/Install_Übung" LFORMAT "%A"')
check('it builds in the current drawer and names the file', 'Install_Übung: 3 files' in x[1][0], x[1])
check('check', x[2][1] == '0' and x[2][0].strip(), x[2])
check('an error names the file with its accents, and has a result', 'Grüße/alpaca.toml: ' in x[3][0] and x[3][1] != '0', x[3])
check('"/" is the drawer above', x[5] == x[2], x[5])
check('version', x[7][0].strip() == version and version.split(' (')[0] in x[6][0], (x[6], x[7], version))
check('the installer may be started', 'rwed' in x[8][0], x[8])
r = script(f'"{AT}/p/Übung/Install_Übung" TO {AT}/x QUIET', f'List {AT}/x ALL NOHEAD LFORMAT "%N"')
check('and it installs its files with their names', all(n in r for n in ('Grüße.txt', 'été.txt', 'þ')), r)

# Ctrl-C: 12 MB that can't be made smaller take long.
import time
open(d + '/big', 'wb').write(os.urandom(12 << 20))
open(d + '/big.toml', 'w', newline='\n').write('[package]\nid = "org.alpaca.big"\nname = "Big"\nversion = "1.1"\ndrawer = "Big"\n[[component]]\nid = "a"\nname = "A"\nrequired = true\nfiles = [{ from = "big" }]\n')
devhub('put', machine, f'{d}/big={AT}/b/big', f'{d}/big.toml={AT}/b/alpaca.toml')
script(f'Delete {AT}/b/out QUIET')
devhub('run', '--no-wait', machine, f'{AT}/alpaca *>{AT}/err build {AT}/b/alpaca.toml -o {AT}/b/out'); time.sleep(4)
r = script('Status')
n = re.search(r'Process +(\d+): .*alpaca-both/alpaca', r)
r = script(f'Break {n[1] if n else 0} C', 'Wait 3', f'Type {AT}/err', f'List {AT}/b NOHEAD LFORMAT "%N"', 'Status')
check('Ctrl-C stops it, and there is no half of an installer', ('***Break' in r or 'alpaca: stopped' in r) and '\nout' not in r and 'alpaca-both/alpaca' not in r, r)
script(f'"{AT}/x/Uninstall" QUIET', f'Delete {AT} ALL QUIET FORCE')
print(f'{wrong} wrong'); sys.exit(wrong > 0)
