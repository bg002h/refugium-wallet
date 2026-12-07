# Engraving host-test Go compatibility

Use the Go 1.26 series for the pinned SeedHammer host tests. The firmware checkout's own `.github/workflows/test.yml` selects `1.26`. The mnemonic-engrave project notes identify the local 1.26.7 toolchain and its Nix 1.26.3 toolchain. This requirement belongs to the host GUI test build.

My original successful build from `/scratch/code/codex-tmp` used

```sh
GO=/scratch/code/shibboleth/.toolchain/go/bin/go \
CARGO_TARGET_DIR="$PWD/fresh-engrave-work/target" RUSTC_WRAPPER= \
five-tool-drill/engraving_surface/prepare.sh "$PWD/fresh-engrave-work/engrave"
```

That executable reports `go version go1.26.7 linux/amd64`. `go env GOFLAGS GOWORK` returned empty values. I independently archived the pinned firmware tree `ce282d6b` into a fresh directory and repeated the decisive build with `GOTOOLCHAIN=local`:

```sh
/scratch/code/shibboleth/.toolchain/go/bin/go test -c \
    -overlay "$fixture/overlay.json" -o "$fixture/fw-cut.test" ./gui
"$fixture/fw-cut.test" -test.list '^TestFreshCardMotion$'
```

The compile succeeded with ordinary Go test vet settings, and the list command printed `TestFreshCardMotion`. The controller separately observed a clean 1.26.3 build.

The checked-in firmware `go.mod` declares `go 1.25.10`, while existing GUI golden tests call `testing.T.ArtifactDir` in `gui/freetext_sizeproof_golden_test.go:111` and `gui/transaction_golden_test.go:104`. This library API appears in the toolchain's `api/go1.26.txt`. Running the older toolchain therefore cannot compile the complete GUI test package. With the controller's 1.27.4 toolchain, the recorded vet diagnostic instead flags those same calls against the module language version. Neither result establishes a production firmware defect.

The smallest reproducibility fix is to document and select the upstream host-test toolchain series, e.g. 1.26.7 in CI. The prepare script can check `GOTOOLCHAIN=local "$go_bin" env GOVERSION` early, report how to supply `GO`, and build with that selection. This preserves the full original GUI test package and its normal vet checks. No temporary module file, application test adapter, new build tag or blanket vet suppression is needed for this configuration. Supporting 1.27 in the firmware project would be a separate decision about its declared compatibility floor.
