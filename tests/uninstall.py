"""What uninstalling does with single things: remove, ask or keep, and things that Alpaca didn't install.
Usage: uninstall.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty. The files it changes are put back at the end."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, ID, OWN = 'RAM:alpaca-un', 'org.alpaca.un', 'SYS:Alpaca/Alpaca'
SAVED = ['S:User-Startup', 'ENVARC:Sys/wbstartup.prefs']
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '40', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def go(c, want=0):
    out = run(c); m = re.search(r'exit code (\d+)', out)
    check(f'{c.split("/", 1)[1]}: exit code {want}', m and int(m[1]) == want and 'unfreed' not in out, out)
    return out
THINGS = ['C:alpaca-ask', 'C:alpaca-remove', 'C:alpaca-keep', 'C:alpaca-none', 'ENVARC:AlpacaUn/ask', 'ENVARC:AlpacaUn/remove', 'ENVARC:AlpacaUn/keep', 'ENVARC:AlpacaUn/none', 'ENV:AlpacaUn/ask', 'ENV:AlpacaUn/remove',
    'ENVARC:AlpacaOld/one', 'ENVARC:AlpacaOld/in/two', 'ENVARC:AlpacaOld', 'ENV:AlpacaOld/in/two', 'C:alpaca-left', 'ENVARC:launch-handler/URL/ALPACAONE.LH', 'ENVARC:launch-handler/URL/ALPACATWO.LH', f'SYS:Alpaca/records/{ID}']
def script(name, text):                                          # many commands in one go
    f = os.path.join(d, name); open(f, 'w', newline='\n').write(text)
    devhub('put', machine, f'{f}=RAM:{name}')
    return run(f'Execute RAM:{name}')
def state():
    out = script('alpaca-look', 'FailAt 100\n' + ''.join(f'If EXISTS {t}\nEcho "there {t}"\nEndIf\n' for t in THINGS) + 'Type S:User-Startup\nEcho "*Nstart:"\nSearch ENVARC:Sys/wbstartup.prefs alpaca-ask QUIET\nIf NOT WARN\nEcho "there start"\nEndIf\n')
    return set(re.findall(r'there (\S+)', out)), out
def expect(what, there, lines=(), no_lines=()):
    is_there, out = state()
    want = set(there)
    check(what, is_there == want and all(l in out for l in lines) and not any(l in out for l in no_lines), f'\n   too much: {is_there - want}\n   missing: {want - is_there}\n{out if is_there == want else ""}')
def leave():                                                     # what the program made, as an older version would have
    script('alpaca-make', 'FailAt 100\nMakeDir ENVARC:AlpacaOld ENVARC:AlpacaOld/in ENV:AlpacaOld ENV:AlpacaOld/in >NIL:\n' + ''.join(f'Echo >{f} x\n' for f in ('ENVARC:AlpacaOld/one', 'ENVARC:AlpacaOld/in/two', 'ENV:AlpacaOld/in/two', 'C:alpaca-left')))
def clean(): run('Delete C:alpaca-ask C:alpaca-remove C:alpaca-keep C:alpaca-none C:alpaca-left ENVARC:AlpacaUn ENVARC:AlpacaOld ENV:AlpacaUn ENV:AlpacaOld ENVARC:launch-handler/URL/ALPACA#? ENV:launch-handler/URL/ALPACA#? SYS:Alpaca ALL FORCE QUIET')

def make(name, version, files, rest, id=ID, head=''):
    for n in ('prog', 'alpaca-ask', 'alpaca-remove', 'alpaca-keep', 'alpaca-none'): open(os.path.join(d, n), 'w', newline='\n').write(f'Echo "{n}"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'[package]\nid = "{id}"\nname = "Un"\nversion = "{version}"\ndrawer = "Un"\ndate = 2026-01-01\n{head}[[component]]\nid = "main"\nname = "Main"\nrequired = true\nfiles = [{{ from = "prog" }}, {files}]\n{rest}')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def file(n, more=''): return f'{{ from = "alpaca-{n}", to = "C:"{more} }}'
def var(n, more=''): return f'[[variable]]\nname = "AlpacaUn/{n}"\nvalue = "{n}"\n{more}'
ASK, KEEP, REMOVE = 'uninstall = "ask"\nreason = "Why {}"\n', 'uninstall = "keep"\nreason = "Why keep"\n', 'uninstall = "remove"\n'
def said(w, why): return f', uninstall = "{w}", reason = "{why}"'
always = file('remove', ', uninstall = "remove"') + ', ' + file('keep', said('keep', 'Why keep')) + ', ' + file('none')
more = var('remove', REMOVE) + var('keep', KEEP) + var('none') + '[[startup]]\nline = "Echo >NIL: alpaca-un-none"\n[[assign]]\nname = "ALPACAUN"\npath = "RAM:"\n' + KEEP + '[[leftover]]\npath = "ENVARC:AlpacaOld"\nreason = "Settings of version 1"\n[[leftover]]\npath = "C:alpaca-left"\n[[leftover]]\npath = "S:alpaca-not-there"\n'
auto = '[[component]]\nid = "auto"\nname = "Auto"\nselected = true\nfiles = []\n[[autostart]]\nprogram = "C:alpaca-ask"\ncomponent = "auto"\n' + ASK.format('start')
url = '[[url]]\nname = "Alpaca test"\nprogram = "C:alpaca-ask"\nprotocols = ["alpacaone", "alpacatwo"]\n' + ASK.format('url')
make('all', '1.1', file('ask', said('ask', 'Why ask')) + ', ' + always, more + var('ask', ASK.format('variable')) + '[[startup]]\nline = "Echo >NIL: alpaca-un-ask"\n' + ASK.format('line') + url + auto)
make('less', '1.2', always, more)
make('other', '1.1', file('remove') + ', ' + file('ask'), '', 'org.alpaca.other', 'uninstall = "user"\n')
make('plain', '1.1', file('none'), var('none'), 'org.alpaca.plain')

if 'there' in state()[0] or 'SYS:Alpaca/records' in run('List SYS:Alpaca'): sys.exit('Something is installed with Alpaca on this machine.')
clean(); run(f'Delete {AT} ALL FORCE QUIET'); run(f'MakeDir {AT}')
for i, f in enumerate(SAVED): run(f'Copy {f} RAM:alpaca-un-{i} CLONE')
devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('all', 'less', 'other', 'plain')])
VARS = [t for t in THINGS if t.startswith('ENV') and 'AlpacaUn' in t]
OLD = [t for t in THINGS if 'AlpacaOld' in t or 'left' in t]
LINES = ['alpaca-un-none', 'alpaca-un-ask', 'ALPACAUN: "RAM:"']

leave(); go(f'{AT}/all TO {AT}/x AGREE QUIET')
expect('everything is installed', THINGS + ['start'], LINES)
rec = run(f'Type SYS:Alpaca/records/{ID}')
check('the record has the choices', rec.count('\nchoice ') == 13, rec)
out = go(f'{OWN} UNINSTALL {ID} DRYRUN')
number = {k: re.search(r'REMOVE (\d+): ' + re.escape(k), out) for k in ('C:alpaca-ask', 'C:alpaca-remove', 'ENVARC:AlpacaUn/ask', '"Echo >NIL: alpaca-un-ask" in S:User-Startup', '"Alpaca test" in SYS:Prefs/URL', '"alpaca-ask" in SYS:Prefs/WBStartup', 'ENVARC:AlpacaOld (files: 2)', 'C:alpaca-left')}
check('each question has a number', all(number.values()), out)
number = {k: m[1] for k, m in number.items() if m}
check('and its reason', all(t in out for t in ('Why ask', 'Why variable', 'Why line', 'Why url', 'Why start', 'Settings of version 1', 'Stays: C:alpaca-keep\n    Why keep')) and 'not-there' not in out, out)
go(f'{OWN} UNINSTALL {ID} REMOVE 99', 20); go(f'{OWN} UNINSTALL {ID} REMOVE x', 20)
expect('so far nothing has changed', THINGS + ['start'], LINES)
go(f'{OWN} UNINSTALL {ID}')
ASKED = ['C:alpaca-ask', 'C:alpaca-remove', 'ENVARC:AlpacaUn/ask', 'ENV:AlpacaUn/ask', 'ENVARC:launch-handler/URL/ALPACAONE.LH', 'ENVARC:launch-handler/URL/ALPACATWO.LH', 'start'] + OLD
KEPT = ['C:alpaca-keep', 'ENVARC:AlpacaUn/keep']
NONE = ['C:alpaca-none', 'ENVARC:AlpacaUn/none']                 # as before: a shared file, and a setting
expect('without REMOVE what is asked about stays', ASKED + KEPT + NONE, LINES[1:], LINES[:1])

go(f'{AT}/all TO {AT}/x AGREE QUIET')
out = go(f'{OWN} UNINSTALL {ID} DRYRUN')
check('what stayed is asked about again after installing again', all(f': {k}' in out for k in number), out)
check('and what was there before is said', 'already there before' in out, out)
go(f'{OWN} UNINSTALL {ID} REMOVE ' + ','.join(number.values()))
expect('all with their numbers', KEPT + NONE, LINES[2:], LINES[:2])
clean(); run('Copy RAM:alpaca-un-0 S:User-Startup CLONE')

leave(); go(f'{AT}/all TO {AT}/x AGREE QUIET'); go(f'{AT}/other TO {AT}/o AGREE QUIET')
go(f'{OWN} UNINSTALL {ID} REMOVE ALL')
expect('ALL leaves what others use', ['C:alpaca-ask', 'C:alpaca-remove'] + KEPT + NONE, LINES[2:], LINES[:2])
run(f'Delete {AT}/o ALL FORCE QUIET'); clean(); run('Copy RAM:alpaca-un-0 S:User-Startup CLONE')

go(f'{AT}/all TO {AT}/x AGREE QUIET'); go(f'{AT}/less TO {AT}/x AGREE QUIET')
NEW = [t for t in THINGS if t not in OLD] + ['start']
expect('an update leaves what the new version does not have', NEW, ['alpaca-un-none', 'ALPACAUN'], ['alpaca-un-ask'])
one = run(f'Type SYS:Alpaca/records/{ID}'); go(f'{AT}/less TO {AT}/x AGREE QUIET'); two = run(f'Type SYS:Alpaca/records/{ID}')
lines = lambda t: sorted(l for l in t.splitlines() if re.match(r'(choice|shared|found|written|auto|link|file|part) ', l))
check('the same version again changes nothing in the record', lines(one) == lines(two) and lines(one), one + two)
go(f'{OWN} UNINSTALL {ID} REMOVE ALL')
expect('and uninstalling still asks about it', KEPT + NONE, ['ALPACAUN'], ['alpaca-un-ask'])
clean(); run('Copy RAM:alpaca-un-0 S:User-Startup CLONE')

go(f'{AT}/all TO {AT}/x AGREE QUIET'); go(f'{AT}/all TO {AT}/x COMPONENTS main AGREE QUIET')
expect('leaving out a component takes its entry out', NEW[:-1], LINES)
go(f'{OWN} UNINSTALL {ID} REMOVE ALL'); clean(); run('Copy RAM:alpaca-un-0 S:User-Startup CLONE')

go(f'{AT}/plain TO {AT}/p AGREE QUIET'); rec = run('Type SYS:Alpaca/records/org.alpaca.plain')
check('a package without choices has none in its record', 'choice' not in rec and 'shared' in rec, rec)
out = go(f'{OWN} UNINSTALL org.alpaca.plain'); check('and is uninstalled as before', 'SHARED REMOVE' in out and 'REMOVE 1' not in out, out)
clean()
for i, f in enumerate(SAVED): run(f'Copy RAM:alpaca-un-{i} {f} CLONE')
run('Copy RAM:alpaca-un-1 ENV:Sys/wbstartup.prefs'); run(f'Delete {AT} RAM:alpaca-un-#? RAM:alpaca-look RAM:alpaca-make ALL FORCE QUIET')
expect('all is as it was', [])
print('all right' if not wrong else f'{wrong} WRONG'); sys.exit(wrong != 0)
