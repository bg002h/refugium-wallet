#!/usr/bin/env bash
# Tests for ci/fresh-recovery/alert.sh with a stub `gh` on PATH. The stub records
# each call's argv (one line per call) to $GH_LOG and answers `issue list` from
# $OPEN_ISSUE (empty = none). Exits nonzero, naming the case, on any failure.
# usage: bash ci/fresh-recovery/tests/alert-test.sh
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
alert="$here/../alert.sh"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/bin"
cat > "$work/bin/gh" <<'STUB'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$GH_LOG"
case "$1 $2" in
    "label create") [[ " $* " == *" --force "* ]] || exit 1;;
    "issue list") [[ " $* " == *" --label fresh-recovery-red "* && " $* " == *" --state open "* ]] && printf '%s\n' "${OPEN_ISSUE:-}";;
    "issue create") if [[ -n ${2:-} ]]; then
        while (( $# )); do [[ $1 == --body-file ]] && cp "$2" "$GH_BODY"; shift; done; fi;;
    "issue comment") while (( $# )); do [[ $1 == --body-file ]] && cp "$2" "$GH_BODY"; shift; done;;
    "run list")
        [[ -n ${PREV_RUN:-} ]] || exit 0
        [[ " $* " == *" --status success "* ]] || exit 1
        [[ " $* " == *" --branch main "* ]] || exit 1
        while (( $# )) && [[ $1 != --jq ]]; do shift; done
        [[ -n ${2:-} ]] || exit 1
        jq -nr --argjson id "$PREV_RUN" \
            '[{databaseId:99,event:"pull_request"},{databaseId:$id,event:"schedule"}] | '"$2" || exit 1;;
    "run download") d=; n=; while (( $# )); do [[ $1 == -D ]] && d=$2; [[ $1 == download ]] && n=$2; shift; done
        if [[ $n == "${PREV_RUN:-none}" ]]; then cp "$PREV_FIXTURE" "$d/revs.txt"
        elif [[ -n ${CUR_FIXTURE:-} ]]; then cp "$CUR_FIXTURE" "$d/revs.txt"; fi;;
esac
exit 0
STUB
chmod +x "$work/bin/gh"
export PATH="$work/bin:$PATH"
export GH_LOG="$work/log" GH_BODY="$work/body"
export ALERT_RUN_URL=https://example.invalid/run/1 ALERT_EVENT=schedule ALERT_DATE='2026-12-07 06:00 UTC'

repos=(refugium-wallet mnemonic-refugium mnemonic-toolkit mnemonic-secret mnemonic-key descriptor-mnemonic mnemonic-transaction mnemonic-gui mnemonic-engrave)
mkfix() { # mkfix FILE HEXCHAR : nine valid lines
    : > "$1"; local r; for r in "${repos[@]}"; do printf '%s %s\n' "$(printf "%040d" 0 | tr 0 "$2")" "$r" >> "$1"; done
}
mkfix "$work/good" a
mkfix "$work/prev" b
printf 'not a revision line\n' > "$work/bad"
: > "$work/empty"

fails=0 passed=0
run() { # run RESULT REVFILE : fresh log and body, run the script
    : > "$GH_LOG"; rm -f "$GH_BODY"
    ALERT_RESULT=$1 ALERT_REVISIONS=$2 bash "$alert" > "$work/out" 2>&1 || return $?
}
check() { # check NAME CONDITION-EXIT
    if [[ $2 == 0 ]]; then passed=$((passed+1)); else fails=$((fails+1)); echo "FAIL: $1"; cat "$GH_LOG" 2>/dev/null | sed 's/^/  gh: /'; fi
}
calls() { grep -c "^$1" "$GH_LOG" || true; }

# red, no open issue: label ensured, one issue created, no comment.
OPEN_ISSUE= run failure "$work/good"
[[ $(calls 'label create fresh-recovery-red') == 1 && $(calls 'issue create') == 1 && $(calls 'issue comment') == 0 ]]; check red_no_issue_creates $?
grep -q -- '--label fresh-recovery-red' "$GH_LOG"; check red_no_issue_labelled $?
grep -q 'https://example.invalid/run/1' "$GH_BODY" && grep -q 'schedule' "$GH_BODY" && grep -q '2026-12-07' "$GH_BODY" \
    && [[ $(grep -c '^- .* aaaaaaaa' "$GH_BODY") == 9 ]]; check red_body_has_run_event_date_nine_revisions $?
grep -q 'Last green revisions: not available' "$GH_BODY"; check red_body_no_green_set_says_so $?
# the label is created before the issue.
[[ $(grep -n '^label create' "$GH_LOG" | cut -d: -f1) -lt $(grep -n '^issue create' "$GH_LOG" | cut -d: -f1) ]]; check label_before_issue $?

# red, open issue: one comment, no new issue, no label call.
OPEN_ISSUE=7 run failure "$work/good"
[[ $(calls 'issue comment 7') == 1 && $(calls 'issue create') == 0 && $(calls 'label create') == 0 && $(calls 'issue close') == 0 ]]; check red_open_issue_comments $?

# cancelled alerts like failure.
OPEN_ISSUE= run cancelled "$work/good"
[[ $(calls 'issue create') == 1 ]]; check cancelled_alerts $?

# green, open issue: closed with a comment naming the run, nothing created.
OPEN_ISSUE=7 run success "$work/good"
[[ $(calls 'issue close 7') == 1 && $(calls 'issue create') == 0 && $(calls 'issue comment') == 0 ]]; check green_open_issue_closes $?
grep -q 'https://example.invalid/run/1' "$GH_LOG"; check green_close_names_run $?

# green, none open: only the lookup, no write call.
OPEN_ISSUE= run success "$work/good"
[[ $(calls 'issue close') == 0 && $(calls 'issue create') == 0 && $(calls 'issue comment') == 0 && $(calls 'label') == 0 ]]; check green_no_issue_no_write $?

# revisions file absent, empty or malformed: still alerts, says so.
for f in "$work/missing" "$work/empty" "$work/bad"; do
    OPEN_ISSUE= run failure "$f"
    [[ $(calls 'issue create') == 1 ]] && grep -q 'Tested revisions: not available' "$GH_BODY"; check "red_revisions_unusable_$(basename "$f")" $?
done
OPEN_ISSUE=7 run failure "$work/missing"
[[ $(calls 'issue comment 7') == 1 ]] && grep -q 'not available' "$GH_BODY"; check red_open_revisions_absent_comments $?

# diff against the last green set.
: > "$GH_LOG"; rm -f "$GH_BODY"
OPEN_ISSUE= ALERT_RESULT=failure ALERT_REVISIONS="$work/good" ALERT_PREV_REVISIONS="$work/prev" bash "$alert" > /dev/null
grep -q 'Changed since the last green run' "$GH_BODY" && grep -q -- '- mnemonic-gui bbbbbbbb -> aaaaaaaa' "$GH_BODY"; check red_diff_from_green $?
: > "$GH_LOG"; rm -f "$GH_BODY"
OPEN_ISSUE= ALERT_RESULT=failure ALERT_REVISIONS="$work/good" ALERT_PREV_REVISIONS="$work/good" bash "$alert" > /dev/null
grep -q 'No repository revision changed' "$GH_BODY"; check red_no_change_from_green $?

# fewer than nine recorded: the note appears.
head -n 7 "$work/good" > "$work/seven"
OPEN_ISSUE= run failure "$work/seven"
grep -q 'the run recorded 7' "$GH_BODY"; check red_seven_noted $?

# download path: current and previous revisions fetched through gh.
: > "$GH_LOG"; rm -f "$GH_BODY"
OPEN_ISSUE= PREV_RUN=41 PREV_FIXTURE="$work/prev" CUR_FIXTURE="$work/good" ALERT_RESULT=failure ALERT_RUN_ID=42 bash "$alert" > /dev/null
grep -q 'Changed since the last green run' "$GH_BODY" && [[ $(calls 'run download 42') == 1 && $(calls 'run download 41') == 1 ]]; check red_downloads_current_and_previous $?

# unknown result fails loud.
if OPEN_ISSUE= run skipped "$work/good"; then rc=0; else rc=$?; fi
[[ $rc == 2 && $(calls 'issue') == 0 ]]; check unknown_result_exit_2 $?

echo "alert-test: $passed passed, $fails failed"
[[ $fails == 0 ]]
