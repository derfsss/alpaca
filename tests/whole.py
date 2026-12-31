"""Uninstalling deletes the program's drawer with everything in it, but only a drawer that Alpaca made, and only with AGREE if there is more in it.
Usage: whole.py <folder> <alpaca.exe> <test runtime> <DevHub machine> [<alpaca.exe of an older version>]

The machine has to be booked and running. SYS:Alpaca has to be empty. Everything happens in RAM: and in two variables."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/got')
AT, ID, OWN = 'RAM:alpaca-whole', 'org.alpaca.whole', 'SYS:Alpaca/Alpaca'
X, UN = AT + '/x', f'{OWN} UNINSTALL {ID}'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def go(c, want=0):
    out = run(c); m = re.search(r'exit code (\d+)', out)
    check(f'{c.split("/", 1)[1]}: exit code {want}', m and int(m[1]) == want and 'unfreed' not in out, out)
    return out
def script(text):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n').write('FailAt 100\n' + text)
    devhub('put', machine, f'{f}={AT}/script'); return run(f'Execute {AT}/script')
def there(at=X): return set(re.findall(r'=(.+?)=', run(f'List {at} ALL NOHEAD LFORMAT "=%N="')))
def expect(what, names, at=X):
    now = there(at); check(what, now == set(names), f'\n   too much: {now - set(names)}\n   missing: {set(names) - now}')
def exists(p): return 'exit code 0' in run(f'List >NIL: {p}')
def make(name, rest='', id=ID, version='1.1', files=('prog', 'readme'), drawer='drawer = "Whole"\n'):
    for n in files: open(os.path.join(d, n), 'w', newline='\n').write(f'Echo "{n} {version}"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'[package]\nid = "{id}"\nname = "Whole"\nversion = "{version}"\n{drawer}date = 2026-01-01\n[[component]]\nid = "main"\nname = "Main"\nrequired = true\nfiles = [{", ".join(f"{{ from = {chr(34)}{n}{chr(34)} }}" for n in files)}]\n[[variable]]\nname = "AlpacaWhole/{name}"\nvalue = "1"\n{rest}')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
OWNS = '[[settings]]\npath = "{drawer}/saves"\n'
make('plain'); make('newer', version='1.2'); make('saves', OWNS); make('both', OWNS + '[[settings]]\npath = "ENVARC:AlpacaWhole/mine"\n'); make('guest', id='org.alpaca.guest')
make('addon', id='org.alpaca.addon', files=('pack',), rest=f'[part_of]\nid = "{ID}"\nname = "Whole"\nfile = "prog"\n')
make('wrote', '[[write]]\nfile = "{drawer}/conf"\ntext = "a=1"\n')
NAMES = ('wrote', 'plain', 'newer', 'saves', 'both', 'guest', 'addon')

if 'SYS:Alpaca/records' in run('List SYS:Alpaca ALL LFORMAT %p%n'): sys.exit('Something is installed with Alpaca on this machine.')
def clean(): run(f'Delete SYS:Alpaca {X} {AT}/keep {AT}/far ENVARC:AlpacaWhole ENV:AlpacaWhole ALL FORCE QUIET')
clean(); run(f'Delete {AT} ALL FORCE QUIET'); run(f'MakeDir {AT}')
devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in NAMES])
def install(n, to=X): return go(f'{AT}/{n} TO {to} AGREE QUIET')
def extra(more=''): script(f'Echo >{X}/index "made"\nMakeDir {X}/data {X}/data/deep {X}/empty\nEcho >{X}/data/deep/file "made"\n{more}')
def gone(what='the drawer is gone'): check(what, not exists(X) and not exists(X + '.info'), run(f'List {X} ALL'))
EXTRA = {'index', 'data', 'deep', 'file', 'empty'}; OURS = {'prog', 'readme'}

install('plain'); go(UN + ' QUIET'); gone('nothing else in it: no question, and the drawer is gone')
clean(); install('plain'); extra(f'Echo >{X}.info "icon"\nProtect {X}/index ADD r\nProtect {X}/data/deep/file SUB d\n')
out = go(f'{OWN} VERIFY {ID}'); check('checking says nothing about what the user put there', 'index' not in out, out)
install('newer'); expect('updating leaves it', OURS | EXTRA)
out = go(UN + ' DRYRUN'); check('DRYRUN names the drawer and the files', f'deleted with everything in it: {X}' in out.replace('RAM Disk:', 'RAM:') and '(files: 2)' in out and '/index' in out and '/data/deep/file' in out, out)
expect('and removes nothing', OURS | EXTRA)
for q in ('', ' QUIET'):
    out = go(UN + q, 20); check(f'without AGREE it stops{q}', 'add AGREE' in out, out)
expect('and nothing has changed', OURS | EXTRA)
go(f'{UN} QUIET RESULT {AT}/result', 20); out = run(f'Type {AT}/result'); check('RESULT says what it needs', 'result=refused' in out and 'needs=AGREE' in out, out)
for step in (3, 7, 11):
    run(f'SetEnv ALPACA_TEST "fail {step}"'); go(UN + ' AGREE QUIET', 20); run('UnSetEnv ALPACA_TEST'); expect(f'a failure at step {step} puts everything back', OURS | EXTRA)
check('as it was', 'made' in run(f'Type {X}/data/deep/file'))
go(UN + ' AGREE QUIET'); gone('with AGREE the drawer is gone, with its icon and protected files'); check('and the record', not exists(f'SYS:Alpaca/records/{ID}'))

clean(); install('plain'); script(f'Echo >{X}/readme "changed"\n'); out = go(UN, 20); check('a changed file of ours is named too', '(files: 1)' in out and '/readme' in out, out); go(UN + ' AGREE QUIET'); gone()

clean(); install('plain'); script(f'MakeDir {AT}/far\nEcho >{AT}/far/file "x"\nMakeLink {X}/soft {AT}/far SOFT FORCE\nMakeLink {X}/softfile {AT}/far/file SOFT FORCE\nMakeLink {X}/nowhere {AT}/none SOFT FORCE\nMakeLink {X}/hard {AT}/far/file\n')
go(UN + ' AGREE QUIET'); gone('links go with the drawer'); expect('and what they lead to stays', ['file'], AT + '/far'); check('as it was', 'x' in run(f'Type {AT}/far/file'))

clean(); script(f'MakeDir {X}\nEcho >{X}/other "x"\n'); install('plain'); extra(); out = go(UN)
check('a drawer that was there before', 'was there before the program' in out, out); expect('keeps everything but our files', EXTRA | {'other'})
clean(); script(f'MakeDir {X}\n'); install('plain'); extra(); go(UN); expect('also if it was empty', EXTRA)

clean(); install('plain'); install('guest', X + '/guest'); out = go(UN); check('another program in it', 'Other programs are in this drawer too' in out and 'Whole' in out, out); expect('stays, and so does the drawer', {'guest'} | OURS)
go(f'{OWN} UNINSTALL org.alpaca.guest QUIET')
clean(); install('plain'); go(f'{AT}/addon AGREE QUIET'); go(UN + ' AGREE', 20); extra(); go(f'{OWN} UNINSTALL org.alpaca.addon AGREE'); check('an add-on leaves the drawer of its program', exists(X + '/index') and exists(X + '/data/deep/file'), run(f'List {X} ALL')); go(UN + ' AGREE QUIET'); gone()

clean(); install('saves'); extra(f'MakeDir {X}/saves\nEcho >{X}/saves/game "save"\n'); ALL = OURS | EXTRA | {'saves', 'game'}
out = go(UN + ' KEEPDRAWER'); check('KEEPDRAWER says which drawer stays', 'you can delete it yourself' in out and 'add AGREE' not in out, out); expect('and nothing in it is touched', ALL)
check('the record is gone', not exists(f'SYS:Alpaca/records/{ID}')); go(f'{AT}/saves TO {AT}/y AGREE KEEPDRAWER', 20)
clean(); install('plain'); go(UN + ' KEEPDRAWER QUIET'); expect('also without a question', OURS)
clean(); install('wrote'); go(UN + ' QUIET'); gone('a file that the installer wrote needs no question')
clean(); install('wrote'); script(f'Echo >{X}/conf "a=2"\n'); out = go(UN, 20); check('but it does once it has been changed', '/conf' in out and '(files: 1)' in out, out)
SAVE = f'MakeDir {X}/saves\nEcho >{X}/saves/game "save"\n'
clean(); install('saves'); script(SAVE); out = go(UN, 20); check('saved games are named, and how to copy them', '/saves' in out and 'SETTINGS with the name' in out, out)
go(UN + ' SETTINGS KEEP AGREE', 20); expect("they can't be kept there", OURS | {'saves', 'game'})
go(f'{UN} SETTINGS {AT}/keep QUIET'); gone(); expect('but copied', ['saves', 'game', 'ENVARC', 'AlpacaWhole'], AT + '/keep')
clean(); install('saves'); script(SAVE); extra(); go(f'{UN} SETTINGS {AT}/keep QUIET', 20); go(f'{UN} SETTINGS {AT}/keep AGREE QUIET'); gone(); expect('only settings are copied, with the variable', ['saves', 'game', 'ENVARC', 'AlpacaWhole'], AT + '/keep')
clean(); install('saves'); script(SAVE); go(UN + ' SETTINGS REMOVE QUIET'); gone('SETTINGS REMOVE needs no AGREE')
clean(); install('saves'); script(SAVE); go(UN + ' AGREE QUIET'); gone('AGREE is enough for them too')
clean(); install('both'); script(SAVE + 'Echo >ENVARC:AlpacaWhole/mine "x"\n'); out = go(UN + ' AGREE'); gone(); check('settings outside the drawer stay', exists('ENVARC:AlpacaWhole/mine') and 'Your settings are kept' in out and '/saves' not in out.split('Your settings are kept', 1)[1].split('\n')[0], out)

clean(); install('plain'); script(''.join(f'Echo >{X}/many{i} "x"\n' for i in range(2000))); out = go(UN, 20); check('many files: a few names and the number', '(files: 2000)' in out and out.count('/many') == 20 and '...' in out, out); go(UN + ' AGREE QUIET'); gone()
clean(); install('plain'); run(f'Rename {X} {AT}/moved'); extra_at = AT + '/moved'; go(UN + ' QUIET'); check('a drawer that the user moved away stays', exists(extra_at)); run(f'Delete {extra_at} ALL FORCE QUIET')
clean(); install('plain')                                     # awkward files
script(f'Run >{X}/held Wait 12\nEcho >"{X}/two*nlines" x\nMakeDir {X}/sub\nEcho >{X}/sub/a x\n'); print('      with', there())
out = run(UN + ' AGREE'); left = there() if exists(X) else set(); print('      left', left, out)
check('a file that is held open, and a name with a line break: only what cannot be deleted stays, or nothing was changed', 'unfreed' not in out and (OURS <= left if 'exit code 20' in out else not left & (OURS | {'sub', 'a'})), (left, out))
script('Wait 13'); script(f'Delete {X} ALL FORCE QUIET\n')
clean(); install('plain'); deep = X + ''.join(f'/{c * 30}' for c in 'abcdefgh')
script(''.join(f'MakeDir {X}{"".join("/" + c * 30 for c in "abcdefgh"[:n])}\n' for n in range(1, 9)) + f'Echo >{deep}/file x\n'); check('the deep file is there', exists(deep + '/file')); go(UN + ' AGREE QUIET'); gone('a deep drawer goes too')
if len(sys.argv) > 5:                                            # installed by an older Alpaca, uninstalled by this one
    p = os.path.join(d, 'plain.toml'); subprocess.run([os.path.abspath(sys.argv[5]), 'build', p, '-o', os.path.join(d, 'older')], check=True, stdout=subprocess.DEVNULL); devhub('put', machine, f'{d}/older={AT}/older')
    clean(); install('older'); extra(); install('guest', AT + '/y'); go(UN, 20); expect('an older Alpaca installed it: nothing goes without a yes', OURS | EXTRA); go(UN + ' AGREE'); gone(); go(f'{OWN} UNINSTALL org.alpaca.guest QUIET')
clean(); run(f'Delete {AT} ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
