#!/usr/bin/env bash
# studio-zone-check-test.sh: the rows of the zone check's own tests (the P0 plan's zx_ rows), run against
# scripts/studio-zone-check.sh. Python 3 inside bash, standard library only. The fixture (a small
# wallet-shaped git repository) is read out of the zone script, between its FIXTURE markers, so the
# self-test and these rows build the same tree.
#
# usage: scripts/studio-zone-check-test.sh ROW | all
#   ROW: usage | cannot-run | made-json | last-line | rename | studio-dir | manifest SUB | read-at-base |
#        zone-stage | c1 | c2 | c3 | c4 | c5 | comments | vectors | deleted | hand | reason
#   SUB: core-dir | member | key | deps | funds-file | overlap | glob | engine
# prints "ok <row>" or "FAIL <row>: <why>" per row; exit 0 when every row passed, 1 when one failed,
# 2 bad usage, 3 cannot run (git, python3 or cargo missing).
#
# Scratch repositories live under ${STUDIO_ZONE_SCRATCH:-<repo>/target/studio-zone-test}, never /tmp.
set -u
command -v git >/dev/null 2>&1 || { echo "studio-zone-check-test: cannot run: git not found" >&2; exit 3; }
command -v python3 >/dev/null 2>&1 || { echo "studio-zone-check-test: cannot run: python3 not found" >&2; exit 3; }
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
top=$(git -C "$here" rev-parse --show-toplevel 2>/dev/null) || { echo "studio-zone-check-test: cannot run: not in a git worktree" >&2; exit 3; }
export ZC_SCRIPT="$here/studio-zone-check.sh" ZC_TOP="$top"
exec python3 -I - "$@" <<'PY'
import os
import sys

ZC = os.environ["ZC_SCRIPT"]
TOP = os.environ["ZC_TOP"]
_src = open(ZC, encoding="utf-8").read()
exec(compile(_src[_src.index("# FIXTURE-BEGIN"):_src.index("# FIXTURE-END")], "fixture", "exec"))

WORK = None
TPL = None
SEND = "crates/mr-gui-ui/ui/round/send.slint"
BR = "crates/mr-gui-ui/ui/bridge.slint"
SH = "crates/mr-gui-ui/ui/shell.slint"
MODAL = "crates/mr-gui-ui/ui/round/modal.slint"
WID = "crates/mr-gui-ui/ui/widgets.slint"
GLUE = "crates/mr-gui/src/shell.rs"
SAVE = "crates/mr-gui/src/save_load.rs"
AMT = "crates/refugium-view/src/send/amounts.rs"
CORE_LINE = "CORE %s: changed, and Studio never changes the core"


