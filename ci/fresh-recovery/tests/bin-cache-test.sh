#!/usr/bin/env bash
# Tests for ci/fresh-recovery/bin-cache.sh with stub rustc and cargo on PATH.
# Each case prints "ok <name>" or "FAIL <name>" and the run exits nonzero on any FAIL.
# usage: bash ci/fresh-recovery/tests/bin-cache-test.sh
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/stub"
printf '#!/usr/bin/env bash\necho "rustc ${STUB_RUSTC:-1.0} $(cat .git/stub-toolchain 2>/dev/null)"\n' > "$work/stub/rustc"
printf '#!/usr/bin/env bash\necho "cargo ${STUB_CARGO:-1.0}"\n' > "$work/stub/cargo"
chmod +x "$work/stub/rustc" "$work/stub/cargo"
export PATH="$work/stub:$PATH"
source "$here/../bin-cache.sh"
fails=0
check() { if "${@:2}"; then echo "ok $1"; else echo "FAIL $1"; fails=$((fails + 1)); fi; }
mkrepo() { # mkrepo <dir>: one committed file
    git init -q "$1" && echo one > "$1/f" && git -C "$1" add f &&
        git -C "$1" -c user.name=t -c user.email=t@localhost commit -q -m one
}
mkrepo "$work/a"
cp -r "$work/a" "$work/b"            # same tree, different path
cache=$work/cache
mkdir "$work/out" "$work/built"
echo bin-md > "$work/built/md"; echo bin-ms > "$work/built/ms"

key_a=$(bin_cache_key "$work/a" build --offline --locked -p md-cli)
key_b=$(bin_cache_key "$work/b" build --offline --locked -p md-cli)

t_key_ignores_path() { [[ -n $key_a && $key_a == "$key_b" ]]; }
check key_ignores_checkout_path t_key_ignores_path

t_key_ignores_time() { touch -d '2001-01-01' "$work/a/f"; [[ $(bin_cache_key "$work/a" build --offline --locked -p md-cli) == "$key_a" ]]; }
check key_ignores_timestamp t_key_ignores_time

t_miss_empty() { ! bin_cache_restore "$cache" "$key_a" "$work/out" md ms; }
check miss_when_cache_empty t_miss_empty

t_store_restore() {
    bin_cache_store "$cache" "$key_a" "$work/built" md ms &&
        bin_cache_restore "$cache" "$key_a" "$work/out" md ms &&
        cmp -s "$work/out/md" "$work/built/md" && cmp -s "$work/out/ms" "$work/built/ms" &&
        [[ ! -L $work/out/md ]]
}
check store_then_hit_copies_files t_store_restore

t_no_temp_left() { [[ -z $(find "$cache" -maxdepth 1 -name '.tmp.*') ]]; }
check store_leaves_no_temp_dir t_no_temp_left

t_changed_tree() {
    echo two > "$work/b/f"; git -C "$work/b" -c user.name=t -c user.email=t@localhost commit -q -am two
    k=$(bin_cache_key "$work/b" build --offline --locked -p md-cli) && [[ $k != "$key_a" ]]
}
check changed_tree_changes_key t_changed_tree

t_args() { [[ $(bin_cache_key "$work/a" build --offline --locked -p mk-cli) != "$key_a" ]]; }
check changed_args_change_key t_args

t_rustc() { [[ $(STUB_RUSTC=2.0 bin_cache_key "$work/a" build --offline --locked -p md-cli) != "$key_a" ]]; }
check changed_rustc_changes_key t_rustc

t_cargo() { [[ $(STUB_CARGO=2.0 bin_cache_key "$work/a" build --offline --locked -p md-cli) != "$key_a" ]]; }
check changed_cargo_changes_key t_cargo

t_profile_env() { [[ $(CARGO_PROFILE_DEV_DEBUG=none bin_cache_key "$work/a" build --offline --locked -p md-cli) != "$key_a" ]]; }
check changed_profile_env_changes_key t_profile_env

t_jobs_env() { [[ $(CARGO_BUILD_JOBS=3 bin_cache_key "$work/a" build --offline --locked -p md-cli) == "$key_a" ]]; }
check build_jobs_env_does_not_change_key t_jobs_env

t_target_dir_env() { [[ $(CARGO_TARGET_DIR=/some/where bin_cache_key "$work/a" build --offline --locked -p md-cli) == "$key_a" ]]; }
check target_dir_env_does_not_change_key t_target_dir_env

t_dirty_modified() { echo dirty >> "$work/a/f"; ! bin_cache_key "$work/a" build --offline --locked -p md-cli >/dev/null; }
check modified_tree_is_never_cacheable t_dirty_modified
git -C "$work/a" checkout -q -- f

t_dirty_untracked() { echo x > "$work/a/new"; ! bin_cache_key "$work/a" build --offline --locked -p md-cli >/dev/null; }
check untracked_file_is_never_cacheable t_dirty_untracked
rm "$work/a/new"

t_not_git() { mkdir "$work/plain"; ! bin_cache_key "$work/plain" build >/dev/null; }
check non_git_dir_is_never_cacheable t_not_git

t_corrupt() { echo tampered > "$cache/$key_a/md"; rm -f "$work/out/md"; ! bin_cache_restore "$cache" "$key_a" "$work/out" md ms; }
check corrupted_entry_is_a_miss t_corrupt

t_partial() { rm -rf "${cache:?}/$key_a";mkdir -p "$cache/$key_a"; echo x > "$cache/$key_a/md"; ! bin_cache_restore "$cache" "$key_a" "$work/out" md ms; }
check incomplete_entry_is_a_miss t_partial

t_store_twice() { rm -rf "${cache:?}/$key_a";bin_cache_store "$cache" "$key_a" "$work/built" md ms && bin_cache_store "$cache" "$key_a" "$work/built" md ms &&
    bin_cache_restore "$cache" "$key_a" "$work/out2" md ms; }
mkdir "$work/out2"
check second_store_of_same_key_is_harmless t_store_twice

# The toolchain probe runs in the build dir: a per-checkout toolchain (the stub reads .git/stub-toolchain,
# which is in neither the tree nor git status) moves the key whatever the caller's cwd is.
t_toolchain_in_build_dir() {
    cp -r "$work/a" "$work/c" && cp -r "$work/a" "$work/d" &&
        echo 1.92.0 > "$work/c/.git/stub-toolchain" && echo 1.97.0 > "$work/d/.git/stub-toolchain" &&
        kc=$(cd / && bin_cache_key "$work/c" build --offline --locked -p md-cli) &&
        kd=$(cd / && bin_cache_key "$work/d" build --offline --locked -p md-cli) &&
        [[ -n $kc && $kc != "$kd" && $kc == "$(cd "$work/c" && bin_cache_key "$work/c" build --offline --locked -p md-cli)" ]]
}
check toolchain_probed_in_build_dir t_toolchain_in_build_dir

t_ignored_input() {
    mkrepo "$work/ignored" &&
        echo local-config >> "$work/ignored/.git/info/exclude" &&
        touch "$work/ignored/local-config" &&
        ! bin_cache_key "$work/ignored" build --offline --locked -p md-cli
}
check ignored_input_disables_cache t_ignored_input

exit $((fails != 0))
