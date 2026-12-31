"""Installs examples/weather through its window in German, and uninstalls it with its Uninstall icon.
Usage: window.py <machine> <installer> [<folder for pictures>]

It needs a DevHub machine that you have booked, with a 1920x1080 Workbench and the volume Test:. The machine is started
again first, because the screen blanker can stop the mouse and keys, and windows left open are in the way.
What counts is what is on the disk afterwards. The pictures are for looking at the texts."""
import os, subprocess, sys, time
machine, installer = sys.argv[1:3]
pictures = sys.argv[3] if len(sys.argv) > 3 else None
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
wrong = 0

def devhub(*a):
    return subprocess.run([hub, *a], capture_output=True, text=True, encoding='utf-8', errors='replace').stdout
def run(command): return devhub('run', machine, command)
def key(*keys):
    for k in keys: devhub('key', machine, k); time.sleep(1)
def click(x, y, count=1): devhub('click', machine, str(x), str(y), '--count', str(count)); time.sleep(1)
def picture(name):
    if pictures: devhub('picture', machine, os.path.join(pictures, name + '.png'))
def check(what, ok):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what)
def soon(command, text, there=True):
    for _ in range(15):
        if (text in run(command)) == there: return True
        time.sleep(1)
    return False

started = subprocess.run([hub, 'restart', machine], capture_output=True, text=True)
if 'ready' not in started.stdout: sys.exit('The machine did not start again: ' + started.stdout + started.stderr)
time.sleep(5)
run('Delete Test:win ALL QUIET FORCE'); run('MakeDir Test:win')
check('the machine is clean', 'org.alpaca' not in run('List SYS:Alpaca ALL') and 'object not found' in run('List Test:win/WeatherWindow'))
devhub('put', machine, installer + '=Test:win/weather')
devhub('run', '--no-wait', machine, 'Test:win/weather LANGUAGE deutsch')
check('the window opens', 'Weather Window' in devhub('wait-window', machine, 'Weather Window', '--limit', '30'))
time.sleep(2); picture('1-welcome')
key('w', 'w'); picture('2-empty-field')                          # a town has to be given
key('return'); click(1100, 352); devhub('type', machine, 'Bath'); key('return'); click(777, 421); picture('3-form')
key('w'); click(1235, 330); time.sleep(1)                        # Choose
for _ in range(12): devhub('key', machine, 'backspace')
devhub('type', machine, 'Test:win'); key('return'); click(527, 863); picture('4-drawer')
key('w'); picture('5-ready')
check('nothing is changed before Install', 'object not found' in run('List Test:win/WeatherWindow'))
key('i'); picture('5b-special')                                  # its assign needs a line in S:User-Startup
check('it asks before it changes something in S:', 'object not found' in run('List Test:win/WeatherWindow'))
key('return')                                                    # I agree, on the page with the special drawers
check('the program is installed', soon('List SYS:Alpaca/records', 'org.alpaca.example.weather'))
time.sleep(1); picture('6-finished')
check('the answer is in the file', 'TOWN=Bath' in run('Type Test:win/WeatherWindow/settings'))
check('it starts with the Amiga', 'org.alpaca.example.weather' in run('Search SYS:S/User-Startup org.alpaca'))
key('s')
check('the window closes', soon('Status', 'win/weather', False))
devhub('run', '--no-wait', machine, 'C:WBRun Test:win/WeatherWindow'); time.sleep(3)
click(123, 119, 2)
check('the Uninstall icon opens Alpaca', soon('Status', 'SYS:Alpaca/Alpaca'))
time.sleep(2); picture('7-uninstall')
click(960, 658)                                                  # Remove them too
picture('7b-sure')
click(700, 583)                                                  # Remove them
check('the program is removed', soon('List SYS:Alpaca/records', 'org.alpaca.example.weather', False))
time.sleep(2); picture('8-uninstalled'); key('return')
check('Alpaca ends', soon('Status', 'SYS:Alpaca/Alpaca', False))
check('its drawer is gone, though its window was open', 'object not found' in run('List Test:win/WeatherWindow'))
check('the startup line is gone', 'org.alpaca' not in run('Search SYS:S/User-Startup org.alpaca'))
check('nothing is left of Alpaca', soon('List SYS:Alpaca', 'object not found'))
run('Delete Test:win ALL QUIET FORCE')
print('all right' if not wrong else f'{wrong} wrong')
sys.exit(wrong != 0)
