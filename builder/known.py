"""The texts of well-known licences, from the organisations that publish them. index.toml says where each is from, and when it was read.
Usage: known.py          read them all again and say what has changed. Nothing is written
       known.py write    take over what has changed. Look at the difference in git afterwards
A licence with "via" is a copy from there, because its publisher couldn't be reached. "write" compares it with the publisher's and takes that over.
Names after that, such as GPL-3.0 MIT, mean only these. With --from <folder>, a page that is there as <id>.src is not fetched again."""
import datetime, hashlib, html, os, re, sys, time, tomllib, urllib.request
from concurrent.futures import ThreadPoolExecutor
here = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'licences')
index = os.path.join(here, 'index.toml')
args = sys.argv[1:]
src = args.pop(args.index('--from') + 1) if '--from' in args else None
if '--from' in args: args.remove('--from')
write = args[:1] == ['write']
only = args[write:]

def text_of(page):
    """The licence out of a web page of opensource.org or zlib.net. The place for the year and the holder is @COPYRIGHT@."""
    if '<PRE>' in page:                                              # zlib.net: the comment at the start of zlib.h
        t = page[page.index("  This software is provided 'as-is'"):page.index('  Jean-loup Gailly        Mark')]
        return 'zlib License\n\nCopyright (C) @COPYRIGHT@\n\n' + re.sub(r'(?m)^  ', '', html.unescape(t)).strip() + '\n'
    t = page[page.index('SPDX short identifier'):]
    t = t[re.search(r'<p[^>]*>(?:\s*<[^>]+>)*\s*Copyright', t).start():]
    out = []
    for p in re.findall(r'(?s)<(?:p|li)\b[^>]*>(.*?)</(?:p|li)>', t):
        p = ' '.join(html.unescape(re.sub(r'<[^>]+>', ' ' if '<br' in p else '', p)).split())
        if p: out.append(p)
        if re.search('POSSIBILITY OF SUCH DAMAGE|OTHER DEALINGS IN THE SOFTWARE|PERFORMANCE OF THIS SOFTWARE', p): break
    else: raise ValueError('the page looks different now')
    out[0], n = re.subn(r'<YEAR> <(COPYRIGHT HOLDERS?|OWNER)>', '@COPYRIGHT@', out[0], flags=re.I)
    if n != 1: raise ValueError(f'no place for the holder: {out[0]}')
    return '\n\n'.join(p.translate({0x2018: "'", 0x2019: "'", 0x201c: '"', 0x201d: '"'}) for p in out) + '\n'

def get(l):
    kept = src and os.path.join(src, l['id'] + '.src')
    if kept and os.path.exists(kept): data, date = open(kept, 'rb').read(), open(kept + '.date').read().strip()
    else:
        for wait in (0, 30, 60):
            time.sleep(wait)
            try:
                with urllib.request.urlopen(l['url'], timeout=30) as r: data, date = r.read(), r.headers.get('Last-Modified') or ''
                break
            except OSError as e: problem = str(e)
        else: return l, None, problem
    if l.get('page'):
        try: data, date = text_of(data.decode('utf-8')).encode(), ''   # the date is that of the page, not of the licence
        except (ValueError, AttributeError) as e: return l, None, f'{type(e).__name__}: {e}'
    return l, data.replace(b'\r\n', b'\n'), date

text = open(index, encoding='utf-8').read()
bad, sites = 0, {}
for l in tomllib.loads(text)['licence']:
    if not only or l['id'] in only: sites.setdefault(l['url'].split('/')[2], []).append(l)
with ThreadPoolExecutor() as pool:                                   # one after the other from each site
    results = [r for rs in pool.map(lambda ls: [get(l) for l in ls], sites.values()) for r in rs]
for l, data, date in results:
    if data is None: print(f"{l['id']}: {date}"); bad += 1; continue
    file, sha = os.path.join(here, l['id'] + '.txt'), hashlib.sha256(data).hexdigest()
    if l['sha256'] == sha and os.path.exists(file) and l.get('via'):
        print(f"{l['id']}: the copy is the same as the publisher's text")
        if not write: continue
    elif l['sha256'] == sha and os.path.exists(file): print(f"{l['id']}: the same"); continue
    else: print(f"{l['id']}: {'CHANGED' if l['sha256'] else 'new'}, {len(data)} bytes")
    if not write: bad += 1; continue
    with open(file, 'wb') as f: f.write(data)
    day = datetime.datetime.strptime(date[5:16], '%d %b %Y').date().isoformat() if date else ''
    a = text.index(f'id = "{l["id"]}"')
    b = text.find('[[licence]]', a)
    if b < 0: b = len(text)
    part = text[a:b]
    for k, v in (('sha256', sha), ('read', datetime.date.today().isoformat()), ('changed', day)): part = re.sub(rf'(?m)^{k} = ".*"$', f'{k} = "{v}"', part)
    part = re.sub(r'(?m)^via = ".*"\n', '', part)
    text = text[:a] + part + text[b:]
if write:
    with open(index, 'w', encoding='utf-8', newline='\n') as f: f.write(text)
sys.exit(bad != 0)
