"""Alpaca's own question window: the rows of buttons, its keys, and the question before uninstalling with five buttons.
Usage: question.py <folder> <alpaca.exe> <runtime> <DevHub machine> [keys | buttons]

<folder> needs question and smallscreen, made with the lines below. The machine has to be booked and running, and SYS:Alpaca empty.
Pictures go to the folder: look at them, nothing may be cut off. In the image of the runtime:
  F="-mcrt=newlib -O2 -Wno-pointer-sign -Wno-discarded-qualifiers"
  ppc-amigaos-gcc $F tests/question.c runtime/src/ask.c -o <folder>/question -lauto
  ppc-amigaos-gcc $F tests/smallscreen.c -o <folder>/smallscreen -lauto"""
import os, re, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]; part = (sys.argv[5:] or ['all'])[0]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
AT, ID = 'RAM:alpaca-question', 'org.alpaca.question'
X, OUTSIDE = AT + '/x', 'ENVARC:AlpacaQuestion/mine'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '40', machine, c)
def key(k): devhub('key', machine, k); time.sleep(1)
def click(x, y): devhub('click', machine, str(x), str(y), '--count', '1'); time.sleep(1.5)
def picture(n): devhub('picture', machine, os.path.join(d, n + '.png'))
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def put(name, text):
    open(os.path.join(d, name), 'wb').write(text.encode('latin-1')); devhub('put', machine, f'{os.path.join(d, name)}={AT}/{name}')
def small(w, h): devhub('run', '--no-wait', machine, f'{AT}/smallscreen {w} {h}'); time.sleep(2.5)
def close(): run(f'Break `Status COMMAND {AT}/smallscreen` C'); time.sleep(1)
def answer(name, *keys):
    devhub('run', '--no-wait', machine, f'{AT}/question >{AT}/out {AT}/{name}'); devhub('wait-window', machine, 'Alpaca', '--limit', '15'); time.sleep(.7)
    for k in keys[:-1]: devhub('key', machine, k)
    picture(f'{name}-{keys[-1]}'); key(keys[-1])
    m = re.search(r'answer (-?\d+)', run(f'Type {AT}/out')); return int(m[1]) if m else None

def keys():
    five = 'Die au\xdferhalb behalten|Kopieren, dann entfernen...|Auch entfernen|Schublade dalassen|Abbrechen\n'
    put('five', five + 'A short text'); put('ok', 'OK\nIt has been uninstalled.')
    put('long', five + '\n'.join(f'AmigaOS:Prefs/Env-Archive/file {i}' for i in range(40)) + '\nTest:' + 'a_very_long_path/' * 14)
    small(640, 480)
    for k, n in (('return', 1), ('lamiga+v', 1), ('esc', 0), ('lamiga+b', 0)): check(f'{k}: {n}', answer('five', k) == n)
    check('a single button is 0', answer('ok', 'return') == 0)
    check('a long text', answer('long', *['down'] * 25, 'esc') == 0)
    close()

def buttons():
    open(os.path.join(d, 'prog'), 'w', newline='\n').write('Echo "x"\n')
    p = os.path.join(d, 'p.toml')
    open(p, 'w', newline='\n').write(f'[package]\nid = "{ID}"\nname = "Question"\nversion = "1.1"\ndrawer = "Question"\ndate = 2026-01-01\n[[component]]\nid = "main"\nname = "Main"\n'
        f'required = true\nfiles = [{{ from = "prog" }}]\n[[settings]]\npath = "{{drawer}}/saves"\n[[settings]]\npath = "{OUTSIDE}"\n')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, 'p'), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
    devhub('put', machine, f'{os.path.join(d, "p")}={AT}/p'); small(1024, 768)
    put('files', f'Echo >{X}/saves "s"\nMakeDir >NIL: ENVARC:AlpacaQuestion\nEcho >{OUTSIDE} "m"\nEcho >{X}/other "o"\n')
    # the places are those of AmigaOS's usual font. What should be there then: the program, its settings outside the drawer, the record
    for name, x, y, want in (('keep', 308, 520, (0, 1, 0)), ('copy', 512, 520, (1, 1, 1)), ('copied', 512, 520, (0, 0, 0)), ('remove', 716, 520, (0, 0, 0)), ('leave', 410, 556, (1, 1, 0)), ('cancel', 665, 556, (1, 1, 1))):
        run(f'Delete {X} SYS:Alpaca ENVARC:AlpacaQuestion ALL FORCE QUIET'); run(f'{AT}/p TO {X} AGREE QUIET'); run(f'Execute {AT}/files')
        devhub('run', '--no-wait', machine, f'SYS:Alpaca/Alpaca UNINSTALL {ID} WINDOW'); devhub('wait-window', machine, 'Alpaca', '--limit', '15'); time.sleep(2)
        picture(name); click(x, y); picture(name + '-then')
        if name == 'copy': key('esc'); key('esc')                # no place for it, so the question comes again
        if name == 'copied': click(302, 603); picture('copied-end')   # OK in the requester, which shows the drawer above
        if name == 'remove': key('return')                       # sure
        if name != 'cancel' and name != 'copy': key('return')
        out = ''.join(run(f'List {n} ALL LFORMAT "=%N="') for n in (X, 'ENVARC:AlpacaQuestion'))
        now = tuple(int(f'={n}=' in out) for n in ('prog', 'mine')) + (int(f'={ID}' in run('List SYS:Alpaca ALL LFORMAT "=%N="')),)
        check(f'{name}: the right things are left', now == want, f'{now} {out}'); check(f'{name}: Alpaca has ended', 'Alpaca/Alpaca' not in run('Status'))
        if name == 'copied': out = run(f'List {AT} ALL FILES LFORMAT "=%N="'); check('copied: both are in the copy', '=mine=' in out and '=saves=' in out, out)
    close()
    b = open(os.path.join(d, 'p'), 'rb').read(); open(os.path.join(d, 'broken'), 'wb').write(b[:-300])   # a message without a window behind it
    devhub('put', machine, f'{os.path.join(d, "broken")}={AT}/broken'); devhub('run', '--no-wait', machine, f'WBRun {AT}/broken'); devhub('wait-window', machine, 'Alpaca', '--limit', '15'); time.sleep(1)
    picture('broken'); there = 'broken' in run('Status'); key('enter'); check('a damaged installer says so, and Enter ends it', there and 'broken' not in run('Status'), there)

if 'records' in run('List SYS:Alpaca ALL'): sys.exit('Something is installed with Alpaca on this machine.')
run(f'MakeDir {AT}'); devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('question', 'smallscreen')])
if part != 'buttons': keys()
if part != 'keys': buttons()
run(f'Delete {AT} SYS:Alpaca ENVARC:AlpacaQuestion ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
