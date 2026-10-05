"""Reference implementation of plan §3b's revision id, and its vectors.

Plan: design/IMPLEMENTATION_PLAN_mr_gui_v1.md §3b (UI brainstorm ruling 2026-10-05
04:55Z, with its addendums and the R16 to R20 and R32 rulings, as simplified by the UI
brainstorm ruling 2026-10-05 06:30Z: slot 0's key hash and the page locks of pages
provisioning never writes are revision rows; at the precheck every white-label anomaly
is one refusal; and 06:55Z item C: an unreadable row outside the walk is refused when
its page's lock differs from retail; 07:00Z item 1: the retail lock values are a
fixture, 0 a placeholder pending H0; 07:10Z item 4: the same split for an unreadable
fixed row; 07:15Z: an unreadable lock row condemns; 07:15Z and 07:20Z: §3b's set, whose
outside rows are compared with the reference, and the full-dump hash; 07:25Z: a lock's
retail value is the one recorded for the board's own revision id (item (a)), the
dump-hash encoding confirmed (item (b)), an unreadable lock row condemns whatever its
page's lock (item (c)); R24-N4: an unreadable walked lock row condemns, V26; 07:50Z: a
board with no id compares its locks with any recorded revision; 08:05Z item 1:
ROLLBACK_REQUIRED, BOOT_FLAGS0 bit 11, is a fixed bit, masked out of the id, V27). H0
uses this until A7 lands.
Run: python3 -B design/agent-reports/PLAN-R15-revid-vectors.py
"""
import hashlib
TAG = b"refugium-revision-id-v1"
# Non-ECC rows with a fixed bit: address -> mask of revision bits (union over §3b's table)
MASK = {}
for a in range(0x040, 0x048): MASK[a] = 0xfffffe                         # CRIT1 (bit 0 fixed)
for a in range(0x048, 0x04b): MASK[a] = 0xffffff & ~((1 << 11) | (1 << 13) | (1 << 14))  # BOOT_FLAGS0
# (bit 11, ROLLBACK_REQUIRED, fixed since UI brainstorm ruling 2026-10-05 08:05Z item 1: 0xff97ff)
for a in range(0x04b, 0x04e): MASK[a] = 0xffffff & ~0x00000f & ~0x000f00     # BOOT_FLAGS1
# Rows emitted as their full raw 24 bits (every bit a revision bit), ECC rows included:
# CRIT0, FLASH_DEVINFO, USB_BOOT_FLAGS, USB_WHITE_LABEL_ADDR, slot 0's key hash (06:30Z)
# and the page locks of every page provisioning does not write (06:30Z: all but 1 and 2)
LOCKED_BY_PROVISIONING = {1, 2}       # S4's page-lock step (§3a, the runbook's values)
LOCKW = {0xf80 + 2 * p + k for p in LOCKED_BY_PROVISIONING for k in (0, 1)}
RAW = (set(range(0x038, 0x040)) | {0x054} | set(range(0x059, 0x05d))
       | set(range(0x080, 0x090)) | (set(range(0xf80, 0x1000)) - LOCKW))
