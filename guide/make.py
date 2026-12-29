"""Makes the user guide of Alpaca Studio in both forms from one text: Markdown, and AmigaGuide for MultiView.
Usage: make.py <folder> [<version>]    The folder gets AlpacaStudio.guide and Guide/ with the .md files and the pictures.
The parts about alpaca.toml and scripts come from README.md and docs/SCRIPTS.md. A link that leads nowhere or a missing picture is an error."""
import os, re, shutil, sys, textwrap
HERE = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.dirname(HERE)
CREDIT = "A program that creates installers for AmigaOS 4, by Richard Gibbs with help from Claude, Anthropic's AI agent."
WIDE = 74
def read(p): return open(os.path.join(REPO, p), encoding='utf-8').read().replace('\r\n', '\n')
def fail(t): sys.exit('FAILED: ' + t)
def anchor(t): return re.sub(r'[^\w\- ]', '', re.sub(r'[`*]', '', t).lower()).strip().replace(' ', '-')

def sources():
    """The three texts, with links that work beside each other in the drawer Guide."""
    def links(s):
        s = re.sub(r'\]\(docs/SCRIPTS\.md', '](Scripts.md', s); s = re.sub(r'\]\(examples/', '](../Examples/', s)
        return re.sub(r'\[([^\]]+)\]\((?!https?:|#|\{|Scripts\.md|\.\./Examples/)[^)]*\)', r'\1', s)
    m = re.search(r'## Using alpaca\n(.*?)\n## With a window\n', read('README.md'), re.S)
    if not m: fail('README.md has other parts now')
    settings = ('# The settings file\n\nAlpaca Studio writes the settings of your package into the file `alpaca.toml`. This part is for people who want to edit that file, or work in the Shell. '
        'You don\'t need it to use Alpaca Studio.\n' + links(m[1]).replace('On Windows, in a folder', 'In a drawer').replace('folder', 'drawer').rstrip() + '\n')
    guide = read('guide/AlpacaStudio.md').replace('](../README.md#using-alpaca)', '](Settings.md)').replace('](../docs/SCRIPTS.md)', '](Scripts.md)')
    # The archive for AmigaOS has no Windows version, so its guide doesn't speak of one. On GitHub it does.
    guide, n = re.subn(r'The guide shows Alpaca Studio on AmigaOS 4\. The Windows version[^\n]*\n\n', '', guide)
    if n != 1: fail('the paragraph about Windows is another one now')
    if CREDIT not in guide: fail('the line about who made it is another one now')
    return {'AlpacaStudio.md': re.sub(r'(?m)^(!\[[^\]]*\]\()pictures/', r'\1Pictures/', guide), 'Settings.md': settings, 'Scripts.md': links(read('docs/SCRIPTS.md')).replace('see `[[convert]]` in the README', 'see [Settings with new names](Settings.md#settings-with-new-names)').replace('folder', 'drawer')}

