#!/usr/bin/env bash
# Windows CI (x86_64-pc-windows-gnu host): put a MinGW-w64 toolchain on PATH,
# with no admin rights.
#
# Why: the build needs two things the 1.92.0 gnu toolchain does not provide.
#  1. dlltool. windows-link 0.2 (under windows-result, windows-strings, ...)
#     links with `kind = "raw-dylib"`, and on *-windows-gnu rustc writes those
#     import libraries by running binutils' dlltool, found ONLY through
#     `-C dlltool=` or PATH (rustc 1.92.0 compiler/rustc_codegen_ssa/src/back/
#     archive.rs, find_binutils_dlltool), never in the toolchain's own dirs.
#     rust-mingw 1.92.0 ships lib/rustlib/x86_64-pc-windows-gnu/bin/
#     self-contained/dlltool.exe, but not on PATH, and GNU dlltool in turn runs
#     the assembler `as` (binutils dlltool.c: gen_lib_file -> make_head ->
#     assemble_file), which rust-mingw does not ship at all. Without both on
#     PATH: "error calling dlltool 'dlltool.exe': program not found".
#  2. A C compiler. secp256k1-sys (bitcoin -> md-codec, mk-codec, mr-codec)
#     compiles libsecp256k1 with the cc crate; rust-mingw's gcc.exe is a linker
#     driver only (its GCC-WARNING.txt: "cannot be used for compiling C files").
#
# What: the MinGW-w64 build Rust 1.92.0's own CI uses for its windows-gnu dist
# (src/ci/scripts/install-mingw.sh: x86_64-14.1.0-release-posix-seh-msvcrt-
# rt_v12-rev0, niXman/mingw-builds-binaries). Its dlltool.exe and
# libwinpthread-1.dll are byte-identical to rust-mingw 1.92.0's (checked below
# when that component is installed). With its gcc on PATH, rustc links through
# it instead of the self-contained copy (link.rs, detect_self_contained_mingw),
# the usual windows-gnu set-up. The shipped Windows binary is not built here
# (it is the flake's cross build, G-12); this job only tests.
#
# Integrity: the archive and 7-Zip's standalone 7zr.exe (from the 7-Zip
# project's GitHub releases) are pinned by sha256. The extracted tree is pinned
# too, by one digest over every file (sha256 of the sorted `sha256sum` list),
# checked after extraction and again on every cache hit, so a partial or
# altered cache is rebuilt, never used. The cache lives under the runner's own
# RUNNER_TOOL_CACHE (per runner; REFUGIUM_CI_CACHE only outside a runner, and
# never a directory other users or jobs write); its dir goes on PATH for the
# rest of the job through $GITHUB_PATH.
set -euo pipefail

rel=14.1.0-rt_v12-rev0
archive_url=https://github.com/niXman/mingw-builds-binaries/releases/download/$rel/x86_64-14.1.0-release-posix-seh-msvcrt-rt_v12-rev0.7z
archive_sha256=bc0de4321141730e83fd2457b1f7639946cc66787bf98ba9b03770d06d414df1
tree_sha256=98470afe6b81e0bdb59f9407054dc2408200fc951249976fe6fa3d91e078adf5
sevenzr_url=https://github.com/ip7z/7zip/releases/download/25.01/7zr.exe
sevenzr_sha256=27cbe3d5804ad09e90bbcaa916da0d5c3b0be9462d0e0fb6cb54be5ed9030875
# Files that must equal rust-mingw 1.92.0's self-contained copies.
declare -A same_as_rust_mingw=(
  [dlltool.exe]=e0873d701561544caaa59b80ba643fa72f2eecf11ccfca29ac83f05db2a8fa01
  [libwinpthread-1.dll]=bdc356a5b162a247acdb8f982b7d03f08799c8fe8ca488a27f90b982158e0948
)

die() { echo "ci-windows-mingw: $*" >&2; exit 1; }
# Hash on stdin: given a path holding a backslash (a Windows path), GNU
# sha256sum escapes the name and prefixes the digest with a backslash.
sha_of() { sha256sum < "$1" | cut -d' ' -f1; }
verify() { # file sha
  local got
  got=$(sha_of "$1")
  [ "$got" = "$2" ] || die "$1: sha256 $got, expected $2"
}
# Git for Windows' find and sort, never C:\Windows\System32's. sha256sum marks
# binary mode with " *" before the name, and Git for Windows' coreutils hashes
# in binary mode by default where Linux's does not: force -b and print the
# list in Linux's default form, so the digest is the same on both.
tree_digest() { # dir
  (cd "$1" && /usr/bin/find . -type f -print0 | LC_ALL=C /usr/bin/sort -z \
    | xargs -0 sha256sum -b | sed 's/^\([0-9a-f]\{64\}\) \*/\1  /' \
    | sha256sum | cut -d' ' -f1)
}

