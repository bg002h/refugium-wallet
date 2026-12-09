"""Nightly user-visible wallet checks. Private diagnostics stay in the caller's tmpfs."""

import base64
import json
import os
import re
import secrets
import socket
import subprocess
import sys
import tempfile
import time
import traceback
import xml.etree.ElementTree as ET
from contextlib import ExitStack, contextmanager
from pathlib import Path

import pexpect
from offline_sitting_gui import Desktop

SURFACE = Path(__file__).resolve().parents[1] / "ci/fresh-recovery/wallet_surface"
sys.path.insert(0, str(SURFACE))
import kit_spend

ADDRESS = re.compile(r"tb1q[ac-hj-np-z02-9]{58}")
PUBLIC = re.compile(
    r"(?:mr1[a-z0-9]+|@[01]=mk1[a-z0-9]+|--seat-check [a-f0-9]+:@[01]=sc:[a-z0-9-]+|card digest: [a-f0-9]+)"
)


def codes(photo):
    xml = subprocess.check_output(
        ["zbarimg", "--quiet", "--xml", photo], stderr=subprocess.DEVNULL
    )
    return [e.text for e in ET.fromstring(xml).iter() if e.tag.endswith("}data")]


def public_rows(rows):
    clean = list(dict.fromkeys(r for r in rows if not r.startswith("#") and r.strip()))
    assert all(PUBLIC.fullmatch(r) for r in clean)
    assert any(r.startswith("mr1") for r in clean)
    assert all(any(r.startswith(f"@{s}=mk1") for r in clean) for s in (0, 1))
    return clean


def kit(case, work, binaries, out):
    optical = codes(work / "creator.png")
    if case == "watch-only":
        # Read the engraved public key/card QRs directly. Seat checks are
        # public metadata captured in the same frame. Never submit seed QRs.
        metadata = kit_spend.sheet_manifest(optical)
        rows = [r for r in optical if r.startswith(("mr1", "@"))]
        rows += [
            r
            for r in metadata["public_records"]
            if r.startswith(("card digest:", "--seat-check "))
        ]
    else:
        # Recover using just seed plates and wallet card. Supplying the MK1s
        # here could hide a failure to derive a public key from the seed.
        native = [r for r in optical if r.startswith(("ms1", "mr1"))]
        assert sum(r.startswith("ms1") for r in native) == 3
        child = pexpect.spawn(
            str(binaries / "mr-sitting"),
            [
                "restore-sheet",
                "--network",
                "signet",
                "--scan",
                "--public-out",
                str(out),
            ],
            encoding="utf8",
            timeout=45,
            env=dict(os.environ, XDG_RUNTIME_DIR=str(work)),
        )
        try:
            while child.expect(["press Enter to go on", "Scan recovery codes"]) == 0:
                child.sendline()
            child.send("\r".join(native) + "\r")
            child.sendcontrol("d")
            while child.expect(["Passphrase for [^:\r\n]+:", pexpect.EOF]) == 0:
                child.sendline()
            child.close()
            assert child.exitstatus == 0
        finally:
            child.close(force=True)
        rows = out.read_text().splitlines()
    out.write_text("\n".join(public_rows(rows)) + "\n")


class Core:
    def __init__(self, directory):
        self.dir = directory
        self.bin = Path(os.environ["CORE_BIN"])
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            self.port = str(sock.getsockname()[1])
        self.flags = ["-signet", f"-datadir={directory}", f"-rpcport={self.port}"]

    def rpc(self, method, *args, wait=False):
        data = "\n".join(v if isinstance(v, str) else json.dumps(v) for v in args)
        extra = ["-rpcwait", "-rpcwaittimeout=30"] if wait else []
        out = subprocess.check_output(
            [self.bin / "bitcoin-cli", *self.flags, *extra, "-stdin", method],
            input=data,
            text=True,
            timeout=300,
        ).strip()
        try:
            return json.loads(out)
        except ValueError:
            return out

    def mine(self, count, desc):
        for _ in range(count):
            assert len(self.rpc("generatetodescriptor", 1, desc, 150000000)) == 1


@contextmanager
def node(directory, resume=False):
    directory.mkdir(exist_ok=resume)
    core = Core(directory)
    proc = subprocess.Popen(
        [
            core.bin / "bitcoind",
            *core.flags,
            "-signetchallenge=51",
            "-networkactive=0",
            "-listen=0",
            "-dnsseed=0",
            "-debuglogfile=/dev/null",
            "-printtoconsole=0",
        ]
    )
    try:
        height = core.rpc("getblockcount", wait=True)
        if resume:
            assert height >= 101
        else:
            assert height == 0
            core.mine(1, "raw(6a)")
            assert core.rpc("listwallets") == []
        yield core
    finally:
        proc.terminate()
        proc.wait(timeout=30)


