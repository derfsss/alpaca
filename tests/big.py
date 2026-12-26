"""Makes the parts of an installer over 2 GB, to be joined on the Amiga: head, chunk and tail.
Usage: big.py <folder> <runtime>. The package is one file of 2,348,810,240 bytes."""
import hashlib, os, random, struct, sys
d, rt = sys.argv[1:]; os.makedirs(d, exist_ok=True)
N, S = 140, 16 << 20
head = open(rt, 'rb').read(); chunk = random.Random(3).randbytes(S); sha = lambda b: hashlib.sha256(b).digest()
whole = hashlib.sha256()
for _ in range(N): whole.update(chunk)
text = lambda b: struct.pack('>H', len(b)) + b + b'\0'
ix = struct.pack('>Q', len(head)) + sha(head) + text(b'org.alpaca.big') + text(b'Big') + text(b'1.1') + text(b'Big') + struct.pack('>I', N)
for i in range(N): ix += struct.pack('>QIIB', len(head) + i * S, S, S, 0) + sha(chunk)
ix += struct.pack('>I', 1) + text(b'all') + text(b'All') + text(b'') + b'\3' + struct.pack('>III', 0, 0, 0)    # a component, no pages
ix += struct.pack('>I', 1) + text(b'big.bin') + text(b'') + bytes(2) + struct.pack('>QII', N * S, 2, 0) + whole.digest()
tail = ix + b'ALPACA01' + struct.pack('>QQQ', len(head), len(head) + N * S, len(ix)) + sha(ix) + b'ALPACEND'
for n, b in (('head', head), ('chunk', chunk), ('tail', tail)): open(os.path.join(d, n), 'wb').write(b)
