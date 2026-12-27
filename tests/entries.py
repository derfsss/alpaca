"""Entries in the context menu and in AmiDock: installing, updating, uninstalling, and what the user changed in between.
Usage: entries.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running, with ContextMenus and AmiDock set up. Their settings are put back at the end."""
import difflib, os, re, shutil, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
MENU, DOCK = 'contextmenus.cfg', 'Sys/AmiDock.amiga.com.xml'
AT = 'RAM:alpaca-entries'
wrong = 0
picture = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'examples', 'pages', 'art', 'llama.png').replace('\\', '/')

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
def differ(a, b): a, b = plain(a), plain(b); a == b or print(*[l for l in difflib.unified_diff((b or b'').decode('latin-1').split('\n'), (a or b'').decode('latin-1').split('\n'), lineterm='', n=1)][:30], sep='\n')
def plain(t): return t and re.sub(rb'(<key>(Height|Width)</key>\s*<integer>)\d+', rb'\1', t)  # AmiDock writes its own size there
def both(name): return get('ENVARC:' + name), get('ENV:' + name)

def make(name, version, entries):
    for n in ('one', 'two'): open(os.path.join(d, n), 'w', newline='\n').write(f'Echo "{n}"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.entries"
name = "Entries"
version = "{version}"
drawer = "Entries"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "one" }}, {{ from = "two" }}]
[[icon]]
for = "{{drawer}}/one"
picture = "{picture}"
[[component]]
id = "extra"
name = "Extra"
files = [{{ from = "one", to = "{{drawer}}/extra" }}]
{entries}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
one = '[[menu]]\nname = "Alpaca one"\nprogram = "{drawer}/one"\nsubmenu = "Utilities"\n'
dock = '[[dock]]\nname = "Alpaca one"\nprogram = "{drawer}/one"\n'
make('v1', '1.1', one + dock + '[[menu]]\nname = "Alpaca extra"\nprogram = "{drawer}/extra/one"\ncomponent = "extra"\n')
make('v2', '1.2', dock + '[[menu]]\nname = "Alpaca two"\nprogram = "{drawer}/two"\nsubmenu = "Utilities"\n[[menu]]\nname = "Nowhere"\nprogram = "{drawer}/one"\nsubmenu = "No such submenu"\n')
def alpaca_run(what, expected=0):
    r = run(what + ' QUIET')
    check(f'{what.split("/")[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r)
    return r

menu, dockfile = both(MENU), both(DOCK)
if None in menu + dockfile: sys.exit('ContextMenus or AmiDock has no settings here')
run(f'Delete Test:Entries SYS:Alpaca ALL QUIET FORCE'); run(f'MakeDir {AT}')
devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2')))
try:
    r = alpaca_run(f'{AT}/v1 TO Test:Entries')
    a, e = both(MENU)
    check('the menu has both entries', a.count(b',WB,Test:Entries/') == 2 and b',Workbench,Alpaca one,WB,Test:Entries/one\n' in a)
    check('ENV: has them too', a == e)
    x, y = both(DOCK)
    check('the dock has the object once', x.count(b'<string>Test:Entries/one</string>') == 1 and y.count(b'<string>Test:Entries/one</string>') == 1)
    check('the record has all three', get('SYS:Alpaca/records/org.alpaca.entries').count(b'\tAlpaca ') == 3)
    time.sleep(3)
    check('AmiDock has not written over it', plain(get('ENVARC:' + DOCK)) == plain(x))
    devhub('picture', machine, os.path.join(d, 'dock.png'))
    alpaca_run(f'{AT}/v1')
    now = both(MENU), both(DOCK); differ(now[1][0], x)
    check('installing again changes nothing', now[0] == (a, a) and tuple(map(plain, now[1])) == (plain(x), plain(y)))
    r = alpaca_run(f'{AT}/v2')
    b, e = both(MENU)
    check('the update takes out the old entries and adds the new one', b'Alpaca one' not in b and b'Alpaca extra' not in b and b.count(b'Alpaca two') == 1 and b == e)
    check('no place for one of them, and it says so', b'Nowhere' not in b and 'no place for it: Nowhere' in r)
    alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.entries')
    check('uninstalling gives back the same menu', both(MENU) == menu)
    n, m = both(DOCK)
    check('the object is gone from the dock', b'Test:Entries' not in n + m)
    differ(n, dockfile[0]); check('and the rest of the dock is the same', tuple(map(plain, (n, m))) == tuple(map(plain, dockfile)))
    time.sleep(3)
    check('AmiDock has not brought it back', b'Test:Entries' not in get('ENVARC:' + DOCK))
    # the user renames an entry and removes another
    alpaca_run(f'{AT}/v1 TO Test:Entries')
    mine = get('ENVARC:' + MENU).replace(b',Alpaca one,', b',My own name,').replace(b',Workbench,Alpaca extra,WB,Test:Entries/extra/one\n', b'')
    put('ENVARC:' + MENU, mine); put('ENV:' + MENU, mine)
    alpaca_run(f'{AT}/v1')
    check('an entry that the user took out does not come back', get('ENVARC:' + MENU) == mine)
    r = alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.entries')
    check('a renamed entry stays, and it says so', get('ENVARC:' + MENU) == mine and 'was changed, so it stays: Alpaca one' in r)
    # a failure puts everything back
    put('ENVARC:' + MENU, menu[0]); put('ENV:' + MENU, menu[1])
    run('SetEnv ALPACA_TEST "fail 12"')
    alpaca_run(f'{AT}/v1 TO Test:Entries', 20)
    run('UnSetEnv ALPACA_TEST')
    check('after a failure both are as before', both(MENU) == menu and tuple(map(plain, both(DOCK))) == tuple(map(plain, dockfile)))
finally:
    for f, (a, b) in ((MENU, menu), (DOCK, dockfile)): put('ENVARC:' + f, a); put('ENV:' + f, b)
    run('UnSetEnv ALPACA_TEST'); run(f'Delete {AT} Test:Entries SYS:Alpaca ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
