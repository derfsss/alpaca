"""What uninstalling does with files in places that all programs use.
Usage: shared.py <folder> <alpaca.exe> <test runtime> <DevHub machine> [shell | window]

The machine has to be booked, running, and just restarted for the window. SYS:Alpaca has to be empty. Pictures go to the folder."""
import os, re, shutil, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]; part = (sys.argv[5:] or ['all'])[0]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, OWN = 'Test:alpaca-shared', 'SYS:Alpaca/Alpaca'
FILES = {'tool': 'SYS:C/alpaca-tool', 'mine': 'SYS:C/alpaca-mine', 'lib': 'SYS:Libs/alpaca-shared/x.library', 'kick': 'SYS:Kickstart/alpaca-shared/kick'}
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '30', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def go(c, want=0):
    out = run(c); m = re.search(r'exit code (\d+)', out)
    check(f'{c.split(" ", 1)[1]}: exit code {want}', m and int(m[1]) == want, out)
    return out
def there():
    out = ''.join(run(f'List {x} FILES LFORMAT "<%n>"') for x in ('SYS:C PAT alpaca-#?', 'SYS:Libs/alpaca-shared', 'SYS:Kickstart/alpaca-shared'))
    return {k for k, v in FILES.items() if f'<{v.split("/")[-1]}>' in out}
def make(name, files):
    for n in FILES: open(os.path.join(d, n), 'w', newline='\n').write(f'the file {n}\n')
    open(os.path.join(d, 'prog'), 'w', newline='\n').write(name)
    to = {'tool': 'C:alpaca-tool', 'mine': 'C:alpaca-mine', 'lib': 'LIBS:alpaca-shared', 'kick': 'SYS:Kickstart/alpaca-shared'}
    shutil.copy(os.path.join(d, 'tool'), os.path.join(d, 'alpaca-tool')); shutil.copy(os.path.join(d, 'mine'), os.path.join(d, 'alpaca-mine')); shutil.copy(os.path.join(d, 'lib'), os.path.join(d, 'x.library'))
    src = {'tool': 'alpaca-tool', 'mine': 'alpaca-mine', 'lib': 'x.library', 'kick': 'kick'}
    where = {'tool': 'C:', 'mine': 'C:', 'lib': 'LIBS:alpaca-shared', 'kick': 'SYS:Kickstart/alpaca-shared'}
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.shared.{name}"
name = "Shared {name}"
version = "1.1"
drawer = "{name}"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}''' + ''.join(f', {{ from = "{src[k]}", to = "{where[k]}" }}' for k in files) + ']\n')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def clean(): run(f'Delete {" ".join(FILES.values())} SYS:Libs/alpaca-shared SYS:Kickstart/alpaca-shared {AT}/x {AT}/y SYS:Alpaca ALL FORCE QUIET')
def install(name): go(f'{AT}/{name} TO {AT}/{"x" if name == "one" else "y"} AGREE QUIET')
UN = f'{OWN} UNINSTALL org.alpaca.shared.'

make('one', FILES); make('two', ['tool'])
if 'nothing' not in run(f'{OWN} INSTALLED').lower() and 'object not found' not in run('List SYS:Alpaca/records').lower(): sys.exit('Something is installed with Alpaca on this machine.')
run(f'MakeDir {AT}'); devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('one', 'two')])
everything = set(FILES)

def shell():
    clean(); install('one'); check('all are there', there() == everything)
    out = go(UN + 'one'); check('they stay', there() == everything and out.count('Stays, because') == 4, out)
    check('and it says how to remove them', 'SHARED REMOVE removes' in out, out)
    install('one'); go(UN + 'one SHARED REMOVE'); check('there before, so they stay in the Shell', there() == everything)
    clean(); install('one'); go(UN + 'one SHARED KEEP QUIET'); check('KEEP', there() == everything)
    clean(); install('one'); go(UN + 'one SHARED perhaps', 20); go(f'{AT}/one TO {AT}/x SHARED REMOVE', 20)
    go(UN + 'one SHARED REMOVE DRYRUN'); check('DRYRUN', there() == everything)
    out = go(UN + 'one SHARED REMOVE'); check('only the one for Kickstart stays', there() == {'kick'} and out.count('Also removed') == 3, out)
    check('the drawer in LIBS: is gone', 'not found' in run('List SYS:Libs/alpaca-shared').lower())
    clean(); install('one'); install('two'); run('Echo >SYS:C/alpaca-mine changed')
    go(UN + 'one SHARED REMOVE'); check('needed by another, changed, and Kickstart stay', there() == {'tool', 'mine', 'kick'})
    go(UN + 'two SHARED REMOVE'); check('it was there before that one', there() == {'tool', 'mine', 'kick'})
    clean(); install('one'); n = 0
    for n in range(1, 40):
        run(f'SetEnv ALPACA_TEST "fail {n}"'); out = run(UN + 'one SHARED REMOVE QUIET'); run('UnSetEnv ALPACA_TEST')
        if 'exit code 0' in out: break
        if there() != everything or 'as it was installed' not in run(f'{OWN} VERIFY org.alpaca.shared.one'): check(f'everything is back after a failure at step {n}', False, out); break
    check(f'everything is back after a failure at each of {n - 1} steps', n > 5 and there() == {'kick'}, there())
    clean()

def window():
    from PIL import Image, ImageChops
    def look(name): f = os.path.join(d, name + '.png'); devhub('picture', machine, f); return f
    def ask(title, program, answers):
        devhub('run', '--no-wait', machine, UN + f'{program} WINDOW'); devhub('wait-window', machine, 'Installed with Alpaca', '--limit', '20'); time.sleep(1.5)
        for i, key in enumerate(answers): look(f'{title}-{i}'); devhub('key', machine, key); time.sleep(1.2)
        look(f'{title}-end'); devhub('key', machine, 'return'); time.sleep(1)
    # In a requester, left Amiga and V is the first button and left Amiga and B the last
    clean(); install('one'); ask('keep', 'one', ['lamiga+v', 'lamiga+v']); check('window: keep them', there() == everything)
    install('one'); ask('found', 'one', ['lamiga+v', 'lamiga+v', 'lamiga+b']); check('window: cancel at the second question changes nothing', there() == everything and 'as it was' in run(f'{OWN} VERIFY org.alpaca.shared.one'))

if part != 'window': shell()
if part != 'shell': window()
clean(); run(f'Delete {AT} SYS:C/alpaca-old-#? ALL QUIET FORCE')       # those are left when SYS:Alpaca is deleted after a failure on purpose
print('wrong:', wrong)
sys.exit(wrong != 0)
