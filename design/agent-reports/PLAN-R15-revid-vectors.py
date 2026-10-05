"""Reference implementation of plan §3b's revision id, and its vectors.

Plan: design/IMPLEMENTATION_PLAN_mr_gui_v1.md §3b (UI brainstorm ruling 2026-10-05
04:55Z, with its addendums and the R16, R17 and R18 rulings). H0 uses this until A7 lands.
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

def ecc_read(raw):
    """The boot ROM's ECC read of one row, as §3b models it (pending H0's datasheet check).
    Returns (data, state): state is 'clean', 'repaired' (BRP-inverted or single-bit
    corrected: the precheck refuses) or 'uncorrectable' (unreadable: condemned (iii))."""
    state = 'clean'
    if raw >> 22 == 3:                       # bit-repair by polarity: invert the row
        raw ^= 0xffffff; state = 'repaired'
    elif raw >> 22:                          # one of bits 23:22 set: not a clean encoding
        state = 'repaired'
    w = raw & 0x3fffff
    if ecc(w & 0xffff) == w:
        return w & 0xffff, state
    fixes = [w ^ (1 << b) for b in range(22) if ecc((w ^ (1 << b)) & 0xffff) == w ^ (1 << b)]
    if len(fixes) == 1:                      # single-bit error, corrected
        return fixes[0] & 0xffff, 'repaired'
    return None, 'uncorrectable'

def revid(rom_ver, rows):
    """rows: address -> raw 24-bit value (absent = 0).
    Returns (preimage, id, status), status one of:
    'unreadable' - a row the boot ROM reads (usb_device.c) is uncorrectable: precheck
                   condemned (iii), no id (CHIPID-only form); this wins (R18-M1);
    'refused'    - a walked row lands on a row with a fixed bit, is not a clean ECC
                   encoding, or is uncorrectable but never read by the boot ROM:
                   Refused: revision unknown, permanent, id computed and noted;
    'ok'."""
    r = lambda a: rows.get(a, 0) if a <= 0xfff else 0
    state = {}
    def d16(a):                               # the walk reads a row as the boot ROM's ECC read
        if a > 0xfff:
            return 0
        v, st = ecc_read(r(a)); state[a] = st
        return v if v is not None else 0      # an uncorrectable row counts as 0 for the walk
    a0, a1, a2 = r(0x059), r(0x05a), r(0x05b)
    ubf = (a0 & a1) | (a1 & a2) | (a2 & a0)       # per-bit majority, as the boot ROM
    ext, bv, boot = set(), b"", set()             # boot: rows the boot ROM itself reads
    addr = 0
    if ubf & 0x400000:                            # WHITE_LABEL_ADDR_VALID (L1758-1761)
        addr = d16(0x05c); boot.add(0x05c)
    if (ubf & 0x400000) and addr:                 # address 0 = no white label (L1116)
        ext |= {addr + i for i in range(16)}
        boot |= {addr + i for i in range(16) if ubf & (1 << i)}      # valid entries (L1118)
        for i in STRDEF:
            d = d16(addr + i)
            n, uni, off = d & 0x7f, d & 0x80, d >> 8
            rows_i = {addr + off + k for k in range(n if uni else (n + 1) // 2)}
            ext |= rows_i
            if ubf & (1 << i) and d not in (0x0000, 0xffff):        # strings it uses (L1144)
                boot |= rows_i
        d = d16(addr + 11)                        # SCSI_INQUIRY_VERSION
        if (ubf & 0x800) and not (d & 0x80):
            n, off = d & 0x7f, d >> 8
            bs = b"".join(bytes([d16(addr + off + k) & 0xff, d16(addr + off + k) >> 8])
                          for k in range((n + 1) // 2))
            bv = bs[:n].decode('latin-1').encode('utf-8')
    ext = {a for a in ext if a <= 0xfff}
    boot = {a for a in boot if a <= 0xfff}
    for a in ext:                             # every white-label row is a walked row
        d16(a)
    addrs = sorted(set(MASK) | RAW | (ext - NOREV))
    out = lp(TAG) + lp(("A%d" % rom_ver).encode()) + lp(bv)
    for a in addrs:
        v = r(a) & MASK[a] if a in MASK else r(a)
        out += a.to_bytes(2, 'big') + v.to_bytes(3, 'big')
    if any(state.get(a) == 'uncorrectable' for a in boot):
        return None, None, 'unreadable'
    refused = bool(ext & FIXEDROWS) or any(st != 'clean' for st in state.values())
    return out, hashlib.sha256(out).digest()[:8], 'refused' if refused else 'ok'

def show(name, rom, rows):
    out, h, st = revid(rom, rows)
    if out is None:
        print("==", name, "UNREADABLE (no id)")
        return
    print("==", name, "len", len(out), "id", h.hex(), "REFUSED" if st == 'refused' else "")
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
V10 = dict(V3); V10[0x05a] = 0; V10[0x05b] = 0   # one copy set, two clear: valid bit clear
V11 = dict(V3); V11[0x05c] = E(0x100) ^ 0xffffff  # BRP-inverted address row, reads 0x0100
V12 = dict(V3); V12[0x10b] = E(0x1301) ^ 0x1     # single-bit error, corrected to 0x1301
V13 = dict(V3); V13[0x10b] = E(0x1301) ^ 0x3     # two-bit error: uncorrectable
V14 = {0x059: 0x400018, 0x05a: 0x400018, 0x05b: 0x400018, 0x05c: E(0x048),
       0x04b: 0x000003, 0x04c: 0x000003, 0x04d: 0x000003}  # structure over BOOT_FLAGS1
V15 = dict(V3); V15[0x10d] = 0x000003            # unused definition 13, uncorrectable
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
    show("V10 V3 with USB_BOOT_FLAGS set in one copy only", 4, V10)
    show("V11 V3 with USB_WHITE_LABEL_ADDR BRP-inverted", 4, V11)
    show("V12 V3 with a single-bit error in definition 11", 4, V12)
    show("V13 V3 with a two-bit error in definition 11", 4, V13)
    show("V14 A4 structure over BOOT_FLAGS1, entries 3 and 4 valid", 4, V14)
    show("V15 V3 with unused definition 13 uncorrectable", 4, V15)
    print("ecc(0x0c00)=%06x V7 FLASH_DEVINFO=%06x" % (E(0x0c00), V7[0x054]))
    print("V11 0x05c=%06x V12 0x10b=%06x V13 0x10b=%06x" % (V11[0x05c], V12[0x10b], V13[0x10b]))
