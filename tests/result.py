"""RESULT <file>: what an installer tells the program that started it.
Usage: result.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty. The program is build/runtime/waiter1, beside the test runtime."""
import os, re, shutil, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/got')
AT, TO, ID = 'RAM:alpaca-result', 'RAM Disk:alpaca-result/My Program', 'org.alpaca.result'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok; print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def there(p): return 'exit code 0,' in run(f'List >NIL: "{p}"')
KEYS = ['result', 'dryrun', 'id', 'version', 'installed', 'drawer', 'needs', 'restart', 'reason', 'alpaca']
def result(what, command, exit, **want):
    """Runs it with RESULT over an old file, and compares the lines that are given."""
    devhub('put', machine, d + f'/stale={AT}/r'); r = run(f'{command} RESULT {AT}/r')
    f = d + '/got/r'
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, f'{AT}/r', d + '/got'); t = open(f, 'rb').read().decode('latin-1') if os.path.exists(f) else 'no file'
    got = dict(l.split('=', 1) for l in t.splitlines() if '=' in l)
    ok = list(got) == KEYS and f'exit code {exit},' in r and t.endswith('\n') and all(got[k] == v if isinstance(v, str) else bool(v(got[k])) for k, v in want.items())
    ok = ok and bool(got['reason']) == (exit != 0)
    check(what, ok, f'\n{t}\n{r[-900:]}'); return r
def make(name, version, more='', to='{drawer}/', restart=''):
    p = f'{d}/{name}.toml'
    open(p, 'w', newline='\n').write(f'''[package]
id = "{ID}"
name = "My Program"
version = "{version}"
drawer = "My Program"
date = 2026-01-01
{restart}
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "alpacawaiter" }}, {{ from = "{version}/alpacaresult", to = "{to}" }}]
{more}''')
    os.makedirs(f'{d}/{version}', exist_ok=True); open(f'{d}/{version}/alpacaresult', 'w', newline='\n').write(version)
    subprocess.run([alpaca, 'build', p, '-o', f'{d}/{name}', '--runtime', runtime], check=True, stdout=subprocess.DEVNULL); send.append(f'{d}/{name}={AT}/{name}')
send = []; open(d + '/stale', 'w', newline='\n').write('result=done\n' * 400)
shutil.copy(os.path.join(os.path.dirname(runtime), 'waiter1'), d + '/alpacawaiter')
if there('SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine')
LATER = '[[requires]]\nlibrary = "alpacanothing.library"\nversion = "1.0"\nlater = true\n'
make('v1', '1.1'); make('v2', '1.2'); make('libs', '1.3', to='LIBS:'); make('later', '1.3', LATER); make('both', '1.0', LATER, to='LIBS:')
make('form', '1.3', '[[page]]\ntype = "form"\ntitle = "T"\nintro = "I"\n[[page.field]]\nid = "town"\nlabel = "Town"\ntype = "text"\nrequired = true\n')
make('never', '1.3', '[[requires]]\nlibrary = "exec.library"\nversion = "999.0"\n')
b = bytearray(open(d + '/v1', 'rb').read()); b[-100] ^= 255; open(d + '/bad', 'wb').write(b); send.append(f'{d}/bad={AT}/bad')
devhub('put', machine, *send)