# ---- AmigaGuide ----
def esc(s): return s.replace('\\', '\\\\').replace('@', '\\@')
class Guide:
    """Nodes from the headings. In the guide itself ## begins one, in the other two also ###."""
    def __init__(self, texts):
        self.texts, self.nodes, self.where = texts, [], {}
        for f, t in texts.items():
            code = False; node = None
            for line in t.split('\n'):
                if line.startswith('```'): code = not code
                h = None if code else re.match(r'(#+) (.*)', line)
                if h:
                    level, title = len(h[1]), h[2]
                    if level == 1 or level == 2 or (level == 3 and f != 'AlpacaStudio.md'):
                        node = {'name': 'MAIN' if not self.nodes else f'N{len(self.nodes)}', 'title': re.sub(r'[`*]', '', title), 'level': level, 'file': f, 'lines': []}
                        self.nodes.append(node)
                        if level == 1: self.where[f] = node['name']
                    else: node['lines'].append(line)
                    a = anchor(title)
                    if a in [k[1] for k in self.where if isinstance(k, tuple) and k[0] == f]: fail(f'{f}: two headings "{title}"')
                    self.where[f, a] = node['name']
                else: node['lines'].append(line)
    def target(self, f, to):
        name, _, a = to.partition('#'); key = (name or f, a) if a else (name or f)
        if key not in self.where: fail(f'{f}: the link to "{to}" leads nowhere')
        return self.where[key]
    def inline(self, f, s):
        """The words with their look: a list of (text, begin, end). Text is what is seen."""
        out, pos = [], 0
        for m in re.finditer(r'`([^`]+)`|\*\*(.+?)\*\*|(?<!\*)\*([^*\s][^*]*)\*(?!\*)|!?\[([^\]]*)\]\(([^)\s]*)\)', s):
            out += [(w, '', '') for w in re.findall(r'\s+|\S+', s[pos:m.start()])]; pos = m.end()
            if m[1]: out.append((m[1], '@{fg highlight}', '@{fg text}'))
            elif m[2]:
                # Bold text can hold other things, but here only its words count.
                out += [(w, '@{b}', '@{ub}') if w.strip() else (w, '', '') for w in re.findall(r'\s+|\S+', re.sub(r'`|\[([^\]]*)\]\([^)]*\)', r'\1', m[2]))]
            elif m[3]: out += [(w, '@{i}', '@{ui}') if w.strip() else (w, '', '') for w in re.findall(r'\s+|\S+', m[3])]
            elif m[5].startswith('http'): out += [(w, '', '') for w in re.findall(r'\s+|\S+', m[4] + ('' if m[4] in m[5] else f' ({m[5]})'))]
            elif m[5].startswith('../Examples/'): out.append(('Examples/' + m[5].split('/')[2], '', ''))
            else: out.append((m[4].replace('`', ''), 'LINK', self.target(f, m[5])))
        return out + [(w, '', '') for w in re.findall(r'\s+|\S+', s[pos:])]
    def wrap(self, f, s, first='', later=''):
        lines, line, wide, gap = [], esc(first), len(first), False
        begin = True
        # What belongs together without a space must not be parted.
        groups = []
        for t in self.inline(f, s):
            if t[0].isspace(): groups.append(None)
            elif groups and groups[-1] is not None: groups[-1].append(t)
            else: groups.append([t])
        for g in groups:
            if g is None: gap = not begin; continue
            n = sum(len(t[0]) + (2 if t[1] == 'LINK' else 0) for t in g)
            if not begin and wide + gap + n > WIDE: lines.append(line); line, wide, gap = esc(later), len(later), False
            line += ' ' * gap; wide += gap + n; gap = begin = False
            for t, a, b in g: line += f'@{{" {t} " link {b}}}' if a == 'LINK' else a + esc(t) + b
        return lines + [line]
    def table(self, f, rows):
        seen = lambda c: ''.join(t[0] for t in self.inline(f, c))
        w = max(len(seen(r[0])) for r in rows[1:])
        out = []
        if w <= 26:
            for r in rows[1:]: out += self.wrap(f, ' '.join(r[1:]), '', ' ' * (w + 4)) if False else self.row(f, r, w)
        else:
            for r in rows[1:]: out += self.wrap(f, r[0], '  ', '    ') + self.wrap(f, ' - '.join(c for c in r[1:] if c), '      ', '      ')
        return out
    def row(self, f, r, w):
        first = self.wrap(f, r[0])[0]; n = len(''.join(t[0] for t in self.inline(f, r[0])))
        rest = self.wrap(f, ' - '.join(c for c in r[1:] if c), ' ' * (w + 4), ' ' * (w + 4))
        return ['  ' + first + ' ' * (w + 2 - n) + rest[0][w + 4:]] + rest[1:]
    def body(self, node):
        f, out, para, rows, code = node['file'], [], [], [], False
        def flush():
            nonlocal para, rows
            if para:
                m = re.match(r'(\s*)([-*]|\d+\.) +(.*)', para[0])
                t = ' '.join(x.strip() for x in para[1:])
                if m: d = len(m[1]) + 1; out.extend(self.wrap(f, (m[3] + ' ' + t).strip(), ' ' * d + m[2] + ' ', ' ' * (d + len(m[2]) + 1)))
                else: out.extend(self.wrap(f, ' '.join(x.strip() for x in para)))
                para = []
            if rows: out.extend(self.table(f, rows)); rows = []
        # A comment that goes on in the next line belongs together.
        for l in re.sub(r'\n {20,}(?:#|--) ', ' ', '\n'.join(node['lines'])).split('\n'):
            if l.startswith('```'): flush(); code = not code; continue
            if code or (l.startswith('    ') and not para):
                flush()
                if code:
                    # Examples can be copied, so a line stays whole. Only its comment can go above it.
                    m = len(l) > 78 and re.match(r'(\s*)(\S.*?)\s+(#|--) (.*)', l)
                    if m: out.extend(esc('    ' + x) for x in textwrap.wrap(m[4], 74, initial_indent=m[1] + m[3] + ' ', subsequent_indent=m[1] + m[3] + ' ', break_on_hyphens=False) + [m[1] + m[2]])
                    else: out.append(esc('    ' + l).rstrip())
                    continue
                t = l
                while len(t) > 90: cut = t.rfind(' ', 20, 90); cut = cut if cut > 0 else 90; out.append(esc(t[:cut])); t = '        ' + t[cut:].lstrip()
                out.append(esc(t)); continue
            m = re.match(r'!\[([^\]]*)\]\((?:Pictures/)?(\w+\.png)\)$', l)
            if m: flush(); out.append(f'  @{{" Show the picture: {m[1]} " link "Guide/Pictures/{m[2]}/main"}}'); continue
            if h := re.match(r'#+ (.*)', l): flush(); out += ['', '@{b}' + esc(re.sub(r'[`*]', '', h[1])) + '@{ub}']; continue
            if l.startswith('|'):
                if para: flush()
                c = [x.strip().replace('\\|', '|') for x in re.split(r'(?<!\\)\|', l)[1:-1]]
                if not all(re.fullmatch(r':?-+:?', x) for x in c): rows.append(c)
                continue
            if not l.strip(): flush(); out.append(''); continue
            if rows: flush()
            if re.match(r'\s*([-*]|\d+\.) ', l): flush()
            para.append(l)
        flush()
        return out
    def text(self, version):
        l = ['@database AlpacaStudio.guide', f'@$VER: AlpacaStudio.guide {version}', '@author Richard Gibbs', '@(c) 2026 Richard Gibbs', '@width 80', '']
        for i, n in enumerate(self.nodes):
            l.append(f'@node {n["name"]} "{n["title"].replace(chr(34), chr(39))}"')
            if i: l.append(f'@toc {"MAIN" if n["level"] == 1 or n["file"] == "AlpacaStudio.md" else self.where[n["file"]]}')
            if i: l.append(f'@prev {self.nodes[i - 1]["name"]}')
            if i + 1 < len(self.nodes): l.append(f'@next {self.nodes[i + 1]["name"]}')
            l += ['', f'@{{b}}{esc(n["title"])}@{{ub}}', '']; b = self.body(n)
            while b and not b[0]: b.pop(0)
            l += b
            below = []
            if n['level'] == 1:
                below = [x for x in self.nodes if x['file'] == n['file'] and x['level'] > 1]
                if not i: below += [x for x in self.nodes[1:] if x['level'] == 1]
            if below: l += ['', '@{b}Contents@{ub}', ''] + ['  ' * (x['level'] - 1 if x['level'] > 1 and x['file'] != 'AlpacaStudio.md' else 1) + f'@{{" {x["title"]} " link {x["name"]}}}' for x in below]
            l += ['', '@endnode', '']
        out = re.sub(r'\n{3,}', '\n\n', '\n'.join(l)).replace('@{ub} @{b}', ' ') + '\n'
        for c in sorted(set(out)):
            if ord(c) > 255: fail(f'the guide has the character {c!r}, which AmigaOS\'s fonts don\'t have')
        return out

def make(to, version):
    texts = sources(); os.makedirs(to + '/Guide/Pictures', exist_ok=True)
    g = Guide(texts).text(version)
    for f, t in texts.items():
        for p in re.findall(r'\]\(Pictures/(\w+\.png)\)', t):
            if not os.path.exists(f'{HERE}/pictures/{p}'): fail(f'the picture {p} is missing')
            shutil.copy2(f'{HERE}/pictures/{p}', to + '/Guide/Pictures')
        open(f'{to}/Guide/{f}', 'w', encoding='utf-8', newline='\n').write(t)
    open(to + '/AlpacaStudio.guide', 'wb').write(g.encode('latin-1'))
if __name__ == '__main__': make(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else '1.1 (1.1.2027)')
