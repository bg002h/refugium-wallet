"""Run the engraving recovery drill using disposable cards and private scratch."""

import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import run_cli
from fresh_cli import scenario_for
from readback import scan


def command(stage, args, *, data=b"", env=None, cwd=None, timeout=60):
    p = subprocess.run(
        args, input=data, capture_output=True, env=env, cwd=cwd, timeout=timeout
    )
    if p.returncode:
        # Firmware screen captures and CLI diagnostics can contain private cards.
        raise RuntimeError(f"{stage} exited {p.returncode}")
    return p


def private_cut(card, image, work):
    # The operator's default-profile plaintext container exists in private test
    # scratch. Its entire lifetime ends before the scanner and wallet run.
    with tempfile.TemporaryDirectory(dir=work) as name:
        scratch = Path(name)
        region = scratch / "region.bin"
        command(
            "me sysw pack",
            [
                os.environ["ME"],
                "sysw",
                "pack",
                "--no-passphrase",
                "--region",
                "--out",
                region,
            ],
            data=card.encode(),
        )
        shown = command("me sysw show", [os.environ["ME"], "sysw", "show", region])
        digest = re.search(
            rb"^digest: +((?:[0-9a-f]{4} ){7}[0-9a-f]{4})$",
            shown.stderr + shown.stdout,
            re.MULTILINE,
        )
        if not digest:
            raise RuntimeError("missing host comparison digest")
        env = {
            **os.environ,
            "DRILL_REGION": str(region),
            "DRILL_IMAGE": str(image),
            "DRILL_PAYLOAD_DIGEST": digest[1].decode(),
            "TMPDIR": name,
        }
        command(
            "firmware load and cut",
            [
                os.environ["ENGRAVE_FW_TEST"],
                "-test.run",
                "^TestFreshCardMotion$",
                "-test.timeout",
                "90s",
            ],
            env=env,
            cwd=scratch,
            timeout=100,
        )
        if not image.is_file():
            raise RuntimeError("firmware produced no final image")


def issue_plates(kit, plates, work):
    originals = {}
    referenced = []
    order = []
    for f in sorted(kit.iterdir()):
        if f.name == "README.txt":
            continue
        rows = [
            "".join(v.split()).lower() for v in f.read_text().splitlines() if v.strip()
        ]
        originals[f.name] = rows_digest(rows)
        for i, card in enumerate(rows):
            path = plates / f"{f.name}.{i:03}.png"
            if f.suffix == ".ms1":
                private_cut(card, path, work)
            else:
                referenced.append(card)
                order.append(path)
    out = work / "public"
    out.mkdir(mode=0o700)
    # The public bundle command chooses the mode and produces the final PNGs.
    # Missing previews are a supported CLI outcome but cannot pass this drill.
    command(
        "me bundle rendering",
        [os.environ["ME"], "bundle", "--preview", out, "--png"],
        data=("\n".join(referenced) + "\n").encode(),
    )
    expected = {f"plate-{i}.png" for i in range(1, len(order) + 1)}
    if {p.name for p in out.iterdir()} != expected:
        raise RuntimeError("public bundle did not render every plate exactly once")
    for i, destination in enumerate(order, 1):
        (out / f"plate-{i}.png").rename(destination)
    return originals


def rows_digest(rows):
    return hashlib.sha256("\n".join(rows).encode()).digest()


def restore_pixels(plates, dest):
    # The scanner has neither the issuance kit nor the region/manifest.
    # Only the labeled pixel images cross this process boundary.
    command(
        "isolated optical readback",
        [
            "bwrap",
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--clearenv",
            "--ro-bind",
            "/usr",
            "/usr",
            "--symlink",
            "usr/lib",
            "/lib",
            "--ro-bind",
            "/lib64",
            "/lib64",
            "--ro-bind-try",
            "/nix/store",
            "/nix/store",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--tmpfs",
            "/tmp",
            "--setenv",
            "PATH",
            "/tools:/usr/bin",
            "--setenv",
            "HOME",
            "/tmp",
            "--ro-bind",
            shutil.which("zbarimg"),
            "/tools/zbarimg",
            "--ro-bind",
            HERE / "readback.py",
            "/reader.py",
            "--ro-bind",
            plates,
            "/plates",
            "--bind",
            dest,
            "/readback",
            "/usr/bin/python3",
            "/reader.py",
        ],
    )


