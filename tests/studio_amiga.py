"""Alpaca Studio on an Amiga, used with mouse and keys as from Workbench: opening, templates, the pages, building, ending, and its speed.
Usage: studio_amiga.py <folder> <alpaca.exe> <AlpacaStudio for AmigaOS> <DevHub machine> [--slowest <ms>] [--large]

Both programs have to be the same version. The machine has to be booked and running, with a Workbench of at least 1700 x 1000 and
clib4.library 2.6 or newer. Everything goes to RAM: and is deleted at the end, and so are Studio's settings if there were none.
--slowest: how long a click may take to be shown (100 on an X5000, 600 on QEMU). --large: 2000 files and 24 MB, 75 seconds on an X5000 and many minutes on QEMU.
Pictures of each step go to the folder. Not covered: accents with a dead key, which the test tool can't send."""
import json, os, random, re, shutil, subprocess, sys, time
from both_lha import lha
a = sys.argv[1:]
large = '--large' in a
if large: a.remove('--large')
slowest = 600
if '--slowest' in a: i = a.index('--slowest'); slowest = int(a[i + 1]); del a[i:i + 2]
d, alpaca, studio = map(os.path.abspath, a[:3]); machine = a[3]
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/p')
AT = 'RAM:alpaca-window'; wrong = 0
def devhub(*c): return subprocess.run([hub, *c], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode('utf-8', 'replace')
def run(c): return devhub('run', '--limit', '60', machine, c)
def call(m, **p): return re.sub(r'\AYour time with .*\n', '', devhub('call', machine, m, json.dumps(p)))      # without DevHub's notice when a booking ends soon
def check(what, ok, more=''):
    global wrong
    wrong += not ok; print('ok   ' if ok else 'WRONG', what, '' if ok else str(more)[-1500:], flush=True)
def until(test, limit=15, every=.4):
    end = time.time() + limit
    while time.time() < end:
        if r := test(): return r
        time.sleep(every)
def window(name='Alpaca Studio'):
    """The window whose title begins like this: its title and place."""
    def walk(x):
        if isinstance(x, dict):
            if str(x.get('title', '')).startswith(name): return x
            x = list(x.values())
        for y in x if isinstance(x, list) else []:
            if r := walk(y): return r
    try: return walk(json.loads(call('wb.windows')))
    except ValueError: return None
def title(): return (window() or {}).get('title', '')
def click(x, y): devhub('click', machine, str(place[0] + x), str(place[1] + y)); time.sleep(.3)
def key(k): devhub('key', machine, k); time.sleep(.4)
shots = 0
def picture():
    global shots
    shots += 1; devhub('picture', machine, f'{d}/{shots}.png')
def menu(x, y):
    """Chooses an item by its place on the screen."""
    call('input.mouse_move', x=x, y=8); call('input.button', button='right', state='down', confirm=True); time.sleep(.4)
    for t in range(1, 5): call('input.mouse_move', x=x, y=8 + (y - 8) * t // 4)
    time.sleep(.3); picture(); call('input.button', button='right', state='up', confirm=True); time.sleep(.8)
def get(name):
    to = d + '/got'; os.makedirs(to, exist_ok=True); f = os.path.join(to, re.split('[/:]', name)[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, 'rb').read() if os.path.exists(f) else None
def times():
    """What Studio wrote about its pictures: (milliseconds, line)."""
    return [(int(m[1]), x) for x in (get(AT + '/times') or b'').decode('latin-1').splitlines() if (m := re.match(r'(\d+) ms: ', x))]
def shown(l): return sorted(t for t, x in l if 'PointerButton' in x)
def ended(): return until(lambda: not window() and 'AlpacaStudio' not in call('sys.tasks'))
# Started from the Shell, its process is only called "Background CLI", so DevHub has to know whether it has ended.
def shell(package): return re.findall(r'\d+', re.sub(r'(?m)^Your time with .*$', '', devhub('run', '--no-wait', machine, f'{AT}/AlpacaStudio {AT}/{package}/alpaca.toml')))[-1]
def going(): return re.findall(r'Process +(\d+)[^\n]*AlpacaStudio', run('Status'))
def cli(): return (going() or ['0'])[-1]
def state(r): return [x for x in devhub('runs', machine).splitlines() if x.startswith(r)], going()
def finished(r, limit=15): return until(lambda: not going(), limit)
def gone(r): return finished(r) and not window()
def open_package(path):
    key('ramiga+o'); until(lambda: window('Open a package')); time.sleep(.5); devhub('type', machine, path); key('return'); key('return')
    return until(lambda: path in title())
def listed(where): return run(f'List {where} NOHEAD LFORMAT "=%N="')
# From the window's upper left corner.
BUILD, TREE, NAME, CLOSE = (385, 60), (494, 60), (440, 130), (13, 13)
ONLY = (454, 723), (531, 723)
def page(n): click(48, 130 + 17 * n)
TEMPLATES = (40, 77)            # Project, Open template..., on the screen

shutil.copytree(here + '/examples/weather', d + '/p/weather', ignore=lambda _, l: [x for x in l if x.startswith('Install_') or x.endswith('.lha')])
sent = [(os.path.join(r, f), os.path.relpath(os.path.join(r, f), d + '/p').replace('\\', '/')) for r, _, l in os.walk(d + '/p') for f in l]
if 'exit code 0,' in run(f'List >NIL: {AT}'): sys.exit(f'{AT} is there already')
had = 'exit code 0,' in run('List >NIL: ENVARC:AlpacaStudio')
try:
    print(devhub('put', machine, f'{studio}={AT}/AlpacaStudio', *(f'{f}={AT}/{n}' for f, n in sent)).strip().split('\n')[-1][:80])
    version = subprocess.run([alpaca, '--version'], stdout=subprocess.PIPE, text=True).stdout.split()[1]
    check('the same version as alpaca.exe', f'AlpacaStudio {version}' in run(f'Version FILE {AT}/AlpacaStudio'), version)
    run(f'SetEnv STUDIO_TIMES {AT}/times'); run(f'Copy SYS:Utilities/NotePad.info {AT}/AlpacaStudio.info')     # any program's icon: Workbench wants one
    devhub('run', '--no-wait', machine, f'WBRun {AT}/AlpacaStudio')
    w = until(window); check('it starts from Workbench', w and 'AlpacaStudio' in call('sys.tasks'))
    if not w: sys.exit(1)
    place = [w.get('left', w.get('x')), w.get('top', w.get('y'))]
    time.sleep(2); n = len(times()); time.sleep(2)
    check('it rests while nothing happens', len(times()) == n <= 6, n)
    menu(*TEMPLATES); picture()
    want = set(os.listdir(here + '/builder/templates')); got = set(re.findall('=(.+?)=', listed(AT + '/Templates')))
    check(f'the {len(want)} templates are beside the program', got == want, got)
    key('esc')
    check('it opens a package', open_package(f'{AT}/weather/alpaca.toml'), window()); picture()
    check('the title bar has the version', re.match(r'Alpaca Studio v\d+\.\d+ \[ ', title()), title())
    for i in [*range(1, 13), 0]: page(i)
    click(*TREE); time.sleep(.5); picture(); click(*TREE)
    click(*NAME); devhub('type', machine, 'abc'); time.sleep(.6)
    check('a change is shown in the title', '*' in title(), title())
    page(1); time.sleep(1); [click(*x) for x in ONLY]; time.sleep(1); picture()                  # only for an A1222 and an X5000
    click(*BUILD)
    check('it builds an installer', until(lambda: '-Install.lha' in listed(AT + '/weather')), listed(AT + '/weather'))
    time.sleep(1); picture()
    check('and has saved the change', '*' not in title(), title())
    toml = get(f'{AT}/weather/alpaca.toml') or b''; check('it is in the settings', b'abc"' in toml, toml[:300])
    check('the ticked Amigas too', b'only_on = ["a1222", "x5000"]' in toml, toml)
    open(d + '/p/weather/alpaca.toml', 'wb').write(toml)
    r = subprocess.run([alpaca, 'build', 'alpaca.toml'], cwd=d + '/p/weather', stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    for f in [f for f in os.listdir(d + '/p/weather') if f.startswith('Install_') or f.endswith('.lha')]:
        check(f'{f} is the same as from Windows', get(f'{AT}/weather/{f}') == open(f'{d}/p/weather/{f}', 'rb').read(), r.stdout)
    s = shown(times()); check(f'{len(s)} clicks: half of them shown within {s[len(s) // 2]} ms, the slowest took {s[-1]} ms', len(s) > 25 and s[-1] <= slowest, sorted(times())[-3:])
    if large:
        rnd = random.Random(1); words = [bytes(rnd.choices(b'abcdefghijklmnopqrstuvwxyz', k=rnd.randint(2, 9))) for _ in range(4000)]
        for i in range(2000):
            os.makedirs(f'{d}/large/files/d{i % 40}', exist_ok=True)
            open(f'{d}/large/files/d{i % 40}/text{i}', 'wb').write(b' '.join(rnd.choices(words, k=1000)))
        open(d + '/large/files/data', 'wb').write(rnd.randbytes(12 << 20))
        open(d + '/large/alpaca.toml', 'w', newline='\n').write('[package]\nid = "org.alpaca.large"\nname = "Large"\nversion = "1.1"\ndrawer = "Large"\ndate = 2026-01-31\n[[component]]\nid = "a"\nname = "A"\nrequired = true\nfiles = [{ from = "files/**" }]\n')
        # Large files one by one, or the checksums of the archive take long.
        l = [(os.path.relpath(os.path.join(r, f), d + '/large').replace('\\', '/'), open(os.path.join(r, f), 'rb').read()) for r, _, x in os.walk(d + '/large') for f in x if f != 'data']
        open(d + '/large.lha', 'wb').write(lha(l))
        devhub('put', machine, f'{d}/large.lha={AT}/large.lha', f'{d}/large/files/data={AT}/large/files/data'); devhub('run', '--limit', '100', machine, f'C:LhA -q x {AT}/large.lha {AT}/large/')
        n = len(times()); check('it opens 2000 files', open_package(f'{AT}/large/alpaca.toml'), window())
        page(1); time.sleep(1.5); picture(); l = sorted(times()[n:])
        check(f'and shows them within {l[-1][0]} ms', l[-1][0] <= 2 * slowest, l[-3:])
        n = len(times()); start = time.time(); click(*BUILD); time.sleep(1)
        for i in range(7): page(i)
        early = '=Install_Large=' not in listed(AT + '/large'); picture(); l = times()[n:]; s = shown(l)
        check(f'while it builds, {len(s)} clicks are shown, the slowest within {s[-1] if s else None} ms', early and len(s) > 10 and s[-1] <= 3 * slowest, (early, sorted(l)[-3:]))
        check('it is built', until(lambda: '=Install_Large=' in listed(AT + '/large'), 600, 8)); print(f'     after about {time.time() - start:.0f} seconds')
        subprocess.run([alpaca, 'build', 'alpaca.toml', '-o', d + '/Install_Large'], cwd=d + '/large', stdout=subprocess.DEVNULL)
        time.sleep(1); check('the same as from Windows', get(f'{AT}/large/Install_Large') == open(d + '/Install_Large', 'rb').read()); picture()
    n = len(times()); menu(40, 180); time.sleep(1); picture(); opened = len(times()); key('esc'); time.sleep(.5)       # Project, About...
    check('"About" opens and closes', window() and n < opened < len(times()), (n, opened, len(times()), window()))
    click(*CLOSE); check('it ends with its close gadget', ended(), window())
    # In the middle of a build: 8 MB that can't be made smaller take long.
    os.makedirs(d + '/half'); open(d + '/half/data', 'wb').write(random.Random(2).randbytes(8 << 20))
    open(d + '/half/alpaca.toml', 'w', newline='\n').write('[package]\nid = "org.alpaca.half"\nname = "Half"\nversion = "1.1"\ndrawer = "Half"\n[[component]]\nid = "a"\nname = "A"\nrequired = true\nfiles = [{ from = "data" }]\n')
    devhub('put', machine, f'{d}/half/data={AT}/half/data', f'{d}/half/alpaca.toml={AT}/half/alpaca.toml')
    for wait in 1.5, .5, 3:
        r = shell('half'); until(lambda: 'half' in title()); time.sleep(1)
        click(*BUILD); time.sleep(wait); picture(); early = '=Install_Half=' not in listed(AT + '/half'); click(*CLOSE)
        check(f'closed after {wait} seconds of building, it ends without an installer', early and gone(r) and '=Install_Half=' not in listed(AT + '/half'), (early, window(), state(r)))
    # From the Shell, and Ctrl-C.
    r = shell('weather')
    check('it starts from the Shell with a file', until(lambda: 'weather' in title()) and not finished(r, 1), state(r))
    time.sleep(1); said = devhub('stop-run', r); check('it ends after Ctrl-C', 'Ctrl-C' in said and 'ignored' not in said and gone(r), said)
    # Not while a requester is open: a thread waits for it. After that at once, when the thread has only just ended.
    for how in 'its close gadget', 'Ctrl-C':
        r = shell('weather'); until(lambda: 'weather' in title()); time.sleep(1)
        key('ramiga+o'); opened = until(lambda: window('Open a package')); devhub('stop-run', r); time.sleep(1)
        check('Ctrl-C does nothing while a requester is open', opened and window('Open a package') and window() and not finished(r, 1), (opened, window()))
        key('esc'); until(lambda: not window('Open a package'))
        if how == 'Ctrl-C': run(f'Break {cli()} C')
        else: click(*CLOSE)
        check(f'it ends with {how} after the requester', not window('Open a package') and gone(r), (window(), state(r)))
finally:
    if window(): print('Studio is still open, so its files stay'); wrong += 1
    else: run(f'Delete {AT} ENV:STUDIO_TIMES {"" if had else "ENVARC:AlpacaStudio ENV:AlpacaStudio"} ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong'); sys.exit(wrong > 0)
