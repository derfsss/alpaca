"""Which Amiga is it? The restart that it needs, and alpaca.is() in scripts. Other Amigas are pretended, with ALPACA_MACHINE "type family vector".
Usage: machine.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, re, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d); wrong = 0
AT, TO = 'RAM:alpaca-machine', 'RAM:alpaca-machine/Out'
# As expansion/expansion.h and exec/exectags.h have them.
AMIGAS = {'a1222': ('11 8 0', 'a1222 spe'), 'x5000': ('9 7 0', 'x5000'), 'x5000/40': ('10 7 0', 'x5000'), 'x1000': ('6 5 1', 'x1000 altivec'), 'sam460': ('7 4 0', 'sam460'), 'sam440': ('4 4 0', 'sam440'),
          'pegasos2 G4': ('5 3 1', 'pegasos2 altivec'), 'pegasos2 G3': ('5 2 0', 'pegasos2'), 'amigaone G4': ('3 3 1', 'amigaone altivec'), 'unknown': ('0 0 0', '')}
WORDS = 'altivec spe a1222 x5000 x1000 sam460 sam440 pegasos2 amigaone'.split()
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok; print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def pretend(name): run(f'SetEnv ALPACA_MACHINE "{AMIGAS[name][0]}"')
def make(name, package='', more=''):
    p = f'{d}/{name}.toml'
    open(p, 'w', newline='\n').write(f'[package]\nid = "org.alpaca.machine"\nname = "Machine"\nversion = "1.0"\ndrawer = "Out"\ndate = 2026-01-01\n{package}\n[[component]]\nid = "main"\nname = "Main"\nrequired = true\nfiles = [{{ from = "file" }}]\n{more}')
    r = subprocess.run([alpaca, 'build', p, '-o', f'{d}/{name}', '--runtime', runtime], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if r.returncode: sys.exit(r.stdout)
    devhub('put', machine, f'{d}/{name}={AT}/{name}')
if 'exit code 0,' in run('List >NIL: SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine')
open(d + '/file', 'w').write('x'); lua = ', '.join(f'"{w}"' for w in WORDS)
open(d + '/say.lua', 'w', newline='\n').write(f'function check()\n  local t = ""\n  for _, w in ipairs({{{lua}}}) do if alpaca.is(w) then t = t .. " " .. w end end\n  alpaca.say("is:" .. t .. ".")\nend\n')
open(d + '/bad.lua', 'w', newline='\n').write('function check() alpaca.is("amiga500") end\n')
make('warm', 'restart = "warm"'); make('cold', 'restart = "cold"'); make('none'); make('say', '', '[scripts]\nfile = "say.lua"\n'); make('bad', '', '[scripts]\nfile = "bad.lua"\n')

r = run(f'{AT}/say TO {TO} DRYRUN'); print('     this machine:', (re.findall(r'is:(.*)\.', r) or ['?'])[0])
for name, (_, want) in AMIGAS.items():
    pretend(name); r = run(f'{AT}/say TO {TO} DRYRUN'); got = (re.findall(r'is:(.*)\.', r) or ['?'])[0].split(); check(f'{name}: {want or "nothing special"}', sorted(got) == sorted(want.split()), r)
r = run(f'{AT}/bad TO {TO} DRYRUN'); check('a word that is not there is an error', 'exit code 20' in r and 'amiga500' in r, r)
for name in 'x5000', 'a1222', 'unknown':
    pretend(name); kind = 'cold' if name == 'a1222' else 'warm'
    r = run(f'{AT}/warm TO {TO} DRYRUN'); check(f'{name}: a warm restart is {kind}', ('needs a cold restart' in r) == (kind == 'cold') and 'restart' in r, r)
    r = run(f'{AT}/warm TO {TO} DRYRUN QUIET RESULT {AT}/result'); r = run(f'Type {AT}/result'); check('the result file says so too', re.search(rf'(?m)^\s*restart[= ]\s*{kind}', r), r)
    r = run(f'{AT}/warm TO {TO} RESTART'); check('and is done so', f'test: {kind} restart' in r, r); run(f'Delete {TO} SYS:Alpaca ALL FORCE QUIET')
    r = run(f'{AT}/none TO {TO} RESTART'); check('and none if none is needed', 'exit code 0,' in r and 'test: ' not in r, r); run(f'Delete {TO} SYS:Alpaca ALL FORCE QUIET')
pretend('x5000'); r = run(f'{AT}/cold TO {TO} RESTART'); check('x5000: cold stays cold', 'test: cold restart' in r, r)
run('UnSetEnv ALPACA_MACHINE'); run(f'Delete {AT} SYS:Alpaca ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
