"""Draws weather.png and drawer.png. Needs Pillow."""
import os
from PIL import Image, ImageDraw
here = os.path.dirname(os.path.abspath(__file__)); S = 8
def weather(d, k, x, y):
    p = lambda a, b, c, e: [(x + a * k) * S, (y + b * k) * S, (x + c * k) * S, (y + e * k) * S]
    d.ellipse(p(30, 6, 56, 32), fill=(250, 196, 40))
    for a in ((8, 28, 32, 52), (22, 20, 46, 46), (36, 30, 56, 52)): d.ellipse(p(*a), fill=(240, 244, 250))
    d.rectangle(p(20, 38, 46, 52), fill=(240, 244, 250))
def save(im, name): im.resize((64, 64), Image.LANCZOS).save(os.path.join(here, name), optimize=True)
im = Image.new('RGBA', (64 * S, 64 * S)); d = ImageDraw.Draw(im)
d.rounded_rectangle([2 * S, 2 * S, 62 * S, 62 * S], 8 * S, fill=(70, 130, 200), outline=(30, 70, 130), width=S); weather(d, 1, 0, 2); save(im, 'weather.png')
im = Image.new('RGBA', (64 * S, 64 * S)); d = ImageDraw.Draw(im)
d.rounded_rectangle([3 * S, 10 * S, 61 * S, 58 * S], 3 * S, fill=(110, 130, 160), outline=(50, 65, 90), width=S)
d.rectangle([10 * S, 16 * S, 54 * S, 44 * S], fill=(70, 130, 200)); weather(d, 0.5, 16, 15)
d.rounded_rectangle([24 * S, 48 * S, 40 * S, 53 * S], 2 * S, fill=(220, 225, 235)); save(im, 'drawer.png')
