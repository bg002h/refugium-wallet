#!/usr/bin/env bash
# studio-zone-check.sh: the Studio zone check (the P0 spec's SP-8; the files are not named here,
# ci/code-docs-check.sh forbids code naming a docs file). Python 3 inside bash, standard library only.
#
# usage: scripts/studio-zone-check.sh check --base REV --head REV
#        scripts/studio-zone-check.sh manifest [--rev REV]        (default REV: HEAD)
#        scripts/studio-zone-check.sh zone [--rev REV] PATH...
#        scripts/studio-zone-check.sh --self-test
# exit:  0 pass; 1 problems found; 2 bad usage or an unknown stage; 3 cannot run (a commit, the manifest,
#        git, python3 or cargo missing); on exit 2 or 3 the last line of stderr says why.
#
# check     reads studio-base.toml at --base (never at --head), the changed paths of `git diff --name-status
#           -M BASE HEAD` (a rename counts as both paths, .studio/** is dropped), and at --head the files
#           .studio/overrides.json (missing: no records) and .studio/made.json (missing: no entries; not a
#           JSON object of strings: exit 3, "made.json is not readable."). One line per problem:
#             CORE <path>: changed, and Studio never changes the core
#             WARNED <path> (<kind>): changed without an override
#             REASON <id> (<path>): the override has no reason
#           last line: "zone check: PASS (<n> files: <f> free, <w> warned with a reason)" or
#           "zone check: FAIL (<k> problems)". n counts the changed paths, w those with a Warned finding
#           (every one met by a record when it passes), f is n - w.
# manifest  the refusals of the manifest (the engine's, one MANIFEST line each), then the zone, workspace,
#           dependency, funds and glob checks against `cargo metadata --locked` of the tree at REV.
#           last line: "manifest: PASS" or "manifest: FAIL (<k> problems)".
# zone      one line per path: "<path>: free", "<path>: warned (<kind>)", "<path>: core", "<path>: not code".
# --self-test  builds scratch repositories under ${STUDIO_ZONE_SCRATCH:-<repo>/target/studio-zone-selftest},
#           runs check (and manifest) on 21 planted cases and prints "ok ST-n" or "FAIL ST-n" each; exit 0
#           only when every case gives its expected result.
#
# Not covered: that a construct extraction is the one the Studio engine computes (the engine's own
# agreement row compares them), and the .slint grammar beyond string literals, comments and braces.
set -u
command -v git >/dev/null 2>&1 || { echo "studio-zone-check: cannot run: git not found" >&2; exit 3; }
command -v python3 >/dev/null 2>&1 || { echo "studio-zone-check: cannot run: python3 not found" >&2; exit 3; }
exec python3 -I - "$@" <<'PY'
# FIXTURE-BEGIN
import collections
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

EXIT_USAGE = 2
EXIT_CANNOT = 3
KINDS = ["route", "router", "bridge", "glue", "secret", "funds-words", "warning-hidden", "warning-words", "hand"]
ZONE_NAMES = ["free", "warned", "core"]


class Cannot(Exception):
    pass


class Usage(Exception):
    pass


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def run(cmd, cwd=None, input=None, env=None):
    return subprocess.run(cmd, cwd=cwd, input=input, capture_output=True, env=env)


def scratch_root(top):
    root = os.environ.get("STUDIO_ZONE_SCRATCH") or os.path.join(top, "target", "studio-zone-selftest")
    os.makedirs(root, exist_ok=True)
    return root


# The fixture tree: a small wallet-shaped repository with the paths the manifest names. The self-test and
# scripts/studio-zone-check-test.sh both build it (the test script reads this block out of the script).
FX_ZONES = [
    ("crates/*/Cargo.toml", "core", None),
    ("crates/*/build.rs", "core", None),
    ("crates/*/tests/**", "core", None),
    ("crates/*/examples/**", "core", None),
    ("crates/mr-gui-ui/src/**", "core", None),
    ("crates/refugium-words/src/lib.rs", "core", None),
    ("crates/refugium-bridge/src/lib.rs", "core", None),
    ("crates/mr-gui-ui/ui/app.slint", "warned", "bridge"),
    ("crates/refugium-words/src/shell.rs", "free", None),
    ("crates/refugium-words/src/wizard.rs", "free", None),
    ("crates/refugium-words/src/**", "warned", "funds-words"),
    ("crates/refugium-bridge/src/route.rs", "warned", "route"),
    ("crates/mr-gui/src/main.rs", "core", None),
    ("crates/mr-gui/src/zero_free.rs", "core", None),
    ("crates/mr-gui/src/child.rs", "core", None),
    ("crates/mr-gui/src/protocol.rs", "core", None),
    ("crates/mr-gui/src/diagnostics.rs", "core", None),
    ("crates/mr-gui/src/clipboard.rs", "core", None),
    ("crates/mr-gui/src/launcher.rs", "core", None),
    ("crates/mr-gui/src/args.rs", "core", None),
    ("crates/mr-gui/src/test_hooks.rs", "core", None),
    ("crates/mr-gui/src/kit_readback/model.rs", "core", None),
    ("crates/mr-gui/src/save_load.rs", "warned", "secret"),
    ("crates/mr-gui/src/create_round.rs", "warned", "secret"),
    ("crates/mr-gui/src/round_fields.rs", "warned", "secret"),
    ("crates/mr-gui/src/restore_round/public_scan.rs", "warned", "secret"),
    ("crates/mr-gui/src/**", "warned", "glue"),
]
FX_MEMBERS = ["mr-gui", "mr-gui-ui", "refugium-bridge", "refugium-node", "refugium-view", "refugium-words"]


