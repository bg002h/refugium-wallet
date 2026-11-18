Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-17. Fold NOT done: two STOPs raised; spec and gate untouched (head e03c5a8 + this report).

## STOP-A: the spawn script line, two incompatible forms (brief item 6)
The Opus and Fable reports give different `/bin/sh -c` scripts for the same line, and the forms are not a union:
- Opus (architect-w2-stop8-opus.md L85): args `<mr-sitting abs path> sit ...`;
  `p=$1; shift; /usr/bin/env -i PATH="$PATH" TERM="$TERM" LANG="$LANG" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" "$p" "$@"; s=$?; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "press Enter to go on"; read -r _; }; exit "$s"`
  (no `exec`; holds the window after verify or a nonzero exit; the four values read from the terminal child's environment; absolute mr-sitting path).
- Fable (architect-w2-stop8-fable.md L30): args `<PATH> <LANG> <XDG_RUNTIME_DIR> mr-sitting sit ...`;
  `p=$1 l=$2 x=$3; shift 3; exec /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} "$@"`
  (`exec`, so no hold is possible; four values as arguments; `mr-sitting` found by env in the passed PATH; omits an unset LANG key).
Direct conflicts: `exec` vs the hold (the hold needs the shell to survive); absolute path vs bare name (Fable L89-90 rejects the absolute path: `env` reads an argument holding `=` as an assignment; Opus's `"$p"` follows the assignments); unset LANG omitted (Fable) vs `LANG=` (Opus). Merging them means writing a third script, which is a choice the brief reserves. Also the hold prompt text changes under Q-B (`Press Enter to close this window.`) and Opus's hold condition (`[ "$1" = sit ]` after `shift`) reads `$1` after `shift`, i.e. the mr-sitting argument is gone: check when merging. Question: which form, or approve a named merged script.

## STOP-B: `hot ?` / `hot-parent` / `hot-floor-by-letter` stay reachable without the hot-only sitting (brief item 4)
Spec §W2-12 L336-339 and S-03 (L88, `make existing`): the first plan's parent can be a brought seed (the Creator's seed set to "Brought", W2-S-03, whose letter is unknown until the sitting). Then the first plan needs `hot ?` with `hot-parent <person> <role>` and `hot-floor-by-letter` all `none`. Only row w2_hot_only_sitting (L660), the "Plan a phone-wallet-only sitting" action, the second-plan paragraph (L371-379), W2-H-04, Q17 (L557) and the draft `hot` field's "second plan" (L446) are hot-only-exclusive. Question: keep `hot ?` for a brought parent in the first plan (my reading), or forbid a brought parent for a phone wallet? Either is a decision for you.

## Not started
Rulings 1-3, 5, 7 and the rest of 4 and 6 are uncontested but not folded, so the spec is one consistent state (e03c5a8); say if you want them folded with the two STOPs left open.

0C/0I/0M/0N
