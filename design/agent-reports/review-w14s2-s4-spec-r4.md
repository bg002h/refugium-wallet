**⚠ r4: 0C/3I/4M/2N**
# S4 spec review r4 (final, Sonnet medium)

Head 87ac026, design/SPEC_w14s2_s4_create.md read whole (1264 lines). Scratch rows run on installed mr 0.1.0-alpha.1 (34e5a635).

## Important

### I-1 [pre-existing] The hot_cold_seed rule is narrower than mr's: a short wait also needs the consent (S4-8, "The consents" bullet)

Text: "A seed that spends alone with no lock (...) and is also a key of a multi-key path (...) is refused without it". The tick label's seeds are "those the rule above names, computed by the wallet".
mr's rule (crates/mr-codec/src/hot.rs@34e5a635 `hot_cold_guard`) is a single-key path whose opening is within the short delay (SHORT_DELAY_BLOCKS 2,016 blocks; 2,016 x 660 s on the time axis), not "no lock". Run:
```
seats bacon bacon slice / role creator=creator:B / role cosigner1=cosigner:M
template wsh(or_i(and_v(v:pkh(@0),older(2016)),multi(2,@1,@2)))   -> exit 1
 mr: seat @0's seed alone spends after 12 days, and the same seed sits in a multi-key quorum at seat @1: ... pass `--hot-cold-seed` to accept
older(2017) -> exit 0;  older(4194304+ceil(15*86400/512)) (15 days) -> exit 1;  16 days -> exit 0
```
Reachable from the menu: Creator "alone after a wait" (M1) with the wait edited to 1 to 2,016 blocks (or 1 to 15 days), plus the Creator in any Multisig (M2) of the card; also a Primary heir with a wait of 2,016 blocks or less, for a person who is also a Co-signer (Warning B only warns). The wallet's rule names no seed, so the consent tick's label list is empty/undefined and Guided/Advanced shows mr's refusal "pass `--hot-cold-seed`" with no tick that sets it.
Fix: replace the sentence "A seed that spends alone with no lock (an Everyday refuge, or a Vault's "<creator> alone, any time") and is also a key of a multi-key path (M2, M3, a Multisig or a Decaying multisig) is refused without it (rows S4-M03, S4-M03c; F5, Q12)." with:
"A seed that spends alone on a path whose opening, for a deposit at the tip, is at most 2,016 blocks away (no lock; or a wait of at most 2,016 blocks, or of at most 15 days; mr's short delay, 2,016 blocks at 660 s a block) and is also a key of a Multisig with k >= 2 or of a Decaying multisig is refused without it (rows S4-M03, S4-M03c, S4-M03d; F5, Q12)." and add a row S4-M03d (the older(2016) template above, exit 1, `err~ alone spends after 12 days`) plus a "short wait" case to test s4_hot_cold_label. (Not-before-only openings within 2,016 blocks were not run; the builder should run them before wording them.) Also in the same bullet replace the two tick labels' "can spend alone at once" / "can each spend alone at once" with "can spend alone at once or within about 15 days" / "can each spend alone at once or within about 15 days" (a 2,016-block wait prints as "after 12 days" in mr's refusal, so "at once" would be false). Row S4-M03d as printed in the fix was run through scripts/s4-spec-gate.sh on a copy of the spec: ok.

### I-2 [pre-existing] Two refuges with the same spending paths reach mr and are refused as "shapes 0 and 1 are equal"; no wallet gate item stops it (S4-4 offers, S4-6 gate)

The same offer can be pressed twice ("Add: <creator> alone, any time" twice; Q22's default names "Everyday 2" expect it), or two refuges can be given the same people and locks. Both derive the same template, slots and delta lines (S4-8), so the shapes file holds two blocks equal but for `name`. Run (seats bacon; two blocks `template wsh(pk(@0))` / `slots none` / names Everyday, Other):
```
exit 1
mr: malformed: shapes 0 and 1 are equal
```
Same with names A/B and the Vault template twice. Differing `slots` (none vs classic) or a different delta line make them unequal (exit 0). The step 3 gate (S4-6 items 1 to 10) has no item for it, so Continue and Mint are enabled and the holder gets mr's terse refusal at step 5 (§4.1.1's generic lead), with nothing saying which refuges.
Fix: (a) in S4-6 "Step 3's gate", after item 10 add:
`11. "<later refuge name> is the same as <earlier refuge name>: a card cannot hold two refuges with the same spending paths. Change one of them, or remove one." (the first refuge, in plane order, whose shapes-file block (S4-8) equals an earlier refuge's block in every line but `name`; <earlier refuge name> is the lowest such refuge)`
(b) change "Items 9 and 10 show at the top of the plane." to "Items 9, 10 and 11 show at the top of the plane.";
(c) add after row S4-M19 the row
```
mr-row S4-M20 two refuges equal but for the name: mr refuses (S4-6 item 11)
seats bacon
role creator=creator:B
shape
template wsh(pk(@0))
slots none
name Everyday
shape
template wsh(pk(@0))
slots none
name Everyday 2
exit 1
err mr: malformed: shapes 0 and 1 are equal
```
(d) s4_refuges_gate_order: "items 1 to 11 in order; item 11 for two Everyday offers pressed twice". (Row run on installed mr as printed: exit 1, that stderr line, name differing; not yet through the gate script.)

### I-3 [pre-existing] DESIGN QUESTION: a Decaying multisig with many people is refused by mr's 4,096-path limit, only after every key is pasted (S4-5 editor, S4-6 gate)

