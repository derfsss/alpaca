"""The notes about started programs in ENVARC:AppDir and ENV:AppDir: uninstalling takes out those of the package only.
Usage: appdir.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, HERE = 'RAM:alpaca-appdir', '"Test:My AppDir"'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def there(p): return 'object not found' not in run(f'List {p}').lower()
def go(c):
    r = run(c + ' QUIET'); check(f'{c.split("/")[-1]}: result 0', 'exit code 0,' in r and 'unfreed' not in r, r)
open(os.path.join(d, 'text'), 'w', newline='\n').write('not started\n')
PROGS = 'alpaca-prog', 'alpaca-same'
for n in PROGS: shutil.copy(os.path.join(os.path.dirname(runtime), 'treesum'), os.path.join(d, n))
p = os.path.join(d, 'p.toml')
open(p, 'w', newline='\n').write('''[package]
id = "org.alpaca.appdir"
name = "AppDir"
version = "1.1"
drawer = "AppDir"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{ from = "alpaca-prog" }, { from = "alpaca-same" }, { from = "text" }]
[[leftover]]
path = "ENVARC:alpacatest-none"
''')
subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, 'v1'), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
if there('SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine')
run(f'Delete {HERE} ALL FORCE QUIET'); run(f'MakeDir {AT}'); devhub('put', machine, f'{os.path.join(d, "v1")}={AT}/v1')
notes = [f'{e}AppDir/{n}' for e in ('ENVARC:', 'ENV:') for n in PROGS]
before = {n for n in run('List ENVARC:AppDir LFORMAT "<%n>"').split('\n') if n.startswith('<')}
try:
    go(f'{AT}/v1 TO {HERE}')
    # AmigaOS itself writes the first one. The device in it is its own way to name the drawer.
    run('"Test:My AppDir/alpaca-prog"'); run('Wait 2')
    text = run('Type ENVARC:AppDir/alpaca-prog') + run('Type ENV:AppDir/alpaca-prog')
    print('     AmigaOS wrote:', [l for l in text.split('\n') if 'My AppDir' in l])
    check('AmigaOS has written one', 'My AppDir' in text, text)
    # The same name, but started from another drawer.
    for e in ('ENVARC:', 'ENV:'): run(f'Echo >{e}AppDir/alpaca-same NOLINE "RAM:"')
    go('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.appdir')
    check('ours are gone in both places', not there(notes[0]) and not there(notes[2]))
    check('the one of another drawer stays', there(notes[1]) and there(notes[3]))
finally:
    run('Delete ' + ' '.join(notes) + f' {AT} {HERE} ALL FORCE QUIET')
after = {n for n in run('List ENVARC:AppDir LFORMAT "<%n>"').split('\n') if n.startswith('<')}
check('all others are still there', before <= after, before - after)
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
