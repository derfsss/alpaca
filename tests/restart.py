"""Makes packages for the test of the restart. Usage: restart.py <folder> <alpaca.exe>. The folder goes to Test:q, see restart.txt."""
import os, shutil, subprocess, sys
d, alpaca = map(os.path.abspath, sys.argv[1:])
build = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'build', 'runtime')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
shutil.copy(os.path.join(build, 'uselib'), d)
for v in '123': shutil.copy(os.path.join(build, 'restartlib' + v), os.path.join(d, 'lib' + v))
def make(name, version, files, more='', ident='', script='', runtime='alpaca-runtime-test'):
    open(os.path.join(d, 'data-' + name), 'w', newline='\n').write(f'{name} $VER: data {version} (1.1.2026)\n')
    if script: open(os.path.join(d, name + '.lua'), 'w', newline='\n').write(script); script = f'[scripts]\nfile = "{name}.lua"\n'
    p = os.path.join(d, name + '.toml')
    files = ', '.join('{ from = "%s", to = "%s"%s }' % (f[0], f[1], (f[2] if '=' in f[2] else f', restart = "{f[2]}"') if len(f) > 2 else '') for f in [('data-' + name, '{drawer}')] + files)
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.restart{ident}"
name = "Restart"
version = "{version}"
drawer = "Restart"
date = 2026-01-01
{more}
{script}
[[component]]
id = "main"
name = "Main"
required = true
files = [ {files} ]
[[leftover]]
path = "ENVARC:alpacatest-none"
''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', os.path.join(build, runtime)], check=True)
for v in '123':
    os.makedirs(os.path.join(d, 'l' + v)); shutil.copy(os.path.join(d, 'lib' + v), os.path.join(d, 'l' + v, 'alpacatest.library'))
    make('v' + v, v + '.1', [(f'l{v}/alpacatest.library', 'LIBS:')])
os.makedirs(d + '/l2b'); open(d + '/l2b/alpacatest.library', 'wb').write(open(d + '/lib2', 'rb').read() + b'other')      # the same version, for example for another processor
make('v2b', '2.1', [('l2b/alpacatest.library', 'LIBS:', ', replace = "always"')])
def data(name, version):                                         # the same file name in each version
    os.makedirs(os.path.join(d, name), exist_ok=True)
    open(os.path.join(d, name, 'alpacatest'), 'w', newline='\n').write(f'$VER: alpacatest {version} (1.1.2026)\n')
    return name + '/alpacatest'
one, two = data('d1', '1.1'), data('d2', '2.1')
make('k1', '1.1', [(one, 'SYS:Kickstart')], ident='.k')
make('knone', '1.1', [(one, 'SYS:Kickstart', 'none')], ident='.k')
make('m1', '1.1', [(one, 'DEVS:Monitors')], ident='.m')
make('m2', '2.1', [(two, 'DEVS:Monitors')], ident='.m')
make('f1', '1.1', [(one, '{drawer}', 'cold')], ident='.f')
make('p1', '1.1', [], 'restart = "warm"', ident='.p')
make('s1', '1.1', [], ident='.s', script='function plan() alpaca.restart("cold") end\n')
make('sbad', '1.1', [], ident='.s', script='function plan() alpaca.restart("hot") end\n')
make('real-warm', '1.1', [], 'restart = "warm"', ident='.r', runtime='alpaca-runtime')
make('real-cold', '1.1', [], 'restart = "cold"', ident='.r', runtime='alpaca-runtime')
