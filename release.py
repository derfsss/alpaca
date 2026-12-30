"""Builds what is given to others, from a clean tree, into releases/<version>: alpaca.exe and AlpacaStudio.exe, and with --amiga also
amiga/alpaca and amiga/AlpacaStudio (in WSL, see amiga/README.md). AlpacaStudio-Windows.zip has the two for Windows with the guide and
the examples. The runtime has to be built before: see README.md.

    release.py [--amiga] [--studio-target <folder>]

Messages about a crash name source files, and so folders of this computer. Other letters go in their place, as many."""
import datetime, os, re, shutil, subprocess, sys, tempfile, zipfile
root = os.path.dirname(os.path.abspath(__file__)); os.chdir(root)
def run(*c, **k): return subprocess.run(c, check=True, **k)
def out(*c): return run(*c, stdout=subprocess.PIPE, text=True).stdout.strip()
if out('git', 'status', '--porcelain'): sys.exit('There are changes that are not committed')
version = '1.' + out('git', 'rev-list', '--count', 'HEAD')
date = datetime.date.fromisoformat(out('git', 'log', '-1', '--format=%cs')).strftime('%d.%m.%Y').lstrip('0').replace('.0', '.')
to = os.path.join('releases', version); os.makedirs(to, exist_ok=True)
# Every program is told its version. Left to itself, one counts a file that is changed during the build as a new version.
os.environ.update(ALPACA_VERSION=version, ALPACA_DATE=date); commit = out('git', 'rev-parse', 'HEAD')
target = os.path.abspath(sys.argv[sys.argv.index('--studio-target') + 1]) if '--studio-target' in sys.argv else os.path.join(root, 'target')
jobs = [subprocess.Popen(['cargo', 'build', '--offline', '--release', '-p', 'alpaca']),
        subprocess.Popen(['cargo', 'build', '--offline', '--release', '-p', 'alpaca-studio', '--target-dir', target])]
if '--amiga' in sys.argv:
    wsl = lambda p: '/mnt/' + p[0].lower() + os.path.abspath(p)[2:].replace('\\', '/')
    os.makedirs(to + '/amiga', exist_ok=True)
    jobs.append(subprocess.Popen(['wsl', '-d', 'Ubuntu', '--', 'env', 'ALPACA_VERSION=' + version, 'ALPACA_DATE=' + date, 'CRATES=' + wsl(os.path.expanduser('~/.cargo')),
        'bash', wsl(root + '/amiga/build.sh'), wsl(os.path.abspath(to + '/amiga'))], stdout=subprocess.DEVNULL))
if any([j.wait() for j in jobs]): sys.exit('FAILED')
if out('git', 'status', '--porcelain') or out('git', 'rev-parse', 'HEAD') != commit: sys.exit('FAILED: the source was changed during the build')
name = os.path.basename(os.path.expanduser('~')).encode()
for d, f in ((os.path.join(root, 'target'), 'alpaca.exe'), (target, 'AlpacaStudio.exe')):
    b = open(os.path.join(d, 'release', f), 'rb').read()
    b, n = re.subn(rb'(?i)[a-z]:[\\/]+(?:users|msys64[\\/]+home)[\\/]+' + re.escape(name) + rb'(?=[\\/])', lambda m: re.sub(rb'[^\\/]', b'x', m[0]), b)
    if name in b or re.search(rb'(?i)[a-z]:[\\/]+(users|msys64)[\\/]', b): sys.exit(f'FAILED: {f} still names folders of this computer')
    if b'vcruntime' in b.lower(): sys.exit(f'FAILED: {f} needs vcruntime140.dll, which not every PC has')
    open(os.path.join(to, f), 'wb').write(b); print(f, version, len(b), 'bytes,', n, 'names replaced')
if '--amiga' in sys.argv:
    os.path.exists(to + '/amiga/probe') and os.unlink(to + '/amiga/probe')
    for f in ('alpaca', 'AlpacaStudio'):
        v = re.search(rb'\$VER: ([\w]+ [\d.]+ \([\d.]+\))', open(f'{to}/amiga/{f}', 'rb').read())
        if not v or version.encode() not in v[1]: sys.exit(f'FAILED: {f} is {v and v[1]}')
        print('amiga/' + v[1].decode())
run(os.path.join(to, 'alpaca.exe'), 'templates', stdout=subprocess.DEVNULL)
if (v := out(os.path.join(to, 'alpaca.exe'), '--version')) != f'alpaca {version} ({date})': sys.exit(f'FAILED: alpaca.exe is {v}')
if version.encode() not in open(to + '/AlpacaStudio.exe', 'rb').read(): sys.exit(f'FAILED: AlpacaStudio.exe is not {version}')

README = f'''Alpaca Studio {version} for Windows
A program that creates installers for AmigaOS 4, by Richard Gibbs with help from Claude, Anthropic's AI agent.

Alpaca Studio creates installers for AmigaOS 4 software. Choose your files, design the pages, and build one file that your users can
double-click to install your program, and to remove it later.

To start it, unpack all files into a folder of your choice, and double-click AlpacaStudio.exe. It needs Windows 10 or newer (64-bit)
and nothing else. Windows may warn you that it doesn't know the program, because the program has no digital signature. Choose
"More info", and then "Run anyway".

New to Alpaca Studio? Read Guide\\AlpacaStudio.md. It shows how to build your first installer in a few steps. The files are Markdown:
any text editor shows them, and https://github.com/derfsss/alpaca/blob/main/guide/AlpacaStudio.md shows the guide with its pictures.

AlpacaStudio.exe     The program
alpaca.exe           The same without a window, for the command line
Guide                The guide
Examples             Two finished packages to look at and try
LICENSE              The licence of Alpaca Studio (MIT)
LICENCES-*.txt       Other software in the two programs, with its licences

To remove it, delete the folder.

Alpaca Studio is free. If you would like to send a gift, please use
paypal.me/derfsss

Thank you.
'''
with tempfile.TemporaryDirectory() as t, zipfile.ZipFile(os.path.join(to, 'AlpacaStudio-Windows.zip'), 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    run(sys.executable, '-I', 'guide/make.py', t, f'{version} ({date})')
    l = [('AlpacaStudio.exe', to + '/AlpacaStudio.exe'), ('alpaca.exe', to + '/alpaca.exe'), ('LICENSE', 'LICENSE'), ('LICENCES-STUDIO.txt', 'LICENCES-STUDIO.txt'), ('LICENCES-BUILDER.txt', 'LICENCES-BUILDER.txt')]
    l += [(os.path.relpath(os.path.join(d, f), t), os.path.join(d, f)) for d, _, n in os.walk(t + '/Guide') for f in n]
    l += [(f.replace('examples/', 'Examples/', 1), f) for f in out('git', 'ls-files', 'examples/pages', 'examples/weather').splitlines()]
    day = tuple(datetime.date.fromisoformat(out('git', 'log', '-1', '--format=%cs')).timetuple()[:3]) + (0, 0, 0)
    for name, data in sorted([(n.replace(os.sep, '/'), open(f, 'rb').read()) for n, f in l] + [('ReadMe.txt', README.replace('\n', '\r\n').encode())]):
        i = zipfile.ZipInfo('AlpacaStudio/' + name, day); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16
        z.writestr(i, data)
print('AlpacaStudio-Windows.zip', os.path.getsize(os.path.join(to, 'AlpacaStudio-Windows.zip')), 'bytes')
