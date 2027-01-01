#!/usr/bin/env python3
"""Checks the four files people download without starting the program in them.

usage: python3 -I scripts/packages-check.py DIR EPOCH     (from the repository root)
       python3 -I scripts/packages-check.py --self-test DIR EPOCH

DIR holds the four files and nothing else; EPOCH is the commit's time in
seconds (`git show -s --format=%ct <commit>`), which every packed file must
carry. --self-test makes eight wrong copies of DIR, each of which must fail.
Needs dpkg-deb. Exit 0 pass, 1 a check failed, 2 usage.
"""
import datetime
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

RUNTIME_SIZE = 944632
RUNTIME_SHA256 = "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"
DOCS = ["LICENSE", "README.txt", "RUST-LIBRARY-COPYRIGHT.html", "THIRD-PARTY-LICENSES.txt", "UNLICENSE"]
SHARE = (["usr/share/applications/mr-gui.desktop",
          "usr/share/icons/hicolor/scalable/apps/refugium-wallet.svg"]
         + [f"usr/share/icons/hicolor/{n}x{n}/apps/refugium-wallet.png" for n in (16, 24, 32, 48, 64, 128, 256)]
         + [f"usr/share/doc/refugium-wallet/{d}" for d in DOCS])
# What the .tar.gz and the .deb hold beside mr-gui, and the .AppImage does not (WP-D8).
SITTING = ["mr-finalize-sitting", "mr-sitting"]
SITTING_DOC = "THIRD-PARTY-LICENSES-mr-sitting.txt"
SITTING_WORDS = ["mr-sitting contains", "secp256k1-sys", "Pieter Wuille", "rqrr"]
# A licence file that lacks one of these lost a part (packaging spec, WP-D9).
LICENCE_WORDS = ["Slint Royalty-free", "The Cinzel Project Authors", 'Reserved Font Name "Plex"',
                 "Reserved Font Name Liberation", "secp256k1-sys", "Pieter Wuille"]
LINUX_WORDS = ["AppImage", "GNU LESSER GENERAL PUBLIC LICENSE", "musl as a whole"]
WINDOWS_WORDS = ["MinGW-w64 runtime", "winpthreads"]


class Bad(Exception):
    pass


def need(ok, what):
    if not ok:
        raise Bad(what)


def check_docs(name, docs, version, extra):
    for doc, data in docs.items():
        need(data.strip(), f"{name}: {doc} is empty")
    readme = docs["README.txt"].decode("utf-8")
    need("@" not in readme, f"{name}: README.txt has a mark that was not filled in")
    need(f"Refugium Wallet {version} for " in readme, f"{name}: README.txt does not name the version")
    with open("packaging/CAUTION.txt", encoding="utf-8") as f:
        need(f.read() in readme.replace("\r\n", "\n"), f"{name}: README.txt does not hold packaging/CAUTION.txt")
    licences = docs["THIRD-PARTY-LICENSES.txt"].decode("utf-8")
    for word in LICENCE_WORDS + extra:
        need(word in licences, f"{name}: THIRD-PARTY-LICENSES.txt lacks {word!r}")


def check_sitting(name, read):
    """The programs beside mr-gui and their licences; returns the programs."""
    licences = read(SITTING_DOC).decode("utf-8")
    for word in SITTING_WORDS:
        need(word in licences, f"{name}: {SITTING_DOC} lacks {word!r}")
    programs = [read(n) for n in SITTING]
    for n, data in zip(SITTING, programs):
        need(data[:4] == b"\x7fELF", f"{name}: {n} is not a Linux program")
    return programs


def check_tar(path, stem, version, epoch):
    """Checks the .tar.gz; returns mr-gui and the two programs beside it."""
    want = [stem] + sorted(f"{stem}/{n}" for n in DOCS + SITTING
                           + [SITTING_DOC, "mr-gui", "mr-gui.desktop", "refugium-wallet.png"])
    with tarfile.open(path) as t:
        members = t.getmembers()
        need([m.name for m in members] == want, f"tar.gz: holds {[m.name for m in members]}")
        for m in members:
            mode = 0o755 if m.isdir() or m.name.split("/")[-1] in ["mr-gui"] + SITTING else 0o644
            need((m.uid, m.gid, m.mode, m.mtime) == (0, 0, mode, epoch),
                 f"tar.gz: {m.name}: owner {m.uid}/{m.gid}, mode {m.mode:o}, time {m.mtime}")
        read = {m.name.split("/")[-1]: t.extractfile(m).read() for m in members if m.isfile()}
    check_docs("tar.gz", {d: read[d] for d in DOCS}, version, LINUX_WORDS)
    return [read["mr-gui"]] + check_sitting("tar.gz", read.get)


def tree(root):
    out = []
    for where, _, names in os.walk(root):
        out += [os.path.relpath(os.path.join(where, n), root) for n in names]
    return sorted(out)