def fx_manifest(zones=None, first_zone=None, crates_extra=None, funds_files=None):
    """The fixture's studio-base.toml text: every key of contract 1, small lists."""
    z = list(FX_ZONES if zones is None else zones)
    if first_zone is not None:
        z.insert(0, first_zone)
    t = [
        "contract = 1",
        "",
        "[base]",
        'id = "fixture"',
        'name = "Fixture Wallet"',
        "",
        "[ui]",
        'dir = "crates/mr-gui-ui/ui"',
        'entry = "app.slint"',
        'art_dir = "crates/mr-gui-ui/ui/studio-art"',
        'yours_dir = "yours"',
        'yours_host = "yours/host.slint"',
        'route_enum = "bridge.slint"',
        'router = "shell.slint"',
        "",
        "[words]",
        'dirs = ["crates/refugium-words/src", "crates/refugium-bridge/src", "crates/mr-gui/src", "crates/refugium-view/src"]',
        'prefer = "crates/mr-gui/src"',
        'skip_reach = ["test_hooks.rs"]',
        "",
        "[screens]",
        'route_file = "crates/refugium-bridge/src/route.rs"',
        'router_file = "crates/mr-gui/src/shell.rs"',
        'name_files = ["crates/refugium-bridge/src/route.rs"]',
        "",
        "[commands]",
        'check = ["cargo", "check"]',
        'build = ["cargo", "build"]',
        'binary = "mr-gui"',
        "",
        "[funds]",
        'bridges = ["SendBridge"]',
        'guard_callbacks = ["guard"]',
        'screens = ["round-send"]',
        'not_screens = ["start"]',
        "files = [%s]" % ", ".join('"%s"' % f for f in (funds_files if funds_files is not None else ["round/send.slint"])),
        "",
        "[check]",
        'zone_script = "scripts/studio-zone-check.sh"',
        "",
        "[crates]",
        '"crates/mr-gui-ui" = "free"',
        '"crates/refugium-words" = "free"',
        '"crates/refugium-bridge" = "warned"',
        '"crates/mr-gui" = "warned"',
        '"crates/refugium-view" = "core"',
        '"crates/refugium-node" = "core"',
    ]
    for k, v in (crates_extra or []):
        t.append('"%s" = "%s"' % (k, v))
    t += ["", "[deps]", '"mr-gui-ui" = ["slint"]', '"refugium-words" = []', '"refugium-bridge" = ["refugium-words"]']
    for g, zn, kd in z:
        t += ["", "[[zone]]", 'glob = "%s"' % g, 'zone = "%s"' % zn]
        if kd:
            t.append('kind = "%s"' % kd)
    return "\n".join(t) + "\n"


FX_SEND = """import { SendBridge, ShellBridge, Route } from "../bridge.slint";

export component SendScreen {
    in property <Route> mode;
    Rectangle { background: #112233; visible: root.mode == Route.wallet; }
    Text { text: "Send"; }
    Image { source: @image-url("../img/send.png"); }
    Button {
        text: "Back";
        clicked => { ShellBridge.navigate(Route.dashboard); }
    }
    Button {
        text: "Go";
        clicked => { SendBridge.broadcast(); }
    }
    Button {
        text: "Save";
        clicked => { SendBridge.save(); }
    }
    Button {
        text: "Mine";
        clicked => { }
    }
    Button {
        text: "Open";
        clicked => { YourScreens.open("mine"); }
    }
}
"""
FX_BRIDGE = """export enum Route { dashboard, wallet, send }

export struct Amount {
    sats: int,
    label: string,
}

export struct Note {
    text: string,
}

export global SendBridge {
    in property <Amount> total;
    callback broadcast();
    callback save();
}

export global ShellBridge {
    callback navigate(Route);
}
"""
FX_SHELL = """import { Route, ShellBridge } from "bridge.slint";

export component Shell {
    in property <Route> current: Route.dashboard;
    Rectangle { visible: root.current == Route.dashboard; }
    Button {
        clicked => { ShellBridge.navigate(Route.send); }
    }
}
"""


def fx_files():
    f = {}
    f["Cargo.toml"] = (
        '[workspace]\nresolver = "3"\nmembers = [%s]\nexclude = ["stub"]\n'
        % ", ".join('"crates/%s"' % m for m in FX_MEMBERS)
    )
    for m in FX_MEMBERS:
        dep = ""
        if m == "mr-gui-ui":
            dep = '\n[dependencies]\nslint = { path = "../../stub/slint" }\n'
        if m == "refugium-bridge":
            dep = '\n[dependencies]\nrefugium-words = { path = "../refugium-words" }\n'
        f["crates/%s/Cargo.toml" % m] = '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2021"\n%s' % (m, dep)
        if m != "mr-gui":
            f["crates/%s/src/lib.rs" % m] = "// %s\n" % m
    f["stub/slint/Cargo.toml"] = '[package]\nname = "slint"\nversion = "0.0.0"\nedition = "2021"\n'
    f["stub/slint/src/lib.rs"] = ""
    f["stub/extra/Cargo.toml"] = '[package]\nname = "extra"\nversion = "0.0.0"\nedition = "2021"\n'
    f["stub/extra/src/lib.rs"] = ""
    f["crates/mr-gui-ui/build.rs"] = "fn main() {}\n"
    f["crates/mr-gui/tests/t.rs"] = "fn main() {}\n"
    f["crates/mr-gui/examples/e.rs"] = "fn main() {}\n"
    for n in ["main", "zero_free", "child", "protocol", "diagnostics", "clipboard", "launcher", "args", "test_hooks",
              "save_load", "create_round", "round_fields", "shell"]:
        f["crates/mr-gui/src/%s.rs" % n] = ("fn main() {}\n" if n == "main" else "pub fn %s() {}\n" % n)
    f["crates/mr-gui/src/kit_readback/model.rs"] = "pub fn model() {}\n"
    f["crates/mr-gui/src/restore_round/public_scan.rs"] = "pub fn scan() {}\n"
    f["crates/refugium-words/src/shell.rs"] = 'pub const SHELL: &str = "Shell";\n'
    f["crates/refugium-words/src/wizard.rs"] = 'pub const TICK_OVERWRITE_FAILED: &str = "Overwrite failed";\n'
    f["crates/refugium-words/src/send.rs"] = 'pub const SEND: &str = "Send";\n'
    f["crates/refugium-bridge/src/route.rs"] = "pub enum Route { Dashboard }\n"
    f["crates/refugium-view/src/send/amounts.rs"] = "pub fn sum(a: u64, b: u64) -> u64 { a + b }\n"
    f["crates/refugium-node/src/rpc.rs"] = "pub fn rpc() {}\n"
    ui = "crates/mr-gui-ui/ui/"
    f[ui + "app.slint"] = 'import { Shell } from "shell.slint";\nexport { Shell }\n'
    f[ui + "bridge.slint"] = FX_BRIDGE
    f[ui + "shell.slint"] = FX_SHELL
    f[ui + "round/send.slint"] = FX_SEND
    f[ui + "round/modal.slint"] = 'export component Modal {\n    Text { text: "Close"; }\n}\n'
    f[ui + "widgets.slint"] = "export component Chip {\n    Rectangle { background: #112233; }\n}\n"
    f[ui + "yours/host.slint"] = "export component Host { }\n"
    f["studio-base.toml"] = fx_manifest()
    return f


FX_ENV = dict(
    os.environ,
    GIT_CONFIG_GLOBAL="/dev/null",
    GIT_CONFIG_NOSYSTEM="1",
    GIT_AUTHOR_NAME="zone-fixture",
    GIT_AUTHOR_EMAIL="zone-fixture@invalid",
    GIT_COMMITTER_NAME="zone-fixture",
    GIT_COMMITTER_EMAIL="zone-fixture@invalid",
)


