"""The window with files that are missing and downloaded. Run tests/download.py first: it makes the packages in <folder>.
Usage: download_window.py <machine> <folder> <folder for pictures> [<language>]"""
import os, subprocess, sys, time
machine, folder, pictures = sys.argv[1:4]; language = sys.argv[4] if len(sys.argv) > 4 else 'english'
hub = os.path.join(os.environ['LOCALAPPDATA'], 'DevHub', 'bin', 'devhub.exe')
os.makedirs(pictures, exist_ok=True)
wrong = 0
def devhub(*a): return subprocess.run([hub, *a], capture_output=True, text=True, encoding='utf-8', errors='replace').stdout
def run(c): return devhub('run', '--limit', '60', machine, c)
def full(c): r = subprocess.run([hub, 'run', '--limit', '60', machine, c], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace'); return r.stdout
def key(k): devhub('key', machine, k); time.sleep(1.5)
def picture(n): devhub('picture', machine, os.path.join(pictures, f'{language}-{n}.png'))
def check(what, ok):
    global wrong
    wrong += not ok
    print('ok   ' if ok else 'WRONG', what, flush=True)
german = language == 'deutsch'
DOWN, AGREE, NEXT, INSTALL, CLOSE = ('h', 'e', 'w', 'i', 's') if german else ('d', 'a', 'n', 'i', 'l')
PORT = 8091 if machine[-1] != '2' else 8092
server = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'server.py'), os.path.join(folder, 'web'), str(PORT)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
CLEAN = 'Delete Test:AlpacaDownload SYS:Libs/alpaca-dl SYS:Alpaca RAM:slow RAM:good RAM:gone ALL QUIET FORCE'
try:
    devhub('restart', machine); time.sleep(4)
    run(CLEAN); run('MakeDir Test:AlpacaDownload SYS:Libs/alpaca-dl')
    devhub('put', machine, *(f'{folder}/{n}=RAM:{n}' for n in ('good', 'slow', 'gone')))
    devhub('run', '--no-wait', machine, f'RAM:gone TO Test:AlpacaDownload/Prog WINDOW LANGUAGE {language}'); devhub('wait-window', machine, 'Download', '--limit', '30'); time.sleep(2)
    key(DOWN); time.sleep(3); picture('1-gone'); key('return'); key('esc'); time.sleep(1)
    check('after an error the window goes on, and closes', 'RAM:gone' not in run('Status'))
    devhub('run', '--no-wait', machine, f'RAM:slow TO Test:AlpacaDownload/Prog WINDOW LANGUAGE {language}'); devhub('wait-window', machine, 'Download', '--limit', '30'); time.sleep(2)
    key(DOWN); time.sleep(3); picture('2-downloading'); key('esc'); time.sleep(2); picture('3-cancelled')
    check('Cancel only stops the download', 'RAM:slow' in run('Status'))
    key('esc'); time.sleep(1); check('and then closes it', 'RAM:slow' not in run('Status'))
    check('nothing is left', 'exit code 0,' not in full('List >NIL: RAM:Alpaca-downloads'))
    devhub('run', '--no-wait', machine, f'RAM:good TO Test:AlpacaDownload/Prog WINDOW LANGUAGE {language}'); devhub('wait-window', machine, 'Download', '--limit', '30'); time.sleep(2)
    picture('4-missing'); key(DOWN); time.sleep(5); picture('5-downloaded')
    key(NEXT); picture('6-drawer'); key(NEXT); time.sleep(1); picture('7-ready')
    key(INSTALL); time.sleep(1); picture('8-special'); key(AGREE); time.sleep(5); picture('9-finished')
    check('it is installed', 'exit code 0,' in full('List >NIL: SYS:Libs/alpaca-dl/x.library') and 'exit code 0,' in full('List >NIL: Test:AlpacaDownload/Prog/prog'))
    key(CLOSE); time.sleep(1); check('the window closes', 'RAM:good' not in run('Status'))
finally:
    server.terminate(); run(CLEAN)
print('all right' if not wrong else f'{wrong} wrong'); sys.exit(wrong != 0)