S4-5 lets a Decaying multisig take any n and any "Keys needed at first" 2..n (S4-6 has no limit). mr counts spending paths by enumeration and refuses over 4,096:
```
mr: the member has more than 4,096 spending paths; this release bounds path enumeration at 4,096 as a work limit, not a rule of the format (errata E26): write a k-of-n of single keys as `multi(k, ...)` ...
```
Run (exit 1 at Mint with all keys; the keyless step-4 call does NOT show it, it stops at "create needs a key for every seat"): n = 10 at the default k0 = 6, k1 = 1; n = 8 with k0 = 8; n = 16. Per path the count is C(n + k0 - k1, k0) (21 grid cases, all matched: 3,432 ok, 6,435 refused); but the limit is on the whole refuge's member: two (9,6,1) paths (3,003 each) refuse, and a mix totalling exactly 4,096 by that formula also refused (so a sum rule is not simply additive; not derivable here). The default n=3..9 are fine (n=9: 3,003).
Effect: fails closed, but the holder has pasted n keys first, then sees mr's text ("write ... as `multi(k, ...)`", which in the wallet means: remove the path and add a Multisig). One unusual condition (10 or more people on one Decaying path). Counted I because the spec has no rule and an implementer must choose.
Options (architect): (a) cap Decaying multisig people (e.g. n <= 9) and bound k0 so C(n+k0-k1,k0) <= 3,003 per path, and say nothing about sums; (b) (a) plus a per-refuge ceiling found by the build against mr; (c) leave to mr and add a Mint lead for this line ("<refuge>: a Decaying multisig with this many people is too large for mr. Remove that path, then add a Multisig instead."); (d) a dry-run `create` with wallet-made records at step 3's Continue (largest change).

(I-2's row S4-M20 as printed was likewise run through the gate script on a copy: ok.)

## Minor / Nit (one line each, proposed FOLLOWUPS text)

- M-1 `s4-spec-r4-1` [pre-existing] S4-8 `role` letters: "in letter order ... the main seed's letter followed by their emergency seed's" is ambiguous when the emergency letter sorts before the main one (main F, emergency B: "B,F" or "F,B"?), and says nothing for a Creator whose only path is an Emergency key (no main seed derived; mr accepts `creator=creator:F`, run). mr's output is identical for B,F and F,B (run), so no wrong card. Fix text: "The letters are the person's main seed's letter (when they have a main seed) followed by their emergency seed's, whatever their order; e.g. `creator=creator:B,F`."
- M-2 `s4-spec-r4-2` [pre-existing] Advanced's per-refuge "Slot table: classic" on a refuge with no lock is refused by mr ("preset classic needs a lock ... use preset none", run: exit 1); the spec offers the pill with no hint or gate. Fails closed at Mint with mr's own text naming the fix. Owed: build hides or disables classic for a refuge with no wait and no Not before, with that mr text as the reason.
- M-3 `s4-spec-r4-3` [pre-existing] S4-6 gate item 10's ", or remove every emergency key path" cannot alone fix n = 18 seeds (17 people with an emergency key); the first clause still can. Wording: "remove a person at step 2" is also false advice for a person who is only an Executor (no seed). Owed: "remove a person who holds a key at step 2".
- M-4 `s4-spec-r4-4` [fold a24d4c7] S4-3's new notice "<row title> is now only an executor, so <n> spending path(s) were removed" prints "1 spending path were removed" for n = 1 (the pluralisation sentence covers only the noun). Fix: "... so <n> spending path(s) <was|were> removed ..., "was" for n = 1".
- N-1 `s4-spec-r4-5` [pre-existing] S4-4 name rule "no control character" and "no space at its start or end" do not say which classes: mr refuses Cc (U+0085 refused, run), accepts NBSP/U+3000/U+200B/U+2028 at the ends or inside. Using Rust `char::is_control` and `str::trim` (stricter on whitespace) never mints a refused name; state it.
- N-2 `s4-spec-r4-6` [pre-existing] Mint's refusal "at least 455 days after the current block's time" while the true floor is 39,321,000 s = 455.1 days; a date exactly 455 days ahead is refused under that text. Owed: "at least 455.1 days (39,321,000 s)" or "more than 455 days".

## Case tables checked (no undecided cell found beyond the findings)

Step 2 gate (items 1-6 x Creator/other roles/duplicate names); picker pill enable rules (5 types x tick sets, incl. Creator+Heir transient); defaults (n = 1..6, Days/Blocks); Warning A (equal paths, three equal paths, Primary/Secondary, emergency non-case); Warning B (one-person, k=1, Decaying second phase); Warning D (emergency path counts); gate items 1-10 order; seat derivation (shared seat across refuges, second seat in one refuge: runs M02, M15, M15d ok; descending first-use seats across refuges accepted by mr, run); request fields (role values, tokens, helper+heir, helper+cosigner executor token `executor:cosigner1`, circular executor keeping: all mint, run); delta lines (both deltas in one refuge mint, run); date+blocks/days mixes mint, run; 16-person Multisig mints (run).

Mutations not applicable (no production Rust).

All 3 Important and 5 of the 6 Minor/Nit are pre-existing; 1 (M-4) came from the r3 fold a24d4c7 (Haiku transcription of r3 I-1..I-8 and the architect's I-9 text); the r3 fold's I-1 (Secondary heir Not before), I-9 (kits, S4-M15d, "What Mint makes"), label and `<w1>` texts were otherwise implemented faithfully and run clean.

0 / 3 / 4 / 2
