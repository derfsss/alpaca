"""Installers that were made only with the forms of Alpaca Studio: does everything arrive on an Amiga?
Usage: studio.py <folder> <alpaca.exe> <DevHub machine> [<folder for pictures>]

The machine has to be booked, running and emulated: this PC is the server of a download (10.0.2.2). It needs Test:, ContextMenus
and AmiDock. The Studio test packages_for_an_amiga makes the packages. Nothing of them is started, and no restart is made.
Settings are put back at the end."""
import glob, hashlib, os, shutil, struct, subprocess, sys, time
d, alpaca = map(os.path.abspath, sys.argv[1:3]); machine = sys.argv[3]
pictures = os.path.abspath(sys.argv[4]) if len(sys.argv) > 4 else d
here = os.path.dirname(os.path.abspath(__file__)); root = os.path.dirname(here)
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(os.path.join(d, 'web')); os.makedirs(pictures, exist_ok=True)
AT, TO, PORT = 'RAM:alpaca-studio', 'Test:StudioTest', 8093
LIBS = 'SYS:Libs/alpaca-studio'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def script(*lines):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n').write('FailAt 21\n' + '\n'.join(lines) + '\n')
    return devhub('script', machine, '--ok', '21', '--limit', '60', f)
def get(name):
    to = os.path.join(d, 'got'); os.makedirs(to, exist_ok=True)
    f = os.path.join(to, name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, 'rb').read() if os.path.exists(f) else None
def put(name, data):
    f = os.path.join(d, 'put'); open(f, 'wb').write(data)
    devhub('put', machine, f'{f}=RAM:alpaca-put'); script(f'Copy RAM:alpaca-put "{name}"', 'Delete RAM:alpaca-put QUIET')