def oracle(work, core):
    (packet,) = work.glob("refugium-result-*.json")
    bindings = re.findall(
        r"^record @([01])=\[[^\]]+\](tpub[1-9A-HJ-NP-Za-km-z]+)$",
        json.loads(packet.read_text())["handback"],
        re.MULTILINE,
    )
    assert sorted(s for s, _ in bindings) == ["0", "1"]
    owner, heir = [key + "/0/0" for _, key in sorted(bindings)]
    policy = f"wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({kit_spend.HEIGHT}))))"
    (address,) = core.rpc(
        "deriveaddresses", core.rpc("getdescriptorinfo", policy)["descriptor"]
    )
    return address


class Walk:
    def __init__(self, desktop, case):
        self.d = desktop
        self.case = case
        self.stage = "start"

    def buttons(self, label):
        return [
            o
            for o in self.d.find(label, ("button", "check box", "radio button"))
            if o.get_name() == label
            and o.get_state_set().contains(self.d.atspi.StateType.ENABLED)
        ]

    def press(self, label):
        button = self.d.wait(lambda: self.buttons(label), label)[-1]
        assert button.do_action(0)
        time.sleep(0.35)

    def field(self, name, value):
        self.d.write(self.d.wait(lambda: self.d.find(name, ("entry",)), name)[0], value)

    def connect(self, core):
        self.stage = "connect"
        self.field("Port", core.port)
        self.field("Cookie file", str(core.dir / "signet/.cookie"))
        self.press("Connect")
        self.d.wait(lambda: self.d.find("synced to block"), "local signet connected")

    def restore(self, core, records):
        self.stage = "open-plates"
        if self.buttons("Back to start"):
            self.press("Back to start")
        self.press("Open a Refugium from its plates")
        self.connect(core)
        self.press("Continue")
        self.stage = "scan-plates"
        self.press("Scan or import public kit")
        for row in records:
            self.field("Scan a public record", row)
            self.d.tool("key", "Return")
            time.sleep(0.15)
        self.press("Review and check")
        self.press("Check")
        self.stage = "watch-wallet"
        self.press("Watch this Refugium")
        self.press("Create the wallet")
        self.press("Open your Refugium")

    def receive(self):
        self.stage = "receive"
        self.press("Receive")

        def shown():
            addresses = {
                o.get_name()
                for o in self.d.nodes()
                if ADDRESS.fullmatch(o.get_name() or "")
            }
            assert len(addresses) <= 1
            return next(iter(addresses), None)

        return self.d.wait(shown, "first Receive address")

    def payment(self, core, address, case_dir):
        self.stage = "fund-received-address"
        core.mine(1, f"addr({address})")
        coin = core.rpc("getblock", core.rpc("getbestblockhash"), 2)["tx"][0]
        (out,) = [
            o for o in coin["vout"] if o["scriptPubKey"].get("address") == address
        ]
        core.mine(100, "raw(6a)")
        self.stage = "build-gui-payment"
        self.press("Recheck balance")
        self.press("Send")
        desc = core.rpc("getdescriptorinfo", kit_spend.PAYEE)["descriptor"]
        (dest,) = core.rpc("deriveaddresses", desc)
        self.field("Pay to", dest)
        self.press("Send everything from this wallet")
        self.field("Fee rate", "2")
        self.press("Build PSBT")
        self.press("Save unsigned PSBT…")
        path = case_dir / "unsigned.psbt"
        self.field("Save to", str(path))
        self.press("Save")
        self.d.wait(path.exists, "exported payment")
        raw = path.read_bytes()
        assert raw.startswith(b"psbt\xff")
        packet = base64.b64encode(raw).decode()
        tx = core.rpc("decodepsbt", packet)["tx"]
        (vin,) = tx["vin"]
        (vout,) = tx["vout"]
        assert (vin["txid"], vin["vout"]) == (coin["txid"], out["n"])
        assert vout["scriptPubKey"]["address"] == dest and 49.99 < vout["value"] < 50
        (case_dir / "packet").write_text(packet)