def check_appimage(path, tmp, version):
    with open(path, "rb") as f:
        need(hashlib.sha256(f.read(RUNTIME_SIZE)).hexdigest() == RUNTIME_SHA256,
             "AppImage: its first part is not the pinned runtime")
        need(f.read(4) == b"hsqs", "AppImage: no file system after the runtime")
    subprocess.run([os.path.abspath(path), "--appimage-extract"], cwd=tmp, check=True, stdout=subprocess.DEVNULL)
    root = os.path.join(tmp, "squashfs-root")
    want = sorted(SHARE + ["usr/bin/mr-gui", ".DirIcon", "AppRun", "mr-gui.desktop", "refugium-wallet.png"])
    need(tree(root) == want, f"AppImage: holds {tree(root)}")
    need(os.readlink(os.path.join(root, "AppRun")) == "usr/bin/mr-gui", "AppImage: AppRun is not the program")
    docs = {d: open(os.path.join(root, "usr/share/doc/refugium-wallet", d), "rb").read() for d in DOCS}
    check_docs("AppImage", docs, version, LINUX_WORDS)
    with open(os.path.join(root, "usr/bin/mr-gui"), "rb") as f:
        return f.read()


def debian_packages():
    """The Debian names in texts.rs `packages_for`, which --check-libs prints."""
    with open("crates/refugium-view/src/texts.rs", encoding="utf-8") as f:
        body = f.read().split("pub fn packages_for", 1)[1].split("\n}", 1)[0]
    return set(re.findall(r'=> \("([^"]+)", "', body))


def check_deb(path, tmp, version, epoch):
    root = os.path.join(tmp, "deb")
    subprocess.run(["dpkg-deb", "-R", path, root], check=True)
    need(sorted(os.listdir(os.path.join(root, "DEBIAN"))) == ["control", "md5sums"],
         "deb: holds a script or another control file")
    with open(os.path.join(root, "DEBIAN/control"), encoding="utf-8") as f:
        control = dict(line.rstrip("\n").split(": ", 1) for line in f if re.match(r"[A-Z][A-Za-z-]*: ", line))
    need(control["Package"] == "refugium-wallet", "deb: Package")
    need(control["Version"] == version.replace("-", "~") + "-1", f"deb: Version {control['Version']}")
    need(control["Architecture"] == "amd64", "deb: Architecture")
    depends = control["Depends"].split(", ")
    need(depends[:2] == ["libc6 (>= 2.28)", "libgcc-s1 | libgcc1"], f"deb: Depends begins {depends[:2]}")
    need(set(depends[2:]) == debian_packages(),
         f"deb: Depends and texts.rs packages_for differ: {set(depends[2:]) ^ debian_packages()}")
    files = [p for p in tree(root) if not p.startswith("DEBIAN/")]
    want = sorted(SHARE + [f"usr/bin/{n}" for n in ["mr-gui"] + SITTING]
                  + [f"usr/share/doc/refugium-wallet/{n}" for n in ("copyright", SITTING_DOC)])
    need(files == want, f"deb: holds {files}")
    listing = subprocess.run(["dpkg-deb", "--fsys-tarfile", path], check=True, capture_output=True).stdout
    with open(os.path.join(tmp, "fsys.tar"), "wb") as f:
        f.write(listing)
    with tarfile.open(os.path.join(tmp, "fsys.tar")) as t:
        for m in t.getmembers():
            mode = 0o755 if m.isdir() or m.name.startswith("./usr/bin/") else 0o644
            need((m.uid, m.gid, m.mode, m.mtime) == (0, 0, mode, epoch),
                 f"deb: {m.name}: owner {m.uid}/{m.gid}, mode {m.mode:o}, time {m.mtime}")
    docs = {d: open(os.path.join(root, "usr/share/doc/refugium-wallet", d), "rb").read() for d in DOCS}
    check_docs("deb", docs, version, LINUX_WORDS)

    def read(name):
        where = "usr/share/doc/refugium-wallet" if name == SITTING_DOC else "usr/bin"
        with open(os.path.join(root, where, name), "rb") as f:
            return f.read()
    return [read("mr-gui")] + check_sitting("deb", read)


def check_zip(path, stem, version, epoch):
    docs = [d if d.endswith((".txt", ".html")) else d + ".txt" for d in DOCS]
    want = [stem + "/"] + sorted(f"{stem}/{n}" for n in docs + ["mr-gui.exe"])
    # A zip keeps even seconds only; `zip` rounds an odd one up.
    when = datetime.datetime.fromtimestamp(epoch + epoch % 2, datetime.timezone.utc).timetuple()[:6]
    with zipfile.ZipFile(path) as z:
        need(z.namelist() == want, f"zip: holds {z.namelist()}")
        for i in z.infolist():
            need(i.date_time == when, f"zip: {i.filename}: time {i.date_time}")
        read = {d: z.read(f"{stem}/{d if d in docs else d + '.txt'}") for d in DOCS}
        need(z.read(f"{stem}/mr-gui.exe")[:2] == b"MZ", "zip: mr-gui.exe is not a Windows program")
    check_docs("zip", read, version, WINDOWS_WORDS)