def there(f): return 'exit code 0,' in run(f'List >NIL: "{f}"')
def alpaca_run(what, expected=0):
    r = run(what); check(f'{what.split("/")[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r, r)
    return r
def crc16(b):
    c = 0
    for x in b:
        c ^= x
        for _ in range(8): c = c >> 1 ^ 0xA001 if c & 1 else c >> 1
    return c
def lha(name, data):
    n = name.encode()
    h = b'-lh0-' + struct.pack('<IIIBB', len(data), len(data), 0x5C210000, 0x20, 0) + bytes([len(n)]) + n + struct.pack('<H', crc16(data))
    return bytes([len(h), sum(h) & 255]) + h + data + b'\0'

# ---- the packages
LIB = b'\0$VER: x.library 2.24 (1.1.2026)\r\n\0' + bytes(range(256)) * 100
open(os.path.join(d, 'web', 'good.lha'), 'wb').write(lha('Dl/Libs/x.library', LIB))
r = subprocess.run(['cargo', 'test', '--offline', '-p', 'alpaca-studio', 'packages_for_an_amiga'], cwd=root, env=dict(os.environ, ALPACA_LHA=os.path.join(d, 'web', 'good.lha')), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace')
made = os.path.join(root, 'target', 'tmp', 'studio', 'amiga')
if '1 passed' not in r.stdout: sys.exit(r.stdout)
for n in ('v1', 'v2', 'addon'): shutil.copy(os.path.join(made, n), d)
same = lambda a, b: hashlib.sha256(open(a, 'rb').read()).digest() == hashlib.sha256(open(b, 'rb').read()).digest()
subprocess.run([alpaca, 'build', os.path.join(made, 'alpaca.toml'), '-o', os.path.join(d, 'again')], check=True, stdout=subprocess.DEVNULL)
check('alpaca.exe makes the same file from the saved settings', same(os.path.join(d, 'again'), os.path.join(d, 'addon')))

# ---- the Amiga
if 'org.' in run('List SYS:Alpaca/records LFORMAT "%n"'): sys.exit('Alpaca has records on this machine. Look at them first')
MENU, DOCK, URL = 'contextmenus.cfg', 'Sys/AmiDock.amiga.com.xml', 'launch-handler/URL/ALPACASTUDIO.LH'
KEEP = [p + n for n in (MENU, DOCK) for p in ('ENVARC:', 'ENV:')] + ['S:User-Startup']
before = {n: get(n) for n in KEEP}
if None in before.values(): sys.exit(f'missing here: {[n for n in KEEP if before[n] is None]}')
server = subprocess.Popen([sys.executable, os.path.join(here, 'server.py'), os.path.join(d, 'web'), str(PORT)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    script(f'Delete {TO} {AT} {LIBS} T:alpaca-studio ALL QUIET FORCE', f'MakeDir {AT} {LIBS}')
    devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2', 'addon')))
    # The window first, before the screen blanker comes.
    devhub('run', '--no-wait', machine, f'{AT}/v1 LANGUAGE deutsch')
    check('the window opens', 'Studio Test' in devhub('wait-window', machine, 'Studio Test', '--limit', '30'))
    time.sleep(2); devhub('picture', machine, os.path.join(pictures, 'studio-1.png'))
    devhub('key', machine, 'w'); time.sleep(2); devhub('picture', machine, os.path.join(pictures, 'studio-2.png'))
    devhub('key', machine, 'a'); time.sleep(2); devhub('picture', machine, os.path.join(pictures, 'studio-3.png'))
    if 'studio/v1' in run('Status'): devhub('key', machine, 'return'); time.sleep(2)
    check('and closes', 'studio/v1' not in run('Status'))
    check('nothing was changed', not there(TO) and not there('SYS:Alpaca'))

    r = alpaca_run(f'{AT}/v1 TO {TO} AGREE SET "town=Bath" LANGUAGE deutsch DRYRUN DOWNLOAD')
    check('the script speaks German', 'Es ist fertig.' in r and 'It is ready.' not in r, r)
    r = alpaca_run(f'{AT}/v1 TO {TO} AGREE SET "town=Bath"', 20)
    check('the missing library is offered', 'Add DOWNLOAD' in r, r)
    r = alpaca_run(f'{AT}/v1 TO {TO} AGREE SET "town=Bath" DOWNLOAD')
    check('it is downloaded and unpacked', get(f'{LIBS}/x.library') == LIB)
    check('the text file has the answer', get(f'{TO}/settings') == b'TOWN=Bath\nMORE=1\n', get(f'{TO}/settings'))
    r = run(f'List {TO}/vbios FILES ALL LFORMAT "in %p%n %l"')
    want = sorted(f'in {TO}/vbios/{("old", "new", "new/more")[i % 3]}/card{i}.rom {len(f"rom {i}") * (i + 1) + i + 1}' for i in range(300))
    check('a batch of 300 files in their drawers, complete', sorted(l.strip() for l in r.splitlines() if l.startswith('in ')) == want, r[:600])
    check('the assign is there', 'exit code 0,' in run('Assign ALPSTUDIO: EXISTS'))
    check('that of the other component is not', 'exit code 0,' not in run('Assign ALPSTUDIOX: EXISTS') and not there(f'{TO}/extra'))
    s = get('S:User-Startup')
    check('the startup line and that of the script', b'alpaca-studio Bath' in s and b'alpaca-studio-script' in s, s)
    check('the variable, in both places', [(get(p + 'alpacastudio/town') or b'').strip() for p in ('ENV:', 'ENVARC:')] == [b'Bath'] * 2)
    check('the empty drawer', there(f'{TO}/levels'))
    check('the command ran', get('T:alpaca-studio') == b'Echo "prog"\n')
    i = get(f'{TO}/Prog.info') or b''
    check('the icon has its tooltypes and stack', b'ONE=1\0' in i and b'TWO\0' in i and len(i) > 78 and struct.unpack('>I', i[74:78])[0] == 123456, i[:78])
    m = get('ENVARC:' + MENU)
    lines = [l for l in m.split(b'\n') if b'Test:StudioTest' in l]
    check('three entries in the menu, in the right places', len(lines) == 3 and len(m.split(b',Workbench,>Utilities')) == 3 and b',Workbench,Studio sub,' in m.split(b',Workbench,>Utilities')[1] and 0 < m.find(b',Workbench,Studio first,') < m.find(b',Workbench,Studio top,'), lines)
    check('AmiDock has it', (get('ENVARC:' + DOCK) or b'').count(b'<string>Test:StudioTest/Prog</string>') == 1)
    u = get('ENVARC:' + URL) or b''
    check('the program for addresses', b'ClientName="Studio address"' in u and b'APPDIR:Prog' in u and b'%s' in u, u)

    put(f'{TO}/prefs', b'speed=5\nold=1\nother=2\n')
    r = alpaca_run(f'{AT}/v2 AGREE COMPONENTS extra')
    check('the update knows the answer', get(f'{TO}/settings') == b'TOWN=Bath\nMORE=1\n', r)
    check('the user\'s settings have the new names', get(f'{TO}/prefs') == b'SPEED=5\nother=2\n', get(f'{TO}/prefs'))
    check('the files of the component wish a restart, and it is only said', 'restarted' in r, r)
    x = run(f'List {TO}/extra/Extra')
    check('the component, with a comment', 'made with the forms' in x, x)
    check('its assign and its icon', 'exit code 0,' in run('Assign ALPSTUDIOX: EXISTS') and there(f'{TO}/extra/Extra.info'))
    m, k = get('ENVARC:' + MENU), get('ENVARC:' + DOCK)
    check('the removed entries are gone, the others stay', b'Studio sub' not in m and b'Studio top' in m and b'Studio first' in m and b'Test:StudioTest' not in k)

    r = alpaca_run(f'{AT}/addon AGREE SET "town=Bath"')
    check('the addon finds the drawer by itself', get(f'{TO}/addon') == b'addon\n', r)
    alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.studioaddon')
    check('only the addon is gone', not there(f'{TO}/addon') and there(f'{TO}/Prog'))
    r = run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.studiotest SETTINGS REMOVE')
    check('the old settings are named, and nothing is removed yet', 'exit code 20,' in r and 'prefs.bak-' in r and there(f'{TO}/Prog'), r)
    alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.studiotest SETTINGS REMOVE AGREE')
    left = run(f'List {TO} ALL LFORMAT "in %p%n"')
    check('its drawer is gone with everything in it', not there(TO), left)
    check('no assign, variable or address', 'exit code 0,' not in run('Assign ALPSTUDIO: EXISTS') and get('ENVARC:alpacastudio/town') is None and get('ENV:alpacastudio/town') is None and get('ENVARC:' + URL) is None)
    check('User-Startup is as before', get('S:User-Startup') == before['S:User-Startup'])
    check('the menu is as before', [get(p + MENU) for p in ('ENVARC:', 'ENV:')] == [before[p + MENU] for p in ('ENVARC:', 'ENV:')])
    check('AmiDock has nothing of it', all(b'Test:StudioTest' not in get(p + DOCK) for p in ('ENVARC:', 'ENV:')))
    r = run('List SYS:Alpaca ALL LFORMAT "in %p%n"')                # the drawer of a running program can't go; the Uninstall icon does that later
    check('nothing is left of Alpaca but its drawer', '\nin ' not in r, r)
finally:
    server.kill()
    for n, data in before.items():
        if get(n) != data: put(n, data)
    script('Assign >NIL: ALPSTUDIO: REMOVE', 'Assign >NIL: ALPSTUDIOX: REMOVE', *(f'Delete >NIL: {n} ALL QUIET FORCE' for n in (AT, TO, LIBS, 'SYS:Alpaca', 'T:alpaca-studio', 'ENVARC:alpacastudio', 'ENV:alpacastudio', 'ENVARC:' + URL, 'ENV:' + URL)))
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
