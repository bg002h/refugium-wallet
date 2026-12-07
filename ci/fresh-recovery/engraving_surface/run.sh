#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
tools_dir=${ENGRAVE_TOOLS:-"${FRESH_BUILD_ROOT:-$here/../../.build}/engraving-drill-bin"}
export ME=${ME:-"$tools_dir/me"} ME_PREVIEW_BIN=${ME_PREVIEW_BIN:-"$tools_dir/me-preview"}
export ENGRAVE_FW_TEST=${ENGRAVE_FW_TEST:-"$tools_dir/fw-cut.test"}
export MS=${MS:-$(command -v ms)}
for tool in "$ME" "$ME_PREVIEW_BIN" "$ENGRAVE_FW_TEST" "$MS"; do
    [[ -x "$tool" ]] || { echo "Missing engraving drill input $tool" >&2; exit 2; }
done
if [[ "$ME" == "$tools_dir/me" && "$ME_PREVIEW_BIN" == "$tools_dir/me-preview" && "$ENGRAVE_FW_TEST" == "$tools_dir/fw-cut.test" && -f "$tools_dir/revisions.txt" ]]; then
    cat -- "$tools_dir/revisions.txt"
fi
for tool in "$ME" "$ME_PREVIEW_BIN" "$ENGRAVE_FW_TEST"; do sha256sum -- "$tool"; done
command -v zbarimg >/dev/null
export PYTHONDONTWRITEBYTECODE=1
exec python3 "$here/drill.py"