# The runner's own tool cache, which the runner sets per runner (review
# GUI-M1-R3 N2). The tree is verified and then used from a directory only this
# runner's user writes, so the cache must never be shared with another user or
# job: it wins over REFUGIUM_CI_CACHE, which is for a run outside a runner.
base=${RUNNER_TOOL_CACHE:-${REFUGIUM_CI_CACHE:-}}
[ -n "$base" ] || die "set RUNNER_TOOL_CACHE or REFUGIUM_CI_CACHE to a writable directory (not shared with other users or jobs)"
cache="$base/refugium-mingw/$rel"
tree="$cache/mingw64"

if [ -d "$tree" ] && [ "$(tree_digest "$tree")" = "$tree_sha256" ]; then
  echo "ci-windows-mingw: cached, tree verified: $tree"
else
  rm -rf "$cache"
  mkdir -p "$base/refugium-mingw"
  stage=$(mktemp -d "$base/refugium-mingw/stage.XXXXXX")
  trap 'rm -rf "$stage"' EXIT
  curl -fsSL --retry 3 -o "$stage/7zr.exe" "$sevenzr_url"
  verify "$stage/7zr.exe" "$sevenzr_sha256"
  curl -fsSL --retry 3 -o "$stage/mingw.7z" "$archive_url"
  verify "$stage/mingw.7z" "$archive_sha256"
  "$stage/7zr.exe" x -y -bd "-o$(cygpath -w "$stage/x")" "$(cygpath -w "$stage/mingw.7z")" > /dev/null
  got=$(tree_digest "$stage/x/mingw64")
  [ "$got" = "$tree_sha256" ] || die "extracted tree digest $got, expected $tree_sha256"
  mkdir -p "$cache"
  mv "$stage/x/mingw64" "$tree"
  echo "ci-windows-mingw: installed and verified: $tree"
fi
bin="$tree/bin"

# The same dlltool and winpthread the toolchain ships (when rust-mingw is there).
sc="$(rustc --print sysroot)/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained"
for f in "${!same_as_rust_mingw[@]}"; do
  verify "$bin/$f" "${same_as_rust_mingw[$f]}"
  if [ -f "$sc/$f" ]; then
    [ "$(sha_of "$sc/$f")" = "${same_as_rust_mingw[$f]}" ] \
      || die "$sc/$f differs from the pinned $f; re-pin for this toolchain"
    echo "ci-windows-mingw: $f is byte-identical to the toolchain's rust-mingw copy"
  fi
done

# Smoke tests, run as the build will run them: with the toolchain on PATH (gcc's
# cc1.exe, in libexec, finds libwinpthread-1.dll only through PATH).
export PATH="$bin:$PATH"
t=$(mktemp -d)
# 1. dlltool exactly as rustc invokes it (archive.rs,
#    create_mingw_dll_import_lib); rustc treats any stderr output as failure,
#    since dlltool may exit 0 after an error.
printf 'LIBRARY probe.dll\nEXPORTS\n    ProbeFn\n' > "$t/probe.def"
"$bin/dlltool.exe" -d "$(cygpath -w "$t/probe.def")" -D probe.dll \
  -l "$(cygpath -w "$t/libprobe.a")" -m i386:x86-64 -f --64 --no-leading-underscore \
  --temp-prefix "$(cygpath -w "$t/probe")" 2> "$t/stderr"
if [ -s "$t/stderr" ]; then
  cat "$t/stderr" >&2
  die "dlltool wrote to stderr (a failure, as rustc invokes it)"
fi
[ -s "$t/libprobe.a" ] || die "dlltool wrote no import library"
# 2. The C compiler the cc crate will pick.
printf 'int probe(int x) { return x + 1; }\n' > "$t/probe.c"
"$bin/x86_64-w64-mingw32-gcc.exe" -c -O2 "$(cygpath -w "$t/probe.c")" -o "$(cygpath -w "$t/probe.o")"
[ -s "$t/probe.o" ] || die "gcc wrote no object file"
rm -rf "$t"
echo "ci-windows-mingw: dlltool and gcc work ($("$bin/gcc.exe" --version | head -n1))"

# For the rest of the job: rustc finds dlltool.exe (and the linker) on PATH,
# dlltool finds as.exe next to itself, and cc-rs is pointed at this gcc and ar
# by name, so no other MinGW on the runner (windows-latest ships one) is used.
if [ -n "${GITHUB_PATH:-}" ]; then
  cygpath -w "$bin" >> "$GITHUB_PATH"
fi
if [ -n "${GITHUB_ENV:-}" ]; then
  {
    echo "CC_x86_64_pc_windows_gnu=$(cygpath -w "$bin/x86_64-w64-mingw32-gcc.exe")"
    echo "AR_x86_64_pc_windows_gnu=$(cygpath -w "$bin/ar.exe")"
  } >> "$GITHUB_ENV"
fi
