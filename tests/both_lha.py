"""An .lha for the tests: lha([(name, bytes), ...])."""
import struct
def lha(files):
    """An archive without compression, with names in ISO 8859-1."""
    out = b''
    for name, data in files:
        crc = 0
        for b in data:
            crc ^= b
            for _ in range(8): crc = crc >> 1 ^ (0xa001 if crc & 1 else 0)
        n = name.encode('latin-1')
        h = b'-lh0-' + struct.pack('<IIIBBB', len(data), len(data), 0x5c210000, 0x20, 0, len(n)) + n + struct.pack('<H', crc)
        out += bytes([len(h), sum(h) & 255]) + h + data
    return out + b'\0'
