"""The archive for AmiUpdate: unpacked and run as AmiUpdate does it, by its script AutoInstall in RAM:Unpacked.
Usage: amiupdate.py <folder> <alpaca.exe> <test runtime> <DevHub machine>

The machine has to be booked and running. SYS:Alpaca has to be empty."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:4]); machine = sys.argv[4]
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', machine, c)
def check(what, ok, more=''):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, '' if ok else more, flush=True)
def make(name, version, more='', output='amiupdate = true'):
    open(os.path.join(d, 'myprog'), 'w', newline='\n').write(f'Echo "program {version}"\n; $VER: myprog {version} (1.1.2026)\n')
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.amiupdate"
name = "My Update"
version = "{version}"
drawer = "My Update"
date = 2026-01-01
[output]
make = ["lha"]
{output}
[[component]]
id = "main"
name = "Main"
required = true
files = [{{ from = "myprog" }}]
[[component]]
id = "extra"
name = "Extra"
selected = false
files = [{{ from = "{name}.toml", to = "{{drawer}}/extra" }}]
{more}''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name + '.lha'), '--runtime', runtime], check=True, stdout=subprocess.DEVNULL)
    devhub('put', machine, f'{os.path.join(d, name)}.lha=RAM:{name}.lha')
def update(name):                                                           # its directory is where the archive is unpacked, and it gets the platform
    run('Delete RAM:Unpacked ALL FORCE QUIET'); run('MakeDir RAM:Unpacked'); run(f'LhA -q x RAM:{name}.lha RAM:Unpacked/')
    f = os.path.join(d, 'go'); open(f, 'w', newline='\n').write('FailAt 30\nCD RAM:Unpacked\nExecute AutoInstall AmigaOne\nEcho "result $RC"\n')
    devhub('put', machine, f + '=RAM:go')
    return run('Execute RAM:go')
def there(p): return 'object not found' not in run('List "' + p + '"').lower()
def version(at): return next((l.strip() for l in run(f'Type "{at}/myprog"').splitlines() if 'program ' in l), '')

if there('SYS:Alpaca/records'): sys.exit('Something is installed with Alpaca on this machine')
OLD = '[earlier]\nprogram = "myprog"\n'
make('v1', '1.1'); make('v2', '1.2'); make('v3', '1.3', OLD); make('lib', '1.4', '[[assign]]\nname = "ALPACATEST"\n')
r = update('v2')
check('not installed: it fails', 'result 20' in r and 'only updates' in r, r); check('and nothing is there', not there('SYS:Alpaca/records/org.alpaca.amiupdate') and not there('Work:My Update'))
run('MakeDir "Test:My Programs"')
update('v1'); r = run('"RAM:Unpacked/Install_My Update" TO "Test:My Programs/Up" COMPONENTS all')
check('version 1.1 is installed by hand', '1.1' in version('Test:My Programs/Up'), r)
run('Delete "Test:My Programs/Up/extra" FORCE')
r = update('v3')
check('updated', 'result 0' in r and '1.3' in version('Test:My Programs/Up'), r); check('with the same components', there('Test:My Programs/Up/extra'))
r = update('v2')
check('an older one is refused', 'result 20' in r and '1.3' in version('Test:My Programs/Up'), r)
r = update('v3'); check('the same again', 'result 0' in r, r)
r = update('lib'); check('without AutoInstall, AmiUpdate has nothing to run', not there('RAM:Unpacked/AutoInstall') and there('RAM:Unpacked/Install_My Update'))
run('SYS:Alpaca/Alpaca UNINSTALL org.alpaca.amiupdate'); run('Delete "Test:My Programs" SYS:Alpaca ALL FORCE QUIET')

run('MakeDir "SYS:Utilities/My Update"'); f = os.path.join(d, 'old'); open(f, 'w', newline='\n').write('Echo "program 1.0"\n; $VER: myprog 1.0 (1.1.2025)\n')
devhub('put', machine, f + '=SYS:Utilities/My Update/myprog')
r = update('v2'); check('installed without Alpaca, and not described: it fails', 'result 20' in r and '1.0' in version('SYS:Utilities/My Update'), r)
r = update('v3'); check('described, and found', 'result 0' in r and '1.3' in version('SYS:Utilities/My Update'), r)
run('Delete "SYS:Utilities/My Update" SYS:Alpaca ALL FORCE QUIET')
for at in ('SYS:Utilities/My Update', 'SYS:My Update'): run(f'MakeDir "{at}"'); devhub('put', machine, f + f'={at}/myprog')
r = update('v3'); check('found twice: it fails', 'result 20' in r and '1.0' in version('SYS:My Update') and '1.0' in version('SYS:Utilities/My Update'), r)
run('Delete "SYS:Utilities/My Update" "SYS:My Update" SYS:Alpaca RAM:Unpacked RAM:go RAM:v1.lha RAM:v2.lha RAM:v3.lha RAM:lib.lha ALL FORCE QUIET')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