def fx_git(path, *args):
    p = subprocess.run(["git", "-c", "commit.gpgsign=false", *args], cwd=path, capture_output=True, env=FX_ENV)
    if p.returncode != 0:
        raise Cannot("fixture git %s failed: %s" % (" ".join(args), p.stderr.decode(errors="replace").strip()))
    return p.stdout.decode()


class Repo:
    def __init__(self, path):
        self.path = path
        os.makedirs(path, exist_ok=True)
        fx_git(path, "init", "-q")

    def abs(self, rel):
        return os.path.join(self.path, rel)

    def write(self, rel, text):
        p = self.abs(rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb") as fh:
            fh.write(text if isinstance(text, bytes) else text.encode("utf-8"))

    def read(self, rel):
        with open(self.abs(rel), "rb") as fh:
            return fh.read().decode("utf-8")

    def replace(self, rel, old, new):
        t = self.read(rel)
        assert old in t, "fixture: %r not in %s" % (old, rel)
        self.write(rel, t.replace(old, new, 1))

    def remove(self, rel):
        os.remove(self.abs(rel))

    def move(self, old, new):
        os.makedirs(os.path.dirname(self.abs(new)), exist_ok=True)
        os.rename(self.abs(old), self.abs(new))

    def sha(self, rel):
        with open(self.abs(rel), "rb") as fh:
            return sha256_bytes(fh.read())

    def commit(self, msg="c"):
        fx_git(self.path, "add", "-A", "--force", ".")
        fx_git(self.path, "commit", "-q", "--allow-empty", "-m", msg)
        return self.head()

    def head(self):
        return fx_git(self.path, "rev-parse", "HEAD").strip()

    def relock(self):
        p = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.path, capture_output=True)
        if p.returncode != 0:
            raise Cannot("fixture: cargo generate-lockfile failed: %s" % p.stderr.decode(errors="replace").strip().splitlines()[-1:])

    def set_studio(self, made=None, records=None):
        if made is not None:
            self.write(".studio/made.json", json.dumps(made))
        if records is not None:
            self.write(".studio/overrides.json", json.dumps(records))


def fx_template(dest):
    """Write the base tree (with a Cargo.lock when cargo runs) into dest, no git."""
    for rel, text in fx_files().items():
        p = os.path.join(dest, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)
    p = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=dest, capture_output=True)
    if p.returncode != 0:
        # no lock: the manifest stage then cannot run; the check stage never needs one
        pass


def fx_repo(template, dest):
    shutil.copytree(template, dest)
    r = Repo(dest)
    r.commit("base")
    return r


def fx_record(path, kind, after, reason="because", rid="o-1", edit="Edit", via="cli", at="2026-12-21T00:00:00Z"):
    return {"id": rid, "path": path, "kind": kind, "address": "", "edit": edit, "reason": reason, "via": via,
            "at": at, "after": after}
# FIXTURE-END

# ---- the self-test (SP-8): 21 planted cases on a scratch repository ----
def _case_repo(tpl, root, name):
    return fx_repo(tpl, os.path.join(root, name))


def _finish(r, base, top_unused, free=(), made=None, records=None):
    """Commit the head files, then add .studio (made.json, overrides.json) and commit again; return head."""
    head = r.commit("head")
    m = made
    if m is None:
        m = {p: r.sha(p) for p in free}
    recs = records(r, base, head) if callable(records) else (records or [])
    r.set_studio(made=m, records=recs)
    return r.commit("studio")


