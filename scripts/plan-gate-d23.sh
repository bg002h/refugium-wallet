#!/usr/bin/env bash
# Plan draft 9, lane D23: the machine checks of the plan's printed commands, run
# before a review (plan review r1 fold, Brian 2026-10-19). From the repo root:
#
#   scripts/plan-gate-d23.sh            (KEEP_TARGET=1 keeps the build caches)
#
# It works in scratch git worktrees under /scratch/code/shibboleth/ (removed at the
# end), with CARGO_TARGET_DIR there too, never under /tmp:
#   1. refugium-wallet HEAD with D23-0 step 3 applied (mr-codec to 922027fe, the
#      one-line lock diff, wizard_texts.rs's two paths), then the linux, policy and
#      xvfb jobs' commands, the full suite expecting 0 failures;
#   2. the exact-name filters: D23-0's wizard_texts filter (2 existing tests), each
#      phase's `plan-d23-coverage.py --filters` expression parsed by nextest (0 of its
#      rows exist yet), and the same filter forms on one existing test of
#      `worker.rs` and of `xvfb.rs` (`#[ignore]`d, through `--run-ignored only`);
#   3. mr built at mnemonic-refugium 922027fe, and each fixture the plan names run
#      once with its exact refusal or value (the records derived as m15_offline.rs's
#      `record` does, by a scratch example in the mr worktree);
#   4. the cite check (last line) and the coverage script's --check.
# It prints a NOT COVERED line; a FAIL anywhere exits 1.
set -uo pipefail

ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
PLAN=design/IMPLEMENTATION_PLAN_mr_gui_v1.md
MR_REPO=${MR_REPO:-$ROOT/../mnemonic-refugium}
MR_REV=922027feb6136eea04e33c5600e3b2502d63de66
OLD_REV=f8f8b786cc1936ea6f323f86917987ea2dfffa91
BASE=/scratch/code/shibboleth
WT=$BASE/rw-plan-gate-d23-wt
MRWT=$BASE/rw-plan-gate-d23-mr
TGT=$BASE/rw-plan-gate-d23-target
LOGS=$BASE/rw-plan-gate-d23-logs
NIX=(nix --extra-experimental-features 'nix-command flakes' develop)
pass=0; fail=0; failed=()

ok()  { pass=$((pass+1)); echo "PASS $1"; }
bad() { fail=$((fail+1)); failed+=("$1"); echo "FAIL $1${2:+: $2}"; }

cleanup() {
  cd "$ROOT"
  git worktree remove --force "$WT" 2> /dev/null || true
  git -C "$MR_REPO" worktree remove --force "$MRWT" 2> /dev/null || true
  if [ "${KEEP_TARGET:-0}" != 1 ]; then rm -rf "$TGT"; fi
}
trap cleanup EXIT

rm -rf "$LOGS"; mkdir -p "$LOGS" "$TGT"
git worktree remove --force "$WT" 2> /dev/null || true
git -C "$MR_REPO" worktree remove --force "$MRWT" 2> /dev/null || true
git worktree add --detach "$WT" HEAD > /dev/null
git -C "$MR_REPO" worktree add --detach "$MRWT" "$MR_REV" > /dev/null
echo "plan-gate-d23: refugium-wallet $(git -C "$WT" rev-parse --short HEAD), mr $(git -C "$MRWT" rev-parse --short HEAD), plan from the working tree"

# ---- 1. D23-0 step 3 on a scratch tree -------------------------------------------
cd "$WT"
export CARGO_TARGET_DIR=$TGT/rw
sed -i "s/$OLD_REV/$MR_REV/; s/master a63892c/master 922027fe/; s/workspace (a63892c)/workspace (922027fe)/" Cargo.toml
"${NIX[@]}" .# -c cargo update --offline -p mr-codec > "$LOGS/update.log" 2>&1 || bad "cargo update -p mr-codec" "$(tail -1 "$LOGS/update.log")"
lock=$(git diff --numstat Cargo.lock)
if [ "$lock" = "1	1	Cargo.lock" ] && git diff -U0 Cargo.lock | grep -q "^+source = \"git+https://github.com/bg002h/mnemonic-refugium?rev=$MR_REV#$MR_REV\"$"; then
  ok "D23-0 lock diff is mr-codec's source line only"
