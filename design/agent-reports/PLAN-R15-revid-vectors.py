"""Reference implementation of plan §3b's revision id, and its vectors.

Plan: design/IMPLEMENTATION_PLAN_mr_gui_v1.md §3b (UI brainstorm ruling 2026-10-05
04:55Z, with its addendum and the R16 rulings). H0 uses this until A7 lands.
Run: python3 design/agent-reports/PLAN-R15-revid-vectors.py
"""
import hashlib
TAG = b"refugium-revision-id-v1"
# Non-ECC rows with a fixed bit: address -> mask of revision bits (union over §3b's table)
MASK = {}
for a in range(0x040, 0x048): MASK[a] = 0xfffffe                         # CRIT1 (bit 0 fixed)
for a in range(0x048, 0x04b): MASK[a] = 0xffffff & ~((1 << 13) | (1 << 14))  # BOOT_FLAGS0
for a in range(0x04b, 0x04e): MASK[a] = 0xffffff & ~0x00000f & ~0x000f00     # BOOT_FLAGS1
# Rows emitted as their full raw 24 bits (every bit a revision bit), ECC rows included
RAW = set(range(0x038, 0x040)) | {0x054} | set(range(0x059, 0x05d))
NOREV = set(range(0x080, 0x0c0)) | set(range(0xf80, 0x1000))   # boot keys, page locks
FIXEDROWS = set(MASK) | NOREV        # every row with a fixed bit (all rows provisioning writes)
STRDEF = [4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15]

def lp(b):
    return len(b).to_bytes(2, 'big') + b

def ecc(x):
    """picotool 2.3.1 otp_calculate_ecc: 16 data bits -> 22-bit row (parity at 21:16)."""
    par = lambda v: bin(v).count('1') & 1
    p0 = par(x & 0b1010110101011011); p1 = par(x & 0b0011011001101101)
    p2 = par(x & 0b1100011110001110); p3 = par(x & 0b0000011111110000)
    p4 = par(x & 0b1111100000000000)
    p5 = par(x) ^ p0 ^ p1 ^ p2 ^ p3 ^ p4
    return x | ((p0 | p1 << 1 | p2 << 2 | p3 << 3 | p4 << 4 | p5 << 5) << 16)

def revid(rom_ver, rows):
    """rows: address -> raw 24-bit value (absent = 0).
    Returns (preimage, id, refused): refused is True when the white-label structure or a
    string it reaches lands on a row with a fixed bit (precheck: Refused: revision unknown)."""
    r = lambda a: rows.get(a, 0) if a <= 0xfff else 0
    ubf = r(0x059) | r(0x05a) | r(0x05b)          # a valid bit counts if any copy has it
    ext, bv = set(), b""
    if ubf & 0x400000:                            # WHITE_LABEL_ADDR_VALID
        addr = r(0x05c) & 0xffff                  # the walk reads raw bits 15:0
        ext |= {addr + i for i in range(16)}
        for i in STRDEF:
            d = r(addr + i) & 0xffff
            n, uni, off = d & 0x7f, d & 0x80, d >> 8
            ext |= {addr + off + k for k in range(n if uni else (n + 1) // 2)}
        d = r(addr + 11) & 0xffff                 # SCSI_INQUIRY_VERSION
        if (ubf & 0x800) and not (d & 0x80):
            n, off = d & 0x7f, d >> 8
            bs = b"".join(bytes([r(addr + off + k) & 0xff, (r(addr + off + k) >> 8) & 0xff])
                          for k in range((n + 1) // 2))
            bv = bs[:n].decode('latin-1').encode('utf-8')
    ext = {a for a in ext if a <= 0xfff}
    refused = bool(ext & FIXEDROWS)
    addrs = sorted(set(MASK) | RAW | (ext - NOREV))
    out = lp(TAG) + lp(("A%d" % rom_ver).encode()) + lp(bv)
    for a in addrs:
        v = r(a) & MASK[a] if a in MASK else r(a)
        out += a.to_bytes(2, 'big') + v.to_bytes(3, 'big')
    return out, hashlib.sha256(out).digest()[:8], refused

def show(name, rom, rows):
    out, h, ref = revid(rom, rows)
    print("==", name, "len", len(out), "id", h.hex(), "REFUSED" if ref else "")
    hx = out.hex()
    for i in range(0, len(hx), 64):
        print("   ", hx[i:i + 64])

E = ecc
V1 = {}
V2 = {0x048: 1 << 13, 0x049: 1 << 13, 0x04a: 1 << 13, 0x04b: 0x3, 0x04c: 0x3, 0x04d: 0x3}
wl = {0x059: 0x400e00, 0x05a: 0x400e00, 0x05b: 0x400e00, 0x05c: E(0x100), 0x054: E(0x0c00),
      0x109: E(0x1002), 0x10a: E(0x1104), 0x10b: E(0x1301),
      0x110: E(0x4853), 0x111: E(0x4853), 0x112: E(0x4949), 0x113: E(0x0035)}
V3 = dict(wl)
V4 = dict(wl); V4[0x10b] = E(0x1381)
V5 = {0x059: 0x400000, 0x05a: 0x400000, 0x05b: 0x400000, 0x05c: E(0xffa)}
V7 = dict(wl); V7[0x054] = 0xc00000 | (E(0x0c00 ^ 0xffff) ^ 0x3fffff)   # BRP-flipped
V8 = {0x059: 0x400800, 0x05a: 0x400800, 0x05b: 0x400800, 0x05c: E(0x010),
      0x01b: E(0x1001), 0x020: E(0x0035)}
V9 = {0x059: 0x400000, 0x05a: 0x400000, 0x05b: 0x400000, 0x05c: E(0x088)}
if __name__ == "__main__":
    show("V1 A4 all zero", 4, V1)
    show("V2 A4 fixed bits set", 4, V2)
    show("V3 A4 white label", 4, V3)
    show("V4 A4 unicode version", 4, V4)
    show("V5 A4 struct on page locks and past 0xfff", 4, V5)
    show("V6 A2 all zero", 2, V1)
    show("V7 V3 with FLASH_DEVINFO BRP-flipped", 4, V7)
    show("V8 A4 struct below 0x038", 4, V8)
    show("V9 A4 struct on boot-key rows", 4, V9)
    print("ecc(0x0c00)=%06x V7 FLASH_DEVINFO=%06x" % (E(0x0c00), V7[0x054]))
