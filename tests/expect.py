"""Compares every "rc 1, expected 2" in the output of a test script. Usage: expect.py <test script> <its output>"""
import re, sys
script, out = (open(f, encoding='latin-1').read() for f in sys.argv[1:])
got = re.findall(r'^(.*) rc (\d+), expected (\d+)\r?$', out, re.M)
want = len(re.findall(r'rc (?:\$RC|\d+), expected', script))
wrong = [g[0] for g in got if g[1] != g[2]]
print(f'{len(got)} of {want} checks ran, wrong: {", ".join(wrong) or "none"}')
sys.exit(bool(wrong) or len(got) != want)
