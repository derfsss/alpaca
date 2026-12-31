"""Crashes and fails the installer at every step, and checks that the Amiga ends up exactly as before or exactly as after.
  undo.py make <folder> <alpaca.exe> <test runtime> <newer test runtime> <treesum>   two versions of a package, and base.txt
  undo.py script <folder> <base output> [<output>...]     cases1-*.txt: one failure or crash, or a crash and
                                                          then the same command again. With their outputs, cases2-*.txt:
                                                          a second crash while undoing. Run the scripts one after another
  undo.py judge <base output> <output>...
Files go to Test:u on the Amiga, and the program is installed in Test:t."""
import hashlib, os, re, shutil, subprocess, sys
U = 'Test:u/'
KEEP = ''.join(f'If NOT EXISTS {U}{k}\nCopy S:{s} {U}{k} CLONE QUIET\nEndIf\n' for k, s in (('keep', 'User-Startup'), ('keepseq', 'Startup-Sequence'), ('keepnet', 'Network-Startup'))) + f'SetDate {U}user 01-Jan-26 12:00:00'      # the machine's own one
CLEAN = f'Assign >NIL: ALPTEST: REMOVE\nDelete >NIL: Test:t SYS:Alpaca LIBS:alpacatest ENVARC:alpacatest SYS:Kickstart/alpacatest S:Startup-Sequence.before-alpaca S:Network-Startup.before-alpaca ALL FORCE QUIET\nCopy {U}keep S:User-Startup CLONE QUIET\nCopy {U}keepseq S:Startup-Sequence CLONE QUIET\nCopy {U}keepnet S:Network-Startup CLONE QUIET'
V1, V2, OFF = U + 'v1', U + 'v2', 'UnSetEnv ALPACA_TEST'
SUM = U + 'treesum -w settings Test:t -n SYS:Alpaca S: LIBS:alpacatest ENVARC:alpacatest SYS:Kickstart/alpacatest'
N = 6   # drawers in SUM
OWN = ['MakeDir Test:t/App/own', 'MakeDir Test:t/App/own/deep', *(f'Copy {U}user Test:t/App/own/{n} CLONE QUIET' for n in ('conv', 'deep/two')), 'Protect Test:t/App/own/conv r', f'Copy {U}user ENVARC:alpacatest/mine CLONE QUIET']   # what the program made
OTHERS = [f'Copy {U}user LIBS:alpacatest/{n} CLONE QUIET' for n in ('layout', 'beta')]    # files of others, which version 2 changes and removes
SCRIPT = '[scripts]\nfile = "two.lua"\n'
LUA = b'function plan()\n  local old = alpaca.read(alpaca.drawer() .. "/own/conv")\n  if old and not old:find("^FORMAT") then alpaca.convert("own/conv", "FORMAT=2\\n{drawer} " .. old) end\n  local list = alpaca.read("LIBS:alpacatest/layout")\n  if list then alpaca.edit("LIBS:alpacatest/layout", list .. "MODULE x\\n") alpaca.copy("LIBS:alpacatest/beta", "LIBS:alpacatest/new/copy") end\n  alpaca.remove("LIBS:alpacatest/beta")\nend\n'
SETUP = {   # what is there before, and the command that is interrupted
    'install':   ([], V1 + ' TO Test:t/App AGREE QUIET'),
    'update':    ([V1 + ' TO Test:t/App AGREE QUIET', f'Copy {U}user Test:t/App/conf CLONE QUIET', f'Copy {U}user Test:t/App/mine CLONE QUIET', *OWN, *OTHERS], V2 + ' AGREE QUIET'),
    'uninstall': ([V1 + ' TO Test:t/App AGREE QUIET', f'Copy {U}user Test:t/App/conf CLONE QUIET', *OWN, f'Copy {U}user Test:t/App/extra CLONE QUIET', 'MakeLink Test:t/App/convlink ENVARC:alpacatest/mine SOFT'], V1 + ' UNINSTALL org.alpaca.undo AGREE QUIET'),
    'repair':    ([V1 + ' TO Test:t/App AGREE QUIET', f'Copy {U}user Test:t/App/prog CLONE QUIET', f'Copy {U}user Test:t/App/settings CLONE QUIET', 'Delete Test:t/App/docs/guide LIBS:alpacatest/x.library FORCE QUIET'], V1 + ' AGREE REPAIR QUIET'),
    'remove':    ([V1 + ' TO Test:t/App AGREE QUIET', *OWN], V1 + ' UNINSTALL org.alpaca.undo SETTINGS REMOVE AGREE QUIET'),
    'copy':      ([V1 + ' TO Test:t/App AGREE QUIET', *OWN, *(f'SetDate ENVARC:alpacatest/{n} 01-Jan-26 12:00:00' for n in ('both', 'only1'))],   # a copy keeps the date
                  V1 + ' UNINSTALL org.alpaca.undo SETTINGS Test:t/Saved/App AGREE QUIET'),
    'choose':    ([V1 + ' TO Test:t/App AGREE QUIET', *OWN, f'Copy {U}user Test:t/App/own/convnames CLONE QUIET', *OTHERS],    # copies on another volume, a component's own drawer, [[convert]]
                  U + 'v3 AGREE COMPONENTS all BACKUPS Test:t/Kept DRAWERS "sdk=Test:t/Sdk" QUIET'),
    'takeover':  (['MakeDir Test:t', 'MakeDir Test:t/App', 'MakeDir Test:t/App/docs Test:t/App/tools Test:t/App/tools/deep', *(f'Copy {U}user Test:t/App/{n} CLONE QUIET' for n in ('prog', 'conf', 'docs/guide', 'oldtool', 'mine', 'tools/deep/a', 'tools/b')),
                   f'Join {U}keep {U}oldstart AS S:User-Startup'], U + 'v4 TO Test:t/App AGREE QUIET'),    # installed without Alpaca
    'choices':   ([U + 'v5 TO Test:t/App AGREE QUIET', *OWN, 'MakeDir ENVARC:alpacatest/left', f'Copy {U}user ENVARC:alpacatest/left/a CLONE QUIET', f'Copy {U}user LIBS:alpacatest/left CLONE QUIET'], V1 + ' UNINSTALL org.alpaca.undo REMOVE 1,3,4,5 AGREE QUIET'),    # some of what is asked about, and things that Alpaca didn't install
    'lines':     ([], U + 'v6 TO Test:t/App AGREE QUIET'),    # and lines in S:Startup-Sequence and S:Network-Startup
    'linesout':  ([U + 'v6 TO Test:t/App AGREE QUIET'], V1 + ' UNINSTALL org.alpaca.undo AGREE QUIET'),
    'moved':     ([V1 + ' TO Test:t/App AGREE QUIET', f'Copy {U}user Test:t/App/conf CLONE QUIET', *OWN, 'Rename Test:t/App Test:t/Moved'], U + 'v4 TO Test:t/Moved AGREE QUIET'),
}
RECOVER = V1 + ' UNINSTALL nothing QUIET'

