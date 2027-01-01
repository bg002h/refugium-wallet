#!/usr/bin/env python3
"""Write THIRD-PARTY-LICENSES.txt for one platform's programs.

usage: third-party-licenses.py NAME METADATA.json TREE.txt LICENSES_DIR [PART ...] > THIRD-PARTY-LICENSES.txt

NAME           what the first line calls the program
METADATA.json  `cargo metadata --format-version 1` (every platform)
TREE.txt       `cargo tree --prefix none -f '{p}'` of the shipped programs for
               one platform: the crates that are linked, one a line
LICENSES_DIR   packaging/licenses: spdx/<id>.txt are the standard texts for a
               crate whose folder holds none; parts/<PART>.txt are the parts
               that are not crates, each printed whole, in the order given

It fails, naming them, when a crate has no text and no standard text fits.
"""
import json
import os
import re
import sys

TEXT = re.compile(r"^(un)?li[cs]en[cs]e|^copying|^copyright|^notice", re.I)
# Folders whose files are not linked into the program.
SKIP = {"tests", "test", "examples", "benches", "assets", "fuzz"}
CODE = re.compile(r"\.(rs|toml|json|py|sh)$", re.I)
# The first of these that a crate's licence line names is the one we take.
STANDARD = ["MIT", "MITNFA", "Apache-2.0", "BSL-1.0", "CC0-1.0"]


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read().replace("\r\n", "\n").strip("\n")


def own_texts(folder):
    """Every licence text in a crate's folder: its own and those of code inside it."""
    out = []
    for where, folders, names in os.walk(folder):
        folders[:] = sorted(f for f in folders if f not in SKIP)
        inside = where != folder and TEXT.match(os.path.basename(where))
        for name in sorted(names):
            if (inside or TEXT.match(name)) and not CODE.search(name):
                out.append(read(os.path.join(where, name)))
    return out


def standard_text(package, licenses):
    names = re.split(r"[\s()/]+", package.get("license") or "")
    for spdx in STANDARD:
        if spdx in names:
            who = ", ".join(package.get("authors") or []) or f"the authors of {package['name']}"
            who = re.sub(r"\s*<[^>]*>", "", who)
            text = read(os.path.join(licenses, "spdx", spdx + ".txt"))
            return f"{package['name']}: Copyright (c) {who}\n\n{text}"
    return None


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    name, meta_path, tree_path, licenses, *parts = sys.argv[1:]
    with open(meta_path, encoding="utf-8") as f:
        meta = json.load(f)
    ours = set(meta["workspace_members"])
    by_name = {(p["name"], p["version"]): p for p in meta["packages"]}
    linked = set()
    for line in read(tree_path).splitlines():
        words = line.split()
        if len(words) >= 2:
            linked.add((words[0], words[1].removeprefix("v")))
    lines, order, users, problems = [], [], {}, []
    for key in sorted(linked):
        package = by_name.get(key)
        if package is None:
            problems.append(f"{key[0]} {key[1]}: not in the metadata")
            continue
        if package["id"] in ours:
            continue
        found = own_texts(os.path.dirname(package["manifest_path"]))
        if not found:
            text = standard_text(package, licenses)
            found = [text] if text else []
        if not found:
            problems.append(f"{key[0]} {key[1]}: {package.get('license')}: no licence text")
        lines.append(f"{key[0]} {key[1]}: {package.get('license') or 'see its text'}")
        for text in found:
            if text not in users:
                users[text] = []
                order.append(text)
            users[text].append(f"{key[0]} {key[1]}")
    if problems or not lines:
        sys.exit("third-party-licenses:\n  " + "\n  ".join(problems or ["no crate found"]))
    rule = "=" * 72
    print(f"{name} contains the work of others, each under its own licence.")
    print("First the Rust crates it links, then every licence text once, under the")
    print("crates it belongs to, then the parts that are not crates.\n")
    print("\n".join(lines))
    for text in order:
        print(f"\n{rule}\n{', '.join(users[text])}\n{rule}\n{text}")
    for part in parts:
        print(f"\n{rule}\n{part}\n{rule}\n{read(os.path.join(licenses, 'parts', part + '.txt'))}")


main()