def creation(walk, core):
    walk.stage = "accept-handback"
    walk.d.tool("windowraise", walk.d.window)
    walk.d.accept()
    walk.stage = "open-created-wallet"
    # Stay in the original process. Only follow forward actions offered by
    # the wallet. Closing the wizard and loading its save is a failed journey.
    for _ in range(12):
        if walk.d.find("Engrave every plate of every kit") and not walk.buttons(
            "Continue to Closing sitting"
        ):
            walk.stage = "requires-steel-after-verified-photo"
            raise RuntimeError("Photo-only creator is required to attest to engraving")
        if walk.d.find("Do the card check above first") and not walk.buttons(
            "No, not now"
        ):
            walk.stage = "check-role-table"
            walk.d.scroll()
            walk.d.scroll()
            table = walk.d.wait(
                lambda: walk.d.find("role table (stored"), "role table"
            )[0].get_name()
            for expected in (
                "@0 (typed @0): letter B",
                "@1 (typed @1): letter C",
                "creator | creator | B",
                "heir1 | heir | C",
            ):
                assert expected in table
            walk.d.press("I did this check before engraving")
            walk.stage = "open-created-wallet"
            continue
        if walk.buttons("No, not now"):
            walk.press("No, not now")
            continue
        if walk.buttons("Receive"):
            return walk.receive()
        if walk.buttons("Open your Refugium"):
            walk.press("Open your Refugium")
        elif walk.buttons("Create the wallet"):
            walk.press("Create the wallet")
        elif walk.buttons("Watch this Refugium"):
            walk.press("Watch this Refugium")
        elif walk.buttons("Connect to your node"):
            walk.press("Connect to your node")
            walk.connect(core)
            options = [o.get_name() for o in walk.d.find("Continue to", ("button",))]
            assert len(options) == 1
            walk.press(options[0])
        else:
            forward = [
                o.get_name()
                for o in walk.d.find("Continue to ", ("button",))
                if walk.buttons(o.get_name())
            ]
            if len(forward) != 1:
                raise RuntimeError("No forward wallet action")
            walk.press(forward[0])
    raise RuntimeError("Creation did not reach Receive")


def report(case, result, stage):
    print(f"{result} visible-wallet {case} {stage}", flush=True)