def _st_cases():
    SEND = "crates/mr-gui-ui/ui/round/send.slint"
    BR = "crates/mr-gui-ui/ui/bridge.slint"
    SH = "crates/mr-gui-ui/ui/shell.slint"
    WID = "crates/mr-gui-ui/ui/widgets.slint"
    GLUE = "crates/mr-gui/src/shell.rs"
    AMT = "crates/refugium-view/src/send/amounts.rs"
    ZF = "crates/mr-gui/src/zero_free.rs"
    WIZ = "crates/refugium-words/src/wizard.rs"
    PASS = r"^zone check: PASS \("
    FAIL = r"^zone check: FAIL \("
    cases = {}

    def move_broadcast(r):
        r.replace(SEND, 'text: "Go";\n        clicked => { SendBridge.broadcast(); }',
                  'text: "Go";\n        clicked => { }')
        r.replace(SEND, 'text: "Mine";\n        clicked => { }',
                  'text: "Mine";\n        clicked => { SendBridge.broadcast(); }')

    def move_save(r):
        r.replace(SEND, 'text: "Save";\n        clicked => { SendBridge.save(); }',
                  'text: "Save";\n        clicked => { }')
        r.replace(SEND, 'text: "Go";\n        clicked => { }',
                  'text: "Go";\n        clicked => { SendBridge.save(); }')

    def st1(r, base, top):
        r.replace(WID, "#112233", "#445566")
        return dict(head=_finish(r, base, top, free=[WID]), code=0, has=[PASS])

    def st2(r, base, top):
        r.replace(AMT, "a + b", "a + b + 0")
        return dict(head=_finish(r, base, top), code=1, has=[r"^CORE %s: changed, and Studio never changes the core$" % re.escape(AMT), FAIL])

    def _glue_change(r):
        r.write(GLUE, "pub fn shell2() {}\n")

    def st3b(r, base, top):
        _glue_change(r)
        return dict(head=_finish(r, base, top), code=1, has=[r"^WARNED %s \(glue\): changed without an override$" % re.escape(GLUE)])

    def st4(r, base, top):
        _glue_change(r)
        recs = lambda rr, b, h: [fx_record(GLUE, "glue", rr.sha(GLUE))]
        return dict(head=_finish(r, base, top, records=recs), code=0, has=[PASS])

    def st5(r, base, top):
        _glue_change(r)
        recs = lambda rr, b, h: [fx_record(GLUE, "glue", rr.sha(GLUE), reason="  ")]
        return dict(head=_finish(r, base, top, records=recs), code=1,
                    has=[r"^REASON o-1 \(%s\): the override has no reason$" % re.escape(GLUE),
                         r"^WARNED %s \(glue\)" % re.escape(GLUE)])

    def st6(r, base, top):
        r.replace(BR, "callback save();", "callback save();\n    callback extra();")
        return dict(head=_finish(r, base, top, free=[BR]), code=1,
                    has=[r"^WARNED %s \(bridge\): changed without an override$" % re.escape(BR)])

    def st7(r, base, top):
        r.replace(SEND, 'text: "Send";', 'text: "Send now";')
        return dict(head=_finish(r, base, top, free=[SEND]), code=1,
                    has=[r"^WARNED %s \(funds-words\): changed without an override$" % re.escape(SEND)])

    def st8(r, base, top):
        r.replace(SH, "visible: root.current == Route.dashboard;", "visible: root.current == Route.wallet;")
        return dict(head=_finish(r, base, top, free=[SH]), code=1,
                    has=[r"^WARNED %s \(router\): changed without an override$" % re.escape(SH)])

    def st9(r, base, top):
        recs = lambda rr, b, h: [fx_record(GLUE, "glue", "0" * 64)]
        return dict(head=_finish(r, base, top, records=recs), code=0, has=[PASS])

    def st10(r, base, top):
        r.write("studio-base.toml", r.read("studio-base.toml") + "# edited\n")
        return dict(head=_finish(r, base, top), code=1, has=[r"^CORE studio-base\.toml: changed, and Studio never changes the core$"])

    def st12(r, base, top):
        r.replace(SH, "navigate(Route.send)", "navigate(Route.wallet)")
        return dict(head=_finish(r, base, top, free=[SH]), code=0, has=[PASS])

    def st13(r, base, top):
        r.replace(ZF, "zero_free", "zero_free2")
        recs = lambda rr, b, h: [fx_record(ZF, "glue", rr.sha(ZF))]
        return dict(head=_finish(r, base, top, records=recs), code=1,
                    has=[r"^CORE %s: changed, and Studio never changes the core$" % re.escape(ZF)])

    def st14(r, base, top):
        move_broadcast(r)
        head = _finish(r, base, top, made={})
        return dict(head=head, code=1, has=[r"^WARNED %s \(hand\): changed without an override$" % re.escape(SEND)],
                    nothas=[r"^WARNED (?!%s \(hand\))" % re.escape(SEND)])

    def st15(r, base, top):
        r.replace(WIZ, "Overwrite failed", "Could not overwrite")
        head = _finish(r, base, top, made={})
        return dict(head=head, code=1, has=[r"^WARNED %s \(hand\): changed without an override$" % re.escape(WIZ)])

    def st16(r, base, top):
        move_broadcast(r)
        return dict(head=_finish(r, base, top, free=[SEND]), code=0, has=[PASS])

    def st17(r, base, top):
        _glue_change(r)
        first = r.sha(GLUE)
        r.write(GLUE, "pub fn shell3() {}\n")
        recs = lambda rr, b, h: [fx_record(GLUE, "glue", first)]
        return dict(head=_finish(r, base, top, records=recs), code=1,
                    has=[r"^WARNED %s \(glue\): changed without an override$" % re.escape(GLUE)])

    def st18(r, base, top):
        move_broadcast(r)
        stale = r.sha(SEND)
        move_save(r)
        head = _finish(r, base, top, made={SEND: stale})
        return dict(head=head, code=1, has=[r"^WARNED %s \(hand\): changed without an override$" % re.escape(SEND)],
                    nothas=[r"^WARNED (?!%s \(hand\))" % re.escape(SEND)])

    def st19(r, base, top):
        r.replace(SEND, 'text: "Send";', 'text: "Send now";')
        recs = lambda rr, b, h: [fx_record(SEND, "funds-words", value_for(top, h, SEND, "funds-words"))]
        return dict(head=_finish(r, base, top, free=[SEND], records=recs), code=0, has=[PASS])

    def st20(r, base, top):
        r.replace(SEND, 'text: "Send";', 'text: "Send now";')
        recs = lambda rr, b, h: [fx_record(SEND, "funds-words", value_for(top, b, SEND, "funds-words"))]
        return dict(head=_finish(r, base, top, free=[SEND], records=recs), code=1,
                    has=[r"^WARNED %s \(funds-words\): changed without an override$" % re.escape(SEND)])

    def st21(r, base, top):
        r.replace(SEND, '@image-url("../img/send.png")', '@image-url("../img/other.png")')
        return dict(head=_finish(r, base, top, free=[SEND]), code=0, has=[PASS])

    for n, fn in [(1, st1), (2, st2), (3, st3b), (4, st4), (5, st5), (6, st6), (7, st7), (8, st8), (9, st9),
                  (10, st10), (12, st12), (13, st13), (14, st14), (15, st15), (16, st16), (17, st17),
                  (18, st18), (19, st19), (20, st20), (21, st21)]:
        cases[n] = fn
    return cases


def self_test(top):
    root = scratch_root(top)
    work = tempfile.mkdtemp(prefix="st-", dir=root)
    results = {}
    try:
        tpl = os.path.join(work, "template")
        os.makedirs(tpl)
        fx_template(tpl)
        cases = _st_cases()
        for n in range(1, 22):
            ok, why = False, ""
            try:
                if n == 11:
                    r = _case_repo(tpl, work, "st11")
                    c0, l0 = stage_manifest(r.path, "HEAD")
                    if c0 != 0:
                        why = "the unplanted manifest does not pass: %s" % l0[-3:]
                    else:
                        first = ("crates/refugium-view/src/**", "free", None)
                        r.write("studio-base.toml", fx_manifest(first_zone=first))
                        r.commit("plant")
                        code, lines = stage_manifest(r.path, "HEAD")
                        ok = code == 1 and any(l.startswith("MANIFEST ") for l in lines)
                        why = "" if ok else "exit %s, %s" % (code, lines[-3:])
                else:
                    r = _case_repo(tpl, work, "st%d" % n)
                    base = r.head()
                    spec = cases[n](r, base, r.path)
                    code, lines = run_check(r.path, base, spec["head"])
                    bad = []
                    if code != spec["code"]:
                        bad.append("exit %s, want %s" % (code, spec["code"]))
                    for pat in spec.get("has", []):
                        if not any(re.search(pat, l) for l in lines):
                            bad.append("no line matches %s" % pat)
                    for pat in spec.get("nothas", []):
                        if any(re.search(pat, l) for l in lines):
                            bad.append("a line matches %s" % pat)
                    ok = not bad
                    why = "; ".join(bad) + (" | " + " / ".join(lines[-4:]) if bad else "")
            except Cannot as e:
                why = "cannot run: %s" % e
            results[n] = ok
            print(("ok ST-%d" % n) if ok else ("FAIL ST-%d" % n))
            if not ok and why:
                print("  ST-%d: %s" % (n, why), file=sys.stderr)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return 0 if all(results.get(n) for n in range(1, 22)) else 1

# ---- git helpers ----
def git_top():
    p = run(["git", "rev-parse", "--show-toplevel"])
    if p.returncode != 0:
        raise Cannot("not inside a git worktree")
    return p.stdout.decode().strip()


def gitcmd(top, *args, input=None):
    return run(["git", *args], cwd=top, input=input)


def resolve(top, rev):
    if rev.startswith("-"):
        raise Usage("%s is not a revision" % rev)
    p = gitcmd(top, "rev-parse", "--verify", "--quiet", rev + "^{commit}")
    if p.returncode != 0:
        raise Cannot("commit %s not found" % rev)
    return p.stdout.decode().strip()


def blob(top, commit, path):
    p = gitcmd(top, "cat-file", "blob", "%s:%s" % (commit, path))
    return p.stdout if p.returncode == 0 else None


