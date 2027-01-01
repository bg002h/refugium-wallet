#!/usr/bin/env bash
# scripts/regtest.sh <core-bin-dir>: the regtest rows on one Bitcoin Core (plan lane D23).
set -uo pipefail
EXPECT_310100=76
EXPECT_290000=6
EXPECT_320100=5
dir=${1:?usage: scripts/regtest.sh <core-bin-dir>}
first=$("$dir/bitcoind" -version 2> /dev/null | head -n 1)
case $first in
  *v31.1.0*) v=310100; expect=$EXPECT_310100
             FILTER='(test(/(^|::)regtest_/) | test(/^scpp_regtest_/) | test(/^grp_regtest_/) | test(/^vm_regtest_/) | test(=skp_heir_group_in_keys) | test(=skp_whole_way_spend) | test(/^mainnet_core_/)) - test(=regtest_core29_checks_pass)' ;;
  *v29.0.0*) v=290000; expect=$EXPECT_290000
             FILTER='test(=regtest_core29_checks_pass) | test(=regtest_restore_fresh_watching) | test(/(^|::)regtest_nt_/)' ;;
  *v32.1.0*) v=320100; expect=$EXPECT_320100
             FILTER='test(=regtest_restore_fresh_watching) | test(/(^|::)regtest_nt_/)' ;;
  *) echo "regtest: $dir: not Core 32.1.0, 31.1.0 or 29.0.0"; exit 1 ;;
esac
export RW_BITCOIN_BIN=$dir RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=$v
mkdir -p target
log=target/regtest-$v.log
cargo nextest run --locked -p refugium-node -p refugium-view \
  --features refugium-node/test-regtest,refugium-view/test-regtest \
  --run-ignored only --no-fail-fast --no-tests=fail -E "$FILTER" > "$log" 2>&1
status=$?
if [ "$status" != 0 ]; then
  grep -E '^ +FAIL ' "$log" | sed 's/^ */regtest: /' | sort -u
  echo "regtest: Core $v: nextest exited $status (log: $log)"
  exit 1
fi
summary=$(grep -E '^ +Summary \[' "$log" | tail -n 1)
n=; p=
if [[ $summary =~ \]\ +([0-9]+)\ tests?\ run:\ ([0-9]+)\ passed ]]; then
  n=${BASH_REMATCH[1]}; p=${BASH_REMATCH[2]}
fi
if [ "$n" != "$expect" ] || [ "$p" != "$expect" ]; then
  echo "regtest: Core $v: ${n:-no} rows run, ${p:-no} passed, expected $expect (log: $log)"
  exit 1
fi
echo "regtest: Core $v: $p of $expect rows passed"