NEW = dict(id=ID, version='1.1', installed='', needs='', restart='no')
result('nowhere to install to', f'{AT}/v1', 20, **{**NEW, 'result': 'refused', 'dryrun': 'no', 'needs': 'TO', 'drawer': ''})
result('UPDATE, and it is not installed', f'{AT}/v1 UPDATE QUIET', 20, **{**NEW, 'result': 'refused'})
result('DRYRUN: it is possible', f'{AT}/v1 TO "{TO}" DRYRUN', 0, **{**NEW, 'result': 'possible', 'dryrun': 'yes', 'drawer': TO}); check('and nothing is there', not there(TO))
result('installed', f'{AT}/v1 TO "{TO}"', 0, **{**NEW, 'result': 'done', 'dryrun': 'no', 'drawer': TO, 'alpaca': lambda v: re.fullmatch(r'1\.\d+', v)})
result('the same again', f'{AT}/v1 QUIET', 0, result='uptodate', installed='1.1', version='1.1', drawer=TO)
result('DRYRUN of the same', f'{AT}/v1 DRYRUN', 0, result='uptodate', dryrun='yes')
run(f'Delete "{TO}/alpacaresult" FORCE'); result('the same again, but a file is missing', f'{AT}/v1', 0, result='done', installed='1.1')
result('DRYRUN of an update', f'{AT}/v2 DRYRUN', 0, result='possible', installed='1.1', version='1.2')
result('an update', f'{AT}/v2 UPDATE QUIET', 0, result='done', installed='1.1', version='1.2')
result('an older one', f'{AT}/v1 UPDATE QUIET', 20, result='refused', needs='OLDER', installed='1.2', version='1.1', drawer=TO)
result('LIBS: without AGREE', f'{AT}/libs', 20, result='refused', needs='AGREE', installed='1.2'); check('nothing in LIBS:', not there('LIBS:alpacaresult'))
result('DRYRUN says it before', f'{AT}/libs DRYRUN', 0, result='refused', needs='AGREE', dryrun='yes', reason='')
result('DRYRUN with AGREE', f'{AT}/libs DRYRUN AGREE', 0, result='possible', needs='')
result('something is missing', f'{AT}/later', 20, result='refused', needs='LATER')
result('LATER', f'{AT}/later LATER DRYRUN', 0, result='possible', needs='')
result('an answer is missing', f'{AT}/form DRYRUN', 20, result='refused', needs='SET', installed='1.2', drawer=TO)
result('with the answer', f'{AT}/form DRYRUN SET "town=Bath"', 0, result='possible', needs='')
result('something that nothing can be done about', f'{AT}/never DRYRUN', 20, result='refused', needs='')
devhub('run', '--no-wait', machine, f'"{TO}/alpacawaiter" 25'); time.sleep(2)
result('all at once', f'{AT}/both DRYRUN', 20, result='refused', needs='AGREE,LATER,OLDER' , installed='1.2')
make('new', '1.4', LATER, to='LIBS:'); open(d + '/alpacawaiter', 'ab').write(b'x'); make('new', '1.4', LATER, to='LIBS:'); devhub('put', machine, f'{d}/new={AT}/new')
result('and with a running program', f'{AT}/new DRYRUN', 0, result='refused', needs='AGREE,LATER,RUNNING')
result('a running program', f'{AT}/new AGREE LATER', 20, result='refused', needs='RUNNING'); time.sleep(20)
result('a damaged installer', f'{AT}/bad QUIET', 20, result='refused', needs='')
steps = int(re.findall(r'steps (\d+)', run(f'{AT}/v2 REPAIR'))[-1]); r = run(f'{AT}/new AGREE LATER DRYRUN')
run('SetEnv ALPACA_TEST "fail 8"'); result('it fails and is put back', f'{AT}/new AGREE LATER', 20, result='failed', needs='', installed='1.2', restart='no'); run('UnSetEnv ALPACA_TEST')
check('and it is as before', '1.2' in run(f'Type "{TO}/alpacaresult"') and not there('LIBS:alpacaresult'))
run('SetEnv ALPACA_TEST "crash 8"'); run(f'{AT}/new AGREE LATER RESULT {AT}/r'); run('UnSetEnv ALPACA_TEST')
check('after a crash the file is empty', re.search(r'=0=', run(f'List {AT}/r NOHEAD LFORMAT "=%L="').replace('empty', '0')), run(f'List {AT}/r'))
make('restart', '1.5', restart='restart = "cold"'); devhub('put', machine, f'{d}/restart={AT}/restart')
result('DRYRUN: a restart is needed', f'{AT}/restart DRYRUN', 0, result='possible', restart='cold')
result('and after it was installed', f'{AT}/restart', 0, result='done', restart='cold')
r = run(f'{AT}/v1 CHECK RESULT {AT}/no'); check('not with CHECK', 'exit code 20' in r and 'RESULT only works' in r and not there(AT + '/no'), r)
r = run(f'{AT}/v1 WINDOW RESULT {AT}/no'); check('not with WINDOW, and no window opens', 'exit code 20' in r and 'RESULT only works' in r, r)
r = run(f'{AT}/v1 OLDER RESULT RAM:no/such/drawer'); check('the file can not be made: nothing is installed', 'exit code 20' in r and '1.5' in run(f'Type "{TO}/alpacaresult"'), r)
result('it has no uninstaller', f'{AT}/v1 UNINSTALL {ID}', 20, result='refused', id=ID, installed='1.5')
make('last', '1.6', to='LIBS:'); devhub('put', machine, f'{d}/last={AT}/last')
result('with a file in LIBS:', f'{AT}/last AGREE', 0, result='done', installed='1.5'); check('it is there', there('LIBS:alpacaresult'))
result('DRYRUN of uninstalling', f'SYS:Alpaca/Alpaca UNINSTALL {ID} DRYRUN', 0, result='possible', id=ID, version='', installed='1.6')
result('uninstalling', f'SYS:Alpaca/Alpaca UNINSTALL {ID} SHARED REMOVE', 0, result='done', id=ID, version='', installed='1.6', drawer=TO); check('it is gone', not there('LIBS:alpacaresult') and not there(TO))
result('what is not installed', f'{AT}/v1 UNINSTALL {ID}', 20, result='refused', id=ID, installed='')
run(f'Delete {AT} SYS:Alpaca RAM:My-Program-problem.txt "RAM:My Program-problem.txt" ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
