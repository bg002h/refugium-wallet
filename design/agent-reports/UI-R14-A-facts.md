R14-A: 0 Critical / 0 Important / 0 Minor / 1 Nit

# R14 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 15 (6939050)

"Lnn" is a line of the spec at 6939050. Diff read: 294f8f9..6939050.
Source read: mnemonic-engrave design/RUNBOOK_custom_boot_key.md, scripts/pico2-bootkey-rehearsal.sh. Not read in source (inferred): that a partly written image leaves only pinned-image and erased sectors; that an earlier release's hash can be listed by a later Sitting release (design text, no source claim).

## Answer

Draft 15 fixes A13-N1 and states it correctly. The new sentences make no false claim about source. One Nit on how the tooling is named.

## Part 1. Disposition of R13-A

| id | Verdict | Source |
|---|---|---|
| A13-N1 KEY_INVALID fails the existing tooling | FIXED | §14 item 5 now says `--sh2-verify-valid` and the Pico 2 rehearsal script must accept `KEY_INVALID` 0xC before the Advanced hardening is offered. RUNBOOK L382 requires `KEY_INVALID == 0`; scripts/pico2-bootkey-rehearsal.sh L716-717 and L828-829 die on a nonzero value. The need is real and the gate is placed right. |

## Part 2. New findings

### Nit

#### R14-N1. `--sh2-verify-valid` and the rehearsal script are one tool, not two

- Where: §14 item 5, the new parenthesis ("`--sh2-verify-valid` and the Pico 2 rehearsal script").
- What is true: `--sh2-verify-valid` is a mode of scripts/pico2-bootkey-rehearsal.sh (L114, L125, L774). The runbook invokes it that way (RUNBOOK L372). The two KEY_INVALID dies sit at L716-717 (the other modes' pre-check) and L828-829; the verify mode's own KEY_INVALID == 0 rule is in the runbook (L382). So one script needs the change, in more than one place.
- Fix: "mnemonic-engrave's boot-key tooling (scripts/pico2-bootkey-rehearsal.sh, including its `--sh2-verify-valid` mode)". Optional.

## Checked and found right (new in draft 15)

- RUNBOOK L516 warns against KEY_INVALID on slot 0 only; the spec uses 0xC on slots 2 and 3, and §14 marks it untested. No contradiction.
- Step 7 spot-check, mismatch handling, custody wording, the benign-image cases (official release, earlier fork release, interrupted install) and the rogue-key text are design statements. None cites an external fact beyond the BOOTSEL-host-can-burn-a-key fact checked in R13. The interrupted-install sector rule is (inferred).
- The new text keeps the OTP state claims unchanged (KEY_INVALID 0xC on slots 2 and 3; page locks); they match R13's reading of otp_data.h and the runbook.
