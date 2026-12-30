"""Packages without an uninstaller, which the user deletes by hand, and what happens to their records then.
Usage: byhand.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, OWN = 'Test:alpaca-byhand', 'SYS:Alpaca/Alpaca'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '30', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def go(c, want=0):
    out = run(c); m = re.search(r'exit code (\d+)', out)
    check(f'{c.split("/", 1)[1]}: exit code {want}', m and int(m[1]) == want, out)
    return out
def there(path): return 'object not found' not in run(f'List {path}').lower()
def make(name, uninstall, more=''):
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.byhand.{name}"
name = "By hand {name}"
version = "1.1"
drawer = "{name}"
date = 2026-01-01
uninstall = {uninstall}
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog-{name}" }}, {{ from = "alpaca-{name}", to = "C:" }}]
{more}''')
    for n in ('prog-', 'alpaca-'): open(os.path.join(d, n + name), 'w', newline='\n').write(n + name)
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def clean(): run(f'Delete SYS:C/alpaca-one SYS:C/alpaca-two SYS:C/alpaca-pack {AT} SYS:Alpaca ALL FORCE QUIET')

make('one', '"user"', '[[startup]]\nline = "Echo >NIL: alpaca-byhand"\n')
make('two', 'true')
make('pack', '"user"', '[part_of]\nid = "org.alpaca.byhand.two"\nname = "Two"\nfile = "prog-two"\n')
if there('SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine.')
clean(); run('Copy S:User-Startup RAM:byhand-startup CLONE'); run(f'MakeDir {AT}'); devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('one', 'two', 'pack')])

go(f'{AT}/one TO {AT}/x AGREE QUIET')
check('no uninstaller is there', not there(OWN) and there('SYS:Alpaca/records/org.alpaca.byhand.one'))
out = go(f'{AT}/one UNINSTALL org.alpaca.byhand.one', 20)
check('it says what is left to do', all(t in out for t in ('has no uninstaller', 'alpaca-byhand/x', 'C:alpaca-one', ';BEGIN org.alpaca.byhand.one')), out)
check('and removes nothing', there(f'{AT}/x/prog-one') and there('SYS:C/alpaca-one'))
go(f'{AT}/one AGREE QUIET REPAIR')
out = go(f'{AT}/one TO {AT}/y AGREE QUIET', 20); check('it is somewhere else', 'Delete that first' in out, out)
run(f'Delete {AT}/x ALL FORCE QUIET')
go(f'{AT}/one TO {AT}/y AGREE QUIET'); check('after deleting it can go anywhere', there(f'{AT}/y/prog-one'))
run(f'Delete {AT}/y ALL FORCE QUIET')
go(f'{AT}/one UNINSTALL org.alpaca.byhand.one'); check('its record is forgotten', not there('SYS:Alpaca/records/org.alpaca.byhand.one') and there('SYS:C/alpaca-one'))

go(f'{AT}/one TO {AT}/x AGREE QUIET'); go(f'{AT}/two TO {AT}/z AGREE QUIET'); go(f'{AT}/pack TO {AT}/z AGREE QUIET')
check('now the uninstaller is there', there(OWN))
run(f'Delete {AT}/x ALL FORCE QUIET')
go(f'{OWN} UNINSTALL org.alpaca.byhand.two SHARED REMOVE QUIET')
check('a pack by hand does not hold it back, and stays', there(f'{AT}/z/prog-pack') and not there(f'{AT}/z/prog-two'))
check('the deleted one is forgotten, the pack is not', not there('SYS:Alpaca/records/org.alpaca.byhand.one') and there('SYS:Alpaca/records/org.alpaca.byhand.pack'))
check('nobody needs the uninstaller', not there(OWN))
clean(); block = run('Type S:User-Startup')
check('lines stay in S:User-Startup, since nobody removed them', 'org.alpaca.byhand.one' in block)
run('Copy RAM:byhand-startup S:User-Startup CLONE'); run('Delete RAM:byhand-startup')
check('S:User-Startup is as before', 'org.alpaca.byhand' not in run('Type S:User-Startup'))
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
