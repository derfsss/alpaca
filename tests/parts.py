"""Makes a program and two packs that go into its drawer. Usage: parts.py <folder> <alpaca.exe>. The installers go to Test:p, see parts.txt."""
import os, shutil, subprocess, sys
d, alpaca = map(os.path.abspath, sys.argv[1:])
runtime = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'build', 'runtime', 'alpaca-runtime-test')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
def make(name, ident, version, files, more, output=''):
    for f, to in files: open(os.path.join(d, f), 'w', newline='\n').write(f'{f} {version}\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.parts.{ident}"
name = "Parts {ident}"
version = "{version}"
drawer = "Parts"
date = 2026-01-01
{more}
[[component]]
id = "main"
name = "Main"
required = true
files = [ {', '.join('{ from = "%s", to = "%s" }' % f for f in files)} ]
''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True)
program = [('launcher', '{drawer}'), ('readme', '{drawer}')]
drawers = '[[drawer]]\npath = "{drawer}/roms"\n[[drawer]]\npath = "{drawer}/games"\n[[settings]]\npath = "{drawer}/user"\n[[leftover]]\npath = "ENVARC:alpacatest-none"\n'   # something outside the drawer, so that there is an uninstaller
part = '[part_of]\nid = "org.alpaca.parts.game"\nname = "Parts game"\nfile = "launcher"\n[output]\nname = "Parts-%s"\n'
make('game', 'game', '2.7.0', program, drawers)
make('game2', 'game', '2.7.1', program, drawers)
make('one', 'one', '2.7.0', [('a', '{drawer}/games'), ('readme-one', '{drawer}')], part % 'one')
make('two', 'two', '2.7.0', [('b', '{drawer}/games'), ('readme-two', '{drawer}')], part % 'two')