def check(folder, epoch):
    with open("Cargo.toml", "rb") as f:
        version = tomllib.load(f)["workspace"]["package"]["version"]
    stem = f"refugium-wallet-{version}"
    linux, windows = f"{stem}-linux-x86_64", f"{stem}-windows-x86_64"
    want = sorted([linux + ".tar.gz", linux + ".AppImage", linux + ".deb", windows + ".zip"])
    need(sorted(os.listdir(folder)) == want, f"{folder} holds {sorted(os.listdir(folder))}, not {want}")
    path = lambda name: os.path.join(folder, name)
    with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR", "target")) as tmp:
        programs = check_tar(path(linux + ".tar.gz"), linux, version, epoch)
        need(check_appimage(path(linux + ".AppImage"), tmp, version) == programs[0],
             "AppImage: another mr-gui than the tar.gz")
        for name, ours, theirs in zip(["mr-gui"] + SITTING, check_deb(path(linux + ".deb"), tmp, version, epoch), programs):
            need(ours == theirs, f"deb: another {name} than the tar.gz")
        check_zip(path(windows + ".zip"), windows, version, epoch)


def self_test(folder, epoch):
    names = {n.rsplit("-x86_64", 1)[1]: n for n in os.listdir(folder)}

    def extra(d):
        open(os.path.join(d, "notes.txt"), "w").close()

    def missing(d):
        os.remove(os.path.join(d, names[".zip"]))

    def runtime(d):
        with open(os.path.join(d, names[".AppImage"]), "r+b") as f:
            f.seek(500)
            byte = f.read(1)
            f.seek(500)
            f.write(bytes([byte[0] ^ 1]))

    def repack(change):
        def plant(d):
            path, root = os.path.join(d, names[".deb"]), os.path.join(d, "root")
            subprocess.run(["dpkg-deb", "-R", path, root], check=True)
            change(root)
            subprocess.run(["dpkg-deb", "--root-owner-group", "--build", root, path], check=True,
                           stdout=subprocess.DEVNULL,
                           env=dict(os.environ, SOURCE_DATE_EPOCH=str(epoch)))
            shutil.rmtree(root)
        return plant

    def script(root):
        with open(os.path.join(root, "DEBIAN/postinst"), "w") as f:
            f.write("#!/bin/sh\n")
        os.chmod(os.path.join(root, "DEBIAN/postinst"), 0o755)

    def rule(root):
        os.makedirs(os.path.join(root, "usr/lib/udev/rules.d"))
        open(os.path.join(root, "usr/lib/udev/rules.d/60-x.rules"), "w").close()

    def sitting(root):
        with open(os.path.join(root, "usr/bin/mr-sitting"), "ab") as f:
            f.write(b"x")

    def edit(file, old, new):
        def change(root):
            path = os.path.join(root, file)
            with open(path, encoding="utf-8") as f:
                text = f.read()
            assert old in text, (file, old)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text.replace(old, new, 1))
        return change

    plants = {
        "an extra file": (extra, "notes.txt"),
        "a missing file": (missing, ".zip"),
        "a changed AppImage runtime": (runtime, "pinned runtime"),
        "a script in the .deb": (repack(script), "holds a script"),
        "a udev rule in the .deb": (repack(rule), "60-x.rules"),
        "another mr-sitting in the .deb": (repack(sitting), "another mr-sitting"),
        "a missing dependency": (repack(edit("DEBIAN/control", ", libxi6", "")), "libxi6"),
        "a softened caution": (repack(edit("usr/share/doc/refugium-wallet/README.txt", "Never send", "Do not send")),
                               "CAUTION.txt"),
    }
    for name, (plant, expect) in plants.items():
        with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR", "target")) as d:
            for n in os.listdir(folder):
                shutil.copy(os.path.join(folder, n), d)
                os.chmod(os.path.join(d, n), 0o755)
            plant(d)
            try:
                check(d, epoch)
            except Bad as e:
                need(expect in str(e), f"self-test: {name}: failed for another reason: {e}")
                continue
            raise Bad(f"self-test: {name} passed")
    print(f"packages-check: self-test passed ({len(plants)} wrong copies refused)")


def main():
    args = sys.argv[1:]
    planted = args[:1] == ["--self-test"]
    if planted:
        args = args[1:]
    if len(args) != 2 or not args[1].isdigit():
        print(__doc__, file=sys.stderr)
        return 2
    os.makedirs("target", exist_ok=True)
    try:
        check(args[0], int(args[1]))
        print("packages-check: passed")
        if planted:
            self_test(args[0], int(args[1]))
    except Bad as e:
        print(f"packages-check: {e}", file=sys.stderr)
        return 1
    return 0


sys.exit(main())
