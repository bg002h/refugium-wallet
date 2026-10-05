# R0-23: owner-sync review of SPEC_framework_slint.md draft 25

Reviewer: independent reviewer (subagent), 2026-10-05. This is a narrow check.
- **Target:** `git diff origin/main -- design/SPEC_framework_slint.md` in /home/claude/refugium-wallet
  (working tree, draft 25; origin/main = a8dd5f2).
- **Owner documents:** branch `claude/project-thread-rcj081`, fetched at **b115fed** ("Plan draft 8, UI
  spec draft 22: fold 09:45Z (signet check via getblocktemplate; five defaults confirmed)").
  - Draft 25 syncs to d376ce1.
  - Since then the branch has three commits: 53839bc (RECHECK2-minors, 0C/0I), a781c90 (fold of RC2) and
    b115fed (fold of 09:45Z).
- Nothing was edited.

## Sources checked

- **Owner documents at b115fed:**
  - the diff d376ce1..b115fed of `SPEC_ui_refugium_wallet.md` and `IMPLEMENTATION_PLAN_mr_gui_v1.md`;
  - UI §4.2 "Finding the node", §10.1 and §10.3;
  - plan A1, F9a, F9b, S7 and R1, the §6 rows, and the fold rows for 09:45Z and RC2.
- **nixpkgs `pkgs/stdenv/generic/check-meta.nix` (master):**
  - `hasDeniedUnfreeLicense` applies `allowUnfreePredicate` to the derivation's attrs. Only an attrs with
    an unfree `meta.license` is refused (`hasUnfreeLicense = attrs: attrs ? meta.license && isUnfree …`).
  - `isUnfree` handles three forms of license: a `licenseType` expression, a single license attrset, and
    a list.
- **nixpkgs licences:**
  - **nixos-25.05 `lib/licenses.nix`:** `mkLicense` has `free ? true` and `redistributable ? free`.
  - **master `lib/licenses/`:** this is now a directory holding `licenses.nix`, `operators.nix` and
    `helpers.nix`. `operators.nix` defines compound expressions (`AND`, `OR`, `WITH`) as
    `{ licenseType = "compound"; operator; licenses; }`, which have no top-level `redistributable`.
    `helpers.nix` has `evaluateProperty` to fold a property over such an expression.

## 1. Resolution of R0-22's Importants

- **R22-I1 (P-15 against plan A1): RESOLVED against d376ce1, then overtaken by b115fed.**
  - What draft 25 does:
    - It records A1's block-1 method as governing.
    - It answers AD7 with the source facts as an information note.
    - It leaves to the plan whether GBT replaces the block-1 hash or is added beside it.
    - It keeps `rpcwhitelist`, and updates the §10 intro and fold row 8.
  - That was correct at d376ce1. The owner has since adopted the note (09:45Z item 1), so the "governing"
    text is now stale. See I1 below.
- **R22-I2 ("Word 3 of 24, hidden"): RESOLVED.**
  - The label is now "Word 3, hidden", with the word count and the words only after the opt-in. It is
    changed in:
    - the §3 Secret display row;
    - the accessibility row, in both places;
    - P-14;
    - O-11.
  - The test now fails when "a display's label … states the word count". 09:30Z item 2 and RC28-M5 are
    cited.
  - "of 24" remains only in the R21-I2 fold row, which is history and was correctly annotated.
  - This matches UI §10.1 at b115fed (L2373 to L2374).
- **R22-I3 (G-15 archive scope): RESOLVED.**
  - G-15 says what the archive covers: the Sitting OS image derivation, and only when it is built from
    the archive's release tag.
  - It names what lies outside the archive: the F9b UF2 (another repository, TinyGo 0.41.1, signed),
    the signed trailer and manifest, and H0's reference data.
  - P-23 offers S7 the two options (a) and (b), and sends F9b the fork-archive ask, with a residual for
    Brian until it is decided.
  - Each claim matches plan S7 ("packed as S3's release file with the pinned F9b image"; the R2 re-sign
    loop) and F9b at b115fed.

## 2. New Critical/Important problems in the draft-25 changes

No new Critical or Important problem was found.
- **P-23:** labelled as a proposal. It is sound; one Nit follows (N1).
- **G-13 and G-13a, fork F9a and F9b:** these match plan F9a, F9b and §6 at b115fed:
  - F9a passes on G-13 alone, "as S1's do";
  - F9b needs two G-13a builders, with O-10 in its Depends;
  - the archive bullet is correctly excluded.
- **G-5a USB-PD:** carries the R2 caveat and keeps engraving out of any claim. P-16 does the same.
  - UI §10.3 (L2466) still states the PD claim flatly. UI §15 (L3393) records it as to be verified in R2.
    That is owner text, not the addendum's.
- **G-5a Windows handles:** the validity test and the `bInheritHandles` / `STARTF_USESTDHANDLES` /
  `Stdio::inherit()` mechanism are named. No new defect beyond what U1's three cases already test.
- **G-15 licences:** the mechanism is correct in principle. Its wording is incomplete; see M1.

### Requested verification: `allowUnfreePredicate` and `meta.license.redistributable`

- **Does `allowUnfreePredicate` admit by name? Yes.**
  - The predicate receives the derivation attrs. `lib.getName pkg` against a fixed list is the
    documented idiom: check-meta's own comment uses `x.name`, and `allowUnfreePackages` uses `getName`.
  - With `allowUnfree` unset, check-meta refuses at evaluation any attrs with an unfree licence that the
    predicate does not admit.
- **Does `redistributable` exist as a license attribute? Yes.**
  - Every `mkLicense` licence carries it, defaulting to `free`. Examples:
    - `unfree` has `redistributable = false`;
    - `unfreeRedistributable` and `unfreeRedistributableFirmware` have `true`.
- **One caveat (M1):** `meta.license` is not always a single attrset, so `meta.license.redistributable`
  as written does not always evaluate.

## 3. Consistency with the owner documents at b115fed

### I1. P-15 records plan A1's block-1 method as "the governing text"; at b115fed the owners replaced it with `getblocktemplate` (09:45Z item 1)

**What the owner documents say at b115fed:**
- Plan A1 now reads:
  - "on Core 26.0 to 28.x A1 calls `getblocktemplate` with rules `["segwit","signet"]`, which returns
    `signet_challenge`";
  - "There is no block-1 hash and no pinned default-signet hash".
- The A1 Done-when tests a freshly started Core 26, 27 or 28 signet node with no peers.
- UI §4.2 "Finding the node" (which cites "framework addendum P-15") says the same.
- Both cite the UI brainstorm ruling 2026-10-05 09:45Z, item 1, which "replaces the block-1 fallback of
  09:25Z".

**What draft 25 says** (as a statement of owner text, not marked as a proposal):
- **P-15:** "**The governing text is plan A1's** (PLAN-R28-M3; … 09:25Z, item 1) … On Core 26.0 to 28.x,
  it records block 1's hash … The default signet's block-1 hash is pinned, UNVERIFIED … This addendum does
  not override that."
- **P-15 Ruling:** "with A1's block-1 method (09:25Z, item 1)".
- **§10 intro:** "P-15 is now an information note for the plan owner, not a rule".
- **Owner-sync fold row 8:** "plan A1's block-1 method (09:25Z, item 1) governs".
- **Header:** "re-syncs to the owner documents at d376ce1".

**Why it matters:**
- This is the same class as R22-I1 and R22-I2: the addendum states as governing owner text something the
  owner documents now contradict.
- An implementer reading the addendum's P-15 would build the block-1 fallback and the pinned hash, which
  the plan has removed.
- The direction is benign: the owners adopted exactly what the information note proposed.

**Fix:**
- Re-sync the header to b115fed and cite 09:45Z.
- In P-15:
  - Record the governing text as the plan's: A1's `getblocktemplate` (rules `["segwit","signet"]`) on
    26.0 to 28.x and `getblockchaininfo` on 29.0 and later, with no block-1 hash and no pinned hash (09:45Z
    item 1).
  - Mark the AD7 information note as adopted.
  - Keep the `rpcwhitelist` limit. A1 at b115fed does not mention it, so it can be offered as a one-line
    proposal: a node whose `rpcwhitelist` omits `getblocktemplate` for Refugium's user is refused, so A1
    should name what it shows then.
- Update the Ruling, the §10 intro and fold row 8.
- Add a fold row for 09:45Z.

No other contradictions were found at b115fed:
- The 09:45Z item 2 and RC2 changes (the A9 check order, the per-plate "engraving completed" mark, S6's
  run-in-progress record, U1 depending on A1) touch nothing the addendum states.
- F9a and F9b, S7, R1, UI §10.1's label and §10.3's caveat agree with draft 25.

## Minor

### M1. G-15's licence rule: `meta.license.redistributable` does not evaluate for list or compound licences, and a package with no `meta.license` passes check-meta as free

- **The expression breaks on non-attrset licences.**
  - `meta.license` may be a list (check-meta's `isUnfree` handles lists). At a master-derived pin such as
    the spike's nixos-26.11pre, it may also be a compound `licenseType` expression (`AND`, `OR`, `WITH`)
    with no top-level `redistributable`.
  - The predicate as written then throws at evaluation for an admitted name. That fails closed, but it
    breaks the build for a package the list meant to admit.
- **A package with no `meta.license` is never checked.** check-meta treats it as free
  (`hasUnfreeLicense` needs `attrs ? meta.license`), and fetchers and raw `derivation`s carry no meta at
  all. R22-M4 asked how this case is treated; draft 25 does not say.
- **Fix:**
  - State the predicate over every licence in the expression, for example `lib.toList` with `all`, or
    `lib.licenses.evaluateProperty "redistributable"` where compound licences exist at the pin.
  - State that packages with no licence metadata are outside this check: an accepted residual, or an
    evaluation-time walk that fails on them.

## Nits

- **N1. P-23 option (a) adds scope and an ordering that §6 does not have.**
  - Under option (a), S7's image hash "equals its line in R1's `SHA256SUMS`". So R1's release set must
    include the Sitting image, and S7 must wait for R1's tag.
  - Today R1 builds the desktop artifacts, and S7 and R1 are parallel inputs to R2 (§6 rows R1 and S7).
  - A clause saying this would let the owner weigh (a) against (b).
- **N2. P-15's citation lines differ slightly from the plan's.** P-15 cites v26.0 L943 to L944; the plan
  at b115fed cites L944, and L726 to L733 and L968 for v28.2. This is moot once I1 is fixed.

## Results by requested check

1. R22-I1: RESOLVED against d376ce1, but overtaken by b115fed (I1). R22-I2: RESOLVED. R22-I3: RESOLVED.
2. No new Critical or Important problem was found in P-23, G-13/G-13a's fork text, G-5a's USB-PD and
   Windows-handle text, or G-15's `allowUnfreePredicate`.
   - `allowUnfreePredicate` does admit by name.
   - `redistributable` is a real licence attribute, defaulting to `free`.
   - The expression needs to handle list and compound licences, and the no-meta case (M1).
3. Against the owner documents at b115fed: P-15 and the fold row and §10 intro around it contradict the
   09:45Z adoption of `getblocktemplate` (I1). Nothing else conflicts.

0C/1I/1M/2N
