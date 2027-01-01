Refugium Wallet @VERSION@ for Linux
===================================

@CAUTION@

It runs on a 64-bit PC (x86_64) with a desktop. It is tried on Ubuntu 20.04 and
24.04, Debian 12 and 13, Fedora 43 and Arch Linux; a Linux from before 2019 is
too old for it. There is a Linux and a Windows version, and no other.

From the .tar.gz file: unpack it, open the folder and start mr-gui.
From the .AppImage file: make it executable, then start it. If it says that
  FUSE is missing, start it in a terminal with --appimage-extract-and-run
  after its name.
From the .deb file: sudo apt install ./FILE.deb and choose Refugium Wallet in
  the menu of programs. sudo apt remove refugium-wallet takes it off again.
  Your own files stay.

If it does not start, run it in a terminal with --check-libs. It names every
library that is missing and the package that holds it. If even that does not
run, install fontconfig (on Debian and Ubuntu: libfontconfig1).

The wallet does not check for updates. Its release address is
https://github.com/bg002h/refugium-wallet/releases
If you downloaded a file, follow the checks under TO GET REFUGIUM WALLET
on your printed page or, if that part is absent, on the release page.
If there are no checks or a check fails, do not open the download.

The seeds are made by mr-sitting, a program for the terminal. The .tar.gz and
the .deb hold it beside mr-gui; the .AppImage does not. This alpha is for
test seeds only. Make them as you would make real ones, on a computer with no
network: copy the .tar.gz there, unpack it in your home folder, open a terminal
in the new folder and type
  ./mr-sitting --help
When the wallet shows a command that begins with mr-sitting, type it there with
./ before mr-sitting. If the command names files that you have, first copy them
from the wallet's computer into the same folder. The files that it writes are
there too: copy them back to the stick before you shut the computer down,
because a live system keeps nothing.

mr-sitting warns of a network as long as the computer has a network card, even
with the cable out and Wi-Fi off; with test coins, press Enter. Keep
mr-finalize-sitting beside mr-sitting, which starts it.

Never connect a SeedHammer to the computer you go online with, not even for a
test: only to the offline one. There mr-sitting writes to it over USB, and
needs the program picotool, version 2.0 or later, and the right to open the
device. Neither comes with it.

Licences: LICENSE and UNLICENSE for our own work (take the one you like), the
files THIRD-PARTY-LICENSES and RUST-LIBRARY-COPYRIGHT.html for the work of
others. Made with Slint (https://slint.dev).
