#!/usr/bin/env bash
# Open, update or close the one "fresh-recovery-red" issue after a scheduled or
# dispatched fresh-recovery run. Nothing is gated on it; it only makes a red
# nightly visible. Only the GitHub CLI (`gh`) is called.
#
# Inputs (environment):
#   ALERT_RESULT     the recovery job result: success, failure or cancelled
#   ALERT_RUN_URL    URL of this workflow run
#   ALERT_EVENT      the triggering event (schedule or workflow_dispatch)
#   ALERT_REVISIONS  optional path of the tested-revisions file ("<40 hex> <repo>"
#                    per line); if unset and ALERT_RUN_ID is set, it is downloaded
#                    from that run's "fresh-revisions" artifact
#   ALERT_RUN_ID     optional run id: with it the script downloads this run's
#                    revisions and the newest earlier green run's revisions
#   ALERT_PREV_REVISIONS  optional path of the last green revisions file
#   ALERT_DATE       optional date text (default: now, UTC)
#   GH_REPO / GH_TOKEN are read by gh itself.
# A missing, empty or malformed revisions file never stops the alert: the issue
# text says the revisions are unavailable. An unknown result exits 2.
set -euo pipefail

label=fresh-recovery-red
want=9
result=${ALERT_RESULT:?ALERT_RESULT is required}
url=${ALERT_RUN_URL:?ALERT_RUN_URL is required}
event=${ALERT_EVENT:?ALERT_EVENT is required}
date_text=${ALERT_DATE:-$(date -u '+%Y-%m-%d %H:%M UTC')}
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

rev_ok() { # rev_ok FILE: succeed only for a non-empty file of "<40 hex> <name>" lines
    [[ -f $1 && -s $1 ]] || return 1
    ! grep -qvE '^[0-9a-f]{40} [A-Za-z0-9._-]+$' "$1"
}

if [[ -z ${ALERT_REVISIONS:-} && -n ${ALERT_RUN_ID:-} ]]; then
    mkdir "$work/cur"
    gh run download "$ALERT_RUN_ID" -n fresh-revisions -D "$work/cur" >/dev/null 2>&1 || true
    ALERT_REVISIONS="$work/cur/$(ls "$work/cur" 2>/dev/null | head -n 1)"
fi
rev=${ALERT_REVISIONS:-/nonexistent}
prev=${ALERT_PREV_REVISIONS:-/nonexistent}
if [[ $prev == /nonexistent && -n ${ALERT_RUN_ID:-} && $result != success ]]; then
    prev_id=$(gh run list --workflow fresh-recovery.yml --branch main --status success --limit 20 \
        --json databaseId,event --jq '[.[] | select(.event != "pull_request")][0].databaseId // empty' 2>/dev/null || true)
    if [[ -n $prev_id && $prev_id != "$ALERT_RUN_ID" ]]; then
        mkdir "$work/prev"
        gh run download "$prev_id" -n fresh-revisions -D "$work/prev" >/dev/null 2>&1 || true
        prev="$work/prev/$(ls "$work/prev" 2>/dev/null | head -n 1)"
    fi
fi

revisions_text() {
    if ! rev_ok "$rev"; then
        echo "Tested revisions: not available (the revisions file is missing or malformed)."
        return
    fi
    local n
    n=$(cut -d' ' -f2 "$rev" | sort -u | wc -l)
    echo "Tested revisions (${n} of ${want} repositories):"
    echo
    sed 's/^\([0-9a-f]*\) \(.*\)$/- \2 \1/' "$rev"
    if (( n != want )); then
        echo
        echo "Note: ${want} repositories were expected; the run recorded ${n}."
    fi
    echo
    if rev_ok "$prev"; then
        local changed
        changed=$(awk 'NR==FNR { old[$2] = $1; next }
            ($2 in old) && old[$2] != $1 { printf "- %s %s -> %s\n", $2, substr(old[$2],1,8), substr($1,1,8); next }
            !($2 in old) { printf "- %s new at %s\n", $2, substr($1,1,8) }' "$prev" "$rev")
        if [[ -n $changed ]]; then
            echo "Changed since the last green run:"
            echo
            echo "$changed"
        else
            echo "No repository revision changed since the last green run."
        fi
    else
        echo "Last green revisions: not available."
    fi
}

open_issue() {
    gh issue list --label "$label" --state open --limit 1 --json number --jq '.[0].number // empty'
}

case "$result" in
    failure|cancelled)
        body="$work/body.md"
        {
            echo "The fresh-recovery run did not pass (result: ${result})."
            echo
            echo "- Run: ${url}"
            echo "- Event: ${event}"
            echo "- Date: ${date_text}"
            echo
            revisions_text
        } > "$body"
        num=$(open_issue)
        if [[ -n $num ]]; then
            gh issue comment "$num" --body-file "$body"
        else
            gh label create "$label" --force --color B60205 \
                --description 'The nightly fresh-recovery run is red' >/dev/null
            gh issue create --title 'Fresh recovery is red' --label "$label" --body-file "$body"
        fi;;
    success)
        num=$(open_issue)
        if [[ -n $num ]]; then
            gh issue close "$num" --comment "Fresh recovery is green again: ${url} (${event}, ${date_text})."
        else
            echo 'Green and no open fresh-recovery-red issue: nothing to do.'
        fi;;
    *)
        echo "alert.sh: unknown recovery result '${result}'" >&2
        exit 2;;
esac
