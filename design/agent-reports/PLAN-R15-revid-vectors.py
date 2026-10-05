import hashlib
TAG=b"refugium-revision-id-v1"
# non-ECC revision rows: address -> mask of revision bits (union over the §3b table rows)
MASK={}
for a in range(0x038,0x040): MASK[a]=0xffffff          # CRIT0
for a in range(0x040,0x048): MASK[a]=0xfffffe          # CRIT1 (bit 0 fixed)
for a in range(0x048,0x04b): MASK[a]=0xffffff & ~((1<<13)|(1<<14))  # BOOT_FLAGS0
for a in range(0x04b,0x04e): MASK[a]=0xffffff & ~0x00000f & ~0x000f00 # BOOT_FLAGS1
for a in range(0x059,0x05c): MASK[a]=0xffffff          # USB_BOOT_FLAGS
ECC={0x054,0x05c}                                      # FLASH_DEVINFO, USB_WHITE_LABEL_ADDR
FIXED=set(range(0x080,0x0c0))|set(range(0xf80,0x1000)) # boot keys, page locks
STRDEF=[4,5,6,8,9,10,11,12,13,14,15]
def s(b): return len(b).to_bytes(2,'big')+b
def revid(rom_ver, rows):
    """rows: dict address -> raw 24-bit value (absent = 0)."""
    r=lambda a: rows.get(a,0) if a<=0xfff else 0
    ubf=r(0x059)|r(0x05a)|r(0x05b)
    ext=set()
    bv=b""
    if ubf & 0x400000:
        addr=r(0x05c)&0xffff
        for i in range(16): ext.add(addr+i)
        for i in STRDEF:
            d=r(addr+i)&0xffff; n=d&0x7f; uni=d&0x80; off=d>>8
            cnt = n if uni else (n+1)//2
            for k in range(cnt): ext.add(addr+off+k)
        d=r(addr+11)&0xffff
        if (ubf & 0x800) and not (d&0x80):
            n=d&0x7f; off=d>>8; bs=b""
            for k in range((n+1)//2):
                v=r(addr+off+k)&0xffff; bs+=bytes([v&0xff, v>>8])
            bv=bs[:n].decode('latin-1').encode('utf-8')
    ext={a for a in ext if a<=0xfff}
    addrs=sorted(set(MASK)|ECC|(ext-FIXED))
    out=s(TAG)+s(("A%d"%rom_ver).encode())+s(bv)
    for a in addrs:
        if a in MASK: out+=a.to_bytes(2,'big')+(r(a)&MASK[a]).to_bytes(3,'big')
        else:         out+=a.to_bytes(2,'big')+(r(a)&0xffff).to_bytes(2,'big')
    return out, hashlib.sha256(out).digest()[:8]
def show(name,rom,rows):
    out,h=revid(rom,rows)
    print("==",name,"len",len(out),"id",h.hex())
    hx=out.hex()
    for i in range(0,len(hx),64): print("   ",hx[i:i+64])
V1={}
V2={0x048:1<<13,0x049:1<<13,0x04a:1<<13, 0x04b:0x3,0x04c:0x3,0x04d:0x3}
wl={0x059:0x400e00,0x05a:0x400e00,0x05b:0x400e00,0x05c:0x100,0x054:0x0c00,
    0x109:0x1002,0x10a:0x1104,0x10b:0x1301,0x110:0x4853,0x111:0x4853,0x112:0x4949,0x113:0x0035}
V3=dict(wl)
V4=dict(wl); V4[0x10b]=0x1381
V5={0x059:0x400000,0x05a:0x400000,0x05b:0x400000,0x05c:0xffa, 0xffa+9:0x0101}
show("V1 A4 all zero",4,V1)
show("V2 A4 fixed bits set",4,V2)
show("V3 A4 white label",4,V3)
show("V4 A4 unicode version",4,V4)
show("V5 A4 struct past 0xfff",4,V5)
show("V6 A2 all zero",2,V1)