def tracked_paths(top, commit):
    p = gitcmd(top, "ls-tree", "-r", "-z", "--name-only", commit)
    if p.returncode != 0:
        raise Cannot("git ls-tree failed at %s" % commit)
    return sorted(set(x for x in p.stdout.decode("utf-8", "surrogateescape").split("\0") if x))


# ---- the manifest: schema, refusals (SP-7) ----
SECTIONS = [
    ("base", [("id", "str"), ("name", "str")]),
    ("ui", [("dir", "str"), ("entry", "str"), ("art_dir", "str"), ("yours_dir", "str"), ("yours_host", "str"),
            ("route_enum", "str"), ("router", "str")]),
    ("words", [("dirs", "strs"), ("prefer", "str"), ("skip_reach", "strs")]),
    ("screens", [("route_file", "str"), ("router_file", "str"), ("name_files", "strs")]),
    ("commands", [("check", "strs"), ("build", "strs"), ("binary", "str")]),
    ("funds", [("bridges", "strs"), ("guard_callbacks", "strs"), ("screens", "strs"), ("not_screens", "strs"),
               ("files", "strs")]),
    ("check", [("zone_script", "str")]),
]
CANNOT_USE = " has a value this Studio cannot use"
BARE = re.compile(r"^[A-Za-z0-9_-]+$")


def kn(k):
    return k if BARE.match(k) else '"' + k.replace("\\", "\\\\").replace('"', '\\"') + '"'


