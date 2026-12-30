"""The log of an installation, and new names for settings.
Usage: log.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. Everything happens in RAM: and in a drawer of its own in Test:."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, HERE, LOG = 'RAM:alpaca-log', 'Test:AlpacaLog', 'SYS:Alpaca/logs/org.alpaca.log.txt'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def get(name):
    to = os.path.join(d, 'got'); os.makedirs(to, exist_ok=True)
    f = os.path.join(to, name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, encoding='latin-1', newline='').read() if os.path.exists(f) else None

def make(name, version, settings, more=''):
    open(os.path.join(d, 'prog'), 'w', newline='\n').write(f'Echo "{version}"\n'); open(os.path.join(d, 'a.cfg'), 'w', newline='\n').write(settings)
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.log"
name = "Log"
version = "{version}"
drawer = "Log"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}, {{ from = "a.cfg" }}]
[[settings]]
path = "{{drawer}}/a.cfg"
[[leftover]]
path = "ENVARC:alpacatest-none"
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
make('v1', '1.1', 'speed=1\nname=nobody\nold=1\n')
make('v2', '1.2', 'SPEED=1\nPLAYER=nobody\nextra=1\n', '[[convert]]\nfile = "{drawer}/a.cfg"\nnames = { speed = "SPEED", name = "PLAYER", old = "" }\n')

def go(what, expected=0):
    r = run(what + ' QUIET')
    check(f'{what.split("/", 1)[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r, r)
    return r
def test(what): run(f'SetEnv ALPACA_TEST "{what}"' if what else 'UnSetEnv ALPACA_TEST')
def fresh(): run(f'Delete {HERE} SYS:Alpaca ALL QUIET FORCE'); run(f'MakeDir {HERE}')
TO, gone = f'TO {HERE}/Prog', 'SYS:Alpaca/Alpaca UNINSTALL org.alpaca.log'
if 'org.' in run('List SYS:Alpaca/records LFORMAT "%n"'): sys.exit('Alpaca has records on this machine. Look at them first')
run(f'MakeDir {AT}'); devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2')))
try:
    fresh(); go(f'{AT}/v1 {TO}'); t = get(LOG) or ''
    check('the log has the start, the files and the end', '---- Alpaca ' in t and 'installing Log 1.1' in t and f' write {HERE}/Prog/prog\n' in t and 'decided' in t and t.endswith('---- done\n'), t)
    check('each line of the work has its time', all(l[2] == ':' and l[5] == ':' for l in t.split('installing Log', 1)[1].splitlines()[1:]), t)
    test('fail 9'); go(f'{AT}/v2', 20); test(''); t = get(LOG) or ''
    check('after a failure it says what was put back', 'installing Log 1.2' in t and 'installed before: 1.1' in t and ('put back' in t or 'take away' in t) and 'decided' not in t and '---- done' not in t, t)
    check('the log before it is there', 'installing Log 1.1' in (get(LOG + '.old') or ''))
    t = get('RAM:Log-problem.txt') or ''; check('the report names the log', LOG in t, t)
    fresh(); test('fail 9'); go(f'{AT}/v1 {TO}', 20); test('')
    check('it also stays if nothing is installed', 'installing Log 1.1' in (get(LOG) or ''))
    fresh(); test('crash 9'); run(f'{AT}/v1 {TO} QUIET'); test(''); t = get(LOG) or ''
    check('after a crash it ends where the work ended', 'installing Log 1.1' in t and '---- done' not in t and len(t.splitlines()) > 5, t)
    go(f'{AT}/v1 {TO}'); check('and is kept by the next installation', '---- done' not in (get(LOG + '.old') or '---- done') and (get(LOG) or '').endswith('---- done\n'))
    go(gone + ' SETTINGS REMOVE'); check('uninstalling removes the logs', 'SYS:Alpaca/logs' not in run('List SYS:Alpaca ALL LFORMAT "%p%n"') and get(LOG) is None)
    r = run(f'List {HERE} ALL LFORMAT "%p%n"'); check('and everything else', '/Prog' not in r, r)

    fresh(); go(f'{AT}/v1 {TO}'); run(f'Delete {HERE}/Prog/a.cfg')
    open(os.path.join(d, 'a.cfg'), 'w', newline='\n').write('speed=3\n  name = Ann Other\nold=1\nown=yes\n'); devhub('put', machine, f'{os.path.join(d, "a.cfg")}={HERE}/Prog/a.cfg')
    go(f'{AT}/v2'); t = get(f'{HERE}/Prog/a.cfg')
    check('the settings have their new names', t == 'SPEED=3\n  PLAYER = Ann Other\nown=yes\n', repr(t))
    check('the old file is beside it', (get(f'{HERE}/Prog/a.cfg.1.1') or '').startswith('speed=3\n'))
    go(f'{AT}/v2'); check('a second time changes nothing', get(f'{HERE}/Prog/a.cfg') == t)
    fresh(); go(f'{AT}/v1 {TO}'); go(f'{AT}/v2'); t = get(f'{HERE}/Prog/a.cfg')
    check('also settings that nobody changed', t is not None and t.startswith('SPEED=1\nPLAYER=nobody\n'), repr(t))
    fresh(); go(f'{AT}/v2 {TO}'); check('a new installation has the new ones', get(f'{HERE}/Prog/a.cfg') == 'SPEED=1\nPLAYER=nobody\nextra=1\n')
    fresh(); go(f'{AT}/v1 {TO}'); before = get(f'{HERE}/Prog/a.cfg'); test('fail 14'); go(f'{AT}/v2', 20); test('')
    check('a failure puts the old names back', get(f'{HERE}/Prog/a.cfg') == before)
finally:
    test(''); run(f'Delete {AT} {HERE} SYS:Alpaca RAM:Log-problem.txt ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
