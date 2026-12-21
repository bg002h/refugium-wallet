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


# ---- RED stub: the stages are not built yet ----
def run_check(top, base, head):
    return 1, []


def stage_manifest(top, rev):
    return 1, []


def value_for(top, commit, path, kind):
    return "0" * 64


def main(argv):
    if argv == ["--self-test"]:
        p = run(["git", "rev-parse", "--show-toplevel"])
        top = p.stdout.decode().strip() if p.returncode == 0 else os.getcwd()
        return self_test(top)
    print("studio-zone-check: this stage is not built yet", file=sys.stderr)
    return 1


sys.exit(main(sys.argv[1:]))
PY