else
  bad "D23-0 lock diff" "$lock"
fi
n=$(grep -c 'mr_file("crates/mr-cli/src/create.rs")' crates/refugium-view/tests/wizard_texts.rs)
sed -i 's#mr_file("crates/mr-cli/src/create.rs")#mr_file("crates/mr-codec/src/app/create.rs")#' crates/refugium-view/tests/wizard_texts.rs
[ "$n" = 2 ] && ok "D23-0 wizard_texts.rs: 2 paths repointed" || bad "D23-0 wizard_texts.rs paths" "$n found"

run() { # name, log, command...
  local name=$1 log=$2; shift 2
  if "$@" > "$LOGS/$log" 2>&1; then ok "$name"; else bad "$name" "see $LOGS/$log"; fi
}
run "linux: fmt"            fmt.log     "${NIX[@]}" .# -c cargo fmt --all --check
run "linux: nextest (full)" nextest.log "${NIX[@]}" .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast
grep -E '^ *Summary' "$LOGS/nextest.log" | tail -1
grep -Eq 'tests run: [0-9]+ passed' "$LOGS/nextest.log" && ! grep -Eq '[0-9]+ failed' "$LOGS/nextest.log" \
  && ok "linux: nextest 0 failures" || bad "linux: nextest failures"
run "linux: doc tests"      doc.log     "${NIX[@]}" .# -c cargo test --locked --workspace --doc
run "linux: clippy"         clippy.log  "${NIX[@]}" .# -c cargo clippy --locked --workspace --all-targets -- -D warnings
run "linux: clippy windows-gnu" clippyw.log "${NIX[@]}" .# -c cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
run "policy: deny --self-test"  deny.log  "${NIX[@]}" .# -c bash scripts/deny.sh --self-test
run "policy: codec-check"       codec.log "${NIX[@]}" .# -c bash scripts/codec-check.sh
run "policy: codec-check --self-test" codecst.log "${NIX[@]}" .# -c bash scripts/codec-check.sh --self-test
run "policy: check-unwrap-deny" unwrap.log "${NIX[@]}" .# -c bash scripts/check-unwrap-deny.sh
run "xvfb: scripts/xvfb-tests.sh" xvfb.log "${NIX[@]}" .#xvfb -c scripts/xvfb-tests.sh
run "g13: scripts/g13-repro.sh parses (bash -n)" g13.log bash -n scripts/g13-repro.sh

# regtest gate: scripts/regtest.sh is written in D23-2; check the flags it passes
# exist in this nextest, and the feature check's printed command.
"${NIX[@]}" .# -c cargo nextest run --help > "$LOGS/nexthelp.log" 2>&1
for f in --run-ignored --no-tests --no-fail-fast --features; do
  grep -q -- "$f" "$LOGS/nexthelp.log" && ok "regtest: nextest has $f" || bad "regtest: nextest lacks $f"
