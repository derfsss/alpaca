"""Files for special drawers, such as C: and LIBS:. The installer asks about each of these drawers before it changes anything.
Usage: special.py <folder> <alpaca.exe> <runtime> <DevHub machine> [shell | window]

The machine has to be booked and running, and SYS:Alpaca empty. Pictures go to the folder."""
import os, re, shutil, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]; part = (sys.argv[5:] or ['all'])[0]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT = 'Test:alpaca-special'
FILES = {'prog': '{drawer}', 'alpaca-tool': 'C:', 'alpaca-tool2': 'SYS:C', 'x.library': 'LIBS:alpaca-special', 'alpaca-script': 'S:', 'alpaca-top': 'SYS:', 'alpaca-note': 'SYS:Storage'}
WHERE = {'alpaca-tool': 'SYS:C', 'alpaca-tool2': 'SYS:C', 'x.library': 'SYS:Libs/alpaca-special', 'alpaca-script': 'SYS:S', 'alpaca-top': 'SYS:', 'alpaca-note': 'SYS:Storage', 'alpaca-copy': 'SYS:L'}
ASKED = ['SYS:', 'SYS:C', 'SYS:S', 'SYS:Libs/alpaca-special', 'SYS:L']       # a package has its files in the order of their names
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '40', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok; print('ok   ' if ok else 'WRONG', what, '' if ok else str(more)[-1500:], flush=True)
def code(out): m = re.search(r'exit code (\d+)', out); return m and int(m[1])
def full(n): return WHERE[n] + ('' if WHERE[n][-1] == ':' else '/') + n
def there():
    open(d + '/look', 'w', newline='\n').write('FailAt 30\n' + ''.join(f'If EXISTS {full(n)}\n  Echo "<{n}>"\nEndIf\n' for n in WHERE) + f'If EXISTS {AT}/x/prog\n  Echo "<prog>"\nEndIf\n')
    devhub('put', machine, f'{d}/look=RAM:alpaca-look'); return set(re.findall('<(.*?)>', run('Execute RAM:alpaca-look')))
def clean(): run('Delete ' + ' '.join(full(n) for n in WHERE) + f' SYS:Libs/alpaca-special {AT}/x SYS:Alpaca RAM:alpaca-look ALL FORCE QUIET')

for n in FILES: open(f'{d}/{n}', 'w', newline='\n').write(f'the file {n}\n')
open(d + '/script.lua', 'w', newline='\n').write('function plan(drawer)\n  alpaca.copy("SYS:Prefs/Env-Archive/Versions", "L:alpaca-copy")\nend\n')
open(d + '/alpaca.toml', 'w', newline='\n').write('''[package]
id = "org.alpaca.special"
name = "Special"
version = "1.1"
drawer = "Special"
date = 2026-01-01
[scripts]
file = "script.lua"
[[component]]
id = "main"
name = "Main"
required = true
files = [''' + ', '.join(f'{{ from = "{n}", to = "{to}" }}' for n, to in FILES.items()) + ']\n')
subprocess.run([alpaca, 'build', d + '/alpaca.toml', '-o', d + '/special', '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
if 'not found' not in run('List SYS:Alpaca/records').lower() and there(): sys.exit('Clean the machine first.')
run(f'MakeDir {AT}'); devhub('put', machine, f'{d}/special={AT}/special'); run('Echo >SYS:Prefs/Env-Archive/Versions x') if 'not found' in run('List SYS:Prefs/Env-Archive/Versions').lower() else 0
everything = set(WHERE) | {'prog'}

def named(out): return re.findall(r'special drawer: (.*?)\s*$', out, re.M)
def shell():
    clean(); out = run(f'{AT}/special TO {AT}/x QUIET')
    check('without AGREE nothing is changed', code(out) == 20 and 'Add AGREE' in out and not there(), out)
    check('it names each drawer once', named(out) == ASKED, out)
    check('and its files', 'alpaca-tool\n' in out and 'alpaca-tool2\n' in out and 'alpaca-copy' in out and 'alpaca-note' not in out, out)
    out = run(f'{AT}/special TO {AT}/x DRYRUN'); check('DRYRUN names them too', code(out) == 0 and named(out) == ASKED and not there(), out)
    out = run(f'{AT}/special TO {AT}/x AGREE QUIET'); check('with AGREE they are installed', code(out) == 0 and there() == everything, out)
    out = run(f'{AT}/special QUIET'); check('nothing left to write, so nothing to agree to', code(out) == 0 and not named(out), out)
    run('Delete C:alpaca-tool QUIET'); out = run(f'{AT}/special QUIET')
    check('one is missing: only its drawer', code(out) == 20 and named(out) == ['SYS:C'] and 'alpaca-tool2' not in out, out)
    clean(); run(f'MakeDir SYS:System/alpaca-special')
    out = run(f'{AT}/special TO SYS:System/alpaca-special DRYRUN'); check('also the program\'s own drawer, if it is in one', 'SYS:System/alpaca-special' in named(out), out)
    run('Delete SYS:System/alpaca-special ALL QUIET')

def window():
    n = 0
    def look():
        nonlocal n
        n += 1; devhub('picture', machine, f'{d}/{n}.png')
    def key(k, wait=1.5): devhub('key', machine, k); time.sleep(wait)
    clean(); devhub('run', '--no-wait', machine, f'{AT}/special TO {AT}/x WINDOW'); devhub('wait-window', machine, 'Special', '--limit', '30'); time.sleep(2)
    look(); key('return'); look(); key('return'); look()        # the drawer, then "Ready"
    # In a requester, left Amiga and V is the first button, and left Amiga and B the last.
    key('lamiga+v'); look(); key('lamiga+b'); look(); check('"Cancel" at the second question: nothing is changed', not there(), there())
    key('return'); look()
    for i in ASKED: key('lamiga+v'); look()
    time.sleep(6); look(); check('agreed to all: everything is installed', there() == everything, there()); key('return')
if part != 'window': shell()
if part != 'shell': window()
clean(); run(f'Delete {AT} ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong'); sys.exit(wrong > 0)
