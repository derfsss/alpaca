"""Where things go, as the user chooses: a component's own drawer, and the files that are replaced.
Usage: choices.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. Everything happens in RAM: and in drawers of its own in Test: and LIBS:."""
import hashlib, os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, HERE = 'RAM:alpaca-choices', 'Test:AlpacaChoices'
LIBS = 'SYS:Libs/alpaca-choices'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def names(drawer, kind):
    # Only names in this drawer: DevHub can add lines of its own that have a colon too
    lines = (l.strip().lower() for l in run(f'List {drawer} ALL {kind} LFORMAT "%p%n"').splitlines())
    return {l for l in lines if l.startswith(drawer.lower().rstrip('/'))}
def listing(drawer): return names(drawer, 'FILES')
def drawers(drawer): return names(drawer, 'DIRS')
def text(f): return run(f'Type {f}')

def make(name, version, backups='"ask"', never='', script='', own=f'{HERE}/SDK'):
    for n, t in (('prog', 'Echo "prog"\n'), ('shared', f'new {version}\n'), ('a.h', f'header {version}\n')): open(os.path.join(d, n), 'w', newline='\n').write(t)
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.choices"
name = "Choices"
version = "{version}"
drawer = "Choices"
backups = {backups}
date = 2026-01-01
[[language]]
code = "de"
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}, {{ from = "shared", to = "LIBS:alpaca-choices", replace = "always" }}]
[[component]]
id = "sdk"
name = "Developer files"
drawer = "{own}"
files = [{{ from = "a.h", to = "{{component}}/include"{never} }}]
''' + (f'[scripts]\nfile = "{name}.lua"\n' if script else ''))
    if script: open(os.path.join(d, name + '.lua'), 'w', newline='\n').write(script)
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
make('v1', '1.1'); make('v2', '1.2'); make('fixed', '1.1', 'true')
make('nowhere', '1.1', own='AlpacaNoSuch:AlpacaChoicesSDK')
make('own', '1.1', never=', replace = "never"', script=f'function plan() alpaca.backup("{LIBS}/shared") end\n')

def go(what, expected=0):
    r = run(what + ' AGREE QUIET')
    check(f'{what.split("/", 1)[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r, r)
    return r
def fresh():
    run(f'Delete {HERE} {LIBS} SYS:Alpaca ALL QUIET FORCE'); run(f'MakeDir {HERE} {LIBS}')
    run(f'Echo "old" TO {LIBS}/shared')
TO = f'TO {HERE}/Prog'
gone = 'SYS:Alpaca/Alpaca UNINSTALL org.alpaca.choices'
if 'org.' in run('List SYS:Alpaca/records LFORMAT "%n"'): sys.exit('Alpaca has records on this machine. Look at them first')
run(f'MakeDir {AT}'); devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2', 'fixed', 'own', 'nowhere')))
try:
    fresh(); go(f'{AT}/v1 {TO} COMPONENTS all')
    f = listing(HERE); check('the suggested drawer', f'{HERE}/SDK/include/a.h'.lower() in f, f)
    f = listing(LIBS); check('beside: the old file has the date in its name', any('/shared.bak-' in x for x in f) and len(f) == 2, f)
    go(gone); f = listing(HERE); check('uninstalling takes the component away too', not f and not drawers(HERE), f | drawers(HERE))

    fresh(); go(f'{AT}/nowhere {TO} COMPONENTS all'); r = text('SYS:Alpaca/records/org.alpaca.choices')
    at = next((l.split(None, 2)[2] for l in r.splitlines() if l.startswith('own sdk ')), '')
    check('without its volume, another one is suggested', at.endswith(':AlpacaChoicesSDK') and 'NoSuch' not in at and f'{at}/include/a.h'.lower() in listing(at), r)
    go(gone); r = run(f'List {at}'); check('and it is uninstalled there', 'object not found' in r, r)

    fresh(); go(f'{AT}/v1 {TO} COMPONENTS all BACKUPS NONE DRAWERS "sdk={HERE}/Other"')
    f = listing(HERE); check('another drawer', f'{HERE}/Other/include/a.h'.lower() in f and not any('/sdk/' in x for x in f), f)
    f = listing(LIBS); check('nothing is kept', len(f) == 1, f)
    go(f'{AT}/v2'); f = listing(HERE)
    check('the update goes into the same drawer', f'{HERE}/Other/include/a.h'.lower() in f and not any('/sdk/' in x for x in f), f)
    check('with the new text', 'header 1.2' in text(f'{HERE}/Other/include/a.h'))
    go(f'{AT}/v2 DRAWERS "sdk={HERE}/Third"'); f = listing(HERE)
    check('moving it leaves nothing in the old one', f'{HERE}/Third/include/a.h'.lower() in f and not any('/other' in x for x in f | drawers(HERE)), f | drawers(HERE))

    fresh(); go(f'{AT}/v1 {TO} COMPONENTS all BACKUPS {HERE}/Kept')
    f = listing(f'{HERE}/Kept'); check('a copy in the drawer, with its path', len(f) == 1 and all('/choices-' in x and x.endswith('/libs/alpaca-choices/shared') for x in f), f)
    check('it is the old text', f and 'old' in text(next(iter(f), 'NIL:')))
    f = listing(LIBS); check('nothing beside', len(f) == 1, f)
    r = text('SYS:Alpaca/records/org.alpaca.choices'); check('the record knows both choices', f'own sdk {HERE}/SDK' in r and f'backups {HERE}/Kept' in r, r)
    go(f'{AT}/v2'); f = listing(f'{HERE}/Kept'); check('our own old file is not kept', len(f) == 1, f)
    run(f'Echo "mine" TO {LIBS}/shared'); go(f'{AT}/v2'); f = listing(f'{HERE}/Kept')
    check('but one that somebody changed is', len(f) == 2 and any('mine' in text(x) for x in f), f)
    go(gone); f = listing(HERE); check('uninstalling leaves the copies', len(f) == 2 and all('/kept/' in x for x in f), f)

    fresh(); before = listing(HERE) | listing(LIBS); run('SetEnv ALPACA_TEST "fail 9"')
    go(f'{AT}/v1 {TO} COMPONENTS all BACKUPS {HERE}/Kept', 20); run('UnSetEnv ALPACA_TEST')
    f = listing(HERE) | listing(LIBS); check('a failure leaves nothing behind', f == before and 'old' in text(f'{LIBS}/shared'), (before, f))

    fresh(); run(f'MakeDir {HERE}/SDK {HERE}/SDK/include'); run(f'Echo "theirs" TO {HERE}/SDK/include/a.h')
    go(f'{AT}/v1 {TO} COMPONENTS all', 20); check('it stops at a file of somebody else', 'theirs' in text(f'{HERE}/SDK/include/a.h'))
    go(f'{AT}/own {TO} COMPONENTS all BACKUPS NONE'); check('with "never" it stays', 'theirs' in text(f'{HERE}/SDK/include/a.h'))
    f = listing(LIBS); check('the script keeps this one, whatever the user wants', any('/shared.bak-' in x for x in f) and len(f) == 2, f)
    go(gone); check('and after uninstalling too', 'theirs' in text(f'{HERE}/SDK/include/a.h'))
    fresh()
    go(f'{AT}/v1 {TO} COMPONENTS all DRAWERS "sdk={HERE}/Prog"', 20)
    go(f'{AT}/v1 {TO} COMPONENTS all DRAWERS "main={HERE}/X"', 20)
    go(f'{AT}/v1 {TO} COMPONENTS all DRAWERS "sdk=Other"', 20)
    go(f'{AT}/v1 {TO} BACKUPS Kept', 20)
    go(f'{AT}/fixed {TO} BACKUPS NONE', 20)
    check('none of these changed anything', 'old' in text(f'{LIBS}/shared') and not listing(HERE))

    fresh(); go(f'{AT}/v1 {TO} COMPONENTS all'); REC = 'SYS:Alpaca/records/org.alpaca.choices'
    devhub('get', machine, REC, d); whole = open(os.path.join(d, 'org.alpaca.choices'), 'rb').read()
    def record(name, data, seal=True):
        if seal: data = data[:data.rindex(b'end ')]; data += b'end ' + hashlib.sha256(data).hexdigest().encode() + b'\n'
        open(os.path.join(d, name), 'wb').write(data); devhub('put', machine, f'{os.path.join(d, name)}={REC}')
    before = listing(HERE) | listing(LIBS)
    for name, data, seal, word in (('newer-line', whole.replace(b'backups ', b'future thing\nbackups '), True, 'newer version of Alpaca'),
                                   ('newer-first', whole.replace(b'RECORD 1', b'RECORD 2'), True, 'newer version of Alpaca'),
                                   ('damaged', whole.replace(b'name Choices', b'name Chaices'), False, 'is damaged')):
        record(name, data, seal)
        for c in (f'{AT}/v2', gone): r = go(c, 20); check(f'{name}: it says so', word in r, r)
        r = run('SYS:Alpaca/Alpaca INSTALLED'); check(f'{name}: in the list', word in r, r)
    check('and nothing was changed', listing(HERE) | listing(LIBS) == before)
    record('whole', whole); go(gone)
finally:
    run('UnSetEnv ALPACA_TEST'); run(f'Delete {AT} {HERE} {LIBS} SYS:Alpaca ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
