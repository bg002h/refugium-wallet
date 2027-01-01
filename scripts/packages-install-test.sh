#!/usr/bin/env bash
# Installs and starts the Linux packages on other systems, in containers
# (addendum G-17). On each image: the .deb (Debian and Ubuntu) installs with
# its own dependencies only, --check-libs misses none, a real window opens under
# Xvfb with the class the desktop file names, mr-sitting starts and names its
# commit, and removing it leaves nothing; the .tar.gz and the .AppImage start too. On Fedora and Arch, which take no
# .deb, the libraries come first: on Fedora by the names --check-libs prints.
#
# usage: scripts/packages-install-test.sh DIR COMMIT IMAGE ...
#        DIR holds the packages; COMMIT is the full id they were built from.
#        Images: ubuntu:*, debian:*, fedora:*, archlinux:*.
# env:   DOCKER_ARGS  more arguments for `docker run` (a proxy, say).
# Exit 0 pass, 1 a check failed, 2 usage. Needs docker and the network.
set -euo pipefail

[ $# -ge 3 ] || { sed -n '9,13p' "$0" >&2; exit 2; }

# ---- inside the container -------------------------------------------------------
if [ "$1" = --inside ]; then
  commit=$2 kind=$3 mr=$4 format=$5
  fail() { echo "packages-install-test: $*" >&2; exit 1; }
  quiet() { "$@" > /tmp/log 2>&1 || { tail -n 30 /tmp/log >&2; fail "$*"; }; }
  stem=$(cd /packages && ls ./*.tar.gz); stem=${stem#./}; stem=${stem%-linux-x86_64.tar.gz}
  version="mr-gui ${stem#refugium-wallet-} (${commit:0:8})"

  # What --check-libs misses, for an X11 and for a Wayland desktop. It only
  # loads the libraries, so neither desktop has to be there.
  missing() { # command ...
    { env -u WAYLAND_DISPLAY DISPLAY=:7 "$@" --check-libs || true
      env -u DISPLAY WAYLAND_DISPLAY=wayland-0 "$@" --check-libs || true; } | grep '^MISSING ' | sort -u || true
  }

  # One program: its version line, its libraries, its window.
  try() { # name, command ...
    local name=$1 got pid id=""
    shift
    got=$("$@" --version) || fail "$name: --version failed"
    [ "$got" = "$version" ] || fail "$name: --version says '$got', not '$version'"
    got=$(missing "$@")
    [ -z "$got" ] || fail "$name: --check-libs says $got"
    # A process group of its own: the program is a launcher and a child.
    setsid "$@" --network signet --software-render > /tmp/program.log 2>&1 &
    pid=$!
    for _ in $(seq 60); do
      id=$(xdotool search --onlyvisible --class '^mr-gui$' 2> /dev/null | head -n1) || true
      [ -z "$id" ] || break
      kill -0 "$pid" 2> /dev/null || { cat /tmp/program.log >&2; fail "$name: it ended with no window"; }
      sleep 0.5
    done
    [ -n "$id" ] || { cat /tmp/program.log >&2; fail "$name: no window of class mr-gui in 30 seconds"; }
    # The message that the program could not start is a window of the same class, with this bare title.
    got=$(xdotool getwindowname "$id")
    [ "$got" != "Refugium Wallet" ] || { cat /tmp/program.log >&2; fail "$name: the window is a message, not the wallet"; }
    # All at once: a child that ends alone makes the launcher say so in a window.
    kill -KILL -- "-$pid"
    wait "$pid" 2> /dev/null || true
    for _ in $(seq 20); do
      xdotool search --onlyvisible --class '^mr-gui$' > /dev/null 2>&1 || break
      sleep 0.5
    done
    echo "  $name: ok"
  }
  # The two programs beside mr-gui. mr-sitting names the commit it is pinned at and the format
  # that mr-gui asks for. mr-finalize-sitting has no --version: with no input it ends with 2.
  try_sitting() { # name, folder
    local got
    got=$("$2/mr-sitting" --version) || fail "$1: mr-sitting --version failed"
    [[ $got =~ ^mr-sitting\ [0-9.]+(-alpha\.[0-9]+)?\ \(${mr:0:8}\)$ ]] \
      || fail "$1: mr-sitting --version says '$got', not commit ${mr:0:8}"
    [ "$("$2/mr-sitting" --sitting-format)" = "$format" ] || fail "$1: mr-sitting does not say $format"
    got=0; "$2/mr-finalize-sitting" < /dev/null > /tmp/log 2>&1 || got=$?
    [ "$got" = 2 ] || { cat /tmp/log >&2; fail "$1: mr-finalize-sitting ended with $got"; }
    echo "  $1 mr-sitting: ok"
  }
  # -noreset: else Xvfb starts over when its last client leaves, and refuses the next one that
  # comes at that moment. -nolisten local: else two of these containers on the host's network
  # (DOCKER_ARGS) reach each other's screen.
  screen() { Xvfb :7 -noreset -nolisten local -screen 0 1280x900x24 > /dev/null 2>&1 & export DISPLAY=:7; sleep 2; }

  export HOME=/tmp/home XDG_RUNTIME_DIR=/tmp/run
  mkdir -p "$HOME" "$XDG_RUNTIME_DIR" /tmp/t; chmod 0700 "$XDG_RUNTIME_DIR"
  tar -xzf "/packages/$stem-linux-x86_64.tar.gz" -C /tmp/t
  unpacked=/tmp/t/$stem-linux-x86_64/mr-gui
  cp "/packages/$stem-linux-x86_64.AppImage" /tmp/t/w.AppImage; chmod 0755 /tmp/t/w.AppImage

  case $kind in
    deb)
      export DEBIAN_FRONTEND=noninteractive
      quiet apt-get update
      quiet apt-get install -y --no-install-recommends "/packages/$stem-linux-x86_64.deb"
      # Before the test's own tools: only what the .deb itself brought in.
      lacks=$(missing mr-gui)
      [ -z "$lacks" ] || fail ".deb: a dependency is not in Depends: $lacks"
      quiet apt-get install -y --no-install-recommends xvfb xdotool
      screen
      try .deb mr-gui
      try_sitting .deb /usr/bin
      quiet apt-get remove -y refugium-wallet
      if find /usr /etc /opt /var/lib \( -name '*refugium*' -o -name 'mr-gui*' -o -name 'mr-*sitting' \) ! -path '/var/lib/dpkg/*' | grep .; then
        fail ".deb: removing it left the files above"
      fi
      echo "  .deb removed: ok"
      ;;
    dnf)
      quiet dnf install -y fontconfig
      # A line is: MISSING <soname> (<Debian name> / <Fedora name>)
      mapfile -t names < <(missing "$unpacked" | sed -n 's|^MISSING .* / \(.*\))$|\1|p' | sort -u)
      [ ${#names[@]} -eq 0 ] || quiet dnf install -y "${names[@]}"
      quiet dnf install -y xorg-x11-server-Xvfb xdotool
      screen
      ;;
    pacman)
      quiet pacman -Syu --noconfirm fontconfig libx11 libxcursor libxi libxkbcommon libxkbcommon-x11 \
        wayland libglvnd xorg-server-xvfb xdotool
      screen
      ;;
  esac
  try .tar.gz "$unpacked"
  try_sitting .tar.gz "${unpacked%/*}"
  try .AppImage /tmp/t/w.AppImage --appimage-extract-and-run
  exit 0
fi

# ---- outside --------------------------------------------------------------------
dir=$(cd "$1" && pwd) commit=$2
shift 2
mr=$(< "$(dirname "$(readlink -f "$0")")/../ci/regtest/recovery-helper.rev")
format=$(grep -o 'refugium-offline-sitting-[0-9]*' "$(dirname "$(readlink -f "$0")")/../crates/mr-gui/src/sitting_spawn.rs" | sort -u)
[[ $commit =~ ^[0-9a-f]{40}$ ]] || { echo "packages-install-test: COMMIT is not a full commit id" >&2; exit 2; }
failed=0
for image in "$@"; do
  case $image in
    ubuntu:*|debian:*) kind=deb ;;
    fedora:*) kind=dnf ;;
    archlinux:*) kind=pacman ;;
    *) echo "packages-install-test: no way known to test $image" >&2; exit 2 ;;
  esac
  echo "== $image"
  # shellcheck disable=SC2086  # DOCKER_ARGS is a list
  docker run --rm --init ${DOCKER_ARGS:-} -v "$dir:/packages:ro" -v "$(readlink -f "$0"):/test.sh:ro" \
    "$image" bash /test.sh --inside "$commit" "$kind" "$mr" "$format" || { echo "== $image FAILED" >&2; failed=1; }
done
[ "$failed" = 0 ] && echo "packages-install-test: passed"
exit "$failed"
