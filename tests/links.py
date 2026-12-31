"""Programs for web addresses ([[url]]), and taking over a drawer that was installed without Alpaca (replace = "always").
Usage: links.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. The URL settings are put back at the end. The protocol "alpacatest" is only ours, and
its program is a copy of C:MakeDir, so a drawer shows that AmigaOS started it with the right arguments."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
AT, TO, URL = 'RAM:alpaca-links', 'Test:Links here', 'launch-handler/URL/'       # with a space, which launch-handler can't start itself
wrong = 0

def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def script(*lines):
    f = os.path.join(d, 'script'); open(f, 'w', newline='\n').write('FailAt 21\n' + '\n'.join(lines) + '\n')
    return devhub('script', machine, '--ok', '21', '--limit', '40', f)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def get(name):
    to = os.path.join(d, 'got'); os.makedirs(to, exist_ok=True)
    f = os.path.join(to, name.split('/')[-1].split(':')[-1])
    if os.path.exists(f): os.unlink(f)
    devhub('get', machine, name, to)
    return open(f, 'rb').read() if os.path.exists(f) else None
def put(name, data):
    f = os.path.join(d, 'put'); open(f, 'wb').write(data)
    devhub('put', machine, f'{f}=RAM:alpaca-put'); script(f'Copy RAM:alpaca-put "{name}"', 'Delete RAM:alpaca-put QUIET')
def both(p): return get(f'ENVARC:{URL}{p}.LH'), get(f'ENV:{URL}{p}.LH')
def restore(p, old):
    for place, data in zip(('ENVARC:', 'ENV:'), old):
        if data is None: run(f'Delete {place}{URL}{p}.LH QUIET')
        else: put(f'{place}{URL}{p}.LH', data)
def alpaca_run(what, expected=0):
    r = run(what + ' QUIET')
    check(f'{what.split("/")[-1]}: result {expected}', f'exit code {expected},' in r and 'unfreed' not in r, r)
    return r

HEAD = '''[package]
id = "org.alpaca.links"
name = "Links"
version = "{}"
drawer = "Links"
date = 2026-01-01
{}
[[component]]
id = "main"
name = "Main"
required = true
files = [{}]
'''
def make(name, version, files, more='', package=''):
    p = os.path.join(d, name + '.toml'); open(p, 'w', newline='\n').write(HEAD.format(version, package, files) + more)
    r = subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if r.returncode: sys.exit(r.stdout)
os.makedirs(os.path.join(d, 'x'))
devhub('get', machine, 'C:MakeDir', os.path.join(d, 'x')); os.rename(os.path.join(d, 'x', 'MakeDir'), os.path.join(d, 'x', 'alpacalink'))
for n, t in (('same', 'the same\n'), ('old', 'new contents\n')): open(os.path.join(d, 'x', n), 'w', newline='\n').write(t)
url = '[[url]]\nname = "Alpaca Browser"\nprogram = "{drawer}/alpacalink"\n'
own = '[[url]]\nname = "Alpaca own"\nprogram = "{drawer}/alpacalink"\nprotocols = ["alpacatest"]\narguments = \'"RAM:alpaca-links/{address}"\'\n'
make('v1', '1.1', '{ from = "x/alpacalink" }', url + own)
make('v2', '1.2', '{ from = "x/alpacalink" }', url.replace('"Alpaca Browser"\n', '"Alpaca Browser"\nprotocols = ["http"]\n'))
make('stops', '1.1', '{ from = "x/same" }, { from = "x/old" }')
make('takes', '1.1', '{ from = "x/same", replace = "always" }, { from = "x/old", replace = "always" }', '[[variable]]\nname = "alpacalinks"\nvalue = "1"\n', package='backups = true')      # the variable is outside the drawer, so there is an uninstaller

names = 'HTTP', 'HTTPS', 'WWW'
before = {p: both(p) for p in names}
defaults = {p: get(f'ENVARC:{URL}defaults/{p}.LH') for p in names}
if None in defaults.values(): sys.exit('there are no URL settings here')
try:
    script(f'Delete "{TO}" SYS:Alpaca ALL QUIET FORCE', f'Delete ENVARC:{URL}HTTP.LH ENV:{URL}HTTP.LH QUIET', f'MakeDir {AT}')     # as on a new Amiga
    devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('v1', 'v2', 'stops', 'takes')))
    line = b'ClientName="Alpaca Browser"   ClientPath="APPDIR:alpacalink"   CMDFORMAT="*"%s%%s*""\n\n'
    started = {p: before[p][0] or defaults[p] for p in names}; started['HTTP'] = defaults['HTTP']
    alpaca_run(f'{AT}/v1 TO "{TO}"')
    a, e = both('HTTP')
    check("without HTTP.LH, AmigaOS's own browsers are there too", a == defaults['HTTP'] + line % b'http://', a)
    check("ENV: has nothing else", e in (a, None), e)
    a, e = both('HTTPS')
    check('HTTPS too', a == started['HTTPS'] + line % b'https://' and e in (a, None), a)
    check('and WWW', both('WWW')[0] == started['WWW'] + line % b'http://www.')
    rec = get('SYS:Alpaca/records/org.alpaca.links')
    check('the record has all four', rec.count(b'link APPDIR:alpacalink\t') == 4 and b'\tAlpaca own\tALPACATEST\n' in rec, rec)
    script('Wait 3', 'Run >NIL: URLOpen alpacatest:it-works', 'Wait 2')
    check('AmigaOS starts it, from a drawer with a space', 'it-works' in run(f'List {AT} LFORMAT %n'))
    alpaca_run(f'{AT}/v1')
    check('installing again changes nothing', both('HTTP')[0] == defaults['HTTP'] + line % b'http://' and both('HTTPS')[0] == a)
    off = get(f'ENVARC:{URL}HTTP.LH').replace(b'ClientName="Alpaca', b';ClientName="Alpaca')
    put(f'ENVARC:{URL}HTTP.LH', off); put(f'ENV:{URL}HTTP.LH', off)
    alpaca_run(f'{AT}/v2')
    check('one that the user switched off stays off', both('HTTP') == (off, off))
    check('the update takes out the others', both('HTTPS')[0] == started['HTTPS'] and both('WWW')[0] == started['WWW'])
    check('a protocol that only we had is gone', both('ALPACATEST') == (None, None), both('ALPACATEST'))
    alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.links')
    check('uninstalling gives back the same settings', both('HTTP') == (defaults['HTTP'],) * 2)
    script(f'Delete ENVARC:{URL}HTTP.LH ENV:{URL}HTTP.LH QUIET', 'SetEnv ALPACA_TEST "fail 9"')
    alpaca_run(f'{AT}/v1 TO "{TO}"', 20)
    run('UnSetEnv ALPACA_TEST')
    check('after a failure they are as before', both('HTTP') == (None, None) and both('HTTPS')[0] == started['HTTPS'] and both('ALPACATEST')[0] is None)

    # a drawer that was installed in another way
    def older():
        script(f'Delete "{TO}" SYS:Alpaca ALL QUIET FORCE', f'MakeDir "{TO}"')
        for n, t in (('same', b'the same\n'), ('old', b'old contents\n'), ('mine', b'mine\n')): put(f'{TO}/{n}', t)
    def files(): return sorted(l for l in run(f'List "{TO}" LFORMAT "in %n"').splitlines() if l.startswith('in '))
    older()
    r = alpaca_run(f'{AT}/stops TO "{TO}"', 20)
    check('without "always" it stops', "doesn't belong to an earlier version" in r and get(f'{TO}/old') == b'old contents\n', r)
    run('SetEnv ALPACA_TEST "fail 5"')
    alpaca_run(f'{AT}/takes TO "{TO}"', 20)
    run('UnSetEnv ALPACA_TEST')
    check('after a failure everything is as it was', files() == ['in mine', 'in old', 'in same'] and get(f'{TO}/old') == b'old contents\n', files())
    alpaca_run(f'{AT}/takes TO "{TO}"')
    now = files(); copy = [f[3:] for f in now if f.startswith('in old.bak-')]
    check('with it, the changed file is replaced, and its copy kept', len(now) == 4 and len(copy) == 1 and get(f'{TO}/old') == b'new contents\n' and get(f'{TO}/{copy[0]}') == b'old contents\n', now)
    rec = get('SYS:Alpaca/records/org.alpaca.links')
    check('both belong to it, also the one that was the same', rec.count(b'\nfile ') == 2 and b' same\n' in rec, rec)
    run(f'Delete "{TO}/same" QUIET')
    check('so a missing one is noticed', 'Missing' in alpaca_run('SYS:Alpaca/Alpaca VERIFY org.alpaca.links', 20))
    alpaca_run(f'{AT}/takes REPAIR')
    alpaca_run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.links')
    check("uninstalling leaves the user's file and the copy", files() == sorted(['in mine', 'in ' + copy[0]]), files())
finally:
    for p in names: restore(p, before[p])
    script('UnSetEnv ALPACA_TEST', f'Delete {AT} "{TO}" SYS:Alpaca ALL QUIET FORCE', 'Delete ENVARC:AppDir/alpacalink ENV:AppDir/alpacalink QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