def A(obj):
    """The `after` of a construct finding: sha256 of its compact JSON (the spec's rule, written out here)."""
    return sha256_bytes(json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def setup():
    global WORK, TPL
    if WORK:
        return
    root = os.environ.get("STUDIO_ZONE_SCRATCH") or os.path.join(TOP, "target", "studio-zone-test")
    os.makedirs(root, exist_ok=True)
    WORK = tempfile.mkdtemp(prefix="zt-", dir=root)
    os.environ["STUDIO_ZONE_SCRATCH"] = os.path.join(WORK, "zs")
    TPL = os.path.join(WORK, "template")
    os.makedirs(TPL)
    fx_template(TPL)
    FX_ENV["STUDIO_ZONE_SCRATCH"] = os.environ["STUDIO_ZONE_SCRATCH"]


_n = [0]


def mk():
    setup()
    _n[0] += 1
    return fx_repo(TPL, os.path.join(WORK, "r%d" % _n[0]))


def zc(r, *args):
    p = subprocess.run(["bash", ZC, *args], cwd=r.path, capture_output=True, env=FX_ENV)
    return p.returncode, p.stdout.decode().splitlines(), p.stderr.decode().splitlines()


def chk(r, base, head):
    return zc(r, "check", "--base", base, "--head", head)


def finish(r, free=(), made=None, records=()):
    """Commit the head files, then .studio/made.json (default: each path of `free` at its head sha) and the records."""
    r.commit("head")
    m = {p: r.sha(p) for p in free} if made is None else made
    r.set_studio(made=m, records=list(records))
    return r.commit("studio")


def need(cond, msg):
    if not cond:
        raise AssertionError(msg)


def eq(got, want, what):
    if got != want:
        raise AssertionError("%s: got %r, want %r" % (what, got, want))


def lastline(lines):
    return lines[-1] if lines else ""


def warned(path, kind):
    return "WARNED %s (%s): changed without an override" % (path, kind)


def expect_check(r, base, head, code, lines_has=(), exact_last=None, absent=()):
    c, out, err = chk(r, base, head)
    need(c == code, "exit %s, want %s; out %r err %r" % (c, code, out[-4:], err[-2:]))
    for l in lines_has:
        need(l in out, "missing line %r in %r" % (l, out))
    for l in absent:
        need(l not in out, "unexpected line %r" % l)
    if exact_last is not None:
        eq(lastline(out), exact_last, "last line")
    return out


# ---- rows ----
def row_usage():
    r = mk()
    for args in ([], ["bogus"], ["check"], ["check", "--head", "HEAD"], ["check", "--base", "HEAD"], ["manifest", "--bad"],
                 ["zone"], ["--self-test", "extra"]):
        c, out, err = zc(r, *args)
        need(c == 2, "args %r: exit %s, want 2" % (args, c))
        need(err and err[-1].strip() != "", "args %r: no last stderr line" % (args,))


def row_cannot_run():
    r = mk()
    c, out, err = zc(r, "check", "--base", "0000000", "--head", "HEAD")
    need(c == 3 and err and "0000000" in err[-1], "missing commit: exit %s err %r" % (c, err[-2:]))
    c, out, err = zc(r, "manifest", "--rev", "nope")
    need(c == 3 and err and "nope" in err[-1], "manifest --rev nope: exit %s err %r" % (c, err[-2:]))
    r.remove("studio-base.toml")
    nomanifest = r.commit("no manifest")
    r.write("crates/mr-gui-ui/ui/img/a.png", "x")
    head = r.commit("png")
    c, out, err = chk(r, nomanifest, head)
    need(c == 3 and err and "studio-base.toml" in err[-1], "base without manifest: exit %s err %r" % (c, err[-2:]))


def row_made_json():
    for body in ("[]", '{"a":1}', "{", ""):
        r = mk()
        base = r.head()
        r.write("crates/mr-gui-ui/ui/img/a.png", "x")
        r.write(".studio/made.json", body)
        head = r.commit("head")
        c, out, err = chk(r, base, head)
        need(c == 3, "made.json %s: exit %s" % (body, c))
        eq(out, [], "stdout for made.json %s" % body)
        eq(err[-1:] if err else [], ["made.json is not readable."], "last stderr line for %s" % body)
    for body in ("{", "[]", "[1]"):
        r = mk()
        base = r.head()
        r.write("crates/mr-gui-ui/ui/img/a.png", "x")
        r.set_studio(made={"crates/mr-gui-ui/ui/img/a.png": r.sha("crates/mr-gui-ui/ui/img/a.png")})
        r.write(".studio/overrides.json", body)
        head = r.commit("head")
        c, out, err = chk(r, base, head)
        need(c == (0 if body == "[]" else 3), "overrides.json %s: exit %s" % (body, c))
        if c == 3:
            eq(err[-1:], ["overrides.json is not readable."], "last stderr line for overrides %s" % body)
    r = mk()
    base = r.head()
    r.write("crates/mr-gui-ui/ui/img/a.png", "x")
    head = r.commit("head")
    out = expect_check(r, base, head, 1, lines_has=[warned("crates/mr-gui-ui/ui/img/a.png", "hand")])
    eq(lastline(out), "zone check: FAIL (1 problems)", "missing made.json: no entries")


def row_last_line():
    r = mk()
    base = r.head()
    r.replace(WID, "#112233", "#445566")
    r.write("crates/mr-gui-ui/ui/img/a.png", "x")
    r.write(GLUE, "pub fn shell2() {}\n")
    head = finish(r, free=[WID, "crates/mr-gui-ui/ui/img/a.png"], records=[fx_record(GLUE, "glue", r.sha(GLUE))])
    expect_check(r, base, head, 0, exact_last="zone check: PASS (3 files: 2 free, 1 warned with a reason)")
    # a failing tree: one CORE, one unmet WARNED, one WARNED whose record has an empty reason
    r = mk()
    base = r.head()
    r.replace(AMT, "a + b", "a + b + 0")
    r.write(GLUE, "pub fn shell2() {}\n")
    r.write(SAVE, "pub fn save2() {}\n")
    head = finish(r, records=[fx_record(SAVE, "secret", r.sha(SAVE), reason="", rid="o-7")])
    out = expect_check(r, base, head, 1, lines_has=[
        CORE_LINE % AMT,
        warned(GLUE, "glue"),
        warned(SAVE, "secret"),
        "REASON o-7 (%s): the override has no reason" % SAVE,
    ])
    eq(lastline(out), "zone check: FAIL (4 problems)", "FAIL count counts REASON lines")
    eq(len(out), 5, "one line per problem and the last line")


def row_rename():
    r = mk()
    base = r.head()
    r.move(AMT, "crates/mr-gui-ui/ui/round/amounts.slint")
    new = "crates/mr-gui-ui/ui/round/amounts.slint"
    head = finish(r, free=[new])
    out = expect_check(r, base, head, 1, lines_has=[CORE_LINE % AMT], absent=[CORE_LINE % new])
    r = mk()
    base = r.head()
    r.move(MODAL, "crates/refugium-node/src/modal.rs")
    new = "crates/refugium-node/src/modal.rs"
    head = finish(r, made={MODAL: "deleted"})
    expect_check(r, base, head, 1, lines_has=[CORE_LINE % new], absent=[CORE_LINE % MODAL])


def row_studio_dir():
    r = mk()
    base = r.head()
    head = finish(r, made={}, records=[fx_record(GLUE, "glue", "0" * 64)])
    expect_check(r, base, head, 0, exact_last="zone check: PASS (0 files: 0 free, 0 warned with a reason)")
    r = mk()
    base = r.head()
    r.write("crates/mr-gui-ui/ui/img/a.png", "x")
    head = finish(r, free=["crates/mr-gui-ui/ui/img/a.png"], records=[])
    expect_check(r, base, head, 0, exact_last="zone check: PASS (1 files: 1 free, 0 warned with a reason)")
    r = mk()
    base = r.head()
    r.write(".studio/flags.json", "[]")
    head = r.commit("only studio")
    expect_check(r, base, head, 0, exact_last="zone check: PASS (0 files: 0 free, 0 warned with a reason)")


# ---- manifest rows ----
def mrun(r):
    return zc(r, "manifest")


def manifest_expect(r, lines, code=1):
    c, out, err = mrun(r)
    need(c == code, "exit %s, want %s; out %r err %r" % (c, code, out, err[-2:]))
    eq(out, lines, "manifest output")


def manifest_with(r, text):
    r.write("studio-base.toml", text)
    r.commit("manifest")


def m_baseline():
    r = mk()
    manifest_expect(r, ["manifest: PASS"], code=0)


def m_core_dir():
    r = mk()
    manifest_with(r, fx_manifest(zones=FX_ZONES + [("crates/refugium-node/src/rpc.rs", "free", None)]))
    manifest_expect(r, ["MANIFEST zone[28] (crates/refugium-node/src/rpc.rs) makes crates/refugium-node/src/rpc.rs free, but crates/refugium-node is core",
                        "manifest: FAIL (1 problems)"])


def m_member():
    r = mk()
    r.write("crates/more/Cargo.toml", '[package]\nname = "more"\nversion = "0.0.0"\nedition = "2021"\n')
    r.write("crates/more/src/lib.rs", "")
    r.replace("Cargo.toml", '"crates/mr-gui",', '"crates/mr-gui", "crates/more",')
    r.relock()
    r.commit("member")
    manifest_expect(r, ["MANIFEST crates/more is a workspace member but not a key of [crates]", "manifest: FAIL (1 problems)"])


def m_key():
    r = mk()
    manifest_with(r, fx_manifest(crates_extra=[("crates/ghost", "free")]))
    manifest_expect(r, ["MANIFEST crates/ghost is a key of [crates] but not a workspace member", "manifest: FAIL (1 problems)"])


def m_deps():
    r = mk()
    r.write("crates/refugium-bridge/Cargo.toml",
            '[package]\nname = "refugium-bridge"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n'
            'refugium-words = { path = "../refugium-words" }\nextra = { path = "../../stub/extra" }\n')
    # a crate with no [deps] entry is not checked, whatever it depends on
    r.write("crates/mr-gui/Cargo.toml",
            '[package]\nname = "mr-gui"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n'
            'refugium-words = { path = "../refugium-words" }\n')
    # a dev-dependency is not counted
    r.write("crates/refugium-words/Cargo.toml",
            '[package]\nname = "refugium-words"\nversion = "0.0.0"\nedition = "2021"\n\n[dev-dependencies]\n'
            'extra = { path = "../../stub/extra" }\n')
    r.relock()
    r.commit("deps")
    manifest_expect(r, ["MANIFEST refugium-bridge depends on [extra, refugium-words] but [deps] says [refugium-words]",
                        "manifest: FAIL (1 problems)"])
    # a [deps] key that names no workspace crate (a misspelt crate) is refused, after the depends-on lines
    manifest_with(r, fx_manifest().replace('"refugium-words" = []', '"refugium-words" = []\n"refugium-word" = ["serde"]'))
    manifest_expect(r, ["MANIFEST refugium-bridge depends on [extra, refugium-words] but [deps] says [refugium-words]",
                        "MANIFEST refugium-word is a key of [deps] but not a workspace crate",
                        "manifest: FAIL (2 problems)"])


def m_funds_file():
    r = mk()
    manifest_with(r, fx_manifest(funds_files=["round/send.slint", "round/missing.slint"]))
    manifest_expect(r, ["MANIFEST funds file round/missing.slint does not exist", "manifest: FAIL (1 problems)"])


def m_overlap():
    r = mk()
    manifest_with(r, fx_manifest().replace('not_screens = ["start"]', 'not_screens = ["round-send"]'))
    manifest_expect(r, ["MANIFEST round-send is in both [funds] screens and not_screens", "manifest: FAIL (1 problems)"])


def m_glob():
    r = mk()
    manifest_with(r, fx_manifest(zones=FX_ZONES + [("crates/mr-gui/src/nothing.rs", "warned", "glue")]))
    manifest_expect(r, ["MANIFEST zone[28] (crates/mr-gui/src/nothing.rs) matches no tracked path", "manifest: FAIL (1 problems)"])
    # a glob that matches only an untracked file still matches nothing
    r = mk()
    manifest_with(r, fx_manifest(zones=FX_ZONES + [("crates/mr-gui/src/untracked.rs", "warned", "glue")]))
    r.write("crates/mr-gui/src/untracked.rs", "")
    manifest_expect(r, ["MANIFEST zone[28] (crates/mr-gui/src/untracked.rs) matches no tracked path", "manifest: FAIL (1 problems)"])


def m_engine():
    r = mk()
    t = fx_manifest().replace("contract = 1", "contract = 2").replace('\ndir = "crates/mr-gui-ui/ui"\n', "\n").replace('id = "fixture"', 'id = "fixture"\ncolour = "x"')
    manifest_with(r, t)
    manifest_expect(r, ["MANIFEST contract is 2, and this Studio reads contract 1 only",
                        "MANIFEST ui.dir is missing",
                        "MANIFEST base.colour is not a key of contract 1",
                        "manifest: FAIL (3 problems)"])
    plants = []
    z = list(FX_ZONES)
    plants.append(("ui.dir", fx_manifest().replace('\ndir = "crates/mr-gui-ui/ui"\n', "\ndir = 3\n"),
                   "MANIFEST ui.dir has a value this Studio cannot use"))
    z12 = list(z)
    z12[11] = (z[11][0], "fre", "route")
    plants.append(("zone[12].zone", fx_manifest(zones=z12), "MANIFEST zone[12].zone has a value this Studio cannot use"))
    z12 = list(z)
    z12[11] = (z[11][0], "warned", "x")
    plants.append(("zone[12].kind", fx_manifest(zones=z12), "MANIFEST zone[12].kind has a value this Studio cannot use"))
    z1 = list(z)
    z1[0] = (z[0][0], "core", "route")
    plants.append(("zone[1].kind", fx_manifest(zones=z1), "MANIFEST zone[1].kind has a value this Studio cannot use"))
    z12 = list(z)
    z12[11] = (z[11][0], "warned", None)
    plants.append(("zone[12].kind missing", fx_manifest(zones=z12), "MANIFEST zone[12].kind is missing"))
    plants.append(("crates value", fx_manifest().replace('"crates/refugium-view" = "core"', '"crates/refugium-view" = "fre"'),
                   'MANIFEST crates."crates/refugium-view" has a value this Studio cannot use'))
    for name, text, line in plants:
        r = mk()
        manifest_with(r, text)
        try:
            manifest_expect(r, [line, "manifest: FAIL (1 problems)"])
        except AssertionError as e:
            raise AssertionError("plant %s: %s" % (name, e))
    r = mk()
    manifest_with(r, "this is = = not toml\n")
    c, out, err = mrun(r)
    need(c == 1 and len(out) == 2, "not TOML: exit %s out %r" % (c, out))
    need(out[0].startswith("MANIFEST it does not read as TOML (") and out[0].endswith(")"), "not TOML line %r" % out[0])
    eq(out[1], "manifest: FAIL (1 problems)", "not TOML last line")


def row_manifest(sub=None):
    subs = {"core-dir": m_core_dir, "member": m_member, "key": m_key, "deps": m_deps, "funds-file": m_funds_file,
            "overlap": m_overlap, "glob": m_glob, "engine": m_engine, "baseline": m_baseline}
    if sub not in subs:
        raise SystemExit(usage())
    subs[sub]()


def row_read_at_base():
    r = mk()
    base = r.head()
    first = ("crates/refugium-view/src/**", "free", None)
    r.write("studio-base.toml", fx_manifest(first_zone=first))
    r.replace(AMT, "a + b", "a + b + 0")
    head = finish(r, made={})
    c, out, err = chk(r, base, head)
    need(c == 1, "exit %s" % c)
    eq(sorted(out[:-1]), sorted([CORE_LINE % AMT, CORE_LINE % "studio-base.toml"]), "problem lines")
    eq(lastline(out), "zone check: FAIL (2 problems)", "last line")


def row_zone_stage():
    r = mk()
    want = [
        ("crates/mr-gui-ui/ui/round/send.slint", "free"),
        ("crates/mr-gui-ui/ui/img/x.png", "free"),
        ("crates/mr-gui-ui/ui/app.slint", "warned (bridge)"),
        ("crates/mr-gui-ui/build.rs", "core"),
        ("crates/mr-gui-ui/src/lib.rs", "core"),
        ("crates/mr-gui-ui/Cargo.toml", "core"),
        ("crates/mr-gui-ui/ui/bridge.slint", "free"),
        ("crates/mr-gui-ui/ui/shell.slint", "free"),
        ("crates/refugium-bridge/src/route.rs", "warned (route)"),
        ("crates/refugium-bridge/src/lib.rs", "core"),
        ("crates/refugium-bridge/Cargo.toml", "core"),
        ("crates/refugium-bridge/src/other.rs", "warned (glue)"),
        ("crates/refugium-words/src/shell.rs", "free"),
        ("crates/refugium-words/src/wizard.rs", "free"),
        ("crates/refugium-words/src/send.rs", "warned (funds-words)"),
        ("crates/refugium-words/src/lib.rs", "core"),
        ("crates/mr-gui/src/main.rs", "core"),
        ("crates/mr-gui/src/zero_free.rs", "core"),
        ("crates/mr-gui/src/child.rs", "core"),
        ("crates/mr-gui/src/protocol.rs", "core"),
        ("crates/mr-gui/src/diagnostics.rs", "core"),
        ("crates/mr-gui/src/clipboard.rs", "core"),
        ("crates/mr-gui/src/launcher.rs", "core"),
        ("crates/mr-gui/src/args.rs", "core"),
        ("crates/mr-gui/src/test_hooks.rs", "core"),
        ("crates/mr-gui/src/kit_readback/model.rs", "core"),
        ("crates/mr-gui/src/save_load.rs", "warned (secret)"),
        ("crates/mr-gui/src/create_round.rs", "warned (secret)"),
        ("crates/mr-gui/src/round_fields.rs", "warned (secret)"),
        ("crates/mr-gui/src/restore_round/public_scan.rs", "warned (secret)"),
        ("crates/mr-gui/src/shell.rs", "warned (glue)"),
        ("crates/mr-gui/src/other/deep.rs", "warned (glue)"),
        ("crates/mr-gui/build.rs", "core"),
        ("crates/mr-gui/tests/t.rs", "core"),
        ("crates/mr-gui/examples/e.rs", "core"),
        ("crates/mr-gui/Cargo.toml", "core"),
        ("crates/refugium-view/src/lib.rs", "core"),
        ("crates/refugium-view/src/texts.rs", "core"),
        ("crates/refugium-node/src/rpc.rs", "core"),
        ("studio-base.toml", "core"),
        ("Cargo.toml", "core"),
        ("Cargo.lock", "core"),
        ("third_party/x/y.rs", "core"),
        ("fuzz/a.rs", "core"),
        ("ci/run.sh", "core"),
        ("scripts/a.sh", "core"),
        (".github/workflows/ci.yml", "core"),
        ("flake.nix", "core"),
        ("design/x.md", "core"),
        ("something/else.txt", "core"),
        (".studio/overrides.json", "not code"),
        (".studio/made.json", "not code"),
    ]
    c, out, err = zc(r, "zone", *[p for p, _ in want])
    need(c == 0, "exit %s err %r" % (c, err[-2:]))
    eq(out, ["%s: %s" % (p, z) for p, z in want], "zone lines")
    # --rev reads the manifest at that revision
    c, out, err = zc(r, "zone", "--rev", "HEAD", "crates/mr-gui/src/shell.rs")
    eq((c, out), (0, ["crates/mr-gui/src/shell.rs: warned (glue)"]), "zone --rev HEAD")
    # first matching [[zone]] entry wins (entry 9 free before entry 11 warned): shell.rs above; the longest
    # [crates] prefix wins when no entry matches
    r = mk()
    manifest_with(r, fx_manifest(crates_extra=[("crates/refugium-bridge/src/inner", "free")]))
    c, out, err = zc(r, "zone", "crates/refugium-bridge/src/inner/x.rs", "crates/refugium-bridge/src/outer.rs")
    eq(out, ["crates/refugium-bridge/src/inner/x.rs: free", "crates/refugium-bridge/src/outer.rs: warned (glue)"], "longest prefix")
    # a construct row: a .slint file holding the construct prints its file's zone
    r.write("crates/mr-gui-ui/ui/round/c.slint", "export global SendBridge { x }\nexport enum Route { a }\n")
    r.commit("c")
    c, out, err = zc(r, "zone", "crates/mr-gui-ui/ui/round/c.slint")
    eq(out, ["crates/mr-gui-ui/ui/round/c.slint: free"], "construct file")


# ---- construct rows ----
def construct_change(edit, free=(), made_for=None, code=1, kinds=(), others=(), before=None):
    """One fixture repo: optional `before` edit committed as part of the base, then `edit`; no records."""
    r = mk()
    if before:
        before(r)
        r.commit("before")
    base = r.head()
    edit(r)
    changed = list(free)
    head = finish(r, free=changed)
    c, out, err = chk(r, base, head)
    need(c == code, "exit %s, want %s: %r" % (c, code, out[-4:]))
    got = sorted(l for l in out if l.startswith("WARNED "))
    want = sorted(warned(p, k) for p, k in kinds)
    eq(got, want, "WARNED lines")
    return out


def row_c1():
    def add_variant(r):
        r.replace(BR, "dashboard, wallet, send }", "dashboard, wallet, send, extra }")
    construct_change(add_variant, free=[BR], kinds=[(BR, "route")])

    def spacing(r):
        r.replace(BR, "export enum Route { dashboard, wallet, send }", "export enum Route {\n    dashboard,\n   wallet,   send\n}")
    construct_change(spacing, free=[BR], code=0)
    # a file without the enum: the after value hashes [""]
    for given, ok in ((A([""]), True), (A(["x"]), False)):
        r = mk()
        base = r.head()
        r.replace(BR, "export enum Route { dashboard, wallet, send }\n", "")
        head = finish(r, free=[BR], records=[fx_record(BR, "route", given)])
        if ok:
            expect_check(r, base, head, 0)
        else:
            expect_check(r, base, head, 1, lines_has=[warned(BR, "route")])


def row_c2():
    construct_change(lambda r: r.replace(BR, "sats: int,", "sats: int,\n    pending: bool,"), free=[BR], kinds=[(BR, "bridge")])
    construct_change(lambda r: r.replace(BR, "text: string,", "text: string,\n    more: bool,"), free=[BR], code=0)
    # a struct named only in the base's bridge blocks, its file restyled: no (bridge) line for that file
    def drop_pending(r):
        r.replace(WID, "#112233", "#445566")
        r.replace(BR, "    in property <Pending> pending;\n", "")

    def name_pending(r):
        r.write(WID, r.read(WID) + "export struct Pending {\n    x: int,\n}\n")
        r.replace(BR, "    in property <Amount> total;\n", "    in property <Amount> total;\n    in property <Pending> pending;\n")
    # the bridge file lost a property, so it alone is (bridge); the restyled struct file is not
    construct_change(drop_pending, free=[WID, BR], kinds=[(BR, "bridge")], before=name_pending)


def row_c3():
    construct_change(lambda r: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        clicked-2 => { SendBridge.broadcast(); }'),
                     free=[SEND], kinds=[(SEND, "bridge")])
    construct_change(lambda r: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        clicked-2 => { ShellBridge.navigate(Route.dashboard); }'),
                     free=[SEND], code=0)
    construct_change(lambda r: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        tip: SendBridge.balance-2;'),
                     free=[SEND], kinds=[(SEND, "bridge")])
    construct_change(lambda r: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        tip: SendBridge.Upper;'),
                     free=[SEND], code=0)
    # the wallet's typing guards on a screen of yours are no wallet data; there every other member is, and so is
    # a guard on a screen of the wallet, and a callback of the guards' bridge that is no guard: (bridge)
    mine = "crates/mr-gui-ui/ui/yours/a.slint"
    for path, call, kinds in ((mine, "RoundBridge.guard(self.text)", []), (SEND, "RoundBridge.guard(self.text)", [(SEND, "bridge")]),
                              (mine, "SendBridge.guard(self.text)", [(mine, "bridge")]),
                              (mine, "RoundBridge.guard-x(self.text)", [(mine, "bridge")])):
        def plant(r, path=path, call=call):
            if path == mine:
                r.write(mine, "export component A { edited => { %s; } }\n" % call)
            else:
                r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        edited => { %s; }' % call)
        construct_change(plant, free=[path], code=1 if kinds else 0, kinds=kinds)
    # a Bridge token inside a string interpolation is code: (bridge)
    construct_change(lambda r: r.replace(MODAL, '"Close"', '"Close \\{SendBridge.balance}"'), free=[MODAL], kinds=[(MODAL, "bridge")])
    # a Route token inside a string interpolation is code: (router)
    construct_change(lambda r: r.replace(MODAL, '"Close"', '"Close \\{Route.send}"'), free=[MODAL], kinds=[(MODAL, "router")])


    # a string nested in `\\{ }`, or a `*/` closing only an inner comment, hides no token: (bridge)
    for hide in ('tip: "\\{"//"}";', 'tip: "\\{"/*"}";', '/* /* */ " */ tip: "//";'):
        construct_change(lambda r, h=hide: r.replace(SEND, h, h + ' clicked => { SendBridge.broadcast(); }'),
                         free=[SEND], kinds=[(SEND, "bridge")], before=lambda r, h=hide: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        %s' % h))
    # a bare CR ends a `//` comment, as in Slint's lexer, at top level and inside `\\{ }`: (bridge)
    for hide in ('// x\r', 'tip: "\\{1 // x\r}";'):
        construct_change(lambda r, h=hide: r.replace(SEND, h, h + ' clicked => { SendBridge.broadcast(); }'),
                         free=[SEND], kinds=[(SEND, "bridge")], before=lambda r, h=hide: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        %s' % h))

    # a block comment separates tokens, as in Slint's lexer: (router)
    for hide in ('return/**/Route.send;', 'return/* x */Route.send;'):
        construct_change(lambda r, h=hide: r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        pure function f() -> Route { %s }' % h),
                         free=[SEND], kinds=[(SEND, "router")])


def row_c4():
    def calls(r):
        r.replace(SEND, 'text: "Mine";\n        clicked => { }',
                  'text: "Mine";\n        clicked => { Shell.leave(Route.send); Shell.open(Route.send); }')
    construct_change(lambda r: r.replace(SEND, "navigate(Route.dashboard)", "navigate(Route.wallet)"), free=[SEND], code=0)
    construct_change(lambda r: r.replace(SEND, "leave(Route.send)", "leave(Route.wallet)"), free=[SEND], code=0, before=calls)
    construct_change(lambda r: r.replace(SEND, "open(Route.send)", "open(Route.wallet)"), free=[SEND], code=0, before=calls)
    construct_change(lambda r: r.replace(SEND, "root.mode == Route.wallet", "root.mode == Route.dashboard"), free=[SEND],
                     kinds=[(SEND, "router")])
    # a Route token that is not the first argument is counted
    construct_change(lambda r: r.replace(SEND, "Route.zz", "Route.yy"), free=[SEND], kinds=[(SEND, "router")],
                     before=lambda r: r.replace(SEND, 'text: "Back";', 'text: "Back"; tip: Shell.navigate(root.x, Route.zz);'))


def row_c5():
    def three(r):
        r.replace(SEND, '"../bridge.slint"', '"../bridge2.slint"')
        r.replace(SEND, '@image-url("../img/send.png")', '@image-url("../img/other.png")')
        r.replace(SEND, 'YourScreens.open("mine")', 'YourScreens.open("other")')
    construct_change(three, free=[SEND], code=0)
    # a literal that is not the whole argument, or an argument of another call, is not exempt
    for form in ('@image-url("zz" + root.v)', 'YourScreens.open("zz" + root.v)', 'Other.open("zz")', 'Other.call("zz")'):
        construct_change(lambda r: r.replace(SEND, '"zz"', '"yy"'), free=[SEND], kinds=[(SEND, "funds-words")],
                         before=lambda r, f=form: r.replace(SEND, 'text: "Back";', 'text: "Back"; tip: %s;' % f))
    construct_change(lambda r: r.replace(SEND, 'text: "Back";', 'text: "Return";'), free=[SEND], kinds=[(SEND, "funds-words")])
    construct_change(lambda r: r.replace(MODAL, '"Close"', '"Shut"'), free=[MODAL], code=0)


def row_comments():
    def comments(r):
        r.replace(SEND, 'text: "Mine";', 'text: "Mine";\n        // Route.x\n        /* SendBridge.y */')
    construct_change(comments, free=[SEND], code=0)

    def base_str(r):
        r.replace(SEND, 'text: "Send";', 'text: "// not a comment";')
    construct_change(lambda r: r.replace(SEND, '"// not a comment"', '"// not a comment!"'), free=[SEND],
                     kinds=[(SEND, "funds-words")], before=base_str)
    construct_change(lambda r: r.replace(SEND, '"/* kept */"', '"/* kept! */"'), free=[SEND],
                     kinds=[(SEND, "funds-words")], before=lambda r: r.replace(SEND, 'text: "Send";', 'text: "/* kept */";'))


def vector_case(name, base_files, head_files, kind, want_hash, wrong_hash, extra_funds=None):
    """base_files/head_files: path -> text of one fixture file; the finding of `kind` is met by want_hash, not by wrong_hash."""
    for given, ok in ((want_hash, True), (wrong_hash, False)):
        r = mk()
        paths = list(base_files)
        if extra_funds:
            r.write("studio-base.toml", fx_manifest(funds_files=["round/send.slint"] + extra_funds))
        for p, t in base_files.items():
            r.write(p, t)
        base = r.commit("vector base")
        for p, t in head_files.items():
            r.write(p, t)
        path = paths[0]
        head = finish(r, free=paths, records=[fx_record(path, kind, given)])
        if ok:
            expect_check(r, base, head, 0)
        else:
            expect_check(r, base, head, 1, lines_has=[warned(path, kind)])


def row_vectors():
    U = "crates/mr-gui-ui/ui/round/"
    # 1: C1, a file with no enum Route: [""]
    vector_case("v1", {U + "v1.slint": "export enum Route { a }\n"}, {U + "v1.slint": "export component C { }\n"},
                "route", "055539df4a0b804c58caf46c0cd2941af10d64c1395ddd8e50b5f55d945841e6", A(["x"]))
    # 2: C4 members Route.b, Route.a: ["Route.a","Route.b"] (the wrong form has the spaced separator)
    vector_case("v2", {U + "v2.slint": "export component C { Rectangle { visible: x == Route.c; } }\n"},
                {U + "v2.slint": "export component C { Rectangle { visible: x == Route.b; } Rectangle { visible: y == Route.a; } }\n"},
                "router", "5852ba28839fb88b2bc1d050cde34efebbdd9c4d98b290088cb3feb23ab28004",
                sha256_bytes(b'["Route.a", "Route.b"]'))
    # 3: bridge, no C2 blocks, no C3 tokens: [[],[]]
    vector_case("v3", {U + "v3.slint": "global SendBridge { x }\n"}, {U + "v3.slint": "export component C { }\n"},
                "bridge", "643d5437104296e21d906ecb15b2c96ad278f20cfc4af53b12bb6069bd853726", sha256_bytes(b"[[], []]"))
    # 4: C5 literals é, a: ["a","é"] (the wrong form is the ensure_ascii escaping)
    vector_case("v4", {U + "v4.slint": 'export component C { Text { text: "x"; } }\n'},
                {U + "v4.slint": 'export component C { Text { text: "\u00e9"; } Text { text: "a"; } }\n'},
                "funds-words", "91bd7b5d30b2d6b32212d31553dcaca2b9e172330cd6325f9476e3e0ac9028cd",
                sha256_bytes(b'["a","\\u00e9"]'), extra_funds=["round/v4.slint"])
    # 5: bridge with the C2 block and two C3 tokens (the wrong form hashes only the C2 blocks)
    vector_case("v5", {U + "v5.slint": "export component C { }\n"},
                {U + "v5.slint": "global SendBridge { x }\nexport component C { Text { text: SendBridge.b; } Text { text: SendBridge.a; } }\n"},
                "bridge", "4df8735f3ada3400078b941b89e6fb7098d2b3ef7e4d7904f0c3bdf14935050e", A(["global SendBridge { x }"]))


def row_deleted():
    for given_old, ok in (("deleted", True), (None, False)):
        r = mk()
        base = r.head()
        old = r.sha(GLUE)
        r.remove(GLUE)
        head = finish(r, made={}, records=[fx_record(GLUE, "glue", given_old or old)])
        if ok:
            expect_check(r, base, head, 0)
        else:
            expect_check(r, base, head, 1, lines_has=[warned(GLUE, "glue")])


def row_hand():
    """Every Free file is under the `hand` test: a screen of yours, a changed, new or deleted picture; an entry clears it."""
    mine = "crates/mr-gui-ui/ui/yours/x.slint"
    old = "crates/mr-gui-ui/ui/img/old.png"
    body = 'import { SendBridge as X } from "../round/send.slint";\nexport component M { clicked => { X.broadcast(); } }\n'
    # (path, text at the base or None, text at the head or None for deleted)
    for path, before, text in ((mine, None, body),
                               ("crates/mr-gui-ui/ui/yours/host.slint", None, "export component Host { } // mine\n"),
                               ("crates/mr-gui-ui/ui/studio-art/a.svg", None, "<svg/>"),
                               (old, "x", "y"), (old, "x", None)):
        for entry in (False, True):
            r = mk()
            if before is not None:
                r.write(path, before)
                r.commit("picture")
            base = r.head()
            if text is None:
                os.remove(os.path.join(r.path, path))
            else:
                r.write(path, text)
            if entry:
                r.commit("head")
                r.set_studio(made={path: "deleted" if text is None else r.sha(path)})
                head = r.commit("studio")
                expect_check(r, base, head, 0, exact_last="zone check: PASS (1 files: 1 free, 0 warned with a reason)")
            else:
                head = finish(r, made={})
                expect_check(r, base, head, 1, lines_has=[warned(path, "hand")],
                             exact_last="zone check: FAIL (1 problems)")


def row_reason():
    r = mk()
    base = r.head()
    r.write(GLUE, "pub fn shell2() {}\n")
    head = finish(r, records=[fx_record(GLUE, "glue", r.sha(GLUE), reason="\t  \t", rid="o-3")])
    expect_check(r, base, head, 1, lines_has=["REASON o-3 (%s): the override has no reason" % GLUE, warned(GLUE, "glue")])
    r = mk()
    base = r.head()
    r.write(GLUE, "pub fn shell2() {}\n")
    head = finish(r, records=[fx_record(GLUE, "glue", r.sha(GLUE), reason=" x ")])
    expect_check(r, base, head, 0)
    # a reason of characters nobody sees, or of no letter and no digit, is none
    for unseen in ("\u200b\u202e", "\u3164", "\x1b[", "--", "\u2800"):
        r = mk()
        base = r.head()
        r.write(GLUE, "pub fn shell2() {}\n")
        head = finish(r, records=[fx_record(GLUE, "glue", r.sha(GLUE), reason=unseen, rid="o-3")])
        expect_check(r, base, head, 1, lines_has=["REASON o-3 (%s): the override has no reason" % GLUE, warned(GLUE, "glue")])
    # a met record and reasonless records (one of a kind with no finding) on one changed path: REASON for each reasonless one
    r = mk()
    base = r.head()
    r.write(GLUE, "pub fn shell2() {}\n")
    h = r.sha(GLUE)
    head = finish(r, records=[fx_record(GLUE, "glue", h), fx_record(GLUE, "glue", h, reason="  ", rid="o-2"),
                              fx_record(GLUE, "route", h, reason="", rid="o-3")])
    out = expect_check(r, base, head, 1, lines_has=["REASON o-2 (%s): the override has no reason" % GLUE,
                                                    "REASON o-3 (%s): the override has no reason" % GLUE])
    eq(lastline(out), "zone check: FAIL (2 problems)", "REASON lines counted")
    # a hand-written record whose path is not a string matches no path; it is not a crash
    r = mk()
    base = r.head()
    r.write(GLUE, "pub fn shell2() {}\n")
    head = finish(r, records=[fx_record(GLUE, "glue", r.sha(GLUE)), {"path": [], "reason": ""}])
    expect_check(r, base, head, 0)


ROWS = [
    ("usage", row_usage), ("cannot-run", row_cannot_run), ("made-json", row_made_json), ("last-line", row_last_line),
    ("rename", row_rename), ("studio-dir", row_studio_dir),
    ("manifest baseline", lambda: row_manifest("baseline")),
    ("manifest core-dir", lambda: row_manifest("core-dir")), ("manifest member", lambda: row_manifest("member")),
    ("manifest key", lambda: row_manifest("key")), ("manifest deps", lambda: row_manifest("deps")),
    ("manifest funds-file", lambda: row_manifest("funds-file")), ("manifest overlap", lambda: row_manifest("overlap")),
    ("manifest glob", lambda: row_manifest("glob")), ("manifest engine", lambda: row_manifest("engine")),
    ("read-at-base", row_read_at_base), ("zone-stage", row_zone_stage), ("c1", row_c1), ("c2", row_c2),
    ("c3", row_c3), ("c4", row_c4), ("c5", row_c5), ("comments", row_comments), ("vectors", row_vectors),
    ("deleted", row_deleted), ("hand", row_hand), ("reason", row_reason),
]


def usage():
    print("usage: studio-zone-check-test.sh ROW | all   (rows: %s)" % ", ".join(n for n, _ in ROWS), file=sys.stderr)
    print("studio-zone-check-test: bad usage", file=sys.stderr)
    return 2


def main(argv):
    if not argv:
        return usage()
    if argv == ["all"]:
        todo = ROWS
    else:
        name = " ".join(argv)
        todo = [(n, f) for n, f in ROWS if n == name]
        if not todo:
            return usage()
    failed = 0
    try:
        for name, fn in todo:
            try:
                fn()
                print("ok %s" % name)
            except AssertionError as e:
                failed += 1
                print("FAIL %s: %s" % (name, e))
            except Cannot as e:
                failed += 1
                print("FAIL %s: cannot run: %s" % (name, e))
    finally:
        if WORK:
            shutil.rmtree(WORK, ignore_errors=True)
    return 1 if failed else 0


sys.exit(main(sys.argv[1:]))
PY