done
t=$("${NIX[@]}" .# -c cargo tree --locked -p mr-gui -e normal,build,features --target all 2> "$LOGS/tree.err" | grep -c test-regtest)
[ "$t" = 0 ] && ok "regtest: cargo tree feature check prints 0" || bad "regtest: cargo tree feature check" "$t"

# ---- 2. exact-name filters --------------------------------------------------------
count() { # nextest list, one line per test: count of matches
  "${NIX[@]}" .# -c cargo nextest list --locked --message-format oneline "$@" 2> "$LOGS/list.err" | grep -c . || true
}
run "D23-0 wizard_texts filter runs" wt.log "${NIX[@]}" .# -c cargo nextest run --locked -p refugium-view -E 'binary(wizard_texts) & (test(=preset_descriptions_are_the_pinned_mr_sources) | test(=preset_notes_are_the_pinned_mr_sources))'
grep -q 'Starting 2 tests' "$LOGS/wt.log" && ok "D23-0 wizard_texts filter: 2 tests" || bad "D23-0 wizard_texts filter count" "$(grep Starting "$LOGS/wt.log")"
c=$(count --workspace -E 'binary(worker) & test(=work_runs_off_the_ui_thread_and_returns_on_it)')
[ "$c" = 1 ] && ok "filter form on worker.rs: 1" || bad "filter form on worker.rs" "$c"
c=$(count -p mr-gui --test xvfb --run-ignored only -E 'test(=a_real_session_writes_nothing)')
[ "$c" = 1 ] && ok "xvfb filter form (--run-ignored only): 1" || bad "xvfb filter form" "$c"
c=$(count --workspace -E 'test(=a_real_session_writes_nothing)')
[ "$c" = 0 ] && ok "an #[ignore]d test without --run-ignored: 0 (why the xvfb form passes it)" || bad "ignored default count" "$c"
for p in 0 1 2 3 4 5 6 7 8; do
  out=$(python3 "$ROOT/scripts/plan-d23-coverage.py" "$ROOT/$PLAN" --filters "D23-$p")
  echo "$out" | sed "s/^/  D23-$p /" | cut -c1-120
  while IFS= read -r line; do
    kind=${line%% *}; expr=$(printf '%s' "$line" | sed -n "s/.* -E '\(.*\)'$/\1/p")
    case $kind in
      default) # nextest refuses binary(<file>) for a file not written yet ("operator
               # didn't match any binary names"), so each such file is replaced by the
               # existing binary wizard_model to check the expression's syntax; a
               # missing file at a phase close therefore fails the command.
               sub=$expr
               for f in $(printf '%s' "$expr" | grep -o 'binary([a-z0-9_]*)' | sed 's/binary(\(.*\))/\1/' | sort -u); do
                 ls crates/*/tests/"$f".rs > /dev/null 2>&1 || sub=${sub//binary($f)/binary(wizard_model)}
               done
               c=$(count --workspace -E "$sub")
               if [ "$c" = 0 ] && ! grep -qi error "$LOGS/list.err"; then ok "D23-$p default filter parses (0 of its rows exist yet)"; else bad "D23-$p default filter" "$c; $(grep -i error "$LOGS/list.err" | head -2)"; fi
               c=$(count --workspace -E "$expr")
               if [ "$c" = 0 ] && grep -q "operator didn't match any binary names" "$LOGS/list.err"; then ok "D23-$p as printed fails closed before its files exist"; else bad "D23-$p as printed, before its files exist" "$c"; fi ;;
      xvfb)    c=$(count -p mr-gui --test xvfb --run-ignored only -E "$expr")
               if [ "$c" = 0 ] && ! grep -qi error "$LOGS/list.err"; then ok "D23-$p xvfb filter parses (0 rows exist yet)"; else bad "D23-$p xvfb filter" "$c"; fi ;;
      regtest) ok "D23-$p regtest rows listed (run by scripts/regtest.sh, D23-2)" ;;
    esac
  done <<< "$out"
done

# ---- 3. mr at 922027fe and the plan's fixtures --------------------------------------
cd "$MRWT"
export CARGO_TARGET_DIR=$TGT/mr
mkdir -p crates/mr-codec/examples
cat > crates/mr-codec/examples/d23_record.rs << 'EOF'
//! Scratch (refugium-wallet scripts/plan-gate-d23.sh): the record of a public signet
//! test wallet as m15_offline.rs's `record` derives it. Args: word, seat j, path p.
use mr_codec::Network;
use mr_codec::seeds::{Seed, SeedLanguage};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let idx: u16 = match a[1].as_str() {
        "bacon" => 138, "flag" => 705, "gas" => 768, "slice" => 1627,
        "summer" => 1737, "they" => 1796, "zebra" => 2044, w => panic!("{w}"),
    };
    let (j, p): (u8, u32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let mut bits = Vec::new();
    for _ in 0..24 { bits.extend((0..11).rev().map(|b| (idx >> b) & 1 == 1)); }
    let e: Vec<u8> = bits[..256].chunks(8).map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | u8::from(b))).collect();
    let s = Seed::from_entropy(SeedLanguage::English, &e, "").unwrap();
    let path: bitcoin::bip32::DerivationPath = format!("m/270028'/1'/{p}'").parse().unwrap();
    println!("@{j}=[{}/270028h/1h/{p}h]{}", s.master_fingerprint(), s.xpub_at(&path, Network::Signet).unwrap());
}
EOF
if cargo build --locked --offline -p mr-cli -p mr-codec --example d23_record > "$LOGS/mrbuild.log" 2>&1; then ok "mr 922027fe builds"; else bad "mr build" "see $LOGS/mrbuild.log"; fi
MR=$CARGO_TARGET_DIR/debug/mr; REC=$CARGO_TARGET_DIR/debug/examples/d23_record
cd "$LOGS"
"$MR" --version | grep -q '(922027fe)' && ok "mr --version names 922027fe" || bad "mr --version"
REC0=$("$REC" bacon 0 0); REC1=$("$REC" zebra 1 1); B1=$("$REC" bacon 1 1); F2=$("$REC" flag 2 2); Z3=$("$REC" zebra 3 3)
[ "$REC0" = '@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ' ] \
  && [ "$REC1" = '@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn' ] \
  && ok "record derivation reproduces the API spec's REC0 and REC1" || bad "record derivation"
for v in "$B1" "$F2" "$Z3"; do grep -qF -- "$v" "$ROOT/$PLAN" && ok "plan's same-seed record ${v:0:30}… matches" || bad "plan record ${v:0:30}"; done
CARD=mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc
BADCARD=mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6ua
P0="mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq"
P1="mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq"
SC0=2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5
SC1=2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a
TIP=(--height 324700 --time 1790985704)
OH=(--template-preset owner-heir --preset none --role creator=creator:B --role heir1=heir:P --seat-map B,P --no-other-cards-on-these-paths)

fx() { # name, expected exit, grep -F needle (in stdout+stderr; "LAST:" = last stderr line starts with), command...
  local name=$1 want=$2 needle=$3; shift 3
  "$@" > "fx.out" 2> "fx.err"; local got=$?
  local hit=1
  case $needle in
    LAST:*) [[ "$(tail -n1 fx.err)" == "${needle#LAST:}"* ]] && hit=0 ;;
    STDLAST:*) [[ "$(tail -n1 fx.out)" == "${needle#STDLAST:}"* ]] && hit=0 ;;
    *) cat fx.out fx.err | grep -qF -- "$needle" && hit=0 ;;
  esac
  if [ "$got" = "$want" ] && [ $hit = 0 ]; then ok "fixture $name (exit $got)"; else bad "fixture $name" "exit $got, last: $(tail -n1 fx.err) $(tail -n1 fx.out)"; fi
}
fx "api_create_spec_example_card: set id"  0 "set id: c28a084c0fcb06a1"   "$MR" --network signet create "${OH[@]}" "${TIP[@]}" --keys "$REC0" "$REC1"
fx "api_create_spec_example_card: digest"  0 "card digest: 7cd98b1f15bf0b1b" "$MR" --network signet create "${OH[@]}" "${TIP[@]}" --keys "$REC0" "$REC1"
fx "create_step3_path_line (no keys)"      1 "LAST:mr: create needs a key for every seat:" "$MR" --network signet create "${OH[@]}" "${TIP[@]}"
fx "create_step4_wrong_path_refusal (REC1's record at @0)" 1 "is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'" "$MR" --network signet create "${OH[@]}" "${TIP[@]}" --keys "@0=${REC1#@1=}" "@1=${REC0#@0=}"
SS=(--template-preset 2of3-heir --preset none --role creator=creator:B --role cosigner1=cosigner:F --role heir1=heir:P --seat-map B,B,F,P --no-other-cards-on-these-paths)
fx "create_step4_consents: --same-seed refusal" 1 'LAST:mr: seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum is weaker than it looks; pass `--same-seed` to accept' \
  "$MR" --network signet create "${SS[@]}" "${TIP[@]}" --keys "$REC0" "$B1" "$F2" "$Z3"
fx "create_step4_consents: mints with same_seed (set id)" 0 "set id: a7ff7335fd5c15ce" "$MR" --network signet create "${SS[@]}" "${TIP[@]}" --keys "$REC0" "$B1" "$F2" "$Z3" --same-seed
fx "create_step4_consents: mints with same_seed (digest)" 0 "card digest: 10f0160bf51b65c7" "$MR" --network signet create "${SS[@]}" "${TIP[@]}" --keys "$REC0" "$B1" "$F2" "$Z3" --same-seed
fx "check_s5_1_checked"                    0 "STDLAST:verify: passed" "$MR" --network signet verify "$CARD" --keys "@0=$P0" "@1=$P1" --seat-check "$SC0" --seat-check "$SC1"
fx "check_s5_2_not_every_seat_tied"        0 "STDLAST:verify: passed, but " "$MR" --network signet verify "$CARD" --keys "@0=$P0" "@1=$P1"
fx "check_missing_plate_refused_at_verify" 1 'LAST:mr: seat @1, letter P: no seed and no plate given: give seat @1'"'"'s seed with `--seeds` or its mk1 plate with `--keys`;' \
  "$MR" --network signet verify "$CARD" --keys "@0=$P0" --seat-check "$SC0" --seat-check "$SC1"
fx "check_s5_5_verify_refused (checksum)"  1 "the mr1 checksum does not verify" "$MR" --network signet verify "$BADCARD" --keys "@0=$P0" "@1=$P1"
fx "restore_set_id_in_digest"              1 "2137a84b584e5429 is this card's set id, not its digest" "$MR" --network signet verify "$CARD" --keys "@0=$P0" "@1=$P1" --digest 2137a84b584e5429
fx "check_wrong_digest"                    1 "this is not that engraving" "$MR" --network signet verify "$CARD" --keys "@0=$P0" "@1=$P1" --digest 0000000000000000
fx "check_plates_unbound_any_order"        0 "STDLAST:verify: passed" "$MR" --network signet verify "$CARD" --keys "$P1" "$P0" --seat-check "$SC0" --seat-check "$SC1"
fx "api_address_restore_set_index0"        0 "tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n" "$MR" --network signet address "$CARD" --keys "@0=$P0" "@1=$P1" --seat-check "$SC0" --seat-check "$SC1" --epoch 0 --slot 0 --index 0 "${TIP[@]}"
cd "$ROOT"

# ---- 4. cite check and coverage --------------------------------------------------
cc=$(python3 design/agent-reports/ui-spec-create-restore-cite-check.py 2>&1); rc=$?
echo "cite-check: $(echo "$cc" | grep 'mr citations:') ; $(echo "$cc" | tail -1)"
[ $rc = 0 ] && ok "cite check" || bad "cite check" "$(echo "$cc" | grep MISS | head -3)"
cov=$(python3 scripts/plan-d23-coverage.py "$PLAN" --check 2>&1); rc=$?
echo "$cov"
[ $rc = 0 ] && ok "coverage --check" || bad "coverage --check"

echo "NOT COVERED: scripts/regtest.sh, ci/regtest/get-core.sh and the regtest job (written in D23-2; only their nextest flags and the cargo tree command are checked); the windows job (needs a Windows host) and g13 (self-hosted, needs /var/lib/refugium-g13-build: syntax only); whether any RED row can fail or its Expected matches the spec; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); the Slint screens."
echo "plan-gate-d23: $pass passed, $fail failed${failed[*]:+ (${failed[*]})}"
[ $fail = 0 ]
