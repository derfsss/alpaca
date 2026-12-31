"""only_on: files, components, requirements and packages for some Amigas. Other Amigas are pretended, with ALPACA_MACHINE.
Usage: onlyon.py <folder> <alpaca.exe> <test runtime> <DevHub machine> [<clib4.library with SPE> <a usual one with the same version>]

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, re, shutil, struct, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d); wrong = 0
AT, TO, LIB = 'RAM:alpaca-only', 'RAM:alpaca-only/Out', 'LIBS:alpacatest.library'
AMIGAS = {'a1222': '11 8 0', 'x5000': '9 7 0', 'x1000': '6 5 1', 'pegasos2': '5 3 1', 'sam460': '7 4 0'}
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok; print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def pretend(name): run(f'SetEnv ALPACA_MACHINE "{AMIGAS[name]}"')
def build(name, text, ok=True):
    p = f'{d}/{name}.toml'
    open(p, 'w', newline='\n').write(text)
    r = subprocess.run([alpaca, 'build', p, '-o', f'{d}/{name}', '--runtime', runtime], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if ok:
        if r.returncode: sys.exit(r.stdout)
        devhub('put', machine, f'{d}/{name}={AT}/{name}')
    return r.returncode, r.stdout
HEAD = '[package]\nid = "org.alpaca.only"\nname = "Only"\nversion = "1.0"\ndrawer = "Out"\ndate = 2026-01-01\n%s\n'
MAIN = '[[component]]\nid = "main"\nname = "Main"\nrequired = true\nfiles = [%s]\n'
def one(f, words='', to='{drawer}'): return '{ from = "%s", to = "%s"%s }' % (f, to, f', only_on = {words}' if words else '')
def elf(version, words, extra=0):
    text = f'$VER: alpacatest.library {version} (1.1.2026)\0'.encode(); text += b'\0' * (-len(text) % 4)
    code = b''.join(struct.pack('>I', w) for w in words) + b'\x60\0\0\0' * extra
    head = b'\x7fELF\1\2\1' + b'\0' * 9 + struct.pack('>HHIIIIIHHHHHH', 2, 20, 1, 0, 52, 0, 0, 52, 32, 2, 0, 0, 0)
    at = 52 + 64
    return head + struct.pack('>8I', 1, at, 0, 0, len(code), len(code), 5, 4) + struct.pack('>8I', 1, at + len(code), 0, 0, len(text), len(text), 4, 4) + code + text
SPE, FP = [0x10000301] * 20, [0xc0010000] * 20
def write(name, data): os.makedirs(os.path.dirname(f'{d}/{name}'), exist_ok=True); open(f'{d}/{name}', 'wb').write(data)
for kind in 'plain', 'a1222', 'altivec', 'x1000': write(f'{kind}/tool', kind.encode() + b'\n')
write('spe/alpacatest.library', elf('2.6', SPE)); write('fp/alpacatest.library', elf('2.6', FP, 5)); write('fp7/alpacatest.library', elf('2.7', FP, 9)); write('fp5/alpacatest.library', elf('2.5', FP, 7))
if 'exit code 0,' in run('List >NIL: SYS:Alpaca/records') or 'exit code 0,' in run(f'List >NIL: {LIB}'): sys.exit('Something is installed on this machine')
clean = f'Delete {TO} SYS:Alpaca {LIB} ALL FORCE QUIET'

# ---- the builder
def refuses(what, files, why): r = build('bad', HEAD % '' + MAIN % ', '.join(files), False); check(what, r[0] != 0 and why in r[1], r[1])
refuses('the same name twice for all', [one('plain/*'), one('a1222/*')], 'same name on AmigaOS')
refuses('the same name twice for one Amiga', [one('plain/*', '"a1222"'), one('a1222/*', '["spe", "a1222"]')], 'only_on = "a1222"')
refuses('a word that is not there', [one('plain/*', '"a500"')], 'a500'); refuses('no word', [one('plain/*', '[]')], 'only_on is empty')

# ---- versions of a file. The one for all is the first in the settings, and still the last choice
build('files', HEAD % '' + MAIN % ', '.join([one('plain/*'), one('x1000/*', '"x1000"'), one('a1222/*', '["a1222", "spe"]'), one('altivec/*', '"altivec"')]))
for name, want in ('a1222', 'a1222'), ('x5000', 'plain'), ('x1000', 'x1000'), ('pegasos2', 'altivec'):
    pretend(name); r = run(f'{AT}/files TO {TO}'); t = run(f'Type {TO}/tool'); check(f'{name} gets {want}', 'exit code 0,' in r and re.search(rf'(?m)^\s*{want}\s*$', t), r + t); 
pretend('a1222'); r = run(f'{AT}/files TO {TO}'); check('a disk in another Amiga gets the other version', 'a1222' in run(f'Type {TO}/tool'), r)
r = run(f'{AT}/files VERIFY org.alpaca.only'); check('and it is complete', 'exit code 0,' in r, r); run(clean)
r = run(f'{AT}/files LIST'); check('LIST shows all', r.count('tool') == 4 and 'Only for: X1000' in r and 'Only for: A1222, SPE' in r, r)
r = run(f'{AT}/files EXTRACT {AT}/x'); l = run(f'List {AT}/x ALL LFORMAT %p%n'); check('EXTRACT has all', all(f'{x}Out/tool' in l for x in ('x/', 'Only for X1000/', 'Only for A1222, SPE/', 'Only for AltiVec/')), r + l)
t = run(f'Type "{AT}/x/Manual installation.txt"'); check('and says what they are', 'begins with "Only for"' in t, t)

# ---- none fits
build('none', HEAD % '' + MAIN % ', '.join([one('files.toml'), one('a1222/*', '"a1222"'), one('altivec/*', '"altivec"')]))
pretend('x5000'); r = run(f'{AT}/none TO {TO}'); t = run(f'List {TO}'); check('no version fits: it is left out, and that is said once', 'exit code 0,' in r and r.count('Not for this Amiga') == 1 and 'tool' not in t and 'files.toml' in t, r + t); run(clean)

# ---- components, requirements and the package
build('parts', HEAD % '' + MAIN % one('files.toml') + '[[component]]\nid = "fast"\nname = "Fast"\nonly_on = "altivec"\nfiles = [%s]\n[[requires]]\nlibrary = "alpacanever.library"\nversion = "3.0"\nonly_on = "a1222"\n[[requires]]\nfile = "FONTS:alpacanever.font"\nlater = true\nonly_on = "x1000"\n' % one('altivec/*'))
pretend('x5000'); r = run(f'{AT}/parts TO {TO} COMPONENTS all'); t = run(f'List {TO}'); check('all components: the one for others is left out, and its requirements too', 'exit code 0,' in r and 'tool' not in t and 'files.toml' in t, r + t); run(clean)
r = run(f'{AT}/parts TO {TO} COMPONENTS fast'); check('it can not be chosen', 'exit code 0,' not in r and "can't be used on this Amiga" in r, r)
pretend('pegasos2'); r = run(f'{AT}/parts TO {TO}'); t = run(f'List {TO}'); check('with AltiVec it is there', 'exit code 0,' in r and 'tool' in t, r + t); run(clean)
pretend('a1222'); r = run(f'{AT}/parts TO {TO}'); check('an A1222 needs the library', 'exit code 0,' not in r and 'alpacanever.library' in r, r)
pretend('x1000'); r = run(f'{AT}/parts TO {TO}'); check('an X1000 needs the font', 'exit code 0,' not in r and 'alpacanever.font' in r and 'alpacanever.library' not in r, r); run(clean)
build('whole', HEAD % 'only_on = ["a1222", "x1000"]' + MAIN % one('plain/*'))
pretend('x5000'); r = run(f'{AT}/whole TO {TO}'); check('a package for others is refused', 'exit code 0,' not in r and 'only for: A1222, X1000' in r, r); r = run(f'{AT}/whole EXTRACT {AT}/w'); check('and can still be unpacked', 'exit code 0,' in r, r)
pretend('a1222'); r = run(f'{AT}/whole TO {TO}'); check('and installed where it belongs', 'exit code 0,' in r, r); run(clean)

# ---- libraries for the A1222 and for the others, with the same version
def lib(name, files): build(name, HEAD % '' + MAIN % ', '.join([one('files.toml'), *files]))
lib('both', [one('fp/*', to='LIBS:'), one('spe/*', '"spe"', 'LIBS:')]); lib('classic', [one('fp7/*', to='LIBS:')])
def there(kind): devhub('put', machine, f'{d}/{kind}/alpacatest.library={LIB}')
def size(kind): return os.path.getsize(f'{d}/{kind}/alpacatest.library')
def is_now(kind): return str(size(kind)) in run(f'List {LIB} LFORMAT %l')
assert len({size(k) for k in ('spe', 'fp', 'fp5', 'fp7')}) == 4
for amiga, before, package, after, say in (('a1222', 'fp', 'both', 'spe', 'with the same version'), ('a1222', 'spe', 'both', 'spe', ''), ('a1222', 'fp5', 'both', 'spe', 'replaced by version'), ('a1222', 'fp7', 'both', 'fp7', 'not older'),
        ('a1222', 'spe', 'classic', 'spe', 'made for the processor'), ('x5000', 'fp', 'both', 'fp', ''), ('x5000', 'fp5', 'both', 'fp', 'replaced by version'), ('x5000', 'fp', 'classic', 'fp7', 'replaced by version')):
    run(clean); there(before); pretend(amiga); r = run(f'{AT}/{package} TO {TO} AGREE')
    old = run(f'Version {LIB} FILE') + r
    check(f'{amiga}: {before} is there, the package has {package}: {after}', 'exit code 0,' in r and is_now(after) and say in r, old)
if len(sys.argv) > 6:                                            # real ones, with another name. They are never opened: this Amiga can't run both
    REAL, HERE = 'alpt4.library', 'LIBS:alpt4.library'
    for kind, f in ('rspe', sys.argv[5]), ('rfp', sys.argv[6]): write(f'{kind}/{REAL}', open(f, 'rb').read().replace(b'clib4.library', REAL.encode()))
    build('real', HEAD % '' + MAIN % ', '.join([one('rfp/*', to='LIBS:'), one('rspe/*', '"spe"', 'LIBS:')]))
    r = build('bad', HEAD % '' + MAIN % one('rspe/*', to='LIBS:'), False); check('building says that a real one is only for an A1222', r[0] == 0 and 'only the processor of an A1222' in r[1], r[1])
    r = build('bad', HEAD % '' + MAIN % one('rfp/*', to='LIBS:'), False); check('and says nothing about the usual one', r[0] == 0 and 'A1222' not in r[1], r[1])
    pretend('a1222')
    devhub('put', machine, f'{d}/rfp/{REAL}={HERE}'); r = run(f'{AT}/real TO {TO} DRYRUN'); check('a real usual one would be replaced', 'with the same version' in r, r)
    # The other way round can't be tested on QEMU: DevHub doesn't copy libraries with SPE to it. codetest.py reads them on the PC.
    run(f'Delete {HERE} FORCE QUIET')
run(clean); run('UnSetEnv ALPACA_MACHINE'); run(f'Delete {AT} ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