NOREV = set(range(0x090, 0x0c0)) | LOCKW   # key slots 1 to 3, provisioning's page locks
LOCKROWS = set(range(0xf80, 0x1000))  # every page's LOCK0 and LOCK1 (pages 1 and 2's included)
# Test fixture (07:25Z item (a), replacing 07:00Z item 1's "some recorded revision"
# reading; R23-M1): lock row -> its value in the record of the board's own revision id
# in the running release's reference data (S3); a lock holds its retail value when it
# equals it. The fixture is one recorded id's lock rows, every value 0, a placeholder
# pending H0 (pages 1 and 2's LOCK1, inferred 0x040404 in §3b's table, included; page
# 0's write lock, a fixed bit that must be found set, 07:25Z item 1, is clear here, so a
# real precheck finds that fault first, P6). A board with no id (V19, V20, V22) has no
# own record; for it alone a lock holds its retail value if it equals that lock row's
# value in any recorded revision (UI brainstorm ruling 2026-10-05 07:50Z, the no-id case
# only); with one recorded id that gives the same value. A7's vectors keep this fixture when
# H0's values arrive, so no vector changes status; S4 passes the board's own record's.
RETAIL_LOCK = {l: 0 for l in LOCKROWS}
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
    corrected) or 'uncorrectable'; at the precheck any state but 'clean' is refused."""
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

def revid(rom_ver, rows, retail=RETAIL_LOCK):
    """rows: address -> raw 24-bit value (absent = 0; None = the host cannot read it).
    Returns (preimage, id, status), status one of:
    'unreadable' - a lock row cannot be read, a walked one included (07:15Z; R24-N4), or a row of the id's row set
                   that is not a walked row, or a fixed-bit row (07:10Z item 4), cannot
                   be read and its page's lock rows hold their retail values: precheck
                   condemned (iii), no id (CHIPID-only form); this wins;
    'refused'    - a white-label anomaly: a walked row lands on a row with a fixed bit,
                   or is not a clean ECC encoding, uncorrectable or unreadable; or a
                   row outside the walk (a fixed-bit row included) cannot be read under
                   a page lock that differs from retail (06:55Z item C, 07:10Z item 4):
                   "Refused: revision unknown", permanent; id computed and noted when
                   every row of the id's row set was read (id None otherwise);
    'ok'."""
    r = lambda a: (rows.get(a, 0) or 0) if a <= 0xfff else 0
    unread = {a for a, v in rows.items() if v is None}
    state = {}
    def d16(a):                               # the walk reads a row as the boot ROM's ECC read
        if a > 0xfff:
            return 0
        if a in unread:
            state[a] = 'unreadable'; return 0
        v, st = ecc_read(r(a)); state[a] = st
        return v if v is not None else 0      # an uncorrectable row counts as 0 for the walk
    a0, a1, a2 = r(0x059), r(0x05a), r(0x05b)
    ubf = (a0 & a1) | (a1 & a2) | (a2 & a0)       # per-bit majority, as the boot ROM
    ext, bv = set(), b""
    addr = 0
    if ubf & 0x400000:                            # WHITE_LABEL_ADDR_VALID (L1758-1761)
        addr = d16(0x05c)
    if (ubf & 0x400000) and addr:                 # address 0 = no white label (L1116)
        ext |= {0x05c} | {addr + i for i in range(16)}
        for i in STRDEF:
            d = d16(addr + i)
            n, uni, off = d & 0x7f, d & 0x80, d >> 8
            ext |= {addr + off + k for k in range(n if uni else (n + 1) // 2)}
        d = d16(addr + 11)                        # SCSI_INQUIRY_VERSION
        if (ubf & 0x800) and not (d & 0x80):
            n, off = d & 0x7f, d >> 8
            bs = b"".join(bytes([d16(addr + off + k) & 0xff, d16(addr + off + k) >> 8])
                          for k in range((n + 1) // 2))
            bv = bs[:n].decode('latin-1').encode('utf-8')
    ext = {a for a in ext if a <= 0xfff}
    for a in ext:                             # every white-label row is a walked row
        d16(a)
    def retail_lock(a):                       # the page's lock rows hold their retail values
        p = a >> 6
        return all(r(l) == retail[l] for l in (0xf80 + 2 * p, 0xf81 + 2 * p))
    if LOCKROWS & unread:                     # an unreadable lock row condemns (07:15Z)
        return None, None, 'unreadable'
    nonwalk = ((set(MASK) | RAW | NOREV) - ext) & unread
    if any(retail_lock(a) for a in nonwalk):  # an unreadable row that is not walked
        return None, None, 'unreadable'
    refused = (bool(ext & FIXEDROWS) or bool(nonwalk)
               or any(st != 'clean' for st in state.values()))
    addrs = sorted(set(MASK) | RAW | (ext - NOREV))
    if set(addrs) & unread:                   # an unread walked row has no raw value
        return None, None, 'refused'
    out = lp(TAG) + lp(("A%d" % rom_ver).encode()) + lp(bv)
    for a in addrs:
        v = r(a) & MASK[a] if a in MASK else r(a)
        out += a.to_bytes(2, 'big') + v.to_bytes(3, 'big')
    return out, hashlib.sha256(out).digest()[:8], 'refused' if refused else 'ok'

def rowset(rows):
    """§3b's set: the id's row set, the fixed-only rows and the walked rows."""
    ext = set()
    r = lambda a: (rows.get(a, 0) or 0) if a <= 0xfff else 0
    a0, a1, a2 = r(0x059), r(0x05a), r(0x05b)
    ubf = (a0 & a1) | (a1 & a2) | (a2 & a0)
    rd = lambda a: (ecc_read(r(a))[0] or 0) if a <= 0xfff and rows.get(a, 0) is not None else 0
    addr = rd(0x05c) if ubf & 0x400000 else 0
    if addr:
        ext |= {0x05c} | {addr + i for i in range(16)}
        for i in STRDEF:
            d = rd(addr + i)
            n, uni, off = d & 0x7f, d & 0x80, d >> 8
            ext |= {addr + off + k for k in range(n if uni else (n + 1) // 2)}
    return set(MASK) | RAW | NOREV | {a for a in ext if a <= 0xfff}

DUMPTAG = b"refugium-otp-dump-v1"
def dump_hash(rows):
    """The dump hash (UI brainstorm rulings 2026-10-05 07:15Z and 07:20Z; its encoding is
    the plan's default): the first 64 bits of SHA-256 over the framed tag, then every row
    0x000 to 0xfff (the full dump), ascending, as two address bytes and three raw bytes.
    None when a row cannot be read (it has no raw value)."""
    out = lp(DUMPTAG)
    for a in range(0x1000):
        if rows.get(a, 0) is None:
            return None
        out += a.to_bytes(2, 'big') + (rows.get(a, 0) or 0).to_bytes(3, 'big')
    return hashlib.sha256(out).digest()[:8]

def show(name, rom, rows):
    out, h, st = revid(rom, rows)
    if out is None:
        print("==", name, "UNREADABLE (no id)" if st == 'unreadable' else "REFUSED (no id)")
        return
    print("==", name, "len", len(out), "id", h.hex(), "REFUSED" if st == 'refused' else "")
    hx = out.hex()
    for i in range(0, len(hx), 64):
        print("   ", hx[i:i + 64])

E = ecc
V1 = {}
V2 = {0x048: 1 << 13, 0x049: 1 << 13, 0x04a: 1 << 13, 0x04b: 0x3, 0x04c: 0x3, 0x04d: 0x3}
V2.update({a: E(0x1111) for a in range(0x090, 0x0a0)})   # slot 1 key rows (fixed)
V2.update({0xf82: 0x151515, 0xf83: 0x040404, 0xf84: 0x151515, 0xf85: 0x040404})  # pages 1, 2 locks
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
V18 = dict(V3); V18[0x10e] = None                 # definition 14 (not valid): the host cannot read it
V19 = dict(V3); V19[0x03a] = None                 # a CRIT0 copy the host cannot read
V20 = {0x05c: None}                               # address row unreadable, address-valid majority clear
V21 = {a: E(0x5a5a) for a in range(0x080, 0x090)}  # slot 0 key rows (revision, 06:30Z)
V21[0xf81] = 0x040404                             # page 0 LOCK1 (not written by provisioning)
V22 = dict(V19); V22[0xf81] = 0x040404            # V19 under a page 0 lock that differs from retail
V23 = {0xf82: None, 0xffd: 0x040404}              # page 1's LOCK0 unreadable, page 62's LOCK1 not retail
V24 = {0x0b0: None, 0xf84: 0x000001}              # a slot 3 key row unreadable, page 2's LOCK0 not retail
V25 = {0x0b0: None}                               # the same row under the retail locks
V26 = dict(V5); V26[0xffb] = None                 # page 61's LOCK1, a walked row, unreadable
V27 = {0x048: 1 << 11, 0x049: 1 << 11, 0x04a: 1 << 11}  # ROLLBACK_REQUIRED set (fixed: S4 refuses, P7)
D3 = {0x0c0: E(0x1234)}                           # a user row (page 3) written
if __name__ == "__main__":
    show("V1 A4 all zero", 4, V1)
    show("V2 A4 fixed bits set (BOOT_FLAGS0/1, slot 1, pages 1 and 2 locks)", 4, V2)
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
    show("V18 V3 with unused definition 14 unreadable", 4, V18)
    show("V19 V3 with a CRIT0 copy unreadable", 4, V19)
    show("V20 V1 with USB_WHITE_LABEL_ADDR unreadable (no white label)", 4, V20)
    show("V21 V1 with slot 0 key rows and page 0 LOCK1 set", 4, V21)
    show("V22 V19 with page 0 LOCK1 differing from retail", 4, V22)
    show("V23 V1 with page 1 LOCK0 unreadable, page 62 LOCK1 not retail", 4, V23)
    show("V24 V1 with a slot 3 key row unreadable, page 2 LOCK0 not retail", 4, V24)
    show("V25 V1 with a slot 3 key row unreadable, retail locks", 4, V25)
    show("V26 V5 with page 61 LOCK1 (a walked lock row) unreadable", 4, V26)
    show("V27 V1 with ROLLBACK_REQUIRED set in all three copies (fixed, masked)", 4, V27)
    print("== BOOT_FLAGS0 mask %06x" % MASK[0x048])
    print("== D1 dump hash of V1", dump_hash(V1).hex())
    print("== D2 dump hash of V3", dump_hash(V3).hex())
    print("== D3 dump hash of V1 with row 0x0c0 data 0x1234", dump_hash(D3).hex(),
          "outside §3b's set:", 0x0c0 not in rowset(D3))
    print("== D4 dump hash of V2", dump_hash(V2).hex())
    print("== D5 dump hash of V25 (a row the host cannot read: no dump hash)", dump_hash(V25))
    print("== rows outside §3b's set: V1", 0x1000 - len(rowset(V1)), "V3", 0x1000 - len(rowset(V3)))
    print("ecc(0x0c00)=%06x V7 FLASH_DEVINFO=%06x" % (E(0x0c00), V7[0x054]))
    print("V11 0x05c=%06x V12 0x10b=%06x V13 0x10b=%06x" % (V11[0x05c], V12[0x10b], V13[0x10b]))
