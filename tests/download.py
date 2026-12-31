"""Files that are missing and downloaded. This PC is the server, see server.py.
Usage: download.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running, and it has to be emulated: it reaches this PC as 10.0.2.2."""
import hashlib, os, shutil, struct, subprocess, sys, time
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(os.path.join(d, 'web'))
AT, HERE, LIBS = 'RAM:alpaca-download', 'Test:AlpacaDownload', 'SYS:Libs/alpaca-dl'
PORT = 8091 if machine[-1] != '2' else 8092
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--guard', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)

def crc16(b):
    c = 0
    for x in b:
        c ^= x
        for _ in range(8): c = c >> 1 ^ 0xA001 if c & 1 else c >> 1
    return c
def lha(files):
    out = b''
    for name, data in files:
        n = name.encode()
        h = b'-lh0-' + struct.pack('<IIIBB', len(data), len(data), 0x5C210000, 0x20, 0) + bytes([len(n)]) + n + struct.pack('<H', crc16(data))
        out += bytes([len(h), sum(h) & 255]) + h + data
    return out + b'\0'
def web(name, data): open(os.path.join(d, 'web', name), 'wb').write(data); return hashlib.sha256(data).hexdigest(), len(data)
NEW = b'\0$VER: x.library 2.24 (1.1.2026)\r\n\0' + bytes(range(256)) * 1500
FONT = b'a file that has no version\n' * 100
good = web('good.lha', lha([('Dl/Read.me', b'hello\n'), ('Dl/Libs/x.library', NEW), ('Dl/Other', b'x' * 5000)]))
font = web('plain.data', FONT)
big = web('big.lha', b'z' * (good[1] * 3))
older = web('older.lha', lha([('Dl/Libs/x.library', b'\0$VER: x.library 2.10 (1.1.2020)\r\n\0')]))

