#!/usr/bin/env python3
"""Rename a font's reserved family name, and compare two fonts table by table.

OFL clause 3 forbids a reserved font name ("Plex") on a modified version. The
app's IBM Plex Sans and Plex Mono files are modified, so they are renamed
"Refugium Sans" and "Refugium Mono".
Only the `name` table is rewritten; every other table is copied as raw bytes
(`head` gets a new whole-file checkSumAdjustment, nothing else changes).

Needs fontTools from Nix, with the flake's nixpkgs (`flake.nix` has the URL):

    nix shell --impure --expr 'with import (builtins.fetchTarball "<URL>") {};
      python3.withPackages (p: [ p.fonttools ])' -c python3 scripts/font-rename.py ...

Usage:
    font-rename.py rename IN.ttf OUT.ttf
    font-rename.py compare A.ttf B.ttf     (exit 1 if a table differs)
"""

import sys

from fontTools.ttLib import TTFont

# The `name` ids that are not names of the font: copyright, trademark,
# description, licence and licence URL keep what they say.
KEPT = {0, 7, 10, 13, 14}
NOTE = "This font file is modified from IBM Plex {}."
RENAMES = tuple(
    (f"IBM{gap}Plex{gap}{style}", f"Refugium{gap}{style}")
    for style in ("Sans", "Mono")
    for gap in (" ", "")
)


def rename(source, target):
    font = TTFont(source, lazy=True, recalcBBoxes=False, recalcTimestamp=False)
    table = font["name"]
    family = table.getDebugName(16) or table.getDebugName(1)
    styles = [s for s in ("Sans", "Mono") if family.startswith(f"IBM Plex {s}")]
    if len(styles) != 1:
        sys.exit(f"{source}: not IBM Plex Sans or Mono: {family!r}")
    for record in table.names:
        if record.nameID in KEPT:
            continue
        old = record.toUnicode()
        new = old
        for before, after in RENAMES:
            new = new.replace(before, after)
        if new != old:
            record.string = new
    if table.getDebugName(10) is not None:
        sys.exit(f"{source}: already has a description (name id 10)")
    table.setName(NOTE.format(styles[0]), 10, 3, 1, 0x409)
    font.save(target, reorderTables=False)


def compare(left, right):
    a = TTFont(left, lazy=True).reader
    b = TTFont(right, lazy=True).reader
    differs = 0
    for tag in sorted(set(a.keys()) | set(b.keys())):
        if tag not in a or tag not in b:
            print(f"{tag!r}: only in {left if tag in a else right}")
            differs += 1
            continue
        x, y = a[tag], b[tag]
        if x == y:
            print(f"{tag!r}: same ({len(x)} bytes)")
        elif tag == "head" and x[:8] + x[12:] == y[:8] + y[12:]:
            print(f"{tag!r}: same but for checkSumAdjustment ({len(x)} bytes)")
        else:
            print(f"{tag!r}: DIFFERS ({len(x)} and {len(y)} bytes)")
            differs += 1
    print(f"{differs} tables differ")
    return 1 if differs else 0


def main(argv):
    if len(argv) == 3 and argv[0] == "rename":
        rename(argv[1], argv[2])
        return 0
    if len(argv) == 3 and argv[0] == "compare":
        return compare(argv[1], argv[2])
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
