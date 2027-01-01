"""Nightly user-visible wallet checks. Private diagnostics stay in the caller's tmpfs."""

import base64
import json
import os
import re
import secrets
import shutil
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

# Every network-dependent value is chosen by the mode (signet: --visible-wallet; regtest, the
# mature drill: --visible-wallet-mature), never replaced.
ADDRESS = re.compile(r"tb1q[ac-hj-np-z02-9]{58}")
ADDRESS_REGTEST = re.compile(r"bcrt1q[ac-hj-np-z02-9]{58}")
# The Review's Not signed line, locktime 0 (signet mode: the heir's lock cannot be reached).
NOT_SIGNED_ZERO = re.compile(
    r"Not signed\. This PSBT can be signed only by a path that spends at any time: [^.]+\. "
    r"Refugium Wallet cannot sign or broadcast in this version\."
)
# ... and with the lock reached (mature mode).
NOT_SIGNED_HEIR = re.compile(
    r"Not signed\. This PSBT can be signed by a path that spends at any time: [^.]+, "
    r"or by the heir's path, whose lock at block "
    + re.escape(f"{kit_spend.GUI_HEIGHT:,}")
    + r" is reached\. Refugium Wallet cannot sign or broadcast in this version\."
)
FEE_RANGE = re.compile(
    r"Fee: 0\.[0-9]{8} sBTC \(2\.000 to [0-9]+\.[0-9]{3} sat/vB, by the path that signs\)"
)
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


def kit(case, work, binaries, out, mature=False, cli=False):
    """The restore walks' input: the strings of the saved wallet restore page (T3: R3 and H3 take
    exactly these, no restore-sheet and no creator sheet on the owner-heir route). With `cli`, the
    same strings as the `mr member` records a holder's signing kit reads: the card, each seat's
    key plate (`@<seat>=<parts>`) and each seat check (`--seat-check <value>`)."""
    if not cli:
        out.write_text((work / "kit-page.txt").read_text())
        return
    labelled = json.loads((work / "kit-page-labelled.json").read_text())
    seats = [lab.removeprefix("Seat check ") for lab, _ in labelled if lab.startswith("Seat check ")]
    rows = []
    for lab, text in labelled:
        if lab.startswith("Wallet card"):
            rows.append(text)
        elif lab.startswith("Seat check "):
            rows.append(f"--seat-check {text}")
        elif lab.startswith("Key plate "):
            seat = seats.index(lab.removeprefix("Key plate ").split(",")[0])
            rows.append(f"@{seat}={text}")
    out.write_text("\n".join(public_rows(rows)) + "\n")


class Core:
    def __init__(self, directory, mature=False):
        self.dir = directory
        self.mature = mature
        self.chain = "regtest" if mature else "signet"
        self.bin = Path(os.environ["CORE_BIN"])
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            self.port = str(sock.getsockname()[1])
        self.flags = [f"-{self.chain}", f"-datadir={directory}", f"-rpcport={self.port}"]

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
        if not self.mature:
            for _ in range(count):
                assert len(self.rpc("generatetodescriptor", 1, desc, 150000000)) == 1
            return
        while count > 0:
            n = min(count, 2048)
            # Each block must be later than the median of the 11 before it, so a fast climb runs
            # one second ahead per six blocks, and Core refuses a block more than two hours past
            # its clock (time-too-new; at block 43,219 of an unmocked climb). Before each batch set
            # the node's clock to the later of the wall clock and the tip (never back: a clock
            # at an old tip dates the chain to 2011): a batch runs at most 342 seconds past it.
            self.rpc("setmocktime", max(int(time.time()), self.rpc("getblockchaininfo")["time"]))
            hashes = self.rpc("generatetodescriptor", n, desc)
            if len(hashes) != n:
                raise RuntimeError("incomplete regtest block batch")
            count -= n
        # The tip is now about 58 hours past the wall clock at 1,260,000 blocks: a restart keeps
        # this clock (node(resume=True)), else Core refuses its own tip as from the future.
        (self.dir / MOCKTIME).write_text(str(self.rpc("getblockchaininfo")["time"]))


# The node clock a mature climb ended on (Core.mine), kept in the chain's own directory.
MOCKTIME = "drill-mocktime"