def make(name, path='good.lha', sha=good, file='Dl/Libs/x.library', port=PORT, plain=True, scheme='http', script='', more=''):
    open(os.path.join(d, 'prog'), 'w', newline='\n').write('Echo "prog"\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.download"
name = "Download"
version = "1.0"
drawer = "Download"
backups = true
date = 2026-01-01
[[language]]
code = "de"
[[component]]
id = "main"
name = "Main"
files = [{{ from = "prog" }}]
[[requires]]
library = "alpaca-dl/x.library"
version = "2.24"
later = true
{more}
download = {{ from = "{scheme}://10.0.2.2:{port}/{path}", sha256 = "{sha[0]}", size = {sha[1]}, file = "{file}" }}
''' + (f'''[[requires]]
file = "LIBS:alpaca-dl/plain.data"
later = true
download = {{ from = "http://10.0.2.2:{PORT}/moved/plain.data", sha256 = "{font[0]}", size = {font[1]} }}
''' if plain else '') + (f'[scripts]\nfile = "{name}.lua"\n' if script else ''))
    if script: open(os.path.join(d, name + '.lua'), 'w', newline='\n').write(script)
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)

BAD = {'gone': (dict(path='none.lha'), "doesn't have this file"), 'cut': (dict(path='cut/good.lha'), 'interrupted'),
       'other': (dict(sha=('0' * 64, good[1])), 'another file'), 'toobig': (dict(path='chunked/big.lha'), 'another file'),
       'closed': (dict(port=8097), "can't be reached"), 'loop': (dict(path='loop'), 'failed'),
       'notthere': (dict(file='Dl/Libs/y.library'), 'could not be unpacked'), 'older': (dict(path='older.lha', sha=older), 'older than the version')}
make('good'); make('optional', plain=False, more='optional = true'); make('exact', plain=False, script='''local file = "LIBS:alpaca-dl/x.library"
function start() alpaca.need("alpaca-dl/x.library", alpaca.exists(file) and alpaca.file_version(file) ~= "2.24") end
function plan() alpaca.no_backup(file) end
''')
make('slow', 'slow/good.lha', plain=False)
for n, (how, _) in BAD.items(): make(n, plain=False, **how)
def fresh(): run(f'Delete {HERE} {LIBS} SYS:Alpaca ALL QUIET FORCE'); run(f'MakeDir {HERE} {LIBS}')
def there(f): return 'exit code 0,' in run(f'List >NIL: {f}')
TO = f'TO {HERE}/Prog AGREE'                                  # AGREE: LIBS: is a special drawer
if 'org.' in run('List SYS:Alpaca/records LFORMAT "%n"'): sys.exit('Alpaca has records on this machine. Look at them first')
server = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'server.py'), os.path.join(d, 'web'), str(PORT)], stderr=subprocess.DEVNULL)
run(f'MakeDir {AT}'); devhub('put', machine, *(f'{os.path.join(d, n)}={AT}/{n}' for n in ('good', 'slow', 'exact', 'optional', *BAD)))
try:
    fresh(); r = run(f'{AT}/good {TO}')
    check('without DOWNLOAD it offers and stops', 'exit code 20,' in r and '10.0.2.2' in r and 'Add DOWNLOAD' in r, r)
    r = run(f'{AT}/good {TO} DRYRUN DOWNLOAD'); check('a dry run downloads nothing', 'exit code 0,' in r and 'Downloading' not in r, r)
    r = run(f'{AT}/good TO {HERE}/Prog DOWNLOAD'); check('without AGREE nothing is installed in LIBS:', 'exit code 20,' in r and 'Add AGREE' in r and not there(f'{LIBS}/x.library') and not there(f'{HERE}/Prog') and not there('RAM:Alpaca-downloads'), r)
    r = run(f'{AT}/good {TO} DOWNLOAD'); check('it downloads and installs', 'exit code 0,' in r and 'Installed.' in r and 'unfreed' not in r, r)
    devhub('get', machine, f'{LIBS}/x.library', d); devhub('get', machine, f'{LIBS}/plain.data', d)
    check('the file from the archive is right', open(os.path.join(d, 'x.library'), 'rb').read() == NEW)
    check('and the one without an archive, after a redirect', open(os.path.join(d, 'plain.data'), 'rb').read() == FONT)
    check('nothing is left of the download', not there('RAM:Alpaca-downloads'))
    r = run('Type SYS:Alpaca/records/org.alpaca.download'); check('the record has both', r.count('shared ') == 2, r)
    r = run(f'{AT}/good COMPONENTS all'); check('again: nothing is missing', 'exit code 0,' in r and 'Missing' not in r and "doesn't have" not in r, r)
    r = run('Type SYS:Alpaca/records/org.alpaca.download'); check('the record still has both', r.count('shared ') == 2, r)
    r = run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.download'); check('uninstalling says that they stay', r.count('Stays') == 2 and there(f'{LIBS}/x.library'), r)

    fresh(); run(f'Echo "*N$VER: x.library 1.5 (1.1.2001)" TO {LIBS}/x.library')
    r = run(f'{AT}/good {TO} DOWNLOAD'); f = run(f'List {LIBS} LFORMAT "%n"')
    check('an old version is kept as a backup', 'exit code 0,' in r and 'x.library.bak-' in f, r + f)
    r = run(f'{AT}/good LICENCES'); check('the licences of the downloader are shown', 'OpenSSL' in r and 'Daniel Stenberg' in r and 'Jean-loup' in r, r[-600:])

    fresh(); r = run(f'{AT}/optional {TO}')
    check('without an optional file it goes on, and says so', 'exit code 0,' in r and 'x.library' in r and 'needs these' not in r and there(f'{HERE}/Prog'), r)
    fresh(); r = run(f'{AT}/exact {TO}')
    check('the script says that it is not needed', 'exit code 0,' in r and 'Missing' not in r and not there(f'{LIBS}/x.library'), r)
    newer = f'Echo "*N$VER: x.library 3.7 (1.1.2026)" TO {LIBS}/x.library'
    fresh(); run(newer); r = run(f'{AT}/exact {TO}'); check('or that a newer one is wrong', 'exit code 20,' in r and 'Add DOWNLOAD' in r and '3.7' in run(f'Version {LIBS}/x.library FILE') + run(f'Type {LIBS}/x.library'), r)
    r = run(f'{AT}/exact {TO} LATER'); check('then LATER leaves it', 'exit code 0,' in r and '3.7' in run(f'Type {LIBS}/x.library'), r)
    fresh(); run(newer); r = run(f'{AT}/exact {TO} DOWNLOAD'); devhub('get', machine, f'{LIBS}/x.library', d); f = run(f'List {LIBS} LFORMAT "%n"')
    check('and DOWNLOAD replaces it, without a backup', 'exit code 0,' in r and open(os.path.join(d, 'x.library'), 'rb').read() == NEW and '.bak' not in f, r + f)

    for n, (_, word) in BAD.items():
        fresh(); r = run(f'{AT}/{n} {TO} DOWNLOAD')
        check(f'{n}: it says why', 'exit code 20,' in r and word in r and 'unfreed' not in r, r)
        check(f'{n}: nothing is left', not there('SYS:Alpaca') and not there(f'{HERE}/Prog') and not there(f'{LIBS}/x.library'))

    fresh(); r = devhub('run', '--no-wait', machine, f'{AT}/slow {TO} DOWNLOAD'); number = next(w.strip(':,.') for w in r.split() if w.strip(':,.').isdigit())
    time.sleep(6); t = time.time(); run(f'Break >NIL: `Status COMMAND={AT}/slow` C'); r = devhub('wait', number)
    check(f'Ctrl-C while it downloads ({time.time() - t:.0f} s)', 'Stopped' in r + devhub('output', number) and time.time() - t < 8, r)
    check('nothing is left', not there('SYS:Alpaca') and not there(f'{HERE}/Prog'))

    fresh(); run('SetEnv ALPACA_TEST "fail 4"'); r = run(f'{AT}/good {TO} DOWNLOAD'); run('UnSetEnv ALPACA_TEST')
    check('a failure afterwards leaves nothing', 'exit code 20,' in r and not there(f'{LIBS}/x.library') and not there('RAM:Alpaca-downloads'), r)
    fresh(); run(f'Echo "old" TO {LIBS}/plain.data'); bad = []; n = 1
    while n < 60:                                                # at every single step, until it gets through
        run(f'SetEnv ALPACA_TEST "fail {n}"'); r = run(f'{AT}/good {TO} DOWNLOAD QUIET')
        if 'exit code 0,' in r: break
        left = run(f'List {LIBS} {HERE} SYS:Alpaca ALL LFORMAT "%n"')
        if any(x in left for x in ('x.library', 'prog', 'records', '.bak')) or 'plain.data' not in left: bad.append((n, left))
        n += 1
    run('UnSetEnv ALPACA_TEST'); check(f'a failure at each of {n - 1} steps leaves nothing', n > 5 and not bad, bad)
    fresh(); run('SetEnv ALPACA_TEST "crash 6"'); r = run(f'{AT}/good {TO} DOWNLOAD'); run('UnSetEnv ALPACA_TEST')
    check('a crash leaves the download', there('RAM:Alpaca-downloads'), r)
    r = run('SYS:Alpaca/Alpaca INSTALLED'); r = run(f'{AT}/good {TO}')
    check('the next Alpaca undoes it and cleans up', 'Add DOWNLOAD' in r and not there('RAM:Alpaca-downloads') and not there(f'{LIBS}/x.library'), r)
finally:
    server.terminate()
    run('UnSetEnv ALPACA_TEST'); run(f'Delete {AT} {HERE} {LIBS} SYS:Alpaca ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
