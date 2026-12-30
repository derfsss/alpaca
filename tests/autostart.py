"""A program that starts with Workbench: its entry in ENVARC:Sys/wbstartup.prefs, and what the user changed in between.
Usage: autostart.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty. The list is put back at the end."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
LIST = 'Sys/wbstartup.prefs'
AT = 'RAM:alpaca-start'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, flush=True)
def get(name):
    to = os.path.join(d, 'got'); os.makedirs(to, exist_ok=True)
    f = os.path.join(to, name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, 'rb').read() if os.path.exists(f) else None
def put(name, data):
    f = os.path.join(d, 'put'); open(f, 'wb').write(data)
    devhub('put', machine, f'{f}=RAM:alpaca-put')            # DevHub can't rename in ENV:
    run(f'Copy RAM:alpaca-put {name}'); run('Delete RAM:alpaca-put QUIET')
def both(name): return get('ENVARC:' + name), get('ENV:' + name)


def make(name, version, program, more=''):
    for n in ('one', 'two'): open(os.path.join(d, n), 'w', newline='\n').write(f'Echo "{n}"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.start"
name = "Start"
version = "{version}"
drawer = "Start"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "one" }}, {{ from = "two" }}]
[[component]]
id = "auto"
name = "Start with the Amiga"
selected = false
files = []
[[autostart]]
program = "{{drawer}}/{program}"
component = "auto"
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def go(what, expected=0):
    r = run(what + ' QUIET')
    check(f'{what.split("/")[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r)
    return r
def entry(path, bits=b'\x10\0\0\0'): return bits + len(path).to_bytes(4, 'big') + path

make('v1', '1.1', 'one'); make('v2', '1.2', 'two')
make('v3', '1.3', 'one', '[[autostart]]\nprogram = "{drawer}/two"\ncomponent = "auto"\n'); make('v4', '1.4', 'one', '[[autostart]]\nprogram = "{drawer}/two"\ncomponent = "auto"\n')
was = get('ENVARC:' + LIST)
if not was or was[:4] != b'\0\x0c\x6f\xbd': sys.exit('This machine has no list, or another kind of list')
if 'object not found' not in run('List SYS:Alpaca/records').lower(): sys.exit('Something is installed with Alpaca on this machine')
put('ENV:' + LIST, was)
HERE = '"Test:My Start"'
ONE, TWO = b'Test:My Start/one', b'Test:My Start/two'
UN = 'SYS:Alpaca/Alpaca UNINSTALL org.alpaca.start'
run(f'Delete {HERE} ALL QUIET FORCE'); run(f'MakeDir {AT}')
devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2', 'v3', 'v4')))
try:
    go(f'{AT}/v1 TO {HERE}'); check('without the component nothing changes', both(LIST) == (was, was))
    go(UN)
    go(f'{AT}/v1 TO {HERE} COMPONENTS auto'); check('its entry is the last one, in ENV: too', both(LIST) == (was + entry(ONE),) * 2)
    go(f'{AT}/v1'); check('installing again changes nothing', both(LIST) == (was + entry(ONE),) * 2)
    go(f'{AT}/v2'); check('the update has the other program instead', both(LIST) == (was + entry(TWO),) * 2)
    off = was + entry(TWO, b'\x10\0\1\0') + entry(b'SYS:Utilities/Clock')
    put('ENVARC:' + LIST, off); put('ENV:' + LIST, off)
    go(f'{AT}/v2'); check('one that the user switched off stays off', both(LIST) == (off, off))
    go(UN); check('uninstalling takes out only that one', both(LIST) == (was + entry(b'SYS:Utilities/Clock'),) * 2)
    # the user has moved the drawer, and the entry still has the old path
    put('ENVARC:' + LIST, was); put('ENV:' + LIST, was)
    MOVED = '"Test:My Moved"'; NEW = b'Test:My Moved/two'
    def moved(bits=b'\x10\0\0\0'):
        run(f'Delete {MOVED} ALL QUIET FORCE'); go(f'{AT}/v1 TO {HERE} COMPONENTS auto')
        l = was + entry(ONE, bits); put('ENVARC:' + LIST, l); put('ENV:' + LIST, l)
        run(f'Rename {HERE} {MOVED}')
    moved(); go(f'{AT}/v2 TO {MOVED}'); check('moved, then updated: only the new path', both(LIST) == (was + entry(NEW),) * 2)
    go(UN); check('and uninstalled', both(LIST) == (was, was))
    moved(b'\x10\0\1\0'); go(f'{AT}/v2 TO {MOVED}'); check('moved and switched off: it stays off', both(LIST) == (was + entry(NEW, b'\x10\0\1\0'),) * 2)
    go(UN); check('and uninstalled too', both(LIST) == (was, was))
    moved(); l = was + entry(b'Test:My Moved/one', b'\x10\0\1\0'); put('ENVARC:' + LIST, l); put('ENV:' + LIST, l)
    go(f'{AT}/v1 TO {MOVED}'); check('moved, and the user has corrected the path: it stays as it is', both(LIST) == (l, l))
    go(UN); check('and is taken out, because it is the program\'s', both(LIST) == (was, was))
    mine = was + entry(ONE); put('ENVARC:' + LIST, mine); put('ENV:' + LIST, mine)
    run(f'Delete {HERE} ALL QUIET FORCE'); go(f'{AT}/v1 TO {HERE} COMPONENTS auto'); go(UN); check('one that was there before the first installation is the user\'s', both(LIST) == (mine, mine))
    put('ENVARC:' + LIST, was); put('ENV:' + LIST, was)
    run(f'Delete {MOVED} ALL QUIET FORCE'); go(f'{AT}/v3 TO {HERE} COMPONENTS auto'); O = b'\x10\0\1\0'
    l = was + entry(ONE, O) + entry(TWO); put('ENVARC:' + LIST, l); put('ENV:' + LIST, l); run(f'Rename {HERE} {MOVED}')
    go(f'{AT}/v4 TO {MOVED}'); check('two programs: each keeps its own state', both(LIST) == (was + entry(b'Test:My Moved/one', O) + entry(NEW),) * 2)
    go(UN); check('and both are taken out', both(LIST) == (was, was))
    moved(); go(UN); check('moved, then uninstalled: the old entry is gone', both(LIST) == (was, was))
    run(f'Delete {MOVED} ALL QUIET FORCE')
    bad = was + b'\x10\0\0'
    put('ENVARC:' + LIST, bad)
    r = go(f'{AT}/v1 TO {HERE} COMPONENTS auto'); check('a list that cannot be read stays, and it says so', get('ENVARC:' + LIST) == bad and "list can't be read" in r)
    go(UN); check('also when uninstalling', get('ENVARC:' + LIST) == bad)
finally:
    put('ENVARC:' + LIST, was); put('ENV:' + LIST, was)
    check('the list is as before', both(LIST) == (was, was))
    run(f'Delete {AT} {HERE} ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