@contextmanager
def node(directory, resume=False, mature=False):
    directory.mkdir(exist_ok=resume)
    core = Core(directory, mature)
    clock = directory / MOCKTIME
    proc = subprocess.Popen(
        [
            core.bin / "bitcoind",
            *core.flags,
            *(
                [
                    # Regtest audits its entire block index on every block by default
                    # (kit_spend.py's node, the same comment): keep normal validation
                    # throughout the climb to the heir's lock.
                    "-checkblockindex=0",
                    # A resumed climbed chain starts on the clock its climb ended on.
                    *([f"-mocktime={clock.read_text()}"] if resume and clock.is_file() else []),
                ]
                if mature
                else ["-signetchallenge=51"]
            ),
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


def oracle(work, core, mature=False):
    (packet,) = work.glob("refugium-result-*.json")
    bindings = re.findall(
        r"^record @([01])=\[[^\]]+\](tpub[1-9A-HJ-NP-Za-km-z]+)$",
        json.loads(packet.read_text())["core"]["handback"],
        re.MULTILINE,
    )
    assert sorted(s for s, _ in bindings) == ["0", "1"]
    owner, heir = [key + "/0/0" for _, key in sorted(bindings)]
    height = kit_spend.GUI_HEIGHT if mature else kit_spend.HEIGHT
    policy = f"wsh(or_d(pk({owner}),and_v(v:pkh({heir}),after({height}))))"
    (address,) = core.rpc(
        "deriveaddresses", core.rpc("getdescriptorinfo", policy)["descriptor"]
    )
    return address


def seat_fingerprints(work):
    """Seat -> master key fingerprint (lower case) from the result packet's handback, the way
    oracle() reads the keys. Public values: they are all R5's W2r asks for."""
    (packet,) = work.glob("refugium-result-*.json")
    found = dict(
        re.findall(
            r"^record @([01])=\[([0-9a-fA-F]{8})/",
            json.loads(packet.read_text())["core"]["handback"],
            re.MULTILINE,
        )
    )
    assert sorted(found) == ["0", "1"], found
    return {seat: fp.lower() for seat, fp in found.items()}


class Walk:
    def __init__(self, desktop, case, mature=False):
        self.d = desktop
        self.case = case
        self.mature = mature
        self.address = ADDRESS_REGTEST if mature else ADDRESS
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

    def press_until(self, label, reached, which=-1):
        # The page makes its buttons anew while the chain is read: a press on a button that was
        # just replaced does nothing. Press again only while the next page is not there.
        for _ in range(5):
            button = self.d.wait(lambda: self.buttons(label), label)[which]
            button.do_action(0)
            end = time.monotonic() + 4
            while time.monotonic() < end:
                if reached():
                    return
                time.sleep(0.18)
        raise RuntimeError(f"{label}: pressed five times, the next page did not open")

    def field(self, name, value):
        self.d.write(self.d.wait(lambda: self.d.find(name, ("entry",)), name)[0], value)

    def connect(self, core):
        self.stage = "connect"
        self.field("Port", core.port)
        self.field("Cookie file", str(core.dir / core.chain / ".cookie"))
        self.press("Connect")
        self.d.wait(lambda: self.d.find("synced to block"), f"local {core.chain} connected")

    def restore(self, core, records):
        """R1 to R4 (and Watch): the node is found by itself (R2, R-44) when it is the only one."""
        self.stage = "open-plates"
        if self.buttons("Back to start"):
            self.press("Back to start")
        self.press("Open a Refugium from its plates")
        self.stage = "node-r2"
        for _ in range(100):
            if self.d.find("Scan a public record", ("entry",)):
                break
            if self.buttons("Scan or import public kit"):
                self.press("Scan or import public kit")
            elif self.d.find("Port", ("entry",)):
                self.connect(core)
                self.press("Continue")
            elif self.buttons("Continue"):
                self.press("Continue")
            time.sleep(0.4)
        self.stage = "scan-page"
        for row in records:
            field = self.d.wait(
                lambda: self.d.find("Scan a public record", ("entry",)), "the R3 field"
            )[0]
            self.d.write(field, row, verify=False)
            self.d.tool("key", "Return")
            time.sleep(0.15)
        self.stage = "checked-r4"
        for _ in range(100):
            if self.buttons("Watch this Refugium"):
                break
            for label in ("Review and check", "Check"):
                if self.buttons(label):
                    self.press(label)
            time.sleep(0.4)
        self.stage = "watch-wallet"
        self.press("Watch this Refugium")
        # A5's save at Watch: the wallet file is saved with no password before it is opened.
        self.stage = "watch-save"
        for _ in range(50):
            if self.d.find("Save to", ("entry",)):
                break
            time.sleep(0.3)
        if self.d.find("Save to", ("entry",)):
            self.field("Save to", str(self.d.work / "restored.refugium"))
            exact = [o for o in self.d.find("Save", ("button",)) if o.get_name() == "Save"]
            assert exact[-1].do_action(0)
            time.sleep(0.5)
        self.stage = "watch-wallet"
        # R5 offers "Set up a signing device" once the chain has been read.
        for _ in range(150):
            if self.buttons("Open your Refugium"):
                break
            time.sleep(0.4)
        self.device_walk()
        self.stage = "open-refugium"
        self.press("Open your Refugium")

    def device_walk(self):
        """R5 on the Watching step (SPEC 5.2 H5, 5.3; architect P1 to P6). The spending case is
        the heir (seat @1: SEED page, W1s); the watch-only case is the owner (seat @0: ROOT 1,
        W1g). Both go through W2r (typed), W3 and W4 and end on the counted screen."""
        d = self.d
        heir = self.case == "spending"
        work = d.work
        fingerprint = (work / "device-fingerprint").read_text().strip()
        expected = (work / "expected-address").read_text().strip()
        network = "regtest" if self.mature else "signet"

        def shown(text):
            return [
                o.get_name()
                for o in d.nodes()
                if o.get_name() and text in o.get_name()
            ]

        no_signer = "No signing device is set up for this wallet on this computer."
        self.stage = "device-what-you-have"
        d.wait(lambda: shown(no_signer), "R5's no-signer line")
        self.press("Set up a signing device")
        if heir:
            answer = "A page titled SEED"
        else:
            answer = "Only a page titled ROOT 1"
        options = d.wait(
            lambda: [o for o in d.find(answer, ("button",)) if o.get_name().startswith(answer)],
            f"W1r's answer {answer}",
        )
        assert options[-1].do_action(0)
        time.sleep(0.35)
        self.stage = "device-load"
        if not heir:
            # W1g: the seat's command is shown; the driver never runs it (architect P4).
            d.wait(
                lambda: shown(f"mr-sitting child --network {network} --letters B"),
                "W1g's command row",
            )
        self.press("My device now holds my seed")
        self.stage = "device-fingerprint"
        self.field("Fingerprint", fingerprint)
        self.press("Check")
        self.stage = "device-register"
        spends = (
            f"This device spends after block {kit_spend.HEIGHT:,}."
            if heir
            else "This device spends any time."
        )
        d.wait(lambda: shown(spends), "W3's spends line")
        # No registration file is saved, as the creation walk does; the device is told by Done.
        self.press("Done")
        self.stage = "device-address"
        named = []
        for _ in range(200):
            named = [n for n in shown("") if self.address.search(n)]
            if named:
                break
            if self.buttons("Check"):
                self.press("Check")
            time.sleep(0.4)
        d.wait(lambda: named, "W4's address")
        assert self.address.search(named[0])[0] == expected, "W4's address is not the oracle's"
        self.press("Yes, it matches")
        self.stage = "device-counted"
        d.wait(
            lambda: shown("can now spend from") or shown("can spend from"),
            "R5's counted screen",
        )
        self.press("Done")
        # P6: the no-signer line goes once a seat is counted, and the setup stays offered.
        d.wait(lambda: not shown(no_signer), "the no-signer line to go")
        assert d.find("Set up a signing device", ("button",)), "R5's button is no longer offered"

    def receive(self):
        self.stage = "receive"
        self.press("Receive")

        def shown():
            addresses = {
                o.get_name()
                for o in self.d.nodes()
                if self.address.fullmatch(o.get_name() or "")
            }
            assert len(addresses) <= 1
            return next(iter(addresses), None)

        return self.d.wait(shown, "first Receive address")

    def blocks_read(self):
        start = time.monotonic()
        self.d.wait(lambda: self.buttons("Recheck balance"), "new blocks read", timeout=1800)
        print(f"Blocks read after {time.monotonic() - start:.0f} s", flush=True)

    def payment(self, core, address, case_dir):
        self.stage = "fund-received-address"
        core.mine(1, f"addr({address})")
        coin = core.rpc("getblock", core.rpc("getbestblockhash"), 2)["tx"][0]
        (out,) = [
            o for o in coin["vout"] if o["scriptPubKey"].get("address") == address
        ]
        # Signet: mature the coinbase only (the heir's lock stays out of reach). Regtest: climb to
        # the heir's lock, so Send sets the locktime to it.
        core.mine(
            kit_spend.GUI_HEIGHT - core.rpc("getblockcount") if self.mature else 100,
            "raw(6a)",
        )
        self.stage = "build-gui-payment"
        # Receive scrolled the page down to the address. Recheck balance is at the top, and a
        # button out of view is not in the accessibility tree.
        self.d.scroll("4", 60)
        self.press("Recheck balance")
        if self.mature:
            # The button is off while Refugium Wallet reads the new blocks: 1.26 million of them.
            time.sleep(2)
            self.blocks_read()
        self.press("Send")
        desc = core.rpc("getdescriptorinfo", kit_spend.PAYEE)["descriptor"]
        (dest,) = core.rpc("deriveaddresses", desc)
        self.field("Pay to", dest)
        self.press("Send everything from this wallet")
        self.field("Fee rate", "2")
        self.press("Build PSBT")
        # The Review's Not signed and Fee lines (public text) go to the parent, which checks them.
        self.stage = "read-review"

        def review():
            lines = {"Not signed. ": set(), "Fee: ": set()}
            for o in self.d.nodes():
                try:
                    for line in (o.get_name() or "").splitlines():
                        for prefix, found in lines.items():
                            if line.startswith(prefix):
                                found.add(line)
                except Exception:  # noqa: BLE001 -- a node can vanish while the window re-renders
                    continue
            return lines if all(len(v) == 1 for v in lines.values()) else None

        shown = self.d.wait(review, "Review lines")
        (case_dir / "review.json").write_text(
            json.dumps(
                {
                    "not_signed": next(iter(shown["Not signed. "])),
                    "fee": next(iter(shown["Fee: "])),
                }
            )
        )
        self.stage = "build-gui-payment"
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


K2_REMINDER = "Receive stays off until one kit's wallet restore page is made and checked."
E18_LINE = "No kit page is made and checked yet: until one is, this wallet lives only on this computer."
# rw#330 (W-RCV-1): the line the wallet page shows beside the off Receive (E18_LINE stays on A9).
E18_RECEIVE_LINE = "Receive turns on when one kit's wallet restore page is made and checked. Open Kits."


def kit_steps(walk, work, row=0, skip=False):
    """T17 and T3's creation walk, on A10 (K1 to K3): save the wallet restore page of kit `row`
    (K1), type every string from the saved page into the check (K2: a photo or print is read, never
    the screen), tick Packed (K3). Returns the page's strings. "Continue" is the caller's.
    With `skip` the check is skipped (E8, R-28): K2's reminder is asserted, then Packed is ticked."""
    from offline_sitting_gui import page_labelled

    d = walk.d
    walk.stage = "kit-save-page"
    prints = d.wait(lambda: walk.buttons("Print wallet restore page"), "Print wallet restore page")
    assert prints[row].do_action(0)
    time.sleep(0.35)
    field = d.wait(lambda: d.find("Save to", ("entry",)), "the wallet restore page save dialog")[0]
    target = Path(d.atspi.Text.get_text(field, 0, -1))
    assert target.name.endswith(" wallet restore page.html"), target.name
    save = [o for o in d.find("Save", ("button",)) if o.get_name() == "Save"]
    assert save[-1].do_action(0)
    d.wait(lambda: target.is_file() and not d.find("Save to", ("entry",)), "the saved page", 30)
    labelled = page_labelled(target.read_text())
    strings = [text for _, text in labelled]
    (walk.d.work / "kit-page-labelled.json").write_text(json.dumps(labelled))
    # Saving the page opens it in the browser: that is the page "shown on screen" and K2's field
    # stays off until it is closed; the strings are then read from the saved file only.
    walk.stage = "kit-close-shown-page"
    for _ in range(40):
        shown = d.windows("wallet restore page")
        if shown:
            break
        time.sleep(0.25)
    for win in shown:
        d.tool("windowclose", win)
    time.sleep(0.5)
    d.tool("windowraise", d.window)
    d.focus(d.window)
    walk.stage = "kit-check-page"
    d.wait(lambda: walk.buttons("Check the page"), "Check the page")[row].do_action(0)
    time.sleep(0.35)
    if skip:
        walk.stage = "kit-skip-check"
        d.wait(lambda: d.find(K2_REMINDER), "K2's Receive-stays-off line")
        walk.press("Skip the check")
        walk.press("Done")  # leaves K2, as after a made and checked page
        walk.stage = "kit-pack"
        packed = d.wait(
            lambda: [o for o in d.find("", ("check box",)) if o.get_name() in ("Packed", "Sealed")],
            "the Packed or Sealed box",
        )
        assert packed[min(row, len(packed) - 1)].do_action(0)
        time.sleep(0.35)
        return strings
    for text in strings:
        field = d.wait(
            lambda: d.find("Scan a code from your photo or print", ("entry",)),
            "the K2 field",
        )[0]
        d.write(field, text, verify=False)
        d.tool("key", "Return")
        time.sleep(0.2)
    try:
        d.wait(lambda: d.find("wallet restore page made and checked"), "K2 made and checked", 20)
    except RuntimeError:
        # The page's own words (no secret: K2's lines name codes and counts only).
        for o in d.nodes():
            try:
                if o.get_role_name() == "label" and o.get_name():
                    print("K2 label:", o.get_name()[:300], flush=True)
            except Exception:
                continue
        raise
    walk.press("Done")
    walk.stage = "kit-pack"
    packed = d.wait(
        lambda: [
            o
            for o in d.find("", ("check box",))
            if o.get_name() in ("Packed", "Sealed")
        ],
        "the Packed or Sealed box",
    )
    assert packed[min(row, len(packed) - 1)].do_action(0)
    time.sleep(0.35)
    return strings


def creation(walk, core, expected, skip=False):
    """RW-2: the delivered wallet is imported by itself and the Open walk starts. Seed B is
    loaded and registered, its device fingerprint and first address are confirmed, then Seed C
    is skipped; Receive then shows no limit note (architect Q4)."""
    # The sitting's delivery check already ran `accept()`: the GUI shows A10 (T3, T17).
    walk.stage = "accept-handback"
    walk.d.tool("windowraise", walk.d.window)
    d = walk.d
    strings = kit_steps(walk, walk.d.work, skip=skip)
    # The wallet restore page's strings are the restore walks' only input (R3, H3): no creator sheet.
    (walk.d.work / "kit-page.txt").write_text("\n".join(strings) + "\n")
    d.kits_continue()
    if skip:
        walk.stage = "kit-skip-e18"
        d.wait(lambda: d.find(E18_LINE), "E18's line on A9")

    def shown(pattern):
        return [o.get_name() for o in d.nodes() if o.get_name() and re.search(pattern, o.get_name())]

    walk.stage = "open-walk-connect"
    # The address check needs a synced node, and the walk offers no connect: connect from Start
    # first (the wallet is autosaved), then open the Refugium again.
    walk.press("Back to start")
    walk.press("Connect to your node")
    walk.connect(core)
    options = [o.get_name() for o in d.find("Continue to", ("button",))]
    assert len(options) == 1, options
    walk.press(options[0])
    # Exactly this one button: the walk's page also holds "Open your Refugium", which is on as soon
    # as the chain has been read and leaves the walk.
    walk.press_until("Return to your work", lambda: walk.buttons("Load and register"))
    walk.stage = "open-walk-seed-b"
    # Both seed rows offer "Load and register": the first row is Seed B.
    held = "My device now holds my seed"  # T23 (R-58): was "Done"
    walk.press_until("Load and register", lambda: walk.buttons(held), which=0)
    walk.press_until(held, lambda: walk.buttons("It matches"))
    walk.press_until("It matches", lambda: walk.buttons("The device refused it"))
    walk.press_until("Done", lambda: not walk.buttons("The device refused it"))
    walk.stage = "open-walk-address"
    # The address comes from what was read of the chain: Check.
    named = []
    for _ in range(200):
        named = shown(walk.address.pattern)
        if named:
            break
        if walk.buttons("Check"):
            walk.press("Check")
        time.sleep(0.4)
    d.wait(lambda: named, "OP-ADDR address")
    address = walk.address.search(named[0])[0]
    assert address == expected, "OP-ADDR address is not the oracle's first address"
    walk.press_until("Yes, it matches", lambda: not walk.buttons("Yes, it matches"))
    walk.stage = "open-walk-counted"
    d.wait(
        lambda: shown(r"can now spend from .*: Receive shows new addresses\."),
        "OP-COUNTED first form",
    )
    walk.stage = "open-walk-seed-c"
    for _ in range(8):
        if walk.buttons("Skip") and not walk.buttons("Receive"):
            walk.press("Skip")
        else:
            break
    walk.stage = "open-created-wallet"
    for _ in range(12):
        if skip:
            receive = [o for o in d.find("Receive", ("button",)) if o.get_name() == "Receive"]
            if receive and not walk.buttons("Open your Refugium"):
                # E18, R-28: a skipped check does not count and Packed does not make it count.
                enabled = d.atspi.StateType.ENABLED
                assert not receive[-1].get_state_set().contains(enabled), "Receive is on after a skipped check"
                d.wait(lambda: d.find(E18_RECEIVE_LINE), "E18's line on the wallet page")
                return None
        elif walk.buttons("Receive"):
            walk.stage = "receive"
            got = walk.receive()
            assert not shown("Only the first address is shown"), "Receive still shows a limit note"
            return got
        if walk.buttons("Open your Refugium"):
            walk.press("Open your Refugium")
        elif walk.buttons("Done"):
            walk.press("Done")
        else:
            forward = [
                o.get_name()
                for o in d.find("Continue to ", ("button",))
                if walk.buttons(o.get_name())
            ]
            if len(forward) != 1:
                raise RuntimeError("No forward wallet action")
            walk.press(forward[0])
    raise RuntimeError("Creation did not reach Receive")


def skip_check_journey(window, work):
    """T3's second creation run: "Skip the check" leaves Receive off with E18's line (R-28)."""
    with node(work / "issuer-chain") as core:
        walk = Walk(window, "skip-check")
        try:
            creation(walk, core, oracle(work, core), skip=True)
        except Exception:
            traceback.print_exc()
            report("skip-check", "FAIL", walk.stage)
            raise
        report("skip-check", "PASS", "receive-off")


def report(case, result, stage):
    print(f"{result} visible-wallet {case} {stage}", flush=True)


def restore_case(case_dir, binaries, xvfb, xd, case, mature=False):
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
        if mature:
            d = Desktop(case_dir, binaries, env, xd, cleanup, network="regtest")
        else:
            d = Desktop(case_dir, binaries, env, xd, cleanup)
        walk = Walk(d, case, mature)
        try:
            with node(case_dir / "chain", mature=mature) as core:
                walk.restore(
                    core,
                    [r for r in (case_dir / "public-kit").read_text().splitlines() if r.strip()],
                )
                got = walk.receive()
                # No trace: Refugium Wallet makes no wallet in Bitcoin Core.
                assert core.rpc("listwallets") == []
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


def signet_signing(core, work, packet, unsigned, not_signed):
    """Signet mode: the ~102-block chain never reaches the heir's lock, so the GUI payment has
    `locktime` 0 and only the owner path can sign. Brian signs and Core accepts; Liz does not sign
    and the Review must say so (F1)."""
    ok = True
    try:
        signed = kit_spend.orchestrate(work, packet, "Brian")
        (check,) = core.rpc("testmempoolaccept", [signed])
        assert check["allowed"] is True
        report("spending", "PASS", "sign-gui-payment")
    except Exception:  # noqa: BLE001 -- report each signer independently
        traceback.print_exc()
        report("spending", "FAIL", "sign-gui-payment")
        ok = False
    if unsigned["locktime"] == 0 and NOT_SIGNED_ZERO.fullmatch(not_signed):
        report("heir", "PASS", "lock-not-reached")
    else:
        report("heir", "FAIL", "lock-not-reached")
        ok = False
    return ok


def mature_signing(core, work, packet, unsigned, review):
    """Mature mode: the private regtest chain is at the heir's lock. The Review must name the
    heir's path and the fee range; then each holder signs the GUI's exact payment, Core would
    accept it, and nothing is broadcast."""
    ok = True
    if not NOT_SIGNED_HEIR.fullmatch(review["not_signed"]):
        report("heir", "FAIL", "review-names-heir-path")
        ok = False
    if not FEE_RANGE.fullmatch(review["fee"]):
        report("heir", "FAIL", "review-fee-range")
        ok = False
    if core.rpc("getblockcount") != kit_spend.GUI_HEIGHT:
        raise ValueError("test chain did not reach the heir deadline")
    (coin,) = unsigned["vin"]
    for holder, label in (("Brian", "spending"), ("Liz", "heir")):
        failure = "sign-gui-payment"
        try:
            signed = kit_spend.orchestrate(work, packet, holder, mature=True)
            tx = core.rpc("decoderawtransaction", signed)
            # Native P2WSH signatures affect the witness only.
            # Neither signer may replace the GUI payment.
            failure = "changed-gui-payment"
            if tx["txid"] != unsigned["txid"]:
                raise ValueError("signed transaction differs from GUI payment")
            failure = "gui-payment-locktime"
            if tx["locktime"] != kit_spend.GUI_HEIGHT or any(
                v["sequence"] == 0xFFFFFFFF for v in tx["vin"]
            ):
                raise ValueError("incorrect locktime or final sequence")
            # The independent address oracle fixes the exact
            # or_d(pk(owner),and_v(v:pkh(heir),after(H))) policy.
            # For the heir, the empty item dissatisfies pk(owner).
            failure = "wrong-spending-branch"
            (vin,) = tx["vin"]
            witness = vin["txinwitness"]
            if holder == "Brian":
                if len(witness) != 2:
                    raise ValueError("expected immediate owner path")
            elif len(witness) != 4 or witness[2] != "":
                raise ValueError("expected delayed heir path")
            failure = "core-rejected-gui-payment"
            (check,) = core.rpc("testmempoolaccept", [signed])
            if check.get("allowed") is not True:
                raise ValueError("signed payment not accepted")
            # Nothing was broadcast: the mempool is empty and the coin is unspent.
            failure = "payment-broadcast"
            if core.rpc("getrawmempool") != []:
                raise ValueError("the mempool is not empty")
            if not isinstance(core.rpc("gettxout", coin["txid"], coin["vout"]), dict):
                raise ValueError("the coin is not unspent")
        except Exception:  # noqa: BLE001 -- report each signer independently
            traceback.print_exc()
            report(label, "FAIL", failure)
            ok = False
            continue
        print(
            f"EVIDENCE visible-wallet-mature {label} "
            f"txid={tx['txid']} locktime={tx['locktime']} witness-items={len(witness)} "
            "testmempoolaccept-allowed=true broadcast=none",
            flush=True,
        )
        report(label, "PASS", "sign-gui-payment")
    return ok


def journeys(window, work, binaries, xvfb, xd, mature=False):
    if not __debug__:
        raise RuntimeError("Wallet checks require Python assertions")
    ok = True
    created_address = None
    with node(work / "issuer-chain", mature=mature) as core:
        expected = oracle(work, core, mature)
        walk = Walk(window, "creation", mature)
        try:
            created_address = creation(walk, core, expected)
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

    # Route 2: each holder signs from <Name>-kit.txt and <Name>-public-kit.txt. The public rows
    # are the creator sheet's public QR records, read as the watch-only case reads them.
    kit("watch-only", work, binaries, work / "Brian-public-kit.txt", mature, cli=True)
    shutil.copy(work / "Brian-public-kit.txt", work / "Liz-public-kit.txt")
    for case in ("watch-only", "spending"):
        with tempfile.TemporaryDirectory(dir="/dev/shm", prefix="rw-restore-") as path:
            case_dir = Path(path)
            stage = "recover-photo"
            try:
                kit(case, work, binaries, case_dir / "public-kit", mature)
                # R5's inputs, both public: the walked seat's fingerprint (heir seat @1, owner
                # seat @0) and the oracle's first address. No seed or page enters the sandbox.
                (case_dir / "device-fingerprint").write_text(
                    seat_fingerprints(work)["1" if case == "spending" else "0"]
                )
                (case_dir / "expected-address").write_text(expected)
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
                        "regtest" if mature else "signet",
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
                    review = json.loads((case_dir / "review.json").read_text())
                    not_signed = review["not_signed"]
                    with node(case_dir / "chain", resume=True, mature=mature) as core:
                        unsigned = core.rpc("decodepsbt", packet.read_text())["tx"]
                        if mature:
                            ok &= mature_signing(
                                core, work, packet, unsigned, review
                            )
                        else:
                            ok &= signet_signing(core, work, packet, unsigned, not_signed)
            except Exception:  # noqa: BLE001 -- preserve results of the other restore
                traceback.print_exc()
                report(case, "FAIL", stage)
                ok = False
    if not ok:
        raise RuntimeError("Visible GUI journey failed")


if __name__ == "__main__":
    restore_case(
        Path(sys.argv[2]),
        Path(sys.argv[3]),
        sys.argv[4],
        sys.argv[5],
        sys.argv[1],
        sys.argv[6] == "regtest",
    )
