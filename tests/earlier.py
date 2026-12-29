"""Unpacking an installer (EXTRACT), and updating an installation that was made without Alpaca or whose drawer was moved.
Usage: earlier.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. The program is build/runtime/waiter1 to 3, beside the test runtime."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(os.path.join(d, 'x', 'data'))
AT, BASE, ID, PROG = 'RAM:alpaca-earlier', 'Test:alpaca earlier', 'org.alpaca.earlier', 'alpacawaiter'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='latin-1').stdout
def run(c): return devhub('run', machine, c)
def script(*lines):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n', encoding='latin-1').write('FailAt 21\n' + '\n'.join(lines) + '\n')
    return devhub('script', machine, '--ok', '21', '--limit', '50', f)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def get(name):
    to = os.path.join(d, 'got'); os.makedirs(to, exist_ok=True)
    f = os.path.join(to, name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, 'rb').read() if os.path.exists(f) else None
def files(where): return sorted(l[3:] for l in run(f'List "{where}" ALL LFORMAT "in %P%n"').splitlines() if l.startswith('in '))
def go(what, expected=0):
    r = run(what)
    check(f'{what.split("/", 1)[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r, r)
    return r

for v in '123': shutil.copy(os.path.join(os.path.dirname(runtime), 'waiter' + v), os.path.join(d, 'x', 'w' + v))
def put(n, b): open(os.path.join(d, 'x', n), 'wb').write(b)
put('data/level', b'new level\n'); put('data/same', b'same\n'); put('readme', b'new readme\n'); put('x.library', b'$VER: x.library 1.0 (1.1.2026)\0'); put('big', os.urandom(5 << 20))
put('mine.lua', b'function plan() alpaca.write("mine", "ours") end\n'); put('manual.txt', b'Copy the drawer anywhere.\n'); put('no.lua', b'function start() alpaca.stop("not on this Amiga") end\n')
def make(name, version, w, more='', package='', files=''):
    p = os.path.join(d, name + '.toml')
    os.makedirs(os.path.join(d, 'p' + w), exist_ok=True); shutil.copy(os.path.join(d, 'x', 'w' + w), os.path.join(d, 'p' + w, PROG))
    open(p, 'w', newline='\n').write(f'''[package]
id = "{ID}"
name = "Earlier"
version = "{version}"
drawer = "alpaca earlier"
date = 2026-01-01
{package}
{more}
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "p{w}/{PROG}", comment = "a comment" }}, {{ from = "x/data/*", to = "{{drawer}}/data" }}, {{ from = "x/readme", protect = "r" }}{files}]
[[component]]
id = "lib"
name = "The library"
files = [{{ from = "x/x.library", to = "LIBS:alpacaearlier" }}]
''')
    r = subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if r.returncode: sys.exit(r.stdout)
earlier = f'[earlier]\nprogram = "{PROG}"\nfiles = ["data/level"]\nremove = ["oldtool", "olddrawer"]\nstartup = ["Old Earlier"]\n[scripts]\nfile = "x/mine.lua"\n'
make('new', '2.0', '2', earlier); make('next', '3.0', '3', earlier); make('older', '1.0', '1', earlier); make('plain', '2.0', '2')
extra = '[[assign]]\nname = "ALPACAEARLIER"\npath = "{drawer}/data"\n[[write]]\nfile = "{drawer}/cfg"\ntext = "a=1"\n[scripts]\nfile = "x/no.lua"\n'
make('older2', '2.1', '2', earlier + '[[startup]]\nline = "Echo >NIL: earlier"\n'); make('stops', '2.0', '2', extra, files=', { from = "x/big" }'); make('manual', '2.0', '2', extra, 'manual = "x/manual.txt"')
icons = '[[icon]]\nfor = "{drawer}"\npicture = "x/i.png"\n[[icon]]\nfor = "{drawer}/%s"\npicture = "x/i.png"\n' % PROG
own = '[[component]]\nid = "sdk"\nname = "SDK"\ndrawer = "Test:alpaca earlier third"\nfiles = [{ from = "x/data/*", to = "{component}/sub" }]\n'
shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'builder', 'art', 'installer.png'), os.path.join(d, 'x', 'i.png'))
make('icons', '2.0', '2', icons + own); put('huge', bytes(500 << 20)); make('long', '2.0', '2', files=', { from = "x/huge" }')
s = open(os.path.join(d, 'plain.toml')).read().replace('drawer = "alpaca earlier"', 'drawer = "System"'); open(os.path.join(d, 'system.toml'), 'w', newline='\n').write(s)
subprocess.run([alpaca, 'build', os.path.join(d, 'system.toml'), '-o', os.path.join(d, 'system'), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
clean = '\n'.join(f'Delete >NIL: "{n}" ALL QUIET FORCE' for n in (BASE, BASE + ' moved', BASE + ' third', 'RAM:ae', 'SYS:Alpaca', 'LIBS:alpacaearlier', f'ENVARC:AppDir/{PROG}', f'ENV:AppDir/{PROG}'))   # with several names Delete stops at the first that is missing
def old(where, v='1', used=True):
    """As an archive without Alpaca leaves it, and started once."""
    script(f'MakeDir "{where}"', f'MakeDir "{where}/data" "{where}/olddrawer"', f'Copy {AT}/w{v} "{where}/{PROG}"', f'Echo "old level" TO "{where}/data/level"', f'Echo "same" TO "{where}/data/same"',
           f'Echo "mine" TO "{where}/mine"', f'Echo "tool" TO "{where}/oldtool"', f'Echo "x" TO "{where}/olddrawer/x"', *([f'"{where}/{PROG}"', 'Wait 3'] if used else []))
startup = get('SYS:S/User-Startup')
if startup is None: sys.exit('the machine does not answer')
try:
    script(clean, f'MakeDir {AT}')
    devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('new', 'next', 'older', 'older2', 'plain', 'stops', 'manual', 'icons', 'long', 'system')), *(f'{os.path.join(d, "x", "w" + v)}={AT}/w{v}' for v in '123'))

    # unpacking
    before = files('SYS:S') + files('LIBS:')
    go(f'{AT}/stops AGREE TO RAM:ae/no QUIET', 20)
    go(f'{AT}/stops EXTRACT RAM:ae/all')
    got = files('RAM:ae/all')
    want = ['Manual installation.txt', 'Script.lua', 'System/LIBS/alpacaearlier/x.library', *(f'alpaca earlier/{n}' for n in (PROG, 'big', 'data/level', 'data/same', 'readme'))]
    check('all files are there, also where installing is refused', [g.split('RAM:ae/all/')[-1].split('Disk:ae/all/')[-1] for g in got if '.' in g or not g.endswith(('System', 'LIBS', 'alpacaearlier', 'data', 'alpaca earlier'))] == sorted(want), got)
    check('a large one is the same', get('RAM:ae/all/alpaca earlier/big') == open(os.path.join(d, 'x', 'big'), 'rb').read())
    t = run(f'List "RAM:ae/all/alpaca earlier/{PROG}" "RAM:ae/all/alpaca earlier/readme" LFORMAT "%n %a %c"') + run('List "RAM:ae/all/alpaca earlier/readme" LFORMAT "%n %a"')
    check('bits and comments are right', f'{PROG} ----rwed a comment' in t and 'readme ----r---' in t, t)
    n = get('RAM:ae/all/Manual installation.txt').decode('latin-1')
    check('the text names the places, the option and what the installer does', all(w in n for w in ('System/LIBS  ->  LIBS:', '"The library", which is optional', 'ALPACAEARLIER: {drawer}/data', '{drawer}/cfg', '    a=1', 'Script.lua')), n)
    check('nothing else was made', files('SYS:S') + files('LIBS:') == before and not files('SYS:Alpaca'), files('SYS:Alpaca'))
    r = go(f'{AT}/stops EXTRACT RAM:ae/all', 20)
    check('a drawer that is full is refused', 'new or empty' in r, r)
    go(f'{AT}/stops EXTRACT RAM:ae FILES x.library QUIET')
    check('one file goes straight into the drawer', get('RAM:ae/x.library') == open(os.path.join(d, 'x', 'x.library'), 'rb').read())
    r = go(f'{AT}/stops EXTRACT RAM:ae FILES x.library', 20)
    check('and is never replaced', 'never replaces' in r, r)
    go(f'{AT}/stops EXTRACT RAM:ae/some FILES "#?/data/#?"')
    check('a pattern takes several', len([f for f in files('RAM:ae/some') if f.endswith(('level', 'same'))]) == 2 and not get('RAM:ae/some/Manual installation.txt'), files('RAM:ae/some'))
    r = go(f'{AT}/stops EXTRACT RAM:ae/none FILES nothing', 20)
    check('a wrong name says so and makes nothing', 'LIST shows' in r and not run('List RAM:ae LFORMAT "in %n"').count('in none'), r)
    script(f'MakeDir "RAM:ae/part" "RAM:ae/part/alpaca earlier"', f'Echo x TO "RAM:ae/part/alpaca earlier/readme"')
    go(f'{AT}/plain EXTRACT RAM:ae/part FILES "#?(level|readme|same)"', 20)
    check('after a failure only the old file is left', sorted(f.split('part/')[-1] for f in files('RAM:ae/part')) == ['alpaca earlier', 'alpaca earlier/readme'], files('RAM:ae/part'))
    go(f'{AT}/manual EXTRACT RAM:ae/manual QUIET')
    check("the author's text is taken instead", get('RAM:ae/manual/Manual installation.txt') == b'Copy the drawer anywhere.\n' and get('RAM:ae/manual/Script.lua') is None)
    r = run(f'{AT}/manual LIST') + run(f'{AT}/manual LICENCES')
    check('and LIST and LICENCES say nothing of it', 'anual' not in r.replace(f'{AT}/manual', ''), r[:500])
    check('a wrong pattern', 'not a valid pattern' in go(f'{AT}/plain EXTRACT RAM:ae/x FILES "(a"', 20))

    # the same as an installation makes, with icons
    script(clean); go(f'{AT}/icons AGREE TO "{BASE}" COMPONENTS all QUIET'); go(f'{AT}/icons EXTRACT RAM:ae/i QUIET')
    def tree(where): return {l[3:].split('|')[0]: l for l in script(f'CD "{where}"', 'List ALL FILES LFORMAT "in %P%n|%l|%a|%d %t|%c"').splitlines() if l.startswith('in ')}
    there, ours = tree(BASE), tree('RAM:ae/i/alpaca earlier')
    check('names, sizes, bits, dates and comments are the same, icons too', ours and there == {**ours, **{n: there.get(n) for n in ('Uninstall', 'Uninstall.info')}} and f'{PROG}.info' in ours and None not in there.values(), [there, ours])
    check("the drawer's icon is beside it, and Uninstall is left out", get('RAM:ae/i/alpaca earlier.info') == get(f'{BASE}.info') and not any(f.split('/')[-1].startswith('Uninstall') for f in files('RAM:ae/i')), files('RAM:ae/i'))
    check('a component with its own drawer', tree('RAM:ae/i/Components/sdk') == tree(f'{BASE} third') != {}, files('RAM:ae/i'))
    go(f'{AT}/icons EXTRACT RAM:ae/u FILES "Uninstall#?"', 20)
    go(f'{AT}/system EXTRACT RAM:ae/s QUIET')
    check('a drawer called System', get('RAM:ae/s/Program/readme') == b'new readme\n', files('RAM:ae/s'))
    t = run('List "RAM:ae/s/Manual installation.txt" LFORMAT "%a"')
    check("the text can't be started", '----rw-d' in t, t)
    here = BASE + ' moved'
    script(f'MakeDir "{here}"'); devhub('run', '--no-wait', machine, f'{AT}/long EXTRACT "{here}/new"')
    for i in range(60):
        if files(here): break
    n = [l for l in run('Status').splitlines() if '/long' in l]
    half = files(here)
    if n: run('Break ' + n[0].split()[1].strip(':') + ' C')
    script('Wait 3')
    check('Ctrl-C while unpacking leaves nothing', n and half and not files(here), [n, half, files(here)])

    # an earlier installation
    script(clean)
    old(f'{BASE} moved'); old(BASE, '2', used=False)
    r = go(f'{AT}/new AGREE QUIET', 20)
    check('it is found where it was started, but QUIET only names it', f'{BASE} moved' in r and not files('SYS:Alpaca'), r)
    r = go(f'{AT}/plain AGREE QUIET', 20)
    check('without [earlier] nothing is looked for', 'Say where' in r, r)
    script(f'Rename "{BASE} moved/data/level" "{BASE} moved/data/other"')
    check('another program of this name is not taken', 'Say where' in go(f'{AT}/new AGREE QUIET', 20))
    go(f'{AT}/new AGREE TO "{BASE} moved" QUIET', 20)
    script(f'Rename "{BASE} moved/data/other" "{BASE} moved/data/level"')
    check('the entry in APPDIR: is still the same', b'alpaca earlier moved' in (get(f'ENVARC:AppDir/{PROG}') or b''))
    run(f'Copy SYS:S/User-Startup RAM:ae-startup'); script('Echo ";BEGIN Old Earlier*NAssign OLDE: SYS:*N;END Old Earlier" >>SYS:S/User-Startup')
    old_startup = get('SYS:S/User-Startup')
    run('SetEnv ALPACA_TEST "fail 9"'); go(f'{AT}/new AGREE TO "{BASE} moved" QUIET', 20); run('UnSetEnv ALPACA_TEST')
    check('after a failure it is as before', get(f'{BASE} moved/data/level') == b'old level\n' and get(f'{BASE} moved/oldtool') == b'tool\n' and get('SYS:S/User-Startup') == old_startup)
    r = go(f'{AT}/new AGREE TO "{BASE} moved"')
    check('its version is named', 'Version 1.0 is in this drawer' in r, r)
    now = files(f'{BASE} moved')
    check('it is updated, with copies', get(f'{BASE} moved/data/level') == b'new level\n' and sum('.bak-' in f for f in now) == 5 and get(f'{BASE} moved/mine') == b'mine\n', now)
    check('the old files are gone, the drawer too', not any(f.endswith(('/oldtool', '/olddrawer')) for f in now), now)
    s = get('SYS:S/User-Startup')
    check('and the old startup lines', b'Old Earlier' not in s and s.replace(b'\r', b'') == get('RAM:ae-startup').replace(b'\r', b''), s)
    check('all files are ours now', get(f'SYS:Alpaca/records/{ID}').count(b'\nfile ') == 4)
    go(f'{AT}/new AGREE QUIET'); go(f'SYS:Alpaca/Alpaca VERIFY {ID}')

    # a program that is running
    devhub('run', '--no-wait', machine, f'"{BASE} moved/{PROG}" 25')
    r = go(f'{AT}/next AGREE QUIET', 20)
    check('a running program is named', PROG in r and 'Nothing was changed' in r, r)
    go(f'{AT}/next AGREE RUNNING QUIET')
    check('with RUNNING it is replaced anyway', b' 3.0 (' in get(f'{BASE} moved/{PROG}'))
    script('Wait 25')
    script(f'MakeDir RAM:ae', f'Copy {AT}/w1 RAM:ae/{PROG}'); devhub('run', '--no-wait', machine, f'RAM:ae/{PROG} 15')
    go(f'{AT}/new AGREE OLDER QUIET'); script('Wait 15')

    # its drawer is moved
    script(f'Rename "{BASE}" "{BASE} third"', f'Rename "{BASE} moved" "{BASE}"', f'"{BASE}/{PROG}"', 'Wait 3')
    r = go(f'{AT}/next AGREE QUIET', 20)
    check('a moved drawer is found by its files', 'where it was' in r and BASE in r, r)
    run('SetEnv ALPACA_TEST "fail 7"'); go(f'{AT}/next AGREE TO "{BASE}" QUIET', 20); run('UnSetEnv ALPACA_TEST')
    check('after a failure the record is the old one', b'alpaca earlier moved\n' in get(f'SYS:Alpaca/records/{ID}'))
    go(f'{AT}/next AGREE TO "{BASE}" QUIET')
    rec = get(f'SYS:Alpaca/records/{ID}')
    check('it is updated in its new place', b'alpaca earlier\n' in rec and b'moved' not in rec and b' 3.0 (' in get(f'{BASE}/{PROG}') and not files(f'{BASE} moved'), rec)
    go(f'{AT}/next AGREE TO "{BASE} third" QUIET', 20)
    script(f'Rename "{BASE}" "{BASE} moved"', f'"{BASE} moved/{PROG}"', 'Wait 3')
    r = go(f'SYS:Alpaca/Alpaca UNINSTALL {ID}')
    check('uninstalling says where the moved files are', f'{BASE} moved' in r and get(f'{BASE} moved/{PROG}'), r)

    # a new installation beside an old one leaves that alone
    script(clean); old(BASE)
    script('Echo ";BEGIN Old Earlier*NAssign OLDE: SYS:*N;END Old Earlier" >>SYS:S/User-Startup')
    before = files(BASE)
    go(f'{AT}/new AGREE TO "{BASE} third" QUIET'); go(f'SYS:Alpaca/Alpaca VERIFY {ID}')
    now = files(f'{BASE} third')
    check('a new drawer has only our files', not any('.bak-' in f for f in now) and len(now) == 6, now)
    go(f'{AT}/next AGREE QUIET'); go(f'{AT}/older2 AGREE OLDER QUIET')
    s = get('SYS:S/User-Startup')
    check('installing and updating leave the old one and its startup lines', files(BASE) == before and b';BEGIN Old Earlier' in s and b'Echo >NIL: earlier' in s, s)
    go(f'SYS:Alpaca/Alpaca UNINSTALL {ID}')
    s = get('SYS:S/User-Startup')
    check('so does uninstalling. Only the written text and the library stay', files(BASE) == before and b';BEGIN Old Earlier' in s and b'Echo >NIL: earlier' not in s and files(f'{BASE} third') == [f'{BASE} third/mine'] and files('LIBS:alpacaearlier') == ['LIBS:alpacaearlier/x.library'] and not files('SYS:Alpaca'), [files(BASE), before, files(f'{BASE} third'), files('LIBS:alpacaearlier'), files('SYS:Alpaca'), s[-200:]])

    # uninstalling after a takeover
    script(f'Echo "old icon" TO "{BASE}/user.info"'); go(f'{AT}/older2 AGREE TO "{BASE}" QUIET')
    s = get('SYS:S/User-Startup')
    check('taking over with startup lines of our own', b'Old Earlier' not in s and b'Echo >NIL: earlier' in s, s)
    devhub('run', '--no-wait', machine, f'"{BASE}/{PROG}" 15')
    r = go(f'SYS:Alpaca/Alpaca UNINSTALL {ID} QUIET', 20)
    check('not while it is running', PROG in r and get(f'{BASE}/{PROG}'), r)
    script('Wait 15'); go(f'SYS:Alpaca/Alpaca UNINSTALL {ID} QUIET')
    now = [f.split('alpaca earlier/')[-1] for f in files(BASE)]
    check("the user's files and the copies stay, ours are gone", {'mine', 'user.info'} <= set(now) and not {PROG, 'readme', 'data/level'} & set(now) and sum('.bak-' in f for f in now) == 5, now)
    check('and the startup lines', b'earlier' not in get('SYS:S/User-Startup').lower())

    # a newer version that Alpaca didn't install
    script(clean); old(BASE, '3')
    r = go(f'{AT}/new AGREE TO "{BASE}" QUIET', 20)
    check('a newer one is not replaced', 'OLDER' in r and b' 3.0 (' in get(f'{BASE}/{PROG}'), r)
    go(f'{AT}/new AGREE TO "{BASE}" OLDER QUIET')
    check('with OLDER it is', b' 2.0 (' in get(f'{BASE}/{PROG}'))
finally:
    script('UnSetEnv ALPACA_TEST', clean, f'Delete {AT} RAM:ae-startup ALL QUIET FORCE')
    f = os.path.join(d, 'startup'); open(f, 'wb').write(startup); devhub('put', machine, f'{f}=SYS:S/User-Startup')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
