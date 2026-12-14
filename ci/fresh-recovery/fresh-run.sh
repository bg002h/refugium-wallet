#!/usr/bin/env bash
# Called by run.sh after loading the binary inventory and creating private scratch.
set -eu -o pipefail
mode=${1:?expected pr or nightly}
shift
case $mode in pr|nightly) ;; *) exit 2;; esac
if (($# == 0)); then set -- cli wallet utility engraving; fi
root=$(cd "$(dirname "$0")" && pwd)
export FRESH_MODE=$mode
SCENARIO_SEED=${SCENARIO_SEED:-$(python3 -c 'import secrets; print(secrets.randbits(64))')}
if [[ -z ${SCENARIO_CELL:-} ]]; then
    if [[ $mode == nightly ]]; then
        SCENARIO_CELL=$(python3 -c 'from datetime import datetime,timezone;print(datetime.now(timezone.utc).date().toordinal() % 40)')
    else
        SCENARIO_CELL=$(python3 -c 'import sys; print(int(sys.argv[1]) % 40)' "$SCENARIO_SEED")
    fi
fi
export SCENARIO_SEED SCENARIO_CELL
python3 - <<'PY'
import os
for key, limit in [("SCENARIO_SEED", 2**64), ("SCENARIO_CELL", 40)]:
    raw = os.environ[key]
    if not raw.isascii() or not raw.isdecimal() or len(raw) > 20 or int(raw) >= limit:
        raise SystemExit(f"Invalid public {key}")
PY
sizes=(16 20 24 28 32)
export FRESH_UTILITY_BYTES=${FRESH_UTILITY_BYTES:-${sizes[$((10#$SCENARIO_CELL % 5))]}}
ulimit -c 0
printf 'fresh-v1 mode=%s seed=%s cell=%s\n' "$mode" "$SCENARIO_SEED" "$SCENARIO_CELL"
git -C "$root" rev-parse HEAD
for name in MD MK MS MNEMONIC MT MR MR_SITTING; do
    path=${!name:-}
    if [[ -f $path ]]; then printf '%s %s\n' "$name" "$(sha256sum < "$path" | cut -d' ' -f1)"; fi
done
status=0
personal_kits=false
mature=false
for surface in "$@"; do
    case $surface in
        cli)
            args=()
            if [[ $mode == nightly ]]; then args+=(--nightly); personal_kits=true; fi
            cmd=(python3 "$root/fresh_cli.py" "${args[@]}");;
        gui-journey) cmd=(bash "$root/wallet_surface/run.sh" --visible-wallet-only);;
        wallet)
            cmd=(bash "$root/wallet_surface/run.sh" --wallet-cases-only)
            if [[ $mode == nightly ]]; then personal_kits=true; mature=true; fi;;
        utility) cmd=(bash "$root/utility_surface/run.sh");;
        engraving) cmd=(bash "$root/engraving_surface/run.sh");;
        *) printf 'Unknown surface\n' >&2; exit 2;;
    esac
    if "${cmd[@]}"; then printf 'PASS fresh-%s\n' "$surface"; else
        printf 'FAIL fresh-%s\n' "$surface" >&2
        status=1
    fi
done
# Both surfaces use the same fresh optical sitting. Run it once, including
# when nightly CLI is selected alone or a preceding surface failed.
if [[ $personal_kits == true ]]; then
    if bash "$root/wallet_surface/run.sh" --personal-kits-only; then
        echo 'PASS fresh personal-kit recovery and blind CLI discovery'
    else
        echo 'FAIL fresh personal-kit recovery and blind CLI discovery' >&2
        status=1
    fi
fi
# The heir's GUI payment on a private regtest chain at the heir's lock (OQ-1): nightly, wallet surface.
if [[ $mature == true ]]; then
    if bash "$root/wallet_surface/run.sh" --visible-wallet-mature-only; then
        echo 'PASS fresh heir GUI payment on a mature chain'
    else
        echo 'FAIL fresh heir GUI payment on a mature chain' >&2
        status=1
    fi
fi
exit "$status"