def restore_case(case_dir, binaries, xvfb, xd, case):
    # A fresh process also gives AT-SPI a fresh bus registry.
    with ExitStack() as cleanup:
        # This display, socket directory, cookie, DBus, and loopback network
        # belong to this restore alone. No creator window or clipboard exists.
        env = dict(
            os.environ,
            DISPLAY=":11",
            XAUTHORITY=str(case_dir / "auth"),
            LIBGL_ALWAYS_SOFTWARE="1",
            WINIT_UNIX_BACKEND="x11",
        )
        env.pop("WAYLAND_DISPLAY", None)
        Path(env["XAUTHORITY"]).touch(mode=0o600)
        subprocess.run(
            [
                "xauth",
                "-f",
                env["XAUTHORITY"],
                "add",
                ":11",
                ".",
                secrets.token_hex(16),
            ],
            check=True,
        )
        server = subprocess.Popen(
            [
                xvfb,
                ":11",
                "-auth",
                env["XAUTHORITY"],
                "-screen",
                "0",
                "2800x1700x24",
                "-nolisten",
                "tcp",
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        cleanup.callback(server.wait, timeout=10)
        cleanup.callback(server.terminate)
        d = Desktop(case_dir, binaries, env, xd, cleanup)
        walk = Walk(d, case)
        try:
            with node(case_dir / "chain") as core:
                walk.restore(
                    core,
                    public_rows((case_dir / "public-kit").read_text().splitlines()),
                )
                got = walk.receive()
                wallets = core.rpc("listwallets")
                assert len(wallets) == 1
                info = subprocess.check_output(
                    [
                        core.bin / "bitcoin-cli",
                        *core.flags,
                        f"-rpcwallet={wallets[0]}",
                        "getwalletinfo",
                    ]
                )
                assert json.loads(info)["private_keys_enabled"] is False
                (case_dir / "address").write_text(got)
                if case == "spending":
                    walk.payment(core, got, case_dir)
        except Exception:
            report(
                "heir" if (case_dir / "address").exists() else case, "FAIL", walk.stage
            )
            print(
                "Controls:",
                [
                    (o.get_role_name(), o.get_name())
                    for o in d.nodes()
                    if o.get_role_name() in ("button", "entry", "check box")
                ],
                file=sys.stderr,
            )
            raise


def journeys(window, work, binaries, xvfb, xd):
    if not __debug__:
        raise RuntimeError("Wallet checks require Python assertions")
    ok = True
    created_address = None
    with node(work / "issuer-chain") as core:
        expected = oracle(work, core)
        walk = Walk(window, "creation")
        try:
            created_address = creation(walk, core)
            if created_address != expected:
                raise ValueError("created wallet address mismatch")
            report("creation", "PASS", "first-address")
        except Exception:  # noqa: BLE001 -- keep independent journeys running
            traceback.print_exc()
            print(
                "Creation controls:",
                [
                    o.get_name()
                    for o in window.nodes()
                    if o.get_role_name() in ("button", "check box")
                ],
                file=sys.stderr,
            )
            report("creation", "FAIL", walk.stage)
            ok = False

    for case in ("watch-only", "spending"):
        with tempfile.TemporaryDirectory(dir="/dev/shm", prefix="rw-restore-") as path:
            case_dir = Path(path)
            stage = "recover-photo"
            try:
                kit(case, work, binaries, case_dir / "public-kit")
                stage = "restore-window"
                # Hide all original photos, files and GUI/node state from the restored wallet.
                # Each new user journey starts with only its optical public transfer.
                env = dict(
                    os.environ,
                    XDG_RUNTIME_DIR=path,
                    TMPDIR=path,
                    REFUGIUM_JOURNEY_EXEC_TMP="/tmp",
                )
                env.pop("REFUGIUM_OFFLINE_JOURNEY", None)
                # Bind build inputs explicitly: a runner may keep them in /tmp.
                binds = []
                for directory in {
                    Path(__file__).resolve().parents[1],
                    binaries,
                    binaries.resolve(),
                    Path(os.environ["CORE_BIN"]).resolve(),
                    (binaries / "mr-gui").resolve().parent,
                }:
                    binds += ["--ro-bind", str(directory), str(directory)]
                result = subprocess.run(
                    [
                        "bwrap",
                        "--die-with-parent",
                        "--unshare-pid",
                        "--unshare-net",
                        "--ro-bind",
                        "/",
                        "/",
                        "--proc",
                        "/proc",
                        "--dev",
                        "/dev",
                        "--tmpfs",
                        "/dev/shm",
                        "--tmpfs",
                        "/tmp",
                        *binds,
                        "--bind",
                        path,
                        path,
                        sys.executable,
                        __file__,
                        case,
                        path,
                        str(binaries),
                        str(xvfb),
                        str(xd),
                    ],
                    env=env,
                    check=False,
                )
                receipt = case_dir / "address"
                if not receipt.is_file():
                    if case == "spending":
                        report("heir", "FAIL", "spending-wallet-unavailable")
                    raise RuntimeError("Restore never reached Receive")
                stage = "first-address"
                observed = receipt.read_text()
                assert observed == expected
                if created_address is not None:
                    assert observed == created_address
                report(case, "PASS", stage)
                if result.returncode:
                    ok = False
                    continue
                if case == "spending":
                    packet = case_dir / "packet"
                    with node(case_dir / "chain", resume=True) as core:
                        for holder, label in (("Brian", "spending"), ("Liz", "heir")):
                            failure = "sign-gui-payment"
                            if (
                                holder == "Liz"
                                and core.rpc("decodepsbt", packet.read_text())["tx"][
                                    "locktime"
                                ]
                                == 0
                            ):
                                failure = "gui-payment-has-zero-locktime"
                            try:
                                signed = kit_spend.orchestrate(work, packet, holder)
                                if holder == "Brian":
                                    (check,) = core.rpc("testmempoolaccept", [signed])
                                    assert check["allowed"] is True
                                else:
                                    # CLTV can be signed before maturity. A future-dated
                                    # transaction signed here is never broadcast.
                                    tx = core.rpc("decoderawtransaction", signed)
                                    assert (
                                        kit_spend.HEIGHT <= tx["locktime"] < 500000000
                                    )
                                    assert all(
                                        v["sequence"] != 0xFFFFFFFF for v in tx["vin"]
                                    )
                                report(label, "PASS", "sign-gui-payment")
                            except Exception:  # noqa: BLE001 -- report each signer independently
                                traceback.print_exc()
                                report(label, "FAIL", failure)
                                ok = False
            except Exception:  # noqa: BLE001 -- preserve results of the other restore
                traceback.print_exc()
                report(case, "FAIL", stage)
                ok = False
    if not ok:
        raise RuntimeError("Visible GUI journey failed")


if __name__ == "__main__":
    restore_case(
        Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], sys.argv[5], sys.argv[1]
    )
