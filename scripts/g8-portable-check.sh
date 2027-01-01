#!/usr/bin/env bash
# Addendum G-8's CI gates on a SHIPPED Linux binary (`.#linux-portable`, `.#sitting-portable`):
#   - no `GLIBC_` symbol version above 2.28 (`objdump -T`);
#   - linked libraries (DT_NEEDED) within the allow-list: libfontconfig,
#     libudev, libm, libc, libpthread, libdl, libgcc_s, and the interpreter itself;
#   - interpreter /lib64/ld-linux-x86-64.so.2 and no RUNPATH or RPATH.
# usage: scripts/g8-portable-check.sh <binary>
#        scripts/g8-portable-check.sh --expect-fail <binary>
#          (self-test: the binary must FAIL the gates, e.g. the Nix-native
#          build, whose interpreter and RUNPATH point into /nix/store)
set -euo pipefail

expect_fail=0
if [ "${1:-}" = --expect-fail ]; then expect_fail=1; shift; fi
bin=${1:?usage: g8-portable-check.sh [--expect-fail] <binary>}
[ -f "$bin" ] || { echo "g8: no such file: $bin" >&2; exit 2; }
for tool in objdump readelf; do
  command -v "$tool" > /dev/null || { echo "g8: $tool is not installed" >&2; exit 2; }
done

MAX_GLIBC=2.28
ALLOWED='^lib(fontconfig\.so\.1|udev\.so\.1|m\.so\.6|c\.so\.6|pthread\.so\.0|dl\.so\.2|gcc_s\.so\.1)$|^ld-linux-x86-64\.so\.2$'
INTERP=/lib64/ld-linux-x86-64.so.2
problems=()

# Highest GLIBC_x.y[.z] version any dynamic symbol needs.
mapfile -t versions < <(objdump -T "$bin" | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/^GLIBC_//' | sort -u -V)
[ ${#versions[@]} -gt 0 ] || problems+=("no GLIBC_ symbol versions found (is this a dynamic glibc binary?)")
for v in "${versions[@]}"; do
  if [ "$(printf '%s\n%s\n' "$v" "$MAX_GLIBC" | sort -V | tail -n1)" != "$MAX_GLIBC" ]; then
    syms=$(objdump -T "$bin" | grep -F "GLIBC_$v)" | awk '{print $NF}' | sort -u | head -n5 | tr '\n' ' ' || true)
    problems+=("needs GLIBC_$v (> $MAX_GLIBC): $syms")
  fi
done

mapfile -t needed < <(readelf -dW "$bin" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p')
for n in "${needed[@]}"; do
  [[ "$n" =~ $ALLOWED ]] || problems+=("DT_NEEDED $n is not in G-8's allow-list")
done
if readelf -dW "$bin" | grep -E '\((RUNPATH|RPATH)\)' > /dev/null; then
  problems+=("has $(readelf -dW "$bin" | grep -oE '\((RUNPATH|RPATH)\).*')")
fi
interp=$(readelf -lW "$bin" | sed -n 's/.*\[Requesting program interpreter: \(.*\)\]/\1/p')
[ "$interp" = "$INTERP" ] || problems+=("interpreter is '$interp', not $INTERP")

echo "g8: $bin"
echo "g8:   GLIBC versions: ${versions[*]:-none}"
echo "g8:   DT_NEEDED: ${needed[*]:-none}"
echo "g8:   interpreter: ${interp:-none}"
if [ ${#problems[@]} -gt 0 ]; then
  printf 'g8:   FAIL: %s\n' "${problems[@]}" >&2
  if [ "$expect_fail" = 1 ]; then echo "g8: self-test passed (the binary fails the gates, as it must)"; exit 0; fi
  exit 1
fi
if [ "$expect_fail" = 1 ]; then echo "g8: self-test FAILED: $bin passes the gates" >&2; exit 1; fi
echo "g8: passed"
