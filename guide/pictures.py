"""Takes the guide's pictures on an Amiga by doing what the guide says, so it also shows that each step works.
Usage: pictures.py <Install_AlpacaStudio> <DevHub machine> [<newer AlpacaStudio>]    A QEMU machine, booked and running, 1920 x 1080, without Alpaca.
It makes Work: with an assign, installs Alpaca Studio there, takes the pictures into guide/pictures, and removes everything."""
import json, os, re, subprocess, sys, time
from PIL import Image
inst, m = os.path.abspath(sys.argv[1]), sys.argv[2]
to = os.environ.get('PICTURES') or os.path.join(os.path.dirname(os.path.abspath(__file__)), 'pictures'); os.makedirs(to, exist_ok=True)
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
def dh(*c): return subprocess.run([hub, *c], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode('utf-8', 'replace')
def run(c, *o): return dh('run', *o, '--limit', '90', m, c)
def call(n, **p): return dh('call', m, n, json.dumps(p))
def windows():
    try: x = json.loads(call('wb.windows'))
    except ValueError: return []
    return x if isinstance(x, list) else x.get('windows', x.get('result', []))
def window(name): return next((w for w in windows() if w.get('title', '').startswith(name)), None)
def until(t, n=40):
    for _ in range(n):
        if r := t(): return r
        time.sleep(.4)
    sys.exit(f'FAILED: waited in vain. Windows: {[w.get("title") for w in windows()]}')
def key(k, wait=.5): dh('key', m, k); time.sleep(wait)
def typed(t): dh('type', m, t); time.sleep(.4)
def click(w, x, y, n=1): dh('click', m, str(w['left'] + x), str(w['top'] + y), *(['--count', '2'] if n == 2 else [])); time.sleep(.6)
def grab(w):
    """The window without its toolbar, for comparing."""
    call('input.mouse_move', x=w['left'] + 560, y=w['top'] + 700); time.sleep(.5); f = to + '/grab.png'; dh('picture', m, f); i = Image.open(f).convert('RGB'); os.unlink(f)
    return i.crop((w['left'] + 8, w['top'] + 100, w['left'] + w['width'] - 8, w['top'] + w['height'] - 8)).tobytes()
def shot(name, w):
    f = to + '/' + name + '.png'; dh('picture', m, f); i = Image.open(f).convert('RGB')
    i.crop((w['left'], w['top'], w['left'] + w['width'], w['top'] + w['height'])).save(f, optimize=True); print('picture', name, flush=True)

AT = 'Work:AlpacaStudio'
if 'exit code 0,' in run('List >NIL: Work:'): sys.exit('This machine has a Work: already')
def installer_page(n):
    for _ in range(n): key('return', 1.4)
try:
    # The examples and the icon come out of the installer, as for a user.
    run('MakeDir Test:Work'); run('Assign Work: Test:Work'); dh('put', m, f'{inst}=RAM:Install_AlpacaStudio')
    if 'exit code 0,' not in (r := run(f'RAM:Install_AlpacaStudio TO {AT} AGREE')): sys.exit(r)
    if len(sys.argv) > 3: dh('put', m, f'{os.path.abspath(sys.argv[3])}={AT}/AlpacaStudio')
    dh('run', '--no-wait', m, f'WBRun {AT}/AlpacaStudio'); w = until(lambda: window('Alpaca Studio')); time.sleep(8)         # the first start after a restart is slow
    middle = w['width'] // 2
    shot('start', w)
    key('n', 1); click(w, 740, 322); typed('My Program')
    click(w, 992, 554); until(lambda: window('Choose a drawer')); time.sleep(.6); q = window('Choose a drawer')
    click(q, 500, 658); key('shift+end'); [key('backspace', .05) for _ in range(30)]; typed('Work:MyPackage'); shot('drawer', q); key('return'); key('return', 1); until(lambda: not window('Choose a drawer')); time.sleep(.6)
    shot('new', w); click(w, 418, 651); until(lambda: 'MyPackage' in (window('Alpaca Studio') or {}).get('title', '')); time.sleep(1)
    click(w, 48, 164)                                       # Pages
    click(w, 400, 600); key('ctrl+a'); key('del')           # the large field
    for l in ('# My Program', '', '**My Program** keeps your shopping lists.', '', '- Small and fast', '- Prints your lists'):
        if l: typed(l)
        key('return', .1)
    time.sleep(1)
    call('input.mouse_move', x=w['left'] + 560, y=w['top'] + 700); time.sleep(.6)
    shot('pages', w)
    click(w, 48, 130); call('input.mouse_move', x=w['left'] + 560, y=w['top'] + 700); time.sleep(.8); shot('window', w)
    # Step 4: the preview, and back.
    a = grab(w); click(w, 441, 64); time.sleep(.8); b = grab(w); click(w, 441, 64); time.sleep(.8)
    print('ok    ' if a != b and grab(w) == a else 'WRONG ', 'Preview opens and closes')
    click(w, 387, 64); until(lambda: 'Install_My_Program' in run('List Work:MyPackage NOHEAD')); time.sleep(2.5)
    call('input.mouse_move', x=w['left'] + 560, y=w['top'] + 700); time.sleep(.6); shot('build', w)
    click(w, 335, 272); until(lambda: window('My Program 1.0')); time.sleep(2)
    installer_page(6); time.sleep(1)                       # one of them says that the drawer can be deleted
    r = run('List "Work:My Program" NOHEAD'); print('ok    ' if 'exit code 0,' in r and 'Uninstall' not in r else 'WRONG ', 'the example is installed, without an Uninstall icon')
    until(lambda: not window('My Program 1.0'), 8)
    # The example with questions and pictures shows more of the files and of the tree.
    click(w, 91, 64); until(lambda: window('Open a package')); time.sleep(.5); typed(f'{AT}/Examples/weather/alpaca.toml'); key('return'); key('return')
    until(lambda: 'weather' in (window('Alpaca Studio') or {}).get('title', '')); time.sleep(1)
    click(w, 48, 147); time.sleep(.8); shot('files', w)
    click(w, 496, 64); call('input.mouse_move', x=w['left'] + 1000, y=w['top'] + 100); time.sleep(1.2); shot('tree', w); click(w, 496, 64)
    # The installer on an empty Workbench, as if the example had never been installed.
    run('Delete "Work:My Program" SYS:Alpaca/records/org.example.myprogram ALL QUIET FORCE')
    click(w, 13, 13); until(lambda: not window('Alpaca Studio'))
    dh('run', '--no-wait', m, 'Work:MyPackage/Install_My_Program'); until(lambda: window('My Program 1.0')); time.sleep(2); shot('installer', window('My Program 1.0'))
    key('esc', 1); key('return'); until(lambda: not window('My Program 1.0'))
finally:
    q = window('Alpaca Studio')
    if q: click(q, 13, 13); time.sleep(1.5)
    if window('Alpaca Studio'): dh('picture', m, to + '/stays.png'); print('WRONG  Alpaca Studio is still open: stays.png')
    else:
        run('Delete "Work:My Program" ALL QUIET FORCE'); run('SYS:Alpaca/Alpaca UNINSTALL io.github.derfsss.alpaca-studio SHARED REMOVE SETTINGS REMOVE AGREE')
        run('Assign Work: REMOVE'); print(run('Delete Test:Work RAM:Install_AlpacaStudio ALL QUIET FORCE').strip().split('\n')[0])
