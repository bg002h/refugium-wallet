#!/usr/bin/env bash
# The policy job's check that no code reads a docs file the run decision
# would skip (review r1 C-1). Docs files (design/** and **/*.md) are skipped
# by ci/run-decision.sh and by ci.yml's path filters, except the files
# on run-decision.sh's CODE_DOCS list, which count as code. This fails when:
#
#   1. a scanned file names an unlisted docs file: by its full path, or by
#      its file name alone (so a path built from pieces still matches);
#   2. a scanned file names a docs directory in quotes (e.g. "design" or
#      'design/notes/'), or, in a .sh or .py file, unquoted;
#   3. a scanned file outside .github/ globs docs: `*.md`, or a design/
#      path followed by `*`;
#   4. ci.yml's path filter does not re-include exactly the
#      listed files, once (the push filter; no pull_request trigger).
#
# Scanned: every tracked *.rs, *.sh, *.py, *.nix, *.slint, *.toml, *.yml and
# *.yaml file that is not docs, plus listed docs files of those types (they
# are code); not ci/run-decision.sh, ci/run-decision-test.sh or this script,
# which name docs paths as data. False positives are fine (list the file, or
# reword); a false negative is not. Not caught: a name built at run time from
# pieces none of which is the file name, and an unquoted directory name in a
# .rs, .nix, .slint, .toml or .yml file.
#
# usage (from anywhere in the repository): bash ci/code-docs-check.sh
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=run-decision.sh
source "$here/run-decision.sh" # CODE_DOCS, docs_path; runs nothing when sourced
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fails=0
fail() { fails=$((fails + 1)); echo "FAIL $*"; }

code=()
docs=()
while IFS= read -r -d '' f; do
  if docs_path "$f"; then
    docs+=("$f")
    continue
  fi
  case "$f" in
    ci/run-decision.sh | ci/run-decision-test.sh | ci/code-docs-check.sh) ;;
    *.rs | *.sh | *.py | *.nix | *.slint | *.toml | *.yml | *.yaml) code+=("$f") ;;
  esac
done < <(git ls-files -z)

if [ ${#code[@]} -gt 0 ]; then
  # 1. Unlisted docs files, by full path or file name.
  for d in "${docs[@]}"; do
    hits=$(grep -nF -- "${d##*/}" "${code[@]}" /dev/null || true)
    # A bare `readme = "..."` key in a .toml is not a read: cargo reads the
    # readme only for package/publish, which CI never runs. Any other .toml
    # line (a comment naming the file, say) is still checked.
    if [ -n "$hits" ]; then
      kept=""
      while IFS= read -r hit; do
        file=${hit%%:*}
        rest=${hit#*:}
        text=${rest#*:}
        if [[ $file == *.toml && $text =~ ^[[:space:]]*readme[[:space:]]*=[[:space:]]*\"[^\"]*\"[[:space:]]*$ ]]; then
          continue
        fi
        kept+="${kept:+$'\n'}$hit"
      done <<<"$hits"
      hits=$kept
    fi
    [ -z "$hits" ] || fail "$d is named here, but ci/run-decision.sh's CODE_DOCS does not list it:"$'\n'"$hits"
  done

  # 2. Docs directories named in quotes (any file) or bare (.sh, .py).
  is_docs_dir() { # $1 a path; true when tracked docs files sit under it
    local p=$1
    while [[ $p == ./* || $p == ../* || $p == /* ]]; do p=${p#./}; p=${p#../}; p=${p#/}; done
    p=${p%/}
    [[ $p == design || $p == design/* ]] || return 1
    [ -n "$(git ls-files -- "$p/" | head -n 1)" ]
  }
  q="[\"'\`]"
  while IFS= read -r hit; do
    file=${hit%%:*}
    rest=${hit#*:}
    line=${rest%%:*}
    tok=${rest#*:}
    case "$file" in
      *.sh | *.py) tok=${tok#[\"\'\`]}; tok=${tok%[\"\'\`]} ;;
      *) [[ $tok =~ ^$q.*$q$ ]] || continue; tok=${tok:1:${#tok}-2} ;;
    esac
    if is_docs_dir "$tok"; then
      fail "$file:$line names the docs directory $tok: name each file it reads instead, and list it"
    fi
  done < <(grep -noE "$q?[./]*design(/[A-Za-z0-9_.-]+)*/?$q?" "${code[@]}" /dev/null || true)

  # 3. Docs globs, outside the workflows (their path filters are globs).
  for f in "${code[@]}"; do
    [[ $f == .github/* ]] && continue
    hits=$(grep -nE '\*\.md|(^|[^A-Za-z0-9_.-])design(/[A-Za-z0-9_.-]+)*/\*' -- "$f" || true)
    [ -z "$hits" ] || fail "$f globs docs files:"$'\n'"$hits"
  done
fi

# 4. ci.yml's path filters re-include exactly the listed files.
want=$(for d in "${CODE_DOCS[@]}"; do echo "$d"; done | sort)
for w in .github/workflows/ci.yml; do
  if [ ! -f "$w" ]; then
    fail "$w is missing"
    continue
  fi
  got=$(sed -n "s/^ *- '\([^'*!]*\)'\$/\1/p" "$w" | sort)
  [ "$got" = "$want" ] ||
    fail "$w: its path filters must re-include each CODE_DOCS file once (the push filter; alpha mode has no pull_request trigger):"$'\n'"$(diff <(echo "$want") <(echo "$got") || true)"
done

if [ "$fails" -gt 0 ]; then
  echo "code-docs check: $fails failure(s)"
  exit 1
fi
echo "code-docs check: ok (${#code[@]} code files, ${#docs[@]} docs files, ${#CODE_DOCS[@]} listed as code)"
