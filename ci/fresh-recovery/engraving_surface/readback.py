"""Recover the labeled card files using only the finished plate pixels."""

from pathlib import Path
import re
import subprocess


def scan(path):
    p = subprocess.run(
        ["zbarimg", "--quiet", "--raw", "-Sdisable", "-Sqrcode.enable", str(path)],
        capture_output=True,
        timeout=12,
    )
    lines = p.stdout.splitlines()
    if p.returncode or len(lines) != 1:
        raise RuntimeError("plate must contain exactly one readable QR")
    return lines[0].decode("ascii")


def read_cards(plates, destination):
    groups = {}
    for path in sorted(plates.iterdir()):
        # Labels describe the physical stacks. The label never contains card bytes.
        label = re.fullmatch(
            r"(policy\.md1|slot-[0-2]\.mk1|holder-[01]\.ms1)\.(\d{3})\.png", path.name
        )
        if label is None:
            raise ValueError("unexpected plate label")
        group, index = label.groups()
        cards = groups.setdefault(group, [])
        if int(index) != len(cards):
            raise ValueError("missing or duplicate plate in stack")
        text = scan(path)
        if text != text.upper() and text != text.lower():
            raise ValueError("mixed-case engraving")
        card = text.lower()
        hrp = group.split(".")[1]
        if not re.fullmatch(hrp + r"[qpzry9x8gf2tvdw0s3jn54khce6mua7l]+", card):
            raise ValueError("plate payload does not match its label")
        cards.append(card)
    for group, rows in groups.items():
        with (destination / group).open("x") as output:
            output.write("\n".join(rows) + "\n")


if __name__ == "__main__":
    read_cards(Path("/plates"), Path("/readback"))