def transform(kit):
    with tempfile.TemporaryDirectory(prefix="optical-recovery-") as name:
        base = Path(name)
        plates, decoded = base / "plates", base / "decoded"
        plates.mkdir()
        decoded.mkdir()
        originals = issue_plates(kit, plates, base)
        restore_pixels(plates, decoded)
        if {f.name for f in decoded.iterdir()} != originals.keys():
            raise RuntimeError("optical inventory differs from the issued kit")
        for filename, digest in originals.items():
            card = decoded / filename
            if rows_digest(card.read_text().splitlines()) != digest:
                raise RuntimeError("optical recovery changed a card")
            # The holder receives only what the scanner emitted plus the public
            # inventory sheet already in the kit. Replace atomically per card.
            shutil.copyfile(card, kit / (filename + ".scan"))
            (kit / (filename + ".scan")).replace(kit / filename)
        print(
            f"PASS optical kit: {len(list(plates.iterdir()))} finished plates read",
            flush=True,
        )


def controls():
    with tempfile.TemporaryDirectory(prefix="plate-control-") as tmp:
        root = Path(tmp)
        # The independent known answer pins the card as well as its recovered entropy.
        known = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"
        for size in (16, 20, 24, 28, 32):
            entropy = bytes(size) if size == 16 else secrets.token_bytes(size)
            encoded = command(
                "ms encode",
                [os.environ["MS"], "encode", "--hex", "-", "--no-engraving-card"],
                data=entropy.hex().encode(),
            )
            card = "".join(encoded.stdout.decode().split())
            if size == 16 and card != known:
                raise RuntimeError("known-answer ms1 changed")
            image = root / f"control-{size}.png"
            private_cut(card, image, root)
            observed = scan(image).lower()
            decoded = command(
                "ms decode optical card",
                [os.environ["MS"], "decode", "-", "--json"],
                data=observed.encode(),
            )
            if (
                observed != card
                or json.loads(decoded.stdout)["entropy_hex"] != entropy.hex()
            ):
                raise RuntimeError("optical entropy differs from input")
        print(
            "PASS firmware motor readback: five supported entropy lengths, including fixed zero vector",
            flush=True,
        )
        # The pinned geometry fits 938 QR-mode alphanumeric Xs. The adjacent
        # value selects the next QR version and exceeds the plate's safety margin.
        renderer = os.environ["ME_PREVIEW_BIN"]
        for n in (938, 939):
            dest = root / f"capacity-{n}.png"
            p = subprocess.run(
                [renderer, "render", "--format", "png", "--mode", "qr", "--out", dest],
                input=b"X" * n,
                capture_output=True,
                timeout=12,
            )
            if n == 938:
                if p.returncode or scan(dest) != "X" * n:
                    raise RuntimeError("last fitting QR did not read back")
            elif (
                p.returncode != 1
                or b"does not fit a plate" not in p.stderr
                or dest.exists()
            ):
                raise RuntimeError("over-capacity raster was accepted or published")
        blank = root / "no-code.pgm"
        blank.write_bytes(b"P5\n64 64\n255\n" + b"\xff" * 4096)
        try:
            scan(blank)
        except RuntimeError:
            pass
        else:
            raise RuntimeError("scanner accepted a blank plate")
        print(
            "PASS QR-only capacity: 938 symbols read, 939 refused; blank plate refused",
            flush=True,
        )


if __name__ == "__main__":
    try:
        os.umask(0o077)
        controls()
        scenario = None
        if os.environ.get("MT"):
            seed = int(os.environ.get("SCENARIO_SEED", secrets.randbits(64)))
            cell = int(os.environ.get("SCENARIO_CELL", seed % 40))
            scenario = scenario_for(seed, cell)
            print(f"engraving scenario seed={seed} cell={cell}", flush=True)
        sys.exit(run_cli.run(kit_transform=transform, scenario=scenario))
    except (
        OSError,
        ValueError,
        RuntimeError,
        subprocess.SubprocessError,
        KeyError,
    ) as exc:
        # Never forward parser text, child output or rendered payloads.
        if isinstance(exc, RuntimeError):
            sys.exit(str(exc))
        sys.exit(f"engraving drill failed ({type(exc).__name__})")
