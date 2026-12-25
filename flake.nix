{
  # Addendum G-10 to G-13 (plan A0): one flake, flake.lock committed, every input
  # pinned by narHash; Rust exactly 1.92.0 from rust-toolchain.toml; crates
  # vendored by crane and built with --locked --offline; nothing downloads at
  # build time. Adapted from the approved Slint spike's flake.
  description = "Refugium Wallet (mr-gui): reproducible builds for x86_64 Linux and Windows (mingw)";

  inputs = {
    # Footnote 1 of G-10: immutable releases.nixos.org tarball and git+https revs,
    # because github: inputs failed through the cloud proxy. Same pins as the spike.
    nixpkgs.url = "https://releases.nixos.org/nixos/unstable/nixos-26.11pre1084968.a7868a727837/nixexprs.tar.xz";
    crane.url = "git+https://github.com/ipetkov/crane?rev=47b6b27ed9a3a9181415e4367d0c30ab2a0e0250";
    rust-overlay = {
      url = "git+https://github.com/oxalica/rust-overlay?rev=dbc715a4b7c0ace63b9769a032d1dd34cd89e5bd";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, crane, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
      inherit (pkgs) lib;
      mingw = pkgs.pkgsCross.mingwW64;

      # Rust 1.92.0 exactly, from rust-toolchain.toml; rust-overlay pins every
      # component by sha256.
      toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      # G-13 (two clean stores, every locally built output compared): crane's
      # own helper tools (crane-utils) are compiled locally, and their panic
      # paths embed the build dir ($NIX_BUILD_TOP), which differs between
      # sandboxed and unsandboxed builds. Remapped here.
      craneLib = ((crane.mkLib pkgs).overrideToolchain toolchain).overrideScope (final: prev: {
        craneUtils = prev.craneUtils.overrideAttrs (old: {
          preBuild = (old.preBuild or "") + ''
            export RUSTFLAGS="''${RUSTFLAGS:-} --remap-path-prefix=$NIX_BUILD_TOP=/build"
          '';
        });
      });

      # G-10a: Refugium sources enter only as filtered store paths, never as
      # "${self}"; `refugiumSources` lists every one.
      src = lib.fileset.toSource {
        root = ./.;
        fileset = lib.fileset.unions [
          (craneLib.fileset.commonCargoSources ./.)
          ./.cargo/config.toml
          ./crates/mr-gui-ui/ui
          # The .slint files load these with @image-url (widgets.slint,
          # dashboard/lock-symbol.slint); the slint build fails without them.
          ./design/assets/map-stations/calendar.svg
          ./design/assets/map-stations/stopwatch.svg
          ./design/assets/small-marks/calendar-shield-ink.svg
          ./design/assets/small-marks/calendar-shield.svg
          ./design/assets/small-marks/clock-shield.svg
          ./design/assets/small-marks/countdown-clock-shield-amber.svg
          ./design/assets/small-marks/faceted-shield.svg
          ./design/assets/small-marks/inline-refugium.svg
        ];
      };
      cargoVendorDir = craneLib.vendorCargoDeps { inherit src; };

      # G-11: SOURCE_DATE_EPOCH is the commit time (self.lastModified is the
      # commit time of a clean git checkout, the tag commit for a release).
      sourceDateEpoch = toString self.lastModified;

      # G-11: remap the (sandbox) build dir, cargo home and vendor dir out of
      # every embedded path. Computed at build time: the build dir is not known
      # at eval time. RUSTFLAGS overrides CARGO_TARGET_<triple>_RUSTFLAGS (they
      # are not merged), so target flags are folded in here.
      # G-13: each locally built Refugium derivation prints what its builder
      # sees, so scripts/g13-repro.sh can assert that build B really ran as a
      # different user, in a different zone and build dir (REVIEW R1 I6).
      g13Probe = ''
        echo "g13-probe: uid=$(id -u) tz=$(date +%Z) dir=$PWD"
      '';

      remapHook = extra: g13Probe + ''
        export RUSTFLAGS="${extra} --remap-path-prefix=$PWD=/build/src --remap-path-prefix=$CARGO_HOME=/build/cargo-home --remap-path-prefix=${cargoVendorDir}=/build/vendor"
        echo "RUSTFLAGS=$RUSTFLAGS"
      '';

      common = {
        inherit src cargoVendorDir;
        pname = "mr-gui";
        version = "0.1.0-alpha.1";
        strictDeps = true;
        doCheck = false;
        SOURCE_DATE_EPOCH = sourceDateEpoch;
        cargoExtraArgs = "--locked --offline -p mr-gui";
        # G-11: one self-contained derivation per target, no separately cached
        # deps-only build (crane's deps tarball was not deterministic in the
        # spike), so `nix build --rebuild` redoes the whole compile.
        cargoArtifacts = null;
      };

      # The Nix-native Linux build: NOT the shipped Linux binary (that is
      # linux-portable below). Never shipped to ordinary distros (G-8): its
      # interpreter and RUNPATH point into /nix/store. Only the Sitting image
      # (G-15, NixOS) carries it.
      linux-nix-native = craneLib.buildPackage (common // {
        cargoExtraArgs = "--locked --offline -p mr-gui -p refugium-view --bins";
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [ pkgs.fontconfig pkgs.freetype ];
        preBuild = remapHook "";
      });

      mingwCC = "${mingw.stdenv.cc}/bin/${mingw.stdenv.cc.targetPrefix}cc";
      mingwAR = "${mingw.stdenv.cc.bintools.bintools}/bin/${mingw.stdenv.cc.targetPrefix}ar";

      # Shared by the default and xvfb shells. The two must give cargo the same
      # PKG_CONFIG_PATH, NIX_CFLAGS_COMPILE and NIX_LDFLAGS: the Linux CI jobs
      # float over runners that keep one cargo target dir each, and a changed
      # value reruns the fontconfig-sys and x11-dl build scripts and rebuilds
      # the whole Slint chain and mr-gui (CI speed-up B8). The xvfb shell
      # therefore adds its tools through PATH (shellHook), not nativeBuildInputs.
      defaultShellAttrs = {
        nativeBuildInputs = [ toolchain pkgs.pkg-config pkgs.cargo-nextest pkgs.cargo-deny pkgs.mold ];
        buildInputs = [ pkgs.fontconfig pkgs.freetype ];
        depsBuildBuild = [ mingw.stdenv.cc ];
        CC_x86_64_pc_windows_gnu = mingwCC;
        AR_x86_64_pc_windows_gnu = mingwAR;
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = mingwCC;
        # Linking (not just clippy): std's `-l:libpthread.a`, as in `windows`.
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L ${mingw.windows.pthreads}/lib";
        # Unset RUSTFLAGS first. An exported value overrides the target flags below.
        # Link with nix's mold (pkgs.mold is nix's wrapper: it keeps the /nix/store
        # RUNPATH that a bare /usr/bin/ld.mold loses, so test binaries still start).
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
      };

      # G-12: windows-sys's raw-dylib import libraries are made by rustc under
      # $TMPDIR/rustc*/ and passed by absolute path; mingw ld sorts .idata
      # sections by input path, so the import order would depend on where
      # $TMPDIR is. This wrapper makes those paths relative and links from
      # $TMPDIR. It expands @response-files, and it fails the build on any
      # argument naming a $TMPDIR/rustc* path in a form it does not handle
      # (REVIEW.md I5).
      deterministicMingwLinker = pkgs.writeShellScript "mingw-cc-tmpdir-relative" ''
        set -eu
        tmp="''${TMPDIR:-/tmp}"
        while [ "$tmp" != "/" ] && [ "''${tmp%/}" != "$tmp" ]; do tmp="''${tmp%/}"; done
        expand() {
          for a in "$@"; do
            case "$a" in
              @*)
                f="''${a#@}"
                if [ ! -f "$f" ]; then echo "mingw wrapper: missing response file $f" >&2; exit 97; fi
                # rustc writes one argument per line for a gcc-style linker,
                # escaping backslashes, quotes and spaces. Refuse any escaped
                # line rather than guess its meaning.
                while IFS= read -r line || [ -n "$line" ]; do
                  case "$line" in
                    *'\'*|*'"'*) echo "mingw wrapper: escaped response-file line: $line" >&2; exit 96 ;;
                  esac
                  printf '%s\n' "$line"
                done < "$f"
                ;;
              *) printf '%s\n' "$a" ;;
            esac
          done
        }
        args=()
        while IFS= read -r a; do
          case "$a" in
            "$tmp"/rustc*) a="''${a#"$tmp"/}" ;;
            *"$tmp"/rustc*)
              # A joined form (-Wl,..., -l:...) the rewrite does not handle.
              echo "mingw wrapper: unhandled rustc temp argument: $a" >&2
              exit 98
              ;;
          esac
          args+=("$a")
        done < <(expand "$@")
        cd "$tmp"
        exec ${mingwCC} "''${args[@]}"
      '';

      windows = craneLib.buildPackage (common // {
        CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
        HOST_CC = "${pkgs.stdenv.cc}/bin/cc";
        TARGET_CC = mingwCC;
        TARGET_AR = mingwAR;
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${deterministicMingwLinker}";
        depsBuildBuild = [ mingw.stdenv.cc mingw.buildPackages.binutils ];
        preBuild = remapHook
          "-C link-arg=-Wl,--no-insert-timestamp -C link-arg=-Wl,--strip-all -C link-arg=-L${mingw.windows.pthreads}/lib";
        installPhaseCommand = ''
          mkdir -p $out/bin
          cp target/x86_64-pc-windows-gnu/release/mr-gui.exe $out/bin/
        '';
      });

      # The SHIPPED Linux build (G-8): zig links against a glibc 2.28 symbol
      # baseline with the FHS interpreter and no RUNPATH.
      linux-portable = craneLib.buildPackage (common // {
        pname = "mr-gui-portable";
        nativeBuildInputs = [ pkgs.pkg-config pkgs.zig pkgs.cargo-zigbuild ];
        buildInputs = [ pkgs.fontconfig ];
        # zig 0.16's `zig cc`, with debug info (its default) and the cc
        # crate's -ffunction-sections, writes some section symbols of
        # secp256k1-sys's C object as undefined (st_shndx 0), and ld.lld then
        # refuses the link ("undefined symbol:" with no name). The binary
        # first links that object in lane D23's D23-3 (Create calls
        # api::create). -g0 avoids it; the release binary is stripped, so it
        # ships no debug info either way.
        CFLAGS_x86_64_unknown_linux_gnu = "-g0";
        doNotPostBuildInstallCargoBinaries = true;
        preBuild = (remapHook "") + ''
          export HOME=$TMPDIR/home XDG_CACHE_HOME=$TMPDIR/xdg-cache CARGO_ZIGBUILD_CACHE_DIR=$TMPDIR/zigbuild-cache
          mkdir -p $HOME $XDG_CACHE_HOME $CARGO_ZIGBUILD_CACHE_DIR
        '';
        buildPhaseCargoCommand = ''
          cargo zigbuild --release --locked --offline -p mr-gui -p refugium-view --bins --target x86_64-unknown-linux-gnu.2.28
        '';
        installPhaseCommand = ''
          mkdir -p $out/bin
          cp target/x86_64-unknown-linux-gnu/release/{mr-gui,mr-finalize-sitting} $out/bin/
        '';
      });
    in {
      packages.${system} = {
        inherit linux-portable windows linux-nix-native;
        default = linux-portable;
      };

      # G-10a: every Refugium source store path the flake creates.
      refugiumSources = [ src ];

      # A shell with the pinned toolchain and the mingw cross compiler, for
      # `cargo clippy --target x86_64-pc-windows-gnu` (CI) and local work.
      devShells.${system} = {
        default = pkgs.mkShell defaultShellAttrs;
        # Host tools for the optical and cross-product regtest drills.
        fresh-recovery = pkgs.mkShell (defaultShellAttrs // {
          packages = [
            pkgs.go_1_26 pkgs.zbar pkgs.ripgrep pkgs.git pkgs.bubblewrap
            pkgs.xorg-server pkgs.xauth pkgs.xdotool pkgs.tmux pkgs.alacritty
            pkgs.imagemagick pkgs.zenity pkgs.tesseract pkgs.glib pkgs.dbus
            pkgs.at-spi2-core pkgs.gobject-introspection
            (pkgs.python3.withPackages (ps: [ ps.cryptography ps.pexpect ps.pygobject3 ]))
          ];
          inherit (self.devShells.${system}.xvfb) LD_LIBRARY_PATH FONTCONFIG_FILE
            XKB_CONFIG_ROOT LIBGL_DRIVERS_PATH GBM_BACKENDS_PATH __EGL_VENDOR_LIBRARY_FILENAMES;
          shellHook = ''
            export PATH=${pkgs.at-spi2-core}/libexec:$PATH
            export XDG_DATA_DIRS=${pkgs.at-spi2-core}/share:${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:${pkgs.gtk3}/share:''${XDG_DATA_DIRS:-/usr/local/share:/usr/share}
          '';
        });

        # The G-13 job (scripts/ci-fetch.sh --nix, scripts/g13-repro.sh and
        # G-8's scripts/g8-portable-check.sh) takes its tools from here, not
        # from the runner (R2 A-M2): cargo for the fetch, python3, git, and
        # binutils' readelf/objdump. Two stay the host's on purpose: Nix (B's
        # store is seeded with the running Nix's own closure) and unshare
        # (user namespaces are a host prerequisite, and an AppArmor exception,
        # if an admin grants one, names the host's /usr/bin/unshare).
        g13 = pkgs.mkShell {
          nativeBuildInputs = [ toolchain pkgs.python3 pkgs.git pkgs.binutils-unwrapped pkgs.file ];
        };

        # scripts/xvfb-tests.sh (addendum G-4's real-window tests, REVIEW R1 I9):
        # Xvfb, the X11 set the UI loads at run time (G-8), Mesa's software GL for
        # the femtovg renderer, and a fontconfig file of its own.
        xvfb =
          let
            runtimeLibs = with pkgs; [
              xorg.libX11 xorg.libXcursor xorg.libXi xorg.libxcb
              libxkbcommon libglvnd mesa fontconfig freetype
            ];
            # The tests fail on ANY file written under HOME, XDG or TMPDIR. The
            # UI's fontique runs FcInitLoadConfig + FcConfigBuildFonts, and
            # fontconfig writes a cache (plus CACHEDIR.TAG) into the first
            # writable <cachedir> for every font dir that has no valid cache
            # (fccache.c FcDirCacheWrite). makeFontsConf's file scanned the
            # host's /usr/share/fonts etc., included /etc/fonts/conf.d and had
            # no cache that fontconfig 2.18 (cache version 12) accepts, so a
            # runner without one got ~50 files in $XDG_CACHE_HOME/fontconfig.
            # This file names only store font dirs, includes only fontconfig's
            # own conf.d, and points at caches prebuilt for exactly those dirs
            # by this fontconfig's fc-cache. The xdg cachedir stays LAST and
            # writable on purpose: should a cache ever be missing or stale,
            # fontconfig writes there and the no-write tests fail, rather than
            # the gap going unseen.
            xvfbFontDirs = [ pkgs.dejavu_fonts ];
            xvfbFontsCache = pkgs.makeFontsCache { fontDirectories = xvfbFontDirs; };
            xvfbFontsConf = pkgs.writeText "refugium-xvfb-fonts.conf" ''
              <?xml version="1.0"?>
              <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
              <fontconfig>
                <include>${pkgs.fontconfig.out}/etc/fonts/conf.d</include>
                ${lib.concatMapStrings (d: "<dir>${d}</dir>\n") xvfbFontDirs}
                <cachedir>${xvfbFontsCache}</cachedir>
                <cachedir prefix="xdg">fontconfig</cachedir>
              </fontconfig>
            '';
          in pkgs.mkShell (defaultShellAttrs // {
            shellHook = ''
              export PATH=${pkgs.xorg-server}/bin:${pkgs.xdotool}/bin:$PATH
            '';
            LD_LIBRARY_PATH = lib.makeLibraryPath runtimeLibs;
            __EGL_VENDOR_LIBRARY_FILENAMES = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
            LIBGL_DRIVERS_PATH = "${pkgs.mesa}/lib/dri";
            GBM_BACKENDS_PATH = "${pkgs.mesa}/lib/gbm";
            FONTCONFIG_FILE = xvfbFontsConf;
            # Mesa's llvmpipe gives GL here, so tests/xvfb.rs requires the
            # femtovg renderer to have drawn, not just the software fallback.
            REFUGIUM_XVFB_EXPECT_FEMTOVG = "1";
            XKB_CONFIG_ROOT = "${pkgs.xkeyboard_config}/share/X11/xkb";
            # scripts/w38-xvfb-diag.sh's real X11 key events (UI D24-E31 item 6).
            W38_XDOTOOL = "${pkgs.xdotool}/bin/xdotool";
          });
      };
    };
}
