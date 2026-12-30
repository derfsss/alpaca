"""Lines in S:Startup-Sequence and S:Network-Startup: agreeing, refusing, a missing place, updates, uninstalling, and a start with them.
Usage: startfiles.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running, with a restore point: a mistake here can keep it from starting. SYS:Alpaca has to be empty.
Both files are put back at the end."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(os.path.join(d, 'got'))
SEQ, NET = 'S:Startup-Sequence', 'S:Network-Startup'
KEPT = '.before-alpaca'
ID = b'org.alpaca.lines'
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def get(name):
    f = os.path.join(d, 'got', name.split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, os.path.join(d, 'got'))
    return open(f, 'rb').read() if os.path.exists(f) else None
def bits(name): return next((l for l in run(f'List {name} LFORMAT "%a"').splitlines() if len(l.strip()) == 8 and l.strip()[-1] in 'd-'), '').strip()

def make(name, version, lines):
    open(os.path.join(d, 'prog'), 'w', newline='\n').write('Echo prog\n')
    p = os.path.join(d, name + '.toml')
    more = ''.join('[[startup]]\n' + ''.join(f"{k} = {v if v == 'true' else chr(39) + v + chr(39)}\n" for k, v in l.items()) for l in lines)
    open(p, 'w', newline='\n').write(f'''[package]
id = "{ID.decode()}"
name = "Lines"
version = "{version}"
drawer = "Lines"
date = 2026-01-01
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "prog" }}]
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
def go(what, expected=0, has=(), hasnt=()):
    r = run(what)
    ok = f'exit code {expected},' in r and 'unfreed' not in r and all(h in r for h in has) and not any(h in r for h in hasnt)
    check(f'{what.split("/")[-1]}: result {expected}', ok, '\n' + r)
def seq(line, before='', after='', **more): return {'line': line, 'file': 'Startup-Sequence', **({'before': before} if before else {'after': after}), **more}
def net(line, **more): return {'line': line, 'file': 'Network-Startup', **more}

make('v1', '1.1', [seq('Echo >T:alpaca-seq "{drawer}"', 'LoadWB'), net('Echo >T:alpaca-net one')])
make('v2', '1.2', [seq('Echo >T:alpaca-seq two', 'LoadWB'), seq('Echo >NIL: early', after='ConClip', uninstall='keep', reason='Try it'), net('Echo >T:alpaca-net two'), net('Echo >NIL: more')])
make('v3', '1.3', [])
make('v4', '1.4', [seq('Echo >NIL: four', 'NoSuchCommand'), net('Echo >NIL: four')])
make('v5', '1.5', [seq('Echo >NIL: five', 'LoadWB', needed='true')])
make('v6', '1.6', [seq('Echo >NIL: six', 'Execute S:User-Startup')])        # between If and EndIf
make('v7', '1.7', [seq('Echo >NIL: seven', 'Assign')])                      # there more than once

if 'object not found' not in run('List SYS:Alpaca/records').lower(): sys.exit('Something is installed with Alpaca on this machine')
was, net_was = get(SEQ), get(NET)
if not was or was.count(b'\nLoadWB\n') != 1 or was.count(b'\nConClip\n') != 1 or not net_was: sys.exit('This machine has other startup files than this test knows')
seq_bits, net_bits = bits(SEQ), bits(NET)
run('Copy S:Startup-Sequence Test:keep-seq CLONE'); run('Copy S:Network-Startup Test:keep-net CLONE')
run('MakeDir Test:n')
devhub('put', machine, *(f'{os.path.join(d, v)}=Test:n/{v}' for v in ('v1', 'v2', 'v3', 'v4', 'v5', 'v6', 'v7')))
def block(*lines): return b';BEGIN ' + ID + b'\n' + b''.join(l + b'\n' for l in lines) + b';END ' + ID + b'\n'
def before(text, at, b): return text.replace(b'\n' + at + b'\n', b'\n' + b + at + b'\n')
def after(text, at, b): return text.replace(b'\n' + at + b'\n', b'\n' + at + b'\n' + b)
def same(what, s, n, old_s=None, old_n=None):
    now = get(SEQ), get(NET)
    check(f'{what}: Startup-Sequence', now[0] == s, repr(now[0])); check(f'{what}: Network-Startup', now[1] == n, repr(now[1]))
    check(f'{what}: protection bits', (bits(SEQ), bits(NET)) == (seq_bits, net_bits))
    if old_s: check(f'{what}: the old files are kept', (get(SEQ + KEPT), get(NET + KEPT)) == (old_s, old_n))
    left = run('List S: PAT alpaca#?')
    check(f'{what}: nothing is left over', 'alpaca-' not in left.lower(), left)
UN = 'SYS:Alpaca/Alpaca UNINSTALL ' + ID.decode()
IN = ' TO Test:out AGREE'
end = net_was + (b'' if net_was.endswith(b'\n') else b'\n')

go('Test:n/v1 TO Test:out DRYRUN', 0, ['Echo >T:alpaca-seq', 'Before the line "LoadWB"', 'Echo >T:alpaca-net one'], ['special drawer'])
go('Test:n/v1 TO Test:out', 20, ['Add AGREE', 'NOSTARTUP'])
same('nothing yet', was, net_was)
go('Test:n/v1 TO Test:out NOSTARTUP', 0, ["you didn't agree", 'Before the line "LoadWB"', 'Echo >T:alpaca-net one'])
same('without them', was, net_was)
go(UN)
go('Test:n/v1' + IN, 0, ['is kept as'], ['were not added'])
at = run('Assign Test: EXISTS')
now = get(SEQ)
line = next((l for l in now.split(b'\n') if l.startswith(b'Echo >T:alpaca-seq')), b'')
check('the drawer is filled in', line.lower().startswith(b'echo >t:alpaca-seq "') and line.lower().endswith(b':out/lines"') or line.lower().endswith(b':out"'), repr(line))
s1, n1 = before(was, b'LoadWB', block(line)), end + block(b'Echo >T:alpaca-net one')
same('installed', s1, n1, was, net_was)
go('Test:n/v1 AGREE', 0, (), ['is kept as'])                                 # the same again changes neither
same('the same again', s1, n1, was, net_was)
go('Test:n/v2 NOSTARTUP')
same('an update without them', s1, n1)
go('Test:n/v2 AGREE')
s2 = after(before(was, b'LoadWB', block(b'Echo >T:alpaca-seq two')), b'ConClip', block(b'Echo >NIL: early'))
n2 = end + block(b'Echo >T:alpaca-net two', b'Echo >NIL: more')
same('update', s2, n2, s1, n1)

print('restarting', flush=True)
print(devhub('restart', machine, '--wait', '60').strip().splitlines()[-1])
r = run('Type T:alpaca-seq T:alpaca-net')
check('the Amiga starts, and both ran', r.count('two') == 2, r)

go(UN + ' DRYRUN', 0, ['Stays', 'Echo >NIL: early', SEQ, 'Try it'])
go(UN)
kept = after(was, b'ConClip', block(b'Echo >NIL: early'))
same('uninstalled, one line is kept', kept, end)
go('Test:n/v2' + IN)
same('installed again', s2, n2)
go('Test:n/v3 AGREE')
same('a version without lines', was, end)
run('Delete Test:out SYS:Alpaca ALL FORCE QUIET')
go('Test:n/v4' + IN, 0, ["doesn't have the place", 'NoSuchCommand', 'Echo >NIL: four', 'text editor'])
same('no such place', was, end + block(b'Echo >NIL: four'))
go(UN)
for v, why in (('v6', 'Execute S:User-Startup'), ('v7', 'Assign')):
    go(f'Test:n/{v}' + IN, 0, ["doesn't have the place", why]); same(f'{v}: not a good place', was, end); go(UN)
go('Test:n/v5 TO Test:out', 20, ['needs the lines'])
go('Test:n/v5 TO Test:out NOSTARTUP AGREE', 20, ["NOSTARTUP can't be used"])
same('needed', was, end)
go('Test:n/v5' + IN)
same('needed, and agreed', before(was, b'LoadWB', block(b'Echo >NIL: five')), end)
go(UN)

run('Copy Test:keep-seq S:Startup-Sequence CLONE'); run('Copy Test:keep-net S:Network-Startup CLONE')
same('put back', was, net_was)
run(f'Delete Test:n Test:out Test:keep-seq Test:keep-net SYS:Alpaca {SEQ}{KEPT} {NET}{KEPT} ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
