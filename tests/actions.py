"""Makes packages that change the system. Usage: actions.py <folder> <alpaca.exe>. Then run actions.txt and script.txt with the folder in Test:a."""
import os, shutil, subprocess, sys
d, alpaca = map(os.path.abspath, sys.argv[1:])
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
open(os.path.join(d, 'legal.md'), 'w').write('**Actions** is a trademark of nobody.\n')
def make(name, version, text, lib='1.0', ident='actions'):
    s = os.path.join(d, 'src-' + name); os.makedirs(s)
    open(os.path.join(s, 'prog'), 'w', newline='\n').write(name + '\n')
    open(os.path.join(s, 'y.library'), 'wb').write(b'x' * 65530 + b'\0$VER: y.library ' + lib.encode() + b' (1.1.2026)\0')   # crosses a piece
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.{ident}"
name = "Actions"
version = "{version}"
drawer = "Actions"
date = 2026-01-01
{text}
[[component]]
id = "main"
name = "Main"
required = true
files = [ {{ from = "src-{name}/prog" }}, {{ from = "src-{name}/y.library", to = "LIBS:alpacatest" }} ]
[[component]]
id = "extra"
name = "Extra"
selected = false
files = [ {{ from = "src-{name}/prog", to = "{{drawer}}/extra" }} ]
''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name)], check=True)
one = '''[[requires]]
library = "dos.library"
version = "50.0"
[[requires]]
memory = 16
[[assign]]
name = "ALPACT"
[[assign]]
name = "ALPEXTRA"
path = "{drawer}/extra"
component = "extra"
[[startup]]
line = "Echo >NIL: alpaca-actions {drawer}"
[[variable]]
name = "alpacatest/mode"
value = "first {drawer}"
[[run]]
command = 'Copy "{drawer}/prog" T:alpaca-ran'
'''
make('one', '1.1', one)
make('two', '2.1', one.replace('first', 'second').replace('alpaca-actions', 'alpaca-newer'), '1.10')     # 1.10 is newer than 1.9
make('three', '3.1', '', '1.9')
make('nolib', '1.1', '[[requires]]\nlibrary = "nosuch.library"\n', ident='other')
make('later', '1.1', '''[[requires]]
library = "nosuch.library"
version = "2.5"
later = true
note = "in [x.lha](https://example.org/x.lha)"
[[requires]]
library = "dos.library"
version = "999.1"
later = true
[[requires]]
library = "dos.library"
version = "50.1"
later = true
[[requires]]
file = "C:NoSuchCommand"
later = true
[[requires]]
file = "C:Copy"
later = true
[[page]]
type = "progress"
file = "legal.md"
''', ident='other')
make('oldlib', '1.1', '[[requires]]\nlibrary = "dos.library"\nversion = "999.1"\n', ident='other')
make('nomem', '1.1', '[[requires]]\nmemory = 999999\n', ident='other')
# For script.txt: the example, and a script that goes wrong only when it runs.
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'examples', 'weather', 'alpaca.toml')
subprocess.run([alpaca, 'build', root, '-o', os.path.join(d, 'weather')], check=True)
open(os.path.join(d, 'mistake.lua'), 'w').write('function plan()\n  local t = nil\n  t.x = 1\nend\n')
make('mistake', '1.1', '[scripts]\nfile = "mistake.lua"\n', ident='other')
