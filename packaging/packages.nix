# The files people download: the Linux .tar.gz, .AppImage and .deb, and the
# Windows .zip. Nothing is compiled here; each derivation packs programs that
# flake.nix built. Every byte follows from the inputs (addendum G-13, G-16).
{ pkgs, lib, version, commonEnv, packagingSrc, probe, portable, sitting-portable, windows, licenses, sitting-licenses, rustLibraryCopyright }:
let
  base = "refugium-wallet-${version}";
  # "~" sorts before nothing, so 0.1.0~alpha.2-1 is older than 0.1.0-1.
  debVersion = "${lib.replaceStrings [ "-" ] [ "~" ] version}-1";

  files = "${packagingSrc}/packaging";

  # The first part of the .AppImage: a dated release, never `continuous` (G-16).
  # A new one also needs a look at packaging/licenses/parts/AppImage-runtime.txt.
  appImageRuntime = pkgs.fetchurl {
    url = "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64";
    sha256 = "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d";
  };

  # README.txt: the version, and CAUTION.txt in place of the @CAUTION@ line.
  # One line with no line end: the callers write "> file" after it.
  readme = system:
    "sed -e 's/@VERSION@/${version}/' -e '/^@CAUTION@$/{' -e 'r ${files}/CAUTION.txt' -e 'd' -e '}' ${files}/${system}/README.txt";
in {
  linux = pkgs.runCommand "${base}-linux" (commonEnv // {
    nativeBuildInputs = [ pkgs.dpkg pkgs.squashfsTools pkgs.desktop-file-utils pkgs.librsvg ];
  }) ''
    ${probe}
    mkdir $out docs icons

    # What all three carry.
    cp ${packagingSrc}/LICENSE docs/LICENSE
    cp ${packagingSrc}/UNLICENSE docs/UNLICENSE
    cp ${licenses}/linux.txt docs/THIRD-PARTY-LICENSES.txt
    cp ${rustLibraryCopyright} docs/RUST-LIBRARY-COPYRIGHT.html
    ${readme "linux"} > docs/README.txt
    desktop-file-validate ${files}/linux/mr-gui.desktop
    for n in 16 24 32 48 64 128 256; do
      mkdir -p icons/hicolor/''${n}x$n/apps
      rsvg-convert --keep-aspect-ratio --width $n --height $n --page-width $n --page-height $n \
        --output icons/hicolor/''${n}x$n/apps/refugium-wallet.png ${packagingSrc}/design/assets/small-marks/faceted-shield.svg
    done
    mkdir -p icons/hicolor/scalable/apps
    cp ${packagingSrc}/design/assets/small-marks/faceted-shield.svg icons/hicolor/scalable/apps/refugium-wallet.svg

    # One time, plain modes.
    settle() {
      find "$1" -type d -exec chmod 0755 {} +
      find "$1" -type f -exec chmod 0644 {} +
      for p in mr-gui mr-sitting mr-finalize-sitting; do
        find "$1" -type f -name $p -exec chmod 0755 {} +
      done
      find "$1" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
    }

    # What the .tar.gz and the .deb carry beside mr-gui (packaging spec, WP-D8). mr-gui
    # looks for mr-sitting in its own folder, and mr-sitting for mr-finalize-sitting.
    # The .AppImage has neither: its folder is gone once the wallet is closed.
    sitting() { # program folder, folder of the texts
      cp ${sitting-portable}/bin/mr-sitting ${portable}/bin/mr-finalize-sitting "$1"/
      cp ${sitting-licenses}/linux.txt "$2"/THIRD-PARTY-LICENSES-mr-sitting.txt
    }

    # .tar.gz
    t=${base}-linux-x86_64
    mkdir $t
    cp ${portable}/bin/mr-gui docs/* ${files}/linux/mr-gui.desktop $t/
    cp icons/hicolor/256x256/apps/refugium-wallet.png $t/
    sitting $t $t
    settle $t
    tar --format=ustar --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner \
      -cf - $t | gzip -9n > $out/$t.tar.gz

    # .AppImage: it bundles no library (packaging spec, WP-D4).
    mkdir -p app/usr/bin app/usr/share/applications app/usr/share/doc/refugium-wallet
    cp ${portable}/bin/mr-gui app/usr/bin/
    cp ${files}/linux/mr-gui.desktop app/usr/share/applications/
    cp docs/* app/usr/share/doc/refugium-wallet/
    cp -r icons app/usr/share/icons
    cp -r app/usr usr   # the same tree, for the .deb
    ln -s usr/bin/mr-gui app/AppRun
    ln -s usr/share/applications/mr-gui.desktop app/mr-gui.desktop
    ln -s usr/share/icons/hicolor/256x256/apps/refugium-wallet.png app/refugium-wallet.png
    ln -s usr/share/icons/hicolor/256x256/apps/refugium-wallet.png app/.DirIcon
    settle app
    # SOURCE_DATE_EPOCH is also mksquashfs's own time; one processor, one order.
    mksquashfs app app.squashfs -root-owned -noappend -no-xattrs -no-exports \
      -comp zstd -processors 1 -no-progress -quiet
    cat ${appImageRuntime} app.squashfs > $out/$t.AppImage
    chmod 0755 $out/$t.AppImage

    # .deb: no maintainer script and no udev rule (packaging spec, WP-D6).
    mkdir -p deb/DEBIAN
    mv usr deb/usr
    cp ${files}/linux/copyright deb/usr/share/doc/refugium-wallet/copyright
    sitting deb/usr/bin deb/usr/share/doc/refugium-wallet
    size=$(find deb/usr -type f -printf '%s\n' | awk '{ n += int(($1 + 1023) / 1024) } END { print n }')
    sed -e 's/@VERSION@/${debVersion}/' -e "s/@SIZE@/$size/" ${files}/linux/control > deb/DEBIAN/control
    (cd deb && find usr -type f | LC_ALL=C sort | xargs md5sum) > md5sums
    mv md5sums deb/DEBIAN/md5sums
    settle deb
    dpkg-deb --root-owner-group --threads-max=1 -Zxz --build deb $out/$t.deb
  '';

  windows = pkgs.runCommand "${base}-windows" (commonEnv // {
    nativeBuildInputs = [ pkgs.zip pkgs.dos2unix ];
  }) ''
    ${probe}
    t=${base}-windows-x86_64
    mkdir -p $out $t
    cp ${windows}/bin/mr-gui.exe $t/
    cp ${packagingSrc}/LICENSE $t/LICENSE.txt
    cp ${packagingSrc}/UNLICENSE $t/UNLICENSE.txt
    cp ${licenses}/windows.txt $t/THIRD-PARTY-LICENSES.txt
    cp ${rustLibraryCopyright} $t/RUST-LIBRARY-COPYRIGHT.html
    ${readme "windows"} > $t/README.txt
    chmod 0644 $t/*
    unix2dos -q $t/*.txt
    find $t -exec touch -d "@$SOURCE_DATE_EPOCH" {} +
    find $t | LC_ALL=C sort | zip -X -9 -q $out/$t.zip -@
  '';
}
