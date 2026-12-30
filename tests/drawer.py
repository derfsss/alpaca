"""Packages with nothing outside the program's drawer: they have no uninstaller, and the user deletes the drawer.
Usage: drawer.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
art = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'builder', 'art', 'installer.png')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, OWN, REC, ID = 'Test:alpaca-drawer', 'SYS:Alpaca/Alpaca', 'SYS:Alpaca/records/', 'org.alpaca.drawer'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '30', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def go(c, want=0):
    out = run(c); m = re.search(r'exit code (\d+)', out)
    check(f'{c.split("/", 1)[1]}: exit code {want}', m and int(m[1]) == want and 'unfreed' not in out, out)
    return out
def there(path): return 'object not found' not in run(f'List {path}').lower()
def make(name, version, more='', files='', ident=''):
    p = os.path.join(d, name + '.toml')
    open(os.path.join(d, 'prog'), 'w', newline='\n').write(name)
    open(p, 'w', newline='\n').write(f'''[package]
id = "{ID}{ident}"
name = "Drawer"
version = "{version}"
drawer = "Drawer"
date = 2026-01-01
[[icon]]
for = "{{drawer}}"
picture = "{art.replace(os.sep, '/')}"
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}{files}]
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
open(os.path.join(d, 'alpaca-drawer'), 'w').write('shared')
outside, own = '[[variable]]\nname = "AlpacaDrawer"\nvalue = "1"\n', '[[settings]]\npath = "{drawer}/saves"\n'
make('v1', '1.1', own + outside, ', { from = "alpaca-drawer", to = "C:" }'); make('v2', '1.2', own); make('v3', '1.3', own + outside); make('other', '1.1', outside.replace('Drawer', 'Other'), ident='.other')
if there('SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine.')
def clean(): run(f'Delete {AT} SYS:Alpaca C:alpaca-drawer ENVARC:AlpacaDrawer ENV:AlpacaDrawer ENVARC:AlpacaOther ENV:AlpacaOther ALL FORCE QUIET')
clean(); run(f'MakeDir {AT}'); devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2', 'v3', 'other')])

go(f'{AT}/v2 TO {AT}/x AGREE QUIET')
check('no uninstaller, and no icon for it', not there(OWN) and not there(f'{AT}/x/Uninstall') and not there(f'{AT}/x/Uninstall.info') and there(f'{AT}/x/prog') and there(f'{AT}/x.info'))
out = go(f'{AT}/v2 UNINSTALL {ID}', 20); check('it says that the drawer has to be deleted, and nothing else', 'delete its drawer' in out and 'alpaca-drawer/x' in out and 'outside' not in out, out)
run(f'Rename {AT}/x {AT}/moved'); go(f'{AT}/v2 TO {AT}/moved AGREE QUIET')
check('its drawer can be moved', f'{AT}/moved' in run(f'Type {REC}{ID}'))
run(f'Delete {AT}/moved ALL FORCE QUIET'); go(f'{AT}/v2 TO {AT}/y AGREE QUIET'); check('after deleting it can go anywhere', there(f'{AT}/y/prog'))
go(f'{AT}/v3 AGREE QUIET'); check('a version with something outside brings the uninstaller', there(OWN) and there(f'{AT}/y/Uninstall.info') and there('ENVARC:AlpacaDrawer'))
go(f'{OWN} UNINSTALL {ID} REMOVE ALL QUIET'); check('and it can be uninstalled', not there(f'{AT}/y/prog') and not there(REC + ID))

run(f'Delete {AT}/y SYS:Alpaca ALL FORCE QUIET'); go(f'{AT}/v1 TO {AT}/z AGREE QUIET')
# From a version with an uninstaller to one without, and a failure at every step of that.
before = run(f'List {AT}/z SYS:Alpaca ALL LFORMAT "in %p%n %l"'); left = lambda t: sorted(l for l in t.splitlines() if l.startswith('in ') and '/logs' not in l and ' logs' not in l)
bad = n = 0
while n < 80:
    n += 1; run(f'SetEnv ALPACA_TEST "fail {n}"'); out = run(f'{AT}/v2 AGREE QUIET')
    if 'exit code 0' in out: break
    if left(run(f'List {AT}/z SYS:Alpaca ALL LFORMAT "in %p%n %l"')) != left(before): bad += 1; print(n, out)
run('UnSetEnv ALPACA_TEST'); check(f'a failure at each of {n - 1} steps puts everything back', not bad and 5 < n < 80)
check('updating takes the uninstaller away', not there(OWN) and not there(f'{AT}/z/Uninstall') and not there(f'{AT}/z/Uninstall.info') and there(f'{AT}/z/prog'))
out = go(f'{AT}/v2 UNINSTALL {ID}', 20); check('it lists what the older version left outside', 'C:alpaca-drawer' in out, out)
run(f'Delete {AT}/z SYS:Alpaca C:alpaca-drawer ALL FORCE QUIET')
go(f'{AT}/other TO {AT}/o AGREE QUIET'); go(f'{AT}/v1 TO {AT}/z AGREE QUIET'); go(f'{AT}/v2 AGREE QUIET'); check('the uninstaller stays for another program', there(OWN))
go(f'{OWN} UNINSTALL {ID}.other REMOVE ALL QUIET'); check('and goes with that one', not there(OWN) and there(REC + ID))
clean()
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
