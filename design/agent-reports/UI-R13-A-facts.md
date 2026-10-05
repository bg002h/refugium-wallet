R13-A: 0 Critical / 0 Important / 0 Minor / 1 Nit

# R13 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 14 (294f8f9)

"Lnn" is a line of the spec at 294f8f9. Diff read: 22ee0cd..294f8f9.
Source read: RUNBOOK_custom_boot_key.md, HARDWARE_INVENTORY.md (via R12), otp_data.h (scratchpad), Coldcard firmware (scratchpad cc), mnemonic-engrave scripts. Not read: RP2350 bootrom source, RP2040 USB id (inferred). mr1 spec: no mr1 text changed.

## Answer

Draft 14 fixes every R12 factual finding. The new technical claims check out against source. One Nit, about tooling the Advanced state would trip. No Critical, Important or Minor.

## Part 1. Disposition of R12 findings

| id | Verdict | Where / source |
|---|---|---|
| M1 KEY_INVALID over-claim | FIXED | L288-290 now says it does not stop a bad image that provisions itself, but after an honest provisioning with it set a later bad image finds no free slot. Matches otp_data.h L725-744 (a KEY_VALID bit is ignored if KEY_INVALID is set; boot keys count only when valid and not invalid) and the spec's own Advanced step (L350-351, KEY_INVALID 0xC on slots 2 and 3). L360-365 stays consistent. |
| M2 half-burned slot 1 | FIXED | L341-343: slot 1 holds the fork's key with valid bit clear, read back the rows, then set the bit. Matches otp_data.h L746-750 (verify before KEY_VALID) and RUNBOOK L340, L363. The precheck (L331) already allows "holds the fork's". |
| N1 fork reads CHIPID | FIXED | "will read ... (inferred: the fork carries no board-unique field today)". Matches HWINV L98-99. |
| N2 any other board | FIXED | L255 says "any other RP2350 board in BOOTSEL". The RP2040 uses a different id (inferred). |
| N3 page-lock wording | FIXED | L333-335 now names LOCK_S and LOCK_BL zero, KEY_R and KEY_W clear in LOCK0. Matches RUNBOOK L210-217 exactly. |

R12-B's factual parts also hold: B12-I1 (plate spot-check outside the Sitting image) and B12-I2 (key hash in slot 2 or 3 decides exposure alone) rest on design plus the BOOTSEL-host-can-burn-a-key fact, which RUNBOOK L357-382 and the bootrom header support.

## Part 2. New findings

### Nit

#### R13-N1. The Advanced state (KEY_INVALID 0xC) fails the repo's existing attestation tooling

- Where: L316-320 (expected state with Advanced: `KEY_INVALID` is 0xC); L360-366 (Advanced hardening, "Untested").
- What is true: RUNBOOK L381-382 says `--sh2-verify-valid` requires `KEY_INVALID == 0`. scripts/pico2-bootkey-rehearsal.sh L716-717 and L828-829 die with "a boot key has been REVOKED. STOP" when KEY_INVALID is nonzero. The runbook step 7 (L516-522) warns against KEY_INVALID on slot 0 only, so the spec's use on slots 2 and 3 does not contradict the runbook, but its tools would read the Advanced state as a revoked unit.
- Fix: in §14 item 5's rehearsal, add that the runbook verifier and the rehearsal script must accept KEY_INVALID 0xC (slots 2 and 3 only) before the Advanced state is used. The spec already says it is untested, so this is a note, not a correction.

## Checked and found right (new in draft 14)

- Coldcard Q "Import from QR Scan" for an ephemeral seed accepts a Standard SeedQR (digit string, 4-digit word indices): shared/decoders.py L23-27, L87-93; testing/test_ephemeral.py L560-577. Compact SeedQR is binary, not digits, so it is not read, as the spec already says (L525). The fingerprint display after loading is the usual temporary-seed flow (inferred; not traced in source), and the spec marks the step (inferred, the plan confirms).
- Coldcard dice hashing and Mk4/Mk5 temporary seed in RAM: unchanged from R12.
- "Mounting the new stick read-only", "plan id as 4 words", session number on each Start or Resume: design text, no source claim.
- Official-release recognition by signature: marked inferred in R12, unchanged.
