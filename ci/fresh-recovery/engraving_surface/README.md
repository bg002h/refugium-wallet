# Engraving readback drill

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Backward compatibility and availability are not guaranteed.

This test recovers a funded disposable regtest wallet from optically read plates. It uses the default SeedHammer firmware profile. It exercises the standard ms1 cut that carries a QR of the card. Refugium-profile SeedQR and text-only cuts, physical motion accuracy, lighting and camera focus require their own checks.

## Build

Use a mnemonic-engrave checkout with its pinned `third_party/seedhammer` submodule initialized. The build needs Cargo and Go 1.26.x, the toolchain used by the pinned firmware’s own host-test workflow. Set `GO` if the executable is outside PATH. From the five-tool-drill repository run

```bash
engraving_surface/prepare.sh /path/to/mnemonic-engrave
```

The script builds the production `me` CLI, its version-matched preview sidecar and a native firmware GUI test executable into the drill's sibling `.build/engraving-drill-bin`. Go's overlay includes one extra test file in the firmware build. The source checkout is unmodified. A second argument selects a different output directory. Set `ENGRAVE_TOOLS` to that directory for the run.

## Run

The normal five-tool command exports the CLI tools and Core 31.1 paths. ZBar's `zbarimg`, bubblewrap and Python are required on the host. The isolated reader runs `/usr/bin/python3` and `/usr/bin/zbarimg`, under Linux with the same filesystem layout as the Core drill.

```bash
FIVE_TOOL_ENV=/path/to/environment.sh ./run.sh fresh-engraving
```

Alternatively, source the prepared environment and run `engraving_surface/run.sh`. With `MT` set, the funded case uses `SCENARIO_SEED` and `SCENARIO_CELL` and checks the fresh CLI scenario. Without MT the standalone runner uses the base funded drill.

## What crosses the recovery boundary

- Public md1 and all multipart mk1 cards pass through `me bundle --preview --png`. The sidecar renders the pinned firmware's planned engraving strokes. Missing PNGs fail the test.
- Each secret ms1 passes via stdin to `me sysw pack --no-passphrase --region`. A private simulated flash region enters the real firmware load and confirmation screens. The test records the motor words sent to the simulated engraver. A separate rasterizer interprets step, direction and needle pins. It draws at production scale and stroke width without consulting the source text or QR layout.
- The readback process sees only the blind scanner, its dependencies, the numbered plate images and an empty output directory. ZBar decodes the pixels and reconstructs each stack. Only decoded card files and the public kit instructions reach wallet recovery. An in-memory digest checks exact round-trip identity separately. Bitcoin Core verifies the two funded outputs, the spend, and insufficient-signature refusals.
- Additional controls cover all five BIP39 entropy widths, a fixed all-zero 128-bit vector, unreadable empty media, and the last fitting and first oversized alphanumeric QR at the measured sidecar geometry. These are software and fixture-specific capacity checks. Disposable cards, flash regions, motor streams and images live under private temporary directories. The drill logs operation names and public regtest evidence.