def make(d, alpaca, runtime, newer, treesum):
    shutil.rmtree(d, ignore_errors=True)
    def put(n, b):
        p = os.path.join(d, n); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'wb').write(b)
    same = {'same': b'same in both\n', 'conf': b'default settings\n', 'docs/a/b/deep': b'deep\n', 'ro/locked': b'version 1\n'}
    one = {**same, 'prog': b'\x7fELF one' + bytes(90000), 'old/gone': b'only in 1\n', 'docs/guide': b'1\n' * 999}
    two = {**same, 'prog': b'\x7fELF two' + bytes(99000), 'new/fresh': b'only in 2\n', 'docs/guide': b'2\n' * 999, 'ro/locked': b'version 2\n', 'conf': b'new defaults\n'}
    art = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'builder', 'art')
    for v, n in ((1, 'installer'), (2, 'uninstall')): put(f'icon{v}.png', open(os.path.join(art, n + '.png'), 'rb').read())
    put('two.lua', LUA)
    put('zlib.txt', b'Words of the zlib test licence.\n')
    for v in (1, 2): put(f'src{v}/kick/x.chip', b'chip %d\n' % v * 999)
    for v in (1, 2): put(f'src{v}/lib/x.library', b'\x7fELF $VER: x.library %d.0 (1.1.2026)\0' % v)
    put('sdk/include/a.h', b'header\n' * 99)
    more = '''[[component]]
id = "sdk"
name = "For developers"
drawer = "SDK:local/undo"
files = [ { from = "sdk/**", to = "{component}" } ]
[[convert]]
file = "{drawer}/own/convnames"
names = { the = "THE" }
separator = " "
'''
    earlier = '''[earlier]
program = "prog"
files = ["docs/guide"]
remove = ["oldtool", "tools"]
startup = ["Undo Old"]
'''
    put('oldstart', b';BEGIN Undo Old\nEcho >NIL: old\n;END Undo Old\n')
    for v, files in ((1, one), (2, two)):
        for n, b in files.items(): put(f'src{v}/{n}', b)
    asks = lambda s: s.replace('to = "LIBS:alpacatest" }', 'to = "LIBS:alpacatest", uninstall = "ask", reason = "why" }').replace('[[variable]]', '[[variable]]\nuninstall = "ask"').replace('[[settings]]\npath = "ENVARC:alpacatest/mine"', '[[startup]]\nline = "Echo >NIL: stays"\nuninstall = "keep"\n[[leftover]]\npath = "ENVARC:alpacatest/left"\n[[leftover]]\npath = "LIBS:alpacatest/left"')
    lines = ''.join(f'[[startup]]\nline = "Echo >NIL: {x[0]}"\nfile = "{x}"\n{y}' for x, y in (('Startup-Sequence', 'before = "LoadWB"\n'), ('Network-Startup', '')))
    for w in (1, 2, 3, 4, 5, 6):
        v = 1 if w > 4 else min(w, 2)                                             # the third is the second with choices, the fourth with [earlier]
        put(f'v{w}.toml', (asks if w == 5 else str)(f'''[package]
id = "org.alpaca.undo"
name = "Undo test"
version = "1.{v}"
drawer = "App"
date = 2026-01-0{v}
backups = {("false", "true", chr(34) + "ask" + chr(34), "false", "false", "false")[w - 1]}
[[licence]]
name = "Zlib test"
file = "zlib.txt"
{SCRIPT if v == 2 else ''}[[component]]
id = "files"
name = "All"
files = [ {{ from = "src{v}/*" }}, {{ from = "src{v}/docs/**", to = "{{drawer}}/docs" }},
  {{ from = "src{v}/ro/*", to = "{{drawer}}/ro", protect = "r" }},
  {{ from = "src{v}/{'old' if v == 1 else 'new'}/*", to = "{{drawer}}/{'old' if v == 1 else 'new'}" }},
  {{ from = "src{v}/lib/*", to = "LIBS:alpacatest" }},
  {{ from = "src{v}/kick/*", to = "SYS:Kickstart/alpacatest", replace = "always", restart = "none" }} ]
[[assign]]
name = "ALPTEST"
path = "{{drawer}}/{'old' if v == 1 else 'new'}"
[[startup]]
line = "Echo >NIL: {v} {{drawer}}"
[[variable]]
name = "alpacatest/both"
value = "{v}"
[[variable]]
name = "alpacatest/only{v}"
value = "{{drawer}}"
[[write]]
file = "{{drawer}}/settings"
text = "version {v}\\n"
[[settings]]
path = "{{drawer}}/own"
[[settings]]
path = "ENVARC:alpacatest/mine"
[[icon]]
for = "{{drawer}}"
picture = "icon{v}.png"
{more if w == 3 else earlier if w == 4 else lines if w == 6 else ""}''').encode())
        subprocess.run([alpaca, 'build', os.path.join(d, f'v{w}.toml'), '-o', os.path.join(d, f'v{w}'), '--runtime', runtime if v == 1 else newer], check=True)
    noflush = os.path.join(os.path.dirname(runtime), 'alpaca-runtime-noflush')
    subprocess.run([alpaca, 'build', os.path.join(d, 'v2.toml'), '-o', os.path.join(d, 'v2-noflush'), '--runtime', noflush], check=True)
    def seal(text): text = text.encode(); return text + b'end ' + hashlib.sha256(text).hexdigest().encode() + b'\n'
    put('lost.undo', seal('ALPACA-JOURNAL 1\nn 00000000 Nowhere:file\t\n'))     # for sample.txt: a disk that isn't there,
    put('future.undo', seal('ALPACA-JOURNAL 2\nsomething new\n'))                # a plan of a newer Alpaca,
    put('half.undo', seal('ALPACA-JOURNAL 1\nn 00000000 Test:u/user\t\n')[:-9])  # and one that was never finished
    put('user', b'the user wrote this\n')
    shutil.copy(treesum, os.path.join(d, 'treesum'))
    lines = ['FailAt 100', KEEP, OFF + ' >NIL:']
    for k, (before, cmd) in SETUP.items():
        lines += [f'{U}treesum -t "## {k} base"', CLEAN, *before, SUM, cmd, SUM]
    lines += [f'{U}treesum -t "## contents"', CLEAN, *SETUP['update'][0], SETUP['update'][1], U + 'treesum -v Test:t SYS:Alpaca LIBS:alpacatest ENVARC:alpacatest SYS:Kickstart/alpacatest', 'Type S:User-Startup', CLEAN]
    open(os.path.join(d, 'base.txt'), 'w', newline='\n').write('\n'.join(lines) + '\n')

