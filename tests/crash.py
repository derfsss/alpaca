"""Runs all crash cases of undo.py on one or more machines at once, and judges them.
Usage: crash.py <folder of undo.py make> [goon] <DevHub machine>...
With goon, what an earlier run has finished isn't run again. The packages must be the same as then.
The machines have to be booked, with the volume Test:. Nothing else may run on them meanwhile, and midnight may not come in between:
backups are named after the date. About 25 minutes with two."""
import glob, os, re, subprocess, sys, threading
folder, machines = os.path.abspath(sys.argv[1]), sys.argv[2:]
goon = machines[0] == 'goon'
if goon: machines.pop(0)
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
undo = [sys.executable, '-I', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'undo.py')]
at = lambda n: os.path.join(folder, n)

def run(machine, name, limit=900):
    with open(at(name + '.out'), 'w') as f: subprocess.run([hub, 'script', machine, '--ok', '100', '--limit', str(limit), at(name + '.txt')], stdout=f, stderr=f)

def finished(name):
    """Whether all of its cases have run: a machine can be lost in the middle."""
    count = lambda end, what: len(re.findall(what, open(at(name + end), encoding='latin-1').read(), re.M)) if os.path.exists(at(name + end)) else -1
    return count('.out', '^## ') == count('.txt', 'treesum -t "## ')

def series(n):
    names = sorted(os.path.basename(f)[:-4] for f in glob.glob(at(f'cases{n}-*.txt')))
    if goon: names = [x for x in names if not finished(x)]
    lock = threading.Lock()
    def work(machine):
        while True:
            with lock:
                if not names: return
                name = names.pop(0)
            run(machine, name)
            if not finished(name):                               # another machine does it, and this one nothing more
                with lock: names.append(name)
                print(f'{machine} did not finish {name}', flush=True)
                return
    threads = [threading.Thread(target=work, args=(m,)) for m in machines]
    for t in threads: t.start()
    for t in threads: t.join()
    if names: sys.exit(f'not finished: {names}')
    outs = sorted(glob.glob(at(f'cases{n}-*.out')))
    print(f'round {n}: ', end='', flush=True)
    return subprocess.run([*undo, 'judge', at('base.out'), *outs]).returncode, outs

for f in [] if goon else glob.glob(at('cases*')): os.unlink(f)                   # from an earlier build
for m in machines:
    subprocess.run([hub, 'put', m, *(f'{at(f)}=Test:u/{f}' for f in ('v1', 'v2', 'v3', 'v4', 'v5', 'v6', 'oldstart', 'user', 'treesum'))], check=True, stdout=subprocess.DEVNULL)
if not goon or not finished('base'): run(machines[0], 'base')
subprocess.run([*undo, 'script', folder, at('base.out')], check=True, stdout=subprocess.DEVNULL)
bad, outs = series(1)
subprocess.run([*undo, 'script', folder, at('base.out'), *outs], check=True, stdout=subprocess.DEVNULL)
sys.exit(series(2)[0] or bad)
