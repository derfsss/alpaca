"""SYS:Alpaca goes with the last program that is uninstalled, however Alpaca was started, and stays if anything is in it.
Usage: lastone.py <folder> <alpaca.exe> <runtime> <DevHub machine> [shell | window]

The machine has to be booked and running. SYS:Alpaca has to be empty. Pictures go to the folder."""
import os, re, shutil, struct, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]; part = (sys.argv[5:] or ['all'])[0]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, ID, OWN = 'RAM:alpaca-last', 'org.alpaca.last', 'SYS:Alpaca/Alpaca'
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def key(k): devhub('key', machine, k); time.sleep(1)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def script(text):                                                # many commands in one go
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n').write('FailAt 100\n' + text)
    devhub('put', machine, f'{f}={AT}/script')
    return run(f'Execute {AT}/script')
LOOK = 'Wait 3\nIf EXISTS SYS:Alpaca\nEcho "home there"\nList SYS:Alpaca ALL\nElse\nEcho "home gone"\nEndIf\nIf EXISTS SYS:Alpaca.info\nEcho "icon there"\nEndIf\n'
def gone(out): return 'home gone' in out and 'icon there' not in out
def package(name, id):                                           # without a file in C: it would have no uninstaller
    for n in ('prog', 'alpaca-last-' + name): open(os.path.join(d, n), 'w', newline='\n').write('Echo "x"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'[package]\nid = "{id}"\nname = "Last {name}"\nversion = "1.1"\ndrawer = "Last"\ndate = 2026-01-01\n[[component]]\nid = "main"\nname = "Main"\nrequired = true\nfiles = [{{ from = "alpaca-last-{name}", to = "C:" }}, {{ from = "prog" }}]\n')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
ONE, TWO = f'{AT}/one TO {AT}/x AGREE QUIET\n', f'{AT}/two TO {AT}/y AGREE QUIET\n'
def un(more='', id=ID, by=OWN): return f'{by} UNINSTALL {id} AGREE {more}\n'

def shell():
    out = script(ONE + un() + 'Echo "result $RC"\n' + LOOK); check('from the Shell, by the shared copy', gone(out) and 'result 0' in out, out)
    out = script(ONE + un(by=f'{AT}/one') + LOOK); check('by the installer itself', gone(out), out)
    out = script(ONE + un(f'RESULT {AT}/result') + f'Type {AT}/result\n' + LOOK); check('with RESULT', gone(out) and 'result=done' in out, out)
    out = script(ONE + TWO + un() + LOOK + 'Echo "second"\n' + un(id=ID + '2') + LOOK)
    a, _, b = out.partition('second'); check('another program is still installed: it stays', 'home there' in a and 'records' in a, a); check('and goes with that one', gone(b), b)
    out = script(ONE + 'Echo >SYS:Alpaca/mine "x"\n' + un() + LOOK + 'Delete SYS:Alpaca ALL FORCE QUIET\n'); check('something else is in it: it stays', 'home there' in out and 'mine' in out, out)
    out = script(ONE + 'CD SYS:Alpaca\n' + un() + 'Echo "result $RC"\nCD RAM:\n' + LOOK + 'Delete >NIL: SYS:Alpaca\n'); check('the Shell is in it: no fault', 'result 0' in out and 'mine' not in out, out)
    # the next Alpaca starts while the last one's drawer is being deleted
    out = script(''.join(ONE + 'Echo "in $RC"\n' + un('QUIET') + 'Echo "out $RC"\n' + (f'Wait {i % 3}\n' if i % 3 else '') for i in range(12)) + LOOK)
    check('installing and uninstalling 12 times without a pause', len(re.findall(r'^in 0', out, re.M)) == len(re.findall(r'^out 0', out, re.M)) == 12 and gone(out), out)

def window():
    for name, start, keys in (('asked', f'{OWN} UNINSTALL {ID} WINDOW', ['return'] * 3), ('list', f'WBRun {OWN}', ['u', 'return', 'return', 'return', 'esc'])):
        script(ONE); devhub('run', '--no-wait', machine, start); devhub('wait-window', machine, 'Alpaca', '--limit', '15'); time.sleep(2)
        if name == 'list':                                       # the first line, in a window in the middle of the screen
            devhub('picture', machine, os.path.join(d, 'size.png')); w, h = struct.unpack('>II', open(os.path.join(d, 'size.png'), 'rb').read()[16:24])
            devhub('click', machine, str(w // 2 - 200), str(h // 2 - 122), '--count', '1'); time.sleep(1)
        for i, k in enumerate(keys): devhub('picture', machine, os.path.join(d, f'{name}{i}.png')); key(k)
        time.sleep(1); devhub('picture', machine, os.path.join(d, f'{name}-end.png'))
        out = script(LOOK); check(f'from the window, {name}', gone(out), out); check('Alpaca has ended', 'Alpaca/Alpaca' not in run('Status'))

if 'records' in run('List SYS:Alpaca ALL'): sys.exit('Something is installed with Alpaca on this machine.')
package('one', ID); package('two', ID + '2'); run(f'MakeDir {AT}')
devhub('put', machine, *[f'{os.path.join(d, n)}={AT}/{n}' for n in ('one', 'two')])
if part != 'window': shell()
if part != 'shell': window()
run(f'Delete {AT} C:alpaca-last-#? ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
