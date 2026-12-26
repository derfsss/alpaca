"""Cuts the power of an emulated Amiga during installations, and checks that the next start puts things right.
Usage: cut.py <DevHub machine> <its QMP port> <text in its QEMU command line> <case>...
  <what>:<n>       cut when step n of undo.py's install, update, uninstall or remove is reached
  random:<ms>      cut this long after the start of installing the sample package
  control          is a file that was flushed still there after a cut?
  noflush:<n>      an update with a runtime that saves nothing. This has to go wrong, or the test proves nothing
Needs the files of undo.py in Test:u and of sample.py in Test:s, the machine booked and running, and base.txt's output
in the environment variable BASE. The process is ended with no warning, so what QEMU has in memory is lost too."""
import os, re, signal, subprocess, sys, tempfile, time
machine, port, mark = sys.argv[1:4]
HUB = os.path.expandvars(r'%LOCALAPPDATA%\DevHub\bin\devhub.exe')
LOG = os.path.expandvars(rf'%LOCALAPPDATA%\DevHub\serial\{machine}.log')
U = 'Test:u/'; OFF = 'UnSetEnv >NIL: ALPACA_TEST'; SAVE = U + 'treesum -f Test: SYS:'
CLEAN = 'Delete >NIL: Test:t SYS:Alpaca ALL FORCE QUIET'
SUM = U + 'treesum Test:t -n SYS:Alpaca'
V1 = U + 'v1 TO Test:t/App QUIET'
USER = [f'Copy {U}user Test:t/App/conf CLONE QUIET']
SETUP = {'install': ([], V1), 'update': ([V1, *USER, f'Copy {U}user Test:t/App/mine CLONE QUIET'], U + 'v2 QUIET'),
         'uninstall': ([V1, *USER], U + 'v1 UNINSTALL org.alpaca.undo QUIET'), 'remove': ([V1], U + 'v1 UNINSTALL org.alpaca.undo QUIET')}

def hub(*a, ok=True):
    r = subprocess.run([HUB, *a], capture_output=True, text=True, encoding='utf-8', errors='replace')
    if ok and r.returncode: raise SystemExit(f'devhub {a}: {r.stdout}{r.stderr}')
    return r.stdout + r.stderr

def script(lines, wait=True):
    with tempfile.NamedTemporaryFile('w', suffix='.txt', delete=False, newline='\n') as f: f.write('\n'.join(['FailAt 100', *lines]) + '\n')
    try: return hub('script', machine, '--ok', '99', '--limit', '300', *([] if wait else ['--no-wait']), f.name, ok=wait)
    finally: os.unlink(f.name)

def process():
    """The machine's own QEMU, and never another one."""
    ps = f"$i=(Get-NetTCPConnection -LocalPort {port} -State Listen).OwningProcess; $i; (Get-CimInstance Win32_Process -Filter \"ProcessId=$i\").CommandLine"
    out = subprocess.run(['powershell', '-NoProfile', '-Command', ps], capture_output=True, text=True).stdout.split('\n', 1)
    if len(out) < 2 or mark not in out[1]: raise SystemExit(f'the program on port {port} is not {machine}')
    return int(out[0])

def cut(pid): os.kill(pid, signal.SIGTERM)       # on Windows this ends it at once

def wait_for(text, start, limit=60):
    end = time.time() + limit
    while time.time() < end:
        with open(LOG, 'rb') as f:
            f.seek(start)
            if text in f.read(): return True
        time.sleep(0.002)
    return False

def restart():
    end = time.time() + 120
    while time.time() < end and not re.search(rf'^{machine} +off', hub('machines'), re.M): time.sleep(1)
    print(hub('start', machine).strip().splitlines()[-1], flush=True)

def trees(text): return re.findall(r'^tree .*', text, re.M)

def one(case):
    what, _, n = case.partition(':')
    pid = process()
    if what == 'control':
        script(['Delete >NIL: Test:t ALL FORCE QUIET', 'MakeDir Test:t', f'Copy {U}v1 Test:t/kept CLONE QUIET', SAVE])
        cut(pid); restart()
        out = script([U + 'treesum -v Test:t', f'{U}treesum -v Test:u'])
        sums = re.findall(r'(\w{16})$', '\n'.join(l for l in out.splitlines() if l.startswith(('Test:t/kept ', 'Test:u/v1 '))), re.M)
        return len(sums) == 2 and sums[0] == sums[1], out
    if what == 'random':
        before = trees(script([OFF, CLEAN, 'Test:s/good TO Test:t/S QUIET', SUM, CLEAN, SAVE, SUM]))
        after, before = before[:2], before[2:]
        start = os.path.getsize(LOG)
        script([U + 'treesum -s started', 'Test:s/good TO Test:t/S QUIET', U + 'treesum -s ended'], wait=False)
        if not wait_for(b'alpaca-test: started', start): return False, 'it did not start'
        time.sleep(int(n) / 1000)
        cut(pid)
        with open(LOG, 'rb') as f: f.seek(start); ended = b'alpaca-test: ended' in f.read()
        restart()
        out = script([U + 'v1 UNINSTALL nothing QUIET', SUM]); t = trees(out)
        return t == before or t == after, ('after the end, ' if ended else '') + ('put back' if t == before else 'complete' if t == after else out)
    before_cmds, cmd = SETUP['update' if what == 'noflush' else what]
    if what == 'noflush': cmd = cmd.replace('v2', 'v2-noflush')
    before = trees(script([OFF, CLEAN, *before_cmds, SAVE, SUM]))
    start = os.path.getsize(LOG)
    script([f'SetEnv ALPACA_TEST "pause {n}"', cmd], wait=False)
    if not wait_for(b'alpaca-test: waiting at step ' + n.encode(), start): return False, 'the step was not reached'
    cut(pid); restart()
    out = script([U + 'v1 UNINSTALL nothing QUIET', SUM, U + 'treesum -v Test:t SYS:Alpaca']); t = trees(out)
    after = BASE['update' if what == 'noflush' else what][1]
    return t[:2] == before or t[:2] == after, 'put back' if t[:2] == before else 'complete' if t[:2] == after else out

def base(text):
    r = {}
    for k in SETUP:
        t = trees(text.split(f'## {k} base')[1].split('##')[0]); r[k] = (t[-4:-2], t[-2:])
    return r
BASE = base(open(os.environ['BASE'], encoding='latin-1').read())
bad = 0
for case in sys.argv[4:]:
    t0 = time.time(); ok, text = one(case)
    bad += not ok
    print(f'{case}: {"right" if ok else "WRONG"}, {text if len(text) < 60 or not ok else "ok"} ({time.time() - t0:.0f} s)', flush=True)
print(f'{len(sys.argv) - 4} cuts, {bad} wrong')
