"""Draws installer.png and uninstall.png, the icons Alpaca brings. Needs Pillow."""
import os
from PIL import Image, ImageDraw
here = os.path.dirname(os.path.abspath(__file__)); S = 8
def box(d):
    p = lambda *v: [(x * S, y * S) for x, y in v]
    d.polygon(p((8, 28), (32, 36), (32, 60), (8, 51)), fill=(196, 140, 78))       # left side
    d.polygon(p((56, 28), (32, 36), (32, 60), (56, 51)), fill=(164, 110, 56))     # right side
    d.polygon(p((8, 28), (32, 20), (56, 28), (32, 36)), fill=(92, 60, 30))        # open top
    d.polygon(p((8, 28), (32, 36), (27, 42), (2, 34)), fill=(222, 170, 104))      # flaps
    d.polygon(p((56, 28), (32, 36), (37, 42), (62, 34)), fill=(206, 150, 86))
def arrow(d, tip, end, colour, line):
    k = 1 if tip > end else -1
    s = [(27, end), (37, end), (37, tip - 9 * k), (44, tip - 9 * k), (32, tip), (20, tip - 9 * k), (27, tip - 9 * k)]
    d.polygon([(x * S, y * S) for x, y in s], fill=colour, outline=line, width=S)
def save(im, name): im.resize((64, 64), Image.LANCZOS).save(os.path.join(here, name), optimize=True)
for name, tip, end, colour, line in (('installer.png', 31, 3, (70, 160, 80), (30, 90, 40)), ('uninstall.png', 2, 29, (208, 72, 56), (120, 30, 20))):
    im = Image.new('RGBA', (64 * S, 64 * S)); d = ImageDraw.Draw(im); box(d); arrow(d, tip, end, colour, line); save(im, name)
