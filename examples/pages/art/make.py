"""Draws banner.png and llama.png. Needs Pillow."""
import os
from PIL import Image, ImageDraw
here = os.path.dirname(os.path.abspath(__file__)); S = 4
def llama(d, x, y, k, colour):
    p = lambda *v: [(x + a * k, y + b * k) for a, b in v]
    d.polygon(p((2, 3), (3, 0), (4, 3), (5, 0), (6, 3), (9, 4), (9, 6), (6, 7), (6, 12), (18, 12), (20, 15), (19, 24), (17, 24), (16, 18),
                (8, 18), (7, 24), (5, 24), (4, 16), (2, 10)), fill=colour)
    d.ellipse([x + 5 * k, y + 3.8 * k, x + 6 * k, y + 4.8 * k], fill=(30, 30, 40))
def save(im, name): im.resize((im.width // S, im.height // S), Image.LANCZOS).save(os.path.join(here, name), optimize=True)
W, H = 660 * S, 72 * S
b = Image.new('RGBA', (W, H))
d = ImageDraw.Draw(b)
for i in range(W): t = i / W; d.line([(i, 0), (i, H)], fill=(int(36 + 190 * t), int(74 + 70 * t), int(128 - 50 * t), 255))
for i in range(5): llama(d, (300 + 70 * i) * S, (16 - i % 2 * 5) * S, 2.2 * S, (255, 250, 235, 90 + 40 * i))
save(b, 'banner.png')
p = Image.new('RGBA', (120 * S, 130 * S)); llama(ImageDraw.Draw(p), 8 * S, 6 * S, 4.8 * S, (184, 120, 60, 255)); save(p, 'llama.png')