def show(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    return json.dumps(v, ensure_ascii=False)


def type_ok(v, ty):
    if ty == "str":
        return isinstance(v, str)
    return isinstance(v, list) and all(isinstance(x, str) for x in v)


def refusals(d):
    """Every refusal of SP-7 that applies, in the table's row order; within a row, missing keys in SP-7.1 order and
    the others in file order."""
    contract, miss, unk, bad = [], [], [], []
    if "contract" in d:
        v = d["contract"]
        if not (type(v) is int and v == 1):
            contract.append("contract is %s, and this Studio reads contract 1 only" % show(v))
    else:
        miss.append("contract is missing")
    sections = dict(SECTIONS)
    known = ["contract"] + [t for t, _ in SECTIONS] + ["crates", "deps", "zone"]
    for top, val in d.items():
        if top == "contract":
            continue
        if top not in known:
            unk.append("%s is not a key of contract 1" % kn(top))
        elif top in sections:
            if not isinstance(val, dict):
                bad.append(top + CANNOT_USE)
                continue
            types = dict(sections[top])
            for k, v in val.items():
                if k not in types:
                    unk.append("%s.%s is not a key of contract 1" % (top, kn(k)))
                elif not type_ok(v, types[k]):
                    bad.append("%s.%s%s" % (top, kn(k), CANNOT_USE))
        elif top == "crates":
            if not isinstance(val, dict):
                bad.append(top + CANNOT_USE)
                continue
            for k, v in val.items():
                if not (isinstance(v, str) and v in ZONE_NAMES):
                    bad.append("crates.%s%s" % (kn(k), CANNOT_USE))
        elif top == "deps":
            if not isinstance(val, dict):
                bad.append(top + CANNOT_USE)
                continue
            for k, v in val.items():
                if not type_ok(v, "strs"):
                    bad.append("deps.%s%s" % (kn(k), CANNOT_USE))
        elif top == "zone":
            if not isinstance(val, list) or not all(isinstance(e, dict) for e in val):
                bad.append("zone" + CANNOT_USE)
                continue
            for n, e in enumerate(val, 1):
                for k, v in e.items():
                    if k not in ("glob", "zone", "kind"):
                        unk.append("zone[%d].%s is not a key of contract 1" % (n, kn(k)))
                    elif k == "glob" and not isinstance(v, str):
                        bad.append("zone[%d].glob%s" % (n, CANNOT_USE))
                    elif k == "zone" and not (isinstance(v, str) and v in ZONE_NAMES):
                        bad.append("zone[%d].zone%s" % (n, CANNOT_USE))
                    elif k == "kind":
                        zone_ok = isinstance(e.get("zone"), str) and e["zone"] in ZONE_NAMES
                        if zone_ok and not (isinstance(v, str) and v in KINDS and e["zone"] == "warned"):
                            bad.append("zone[%d].kind%s" % (n, CANNOT_USE))
    for tab, keys in SECTIONS:
        if tab not in d:
            miss += ["%s.%s is missing" % (tab, k) for k, _ in keys]
        elif isinstance(d[tab], dict):
            miss += ["%s.%s is missing" % (tab, k) for k, _ in keys if k not in d[tab]]
    for tab in ("crates", "deps", "zone"):
        if tab not in d:
            miss.append("%s is missing" % tab)
    if isinstance(d.get("zone"), list):
        for n, e in enumerate(d["zone"], 1):
            if not isinstance(e, dict):
                continue
            for k in ("glob", "zone"):
                if k not in e:
                    miss.append("zone[%d].%s is missing" % (n, k))
            if e.get("zone") == "warned" and "kind" not in e:
                miss.append("zone[%d].kind is missing" % n)
    return contract + miss + unk + bad


def glob_re(g):
    out = []
    i = 0
    while i < len(g):
        if g.startswith("**", i):
            out.append(".*")
            i += 2
        elif g[i] == "*":
            out.append("[^/]*")
            i += 1
        else:
            out.append(re.escape(g[i]))
            i += 1
    return re.compile("".join(out) + r"\Z", re.S)


class Man:
    """A manifest that passed `refusals`."""

    def __init__(self, d):
        self.d = d
        self.ui_dir = d["ui"]["dir"].rstrip("/")
        self.yours = "%s/%s/" % (self.ui_dir, d["ui"]["yours_dir"].rstrip("/"))
        self.guards = set("RoundBridge." + g for g in d["funds"]["guard_callbacks"])
        self.funds_files = set(self.ui_dir + "/" + f for f in d["funds"]["files"])
        self.entries = [(glob_re(e["glob"]), e["zone"], e.get("kind")) for e in d["zone"]]
        self.crates = d["crates"]

    def zone_of(self, path):
        for rx, z, k in self.entries:
            if rx.match(path):
                return (z, k)
        best = None
        for dname, z in self.crates.items():
            if path.startswith(dname.rstrip("/") + "/") and (best is None or len(dname) > len(best[0])):
                best = (dname, z)
        if best:
            return (best[1], "glue" if best[1] == "warned" else None)
        return ("core", None)


def parse_toml(b):
    try:
        return tomllib.loads(b.decode("utf-8")), None
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e:
        return None, (str(e).splitlines() or [""])[0]


def read_man(top, commit, rev):
    b = blob(top, commit, "studio-base.toml")
    if b is None:
        raise Cannot("studio-base.toml is missing at %s" % rev)
    d, err = parse_toml(b)
    if d is None:
        raise Cannot("studio-base.toml at %s does not read as TOML (%s)" % (rev, err))
    ref = refusals(d)
    if ref:
        raise Cannot("studio-base.toml at %s is refused: %s" % (rev, ref[0]))
    return Man(d)


# ---- the manifest stage ----
def cargo_json(tree, *args):
    try:
        p = subprocess.run(["cargo", "metadata", "--format-version", "1", *args], cwd=tree, capture_output=True)
    except FileNotFoundError:
        raise Cannot("cargo not found")
    if p.returncode != 0:
        err = p.stderr.decode(errors="replace").strip().splitlines()
        raise Cannot("cargo metadata failed: %s" % (err[-1] if err else "no message"))
    return json.loads(p.stdout)


def workspace_info(top, commit):
    """({member dir: name}, {name: sorted direct normal dependency names}) of the tree at `commit`."""
    work = tempfile.mkdtemp(prefix="mf-", dir=scratch_root(top))
    try:
        tree = os.path.join(work, "tree")
        os.makedirs(tree)
        pr = subprocess.Popen(["git", "archive", "--format=tar", commit], cwd=top, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        with tarfile.open(fileobj=pr.stdout, mode="r|") as tf:
            tf.extractall(tree, filter="tar")
        pr.stdout.close()
        if pr.wait() != 0:
            raise Cannot("git archive failed at %s" % commit)
        nodeps = cargo_json(tree, "--locked", "--no-deps")
        full = cargo_json(tree, "--locked")
        root = nodeps["workspace_root"]
        members = {}
        for p in nodeps["packages"]:
            if p["id"] in nodeps["workspace_members"]:
                members[os.path.relpath(os.path.dirname(p["manifest_path"]), root)] = p["name"]
        deps = {}
        for p in full["packages"]:
            if p["id"] in full["workspace_members"]:
                deps[p["name"]] = sorted(set(x["name"] for x in p["dependencies"] if x.get("kind") is None))
        return members, deps
    finally:
        shutil.rmtree(work, ignore_errors=True)


def stage_manifest(top, rev):
    commit = resolve(top, rev)
    b = blob(top, commit, "studio-base.toml")
    if b is None:
        raise Cannot("studio-base.toml is missing at %s" % rev)
    d, err = parse_toml(b)
    problems = []
    if d is None:
        problems.append("MANIFEST it does not read as TOML (%s)" % err)
    else:
        problems += ["MANIFEST " + r for r in refusals(d)]
        problems += ["MANIFEST " + r for r in manifest_extra(top, commit, d)]
    last = "manifest: PASS" if not problems else "manifest: FAIL (%d problems)" % len(problems)
    return (0 if not problems else 1), problems + [last]


def manifest_extra(top, commit, d):
    tracked = tracked_paths(top, commit)
    tracked_set = set(tracked)
    members, deps_of = workspace_info(top, commit)
    crates = d.get("crates") if isinstance(d.get("crates"), dict) else {}
    crates = {k: v for k, v in crates.items() if isinstance(v, str)}
    zones = d.get("zone") if isinstance(d.get("zone"), list) else []
    out = []
    core_dirs = sorted(k for k, v in crates.items() if v == "core")
    live = []
    for n, e in enumerate(zones, 1):
        if isinstance(e, dict) and isinstance(e.get("glob"), str):
            live.append((n, e, glob_re(e["glob"])))
    for n, e, rx in live:
        z = e.get("zone")
        if not (isinstance(z, str) and z in ("free", "warned")):
            continue
        for cd in core_dirs:
            hits = [p for p in tracked if p.startswith(cd.rstrip("/") + "/") and rx.match(p)]
            if hits:
                out.append("zone[%d] (%s) makes %s %s, but %s is core" % (n, e["glob"], min(hits), z, cd))
    for dname in sorted(members):
        if dname not in crates:
            out.append("%s is a workspace member but not a key of [crates]" % dname)
    for k in sorted(crates):
        if k not in members:
            out.append("%s is a key of [crates] but not a workspace member" % k)
    deps = d.get("deps") if isinstance(d.get("deps"), dict) else {}
    for name in sorted(deps):
        want = deps[name]
        if not type_ok(want, "strs") or name not in deps_of:
            continue
        have = deps_of[name]
        if have != sorted(set(want)):
            out.append("%s depends on [%s] but [deps] says [%s]" % (name, ", ".join(have), ", ".join(sorted(want))))
    for name in sorted(deps):
        if name not in deps_of:
            out.append("%s is a key of [deps] but not a workspace crate" % name)
    funds = d.get("funds") if isinstance(d.get("funds"), dict) else {}
    ui = d.get("ui") if isinstance(d.get("ui"), dict) else {}
    if isinstance(ui.get("dir"), str) and type_ok(funds.get("files"), "strs"):
        for f in funds["files"]:
            if ui["dir"].rstrip("/") + "/" + f not in tracked_set:
                out.append("funds file %s does not exist" % f)
    if type_ok(funds.get("screens"), "strs") and type_ok(funds.get("not_screens"), "strs"):
        for i in sorted(set(funds["screens"]) & set(funds["not_screens"])):
            out.append("%s is in both [funds] screens and not_screens" % i)
    for n, e, rx in live:
        if not any(rx.match(p) for p in tracked):
            out.append("zone[%d] (%s) matches no tracked path" % (n, e["glob"]))
    return out


# ---- constructs C1-C5 (SP-3.2) ----
def block_comment_end(src, i):
    """The index after the `/* */` comment opening at i; Slint's block comments nest."""
    depth, j, n = 0, i + 2, len(src)
    while j < n:
        if src.startswith("*/", j):
            j += 2
            if depth == 0:
                return j
            depth -= 1
        elif src.startswith("/*", j):
            depth, j = depth + 1, j + 2
        else:
            j += 1
    return n


def line_comment_end(src, i):
    """The index of the CR or LF ending the `//` comment at i (len(src) if none), as in Slint's lexer."""
    m = re.compile(r"[\r\n]").search(src, i)
    return m.start() if m else len(src)


def string_end(src, j, comments):
    """The index of the quote closing the string whose body starts at j (len(src) if none). Code inside `\\{ }` may
    hold strings and comments; the comments' spans are appended to `comments`."""
    n = len(src)
    while j < n and src[j] != '"':
        if not src.startswith("\\{", j):
            j += 2 if src[j] == "\\" else 1
            continue
        j, depth = j + 2, 0
        while j < n and not (src[j] == "}" and depth == 0):
            if src[j] == '"':
                j = string_end(src, j + 1, comments) + 1
            elif src.startswith("//", j) or src.startswith("/*", j):
                k = line_comment_end(src, j) if src[j + 1] == "/" else block_comment_end(src, j)
                comments.append((j, k))
                j = k
            else:
                depth += {"{": 1, "}": -1}.get(src[j], 0)
                j += 1
        j += 1
    return min(j, n)


def scan_slint(src):
    """(clean, mask, lits): the text without // and /* */ comments; the same text with the inside of every string
    literal blanked (same length); the (start, end) of each literal's inside in `clean`."""
    clean, mask, lits = [], [], []
    pos = 0
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if c == '"':
            comments = []
            j = string_end(src, i + 1, comments)
            body, k = "", i + 1
            for a, b in sorted(comments):
                body, k = body + src[k:a], b
            body += src[k:j]
            closed = j < n
            q = '"' if closed else ""
            clean.append('"' + body + q)
            mask.append('"' + "\x01" * len(body) + q)
            lits.append((pos + 1, pos + 1 + len(body)))
            pos += 1 + len(body) + len(q)
            i = j + 1 if closed else n
        elif src.startswith("//", i):
            i = line_comment_end(src, i)
        elif src.startswith("/*", i):
            i = block_comment_end(src, i)
            if clean and re.match(r"[\w-]", clean[-1][-1:]) and re.match(r"[\w-]", src[i:i + 1]):
                clean.append(" ")
                mask.append(" ")
                pos += 1
        else:
            clean.append(c)
            mask.append(c)
            pos += 1
            i += 1
    return "".join(clean), "".join(mask), lits


def block_end(mask, i):
    depth = 0
    for j in range(i, len(mask)):
        c = mask[j]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return j + 1
    return len(mask)


def fold(s):
    return re.sub(r"\s+", " ", s)


ENUM_ROUTE = re.compile(r"(?<![\w-])enum\s+Route\s*\{")
GLOBAL_BRIDGE = re.compile(r"(?<![\w-])global\s+([A-Za-z_][\w-]*Bridge)\s*\{")
STRUCT = re.compile(r"(?<![\w-])struct\s+([A-Za-z_][\w-]*)\s*\{")
BRIDGE_TOKEN = re.compile(r"(?<![\w-])[\w-]*Bridge\.[a-z0-9-]+")
ROUTE_TOKEN = re.compile(r"(?<![\w.-])Route\.[\w-]+")
FIRST_ARG = re.compile(r"(?<![\w-])(?:navigate|leave|open)\s*\(\s*$")
IMPORT_FROM = re.compile(r"\s*import\b[^;]*?\bfrom\s*\Z|\s*import\s*\Z")
EMPTY = {"route": [""], "router": [], "bridge": [[], []], "funds-words": []}


class Ctx:
    """The files of one commit, read through git, with the extraction caches."""

    def __init__(self, top, commit, man):
        self.top, self.commit, self.man = top, commit, man
        self._blobs, self._scans, self._bridge = {}, {}, None
        self.peer = None

    def blob(self, path):
        if path not in self._blobs:
            self._blobs[path] = blob(self.top, self.commit, path)
        return self._blobs[path]

    def scan(self, path):
        if path not in self._scans:
            self._scans[path] = scan_slint(self.blob(path).decode("utf-8", "replace"))
        return self._scans[path]

    def bridge_text(self):
        """The inside of every `global <Name>Bridge` block of every .slint file under ui.dir."""
        if self._bridge is None:
            parts = []
            for p in tracked_paths_under(self.top, self.commit, self.man.ui_dir):
                if p.endswith(".slint"):
                    _, mask, _ = self.scan(p)
                    for m in GLOBAL_BRIDGE.finditer(mask):
                        parts.append(mask[m.end():block_end(mask, m.end() - 1) - 1])
            self._bridge = "\n".join(parts)
        return self._bridge


def tracked_paths_under(top, commit, d):
    p = gitcmd(top, "ls-tree", "-r", "-z", "--name-only", commit, "--", d)
    if p.returncode != 0:
        raise Cannot("git ls-tree failed at %s" % commit)
    return sorted(x for x in p.stdout.decode("utf-8", "surrogateescape").split("\0") if x)


def extract(ctx, path, kind):
    if ctx.blob(path) is None:
        return EMPTY[kind]
    clean, mask, lits = ctx.scan(path)
    if kind == "route":
        m = ENUM_ROUTE.search(mask)
        return [fold(clean[m.start():block_end(mask, m.end() - 1)])] if m else [""]
    if kind == "bridge":
        blocks = [fold(clean[m.start():block_end(mask, m.end() - 1)]) for m in GLOBAL_BRIDGE.finditer(mask)]
        bt = ctx.bridge_text() if ctx.peer is None else ctx.bridge_text() + "\n" + ctx.peer.bridge_text()
        for m in STRUCT.finditer(mask):
            if re.search(r"(?<![\w-])" + re.escape(m.group(1)) + r"(?![\w-])", bt):
                blocks.append(fold(clean[m.start():block_end(mask, m.end() - 1)]))
        tokens = [m.group(0) for m in BRIDGE_TOKEN.finditer(clean) if m.group(0) != "ShellBridge.navigate"]
        if path.startswith(ctx.man.yours):
            # the wallet's typing guards come with a field; on a screen of yours they are no wallet data
            tokens = [t for t in tokens if t not in ctx.man.guards]
        return [sorted(blocks), sorted(tokens)]
    if kind == "router":
        out = []
        for m in ROUTE_TOKEN.finditer(clean):
            pre = mask[max(0, m.start() - 80):m.start()]
            if FIRST_ARG.search(pre) and re.match(r"\s*[,)]", mask[m.end():m.end() + 40]):
                continue
            out.append(m.group(0))
        return sorted(out)
    if kind == "funds-words":
        out = []
        for a, b in lits:
            pre40 = mask[max(0, a - 41):a - 1]
            post = mask[b + 1:b + 41]
            semi = mask.rfind(";", 0, a - 1)
            if IMPORT_FROM.match(mask[semi + 1:a - 1]):
                continue
            if re.search(r"@image-url\(\s*\Z", pre40) and re.match(r"\s*[,)]", post):
                continue
            if re.search(r"(?<![\w-])YourScreens\.open\(\s*\Z", pre40) and re.match(r"\s*[,)]", post):
                continue
            out.append(clean[a:b])
        return sorted(out)
    raise ValueError(kind)


def json_hash(obj):
    return sha256_bytes(json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def file_value(b):
    return "deleted" if b is None else sha256_bytes(b)


Finding = collections.namedtuple("Finding", "path kind value")


def path_findings(path, zone, man, bctx, hctx, made):
    z, k = zone
    out = []
    hb = hctx.blob(path)
    if z == "warned":
        out.append(Finding(path, k, file_value(hb)))
    elif z == "free":
        if path.startswith(man.ui_dir + "/") and path.endswith(".slint"):
            kinds = ["route", "router", "bridge"] + (["funds-words"] if path in man.funds_files else [])
            for kind in kinds:
                b, h = extract(bctx, path, kind), extract(hctx, path, kind)
                if b != h:
                    out.append(Finding(path, kind, json_hash(h)))
        val = file_value(hb)
        if made.get(path) != val:
            out.append(Finding(path, "hand", val))
    return sorted(out, key=lambda f: KINDS.index(f.kind))


def value_for(top, commit, path, kind):
    """The value a record's `after` holds for (path, kind) at `commit`."""
    commit = resolve(top, commit)
    ctx = Ctx(top, commit, read_man(top, commit, commit))
    if kind in EMPTY:
        return json_hash(extract(ctx, path, kind))
    return file_value(ctx.blob(path))


# letters nobody sees (Unicode default-ignorable letters)
UNSEEN = "\u115f\u1160\u3164\uffa0"


def says(reason):
    """Whether a reason holds a letter or a digit that shows."""
    return isinstance(reason, str) and any(c.isalnum() and c not in UNSEEN for c in reason)


def read_json_file(top, commit, path, what):
    b = blob(top, commit, path)
    if b is None:
        return None
    try:
        return json.loads(b.decode("utf-8"))
    except (ValueError, UnicodeDecodeError):
        raise Cannot("%s is not readable." % what)


def changed_paths(top, base, head):
    p = gitcmd(top, "diff", "--name-status", "-M", "-z", base, head)
    if p.returncode != 0:
        raise Cannot("git diff failed: %s" % (p.stderr.decode(errors="replace").strip().splitlines() or ["no message"])[-1])
    toks = p.stdout.decode("utf-8", "surrogateescape").split("\0")
    paths, i = [], 0
    while i < len(toks) and toks[i]:
        st = toks[i]
        if st[0] in "RC":
            paths += toks[i + 1:i + 3]
            i += 3
        else:
            paths.append(toks[i + 1])
            i += 2
    return sorted(set(paths))


def run_check(top, base, head):
    bcommit, hcommit = resolve(top, base), resolve(top, head)
    man = read_man(top, bcommit, base)
    made = read_json_file(top, hcommit, ".studio/made.json", "made.json")
    if made is None:
        made = {}
    if not isinstance(made, dict) or not all(isinstance(v, str) for v in made.values()):
        raise Cannot("made.json is not readable.")
    records = read_json_file(top, hcommit, ".studio/overrides.json", "overrides.json")
    if records is None:
        records = []
    if not isinstance(records, list) or not all(isinstance(r, dict) for r in records):
        raise Cannot("overrides.json is not readable.")
    paths = [p for p in changed_paths(top, bcommit, hcommit) if not p.startswith(".studio/")]
    bctx, hctx = Ctx(top, bcommit, man), Ctx(top, hcommit, man)
    bctx.peer, hctx.peer = hctx, bctx
    problems, warned_files = [], 0
    for path in paths:
        zone = man.zone_of(path)
        if zone[0] == "core":
            problems.append("CORE %s: changed, and Studio never changes the core" % path)
            continue
        found = path_findings(path, zone, man, bctx, hctx, made)
        warned_files += 1 if found else 0
        for f in found:
            mine = [r for r in records if r.get("path") == f.path and r.get("kind") == f.kind]
            if any(says(r.get("reason")) and r.get("after") == f.value for r in mine):
                continue
            problems.append("WARNED %s (%s): changed without an override" % (f.path, f.kind))
    changed = set(paths)
    for r in records:
        if isinstance(r.get("path"), str) and r["path"] in changed and not says(r.get("reason")):
            problems.append("REASON %s (%s): the override has no reason" % (r.get("id", ""), r["path"]))
    if problems:
        return 1, problems + ["zone check: FAIL (%d problems)" % len(problems)]
    n = len(paths)
    return 0, ["zone check: PASS (%d files: %d free, %d warned with a reason)" % (n, n - warned_files, warned_files)]


def stage_zone(top, rev, paths):
    commit = resolve(top, rev)
    man = read_man(top, commit, rev)
    out = []
    for p in paths:
        if p.startswith(".studio/"):
            out.append("%s: not code" % p)
            continue
        z, k = man.zone_of(p)
        out.append("%s: %s" % (p, "warned (%s)" % k if z == "warned" else z))
    return 0, out


USAGE = [
    "usage: studio-zone-check.sh check --base REV --head REV",
    "       studio-zone-check.sh manifest [--rev REV]",
    "       studio-zone-check.sh zone [--rev REV] PATH...",
    "       studio-zone-check.sh --self-test",
]


def parse_args(argv):
    if not argv:
        raise Usage("no stage given")
    st, rest = argv[0], argv[1:]
    if st == "--self-test":
        if rest:
            raise Usage("--self-test takes no argument")
        return ("selftest",)
    if st not in ("check", "manifest", "zone"):
        raise Usage("unknown stage %s" % st)
    allowed = {"check": ["--base", "--head"], "manifest": ["--rev"], "zone": ["--rev"]}[st]
    opts, pos, i = {}, [], 0
    while i < len(rest):
        a = rest[i]
        if a in allowed:
            if i + 1 >= len(rest):
                raise Usage("%s needs a value" % a)
            opts[a] = rest[i + 1]
            i += 2
        elif a.startswith("--") and a != "--":
            raise Usage("unknown option %s" % a)
        else:
            pos.append(a)
            i += 1
    if st == "check":
        if pos:
            raise Usage("check takes no path")
        for a in ("--base", "--head"):
            if a not in opts:
                raise Usage("check needs %s" % a)
        return ("check", opts["--base"], opts["--head"])
    if st == "manifest":
        if pos:
            raise Usage("manifest takes no path")
        return ("manifest", opts.get("--rev", "HEAD"))
    if not pos:
        raise Usage("zone needs at least one path")
    return ("zone", opts.get("--rev", "HEAD"), pos)


def main(argv):
    try:
        cmd = parse_args(argv)
        if cmd[0] == "selftest":
            try:
                top = git_top()
            except Cannot:
                top = os.getcwd()
            return self_test(top)
        top = git_top()
        if cmd[0] == "check":
            code, lines = run_check(top, cmd[1], cmd[2])
        elif cmd[0] == "manifest":
            code, lines = stage_manifest(top, cmd[1])
        else:
            code, lines = stage_zone(top, cmd[1], cmd[2])
    except Usage as e:
        for l in USAGE:
            print(l, file=sys.stderr)
        print("studio-zone-check: %s" % e, file=sys.stderr)
        return EXIT_USAGE
    except Cannot as e:
        print(str(e), file=sys.stderr)
        return EXIT_CANNOT
    for l in lines:
        print(l)
    return code


sys.exit(main(sys.argv[1:]))
PY
