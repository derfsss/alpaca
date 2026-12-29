"""Builds what is given to others, from a clean tree, into releases/<version>: alpaca.exe and AlpacaStudio.exe, and with --amiga also
amiga/alpaca and amiga/AlpacaStudio (in WSL, see amiga/README.md). The runtime has to be built before: see README.md.

    release.py [--amiga] [--studio-target <folder>]

Messages about a crash name source files, and so the user name of this computer. Other letters go in its place, as many."""
import datetime, os, re, shutil, subprocess, sys
root = os.path.dirname(os.path.abspath(__file__)); os.chdir(root)
def run(*c, **k): return subprocess.run(c, check=True, **k)
def out(*c): return run(*c, stdout=subprocess.PIPE, text=True).stdout.strip()
if out('git', 'status', '--porcelain'): sys.exit('There are changes that are not committed')
version = '1.' + out('git', 'rev-list', '--count', 'HEAD')
date = datetime.date.fromisoformat(out('git', 'log', '-1', '--format=%cs')).strftime('%d.%m.%Y').lstrip('0').replace('.0', '.')
to = os.path.join('releases', version); os.makedirs(to, exist_ok=True)
target = os.path.abspath(sys.argv[sys.argv.index('--studio-target') + 1]) if '--studio-target' in sys.argv else os.path.join(root, 'target')
jobs = [subprocess.Popen(['cargo', 'build', '--offline', '--release', '-p', 'alpaca']),
        subprocess.Popen(['cargo', 'build', '--offline', '--release', '-p', 'alpaca-studio', '--target-dir', target])]
if '--amiga' in sys.argv:
    wsl = lambda p: '/mnt/' + p[0].lower() + os.path.abspath(p)[2:].replace('\\', '/')
    os.makedirs(to + '/amiga', exist_ok=True)
    jobs.append(subprocess.Popen(['wsl', '-d', 'Ubuntu', '--', 'env', 'ALPACA_VERSION=' + version, 'ALPACA_DATE=' + date, 'CRATES=' + wsl(os.path.expanduser('~/.cargo')),
        'bash', wsl(root + '/amiga/build.sh'), wsl(os.path.abspath(to + '/amiga'))], stdout=subprocess.DEVNULL))
if any([j.wait() for j in jobs]): sys.exit('FAILED')
name = os.path.basename(os.path.expanduser('~')).encode()
for d, f in ((os.path.join(root, 'target'), 'alpaca.exe'), (target, 'AlpacaStudio.exe')):
    b = open(os.path.join(d, 'release', f), 'rb').read()
    b, n = re.subn(rb'(?i)((?:users|home)[\\/]+)' + re.escape(name) + rb'(?=[\\/])', lambda m: m[1] + b'x' * len(name), b)
    if name in b: sys.exit(f'FAILED: {f} still has the user name in it')
    open(os.path.join(to, f), 'wb').write(b); print(f, version, len(b), 'bytes,', n, 'names replaced')
if '--amiga' in sys.argv:
    os.path.exists(to + '/amiga/probe') and os.unlink(to + '/amiga/probe')
    for f in ('alpaca', 'AlpacaStudio'):
        v = re.search(rb'\$VER: ([\w]+ [\d.]+ \([\d.]+\))', open(f'{to}/amiga/{f}', 'rb').read())
        if not v or version.encode() not in v[1]: sys.exit(f'FAILED: {f} is {v and v[1]}')
        print('amiga/' + v[1].decode())
run(os.path.join(to, 'alpaca.exe'), 'templates', stdout=subprocess.DEVNULL)