def base(text):
    r = {}
    for k in SETUP:
        part = text.split(f'## {k} base')[1].split('##')[0]
        t = re.findall(r'^tree .*', part, re.M)
        r[k] = (t[-2 * N:-N], t[-N:], int(re.findall(r'^steps (\d+)', part, re.M)[-1]))
    return r

def read(outs): return '\n'.join(open(o, encoding='latin-1').read() for o in outs)
def bodies(text): return dict(re.findall(r'^## (\w+ (?:fail|crash) .*?)$(.*?)(?=^## |\Z)', text, re.M | re.S))

def not_reached(body, n):
    """Whether it ended before step n. Uninstalling has a few steps less if AmigaOS has no note about Alpaca in ENVARC:AppDir,
    and the undisturbed run can have had one."""
    s = [int(x) for x in re.findall(r'^steps (\d+)', body, re.M)]
    return 'TEST: ' not in body and any(x < int(n) <= x + 4 for x in s)

def cases(b, first=None):
    """(what is interrupted, ALPACA_TEST for it, ALPACA_TEST for the next start)"""
    for k in SETUP:
        for n in range(1, b[k][2] + 1):
            for how in ('fail', 'crash'):
                if first is None:
                    yield k, f'{how} {n}', ''
                    if how == 'crash': yield k, f'{how} {n}', 'again'
                    continue
                if not_reached(first[f'{k} {how} {n}'], n): continue
                # How many steps undoing took: counted on from n after a failure, from 1 in a new start.
                last = int(re.findall(r'^steps (\d+)', first[f'{k} {how} {n}'].split('TEST: ')[1], re.M)[0])
                low = n + 1 if how == 'fail' else 1
                if last < low: continue
                for m in sorted({last, max(low, last - 1), low + n * 7 % (last - low + 1)}):
                    yield (k, f'fail {n} crash {m}', '') if how == 'fail' else (k, f'crash {n}', f'crash {m}')

