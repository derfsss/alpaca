"""Languages: catalogs, and the order of the languages that the user prefers.
Usage: language.py <folder> <locale.prefs of the test machine> <catalogs/Alpaca.cd>. Then run language.txt, see there."""
import os, re, struct, sys
d, prefs, cd = sys.argv[1:]
os.makedirs(d, exist_ok=True)
def put(n, b): open(os.path.join(d, n), 'wb').write(b)

ids = {t: int(i) for i, t in re.findall(r'^MSG_\w+ \((\d+)//\)\n(.*)$', open(cd, encoding='utf-8').read(), re.M)}
def catalog(name, language, charset, texts):
    chunk = lambda k, b: k + struct.pack('>I', len(b)) + b + b'\0' * (len(b) & 1)
    strings = b''
    for i, t in sorted((ids[k], v.encode(charset[1]) + b'\0') for k, v in texts.items()): strings += struct.pack('>II', i, len(t)) + t + b'\0' * (-len(t) % 4)
    put(name, chunk(b'FORM', b'CTLG' + chunk(b'FVER', b'$VER: Alpaca.catalog 1.0 (27.12.2026)\0') + chunk(b'LANG', language.encode() + b'\0')
                    + chunk(b'CSET', struct.pack('>I', charset[0]) + bytes(28)) + chunk(b'STRS', strings)))
NOTHING, WHOLE, BAD = 'Alpaca has installed nothing.', 'The installer is complete and undamaged.', 'Uninstalling %s %s'
catalog('dutch', 'dutch', (4, 'latin-1'), {NOTHING: 'NL niets \u00e9\u00e9n', WHOLE: 'NL compleet', BAD: 'NL lade: %s %n'})
catalog('polish', 'polish', (5, 'iso8859-2'), {NOTHING: 'PL \u017c\u00f3\u0142w'})          # another character set than the machine's
catalog('german', 'german', (106, 'utf-8'), {NOTHING: 'DE Katalog \u00fc'})                  # better than what is built in

old = open(prefs, 'rb').read()
at = old.index(b'LCLE') + 8 + 48                                 # struct LocalePrefs: 10 names of 30 bytes
def order(name, *languages):
    put(name, old[:at] + b''.join(l.encode().ljust(30, b'\0') for l in languages).ljust(300, b'\0') + old[at + 300:])
order('p-original', *[old[at + 30 * i:at + 30 * i + 30].split(b'\0')[0].decode() for i in range(10)])
order('p-gap', 'italian', 'italian_ISO-8859-15', 'german')       # AmigaOS leaves an empty place for the second one
order('p-british', 'english-british', 'german')
order('p-dutch', 'dutch', 'german')
order('p-german', 'german', 'dutch')
order('p-polish', 'italian', 'polish')
