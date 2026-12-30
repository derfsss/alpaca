"""What a script did to files of others, and what uninstalling takes back: added lines, changed lines, copies, updates.
Usage: edits.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(os.path.join(d, 'got'))
AT = 'LIBS:alpacatest'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def get(name):
    f = os.path.join(d, 'got', name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, os.path.join(d, 'got'))
    return open(f, 'rb').read() if os.path.exists(f) else None
def put(data, name):
    f = os.path.join(d, 'put'); open(f, 'wb').write(data); devhub('put', machine, f'{f}={name}')
def make(name, version, lua, more=''):
    open(os.path.join(d, 'prog'), 'w', newline='\n').write('Echo prog\n')
    if lua: open(os.path.join(d, name + '.lua'), 'w', newline='\n').write(lua); more = f'[scripts]\nfile = "{name}.lua"\n' + more
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.edits"
name = "Edits"
version = "{version}"
drawer = "Edits"
date = 2026-01-01
[[leftover]]
path = "ENVARC:alpacatest-none"
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}]
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def go(what, expected=0, has=(), hasnt=()):
    r = run(what)
    check(f'{what.split("/")[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r and all(h in r for h in has) and not any(h in r for h in hasnt), '\n' + r)

LIST = AT + '/list'
OLD = b'first\nsecond\n\tthird  \nlast\n'
NEW = b'first\nour one\n\n our two \nsecond\n\tthird  \nlast\nour end\n'
EDIT = f'''local t = alpaca.read("{LIST}")
if t and not t:find("our one", 1, true) then alpaca.edit("{LIST}", (t:gsub("first\\n", "first\\nour one\\n\\n our two \\n")) .. "our end\\n"%s) end
'''
COPY = f'if not alpaca.exists("{AT}/copy") then alpaca.copy("{AT}/orig", "{AT}/copy") end\nalpaca.copy("{AT}/orig", "{AT}/there")\n'
make('v1', '1.1', 'function plan()\n' + EDIT % '' + COPY + 'end\n')
make('v2', '1.2', 'function plan()\n' + EDIT % '' + f'local t = alpaca.read("{LIST}")\nif t and not t:find("more", 1, true) then alpaca.edit("{LIST}", t .. "more\\n") end\nend\n')
make('v3', '1.3', '')
make('keep', '1.1', 'function plan()\n' + EDIT % ', "keep"' + 'end\n')
make('other', '1.1', f'function plan()\nlocal t = alpaca.read("{LIST}")\nalpaca.edit("{LIST}", "new\\n" .. t:gsub("second", ";second"))\nend\n')
make('user', '1.1', 'function plan()\nlocal t = alpaca.read("S:User-Startup")\nalpaca.edit("S:User-Startup", ";alpaca-edits\\n" .. t)\nend\n')
make('user2', '1.2', '', '[[startup]]\nline = "Echo >NIL: alpaca-edits"\n')
if 'object not found' not in run('List SYS:Alpaca/records').lower(): sys.exit('Something is installed with Alpaca on this machine')
run('MakeDir Test:n'); run('MakeDir ' + AT)
names = ('v1', 'v2', 'v3', 'keep', 'other', 'user', 'user2')
devhub('put', machine, *(f'{os.path.join(d, n)}=Test:n/{n}' for n in names))
UN = 'SYS:Alpaca/Alpaca UNINSTALL org.alpaca.edits'
def fresh():
    put(OLD, LIST); put(b'original\n', AT + '/orig'); put(b'theirs\n', AT + '/there')
    run(f'Delete {AT}/copy FORCE QUIET')
def now(what, data): t = get(LIST); check(what, t == data, repr(t))
def there(name): return 'object not found' not in run('List ' + name).lower()

fresh()
go('Test:n/v1 TO Test:out AGREE'); now('edited', NEW)
check('copied', get(AT + '/copy') == get(AT + '/there') == b'original\n')
go(UN + ' DRYRUN', 0, ['This file is changed', f'{AT}/copy'.split(':')[1]], ['/there', 'Those stay']); now('a dry run changes nothing', NEW)
go(UN); now('the lines are gone', OLD); check('the copy stays without a yes', there(AT + '/copy'))
run('Delete Test:out ALL FORCE QUIET')

fresh()
go('Test:n/v1 TO Test:out AGREE')
put(NEW.replace(b' our two ', b'the user') + b'and more\n', LIST)
go(UN + ' SHARED REMOVE', 0, ['These lines stay', 'our one'], ['our end'])
now('what the user changed stays, the rest goes', b'first\nour one\n\nthe user\nsecond\n\tthird  \nlast\nand more\n')
check('the copy goes with a yes', not there(AT + '/copy')); check('and the one that was there before stays', there(AT + '/there'))

fresh()
go('Test:n/v1 TO Test:out AGREE'); go('Test:n/v1 AGREE'); now('the same again', NEW)
go('Test:n/v2 AGREE'); now('an update adds a line', NEW + b'more\n')
go('Test:n/v3 AGREE'); now('a version without a script leaves them', NEW + b'more\n')
check('and knows the copy', 'copied ' in (get('SYS:Alpaca/records/org.alpaca.edits') or b'').decode('latin-1'))
go(UN + ' SHARED REMOVE'); now('all of them are gone', OLD); check('the copy too', not there(AT + '/copy'))

fresh()
go('Test:n/keep TO Test:out AGREE'); now('edited, to be kept', NEW)
go(UN, 0, (), ['This file is changed']); now('kept', NEW)
fresh()
go('Test:n/other TO Test:out AGREE'); go(UN, 0, ['changed other lines']); now('a line in place of another one stays', OLD.replace(b'second', b';second'))
fresh()
go('Test:n/v1 TO Test:out AGREE'); run(f'Delete {LIST} FORCE'); go(UN); check('a file that is gone stays gone', not there(LIST))

was = get('S:User-Startup')
go('Test:n/user TO Test:out AGREE'); check('User-Startup edited', get('S:User-Startup') == b';alpaca-edits\n' + was)
go('Test:n/user2 AGREE'); check('and a block', b';alpaca-edits\n' + was in get('S:User-Startup') and b';BEGIN org.alpaca.edits' in get('S:User-Startup'))
go(UN); t = get('S:User-Startup'); check('both are out again', t.rstrip(b'\n') == was.rstrip(b'\n'), repr(t))
put(was, 'S:User-Startup')
run(f'Delete Test:n Test:out {AT} SYS:Alpaca ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