def title(c): return ' '.join(c).strip()

def script(d, base_out, *outs):
    b = base(read([base_out])); cs = list(cases(b, bodies(read(outs)) if outs else None)); per = 150
    if outs and not re.search(r'^## update crash (?:(?!^## ).)*shared runtime written', read(outs), re.M | re.S):
        sys.exit('the update did not replace the older shared copy')
    for f in range(0, len(cs), per):
        lines = ['FailAt 100', KEEP]
        for c in cs[f:f + per]:
            k, one, two = c
            lines += [f'{U}treesum -t "## {title(c)}"', OFF + ' >NIL:', CLEAN, *SETUP[k][0], SUM, f'SetEnv ALPACA_TEST "{one}"', SETUP[k][1]]
            if two == 'again': lines += [OFF + ' >NIL:', SETUP[k][1]]    # what a user would do
            elif two: lines += [f'SetEnv ALPACA_TEST "{two}"', RECOVER]
            lines += [OFF + ' >NIL:', SUM, RECOVER, SUM]
        name = f'cases{2 if outs else 1}-{f // per}.txt'
        open(os.path.join(d, name), 'w', newline='\n').write('\n'.join(lines + [CLEAN]) + '\n')
        print(name, len(cs[f:f + per]))

def judge(base_out, *outs):
    b = base(read([base_out])); bad = back = forward = short = 0
    for name, body in bodies(read(outs)).items():
        t = re.findall(r'^tree .*', body, re.M)
        words = name.split()
        again = words[-1] == 'again'
        if again: words.pop()
        want = [f'TEST: {h} at step {n}' for h, n in zip(words[1::2], words[2::2])]
        before, at_once, after = t[-3 * N:-2 * N], t[-2 * N:-N], t[-N:]
        good = len(t) >= 3 * N and all(w in body for w in want)
        # After a failure without a crash, everything must be right already, without another start.
        if again and after != b[words[0]][1]: good = False
        if not_reached(body, words[2]) and at_once == after == b[words[0]][1]: short += 1     # nothing was interrupted, and it is right
        elif good and not again and after == before and ('crash' in name or at_once == before): back += 1
        elif good and after == b[words[0]][1]: forward += 1
        else: bad += 1; bad < 6 and print('BAD', name, body[:1500])
    print(f'{back} put back, {forward} finished, {bad} wrong' + (f', {short} ended before that step' if short else ''))
    sys.exit(bad > 0)

if __name__ == '__main__':
    a = sys.argv[2:]
    {'make': lambda: make(*map(os.path.abspath, a)), 'script': lambda: script(*a), 'judge': lambda: judge(*a)}[sys.argv[1]]()
